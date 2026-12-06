// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::model::{
    InstallJobKind, InstallJobSnapshot, InstallJobState, InstallJobStatus,
};
use crate::state::store::content_update_jobs::{
    ContentUpdateJobRecord, ContentUpdateJobs,
};
use crate::state::store::install_jobs::{
    InstallJobBlocker, InstallJobRecord as StoredJob, InstallJobScope,
    InstallJobs, JobFinish,
};
use crate::state::store::{Atom, Collection as _, atom, names_a_missing_row};
use crate::state::{InstanceInstallStage, State};
use chrono::{DateTime, TimeZone, Utc};
use uuid::Uuid;

tokio::task_local! {
    static INITIALIZING_JOB: Uuid;
}

pub(crate) async fn initializing_job<F: std::future::Future>(
    job_id: Uuid,
    work: F,
) -> F::Output {
    INITIALIZING_JOB.scope(job_id, work).await
}

/// Publish the new target and its cleanup intent in the instance transaction.
pub(crate) async fn attach_initial_instance(
    instance: &crate::state::Instance,
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
) -> crate::Result<()> {
    let Ok(job_id) = INITIALIZING_JOB.try_with(|id| *id) else {
        return Ok(());
    };
    let key = job_id.to_string();
    let mut row = InstallJobs::read(tx, &key).await?.ok_or_else(|| {
        crate::ErrorKind::InputError(
            "Install initialization job disappeared".into(),
        )
    })?;
    if row.status != InstallJobStatus::Queued.as_str() {
        return Err(crate::ErrorKind::InputError(
            "Install initialization was canceled".into(),
        )
        .into());
    }
    let mut state: InstallJobState = serde_json::from_str(&row.state)?;
    if !matches!(
        state.cleanup,
        super::model::InstallCleanup::DeleteNewInstance { instance_id: None }
    ) {
        return Err(crate::ErrorKind::InputError(
            "Install initialization already has a target".into(),
        )
        .into());
    }
    state.target = super::model::InstallTarget::NewInstance {
        instance_id: Some(instance.id.clone()),
    };
    state.cleanup = super::model::InstallCleanup::DeleteNewInstance {
        instance_id: Some(instance.id.clone()),
    };
    state.display = Some(super::model::InstallJobDisplay {
        title: instance.name.clone(),
        icon: instance.icon_path.clone(),
    });
    row.instance_id = Some(instance.id.clone());
    row.state = serde_json::to_string(&state)?;
    row.modified = Utc::now().timestamp();
    InstallJobs::write(tx, &key, Some(&row)).await
}

fn same_execution(
    stored: &str,
    incoming: &InstallJobState,
) -> crate::Result<bool> {
    fn queued(state: &InstallJobState) -> Option<chrono::DateTime<Utc>> {
        state.events.iter().rev().find_map(|event| {
            matches!(
                event.kind,
                super::model::InstallJobEventKind::JobQueued { .. }
            )
            .then_some(event.at)
        })
    }
    let stored: InstallJobState = serde_json::from_str(stored)?;
    Ok(queued(&stored) == queued(incoming))
}

#[derive(Clone, Debug)]
pub struct InstallJobRecord {
    pub id: Uuid,
    pub instance_id: Option<String>,
    pub kind: InstallJobKind,
    pub status: InstallJobStatus,
    pub state: InstallJobState,
    pub created: DateTime<Utc>,
    pub modified: DateTime<Utc>,
    pub finished: Option<DateTime<Utc>>,
    pub dismissed: bool,
}

impl InstallJobRecord {
    pub fn snapshot(&self) -> InstallJobSnapshot {
        let summary = self.state.download_summary();
        let items = self.state.download_items();
        let recorded_instance_id = instance_id(&self.state);
        let instance_deleted = self.state.instance_deleted()
            || (self.status == InstallJobStatus::Succeeded
                && self.instance_id.is_none()
                && recorded_instance_id.is_some());
        InstallJobSnapshot {
            job_id: self.id,
            instance_id: self.instance_id.clone().or(recorded_instance_id),
            source_instance_id: self.state.source_instance_id(),
            instance_deleted,
            kind: self.kind,
            status: self.status,
            execution_mode: self.state.execution_mode(self.status),
            provider: self.state.provider(),
            target: self.state.target.clone(),
            phase: self.state.progress.phase,
            progress: self.state.progress.progress.clone(),
            details: self.state.progress.details.clone(),
            parallel: self.state.progress.parallel.clone(),
            display: self.state.display.clone(),
            resource_names: self.state.resource_names.clone(),
            error: self.state.error.clone(),
            rollback_error: self.state.rollback_error.clone(),
            pause_reason: self.state.pause_reason.clone(),
            upgrade_result: self.state.upgrade_result.clone(),
            content_change: self.state.content_change(),
            created: self.created,
            modified: self.modified,
            finished: self.finished,
            summary,
            items,
        }
    }
}

pub async fn insert(
    id: Uuid,
    state: &InstallJobState,
    status: InstallJobStatus,
    app_state: &State,
) -> crate::Result<InstallJobRecord> {
    insert_with_content_plan(id, state, status, None, app_state).await
}

