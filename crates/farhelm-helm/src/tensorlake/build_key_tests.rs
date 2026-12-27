//! A recipe's machines and snapshots after the API key was replaced: what a
//! build and a preparation leave recorded, what deleting the recipe asks, and
//! what the check before a key is saved lists.
//!
//! [`KEY`] is the fixture's key and owns the account in `f.api`. [`SECOND`] is
//! another key of that account. [`OTHER`] owns a second account, where a
//! machine of the recipe has the same fixed name. [`REVOKED`] is refused.

use super::prepared_tests::FakePreparer;
use super::*;
use crate::tensorlake::accounts::{Accounts, break_account, save_key};
use crate::tensorlake::reach::{KeyFingerprint, Unconfirmed, fingerprint_of};
use crate::tensorlake::records::{SetAside, machine_name};
use axum::http::StatusCode;
use farhelm_proto::http::{RECIPE_CAPTURE_CONFIRMATION_HEADER, TENSORLAKE_FORGET_HEADER};
use farhelm_proto::tensorlake::{
    ForgetEntries, KeyCheck, MachineRecord, MachineRole, RecordedEntry, UnconfirmedCleanup,
};

const KEY: &str = "test-key";
const SECOND: &str = "test-key-2";
const OTHER: &str = "other-account";
const REVOKED: &str = "revoked-key";
const ROLES: [MachineRole; 2] = [MachineRole::Build, MachineRole::Preparation];

/// The second account. Its IDs start far from the first one's, because the
/// model numbers them and a real ID is never shared between accounts.
fn other_account() -> Arc<MemoryApi> {
    let api = Arc::new(MemoryApi::default());
    api.model().counter = 1_000;
    api
}

fn accounts(own: &Arc<MemoryApi>, other: &Arc<MemoryApi>) -> Arc<Accounts> {
    Arc::new(
        Accounts::default()
            .with(&[KEY, SECOND], KEY, own.clone())
            .with(&[OTHER], OTHER, other.clone()),
    )
}

/// The engine fixture over both accounts. A shell reaches one account's
/// sandboxes only, so [`Self::switch`] changes it together with the key.
struct Two {
    f: Fixture,
    other: Arc<MemoryApi>,
}

impl Two {
    async fn new() -> Self {
        let mut two = Self {
            f: fixture().await,
            other: other_account(),
        };
        two.switch(KEY).await;
        two
    }

    /// Save `key` and go on with a new engine, as after a restart.
    async fn switch(&mut self, key: &str) {
        save_key(&self.f.store, Some(key)).await;
        let api = if key == OTHER {
            &self.other
        } else {
            &self.f.api
        };
        self.f.shell = ScriptedShell::new(Arc::clone(api));
        self.f.builds = Arc::new(RecipeBuilds::new(
            self.f.store.clone(),
            accounts(&self.f.api, &self.other),
            self.f.shell.clone(),
            self.f.builds.snapshots.ssh_keys.clone(),
            BuildTimings::default(),
            FakePreparer::new(),
            farhelm_proto::BUILD_VERSION.into(),
        ));
    }

    /// The fixed name of the recipe's machine of `role`, the same in every
    /// account.
    fn name(&self, role: MachineRole) -> String {
        match role {
            MachineRole::Build => self.f.builder.clone(),
            MachineRole::Preparation => {
                self.f
                    .builder
                    .replacen("farhelm-build-", "farhelm-prepare-", 1)
            }
        }
    }

    async fn prepare(&self) -> anyhow::Result<()> {
        let (recipe, _) = self
            .f
            .store
            .tensorlake_recipe_row(RECIPE)
            .await
            .unwrap()
            .unwrap();
        self.f
            .builds
            .ensure_prepared_snapshot(RECIPE, &recipe, Arc::clone(&self.f.events), |_| async {})
            .await
            .map(drop)
    }

    /// Run the job that uses `role`'s place.
    async fn job(&self, role: MachineRole) -> anyhow::Result<()> {
        match role {
            MachineRole::Build => {
                self.f.build().await;
                match self.f.state().await.last_failure {
                    Some(failure) => anyhow::bail!(failure.message),
                    None => Ok(()),
                }
            }
            MachineRole::Preparation => self.prepare().await,
        }
    }

    /// Whether the recipe's row says that something awaits deletion.
    async fn awaits_cleanup(&self) -> bool {
        let state = self.f.state().await;
        self.f.builds.account_view(RECIPE, &state).1
    }
}

fn status_of(api: &MemoryApi, id: &str) -> Option<String> {
    let model = api.model();
    let sandbox = model.sandboxes.iter().find(|sandbox| sandbox.id == id)?;
    Some(sandbox.status.clone())
}

fn key(text: &str) -> ApiKey {
    ApiKey::new(text.into())
}

fn put_machine(state: &mut RecipeState, role: MachineRole, id: &str, key: Option<&str>) {
    match role {
        MachineRole::Build => state.builder_sandbox_id = Some(id.into()),
        MachineRole::Preparation => state.preparer_sandbox_id = Some(id.into()),
    }
    if let Some(key) = key {
        state.tensorlake_keys.insert(id.into(), fingerprint_of(key));
    }
}

/// The fixed names, checked against the ones the engine uses, so that a
/// machine planted under one really is where the engine would look.
#[farhelm_testtrace::test]
async fn planted_machines_have_the_engines_names() {
    let two = Two::new().await;
    let tag = helm_tag(&two.f.store.registry_namespace().await.unwrap());
    for role in ROLES {
        assert_eq!(two.name(role), machine_name(role, &tag, RECIPE));
    }
}

