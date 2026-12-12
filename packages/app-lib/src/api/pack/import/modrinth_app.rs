// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use std::{
    collections::HashMap,
    path::{Component, Path, PathBuf},
};

use crate::{
    State,
    api::pack::{
        import::{ImportableInstance, finish_import_with_local_source},
        install_from::{self, CreatePackDescription, PackDependency},
    },
    install::{InstallPhaseDetails, InstallProgressReporter},
    launcher::download::LocalRuntimeSource,
    state::{ModLoader, store::modrinth_import::ModrinthImport},
    util::io,
};

pub(crate) struct SourceProfile {
    pub(crate) name: String,
    pub(crate) path: PathBuf,
    pub(crate) game_version: String,
    pub(crate) loader: ModLoader,
    pub(crate) loader_version: Option<String>,
    config_dir: PathBuf,
    icon_path: Option<String>,
}

impl SourceProfile {
    pub(crate) fn runtime_source(&self) -> Option<LocalRuntimeSource> {
        LocalRuntimeSource::discover(&self.config_dir.join("meta"))
            .or_else(|| LocalRuntimeSource::discover(&self.path))
    }
}

async fn profile_path(root: &Path, key: &str) -> crate::Result<PathBuf> {
    if !matches!(
        Path::new(key).components().collect::<Vec<_>>().as_slice(),
        [Component::Normal(_)]
    ) {
        return Err(crate::ErrorKind::InputError(
            "Invalid Modrinth profile key".into(),
        )
        .into());
    }
    let path = io::safe_relative_join(root, key)?;
    let canonical = tokio::fs::canonicalize(&path)
        .await
        .map_err(|error| io::IOError::with_path(error, &path))?;
    let metadata = tokio::fs::metadata(&canonical)
        .await
        .map_err(|error| io::IOError::with_path(error, &path))?;
    if !metadata.is_dir() || canonical.parent() != Some(root) {
        return Err(crate::ErrorKind::InputError(format!(
            "Modrinth profile is not a directory under its profiles folder: {}",
            path.display()
        ))
        .into());
    }
    Ok(canonical)
}

pub(super) async fn discover(
    base_path: &Path,
) -> crate::Result<Vec<ImportableInstance>> {
    let mut database = ModrinthImport::open(base_path).await?;
    let profiles = database.profiles().await?;
    if profiles.is_empty() {
        return Ok(Vec::new());
    }
    let profiles_dir =
        tokio::fs::canonicalize(database.config_dir.join("profiles")).await?;
    let mut instances = Vec::new();
    for (key, name) in profiles {
        if let Ok(path) = profile_path(&profiles_dir, &key).await {
            instances.push(ImportableInstance {
                name,
                path: dunce::simplified(&path).to_string_lossy().into_owned(),
                source_key: Some(key),
                ..Default::default()
            });
        }
    }
    Ok(instances)
}

pub(crate) async fn resolve_profile(
    base_path: &Path,
    key: &str,
    selected_path: Option<&str>,
) -> crate::Result<SourceProfile> {
    let mut database = ModrinthImport::open(base_path).await?;
    let profile = database.profile(key).await?.ok_or_else(|| {
        crate::ErrorKind::InputError(format!(
            "Modrinth profile {key} is unavailable"
        ))
    })?;
    let profiles_dir =
        tokio::fs::canonicalize(database.config_dir.join("profiles")).await?;
    let path = profile_path(&profiles_dir, key).await?;
    if let Some(selected) = selected_path.filter(|selected| *selected != key) {
        // Older queued requests sent the database key in both fields.
        let selected = Path::new(selected);
        if !selected.is_absolute()
            || tokio::fs::canonicalize(selected).await? != path
        {
            return Err(crate::ErrorKind::InputError(
                "Modrinth profile directory changed. Select the instance again.".into(),
            ).into());
        }
    }
    let (game_version, loader, loader_version) = validate_versions(
        profile.game_version,
        &profile.loader,
        profile.loader_version,
    )?;
    Ok(SourceProfile {
        name: profile.name,
        path: dunce::simplified(&path).to_path_buf(),
        game_version,
        loader,
        loader_version,
        config_dir: database.config_dir,
        icon_path: profile.icon_path,
    })
}

