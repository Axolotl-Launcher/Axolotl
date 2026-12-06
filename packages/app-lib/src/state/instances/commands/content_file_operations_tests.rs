// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::state::DirectoryInfo;
use crate::state::instances::adapters::sqlite::instance_rows;
use crate::state::instances::commands::{
    remove_project, sync_content_files, toggle_content_entries,
    toggle_disable_project,
};
use std::path::PathBuf;
use std::sync::Arc;

use crate::state::instances::adapters::sqlite::{content_sets, files};

async fn fixture() -> (tempfile::TempDir, Arc<State>, PathBuf, Vec<String>) {
    let temp = tempfile::tempdir().unwrap();
    let directories = DirectoryInfo {
        settings_dir: temp.path().to_owned(),
        config_dir: temp.path().to_owned(),
        app_identifier: "file-journal-test".into(),
    };
    let root = directories.instances_dir().join("example");
    std::fs::create_dir_all(root.join("mods")).unwrap();
    std::fs::write(root.join("mods/a.jar"), b"a bytes").unwrap();
    std::fs::write(root.join("mods/b.jar"), b"b bytes").unwrap();
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(
            sqlx::sqlite::SqliteConnectOptions::new()
                .filename(temp.path().join("state.db"))
                .create_if_missing(true)
                .foreign_keys(true),
        )
        .await
        .unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
    sqlx::raw_sql("INSERT INTO instances(id, path, install_stage, launcher_feature_version, name, created, modified) VALUES ('instance', 'example', 'installed', '1', 'Example', 1, 1); INSERT INTO instance_content_sets(id, instance_id, name, source_kind, status, game_version, loader, created, modified) VALUES ('set', 'instance', 'Example', 'local', 'available', '1.20.1', 'fabric', 1, 1); UPDATE instances SET applied_content_set_id = 'set' WHERE id = 'instance';").execute(&pool).await.unwrap();
    let state = crate::state::test_state(directories, pool).await.unwrap();
    let ids = sync_content_files("instance", &state)
        .await
        .unwrap()
        .into_iter()
        .map(|file| file.id)
        .collect::<Vec<_>>();
    toggle_content_entries("instance", &ids, Some(true), &state)
        .await
        .unwrap();
    (temp, state, root, ids)
}

async fn journal_count(state: &State) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM content_file_operations")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn running_instance_can_refresh_install_snapshot_until_recovery_is_needed()
 {
    let (_temp, state, root, _ids) = fixture().await;
    let cancel = tokio_util::sync::CancellationToken::new();
    let instance_id = "instance";
    prepare(
        &state,
        instance_id,
        &root,
        vec![("mods/a.jar".into(), "mods/a.jar.disabled".into())],
        false,
        test_access(),
    )
    .await
    .unwrap();
    let pending = journals::get(&state.data, instance_id)
        .await
        .unwrap()
        .unwrap();
    finish(&state, instance_id, &root).await;

    state.process_manager.insert_test_process(instance_id).await;
    crate::resources::installed::refresh_install_snapshot(
        &state,
        instance_id,
        &cancel,
    )
    .await
    .unwrap();

    journals::set(&state.data, instance_id, &pending.0)
        .await
        .unwrap();
    let error = crate::resources::installed::refresh_install_snapshot(
        &state,
        instance_id,
        &cancel,
    )
    .await
    .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("File recovery deferred while the instance is running")
    );
    assert!(root.join("mods/a.jar").is_file());
    assert_eq!(journal_count(&state).await, 1);
    state.pool.close().await;
}

#[tokio::test]
async fn toggles_and_ten_remote_refreshes_reuse_the_same_byte_evidence() {
    use crate::util::download::verified_file::track_scans;

    use crate::state::instances::adapters::sqlite::{content_sets, files};
    let (_temp, state, _root, ids) = fixture().await;
    let cancel = tokio_util::sync::CancellationToken::new();
    for enabled in [false, true] {
        let (result, scans) = track_scans(toggle_content_entries(
            "instance",
            &ids,
            Some(enabled),
            &state,
        ))
        .await;
        result.unwrap();
        assert_eq!(
            scans, 0,
            "controlled moves reuse a validated attribute baseline"
        );
        let (result, scans) =
            track_scans(sync_content_files("instance", &state)).await;
        result.unwrap();
        assert_eq!(scans, 0, "the renamed baseline survives the next scan");
    }
    for _ in 0..10 {
        let (result, scans) =
            track_scans(crate::resources::installed::refresh_snapshot(
                &state, "instance", &cancel,
            ))
            .await;
        result.unwrap();
        assert_eq!(
            scans, 0,
            "force-remote refresh cannot reread unchanged content"
        );
    }
    state.pool.close().await;
}

