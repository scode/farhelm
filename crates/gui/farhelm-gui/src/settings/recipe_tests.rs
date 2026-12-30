//! Settings → Recipes tests. Pure status tests pair a recipe definition with
//! its account history. The fake helm tests push both collections, exercise
//! the API key gate, and follow builds and failed reads through recovery.
//!
//! The dialog is opened from the gear as in the dialog's own tests (`super::tests`), whose helpers these share. Every
//! step ends in one of the shared harness's step helpers, so the focus and layer invariants are checked after each.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::recipes::{
    BuildStep, BuildView, PrepareView, RecipeBase, RecipeSize, RecipeView, SnapshotView, Tunnel,
};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionMeta, CollectionState, KeyedEntry,
    Preferences,
};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::Section;
use super::recipe_place_tests::{account_place, places_changes, places_state, push_places};
use super::recipes::{self, BuildAction, SnapshotStatus, Tone, line_texts, summary};
use super::tests::{
    available, drawn, fill, label_of, open_rail, open_rail_with, open_settings, painted,
    section_button, sent,
};
use crate::host_text::tests::{painted_words, paints_isolated};
use crate::local_time::{self, Zone};
use crate::operations::{OpKey, Work};
use crate::session;
use crate::test_support::{
    advance, center, click, click_before_redraw, focused_id, frame, keys, meta, settle,
    show_next_frame,
};

// ---- A row's words, from its view alone ---------------------------------------------------------------------------

/// [`recipes::snapshot_status`] with build and failure times in UTC unless the test pins another zone.
fn snapshot_status(view: &RecipeView) -> SnapshotStatus {
    recipes::snapshot_status(view, &details(view), view.cleanup_pending, Zone::UTC)
}

/// Pure formatting tests describe a single history. Use the same fixture
/// for the current recipe definition and the place's typed build details.
pub(super) fn details(view: &RecipeView) -> farhelm_proto::TensorlakeRecipeDetails {
    farhelm_proto::TensorlakeRecipeDetails {
        snapshot: view.snapshot.clone(),
        build: view.build.clone(),
        prepared: view.prepared.clone(),
        preparation: view.preparation.clone(),
    }
}

/// A recipe on `base` with `tunnels` tunnels and nothing built, so the list's wording can be checked without a window.
pub(super) fn view(base: RecipeBase, tunnels: usize) -> RecipeView {
    RecipeView {
        label: None,
        name: "rust-dev".into(),
        size: Some(RecipeSize {
            cpus: 4,
            memory_gb: 8,
            disk_gb: 50,
        }),
        base,
        packages: Vec::new(),
        claude: None,
        codex: None,
        github_token_credential: None,
        tunnels: (0..tunnels)
            .map(|n| Tunnel {
                sandbox_port: 8000 + n as u16,
                host: "lb.internal".into(),
                port: 8000,
            })
            .collect(),
        snapshot: None,
        build: BuildView::Idle,
        prepared: None,
        preparation: PrepareView::Idle,
        cleanup_pending: false,
    }
}

/// A managed Ubuntu recipe whose packages match [`built`]'s, with `snapshot` and `build`: individual tests change one
/// input to make the snapshot stale.
fn managed(snapshot: Option<SnapshotView>, build: BuildView) -> RecipeView {
    RecipeView {
        snapshot,
        build,
        packages: vec!["git".into(), "ripgrep".into()],
        ..view(RecipeBase::ManagedUbuntu, 0)
    }
}

/// A snapshot built 2026-11-03 14:02:05 UTC with `packages` on 50 GB.
pub(super) fn built(packages: &[&str]) -> SnapshotView {
    SnapshotView {
        id: "snap1".into(),
        built_at: 1_793_714_525,
        base: RecipeBase::ManagedUbuntu,
        disk_gb: 50,
        packages: packages.iter().map(|p| p.to_string()).collect(),
        claude_version: Some("2.0.1 (Claude Code)".into()),
        codex_version: Some("codex-cli 0.40.0".into()),
    }
}

/// An ordinary line, for comparing with [`line_texts`].
fn plain(text: &str) -> (Tone, String) {
    (Tone::Plain, text.into())
}

/// The summary identifies supported providers even when there are no container hosts to list.
/// Settings and Add host show both counts, including zero, so the user can tell whether a
/// recipe will open any tunnels before choosing it.
#[test]
fn summaries_follow_the_mockup() {
    let packages = |n: usize| RecipeView {
        packages: (0..n).map(|n| format!("pkg{n}")).collect(),
        ..view(RecipeBase::ManagedUbuntu, 1)
    };
    assert_eq!(
        summary(&packages(12)),
        "4 CPU · 8 GB RAM · 50 GB disk · Base: Managed Ubuntu (Tensorlake and Podman) · 12 packages · 1 tunnel"
    );
    let mut one_package = packages(1);
    one_package.tunnels = view(RecipeBase::ManagedUbuntu, 2).tunnels;
    assert_eq!(
        summary(&one_package),
        "4 CPU · 8 GB RAM · 50 GB disk · Base: Managed Ubuntu (Tensorlake and Podman) · 1 package · 2 tunnels"
    );
    assert_eq!(
        summary(&view(
            RecipeBase::TensorlakeImage {
                image: "team-base".into()
            },
            0
        )),
        "4 CPU · 8 GB RAM · 50 GB disk · Base: your image team-base (Tensorlake only) · 0 packages · 0 tunnels"
    );
    assert_eq!(
        summary(&view(
            RecipeBase::TensorlakeSnapshot {
                snapshot_id: "abc123".into()
            },
            0
        )),
        "4 CPU · 8 GB RAM · 50 GB disk · Base: your snapshot abc123 (Tensorlake only) · 0 packages · 0 tunnels"
    );
}

/// A container base belongs to another provider, so offering Build here would start Tensorlake work for a recipe
/// Tensorlake cannot run, and the helm would refuse it. Specified (the old
/// `container_bases_explain_their_provider_and_offer_no_tensorlake_build`): the summary names the image and its login
/// account as Podman only and omits even a saved size. A retained snapshot still explains the
/// base change, and changed packages, but its disk requirement has no bearing on the container. Neither warning says to
/// rebuild the snapshot, since the row offers no way to.
#[test]
fn container_bases_explain_their_provider_and_offer_no_tensorlake_build() {
    let mut recipe = view(
        RecipeBase::ContainerImage {
            reference: "example.test/team/dev:latest".into(),
            user: "dev".into(),
        },
        0,
    );
    recipe.snapshot = Some(built(&[]));
    recipe.size.as_mut().unwrap().disk_gb = 20;
    assert_eq!(
        summary(&recipe),
        "Base: container image example.test/team/dev:latest as dev (Podman only) · 0 packages · 0 tunnels"
    );
    recipe.packages = vec!["jq".into()];
    let status = snapshot_status(&recipe);
    let warnings: Vec<String> = line_texts(&status)
        .into_iter()
        .filter(|(tone, text)| *tone == Tone::Warning && text.contains("changed"))
        .map(|(_, text)| text)
        .collect();
    assert_eq!(
        warnings,
        [
            "Base changed since this snapshot was built",
            "Packages changed since this snapshot was built"
        ]
    );
    assert!(
        !line_texts(&status)
            .iter()
            .any(|(_, text)| text.contains("Disk size"))
    );
    assert_eq!(status.action, None);
    assert!(
        line_texts(&status).contains(&(
            Tone::Warning,
            "This recipe's base cannot run on Tensorlake".into()
        )),
        "{:?}",
        line_texts(&status)
    );
}

