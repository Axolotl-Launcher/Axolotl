// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::*;

#[test]
fn cache_totals_include_previous_location_without_counting_shared_roots_twice()
{
    let temp = tempfile::tempdir().unwrap();
    let mut directories = DirectoryInfo {
        settings_dir: temp.path().join("settings"),
        config_dir: temp.path().join("data"),
        app_identifier: "test".into(),
    };
    for (root, size) in [
        (&directories.settings_dir, 11),
        (&directories.config_dir, 13),
    ] {
        std::fs::create_dir_all(root.join("caches")).unwrap();
        std::fs::write(root.join("caches/file"), vec![0; size]).unwrap();
    }
    assert_eq!(cache_bytes(&directories, &mut vec![]).unwrap(), 24);
    directories.config_dir = directories.settings_dir.clone();
    assert_eq!(cache_bytes(&directories, &mut vec![]).unwrap(), 11);
}

#[test]
fn missing_download_directory_preserves_database_failures_and_retained_size() {
    let temp = tempfile::tempdir().unwrap();
    let directories = DirectoryInfo {
        settings_dir: temp.path().join("settings"),
        config_dir: temp.path().join("data"),
        app_identifier: "test".into(),
    };
    std::fs::create_dir(&directories.config_dir).unwrap();
    let old_cache = directories.settings_dir.join("caches");
    std::fs::create_dir_all(&old_cache).unwrap();
    std::fs::write(old_cache.join("old-cache"), b"kept").unwrap();

    let failures = vec![String::from("Resource cache: failed to compact")];
    let result = clear_downloaded_files(
        &directories,
        &HashSet::new(),
        4,
        failures.clone(),
    )
    .unwrap();
    assert_eq!(result.removed_bytes, 0);
    assert_eq!(result.remaining_bytes, 4);
    assert_eq!(result.failures, failures);
}

#[tokio::test]
async fn resource_cache_accepts_path_aliases_but_rejects_another_file() {
    let temp = tempfile::tempdir().unwrap();
    let directories = DirectoryInfo {
        settings_dir: dunce::canonicalize(temp.path()).unwrap(),
        config_dir: temp.path().to_owned(),
        app_identifier: "test".into(),
    };
    let expected = directories.resource_cache_db();
    std::fs::create_dir_all(expected.parent().unwrap()).unwrap();
    std::fs::write(&expected, b"cache").unwrap();
    let native = fs::canonicalize(&expected).await.unwrap();
    #[cfg(windows)]
    assert_ne!(native, expected);
    verify_resource_cache(&directories, &native).await.unwrap();

    let other = temp.path().join("other.db");
    std::fs::write(&other, b"cache").unwrap();
    assert!(verify_resource_cache(&directories, &other).await.is_err());
}

#[test]
fn download_cleanup_keeps_runtime_files_and_referenced_content() {
    let temp = tempfile::tempdir().unwrap();
    let digest = "a".repeat(128);
    let orphan = "b".repeat(128);
    let files = [
        "content/modrinth/release/mod.jar".to_string(),
        "curseforge/modpacks/pack.zip".to_string(),
        "modpacks/project/pack.mrpack".to_string(),
        format!("content-store/{orphan}"),
        format!("content-store/{digest}"),
        "icons/instance.png".to_string(),
        "minecraft-natives/native.jar".to_string(),
        "resource-staging/job/file.jar".to_string(),
        "unknown/user.txt".to_string(),
        "resources/beta/resource-cache.db".to_string(),
    ];
    for file in &files {
        let path = temp.path().join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"cache").unwrap();
    }
    let root = Dir::open_ambient_dir(temp.path(), cap_std::ambient_authority())
        .unwrap();
    let mut failures = vec![];
    assert_eq!(walk(&root, "", None, &mut failures).unwrap(), 50);
    walk(&root, "", Some(&HashSet::from([digest])), &mut failures).unwrap();
    assert!(failures.is_empty());
    assert_eq!(walk(&root, "", None, &mut failures).unwrap(), 30);
    for (index, file) in files.iter().enumerate() {
        assert_eq!(temp.path().join(file).exists(), index >= 4, "{file}");
    }
}