pub(crate) async fn insert_with_content_plan(
    id: Uuid,
    state: &InstallJobState,
    status: InstallJobStatus,
    plan_id: Option<&str>,
    app_state: &State,
) -> crate::Result<InstallJobRecord> {
    let now = Utc::now().timestamp();
    let key = id.to_string();
    let row = StoredJob {
        instance_id: instance_id(state),
        kind: state.request.kind().as_str().to_string(),
        status: status.as_str().to_string(),
        state: serde_json::to_string(state)?,
        created: now,
        modified: now,
        finished: None,
        dismissed: false,
    };

    let mut unit = atom(&app_state.data).await?;
    write_job(&mut unit, &key, row).await?;
    if let Some(plan_id) = plan_id {
        let link = ContentUpdateJobRecord {
            job_id: Some(key.clone()),
        };
        ContentUpdateJobs::atom_set(
            &mut unit,
            &plan_id.to_string(),
            Some(&link),
        )
        .await?;
    }
    unit.commit().await?;

    get(id, app_state).await?.ok_or_else(|| {
        crate::ErrorKind::OtherError(format!(
            "Install job {id} was not inserted"
        ))
        .into()
    })
}

pub async fn get(
    id: Uuid,
    app_state: &State,
) -> crate::Result<Option<InstallJobRecord>> {
    let key = id.to_string();
    let row = InstallJobs::snapshot(&app_state.data, Some(&key), None, true)
        .await?
        .into_iter()
        .next()
        .map(|(_, row)| row);
    row.map(|row| row_to_record(&key, row)).transpose()
}

/// Whether the instance still has a job that occupies it, read inside the
/// caller's transaction so the answer cannot go stale before its write lands.
pub(crate) async fn has_unfinished_job_in_transaction(
    instance_id: &str,
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
) -> crate::Result<bool> {
    let statuses = InstallJobStatus::unfinished();
    InstallJobs::unfinished_in(&mut **tx, instance_id, &statuses).await
}

pub(crate) async fn resource_operation_blocker(
    instance_id: &str,
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
) -> crate::Result<Option<InstallJobBlocker>> {
    InstallJobs::blocker_in(
        &mut **tx,
        instance_id,
        &InstallJobStatus::unfinished(),
    )
    .await
}

/// Whether any job still occupies an instance, or still holds a rollback.
pub(crate) async fn has_any_unfinished_job(
    pool: &sqlx::SqlitePool,
) -> crate::Result<bool> {
    let statuses = InstallJobStatus::unfinished();
    InstallJobs::snapshot_unfinished_or_rollback(
        &crate::state::store::Handle::new(pool.clone()),
        &statuses,
    )
    .await
}

pub async fn list(
    include_finished: bool,
    app_state: &State,
) -> crate::Result<Vec<InstallJobRecord>> {
    let statuses: Vec<_> = InstallJobStatus::ALL
        .into_iter()
        .filter(|status| !status.is_resolved())
        .map(InstallJobStatus::as_str)
        .collect();
    let rows = InstallJobs::snapshot(
        &app_state.data,
        None,
        (!include_finished).then_some(statuses.as_slice()),
        false,
    )
    .await?;
    let mut rows: Vec<_> =
        rows.into_iter().filter(|(_, row)| !row.dismissed).collect();
    rows.sort_unstable_by_key(|(_, row)| row.created);

    records(rows)
}

pub async fn list_interrupted_candidates(
    app_state: &State,
) -> crate::Result<Vec<InstallJobRecord>> {
    let statuses = [
        InstallJobStatus::Queued,
        InstallJobStatus::Running,
        InstallJobStatus::Canceling,
    ]
    .map(InstallJobStatus::as_str);
    let rows =
        InstallJobs::snapshot(&app_state.data, None, Some(&statuses), false)
            .await?;
    records(rows)
}

pub(super) async fn read_interrupted_publication(
    selected: &crate::state::store::recovery_documents::SelectedRecord,
) -> crate::Result<Option<InstallJobRecord>> {
    let row: StoredJob = selected.decode().await?;
    if !matches!(row.status.as_str(), "queued" | "running" | "canceling") {
        return Ok(None);
    }
    Ok(Some(row_to_record(&selected.key, row)?))
}

pub async fn update_state(
    id: Uuid,
    state: &InstallJobState,
    app_state: &State,
) -> crate::Result<InstallJobRecord> {
    // Bounded like every other install database writer: on timeout the write
    // is abandoned before its unit opens, so the row keeps its last commit.
    let _db_permit = app_state.acquire_install_db_permit().await?;
    let json = serde_json::to_string(state)?;
    let key = id.to_string();
    let modified = Utc::now().timestamp();

    let mut unit = atom(&app_state.data).await?;
    if let Some(mut row) = InstallJobs::atom_get(&mut unit, &key).await? {
        if !same_execution(&row.state, state)? {
            drop(unit);
            return get_required(id, app_state).await;
        }
        row.instance_id = instance_id(state);
        row.state = json;
        row.modified = modified;
        write_job(&mut unit, &key, row).await?;
    }
    unit.commit().await?;

    get_required(id, app_state).await
}

