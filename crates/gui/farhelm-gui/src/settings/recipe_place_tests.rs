//! Tests of Settings → Recipes' prepared-snapshot line and per-place lines: the prepared line's words from a recipe's
//! view alone (ported from the old list's own unit tests), and, over the helm client's fake, the lines the pushed
//! places draw with the hosts' names, the per-place Rebuild with its accepted reply and its refusal, the Podman checks
//! asked once per opening, and the clock and pulse the section holds only while shown.
//!
//! The dialog is opened from the gear as in the dialog's own tests (`super::tests`), and the section is shown as in the
//! recipe list's tests (`super::recipe_tests`), whose helpers these share.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::RecipePlaceView;
use farhelm_proto::recipes::{
    PrepareStep, PrepareView, PreparedSnapshotView, PreparedStaleReason, RecipeBase, RecipeView,
};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionMeta, CollectionState,
    ContainerCheckView, HostView, KeyedEntry, Preferences,
};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::Section;
use super::recipe_tests::{
    account, answer_account, building, built, catalog, details, entry, idle, pressable, push,
    push_catalog, ticks, view, words,
};
use super::recipes::Tone;
use super::recipes::prepared::{age, prepared_status, shows_age};
use super::tests::{
    available, drawn, label_of, open_rail_with, open_settings, section_button, sent,
};
use crate::hosts::tests::{aliased, connected, host, hosts};
use crate::layers;
use crate::local_time::{self, Zone};
use crate::operations::{OpKey, Work};
use crate::session;
use crate::test_support::{advance, center, click, meta, settle};

// ---- The prepared line, from a view alone --------------------------------------------------------------------------

/// A managed Ubuntu recipe with a ready prepared snapshot made at second 100 for Farhelm 0.38.0. Its IDs are opaque on
/// purpose: none belongs in the line, which needs only age, version and state.
fn prepared_recipe() -> RecipeView {
    let mut recipe = view(RecipeBase::ManagedUbuntu, 0);
    recipe.prepared = Some(PreparedSnapshotView {
        id: "private-prepared-id".into(),
        prepared_at: 100,
        farhelm_version: "0.38.0".into(),
        source_snapshot: "private-built-id".into(),
        stale_reason: None,
    });
    recipe
}

/// The line `recipe` shows at `now`, its times five hours west of UTC: its tone, its words and whether it runs.
fn prepared(recipe: &RecipeView, now: Option<i64>) -> (Tone, String, bool) {
    let line = prepared_status(recipe, &details(recipe), now, Zone::fixed(-5 * 3_600));
    (line.tone, line.text(), line.running)
}

/// Lazy preparation must explain both first use and reuse without claiming that an idle client's read is a current
/// freshness decision: the viewer's clock moves the age on, past expiry too, but only the helm marks a snapshot stale.
/// Specified (the old `prepared_status_keeps_readiness_last_checked_and_ages_display_only`): a recipe never prepared
/// says the first new host or session prepares it, muted; a ready one is positive, "when last checked", with its age
/// in seconds, minutes or hours (never negative), its Farhelm version and the 24-hour rule, or, when the viewer's clock
/// cannot say, its time to the minute in the viewer's local time (five hours west of UTC, which puts 00:01 UTC on the
/// first day of 1970 on the evening before); and ages saturate at the extremes.
#[test]
fn prepared_status_keeps_readiness_last_checked_and_ages_display_only() {
    assert_eq!(
        prepared(&view(RecipeBase::ManagedUbuntu, 0), Some(100)),
        (
            Tone::Muted,
            "Not prepared yet. The first new host or session will prepare it (takes about a minute).".into(),
            false
        )
    );
    let recipe = prepared_recipe();
    for (now, when) in [
        (Some(99), "0 s ago"),
        (Some(141), "41 s ago"),
        (Some(160), "1 min ago"),
        (Some(7300), "2 h ago"),
        (Some(86_500), "24 h ago"),
        (Some(86_501), "24 h ago"),
        (None, "at 1969-12-31 19:01"),
    ] {
        assert_eq!(
            prepared(&recipe, now),
            (
                Tone::Positive,
                format!(
                    "Ready for new hosts and sessions (last checked) · prepared {when} for Farhelm 0.38.0 · \
                     expires after 24 h"
                ),
                false
            )
        );
    }
    assert_eq!(age(i64::MIN, i64::MAX), "0 s");
    assert_eq!(age(i64::MAX, i64::MIN), format!("{} h", i64::MAX / 3600));
}

/// A recipe whose base the snapshot's place cannot run is never prepared there, so no line may promise that a new host
/// or session prepares it or tries again; a real container run found that promise on a container-image recipe, under
/// the row's own "cannot run" warning, which already says why. The helm keeps a prepared snapshot across a base change,
/// so the stale and ready states reach such a recipe too. Specified: on a container image, a never-prepared, a stale
/// and a ready recipe each read, muted, "Not prepared", and the ready one shows no age, so the section holds no clock
/// for it, where a ready managed Ubuntu recipe does; a failed preparation ends at the preparer's words and a stopped
/// one at "Preparation stopped when the helm stopped.", neither saying it tries again; a never-prepared recipe on
/// managed Ubuntu keeps the old promise.
#[test]
fn a_recipe_the_place_cannot_run_is_never_promised_a_preparation() {
    let base = RecipeBase::ContainerImage {
        reference: "example.test/team/dev:latest".into(),
        user: "dev".into(),
    };
    let ready = RecipeView {
        base: base.clone(),
        ..prepared_recipe()
    };
    let mut stale = ready.clone();
    if let Some(prepared) = stale.prepared.as_mut() {
        prepared.stale_reason = Some(PreparedStaleReason::Expired);
    }
    assert!(
        shows_age(&prepared_recipe(), &details(&prepared_recipe())),
        "premise: a ready managed Ubuntu recipe shows its age"
    );
    assert!(
        !shows_age(&ready, &details(&ready)),
        "no age to show, so the clock is not held for it"
    );
    for recipe in [view(base.clone(), 0), stale, ready] {
        assert_eq!(
            prepared(&recipe, Some(100)),
            (Tone::Muted, "Not prepared".into(), false),
            "{:?}",
            recipe.prepared
        );
    }
    let mut failed = view(base.clone(), 0);
    failed.preparation = PrepareView::Failed {
        step: PrepareStep::Creating,
        message: "gateway refused".into(),
        at: 200,
    };
    assert!(
        prepared(&failed, Some(201))
            .1
            .ends_with(": gateway refused.")
    );
    let mut stopped = view(base, 0);
    stopped.preparation = PrepareView::Interrupted { started_at: 100 };
    assert_eq!(
        prepared(&stopped, Some(201)).1,
        "Preparation stopped when the helm stopped."
    );
    assert_eq!(
        prepared(&view(RecipeBase::ManagedUbuntu, 0), Some(100)).1,
        "Not prepared yet. The first new host or session will prepare it (takes about a minute)."
    );
}

