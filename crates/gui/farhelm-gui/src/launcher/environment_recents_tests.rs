//! Tests of recent setups that made a new environment, in the real launcher over the helm client's fake: read from the
//! helm's own history of them, offered beside a host's setups and while a recipe is chosen, naming their own recipe and
//! place, restoring that placement when taken, and refused in Replace with. Which setups rank, and the merge of the two
//! histories, are `recents_tests`'.
//!
//! Ported from the old `e2e/tests/podman-environments.spec.ts` at reference commit `24bc0580`: "environment recents
//! hold focused intent until deliberate promotion" (its search half; the rest, re-reading on every activity-feed notice
//! while a focused row keeps its setup, is superseded by reading on open and on a reset) and
//! "environment recents stay independent of a held ordinary folder default".

use std::cell::Cell;

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionState, KeyedEntry, Preferences,
};
use farhelm_proto::{LaunchHarness, LaunchTarget, Place, ProviderKind};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::draft::{LaunchDraft, RunsOn};
use super::entry::open_new;
use super::environment_launch_tests::{
    answer_reads, plain_preferences, window_with, window_with_more,
};
use super::environment_tests::recipe_json;
use super::folder_default_tests::edit_draft;
use super::recents_view_tests::{chosen, history, launched};
use super::search_view_tests::{assert_stale_choice, type_in};
use super::view_tests::{
    click_recent, draft, fixture_hosts, launcher_with_hosts, name_of, option_name, recent_name,
    recent_row, recent_selected, retarget_history_host, search_focused, search_option, search_text,
    selected_state,
};
use crate::session_list::tests::preferences_state;
use crate::test_support::{self, keys, meta, settle};

/// Replace with's refusal of any recent setup, a new environment's included: the setup sets the destination the mode
/// holds.
const HELD_DESTINATION: &str = "You can't change the destination during a replace.";

/// Tests that take an api setup need that recipe in the pushed catalog.
/// The shared fixture lists only web, which would exercise a deleted recipe.
fn with_api(
    cx: &mut TestAppContext,
    opened: LaunchDraft,
    hosts: CollectionState,
) -> (FakeHelm, &mut VisualTestContext) {
    let mut recipes = super::environment_launch_tests::catalog();
    recipes.meta = meta(&["web", "api"]);
    recipes.entries.push(KeyedEntry {
        key: "api".into(),
        value: recipe_json("api", json!({ "kind": "tensorlake_ubuntu" })),
    });
    window_with_more(cx, opened, hosts, plain_preferences(), vec![recipes])
}

/// A new container of `recipe` on host1.
fn container(recipe: &str) -> LaunchTarget {
    LaunchTarget::Environment {
        recipe: recipe.into(),
        place: Place::PodmanHost(1),
    }
}

/// One Codex launch into a new [`container`] of `recipe`, at `created_at`, into a managed checkout of `repo` if one is
/// named, as the helm's history of launches into new environments lists it.
pub(super) fn environment(recipe: &str, repo: Option<&str>, created_at: i64) -> Value {
    json!({
        "host": 7,
        "target": serde_json::to_value(container(recipe)).unwrap(),
        "github_repo": repo.map(|name| json!({ "owner": "acme", "name": name })),
        "canonical_cwd": null,
        "cwd": "~",
        "selection": { "harness": "codex" },
        "created_at": created_at,
        "creation_seq": created_at,
    })
}

/// Answer every command the window sent ([`answer_reads`]), the environments' history with `entries`; the creates are
/// kept, unanswered, and returned.
fn answer(helm: &mut FakeHelm, cx: &mut VisualTestContext, entries: &[Value]) -> Vec<FakeCommand> {
    let history = Value::from(entries.to_vec());
    answer_reads(helm, cx, None, Some(&history), |command| {
        command.body.is_some() && command.path.ends_with("sessions")
    })
}

/// The accessible value of the element drawn under `id`, as a select reports the option it shows.
fn value_of(cx: &mut VisualTestContext, id: &str) -> Option<String> {
    test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .and_then(|node| node.value.map(|value| value.to_string()))
}

