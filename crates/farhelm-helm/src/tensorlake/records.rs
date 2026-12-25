//! What a recipe records at Tensorlake, as one set of entries: its build and
//! preparation machines, the creates without an answer, its snapshots, and the
//! machines set aside.
//!
//! The two roles have their own fields in
//! [`crate::environment::recipes::RecipeState`], and an ID moves between
//! fields as a job goes on. The methods here that move or clear an entry take
//! its key fingerprint along, so that a record and its key cannot drift apart.
//!
//! # Machines set aside
//!
//! A recipe has one place per role. If the saved key cannot confirm what an
//! earlier job left there, that entry moves to a list and the job goes on with
//! a new machine. Otherwise one leftover from another Tensorlake project would
//! stop the recipe from ever building again. Later jobs and the recipe's
//! deletion try the list again.
//!
//! Both machines of a role share one name. So once a create of that role is in
//! the list, a lookup by name could find the newer machine instead, and only
//! the key that sent a create may look for it by name ([`RecipeState::may_look_up_by_name`]).

use super::build::{builder_name, preparer_name};
use super::reach::KeyFingerprint;
use crate::environment::recipes::RecipeState;
use farhelm_proto::tensorlake::{MachineRecord, MachineRole, RecordedEntry};
use serde::{Deserialize, Serialize};

/// A machine or an unanswered create that the saved key could not confirm, and
/// that no longer holds its role's place in the recipe. It still counts as
/// awaiting deletion.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "by", rename_all = "snake_case")]
pub(crate) enum SetAside {
    /// Its key is in [`RecipeState::tensorlake_keys`], as for every ID.
    Machine { role: MachineRole, id: String },
    /// Not known to Farhelm by ID, so its key travels with it.
    Create {
        role: MachineRole,
        sent_at: i64,
        key: Option<KeyFingerprint>,
    },
}

impl SetAside {
    pub(crate) fn role(&self) -> MachineRole {
        match self {
            Self::Machine { role, .. } | Self::Create { role, .. } => *role,
        }
    }

    pub(crate) fn record(&self) -> MachineRecord {
        match self {
            Self::Machine { id, .. } => MachineRecord::Id { id: id.clone() },
            Self::Create { sent_at, .. } => MachineRecord::Create { sent_at: *sent_at },
        }
    }
}

/// The fields that hold one role's place in the recipe.
struct Place<'a> {
    id: &'a mut Option<String>,
    sent_at: &'a mut Option<i64>,
    key: &'a mut Option<KeyFingerprint>,
}

/// The sandbox name a recipe's machine of this role has, whichever key
/// creates it.
pub(crate) fn machine_name(role: MachineRole, tag: &str, recipe: &str) -> String {
    match role {
        MachineRole::Build => builder_name(tag, recipe),
        MachineRole::Preparation => preparer_name(tag, recipe),
    }
}