/// A snapshot can be fresh, prepared and still too large for the recipe's disk, and then every new host and session is
/// refused. "Ready" or "will prepare it" under the row's own disk warning would send the user to a launch that can't
/// start. Specified: with a 50 GB snapshot and a 40 GB disk, a never-prepared, a stale and a ready recipe each warn with
/// both sizes and what to do, and show no age, so the section holds no clock; a failed and a stopped preparation say
/// what new sandboxes need instead of that the next one tries again; a preparation already running still shows its
/// progress; and with a disk as large as the snapshot, the ready recipe says so again.
#[test]
fn a_disk_too_small_for_the_snapshot_is_never_called_ready() {
    let short = |mut recipe: RecipeView| {
        recipe.snapshot = Some(built(&[]));
        recipe.size.as_mut().unwrap().disk_gb = 40;
        recipe
    };
    let ready = short(prepared_recipe());
    let mut stale = ready.clone();
    if let Some(prepared) = stale.prepared.as_mut() {
        prepared.stale_reason = Some(PreparedStaleReason::Expired);
    }
    for recipe in [
        short(view(RecipeBase::ManagedUbuntu, 0)),
        stale,
        ready.clone(),
    ] {
        assert_eq!(
            prepared(&recipe, Some(160)),
            (
                Tone::Warning,
                "Not ready for new hosts and sessions: the 40 GB disk is too small for the 50 GB snapshot. Rebuild \
                 the snapshot or increase the disk size."
                    .into(),
                false
            ),
            "{:?}",
            recipe.prepared
        );
        assert!(!shows_age(&recipe, &details(&recipe)));
    }

    const NEEDS: &str = " New sandboxes need a rebuilt snapshot or a larger disk first.";
    let mut failed = ready.clone();
    failed.preparation = PrepareView::Failed {
        step: PrepareStep::Creating,
        message: "gateway refused".into(),
        at: 200,
    };
    let mut stopped = ready.clone();
    stopped.preparation = PrepareView::Interrupted { started_at: 100 };
    for recipe in [failed, stopped] {
        let (_, words, _) = prepared(&recipe, Some(201));
        assert!(
            words.ends_with(NEEDS) && !words.contains("tries again"),
            "{words:?}"
        );
    }
    let mut running = ready.clone();
    running.preparation = PrepareView::Preparing {
        step: PrepareStep::Creating,
        started_at: 100,
    };
    assert!(prepared(&running, Some(160)).2, "admitted work still shows");

    let mut fits = ready;
    fits.size.as_mut().unwrap().disk_gb = 50;
    assert!(
        prepared(&fits, Some(160))
            .1
            .starts_with("Ready for new hosts and sessions")
    );
    assert!(shows_age(&fits, &details(&fits)));
}

/// Every stale reason the helm reports tells the user when the work will happen, and no client time can override it.
/// Specified (the old `prepared_status_explains_each_helm_stale_reason`): each reason is a warning naming it, with the
/// next-new-host-or-session explanation, whatever the viewer's time.
#[test]
fn prepared_status_explains_each_helm_stale_reason() {
    for (reason, phrase) in [
        (PreparedStaleReason::Expired, "expired"),
        (PreparedStaleReason::FarhelmUpdated, "Farhelm updated"),
        (PreparedStaleReason::SnapshotRebuilt, "snapshot rebuilt"),
    ] {
        let mut recipe = prepared_recipe();
        if let Some(prepared) = recipe.prepared.as_mut() {
            prepared.stale_reason = Some(reason);
        }
        for now in [Some(0), Some(101), None] {
            assert_eq!(
                prepared(&recipe, now),
                (
                    Tone::Warning,
                    format!(
                        "Needs preparing again ({phrase}). The next new host or session will prepare it (takes about a minute)."
                    ),
                    false
                )
            );
        }
    }
}

/// A failed replacement can sit above an older snapshot indefinitely. Age the failure on the shared clock,
/// using its own local time if the clock can't tell us how long ago it happened.
#[test]
fn preparation_failure_ages_and_falls_back_to_local_time() {
    let mut recipe = prepared_recipe();
    recipe.preparation = PrepareView::Failed {
        step: PrepareStep::Installing,
        message: "no space".into(),
        at: 200,
    };
    assert!(shows_age(&recipe, &details(&recipe)));
    for (now, when) in [
        (Some(240), "40 s ago"),
        (Some(270), "1 min ago"),
        (None, "at 1969-12-31 19:03"),
    ] {
        let (_, words, running) = prepared(&recipe, now);
        assert!(!running);
        assert!(
            words.starts_with(&format!(
                "Preparation failed {when} while installing Farhelm"
            )),
            "{words}"
        );
    }
}

/// A retained snapshot must not hide replacement work that runs or failed. Specified (the old
/// `prepared_status_reports_all_phases_and_lazy_recovery`): each of the five phases shows as "Preparing for new hosts
/// and sessions: <phase> (step n of 5)" with its elapsed time (never negative, left out without a clock), and is the
/// running line. Only a live wait for a sandbox gets a busy note. Each failure names its age and phase with
/// the reason and the retry explanation. An interrupted preparation warns with the same explanation.
#[test]
fn prepared_status_reports_all_phases_and_lazy_recovery() {
    for (index, (step, label)) in [
        (PrepareStep::Creating, "creating the preparer sandbox"),
        (PrepareStep::Starting, "starting the preparer sandbox"),
        (PrepareStep::Installing, "installing Farhelm"),
        (PrepareStep::Snapshotting, "taking the prepared snapshot"),
        (PrepareStep::Finishing, "finishing up"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut recipe = prepared_recipe();
        recipe.preparation = PrepareView::Preparing {
            step,
            started_at: 100,
        };
        let note = match step {
            PrepareStep::Creating | PrepareStep::Starting => {
                " · This can take several minutes when Tensorlake is busy."
            }
            PrepareStep::Installing | PrepareStep::Snapshotting | PrepareStep::Finishing => "",
        };
        for (now, elapsed) in [
            (Some(99), " · 0 s"),
            (Some(141), " · 41 s"),
            (Some(160), " · 1 min"),
            (Some(3700), " · 1 h"),
            (None, ""),
        ] {
            assert_eq!(
                prepared(&recipe, now),
                (
                    Tone::Plain,
                    format!(
                        "Preparing for new hosts and sessions: {label} (step {} of 5){elapsed}{note}",
                        index + 1
                    ),
                    true
                )
            );
        }
        recipe.preparation = PrepareView::Failed {
            step,
            message: "gateway refused".into(),
            at: 200,
        };
        assert_eq!(
            prepared(&recipe, Some(201)),
            (
                Tone::Error,
                format!(
                    "Preparation failed 1 s ago while {label} (step {} of 5): gateway refused. The next new host or session \
                     tries again.",
                    index + 1
                ),
                false
            )
        );
    }
    let mut recipe = prepared_recipe();
    recipe.preparation = PrepareView::Interrupted { started_at: 100 };
    assert_eq!(
        prepared(&recipe, Some(201)),
        (
            Tone::Warning,
            "Preparation stopped when the helm stopped. The next new host or session tries again."
                .into(),
            false
        )
    );
}

// ---- The section, over the fake helm -------------------------------------------------------------------------------

/// One recipe place as `GET /api/recipe-places` lists it, and so as the pushed places carry it: `recipe` at the
/// container host `host` (`None` for the Tensorlake account), with every flag off and nothing recorded unless `fields`
/// sets it.
fn place(recipe: &str, host: Option<i64>, fields: Value) -> Value {
    let mut place = json!({
        "recipe": recipe,
        "details": { "provider": "podman" },
        "place": match host {
            Some(host) => json!({ "kind": "podman_host", "host": host }),
            None => json!({ "kind": "tensorlake_account" }),
        },
        "ready": false, "building": false, "reason": null, "built_at": null, "prepared_at": null, "step": null,
        "cleanup_pending": false,
    });
    if let (Some(place), Some(fields)) = (place.as_object_mut(), fields.as_object()) {
        place.extend(fields.clone());
    }
    place
}

/// Give the account its own key. Only fixtures construct both collections
/// from a catalog entry. The UI must follow even a place-only update.
pub(crate) fn account_place(recipe: &Value) -> Value {
    place(
        recipe["name"].as_str().expect("recipe name"),
        None,
        json!({
            "details": {
                "provider": "tensorlake",
                "snapshot": recipe["snapshot"],
                "build": recipe["build"],
                "prepared": recipe["prepared"],
                "preparation": recipe["preparation"],
            },
            "built_at": recipe["snapshot"]["built_at"],
            "prepared_at": recipe["prepared"]["prepared_at"],
            "building": recipe["build"]["state"] == "building" || recipe["preparation"]["state"] == "preparing",
            "cleanup_pending": recipe["cleanup_pending"],
        }),
    )
}

/// `places` keyed as the helm files them (`RecipePlaceView::key`), with that order.
fn keyed_places(places: Vec<Value>) -> (CollectionMeta, Vec<KeyedEntry>) {
    let entries: Vec<KeyedEntry> = places
        .into_iter()
        .map(|value| {
            let view: RecipePlaceView =
                serde_json::from_value(value.clone()).expect("the test's place decodes");
            KeyedEntry {
                key: RecipePlaceView::key(&view.recipe, view.place),
                value,
            }
        })
        .collect();
    let order: Vec<&str> = entries.iter().map(|entry| entry.key.as_str()).collect();
    (meta(&order), entries)
}

/// The pushed places holding `places`, for the helm's first snapshot.
pub(super) fn places_state(places: Vec<Value>) -> CollectionState {
    let (meta, entries) = keyed_places(places);
    CollectionState {
        collection: Collection::RecipePlaces,
        meta,
        entries,
    }
}

/// Push `places` as every recipe's places, each entry replaced whole and nothing removed.
pub(super) fn push_places(helm: &mut FakeHelm, places: Vec<Value>) {
    helm.push(places_changes(places));
}

/// The change [`push_places`] sends, for a test that applies it itself, between two frames.
pub(super) fn places_changes(places: Vec<Value>) -> CollectionChanges {
    let (meta, upsert) = keyed_places(places);
    CollectionChanges {
        collection: Collection::RecipePlaces,
        meta,
        upsert,
        remove: Vec::new(),
    }
}

/// `build-box` (registry id 7, a connected ssh host) as the pushed hosts collection lists it, where the places' names
/// come from.
fn build_box() -> CollectionState {
    hosts(&[aliased(
        host(7, "ssh", connected()),
        "build-box",
        "dev@build-box.invalid",
    )])
}

/// The app over the fake helm with `build-box` in the hosts, `recipes` as the catalog and `places` as the places in its
/// first snapshot, Settings open at Recipes and the account read answered with a saved key.
fn show_recipes_with_places(
    cx: &mut TestAppContext,
    recipes: Vec<Value>,
    places: Vec<Value>,
) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx, _gear) = open_rail_with(
        cx,
        &Preferences::default(),
        vec![build_box(), catalog(recipes), places_state(places)],
    );
    open_settings(cx);
    click(cx, section_button(Section::Recipes));
    answer_account(&mut helm, cx, true);
    (helm, cx)
}