/// A failed rebuild leaves the previous snapshot in place. Settings and New sandbox must date the failure
/// separately from that snapshot, in the same local zone, even across midnight.
#[test]
fn snapshot_failure_shows_the_local_minute() {
    let recipe = managed(
        Some(built(&["ripgrep", "git"])),
        BuildView::Failed {
            step: BuildStep::Packages,
            message: "no space".into(),
            at: 1_793_750_400,
        },
    );
    let status = recipes::snapshot_status(
        &recipe,
        &details(&recipe),
        recipe.cleanup_pending,
        Zone::fixed(-5 * 3_600),
    );
    let failure = "Snapshot build failed at 2026-11-03 19:00 while installing packages (step 5 of 9): no space";
    assert_eq!(line_texts(&status)[1], (Tone::Error, failure.into()));
}

/// This is the whole status vocabulary of the list, settled with the user in the old app: each state must offer
/// exactly the build the helm accepts, and say what the user would otherwise have to find out from a bill. Specified
/// (the old `snapshot_status_follows_the_build_state`): with no snapshot, "No snapshot yet" and Build; built, when (to
/// the minute, in the viewer's local time, with no zone named) and with which agents, and Rebuild; a running build
/// keeps the built line, adds its step as "step n of 9", pulses, and offers nothing; a failed one names its time, step and
/// the reason, with Retry; an interrupted one offers Retry; changed packages (in any order counts as unchanged) and a
/// smaller disk warn, and pending cleanup adds a muted line; image and snapshot bases offer the same build as managed
/// Ubuntu.
#[test]
fn snapshot_status_follows_the_build_state() {
    let idle = snapshot_status(&managed(None, BuildView::Idle));
    assert_eq!(
        (line_texts(&idle), idle.running(), idle.action),
        (
            vec![plain("No snapshot yet")],
            false,
            Some(BuildAction::Build)
        )
    );

    let built_line = "Snapshot built 2026-11-03 14:02 · 2.0.1 (Claude Code) · codex-cli 0.40.0";
    let rebuilt = snapshot_status(&managed(Some(built(&["ripgrep", "git"])), BuildView::Idle));
    assert_eq!(
        (line_texts(&rebuilt), rebuilt.action),
        (vec![plain(built_line)], Some(BuildAction::Rebuild))
    );
    let recipe = managed(Some(built(&["ripgrep", "git"])), BuildView::Idle);
    let west = recipes::snapshot_status(
        &recipe,
        &details(&recipe),
        recipe.cleanup_pending,
        Zone::fixed(-15 * 3_600),
    );
    assert_eq!(
        line_texts(&west),
        vec![plain(
            "Snapshot built 2026-11-02 23:02 · 2.0.1 (Claude Code) · codex-cli 0.40.0"
        )],
        "fifteen hours west of UTC the build was the evening before"
    );

    let building = snapshot_status(&managed(
        Some(built(&["git", "ripgrep"])),
        BuildView::Building {
            step: BuildStep::Packages,
            started_at: 1,
        },
    ));
    assert_eq!(
        (line_texts(&building), building.running(), building.action),
        (
            vec![
                plain(built_line),
                plain("Building snapshot: installing packages (step 5 of 9)")
            ],
            true,
            None
        )
    );

    let failed = snapshot_status(&managed(
        None,
        BuildView::Failed {
            step: BuildStep::Packages,
            message: "E: Unable to locate package nope".into(),
            at: 1,
        },
    ));
    assert_eq!(
        (line_texts(&failed), failed.action),
        (
            vec![(
                Tone::Error,
                "Snapshot build failed at 1970-01-01 00:00 while installing packages (step 5 of 9): E: Unable to locate package nope"
                    .into()
            )],
            Some(BuildAction::Retry)
        )
    );

    let interrupted = snapshot_status(&managed(None, BuildView::Interrupted { started_at: 1 }));
    assert_eq!(interrupted.action, Some(BuildAction::Retry));

    let mut stale = managed(Some(built(&["git"])), BuildView::Idle);
    stale.size.as_mut().unwrap().disk_gb = 40;
    stale.cleanup_pending = true;
    let stale = line_texts(&snapshot_status(&stale));
    assert!(
        stale[1].0 == Tone::Warning && stale[1].1.starts_with("Packages changed"),
        "{stale:?}"
    );
    assert!(
        stale[2].0 == Tone::Warning
            && stale[2]
                .1
                .starts_with("Disk size is now 40 GB, smaller than this snapshot's 50 GB"),
        "{stale:?}"
    );
    assert_eq!(stale[3].0, Tone::Muted);

    for base in [
        RecipeBase::TensorlakeImage {
            image: "team-base".into(),
        },
        RecipeBase::TensorlakeSnapshot {
            snapshot_id: "abc".into(),
        },
    ] {
        let status = snapshot_status(&view(base, 0));
        assert_eq!(
            (line_texts(&status), status.action),
            (vec![plain("No snapshot yet")], Some(BuildAction::Build))
        );
    }
}

/// A base edit keeps the previous snapshot and its build activity, so the warning must tell a changed base from changed
/// packages, and an image or snapshot base cannot be compared by its kind alone. Specified (the old
/// `base_changes_keep_the_snapshot_and_build_actions`): for each Tensorlake base, matching build inputs show only the
/// built line with Rebuild; another identifier of the same kind warns "Base changed" with Rebuild; a running build
/// offers nothing and ends on its step; failed and interrupted builds offer Retry, the latter with the muted cleanup
/// line last.
#[test]
fn base_changes_keep_the_snapshot_and_build_actions() {
    for base in [
        RecipeBase::ManagedUbuntu,
        RecipeBase::TensorlakeImage {
            image: "team-base".into(),
        },
        RecipeBase::TensorlakeSnapshot {
            snapshot_id: "snapshot-1".into(),
        },
    ] {
        let mut recipe = managed(Some(built(&["git", "ripgrep"])), BuildView::Idle);
        recipe.base = base.clone();
        if let Some(snapshot) = recipe.snapshot.as_mut() {
            snapshot.base = base.clone();
        }
        let status = snapshot_status(&recipe);
        assert_eq!(status.action, Some(BuildAction::Rebuild));
        assert_eq!(
            status.lines.len(),
            1,
            "matching build inputs need no warning"
        );

        recipe.base = match &base {
            RecipeBase::ManagedUbuntu | RecipeBase::TensorlakeImage { .. } => {
                RecipeBase::TensorlakeImage {
                    image: "another-base".into(),
                }
            }
            RecipeBase::TensorlakeSnapshot { .. } => RecipeBase::TensorlakeSnapshot {
                snapshot_id: "another-snapshot".into(),
            },
            RecipeBase::ContainerImage { .. } => RecipeBase::ContainerImage {
                reference: "example.test/another-base:latest".into(),
                user: "dev".into(),
            },
        };
        let lines = line_texts(&snapshot_status(&recipe));
        assert!(lines[0].1.starts_with("Snapshot built"), "{lines:?}");
        assert_eq!(
            lines[1],
            (
                Tone::Warning,
                "Base changed since this snapshot was built; rebuild it to apply the change".into()
            )
        );
        assert_eq!(snapshot_status(&recipe).action, Some(BuildAction::Rebuild));

        recipe.build = BuildView::Building {
            step: BuildStep::Codex,
            started_at: 1,
        };
        let status = snapshot_status(&recipe);
        assert!(status.running());
        assert_eq!(status.action, None);
        assert_eq!(
            line_texts(&status).last(),
            Some(&plain("Building snapshot: installing Codex (step 7 of 9)"))
        );

        recipe.build = BuildView::Failed {
            step: BuildStep::Codex,
            message: "installer failed".into(),
            at: 1,
        };
        assert_eq!(snapshot_status(&recipe).action, Some(BuildAction::Retry));
        recipe.build = BuildView::Interrupted { started_at: 1 };
        recipe.cleanup_pending = true;
        let status = snapshot_status(&recipe);
        assert_eq!(status.action, Some(BuildAction::Retry));
        assert_eq!(
            line_texts(&status).last().map(|line| line.0),
            Some(Tone::Muted)
        );
    }
}