/// Spec: a leftover build or preparation machine that the saved key cannot
/// confirm does not stop the recipe's next build or preparation. The machine
/// is set aside: the row goes on saying that something awaits deletion, and
/// the recipe stays undeletable in the store. Once its own key is saved again,
/// the next job deletes it, before it creates anything.
///
/// Why: "not found" from the other account used to end the record, and the
/// machine went on costing money unseen. Refusing the job instead would let
/// one leftover block the recipe for good. A preparation has to try the list
/// itself, because it can run without a build.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_leftover_of_another_account_is_set_aside_and_deleted_later() {
    for role in ROLES {
        for refused in [false, true] {
            let mut two = Two::new().await;
            two.job(MachineRole::Build).await.unwrap();
            let name = two.name(role);
            seed_sandbox(&mut two.other.model(), "leftover", &name, "running");
            // A key that no account has any more made it, in the second case.
            let made_by = if refused { REVOKED } else { OTHER };
            two.f
                .set_state_as_is(move |state| put_machine(state, role, "leftover", Some(made_by)))
                .await;

            two.job(role)
                .await
                .unwrap_or_else(|error| panic!("{role:?} goes on: {error:#}"));
            let state = two.f.state().await;
            let aside = SetAside::Machine {
                role,
                id: "leftover".into(),
            };
            assert_eq!(state.set_aside, [aside]);
            assert_eq!(state.machine_id(role), None, "its place is free again");
            assert_eq!(
                state.tensorlake_keys.get("leftover"),
                Some(&fingerprint_of(made_by))
            );
            assert_eq!(status_of(&two.other, "leftover").unwrap(), "running");
            assert!(two.awaits_cleanup().await && state.needs_cleanup());

            two.switch(OTHER).await;
            if role == MachineRole::Preparation {
                // The built snapshot is in the first account, so this one's
                // create is refused, after the cleanup under test.
                two.f.set_state_as_is(|state| state.prepared = None).await;
            }
            let _ = two.job(role).await;
            assert_eq!(status_of(&two.other, "leftover").unwrap(), "terminated");
            assert!(two.f.state().await.set_aside.is_empty());
            let ops = two.other.ops();
            let create = ops
                .iter()
                .position(|op| op.starts_with("create_sandbox "))
                .unwrap_or_else(|| panic!("{role:?} sent no create: {ops:?}"));
            assert!(two.other.position("terminate_sandbox leftover") < create);
        }
    }
}

/// Spec: a create without an answer that is set aside is looked for by name
/// only under the key that sent it. Under another key, a newer machine of the
/// same name keeps running and no lookup is made. Under its own key the
/// machine is found, recorded by ID and deleted.
///
/// Why: both machines have the recipe's fixed name. A lookup under the other
/// key would find the newer one and delete it while it is in use.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_create_set_aside_is_found_only_by_its_own_key() {
    for role in ROLES {
        let two = Two::new().await;
        let name = two.name(role);
        seed_sandbox(&mut two.f.api.model(), "newer", &name, "running");
        seed_sandbox(&mut two.other.model(), "late", &name, "running");
        two.f
            .set_state_as_is(move |state| {
                state.set_aside.push(SetAside::Create {
                    role,
                    sent_at: 1,
                    key: Some(fingerprint_of(OTHER)),
                });
            })
            .await;
        let retry = async |with: &str| {
            two.f
                .builds
                .retry_set_aside(&[role], RECIPE, &key(with), None)
                .await
                .unwrap()
        };
        let doubts = retry(KEY).await;
        assert!(matches!(&doubts[..], [doubt] if doubt.why == Unconfirmed::NotSeen));
        assert_eq!(two.f.state().await.set_aside.len(), 1);
        assert!(two.f.api.ops().is_empty(), "{:?}", two.f.api.ops());
        assert_eq!(status_of(&two.f.api, "newer").unwrap(), "running");

        assert!(retry(OTHER).await.is_empty());
        assert!(two.f.state().await.set_aside.is_empty());
        assert_eq!(status_of(&two.other, "late").unwrap(), "terminated");
    }
}

/// Spec: with a machine of the second account set aside and an old create of
/// the first account in the role's place, saving the second account's key ends
/// only the machine's record. A job moves the create to the list, with its
/// key. The check lists it for that key, and deleting the recipe names it.
///
/// Why: the second account still has a machine of that name, so a lookup by
/// name would answer the question about the create with the wrong machine. The
/// create's own machine would then run on with nothing pointing at it.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_machine_of_the_same_name_does_not_settle_another_keys_create() {
    for role in ROLES {
        let mut two = Two::new().await;
        two.job(MachineRole::Build).await.unwrap();
        let name = two.name(role);
        seed_sandbox(&mut two.other.model(), "aside", &name, "running");
        two.f
            .set_state_as_is(move |state| {
                put_machine(state, role, "aside", Some(OTHER));
                state.set_machine_aside(role, &MachineRecord::Id { id: "aside".into() });
                state.note_create(role, 1, fingerprint_of(KEY));
            })
            .await;
        two.switch(OTHER).await;
        two.f.set_state_as_is(|state| state.prepared = None).await;
        let _ = two.job(role).await;
        let create = SetAside::Create {
            role,
            sent_at: 1,
            key: Some(fingerprint_of(KEY)),
        };
        assert_eq!(two.f.state().await.set_aside, [create], "{role:?}");
        assert_eq!(status_of(&two.other, "aside").unwrap(), "terminated");
    }
}

/// Spec: a retired snapshot is dropped from the list when it is deleted, or
/// when "not found" comes from a key known to reach it. "Not found" from
/// another account or from an unknown key, and a refused key, keep it.
///
/// Why: a snapshot costs money by its size for as long as it exists, and the
/// list is Farhelm's only record of it.
#[farhelm_testtrace::test]
async fn a_retired_snapshot_goes_only_with_a_key_that_reaches_it() {
    for (made_with, asked_with, exists, kept) in [
        (Some(KEY), OTHER, true, Some(Unconfirmed::NotSeen)),
        (Some(KEY), KEY, false, None),
        (Some(KEY), SECOND, true, None),
        (Some(KEY), SECOND, false, Some(Unconfirmed::NotSeen)),
        (None, KEY, false, Some(Unconfirmed::NotSeen)),
        (None, KEY, true, None),
    ] {
        let two = Two::new().await;
        let id = two.f.api.model().plant_snapshot("gone");
        if !exists {
            two.f.api.model().snapshots.clear();
        }
        let recorded = id.clone();
        two.f
            .set_state_as_is(move |state| {
                if let Some(key) = made_with {
                    let key = fingerprint_of(key);
                    state.tensorlake_keys.insert(recorded.clone(), key);
                }
                state.retired_snapshots.push(recorded);
            })
            .await;
        let case = format!("{made_with:?} asked with {asked_with}, exists: {exists}");
        let doubts = two
            .f
            .builds
            .delete_retired(RECIPE, &key(asked_with))
            .await
            .unwrap();
        let why: Vec<_> = doubts.into_iter().map(|doubt| doubt.why).collect();
        assert_eq!(why, Vec::from_iter(kept.clone()), "{case}");
        let left = two.f.state().await.retired_snapshots;
        assert_eq!(left.is_empty(), kept.is_none(), "{case}");
        if kept.is_some() && exists {
            assert_eq!(two.f.snapshot_ids(), [id], "{case}");
        }
    }
    let two = Two::new().await;
    two.f
        .set_state(|state| state.retired_snapshots.push("kept".into()))
        .await;
    let doubts = two.f.builds.delete_retired(RECIPE, &key(REVOKED)).await;
    assert!(matches!(
        &doubts.unwrap()[..],
        [doubt] if matches!(doubt.why, Unconfirmed::Rejected(_))
    ));
    assert_eq!(two.f.state().await.retired_snapshots, ["kept"]);
}