#[tokio::test]
async fn direct_and_batch_toggle_restore_files_after_database_failure() {
    for single in [true, false] {
        let (_temp, state, root, ids) = fixture().await;
        let revision =
            content_sets::get_applied_content_set("instance", &state.pool)
                .await
                .unwrap()
                .unwrap()
                .revision;
        sqlx::raw_sql("CREATE TRIGGER fail_toggle BEFORE UPDATE ON instance_content_entries BEGIN SELECT RAISE(FAIL, 'injected toggle failure'); END;").execute(&state.pool).await.unwrap();
        let result = if single {
            toggle_disable_project(
                "instance",
                "mods/a.jar",
                Some(false),
                &state,
            )
            .await
            .map(|_| ())
        } else {
            toggle_content_entries("instance", &ids, Some(false), &state)
                .await
                .map(|_| ())
        };
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("injected toggle failure")
        );
        for name in ["a", "b"] {
            assert!(root.join(format!("mods/{name}.jar")).exists());
            assert!(!root.join(format!("mods/{name}.jar.disabled")).exists());
        }
        assert_eq!(journal_count(&state).await, 0);
        assert_eq!(
            content_sets::get_applied_content_set("instance", &state.pool)
                .await
                .unwrap()
                .unwrap()
                .revision,
            revision
        );
        assert!(
            files::get_instance_files("instance", &state.pool)
                .await
                .unwrap()
                .iter()
                .all(|file| file.enabled)
        );
        sqlx::raw_sql("DROP TRIGGER fail_toggle")
            .execute(&state.pool)
            .await
            .unwrap();
        toggle_content_entries("instance", &ids, Some(false), &state)
            .await
            .unwrap();
        assert!(
            files::get_instance_files("instance", &state.pool)
                .await
                .unwrap()
                .iter()
                .all(|file| !file.enabled)
        );
        state.pool.close().await;
    }
}

#[tokio::test]
async fn deletion_database_failure_restores_the_original_file() {
    let (_temp, state, root, _) = fixture().await;
    sqlx::raw_sql("CREATE TRIGGER fail_delete BEFORE DELETE ON instance_files BEGIN SELECT RAISE(FAIL, 'injected delete failure'); END;").execute(&state.pool).await.unwrap();
    assert!(
        remove_project("instance", "mods/a.jar", &state)
            .await
            .unwrap_err()
            .to_string()
            .contains("injected delete failure")
    );
    assert_eq!(std::fs::read(root.join("mods/a.jar")).unwrap(), b"a bytes");
    assert_eq!(journal_count(&state).await, 0);
    assert!(
        files::get_instance_file_by_relative_path(
            "instance",
            "mods/a.jar",
            &state.pool
        )
        .await
        .unwrap()
        .is_some()
    );
    state.pool.close().await;
}

