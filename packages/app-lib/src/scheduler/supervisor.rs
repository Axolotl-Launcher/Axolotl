// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! The L0 supervisor. L0 tasks run in one `JoinSet`; a panic ends only the
//! task that panicked, is logged, and is not restarted here. The supervisor
//! owns the abort authority: callers may ask it to abort all pending tasks,
//! but only this JoinSet performs the abort.

use std::collections::HashMap;
use std::future::Future;

use tokio::task::{Id, JoinSet};

use super::tag::{Level, Tag, TagRegistry};

/// How a supervised task ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Exit {
    Finished(&'static str),
    Panicked { name: &'static str, message: String },
    Cancelled(&'static str),
}

pub struct Supervisor {
    tasks: JoinSet<()>,
    names: HashMap<Id, &'static str>,
    tags: TagRegistry,
}

impl Default for Supervisor {
    fn default() -> Self {
        Self::new()
    }
}

impl Supervisor {
    pub fn new() -> Self {
        Self::with_generation(1)
    }

    /// A supervisor whose tags belong to `generation`; a restart uses a new
    /// generation so tags minted before it are recognisably stale.
    pub fn with_generation(generation: u64) -> Self {
        Self {
            tasks: JoinSet::new(),
            names: HashMap::new(),
            tags: TagRegistry::new(generation),
        }
    }

    /// The only public way to obtain a [`Tag`]. Returns `None` when the
    /// registry is full (spec N3); release tags with [`Supervisor::release`]
    /// when their work ends, or they stay live.
    pub fn mint(&self, level: Level, origin: &str) -> Option<Tag> {
        self.tags.mint(level, origin)
    }

    /// Ends a tag's life once its work is done; its record leaves the
    /// registry, so finished work no longer counts as live.
    pub fn release(&self, tag: Tag) {
        self.tags.release(tag);
    }

    pub fn is_live(&self, tag: &Tag) -> bool {
        self.tags.is_live(tag)
    }

    /// Tags minted and not yet released.
    pub fn live_tags(&self) -> usize {
        self.tags.live_count()
    }

    pub fn spawn<F>(&mut self, name: &'static str, task: F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let handle = self.tasks.spawn(task);
        self.names.insert(handle.id(), name);
    }

    pub fn len(&self) -> usize {
        self.tasks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    /// Aborts every pending task in this supervisor. Callers ask for a cancel
    /// through the control table; the abort itself stays here.
    pub fn abort_all(&mut self) {
        self.tasks.abort_all();
    }

    /// Waits for the next task to end and reports how; `None` once empty.
    pub async fn join_next(&mut self) -> Option<Exit> {
        let exit = match self.tasks.join_next_with_id().await? {
            Ok((id, ())) => Exit::Finished(self.name_of(id)),
            Err(error) => {
                let name = self.name_of(error.id());
                if error.is_panic() {
                    let message = panic_message(error.into_panic().as_ref());
                    tracing::error!(task = name, "L0 task panicked: {message}");
                    Exit::Panicked { name, message }
                } else {
                    Exit::Cancelled(name)
                }
            }
        };
        Some(exit)
    }

    fn name_of(&mut self, id: Id) -> &'static str {
        self.names.remove(&id).unwrap_or("unnamed")
    }
}

pub(crate) fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|message| (*message).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "non-string panic payload".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_released_tag_leaves_the_registry() {
        let supervisor = Supervisor::new();
        let done = supervisor.mint(Level::L4, "operation").unwrap();
        let running = supervisor.mint(Level::L4, "operation").unwrap();
        assert_eq!(supervisor.live_tags(), 2);
        supervisor.release(done);
        assert_eq!(supervisor.live_tags(), 1);
        assert!(supervisor.is_live(&running));
    }

    #[test]
    fn a_tag_from_another_supervisor_is_not_released() {
        let ours = Supervisor::new();
        let theirs = Supervisor::new();
        let kept = ours.mint(Level::L4, "operation").unwrap();
        theirs.release(theirs.mint(Level::L4, "operation").unwrap());
        let foreign = theirs.mint(Level::L4, "operation").unwrap();
        ours.release(foreign);
        assert!(ours.is_live(&kept));
        assert_eq!(
            theirs.live_tags(),
            1,
            "a foreign release leaves theirs alone"
        );
    }

    #[tokio::test]
    async fn abort_all_cancels_every_pending_task() {
        let mut supervisor = Supervisor::new();
        for _ in 0..3 {
            supervisor.spawn("task", async {
                std::future::pending::<()>().await;
            });
        }
        assert_eq!(supervisor.len(), 3);
        supervisor.abort_all();
        while let Some(exit) = supervisor.join_next().await {
            assert!(
                matches!(exit, Exit::Cancelled(_)),
                "abort_all must cancel the task: {exit:?}"
            );
        }
        assert!(supervisor.is_empty());
    }
}
