//! The store: the GUI's one copy of what the helm pushed, fed only by the UI channel.
//!
//! Running downloads are separate from pushed state. [`downloads`] follows the transfers themselves.
//!
//! R-H800G and R-NY4Y2. Views reach the store through [`crate::session::current_store`]
//! when they draw, read pushed state with [`HelmStore::collections`], and never keep a copy of an entry. GPUI redraws a
//! window when an entity its last frame read notifies, but it cannot see a copied value, so a copy goes stale the
//! moment the helm changes the entry, silently. Changes reach the store only through the UI-session owner
//! ([`crate::session`]), which applies the channel's events in order, and every change notifies, so a view that read
//! the store while drawing redraws.
//!
//! NOTE: A cached view ([`crate::cache`]) is not covered by that. The cache wrapper holds its source entity for life
//! and replays without reading it, so a cached view built over one session's store would go on showing that store
//! after a reset retired it. A cached view over pushed state must be built per UI session and dropped with it. The
//! session list, the first list over the store, was expected to settle how, but is drawn uncached instead (the
//! foundations owner's decision of 2026-11-14): R-H5R6G's fleet is tens of sessions, so redrawing the whole list on a
//! change costs little, and how to cache a view over pushed state is settled when profiling at the listing cap asks for
//! it. A cached view's state per UI session would live in [`crate::session::PerSession`].
//!
//! The data itself is the helm client's [`Collections`]: one generic apply for every collection, decoded once by the
//! channel. A store belongs to one UI session. A reset drops it with the session, and the next snapshot builds a new
//! one, so nothing pushed by an earlier connection survives a reset.
//!
//! NOTE: An agent build staging a docs-media scenario rewrites a few sessions' age and folder on the way in
//! (`agent_startup`, "Staged session values"); every other build stores exactly what the helm sent.

pub(crate) mod downloads;

use farhelm_helm_client::{Collections, PushedChanges, PushedState};
use gpui::{App, Context};

use crate::agent_startup;
use farhelm_proto::ui_channel::Collection;
use std::{cell::Cell, collections::HashMap, rc::Rc};

/// One UI session's copy of the pushed collections.
pub struct HelmStore {
    collections: Collections,
    ssh_expiry: HashMap<String, Rc<Cell<bool>>>,
}

impl HelmStore {
    /// A store holding `snapshot`, the whole pushed state one connection opened with (through
    /// [`agent_startup::staged_snapshot`]).
    pub(crate) fn from_snapshot(snapshot: &[PushedState], cx: &App) -> HelmStore {
        let mut collections = Collections::default();
        collections.install(&agent_startup::staged_snapshot(snapshot, cx));
        HelmStore {
            collections,
            ssh_expiry: HashMap::new(),
        }
    }

    /// The answer form and its owner can see the same removal in either order. Give both the helm's decision
    /// before notifying either one. Only a still-open form needs to remember it beyond the removal itself.
    pub(crate) fn ssh_expiry(&mut self, id: &str) -> Rc<Cell<bool>> {
        self.ssh_expiry.entry(id.to_owned()).or_default().clone()
    }

    /// The pushed collections, for a view to read while it draws.
    pub fn collections(&self) -> &Collections {
        &self.collections
    }

    /// Apply one collection's changes, in channel order (through [`agent_startup::staged_changes`], like the
    /// snapshot), and notify the views that read the store.
    pub(crate) fn apply(&mut self, changes: &PushedChanges, cx: &mut Context<HelmStore>) {
        if changes.collection == Collection::SshQuestions {
            for id in &changes.expired_ssh_questions {
                if let Some(expired) = self.ssh_expiry.get(id) {
                    expired.set(true);
                }
            }
            for id in &changes.remove {
                self.ssh_expiry.remove(id);
            }
        }
        self.collections
            .apply(&agent_startup::staged_changes(changes, cx));
        cx.notify();
    }
}