#[tokio::test]
async fn restarted_recovery_restores_uncommitted_files_and_finishes_committed_deletion()
 {
    for committed in [false, true] {
        let (_temp, state, root, _) = fixture().await;
        prepare(
            &state,
            "instance",
            &root,
            vec![("mods/a.jar".into(), "mods/a.removing".into())],
            true,
            test_access(),
        )
        .await
        .unwrap();
        publish(&state, "instance", &root, test_access())
            .await
            .unwrap();
        if committed {
            let mut tx = state.pool.begin().await.unwrap();
            sqlx::query("DELETE FROM instance_content_entries WHERE file_id IN (SELECT id FROM instance_files WHERE relative_path = 'mods/a.jar')").execute(&mut *tx).await.unwrap();
            sqlx::query(
                "DELETE FROM instance_files WHERE relative_path = 'mods/a.jar'",
            )
            .execute(&mut *tx)
            .await
            .unwrap();
            content_sets::bump_content_set_revision_in_transaction(
                "set", &mut tx,
            )
            .await
            .unwrap();
            mark_committed("instance", &mut tx).await.unwrap();
            tx.commit().await.unwrap();
        }
        let directories = DirectoryInfo {
            settings_dir: state.directories.settings_dir.clone(),
            config_dir: state.directories.config_dir.clone(),
            app_identifier: state.directories.app_identifier.clone(),
        };
        let db = state.pool.connect_options().get_filename().to_owned();
        state.pool.close().await;
        drop(state);
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                sqlx::sqlite::SqliteConnectOptions::new()
                    .filename(db)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        let reopened =
            crate::state::test_state(directories, pool).await.unwrap();
        recover_content_file_operations(&reopened).await.unwrap();
        assert_eq!(root.join("mods/a.jar").exists(), !committed);
        assert!(!root.join("mods/a.removing").exists());
        assert_eq!(journal_count(&reopened).await, 0);
        assert_eq!(
            files::get_instance_file_by_relative_path(
                "instance",
                "mods/a.jar",
                &reopened.pool
            )
            .await
            .unwrap()
            .is_some(),
            !committed
        );
        assert!(
            sqlx::query("PRAGMA foreign_key_check")
                .fetch_all(&reopened.pool)
                .await
                .unwrap()
                .is_empty()
        );
        reopened.pool.close().await;
    }
}

#[tokio::test]
async fn rollback_conflicts_keep_the_journal_and_do_not_overwrite_external_files()
 {
    let (_temp, state, root, _) = fixture().await;
    prepare(
        &state,
        "instance",
        &root,
        vec![("mods/a.jar".into(), "mods/a.jar.disabled".into())],
        false,
        test_access(),
    )
    .await
    .unwrap();
    publish(&state, "instance", &root, test_access())
        .await
        .unwrap();
    std::fs::write(root.join("mods/a.jar"), b"external replacement").unwrap();
    let error = rollback_error(
        &state,
        "instance",
        &root,
        recovery_error("database failure"),
        test_access(),
    )
    .await;
    assert!(error.to_string().contains("database failure"));
    assert!(error.to_string().contains("recovery requires retry"));
    assert_eq!(journal_count(&state).await, 1);
    assert_eq!(
        std::fs::read(root.join("mods/a.jar")).unwrap(),
        b"external replacement"
    );
    std::fs::remove_file(root.join("mods/a.jar")).unwrap();
    recover_content_file_operations(&state).await.unwrap();
    assert_eq!(std::fs::read(root.join("mods/a.jar")).unwrap(), b"a bytes");
    assert_eq!(journal_count(&state).await, 0);
    state.pool.close().await;
}

#[tokio::test]
async fn failed_committed_cleanup_stays_successful_and_can_be_retried() {
    let (_temp, state, root, _) = fixture().await;
    prepare(
        &state,
        "instance",
        &root,
        vec![("mods/a.jar".into(), "mods/a.removing".into())],
        true,
        test_access(),
    )
    .await
    .unwrap();
    publish(&state, "instance", &root, test_access())
        .await
        .unwrap();
    let mut tx = state.pool.begin().await.unwrap();
    mark_committed("instance", &mut tx).await.unwrap();
    tx.commit().await.unwrap();
    std::fs::write(root.join("mods/a.removing"), b"external content").unwrap();
    finish(&state, "instance", &root).await;
    assert_eq!(journal_count(&state).await, 1);
    assert_eq!(
        std::fs::read(root.join("mods/a.removing")).unwrap(),
        b"external content"
    );
    std::fs::write(root.join("mods/a.removing"), b"a bytes").unwrap();
    recover_content_file_operations(&state).await.unwrap();
    assert!(!root.join("mods/a.removing").exists());
    assert_eq!(journal_count(&state).await, 0);
    state.pool.close().await;
}

#[tokio::test]
async fn a_scan_recovers_a_dropped_toggle_before_indexing_files() {
    let (_temp, state, root, _) = fixture().await;
    prepare(
        &state,
        "instance",
        &root,
        vec![("mods/a.jar".into(), "mods/a.jar.disabled".into())],
        false,
        test_access(),
    )
    .await
    .unwrap();
    publish(&state, "instance", &root, test_access())
        .await
        .unwrap();
    let files = sync_content_files("instance", &state).await.unwrap();
    assert!(files.iter().all(|file| file.enabled));
    assert!(root.join("mods/a.jar").exists());
    assert_eq!(journal_count(&state).await, 0);
    assert!(
        instance_rows::get_instance_by_id("instance", &state.pool)
            .await
            .unwrap()
            .is_some()
    );
    state.pool.close().await;
}