/// The position of the strip row whose name holds `words`.
fn row_naming(cx: &mut VisualTestContext, words: &str) -> Option<usize> {
    (0..super::recents::STRIP_ROWS)
        .find(|&index| recent_name(cx, index).is_some_and(|name| name.contains(words)))
}

/// Change just the shared preferences. A container check can complete without
/// changing the last-used place or anything else the launcher observes.
fn preferences_change(preferences: Preferences) -> CollectionChanges {
    let state = preferences_state(preferences);
    CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    }
}

/// Wait for the launcher to draw with the new preferences.
fn push_preferences(helm: &mut FakeHelm, cx: &mut VisualTestContext, preferences: Preferences) {
    helm.push(preferences_change(preferences));
    settle(cx);
}

/// A reset reaches the store before the next draw clears the cached history.
/// A click on the row still on screen must refuse the setup in that interval.
#[gpui::test]
fn a_click_after_a_history_reset_refuses_the_setup_before_redraw(cx: &mut TestAppContext) {
    use farhelm_helm_client::collections::decode_changes;
    use farhelm_proto::ui_channel::PREFERENCES_KEY;

    let opened = LaunchDraft::new(Some(1), "/tmp".into(), None);
    let (mut helm, cx) = window_with(cx, opened, fixture_hosts(&[0]), plain_preferences());
    assert!(answer(&mut helm, cx, &[environment("web", None, 1)]).is_empty());
    assert_eq!(row_naming(cx, "web container"), Some(0));
    let before = draft(cx);
    let row = recent_row(cx, 0);
    let at = test_support::center(cx, row);
    cx.update(|window, cx| {
        let store = crate::session::current_store(cx).unwrap();
        let mut prefs = plain_preferences();
        prefs.environment_history_reset = Some(1);
        let changes = decode_changes(preferences_change(prefs.clone())).unwrap();
        store.update(cx, |store, cx| store.apply(&changes, cx));
        assert_eq!(
            store
                .read(cx)
                .collections()
                .get::<Preferences>(PREFERENCES_KEY),
            Some(&prefs)
        );
        test_support::click_before_redraw(at, window, cx);
    });
    settle(cx);
    assert_stale_choice(cx, "");
    assert_eq!(draft(cx), before);
    assert!(answer(&mut helm, cx, &[]).is_empty(), "no create");
}

/// A setup highlighted before the background check finished must not let
/// Enter launch on the replacement machine. A setup already taken into the
/// draft keeps its placement, just like one the user filled in by hand.
#[gpui::test]
fn forgetting_a_container_setup_withdraws_the_choice_but_keeps_a_filled_draft(
    cx: &mut TestAppContext,
) {
    for filled in [false, true] {
        let opened = LaunchDraft::new(Some(1), "/tmp".into(), None);
        let (mut helm, cx) = window_with(cx, opened, fixture_hosts(&[0]), plain_preferences());
        assert!(answer(&mut helm, cx, &[environment("web", None, 1)]).is_empty());
        assert_eq!(row_naming(cx, "web container"), Some(0));
        if filled {
            click_recent(cx, 0);
            assert_eq!(draft(cx).target, Some(container("web")));
        } else {
            assert!(search_focused(cx));
            keys(cx, "down");
            assert_eq!(recent_selected(cx, 0), Some(true));
        }
        let before = draft(cx);
        let mut prefs = plain_preferences();
        prefs.environment_history_reset = Some(1);
        push_preferences(&mut helm, cx, prefs);
        assert_eq!(
            row_naming(cx, "web container"),
            None,
            "withdrawn before the fresh read answers"
        );
        if !filled {
            assert!(search_focused(cx));
            keys(cx, "enter");
            assert_stale_choice(cx, "");
        }
        assert!(answer(&mut helm, cx, &[]).is_empty(), "no create");
        assert_eq!(draft(cx), before);
    }
}