/// The pulsing dot says which line is the running build; on any other line it would claim that a pending cleanup is
/// what runs. The old row drew it before the last line, which a pending cleanup or a base warning can follow, so this
/// port marks the build's own line instead. The wait note belongs on that same line until the sandbox starts.
/// A cleanup following it must never pulse.
#[test]
fn only_the_running_builds_line_carries_the_pulse() {
    for (step, progress) in [
        (
            BuildStep::Creating,
            "creating the build sandbox (step 2 of 9)",
        ),
        (
            BuildStep::Starting,
            "waiting for the build sandbox to start (step 3 of 9)",
        ),
    ] {
        let mut recipe = managed(
            None,
            BuildView::Building {
                step,
                started_at: 1,
            },
        );
        recipe.cleanup_pending = true;
        let status = snapshot_status(&recipe);
        let running: Vec<String> = status
            .lines
            .iter()
            .filter(|line| line.running)
            .map(|line| line.text())
            .collect();
        assert_eq!(
            running,
            [format!(
                "Building snapshot: {progress} · This can take several minutes when Tensorlake is busy."
            )]
        );
        assert_eq!(
            status.lines.last().map(|line| (line.tone, line.running)),
            Some((Tone::Muted, false))
        );
    }
}

// ---- The section, over the fake helm -------------------------------------------------------------------------------

/// A recipe as `GET /api/tensorlake/recipes` lists it, and so as the pushed catalog carries it: `name` on managed
/// Ubuntu with 2 CPUs, 4 GB, 20 GB and the package `jq`, with `build` as its build state and `snapshot` as its built
/// snapshot.
pub(super) fn entry(name: &str, build: Value, snapshot: Value) -> Value {
    json!({
        "name": name,
        "size": { "cpus": 2, "memory_gb": 4, "disk_gb": 20 },
        "base": { "kind": "tensorlake_ubuntu" },
        "packages": ["jq"],
        "claude": null, "codex": null,
        "github_token_credential": null,
        "tunnels": [],
        "snapshot": snapshot,
        "build": build,
        "prepared": null,
        "preparation": { "state": "idle" },
        "cleanup_pending": false,
    })
}

/// `recipes` keyed by name, as the helm files the catalog's entries.
fn keyed(recipes: &[Value]) -> (Vec<String>, Vec<KeyedEntry>) {
    let names: Vec<String> = recipes
        .iter()
        .map(|recipe| recipe["name"].as_str().unwrap_or_default().to_owned())
        .collect();
    let entries = names
        .iter()
        .zip(recipes)
        .map(|(key, value)| KeyedEntry {
            key: key.clone(),
            value: value.clone(),
        })
        .collect();
    (names, entries)
}

/// The pushed catalog holding `recipes`, in that order, for the helm's first snapshot.
pub(super) fn catalog(recipes: Vec<Value>) -> CollectionState {
    let (names, entries) = keyed(&recipes);
    let order: Vec<&str> = names.iter().map(String::as_str).collect();
    CollectionState {
        collection: Collection::Recipes,
        meta: meta(&order),
        entries,
    }
}

/// Push `recipes` as the whole catalog, in that order: each entry replaced whole, and nothing removed, since no test
/// here drops a recipe.
pub(super) fn push_catalog(helm: &mut FakeHelm, recipes: Vec<Value>) {
    let (names, upsert) = keyed(&recipes);
    let order: Vec<&str> = names.iter().map(String::as_str).collect();
    helm.push(CollectionChanges {
        collection: Collection::Recipes,
        meta: meta(&order),
        upsert,
        remove: Vec::new(),
    });
}

/// A change to a snapshot normally reaches both collections. Tests that
/// vary them independently use push_catalog and push_places directly.
pub(super) fn push(helm: &mut FakeHelm, recipes: Vec<Value>) {
    let places = recipes.iter().map(account_place).collect();
    push_catalog(helm, recipes);
    push_places(helm, places);
}

/// Push the helm's failed read of the catalog: `error` as its reason, the last order `kept` and no entry changed, as
/// the helm's diff sends a failed read.
fn push_unreadable(helm: &mut FakeHelm, error: &str, kept: &[&str]) {
    helm.push(CollectionChanges {
        collection: Collection::Recipes,
        meta: CollectionMeta {
            availability: Availability::Unavailable {
                error: error.into(),
            },
            ..meta(kept)
        },
        upsert: Vec::new(),
        remove: Vec::new(),
    });
}

/// The Tensorlake account as `GET /api/tensorlake` answers it, with or without a saved API key. Farhelm's SSH key is
/// made, since a build needs both and most tests here are about the build.
pub(super) fn account(key_set: bool) -> Value {
    json!({ "api_key_set": key_set, "create_without_asking": false, "helm_tag": "ab12",
            "ssh_key": serde_json::to_value(crate::launcher::environment_tests::ready_key("register")).unwrap() })
}

/// The one command sent since the last call, checked to be the account read, which is all a showing of the section
/// reads: the catalog comes from the push.
fn one_account_read(helm: &mut FakeHelm) -> FakeCommand {
    let mut reads = sent(helm);
    assert_eq!(
        reads
            .iter()
            .map(|read| (read.method, read.path.as_str()))
            .collect::<Vec<_>>(),
        [(Method::Get, "/api/tensorlake")],
        "only the account is read"
    );
    reads.remove(0)
}

/// Answer the account read the section sends next, with or without a saved key.
pub(super) fn answer_account(helm: &mut FakeHelm, cx: &mut VisualTestContext, key_set: bool) {
    let read = one_account_read(helm);
    helm.reply(read.id, 200, Some(account(key_set)));
    settle(cx);
}

/// Open with the account history corresponding to each catalog entry.
fn open_with(cx: &mut TestAppContext, recipes: Vec<Value>) -> (FakeHelm, &mut VisualTestContext) {
    let (helm, cx, _gear) = open_rail_with(
        cx,
        &Preferences::default(),
        vec![
            places_state(recipes.iter().map(account_place).collect()),
            catalog(recipes),
        ],
    );
    (helm, cx)
}

/// Open Settings, show Recipes, and answer its one read, the account's, with `key_set`.
fn show_recipes(helm: &mut FakeHelm, cx: &mut VisualTestContext, key_set: bool) {
    open_settings(cx);
    assert_eq!(sent(helm), [], "the premise: Sessions reads nothing");
    click(cx, section_button(Section::Recipes));
    answer_account(helm, cx, key_set);
}

/// The window's painted text without the isolates around host values, for looking up sentences that name one.
pub(super) fn words(cx: &mut VisualTestContext) -> String {
    painted_words(&painted(cx))
}

/// The work in flight on the recipe `name`.
fn recipe_work(cx: &mut VisualTestContext, name: &str) -> Option<Work> {
    cx.update(|_, cx| {
        session::current_operations(cx)
            .and_then(|operations| operations.read(cx).in_flight(&OpKey::recipe(name)))
    })
}

/// Whether the control under `id` acts when pressed; `None` when it is not drawn. A busy button stays focusable (so
/// [`available`] still says yes) but takes no press, which is what tells it from an available one.
pub(super) fn pressable(cx: &mut VisualTestContext, id: &str) -> Option<bool> {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .map(|node| node.flags.click)
}

/// The one command sent since the last call, checked to be the build of `name`, which has no snapshot: `POST
/// /api/tensorlake/recipes/<name>/build`, saying that it must not replace one.
fn one_build(helm: &mut FakeHelm, name: &str) -> FakeCommand {
    let mut sent = sent(helm);
    assert_eq!(sent.len(), 1, "one command: {sent:?}");
    let build = sent.remove(0);
    assert_eq!(
        (build.method, build.path.clone(), build.body.clone()),
        (
            Method::Post,
            format!("/api/tensorlake/recipes/{name}/build"),
            Some(json!({ "only_missing": true }))
        ),
        "the build's POST"
    );
    build
}

/// The ticker's count of delivered ticks.
pub(super) fn ticks(cx: &mut VisualTestContext) -> u64 {
    cx.update(|_, cx| crate::ticker::ticks(cx))
}