/// Spec: the first answer about a machine whose key is unknown records the
/// key, before the steps that can still fail. Its "not found" then finishes
/// the deletion.
///
/// Why: records from before Farhelm kept fingerprints have none. If a deletion
/// failed after the termination, nothing could ever finish it.
#[farhelm_testtrace::test]
async fn a_machine_of_unknown_key_is_settled_by_the_first_answer() {
    let two = Two::new().await;
    seed_sandbox(&mut two.f.api.model(), "old", &two.f.builder, "running");
    two.f
        .set_state_as_is(|state| put_machine(state, MachineRole::Build, "old", None))
        .await;
    let sweep = async |with: &str| {
        two.f
            .builds
            .sweep_owned_sandbox(RECIPE, &key(with), "old", None)
            .await
    };
    let recorded = async || -> Option<KeyFingerprint> {
        two.f.state().await.tensorlake_keys.get("old").cloned()
    };
    assert!(matches!(
        sweep(OTHER).await,
        Err(Unsettled::Unconfirmed(Unconfirmed::NotSeen))
    ));
    assert_eq!(recorded().await, None);
    two.f
        .api
        .fail_once("list_snapshots ", TensorlakeError::Transport("lost".into()));
    assert!(matches!(sweep(KEY).await, Err(Unsettled::Failed(_))));
    assert_eq!(recorded().await, Some(fingerprint_of(KEY)));
    two.f.api.model().sandboxes.clear();
    sweep(KEY).await.expect("gone, by a key that reached it");
    assert_eq!(two.f.state().await, RecipeState::default());
}

// ---------------------------------------------------------------------------
// The routes: deleting a recipe, and the check before a key is saved
// ---------------------------------------------------------------------------

/// A whole helm over both accounts, with the recipe and nothing built.
struct Helm {
    harness: crate::rest_harness::Harness,
    own: Arc<MemoryApi>,
    other: Arc<MemoryApi>,
}

struct Reply {
    status: StatusCode,
    /// Whether the reply offers to forget something at Tensorlake.
    offered: bool,
    headers: axum::http::HeaderMap,
    body: String,
}

impl Reply {
    fn entries(&self) -> Vec<RecordedEntry> {
        let offer: UnconfirmedCleanup = serde_json::from_str(&self.body).unwrap();
        offer.entries
    }
}

impl Helm {
    async fn new() -> Self {
        let own = Arc::new(MemoryApi::default());
        let other = other_account();
        let harness = crate::rest_harness::FleetBuilder::new()
            .await
            .tensorlake_api(accounts(&own, &other))
            .start()
            .await;
        save_key(&harness.store, Some(KEY)).await;
        tests_support::create(&harness.store, RECIPE).await;
        Self {
            harness,
            own,
            other,
        }
    }

    async fn call(&self, method: &str, path: &str, body: Option<String>) -> Reply {
        use tower::ServiceExt as _;
        let request = axum::http::Request::builder()
            .method(method)
            .uri(path)
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(body.map_or_else(axum::body::Body::empty, axum::body::Body::from))
            .unwrap();
        let response = self.harness.router().oneshot(request).await.unwrap();
        let (status, headers) = (response.status(), response.headers().clone());
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
            .await
            .unwrap();
        Reply {
            status,
            offered: headers.contains_key(TENSORLAKE_FORGET_HEADER),
            headers,
            body: String::from_utf8(bytes.to_vec()).unwrap(),
        }
    }

    async fn delete(&self, forget: Option<Vec<RecordedEntry>>) -> Reply {
        let body = forget.map(|forget| serde_json::to_string(&ForgetEntries { forget }).unwrap());
        let path = format!("/api/tensorlake/recipes/{RECIPE}");
        self.call("DELETE", &path, body).await
    }

    async fn check(&self, typed: &str) -> Vec<RecordedEntry> {
        let body = serde_json::json!({ "api_key": typed }).to_string();
        let reply = self
            .call("POST", "/api/tensorlake/check-key", Some(body))
            .await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        assert!(!reply.body.contains(typed), "no key in a reply");
        serde_json::from_str::<KeyCheck>(&reply.body)
            .unwrap()
            .unconfirmed
    }

    async fn plant(&self, change: impl FnOnce(&mut RecipeState) + Send + 'static) {
        self.harness
            .store
            .update_tensorlake_recipe_state(RECIPE, move |_, state| change(state))
            .await
            .unwrap()
            .unwrap();
    }

    async fn state(&self) -> Option<RecipeState> {
        let row = self.harness.store.tensorlake_recipe_row(RECIPE).await;
        row.unwrap().map(|(_, state)| state)
    }

    async fn name(&self, role: MachineRole) -> String {
        let namespace = self.harness.store.registry_namespace().await.unwrap();
        machine_name(role, &helm_tag(&namespace), RECIPE)
    }