/// A second reset can arrive before the first read answers. The old answer
/// must never put the withdrawn setup back, even for a frame. An unrelated
/// preference change must not start a third read. If the preferences read
/// fails, the last value retained by the channel cannot vouch for a setup.
#[gpui::test]
fn a_late_environment_history_reply_cannot_restore_a_forgotten_setup(cx: &mut TestAppContext) {
    let opened = LaunchDraft::new(Some(1), "/tmp".into(), None);
    let (mut helm, cx) = window_with(cx, opened, fixture_hosts(&[0]), plain_preferences());
    assert!(answer(&mut helm, cx, &[]).is_empty());
    let mut prefs = plain_preferences();
    let mut refresh = |reset| {
        prefs.environment_history_reset = Some(reset);
        push_preferences(&mut helm, cx, prefs.clone());
        let commands = helm.commands();
        let [read] = commands.as_slice() else {
            panic!("expected one refresh after reset {reset}, got {commands:?}");
        };
        assert_eq!(read.path, "/api/environment-launch-history");
        read.id
    };
    let earlier = refresh(1);
    let latest = refresh(2);
    prefs.compact = Some(true);
    push_preferences(&mut helm, cx, prefs);
    assert!(
        helm.commands()
            .iter()
            .all(|command| command.path != "/api/environment-launch-history")
    );
    helm.reply(earlier, 200, Some(json!([environment("api", None, 1)])));
    settle(cx);
    assert_eq!(row_naming(cx, "api container"), None);
    helm.reply(latest, 200, Some(json!([environment("web", None, 2)])));
    settle(cx);
    assert_eq!(row_naming(cx, "web container"), Some(0));
    assert_eq!(row_naming(cx, "api container"), None);

    let mut meta = preferences_state(plain_preferences()).meta;
    meta.availability = Availability::Unavailable {
        error: "read failed".into(),
    };
    helm.push(CollectionChanges {
        collection: Collection::Preferences,
        meta,
        upsert: Vec::new(),
        remove: Vec::new(),
    });
    settle(cx);
    assert_eq!(row_naming(cx, "web container"), None);
}

/// R-RHA5A: recent setups carry "the recipe and place together", and the environments' history is the helm's
/// own, kept after the disposable host is gone; the old strip stayed up with a recipe chosen and needed no host
/// connected. Specified: a draft in a container of `web`, with host2 (connecting, so no host's history is read) behind
/// it, shows the setup that made an `api` container as "~ · api container on host1 · Codex"; `recent:` in search offers
/// it under those words too, and Enter there makes `api` on host1 the placement, the folder staying `~`.
#[gpui::test]
fn an_environment_setup_shows_by_a_chosen_recipe_with_no_host_connected(cx: &mut TestAppContext) {
    let mut opened = LaunchDraft::new(Some(2), "~".into(), None);
    opened.choose_runs_on(RunsOn::New(ProviderKind::Podman), Some(container("web")));
    let hosts = fixture_hosts(&[0, 1, 2]);
    let (mut helm, cx) = with_api(cx, opened, hosts);
    let host_reads = Cell::new(0);
    let history = json!([environment("api", None, 2)]);
    answer_reads(&mut helm, cx, None, Some(&history), |command| {
        if command.path.starts_with("/api/launch-history") {
            host_reads.set(host_reads.get() + 1);
        }
        false
    });
    assert_eq!(
        host_reads.get(),
        0,
        "the premise: no host's history was read"
    );
    let name = recent_name(cx, 0).unwrap_or_default();
    assert!(
        name.starts_with("~ · api container on host1 · Codex"),
        "{name}"
    );
    test_support::click(cx, "launcher-search-row");
    cx.simulate_input("recent:");
    settle(cx);
    let option = option_name(cx, 0).unwrap_or_default();
    assert!(
        option.starts_with("Recent setup: ~ · api container on host1"),
        "{option}"
    );
    keys(cx, "enter");
    let taken = draft(cx);
    assert_eq!(
        (taken.target, taken.folder.value().as_str()),
        (Some(container("api")), "~")
    );
}

