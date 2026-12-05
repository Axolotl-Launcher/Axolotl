//! CurseForge modpack install entry.

use super::*;
use crate::api::curseforge::archive::{
    cache_instance_icon_from_url, loader_type, materialize_modpack_overrides,
    modpack_target, modpack_zip_error, read_modpack_manifest,
    settle_materialized_modpack_overrides,
};
use crate::api::curseforge::catalog::{
    get_file, get_modpack_files, get_modpack_projects, get_project,
};
use crate::api::curseforge::download::resolve_download_url as resolve_curseforge_download_url;
use crate::api::curseforge::dto::{
    CurseForgeFile, CurseForgeInstallResult, CurseForgeManualDownload,
    CurseForgeModpackInstallRequest, CurseForgeModpackInstallResult,
    CurseForgeModpackManifest, CurseForgeModpackTarget,
};
use crate::api::curseforge::metrics::CurseForgeDownloadMetrics;
use crate::api::curseforge::selection::{
    curseforge_file_page_url, format_bytes, persist_manual_download,
};
use crate::api::curseforge::verify::download_curseforge_archive;
use crate::event::LoadingBarType;
use crate::event::emit::{emit_loading, init_loading};
use crate::install::{
    InstallJobEventKind, InstallPhaseDetails, InstallPhaseId, InstallProgress,
    InstallProgressReporter, InstallProgressSecondary,
};
use crate::state::{
    ContentSourceKind, EditInstance, InstanceLink, ModLoader, Settings,
};
use crate::util::fetch::FetchProgressFn;
use crate::{ErrorKind, State};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

pub async fn install_modpack(
    request: CurseForgeModpackInstallRequest,
) -> crate::Result<CurseForgeModpackInstallResult> {
    let instance_id = request.instance_id.clone();
    let allow_target_change = request.allow_target_change;
    let previous_target = if allow_target_change {
        let state = State::get().await?;
        crate::state::instances::adapters::sqlite::content_sets::get_applied_content_set(
            &instance_id,
            &state.pool,
        )
        .await?
        .map(|set| (set.game_version, set.loader, set.loader_version))
    } else {
        None
    };
    let result = install_modpack_with_reporter(request, None).await?;
    if allow_target_change
        && result.content.manual_downloads.is_empty()
        && result.content.failed_downloads.is_empty()
    {
        let state = State::get().await?;
        let updated_content_set =
            crate::state::instances::adapters::sqlite::content_sets::get_applied_content_set(
                &instance_id,
                &state.pool,
            )
            .await?;
        ensure_target_runtime_installed(
            &instance_id,
            previous_target.as_ref(),
            updated_content_set.as_ref(),
            None,
            crate::launcher::InstanceCompletionPolicy::FinalizeHere,
        )
        .await?;
    }
    Ok(result)
}