    /// Record a build machine, a preparation's old create, both current
    /// snapshots and a retired one, all made with [`KEY`], and return them as
    /// a reply lists them.
    async fn plant_all(&self) -> Vec<RecordedEntry> {
        let (build, prepare) = (
            self.name(MachineRole::Build).await,
            self.name(MachineRole::Preparation).await,
        );
        seed_sandbox(&mut self.own.model(), "machine", &build, "running");
        // The builder sweep will see its own completed snapshot in the
        // listing. It must spare it even if another machine needs consent.
        let snapshots =
            ["machine", "installed", "earlier"].map(|name| self.own.model().plant_snapshot(name));
        let [built, installed, retired] = snapshots.clone();
        self.plant(move |state| {
            put_machine(state, MachineRole::Build, "machine", Some(KEY));
            state.note_create(MachineRole::Preparation, 1, fingerprint_of(KEY));
            for id in [&built, &installed, &retired] {
                state
                    .tensorlake_keys
                    .insert(id.clone(), fingerprint_of(KEY));
            }
            state.prepared = Some(PreparedSnapshot {
                id: installed,
                source_snapshot: built.clone(),
                ..super::prepared_tests::record(now_secs())
            });
            state.snapshot = Some(BuiltSnapshot {
                id: built,
                built_at: now_secs(),
                disk_gb: 20,
                packages: vec!["git".into()],
                ..BuiltSnapshot::default()
            });
            state.retired_snapshots.push(retired);
        })
        .await;
        let machine = |role, name, record| RecordedEntry::Machine {
            recipe: RECIPE.into(),
            role,
            name,
            record,
        };
        let mut entries = vec![
            machine(
                MachineRole::Build,
                build,
                MachineRecord::Id {
                    id: "machine".into(),
                },
            ),
            machine(
                MachineRole::Preparation,
                prepare,
                MachineRecord::Create { sent_at: 1 },
            ),
        ];
        entries.extend(snapshots.map(|id| RecordedEntry::Snapshot {
            recipe: RECIPE.into(),
            id,
        }));
        entries
    }
}

/// Spec: deleting a recipe under a key that reaches none of its records
/// answers one marked 409 that lists them all, with the reason. Consent for
/// all but one forgets nothing and lists all of them again. After each of
/// these answers the recipe's current snapshots are still current. Consent for
/// everything deletes the recipe and leaves the other account's things alone.
/// With no key saved the reason says so.
///
/// Why: the user has to see everything they stop tracking, once, and nothing
/// that was not on that list may go. Cancelling the question must not cost a
/// rebuild, which is what a snapshot left on the retired list leads to.
#[farhelm_testtrace::test]
async fn deleting_a_recipe_offers_everything_unconfirmed_at_once() {
    for (key, reason) in [
        (
            Some(OTHER),
            "The saved Tensorlake API key can't see this recipe's sandboxes and snapshots",
        ),
        (
            Some(REVOKED),
            "Tensorlake rejected the API key saved in Settings → Tensorlake (HTTP 403)",
        ),
        (None, "No Tensorlake API key is saved"),
    ] {
        let helm = Helm::new().await;
        let entries = helm.plant_all().await;
        save_key(&helm.harness.store, key).await;
        let before = helm.state().await.unwrap();
        assert!(before.snapshot.is_some() && before.prepared.is_some());
        for consent in [None, Some(vec![]), Some(entries[..4].to_vec())] {
            let reply = helm.delete(consent).await;
            assert_eq!(reply.status, StatusCode::CONFLICT, "{}", reply.body);
            assert!(reply.offered);
            assert_eq!(reply.entries(), entries, "{key:?}");
            let offer: UnconfirmedCleanup = serde_json::from_str(&reply.body).unwrap();
            assert_eq!(offer.reason, reason);
            assert_eq!(helm.state().await.unwrap(), before);
        }
        let reply = helm.delete(Some(entries)).await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        assert_eq!(helm.state().await, None);
        assert_eq!(status_of(&helm.own, "machine").unwrap(), "running");
        assert_eq!(helm.own.model().snapshots.len(), 3);
        assert!(helm.own.ops().is_empty());
        if key.is_none() {
            assert!(helm.other.ops().is_empty());
        }
    }
}

/// Spec: the reason given for a recipe says what the key can't see: its
/// sandbox, its snapshot, or both, each in the plural for more than one.
///
/// Why: the reason comes before the list. "can't see it" there read as if the
/// key could not see the recipe, which is not at Tensorlake at all.
#[farhelm_testtrace::test]
fn a_reason_names_the_kinds_a_recipe_has_left() {
    let machine = |sandbox: &str| RecordedEntry::Machine {
        recipe: RECIPE.into(),
        role: MachineRole::Build,
        name: sandbox.into(),
        record: MachineRecord::Id { id: sandbox.into() },
    };
    let snapshot = |id: &str| RecordedEntry::Snapshot {
        recipe: RECIPE.into(),
        id: id.into(),
    };
    for (entries, words) in [
        (vec![machine("a")], "this recipe's sandbox"),
        (vec![machine("a"), machine("b")], "this recipe's sandboxes"),
        (vec![snapshot("s")], "this recipe's snapshot"),
        (
            vec![snapshot("s"), snapshot("t")],
            "this recipe's snapshots",
        ),
        (
            vec![machine("a"), snapshot("s"), snapshot("t")],
            "this recipe's sandbox and snapshots",
        ),
    ] {
        assert_eq!(recipe_things(&entries), words);
    }
}

/// Leave the prepared snapshot and an older, retired one out of reach.
/// A 404 on either can only be a reason to ask, since neither has a
/// fingerprint matching the saved key. Return the two entries the user
/// should see, followed by the built, prepared and retired snapshot IDs.
async fn mixed_access(helm: &Helm) -> (Vec<RecordedEntry>, String, String, String) {
    let entries = helm.plant_all().await;
    let snapshot = |at: usize| match &entries[at] {
        RecordedEntry::Snapshot { id, .. } => id.clone(),
        other => panic!("not a snapshot: {other:?}"),
    };
    let (built, installed, retired) = (snapshot(2), snapshot(3), snapshot(4));
    for id in [&installed, &retired] {
        helm.own.model().snapshots.retain(|kept| kept.id != *id);
        let (id, key) = (id.clone(), fingerprint_of(OTHER));
        helm.plant(move |state| {
            state.tensorlake_keys.insert(id, key);
        })
        .await;
    }
    assert_eq!(helm.own.model().snapshots.len(), 1);
    assert_eq!(helm.own.model().snapshots[0].id, built);
    (entries[3..].to_vec(), built, installed, retired)
}