/// A build at `step`, as the catalog reports a running one.
fn building_at(step: &str) -> Value {
    json!({ "state": "building", "step": step, "started_at": 1_793_714_525 })
}

/// A build at its fourth step.
pub(super) fn building() -> Value {
    building_at("connecting")
}

/// No build running.
pub(super) fn idle() -> Value {
    json!({ "state": "idle" })
}

/// A built snapshot as the list reports it, with both agents' versions.
pub(super) fn snapshot() -> Value {
    json!({ "id": "snap-1", "built_at": 1_793_714_525, "base": { "kind": "tensorlake_ubuntu" }, "disk_gb": 20,
            "packages": ["jq"], "claude_version": "2.0.1 (Claude Code)", "codex_version": "codex-cli 0.40.0" })
}

/// The catalog is pushed, so the rows come from the store and a showing of the section must not read it, while whether
/// an API key is saved is not pushed and is read with the opening's shared Tensorlake account. R-7Y32C: "The list
/// shows each recipe's name, … base, package count, tunnel count and build status". Specified: showing Recipes sends
/// exactly one command, `GET /api/tensorlake`, and no catalog read; the rows draw at once from the pushed catalog (one
/// built, with when in the app's zone, pinned an hour east of UTC, its agents' versions and Rebuild; one never built,
/// with Build) in the Recipes list, with Build unavailable and no no-key note until the account answers, and available
/// once it says a key is saved; showing Sessions and Recipes again reads nothing.
#[gpui::test]
fn recipes_draws_the_pushed_catalog_and_reads_only_the_account_when_shown(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_with(
        cx,
        vec![
            entry("rust-dev", idle(), snapshot()),
            entry("py-data", idle(), Value::Null),
        ],
    );
    cx.update(|_, cx| local_time::pin(3_600, cx));
    open_settings(cx);
    click(cx, section_button(Section::Recipes));
    let read = one_account_read(&mut helm);

    assert!(!drawn(cx, "recipes-loading"));
    assert_eq!(label_of(cx, "recipes-list").as_deref(), Some("Recipes"));
    let text = words(cx);
    assert!(
        text.contains(
            "rust-dev 2 CPU · 4 GB RAM · 20 GB disk · Base: Managed Ubuntu (Tensorlake and Podman) · 1 package · 0 tunnels Tensorlake · Snapshot built \
             2026-11-03 15:02 · 2.0.1 (Claude Code) · codex-cli 0.40.0 Tensorlake · Not prepared yet. The first new \
             host or session will prepare it (takes about a minute). Rebuild snapshot"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "py-data 2 CPU · 4 GB RAM · 20 GB disk · Base: Managed Ubuntu (Tensorlake and Podman) · 1 package · 0 tunnels Tensorlake · No snapshot yet \
             Tensorlake · Not prepared yet. The first new host or session will prepare it (takes about a minute). \
             Build snapshot"
        ),
        "{text}"
    );
    assert_eq!(
        label_of(cx, "recipe-build-py-data").as_deref(),
        Some("Build snapshot for py-data"),
        "the button names its recipe"
    );
    assert_eq!(
        available(cx, "recipe-build-py-data"),
        Some(false),
        "no build before the key is known"
    );
    assert!(
        !text.contains("Save a Tensorlake API key"),
        "nor a claim that no key is saved"
    );

    helm.reply(read.id, 200, Some(account(true)));
    settle(cx);
    assert_eq!(available(cx, "recipe-build-py-data"), Some(true));

    click(cx, section_button(Section::Sessions));
    click(cx, section_button(Section::Recipes));
    assert_eq!(sent(&mut helm), [], "the account is read once per opening");
}

/// An imported configuration can bring a recipe whose image or login user holds a direction override or a control
/// character, and a summary that drew it as is would name another image than the one that runs (R-07RYQ). Specified, over
/// the pushed catalog: a container recipe's row paints and names both values with those characters spelled out,
/// even a line feed that would start another line in build output. An
/// ordinary right-to-left value stays as written; and each value is painted inside its own isolate, so it cannot reorder
/// the app's words around it.
#[gpui::test]
fn a_summarys_base_values_are_drawn_escaped_and_isolated(cx: &mut TestAppContext) {
    let container = |name: &str, reference: &str, user: &str| {
        let mut recipe = entry(name, idle(), Value::Null);
        recipe["base"] = json!({ "kind": "container_image", "reference": reference, "user": user });
        recipe
    };
    let (_helm, cx) = open_with(
        cx,
        vec![
            container("hostile", "evil\u{202e}moc.elpmaxe", "de\u{1b}v\nroot"),
            container("rtl", "כלים", "מפתח"),
        ],
    );
    open_settings(cx);
    click(cx, section_button(Section::Recipes));
    let painted = painted(cx);
    for (name, reference, user) in [
        (
            "hostile",
            "evil<U+202E>moc.elpmaxe",
            "de<U+001B>v<U+000A>root",
        ),
        ("rtl", "כלים", "מפתח"),
    ] {
        assert_eq!(
            label_of(cx, &format!("recipe-{name}-summary")),
            Some(format!(
                "Base: container image {reference} as {user} (Podman only) · 1 package · 0 tunnels"
            ))
        );
        for value in [reference, user] {
            assert!(paints_isolated(&painted, value), "{value}: {painted}");
        }
    }
}

/// Why this matters: a row's build status and its preparation are two status regions, each named for its recipe, so
/// assistive technology reads which recipe a status is about and reads the build apart from the preparation; the old
/// spec `tensorlake-recipes.spec.ts`, "a recipe's snapshot builds, rebuilds, recovers from a failed step and goes with
/// the recipe", found them by those names ("Snapshot of <name>", "Preparation of <name>"). Specified: over a recipe
/// never built, `py-data`, its snapshot region is a status whose name starts "Snapshot of py-data: Tensorlake · No
/// snapshot yet", and its preparation region a status whose name starts "Preparation of py-data: Tensorlake · Not
/// prepared yet; the first new host or session prepares it".
#[gpui::test]
fn each_rows_build_and_preparation_are_status_regions_named_for_the_recipe(
    cx: &mut TestAppContext,
) {
    let (_helm, cx) = open_with(cx, vec![entry("py-data", idle(), Value::Null)]);
    open_settings(cx);
    click(cx, section_button(Section::Recipes));
    let region = |cx: &mut VisualTestContext, id: &str| {
        crate::test_support::frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .map(|node| {
                (
                    node.role,
                    node.label
                        .map(|label| label.to_string())
                        .unwrap_or_default(),
                )
            })
    };
    let Some((role, name)) = region(cx, "recipe-py-data-snapshot") else {
        panic!("the snapshot region is drawn");
    };
    assert_eq!(role, Some(gpui::Role::Status));
    assert!(
        name.starts_with("Snapshot of py-data: Tensorlake · No snapshot yet"),
        "{name}"
    );
    let Some((role, name)) = region(cx, "recipe-py-data-prepared") else {
        panic!("the preparation region is drawn");
    };
    assert_eq!(role, Some(gpui::Role::Status));
    assert!(
        name.starts_with(
            "Preparation of py-data: Tensorlake · Not prepared yet. The first new host or session will prepare it"
        ),
        "{name}"
    );
}

