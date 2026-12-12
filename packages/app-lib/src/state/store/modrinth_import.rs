// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use std::path::{Path, PathBuf};

use sqlx::SqliteConnection;

/// Read-only adapter for the source launcher's database.
pub(crate) struct ModrinthImport {
    connection: SqliteConnection,
    instances_schema: bool,
    pub(crate) config_dir: PathBuf,
}

#[derive(sqlx::FromRow)]
pub(crate) struct Profile {
    pub(crate) name: String,
    pub(crate) game_version: String,
    pub(crate) loader: String,
    pub(crate) loader_version: Option<String>,
    pub(crate) icon_path: Option<String>,
}

impl ModrinthImport {
    pub(crate) async fn open(base: &Path) -> crate::Result<Self> {
        let base = dunce::simplified(&tokio::fs::canonicalize(base).await?)
            .to_path_buf();
        let mut connection =
            crate::state::db_backup::open_read_only_db(&base.join("app.db"))
                .await?;
        let custom_dir: Option<String> =
            sqlx::query_scalar("SELECT custom_dir FROM settings WHERE id = 0")
                .fetch_optional(&mut connection)
                .await?
                .flatten();
        let instances_schema: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'instances')",
        )
        .fetch_one(&mut connection)
        .await?;
        let config_dir = custom_dir
            .filter(|path| !path.is_empty())
            .map_or_else(|| base.clone(), |path| base.join(path));
        Ok(Self {
            connection,
            instances_schema,
            config_dir,
        })
    }

    pub(crate) async fn profiles(
        &mut self,
    ) -> crate::Result<Vec<(String, String)>> {
        Ok(sqlx::query_as(if self.instances_schema {
            "SELECT path, name FROM instances ORDER BY name COLLATE NOCASE, path"
        } else {
            "SELECT path, name FROM profiles ORDER BY name COLLATE NOCASE, path"
        })
        .fetch_all(&mut self.connection)
        .await?)
    }

    pub(crate) async fn profile(
        &mut self,
        key: &str,
    ) -> crate::Result<Option<Profile>> {
        Ok(sqlx::query_as(if self.instances_schema {
            "SELECT i.name, s.game_version, s.loader, s.loader_version, i.icon_path \
             FROM instances i JOIN instance_content_sets s \
             ON s.id = i.applied_content_set_id WHERE i.path = ?"
        } else {
            "SELECT name, game_version, mod_loader AS loader, \
             mod_loader_version AS loader_version, icon_path FROM profiles WHERE path = ?"
        })
        .bind(key)
        .fetch_optional(&mut self.connection)
        .await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::pack::import::{
        ImportLauncherType, get_importable_instances, modrinth_app,
    };
    use crate::state::ModLoader;
    use sqlx::{Connection, sqlite::SqliteConnectOptions};

    #[tokio::test]
    async fn discovers_and_resolves_profiles_from_both_source_schemas() {
        for current_schema in [false, true] {
            let temp = tempfile::tempdir().unwrap();
            let base = temp.path().join("ModrinthApp");
            let data = temp.path().join("Custom Modrinth Directory");
            let selected = data.join("profiles/fabric-world");
            let different = data.join("profiles/other-world");
            std::fs::create_dir_all(&base).unwrap();
            std::fs::create_dir_all(&selected).unwrap();
            std::fs::create_dir_all(&different).unwrap();
            std::fs::create_dir_all(data.join("meta/assets")).unwrap();
            std::fs::create_dir_all(data.join("meta/libraries")).unwrap();
            let mut db = SqliteConnection::connect_with(
                &SqliteConnectOptions::new()
                    .filename(base.join("app.db"))
                    .create_if_missing(true),
            )
            .await
            .unwrap();
            sqlx::query("CREATE TABLE settings(id INTEGER PRIMARY KEY, custom_dir TEXT)")
                .execute(&mut db)
                .await
                .unwrap();
            sqlx::query("INSERT INTO settings VALUES (0, ?)")
                .bind(data.to_str().unwrap())
                .execute(&mut db)
                .await
                .unwrap();
            let fixture = if current_schema {
                "CREATE TABLE instances(path TEXT PRIMARY KEY, name TEXT, applied_content_set_id TEXT, icon_path TEXT);
                 CREATE TABLE instance_content_sets(id TEXT PRIMARY KEY, game_version TEXT, loader TEXT, loader_version TEXT);
                 INSERT INTO instance_content_sets VALUES ('fabric', '1.21.1', 'fabric', '0.16.9'), ('vanilla', '1.20.1', 'vanilla', NULL);
                 INSERT INTO instances VALUES ('fabric-world', 'Shared name', 'fabric', NULL), ('other-world', 'Shared name', 'vanilla', NULL), ('missing-world', 'Missing', 'vanilla', NULL);"
            } else {
                "CREATE TABLE profiles(path TEXT PRIMARY KEY, name TEXT, game_version TEXT, mod_loader TEXT, mod_loader_version TEXT, icon_path TEXT);
                 INSERT INTO profiles VALUES ('fabric-world', 'Shared name', '1.21.1', 'fabric', '0.16.9', NULL), ('other-world', 'Shared name', '1.20.1', 'vanilla', NULL, NULL), ('missing-world', 'Missing', '1.20.1', 'vanilla', NULL, NULL);"
            };
            sqlx::raw_sql(fixture).execute(&mut db).await.unwrap();
            db.close().await.unwrap();

            let scan = get_importable_instances(
                ImportLauncherType::ModrinthApp,
                base.clone(),
            )
            .await
            .unwrap();
            assert_eq!(scan.len(), 2);
            assert_eq!(scan[0].source_key.as_deref(), Some("fabric-world"));
            assert_eq!(scan[0].name, scan[1].name);
            assert_eq!(
                std::fs::canonicalize(&scan[0].path).unwrap(),
                std::fs::canonicalize(&selected).unwrap(),
            );
            for path in
                [Some(scan[0].path.as_str()), Some("fabric-world"), None]
            {
                let profile =
                    modrinth_app::resolve_profile(&base, "fabric-world", path)
                        .await
                        .unwrap();
                assert_eq!(profile.game_version, "1.21.1");
                assert_eq!(profile.loader, ModLoader::Fabric);
                assert_eq!(profile.loader_version.as_deref(), Some("0.16.9"));
                assert_eq!(
                    profile.runtime_source().unwrap().root,
                    data.join("meta")
                );
            }
            assert!(
                modrinth_app::resolve_profile(
                    &base,
                    "fabric-world",
                    different.to_str()
                )
                .await
                .is_err()
            );
            assert!(
                modrinth_app::resolve_profile(&base, "missing-world", None)
                    .await
                    .is_err()
            );
        }
    }
}