/// Cancel must leave a usable build even when a preparation and a retired
/// snapshot need consent. Deleting the builder used to delete its snapshot
/// before the user got to answer.
#[farhelm_testtrace::test]
async fn mixed_access_keeps_the_reachable_built_snapshot() {
    let helm = Helm::new().await;
    let (doubts, built, installed, retired) = mixed_access(&helm).await;
    let before = helm.state().await.unwrap();
    let reply = helm.delete(None).await;
    assert_eq!((reply.status, reply.offered), (StatusCode::CONFLICT, true));
    assert_eq!(reply.entries(), doubts);
    let api = &helm.own;
    let sweep = api.position(&format!("delete_snapshot {retired}"));
    assert!(api.position("list_snapshots ") < sweep);
    for id in [&built, &installed] {
        assert!(sweep < api.position(&format!("get_snapshot {id}")));
    }
    assert_eq!(api.count("delete_snapshot"), 1, "{:?}", api.ops());
    assert_eq!(api.model().snapshots[0].id, built);
    let after = helm.state().await.unwrap();
    assert_eq!(after.snapshot, before.snapshot);
    assert_eq!(after.prepared, before.prepared);
    assert_eq!(after.retired_snapshots, [retired]);
    assert_eq!(after.tensorlake_keys[&built], fingerprint_of(KEY));
    assert_eq!(after.tensorlake_keys[&installed], fingerprint_of(OTHER));
}

/// The same question with a missing build must leave its preparation
/// retired. This time the key that made the build confirms its absence,
/// so offering a launch from it would guarantee a failure.
#[farhelm_testtrace::test]
async fn a_deleted_snapshot_does_not_come_back_with_the_question() {
    let helm = Helm::new().await;
    let (doubts, built, installed, retired) = mixed_access(&helm).await;
    helm.own.model().delete_snapshot(&built).unwrap();
    // A legacy preparation has no fingerprint. The same 404 that settles
    // the build cannot settle the preparation.
    let legacy = installed.clone();
    helm.plant(move |state| {
        state.tensorlake_keys.remove(&legacy);
    })
    .await;
    assert_eq!(
        helm.state().await.unwrap().tensorlake_keys[&built],
        fingerprint_of(KEY)
    );
    let reply = helm.delete(None).await;
    assert_eq!((reply.status, reply.offered), (StatusCode::CONFLICT, true));
    let offered = reply.entries();
    assert_eq!(offered.len(), doubts.len());
    for doubt in doubts {
        assert!(offered.contains(&doubt));
    }
    assert!(helm.own.ops().contains(&format!("get_snapshot {built}")));
    assert_eq!(helm.own.count("delete_snapshot"), 1);
    let state = helm.state().await.unwrap();
    assert_eq!((state.snapshot, state.prepared), (None, None));
    assert_eq!(state.retired_snapshots, [retired, installed]);
    assert!(!state.tensorlake_keys.contains_key(&built));
}

/// A lookup can find a machine just before the key loses permission to
/// stop it. Consent for the old create cannot cover the newly identified
/// machine or allow either current layer to be deleted.
#[farhelm_testtrace::test]
async fn a_recovered_machine_needs_consent_by_id() {
    let helm = Helm::new().await;
    let entries = helm.plant_all().await;
    let role = MachineRole::Preparation;
    let name = helm.name(role).await;
    seed_sandbox(&mut helm.own.model(), "late", &name, "running");
    helm.plant(move |state| state.set_machine_aside(role, &MachineRecord::Create { sent_at: 1 }))
        .await;
    let before = helm.state().await.unwrap();
    helm.own.fail_once(
        "terminate_sandbox late",
        TensorlakeError::Auth {
            status: 403,
            message: String::new(),
        },
    );
    let reply = helm.delete(Some(entries)).await;
    assert!(reply.offered, "{}", reply.body);
    assert_eq!(
        reply.entries(),
        [RecordedEntry::Machine {
            recipe: RECIPE.into(),
            role,
            name,
            record: MachineRecord::Id { id: "late".into() }
        }]
    );
    let after = helm.state().await.unwrap();
    assert_eq!(after.snapshot, before.snapshot);
    assert_eq!(after.prepared, before.prepared);
    assert_eq!(helm.own.count("delete_snapshot"), 1);
}

/// The saved key reaches the pair and its builder. Only a set-aside
/// preparer in the other account should need consent. Use another key of
/// the first account so that successful lookups have new evidence to save.
async fn inaccessible_preparer(helm: &Helm) -> (RecordedEntry, RecipeState) {
    helm.plant_all().await;
    let role = MachineRole::Preparation;
    let name = helm.name(role).await;
    seed_sandbox(&mut helm.other.model(), "aside", &name, "running");
    let record = MachineRecord::Id { id: "aside".into() };
    let aside = record.clone();
    helm.plant(move |state| {
        state.note_machine(role, "aside".into(), fingerprint_of(OTHER));
        state.set_machine_aside(role, &aside);
    })
    .await;
    save_key(&helm.harness.store, Some(SECOND)).await;
    let state = helm.state().await.unwrap();
    assert_eq!(state.set_aside[0].record(), record);
    assert_eq!(
        state.prepared.as_ref().unwrap().source_snapshot,
        state.snapshot.as_ref().unwrap().id
    );
    (
        RecordedEntry::Machine {
            recipe: RECIPE.into(),
            role,
            name,
            record,
        },
        state,
    )
}

/// The machine question holds back both paid snapshots. Cancel sends
/// nothing, so the state at the reply must already be safe. If the key
/// loses access to the preparation before confirmation, ask again and
/// still spare the build. When access returns, delete both normally.
#[farhelm_testtrace::test]
async fn a_machine_question_preserves_both_current_snapshots() {
    let helm = Helm::new().await;
    let (aside, before) = inaccessible_preparer(&helm).await;
    let built = &before.snapshot.as_ref().unwrap().id;
    let installed = &before.prepared.as_ref().unwrap().id;
    let retired = &before.retired_snapshots[0];
    let reply = helm.delete(None).await;
    assert_eq!((reply.status, reply.offered), (StatusCode::CONFLICT, true));
    assert_eq!(reply.entries(), std::slice::from_ref(&aside));
    let api = &helm.own;
    let sweep = api.position(&format!("delete_snapshot {retired}"));
    assert!(api.position("terminate_sandbox machine") < api.position("terminate_sandbox aside"));
    assert!(api.position("terminate_sandbox aside") < sweep);
    let kept = helm.state().await.unwrap();
    assert_eq!(kept.snapshot, before.snapshot);
    assert_eq!(kept.prepared, before.prepared);
    assert_eq!(kept.set_aside, before.set_aside);
    assert!(kept.retired_snapshots.is_empty());
    for id in [built, installed] {
        assert!(sweep < api.position(&format!("get_snapshot {id}")));
        assert_eq!(kept.tensorlake_keys[id], fingerprint_of(SECOND));
        assert!(api.model().snapshots.iter().any(|s| s.id == *id));
    }
    assert_eq!(api.count("delete_snapshot"), 1);
    api.fail_once(
        &format!("get_snapshot {installed}"),
        TensorlakeError::Auth {
            status: 403,
            message: String::new(),
        },
    );
    let changed = helm.delete(Some(reply.entries())).await;
    assert_eq!(
        (changed.status, changed.offered),
        (StatusCode::CONFLICT, true)
    );
    let snapshot = RecordedEntry::Snapshot {
        recipe: RECIPE.into(),
        id: installed.clone(),
    };
    assert_eq!(changed.entries(), [aside, snapshot]);
    assert_eq!(helm.state().await.unwrap(), kept);
    assert_eq!(api.count("delete_snapshot"), 1);
    let before_retry = api.ops().len();

    let done = helm.delete(Some(changed.entries())).await;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    let calls = api.ops();
    let retry = &calls[before_retry..];
    assert_eq!(retry.len(), 5, "{retry:?}");
    assert_eq!(retry[0], "terminate_sandbox aside");
    for id in [built, installed] {
        assert!(
            retry[1..3].contains(&format!("get_snapshot {id}")),
            "{retry:?}"
        );
    }
    assert_eq!(
        retry[3..],
        [
            format!("delete_snapshot {installed}"),
            format!("delete_snapshot {built}")
        ]
    );
    assert_eq!(helm.state().await, None);
    assert!(api.model().snapshots.is_empty());
    assert_eq!(status_of(&helm.other, "aside").unwrap(), "running");
}