pub async fn get_modpack_target(
    project_id: u32,
    file_id: u32,
) -> crate::Result<CurseForgeModpackTarget> {
    let pack_file = get_file(project_id, file_id).await?;
    let project = get_project(project_id).await?;
    let download_url = resolve_curseforge_download_url(
        project_id, file_id, &project, &pack_file,
    )
    .await?
    .ok_or_else(|| {
        ErrorKind::InputError(
            "The CurseForge modpack manifest cannot be downloaded automatically"
                .to_string(),
        )
    })?;

    let icon_url = project.logo.as_ref().and_then(|logo| {
        if !logo.thumbnail_url.is_empty() {
            Some(logo.thumbnail_url.clone())
        } else if !logo.url.is_empty() {
            Some(logo.url.clone())
        } else {
            None
        }
    });
    let loading_bar = init_loading(
        LoadingBarType::PackFileDownload {
            instance_id: String::new(),
            pack_name: project.name.clone(),
            icon: icon_url,
            pack_version: pack_file.display_name.clone(),
        },
        pack_file.file_length.max(1) as f64,
        &format!("Downloading {}", pack_file.file_name),
    )
    .await?;
    let mut last_downloaded = 0_u64;
    let mut progress = |current: u64,
                        _total: u64|
     -> std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::Result<()>> + Send>,
    > {
        let delta = current.saturating_sub(last_downloaded);
        last_downloaded = current;
        let result = emit_loading(
            &loading_bar,
            delta as f64,
            Some("Downloading CurseForge modpack"),
        );
        Box::pin(async move { result })
    };
    let pack_download = download_curseforge_archive(
        project_id,
        file_id,
        &pack_file,
        &download_url,
        Some(&mut progress as &mut FetchProgressFn<'_>),
        None,
    )
    .await?;
    let pack_path = pack_download.path;
    let target = tokio::task::spawn_blocking(move || {
        let file = std::fs::File::open(&pack_path)?;
        let mut archive =
            zip::ZipArchive::new(file).map_err(modpack_zip_error)?;
        let manifest = read_modpack_manifest(&mut archive)?;
        modpack_target(&manifest)
    })
    .await??;
    Ok(target)
}

pub(super) async fn download_modpack_archive_with_reporter(
    project_id: u32,
    file_id: u32,
    pack_file: &CurseForgeFile,
    download_url: &str,
    pack_details: InstallPhaseDetails,
    reporter: Option<InstallProgressReporter>,
) -> crate::Result<(PathBuf, CurseForgeModpackManifest)> {
    if let Some(reporter) = reporter.as_ref() {
        let state = State::get().await?;
        let item_path = state
            .directories
            .caches_dir()
            .join("curseforge")
            .join("modpacks")
            .join(project_id.to_string())
            .join(file_id.to_string())
            .join(crate::util::io::sanitize_download_file_name(
                &pack_file.file_name,
            )?)
            .display()
            .to_string();
        reporter
            .update_with_events(
                InstallPhaseId::DownloadingPackFile,
                Some(InstallProgress {
                    current: 0,
                    total: pack_file.file_length.max(1),
                    secondary: None,
                }),
                pack_details.clone(),
                vec![InstallJobEventKind::ContentFileQueued {
                    path: item_path,
                    bytes_total: Some(pack_file.file_length),
                    max_attempts: 5,
                }],
            )
            .await?;
        reporter.persist().await?;
    }

    let mut last_downloaded = 0_u64;
    let progress_reporter = reporter.clone();
    let progress_details = pack_details.clone();
    let mut progress = move |current: u64,
                             total: u64|
          -> std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::Result<()>> + Send>,
    > {
        let min_delta = (total / 200).max(256 * 1024);
        if current < total
            && current.saturating_sub(last_downloaded) < min_delta
        {
            return Box::pin(async { Ok(()) });
        }
        last_downloaded = current;
        let reporter = progress_reporter.clone();
        let details = progress_details.clone();
        Box::pin(async move {
            if let Some(reporter) = reporter {
                reporter
                    .update(
                        InstallPhaseId::DownloadingPackFile,
                        Some(InstallProgress {
                            current,
                            total,
                            secondary: None,
                        }),
                        details,
                    )
                    .await?;
            }
            Ok(())
        })
    };
    let progress = reporter
        .is_some()
        .then_some(&mut progress as &mut FetchProgressFn<'_>);
    let pack_download = download_curseforge_archive(
        project_id,
        file_id,
        pack_file,
        download_url,
        progress,
        reporter.as_ref(),
    )
    .await?;
    if let Some(reporter) = reporter.as_ref()
        && pack_download.attempts > 0
    {
        reporter
            .record_download_metrics(
                pack_download.source.as_str(),
                pack_download.fallback_count as u64,
            )
            .await?;
    }
    let pack_path = pack_download.path;
    if let Some(reporter) = reporter.as_ref() {
        reporter
            .update(
                InstallPhaseId::DownloadingPackFile,
                Some(InstallProgress {
                    current: pack_file.file_length,
                    total: pack_file.file_length.max(1),
                    secondary: None,
                }),
                pack_details.clone(),
            )
            .await?;
        reporter
            .update(InstallPhaseId::ReadingPackManifest, None, pack_details)
            .await?;
    }
    let pack_path_for_manifest = pack_path.clone();
    let retain_original_files = match reporter.as_ref() {
        Some(reporter) => reporter
            .current_state()
            .await?
            .rollback
            .and_then(|rollback| rollback.content)
            .is_some_and(|snapshot| snapshot.retain_original_files),
        None => false,
    };
    let manifest = tokio::task::spawn_blocking(move || {
        let file = std::fs::File::open(&pack_path_for_manifest)?;
        let mut archive =
            zip::ZipArchive::new(file).map_err(modpack_zip_error)?;
        let manifest = read_modpack_manifest(&mut archive)?;
        let identities = if retain_original_files {
            crate::api::curseforge::archive::read_modpack_override_identities(
                &mut archive,
                &manifest,
            )?
        } else {
            Vec::new()
        };
        Ok::<_, crate::Error>((manifest, identities))
    })
    .await??;
    let (manifest, override_identities) = manifest;
    if let Some(reporter) = reporter.as_ref() {
        crate::api::curseforge::archive::track_modpack_override_identities(
            reporter,
            &override_identities,
        )
        .await?;
    }
    Ok((pack_path, manifest))
}

pub async fn install_modpack_with_reporter(
    request: CurseForgeModpackInstallRequest,
    reporter: Option<InstallProgressReporter>,
) -> crate::Result<CurseForgeModpackInstallResult> {
    let reporter =
        reporter.map(InstallProgressReporter::with_pipeline_cancellation);
    let pack_file = get_file(request.project_id, request.file_id).await?;
    let project = get_project(request.project_id).await?;
    let icon_url = project
        .logo
        .as_ref()
        .map(|logo| {
            if !logo.thumbnail_url.is_empty() {
                logo.thumbnail_url.clone()
            } else {
                logo.url.clone()
            }
        })
        .filter(|url| !url.is_empty());
    let download_url = resolve_curseforge_download_url(
        request.project_id,
        request.file_id,
        &project,
        &pack_file,
    )
    .await?;
    let Some(download_url) = download_url else {
        let manual_download = CurseForgeManualDownload {
            project_id: request.project_id,
            file_id: request.file_id,
            file_name: pack_file.file_name.clone(),
            ownership_kind: crate::state::instances::ContentOwnershipKind::PackManaged,
            operation_kind: crate::state::instances::ManualDownloadOperationKind::PackInstall,
            website_url: curseforge_file_page_url(
                project.links.website_url.as_deref(),
                request.file_id,
            ),
            project_type: "modpack".to_string(),
            project_slug: project.slug.clone(),
            target_folder: String::new(),
            hashes: pack_file.hashes.clone(),
            file_length: pack_file.file_length,
            file_fingerprint: pack_file.file_fingerprint,
        };
        persist_manual_download(&request.instance_id, &manual_download).await?;
        return Ok(CurseForgeModpackInstallResult {
            content: CurseForgeInstallResult {
                manual_downloads: vec![manual_download],
                ..Default::default()
            },
            ..Default::default()
        });
    };

    let cached_icon_path = if let Some(icon_url) = icon_url.as_ref() {
        match cache_instance_icon_from_url(icon_url).await {
            Ok(path) => {
                let _ = crate::api::instance::edit_icon(
                    &request.instance_id,
                    Some(path.as_path()),
                )
                .await;
                Some(path)
            }
            Err(err) => {
                tracing::warn!(
                    "Failed to cache CurseForge modpack icon: {err}"
                );
                None
            }
        }
    } else {
        None
    };

    let pack_details = InstallPhaseDetails::Modpack {
        project_id: Some(request.project_id.to_string()),
        version_id: Some(request.file_id.to_string()),
        title: Some(project.name.clone()),
    };
    let (pack_path, manifest) = download_modpack_archive_with_reporter(
        request.project_id,
        request.file_id,
        &pack_file,
        &download_url,
        pack_details.clone(),
        reporter.clone(),
    )
    .await?;

    let state = State::get().await?;
    let (instance_game_version, instance_loader) =
        crate::state::instances::adapters::sqlite::content_sets::get_applied_content_set_target(
            &request.instance_id,
            &state.pool,
        )
        .await?
        .ok_or_else(|| {
            ErrorKind::InputError(
                "The selected instance has no active Minecraft installation"
                    .to_string(),
            )
        })?;
    let target = modpack_target(&manifest)?;
    let loader = (target.loader != ModLoader::Vanilla)
        .then(|| target.loader.as_str().to_string());
    if (instance_game_version != manifest.minecraft.version
        || target.loader.as_str() != instance_loader)
        && !request.allow_target_change
    {
        return Err(ErrorKind::InputError(format!(
                "This modpack targets Minecraft {} with {}, while the selected instance uses {} with {}",
                manifest.minecraft.version,
                loader.as_deref().unwrap_or("vanilla"),
                instance_game_version,
                instance_loader
            ))
            .into());
    }

    let content_set = crate::state::instances::adapters::sqlite::content_sets::get_applied_content_set(
            &request.instance_id,
            &state.pool,
        )
        .await?
        .ok_or_else(|| {
            ErrorKind::InputError(
                "Instance has no applied content set".to_string(),
            )
        })?;
    let pack_members = crate::state::instances::adapters::sqlite::pack_members::get_pack_members(
            &content_set.id,
            &state.pool,
        )
        .await?;
    let (selected_files, disabled_pack_projects) =
        select_modpack_manifest_files(
            &manifest,
            &pack_members,
            request.install_optional,
        );
    let original_files =
        crate::state::instances::adapters::sqlite::files::get_instance_files(
            &request.instance_id,
            &state.pool,
        )
        .await?;
    let original_disabled_files = if request.allow_target_change
        && !disabled_pack_projects.is_empty()
    {
        let original_entries = crate::state::instances::adapters::sqlite::content_entries::get_content_entries(
            &content_set.id, &state.pool,
        ).await?;
        original_disabled_pack_files(
            &pack_members,
            &original_entries,
            &original_files,
        )
    } else {
        HashMap::new()
    };
    let loader_type_value = loader.as_deref().and_then(loader_type);
    let project_ids = selected_files
        .iter()
        .map(|file| file.project_id)
        .collect::<Vec<_>>();
    let projects = get_modpack_projects(project_ids).await?;

    let instance_name = crate::api::instance::get(&request.instance_id)
        .await?
        .map(|metadata| metadata.instance.name)
        .unwrap_or_else(|| project.name.clone());
    let total_files = selected_files.len().max(1);
    let file_ids = selected_files
        .iter()
        .map(|file| file.file_id)
        .collect::<Vec<_>>();
    let file_meta = get_modpack_files(file_ids).await?;
    let existing_relative_paths = Arc::new(
        original_files
            .iter()
            .map(|file| file.relative_path.clone())
            .collect::<HashSet<_>>(),
    );
    let prefer_localized_names =
        Settings::get(&state.data).await?.resource_chinese_filenames;
    let content_total_bytes = selected_files
        .iter()
        .map(|file| {
            file_meta
                .get(&file.file_id)
                .map(|meta| meta.file_length)
                .unwrap_or(0)
        })
        .sum::<u64>();
    // Keep the LoadingBarId in an Arc. LoadingBarId::Drop removes the bar, so
    // cloning the ID itself would destroy progress as soon as the first task
    // finished. Arc clones only share ownership.
    let loading_bar = if reporter.is_none() {
        Some(Arc::new(
            init_loading(
                LoadingBarType::PackDownload {
                    instance_id: request.instance_id.clone(),
                    pack_name: project.name.clone(),
                    icon: cached_icon_path.clone(),
                    pack_id: Some(request.project_id.to_string()),
                    pack_version: Some(request.file_id.to_string()),
                },
                total_files as f64,
                &format!("Downloading {instance_name}"),
            )
            .await?,
        ))
    } else {
        None
    };
    if let Some(loading_bar) = loading_bar.as_ref() {
        let _ = emit_loading(
            loading_bar.as_ref(),
            0.0,
            Some(&format!(
                "0/{total_files} files · 0 / {}",
                format_bytes(content_total_bytes)
            )),
        );
    }
    if let Some(reporter) = reporter.as_ref() {
        reporter
            .update_with_events(
                InstallPhaseId::DownloadingContent,
                Some(InstallProgress {
                    current: 0,
                    total: total_files as u64,
                    secondary: Some(InstallProgressSecondary {
                        current: 0,
                        total: content_total_bytes,
                    }),
                }),
                pack_details.clone(),
                vec![InstallJobEventKind::ContentDownloadStarted {
                    files: total_files as u64,
                    bytes: Some(content_total_bytes),
                }],
            )
            .await?;
    }

    let content = install_pack_files(
        PackFileInstall {
            source: "remote",
            instance_id: &request.instance_id,
            minecraft_version: &manifest.minecraft.version,
            loader_type_value,
            operation_kind: if request.allow_target_change {
                crate::state::instances::ManualDownloadOperationKind::PackUpdate
            } else {
                crate::state::instances::ManualDownloadOperationKind::PackInstall
            },
            pack_details: pack_details.clone(),
            reporter: reporter.clone(),
            loading_bar: loading_bar.clone(),
            download_metrics: reporter.as_ref().map(|reporter| {
                Arc::new(CurseForgeDownloadMetrics::with_reporter(
                    reporter.clone(),
                ))
            }),
            selected_files,
            projects: HashMap::clone(&projects),
            file_meta: HashMap::clone(&file_meta),
            existing_relative_paths,
            prefer_localized_names,
            total_files,
            content_total_bytes,
        },
        &state,
    )
    .await?;

    if request.allow_target_change {
        finalize_disabled_pack_files(
            &request.instance_id,
            &content.installed,
            &disabled_pack_projects,
            &original_disabled_files,
            reporter.as_ref(),
            &state,
        )
        .await?;
    }

    let instance_path =
        crate::api::instance::get_full_path(&request.instance_id).await?;
    if let Some(reporter) = reporter.as_ref() {
        reporter
            .update(
                InstallPhaseId::ExtractingOverrides,
                None,
                pack_details.clone(),
            )
            .await?;
    }
    let update_ready = content.manual_downloads.is_empty()
        && content.failed_downloads.is_empty();
    let should_commit = content.manual_downloads.is_empty()
        && (!request.allow_target_change || update_ready);
    let override_cancellation = reporter
        .as_ref()
        .map(InstallProgressReporter::cancellation_token)
        .unwrap_or_default();
    let materialized_overrides = if should_commit {
        Some(
            crate::api::pack::archive_util::run_cancellable_blocking_instance_write(
                request.instance_id.clone(),
                override_cancellation.clone(),
                move |cancellation| {
                    materialize_modpack_overrides(
                        &pack_path,
                        &instance_path,
                        Some(cancellation),
                    )
                },
            )
            .await?,
        )
    } else {
        None
    };
    let overrides_written = materialized_overrides
        .as_ref()
        .map_or(0, |(files_written, _)| *files_written);
    let post_override_result: crate::Result<()> = async {
        if let Some(reporter) = reporter.as_ref() {
            reporter
                .update(InstallPhaseId::Finalizing, None, pack_details)
                .await?;
        }
        if should_commit {
            crate::api::instance::edit(
                &request.instance_id,
                modpack_commit_patch(
                    request.project_id,
                    request.file_id,
                    request.allow_target_change,
                    cached_icon_path.as_ref(),
                    &instance_game_version,
                    &target,
                ),
            )
            .await?;
        }
        if should_commit && !request.allow_target_change {
            let content_set = crate::state::instances::adapters::sqlite::content_sets::get_applied_content_set(
                &request.instance_id,
                &state.pool,
            )
            .await?
            .ok_or_else(|| {
                ErrorKind::InputError(
                    "Instance has no applied content set".to_string(),
                )
            })?;
            crate::state::sync_content_files(&request.instance_id, &state)
                .await?;
            match get_modpack_expected_members(
                request.project_id,
                request.file_id,
            )
            .await
            {
                Ok(expected) => {
                    crate::state::instances::commands::reconcile_curseforge_members(
                        &request.instance_id,
                        &content_set.id,
                        &expected,
                        &state,
                    )
                    .await?;
                }
                Err(error) => tracing::warn!(
                    "Unable to persist the complete CurseForge pack manifest: {error}"
                ),
            }
        }
        Ok(())
    }
    .await;
    if let Some((_, replacements)) = materialized_overrides {
        match post_override_result {
            Ok(()) => {
                settle_materialized_modpack_overrides(
                    request.instance_id.clone(),
                    override_cancellation,
                    replacements,
                    true,
                )
                .await?;
            }
            Err(error) => {
                if let Err(rollback_error) =
                    settle_materialized_modpack_overrides(
                        request.instance_id.clone(),
                        override_cancellation,
                        replacements,
                        false,
                    )
                    .await
                {
                    return Err(ErrorKind::OtherError(format!(
                        "{error}; failed to restore CurseForge overrides: {rollback_error}"
                    ))
                    .into());
                }
                return Err(error);
            }
        }
    } else {
        post_override_result?;
    }
    Ok(CurseForgeModpackInstallResult {
        content,
        overrides_written,
        minecraft_version: manifest.minecraft.version,
        loader,
    })
}

pub(crate) fn original_disabled_pack_files(
    members: &[crate::state::instances::PackMember],
    entries: &[crate::state::instances::ContentEntry],
    files: &[crate::state::InstanceFile],
) -> HashMap<String, crate::state::InstanceFile> {
    members
        .iter()
        .filter(|member| {
            member.override_kind
                == crate::state::instances::PackMemberOverrideKind::Disabled
                && member.provider
                    == Some(crate::state::ContentProvider::CurseForge)
        })
        .filter_map(|member| {
            let project_id = member.provider_project_id.as_ref()?;
            let entry = entries.iter().find(|entry| {
                Some(&entry.id) == member.content_entry_id.as_ref()
                    && entry.ownership_kind
                        == crate::state::ContentOwnershipKind::PackManaged
            })?;
            let file = files.iter().find(|file| {
                Some(&file.id) == entry.file_id.as_ref()
                    && !file.enabled
                    && file.relative_path.ends_with(".disabled")
            })?;
            Some((project_id.clone(), file.clone()))
        })
        .collect()
}

pub(crate) async fn finalize_disabled_pack_files(
    instance_id: &str,
    installed: &[crate::api::curseforge::dto::CurseForgeInstalledFile],
    disabled_projects: &HashSet<String>,
    originals: &HashMap<String, crate::state::InstanceFile>,
    reporter: Option<&InstallProgressReporter>,
    state: &State,
) -> crate::Result<()> {
    use crate::state::instances::commands::materialization_path_key;
    for installed in installed {
        let project_id = installed.project_id.to_string();
        if !disabled_projects.contains(&project_id)
            || installed.relative_path.ends_with(".disabled")
        {
            continue;
        }
        let target = format!("{}.disabled", installed.relative_path);
        if let Some(reporter) = reporter {
            let file = crate::state::instances::adapters::sqlite::files::get_instance_file_by_relative_path(
                instance_id, &installed.relative_path, &state.pool,
            ).await?.ok_or_else(|| ErrorKind::InputError(format!(
                "Installed pack file is missing from the index: {}", installed.relative_path
            )))?;
            reporter
                .track_pack_update_file(&target, &file.sha1, file.size)
                .await?;
        }
        if let Some(original) = originals.get(&project_id).filter(|file| {
            materialization_path_key(&file.relative_path)
                == materialization_path_key(&target)
        }) {
            // Retaining the baseline keeps this old disabled target present;
            // remove only its captured identity before publishing the new one.
            crate::state::instances::commands::remove_replaced_project_if_unchanged(
                instance_id, &original.relative_path, &original.sha1, original.size, state,
            ).await?;
        }
        crate::state::instances::commands::toggle_disable_project(
            instance_id,
            &installed.relative_path,
            Some(false),
            state,
        )
        .await?;
    }
    Ok(())
}

pub(crate) fn modpack_target_changed(
    previous: Option<&(String, ModLoader, Option<String>)>,
    updated: Option<&crate::state::instances::ContentSet>,
) -> bool {
    let Some((prev_game_version, prev_loader, prev_loader_version)) = previous
    else {
        return false;
    };
    let Some(updated) = updated else {
        return false;
    };
    *prev_game_version != updated.game_version
        || *prev_loader != updated.loader
        || *prev_loader_version != updated.loader_version
}

pub(crate) async fn ensure_target_runtime_installed(
    instance_id: &str,
    previous_target: Option<&(String, ModLoader, Option<String>)>,
    updated_content_set: Option<&crate::state::instances::ContentSet>,
    reporter: Option<&InstallProgressReporter>,
    completion_policy: crate::launcher::InstanceCompletionPolicy,
) -> crate::Result<()> {
    if !modpack_target_changed(previous_target, updated_content_set) {
        return Ok(());
    }
    if let (Some(reporter), Some(content_set)) = (reporter, updated_content_set)
    {
        reporter
            .update(
                InstallPhaseId::DownloadingMinecraft,
                None,
                InstallPhaseDetails::Minecraft {
                    game_version: content_set.game_version.clone(),
                    loader: content_set.loader,
                },
            )
            .await?;
    }
    crate::launcher::install_minecraft_for_instance_id_with_reporter(
        instance_id,
        false,
        reporter.cloned(),
        completion_policy,
    )
    .await
}

fn modpack_commit_patch(
    project_id: u32,
    file_id: u32,
    allow_target_change: bool,
    cached_icon_path: Option<&PathBuf>,
    previous_game_version: &str,
    target: &CurseForgeModpackTarget,
) -> EditInstance {
    EditInstance {
        icon_path: (!allow_target_change).then(|| {
            cached_icon_path.map(|path| path.to_string_lossy().to_string())
        }),
        link: Some(InstanceLink::CurseForgeModpack {
            project_id: project_id.to_string(),
            version_id: file_id.to_string(),
        }),
        content_set_patch: Some(crate::state::AppliedContentSetPatch {
            source_kind: Some(ContentSourceKind::CurseForge),
            game_version: Some(target.game_version.clone()),
            protocol_version: (!allow_target_change
                || target.game_version != previous_game_version)
                .then_some(None),
            loader: Some(target.loader),
            loader_version: Some(target.loader_version.clone()),
        }),
        ..EditInstance::default()
    }
}

#[cfg(all(test, not(feature = "tauri")))]
mod tests {
    use super::*;

    #[tokio::test]
    async fn target_change_commit_updates_loader_version_and_preserves_unchanged_fields()
     {
        crate::event::EventState::init().await.unwrap();
        let temp = tempfile::tempdir().unwrap().keep();
        let state = State::init_for_test(temp.to_string_lossy().into_owned())
            .await
            .unwrap();
        let created = crate::api::instance::create(
            format!("CF loader sync {}", uuid::Uuid::new_v4()),
            "1.21.1".into(),
            ModLoader::NeoForge,
            Some("21.1.250".into()),
            None,
            InstanceLink::CurseForgeModpack {
                project_id: "1298402".into(),
                version_id: "9676315".into(),
            },
            None,
            None,
        )
        .await
        .unwrap();
        let id = created.instance.id.clone();

        crate::api::instance::edit(
            &id,
            EditInstance {
                icon_path: Some(Some("existing-icon.png".to_string())),
                content_set_patch: Some(crate::state::AppliedContentSetPatch {
                    protocol_version: Some(Some(767)),
                    ..Default::default()
                }),
                ..Default::default()
            },
        )
        .await
        .unwrap();

        let same_mc_target = CurseForgeModpackTarget {
            game_version: "1.21.1".into(),
            loader: ModLoader::NeoForge,
            loader_version: Some("21.1.265".into()),
        };
        crate::api::instance::edit(
            &id,
            modpack_commit_patch(
                1298402,
                9981054,
                true,
                None,
                "1.21.1",
                &same_mc_target,
            ),
        )
        .await
        .unwrap();

        let updated = crate::state::get_instance(&id, &state.pool)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            updated.instance.icon_path.as_deref(),
            Some("existing-icon.png")
        );
        assert_eq!(updated.applied_content_set.loader, ModLoader::NeoForge);
        assert_eq!(
            updated.applied_content_set.loader_version.as_deref(),
            Some("21.1.265")
        );
        assert_eq!(updated.applied_content_set.protocol_version, Some(767));
        assert_eq!(
            updated.loader_components[0].version.as_deref(),
            Some("21.1.265")
        );
        assert!(matches!(
            &updated.link,
            InstanceLink::CurseForgeModpack {
                project_id,
                version_id,
            } if project_id == "1298402" && version_id == "9981054"
        ));

        let next_mc_target = CurseForgeModpackTarget {
            game_version: "1.21.4".into(),
            loader: ModLoader::NeoForge,
            loader_version: Some("21.4.100".into()),
        };
        crate::api::instance::edit(
            &id,
            modpack_commit_patch(
                1298402,
                10000000,
                true,
                None,
                "1.21.1",
                &next_mc_target,
            ),
        )
        .await
        .unwrap();

        let bumped = crate::state::get_instance(&id, &state.pool)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(bumped.applied_content_set.game_version, "1.21.4");
        assert_eq!(bumped.applied_content_set.protocol_version, None);
        assert_eq!(
            bumped.applied_content_set.loader_version.as_deref(),
            Some("21.4.100")
        );
        assert_eq!(
            bumped.loader_components[0].version.as_deref(),
            Some("21.4.100")
        );
    }

    #[test]
    fn initial_install_commit_patch_sets_icon_and_clears_protocol() {
        let icon = PathBuf::from("pack-icon.png");
        let target = CurseForgeModpackTarget {
            game_version: "1.21.1".into(),
            loader: ModLoader::NeoForge,
            loader_version: Some("21.1.265".into()),
        };
        let patch = modpack_commit_patch(
            1298402,
            9981054,
            false,
            Some(&icon),
            "1.21.1",
            &target,
        );
        assert_eq!(patch.icon_path, Some(Some("pack-icon.png".to_string())));
        let content_set = patch.content_set_patch.unwrap();
        assert_eq!(content_set.protocol_version, Some(None));
        assert_eq!(content_set.loader, Some(ModLoader::NeoForge));
        assert_eq!(content_set.loader_version, Some(Some("21.1.265".into())));
    }

    #[tokio::test]
    async fn ensure_target_runtime_installed_skips_when_target_unchanged_and_runs_when_changed()
     {
        crate::event::EventState::init().await.unwrap();
        let temp = tempfile::tempdir().unwrap();
        let _state =
            State::init_for_test(temp.path().to_string_lossy().into_owned())
                .await
                .unwrap();
        let previous = (
            "1.21.1".to_string(),
            ModLoader::NeoForge,
            Some("21.1.250".to_string()),
        );
        let unchanged = crate::state::instances::ContentSet {
            id: "set-1".into(),
            instance_id: "missing-instance".into(),
            name: "Default".into(),
            source_kind: ContentSourceKind::CurseForge,
            status: crate::state::instances::ContentSetStatus::Available,
            game_version: "1.21.1".into(),
            protocol_version: Some(767),
            loader: ModLoader::NeoForge,
            loader_version: Some("21.1.250".into()),
            created: chrono::Utc::now(),
            modified: chrono::Utc::now(),
            revision: 1,
        };
        assert!(!modpack_target_changed(Some(&previous), Some(&unchanged)));
        ensure_target_runtime_installed(
            "missing-instance",
            Some(&previous),
            Some(&unchanged),
            None,
            crate::launcher::InstanceCompletionPolicy::FinalizeHere,
        )
        .await
        .expect(
            "unchanged target should short-circuit before touching installer",
        );

        let mut bumped = unchanged;
        bumped.loader_version = Some("21.1.265".into());
        assert!(modpack_target_changed(Some(&previous), Some(&bumped)));
        let err = ensure_target_runtime_installed(
            "missing-instance",
            Some(&previous),
            Some(&bumped),
            None,
            crate::launcher::InstanceCompletionPolicy::FinalizeHere,
        )
        .await
        .expect_err("changed target should invoke runtime installer");
        assert!(err.to_string().contains("nonexistent or unloaded instance"));
    }
}
