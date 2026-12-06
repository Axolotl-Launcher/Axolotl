// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::*;

#[cfg(test)]
#[path = "admission_tests.rs"]
mod tests;

mod queue;

pub(super) fn request_instance(request: &InstallRequest) -> Option<String> {
    match request.target() {
        InstallTarget::ExistingInstance { instance_id } => Some(instance_id),
        InstallTarget::NewInstance { .. } => match request {
            InstallRequest::DuplicateInstance { source_instance_id } => {
                Some(source_instance_id.clone())
            }
            InstallRequest::UpgradeUnmanagedInstance {
                instance_id, ..
            } => Some(instance_id.clone()),
            _ => None,
        },
    }
}

pub(super) async fn lock(
    state: &State,
    instance: Option<&str>,
) -> crate::Result<Option<tokio::sync::OwnedMutexGuard<()>>> {
    let Some(instance) = instance else {
        return Ok(None);
    };
    let lock = state
        .install_admission_locks
        .entry(instance.into())
        .or_default()
        .clone();
    Ok(Some(
        tokio::time::timeout(
            std::time::Duration::from_secs(20),
            lock.lock_owned(),
        )
        .await
        .map_err(|_| {
            ErrorKind::InputError(
                "Timed out waiting to queue an instance task; retry".into(),
            )
        })?,
    ))
}

pub(super) async fn existing(
    state: &State,
    request: &InstallRequest,
    ignore: Option<Uuid>,
) -> crate::Result<Option<InstallJobSnapshot>> {
    let Some(instance) = request_instance(request) else {
        return Ok(None);
    };
    existing_for_instance(state, &instance, request, ignore).await
}

pub(super) async fn existing_for_instance(
    state: &State,
    instance: &str,
    request: &InstallRequest,
    ignore: Option<Uuid>,
) -> crate::Result<Option<InstallJobSnapshot>> {
    let identity = request_identity(request)?;
    for job in store::list(false, state).await? {
        if Some(job.id) == ignore || job.status.is_finished() {
            continue;
        }
        if job.instance_id.as_deref() != Some(instance)
            && request_instance(&job.state.request).as_deref() != Some(instance)
        {
            continue;
        }
        if request_identity(&job.state.request)? == identity
            && job.status != InstallJobStatus::Canceling
        {
            return Ok(Some(job.snapshot()));
        }
        return Err(ErrorKind::InputError(
            "Another task is changing this instance; retry when it finishes"
                .into(),
        )
        .into());
    }
    Ok(None)
}

fn request_identity(
    request: &InstallRequest,
) -> crate::Result<serde_json::Value> {
    let mut value = serde_json::to_value(request)?;
    if let Some(fields) = value.as_object_mut() {
        fields.remove("display_title");
        fields.remove("display_icon");
    }
    Ok(value)
}

/// Longest uninterrupted wait for an execution slot, matching the admission
/// lock above. A job that waits longer stays queued and checks whether it is
/// still wanted before waiting again, so waiting never turns into failure.
pub(super) const EXECUTION_WAIT: std::time::Duration =
    std::time::Duration::from_secs(20);

/// Waits for the instance execution lock and a global install slot. Returns
/// `None` when the job finished or started canceling while it waited.
pub(super) async fn queued_slot<'a>(
    state: &'a State,
    job: &store::InstallJobRecord,
) -> crate::Result<
    Option<(
        Option<tokio::sync::OwnedMutexGuard<()>>,
        tokio::sync::SemaphorePermit<'a>,
    )>,
> {
    queue::wait_for_slot(state, job, EXECUTION_WAIT).await
}

/// The key of a job's execution lock: its instance, or the job itself when it
/// has none. The queue and worker recovery must lock the same key, so the key
/// is taken from the request first: a row whose instance was deleted mid-job
/// clears `instance_id`, and a creation job must not move from the job key to
/// the new instance's key once its row records one.
pub(super) fn execution_lock_key(job: &store::InstallJobRecord) -> String {
    let instance = request_instance(&job.state.request).or_else(|| {
        if matches!(
            job.state.request.target(),
            InstallTarget::NewInstance { .. }
        ) {
            None
        } else {
            job.instance_id.clone()
        }
    });
    instance
        .map(|instance| format!("instance:{instance}"))
        .unwrap_or_else(|| format!("job:{}", job.id))
}

/// Startup recovery yields to a worker that already owns this execution slot.
pub(in crate::install) fn try_execution_lock(
    state: &State,
    job: &store::InstallJobRecord,
) -> Option<tokio::sync::OwnedMutexGuard<()>> {
    state
        .install_execution_locks
        .entry(execution_lock_key(job))
        .or_default()
        .clone()
        .try_lock_owned()
        .ok()
}

/// The execution lock alone, bounded like the queue wait: recovery uses it to
/// prove that no worker can still publish the job's files, and must not wait
/// forever behind one. `None` means the bounded wait expired.
pub(super) async fn execution_lock(
    state: &State,
    job: &store::InstallJobRecord,
) -> Option<tokio::sync::OwnedMutexGuard<()>> {
    let lock = state
        .install_execution_locks
        .entry(execution_lock_key(job))
        .or_default()
        .clone();
    match tokio::time::timeout(EXECUTION_WAIT, lock.lock_owned()).await {
        Ok(guard) => Some(guard),
        Err(_) => {
            tracing::warn!(
                job_id = %job.id,
                wait = ?EXECUTION_WAIT,
                "Timed out waiting for the install execution lock"
            );
            None
        }
    }
}

/// The slot, or an error once the job leaves the queue; the admission tests
/// use this shape.
#[cfg(test)]
pub(super) async fn execution_slot<'a>(
    state: &'a State,
    job: &store::InstallJobRecord,
) -> crate::Result<(
    Option<tokio::sync::OwnedMutexGuard<()>>,
    tokio::sync::SemaphorePermit<'a>,
)> {
    queued_slot(state, job).await?.ok_or_else(|| {
        ErrorKind::InputError("The install task left the queue".into()).into()
    })
}