/// Persists a recoverable runtime checkpoint without reopening a terminal or
/// paused job. The status predicate makes a delayed checkpoint harmless when
/// job finalization wins the database semaphore first.
pub async fn checkpoint_running_state(
    id: Uuid,
    state: &InstallJobState,
    app_state: &State,
) -> crate::Result<Option<InstallJobRecord>> {
    // Bounded like every other install database writer: on timeout the write
    // is abandoned before its unit opens, so the row keeps its last commit.
    let _db_permit = app_state.acquire_install_db_permit().await?;
    let json = serde_json::to_string(state)?;
    let key = id.to_string();
    let modified = Utc::now().timestamp();

    let mut unit = atom(&app_state.data).await?;
    let Some(mut row) = InstallJobs::atom_get(&mut unit, &key).await? else {
        return Ok(None);
    };
    if row.status.as_str() != InstallJobStatus::Running.as_str()
        || !same_execution(&row.state, state)?
    {
        return Ok(None);
    }
    row.instance_id = instance_id(state);
    row.state = json;
    row.modified = modified;
    write_job(&mut unit, &key, row).await?;
    unit.commit().await?;

    Ok(Some(get_required(id, app_state).await?))
}

fn serialize_status_state(
    id: Uuid,
    status: InstallJobStatus,
    state: &InstallJobState,
) -> crate::Result<String> {
    if status.is_finished() || status == InstallJobStatus::WaitingForUser {
        let diagnostics = crate::util::download::telemetry::export_snapshot(
            Some(&id.to_string()),
        );
        if diagnostics.enabled && !diagnostics.files.is_empty() {
            let mut saved = state.clone();
            saved.download_diagnostics = Some(diagnostics);
            return Ok(serde_json::to_string(&saved)?);
        }
    }
    Ok(serde_json::to_string(state)?)
}

pub async fn update_status(
    id: Uuid,
    status: InstallJobStatus,
    state: &InstallJobState,
    app_state: &State,
) -> crate::Result<InstallJobRecord> {
    // Bounded like every other install database writer: on timeout the write
    // is abandoned before its unit opens, so the row keeps its last commit.
    let _db_permit = app_state.acquire_install_db_permit().await?;
    let now = Utc::now();
    let finished = status.is_finished().then_some(now.timestamp());
    let json = serialize_status_state(id, status, state)?;
    let key = id.to_string();
    let modified = now.timestamp();

    let mut unit = atom(&app_state.data).await?;
    if let Some(mut row) = InstallJobs::atom_get(&mut unit, &key).await? {
        row.instance_id = instance_id(state);
        row.status = status.as_str().to_string();
        row.state = json;
        row.modified = modified;
        row.finished = finished;
        write_job(&mut unit, &key, row).await?;
    }
    unit.commit().await?;
    if status.is_finished() {
        if let Err(error) = crate::state::store::operations_db::archive(
            &app_state.directories.settings_dir,
            &key,
            instance_id(state).as_deref(),
            state.request.kind().as_str(),
            status.as_str(),
            modified,
            finished,
            &serialize_status_state(id, status, state)?,
        )
        .await
        {
            tracing::warn!(%error,"Optional task history unavailable; operation remains durable");
        }
    }

    get_required(id, app_state).await
}

pub async fn update_status_if(
    id: Uuid,
    expected: InstallJobStatus,
    status: InstallJobStatus,
    state: &InstallJobState,
    app_state: &State,
) -> crate::Result<Option<InstallJobRecord>> {
    // Bounded like every other install database writer: on timeout the write
    // is abandoned before its unit opens, so the row keeps its last commit.
    let _db_permit = app_state.acquire_install_db_permit().await?;
    let now = Utc::now();
    let finished = status.is_finished().then_some(now.timestamp());
    let json = serialize_status_state(id, status, state)?;
    let key = id.to_string();
    let modified = now.timestamp();

    let mut unit = atom(&app_state.data).await?;
    let updated = compare_and_swap_status(
        &mut unit,
        &key,
        expected,
        status,
        instance_id(state),
        &json,
        modified,
        finished,
    )
    .await?;
    if !updated {
        return Ok(None);
    }
    unit.commit().await?;

    Ok(Some(get_required(id, app_state).await?))
}