/// A press on a recent setup whose row is replaced and redrawn before the release does nothing. Why this matters: rows
/// were named by their position, so the release landed on whatever setup had slid into the slot and filled the form
/// from one the user never pressed (R-WHFSN, R-SAMRN).
///
/// Specified, with the `api` container setup first in the list and the button down on it: when another setup arrives
/// above it (the host's own history was still out), and when it leaves the list so that the next setup moves up (the
/// draft's agent changed under it), a release at the same point leaves the draft as it was, shows no refusal and sends
/// no create.
#[gpui::test]
fn a_press_whose_recent_setup_is_replaced_before_release_applies_nothing(cx: &mut TestAppContext) {
    for removed in [false, true] {
        let case = if removed { "removed" } else { "pushed down" };
        let opened = LaunchDraft::new(Some(1), "/tmp".into(), None);
        let (mut helm, cx) = with_api(cx, opened, fixture_hosts(&[0]));
        let mut next = environment("web", None, 1);
        next["selection"]["harness"] = json!("claude");
        let entries = if removed {
            json!([environment("api", None, 2), next])
        } else {
            json!([environment("api", None, 0)])
        };
        let mut held = answer_reads(&mut helm, cx, None, Some(&entries), |command| {
            !removed && command.path.starts_with("/api/launch-history")
        });
        assert!(
            recent_name(cx, 0).is_some_and(|name| name.contains("api container")),
            "{case}: the premise: the setup to press is first"
        );
        let pressed = recent_row(cx, 0);
        let at = test_support::center(cx, pressed);
        let [down, up] = test_support::click_at(at);
        cx.update(|window, cx| {
            window.dispatch_event(down, cx);
        });

        if removed {
            edit_draft(cx, |draft| {
                draft.agent.harness = Some(LaunchHarness::Claude);
            });
        } else {
            let read = held.pop().expect("the premise: the host's history was out");
            let claude = chosen(LaunchHarness::Claude, None, None, None);
            helm.reply(read.id, 200, Some(history(vec![launched("/tmp", &claude)])));
            settle(cx);
        }
        test_support::show_next_frame(cx);
        let replacement = recent_row(cx, 0);
        assert!(
            recent_name(cx, 0).is_some_and(|name| name.contains("Claude")),
            "{case}: the premise: the other setup is first now"
        );
        assert!(
            test_support::bounds(cx, replacement).contains(&at),
            "{case}: the premise: the pointer rests on the replacement"
        );
        let before = draft(cx);

        cx.update(|window, cx| {
            window.dispatch_event(up, cx);
        });
        settle(cx);
        assert_eq!(draft(cx), before, "{case}: neither setup was applied");
        assert_eq!(
            name_of(cx, "launcher-search-refusal"),
            None,
            "{case}: a press across a redraw is dropped silently"
        );
        assert!(answer(&mut helm, cx, &[]).is_empty(), "{case}: no create");
    }
}

/// The other side of the test above: a redraw alone does not lose a press on a recent setup, so what ends the press
/// there is the row's replacement. Specified: with the button down on the `api` container setup, a redraw that keeps
/// the row, then a release at the same point, fills the form from that setup.
#[gpui::test]
fn a_press_on_a_recent_setup_survives_a_redraw(cx: &mut TestAppContext) {
    let opened = LaunchDraft::new(Some(1), "/tmp".into(), None);
    let (mut helm, cx) = with_api(cx, opened, fixture_hosts(&[0]));
    assert!(answer(&mut helm, cx, &[environment("api", None, 0)]).is_empty());
    let pressed = recent_row(cx, 0);
    let [down, up] = test_support::click_at(test_support::center(cx, pressed));
    cx.update(|window, cx| {
        window.dispatch_event(down, cx);
    });
    test_support::show_next_frame(cx);
    cx.update(|window, cx| {
        window.dispatch_event(up, cx);
    });
    settle(cx);
    assert_eq!(draft(cx).target, Some(container("api")));
}

