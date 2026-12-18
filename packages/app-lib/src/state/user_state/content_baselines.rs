//! Content lists recorded per instance so later changes can be compared.
use super::{Domain, ensure_supported, entries, key, supported, validate};
use crate::state::persistence::{Persistence, status::Availability};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// The two baselines an instance can hold.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BaselineSlot {
    /// Recorded automatically before a content or modpack update is queued.
    PreUpdate,
    /// Recorded when the user marks the current content as a baseline.
    Marked,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ContentBaselineItem {
    pub provider: Option<String>,
    pub project_id: Option<String>,
    pub release_id: Option<String>,
    /// Mod identifier parsed from the file's own metadata.
    pub mod_id: Option<String>,
    pub title: String,
    pub version: Option<String>,
    pub file_name: String,
    pub project_type: String,
    pub enabled: bool,
    pub pack_managed: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ContentBaseline {
    pub captured_at: DateTime<Utc>,
    pub items: Vec<ContentBaselineItem>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct ContentBaselines {
    pub pre_update: Option<ContentBaseline>,
    pub marked: Option<ContentBaseline>,
}

pub(crate) fn domain(persistence: &Persistence) -> Domain {
    Domain::new(
        persistence,
        "content-baselines",
        "axolotl-content-baselines",
    )
}

/// Unlike the imported user-state domains, this document is created by its
/// first write, so a missing document reads as holding no baselines.
async fn read_entries(
    persistence: &Persistence,
) -> crate::Result<Map<String, Value>> {
    let domain = domain(persistence);
    if domain.document.read().await?.availability == Availability::Missing {
        return Ok(Map::new());
    }
    let mut data = domain.read().await?;
    Ok(std::mem::take(entries(&mut data)))
}

async fn update_entries<F>(
    persistence: &Persistence,
    change: F,
) -> crate::Result<()>
where
    F: FnOnce(&mut Map<String, Value>) -> crate::Result<()> + Send + 'static,
{
    domain(persistence)
        .document
        .update(move |data| {
            if data.is_empty() {
                data.insert("entries".into(), json!({}));
            }
            validate(data)?;
            change(entries(data))
        })
        .await?;
    Ok(())
}

pub(super) fn decode(
    raw: &Value,
) -> Option<(String, BaselineSlot, ContentBaseline)> {
    if !supported(raw) {
        return None;
    }
    Some((
        raw.get("instance_id")?.as_str()?.into(),
        serde_json::from_value(raw.get("slot")?.clone()).ok()?,
        serde_json::from_value(raw.clone()).ok()?,
    ))
}

fn record_key(instance_id: &str, slot: BaselineSlot) -> String {
    let slot = match slot {
        BaselineSlot::PreUpdate => "pre_update",
        BaselineSlot::Marked => "marked",
    };
    key(&[instance_id, slot])
}

pub(crate) async fn get(
    persistence: &Persistence,
    instance_id: &str,
) -> crate::Result<ContentBaselines> {
    let mut baselines = ContentBaselines::default();
    for (instance, slot, baseline) in
        read_entries(persistence).await?.values().filter_map(decode)
    {
        if instance != instance_id {
            continue;
        }
        match slot {
            BaselineSlot::PreUpdate => baselines.pre_update = Some(baseline),
            BaselineSlot::Marked => baselines.marked = Some(baseline),
        }
    }
    Ok(baselines)
}

/// Removes the baselines of a deleted instance. Records in a newer format are
/// preserved because they cannot be attributed safely.
pub(crate) async fn forget(
    persistence: &Persistence,
    instance_id: &str,
) -> crate::Result<()> {
    if domain(persistence).document.read().await?.availability
        == Availability::Missing
    {
        return Ok(());
    }
    let instance_id = instance_id.to_owned();
    update_entries(persistence, move |entries| {
        entries.retain(|_, raw| {
            decode(raw).is_none_or(|(instance, _, _)| instance != instance_id)
        });
        Ok(())
    })
    .await
}

pub(crate) async fn set(
    persistence: &Persistence,
    instance_id: &str,
    slot: BaselineSlot,
    baseline: Option<&ContentBaseline>,
) -> crate::Result<()> {
    let id = record_key(instance_id, slot);
    let raw = baseline
        .map(|baseline| -> crate::Result<Value> {
            let mut raw = serde_json::to_value(baseline)?;
            raw["instance_id"] = json!(instance_id);
            raw["slot"] = serde_json::to_value(slot)?;
            Ok(raw)
        })
        .transpose()?;
    update_entries(persistence, move |entries| {
        if let Some(existing) = entries.get(&id) {
            ensure_supported(existing)?;
        }
        match raw {
            Some(raw) => {
                entries.insert(id, raw);
            }
            None => {
                entries.remove(&id);
            }
        }
        Ok(())
    })
    .await
}