/// Not on the collections yet: it writes the instance's install stage and the
/// upgrade notice in the job row's transaction, and both of those writers take
/// a pool.
pub async fn complete_running_job(
    id: Uuid,
    state: &InstallJobState,
    app_state: &State,
) -> crate::Result<Option<InstallJobRecord>> {
    let now = Utc::now();
    let modified = now.timestamp();
    let json = serialize_status_state(id, InstallJobStatus::Succeeded, state)?;
    let id_value = id.to_string();
    let instance_id = instance_id(state);
    let completes_instance_install_stage =
        state.request.completes_instance_install_stage();
    let resource_committed = crate::resources::plans::frozen_request_completed(
        &state.request,
        &app_state.data,
    )
    .await?
        || (matches!(
            state.request,
            super::model::InstallRequest::ExportResource { .. }
        ) && state.events.iter().any(|e| {
            matches!(
                e.kind,
                super::model::InstallJobEventKind::JobSucceeded { .. }
            )
        }));
    let (mut transaction, transaction_diagnostics) =
        crate::state::store::lock_diagnostics::begin(
            &app_state.pool,
            "BEGIN IMMEDIATE",
        )
        .await?;

    if completes_instance_install_stage
        && let Some(instance_id) = instance_id.as_deref()
    {
        let reached = crate::state::instances::adapters::sqlite::instance_rows::set_install_stage_in_transaction(
            instance_id,
            InstanceInstallStage::Installed,
            modified,
            &mut transaction,
        )
        .await?;
        if reached != 1 {
            return Err(crate::ErrorKind::InputError(format!(
                "Install target instance {instance_id} no longer exists"
            ))
            .into());
        }
    }

    let reached = InstallJobs::finish_in(
        &mut transaction,
        &JobFinish {
            key: &id_value,
            instance_id: instance_id.as_deref(),
            status: InstallJobStatus::Succeeded.as_str(),
            state: &json,
            modified,
            finished: now.timestamp(),
            running_status: InstallJobStatus::Running.as_str(),
            canceling_status: InstallJobStatus::Canceling.as_str(),
            accept_canceling: resource_committed,
        },
    )
    .await?;

    if reached != 1 {
        transaction_diagnostics
            .observe("rollback_wait", transaction.rollback())
            .await?;
        transaction_diagnostics.complete("rolled_back");
        return Ok(None);
    }
    if let super::model::InstallRequest::UpgradeUnmanagedInstance {
        execution,
        ..
    } = &state.request
        && let Some(upgrade_result) = state.upgrade_result.as_ref()
        && let Some(target_environment) =
            upgrade_result.target_environment.as_ref()
    {
        let notice = crate::state::InstancePostUpgradeNotice {
            instance_id: upgrade_result.target_instance_id.clone(),
            upgrade_job_id: id_value.clone(),
            target_game_version: target_environment.game_version.clone(),
            consecutive_clean_launches: 0,
            warnings: crate::state::instances::commands::post_upgrade_warnings_from_result(
                upgrade_result,
                execution,
            ),
        };
        tracing::debug!(
            target_instance_id = %notice.instance_id,
            upgrade_job_id = %notice.upgrade_job_id,
            target_game_version = %notice.target_game_version,
            structured_compatibility_warning_count = upgrade_result.compatibility_warning_details.len(),
            post_upgrade_warning_count = notice.warnings.len(),
            "Persisting completed unmanaged upgrade notice"
        );
        crate::state::instances::commands::replace_instance_post_upgrade_notice_on_connection(
            &notice,
            &mut transaction,
        )
        .await?;
    }
    transaction_diagnostics
        .observe("commit_wait", transaction.commit())
        .await?;
    transaction_diagnostics.complete("committed");
    if let Err(error) = crate::state::store::operations_db::archive(
        &app_state.directories.settings_dir,
        &id_value,
        instance_id.as_deref(),
        state.request.kind().as_str(),
        InstallJobStatus::Succeeded.as_str(),
        now.timestamp(),
        Some(now.timestamp()),
        &json,
    )
    .await
    {
        tracing::warn!(%error,"Optional task history unavailable; completed installation retained");
    }

    if completes_instance_install_stage
        && let Some(instance_id) = instance_id.as_deref()
        && let Err(error) =
            crate::api::instance::synced_options::reconcile_instance_after_pack_update_with_state(
                instance_id,
                app_state,
            )
            .await
    {
        tracing::warn!(
            %instance_id,
            %error,
            "Instance installation completed, but its enabled synchronized options could not be applied"
        );
    }

    Ok(Some(get_required(id, app_state).await?))
}

pub async fn dismiss(id: Uuid, app_state: &State) -> crate::Result<()> {
    let key = id.to_string();
    let modified = Utc::now().timestamp();

    let mut unit = atom(&app_state.data).await?;
    if let Some(mut row) = InstallJobs::atom_get(&mut unit, &key).await? {
        row.dismissed = true;
        row.modified = modified;
        InstallJobs::atom_set(&mut unit, &key, Some(&row)).await?;
    }
    unit.commit().await
}

pub async fn clear_finished(app_state: &State) -> crate::Result<u64> {
    let modified = Utc::now().timestamp();
    let mut cleared = 0u64;

    let mut unit = atom(&app_state.data).await?;
    for status in [
        InstallJobStatus::Succeeded,
        InstallJobStatus::Failed,
        InstallJobStatus::Interrupted,
        InstallJobStatus::Canceled,
    ] {
        let scope = InstallJobScope::Status(status.as_str().to_string());
        let finished = InstallJobs::atom_get_scoped(&mut unit, &scope).await?;
        for (key, mut row) in finished {
            if row.dismissed {
                continue;
            }
            row.dismissed = true;
            row.modified = modified;
            InstallJobs::atom_set(&mut unit, &key, Some(&row)).await?;
            cleared += 1;
        }
    }
    unit.commit().await?;

    Ok(cleared)
}

pub async fn mark_instance_deleted(
    instance_id: &str,
    app_state: &State,
) -> crate::Result<Vec<InstallJobRecord>> {
    let mut updated = Vec::new();
    let scope = InstallJobScope::Instance(instance_id.to_string());
    for (key, row) in InstallJobs::get_scoped(&app_state.data, &scope).await? {
        if row.dismissed {
            continue;
        }
        let mut record = row_to_record(&key, row)?;
        if record.state.instance_deleted() {
            updated.push(record);
            continue;
        }
        record.state.record_event(
            super::model::InstallJobEventKind::TargetInstanceDeleted {
                instance_id: instance_id.to_string(),
            },
        );
        updated.push(update_state(record.id, &record.state, app_state).await?);
    }
    Ok(updated)
}