/// The one command sent since the last call, checked to be `name`'s rebuild at container host `host`: `POST
/// /api/recipes/<name>/rebuild` with the place in its body.
fn one_rebuild(helm: &mut FakeHelm, name: &str, host: i64) -> FakeCommand {
    let mut sent = sent(helm);
    assert_eq!(sent.len(), 1, "one command: {sent:?}");
    let rebuild = sent.remove(0);
    assert_eq!(
        (rebuild.method, rebuild.path.clone(), rebuild.body.clone()),
        (
            Method::Post,
            format!("/api/recipes/{name}/rebuild"),
            Some(json!({ "place": { "kind": "podman_host", "host": host } }))
        ),
        "the rebuild's POST"
    );
    rebuild
}

/// A single recipe can have an account and several hosts (R-7Y32C).
/// Each gets its own status. A removed host keeps its running step,
/// and a push advances it without a read.
#[gpui::test]
fn the_pushed_places_draw_a_line_per_container_place_with_its_hosts_name(cx: &mut TestAppContext) {
    let (mut helm, cx) = show_recipes_with_places(
        cx,
        vec![entry("rust-dev", idle(), Value::Null)],
        vec![
            account_place(&entry("rust-dev", building(), Value::Null)),
            place(
                "rust-dev",
                Some(7),
                json!({ "ready": true, "built_at": 1_793_714_525, "cleanup_pending": true }),
            ),
            place(
                "rust-dev",
                Some(9),
                json!({ "building": true, "step": "installing packages" }),
            ),
        ],
    );
    cx.update(|_, cx| local_time::pin(2 * 3_600, cx));
    crate::test_support::redraw(cx);
    assert!(!drawn(cx, "recipe-rust-dev-places-reading"));
    assert!(
        label_of(cx, "recipe-rust-dev-snapshot")
            .is_some_and(|name| name.contains("Tensorlake · Building snapshot")),
        "the account status comes from its place even when the catalog still says idle"
    );
    assert_eq!(
        label_of(cx, "recipe-rust-dev-place-7").as_deref(),
        Some(
            "build-box · Ready · Built 2026-11-03 16:02:05 · Cleanup from an earlier build is unfinished"
        )
    );
    assert_eq!(
        label_of(cx, "recipe-rust-dev-place-9").as_deref(),
        Some("Removed host · Preparing… · installing packages")
    );
    assert_eq!(available(cx, "recipe-rebuild-rust-dev-7"), Some(true));
    assert_eq!(
        available(cx, "recipe-rebuild-rust-dev-9"),
        Some(false),
        "a place that builds offers no Rebuild"
    );
    assert_eq!(
        label_of(cx, "recipe-rebuild-rust-dev-7").as_deref(),
        Some("Rebuild rust-dev on build-box"),
        "the button names its recipe and place"
    );

    push_places(
        &mut helm,
        vec![place(
            "rust-dev",
            Some(9),
            json!({ "building": true, "step": "building the image" }),
        )],
    );
    settle(cx);
    assert_eq!(
        label_of(cx, "recipe-rust-dev-place-9").as_deref(),
        Some("Removed host · Preparing… · building the image")
    );
    assert_eq!(sent(&mut helm), [], "a push is not answered with a read");
}

/// A recent preparation says nothing about the age of the agents. The
/// host's status must keep both local times, escape each recorded version
/// and drop missing versions on a later push. Rebuild explains how to
/// update the agents without changing existing containers (R-7Y32C).
#[gpui::test]
fn a_host_line_keeps_the_build_time_and_agent_versions_beside_preparation(cx: &mut TestAppContext) {
    let (mut helm, cx) =
        show_recipes_with_places(cx, vec![entry("rust-dev", idle(), Value::Null)], Vec::new());
    cx.update(|_, cx| local_time::pin(2 * 3_600, cx));
    for (details, versions) in [
        (
            json!({
                "provider": "podman",
                "claude_version": "2.0.1\u{202e} (Claude Code)",
                "codex_version": "codex-cli 0.40.\u{200b}0",
            }),
            " · 2.0.1<U+202E> (Claude Code) · codex-cli 0.40.<U+200B>0",
        ),
        (
            json!({"provider":"podman", "codex_version":"codex-cli 0.40.0"}),
            " · codex-cli 0.40.0",
        ),
        (json!({"provider":"podman"}), ""),
    ] {
        let fields = json!({
            "ready": true, "details": details,
            "built_at": 1_791_036_125, "prepared_at": 1_793_714_525,
        });
        push_places(&mut helm, vec![place("rust-dev", Some(7), fields)]);
        settle(cx);
        assert_eq!(
            label_of(cx, "recipe-rust-dev-place-7"),
            Some(format!(
                "build-box · Ready · Built 2026-10-03 16:02:05{versions} · Prepared 2026-11-03 16:02:05"
            ))
        );
    }
    const REBUILD: &str = "recipe-rebuild-rust-dev-7";
    assert_eq!(available(cx, REBUILD), Some(true));
    let at = center(cx, REBUILD);
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    advance(cx, layers::HOVER_DELAY);
    assert_eq!(
        cx.update(|window, cx| layers::shown_tooltip(window, cx))
            .map(|tooltip| tooltip.text)
            .as_deref(),
        Some(
            "Build a new image on this host with updated Claude Code, Codex and recipe packages. Existing containers keep their files."
        )
    );
}