/// A past model from helm-wide history remains an explicit choice while the selected host's history is re-read.
#[gpui::test]
fn a_past_model_from_environment_history_survives_host_retargeting(cx: &mut TestAppContext) {
    let opened = LaunchDraft::new(Some(1), "/tmp".into(), None);
    let hosts = fixture_hosts(&[0]);
    let (mut helm, cx) = launcher_with_hosts(cx, opened, hosts);
    let mut recent = environment("api", None, 2);
    recent["selection"]["model"] = json!("env-model-newer");
    let mut earlier = environment("api", None, 1);
    earlier["selection"]["model"] = json!("env-model-earlier");
    assert!(answer(&mut helm, cx, &[recent, earlier]).is_empty());
    assert!(search_focused(cx));
    type_in(cx, "model:env-model");
    let default = search_option(cx, 0);
    let row = search_option(cx, 1);
    let text = Some("Model: env-model-earlier · Codex · past launch");
    // The nondefault row distinguishes retaining the explicit choice from silently restoring the default.
    assert_eq!(
        name_of(cx, default).as_deref(),
        Some("Model: env-model-newer · Codex · past launch")
    );
    assert_eq!(selected_state(cx, default), Some(true));
    assert_eq!(name_of(cx, row).as_deref(), text);
    keys(cx, "down");
    assert_eq!(selected_state(cx, row), Some(true));

    retarget_history_host(&mut helm, cx);
    assert_eq!(name_of(cx, row).as_deref(), text);
    assert_eq!(selected_state(cx, row), Some(true));
    assert!(search_focused(cx));
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("env-model-earlier"));
    assert_eq!(search_text(cx), "");
    assert_eq!(name_of(cx, "launcher-search-refusal"), None);
}

/// What the launcher shows after a recent setup restores its placement must be what Launch sends, and never an ordinary
/// create on the host behind it. Specified: on New on host1 in `/tmp`, with `alpha` listed before `web`, a click on the
/// `web` container setup chooses it, the Recipe select shows `web`, the footer names "new web container on host1" and
/// the Host row goes; Launch then sends one environment create of `web` at host1's place in `~` with the setup's Codex,
/// and no ordinary create. The container host is checked through the footer and the body alone: the fixture offers one
/// usable container host, so its select could not tell a restored host from the default.
#[gpui::test]
fn a_taken_environment_setup_shows_and_sends_its_placement(cx: &mut TestAppContext) {
    let recipes = CollectionState {
        collection: Collection::Recipes,
        meta: meta(&["alpha", "web"]),
        entries: ["alpha", "web"]
            .map(|name| KeyedEntry {
                key: name.into(),
                value: recipe_json(name, json!({ "kind": "tensorlake_ubuntu" })),
            })
            .into(),
    };
    let opened = LaunchDraft::new(Some(1), "/tmp".into(), None);
    let hosts = fixture_hosts(&[0, 1, 2]);
    let (mut helm, cx) = window_with_more(cx, opened, hosts, plain_preferences(), vec![recipes]);
    answer(&mut helm, cx, &[environment("web", None, 2)]);
    click_recent(cx, 0);
    assert_eq!(draft(cx).target, Some(container("web")));
    assert!(value_of(cx, "launcher-recipe").is_some_and(|shown| shown.starts_with("web")));
    let action = name_of(cx, "launcher-launch").unwrap_or_default();
    assert!(action.contains("new web container on host1"), "{action}");
    assert!(super::view_tests::search_focused(cx));
    assert_eq!(
        name_of(cx, "launcher-host").as_deref(),
        Some("Host: New container")
    );
    test_support::click(cx, "launcher-launch");
    let sent = answer(&mut helm, cx, &[environment("web", None, 2)]);
    let [create] = &sent[..] else {
        panic!("one create, not {sent:?}");
    };
    assert_eq!(create.path, "/api/environment-sessions");
    let body = create.body.as_ref().expect("a create carries a body");
    assert_eq!(body["recipe"], json!("web"));
    assert_eq!(body["place"], json!({ "kind": "podman_host", "host": 1 }));
    assert_eq!(body["request"]["cwd"], json!("~"));
    assert_eq!(body["request"]["launch"]["harness"], json!("codex"));
}

