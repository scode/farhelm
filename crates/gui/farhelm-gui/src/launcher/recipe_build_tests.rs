//! Tests of the snapshot builds New sandbox offers, in the real main view over the helm client's fake: Build snapshot and
//! Retry beside a recipe with no snapshot, what blocks them, what they never do to the draft, and how they share one
//! operation with Settings → Recipes. R-X40DV, R-B0KFE and R-BVTTT.
//!
//! The window is the launch tests' with `sandbox_view_tests`' catalog: `plain`, with no snapshot, then `ready`, with
//! one. The recipe places are pushed separately, as the helm pushes them, so each test states what the account holds.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::recipes::{BuildStep, BuildView};
use farhelm_proto::tensorlake::{Settings, SshKeyStatus};
use farhelm_proto::ui_channel::{Collection, CollectionChanges, CollectionState, KeyedEntry};
use farhelm_proto::{RecipePlaceDetails, RecipePlaceView};
use gpui::{Modifiers, TestAppContext, VisualTestContext};
use serde_json::json;

use super::environment_launch_tests::{answer_with, plain_preferences, window_with_more};
use super::environment_tests::{account, built_json, recipe_json, sandbox, sandbox_place};
use super::launch_tests::command_draft;
use super::sandbox_view_tests::{catalog, usable};
use super::view_tests::{
    click_in_body, command_focused, draft, fixture_hosts, name_of, pick_host_menu_row,
};
use crate::operations::OpKey;
use crate::session;
use crate::test_support::{self, any_open, focus_in, focused_id, meta, settle};

/// `plain`'s button in the launcher.
const BUILD: &str = "launcher-recipe-build-plain";

/// The row of the recipe `name` at the account, with no snapshot and `build` as its build's state. The New sandbox
/// screenshot uses it too.
pub(crate) fn unbuilt_place(name: &str, build: BuildView) -> KeyedEntry {
    let mut entry = sandbox_place(name, 2, false).entries.remove(0);
    let mut place: RecipePlaceView = serde_json::from_value(entry.value).unwrap();
    place.building = matches!(build, BuildView::Building { .. });
    place.built_at = None;
    match &mut place.details {
        RecipePlaceDetails::Tensorlake(details) => {
            details.snapshot = None;
            details.build = build;
        }
        RecipePlaceDetails::Podman { .. } => panic!("the fixture is the account's row"),
    }
    entry.value = serde_json::to_value(place).unwrap();
    entry
}

/// Both recipes' rows at the account, with `plain` as given. `ready`'s proposal allows a create without the question,
/// so whether the question is asked depends on the account read alone.
fn places(plain: KeyedEntry) -> CollectionState {
    let ready = sandbox_place("ready", 2, true).entries.remove(0);
    CollectionState {
        collection: Collection::RecipePlaces,
        meta: meta(&[plain.key.as_str(), ready.key.as_str()]),
        entries: vec![plain, ready],
    }
}

/// Push `plain`'s build state, as the helm does on every step.
fn push_build(helm: &mut FakeHelm, cx: &mut VisualTestContext, build: BuildView) {
    let state = places(unbuilt_place("plain", build));
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    settle(cx);
}

/// Push `plain`'s place as built, leaving the catalog as it was.
fn push_built_place(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let state = places(sandbox_place("plain", 2, false).entries.remove(0));
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    settle(cx);
}

/// Push `plain` as built in the catalog, leaving its place as it was.
fn push_built_recipe(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    helm.push(CollectionChanges {
        collection: Collection::Recipes,
        meta: meta(&["plain", "ready"]),
        upsert: vec![KeyedEntry {
            key: "plain".into(),
            value: built_json("plain"),
        }],
        remove: Vec::new(),
    });
    settle(cx);
}

/// Push `plain` as built, in the places and then the catalog.
fn push_built(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    push_built_place(helm, cx);
    push_built_recipe(helm, cx);
}

/// A build at its fifth step.
fn building() -> BuildView {
    BuildView::Building {
        step: BuildStep::Packages,
        started_at: 1,
    }
}

/// The launcher in New sandbox on `ready`, with `plain` at `build` and every read answered with `account`.
fn in_new_sandbox<'a>(
    cx: &'a mut TestAppContext,
    account: &Settings,
    build: BuildView,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let (mut helm, cx) = window_with_more(
        cx,
        command_draft(),
        fixture_hosts(&[0, 1, 2]),
        plain_preferences(),
        vec![catalog(), places(unbuilt_place("plain", build))],
    );
    answer_with(&mut helm, cx, Some(account), |_| false);
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    assert_eq!(
        draft(cx).target,
        Some(sandbox("ready")),
        "the premise: New sandbox on `ready`"
    );
    (helm, cx)
}

/// Every command that could bill, sent since the last call: snapshot builds and launches. Reads are answered.
fn billed(helm: &mut FakeHelm, cx: &mut VisualTestContext, account: &Settings) -> Vec<FakeCommand> {
    answer_with(helm, cx, Some(account), |command| {
        command.method != Method::Get && !command.path.ends_with("/podman-probe")
    })
}