/// An account can retain failed work while unavailable. The failure
/// decides which action to offer and availability decides whether it can
/// run. A base change must still explain why no action remains, even
/// after the helm stops listing the account.
/// Both the command output and the reason a retry is unavailable can have
/// several lines. Keep them readable in the row and in its spoken status.
#[gpui::test]
fn account_actions_follow_the_pushed_place(cx: &mut TestAppContext) {
    const BUILD: &str = "recipe-build-rust-dev";
    let recipe = entry("rust-dev", idle(), Value::Null);
    let mut failed = account_place(&entry(
        "rust-dev",
        json!({
            "state": "failed", "step": "connecting", "at": 1, "message": "connection failed\nno route"
        }),
        Value::Null,
    ));
    failed["unavailable_reason"] = json!("Account unavailable\ncheck key");
    failed["cleanup_pending"] = json!(true);
    let (mut helm, cx) = show_recipes_with_places(cx, vec![recipe.clone()], vec![failed.clone()]);
    let status = label_of(cx, "recipe-rust-dev-snapshot").expect("account status");
    let painted = crate::session_list::tests::painted(&crate::test_support::frame(cx)).join("\n");
    for expected in [
        "connection failed\nno route",
        "Account unavailable\ncheck key",
        "Couldn't delete",
    ] {
        assert!(status.contains(expected), "{status}");
        assert!(painted.contains(expected), "{painted}");
    }
    assert_eq!(label_of(cx, BUILD).as_deref(), Some("Retry for rust-dev"));
    assert_eq!(available(cx, BUILD), Some(false));
    click(cx, BUILD);
    assert_eq!(sent(&mut helm), []);

    failed["unavailable_reason"] = Value::Null;
    push_places(&mut helm, vec![failed]);
    settle(cx);
    assert_eq!(available(cx, BUILD), Some(true));
    assert_eq!(label_of(cx, BUILD).as_deref(), Some("Retry for rust-dev"));

    helm.push(CollectionChanges {
        collection: Collection::RecipePlaces,
        meta: meta(&[]),
        remove: vec![RecipePlaceView::key(
            "rust-dev",
            farhelm_proto::Place::TensorlakeAccount,
        )],
        upsert: Vec::new(),
    });
    settle(cx);
    assert_eq!(available(cx, BUILD), Some(false));
    assert!(words(cx).contains("The Tensorlake account is unavailable."));

    let mut unsupported = recipe;
    unsupported["base"] =
        json!({"kind":"container_image","reference":"example.test/team/base:latest","user":"dev"});
    push_catalog(&mut helm, vec![unsupported]);
    settle(cx);
    assert!(!drawn(cx, BUILD));
    assert!(!words(cx).contains("connection failed"));
    assert!(words(cx).contains("This recipe's base cannot run on Tensorlake"));
    assert_eq!(sent(&mut helm), []);
}

/// A recipe edited after a host's image was built stays ready there, because
/// launches keep using that image, so the line has to say that the edit is not
/// in it. Specified: the line adds "Changed since this image was built; rebuild
/// to apply" after a ready image's date, an old image's text and a failed
/// rebuild's. At an unavailable host and while a rebuild runs, where Rebuild is
/// disabled, it states the change without the advice. An unchanged recipe's
/// line says nothing about it, which the other line tests cover.
#[gpui::test]
fn a_host_line_says_when_the_recipe_changed_since_its_image_was_built(cx: &mut TestAppContext) {
    const LINE: &str = "recipe-rust-dev-place-7";
    let changed = |mut fields: Value| {
        fields["details"] = json!({ "provider": "podman", "changed_since_built": true });
        place("rust-dev", Some(7), fields)
    };
    let (mut helm, cx) = show_recipes_with_places(
        cx,
        vec![entry("rust-dev", idle(), Value::Null)],
        vec![changed(json!({ "ready": true }))],
    );
    assert_eq!(
        label_of(cx, LINE).as_deref(),
        Some("build-box · Ready · Changed since this image was built; rebuild to apply")
    );
    cx.update(|_, cx| local_time::pin(0, cx));
    for (fields, line, rebuild) in [
        (
            json!({ "ready": true, "prepared_at": 1_700_000_000 }),
            "build-box · Ready · Prepared 2023-11-14 22:13:20 · Changed since this image was \
             built; rebuild to apply",
            true,
        ),
        (
            json!({ "reason": "Preparation is more than 24 hours old. It runs again at next launch" }),
            "build-box · Preparation is more than 24 hours old. It runs again at next launch · \
             Changed since this image was built; rebuild to apply",
            true,
        ),
        (
            json!({
                "ready": true,
                "reason": "Rebuild failed: no such package. New sessions use the previous image."
            }),
            "build-box · Rebuild failed: no such package. New sessions use the previous image. · \
             Changed since this image was built; rebuild to apply",
            true,
        ),
        (
            json!({ "ready": true, "unavailable_reason": "Podman is not installed" }),
            "build-box · Podman is not installed · Changed since this image was built",
            false,
        ),
        (
            json!({ "ready": true, "building": true, "step": "installing packages" }),
            "build-box · Preparing… · installing packages · Changed since this image was built",
            false,
        ),
    ] {
        push_places(&mut helm, vec![changed(fields)]);
        settle(cx);
        assert_eq!(label_of(cx, LINE).as_deref(), Some(line));
        assert_eq!(available(cx, "recipe-rebuild-rust-dev-7"), Some(rebuild));
    }
    assert_eq!(sent(&mut helm), []);
}

/// The user needs both what stopped and what remains. A retained image
/// keeps both dates and its edit warning. Switching to an unsupported base adds
/// a refusal without hiding the interruption or pending cleanup. A host
/// refusal must survive that switch even when there is no build history.
#[gpui::test]
fn a_host_line_keeps_unfinished_work_beside_the_image_and_cleanup(cx: &mut TestAppContext) {
    const LINE: &str = "recipe-rust-dev-place-7";
    let mut recipe = entry("rust-dev", idle(), Value::Null);
    let (mut helm, cx) = show_recipes_with_places(cx, vec![recipe.clone()], Vec::new());
    cx.update(|_, cx| local_time::pin(0, cx));
    let changed = json!({"provider": "podman", "changed_since_built": true});
    const REBUILD: &str = "Rebuild interrupted. New sessions use the previous image";
    for (fields, status) in [
        (json!({"reason": "Build interrupted"}), "Build interrupted"),
        (
            json!({"reason": "Preparation incomplete", "built_at": 1_700_000_000, "details": changed}),
            "Preparation incomplete · Built 2023-11-14 22:13:20 · Changed since this image was built; rebuild to apply",
        ),
        (
            json!({"reason": REBUILD, "ready": true, "built_at": 1_700_000_000, "prepared_at": 1_700_000_001, "details": changed}),
            "Rebuild interrupted. New sessions use the previous image · Built 2023-11-14 22:13:20 · Prepared 2023-11-14 22:13:21 · Changed since this image was built; rebuild to apply",
        ),
    ] {
        let mut fields = fields;
        fields["cleanup_pending"] = json!(true);
        push_places(&mut helm, vec![place("rust-dev", Some(7), fields)]);
        settle(cx);
        assert_eq!(
            label_of(cx, LINE),
            Some(format!(
                "build-box · {status} · Cleanup from an earlier build is unfinished"
            ))
        );
    }
    recipe["base"] = json!({"kind": "image", "image": "ubuntu:24.04"});
    push_catalog(&mut helm, vec![recipe]);
    for (fields, line) in [
        (
            json!({"reason": "Build interrupted", "cleanup_pending": true}),
            "build-box · Build interrupted · This recipe's base cannot run in a container · \
             Cleanup from an earlier build is unfinished",
        ),
        (
            json!({"unavailable_reason": "Podman is not installed"}),
            "build-box · Podman is not installed · This recipe's base cannot run in a container",
        ),
        (
            json!({
                "reason": "Build interrupted", "cleanup_pending": true,
                "unavailable_reason": "Podman is not installed"
            }),
            "build-box · Build interrupted · This recipe's base cannot run in a container · \
             Podman is not installed · Cleanup from an earlier build is unfinished",
        ),
    ] {
        push_places(&mut helm, vec![place("rust-dev", Some(7), fields)]);
        settle(cx);
        assert_eq!(label_of(cx, LINE).as_deref(), Some(line));
    }
}