/// A template mounts both placement selects on an ordinary launch. Put its recipe and host after the defaults
/// so the selects and the create can distinguish the saved placement from both first options.
#[gpui::test]
fn a_container_template_shows_the_recipe_and_host_it_sends(cx: &mut TestAppContext) {
    use farhelm_proto::launcher::{LaunchTemplate, TemplateFields};

    let mut hosts = fixture_hosts(&[0, 8]);
    hosts.entries[1].value["container_check"] = hosts.entries[0].value["container_check"].clone();
    let recipes = CollectionState {
        collection: Collection::Recipes,
        meta: meta(&["web", "restored"]),
        entries: ["web", "restored"]
            .map(|name| KeyedEntry {
                key: name.into(),
                value: recipe_json(name, json!({ "kind": "tensorlake_ubuntu" })),
            })
            .into(),
    };
    let target = LaunchTarget::Environment {
        recipe: "restored".into(),
        place: Place::PodmanHost(9),
    };
    let template = LaunchTemplate {
        name: "saved-box".into(),
        fields: TemplateFields {
            target: Some(target.clone()),
            ..TemplateFields::default()
        },
    };
    let templates = CollectionState {
        collection: Collection::Templates,
        meta: meta(&["saved-box"]),
        entries: vec![KeyedEntry {
            key: "saved-box".into(),
            value: serde_json::to_value(template).unwrap(),
        }],
    };
    let (mut helm, cx) = window_with_more(
        cx,
        super::launch_tests::command_draft(),
        hosts,
        plain_preferences(),
        vec![recipes, templates],
    );
    // Taking a template waits for the launch catalog, even when the template changes only placement.
    assert!(answer(&mut helm, cx, &[]).is_empty());
    assert!(draft(cx).target.is_none());
    assert!(!super::view_tests::has_node(cx, "launcher-recipe"));
    assert!(!super::view_tests::has_node(cx, "launcher-container-host"));
    assert!(super::view_tests::search_focused(cx));
    super::search_view_tests::type_in(cx, "tl:saved-box");
    assert_eq!(option_name(cx, 0).as_deref(), Some("Template: saved-box"));
    keys(cx, "enter");
    assert_eq!(
        draft(cx).target,
        Some(target),
        "template application said {:?}",
        name_of(cx, "launcher-search-refusal")
    );
    assert!(value_of(cx, "launcher-recipe").is_some_and(|value| value.starts_with("restored")));
    assert_eq!(
        value_of(cx, "launcher-container-host").as_deref(),
        Some("host9")
    );
    assert!(
        answer(&mut helm, cx, &[]).is_empty(),
        "a template fills without launching"
    );

    test_support::click(cx, "launcher-launch");
    let sent = answer(&mut helm, cx, &[]);
    let [create] = sent.as_slice() else {
        panic!("expected one environment create: {sent:?}");
    };
    assert_eq!(create.path, "/api/environment-sessions");
    let body = create.body.as_ref().expect("the create carries its draft");
    assert_eq!(body["recipe"], json!("restored"));
    assert_eq!(body["place"], json!({ "kind": "podman_host", "host": 9 }));
    assert_eq!(body["request"]["cwd"], json!("~"));
}

/// The old "environment recents stay independent of a held ordinary folder default": a host's history still out must
/// not take the environments' setups away, and an environment's `~` must never become that host's remembered folder.
/// Specified: New on host1, then host9 chosen, its history held: the `web` container setup still shows while the folder
/// waits; host9's history then settles the folder on its own `/ordinary-remembered`, the setup still shows, and a click
/// on it chooses `web` on host1.
#[gpui::test]
fn environment_setups_stay_apart_from_a_hosts_held_folder_default(cx: &mut TestAppContext) {
    let (mut helm, cx) = super::entry_tests::window_with(cx, None);
    assert!(cx.update(open_new), "the premise: New opened");
    settle(cx);
    answer(&mut helm, cx, &[environment("web", None, 2)]);
    edit_draft(cx, |draft| draft.choose_host(9, "~".into()));
    cx.run_until_parked();
    let held = helm.commands();
    assert!(
        held.iter()
            .any(|command| command.path.starts_with("/api/launch-history")),
        "the premise: host9's history was asked for"
    );
    assert!(
        row_naming(cx, "web container on host1").is_some(),
        "shown while host9's read is out"
    );
    assert!(
        draft(cx).folder_default_waiting(),
        "and the folder still waits for host9's"
    );
    for command in held {
        let body = command.path.starts_with("/api/launch-history").then(|| {
            json!({
                "launches": [{
                    "host": 9, "github_repo": null, "canonical_cwd": "/ordinary-remembered",
                    "cwd": "/ordinary-remembered", "selection": { "harness": "codex" },
                    "created_at": 1, "creation_seq": null,
                }],
                "folders": [],
                "checkout_config_revision": 1,
            })
        });
        helm.reply(command.id, 200, body);
    }
    settle(cx);
    assert_eq!(draft(cx).folder.value(), "/ordinary-remembered");
    let row = row_naming(cx, "web container on host1").expect("still shown");
    click_recent(cx, row);
    assert_eq!(draft(cx).target, Some(container("web")));
}