/// The one build in `sent`, checked to be `plain`'s and to forbid replacing a snapshot.
fn the_build(sent: Vec<FakeCommand>) -> FakeCommand {
    let [build] = <[FakeCommand; 1]>::try_from(sent).expect("one command");
    assert_eq!(
        (build.method, build.path.as_str(), &build.body),
        (
            Method::Post,
            "/api/tensorlake/recipes/plain/build",
            &Some(json!({ "only_missing": true }))
        )
    );
    build
}

/// Whether an element with `id` is drawn, controls and plain lines alike. `test_support::drawn` sees only elements with
/// a debug selector, which the lines here do not have, so an absence it reported would prove nothing.
fn drawn(cx: &mut VisualTestContext, id: &str) -> bool {
    test_support::frame(cx)
        .iter()
        .any(|node| node.element_id.as_deref() == Some(id))
}

/// Whether the control under `id` takes a press; `None` when it is not drawn. A busy button stays focusable and takes
/// none.
fn pressable(cx: &mut VisualTestContext, id: &str) -> Option<bool> {
    test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .map(|node| node.flags.click)
}

/// Whether the recipe `plain` has work out.
fn working(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| {
        session::current_operations(cx).is_some_and(|operations| {
            operations
                .read(cx)
                .in_flight(&OpKey::recipe("plain"))
                .is_some()
        })
    })
}

/// Whether the recipe `plain` has a refusal on its key.
fn refused(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| crate::settings::recipe_work("plain", cx).1.is_some())
}

/// Why this matters: a recipe with no snapshot is disabled in Recipe, and the user used to have to find Settings to do
/// anything about it. The build bills, so it must be the user's own press, and it must not touch the launch they are
/// writing. Specified: New sandbox offers Build snapshot for `plain` only, with the billing notice. A press sends one
/// build that cannot replace a snapshot. While it runs the button stays focused and busy and the row shows the step.
/// Once built, the row goes, a line says to choose the recipe, the draft is still on `ready`, and nothing launched.
#[gpui::test]
fn a_missing_snapshot_is_built_beside_its_recipe_without_touching_the_draft(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = in_new_sandbox(cx, &usable(), BuildView::Idle);
    let before = draft(cx);
    assert_eq!(
        name_of(cx, BUILD).as_deref(),
        Some("Build snapshot for plain")
    );
    assert!(!drawn(cx, "launcher-recipe-build-ready"));
    assert!(
        name_of(cx, "launcher-recipe-build-notice").is_some_and(|words| words.contains("bills"))
    );

    test_support::click(cx, BUILD);
    let build = the_build(billed(&mut helm, cx, &usable()));
    assert_eq!(pressable(cx, BUILD), Some(false));
    assert!(working(cx), "the button is off because the work is out");
    push_build(&mut helm, cx, building());
    helm.reply(build.id, 202, None);
    settle(cx);
    assert_eq!(
        name_of(cx, "launcher-recipe-plain-snapshot").as_deref(),
        Some(
            "Snapshot of plain: Tensorlake · Building snapshot: installing packages (step 5 of 9)"
        )
    );
    assert_eq!(
        name_of(cx, BUILD).as_deref(),
        Some("Building snapshot for plain")
    );
    test_support::click(cx, BUILD);
    assert_eq!(billed(&mut helm, cx, &usable()), [], "one build at a time");

    push_built(&mut helm, cx);
    assert!(!drawn(cx, BUILD));
    assert_eq!(
        name_of(cx, "launcher-recipe-plain-built").as_deref(),
        Some("Snapshot built for plain. Choose it in Recipe.")
    );
    let after = draft(cx);
    assert_eq!(after.target, Some(sandbox("ready")));
    assert_eq!(after.name.value(), before.name.value());
    assert!(any_open(cx), "the launcher stays open");
    assert_eq!(billed(&mut helm, cx, &usable()), [], "nothing launched");
}

/// Enter launches from most of the launcher's fields, so it must never reach a build, and a build's own Enter must
/// never reach Launch (R-B0KFE). Specified: Enter in Name presses Launch, which asks its question and sends no build.
/// With focus on Build, Enter sends the build and no launch, and focus stays on the button while the build runs, so a
/// second Enter does nothing. When the build finishes the button goes, whose closest neighbor is Launch, so focus goes
/// to the Settings button below instead, and another Enter still launches nothing.
#[gpui::test]
fn enter_builds_only_on_the_build_button(cx: &mut TestAppContext) {
    let (mut helm, cx) = in_new_sandbox(cx, &usable(), BuildView::Idle);
    test_support::click(cx, "launcher-name");
    test_support::keys(cx, "enter");
    assert_eq!(billed(&mut helm, cx, &usable()), []);
    assert_eq!(
        name_of(cx, "prompt").as_deref(),
        Some("Create a sandbox for this session?"),
        "the premise: Enter in Name pressed Launch"
    );
    test_support::click(cx, "prompt-cancel");

    let mut reached = false;
    for _ in 0..60 {
        if focused_id(cx).as_deref() == Some(BUILD) {
            reached = true;
            break;
        }
        test_support::keys(cx, "tab");
    }
    assert!(reached, "Tab reaches Build");
    test_support::keys(cx, "enter");
    let build = the_build(billed(&mut helm, cx, &usable()));
    push_build(&mut helm, cx, building());
    helm.reply(build.id, 202, None);
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some(BUILD));
    test_support::keys(cx, "enter");
    assert_eq!(billed(&mut helm, cx, &usable()), []);
    assert_eq!(name_of(cx, "prompt"), None, "Launch was not pressed");

    push_built(&mut helm, cx);
    assert!(!drawn(cx, BUILD), "the premise: the focused button went");
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-open-recipes"));
    test_support::keys(cx, "enter");
    assert_eq!(billed(&mut helm, cx, &usable()), []);
    assert_eq!(name_of(cx, "prompt"), None, "Launch was not pressed");
}