/// A machine the key cannot see would normally prompt. An outage looking
/// up either snapshot takes precedence, even with consent for that machine.
/// Deleting the other snapshot first would make a retry needlessly lossy.
#[farhelm_testtrace::test]
async fn a_snapshot_lookup_outage_overrides_the_machine_question() {
    for prepared in [false, true] {
        let helm = Helm::new().await;
        let (aside, before) = inaccessible_preparer(&helm).await;
        let id = if prepared {
            &before.prepared.as_ref().unwrap().id
        } else {
            &before.snapshot.as_ref().unwrap().id
        };
        let lookup = format!("get_snapshot {id}");
        helm.own
            .fail_once(&lookup, TensorlakeError::Transport("lookup outage".into()));
        let reply = helm.delete(Some(vec![aside])).await;
        assert!(
            !reply.status.is_success() && !reply.offered,
            "{}",
            reply.body
        );
        assert!(reply.body.contains("lookup outage"), "{}", reply.body);
        assert!(helm.own.ops().contains(&lookup));
        assert!(
            helm.own
                .ops()
                .contains(&format!("delete_snapshot {}", before.retired_snapshots[0]))
        );
        assert_eq!(helm.own.count("delete_snapshot"), 1);
        let kept = helm.state().await.unwrap();
        assert_eq!(kept.snapshot, before.snapshot);
        assert_eq!(kept.prepared, before.prepared);
        assert_eq!(kept.set_aside, before.set_aside);
        assert!(kept.retired_snapshots.is_empty());
    }
}

/// Spec: if Tensorlake deletes a snapshot and Farhelm cannot record that, the
/// recipe's deletion fails like any other. It offers nothing to forget.
///
/// Why: the key did see the snapshot. The question would say that it did not,
/// and lead the user to look for a key that is not missing.
#[farhelm_testtrace::test]
async fn an_unrecorded_snapshot_deletion_is_a_failure_and_no_question() {
    let helm = Helm::new().await;
    helm.plant(|state| state.retired_snapshots.push("gone".into()))
        .await;
    helm.plant(|state| {
        state
            .tensorlake_keys
            .insert("gone".into(), fingerprint_of(KEY));
    })
    .await;
    // Refuses exactly the write that takes a snapshot off the retired list.
    helm.harness
        .store
        .connection_for_test()
        .lock()
        .execute_batch(
            "CREATE TEMP TRIGGER refuse_unlisting BEFORE UPDATE OF state_json ON tensorlake_recipes
             WHEN coalesce(json_array_length(NEW.state_json, '$.retired_snapshots'), 0)
                < json_array_length(OLD.state_json, '$.retired_snapshots')
             BEGIN SELECT RAISE(ABORT, 'injected failure'); END;",
        )
        .unwrap();
    let reply = helm.delete(None).await;
    assert!(!reply.status.is_success());
    assert!(!reply.offered, "{}", reply.body);
    assert!(
        reply.body.contains("could not record that a snapshot"),
        "{}",
        reply.body
    );
    assert_eq!(helm.state().await.unwrap().retired_snapshots, ["gone"]);
}

/// Spec: with consent, the deletion is still tried first. A key that works by
/// then deletes everything. An entry that became unconfirmable after the
/// question is kept, with everything else, and the question comes again.
///
/// Why: consent covers what the user read, not whatever is recorded later.
#[farhelm_testtrace::test]
async fn consent_covers_only_what_the_question_named() {
    let helm = Helm::new().await;
    let entries = helm.plant_all().await;
    save_key(&helm.harness.store, Some(OTHER)).await;
    helm.plant(|state| state.retired_snapshots.push("newcomer".into()))
        .await;
    let reply = helm.delete(Some(entries.clone())).await;
    assert_eq!((reply.status, reply.offered), (StatusCode::CONFLICT, true));
    assert_eq!(reply.entries().len(), 6);
    assert_eq!(helm.state().await.unwrap().retired_snapshots.len(), 2);

    helm.plant(|state| state.retired_snapshots.retain(|id| id != "newcomer"))
        .await;
    save_key(&helm.harness.store, Some(KEY)).await;
    let reply = helm.delete(Some(entries)).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(status_of(&helm.own, "machine").unwrap(), "terminated");
    assert!(helm.own.model().snapshots.is_empty());
}