#[tokio::test]
async fn a_partial_publish_failure_is_recoverable_without_losing_the_first_file()
 {
    let (_temp, state, root, _) = fixture().await;
    prepare(
        &state,
        "instance",
        &root,
        vec![
            ("mods/a.jar".into(), "mods/a.jar.disabled".into()),
            ("mods/b.jar".into(), "mods/b.jar.disabled".into()),
        ],
        false,
        test_access(),
    )
    .await
    .unwrap();
    std::fs::remove_file(root.join("mods/b.jar")).unwrap();
    let failure = publish(&state, "instance", &root, test_access())
        .await
        .unwrap_err();
    assert!(root.join("mods/a.jar.disabled").exists());
    let failure =
        rollback_error(&state, "instance", &root, failure, test_access()).await;
    assert!(failure.to_string().contains("recovery requires retry"));
    assert_eq!(journal_count(&state).await, 1);
    std::fs::write(root.join("mods/b.jar"), b"b bytes").unwrap();
    recover_content_file_operations(&state).await.unwrap();
    assert_eq!(std::fs::read(root.join("mods/a.jar")).unwrap(), b"a bytes");
    assert!(!root.join("mods/a.jar.disabled").exists());
    assert_eq!(journal_count(&state).await, 0);
    state.pool.close().await;
}

#[tokio::test]
async fn committed_toggle_is_not_rolled_back_when_journal_cleanup_fails() {
    let (_temp, state, root, _) = fixture().await;
    sqlx::raw_sql("CREATE TRIGGER fail_cleanup BEFORE DELETE ON content_file_operations BEGIN SELECT RAISE(FAIL, 'cleanup failure'); END;")
        .execute(&state.pool).await.unwrap();
    let path =
        toggle_disable_project("instance", "mods/a.jar", Some(false), &state)
            .await
            .unwrap();
    assert_eq!(path, "mods/a.jar.disabled");
    assert_eq!(journal_count(&state).await, 1);
    let file = files::get_instance_file_by_relative_path(
        "instance",
        &path,
        &state.pool,
    )
    .await
    .unwrap()
    .unwrap();
    assert!(!file.enabled);
    sqlx::raw_sql("DROP TRIGGER fail_cleanup")
        .execute(&state.pool)
        .await
        .unwrap();
    recover_content_file_operations(&state).await.unwrap();
    assert!(root.join(path).exists());
    assert!(!root.join("mods/a.jar").exists());
    assert_eq!(journal_count(&state).await, 0);
    state.pool.close().await;
}