/// While a preparation runs, the helm still sends why the image it replaces is old, or how the last attempt failed.
/// Showing that instead would tell the user to wait for a launch, or to retry, when the work is already under way
/// (R-7Y32C). Specified: a place being prepared, with a step and either reason, says "Preparing…" and the step and leaves
/// the reason out. With a reason why its host is unavailable, it says that after the step. Once the work ends, the
/// place's own reason shows again.
#[gpui::test]
fn a_running_preparation_comes_before_the_places_reasons(cx: &mut TestAppContext) {
    const LINE: &str = "recipe-rust-dev-place-7";
    let (mut helm, cx) =
        show_recipes_with_places(cx, vec![entry("rust-dev", idle(), Value::Null)], Vec::new());
    const OLD: &str = "Preparation is more than 24 hours old. It runs again at next launch";
    const REFUSAL: &str = "Podman is not installed";
    for (fields, line) in [
        (
            json!({ "building": true, "step": "Installing packages", "reason": OLD }),
            "build-box · Preparing… · Installing packages".to_owned(),
        ),
        (
            json!({ "building": true, "step": "Installing packages", "reason": "package installation failed" }),
            "build-box · Preparing… · Installing packages".to_owned(),
        ),
        (
            json!({ "building": true, "step": "Installing packages", "reason": OLD, "unavailable_reason": REFUSAL }),
            format!("build-box · Preparing… · Installing packages · {REFUSAL}"),
        ),
        (json!({ "reason": OLD }), format!("build-box · {OLD}")),
    ] {
        push_places(&mut helm, vec![place("rust-dev", Some(7), fields)]);
        settle(cx);
        assert_eq!(label_of(cx, LINE), Some(line));
    }
}

/// A build failure and a current duplicate ID explain different problems. Keep both
/// on the row and show only the current refusal on Rebuild, with the ID escaped once.
#[gpui::test]
fn a_duplicate_id_explains_the_place_and_its_disabled_rebuild(cx: &mut TestAppContext) {
    const REBUILD: &str = "recipe-rebuild-rust-dev-7";
    let (mut helm, cx) = show_recipes_with_places(
        cx,
        vec![entry("rust-dev", idle(), Value::Null)],
        vec![place(
            "rust-dev",
            Some(7),
            json!({
                "reason": "Build interrupted",
                "unavailable_reason": "Farhelm ID \"prod<U+0020>1\"",
                "duplicate_identity": {
                    "surface": "container_check", "identity": "prod 1", "holder_name": "אב\nbox"
                }
            }),
        )],
    );
    let label = label_of(cx, "recipe-rust-dev-place-7").unwrap();
    let refusal = label
        .strip_prefix("build-box · Build interrupted · ")
        .unwrap();
    assert!(
        refusal.contains("Hosts panel in the main window"),
        "{label}"
    );
    let drawn = super::tests::painted(cx);
    for value in ["prod<U+0020>1", "אב<U+000A>box"] {
        assert!(refusal.contains(value), "{label}");
        assert!(
            crate::host_text::tests::paints_isolated(&drawn, value),
            "{drawn}"
        );
    }
    assert_eq!(available(cx, REBUILD), Some(false));
    let at = center(cx, REBUILD);
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    advance(cx, layers::HOVER_DELAY);
    assert_eq!(
        cx.update(|window, cx| layers::shown_tooltip(window, cx))
            .map(|tooltip| tooltip.text)
            .as_deref(),
        Some(refusal)
    );
    click(cx, REBUILD);
    assert_eq!(sent(&mut helm), []);

    // A job rejected by the same admission check adds no new explanation.
    push_places(
        &mut helm,
        vec![place(
            "rust-dev",
            Some(7),
            json!({
                "reason": farhelm_proto::ui_channel::DUPLICATE_NOTICE,
                "unavailable_reason": "duplicate",
                "duplicate_identity": {"surface":"container_check", "identity":"prod 1", "holder_name":"אב\nbox"}
            }),
        )],
    );
    settle(cx);
    assert_eq!(
        label_of(cx, "recipe-rust-dev-place-7"),
        Some(format!("build-box · {refusal}"))
    );
}

/// A previous build failure keeps its output lines, and the place's current
/// refusal stands beside it: a user who reads only the failure would try to
/// fix the build, although nothing can run on that host. The refusal also
/// explains the disabled Rebuild on hover. When the refusal is the failure's
/// words, with or without a cause after them, the line says it once. The user
/// can retry the failure as soon as the helm clears the refusal.
#[gpui::test]
fn an_unavailable_place_explains_its_disabled_rebuild(cx: &mut TestAppContext) {
    const REBUILD: &str = "recipe-rebuild-rust-dev-7";
    let (mut helm, cx) = show_recipes_with_places(
        cx,
        vec![entry("rust-dev", idle(), Value::Null)],
        vec![place(
            "rust-dev",
            Some(7),
            json!({
                "reason": "package installation failed\nno such package",
                "unavailable_reason": "Podman is not installed"
            }),
        )],
    );
    assert_eq!(
        label_of(cx, "recipe-rust-dev-place-7").as_deref(),
        Some("build-box · package installation failed\nno such package · Podman is not installed")
    );
    let painted = crate::session_list::tests::painted(&crate::test_support::frame(cx)).join("\n");
    assert!(
        painted.contains("package installation failed\nno such package"),
        "{painted}"
    );
    assert_eq!(available(cx, REBUILD), Some(false));
    let at = center(cx, REBUILD);
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    advance(cx, layers::HOVER_DELAY);
    assert_eq!(
        cx.update(|window, cx| layers::shown_tooltip(window, cx))
            .map(|tooltip| tooltip.text)
            .as_deref(),
        Some("Podman is not installed")
    );
    click(cx, REBUILD);
    assert_eq!(sent(&mut helm), []);

    push_places(
        &mut helm,
        vec![place(
            "rust-dev",
            Some(7),
            json!({
                "reason": "Podman is not installed",
                "unavailable_reason": "Podman is not installed"
            }),
        )],
    );
    settle(cx);
    assert_eq!(
        label_of(cx, "recipe-rust-dev-place-7").as_deref(),
        Some("build-box · Podman is not installed")
    );

    // The recipe keeps only the outer sentence of a failed check, while the
    // host's refusal carries its cause.
    const FAILED: &str = "could not identify the container host's operating system";
    let refusal = format!("{FAILED} — connection timed out");
    let fields = json!({ "reason": FAILED, "unavailable_reason": refusal });
    push_places(&mut helm, vec![place("rust-dev", Some(7), fields)]);
    settle(cx);
    assert_eq!(
        label_of(cx, "recipe-rust-dev-place-7"),
        Some(format!("build-box · {refusal}"))
    );

    // A step prefix makes the build error the fuller explanation this time.
    let fields = json!({
        "reason": format!("Installing Codex: {FAILED}"),
        "unavailable_reason": refusal
    });
    push_places(&mut helm, vec![place("rust-dev", Some(7), fields)]);
    settle(cx);
    assert_eq!(
        label_of(cx, "recipe-rust-dev-place-7"),
        Some(format!("build-box · Installing Codex: {refusal}"))
    );

    let fields = json!({
        "reason": "Installing Codex: Podman is not installed",
        "unavailable_reason": "Podman is not installed"
    });
    push_places(&mut helm, vec![place("rust-dev", Some(7), fields)]);
    settle(cx);
    assert_eq!(
        label_of(cx, "recipe-rust-dev-place-7").as_deref(),
        Some("build-box · Installing Codex: Podman is not installed")
    );

    // The host recovers after the recipe moves to a different provider. The
    // historical error still has a row, and the current base blocks Rebuild.
    let mut recipe = entry("rust-dev", idle(), Value::Null);
    recipe["base"] = json!({"kind": "image", "image": "ubuntu:24.04"});
    push_catalog(&mut helm, vec![recipe]);
    push_places(
        &mut helm,
        vec![place(
            "rust-dev",
            Some(7),
            json!({"reason": "package installation failed"}),
        )],
    );
    settle(cx);
    assert_eq!(
        label_of(cx, "recipe-rust-dev-place-7").as_deref(),
        Some(
            "build-box · package installation failed · This recipe's base cannot run in a container"
        )
    );
    assert_eq!(available(cx, REBUILD), Some(false));
    // The earlier click dismissed the tooltip while keeping hover on Rebuild; leave the button
    // first so moving back onto it starts a fresh hover for the updated base refusal.
    cx.simulate_mouse_move(
        gpui::point(gpui::px(1.), gpui::px(1.)),
        None,
        gpui::Modifiers::none(),
    );
    settle(cx);
    let at = center(cx, REBUILD);
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    advance(cx, layers::HOVER_DELAY);
    assert_eq!(
        cx.update(|window, cx| layers::shown_tooltip(window, cx))
            .map(|tooltip| tooltip.text)
            .as_deref(),
        Some("This recipe's base cannot run in a container")
    );
    click(cx, REBUILD);
    assert_eq!(sent(&mut helm), []);

    // A retained image can be fresh without being usable by the new base.
    // Neither freshness nor an absent image should promise a launch here.
    for ready in [true, false] {
        push_places(
            &mut helm,
            vec![place("rust-dev", Some(7), json!({"ready": ready}))],
        );
        settle(cx);
        assert_eq!(
            label_of(cx, "recipe-rust-dev-place-7").as_deref(),
            Some("build-box · This recipe's base cannot run in a container")
        );
        assert_eq!(available(cx, REBUILD), Some(false));
    }

    push_catalog(&mut helm, vec![entry("rust-dev", idle(), Value::Null)]);
    settle(cx);
    assert_eq!(available(cx, REBUILD), Some(true));
    click(cx, REBUILD);
    one_rebuild(&mut helm, "rust-dev", 7);
}