pub async fn get_required(
    id: Uuid,
    app_state: &State,
) -> crate::Result<InstallJobRecord> {
    get(id, app_state).await?.ok_or_else(|| {
        crate::ErrorKind::InputError(format!("Unknown install job {id}")).into()
    })
}

fn records(
    rows: Vec<(String, StoredJob)>,
) -> crate::Result<Vec<InstallJobRecord>> {
    Ok(rows.into_iter().filter_map(|(id, row)| {
        match row_to_record(&id, row) {
            Ok(record) => Some(record),
            Err(error) => { tracing::warn!(job_id = %id, %error, "Unsupported install job preserved and omitted from this build"); None }
        }
    }).collect())
}

async fn compare_and_swap_status(
    unit: &mut Atom,
    key: &str,
    expected: InstallJobStatus,
    status: InstallJobStatus,
    mut instance_id: Option<String>,
    state_json: &str,
    modified: i64,
    finished: Option<i64>,
) -> crate::Result<bool> {
    let stored = InstallJobs::atom_get(unit, &key.to_string()).await?;
    let Some(mut row) = stored else {
        return Ok(false);
    };
    if row.status.as_str() != expected.as_str() {
        return Ok(false);
    }
    let mut state_json = state_json.to_string();
    if expected == InstallJobStatus::Queued {
        let durable: InstallJobState = serde_json::from_str(&row.state)?;
        let mut incoming: InstallJobState = serde_json::from_str(&state_json)?;
        if matches!(
            incoming.target,
            super::model::InstallTarget::NewInstance { instance_id: None }
        ) && matches!(
            durable.cleanup,
            super::model::InstallCleanup::DeleteNewInstance {
                instance_id: Some(_)
            }
        ) && !durable.instance_deleted()
        {
            // A cancel checkpoint may have read the queue before creation
            // committed. It must not erase the atomically bound cleanup target.
            incoming.target = durable.target;
            incoming.cleanup = durable.cleanup;
            incoming.display = durable.display;
            instance_id = row.instance_id.clone();
            state_json = serde_json::to_string(&incoming)?;
        }
    }
    row.instance_id = instance_id;
    row.status = status.as_str().to_string();
    row.state = state_json;
    row.modified = modified;
    row.finished = finished;
    write_job(unit, key, row).await?;
    Ok(true)
}

/// Writes `row` back under `key`, dropping its instance reference when the
/// database refuses it: the statement this replaced stored a job's instance
/// only while that instance still existed.
/// Writes the job, dropping the instance it names only when the table refused
/// that reference: the instance may have been deleted while the install ran, and
/// the job is still worth keeping without it.
async fn write_job(
    unit: &mut Atom,
    key: &str,
    mut row: StoredJob,
) -> crate::Result<()> {
    let key = key.to_string();
    match InstallJobs::atom_set(unit, &key, Some(&row)).await {
        Ok(()) => Ok(()),
        Err(error)
            if row.instance_id.is_some() && names_a_missing_row(&error) =>
        {
            row.instance_id = None;
            InstallJobs::atom_set(unit, &key, Some(&row)).await
        }
        Err(error) => Err(error),
    }
}

fn row_to_record(id: &str, row: StoredJob) -> crate::Result<InstallJobRecord> {
    if InstallJobKind::from_stored_str(&row.kind).as_str() != row.kind
        || InstallJobStatus::from_stored_str(&row.status).as_str() != row.status
    {
        return Err(crate::ErrorKind::InputError(format!(
            "Install job {id} uses an unsupported persistent format"
        ))
        .into());
    }
    let payload: serde_json::Value = serde_json::from_str(&row.state)?;
    if payload
        .get("schema_version")
        .and_then(serde_json::Value::as_u64)
        != Some(1)
        || payload
            .get("_format")
            .is_some_and(|format| format != "install-v1")
    {
        return Err(crate::ErrorKind::InputError(format!(
            "Install job {id} uses an unsupported payload format"
        ))
        .into());
    }
    Ok(InstallJobRecord {
        id: Uuid::parse_str(id).map_err(|err| {
            crate::ErrorKind::InputError(format!(
                "Invalid install job id {id}: {err}"
            ))
        })?,
        instance_id: row.instance_id,
        kind: InstallJobKind::from_stored_str(&row.kind),
        status: InstallJobStatus::from_stored_str(&row.status),
        state: serde_json::from_str(&row.state)?,
        created: timestamp(row.created),
        modified: timestamp(row.modified),
        finished: row.finished.and_then(optional_timestamp),
        dismissed: row.dismissed,
    })
}

fn instance_id(state: &InstallJobState) -> Option<String> {
    match &state.target {
        super::model::InstallTarget::NewInstance { instance_id } => {
            instance_id.clone()
        }
        super::model::InstallTarget::ExistingInstance { instance_id } => {
            Some(instance_id.clone())
        }
    }
}

fn timestamp(value: i64) -> DateTime<Utc> {
    Utc.timestamp_opt(value, 0)
        .single()
        .unwrap_or_else(Utc::now)
}