/// The places and the catalog are pushed separately, so either can say "built" first. A row that outlived its reason
/// would offer to pay for a snapshot that exists, and a line that came too early would send the user to a recipe that
/// is still disabled. Specified: once either says the build is done the button is gone, and "Choose it in Recipe"
/// waits for the catalog, which is what enables the recipe.
#[gpui::test]
fn a_finished_build_needs_no_order_between_its_two_pushes(cx: &mut TestAppContext) {
    const BUILT: &str = "launcher-recipe-plain-built";
    let (mut helm, cx) = in_new_sandbox(cx, &usable(), building());
    assert!(drawn(cx, BUILD), "the premise: the build is shown running");
    push_built_place(&mut helm, cx);
    assert!(!drawn(cx, BUILD));
    assert!(!drawn(cx, BUILT), "the recipe cannot be chosen yet");
    push_built_recipe(&mut helm, cx);
    assert!(!drawn(cx, BUILD));
    assert!(drawn(cx, BUILT));
}

/// [`a_finished_build_needs_no_order_between_its_two_pushes`], with the catalog first.
#[gpui::test]
fn a_recipe_built_in_the_catalog_first_offers_no_build(cx: &mut TestAppContext) {
    let (mut helm, cx) = in_new_sandbox(cx, &usable(), building());
    assert!(drawn(cx, BUILD), "the premise: the build is shown running");
    push_built_recipe(&mut helm, cx);
    assert!(!drawn(cx, BUILD));
    assert!(drawn(cx, "launcher-recipe-plain-built"));
}

/// A recipe's refusals share one record, whatever place they were about, and Settings shows it. Opening a launcher must
/// not erase it just because some place is already building. Specified: with `plain` building and a refusal on its key,
/// opening the launcher keeps the refusal, and New sandbox shows it beside the running build, as a Settings that was
/// already open does (R-KJ5VF). A build that starts later drops it.
#[gpui::test]
fn opening_the_launcher_keeps_a_refusal_from_before(cx: &mut TestAppContext) {
    let (mut helm, cx) = in_new_sandbox(cx, &usable(), BuildView::Idle);
    test_support::click(cx, BUILD);
    let build = the_build(billed(&mut helm, cx, &usable()));
    test_support::keys(cx, "escape");
    assert!(!any_open(cx), "the premise: no launcher is open");
    push_build(&mut helm, cx, building());
    helm.reply(build.id, 409, Some(json!("this recipe is being deleted")));
    settle(cx);
    assert!(refused(cx), "the premise: the refusal is on the key");

    cx.update(|window, cx| {
        let mark = crate::focus::Mark::take(cx);
        assert!(super::view::open(command_draft(), &mark, window, cx).is_some());
    });
    settle(cx);
    answer_with(&mut helm, cx, Some(&usable()), |_| false);
    assert!(refused(cx), "opening dropped nothing");
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    assert!(drawn(cx, BUILD), "the premise: the running build is shown");
    assert!(drawn(cx, "launcher-recipe-plain-build-error"));

    push_build(&mut helm, cx, BuildView::Idle);
    assert!(drawn(cx, "launcher-recipe-plain-build-error"));
    push_build(&mut helm, cx, building());
    assert!(!refused(cx));
}

/// The launcher's accessible snapshot status should explain a slow start
/// just as Settings does. Once the sandbox is running the same row must
/// drop the note, even if the next step itself takes a while.
#[gpui::test]
fn the_build_wait_note_lasts_until_the_sandbox_starts(cx: &mut TestAppContext) {
    let (mut helm, cx) = in_new_sandbox(cx, &usable(), BuildView::Idle);
    const NOTE: &str = " · This can take several minutes when Tensorlake is busy.";
    for (step, progress, note) in [
        (
            BuildStep::Creating,
            "creating the build sandbox (step 2 of 9)",
            NOTE,
        ),
        (
            BuildStep::Starting,
            "waiting for the build sandbox to start (step 3 of 9)",
            NOTE,
        ),
        (
            BuildStep::Connecting,
            "connecting and checking the base (step 4 of 9)",
            "",
        ),
    ] {
        push_build(
            &mut helm,
            cx,
            BuildView::Building {
                step,
                started_at: 1,
            },
        );
        assert_eq!(
            name_of(cx, "launcher-recipe-plain-snapshot"),
            Some(format!(
                "Snapshot of plain: Tensorlake · Building snapshot: {progress}{note}"
            ))
        );
    }
}