/// Selecting a different recipe resumes live matching. The Claude setup
/// visible before the click must now give way to the filled Codex choices.
#[gpui::test]
fn changing_recipe_ends_a_recent_comparison(cx: &mut TestAppContext) {
    let opened = LaunchDraft::new(Some(1), "/tmp".into(), None);
    let (mut helm, cx) = with_api(cx, opened, fixture_hosts(&[0]));
    let mut other = environment("api", None, 1);
    other["selection"]["harness"] = json!("claude");
    answer(&mut helm, cx, &[environment("web", None, 2), other]);
    click_recent(cx, 0);
    assert!(recent_name(cx, 1).is_some());
    edit_draft(cx, |draft| draft.choose_placement(Some(container("api"))));
    assert!(recent_name(cx, 1).is_none());
}

/// A history entry can outlive either part of its placement. Both surfaces
/// must explain the missing choice before a pick can replace the user's draft.
#[gpui::test]
fn missing_placement_keeps_the_draft_intact(cx: &mut TestAppContext) {
    for (missing_recipe, reason) in [
        (true, "Recipe \"web\" is unavailable"),
        (false, "The container host is unavailable"),
    ] {
        let recipes = CollectionState {
            collection: Collection::Recipes,
            meta: meta(&[]),
            entries: Vec::new(),
        };
        let opened = LaunchDraft::new(Some(1), "/tmp".into(), None);
        let mut setup = environment("web", None, 2);
        if !missing_recipe {
            setup["target"] = serde_json::to_value(LaunchTarget::Environment {
                recipe: "web".into(),
                place: Place::PodmanHost(999),
            })
            .unwrap();
        }
        // The second case has no catalog yet. The host list independently
        // settles whether the saved host is still available.
        let (mut helm, cx) = super::environment_launch_tests::window_with_only(
            cx,
            opened,
            fixture_hosts(&[0]),
            plain_preferences(),
            if missing_recipe {
                vec![recipes]
            } else {
                vec![]
            },
        );
        answer(&mut helm, cx, &[setup]);
        let before = draft(cx);
        let row = recent_row(cx, 0);
        let help =
            super::recents_view_tests::recent_help(cx, row).expect("disabled row explains why");
        assert!(help.starts_with(reason), "{help}");
        click_recent(cx, 0);
        assert_eq!(draft(cx), before);
        test_support::click(cx, "launcher-search-row");
        cx.simulate_input("recent:");
        settle(cx);
        keys(cx, "enter");
        assert_eq!(
            name_of(cx, "launcher-search-refusal").as_deref(),
            Some(reason)
        );
        assert_eq!(draft(cx), before);
    }
}