#[tokio::test]
async fn channel_references_keep_installed_retained_and_incomplete_store_objects()
 {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    sqlx::raw_sql("CREATE TABLE install_jobs(status TEXT, state TEXT, kind TEXT NOT NULL DEFAULT 'install_existing_instance', finished INTEGER); CREATE TABLE store_blobs(digest TEXT); CREATE TABLE store_instance_files(digest TEXT); CREATE TABLE store_retained_refs(digest TEXT); CREATE TABLE store_operations(digest TEXT, state TEXT); INSERT INTO store_instance_files VALUES ('INSTALLED'); INSERT INTO store_retained_refs VALUES ('HISTORY'); INSERT INTO store_operations VALUES ('PENDING','published'), ('DONE','materialized');").execute(&pool).await.unwrap();
    let retained: HashSet<_> = retained_in_channel(&pool)
        .await
        .unwrap()
        .into_iter()
        .collect();
    assert_eq!(
        retained,
        HashSet::from(["installed".into(), "history".into(), "pending".into()])
    );
    sqlx::query("INSERT INTO install_jobs(status,state) VALUES ('waiting_for_user', '{}')")
        .execute(&pool)
        .await
        .unwrap();
    assert!(retained_in_channel(&pool).await.is_err());
    sqlx::query("UPDATE install_jobs SET status = 'failed', state = '{\"rollback\":{\"content\":{\"staging_id\":\"s\"}}}'").execute(&pool).await.unwrap();
    assert!(retained_in_channel(&pool).await.is_err());
    pool.close().await;
}

#[tokio::test]
async fn old_channels_without_a_content_store_are_supported_but_partial_schemas_are_refused()
 {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    sqlx::query("CREATE TABLE install_jobs(status TEXT, state TEXT, kind TEXT NOT NULL DEFAULT 'install_existing_instance', finished INTEGER)")
        .execute(&pool)
        .await
        .unwrap();
    assert!(retained_in_channel(&pool).await.unwrap().is_empty());
    sqlx::query("CREATE TABLE store_blobs(digest TEXT)")
        .execute(&pool)
        .await
        .unwrap();
    assert!(retained_in_channel(&pool).await.is_err());
    pool.close().await;
}

#[cfg(unix)]
#[test]
fn cleanup_does_not_follow_links_outside_cache() {
    let temp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("keep.jar"), b"keep").unwrap();
    std::os::unix::fs::symlink(outside.path(), temp.path().join("content"))
        .unwrap();
    let root = Dir::open_ambient_dir(temp.path(), cap_std::ambient_authority())
        .unwrap();
    walk(&root, "", Some(&HashSet::new()), &mut vec![]).unwrap();
    assert!(outside.path().join("keep.jar").exists());
}

#[tokio::test]
async fn cleanup_uses_attached_retention_and_preserves_future_references() {
    let temporary = tempfile::tempdir().unwrap();
    let directories = DirectoryInfo {
        settings_dir: temporary.path().into(),
        config_dir: temporary.path().join("content"),
        app_identifier: "test".into(),
    };
    let pool = crate::state::store::databases::open(temporary.path())
        .await
        .unwrap();
    let digest = "a".repeat(128);
    sqlx::query("INSERT INTO store_blobs VALUES(?,1,'ready',0,0)")
        .bind(&digest)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO store_retained_refs VALUES(?,'future-owner',0)")
        .bind(&digest)
        .execute(&pool)
        .await
        .unwrap();
    let references = retained_content(&directories, Some(&pool)).await.unwrap();
    assert!(references.contains(&digest));
    let other = tempfile::tempdir().unwrap();
    let other_pool = crate::state::store::databases::open(other.path())
        .await
        .unwrap();
    let mismatch = retained_content(&directories, Some(&other_pool))
        .await
        .unwrap_err();
    assert!(mismatch.to_string().contains("another storage directory"));
    other_pool.close().await;
    sqlx::query("INSERT INTO storage.extension_records VALUES('future','reference','v9',x'00')").execute(&pool).await.unwrap();
    assert!(retained_content(&directories, Some(&pool)).await.is_err());
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM store_blobs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 1);
}