/// A failed build must offer its own recovery where the user is, in the words Settings uses, and a refusal must not
/// look like a lost press. Specified: a pushed failure shows its step and reason with Retry, which sends the build
/// again; the helm's refusal of that shows under the recipe until a build starts.
#[gpui::test]
fn a_failed_build_offers_retry_and_a_refusal_says_why(cx: &mut TestAppContext) {
    let failed = BuildView::Failed {
        step: BuildStep::Packages,
        message: "no such package".into(),
        at: 1,
    };
    let (mut helm, cx) = in_new_sandbox(cx, &usable(), failed.clone());
    assert_eq!(name_of(cx, BUILD).as_deref(), Some("Retry for plain"));
    assert!(
        name_of(cx, "launcher-recipe-plain-snapshot")
            .is_some_and(|words| words.contains("(step 5 of 9): no such package"))
    );
    test_support::click(cx, BUILD);
    let retry = the_build(billed(&mut helm, cx, &usable()));
    let reason = "this recipe is being deleted";
    helm.reply(retry.id, 409, Some(json!(reason)));
    settle(cx);
    assert_eq!(
        name_of(cx, "launcher-recipe-plain-build-error").as_deref(),
        Some(reason)
    );
    assert_eq!(pressable(cx, BUILD), Some(true));
    push_build(&mut helm, cx, building());
    assert!(!drawn(cx, "launcher-recipe-plain-build-error"));
}

/// Retry bills for another build, and it takes the place of the busy button the user may be pressing without effect
/// while the build runs. A key on its way when the build fails was not aimed at Retry (R-DT3YT, R-TS3VJ). Specified:
/// with focus on a running build's button, the build fails and Retry is drawn, not shown yet. A raw Enter and Space
/// send nothing, launch nothing, and are not repeated later. Once the frame is shown, Enter sends the build.
#[gpui::test]
fn a_retry_drawn_but_not_yet_shown_takes_no_key(cx: &mut TestAppContext) {
    let (mut helm, cx) = in_new_sandbox(cx, &usable(), building());
    for _ in 0..60 {
        if focused_id(cx).as_deref() == Some(BUILD) {
            break;
        }
        test_support::keys(cx, "tab");
    }
    test_support::show_next_frame(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(BUILD),
        "the premise: Tab reaches the busy button"
    );

    push_build(
        &mut helm,
        cx,
        BuildView::Failed {
            step: BuildStep::Packages,
            message: "no such package".into(),
            at: 1,
        },
    );
    assert_eq!(
        name_of(cx, BUILD).as_deref(),
        Some("Retry for plain"),
        "the premise: Retry is drawn"
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(BUILD),
        "the premise: with the focus"
    );
    // Raw input: `keys` shows a frame first and would close the gap under test.
    cx.simulate_keystrokes("enter");
    cx.simulate_keystrokes("space");
    assert_eq!(billed(&mut helm, cx, &usable()), []);
    assert_eq!(name_of(cx, "prompt"), None, "Launch was not pressed");
    test_support::show_next_frame(cx);
    assert_eq!(
        billed(&mut helm, cx, &usable()),
        [],
        "not repeated once it is shown"
    );

    test_support::keys(cx, "enter");
    the_build(billed(&mut helm, cx, &usable()));
}

/// When a build finishes, its row goes and the next recipe's Build moves up to where it was. That button says the same
/// words as before, but a click there was aimed at another recipe, and would bill for this one (R-DT3YT). Specified:
/// with `plain` and `spare` both unbuilt, `plain`'s build finishes and a click lands where its button was, on `spare`'s,
/// before that frame is shown: nothing is sent. Once it is shown, a click there builds `spare`.
#[gpui::test]
fn a_build_that_moved_under_the_pointer_takes_no_press_until_shown(cx: &mut TestAppContext) {
    const SPARE: &str = "launcher-recipe-build-spare";
    let mut recipes = catalog();
    recipes.meta = meta(&["plain", "spare", "ready"]);
    recipes.entries.push(KeyedEntry {
        key: "spare".into(),
        value: recipe_json("spare", json!({ "kind": "tensorlake_ubuntu" })),
    });
    let rows = |plain: KeyedEntry| {
        let spare = unbuilt_place("spare", BuildView::Idle);
        let mut places = places(plain);
        places.meta = meta(&[
            places.entries[0].key.as_str(),
            spare.key.as_str(),
            places.entries[1].key.as_str(),
        ]);
        places.entries.push(spare);
        places
    };
    let (mut helm, cx) = window_with_more(
        cx,
        command_draft(),
        fixture_hosts(&[0, 1, 2]),
        plain_preferences(),
        vec![recipes, rows(unbuilt_place("plain", BuildView::Idle))],
    );
    answer_with(&mut helm, cx, Some(&usable()), |_| false);
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    answer_with(&mut helm, cx, Some(&usable()), |_| false);
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, BUILD);
    assert!(
        !test_support::bounds(cx, SPARE).contains(&at),
        "the premise: `spare`'s button is elsewhere"
    );

    let finished = rows(sandbox_place("plain", 2, false).entries.remove(0));
    helm.push(CollectionChanges {
        collection: finished.collection,
        meta: finished.meta,
        upsert: finished.entries,
        remove: Vec::new(),
    });
    settle(cx);
    assert!(!drawn(cx, BUILD), "the premise: `plain`'s row went");
    assert!(
        test_support::bounds(cx, SPARE).contains(&at),
        "the premise: `spare`'s button took its place"
    );
    // Raw input: `click` shows a frame first and would close the gap under test.
    cx.simulate_click(at, Modifiers::none());
    assert_eq!(billed(&mut helm, cx, &usable()), []);

    test_support::show_next_frame(cx);
    cx.simulate_click(at, Modifiers::none());
    let sent = billed(&mut helm, cx, &usable());
    assert_eq!(
        sent.iter()
            .map(|command| (command.path.as_str(), command.body.clone()))
            .collect::<Vec<_>>(),
        [(
            "/api/tensorlake/recipes/spare/build",
            Some(json!({ "only_missing": true }))
        )]
    );
}