/// Spec: another key of the same account deletes a recipe without a question.
/// A recipe that records only a machine set aside is not deleted without a key,
/// and counts as awaiting deletion, which also blocks an import.
///
/// Why: replacing a key within an account is the ordinary case and must cost
/// nothing. A set-aside machine is on no other list, so a field forgotten in
/// one of these checks would lose it silently.
#[farhelm_testtrace::test]
async fn a_second_key_deletes_and_a_set_aside_machine_counts() {
    let helm = Helm::new().await;
    helm.plant_all().await;
    // Only what has an ID: the create is settled by the key that sent it.
    helm.plant(|state| state.clear_create(MachineRole::Preparation))
        .await;
    save_key(&helm.harness.store, Some(SECOND)).await;
    let reply = helm.delete(None).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(status_of(&helm.own, "machine").unwrap(), "terminated");

    let helm = Helm::new().await;
    helm.plant(|state| {
        put_machine(state, MachineRole::Preparation, "aside", Some(KEY));
        let record = MachineRecord::Id { id: "aside".into() };
        state.set_machine_aside(MachineRole::Preparation, &record);
    })
    .await;
    save_key(&helm.harness.store, None).await;
    assert!(helm.state().await.unwrap().needs_cleanup());
    let reply = helm.delete(None).await;
    assert_eq!((reply.status, reply.offered), (StatusCode::CONFLICT, true));
    assert_eq!(reply.entries().len(), 1);
    assert!(helm.state().await.is_some());
}

/// A preparation requested moments ago can still appear after a negative
/// lookup. Even the key that sent it must stop before deleting either
/// reachable snapshot or offering to forget the request.
#[farhelm_testtrace::test]
async fn a_recent_preparation_keeps_the_pair_under_its_own_key() {
    let helm = Helm::new().await;
    helm.plant_all().await;
    let role = MachineRole::Preparation;
    let name = helm.name(role).await;
    helm.plant(move |state| state.note_create(role, now_secs(), fingerprint_of(KEY)))
        .await;
    let before = helm.state().await.unwrap();
    assert!(before.snapshot.is_some() && before.prepared.is_some());
    assert!(before.create_sent_at(role).is_some());
    let reply = helm.delete(None).await;
    assert!(
        !reply.status.is_success() && !reply.offered,
        "{}",
        reply.body
    );
    assert!(
        reply.body.contains("try again in a few minutes"),
        "{}",
        reply.body
    );
    assert!(helm.own.ops().contains(&format!("get_sandbox {name}")));
    assert_eq!(helm.own.count("delete_snapshot"), 0);
    let kept = helm.state().await.unwrap();
    assert_eq!(kept.snapshot, before.snapshot);
    assert_eq!(kept.prepared, before.prepared);
    assert_eq!(kept.create_sent_at(role), before.create_sent_at(role));
}

/// Spec: an outage, an account that cannot be read, and a create within its 15
/// minutes end a recipe's deletion without an offer, and nothing is forgotten
/// even with consent. A body that is not a consent answers 400, and an empty
/// one with a JSON content type is an ordinary Delete.
///
/// Why: in each case trying again may still delete everything, so a question
/// about forgetting it would mislead.
#[farhelm_testtrace::test]
async fn an_ordinary_failure_of_a_recipe_delete_offers_nothing() {
    for what in [
        "outage",
        "unreadable",
        "recent, other key",
        "recent, no key",
    ] {
        let helm = Helm::new().await;
        let entries = helm.plant_all().await;
        let key = (what != "recent, no key").then_some(OTHER);
        save_key(&helm.harness.store, key).await;
        match what {
            "outage" => helm
                .other
                .fail_once("terminate_sandbox machine", TensorlakeError::Decode),
            "unreadable" => break_account(&helm.harness.store).await,
            _ => {
                helm.plant(|state| {
                    let key = fingerprint_of(KEY);
                    state.note_create(MachineRole::Preparation, now_secs(), key);
                })
                .await;
            }
        }
        let before = helm.state().await.unwrap();
        assert!(before.snapshot.is_some() && before.prepared.is_some());
        let reply = helm.delete(Some(entries)).await;
        assert!(!reply.status.is_success(), "{what}");
        assert!(!reply.offered, "{what}: {}", reply.body);
        assert_eq!(helm.state().await.unwrap(), before, "{what}");
        assert_eq!(helm.other.count("delete_snapshot"), 0, "{what}");
        assert!(helm.own.ops().is_empty(), "{what}");
        if key.is_none() {
            assert!(helm.other.ops().is_empty());
        }
    }

    let helm = Helm::new().await;
    let path = format!("/api/tensorlake/recipes/{RECIPE}");
    let reply = helm
        .call("DELETE", &path, Some("{\"forget\":1}".into()))
        .await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{}", reply.body);
    let reply = helm.delete(None).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(
        !reply
            .headers
            .contains_key(RECIPE_CAPTURE_CONFIRMATION_HEADER)
    );
}

/// Record a host's sandbox `id` in the first account, made with `key`.
async fn plant_host(helm: &Helm, id: &'static str, key: Option<&str>) -> crate::store::HostId {
    let name = format!("farhelm-host-k7q2-{id}-aaaa");
    seed_sandbox(&mut helm.own.model(), id, &name, "running");
    let store = &helm.harness.store;
    let host =
        crate::tensorlake::hosts::test_support::plant(store, id, &name, RECIPE, Some(id)).await;
    let key = key.map(|key| fingerprint_of(key).as_str().to_string());
    store
        .conn()
        .call("record the host's key fixture", move |conn| {
            conn.execute(
                "UPDATE hosts SET tensorlake_key_fingerprint = ?2 WHERE id = ?1",
                rusqlite::params![host, key],
            )?;
            Ok(())
        })
        .await
        .unwrap();
    host
}

/// Spec: the check of a typed key lists, in one list, every recorded host
/// sandbox, machine, create and snapshot that the key was not seen to reach,
/// whether Tensorlake says "not found", refuses the key or fails. A key of the
/// same account lists only the create it did not send. It saves no key, and
/// records nothing about the typed one.
///
/// Why: this list is what the user decides on before they lose sight of
/// something that costs money.
#[farhelm_testtrace::test]
async fn the_key_check_lists_what_a_typed_key_does_not_reach() {
    let helm = Helm::new().await;
    let mut expected = vec![RecordedEntry::HostSandbox {
        name: "farhelm-host-k7q2-host-aaaa".into(),
    }];
    plant_host(&helm, "host", Some(KEY)).await;
    expected.extend(helm.plant_all().await);
    let before = helm.state().await;
    for typed in [OTHER, REVOKED] {
        assert_eq!(helm.check(typed).await, expected, "{typed}");
    }
    let create = expected[2].clone();
    assert_eq!(helm.check(SECOND).await, [create]);
    helm.own
        .fail_once("get_sandbox host", TensorlakeError::Decode);
    assert_eq!(helm.check(SECOND).await.len(), 2, "an outage counts too");

    assert_eq!(helm.state().await, before);
    let saved = helm.harness.store.tensorlake_config().await.unwrap();
    assert_eq!(saved.api_key().unwrap().expose(), KEY);
}