#[tokio::test]
async fn schematic_publication_recovers_source_and_revision_after_restart() {
    use crate::resources::*;
    use crate::state::instances::commands::install_schematic::{
        Publication, commit_publication,
    };
    for committed in [false, true] {
        let (_temp, state, root, _ids) = fixture().await;
        let revision =
            content_sets::get_applied_content_set("instance", &state.pool)
                .await
                .unwrap()
                .unwrap()
                .revision;
        let bytes = b"schematic payload";
        let artifact = ResourceArtifact {
            reference: SourceArtifactRef {
                release: SourceReleaseRef {
                    project: SourceProjectRef {
                        source: SourceId::new("reden").unwrap(),
                        project_id: SourceProjectId::new("example").unwrap(),
                    },
                    release_id: SourceReleaseId::new("release").unwrap(),
                },
                artifact_id: SourceArtifactId::new("example.nbt").unwrap(),
            },
            file_name: Some("example.nbt".into()),
            role: ArtifactRole::Primary,
            available: Some(true),
            integrity: ArtifactIntegrity {
                size: Some(bytes.len() as u64),
                hashes: vec![ContentHash {
                    algorithm: HashAlgorithm::Sha1,
                    value: sha1_smol::Sha1::from(bytes.as_slice()).hexdigest(),
                }],
            },
            acquisition: ArtifactAcquisition::Unavailable,
            dependencies: vec![],
        };
        let publication = Publication {
            content_set_id: "set".into(),
            relative_path: "schematics/example.nbt".into(),
            staging_path: "schematics/.axolotl-schematic-test".into(),
            artifact: artifact.clone(),
        };
        std::fs::create_dir_all(root.join("schematics")).unwrap();
        std::fs::write(root.join(&publication.staging_path), bytes).unwrap();
        prepare_schematic(&state, "instance", &root, &publication)
            .await
            .unwrap();
        std::fs::rename(
            root.join(&publication.staging_path),
            root.join(&publication.relative_path),
        )
        .unwrap();
        // Dropping here models the publication/commit crash window. The other
        // branch models a crash after commit, before journal cleanup.
        if committed {
            commit_publication(&state, "instance", &publication)
                .await
                .unwrap();
        }
        let directories = DirectoryInfo {
            settings_dir: state.directories.settings_dir.clone(),
            config_dir: state.directories.config_dir.clone(),
            app_identifier: state.directories.app_identifier.clone(),
        };
        let db = state.pool.connect_options().get_filename().to_owned();
        state.pool.close().await;
        drop(state);
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                sqlx::sqlite::SqliteConnectOptions::new()
                    .filename(db)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        let reopened =
            crate::state::test_state(directories, pool).await.unwrap();
        recover_content_file_operations(&reopened).await.unwrap();
        recover_content_file_operations(&reopened).await.unwrap();
        // Reconciliation must retain both .nbt tracking and the exact source.
        sync_content_files("instance", &reopened).await.unwrap();
        let payload: String = sqlx::query_scalar("SELECT artifact FROM resource_installed_artifacts WHERE entry_id IN (SELECT id FROM instance_content_entries WHERE file_id IN (SELECT id FROM instance_files WHERE instance_id = 'instance' AND relative_path = 'schematics/example.nbt'))")
            .fetch_one(&reopened.pool).await.unwrap();
        assert_eq!(
            serde_json::from_str::<ResourceArtifact>(&payload).unwrap(),
            artifact
        );
        assert_eq!(
            content_sets::get_applied_content_set("instance", &reopened.pool)
                .await
                .unwrap()
                .unwrap()
                .revision,
            revision + 1
        );
        assert_eq!(journal_count(&reopened).await, 0);
        assert_eq!(
            std::fs::read(root.join(&publication.relative_path)).unwrap(),
            bytes
        );
        reopened.pool.close().await;
    }
}

#[tokio::test]
async fn unpublished_schematic_journal_cleans_staging_without_importing() {
    let (_temp, state, root, _ids) = fixture().await;
    let payload = serde_json::json!({
        "root": io::canonicalize(&root).unwrap().to_string_lossy(),
        "delete": false,
        "files": [],
        "schematic": {
            "content_set_id": "set",
            "relative_path": "schematics/not-published.nbt",
            "staging_path": "schematics/.axolotl-schematic-test",
            "artifact": {
                "reference": {"release": {"project": {"source": "reden", "projectId": "example"}, "releaseId": "release"}, "artifactId": "example.nbt"},
                "fileName": "example.nbt", "role": "primary", "available": true,
                "integrity": {"size": 1, "hashes": [{"algorithm": "sha1", "value": sha1_smol::Sha1::from(b"a").hexdigest()}]},
                "acquisition": {"kind": "unavailable"}, "dependencies": []
            }
        }
    });
    std::fs::create_dir_all(root.join("schematics")).unwrap();
    std::fs::write(root.join("schematics/.axolotl-schematic-test"), b"a")
        .unwrap();
    journals::set(&state.data, "instance", &payload.to_string())
        .await
        .unwrap();
    recover_content_file_operations(&state).await.unwrap();
    assert!(!root.join("schematics/not-published.nbt").exists());
    assert!(!root.join("schematics/.axolotl-schematic-test").exists());
    assert_eq!(journal_count(&state).await, 0);
    state.pool.close().await;
}

fn test_access() -> crate::install::critical_section::WriteAccess<'static> {
    crate::install::critical_section::whitelisted_for_test(
        crate::install::critical_section::WhitelistSite::Tests,
    )
    .into()
}