/// Opening Settings over a Restart setup save could hide its refusal. Even a press on the previous
/// frame's Recipes button must do nothing. Once the refusal is visible, the same button opens Recipes.
#[gpui::test]
fn restart_setup_save_holds_open_settings(cx: &mut TestAppContext) {
    for empty in [false, true] {
        let mut app = cx.new_app();
        assert_save_holds_recipes(&mut app, empty);
    }
}

/// The same focus handle can belong to the build section or the empty
/// catalog guidance. Neither may cover a failed save with Settings.
fn assert_save_holds_recipes(cx: &mut TestAppContext, empty: bool) {
    use super::view_tests::{answer_read, grok_read, target_in_body};
    const OPEN: &str = "launcher-open-recipes";
    let (mut helm, cx) = in_new_sandbox(cx, &usable(), BuildView::Idle);
    if empty {
        helm.push(CollectionChanges {
            collection: Collection::Recipes,
            meta: meta(&[]),
            upsert: vec![],
            remove: vec!["plain".into(), "ready".into()],
        });
        settle(cx);
        assert!(drawn(cx, "launcher-empty-recipes"));
    }
    assert!(billed(&mut helm, cx, &usable()).is_empty());
    click_in_body(cx, "launcher-command-agent");
    test_support::click(cx, "launcher-command-agent-option-Grok Build 2.x");
    let read = grok_read(&mut helm, cx);
    answer_read(&mut helm, cx, read, Some(false));

    let open = target_in_body(cx, OPEN);
    test_support::show_next_frame(cx);
    assert_eq!(pressable(cx, OPEN), Some(true));
    let dismiss = test_support::center(cx, "prompt-alternative-0");
    cx.update(|window, cx| {
        test_support::click_before_redraw(dismiss, window, cx);
        test_support::click_before_redraw(open, window, cx);
    });
    settle(cx);
    let [write] = &helm.commands()[..] else {
        panic!("expected only the Don't ask again write");
    };
    assert_eq!(write.method, Method::Put);
    assert_eq!(write.body, Some(json!({"grok_hook_hint_dismissed": true})));
    assert!(!drawn(cx, "settings-heading"));
    assert_eq!(pressable(cx, OPEN), Some(false));
    click_in_body(cx, OPEN);
    assert!(!drawn(cx, "settings-heading"));

    helm.reply(write.id, 503, Some(json!("Preference refused")));
    settle(cx);
    assert!(drawn(cx, "hook-setup-save-error"));
    test_support::show_next_frame(cx);
    assert_eq!(pressable(cx, OPEN), Some(true));
    click_in_body(cx, OPEN);
    answer_with(&mut helm, cx, Some(&usable()), |_| false);
    assert!(drawn(cx, "settings-heading"));
    if !empty {
        assert!(drawn(cx, "recipe-build-plain"), "Settings shows Recipes");
    }
}

/// The prerequisites live in Settings, so the launcher must say which one is missing, lead there, and notice when it is
/// fixed, all without losing the draft. A second account read may lift a missing key but must not turn on the skip of
/// the billing question that the opening read did not have (R-H5QV0). Specified: with no SSH key, Build is unavailable
/// and names the key. Open Settings → Recipes opens over the launcher. Once Settings closes, the account is read again;
/// with a key now made and "create without asking" now on, Build is available, the draft is unchanged, and a launch
/// still asks.
#[gpui::test]
fn a_blocked_build_leads_to_settings_and_notices_the_fix(cx: &mut TestAppContext) {
    let keyless = account(true, SshKeyStatus::NotCreated);
    let (mut helm, cx) = in_new_sandbox(cx, &keyless, BuildView::Idle);
    let title = draft(cx).name.value().clone();
    assert_eq!(pressable(cx, BUILD), Some(false));
    assert_eq!(
        name_of(cx, "launcher-recipe-plain-key-hint").as_deref(),
        Some("Create Farhelm's SSH key in Settings → Tensorlake")
    );
    test_support::click(cx, BUILD);
    assert_eq!(billed(&mut helm, cx, &keyless), []);

    test_support::click(cx, "launcher-open-recipes");
    let mut fixed = usable();
    fixed.create_without_asking = true;
    answer_with(&mut helm, cx, Some(&fixed), |_| false);
    assert!(drawn(cx, "recipe-build-plain"), "Settings shows Recipes");
    test_support::keys(cx, "escape");
    answer_with(&mut helm, cx, Some(&fixed), |_| false);
    assert!(!drawn(cx, "recipe-build-plain"), "Settings closed");
    assert!(any_open(cx), "the launcher is still open");
    assert_eq!(pressable(cx, BUILD), Some(true));
    assert!(!drawn(cx, "launcher-recipe-plain-key-hint"));
    assert_eq!(draft(cx).target, Some(sandbox("ready")));
    assert_eq!(draft(cx).name.value(), &title);

    test_support::click(cx, "launcher-launch");
    assert_eq!(billed(&mut helm, cx, &fixed), []);
    assert_eq!(
        name_of(cx, "prompt").as_deref(),
        Some("Create a sandbox for this session?")
    );
}