fn optional_timestamp(value: i64) -> Option<DateTime<Utc>> {
    Utc.timestamp_opt(value, 0).single()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::install::model::{ContentChangeIntent, InstallRequest};
    use std::sync::Arc;

    async fn fixture() -> (tempfile::TempDir, Arc<State>) {
        fixture_with_connections(4).await
    }

    async fn fixture_with_connections(
        connections: u32,
    ) -> (tempfile::TempDir, Arc<State>) {
        let temp = tempfile::tempdir().unwrap();
        let directories = crate::state::DirectoryInfo {
            settings_dir: temp.path().into(),
            config_dir: temp.path().into(),
            app_identifier: "store-test".into(),
        };
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(connections)
            .connect_with(
                sqlx::sqlite::SqliteConnectOptions::new()
                    .filename(temp.path().join("state.db"))
                    .create_if_missing(true)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        sqlx::migrate!().run(&pool).await.unwrap();
        sqlx::query("INSERT INTO instances(id, path, install_stage, launcher_feature_version, name, created, modified) VALUES ('first', 'first', 'installed', '1', 'first', 1, 1)").execute(&pool).await.unwrap();
        let state = crate::state::test_state(directories, pool).await.unwrap();
        (temp, state)
    }

    #[tokio::test]
    async fn deferred_recovery_leaves_new_and_republished_install_jobs_alone() {
        use crate::state::store::recovery_documents::{
            install, snapshot_records,
        };

        let (_temp, state) = fixture_with_connections(4).await;
        install(&mut *state.pool.acquire().await.unwrap())
            .await
            .unwrap();
        let job = InstallJobState::new(creation_request());
        let interrupted = Uuid::new_v4();
        let republished = Uuid::new_v4();
        let new = Uuid::new_v4();
        for id in [interrupted, republished] {
            insert(id, &job, InstallJobStatus::Queued, &state)
                .await
                .unwrap();
        }
        let startup = snapshot_records(&state.pool, "install_jobs", None, None)
            .await
            .unwrap()
            .unwrap();
        insert(new, &job, InstallJobStatus::Queued, &state)
            .await
            .unwrap();
        update_status(republished, InstallJobStatus::Running, &job, &state)
            .await
            .unwrap();

        super::super::recovery::recover_published_jobs(&state, &startup, None)
            .await
            .unwrap();

        for (id, status) in [
            (interrupted, InstallJobStatus::Interrupted),
            (republished, InstallJobStatus::Running),
            (new, InstallJobStatus::Queued),
        ] {
            assert_eq!(get_required(id, &state).await.unwrap().status, status);
        }
    }

    #[tokio::test]
    async fn active_job_listing_does_not_reserve_core_during_payload_reads() {
        use crate::state::store::recovery_documents::{
            install, snapshot_pause,
        };
        let (temp, state) = fixture_with_connections(1).await;
        install(&mut *state.pool.acquire().await.unwrap())
            .await
            .unwrap();
        let id = Uuid::new_v4();
        let stored = StoredJob {
            instance_id: None,
            kind: "create_instance".into(),
            status: "queued".into(),
            state: serde_json::to_string(&InstallJobState::new(
                creation_request(),
            ))
            .unwrap(),
            created: 1,
            modified: 1,
            finished: None,
            dismissed: false,
        };
        let path = temp.path().join("job.json");
        let hash = crate::state::recovery::record::write(
            &path,
            "install_jobs",
            &id.to_string(),
            None,
            1,
            serde_json::to_value(stored).unwrap(),
        )
        .await
        .unwrap();
        sqlx::query("INSERT INTO operation_publications(kind,id,revision,object_path,sha256) VALUES('install_jobs',?,1,?,?)")
            .bind(id.to_string()).bind(path.to_string_lossy().into_owned()).bind(hash).execute(&state.pool).await.unwrap();
        for interrupted_only in [false, true] {
            let reached = Arc::new(tokio::sync::Notify::new());
            let resume = Arc::new(tokio::sync::Notify::new());
            let reading = snapshot_pause::PAUSE.scope(
                (reached.clone(), resume.clone()),
                async {
                    if interrupted_only {
                        list_interrupted_candidates(&state).await.unwrap()
                    } else {
                        list(false, &state).await.unwrap()
                    }
                },
            );
            let writer = async {
                reached.notified().await;
                let result = tokio::time::timeout(
                    std::time::Duration::from_secs(2),
                    async {
                        let tx = state
                            .pool
                            .begin_with("BEGIN IMMEDIATE")
                            .await
                            .unwrap();
                        tx.commit().await.unwrap();
                    },
                )
                .await;
                resume.notify_one();
                result
                    .expect("job listing must release core before payload IO");
            };
            let (jobs, ()) = tokio::join!(reading, writer);
            assert_eq!(jobs.len(), 1);
            assert_eq!(jobs[0].id, id);
        }
    }

    fn creation_request() -> super::super::model::InstallRequest {
        super::super::model::InstallRequest::CreateInstance {
            name: "Recoverable creation".into(),
            game_version: "1.21.1".into(),
            loader: crate::data::ModLoader::Vanilla,
            loader_version: None,
            adjuncts: Vec::new(),
            icon_path: None,
            link: crate::state::InstanceLink::Unmanaged,
            game_dir_override: None,
        }
    }

    #[tokio::test]
    async fn completed_diagnostics_survive_capture_reset_and_history_reload() {
        use crate::util::download::telemetry;
        use crate::util::fetch::{DownloadRequest, ResourceClass};
        let _lock = telemetry::TEST_LOCK.lock().await;
        telemetry::set_enabled(false);
        telemetry::set_enabled(true);
        let (_temp, state) = fixture().await;
        let id = Uuid::new_v4();
        let job = InstallJobState::new(creation_request());
        let reporter =
            crate::install::InstallProgressReporter::new(id, job.clone());
        let mut request = DownloadRequest::new(
            "https://example.invalid/pack?token=secret",
            ResourceClass::Modrinth,
        )
        .with_install_tracking(reporter, "pack.mrpack", "pack.mrpack");
        let guard = telemetry::begin_file(
            &mut request,
            std::path::Path::new("pack.mrpack"),
        )
        .unwrap();
        guard.finish(true);
        insert(id, &job, InstallJobStatus::Running, &state)
            .await
            .unwrap();
        update_status(id, InstallJobStatus::Succeeded, &job, &state)
            .await
            .unwrap();
        let saved = get_required(id, &state).await.unwrap();
        let captured = saved.state.download_diagnostics.as_ref().unwrap();
        assert_eq!(captured.files.len(), 1);
        let file_id = captured.files[0].summary.id.clone();
        assert!(!serde_json::to_string(captured).unwrap().contains("secret"));
        telemetry::set_enabled(false);
        let hidden = crate::install::job_download_diagnostics_with_state(
            id,
            Some(&file_id),
            &state,
        )
        .await
        .unwrap();
        assert!(!hidden.enabled);
        assert!(hidden.files.is_empty());
        telemetry::set_enabled(true);
        assert!(
            telemetry::snapshot(Some(&id.to_string()), None)
                .files
                .is_empty()
        );
        let restored = crate::install::job_download_diagnostics_with_state(
            id,
            Some(&file_id),
            &state,
        )
        .await
        .unwrap();
        assert_eq!(restored.files.len(), 1);
        assert_eq!(restored.selected_file.unwrap().summary.status, "completed");
        telemetry::set_enabled(false);
        let legacy: InstallJobState =
            serde_json::from_str(&serde_json::to_string(&job).unwrap())
                .unwrap();
        assert!(legacy.download_diagnostics.is_none());
    }

    async fn create_initial_target(
        state: &State,
    ) -> crate::Result<crate::state::Instance> {
        crate::state::create_instance(
            crate::state::CreateInstance {
                name: "Recoverable creation".into(),
                path: None,
                game_version: "1.21.1".into(),
                loader: crate::data::ModLoader::Vanilla,
                loader_version: None,
                icon_path: None,
                link: crate::state::InstanceLink::Unmanaged,
                symlink_target: None,
                game_dir_override: None,
            },
            state,
        )
        .await
    }

    #[tokio::test]
    async fn initialization_atomically_records_the_new_instance_for_recovery() {
        let (_temp, state) = fixture().await;
        let id = Uuid::new_v4();
        let mut job =
            super::super::model::InstallJobState::new(creation_request());
        job.initialization_pending = true;
        insert(id, &job, InstallJobStatus::Queued, &state)
            .await
            .unwrap();
        let created = initializing_job(id, create_initial_target(&state))
            .await
            .unwrap();
        let durable = get_required(id, &state).await.unwrap();
        assert!(durable.state.initialization_pending);
        assert_eq!(durable.instance_id.as_deref(), Some(created.id.as_str()));
        assert!(matches!(durable.state.cleanup,
            super::super::model::InstallCleanup::DeleteNewInstance { instance_id: Some(target) }
                if target == created.id));
        assert!(
            list_interrupted_candidates(&state)
                .await
                .unwrap()
                .iter()
                .any(|job| job.id == id)
        );
        assert!(
            state
                .directories
                .instances_dir()
                .join(created.path)
                .is_dir()
        );
    }

    #[tokio::test]
    async fn initialization_cannot_publish_an_instance_after_job_cancellation()
    {
        let (_temp, state) = fixture().await;
        let id = Uuid::new_v4();
        let job = super::super::model::InstallJobState::new(creation_request());
        insert(id, &job, InstallJobStatus::Canceling, &state)
            .await
            .unwrap();
        assert!(
            initializing_job(id, create_initial_target(&state))
                .await
                .is_err()
        );
        assert_eq!(
            crate::state::instances::adapters::sqlite::instance_rows::list_instances(&state.pool)
                .await
                .unwrap()
                .len(),
            1
        );
        assert!(
            get_required(id, &state)
                .await
                .unwrap()
                .instance_id
                .is_none()
        );
        assert!(
            !state
                .directories
                .instances_dir()
                .join("Recoverable creation")
                .exists()
        );
    }

    #[tokio::test]
    async fn stale_queue_cancellation_preserves_the_initialization_target() {
        let (_temp, state) = fixture().await;
        let id = Uuid::new_v4();
        let stale =
            super::super::model::InstallJobState::new(creation_request());
        insert(id, &stale, InstallJobStatus::Queued, &state)
            .await
            .unwrap();
        let created = initializing_job(id, create_initial_target(&state))
            .await
            .unwrap();
        let canceled = update_status_if(
            id,
            InstallJobStatus::Queued,
            InstallJobStatus::Canceling,
            &stale,
            &state,
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(canceled.instance_id.as_deref(), Some(created.id.as_str()));
        assert!(matches!(canceled.state.cleanup,
            super::super::model::InstallCleanup::DeleteNewInstance { instance_id: Some(target) }
                if target == created.id));
    }

    #[tokio::test]
    async fn failed_initialization_binding_rolls_back_the_instance_transaction()
    {
        let (_temp, state) = fixture().await;
        let id = Uuid::new_v4();
        let job = super::super::model::InstallJobState::new(creation_request());
        insert(id, &job, InstallJobStatus::Queued, &state)
            .await
            .unwrap();
        sqlx::raw_sql("CREATE TRIGGER reject_initial_target BEFORE UPDATE OF instance_id ON install_jobs WHEN NEW.instance_id IS NOT NULL BEGIN SELECT RAISE(ABORT, 'injected initialization binding failure'); END;")
            .execute(&state.pool).await.unwrap();
        assert!(
            initializing_job(id, create_initial_target(&state))
                .await
                .is_err()
        );
        assert_eq!(
            crate::state::instances::adapters::sqlite::instance_rows::list_instances(&state.pool)
                .await
                .unwrap()
                .len(),
            1
        );
        assert!(
            get_required(id, &state)
                .await
                .unwrap()
                .instance_id
                .is_none()
        );
        assert!(
            !state
                .directories
                .instances_dir()
                .join("Recoverable creation")
                .exists()
        );
    }

    #[tokio::test]
    async fn dropped_initialization_future_keeps_its_durable_cleanup_target() {
        let (_temp, state) = fixture().await;
        let id = Uuid::new_v4();
        let job = super::super::model::InstallJobState::new(creation_request());
        insert(id, &job, InstallJobStatus::Queued, &state)
            .await
            .unwrap();
        let (ready, received) = tokio::sync::oneshot::channel();
        let worker_state = state.clone();
        let worker = tokio::spawn(initializing_job(id, async move {
            let created = create_initial_target(&worker_state).await.unwrap();
            ready.send(created.id).unwrap();
            std::future::pending::<()>().await;
        }));
        let instance_id = received.await.unwrap();
        worker.abort();
        assert!(worker.await.unwrap_err().is_cancelled());
        let durable = get_required(id, &state).await.unwrap();
        assert_eq!(durable.instance_id.as_deref(), Some(instance_id.as_str()));
        assert!(
            list_interrupted_candidates(&state)
                .await
                .unwrap()
                .iter()
                .any(|job| job.id == id)
        );
    }

    #[tokio::test]
    async fn store_write_entry_times_out_and_reports() {
        let (_temp, app_state) = fixture().await;
        app_state.set_install_db_permit_timeout_for_test(
            std::time::Duration::from_millis(20),
        );
        let id = Uuid::new_v4();
        let job = InstallJobState::new(InstallRequest::ChangeContent {
            instance_id: "first".into(),
            intent: ContentChangeIntent::UpdateOne {
                content_id: "mod".into(),
                target_release_id: Some("version".into()),
            },
            display_title: "Change content".into(),
            display_icon: None,
        });
        let before = insert(id, &job, InstallJobStatus::Running, &app_state)
            .await
            .unwrap();
        // A state that differs from the stored one, so a write that slipped
        // through would show in the comparison below.
        let mut changed = job.clone();
        changed.retry_from_checkpoint = !job.retry_from_checkpoint;
        changed.record_event(crate::install::InstallJobEventKind::JobStarted);
        assert_ne!(
            serde_json::to_value(&changed).unwrap(),
            serde_json::to_value(&before.state).unwrap()
        );

        let writer = app_state.install_db_semaphore.acquire().await.unwrap();
        let (state, checkpoint, status, swap) = tokio::join!(
            update_state(id, &changed, &app_state),
            checkpoint_running_state(id, &changed, &app_state),
            update_status(id, InstallJobStatus::Failed, &changed, &app_state),
            update_status_if(
                id,
                InstallJobStatus::Running,
                InstallJobStatus::Succeeded,
                &changed,
                &app_state,
            ),
        );
        let timed_out = |error: crate::Error| {
            error
                .to_string()
                .contains("Timed out waiting for the install database writer")
        };
        assert!(timed_out(state.unwrap_err()));
        assert!(timed_out(checkpoint.unwrap_err()));
        assert!(timed_out(status.unwrap_err()));
        assert!(timed_out(swap.unwrap_err()));
        drop(writer);

        let after = get_required(id, &app_state).await.unwrap();
        assert_eq!(after.status, before.status, "no entry wrote its status");
        assert_eq!(
            after.finished, before.finished,
            "no entry finished the job"
        );
        assert_eq!(
            serde_json::to_value(&after.state).unwrap(),
            serde_json::to_value(&before.state).unwrap(),
            "no entry wrote its state"
        );
        assert_eq!(after.modified, before.modified, "no entry touched the row");
        app_state.pool.close().await;
    }
}

#[cfg(test)]
mod opaque_record_tests {
    use super::*;

    #[test]
    fn unknown_install_rows_are_omitted_without_failing_the_collection() {
        let row = StoredJob {
            instance_id: Some("instance".into()),
            kind: "future-install".into(),
            status: "running".into(),
            state: "{}".into(),
            created: 0,
            modified: 0,
            finished: None,
            dismissed: false,
        };
        assert!(
            records(vec![(Uuid::new_v4().to_string(), row)])
                .unwrap()
                .is_empty()
        );
    }
}
