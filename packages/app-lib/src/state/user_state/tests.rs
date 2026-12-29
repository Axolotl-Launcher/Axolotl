// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::*;
#[test]
fn tuple_keys_do_not_confuse_delimiters_and_future_protocols_are_opaque() {
    assert_ne!(key(&["a:b", "c"]), key(&["a", "b:c"]));
    assert!(!supported(&serde_json::json!({"schemaVersion":2})));
    assert!(!supported(&serde_json::json!({"protocol":"future"})));
    assert!(supported(&serde_json::json!({"future_hint":true})));
}

fn baseline() -> content_baselines::ContentBaseline {
    content_baselines::ContentBaseline {
        captured_at: chrono::DateTime::from_timestamp(1_764_000_000, 0)
            .unwrap(),
        items: vec![content_baselines::ContentBaselineItem {
            provider: Some("modrinth".into()),
            project_id: Some("AANobbMI".into()),
            release_id: Some("rAfhHfow".into()),
            mod_id: Some("sodium".into()),
            title: "Sodium".into(),
            version: Some("0.6.0".into()),
            file_name: "sodium-0.6.0.jar".into(),
            project_type: "mod".into(),
            enabled: true,
            pack_managed: false,
        }],
    }
}

#[tokio::test]
async fn content_baselines_are_kept_per_instance_and_slot() {
    use content_baselines::{BaselineSlot, ContentBaselines};
    let root = tempfile::tempdir().unwrap();
    let persistence = Persistence::new(root.path());
    let marked = baseline();

    content_baselines::set(
        &persistence,
        "instance-a",
        BaselineSlot::Marked,
        Some(&marked),
    )
    .await
    .unwrap();

    assert_eq!(
        content_baselines::get(&persistence, "instance-a")
            .await
            .unwrap(),
        ContentBaselines {
            pre_update: None,
            marked: Some(marked),
        }
    );
    assert_eq!(
        content_baselines::get(&persistence, "instance-b")
            .await
            .unwrap(),
        ContentBaselines::default()
    );
    // Backups capture this document as a standalone authority.
    assert_eq!(
        content_baselines::domain(&persistence).document.path(),
        root.path().join(crate::state::layout::CONTENT_BASELINES)
    );
}

#[tokio::test]
async fn forgetting_an_instance_removes_its_baselines_but_keeps_newer_records()
{
    use content_baselines::{BaselineSlot, ContentBaselines};
    let root = tempfile::tempdir().unwrap();
    let persistence = Persistence::new(root.path());
    for instance in ["instance-a", "instance-b"] {
        content_baselines::set(
            &persistence,
            instance,
            BaselineSlot::PreUpdate,
            Some(&baseline()),
        )
        .await
        .unwrap();
    }
    let future = key(&["instance-a", "future"]);
    content_baselines::domain(&persistence)
        .document
        .update({
            let future = future.clone();
            move |data| {
                entries(data).insert(
                    future,
                    serde_json::json!({"instance_id":"instance-a","schema_version":2}),
                );
                Ok(())
            }
        })
        .await
        .unwrap();

    forget_instance(&persistence, "instance-a").await;

    assert_eq!(
        content_baselines::get(&persistence, "instance-a")
            .await
            .unwrap(),
        ContentBaselines::default()
    );
    assert!(
        content_baselines::get(&persistence, "instance-b")
            .await
            .unwrap()
            .pre_update
            .is_some()
    );
    let data = content_baselines::domain(&persistence)
        .read()
        .await
        .unwrap();
    assert_eq!(data["entries"][&future]["schema_version"], 2);
}