/// R-DHHS2, R-DK175, R-KR9GC: the setup line's button is the way out of the launcher for a user who has not set up
/// Tensorlake, and the way back must cost them nothing: not the draft, not where they were typing, and not a second
/// visit to notice the fix. Specified, with no API key: the line stands above the snapshot builds. Pressed from the
/// keyboard, its button opens Settings on Tensorlake with focus on the API key field (R-9BKQW); closing Settings
/// returns focus to the button and reads the account again; and once that read shows both keys, the line goes (`ready`
/// has a snapshot) and focus goes to Open Settings → Recipes, since the closest control would bill. Under the macOS rule,
/// where the click leaves focus in the command field, closing Settings leaves it there too. Nothing is billed and the
/// draft is unchanged throughout.
#[gpui::test]
fn the_setup_button_leads_to_settings_and_gives_focus_back(cx: &mut TestAppContext) {
    const OPEN: &str = "launcher-open-setup";
    let unset = account(false, SshKeyStatus::NotCreated);
    for by_keyboard in [true, false] {
        let mut app = cx.new_app();
        let (mut helm, cx) = in_new_sandbox(&mut app, &unset, BuildView::Idle);
        test_support::click(cx, "launcher-name");
        cx.simulate_input("kept");
        settle(cx);
        let before = draft(cx);
        assert_eq!(before.name.value(), "kept", "the premise");
        assert!(
            test_support::bounds(cx, OPEN).bottom() <= test_support::bounds(cx, BUILD).top(),
            "the setup comes before the builds that need it"
        );
        if by_keyboard {
            for _ in 0..60 {
                if focused_id(cx).as_deref() == Some(OPEN) {
                    break;
                }
                test_support::keys(cx, "tab");
            }
        } else {
            click_in_body(cx, "launcher-command");
            cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
        }
        let at_start = |cx: &mut VisualTestContext| {
            if by_keyboard {
                focused_id(cx).as_deref() == Some(OPEN)
            } else {
                command_focused(cx)
            }
        };
        assert!(at_start(cx), "the premise: {:?}", focused_id(cx));
        if by_keyboard {
            test_support::keys(cx, "enter");
        } else {
            click_in_body(cx, OPEN);
        }
        answer_with(&mut helm, cx, Some(&unset), |_| false);
        assert_eq!(
            name_of(cx, "settings-heading").as_deref(),
            Some("Tensorlake"),
            "Settings shows Tensorlake"
        );
        assert!(focus_in(cx, "tensorlake-key"), "{:?}", focused_id(cx));
        test_support::keys(cx, "escape");
        assert_eq!(name_of(cx, "settings-heading"), None, "Settings closed");
        assert!(at_start(cx), "{:?}", focused_id(cx));
        assert!(drawn(cx, OPEN), "the account has not been read again yet");

        answer_with(&mut helm, cx, Some(&usable()), |_| false);
        assert!(!drawn(cx, "launcher-setup-line"));
        assert!(any_open(cx), "the launcher is still open");
        if by_keyboard {
            assert_eq!(focused_id(cx).as_deref(), Some("launcher-open-recipes"));
        } else {
            assert!(at_start(cx), "{:?}", focused_id(cx));
        }
        assert_eq!(billed(&mut helm, cx, &usable()), []);
        let after = draft(cx);
        assert_eq!(after.target, before.target);
        assert_eq!(after.name.value(), before.name.value());
        assert_eq!(after.command.command, before.command.command);
    }
}

/// Open Settings over a launcher whose account is `account`, close it, and fail the read of the account that follows.
/// The failure says "the settings are locked".
fn fail_the_second_read<'a>(
    cx: &'a mut TestAppContext,
    account: &Settings,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let (mut helm, cx) = in_new_sandbox(cx, account, BuildView::Idle);
    test_support::click(cx, "launcher-open-recipes");
    answer_with(&mut helm, cx, Some(account), |_| false);
    assert!(drawn(cx, "recipe-build-plain"), "Settings shows Recipes");
    test_support::keys(cx, "escape");
    let reads = answer_with(&mut helm, cx, Some(account), |command| {
        command.path == "/api/tensorlake"
    });
    let [read] = <[FakeCommand; 1]>::try_from(reads).expect("the account is read again");
    helm.reply(read.id, 500, Some(json!("the settings are locked")));
    settle(cx);
    (helm, cx)
}

/// Closing Settings is how a user comes back from fixing what blocked a build, so a check that fails then must not
/// leave the old remedy standing as if nothing had been fixed (R-0GZCQ). Specified: with no SSH key when the launcher
/// opened and a failed read once Settings closes, Build stays unavailable and its remedy is the failure.
#[gpui::test]
fn a_failed_second_account_read_replaces_an_old_remedy(cx: &mut TestAppContext) {
    let (_helm, cx) = fail_the_second_read(cx, &account(true, SshKeyStatus::NotCreated));
    assert_eq!(pressable(cx, BUILD), Some(false));
    let remedy = name_of(cx, "launcher-recipe-plain-key-hint").expect("a remedy");
    assert!(remedy.contains("the settings are locked"), "{remedy}");
}