/// R-NNPK9: "Restart, Restart with, Replace and Replace with stay in the existing sandbox"; the
/// launcher area decided on 2026-11-16 that Replace with shows a new environment's setup and refuses it rather than
/// leaving it out. Replace with now holds the destination every setup sets, so the refusal gives that reason. In
/// Replace with on host1, the `web` container setup has a descriptive name and explanatory help. The disabled row
/// offers no Fill or Replace action, and Enter on the query result stays refused with the same reason, so changing
/// presentation cannot change the target.
#[gpui::test]
fn replace_with_refuses_an_environment_setup(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(super::view_tests::codex(None, None, None));
    let opened = LaunchDraft::replace_with("a", &source, Some(1));
    let (mut helm, cx) = launcher_with_hosts(cx, opened, fixture_hosts(&[0]));
    answer(&mut helm, cx, &[environment("web", None, 2)]);
    assert_eq!(
        name_of(cx, "launcher-empty-launch-hint").as_deref(),
        Some("Enter on an empty field replaces")
    );
    let name = recent_name(cx, 0).unwrap_or_default();
    assert!(name.starts_with("~ · web container on host1"), "{name}");
    let before = draft(cx);
    let row = recent_row(cx, 0);
    assert!(
        test_support::frame(cx)
            .iter()
            .any(|node| node.element_id.as_deref() == Some(row) && !node.flags.click),
        "the held setup remains listed and cannot be clicked"
    );
    let help = super::recents_view_tests::recent_help(cx, row)
        .expect("a disabled row still explains itself on hover");
    assert!(help.starts_with(HELD_DESTINATION), "{help}");
    assert!(help.contains("~ · web container on host1"), "{help}");
    click_recent(cx, 0);
    assert_eq!(draft(cx), before, "nothing changed");
    test_support::click(cx, "launcher-search-row");
    keys(cx, "down");
    assert!(super::view_tests::search_focused(cx));
    assert_eq!(recent_selected(cx, 0), Some(true));
    keys(cx, "enter enter");
    assert_eq!(
        draft(cx),
        before,
        "repeated Enter did not replace the source"
    );
    assert!(
        helm.commands()
            .iter()
            .all(|command| !command.path.ends_with("/replace"))
    );
    cx.simulate_input("recent:");
    settle(cx);
    assert_eq!(name_of(cx, "launcher-recent-enter"), None);
    keys(cx, "enter");
    assert_eq!(
        name_of(cx, "launcher-search-refusal").as_deref(),
        Some(HELD_DESTINATION)
    );
    assert_eq!(draft(cx), before, "nothing changed");
    test_support::click(cx, "launcher-launch");
    assert!(
        helm.commands()
            .iter()
            .any(|command| command.path.ends_with("/replace")),
        "the underlying form can replace when its own action is chosen"
    );
}

/// A recent setup's destination comes with it: one that made a new environment in a managed checkout chooses that
/// repository there, and one in the environment's home leaves a managed checkout chosen before for Folder, at the home
/// the placement set. Why: otherwise the new container would get a checkout of a repository its setup never named, and
/// the fixed home must not be edited as if it were a host's folder (the old `accept_recent` took the entry's
/// destination whole). Specified: on New on host1 in `/tmp`, taking from `recent:` the `api` container setup in
/// `acme/baz` chooses `api` with a checkout of `acme/baz`; taking the `web` container setup then chooses `web`, no
/// checkout, and the untouched folder `~`.
#[gpui::test]
fn an_environment_setup_brings_its_own_destination(cx: &mut TestAppContext) {
    let opened = LaunchDraft::new(Some(1), "/tmp".into(), None);
    let (mut helm, cx) = with_api(cx, opened, fixture_hosts(&[0]));
    let history = [
        environment("api", Some("baz"), 3),
        environment("web", None, 2),
    ];
    answer(&mut helm, cx, &history);
    test_support::click(cx, "launcher-search-row");
    let take = |cx: &mut VisualTestContext, keys_to_row: &str, recipe: &str| {
        cx.simulate_input("recent:");
        settle(cx);
        keys(cx, keys_to_row);
        assert_eq!(draft(cx).target, Some(container(recipe)));
    };
    take(cx, "enter", "api");
    let repo = draft(cx).checkout.and_then(|checkout| checkout.repo);
    assert_eq!(repo.map(|repo| repo.name), Some("baz".to_owned()));
    take(cx, "down enter", "web");
    let taken = draft(cx);
    assert!(taken.checkout.is_none(), "Folder again");
    assert_eq!(taken.folder.value(), "~");
    assert!(!taken.folder.is_touched());
}