/// Until the store has the places there is nothing to draw, and drawing no line would claim the recipe has no places.
/// The helm pushes them with its first snapshot, so this shows only against a snapshot without them. Specified: with
/// a catalog but no places in the snapshot, the row says "Checking recipe builds…".
#[gpui::test]
fn places_not_pushed_yet_read_as_reading(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail_with(
        cx,
        &Preferences::default(),
        vec![catalog(vec![entry("rust-dev", idle(), Value::Null)])],
    );
    open_settings(cx);
    click(cx, section_button(Section::Recipes));
    answer_account(&mut helm, cx, true);
    assert_eq!(
        label_of(cx, "recipe-rust-dev-places-reading").as_deref(),
        Some("Checking recipe builds…")
    );
}

/// Places the helm could not read must not look like a recipe with no places. Specified: once the helm pushes that it
/// could not read the places, replace host lines with the error, retain the account's cleanup warning and offer
/// Retry loading even when the catalog is readable.
#[gpui::test]
fn unreadable_places_show_their_reason_in_the_row(cx: &mut TestAppContext) {
    let recipe = entry("rust-dev", idle(), Value::Null);
    let mut account = account_place(&recipe);
    account["cleanup_pending"] = json!(true);
    let places = vec![
        place("rust-dev", Some(7), json!({ "ready": true })),
        account,
    ];
    let (mut helm, cx) = show_recipes_with_places(cx, vec![recipe], places.clone());
    assert!(drawn(cx, "recipe-rust-dev-place-7"), "the premise");
    let (kept, _) = keyed_places(places);
    helm.push(CollectionChanges {
        collection: Collection::RecipePlaces,
        meta: CollectionMeta {
            availability: Availability::Unavailable {
                error: "could not read recipe places".into(),
            },
            ..kept
        },
        upsert: Vec::new(),
        remove: Vec::new(),
    });
    settle(cx);
    assert_eq!(
        label_of(cx, "recipe-rust-dev-places-error").as_deref(),
        Some("could not read recipe places")
    );
    assert!(!drawn(cx, "recipe-rust-dev-place-7"));
    assert!(words(cx).contains("may be out of date"));
    assert!(words(cx).contains("Couldn't delete"));
    click(cx, "recipes-retry");
    answer_account(&mut helm, cx, true);
    push_places(
        &mut helm,
        vec![place("rust-dev", Some(7), json!({ "ready": true }))],
    );
    settle(cx);
    assert!(drawn(cx, "recipe-rust-dev-place-7"));
}

/// A place's Rebuild starts or joins work that can take minutes, so the helm accepts it (202) and pushes the place
/// building before that reply; it shares the recipe's key with the snapshot build, so one request at a time per
/// recipe. Specified: Rebuild sends `POST /api/recipes/<name>/rebuild` with the place, as Save work on the recipe's key,
/// and while it is out every Rebuild and the snapshot build of the recipe are busy; the helm's push of the place
/// building and then the 202 settle the key and show the place building with no Rebuild offered, with nothing read.
#[gpui::test]
fn a_places_rebuild_is_accepted_under_the_recipes_key_and_the_push_shows_it_building(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = show_recipes_with_places(
        cx,
        vec![entry("rust-dev", idle(), Value::Null)],
        vec![
            account_place(&entry("rust-dev", idle(), Value::Null)),
            place("rust-dev", Some(7), json!({ "ready": true })),
        ],
    );
    assert_eq!(
        pressable(cx, "recipe-build-rust-dev"),
        Some(true),
        "the snapshot action initially accepts a press"
    );
    click(cx, "recipe-rebuild-rust-dev-7");
    let rebuild = one_rebuild(&mut helm, "rust-dev", 7);
    let work = cx.update(|_, cx| {
        session::current_operations(cx)
            .and_then(|operations| operations.read(cx).in_flight(&OpKey::recipe("rust-dev")))
    });
    assert_eq!(work, Some(Work::Save));
    assert_eq!(
        pressable(cx, "recipe-rebuild-rust-dev-7"),
        Some(false),
        "busy while out"
    );
    assert_eq!(
        pressable(cx, "recipe-build-rust-dev"),
        Some(false),
        "the snapshot build shares the key"
    );

    // The helm pushes what a command changed before its reply.
    push_places(
        &mut helm,
        vec![
            account_place(&entry("rust-dev", idle(), Value::Null)),
            place(
                "rust-dev",
                Some(7),
                json!({ "building": true, "step": "building the image" }),
            ),
        ],
    );
    helm.reply(rebuild.id, 202, None);
    settle(cx);
    assert_eq!(sent(&mut helm), [], "nothing is read after the rebuild");
    assert_eq!(
        label_of(cx, "recipe-rust-dev-place-7").as_deref(),
        Some("build-box · Preparing… · building the image")
    );
    assert_eq!(available(cx, "recipe-rebuild-rust-dev-7"), Some(false));
}

/// A refused Rebuild must say why, in the helm's words, where the recipe's refusals show; and a push that shows the
/// recipe building there settles it, as one showing its snapshot building does. Specified: a Rebuild refused with 409
/// shows the helm's words under the row and sends nothing more; a push of that place building drops the line.
#[gpui::test]
fn a_refused_rebuild_shows_under_the_row_until_a_push_shows_it_building(cx: &mut TestAppContext) {
    let (mut helm, cx) = show_recipes_with_places(
        cx,
        vec![entry("rust-dev", idle(), Value::Null)],
        vec![place("rust-dev", Some(7), json!({ "ready": true }))],
    );
    click(cx, "recipe-rebuild-rust-dev-7");
    let rebuild = one_rebuild(&mut helm, "rust-dev", 7);
    helm.reply(rebuild.id, 409, Some(json!("the recipe is being deleted")));
    settle(cx);
    assert_eq!(
        label_of(cx, "recipe-rust-dev-build-error").as_deref(),
        Some("the recipe is being deleted")
    );
    assert_eq!(sent(&mut helm), [], "a refusal sends nothing more");

    push_places(
        &mut helm,
        vec![place("rust-dev", Some(7), json!({ "building": true }))],
    );
    settle(cx);
    assert!(
        !drawn(cx, "recipe-rust-dev-build-error"),
        "a place building drops it"
    );
}