/// A launcher that can already build has nothing to gain from the second read, so a passing failure must not take that
/// away. Specified: with a usable account when the launcher opened and a failed read once Settings closes, Build stays
/// available with no remedy.
#[gpui::test]
fn a_failed_second_account_read_keeps_a_usable_account(cx: &mut TestAppContext) {
    let (_helm, cx) = fail_the_second_read(cx, &usable());
    assert_eq!(pressable(cx, BUILD), Some(true));
    assert!(!drawn(cx, "launcher-recipe-plain-key-hint"));
}

/// The remedy can carry the helm's own words, and a path in them can hold direction-changing characters. Drawn as plain
/// text, those could reorder the app's words around them (R-BHA03, R-V21EK). Specified: with an unreadable SSH key the
/// remedy is named with the reason escaped, and the reason is painted in its own isolate.
#[gpui::test]
fn an_unreadable_keys_reason_is_drawn_as_host_text(cx: &mut TestAppContext) {
    let unreadable = account(
        true,
        SshKeyStatus::Unavailable {
            reason: "no\u{202e}key".into(),
        },
    );
    let (_helm, cx) = in_new_sandbox(cx, &unreadable, BuildView::Idle);
    assert_eq!(pressable(cx, BUILD), Some(false));
    let shown = farhelm_proto::text::escaped("no\u{202e}key");
    assert_eq!(
        name_of(cx, "launcher-recipe-plain-key-hint"),
        Some(format!("Farhelm's local SSH key is unavailable: {shown}"))
    );
    // The lines as painted: the shared helpers strip the isolates this looks for.
    let painted: Vec<String> = test_support::frame(cx)
        .iter()
        .flat_map(|node| node.texts.iter().map(|text| text.text.to_string()))
        .collect();
    assert!(
        painted
            .iter()
            .any(|line| crate::host_text::tests::paints_isolated(line, &shown)),
        "{painted:?}"
    );
}

/// The case the build is for: a user who has just saved their first recipe has nothing to launch from. Specified: with
/// no built recipe, New sandbox can still be chosen, chooses no recipe, and offers the build. Once it is built the
/// recipe is still the user's to choose.
#[gpui::test]
fn a_first_recipe_is_built_from_new_sandbox(cx: &mut TestAppContext) {
    let mut recipes = catalog();
    recipes.entries.truncate(1);
    recipes.meta = meta(&["plain"]);
    let plain = unbuilt_place("plain", BuildView::Idle);
    let places = CollectionState {
        collection: Collection::RecipePlaces,
        meta: meta(&[plain.key.as_str()]),
        entries: vec![plain],
    };
    let (mut helm, cx) = window_with_more(
        cx,
        command_draft(),
        fixture_hosts(&[0, 1, 2]),
        plain_preferences(),
        vec![recipes, places],
    );
    answer_with(&mut helm, cx, Some(&usable()), |_| false);
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    assert_eq!(draft(cx).target, Some(sandbox("")), "no recipe is chosen");
    test_support::click(cx, BUILD);
    let build = the_build(billed(&mut helm, cx, &usable()));
    push_build(&mut helm, cx, building());
    helm.reply(build.id, 202, None);
    push_built(&mut helm, cx);
    assert!(drawn(cx, "launcher-recipe-plain-built"));
    assert_eq!(draft(cx).target, Some(sandbox("")));
}

/// Two surfaces offering the same billed build must not buy it twice (R-045QW, R-BVTTT). Specified: a build pressed in
/// Settings, opened over the launcher, leaves the launcher's button busy once Settings closes. When that build
/// finishes, the launcher offers no build at all, never a rebuild.
#[gpui::test]
fn a_build_started_in_settings_is_the_launchers_too(cx: &mut TestAppContext) {
    let (mut helm, cx) = in_new_sandbox(cx, &usable(), BuildView::Idle);
    test_support::click(cx, "launcher-open-recipes");
    answer_with(&mut helm, cx, Some(&usable()), |_| false);
    test_support::click(cx, "recipe-build-plain");
    let build = the_build(billed(&mut helm, cx, &usable()));
    test_support::keys(cx, "escape");
    assert_eq!(pressable(cx, BUILD), Some(false));
    assert!(working(cx), "the button is off because the work is out");
    test_support::click(cx, BUILD);
    // Closing Settings read the account again. The helm answers in order, so that read waits behind the build.
    let waiting = helm.commands();
    assert!(
        waiting.iter().all(|command| command.method == Method::Get),
        "the second press sent nothing: {waiting:?}"
    );

    push_built(&mut helm, cx);
    helm.reply(build.id, 202, None);
    for read in waiting {
        assert_eq!(read.path, "/api/tensorlake", "the premise: the only read");
        helm.reply(read.id, 200, Some(json!(usable())));
    }
    settle(cx);
    assert!(!drawn(cx, BUILD));
    assert!(!drawn(cx, "launcher-recipe-builds"));
    assert_eq!(draft(cx).target, Some(sandbox("ready")));
}