impl RecipeState {
    fn place(&mut self, role: MachineRole) -> Place<'_> {
        match role {
            MachineRole::Build => Place {
                id: &mut self.builder_sandbox_id,
                sent_at: &mut self.pending_create_at,
                key: &mut self.pending_create_key,
            },
            MachineRole::Preparation => Place {
                id: &mut self.preparer_sandbox_id,
                sent_at: &mut self.prepare_pending_create_at,
                key: &mut self.prepare_pending_create_key,
            },
        }
    }

    /// The machine in this role's place, by ID.
    pub(crate) fn machine_id(&self, role: MachineRole) -> Option<&str> {
        match role {
            MachineRole::Build => self.builder_sandbox_id.as_deref(),
            MachineRole::Preparation => self.preparer_sandbox_id.as_deref(),
        }
    }

    /// When this role's outstanding create was sent.
    pub(crate) fn create_sent_at(&self, role: MachineRole) -> Option<i64> {
        match role {
            MachineRole::Build => self.pending_create_at,
            MachineRole::Preparation => self.prepare_pending_create_at,
        }
    }

    /// The key that sent this role's outstanding create, if known.
    pub(crate) fn create_key(&self, role: MachineRole) -> Option<&KeyFingerprint> {
        match role {
            MachineRole::Build => self.pending_create_key.as_ref(),
            MachineRole::Preparation => self.prepare_pending_create_key.as_ref(),
        }
    }

    /// Note a create before it is sent, with the key that sends it.
    pub(crate) fn note_create(&mut self, role: MachineRole, sent_at: i64, key: KeyFingerprint) {
        let place = self.place(role);
        *place.sent_at = Some(sent_at);
        *place.key = Some(key);
    }

    /// The create in this role's place made nothing.
    pub(crate) fn clear_create(&mut self, role: MachineRole) {
        let place = self.place(role);
        *place.sent_at = None;
        *place.key = None;
    }

    /// Record the machine Tensorlake answered with, which settles the create.
    pub(crate) fn note_machine(&mut self, role: MachineRole, id: String, key: KeyFingerprint) {
        self.clear_create(role);
        *self.place(role).id = Some(id.clone());
        self.tensorlake_keys.insert(id, key);
    }

    /// Whether `key` may look for this role's outstanding create by name. With
    /// a set-aside entry of the same role, the name can belong to either
    /// machine, so only the key that sent the create can tell.
    pub(crate) fn may_look_up_by_name(&self, role: MachineRole, key: &KeyFingerprint) -> bool {
        self.create_key(role) == Some(key)
            || self.set_aside.iter().all(|entry| entry.role() != role)
    }

    /// Move a record out of its role's place into the set-aside list. Nothing
    /// moves if the place holds another record by now.
    pub(crate) fn set_machine_aside(&mut self, role: MachineRole, record: &MachineRecord) {
        let place = self.place(role);
        let entry = match record {
            MachineRecord::Id { id } if place.id.as_ref() == Some(id) => {
                *place.id = None;
                SetAside::Machine {
                    role,
                    id: id.clone(),
                }
            }
            MachineRecord::Create { sent_at } if *place.sent_at == Some(*sent_at) => {
                *place.sent_at = None;
                SetAside::Create {
                    role,
                    sent_at: *sent_at,
                    key: place.key.take(),
                }
            }
            MachineRecord::Id { .. } | MachineRecord::Create { .. } => return,
        };
        self.set_aside.push(entry);
    }

    /// Drop a machine whose deletion is confirmed, wherever it is recorded.
    pub(crate) fn forget_machine(&mut self, gone: &str) {
        for role in [MachineRole::Build, MachineRole::Preparation] {
            let id = self.place(role).id;
            if id.as_deref() == Some(gone) {
                *id = None;
            }
        }
        self.set_aside
            .retain(|entry| !matches!(entry, SetAside::Machine { id, .. } if id == gone));
    }

    /// Give every planted record that has no key this one.
    #[cfg(test)]
    pub(crate) fn record_as_made_with(&mut self, key: &KeyFingerprint) {
        for role in [MachineRole::Build, MachineRole::Preparation] {
            let place = self.place(role);
            if place.sent_at.is_some() {
                place.key.get_or_insert_with(|| key.clone());
            }
        }
        let recorded: Vec<String> = [&self.builder_sandbox_id, &self.preparer_sandbox_id]
            .into_iter()
            .flatten()
            .cloned()
            .chain(self.snapshot_ids().map(String::from))
            .collect();
        for id in recorded {
            self.tensorlake_keys
                .entry(id)
                .or_insert_with(|| key.clone());
        }
    }

    /// Drop the fingerprints of IDs this state no longer records. IDs move
    /// between fields in several places, so this runs on every write instead
    /// of at each of them.
    pub(crate) fn prune_tensorlake_keys(&mut self) {
        let mut keys = std::mem::take(&mut self.tensorlake_keys);
        keys.retain(|id, _| self.records_id(id));
        self.tensorlake_keys = keys;
    }

    fn records_id(&self, id: &str) -> bool {
        [MachineRole::Build, MachineRole::Preparation]
            .into_iter()
            .any(|role| self.machine_id(role) == Some(id))
            || self.snapshot_ids().any(|recorded| recorded == id)
            || self.set_aside.iter().any(
                |entry| matches!(entry, SetAside::Machine { id: recorded, .. } if recorded == id),
            )
    }

    /// Every snapshot Farhelm built for this recipe that it still records.
    fn snapshot_ids(&self) -> impl Iterator<Item = &str> {
        self.snapshot
            .iter()
            .map(|snapshot| snapshot.id.as_str())
            .chain(self.prepared.iter().map(|snapshot| snapshot.id.as_str()))
            .chain(self.retired_snapshots.iter().map(String::as_str))
    }

    /// Everything the recipe records at Tensorlake, each with the fingerprint
    /// kept for it. A build start is no entry: it names nothing there.
    pub(crate) fn tensorlake_entries(
        &self,
        recipe: &str,
        tag: &str,
    ) -> Vec<(RecordedEntry, Option<KeyFingerprint>)> {
        let machine = |role, record| RecordedEntry::Machine {
            recipe: recipe.to_string(),
            role,
            name: machine_name(role, tag, recipe),
            record,
        };
        let key_of = |id: &str| self.tensorlake_keys.get(id).cloned();
        let mut entries = Vec::new();
        for role in [MachineRole::Build, MachineRole::Preparation] {
            if let Some(id) = self.machine_id(role) {
                entries.push((
                    machine(role, MachineRecord::Id { id: id.into() }),
                    key_of(id),
                ));
            }
            if let Some(sent_at) = self.create_sent_at(role) {
                entries.push((
                    machine(role, MachineRecord::Create { sent_at }),
                    self.create_key(role).cloned(),
                ));
            }
        }
        for entry in &self.set_aside {
            let key = match entry {
                SetAside::Machine { id, .. } => key_of(id),
                SetAside::Create { key, .. } => key.clone(),
            };
            entries.push((machine(entry.role(), entry.record()), key));
        }
        entries.extend(self.snapshot_ids().map(|id| {
            let entry = RecordedEntry::Snapshot {
                recipe: recipe.to_string(),
                id: id.to_string(),
            };
            (entry, key_of(id))
        }));
        entries
    }

    /// Drop every Tensorlake record, once each is either deleted or covered by
    /// the user's choice to forget it.
    pub(crate) fn drop_tensorlake_records(&mut self) {
        for role in [MachineRole::Build, MachineRole::Preparation] {
            self.clear_create(role);
            *self.place(role).id = None;
        }
        self.set_aside.clear();
        self.snapshot = None;
        self.prepared = None;
        self.retired_snapshots.clear();
        self.build_started_at = None;
        self.prepare_started_at = None;
    }
}
