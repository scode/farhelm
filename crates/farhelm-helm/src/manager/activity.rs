//! What the helm has seen since a host last became eligible for idle suspension.
//!
//! A fleet revision can cover an entire operation, and a keystroke needn't change
//! anything the GUI reads. Keep the evidence here, at the points that observe it.
//! Only the timer decides which hosts it applies to.

use crate::store::HostId;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use tokio::sync::Notify;
use tokio::time::Instant;

/// A guard can outlive the request that took it. Share only the activity
/// table with guards so they don't keep connection actors alive.
#[derive(Clone, Default)]
pub(crate) struct HostActivity(Arc<Inner>);

#[derive(Default)]
struct Inner {
    hosts: Mutex<HashMap<HostId, ActivitySnapshot>>,
    changed: Notify,
}

/// One read covers both outstanding work and any work that already ended.
/// The generation distinguishes events within the same clock tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ActivitySnapshot {
    pub(crate) in_flight: usize,
    pub(crate) last_activity: Option<Instant>,
    pub(crate) generation: u64,
    /// A veto from the actor or the timer's live listing. Only an ordinary
    /// refresh can clear it. False alone never authorizes suspension.
    pub(crate) listing_blocked: bool,
}

impl ActivitySnapshot {
    fn record(&mut self) {
        self.last_activity = Some(Instant::now());
        self.generation += 1;
    }
}

impl HostActivity {
    /// This lock protects only local counters. Never hold it across a
    /// callback, an await, or any I/O. Terminal input takes it too.
    fn hosts(&self) -> std::sync::MutexGuard<'_, HashMap<HostId, ActivitySnapshot>> {
        self.0.hosts.lock().expect("host activity mutex poisoned")
    }

    pub(crate) fn snapshot(&self, host: HostId) -> ActivitySnapshot {
        self.hosts().get(&host).copied().unwrap_or_default()
    }

    /// Pruning may race with a newly registered host or its initial setup.
    /// Keep every live guard's entry until its corresponding drop.
    pub(crate) fn prune(&self, registered: &HashSet<HostId>) {
        self.hosts()
            .retain(|host, entry| registered.contains(host) || entry.in_flight != 0);
    }

    /// Input can only postpone a deadline. The timer rechecks the stamp
    /// when it wakes, so typing doesn't need to wake any reader.
    pub(crate) fn record(&self, host: HostId) {
        self.hosts().entry(host).or_default().record();
    }

    /// A blocked-to-idle transition starts a full interval even if the
    /// two refreshes compare equal after Unknown status carry-forward.
    pub(crate) fn observe_listing(&self, host: HostId, blocked: bool) {
        let mut hosts = self.hosts();
        let entry = hosts.entry(host).or_default();
        if entry.listing_blocked != blocked {
            entry.listing_blocked = blocked;
            entry.record();
            drop(hosts);
            self.0.changed.notify_one();
        }
    }

    /// Only the idle timer waits here. Unlike a fleet event, this wake
    /// also covers a refused operation that left no visible change.
    pub(crate) async fn changed(&self) {
        self.0.changed.notified().await;
    }

    /// Count overlapping work, including a group's outer operation while
    /// its constituent Stops enter and leave independently.
    pub(crate) fn mutation(&self, host: HostId) -> MutationGuard {
        let mut hosts = self.hosts();
        let entry = hosts.entry(host).or_default();
        entry.in_flight += 1;
        entry.record();
        MutationGuard {
            activity: self.clone(),
            host,
        }
    }
}

/// Keep this on the task that owns the work through its last effect.
/// Returning an early timeout to a client must leave the host busy.
#[must_use]
pub(crate) struct MutationGuard {
    activity: HostActivity,
    host: HostId,
}

impl Drop for MutationGuard {
    fn drop(&mut self) {
        let mut hosts = self.activity.hosts();
        let entry = hosts
            .get_mut(&self.host)
            .expect("live guards survive pruning");
        entry.in_flight -= 1;
        entry.record();
        if entry.in_flight == 0 {
            drop(hosts);
            self.activity.0.changed.notify_one();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A group remains busy between Stops even across a registry refresh.
    /// The full interval starts at the final release, even after a failure.
    #[farhelm_testtrace::test]
    async fn nested_work_survives_pruning_and_restarts_idle_on_release() {
        tokio::time::pause();
        let activity = HostActivity::default();
        let group = activity.mutation(1);
        let stop = activity.mutation(1);
        assert_eq!(activity.snapshot(1).in_flight, 2);
        activity.prune(&HashSet::new());
        drop(stop);
        assert_eq!(activity.snapshot(1).in_flight, 1);
        assert_eq!(activity.snapshot(2), ActivitySnapshot::default());
        tokio::time::advance(std::time::Duration::from_secs(60)).await;
        drop(group);
        let released = activity.snapshot(1);
        assert_eq!(released.in_flight, 0);
        assert_eq!(released.last_activity, Some(Instant::now()));
        activity.prune(&HashSet::new());
        assert_eq!(activity.snapshot(1), ActivitySnapshot::default());
    }
}