/// A build outlives the form it was started from (R-B0KFE). Specified: closing the launcher with a build's request out
/// sends nothing more and leaves the work on the recipe's key until the helm answers.
#[gpui::test]
fn closing_the_launcher_leaves_the_build_running(cx: &mut TestAppContext) {
    let (mut helm, cx) = in_new_sandbox(cx, &usable(), BuildView::Idle);
    test_support::click(cx, BUILD);
    let build = the_build(billed(&mut helm, cx, &usable()));
    test_support::keys(cx, "escape");
    assert!(!any_open(cx), "the premise: the launcher closed");
    assert!(working(cx), "the build is still out");
    push_build(&mut helm, cx, building());
    helm.reply(build.id, 202, None);
    settle(cx);
    assert!(!working(cx));
    assert_eq!(billed(&mut helm, cx, &usable()), [], "nothing cancels it");
}

/// A launcher hidden for its launch is kept for the reply, which can take minutes for a sandbox. A pulse it still held
/// would wake the app ten times a second with nothing to show (R-YHQG8). Specified: when `plain` starts building, the
/// open launcher adds one animation to those of the page behind it. Launching `ready` closes the launcher and takes that
/// one away, and the next build step doesn't bring it back. A refused launch brings the launcher back, which animates
/// again.
#[gpui::test]
fn a_launcher_hidden_for_its_launch_stops_the_build_animation(cx: &mut TestAppContext) {
    let mut skipping = usable();
    skipping.create_without_asking = true;
    let (mut helm, cx) = in_new_sandbox(cx, &skipping, BuildView::Idle);
    // The count includes handles already let go until the next tick, so give it one.
    let animating = |cx: &mut VisualTestContext| {
        test_support::advance(cx, std::time::Duration::from_millis(300));
        cx.update(|_, cx| crate::ticker::animation_subscribers(cx))
    };
    let page = animating(cx);
    push_build(&mut helm, cx, building());
    assert_eq!(animating(cx), page + 1, "the premise: the row's dot pulses");
    test_support::click(cx, "launcher-launch");
    let sent = billed(&mut helm, cx, &skipping);
    let [create] = &sent[..] else {
        panic!("one create, not {sent:?}");
    };
    assert!(!any_open(cx), "the premise: the launcher is hidden");
    assert_eq!(animating(cx), page);
    push_build(&mut helm, cx, building());
    assert_eq!(animating(cx), page, "a pushed step takes no animation");

    helm.reply(create.id, 500, Some(json!("no capacity")));
    settle(cx);
    assert!(any_open(cx), "the premise: the refusal brings it back");
    assert_eq!(animating(cx), page + 1);
}

/// A build takes minutes, so a user may well be in Settings when it finishes, and the promise that a build never leads
/// to a launch must hold there too (R-X40DV, R-RW94D). Specified: Build is pressed from the keyboard, and Settings is
/// then opened with a click that moves no focus, as on macOS, so closing it should return focus to Build. When the
/// build has finished by then, focus goes to the launcher's Settings button, not to Launch, the closest control left.
/// When focus came from the command field instead, it goes back there: a finished build takes focus from nobody.
#[gpui::test]
fn a_build_finished_behind_settings_leaves_focus_off_launch(cx: &mut TestAppContext) {
    for from_build in [true, false] {
        let mut app = cx.new_app();
        let (mut helm, cx) = in_new_sandbox(&mut app, &usable(), BuildView::Idle);
        for _ in 0..60 {
            if focused_id(cx).as_deref() == Some(BUILD) {
                break;
            }
            test_support::keys(cx, "tab");
        }
        test_support::keys(cx, "enter");
        let build = the_build(billed(&mut helm, cx, &usable()));
        push_build(&mut helm, cx, building());
        helm.reply(build.id, 202, None);
        settle(cx);
        if !from_build {
            click_in_body(cx, "launcher-command");
        }
        let came_from = |cx: &mut VisualTestContext| {
            if from_build {
                focused_id(cx).as_deref() == Some(BUILD)
            } else {
                command_focused(cx)
            }
        };
        cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
        assert!(came_from(cx), "the premise: {:?}", focused_id(cx));
        click_in_body(cx, "launcher-open-recipes");
        answer_with(&mut helm, cx, Some(&usable()), |_| false);
        assert!(
            name_of(cx, "settings-heading").is_some(),
            "the premise: Settings covers the launcher"
        );

        push_built(&mut helm, cx);
        test_support::keys(cx, "escape");
        answer_with(&mut helm, cx, Some(&usable()), |_| false);
        assert_eq!(name_of(cx, "settings-heading"), None, "Settings closed");
        assert!(!drawn(cx, BUILD), "the premise: the button went");
        if from_build {
            assert_eq!(focused_id(cx).as_deref(), Some("launcher-open-recipes"));
        } else {
            assert!(came_from(cx), "{:?}", focused_id(cx));
        }
    }
}

/// Only a new environment that needs a snapshot has builds to offer. Specified: neither an existing host nor New
/// container shows any, with the same unbuilt recipe in the catalog.
#[gpui::test]
fn other_destinations_offer_no_snapshot_build(cx: &mut TestAppContext) {
    let (_helm, cx) = in_new_sandbox(cx, &usable(), BuildView::Idle);
    assert!(drawn(cx, BUILD), "the premise: New sandbox offers it");
    for destination in [
        "launcher-host-option-New container",
        "launcher-host-option-1",
    ] {
        pick_host_menu_row(cx, destination);
        assert!(!drawn(cx, BUILD), "{destination}");
        assert!(!drawn(cx, "launcher-open-recipes"), "{destination}");
    }
}