/// A launch can start preparation while a refusal is showing. Both
/// build and preparation set the shared busy flag, but only an explicit
/// snapshot build supersedes the refused request.
#[gpui::test]
fn account_preparation_keeps_a_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx) = show_recipes_with_places(
        cx,
        vec![entry("rust-dev", idle(), Value::Null)],
        vec![place("rust-dev", Some(7), json!({ "ready": true }))],
    );
    click(cx, "recipe-rebuild-rust-dev-7");
    let rebuild = one_rebuild(&mut helm, "rust-dev", 7);
    helm.reply(rebuild.id, 409, Some(json!("the recipe is being deleted")));
    settle(cx);
    assert!(
        drawn(cx, "recipe-rust-dev-build-error"),
        "the premise: the refusal shows"
    );

    push_places(
        &mut helm,
        vec![
            {
                let mut recipe = entry("rust-dev", idle(), Value::Null);
                recipe["preparation"] =
                    json!({"state": "preparing", "step": "installing", "started_at": 1});
                account_place(&recipe)
            },
            place("rust-dev", Some(7), json!({ "ready": true })),
        ],
    );
    settle(cx);
    assert!(
        label_of(cx, "recipe-rust-dev-prepared")
            .is_some_and(|label| label.contains("Preparing for new hosts and sessions")),
        "the push advanced the account while the catalog stayed idle"
    );
    assert!(
        drawn(cx, "recipe-rust-dev-build-error"),
        "the account's preparation keeps it"
    );
}

/// Refusals are settled on every push of anything, and a build announces each of its steps, so settling on a recipe
/// being shown building, rather than on its starting to build, would drop a Rebuild refused while another place of the
/// same recipe already builds at the next unrelated push, before anyone could read it. Specified: with place 9 of
/// `rust-dev` already pushed building, a Rebuild at place 7 refused with 409 shows the helm's words; a push of the
/// catalog adding another recipe, which changes nothing about `rust-dev`, keeps them.
#[gpui::test]
fn a_refusal_stays_while_another_place_of_its_recipe_already_builds(cx: &mut TestAppContext) {
    let (mut helm, cx) = show_recipes_with_places(
        cx,
        vec![entry("rust-dev", idle(), Value::Null)],
        vec![
            place("rust-dev", Some(7), json!({ "ready": true })),
            place("rust-dev", Some(9), json!({ "building": true })),
        ],
    );
    assert!(
        place_9_builds(cx),
        "the premise: place 9 has a line, drawn building"
    );
    refuse_rebuild_at_7(&mut helm, cx);

    push_catalog(
        &mut helm,
        vec![
            entry("rust-dev", idle(), Value::Null),
            entry("other", idle(), Value::Null),
        ],
    );
    settle(cx);
    assert!(drawn(cx, "recipe-other"), "the premise: the push landed");
    assert_eq!(
        label_of(cx, "recipe-rust-dev-build-error").as_deref(),
        Some("the recipe is being deleted"),
        "an unrelated push keeps it"
    );
}

/// Whether place 9's line is drawn, building: the premise of the tests that need another place of the recipe building.
fn place_9_builds(cx: &mut VisualTestContext) -> bool {
    label_of(cx, "recipe-rust-dev-place-9").is_some_and(|words| words.contains("Preparing…"))
}

/// Press Rebuild at place 7 and have the helm refuse it, checking the refusal's line shows.
fn refuse_rebuild_at_7(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    click(cx, "recipe-rebuild-rust-dev-7");
    let rebuild = one_rebuild(helm, "rust-dev", 7);
    helm.reply(rebuild.id, 409, Some(json!("the recipe is being deleted")));
    settle(cx);
    assert!(
        drawn(cx, "recipe-rust-dev-build-error"),
        "the premise: the refusal shows"
    );
}

/// Each place, and the snapshot, counts as a source of its own: the refusal is about a build that has been asked for
/// since once any source starts, even while another of the recipe's sources was already building (the old row's rule,
/// "until … a re-read shows the build running"). A memo keyed by recipe alone would keep it, stale, after the new build
/// ends. Specified: with place 9 building and a Rebuild at place 7 refused, a push showing the recipe's snapshot
/// building drops the refusal.
#[gpui::test]
fn a_snapshot_starting_while_a_place_builds_drops_the_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx) = show_recipes_with_places(
        cx,
        vec![entry("rust-dev", idle(), Value::Null)],
        vec![
            place("rust-dev", Some(7), json!({ "ready": true })),
            place("rust-dev", Some(9), json!({ "building": true })),
        ],
    );
    assert!(place_9_builds(cx), "the premise: place 9 builds");
    refuse_rebuild_at_7(&mut helm, cx);

    push_places(
        &mut helm,
        vec![
            account_place(&entry("rust-dev", building(), Value::Null)),
            place("rust-dev", Some(7), json!({ "ready": true })),
            place("rust-dev", Some(9), json!({ "building": true })),
        ],
    );
    settle(cx);
    assert!(
        !drawn(cx, "recipe-rust-dev-build-error"),
        "the snapshot starting drops it"
    );
}

/// A places read the helm could not make says nothing about which places build, so it must not count as every place
/// stopping; otherwise the push that makes the places readable again would count a place that kept building as
/// starting, and drop a refusal that landed while it built. Specified: with place 9 building and a Rebuild at place 7
/// refused, a push of the places unreadable and then one of them readable again, place 9 still building, keep the
/// refusal.
#[gpui::test]
fn places_read_again_after_a_failure_do_not_count_as_starting(cx: &mut TestAppContext) {
    let both = || {
        vec![
            place("rust-dev", Some(7), json!({ "ready": true })),
            place("rust-dev", Some(9), json!({ "building": true })),
        ]
    };
    let (mut helm, cx) =
        show_recipes_with_places(cx, vec![entry("rust-dev", idle(), Value::Null)], both());
    assert!(place_9_builds(cx), "the premise: place 9 builds");
    refuse_rebuild_at_7(&mut helm, cx);

    let (kept, _) = keyed_places(both());
    helm.push(CollectionChanges {
        collection: Collection::RecipePlaces,
        meta: CollectionMeta {
            availability: Availability::Unavailable {
                error: "could not read recipe places".into(),
            },
            ..kept
        },
        upsert: Vec::new(),
        remove: Vec::new(),
    });
    settle(cx);
    assert!(
        drawn(cx, "recipe-rust-dev-places-error"),
        "the premise: the places are unreadable"
    );
    push_places(&mut helm, both());
    settle(cx);
    assert!(place_9_builds(cx), "the premise: readable again");
    assert_eq!(
        label_of(cx, "recipe-rust-dev-build-error").as_deref(),
        Some("the recipe is being deleted"),
        "the refusal stays"
    );
}

/// The open Recipes section, through the handle the dialog's opening records for tests.
fn recipes_section(cx: &mut VisualTestContext) -> gpui::Entity<super::recipes::Recipes> {
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<super::SettingsDialog>(cx).expect("Settings is open");
        dialog.read(cx).recipes.clone().expect("Recipes was shown")
    })
}

/// Whether the open Recipes section holds the running pulse and the ticker's clock.
fn holds_time(cx: &mut VisualTestContext) -> (bool, bool) {
    let section = recipes_section(cx);
    cx.update(|_, cx| section.read(cx).holds_time())
}

/// The seconds since the epoch on the test's clock now.
fn epoch_now(cx: &mut VisualTestContext) -> u64 {
    cx.update(|_, cx| crate::ticker::wall_now(cx))
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_secs())
        .unwrap_or_default()
}

/// R-P2A7C: the prepared line shows "**Ready for new hosts and sessions** with age", and R-B47CD: "the displayed age
/// can advance without a new helm read", which takes the ticker's 30-second clock; the clock must not be held while the
/// section is not drawn (the ticker's rule). A ready snapshot runs no pulse, and the pushed catalog does not follow the
/// clock, so only the clock can move its age. Specified: with a ready prepared snapshot made now and Recipes shown, the
/// line says "prepared 0 s ago", the section holds the clock and no pulse; thirty seconds on it says "prepared 30 s
/// ago" with nothing sent; once Sessions shows, it holds neither.
#[gpui::test]
fn a_ready_snapshots_age_moves_on_the_clock_which_goes_when_hidden(cx: &mut TestAppContext) {
    let (mut helm, cx) = show_recipes_with_places(cx, Vec::new(), Vec::new());
    let made = epoch_now(cx);
    let mut recipe = entry("rust-dev", idle(), Value::Null);
    if let Some(recipe) = recipe.as_object_mut() {
        recipe.insert(
            "prepared".into(),
            json!({ "id": "prepared-1", "prepared_at": made, "farhelm_version": "0.38.0",
                    "source_snapshot": "snap-1", "stale_reason": null }),
        );
    }
    push(&mut helm, vec![recipe]);
    settle(cx);
    assert!(
        words(cx).contains("prepared 0 s ago for Farhelm 0.38.0"),
        "{}",
        words(cx)
    );
    assert_eq!(holds_time(cx), (false, true), "the clock, and no pulse");

    advance(cx, std::time::Duration::from_secs(30));
    assert!(
        words(cx).contains("prepared 30 s ago for Farhelm 0.38.0"),
        "{}",
        words(cx)
    );
    assert_eq!(sent(&mut helm), [], "the age moved with nothing sent");

    click(cx, section_button(Section::Sessions));
    assert_eq!(holds_time(cx), (false, false), "neither once hidden");
}