/// The built-snapshot and prepared lines report the Tensorlake account's artifacts, and a recipe on Managed Ubuntu also
/// runs in containers, whose places get lines of their own; unnamed, "No snapshot yet" and Build snapshot read as the
/// whole recipe's state, which a real container run took them for. The name starts each status region once; a
/// warning after it belongs to the same place and repeats nothing. Specified: a never-built recipe's snapshot status
/// reads "Tensorlake · No snapshot yet", its status region is named "Snapshot of py-data: Tensorlake · No snapshot
/// yet", its prepared line reads "Tensorlake · Not prepared yet; …", and Build snapshot is still offered; a built
/// recipe whose packages changed since starts with "Tensorlake · Snapshot built", and its second line is the packages
/// warning alone.
#[gpui::test]
fn the_snapshot_lines_are_named_by_their_place(cx: &mut TestAppContext) {
    let mut changed = entry("rust-dev", idle(), snapshot());
    changed["packages"] = json!(["jq", "ripgrep"]);
    let (mut helm, cx) = open_with(cx, vec![entry("py-data", idle(), Value::Null), changed]);
    open_settings(cx);
    click(cx, section_button(Section::Recipes));
    let _ = one_account_read(&mut helm);
    assert_eq!(
        label_of(cx, "recipe-py-data-snapshot-build").as_deref(),
        Some("Tensorlake · No snapshot yet")
    );
    assert_eq!(
        label_of(cx, "recipe-py-data-snapshot").as_deref(),
        Some("Snapshot of py-data: Tensorlake · No snapshot yet")
    );
    assert_eq!(
        label_of(cx, "recipe-py-data-prepared-line").as_deref(),
        Some(
            "Tensorlake · Not prepared yet. The first new host or session will prepare it (takes about a minute)."
        )
    );
    assert_eq!(
        label_of(cx, "recipe-build-py-data").as_deref(),
        Some("Build snapshot for py-data")
    );
    assert!(
        label_of(cx, "recipe-rust-dev-snapshot-built")
            .is_some_and(|line| line.starts_with("Tensorlake · Snapshot built")),
        "{:?}",
        label_of(cx, "recipe-rust-dev-snapshot-built")
    );
    assert_eq!(
        label_of(cx, "recipe-rust-dev-snapshot-packages").as_deref(),
        Some("Packages changed since this snapshot was built; rebuild it to apply them")
    );
}