fn loader_dependency(loader: ModLoader) -> Option<PackDependency> {
    match loader {
        ModLoader::Vanilla | ModLoader::Babric => None,
        ModLoader::Fabric => Some(PackDependency::FabricLoader),
        ModLoader::Forge => Some(PackDependency::Forge),
        ModLoader::NeoForge => Some(PackDependency::NeoForge),
        ModLoader::Quilt => Some(PackDependency::QuiltLoader),
        ModLoader::OptiFine => Some(PackDependency::OptiFine),
        ModLoader::Cleanroom => Some(PackDependency::Cleanroom),
        ModLoader::LiteLoader => Some(PackDependency::LiteLoader),
        ModLoader::LegacyFabric => Some(PackDependency::LegacyFabric),
    }
}

fn validate_versions(
    game_version: String,
    loader: &str,
    loader_version: Option<String>,
) -> crate::Result<(String, ModLoader, Option<String>)> {
    if game_version.trim().is_empty() {
        return Err(crate::ErrorKind::InputError(
            "Modrinth profile has no Minecraft version".into(),
        )
        .into());
    }
    let loader =
        ModLoader::try_from_string(&loader.trim().to_ascii_lowercase())?;
    if loader == ModLoader::Vanilla {
        return Ok((game_version, loader, None));
    }
    if loader_dependency(loader).is_none() {
        return Err(crate::ErrorKind::InputError(format!(
            "Unsupported Modrinth profile loader: {}",
            loader.as_str()
        ))
        .into());
    }
    let loader_version = loader_version
        .filter(|version| !version.trim().is_empty())
        .ok_or_else(|| {
            crate::ErrorKind::InputError(format!(
                "Modrinth profile has no {} version",
                loader.as_str()
            ))
        })?;
    Ok((game_version, loader, Some(loader_version)))
}

pub(super) async fn import_instance(
    profile: SourceProfile,
    instance_id: &str,
    reporter: InstallProgressReporter,
    details: InstallPhaseDetails,
    symlink: bool,
) -> crate::Result<()> {
    let local_source = profile.runtime_source();
    let icon = match profile.icon_path {
        Some(path) => {
            super::recache_icon(profile.config_dir.join(path)).await?
        }
        None => None,
    };
    let description = CreatePackDescription {
        icon,
        override_title: Some(profile.name),
        project_id: None,
        version_id: None,
        instance_id: instance_id.to_string(),
        source_filename: None,
    };
    let mut dependencies =
        HashMap::from([(PackDependency::Minecraft, profile.game_version)]);
    if let Some((dependency, version)) =
        loader_dependency(profile.loader).zip(profile.loader_version)
    {
        dependencies.insert(dependency, version);
    }
    install_from::set_instance_information(
        instance_id.to_string(),
        &description,
        "Imported from Modrinth source installation",
        None,
        &dependencies,
        false,
    )
    .await?;

    let state = State::get().await?;
    finish_import_with_local_source(
        instance_id,
        profile.path,
        &state.io_semaphore,
        reporter,
        details,
        symlink,
        local_source,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_dependencies_preserve_supported_loaders() {
        let (_, loader, version) = validate_versions(
            "1.12.2".to_string(),
            "cleanroom",
            Some("0.6.11-alpha".to_string()),
        )
        .unwrap();

        assert_eq!(
            (loader_dependency(loader), version.as_deref()),
            (Some(PackDependency::Cleanroom), Some("0.6.11-alpha"))
        );
    }

    #[test]
    fn source_dependencies_reject_labymod_and_missing_versions() {
        for result in [
            validate_versions(
                "1.20.1".to_string(),
                "labymod",
                Some("4.4.20".to_string()),
            ),
            validate_versions("1.12.2".to_string(), "lite_loader", None),
        ] {
            assert!(result.is_err());
        }
    }
}