/// A running preparation pulses like a build (R-P2A7C: "a pulsing current phase and step count while preparing"), and
/// the pulse must go when the section is hidden, or the tick loop keeps waking for nothing. Specified: with one recipe
/// pushed preparing and Recipes shown, the line names its phase and step, the ticker ticks and the section holds the
/// pulse and the clock (the line shows the elapsed time); once Sessions shows, it holds neither and half a second
/// delivers no tick.
#[gpui::test]
fn a_running_preparation_pulses_until_the_section_is_hidden(cx: &mut TestAppContext) {
    let (mut helm, cx) = show_recipes_with_places(cx, Vec::new(), Vec::new());
    let started = epoch_now(cx);
    let mut recipe = entry("rust-dev", idle(), Value::Null);
    if let Some(recipe) = recipe.as_object_mut() {
        recipe.insert(
            "preparation".into(),
            json!({ "state": "preparing", "step": "installing", "started_at": started }),
        );
    }
    push(&mut helm, vec![recipe]);
    settle(cx);
    assert!(
        words(cx)
            .contains("Preparing for new hosts and sessions: installing Farhelm (step 3 of 5)"),
        "{}",
        words(cx)
    );
    assert_eq!(holds_time(cx), (true, true), "the pulse and the clock");
    let before = ticks(cx);
    advance(cx, std::time::Duration::from_millis(500));
    assert!(ticks(cx) > before, "the preparation's pulse ticks");

    click(cx, section_button(Section::Sessions));
    assert_eq!(holds_time(cx), (false, false), "neither once hidden");
    let hidden = ticks(cx);
    advance(cx, std::time::Duration::from_millis(500));
    assert_eq!(ticks(cx), hidden, "nothing ticks for a section nobody sees");
}

/// A place's words follow its host's Podman check, and the old section asked for a check of every container host when
/// Settings opened; a section that never asked would say "this host needs a Podman check" for good. The check's
/// outcome reaches the place through the helm's push of the places, which it re-reads when the check ends, so the
/// section must neither read the places nor ask again when a host's check moves. Specified: with `build-box` able to
/// hold containers and never checked, a container-image recipe shows the place and Recipes asks
/// `POST /api/hosts/7/podman-probe` once beside the account
/// read. Showing it again in the same opening reads and asks nothing. An unready place stays hidden on the other,
/// shared recipe. The provider-only recipe shows the failure when the helm pushes it. When a usable check reaches the
/// shared recipe through a later push, Rebuild becomes available there without another probe.
#[gpui::test]
fn container_hosts_are_checked_once_and_the_push_brings_the_checks_outcome(
    cx: &mut TestAppContext,
) {
    let with_check = |checked_at: Option<u64>, refreshing: bool, usable: bool| {
        let mut build_box = aliased(
            host(7, "ssh", connected()),
            "build-box",
            "dev@build-box.invalid",
        );
        build_box.container_check = Some(ContainerCheckView {
            checked_at,
            refreshing,
            usable,
            reason: checked_at
                .filter(|_| !usable)
                .map(|_| "Podman is not installed".to_owned()),
            lingering_command: None,
            check_id: Some(1),
            lingering_target: None,
            lingering_unverified: false,
            duplicate_identity: None,
        });
        hosts(&[build_box])
    };
    let needs_check = place(
        "rust-dev",
        Some(7),
        json!({ "unavailable_reason": "this host needs a Podman check" }),
    );
    let mut recipe = entry("rust-dev", idle(), Value::Null);
    recipe["base"] =
        json!({ "kind": "container_image", "reference": "ubuntu:24.04", "user": "dev" });
    let (mut helm, cx, _gear) = open_rail_with(
        cx,
        &Preferences::default(),
        vec![
            with_check(None, false, false),
            catalog(vec![recipe, entry("shared", idle(), Value::Null)]),
            places_state(vec![needs_check]),
        ],
    );
    open_settings(cx);
    click(cx, section_button(Section::Recipes));
    assert!(
        drawn(cx, "recipe-shared-snapshot"),
        "the shared recipe is visible"
    );
    assert!(!drawn(cx, "recipe-shared-place-7"));
    let (checks, reads): (Vec<FakeCommand>, Vec<FakeCommand>) = sent(&mut helm)
        .into_iter()
        .partition(|command| command.method == Method::Post);
    assert_eq!(
        checks
            .iter()
            .map(|check| check.path.as_str())
            .collect::<Vec<_>>(),
        ["/api/hosts/7/podman-probe"],
        "one check, of the one container host"
    );
    assert_eq!(
        reads
            .iter()
            .map(|read| read.path.as_str())
            .collect::<Vec<_>>(),
        ["/api/tensorlake"],
        "and only the account read"
    );
    for command in reads.into_iter().chain(checks) {
        let body = (command.method == Method::Get).then(|| account(true));
        helm.reply(command.id, if body.is_some() { 200 } else { 202 }, body);
    }
    settle(cx);

    click(cx, section_button(Section::Sessions));
    click(cx, section_button(Section::Recipes));
    assert_eq!(
        sent(&mut helm),
        [],
        "no second check, and no second account read"
    );

    let push_hosts = |helm: &mut FakeHelm, cx: &mut VisualTestContext, state: CollectionState| {
        helm.push(CollectionChanges {
            collection: state.collection,
            meta: state.meta,
            upsert: state.entries,
            remove: Vec::new(),
        });
        settle(cx);
    };
    // What the store holds as `build-box`'s check, to show each hosts push landed before nothing sent is believed.
    let stored_check = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            session::current_store(cx).and_then(|store| {
                store
                    .read(cx)
                    .collections()
                    .get::<HostView>(&HostView::key(7))
                    .and_then(|host| host.container_check.clone())
            })
        })
    };
    push_hosts(&mut helm, cx, with_check(None, true, false));
    assert!(
        stored_check(cx).is_some_and(|check| check.refreshing),
        "the premise: the push of the running check landed"
    );
    push_hosts(&mut helm, cx, with_check(Some(1_793_714_525), false, false));
    assert!(
        stored_check(cx).is_some_and(|check| check.checked_at.is_some() && !check.refreshing),
        "the premise: the push of the finished check landed"
    );
    assert_eq!(sent(&mut helm), [], "a check moving sends nothing");
    assert_eq!(
        label_of(cx, "recipe-rust-dev-place-7").as_deref(),
        Some("build-box · this host needs a Podman check"),
        "the premise: the place's words are the helm's until it pushes the place"
    );

    push_places(
        &mut helm,
        vec![place(
            "rust-dev",
            Some(7),
            json!({ "unavailable_reason": "Podman is not installed" }),
        )],
    );
    settle(cx);
    assert_eq!(
        label_of(cx, "recipe-rust-dev-place-7").as_deref(),
        Some("build-box · Podman is not installed")
    );
    assert!(!drawn(cx, "recipe-shared-place-7"));

    push_hosts(&mut helm, cx, with_check(Some(1_793_714_526), false, true));
    assert!(stored_check(cx).is_some_and(|check| check.usable));
    assert!(
        !drawn(cx, "recipe-shared-place-7"),
        "a host event alone sends no recipe status"
    );
    push_places(
        &mut helm,
        vec![
            place("rust-dev", Some(7), json!({})),
            place("shared", Some(7), json!({})),
        ],
    );
    settle(cx);
    assert_eq!(available(cx, "recipe-rebuild-shared-7"), Some(true));
    assert_eq!(sent(&mut helm), []);
}