/// Whether a key is saved is the opening's one Tensorlake account, the one the API key forms save through, so a key
/// saved in Credentials must make Build available in Recipes without another read; the old section read the account
/// again each time it was shown for the same effect. Specified: with Recipes shown and no key saved, Build is
/// unavailable; showing Credentials reads only its catalog; a key saved there and answered as saved leaves Build
/// available when Recipes is shown again, with nothing more read.
#[gpui::test]
fn a_key_saved_in_credentials_makes_build_available_with_no_read(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_with(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    show_recipes(&mut helm, cx, false);
    assert_eq!(available(cx, "recipe-build-rust-dev"), Some(false));

    click(cx, section_button(Section::Credentials));
    let reads = sent(&mut helm);
    let paths: Vec<&str> = reads.iter().map(|read| read.path.as_str()).collect();
    assert_eq!(paths, ["/api/credentials"], "the account is not read again");
    helm.reply(reads[0].id, 200, Some(json!([])));
    settle(cx);
    fill(cx, "tensorlake-key", "fictional-tensorlake-key");
    click(cx, super::tests::CREDENTIALS_SAVE);
    super::tensorlake_tests::pass_key_check(&mut helm, cx);
    let saves = sent(&mut helm);
    assert_eq!(
        saves
            .iter()
            .map(|save| (save.method, save.path.as_str()))
            .collect::<Vec<_>>(),
        [(Method::Put, "/api/tensorlake")]
    );
    helm.reply(saves[0].id, 200, Some(account(true)));
    settle(cx);
    // A saved key makes Tensorlake's list of sandboxes not on this helm read, which is that section's, not Recipes'.
    let reads = sent(&mut helm);
    assert!(
        reads
            .iter()
            .all(|read| read.path == "/api/tensorlake/orphans"),
        "{reads:?}"
    );
    for read in reads {
        helm.reply(
            read.id,
            200,
            Some(super::tensorlake_sandbox_tests::leftover_list(&[], &[])),
        );
    }
    settle(cx);

    click(cx, section_button(Section::Recipes));
    assert_eq!(available(cx, "recipe-build-rust-dev"), Some(true));
    assert_eq!(sent(&mut helm), [], "Recipes reads nothing for it");
}

/// The reason the catalog is pushed: a build takes minutes, and the section must follow it while it stays shown, as
/// the old list did by reading again on every change the helm announced. Specified: with Recipes shown, a push that
/// adds a recipe draws its row, and a push that moves an existing recipe's build draws the new step, each with no
/// command sent.
#[gpui::test]
fn a_pushed_change_redraws_the_rows_with_no_read(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_with(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    show_recipes(&mut helm, cx, true);
    assert!(!drawn(cx, "recipe-e2e-new"), "the premise: not listed yet");

    push(
        &mut helm,
        vec![
            entry("rust-dev", building_at("packages"), Value::Null),
            entry("e2e-new", idle(), Value::Null),
        ],
    );
    settle(cx);
    assert!(drawn(cx, "recipe-e2e-new"), "the pushed recipe is listed");
    assert!(
        words(cx).contains("Building snapshot: installing packages (step 5 of 9)"),
        "{}",
        words(cx)
    );
    assert_eq!(sent(&mut helm), [], "a push is not answered with a read");
}

/// Until the store has the catalog there is nothing to list, and "No recipes yet." would be a false claim. The helm
/// pushes the catalog with its first snapshot, so this shows only against a snapshot without it. Specified: with no
/// catalog in the snapshot, Recipes shows "Loading recipes…", to a screen reader too (R-R6TZG), and neither the empty
/// line nor a list.
#[gpui::test]
fn a_catalog_not_pushed_yet_reads_as_loading(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_recipes(&mut helm, cx, true);
    assert!(painted(cx).contains("Loading recipes…"));
    assert_eq!(
        label_of(cx, "recipes-loading").as_deref(),
        Some("Loading recipes…")
    );
    assert!(!drawn(cx, "recipes-empty"));
    assert!(!drawn(cx, "recipes-list"));
}

/// A failed read must not look like an empty catalog, or the user would believe there are no recipes. Specified: an
/// empty pushed catalog says "No recipes yet."; once the helm pushes that it could not read the catalog, with no rows to
/// keep, the helm's words show alone as an alert with Retry loading, and "No recipes yet." goes; Retry loading sends the
/// account read, after which the helm re-reads its pushed collections, and its push of the readable empty catalog drops
/// the alert and says "No recipes yet." again.
#[gpui::test]
fn an_empty_catalog_says_so_and_an_unreadable_one_shows_only_its_reason(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_with(cx, Vec::new());
    show_recipes(&mut helm, cx, true);
    assert!(words(cx).contains("No recipes yet."));

    push_unreadable(&mut helm, "could not read Tensorlake recipes", &[]);
    settle(cx);
    assert_eq!(
        label_of(cx, "recipes-load-error").as_deref(),
        Some("could not read Tensorlake recipes")
    );
    assert!(
        !drawn(cx, "recipes-empty"),
        "a failed read is not an empty list"
    );
    assert!(!drawn(cx, "recipes-loading"));

    click(cx, "recipes-retry");
    answer_account(&mut helm, cx, true);
    push(&mut helm, Vec::new());
    settle(cx);
    assert!(!drawn(cx, "recipes-load-error"));
    assert!(drawn(cx, "recipes-empty"));
}

/// R-S2K5X: "A failed recipe list refresh keeps the rows, says they may be out of date, and offers **Retry loading**."
/// Dropping the rows would hide every recipe over a passing failure; keeping them silently would leave a stale list
/// looking current. The helm's failed read keeps the entries it pushed before, so the store still has them. Specified:
/// with a recipe listed, the helm's push that it could not read the catalog keeps the row and says "Could not refresh
/// the recipes, so this list may be out of date: " with the helm's words; Retry loading sends exactly the account read;
/// the helm's next push of a readable catalog lists the new recipe and the alert goes.
#[gpui::test]
fn an_unreadable_catalog_keeps_the_rows_and_retry_loading_asks_again(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_with(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    show_recipes(&mut helm, cx, true);
    push_unreadable(&mut helm, "recipe store unavailable", &["rust-dev"]);
    settle(cx);
    assert!(drawn(cx, "recipe-rust-dev"), "the row stays");
    assert_eq!(
        label_of(cx, "recipes-load-error").as_deref(),
        Some(
            "Could not refresh the recipes, so this list may be out of date: recipe store unavailable"
        )
    );

    click(cx, "recipes-retry");
    answer_account(&mut helm, cx, true);
    push(
        &mut helm,
        vec![
            entry("rust-dev", idle(), Value::Null),
            entry("e2e-refresh", idle(), Value::Null),
        ],
    );
    settle(cx);
    assert!(drawn(cx, "recipe-e2e-refresh"), "the new recipe is listed");
    assert!(!drawn(cx, "recipes-load-error"));
}

/// A build takes minutes and bills, so the helm accepts it (202) and runs it on its own task (R-327ED: the build route
/// answers 202; R-JXQ38: the store keeps no result for accepted work), and pushes the recipe building before its reply;
/// the row must then follow the build's steps to its end without reading anything. It goes through the store under the
/// recipe's key, so a second press while the first is out sends nothing. Specified: Build snapshot sends `POST
/// /api/tensorlake/recipes/<name>/build` for a missing snapshot only, as Save work on the recipe's key, and the button is busy while
/// it is out; the helm's push of the build at its fourth step and then the 202 settle the key, show "Building snapshot:
/// connecting and checking the base (step 4 of 9)" and no build button, and send nothing; a push of the fifth step
/// shows it; a push of the built snapshot shows "Snapshot built" with Rebuild snapshot; and nothing is read throughout.
#[gpui::test]
fn build_is_accepted_under_the_recipes_key_and_the_push_follows_it_to_its_end(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = open_with(cx, vec![entry("e2e-build", idle(), Value::Null)]);
    show_recipes(&mut helm, cx, true);
    click(cx, "recipe-build-e2e-build");
    let build = one_build(&mut helm, "e2e-build");
    assert_eq!(recipe_work(cx, "e2e-build"), Some(Work::Save));
    assert_eq!(
        (
            available(cx, "recipe-build-e2e-build"),
            pressable(cx, "recipe-build-e2e-build")
        ),
        (Some(true), Some(false)),
        "busy while its request is out: still focusable, taking no press"
    );
    click(cx, "recipe-build-e2e-build");
    assert_eq!(
        sent(&mut helm),
        [],
        "a second press while the first is out sends nothing"
    );

    // The helm pushes what a command changed before its reply.
    push(&mut helm, vec![entry("e2e-build", building(), Value::Null)]);
    helm.reply(
        build.id,
        202,
        Some(entry("e2e-build", building(), Value::Null)),
    );
    settle(cx);
    assert_eq!(
        recipe_work(cx, "e2e-build"),
        None,
        "accepted settles the key"
    );
    assert_eq!(sent(&mut helm), [], "nothing is read after the build");
    assert!(
        words(cx).contains("Building snapshot: connecting and checking the base (step 4 of 9)"),
        "{}",
        words(cx)
    );
    assert!(
        !drawn(cx, "recipe-build-e2e-build"),
        "a running build offers no build"
    );

    push(
        &mut helm,
        vec![entry("e2e-build", building_at("packages"), Value::Null)],
    );
    settle(cx);
    assert!(
        words(cx).contains("Building snapshot: installing packages (step 5 of 9)"),
        "{}",
        words(cx)
    );
    push(&mut helm, vec![entry("e2e-build", idle(), snapshot())]);
    settle(cx);
    assert!(words(cx).contains("Snapshot built"), "{}", words(cx));
    assert_eq!(
        label_of(cx, "recipe-build-e2e-build").as_deref(),
        Some("Rebuild snapshot for e2e-build")
    );
    assert_eq!(sent(&mut helm), [], "and nothing is read throughout");
}

/// The key prerequisite survives an absent, unavailable or apparently
/// usable account row. Give one set of directions to the key form and
/// never send a build while the account read says the key is missing.
#[gpui::test]
fn without_an_api_key_build_is_unavailable_and_says_why(cx: &mut TestAppContext) {
    // Shared bases have no account place until a key or some history exists.
    let (mut helm, cx, _) = open_rail_with(
        cx,
        &Preferences::default(),
        vec![
            catalog(vec![entry("rust-dev", idle(), Value::Null)]),
            places_state(Vec::new()),
        ],
    );
    show_recipes(&mut helm, cx, false);
    assert_eq!(available(cx, "recipe-build-rust-dev"), Some(false));
    assert!(
        words(cx).contains("Build snapshot Save a Tensorlake API key in Settings → Tensorlake")
    );
    assert_eq!(
        label_of(cx, "recipe-rust-dev-key-hint").as_deref(),
        Some("Save a Tensorlake API key in Settings → Tensorlake")
    );
    let mut recipe = entry("rust-dev", idle(), Value::Null);
    recipe["base"] = json!({"kind":"image","image":"ubuntu"});
    push_catalog(&mut helm, vec![recipe.clone()]);
    let mut place = account_place(&recipe);
    place["unavailable_reason"] = json!("No Tensorlake API key is saved in Settings → Tensorlake");
    push_places(&mut helm, vec![place]);
    settle(cx);
    assert!(words(cx).contains("Settings → Tensorlake"));
    assert!(!drawn(cx, "recipe-rust-dev-key-hint"));
    let mut failed = account_place(&recipe);
    failed["unavailable_reason"] = json!("Farhelm could not read its Tensorlake settings");
    push_places(&mut helm, vec![failed]);
    settle(cx);
    assert!(words(cx).contains("Farhelm could not read its Tensorlake settings"));
    push_places(&mut helm, vec![account_place(&recipe)]);
    settle(cx);
    assert_eq!(available(cx, "recipe-build-rust-dev"), Some(false));
    click(cx, "recipe-build-rust-dev");
    assert_eq!(sent(&mut helm), []);
}

/// The disk warning sends the user to a rebuild, which a missing API key prevents. Hiding the warning then, or the reason
/// the button is off, would leave half of the answer. Specified: without a key, a recipe whose 10 GB disk is under its
/// 20 GB snapshot still warns with both sizes, its Rebuild is unavailable and names the key, and pressing it sends
/// nothing.
#[gpui::test]
fn a_too_large_snapshot_keeps_its_warning_without_an_api_key(cx: &mut TestAppContext) {
    let mut recipe = entry("rust-dev", idle(), snapshot());
    recipe["size"]["disk_gb"] = json!(10);
    let (mut helm, cx) = open_with(cx, vec![recipe]);
    show_recipes(&mut helm, cx, false);
    let shown = words(cx);
    assert!(
        shown.contains("Disk size is now 10 GB, smaller than this snapshot's 20 GB"),
        "{shown}"
    );
    assert_eq!(available(cx, "recipe-build-rust-dev"), Some(false));
    assert_eq!(
        label_of(cx, "recipe-rust-dev-key-hint").as_deref(),
        Some("Save a Tensorlake API key in Settings → Tensorlake")
    );
    click(cx, "recipe-build-rust-dev");
    assert_eq!(sent(&mut helm), []);
}

/// A failed key lookup is not evidence of a missing key. Keep its error
/// visible and let the user retry the read before enabling Build.
#[gpui::test]
fn an_unreadable_account_does_not_claim_the_key_is_missing(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_with(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    open_settings(cx);
    click(cx, section_button(Section::Recipes));
    let read = one_account_read(&mut helm);
    helm.reply(read.id, 500, Some(json!("account read failed")));
    settle(cx);
    assert_eq!(available(cx, "recipe-build-rust-dev"), Some(false));
    assert!(!drawn(cx, "recipe-rust-dev-key-hint"));
    assert!(words(cx).contains("account read failed"));
    click(cx, "recipes-retry");
    answer_account(&mut helm, cx, true);
    assert_eq!(available(cx, "recipe-build-rust-dev"), Some(true));
    assert!(!drawn(cx, "recipes-account-error"));
}

/// The helm refuses a build without Farhelm's readable SSH key, so a button that looks ready would only lead to that
/// refusal (R-VBYPY). Specified: with an API key saved and no SSH key made, Build is unavailable, sends nothing and
/// names the section where the key is made. With an unreadable key, Build is unavailable and sends nothing too, and the
/// hint gives the reason instead of a section.
#[gpui::test]
fn without_a_readable_ssh_key_build_is_unavailable_and_says_why(cx: &mut TestAppContext) {
    for (key, hint) in [
        (
            json!({ "state": "not_created" }),
            "Create Farhelm's SSH key in Settings → Tensorlake",
        ),
        (
            json!({ "state": "unavailable", "reason": "permission denied" }),
            "Farhelm's local SSH key is unavailable: permission denied",
        ),
    ] {
        let (mut helm, cx) = open_with(cx, vec![entry("rust-dev", idle(), Value::Null)]);
        open_settings(cx);
        click(cx, section_button(Section::Recipes));
        let read = one_account_read(&mut helm);
        let mut keyless = account(true);
        keyless["ssh_key"] = key;
        helm.reply(read.id, 200, Some(keyless));
        settle(cx);
        assert_eq!(available(cx, "recipe-build-rust-dev"), Some(false));
        assert_eq!(
            label_of(cx, "recipe-rust-dev-key-hint").as_deref(),
            Some(hint)
        );
        click(cx, "recipe-build-rust-dev");
        assert_eq!(sent(&mut helm), []);
    }
}

/// Retry follows a failed first build and a failed rebuild alike, but only the second may replace a snapshot. Specified
/// (R-327ED): with a snapshot kept from before a failed rebuild, Retry sends a request with no body, which rebuilds;
/// with none, it asks for a missing snapshot only.
#[gpui::test]
fn retry_replaces_a_snapshot_only_when_the_recipe_has_one(cx: &mut TestAppContext) {
    let failed =
        json!({ "state": "failed", "step": "packages", "message": "no such package", "at": 1 });
    let (mut helm, cx) = open_with(
        cx,
        vec![
            entry("kept", failed.clone(), snapshot()),
            entry("never", failed, Value::Null),
        ],
    );
    show_recipes(&mut helm, cx, true);
    assert_eq!(
        label_of(cx, "recipe-build-kept").as_deref(),
        Some("Retry for kept")
    );
    click(cx, "recipe-build-kept");
    let rebuild = sent(&mut helm);
    assert_eq!(
        rebuild
            .iter()
            .map(|command| (command.path.as_str(), command.body.clone()))
            .collect::<Vec<_>>(),
        [("/api/tensorlake/recipes/kept/build", None)]
    );
    click(cx, "recipe-build-never");
    one_build(&mut helm, "never");
}

/// A build bills, so a press aimed at Build must never become a rebuild (R-DT3YT, R-327ED). The helm can push another
/// build's finished snapshot just before the next frame, while the button on screen still says Build. Specified: a click
/// on that button, handled after the push and before a redraw, asks for a missing snapshot only, which the helm answers
/// without billing; a click on the Rebuild drawn next sends a request with no body, which rebuilds.
#[gpui::test]
fn a_build_pressed_as_another_finishes_never_rebuilds(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_with(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    show_recipes(&mut helm, cx, true);
    show_next_frame(cx);
    let build = crate::test_support::center(cx, "recipe-build-rust-dev");
    let finished =
        farhelm_helm_client::collections::decode_changes(places_changes(vec![account_place(
            &entry("rust-dev", idle(), snapshot()),
        )]))
        .unwrap();
    cx.update(|window, cx| {
        let store = session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&finished, cx));
        crate::test_support::click_before_redraw(build, window, cx);
    });
    let stale = one_build(&mut helm, "rust-dev");
    helm.reply(stale.id, 200, Some(json!({})));
    settle(cx);
    assert_eq!(
        label_of(cx, "recipe-build-rust-dev").as_deref(),
        Some("Rebuild snapshot for rust-dev"),
        "the premise: the snapshot had arrived"
    );
    click(cx, "recipe-build-rust-dev");
    let rebuild = sent(&mut helm);
    assert_eq!(
        rebuild
            .iter()
            .map(|command| (command.path.as_str(), command.body.clone()))
            .collect::<Vec<_>>(),
        [("/api/tensorlake/recipes/rust-dev/build", None)]
    );
}

/// A rebuild bills, and the button that asks for it can take the place of Build under a key already on its way: GPUI
/// draws the frame with the new button before it handles the key, but the user has not seen it (R-DT3YT, R-TS3VJ).
///
/// Specified: with focus on Build, the finished snapshot arrives and the button is drawn as Rebuild, not shown yet. A
/// raw Enter and Space then send nothing, and nothing is sent later on their behalf. Once the frame is shown, Enter
/// sends the rebuild.
#[gpui::test]
fn a_rebuild_drawn_but_not_yet_shown_takes_no_key(cx: &mut TestAppContext) {
    const BUTTON: &str = "recipe-build-rust-dev";
    let (mut helm, cx) = open_with(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    show_recipes(&mut helm, cx, true);
    for _ in 0..60 {
        if focused_id(cx).as_deref() == Some(BUTTON) {
            break;
        }
        keys(cx, "tab");
    }
    show_next_frame(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(BUTTON),
        "the premise: Tab reaches Build"
    );

    push(&mut helm, vec![entry("rust-dev", idle(), snapshot())]);
    settle(cx);
    assert_eq!(
        label_of(cx, BUTTON).as_deref(),
        Some("Rebuild snapshot for rust-dev"),
        "the premise: Rebuild is drawn"
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(BUTTON),
        "the premise: with the focus"
    );
    // Raw input: `keys` shows a frame first and would close the gap under test.
    cx.simulate_keystrokes("enter");
    cx.simulate_keystrokes("space");
    settle(cx);
    assert_eq!(sent(&mut helm), [], "keys aimed at Build rebuilt nothing");
    show_next_frame(cx);
    assert_eq!(sent(&mut helm), [], "and are not repeated once it is shown");

    keys(cx, "enter");
    assert_eq!(
        sent(&mut helm)
            .iter()
            .map(|command| (command.path.as_str(), command.body.clone()))
            .collect::<Vec<_>>(),
        [("/api/tensorlake/recipes/rust-dev/build", None)]
    );
}

/// The button can go down on Build and come up after the finished snapshot has turned it into Rebuild, which is then on
/// screen, so checking only at the release would start a rebuild the user never chose (R-DT3YT). Specified: with the
/// mouse button held on Build, the snapshot arrives and Rebuild is shown under the pointer. The release sends nothing,
/// and a new click sends the rebuild.
#[gpui::test]
fn a_click_held_while_build_becomes_rebuild_builds_nothing(cx: &mut TestAppContext) {
    const BUTTON: &str = "recipe-build-rust-dev";
    let (mut helm, cx) = open_with(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    show_recipes(&mut helm, cx, true);
    show_next_frame(cx);
    // The finished snapshot adds a line above the button, so only the lower edge of Build is still on the button then.
    let build = crate::test_support::bounds(cx, BUTTON);
    let at = gpui::point(build.center().x, build.bottom() - gpui::px(2.0));
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    push(&mut helm, vec![entry("rust-dev", idle(), snapshot())]);
    settle(cx);
    show_next_frame(cx);
    assert_eq!(
        label_of(cx, BUTTON).as_deref(),
        Some("Rebuild snapshot for rust-dev"),
        "the premise: Rebuild is on screen"
    );
    let rebuild = crate::test_support::bounds(cx, BUTTON);
    assert!(
        rebuild.contains(&at),
        "the premise: under the pointer: {rebuild:?}, Build was {build:?}"
    );
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
    assert_eq!(sent(&mut helm), [], "the click began on Build");

    click(cx, BUTTON);
    let rebuild = sent(&mut helm);
    assert_eq!(rebuild.len(), 1, "{rebuild:?}");
    assert_eq!(rebuild[0].path, "/api/tensorlake/recipes/rust-dev/build");
    assert_eq!(rebuild[0].body, None);
}

/// A recipe without a build button still takes room, so when another client deletes it, the build buttons below move up
/// and a press aimed at one can land on another (R-DT3YT). Specified: "api", whose container base has no build, is
/// deleted above rust-dev, and nothing about rust-dev changes. Enter on its focused Build sends nothing until the frame
/// with the moved row is shown; then it builds.
#[gpui::test]
fn a_row_without_a_build_that_goes_holds_back_the_builds_below(cx: &mut TestAppContext) {
    const BUTTON: &str = "recipe-build-rust-dev";
    let mut api = entry("api", idle(), Value::Null);
    api["base"] = json!({
        "kind": "container_image", "reference": "example.test/dev:latest", "user": "dev",
    });
    let rust = entry("rust-dev", idle(), Value::Null);
    let (mut helm, cx) = open_with(cx, vec![api, rust.clone()]);
    show_recipes(&mut helm, cx, true);
    assert!(
        !drawn(cx, "recipe-build-api") && drawn(cx, "recipe-edit-api"),
        "the premise: api is listed without a build"
    );
    for _ in 0..60 {
        if focused_id(cx).as_deref() == Some(BUTTON) {
            break;
        }
        keys(cx, "tab");
    }
    show_next_frame(cx);
    let before = center(cx, BUTTON);

    push(&mut helm, vec![rust]);
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some(BUTTON), "the premise");
    assert!(center(cx, BUTTON).y < before.y, "the premise: it moved up");
    // Raw input: `keys` shows a frame first and would close the gap under test.
    cx.simulate_keystrokes("enter");
    settle(cx);
    assert_eq!(sent(&mut helm), [], "the moved row was not shown yet");

    keys(cx, "enter");
    one_build(&mut helm, "rust-dev");
}

/// A list that was on screen before says nothing about what is on screen now: another page was. So what its buttons
/// were last shown as must not outlive the page (R-DT3YT). Specified: Recipes is shown, then Sessions, then Recipes
/// again with nothing changed. A click where Build is drawn, before that frame is shown, sends nothing; once it is
/// shown, the same click builds.
#[gpui::test]
fn builds_drawn_again_after_another_page_take_no_press_until_shown(cx: &mut TestAppContext) {
    const BUTTON: &str = "recipe-build-rust-dev";
    let (mut helm, cx) = open_with(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    show_recipes(&mut helm, cx, true);
    show_next_frame(cx);
    let at = center(cx, BUTTON);
    click(cx, section_button(Section::Sessions));
    show_next_frame(cx);
    assert!(!drawn(cx, BUTTON), "the premise: another page is shown");

    cx.update(|window, cx| {
        let dialog =
            crate::layers::last_opened::<super::SettingsDialog>(cx).expect("Settings is open");
        dialog.update(cx, |dialog, cx| dialog.show(Section::Recipes, window, cx));
        window.draw(cx).clear(cx);
        click_before_redraw(at, window, cx);
    });
    settle(cx);
    assert_eq!(sent(&mut helm), [], "the unshown Build took no press");
    show_next_frame(cx);
    assert_eq!(
        center(cx, BUTTON),
        at,
        "the premise: the click was on Build"
    );

    click(cx, BUTTON);
    one_build(&mut helm, "rust-dev");
}

/// A refused build must say why where the user pressed it, in the helm's words, or the press looks lost; and it must
/// not linger once the user tries again. Specified: a build refused with 400 "create Farhelm's SSH key in Settings →
/// Tensorlake and register it with Tensorlake first" answering the build's POST shows those words as an alert under the
/// row, sends nothing more, and the button is ready again; the next press sends the build's POST again and clears the
/// line while it is out.
#[gpui::test]
fn a_refused_build_shows_the_helms_words_under_its_row_until_the_next_build(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = open_with(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    show_recipes(&mut helm, cx, true);
    click(cx, "recipe-build-rust-dev");
    let build = one_build(&mut helm, "rust-dev");
    let reason =
        "create Farhelm's SSH key in Settings → Tensorlake and register it with Tensorlake first";
    helm.reply(build.id, 400, Some(json!(reason)));
    settle(cx);
    assert_eq!(
        label_of(cx, "recipe-rust-dev-build-error").as_deref(),
        Some(reason)
    );
    assert_eq!(sent(&mut helm), [], "a refusal sends nothing more");
    assert_eq!(available(cx, "recipe-build-rust-dev"), Some(true));

    click(cx, "recipe-build-rust-dev");
    one_build(&mut helm, "rust-dev");
    assert!(
        !drawn(cx, "recipe-rust-dev-build-error"),
        "the next build clears it"
    );
}

/// A refusal is about a build that did not start; once the pushed place shows the recipe building (started here or
/// elsewhere since), the refusal says nothing true any more, and kept on the key it would come back under the row once
/// that build ends. The old row's rule: a refusal stays "until the next click or a re-read shows the build running".
/// Only a push that shows the recipe building may drop it: the helm pushes on every change it announces, most of them
/// about something else, and the refusal must outlive those. Specified: after a refused build, a push that leaves the
/// recipe idle keeps the refusal's line; a push of the recipe building drops it; and a push of the recipe built does
/// not bring it back.
#[gpui::test]
fn a_push_showing_the_build_running_drops_an_older_refusal_for_good(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_with(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    show_recipes(&mut helm, cx, true);
    click(cx, "recipe-build-rust-dev");
    let build = one_build(&mut helm, "rust-dev");
    helm.reply(
        build.id,
        400,
        Some(json!("save a Tensorlake API key in Settings first")),
    );
    settle(cx);
    assert!(
        drawn(cx, "recipe-rust-dev-build-error"),
        "the premise: the refusal shows"
    );

    let mut pushed = |build: Value, snapshot: Value, cx: &mut VisualTestContext| {
        push(
            &mut helm,
            vec![
                entry("rust-dev", build, snapshot),
                entry("other", idle(), Value::Null),
            ],
        );
        settle(cx);
    };
    pushed(idle(), Value::Null, cx);
    assert!(drawn(cx, "recipe-other"), "the premise: the push arrived");
    assert!(
        drawn(cx, "recipe-rust-dev-build-error"),
        "a push that shows no build keeps it"
    );

    pushed(building(), Value::Null, cx);
    assert!(
        words(cx).contains("Building snapshot"),
        "the premise: the push shows it building"
    );
    assert!(
        !drawn(cx, "recipe-rust-dev-build-error"),
        "a running build drops it"
    );

    pushed(idle(), snapshot(), cx);
    assert!(
        words(cx).contains("Snapshot built"),
        "the premise: the build ended"
    );
    assert!(
        !drawn(cx, "recipe-rust-dev-build-error"),
        "and it does not come back"
    );
}

/// The ticker's rule: no view holds the running pulse while it draws no pulsing mark, since a held pulse keeps the
/// tick loop waking ten times a second. Settings keeps the Recipes section, undrawn, while another section shows, and a
/// row pushed as building stays building until the helm pushes otherwise. Specified: with a build running and Recipes
/// shown, the ticker ticks; once Sessions shows, half a second delivers no tick; showing Recipes again, still
/// building, ticks again.
#[gpui::test]
fn hiding_recipes_lets_the_running_pulse_go(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_with(cx, vec![entry("py-data", building(), Value::Null)]);
    show_recipes(&mut helm, cx, true);
    let before = ticks(cx);
    advance(cx, std::time::Duration::from_millis(500));
    assert!(ticks(cx) > before, "the premise: the build's pulse ticks");

    click(cx, section_button(Section::Sessions));
    let hidden = ticks(cx);
    advance(cx, std::time::Duration::from_millis(500));
    assert_eq!(ticks(cx), hidden, "nothing ticks for a section nobody sees");

    click(cx, section_button(Section::Recipes));
    let shown = ticks(cx);
    advance(cx, std::time::Duration::from_millis(500));
    assert!(ticks(cx) > shown, "shown again, it pulses again");
}