/// Loss list item ⑥: the launcher exits in the middle of a file publish.
/// The journal row is the recorded publish point and the moved file stays
/// where publishing left it; the next start reconciles from the journal.
#[tokio::test]
async fn staged_publish_reconciliation() {
    let (_temp, state, root, _) = fixture().await;
    prepare(
        &state,
        "instance",
        &root,
        vec![
            ("mods/a.jar".into(), "mods/a.jar.disabled".into()),
            ("mods/b.jar".into(), "mods/b.jar.disabled".into()),
        ],
        false,
        test_access(),
    )
    .await
    .unwrap();
    // Publishing had moved the first file when the process went away.
    std::fs::rename(root.join("mods/a.jar"), root.join("mods/a.jar.disabled"))
        .unwrap();
    let directories = DirectoryInfo {
        settings_dir: state.directories.settings_dir.clone(),
        config_dir: state.directories.config_dir.clone(),
        app_identifier: state.directories.app_identifier.clone(),
    };
    let db = state.pool.connect_options().get_filename().to_owned();
    state.pool.close().await;
    drop(state);

    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(
            sqlx::sqlite::SqliteConnectOptions::new()
                .filename(db)
                .foreign_keys(true),
        )
        .await
        .unwrap();
    let reopened = crate::state::test_state(directories, pool).await.unwrap();
    assert_eq!(
        journal_count(&reopened).await,
        1,
        "the publish point survives"
    );
    assert!(
        root.join("mods/a.jar.disabled").exists(),
        "the staged file is kept"
    );

    recover_content_file_operations(&reopened).await.unwrap();
    assert_eq!(std::fs::read(root.join("mods/a.jar")).unwrap(), b"a bytes");
    assert_eq!(std::fs::read(root.join("mods/b.jar")).unwrap(), b"b bytes");
    assert!(!root.join("mods/a.jar.disabled").exists());
    assert!(!root.join("mods/b.jar.disabled").exists());
    assert_eq!(journal_count(&reopened).await, 0);
    reopened.pool.close().await;
}

#[tokio::test]
async fn future_file_journals_never_restore_or_delete_files() {
    for committed in [false, true] {
        let (_temp, state, root, _) = fixture().await;
        prepare(
            &state,
            "instance",
            &root,
            vec![("mods/a.jar".into(), "mods/a.removing".into())],
            true,
            test_access(),
        )
        .await
        .unwrap();
        publish(&state, "instance", &root, test_access())
            .await
            .unwrap();
        let (payload, _) = journals::get(&state.data, "instance")
            .await
            .unwrap()
            .unwrap();
        let mut value: serde_json::Value =
            serde_json::from_str(&payload).unwrap();
        value["schema_version"] = serde_json::json!(2);
        let payload = value.to_string();
        sqlx::query("UPDATE content_file_operations SET payload=?,committed=? WHERE instance_id='instance'").bind(&payload).bind(committed).execute(&state.pool).await.unwrap();
        assert!(recover(&state, "instance", &root).await.is_err());
        assert!(!root.join("mods/a.jar").exists());
        assert_eq!(
            tokio::fs::read(root.join("mods/a.removing")).await.unwrap(),
            b"a bytes"
        );
        assert_eq!(
            journals::get(&state.data, "instance")
                .await
                .unwrap()
                .unwrap()
                .0,
            payload
        );
    }
}

#[tokio::test]
async fn headerless_legacy_file_journals_still_restore_files() {
    let (_temp, state, root, _) = fixture().await;
    prepare(
        &state,
        "instance",
        &root,
        vec![("mods/a.jar".into(), "mods/a.jar.disabled".into())],
        false,
        test_access(),
    )
    .await
    .unwrap();
    publish(&state, "instance", &root, test_access())
        .await
        .unwrap();
    let (payload, _) = journals::get(&state.data, "instance")
        .await
        .unwrap()
        .unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&payload).unwrap();
    value.as_object_mut().unwrap().remove("schema_version");
    sqlx::query("UPDATE content_file_operations SET payload=? WHERE instance_id='instance'").bind(value.to_string()).execute(&state.pool).await.unwrap();
    recover(&state, "instance", &root).await.unwrap();
    assert_eq!(
        tokio::fs::read(root.join("mods/a.jar")).await.unwrap(),
        b"a bytes"
    );
    assert!(!root.join("mods/a.jar.disabled").exists());
    assert_eq!(journal_count(&state).await, 0);
}