/// The key check still warns about every billed resource when it can't
/// read the recipe's definition. Saving the old key's fingerprint needs
/// that definition, so a failed write must leave the answer intact.
#[farhelm_testtrace::test]
async fn the_key_check_includes_snapshots_of_an_unreadable_recipe() {
    let helm = Helm::new().await;
    let expected = helm.plant_all().await;
    helm.plant(|state| state.tensorlake_keys.clear()).await;
    let before = helm.state().await.unwrap();
    assert!(before.tensorlake_keys.is_empty());
    let store = &helm.harness.store;
    tests_support::replace_spec(store, RECIPE, "{}").await;
    assert!(store.tensorlake_recipe_spec(RECIPE).await.is_err());

    assert_eq!(helm.check(OTHER).await, expected);
    assert!(
        !crate::test_capture::matching(
            &crate::test_capture::current(),
            "could not record which Tensorlake key reaches an entry",
        )
        .is_empty()
    );
    assert_eq!(
        store.tensorlake_recipe_state(RECIPE).await.unwrap(),
        Some(before)
    );
}

/// Spec: with nothing recorded, or for the key that is already saved, the
/// check asks Tensorlake nothing and lists nothing. A key that Save would
/// refuse is refused, without repeating it.
///
/// Why: most saves have nothing at stake, and must not wait for Tensorlake.
#[farhelm_testtrace::test]
async fn the_key_check_asks_nothing_without_a_need() {
    let helm = Helm::new().await;
    assert_eq!(helm.check(OTHER).await, []);
    helm.plant_all().await;
    assert_eq!(helm.check(KEY).await, []);
    assert!(helm.own.ops().is_empty() && helm.other.ops().is_empty());

    let body = r#"{"api_key":"two words of secret"}"#.to_string();
    let reply = helm
        .call("POST", "/api/tensorlake/check-key", Some(body))
        .await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert!(!reply.body.contains("secret"), "{}", reply.body);
}

/// Spec: for entries whose key is unknown, the check also asks with the key
/// still saved, and records that key where it answers. If the user cancels and
/// the sandbox then disappears, deleting the host under the saved key needs no
/// question.
///
/// Why: after the save that key is gone. This is the last moment at which it
/// can vouch for an old entry, and without that a later "not found" could
/// never count.
#[farhelm_testtrace::test]
async fn the_key_check_settles_old_entries_with_the_saved_key() {
    let helm = Helm::new().await;
    let host = plant_host(&helm, "host", None).await;
    helm.plant_all().await;
    helm.plant(|state| state.tensorlake_keys.clear()).await;
    helm.check(OTHER).await;
    let state = helm.state().await.unwrap();
    assert_eq!(
        state.tensorlake_keys.len(),
        4,
        "the machine and the snapshots"
    );
    assert!(
        state
            .tensorlake_keys
            .values()
            .all(|recorded| *recorded == fingerprint_of(KEY))
    );

    helm.own.model().sandboxes.clear();
    let reply = helm
        .call("DELETE", &format!("/api/hosts/{host}"), None)
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
}

/// Spec: noting a key for a host's sandbox without `replace` fills an unknown
/// key only. With it, the new key takes the place of the old one.
///
/// Why: the check of a typed key can answer 20 seconds late. If it put the
/// earlier key back over a newer one, a later "not found" would count as
/// unconfirmed, and Hosts would ask about a sandbox that is known to be gone.
#[farhelm_testtrace::test]
async fn a_late_key_check_keeps_a_newer_key_of_a_host() {
    let helm = Helm::new().await;
    let host = plant_host(&helm, "host", None).await;
    let store = &helm.harness.store;
    for (key, replace, recorded, now) in [
        (KEY, false, true, KEY),
        (OTHER, false, false, KEY),
        (OTHER, true, true, OTHER),
    ] {
        let key = fingerprint_of(key);
        let noted = store.note_tensorlake_key(host, "host", &key, replace);
        assert_eq!(noted.await.unwrap(), recorded, "{key:?} {replace}");
        let hosts = store.list_hosts().await.unwrap();
        let row = hosts.into_iter().find(|row| row.id == host).unwrap();
        assert_eq!(row.tensorlake.unwrap().key, Some(fingerprint_of(now)));
    }
}

/// Spec: with a machine of the second account set aside, an old create of the
/// first account stays on the list for the second account's key, although that
/// account has a machine of the create's name. Deleting the recipe names it
/// too, and deletes the machine.
///
/// Why: the name alone does not say whose machine answered.
#[farhelm_testtrace::test]
async fn a_shared_name_never_vouches_for_a_create() {
    for role in ROLES {
        let helm = Helm::new().await;
        let name = helm.name(role).await;
        seed_sandbox(&mut helm.other.model(), "aside", &name, "running");
        helm.plant(move |state| {
            put_machine(state, role, "aside", Some(OTHER));
            state.set_machine_aside(role, &MachineRecord::Id { id: "aside".into() });
            state.note_create(role, 1, fingerprint_of(KEY));
        })
        .await;
        let create = RecordedEntry::Machine {
            recipe: RECIPE.into(),
            role,
            name,
            record: MachineRecord::Create { sent_at: 1 },
        };
        assert_eq!(
            helm.check(OTHER).await,
            std::slice::from_ref(&create),
            "{role:?}"
        );
        save_key(&helm.harness.store, Some(OTHER)).await;
        let reply = helm.delete(None).await;
        assert!(reply.offered, "{}", reply.body);
        assert_eq!(reply.entries(), [create], "{role:?}");
        assert_eq!(status_of(&helm.other, "aside").unwrap(), "terminated");
    }
}

/// Spec: the check answers within the host reply bound while Tensorlake does
/// not answer, and lists what it could not ask about.
///
/// Why: the user waits in the settings form for it.
#[farhelm_testtrace::test]
async fn the_key_check_ends_at_the_reply_bound() {
    let helm = Helm::new().await;
    let expected = helm.plant_all().await;
    helm.own
        .hang
        .store(true, std::sync::atomic::Ordering::SeqCst);
    tokio::time::pause();
    let started = tokio::time::Instant::now();
    assert_eq!(helm.check(SECOND).await, expected);
    assert_eq!(
        started.elapsed().as_secs(),
        crate::sessions::HOST_REPLY_BOUND.as_secs()
    );
}
