//! Tests of the open session's top row: the actions' order, labels and hover help, Restart's offer and its request,
//! that Stop, Replace and Delete from the header ask the row's questions and send the row's preconditions, a pending
//! Delete and Stop, a pending Restart across opening another session, exclusion, where Escape and Cancel leave focus,
//! the caret menus' one highlight and pointer-owned help, the row's layout at the 650-pixel floor with the real text
//! system (its actions condensed beside a tunnel pill there, and not in a wide pane, and the tab strip's floor beside
//! the pill), and the terminal text size group at the start of the actions (its steps, readout, range, shortcut, the
//! size a terminal opens at, its buttons' places as the readout and the session change, and its height beside the
//! buttons in both looks). The header of an open session the list does not show is `carried_tests.rs`'s.
//!
//! Everything but the layout test runs in the real main view over the helm client's fake, as the session list's own
//! lifecycle tests do (whose fixtures these share), and reads what the window sent from the fake and what it drew from
//! GPUI's driver record of the frame. The header's buttons are `session-header-stop`, `-restart`, `-replace` and
//! `-delete`; its lines are `session-header-<restart|replace>-progress-label-<key>` (a long wait) and
//! `session-header-outcome-<key>` (a refusal or a notice). The first session of every snapshot is the open one.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::DeleteGuard;
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, CollectionState, KeyedEntry, PREFERENCES_KEY, Preferences,
};
use gpui::{
    AppContext as _, Context, Entity, HeadlessAppContext, IntoElement, Keystroke, Modifiers,
    ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window, div, point,
    px, size,
};
use gpui_component::Root;
use serde_json::{Value, json};

use super::SessionPane;
use super::header::{Action, Control, TABS_SLOT};
use crate::actions::{DELETE_SESSION_CHORD, DELETE_SESSION_SHORTCUT_NAME};
use crate::focus::Mark;
use crate::launcher::launch_tests::{HostChange, start_host_change};
use crate::main_view::MainView;
use crate::session_list::SessionList;
use crate::session_list::host_rail::tests::panel_shown;
use crate::session_list::lifecycle_tests::{
    Consent, ReplaceFrom, consented, drawn_inside, node_bounds, nothing_alive_guard_survives,
    opencode_command, refuse_for_yolo, replace,
};
use crate::session_list::menu_tests::{any_layer, drawn, ended, entry, label_of, lit};
use crate::session_list::outcome::{self, PROGRESS_SHOWS_AFTER};
use crate::session_list::tests::{
    Fixture, change, launcher_drawn, listing_meta, open_main, painted, selected, session,
};
use crate::test_support::{self, focused_id, frame, meta, started};
use crate::{assets, bootstrap, focus, layers, root};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// Whether `command` is one of the lifecycle requests the header sends: a Stop, a Restart, a Replace or a Delete.
fn is_lifecycle(command: &FakeCommand) -> bool {
    command.method == Method::Delete
        || (command.method == Method::Post
            && ["/stop", "/restart", "/replace"]
                .iter()
                .any(|end| command.path.ends_with(end)))
}

/// The lifecycle requests the window sent since the last call, as (id, path, body), left unanswered for the test to
/// answer. Every other command (a preference write, a seen mark) is answered with success at once; the fake answers in
/// order, so this works only while nothing sent before it waits.
fn pending(fake: &mut FakeHelm) -> Vec<(u64, String, Value)> {
    let mut found = Vec::new();
    for command in fake.commands() {
        if is_lifecycle(&command) {
            found.push((command.id, command.path, command.body.unwrap_or_default()));
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    found
}

/// [`pending`]'s requests, each answered as a success with an empty reply, as (path, body): for tests about what is
/// sent, so that nothing waits behind a request they do not answer.
fn answered(fake: &mut FakeHelm) -> Vec<(String, Value)> {
    pending(fake)
        .into_iter()
        .map(|(id, path, body)| {
            fake.reply(id, 200, Some(json!({})));
            (path, body)
        })
        .collect()
}

/// `fixture`'s entry with `tabs` terminal tabs, whose restart offer is `offer` for an agent of kind `agent`.
fn offering(fixture: &Fixture, tabs: usize, offer: &str, agent: &str) -> KeyedEntry {
    let mut entry = entry(fixture, tabs);
    entry.value["restart_offer"] = json!(offer);
    entry.value["agent_kind"] = json!(agent);
    entry
}

/// The preferences entry, with the first of `order` the last visited (so it is open at startup) and Skip session
/// confirmations as `skip` says.
fn preferences_entry(order: &[&str], skip: bool) -> KeyedEntry {
    let preferences = Preferences {
        visit_history: order.iter().take(1).map(|key| key.to_string()).collect(),
        skip_session_confirmations: Some(skip),
        // `welcome_seen` has been inert since the startup Welcome card was removed; fixtures keep it to avoid churn.
        welcome_seen: Some(true),
        ..Preferences::default()
    };
    KeyedEntry {
        key: PREFERENCES_KEY.into(),
        value: serde_json::to_value(preferences).unwrap(),
    }
}

/// A snapshot of `entries` in that order, the first one open, and Skip session confirmations as `skip` says. The
/// session list's own `snapshot` takes fixtures; this one takes entries, so a test can set a row's restart offer.
fn snapshot_of(entries: Vec<KeyedEntry>, skip: bool) -> Vec<CollectionState> {
    let mut snapshot = without_hosts(entries, skip);
    snapshot.push(crate::session_list::menu_tests::plain_hosts());
    snapshot
}

/// Tests that supply their own host registry must not also seed the ordinary Stop fixture.
fn without_hosts(entries: Vec<KeyedEntry>, skip: bool) -> Vec<CollectionState> {
    let order: Vec<String> = entries.iter().map(|entry| entry.key.clone()).collect();
    let order: Vec<&str> = order.iter().map(String::as_str).collect();
    vec![
        CollectionState {
            collection: Collection::Sessions,
            meta: listing_meta(&order, order.len() as u64, false),
            entries,
        },
        CollectionState {
            collection: Collection::Preferences,
            meta: meta(&[PREFERENCES_KEY]),
            entries: vec![preferences_entry(&order, skip)],
        },
    ]
}

/// Push the preferences with Skip session confirmations as `skip`, `order`'s first session the last visited.
pub(super) fn push_skip(
    fake: &mut FakeHelm,
    order: &[&str],
    skip: bool,
    cx: &mut VisualTestContext,
) {
    fake.push(CollectionChanges {
        collection: Collection::Preferences,
        meta: meta(&[PREFERENCES_KEY]),
        upsert: vec![preferences_entry(order, skip)],
        remove: Vec::new(),
    });
    test_support::settle(cx);
}

/// The hover help shown once the pointer has rested on `selector` for the hover delay.
fn hover(cx: &mut VisualTestContext, selector: &'static str) -> Option<String> {
    let at = test_support::center(cx, selector);
    cx.simulate_mouse_move(at, None, Modifiers::none());
    test_support::advance(cx, layers::HOVER_DELAY);
    cx.update(|window, cx| layers::shown_tooltip(window, cx))
        .map(|shown| shown.text.to_string())
}

/// Every line of text painted in a fresh frame.
fn texts(cx: &mut VisualTestContext) -> Vec<String> {
    painted(&frame(cx))
}

/// A Stop of `key` with these preconditions, as the window sends it.
fn stop(key: &str, refuse_if_tabs_open: bool, refuse_if_agent_running: bool) -> (String, Value) {
    (
        format!("/api/sessions/{key}/stop"),
        json!({
            "refuse_if_tabs_open": refuse_if_tabs_open,
            "refuse_if_agent_running": refuse_if_agent_running,
            "refuse_if_working": false,
        }),
    )
}

/// Two ended sessions with distinguishable keys. Delete is skipped so a wrong target is visible on the wire.
fn two_ended_sessions(
    cx: &mut TestAppContext,
) -> (FakeHelm, Entity<SessionPane>, &mut VisualTestContext) {
    let (mut fake, _connection) = started(cx);
    fake.connect(snapshot_of(
        vec![entry(&ended("a"), 0), entry(&ended("b"), 0)],
        true,
    ));
    cx.run_until_parked();
    let (main, cx) = test_support::open_view(cx, MainView::new);
    let pane = cx.update(|_, cx| main.read(cx).session_pane().clone());
    test_support::show_next_frame(cx);
    pending(&mut fake);
    (fake, pane, cx)
}

/// A tab opening while Stop is held must not strip the header's no-tabs guard.
/// With confirmations skipped, only a fresh click can close the new tab.
#[gpui::test]
fn a_held_header_stop_cannot_close_the_first_tab(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], true));
    crate::session_list::menu_tests::hold_stop_across_first_tab(
        &mut fake,
        cx,
        "session-header-stop",
    );
}

/// A selection may change before the associated redraw. The pointer still hits the previous frame's Stop button,
/// which never has authority to stop the newly mounted session.
#[gpui::test]
fn a_header_click_cannot_stop_a_session_that_has_not_drawn(cx: &mut TestAppContext) {
    let (mut fake, pane, cx) = two_ended_sessions(cx);
    let position = test_support::center(cx, "session-header-stop");
    cx.update(|window, cx| {
        assert!(crate::local_state::select("b", cx));
        pane.update(cx, |pane, cx| {
            pane.sync(window, cx);
            assert_eq!(pane.open_key(cx).as_deref(), Some("b"));
            let frame = pane.header.action().unwrap();
            assert_eq!(frame.shown().unwrap().key, "a");
        });
        test_support::click_before_redraw(position, window, cx);
    });
    test_support::settle(cx);
    assert!(
        pending(&mut fake).is_empty(),
        "the old Stop press is refused"
    );

    test_support::show_next_frame(cx);
    let position = test_support::center(cx, "session-header-stop");
    cx.update(|window, cx| test_support::click_before_redraw(position, window, cx));
    test_support::settle(cx);
    assert_eq!(answered(&mut fake), [stop("b", true, true)]);
}

/// Activity, pin and display changes do not withdraw a shown action. Exercise each drawing
/// site while its fresh frame is still waiting to be presented.
#[gpui::test]
fn background_updates_keep_the_header_caret_and_delete_shortcut_actionable(
    cx: &mut TestAppContext,
) {
    use crate::session_list::menu_tests::{background_update, click_after_background_update, push};
    for button in [
        "session-header-restart",
        "session-header-restart-options-plain",
    ] {
        let mut app = cx.new_app();
        let (mut fake, cx) = open_main(&mut app, snapshot_of(vec![entry(&session("a"), 0)], false));
        pending(&mut fake);
        if button == "session-header-restart-options-plain" {
            test_support::click(cx, RESTART_CARET);
        }
        click_after_background_update(&mut fake, cx, button, background_update().pinned(1));
        assert!(
            drawn(cx, "prompt"),
            "{button} still asks about the running agent"
        );
        assert!(pending(&mut fake).is_empty());
    }

    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], true));
    pending(&mut fake);
    test_support::show_next_frame(cx);
    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert!(focused_id(cx).is_some());
    push(&mut fake, &["a"], &[(background_update().pinned(1), 0)], cx);
    test_support::redraw(cx);
    cx.simulate_keystrokes(DELETE_SESSION_CHORD);
    test_support::settle(cx);
    let [(_, path, _)] = &pending(&mut fake)[..] else {
        panic!("the shortcut should send one Delete");
    };
    assert_eq!(path, "/api/sessions/a?refuse_if_tabs_open=true");
}

/// A post-Stop recovery and an unavailable card own separate frames from the header.
/// A fresh listing still lets the former check activity and the latter resume the shown host.
#[gpui::test]
fn background_updates_keep_recovery_and_resume_actionable(cx: &mut TestAppContext) {
    use crate::session_list::environment_tests::{
        Provider, connected, environment_host, one, open, send_stop_and_suspend, suspended_at,
    };
    use crate::session_list::menu_tests::{background_update, click_after_background_update};
    use farhelm_proto::ui_channel::HelmMarker;
    let mut app = cx.new_app();
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, recovery) = open(&mut app, &[(session("a"), 0)], true, &host);
    pending(&mut fake);
    let id = send_stop_and_suspend(&mut fake, recovery);
    fake.reply_marked(
        id,
        504,
        vec![HelmMarker::StopAndSuspendSuspendFailed],
        Some(json!("Suspend failed")),
    );
    test_support::settle(recovery);
    click_after_background_update(
        &mut fake,
        recovery,
        "session-header-recover-suspend-a",
        background_update().pinned(1),
    );
    one(&mut fake, Method::Get, "/api/sessions?host=2");

    let host = environment_host(Provider::Sandbox, suspended_at(0));
    let (mut fake, cx) = open(cx, &[(session("a").stale(), 0)], false, &host);
    pending(&mut fake);
    click_after_background_update(
        &mut fake,
        cx,
        "session-unavailable-resume",
        background_update().stale().pinned(1),
    );
    one(&mut fake, Method::Post, "/api/hosts/2/resume");
}

/// GPUI can install a dirty frame's handlers while dispatching the key itself. The Delete shortcut waits for a
/// presentation boundary before it can use the new frame's target and consent.
#[gpui::test]
fn the_delete_shortcut_refuses_a_newly_drawn_unshown_session(cx: &mut TestAppContext) {
    let (mut fake, pane, cx) = two_ended_sessions(cx);
    cx.update(|window, cx| {
        let key = Keystroke::parse_with_os(DELETE_SESSION_CHORD, cx.platform_info().os).unwrap();
        assert!(crate::local_state::select("b", cx));
        pane.update(cx, |pane, cx| pane.sync(window, cx));
        assert!(
            window.dispatch_keystroke(key, cx),
            "the key binding consumed Delete"
        );
        let frame = pane.read(cx).header.action().unwrap();
        assert!(
            frame.shown().is_none(),
            "Delete drew the new target before it was shown"
        );
    });
    test_support::settle(cx);
    assert!(
        pending(&mut fake).is_empty(),
        "the shortcut cannot delete an unseen target"
    );

    test_support::show_next_frame(cx);
    test_support::keys(cx, DELETE_SESSION_CHORD);
    let [(_, path, _)] = &pending(&mut fake)[..] else {
        panic!("the shown session received one Delete");
    };
    assert_eq!(path, "/api/sessions/b?only_if_nothing_alive=true");
}

/// A plain Restart of `key` with this consent to stop a working agent, as the window sends it: the shared client body
/// with only the consent set (the old app sent the consent alone; the helm reads the unset fields as absent).
fn restart(key: &str, stop_if_running: bool) -> (String, Value) {
    (
        format!("/api/sessions/{key}/restart"),
        json!({
            "conversation": null,
            "stop_if_running": stop_if_running,
            "with": null,
            "with_command": null,
            "confirm_yolo": false,
        }),
    )
}

/// `key` as an idle session: its agent waits for input, which Restart stops without asking.
fn idle(key: &'static str) -> Fixture {
    session(key).status(json!({"state": "idle"}))
}

// ---- The row and its actions ---------------------------------------------------------------------------------------

/// R-81NFE: the top row holds, on the right, Stop, Restart, Replace, Clone and Delete, with the
/// terminal area's tabs on the left. Voice control users need to find Restart by its visible name. Its help says
/// whether the conversation survives. The five buttons appear in that order after the empty tabs region, each
/// named for its visible label. The carets between them are
/// `clone_and_the_split_carets_sit_in_the_old_order_with_the_old_words`'s.
#[gpui::test]
fn the_row_draws_stop_restart_replace_clone_and_delete_in_the_old_order(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], false));
    let nodes = frame(cx);
    let at = |id: &str| {
        nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("{id} was drawn"))
    };
    let lefts: Vec<f32> = Action::ALL
        .iter()
        .map(|action| f32::from(at(action.id()).bounds.origin.x))
        .collect();
    assert!(
        lefts.windows(2).all(|pair| pair[0] < pair[1]),
        "left to right: {lefts:?}"
    );
    assert!(
        at(TABS_SLOT).bounds.origin.x < at(Action::Stop.id()).bounds.origin.x,
        "the tabs' region comes first"
    );
    let names: Vec<_> = Action::ALL
        .iter()
        .map(|action| at(action.id()).label.as_deref().map(str::to_owned))
        .collect();
    assert_eq!(
        names,
        ["Stop", "Restart", "Replace", "Clone", "Delete"].map(|name| Some(name.to_owned()))
    );
    let painted = painted(&nodes);
    for label in ["Stop", "Restart", "Replace", "Clone", "Delete"] {
        assert!(
            painted.iter().any(|text| text == label),
            "{label} is painted"
        );
    }
}

/// The header and recovery card offer the same one-click Restart of an exited agent.
pub(super) const RESTART_WARNING: &str = "Restart can stop background jobs the agent started, even if the agent is \
                                         idle or has exited. It leaves separate terminal tabs running.";

/// Idle and exited agents can leave jobs running and Restart asks nothing in either case. The button and
/// both menu commands must explain which jobs can stop and which tabs survive before the user acts.
#[gpui::test]
fn restart_help_warns_about_jobs_even_for_idle_and_exited_agents(cx: &mut TestAppContext) {
    for source in [idle("a"), ended("a")] {
        let mut app = cx.new_app();
        let (_fake, cx) = open_main(&mut app, snapshot_of(vec![entry(&source, 1)], false));
        let help = hover(cx, "session-header-restart").unwrap();
        assert!(help.ends_with(RESTART_WARNING), "{help}");
        test_support::click(cx, RESTART_CARET);
        for (item, label) in [
            ("session-header-restart-options-plain", "Restart"),
            ("session-header-restart-options-with", "Restart with…"),
        ] {
            let help = hover(cx, item).unwrap();
            assert!(help.ends_with(RESTART_WARNING), "{help}");
            assert_eq!(test_support::spoken_description(cx, label), Some(help));
        }
    }
}

/// Even a session with no open tabs can own the server another login uses.
const STOP_HELP: &str = "Stop the agent and close its terminal tabs\n\n\
    This action can stop background jobs even after the agent or shell exits.\n\n\
    If a tmux server first started in a session or one of its tabs, stopping that session \
    can end the server and work you started in it from another login.";

/// A plain command's header must agree with its row even in the Replace menu and while Delete is
/// pending. Only the shared cleanup warning mentions agents. A declaration keeps the agent wording.
#[gpui::test]
fn command_header_follows_the_declaration_through_delete(cx: &mut TestAppContext) {
    for (declared, program, fresh, replace_help) in [
        (
            false,
            "command",
            "session",
            "Start the command over with the same settings",
        ),
        (
            true,
            "agent",
            "conversation",
            "Swap this session for a fresh conversation with the same settings",
        ),
    ] {
        let mut app = cx.new_app();
        let row = entry(&opencode_command(declared), 0);
        let (mut fake, cx) = open_main(&mut app, snapshot_of(vec![row], false));
        pending(&mut fake);
        assert_eq!(
            hover(cx, "session-header-stop"),
            Some(STOP_HELP.replacen("agent", program, 1))
        );
        assert_eq!(
            hover(cx, "session-header-replace"),
            Some(crate::session_list::menu_tests::with_cleanup_warning(
                replace_help
            ))
        );
        test_support::click(cx, REPLACE_CARET);
        let words = texts(cx);
        assert!(
            words.contains(&format!("Start a fresh {fresh}")),
            "{words:?}"
        );
        assert!(words.iter().any(|line| line == replace_help), "{words:?}");
        test_support::keys(cx, "escape");
        test_support::click(cx, "session-header-delete");
        assert!(drawn(cx, "prompt"));
        test_support::click(cx, "prompt-confirm");
        assert_eq!(pending(&mut fake).len(), 1);
        assert_eq!(
            label_of(cx, "session-header-delete-progress-a"),
            Some(format!("Stopping {program}…"))
        );
        app.quit();
    }
}

/// The header's tooltips tell a mouse user what each control does, and which jobs Stop, Restart, Replace and Delete can
/// end, before the click; Delete's names the platform's shortcut and drops "asks to confirm" when Skip session confirmations is
/// on, so the help never promises a question that will not come. Specified: Stop's, Restart's (for a resumable
/// session), Replace's and Delete's help on a running session; on Linux the shortcut is spelled Ctrl+Shift+Backspace;
/// once the preference is pushed on, Delete's help has no "asks to confirm".
#[gpui::test]
fn header_help_explains_each_action_before_the_click(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], false));
    pending(&mut fake);
    assert_eq!(hover(cx, "session-header-stop").as_deref(), Some(STOP_HELP));
    assert_eq!(
        hover(cx, "session-header-restart"),
        Some(format!(
            "Resume conversation — restarting resumes this conversation.\n\n{RESTART_WARNING}"
        ))
    );
    assert_eq!(
        hover(cx, "session-header-replace").as_deref(),
        Some(
            crate::session_list::menu_tests::with_cleanup_warning(
                "Swap this session for a fresh conversation with the same settings"
            )
            .as_str()
        )
    );
    assert_eq!(
        hover(cx, "session-header-delete"),
        Some(format!(
            "Delete this session (asks to confirm) ({DELETE_SESSION_SHORTCUT_NAME})\n\nThis action can stop background jobs even after the agent or shell exits."
        ))
    );
    #[cfg(not(target_os = "macos"))]
    assert_eq!(DELETE_SESSION_SHORTCUT_NAME, "Ctrl+Shift+Backspace");
    #[cfg(target_os = "macos")]
    assert_eq!(DELETE_SESSION_SHORTCUT_NAME, "⌘W");

    push_skip(&mut fake, &["a"], true, cx);
    // Off the button and back, so its tooltip is shown afresh with the help drawn now.
    let away = test_support::center(cx, TABS_SLOT);
    cx.simulate_mouse_move(away, None, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(
        hover(cx, "session-header-delete"),
        Some(format!(
            "Delete this session ({DELETE_SESSION_SHORTCUT_NAME})\n\nThis action can stop background jobs even after the agent or shell exits."
        ))
    );
}

/// A session's open terminal tabs make its Delete ask even with Skip session confirmations on (R-PAD9D),
/// and the header's help must say so: help that promised a Delete on the click would be wrong about the
/// one Delete the maintainer wants asked. Specified: with the preference on, for a running session with one tab, the
/// header Delete's help keeps "asks to confirm"; its click opens the question and sends nothing, and the question's
/// Confirm sends the session's Delete.
#[gpui::test]
fn open_tabs_keep_the_header_delete_asking_with_questions_skipped(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 1)], true));
    pending(&mut fake);
    assert!(
        cx.update(|_, cx| {
            let store = crate::session::current_store(cx).unwrap();
            crate::session_list::menu::skips_questions(store.read(cx).collections())
        }),
        "the premise: Skip session confirmations is on"
    );
    assert_eq!(
        hover(cx, "session-header-delete"),
        Some(format!(
            "Delete this session (asks to confirm) ({DELETE_SESSION_SHORTCUT_NAME})\n\nThis action can stop background jobs even after the agent or shell exits."
        ))
    );
    test_support::click(cx, "session-header-delete");
    assert!(drawn(cx, "prompt"), "open tabs ask despite the preference");
    assert_eq!(pending(&mut fake), [], "nothing was sent before the answer");
    test_support::click(cx, "prompt-confirm");
    let sent: Vec<String> = pending(&mut fake)
        .into_iter()
        .map(|(_, path, _)| path)
        .collect();
    assert_eq!(sent, ["/api/sessions/a"]);
}

/// Why this matters: the header is where the Delete shortcut asks too, and a lost status is the one case where
/// nothing on the screen says that an agent may still be running, so help that promised a Delete on the click would
/// be wrong about exactly that Delete (R-CR7XB, R-A2A3P). Specified: with Skip session confirmations on, for a
/// tabless session whose last known status is unreliable, the header Delete's help says it asks; the click and the
/// shortcut each open the question and send nothing; Confirm sends one Delete that refuses if a tab has opened.
#[gpui::test]
fn a_lost_status_keeps_the_header_delete_and_its_shortcut_asking_with_questions_skipped(
    cx: &mut TestAppContext,
) {
    let row = entry(&session("a").status_lost(), 0);
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![row], true));
    pending(&mut fake);
    assert!(
        cx.update(|_, cx| {
            let store = crate::session::current_store(cx).unwrap();
            crate::session_list::menu::skips_questions(store.read(cx).collections())
        }),
        "the premise: Skip session confirmations is on"
    );
    assert_eq!(
        hover(cx, "session-header-delete"),
        Some(format!(
            "Delete this session (asks to confirm) ({DELETE_SESSION_SHORTCUT_NAME})\n\nThis action can stop background jobs even after the agent or shell exits."
        ))
    );
    test_support::click(cx, "session-header-delete");
    assert!(drawn(cx, "prompt"), "the click asks");
    assert_eq!(pending(&mut fake), [], "nothing was sent before the answer");
    test_support::click(cx, "prompt-cancel");
    assert!(!drawn(cx, "prompt"));

    test_support::keys(cx, DELETE_SESSION_CHORD);
    assert!(drawn(cx, "prompt"), "the shortcut asks");
    assert_eq!(pending(&mut fake), [], "nothing was sent before the answer");
    test_support::click(cx, "prompt-confirm");
    let sent: Vec<String> = pending(&mut fake)
        .into_iter()
        .map(|(_, path, _)| path)
        .collect();
    assert_eq!(sent, ["/api/sessions/a?refuse_if_tabs_open=true"]);
}

/// The header must ask about a lost status even with no open tabs and confirmations skipped.
/// Cancel keeps the session intact. Confirm still refuses new tabs, even when a blocked
/// mark makes the row read as Waiting.
#[gpui::test]
fn the_header_asks_before_replacing_a_session_whose_status_is_lost(cx: &mut TestAppContext) {
    for row in [
        session("a").status_lost(),
        session("a").status_lost().blocked(),
    ] {
        let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&row, 0)], true));
        pending(&mut fake);
        test_support::click(cx, "session-header-replace");
        assert!(drawn(cx, "prompt-confirm"));
        assert!(
            painted(&frame(cx))
                .iter()
                .any(|line| line.contains("may still be running"))
        );
        assert_eq!(pending(&mut fake), []);
        test_support::click(cx, "prompt-cancel");
        assert!(!drawn(cx, "prompt-confirm"));
        assert_eq!(pending(&mut fake), []);
        test_support::click(cx, "session-header-replace");
        test_support::click(cx, "prompt-confirm");
        assert_eq!(answered(&mut fake), [replace("a", DeleteGuard::NoTabs)]);
    }
}

// ---- Restart -------------------------------------------------------------------------------------------------------

/// R-46TP5: Restart is "greyed out when the session cannot resume its conversation; their tooltips and accessible
/// descriptions explain the specific reason", and greyed rather than disabled, so the reason stays reachable. A click
/// must send nothing: a Restart that silently loses the conversation is a bug. Specified, one session open at a time:
/// for an uncaptured running Codex session, an agent without conversation reporting, a command launch without Resume
/// and an uncaptured exited Claude session, Restart is named "Restart" and reports itself unavailable, its hover help
/// explains the refusal, and a click opens nothing and sends nothing. Only the launches with a resume command
/// point to a named restart.
#[gpui::test]
fn restart_says_why_it_is_unavailable_and_sends_nothing(cx: &mut TestAppContext) {
    let mut command = offering(&session("c"), 0, "no_resume_command", "muse");
    command.value["launch"] = json!({"kind": "command", "command": "muse {farhelm_args}", "yolo": false, "agent": "muse", "resume": null});
    let mut opencode = offering(&session("b"), 0, "no_conversation_reporting", "generic");
    opencode.value["launch"] = json!({
        "kind": "agent", "selection": {"harness": "open_code"},
        "start": ["opencode", "{farhelm_args}"], "resume": null,
    });
    let rows = vec![
        offering(&session("a"), 0, "not_captured", "codex"),
        opencode,
        command,
        offering(&ended("d"), 0, "not_captured", "claude"),
    ];
    let (mut fake, cx) = open_main(cx, snapshot_of(rows, false));
    pending(&mut fake);
    for (key, row, help) in [
        (
            "a",
            "session-row-a",
            "Restart unavailable — for Codex sessions, Restart becomes available once you submit your first prompt. \
             To reopen the conversation, choose Restart with… in the Restart menu and enter the conversation ID. \
             Replace starts the session over. (If Restart doesn't become available, please send feedback \
             from the Help (?) menu.)",
        ),
        (
            "b",
            "session-row-b",
            "Restart unavailable — Farhelm can't resume conversations for this agent, so Replace starts over.",
        ),
        (
            "c",
            "session-row-c",
            "Restart unavailable — this command isn't configured for Resume, so use Replace to start over.",
        ),
        (
            "d",
            "session-row-d",
            "Restart unavailable — Farhelm never captured this Claude session's conversation, so Restart can't \
             resume it. To reopen the conversation, choose Restart with… in the Restart menu and enter the \
             conversation ID. Replace starts the session over. (If you expected Restart here, please send feedback from the \
             Help (?) menu.)",
        ),
    ] {
        test_support::click(cx, row);
        pending(&mut fake);
        assert_eq!(
            selected(cx).as_deref(),
            Some(key),
            "the premise: {key} is open"
        );
        assert_eq!(
            label_of(cx, "session-header-restart").as_deref(),
            Some("Restart"),
            "{key}"
        );
        assert!(
            drawn_node(&frame(cx), Action::Restart).disabled,
            "{key}: and is reported unavailable"
        );
        assert_eq!(
            hover(cx, "session-header-restart").as_deref(),
            Some(help),
            "{key}"
        );
        test_support::click(cx, "session-header-restart");
        assert!(!any_layer(cx), "{key}: nothing asks");
        assert_eq!(pending(&mut fake), [], "{key}: nothing is sent");
    }
}

/// R-1DHJ0 and R-CTR2H for a directly integrated agent: plain Restart's reason says Farhelm has no conversation it can
/// resume, with no timing (its agent may be one that can continue none, where the timing never comes true), names
/// Restart with before Replace, because for such an agent Restart with naming a conversation can be the way back to
/// one a failed Restart kept, while Replace starts over, and keeps the feedback invitation. The pointer says Restart
/// with is in the Restart menu, so it is only honest if Restart with really is reachable there, beside the greyed
/// Restart; that is checked in the same menu.
///
/// Specified: `a` is a running Antigravity (Farhelm) agent launch (no resume command) offered `not_captured`. Restart
/// is named "Restart" and its hover help says Farhelm has no conversation it can resume for this Antigravity (Farhelm)
/// session, then the Restart with pointer (naming the Restart menu and the launch condition), then Replace, then the
/// "If you expected Restart here" invitation. Restart's caret opens the menu named "Restart", whose plain choice's help
/// is the same reason, and whose Restart with… opens the launcher. Nothing is sent.
#[gpui::test]
fn a_direct_agents_unavailable_restart_points_to_restart_with(cx: &mut TestAppContext) {
    let mut row = offering(&session("a"), 0, "not_captured", "antigravity-acp");
    row.value["launch"] = json!({
        "kind": "agent",
        "selection": {"harness": "antigravity-acp", "permissions": "guarded"},
        "start": ["agy", "acp"],
        "resume": null,
    });
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![row], false));
    pending(&mut fake);
    let reason = "Farhelm doesn't have a conversation to resume for this Antigravity (Farhelm) session. Open the Restart \
                  menu and choose Restart with… to enter a conversation ID with an agent that can continue it (if an \
                  earlier start or restart failed, its error message includes the ID), or Replace starts the session \
                  over. (If you expected Restart here, please send feedback from the Help (?) menu.)";
    assert_eq!(
        label_of(cx, "session-header-restart").as_deref(),
        Some("Restart"),
        "the premise: plain Restart is not offered"
    );
    assert_eq!(
        hover(cx, "session-header-restart"),
        Some(format!("Restart unavailable — {reason}"))
    );
    test_support::click(cx, RESTART_CARET);
    assert_eq!(
        label_of(cx, "session-header-restart-options-items").as_deref(),
        Some("Restart"),
        "the menu the pointer sends the user to is the one named Restart"
    );
    assert_eq!(
        hover(cx, "session-header-restart-options-plain"),
        Some(reason.to_owned())
    );
    test_support::click(cx, "session-header-restart-options-with");
    assert!(launcher_drawn(cx), "Restart with… opened the launcher");
    assert!(
        fake.commands().iter().all(|command| !is_lifecycle(command)),
        "nothing was sent"
    );
}

/// Use the same saved SDK command on both Restart surfaces. A terminal
/// Claude launch would skip the account question entirely.
fn claude_restart_row(fixture: Fixture, offer: &str) -> KeyedEntry {
    let mut row = offering(&fixture, 0, offer, "claude-direct");
    row.value["launch"] = json!({
        "kind":"agent",
        "selection":{"harness":"claude-direct","permissions":"guarded","workspace_trust":true},
        "start":farhelm_proto::launch::claude_adapter_command(None).unwrap(),
        "resume":null
    });
    row
}

/// A save in progress is a useful boundary. Even a preference push
/// from another window mustn't start the session ahead of the reply.
fn accept_claude_restart(
    fake: &mut FakeHelm,
    button: &'static str,
    cx: &mut VisualTestContext,
) -> u64 {
    test_support::click(cx, button);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(fake.commands().is_empty());
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let commands = fake.commands();
    let [write] = commands.as_slice() else {
        panic!("expected one preference save: {commands:?}")
    };
    assert_eq!(write.path, "/api/preferences");
    assert_eq!(write.body, Some(json!({"allow_claude_direct":true})));
    let mut prefs = preferences_entry(&["a"], true);
    prefs.value["allow_claude_direct"] = json!(true);
    fake.push(CollectionChanges {
        collection: Collection::Preferences,
        meta: meta(&[PREFERENCES_KEY]),
        upsert: vec![prefs],
        remove: vec![],
    });
    test_support::settle(cx);
    assert!(fake.commands().is_empty());
    write.id
}

/// Confirming the stop must leave the agent running until the helm saves
/// the separate account choice. A failed save can still be cancelled.
#[gpui::test]
fn claude_restart_keeps_running_when_enabling_fails(cx: &mut TestAppContext) {
    let row = claude_restart_row(session("a"), "resume");
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![row], false));
    pending(&mut fake);
    test_support::click(cx, "session-header-restart");
    assert!(texts(cx).iter().any(|s| s.contains("incur charges")));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(fake.commands().is_empty());
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let commands = fake.commands();
    let [write] = commands.as_slice() else {
        panic!("expected only a preference save: {commands:?}")
    };
    assert_eq!(write.path, "/api/preferences");
    fake.reply(write.id, 409, Some(json!("save refused")));
    test_support::settle(cx);
    assert!(drawn(cx, "prompt-refusal"));
    assert!(fake.commands().is_empty());
    test_support::click(cx, "prompt-cancel");
    assert!(!any_layer(cx));
    assert!(fake.commands().is_empty());
}

/// The account question can be the only question on Restart. Escape
/// must leave Enter aimed at the session, even with click focus on.
#[gpui::test]
fn escape_from_claude_enablement_returns_to_the_session(cx: &mut TestAppContext) {
    let row = claude_restart_row(idle("a"), "resume");
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![row], true));
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    pending(&mut fake);
    let home = test_support::focused_handle(cx);
    test_support::click(cx, "session-header-restart");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    test_support::click(cx, "prompt-cancel");
    assert_eq!(focused_id(cx).as_deref(), Some("session-header-restart"));
    test_support::click(cx, "session-header-restart");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    test_support::keys(cx, "escape");
    assert!(!any_layer(cx));
    assert!(test_support::focused(cx, &home));
    assert!(fake.commands().is_empty());
}

/// Skip can authorize stopping a working agent. It cannot enable the
/// SDK. If a later push revokes that choice, a successful save reply
/// must leave the session alone until the user explicitly tries again.
#[gpui::test]
fn claude_restart_checks_the_saved_choice_before_stopping(cx: &mut TestAppContext) {
    let row = claude_restart_row(session("a"), "resume");
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![row], true));
    pending(&mut fake);
    assert!(
        hover(cx, "session-header-restart")
            .unwrap()
            .contains("incur charges")
    );
    let id = accept_claude_restart(&mut fake, "session-header-restart", cx);
    push_skip(&mut fake, &["a"], true, cx);
    fake.reply(id, 204, None);
    test_support::settle(cx);
    assert!(drawn(cx, "prompt-confirm"));
    assert!(fake.commands().is_empty());
    test_support::click(cx, "prompt-cancel");
    let id = accept_claude_restart(&mut fake, "session-header-restart", cx);
    fake.reply(id, 204, None);
    test_support::settle(cx);
    assert_eq!(answered(&mut fake), [restart("a", true)]);
}

/// Either menu choice can resume billable work, even from an idle session.
/// The spoken explanation must include the same warning as the tooltip.
#[gpui::test]
fn claude_restart_menu_warns_about_charges(cx: &mut TestAppContext) {
    let row = claude_restart_row(idle("a"), "resume");
    let (_fake, cx) = open_main(cx, snapshot_of(vec![row], false));
    test_support::click(cx, RESTART_CARET);
    for (item, label) in [
        ("session-header-restart-options-plain", "Restart"),
        ("session-header-restart-options-with", "Restart with…"),
    ] {
        let help = hover(cx, item).unwrap();
        assert!(
            help.contains("incur charges") && help.ends_with(RESTART_WARNING),
            "{help}"
        );
        assert_eq!(test_support::spoken_description(cx, label), Some(help));
    }
}

/// A recovery card never authorizes stopping a working agent. Saving
/// the account preference must preserve that restriction even with Skip.
#[gpui::test]
fn claude_restart_from_the_card_preserves_the_stop_guard(cx: &mut TestAppContext) {
    let row = claude_restart_row(
        session("a").status(json!({"state":"interrupted"})),
        "resume",
    );
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![row], true));
    pending(&mut fake);
    let id = accept_claude_restart(&mut fake, "session-card-restart", cx);
    fake.reply(id, 204, None);
    test_support::settle(cx);
    assert_eq!(answered(&mut fake), [restart("a", false)]);
}

/// A changed launch invalidates the pending Restart. The replacement
/// row also has no capture, so the only recovery advice is a new session.
#[gpui::test]
fn claude_restart_does_not_follow_a_changed_session(cx: &mut TestAppContext) {
    let row = claude_restart_row(idle("a"), "resume");
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![row], true));
    pending(&mut fake);
    let id = accept_claude_restart(&mut fake, "session-header-restart", cx);
    let mut changed = claude_restart_row(idle("a"), "resume");
    changed.value["launch"]["selection"]["model"] = json!("sonnet");
    fake.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["a"], 1, false),
        upsert: vec![changed],
        remove: vec![],
    });
    test_support::settle(cx);
    fake.reply(id, 204, None);
    test_support::settle(cx);
    assert!(pending(&mut fake).is_empty());
    fake.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["a"], 1, false),
        upsert: vec![claude_restart_row(idle("a"), "not_captured")],
        remove: vec![],
    });
    test_support::settle(cx);
    let reason = hover(cx, "session-header-restart").unwrap();
    assert!(
        reason.contains("Start a new session") && !reason.contains("enter"),
        "{reason}"
    );
}

/// R-ZHVGQ: "A working agent's Restart confirms"; "an idle, waiting or unknown live agent is stopped and relaunched
/// unasked", and the request carries the consent the user gave, which the supervisor checks against its own reading.
/// On an idle session, Restart asks nothing and sends `stop_if_running: false`. On a working one it explains
/// what stops, which conversation resumes and what stays open. Cancel sends nothing and Confirm sends
/// `stop_if_running: true`.
#[gpui::test]
fn restart_asks_only_while_the_agent_works_and_sends_the_consent_it_was_given(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_main(
        cx,
        snapshot_of(vec![entry(&idle("a"), 0), entry(&session("b"), 0)], false),
    );
    pending(&mut fake);
    test_support::click(cx, "session-header-restart");
    assert!(!any_layer(cx), "an idle agent restarts unasked");
    assert_eq!(answered(&mut fake), [restart("a", false)]);

    test_support::click(cx, "session-row-b");
    pending(&mut fake);
    test_support::click(cx, "session-header-restart");
    assert!(drawn(cx, "prompt"), "a working agent asks");
    assert!(texts(cx).iter().any(|text| text
        == "The agent is working. Restart stops it and its processes, then resumes this conversation. Terminal tabs stay open."));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert_eq!(
        hover(cx, "prompt-cancel").as_deref(),
        Some("Cancel: leave the agent running")
    );
    test_support::click(cx, "prompt-cancel");
    assert_eq!(pending(&mut fake), [], "Cancel sends nothing");
    test_support::click(cx, "session-header-restart");
    test_support::click(cx, "prompt-confirm");
    assert_eq!(answered(&mut fake), [restart("b", true)]);
}

/// R-CR7XB: Skip session confirmations skips the "header Restart" question, and the click then authorizes only the
/// state the screen showed: a working agent's Restart goes ahead and carries the consent to stop it. Specified: with the
/// preference on, Restart on a working session opens nothing and sends `stop_if_running: true`.
#[gpui::test]
fn a_skipped_restart_question_goes_ahead_with_consent_for_the_working_agent(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], true));
    pending(&mut fake);
    test_support::click(cx, "session-header-restart");
    assert!(!any_layer(cx));
    assert_eq!(answered(&mut fake), [restart("a", true)]);
}

/// R-N3XXK: "After a Restart request has waited about two seconds, the sidebar row, session header and
/// interrupted-session card share a spinner, the host and elapsed seconds until the reply", and "The display updates
/// about once a second"; a refusal shows as "Restart: <words>" where the session is shown. Time is the executor's
/// clock. Specified: with an idle session's Restart sent and unanswered, nothing shows 1.9 seconds in; at two seconds
/// the header says "Restarting on buildbox…" and "2 s", then "3 s"; once the helm refuses, the line is gone, and the
/// header and the row both say "Restart: the host refused this operation".
#[gpui::test]
fn a_restart_says_after_two_seconds_how_long_it_has_waited_and_then_its_refusal(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&idle("a"), 0)], false));
    pending(&mut fake);
    test_support::click(cx, "session-header-restart");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Restart was sent");
    };
    let progress =
        |cx: &mut VisualTestContext| label_of(cx, "session-header-restart-progress-label-a");
    test_support::advance(cx, PROGRESS_SHOWS_AFTER - Duration::from_millis(100));
    assert_eq!(progress(cx), None, "nothing before two seconds");
    test_support::advance(cx, Duration::from_millis(100));
    assert_eq!(progress(cx).as_deref(), Some("Restarting on buildbox…"));
    assert!(texts(cx).iter().any(|text| text == "2 s"));
    test_support::advance(cx, Duration::from_secs(1));
    assert!(texts(cx).iter().any(|text| text == "3 s"));

    fake.reply(id, 409, Some(json!("the host refused this operation")));
    test_support::settle(cx);
    assert_eq!(progress(cx), None, "the line goes with the reply");
    for line in ["session-header-outcome-a", "session-outcome-a"] {
        assert_eq!(
            label_of(cx, line).as_deref(),
            Some("Restart: the host refused this operation"),
            "{line}"
        );
    }
}

/// The role a fresh frame gives the element drawn under the id `id`, and whether one was drawn at all.
fn role_of(cx: &mut VisualTestContext, id: &str) -> Option<Option<gpui::Role>> {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .map(|node| node.role)
}

/// A wait shown twice must be announced once: while the open session's Replace or Restart waits, its row and the header
/// both show the line, and the old row stayed silent then (`announce: !selected`), leaving the header to say it.
/// Specified: with the open session's Replace waiting three seconds, the header's `session-header-replace-progress-a`
/// line is a status and the row's `session-replace-progress-a` line, also drawn, has no role; with an idle session's
/// Restart waiting three seconds, the header's `session-header-restart-progress-a` line is a status and the row's
/// `session-restart-progress-a` line, also drawn, has no role.
#[gpui::test]
fn only_the_headers_copy_of_a_wait_line_is_announced(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], false));
    pending(&mut fake);
    test_support::click(cx, "session-header-replace");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent");
    };
    test_support::advance(cx, Duration::from_secs(3));
    assert_eq!(
        role_of(cx, "session-header-replace-progress-a"),
        Some(Some(gpui::Role::Status)),
        "the header announces the wait"
    );
    assert_eq!(
        role_of(cx, "session-replace-progress-a"),
        Some(None),
        "the open row's copy is drawn but stays silent"
    );
    fake.reply(id, 409, Some(json!("refused")));
    test_support::settle(cx);

    fake.push(change(listing_meta(&["a"], 1, false), &[idle("a")], &[]));
    test_support::settle(cx);
    pending(&mut fake);
    test_support::click(cx, "session-header-restart");
    assert_eq!(
        pending(&mut fake).len(),
        1,
        "the premise: the Restart was sent unasked"
    );
    test_support::advance(cx, Duration::from_secs(3));
    assert_eq!(
        role_of(cx, "session-header-restart-progress-a"),
        Some(Some(gpui::Role::Status)),
        "the header announces a Restart's wait"
    );
    assert_eq!(
        role_of(cx, "session-restart-progress-a"),
        Some(None),
        "the open row's copy of a Restart's wait is drawn but stays silent"
    );
}

/// Why this matters: a Restart's wait used to show only where its session is open, so one that outlasted a switch to
/// another session left no trace in the list, and the row is then the one copy left to announce it. Specified: with
/// idle a's Restart sent from its header and unanswered, and b opened (the premise), three seconds in a's row draws
/// "Restarting on buildbox…" and its `session-restart-progress-a` line is an announced status.
#[gpui::test]
fn a_restart_still_waiting_after_switching_away_shows_and_announces_on_its_row(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_main(
        cx,
        snapshot_of(vec![entry(&idle("a"), 0), entry(&idle("b"), 0)], false),
    );
    pending(&mut fake);
    test_support::click(cx, "session-header-restart");
    assert_eq!(
        pending(&mut fake).len(),
        1,
        "the premise: a's Restart was sent unasked"
    );
    test_support::click(cx, "session-row-b");
    assert_eq!(selected(cx).as_deref(), Some("b"), "the premise: b is open");
    // The fake answers in order, and a's Restart stays unanswered, so what the switch sent stays unanswered too.
    test_support::advance(cx, Duration::from_secs(3));
    assert_eq!(
        label_of(cx, "session-restart-progress-label-a").as_deref(),
        Some("Restarting on buildbox…")
    );
    assert_eq!(
        role_of(cx, "session-restart-progress-a"),
        Some(Some(gpui::Role::Status)),
        "the unselected row announces the wait"
    );
}

// ---- Stop, Replace and Delete: the row's questions and preconditions ---------------------------------------------

/// The header's Stop is the row's Stop (`CONTRACT/sessions-lifecycle.md`): the same question, from the same row, and
/// the same frozen preconditions, so the two entry points can never warn about different things or authorize different
/// work. While it runs, the header says so on the button, and the session's other actions wait. Specified: on a running
/// session with one tab, the header's Stop asks "Stop the agent and close 1 terminal tab?" with the title quoted and
/// focus on Confirm stop; Confirm sends the Stop with tabs shown and a live agent; while it is unanswered, the Stop
/// button reads "Stopping…" at the same width and Replace opens nothing. Once answered, Stop reads "Stop" again.
#[gpui::test]
fn the_headers_stop_asks_the_rows_question_and_says_stopping_while_it_runs(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 1)], false));
    pending(&mut fake);
    let rest_width = drawn_node(&frame(cx), Action::Stop).bounds.size.width;
    test_support::click(cx, "session-header-stop");
    assert!(
        texts(cx)
            .iter()
            .any(|text| text == "Stop the agent and close 1 terminal tab?")
    );
    assert_eq!(
        label_of(cx, "session-stop-title-a").as_deref(),
        Some("\"a\"")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    test_support::click(cx, "prompt-confirm");
    let [(id, path, body)] = &pending(&mut fake)[..] else {
        panic!("one Stop was sent");
    };
    assert_eq!((path.clone(), body.clone()), stop("a", false, false));

    assert_eq!(
        label_of(cx, "session-header-stop").as_deref(),
        Some("Stopping…")
    );
    assert_eq!(
        drawn_node(&frame(cx), Action::Stop).bounds.size.width,
        rest_width,
        "a pending Stop can replace its icon and label without moving the toolbar"
    );
    test_support::click(cx, "session-header-replace");
    assert!(!any_layer(cx), "Replace waits while the Stop runs");
    fake.reply(*id, 200, Some(json!({})));
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-header-stop").as_deref(), Some("Stop"));
}

/// The header's Replace is the row's Replace: the same consequence, and the source's Delete guard for what the
/// question showed. Specified: on an ended session with one tab, the header's Replace asks about lost work
/// including the tab, the conversation and background jobs. Confirm sends Replace guarded by the ended agent.
#[gpui::test]
fn the_headers_replace_asks_the_rows_question_and_sends_its_guard(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&ended("a"), 1)], false));
    pending(&mut fake);
    test_support::click(cx, "session-header-replace");
    assert!(texts(cx).iter().any(|text| text
        == "1 terminal tab is still open — replacing closes it and anything running inside. Replacing discards the \
            conversation and can stop background jobs; a fresh session with the same folder and settings takes its place:"));
    assert!(texts(cx).iter().any(|text| text == "Confirm replace"));
    test_support::click(cx, "prompt-confirm");
    assert_eq!(answered(&mut fake), [replace("a", DeleteGuard::AgentEnded)]);
}

/// An ended a without tabs, open, beside a running b, a's Replace sent from the header through its question and
/// unanswered: the window, the fake and the Replace's id. The ended agent makes the Replace's Delete guard "nothing
/// alive", so a test can tell that a retry carries the guard the Replace froze.
fn replacing_from_the_header(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, u64) {
    let (mut fake, cx) = open_main(
        cx,
        snapshot_of(vec![entry(&ended("a"), 0), entry(&session("b"), 0)], false),
    );
    pending(&mut fake);
    test_support::click(cx, "session-header-replace");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent");
    };
    (fake, cx, id)
}

/// The height between the bottom of the header's top row and the top of the terminal: what the lines below the row
/// take from the terminal.
fn lines_height(cx: &mut VisualTestContext) -> gpui::Pixels {
    let row = test_support::bounds(cx, "session-header").bottom();
    node_bounds(cx, "terminal-grid").top() - row
}

/// R-1QBY8: the YOLO confirmation is "shown with the control or surface that started the launch", so a
/// Replace from the header meets it in the header, not at a row the user did not use; it sits below the top row, as the
/// header's other lines do, so it cannot push an action out of the 650-pixel floor. Specified: with an ended a's
/// Replace confirmed from the header and nothing touched since, a YOLO refusal draws one question, below the header's
/// top row and not in a's list row, with focus on its Cancel; the one-off answer sends exactly one Replace of a, the
/// body pinned with `confirm_yolo` set beside the nothing-alive guard a's question froze.
#[gpui::test]
fn a_yolo_refused_replace_from_the_header_asks_below_its_top_row(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_from_the_header(cx);
    refuse_for_yolo(&mut fake, cx, id);
    let questions = frame(cx)
        .iter()
        .filter(|node| node.element_id.as_deref() == Some("prompt-confirm"))
        .count();
    assert_eq!(questions, 1, "one question");
    assert!(
        !drawn_inside(cx, "prompt-confirm", "session-item-a"),
        "not in a's row"
    );
    assert!(
        test_support::bounds(cx, "prompt-confirm").top()
            >= test_support::bounds(cx, "session-header").bottom(),
        "below the top row"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    test_support::click(cx, "prompt-confirm");
    assert_eq!(
        answered(&mut fake),
        [consented("a", DeleteGuard::NothingAlive)]
    );
    assert_eq!(pending(&mut fake), [], "exactly once");
}

/// R-HD5JQ: "The terminal loses no height in the steady state". The question takes height from
/// the terminal while it is up, and a cancelled one shows nothing, so the terminal must get all of it back; an empty
/// band left behind would stay until the session's next Replace. Specified: the distance from the top row to the
/// terminal is the same after the header's YOLO question is cancelled as before the Replace was asked, and larger while
/// the question is up.
#[gpui::test]
fn cancelling_the_headers_question_gives_the_terminal_its_height_back(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(
        cx,
        snapshot_of(vec![entry(&ended("a"), 0), entry(&session("b"), 0)], false),
    );
    pending(&mut fake);
    let before = lines_height(cx);
    test_support::click(cx, "session-header-replace");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent");
    };
    refuse_for_yolo(&mut fake, cx, id);
    assert!(
        lines_height(cx) > before,
        "the premise: the question takes height"
    );
    test_support::click(cx, "prompt-cancel");
    assert!(
        !drawn(cx, "prompt-confirm"),
        "the premise: the question went"
    );
    assert_eq!(lines_height(cx), before);
}

/// The old `terminal-restart.spec.ts` case "Cancel queued behind don't ask again keeps a refused Replace save visible".
/// While the permanent answer's host write is out, a Cancel must not close the question: R-W3WBW has a failed write
/// leave "the confirmation ... up with the reason", and a question already closed would have nowhere to show that
/// reason, while a write that succeeded would then replace a session the user had dismissed. The prompt freezes every
/// answer until the write settles (`prompt`'s fallible answers); this pins that for the header's Replace. Specified:
/// with an ended a's header Replace refused for YOLO, the permanent answer sends only a's host write; Cancel pressed
/// while it is out leaves the question up and sends nothing; the write's refusal sends no Replace, leaves the question
/// up saying "Couldn't update YOLO settings for buildbox: disk full. ..." and leaves a open; Cancel then closes the question,
/// sending nothing, with a still open.
#[gpui::test]
fn a_cancel_during_the_host_write_keeps_the_question_for_its_refusal(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_from_the_header(cx);
    refuse_for_yolo(&mut fake, cx, id);
    test_support::click(
        cx,
        crate::session_list::lifecycle_tests::PERMANENT_REPLACE_ANSWER,
    );
    let sent = fake.commands();
    let [write] = &sent[..] else {
        panic!("only the host write is out, not {} commands", sent.len());
    };
    assert!(
        write.path.ends_with("/yolo-without-asking"),
        "the premise: the host write is out: {}",
        write.path
    );

    test_support::click(cx, "prompt-cancel");
    assert!(
        drawn(cx, "prompt-cancel"),
        "Cancel waits while the write is out"
    );
    assert!(fake.commands().is_empty(), "and sent nothing");

    fake.reply(write.id, 500, Some(json!("disk full.")));
    test_support::settle(cx);
    assert_eq!(pending(&mut fake), [], "the refused write sent no Replace");
    assert_eq!(
        label_of(cx, "yolo-stop-asking-failed").as_deref(),
        Some(
            "Couldn't update YOLO settings for buildbox: disk full. Nothing was started, and buildbox may still ask \
             before YOLO launches."
        )
    );
    assert_eq!(selected(cx).as_deref(), Some("a"));

    test_support::click(cx, "prompt-cancel");
    assert!(!drawn(cx, "prompt-cancel"), "Cancel closed the question");
    assert!(fake.commands().is_empty(), "Cancel sent nothing");
    assert_eq!(selected(cx).as_deref(), Some("a"));
}

/// The header is drawn only for the open session, so a question asked from it would be shown nowhere once the user
/// opened another session, and its refusal's record is gone (the question says it instead). R-FYHV7: "a failure or
/// partial result shows on the source row and at the top when reopened". Specified: with a's Replace from the header
/// out, the user opens b; the YOLO refusal draws the question in a's row and not in b's header; once the user opens a
/// again, it is drawn below the header's top row and not in a's row, and there is still one question.
#[gpui::test]
fn a_header_question_shows_at_its_row_while_its_session_is_not_open(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_from_the_header(cx);
    test_support::click(cx, "session-row-b");
    assert_eq!(selected(cx).as_deref(), Some("b"), "the premise: b is open");
    refuse_for_yolo(&mut fake, cx, id);
    assert!(
        drawn_inside(cx, "prompt-confirm", "session-item-a"),
        "the question is at a's row while b is open"
    );
    let questions = |cx: &mut VisualTestContext| {
        frame(cx)
            .iter()
            .filter(|node| node.element_id.as_deref() == Some("prompt-confirm"))
            .count()
    };
    assert_eq!(questions(cx), 1, "one question, so none in b's header");
    test_support::click(cx, "session-row-a");
    assert!(
        !drawn_inside(cx, "prompt-confirm", "session-item-a"),
        "not at a's row once a is open"
    );
    assert!(
        test_support::bounds(cx, "prompt-confirm").top()
            >= test_support::bounds(cx, "session-header").bottom(),
        "below the top row"
    );
    assert_eq!(questions(cx), 1, "one question");
}

/// The header's half of the old "keeps its confirmed nothing-alive answer" cases: a Replace asked from the header, its
/// YOLO question answered once after the source came back to life, still carries the guard its Replace question froze
/// (the old "a header replace keeps its confirmed nothing-alive answer when confirmed once"). The shared driver,
/// `session_list::lifecycle_tests::nothing_alive_guard_survives`, says why and what is specified.
#[gpui::test]
fn a_header_replace_keeps_its_confirmed_nothing_alive_answer_when_confirmed_once(
    cx: &mut TestAppContext,
) {
    nothing_alive_guard_survives(cx, ReplaceFrom::Header, Consent::Once);
}

/// The same, answered with "Start, and don't ask again on this host", which sends the Replace again from its host
/// write's reply and must carry the same guard (the old "a header replace keeps its confirmed nothing-alive answer when
/// told not to ask again").
#[gpui::test]
fn a_header_replace_keeps_its_confirmed_nothing_alive_answer_when_told_not_to_ask_again(
    cx: &mut TestAppContext,
) {
    nothing_alive_guard_survives(cx, ReplaceFrom::Header, Consent::StopAsking);
}

/// In the macOS window the top row is half of the title band, where text keeps its presses (R-N25GD):
/// while a Delete is in flight, a press on the "Deleting…" progress that stands in for the actions must not
/// drag the window. Pressed through the real row, with the band's decisions recorded instead of performed. macOS only,
/// where the band exists.
#[cfg(target_os = "macos")]
#[gpui::test]
fn the_delete_progress_in_the_title_band_keeps_its_presses(cx: &mut TestAppContext) {
    use crate::desktop::title_band::{Decisions, PressAction, Row};
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&ended("a"), 0)], false));
    pending(&mut fake);
    test_support::click(cx, "session-header-delete");
    test_support::click(cx, "prompt-confirm");
    assert!(
        drawn(cx, "session-header-delete-progress"),
        "the premise: the progress shows"
    );
    let at = test_support::center(cx, "session-header-delete-progress");
    cx.update(|_, cx| cx.set_global(Decisions::default()));
    cx.simulate_event(gpui::MouseDownEvent {
        button: gpui::MouseButton::Left,
        position: at,
        modifiers: gpui::Modifiers::none(),
        click_count: 1,
        first_mouse: false,
    });
    cx.simulate_event(gpui::MouseMoveEvent {
        position: at + gpui::point(gpui::px(6.), gpui::px(0.)),
        pressed_button: Some(gpui::MouseButton::Left),
        modifiers: gpui::Modifiers::none(),
    });
    cx.simulate_event(gpui::MouseUpEvent {
        button: gpui::MouseButton::Left,
        position: at,
        modifiers: gpui::Modifiers::none(),
        click_count: 1,
    });
    test_support::settle(cx);
    let decided = cx.update(|_, cx| cx.default_global::<Decisions>().0.clone());
    assert_eq!(decided, [(Row::SessionTop, PressAction::None)]);
}

/// R-PWN9D: the header's Delete "asks first in the same anchored way, even for a session that has ended, with the same
/// consequence text the row's delete prompt shows", while the row deletes such a session unasked; and from the moment
/// it is committed, "the open session's header shows the same in place of its actions", which come back with a refusal.
/// Specified: on an ended session with no tabs, the header's Delete warns about background jobs and Confirm sends the Delete
/// guarded by nothing alive; while it is unanswered the header shows "Deleting…" and none of its actions; a refusal
/// brings the four actions back and the header shows the helm's words.
#[gpui::test]
fn the_headers_delete_asks_even_with_nothing_alive_and_its_progress_replaces_the_actions(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&ended("a"), 0)], false));
    pending(&mut fake);
    test_support::click(cx, "session-header-delete");
    assert!(
        drawn(cx, "prompt"),
        "the header asks where the row would not"
    );
    assert!(
        texts(cx)
            .iter()
            .any(|text| text == "Deleting can stop background jobs. Delete anyway:")
    );
    test_support::click(cx, "prompt-confirm");
    let [(id, path, _)] = &pending(&mut fake)[..] else {
        panic!("one Delete was sent");
    };
    assert_eq!(path, "/api/sessions/a?only_if_nothing_alive=true");

    assert!(drawn(cx, "session-header-delete-progress"));
    assert_eq!(
        label_of(cx, "session-header-delete-progress-a").as_deref(),
        Some("Deleting…")
    );
    for action in Action::ALL {
        assert!(
            cx.debug_bounds(action.id()).is_none(),
            "{action:?} gave way to the progress"
        );
    }
    fake.reply(*id, 409, Some(json!("the session's tabs did not close")));
    test_support::settle(cx);
    assert!(!drawn(cx, "session-header-delete-progress"));
    for action in Action::ALL {
        assert!(cx.debug_bounds(action.id()).is_some(), "{action:?} is back");
    }
    assert_eq!(
        label_of(cx, "session-header-outcome-a").as_deref(),
        Some("the session's tabs did not close")
    );
}

/// R-DEXZZ: while a session has a "pending request, another lifecycle action ... on it is refused", whichever surface
/// started it. A Stop sent from the row must leave the header's actions inert. Specified: with a Stop of the open
/// session sent from its row's menu and unanswered, the header's Restart, Replace and Delete each open nothing and send
/// nothing.
#[gpui::test]
fn a_request_from_the_row_leaves_the_headers_actions_unavailable(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&idle("a"), 0)], false));
    pending(&mut fake);
    test_support::click(cx, "session-menu-a");
    test_support::click(cx, "session-menu-stop");
    test_support::settle(cx);
    assert_eq!(
        pending(&mut fake).len(),
        1,
        "the premise: a's Stop is in flight"
    );
    for action in [Action::Restart, Action::Replace, Action::Delete] {
        test_support::click(cx, action.id());
        assert!(!any_layer(cx), "{action:?} asks nothing");
    }
    assert!(
        fake.commands().iter().all(|command| !is_lifecycle(command)),
        "nothing more was sent"
    );
}

/// Whether the control drawn under `id` in a fresh frame takes clicks: a disabled header button draws no click
/// listener. Fails if nothing was drawn under `id`.
fn takes_clicks(cx: &mut VisualTestContext, id: &str) -> bool {
    frame(cx)
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .map(|node| node.flags.click)
        .unwrap_or_else(|| panic!("{id} was not drawn"))
}

/// The old `sidebar.spec.ts` "a pending header Restart survives switching and permits another session's Stop"
/// (reference commit `24bc0580`): a Restart waits on its own session's key, so opening another session must neither
/// drop it nor hold that session back, and coming back must find it still refusing a second lifecycle action (R-DEXZZ:
/// "Each session excludes its own competing actions"). The fake answers in order, so what is sent behind the waiting
/// Restart is read now and answered after it. The reattach after a Restart is `session_pane/tests.rs`
/// `a_restart_reattaches_without_a_card_or_a_red_band`'s.
///
/// Specified: with an idle a open, its header's Restart is sent and left unanswered; with b opened, b's header Stop
/// takes clicks and sends b's Stop at once (b has no tabs, so nothing asks); with a opened again, its header's Restart
/// and Stop take no clicks, and a click on each asks and sends nothing; once the Restart is answered, both take clicks
/// again, and the Restart was sent once in all.
#[gpui::test]
fn a_pending_restart_survives_opening_another_session_and_leaves_its_stop_alone(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_main(
        cx,
        snapshot_of(vec![entry(&idle("a"), 0), entry(&session("b"), 0)], false),
    );
    pending(&mut fake);
    test_support::click(cx, "session-header-restart");
    let (restart, _) =
        test_support::one_command(&mut fake, Method::Post, "/api/sessions/a/restart");
    // Everything sent behind the Restart, in order, to answer once the Restart is answered.
    let mut behind: Vec<FakeCommand> = Vec::new();

    test_support::click(cx, "session-row-b");
    assert_eq!(selected(cx).as_deref(), Some("b"), "the premise: b is open");
    behind.extend(fake.commands());
    assert!(
        takes_clicks(cx, "session-header-stop"),
        "b's Stop is available"
    );
    test_support::click(cx, "session-header-stop");
    test_support::click(cx, "prompt-confirm");
    let sent_now = fake.commands();
    let stops: Vec<(String, Value)> = sent_now
        .iter()
        .filter(|command| is_lifecycle(command))
        .map(|command| {
            (
                command.path.clone(),
                command.body.clone().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        stops,
        [stop("b", true, false)],
        "b's Stop went out with a's Restart still pending"
    );
    behind.extend(sent_now);

    test_support::click(cx, "session-row-a");
    assert_eq!(
        selected(cx).as_deref(),
        Some("a"),
        "the premise: a is open again"
    );
    behind.extend(fake.commands());
    for action in [Action::Restart, Action::Stop] {
        assert!(
            !takes_clicks(cx, action.id()),
            "{action:?} is unavailable while the Restart is out"
        );
        test_support::click(cx, action.id());
        assert!(!any_layer(cx), "{action:?} asks nothing");
    }
    let late = fake.commands();
    assert!(
        late.iter().all(|command| !is_lifecycle(command)),
        "nothing more was sent: {late:?}"
    );
    behind.extend(late);
    let lifecycle: Vec<&str> = behind
        .iter()
        .filter(|command| is_lifecycle(command))
        .map(|command| command.path.as_str())
        .collect();
    assert_eq!(
        lifecycle,
        ["/api/sessions/b/stop"],
        "no second Restart behind the first"
    );

    fake.reply(restart, 200, Some(json!({})));
    for command in behind {
        let body = is_lifecycle(&command).then(|| json!({}));
        fake.reply(command.id, 200, body);
    }
    test_support::settle(cx);
    for action in [Action::Restart, Action::Stop] {
        assert!(
            takes_clicks(cx, action.id()),
            "{action:?} is available once the Restart is answered"
        );
    }
    assert!(
        fake.commands()
            .iter()
            .all(|command| !command.path.ends_with("/restart")),
        "one Restart in all"
    );
}

/// Restart and Replace start sessions, so they are launches, and R-0762X says "Launches and changes to the
/// host registry still exclude each other": a launch that picked its host while the registry was changing could aim at
/// an entry the change is about to rewrite. The migration's orchestrator decided on 2026-11-15 that they wait for a
/// host change as the launcher's Launch does, giving its reason; this pins both surfaces that offer them, which a later
/// change could otherwise leave out of the exclusion one at a time.
/// Specified: with Add host's probe in flight, the header's Restart and Replace and the row menu's Replace each have
/// "Wait for the host change to finish" as their hover help, a click on each opens nothing, and nothing is sent; once
/// the probe is answered, the header's Replace has its own help again, its Restart sends the idle session's Restart,
/// and the menu's Replace asks and sends its Replace.
#[gpui::test]
fn restart_and_replace_wait_for_a_host_change(cx: &mut TestAppContext) {
    const WAIT: &str = "Wait for the host change to finish";
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&idle("a"), 0)], false));
    pending(&mut fake);
    let probe = probe_alone(&mut fake, cx);

    for button in ["session-header-restart", "session-header-replace"] {
        assert_eq!(hover(cx, button).as_deref(), Some(WAIT), "{button}");
        test_support::click(cx, button);
        assert!(!any_layer(cx), "{button} asks nothing");
    }
    test_support::click(cx, "session-menu-a");
    assert_eq!(hover(cx, "session-menu-replace").as_deref(), Some(WAIT));
    test_support::click(cx, "session-menu-replace");
    // What tells an unavailable item from an enabled one that asked nothing: the enabled one closes the menu.
    assert!(
        drawn(cx, "session-menu"),
        "the unavailable Replace ignored the click; the menu is still open"
    );
    assert!(!drawn(cx, "prompt"), "the menu's Replace asks nothing");
    test_support::keys(cx, "escape");
    let meanwhile = fake.commands();
    assert!(
        meanwhile.iter().all(|command| !is_lifecycle(command)),
        "nothing was sent during the probe"
    );

    // The probe is unordered, so it can be answered while the rest is still out; the rest is answered in the order
    // sent.
    fake.reply(probe, 200, Some(json!({})));
    for command in meanwhile {
        fake.reply(command.id, 200, None);
    }
    test_support::settle(cx);
    assert!(
        !cx.update(|_, cx| crate::hosts::host_change_in_flight(cx)),
        "the premise: the host change is over"
    );
    // Off the buttons and back, so the tooltip is shown afresh with the help drawn now.
    let away = test_support::center(cx, TABS_SLOT);
    cx.simulate_mouse_move(away, None, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(
        hover(cx, "session-header-replace").as_deref(),
        Some(
            crate::session_list::menu_tests::with_cleanup_warning(
                "Swap this session for a fresh conversation with the same settings"
            )
            .as_str()
        )
    );
    test_support::click(cx, "session-header-restart");
    assert!(!any_layer(cx), "the idle agent restarts unasked");
    assert_eq!(answered(&mut fake), [restart("a", false)]);
    test_support::click(cx, "session-menu-a");
    test_support::click(cx, "session-menu-replace");
    assert!(drawn(cx, "prompt"), "the menu's Replace asks");
    test_support::click(cx, "prompt-confirm");
    assert_eq!(answered(&mut fake), [replace("a", DeleteGuard::NoTabs)]);
}

/// Start Add host's probe with nothing else outstanding, and return its envelope id, to answer it by. The probe is
/// unordered, so the test may answer it at any time.
fn probe_alone(fake: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    let path = start_host_change(cx, HostChange::Probe);
    let sent = fake.commands();
    let [probe] = &sent[..] else {
        panic!(
            "the premise: only the probe went out, not {} commands",
            sent.len()
        );
    };
    assert_eq!(probe.path, path, "the premise: the probe is in flight");
    probe.id
}

/// A host change can finish without a session push. Enter on a busy Replace cannot run just because the next frame
/// enables it. The new availability has to be visible too.
#[gpui::test]
fn a_newly_available_replace_waits_for_presentation(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], true));
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    pending(&mut fake);
    let probe = probe_alone(&mut fake, cx);
    let button = "session-header-replace";
    test_support::click(cx, button);
    assert_eq!(focused_id(cx).as_deref(), Some(button));
    assert!(cx.update(|_, cx| crate::hosts::host_change_in_flight(cx)));
    assert!(pending(&mut fake).is_empty(), "Replace is busy");

    fake.reply(probe, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(!cx.update(|_, cx| crate::hosts::host_change_in_flight(cx)));
    cx.simulate_keystrokes("enter");
    assert!(
        pending(&mut fake).is_empty(),
        "ready Replace is not shown yet"
    );

    test_support::keys(cx, "enter");
    assert_eq!(answered(&mut fake), [replace("a", DeleteGuard::NoTabs)]);
}

/// R-0GZCQ: "Every failed operation surfaces a concrete, actionable error", and no dialog
/// may close as though it succeeded. A question that opened before a host change and is confirmed during one cannot
/// send its launch (Restart and Replace wait for host changes), so the refusal must show where the session's refusals
/// do; before this, the question closed and nothing said why. The inline YOLO question makes this easy to reach, since
/// it stays open while the user goes on to Add host. Specified: with a working session's Restart question open, a
/// probe started and the question confirmed, nothing is sent and the header and the row say "Restart: Wait for the
/// host change to finish"; once the probe is answered, the same with Replace's question and a second probe says
/// "Replace: Wait for the host change to finish".
#[gpui::test]
fn a_question_confirmed_during_a_host_change_says_why(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], false));
    pending(&mut fake);
    for (button, said) in [
        (
            "session-header-restart",
            "Restart: Wait for the host change to finish",
        ),
        (
            "session-header-replace",
            "Replace: Wait for the host change to finish",
        ),
    ] {
        test_support::click(cx, button);
        assert!(drawn(cx, "prompt"), "the premise: {button} asks");
        let probe = probe_alone(&mut fake, cx);
        assert!(drawn(cx, "prompt"), "the premise: the question stays open");
        test_support::click(cx, "prompt-confirm");
        let meanwhile = fake.commands();
        assert!(
            meanwhile.iter().all(|command| !is_lifecycle(command)),
            "{button}: nothing was sent"
        );
        for line in ["session-header-outcome-a", "session-outcome-a"] {
            assert_eq!(label_of(cx, line).as_deref(), Some(said), "{line}");
        }
        fake.reply(probe, 200, Some(json!({})));
        for command in meanwhile {
            fake.reply(command.id, 200, None);
        }
        test_support::settle(cx);
    }
}

/// While a host change is in flight only the launches wait: Stop and Delete start nothing, and a Restart that cannot
/// resume would stay unavailable after the change, so its own reason is the one worth reading. A wider wait would block
/// ending a runaway agent for the length of a probe, or hide why Restart never becomes available. Specified: with a
/// probe in flight on a running session with one tab whose conversation was not captured, Stop's and Delete's help are
/// their own, Restart's is its "Restart unavailable" reason, and Stop and Delete still ask their questions (the tab is
/// what makes Stop ask, so that asking is what shows it was not refused).
#[gpui::test]
fn only_the_launches_wait_for_a_host_change(cx: &mut TestAppContext) {
    let row = offering(&session("a"), 1, "not_captured", "codex");
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![row], false));
    pending(&mut fake);
    let _probe = probe_alone(&mut fake, cx);
    assert_eq!(hover(cx, "session-header-stop").as_deref(), Some(STOP_HELP));
    assert_eq!(
        hover(cx, "session-header-delete"),
        Some(format!(
            "Delete this session (asks to confirm) ({DELETE_SESSION_SHORTCUT_NAME})\n\nThis action can stop background jobs even after the agent or shell exits."
        ))
    );
    let restart = hover(cx, "session-header-restart").unwrap_or_default();
    assert!(
        restart.starts_with("Restart unavailable — "),
        "Restart keeps its own reason: {restart}"
    );
    for button in ["session-header-stop", "session-header-delete"] {
        test_support::click(cx, button);
        assert!(drawn(cx, "prompt"), "{button} asks during the probe");
        test_support::keys(cx, "escape");
    }
}

/// The one-second clock keeps the app waking every second, so the waiting lines must let go of it once nothing counts;
/// a clock kept after its request settled would wake the app every second for the rest of the session. Specified: an
/// idle session's Restart sent and unanswered keeps one clock and no one-second clock before two seconds, takes it at
/// two seconds, and a second after the reply keeps neither.
#[gpui::test]
fn the_one_second_clock_goes_with_the_last_line(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&idle("a"), 0)], false));
    pending(&mut fake);
    test_support::click(cx, "session-header-restart");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Restart was sent");
    };
    let kept = |cx: &mut VisualTestContext| cx.update(|_, cx| outcome::kept(cx));
    assert_eq!(kept(cx), Some((false, 1)), "counting nothing yet");
    test_support::advance(cx, PROGRESS_SHOWS_AFTER);
    assert_eq!(kept(cx), Some((true, 1)), "counting from two seconds");
    fake.reply(id, 200, Some(json!({})));
    test_support::settle(cx);
    test_support::advance(cx, Duration::from_secs(1));
    assert_eq!(kept(cx), Some((false, 0)), "nothing kept once it settled");
}

/// The old `session-view-claims.spec.ts`: an agent or the command line deleting the open session while its header
/// Restart question is open, or while its Restart runs, must leave navigation working, and must not leave the next
/// session's header unavailable because of the gone session's question or request. Specified: with a's Restart question
/// open, a complete listing pushed without a closes the question and opens b, whose header's Replace then asks; and
/// with b's Restart sent and unanswered, a complete listing without b opens c, whose header's Replace asks too, while
/// b's Restart is still in flight.
#[gpui::test]
fn a_session_deleted_elsewhere_leaves_the_next_sessions_header_usable(cx: &mut TestAppContext) {
    let rows = vec![
        entry(&session("a"), 0),
        entry(&idle("b"), 0),
        // Created before b, so that b is the newest once a goes (no visit names either).
        entry(&session("c").created(50), 0),
    ];
    let (mut fake, cx) = open_main(cx, snapshot_of(rows, false));
    pending(&mut fake);
    test_support::click(cx, "session-header-restart");
    assert!(
        drawn(cx, "prompt"),
        "the premise: a's Restart question is open"
    );
    fake.push(change(listing_meta(&["b", "c"], 2, false), &[], &["a"]));
    test_support::settle(cx);
    assert!(!any_layer(cx), "the question went with its session");
    assert_eq!(selected(cx).as_deref(), Some("b"));
    pending(&mut fake);
    test_support::click(cx, "session-header-replace");
    assert!(drawn(cx, "prompt"), "b's header asks");
    test_support::click(cx, "prompt-cancel");

    test_support::click(cx, "session-header-restart");
    let [(id, path, _)] = &pending(&mut fake)[..] else {
        panic!("b's Restart was sent");
    };
    assert_eq!(path, "/api/sessions/b/restart");
    fake.push(change(listing_meta(&["c"], 1, false), &[], &["b"]));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("c"));
    test_support::click(cx, "session-header-replace");
    assert!(
        drawn(cx, "prompt"),
        "c's header asks while b's Restart runs"
    );
    test_support::click(cx, "prompt-cancel");
    fake.reply(*id, 200, Some(json!({})));
    test_support::settle(cx);
}

/// An automatic selection change has no pointer press to dismiss a question. The new session's action must not
/// inherit an anchor for a question whose answer still targets the original session.
#[gpui::test]
fn an_open_header_question_does_not_follow_automatic_selection(cx: &mut TestAppContext) {
    let rows = vec![entry(&session("a"), 0), entry(&session("b"), 0)];
    let (mut fake, cx) = open_main(cx, snapshot_of(rows, false));
    pending(&mut fake);
    assert_eq!(selected(cx).as_deref(), Some("a"));
    test_support::click(cx, "session-header-restart");
    assert!(drawn(cx, "prompt"), "a has an unanswered Restart question");

    cx.update(|_, cx| crate::session_list::selection::open_automatically("b", cx));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("b"));
    assert!(
        drawn(cx, "session-header-restart"),
        "b has its own Restart control"
    );
    assert!(!any_layer(cx), "the question belonged to a's header");
    assert!(
        pending(&mut fake).is_empty(),
        "no lifecycle request was sent"
    );
}

// ---- Focus ---------------------------------------------------------------------------------------------------------

/// R-M8STH, R-DK175: "Escape cancels the session header's Stop, Restart, Replace or Delete question and returns focus
/// to the terminal", while any other close returns focus: "Where focus was before it opened and the button that opened
/// it are the same control, focus returns there." The click rule is Linux's, so a click on a header button focuses it
/// and the question's opener is that button, which is that settled case. Specified: Replace asked by a click and
/// answered Cancel leaves focus on the Replace button; asked again and dismissed with Escape, focus is on the terminal
/// and nothing was sent.
#[gpui::test]
fn escape_returns_to_the_terminal_and_cancel_to_the_button(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], false));
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    pending(&mut fake);
    test_support::click(cx, "session-header-replace");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-confirm"),
        "the premise: the question has focus"
    );
    test_support::click(cx, "prompt-cancel");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-header-replace"),
        "Cancel returns to the button"
    );

    test_support::click(cx, "session-header-replace");
    assert!(drawn(cx, "prompt"), "the premise: asked again");
    test_support::keys(cx, "escape");
    assert!(!any_layer(cx));
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("terminal-grid"),
        "Escape returns to the terminal"
    );
    assert_eq!(pending(&mut fake), []);
}

/// The header has its own fallback when the opener has no anchor. Both Stop choices and both questions that wait
/// for an activity read must stay open on a local refusal. Cancel and Escape retain their different destinations.
#[gpui::test]
fn header_answers_without_an_anchor_keep_the_refusal(cx: &mut TestAppContext) {
    use crate::operations::{OpKey, Work};
    use crate::session_list::environment_tests::{
        Provider, connected, environment_host, listing, one, refuse_centered_answer, registry,
        retry_centered_answer,
    };

    let (mut fake, _connection) = started(cx);
    let mut state = crate::session_list::menu_tests::snapshot(&[(session("a"), 0)], false);
    state.push(registry(&environment_host(
        Provider::Container,
        connected(),
    )));
    fake.connect(state);
    cx.run_until_parked();
    let (main, cx) = test_support::open_view(cx, MainView::new);
    let pane = cx.update(|_, cx| main.read(cx).session_pane().clone());
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    pending(&mut fake);
    let pressed = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| pane.update(cx, |pane, cx| pane.header.open_question(window, cx)))
    };

    // Plain Stop asks synchronously. Drop the header's anchors between presentation and dispatch, leaving
    // the button's actual listener and its displayed session snapshot in place.
    for (answer, action, dismiss, returns_to) in [
        ("prompt-confirm", "Stop", "enter", "session-header-stop"),
        (
            "prompt-alternative-0",
            "Stop and suspend",
            "escape",
            "terminal-grid",
        ),
    ] {
        test_support::show_next_frame(cx);
        let at = test_support::center(cx, "session-header-stop");
        cx.update(|window, cx| {
            pane.update(cx, |pane, _| pane.header = Default::default());
            test_support::click_before_redraw(at, window, cx);
        });
        test_support::settle(cx);
        assert_eq!(pressed(cx), Some(Control::Action(Action::Stop)));
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
        refuse_centered_answer(&mut fake, cx, "a", answer, action);
        cx.simulate_keystrokes(dismiss);
        test_support::settle(cx);
        assert_eq!(pressed(cx), None);
        assert_eq!(focused_id(cx).as_deref(), Some(returns_to));
        assert!(crate::session_list::environment_tests::pending(&mut fake).is_empty());
    }

    // A pending Delete replaces the buttons with progress, so the activity read's reply really has no anchor.
    // End that hold before testing a separate operation taking the session key while the question is up.
    for (button, control, action, path, body) in [
        (
            "session-header-environment",
            Control::Environment,
            "Suspend",
            "/api/hosts/2/suspend",
            Value::Null,
        ),
        (
            "session-header-stop",
            Control::Action(Action::Stop),
            "Stop and suspend",
            "/api/sessions/a/stop-and-suspend",
            json!({"refuse_if_tabs_open": true, "refuse_if_agent_running": false, "refuse_if_working": false}),
        ),
    ] {
        let mut app = cx.new_app();
        let (mut fake, _connection) = started(&mut app);
        let mut state = crate::session_list::menu_tests::snapshot(&[(session("a"), 0)], false);
        state.push(registry(&environment_host(Provider::Sandbox, connected())));
        fake.connect(state);
        app.run_until_parked();
        let (main, cx) = test_support::open_view(&mut app, MainView::new);
        let pane = cx.update(|_, cx| main.read(cx).session_pane().clone());
        test_support::click(cx, button);
        let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
        let ops = cx.update(|_, cx| crate::session::current_operations(cx).unwrap());
        let key = OpKey::session("a");
        cx.update(|_, cx| {
            ops.update(cx, |ops, cx| {
                ops.hold(&key, Work::EnvironmentDelete, cx).unwrap()
            })
        });
        test_support::settle(cx);
        assert!(!drawn(cx, button));
        fake.reply(read, 200, Some(listing(&[session("a")], false)));
        test_support::settle(cx);
        assert_eq!(
            cx.update(
                |window, cx| pane.update(cx, |pane, cx| pane.header.open_question(window, cx))
            ),
            Some(control)
        );
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        cx.update(|_, cx| ops.update(cx, |ops, cx| ops.release(&key, cx)));
        refuse_centered_answer(&mut fake, cx, "a", "prompt-confirm", action);
        retry_centered_answer(&mut fake, cx, "a", "prompt-confirm", path, body);
    }
}

/// A press on the expanded anchor is inert even if Escape dismisses its question
/// and the button becomes available again before release.
#[gpui::test]
fn holding_replace_during_escape_cannot_reopen_its_question(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], false));
    test_support::click(cx, "session-header-replace");
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, "session-header-replace");
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::none());
    test_support::show_next_frame(cx);
    assert!(drawn(cx, "prompt-confirm"));
    test_support::keys(cx, "escape");
    test_support::show_next_frame(cx);
    assert!(!drawn(cx, "prompt"));
    assert!(test_support::bounds(cx, "session-header-replace").contains(&at));
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::none());
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert!(pending(&mut fake).is_empty());
}

/// Pressing Delete dismisses Replace's question on mouse-down. Showing that dismissal
/// before release must not cost a second click when Delete's own offer stayed the same.
#[gpui::test]
fn dismissing_replace_on_mouse_down_still_lets_delete_ask(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], false));
    test_support::click(cx, "session-header-replace");
    test_support::show_next_frame(cx);
    assert!(drawn(cx, "prompt-confirm"));
    let at = test_support::center(cx, "session-header-delete");
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::none());
    test_support::show_next_frame(cx);
    assert!(!drawn(cx, "prompt"));
    assert!(test_support::bounds(cx, "session-header-delete").contains(&at));
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::none());
    test_support::settle(cx);
    assert!(pending(&mut fake).is_empty());
    assert!(drawn(cx, "prompt-confirm"));
}

/// The open question's button reads as pressed and does not answer or reopen it on a second click, as the row's menu
/// button is inert while its question is open: a second click must not stack a second question or answer the first.
/// GPUI's driver record does not carry the expanded state, so "pressed" is read where the button takes it from, the
/// question the header records as open. Specified: with the header's Replace question open, the header says Replace's
/// question is the open one; a click on the Replace button leaves the one question open and sends nothing; once it is
/// answered Cancel, no button reads as pressed.
#[gpui::test]
fn the_button_of_an_open_question_is_pressed_and_inert(cx: &mut TestAppContext) {
    let (mut fake, _connection) = started(cx);
    fake.connect(snapshot_of(vec![entry(&session("a"), 0)], false));
    cx.run_until_parked();
    let (main, cx) = test_support::open_view(cx, MainView::new);
    let pane = cx.update(|_, cx| main.read(cx).session_pane().clone());
    let pressed = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| pane.update(cx, |pane, cx| pane.header.open_question(window, cx)))
    };
    pending(&mut fake);
    test_support::click(cx, "session-header-replace");
    let questions = |cx: &mut VisualTestContext| {
        frame(cx)
            .iter()
            .filter(|node| node.element_id.as_deref() == Some("prompt"))
            .count()
    };
    assert_eq!(questions(cx), 1, "the premise: one question");
    assert_eq!(
        pressed(cx),
        Some(Control::Action(Action::Replace)),
        "Replace reads as pressed"
    );
    test_support::click(cx, "session-header-replace");
    assert_eq!(questions(cx), 1, "still one question");
    assert_eq!(pending(&mut fake), []);
    test_support::click(cx, "prompt-cancel");
    assert_eq!(
        pressed(cx),
        None,
        "nothing reads as pressed once it is answered"
    );
}

/// R-X3S14: the Delete shortcut "invokes the open session's header Delete action with its ordinary confirmation", and
/// R-PWN9D's header Delete "asks first in the same anchored way, even for a session that has ended". The row's Delete
/// goes ahead unasked on a session with nothing alive, so this is where the two differ. Specified: on an ended session
/// with no tabs, the chord asks the Delete question below the header's Delete with a background job warning;
/// Enter sends the Delete guarded by nothing alive.
#[gpui::test]
fn the_delete_shortcut_asks_the_headers_question_even_with_nothing_alive(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&ended("a"), 0)], false));
    pending(&mut fake);
    test_support::keys(cx, DELETE_SESSION_CHORD);
    assert!(drawn(cx, "prompt"), "the shortcut asks");
    let button = test_support::bounds(cx, "session-header-delete");
    let question = test_support::bounds(cx, "prompt");
    assert!(
        question.top() >= button.bottom(),
        "asked below the header's Delete"
    );
    assert!(
        texts(cx)
            .iter()
            .any(|text| text == "Deleting can stop background jobs. Delete anyway:")
    );
    assert_eq!(pending(&mut fake), [], "nothing sent before the answer");
    test_support::keys(cx, "enter");
    let [(_, path, _)] = &pending(&mut fake)[..] else {
        panic!("one Delete was sent");
    };
    assert_eq!(path, "/api/sessions/a?only_if_nothing_alive=true");
}

/// The header button disappears during Delete. Its follow-up still has to reach the user, centered and on
/// Cancel, whether the first question was answered or skipped. The shortcut has exactly the same contract.
#[gpui::test]
fn the_header_and_shortcut_never_skip_a_delete_warning(cx: &mut TestAppContext) {
    use crate::operations::HelmMarker::{DeleteConfirmForce, DeleteConfirmUnconditional};

    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], false));
    pending(&mut fake);
    for skip in [false, true] {
        push_skip(&mut fake, &["a"], skip, cx);
        for shortcut in [false, true] {
            for marker in [DeleteConfirmForce, DeleteConfirmUnconditional] {
                if shortcut {
                    test_support::keys(cx, DELETE_SESSION_CHORD);
                } else {
                    test_support::click(cx, "session-header-delete");
                }
                assert_eq!(drawn(cx, "prompt"), !skip);
                if !skip {
                    test_support::click(cx, "prompt-confirm");
                }
                let [(id, path, _)] = &pending(&mut fake)[..] else {
                    panic!("expected a single Delete");
                };
                assert_eq!(path, "/api/sessions/a?refuse_if_tabs_open=true");
                assert!(drawn(cx, "session-header-delete-progress"));
                assert!(!drawn(cx, "session-header-delete"));
                let before = test_support::focused_handle(cx);
                fake.reply_marked(*id, 409, vec![marker], Some(json!("refused")));
                test_support::settle(cx);
                assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
                let words = texts(cx);
                assert!(
                    words.iter().any(|text| text == "Delete session"),
                    "the centered dialog has a title"
                );
                let risk = if marker == DeleteConfirmForce {
                    "untracked shell"
                } else {
                    "can't verify"
                };
                assert!(words.iter().any(|text| text.contains(risk)), "{words:?}");
                assert_eq!(
                    label_of(cx, "session-header-outcome-a").as_deref(),
                    Some("refused")
                );
                if shortcut {
                    test_support::keys(cx, "escape");
                    assert_eq!(focused_id(cx).as_deref(), Some("terminal-grid"));
                } else {
                    test_support::click(cx, "prompt-cancel");
                    assert!(test_support::focused(cx, &before));
                }
                assert!(!any_layer(cx));
                assert_eq!(pending(&mut fake), []);
            }
        }
    }
}

/// A Replace may already have created a new session. A Delete marker must never offer to remove its source.
#[gpui::test]
fn a_refused_replace_never_offers_a_delete_override(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_from_the_header(cx);
    fake.reply_marked(
        id,
        409,
        vec![crate::operations::HelmMarker::DeleteConfirmForce],
        Some(json!("source remains")),
    );
    test_support::settle(cx);
    assert!(!any_layer(cx));
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Replace: source remains")
    );
    assert_eq!(pending(&mut fake), []);
}

// ---- Clone, and the split buttons' carets ---------------------------------------------------------------------------

/// Restart's caret's id.
const RESTART_CARET: &str = "session-header-restart-options";
/// Replace's caret's id.
const REPLACE_CARET: &str = "session-header-replace-options";
/// Both carets, in the row's order.
const CARETS: [&str; 2] = [RESTART_CARET, REPLACE_CARET];

/// The accessible name of the launcher's main action, which says what a press does (Launch, Replace, Restart or "Stop
/// and restart", then the target): how these tests tell Clone, Replace with and Restart with apart.
fn launch_action(cx: &mut VisualTestContext) -> String {
    label_of(cx, "launcher-launch").expect("the launcher is drawn")
}

/// R-81NFE: the right of the top row is "Stop, Restart ▾, Replace ▾, Clone and Delete", the two
/// split buttons each a main part and a caret. The caret is a control of its own, so it needs a name that says whose
/// options it opens, and every control has hover help (the old caret's and the old header Clone's tooltips, pinned).
/// Specified: Stop, Restart, Restart's caret, Replace, Replace's caret, Clone and Delete are drawn left to right; each
/// caret starts one pixel after its main part and has the same height. The carets are named "Restart options" and "Replace
/// options" and Clone "Clone", which is painted; the carets' and Clone's hover help.
#[gpui::test]
fn clone_and_the_split_carets_sit_in_the_old_order_with_the_old_words(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], false));
    pending(&mut fake);
    let nodes = frame(cx);
    let at = |id: &str| {
        nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("{id} was drawn"))
            .clone()
    };
    let order = [
        Action::Stop.id(),
        Action::Restart.id(),
        RESTART_CARET,
        Action::Replace.id(),
        REPLACE_CARET,
        Action::Clone.id(),
        Action::Delete.id(),
    ];
    let lefts: Vec<f32> = order
        .iter()
        .map(|id| f32::from(at(id).bounds.origin.x))
        .collect();
    assert!(
        lefts.windows(2).all(|pair| pair[0] < pair[1]),
        "left to right: {lefts:?}"
    );
    for (main, caret) in [
        (Action::Restart.id(), RESTART_CARET),
        (Action::Replace.id(), REPLACE_CARET),
    ] {
        let (main, caret) = (at(main).bounds, at(caret).bounds);
        assert_eq!(
            caret.left() - main.right(),
            px(1.),
            "one-pixel split gap between {main:?} and {caret:?}"
        );
        assert_eq!(caret.size.height, main.size.height, "one height");
    }
    assert_eq!(at(RESTART_CARET).label.as_deref(), Some("Restart options"));
    assert_eq!(at(REPLACE_CARET).label.as_deref(), Some("Replace options"));
    assert_eq!(at(Action::Clone.id()).label.as_deref(), Some("Clone"));
    assert!(painted(&nodes).iter().any(|text| text == "Clone"));
    assert_eq!(
        hover(cx, RESTART_CARET).as_deref(),
        Some("Restart options: use the current settings or edit them first")
    );
    assert_eq!(
        hover(cx, REPLACE_CARET).as_deref(),
        Some("Replace options: use the current settings or edit them first")
    );
    assert_eq!(
        hover(cx, "session-header-clone").as_deref(),
        Some("Open the session launcher with these settings (keeps this session running)")
    );
}

/// R-TB8SP: "Split menus follow the app's shared keyboard rules: ... arrows and Home/End move between choices ...
/// Escape or Tab closes the menu and returns focus to where it was before the menu opened (R-DK175), to the caret only
/// if it held focus then", and the old caret opened its menu with Down and Up. Tab closing the menu is these menus' own
/// rule (every other menu keeps Tab inside), so the next Tab goes on from wherever focus went back to, as if the menu
/// had never opened. Specified: under the macOS click rule, where the click that opens the menu never focuses the
/// caret, Escape and then Tab each close a menu opened by a click on Restart's caret with focus back where it was
/// before the click, never on the caret. Then under the Linux click rule: a click on Restart's caret opens the menu
/// below it with focus on Restart, its header saying "Resume a conversation in this session", its choices named
/// "Restart" and "Restart with…"; Down, Down, Up, Home and End move focus to the variant, the plain choice, the
/// variant, the plain choice and the variant; Escape closes it with focus on the caret; Up on the closed caret opens it
/// on the variant; Tab closes it with focus on the caret, and a second Tab moves to Replace; Shift+Tab comes back to
/// the caret, Enter opens the menu on Restart, and Shift+Tab closes it with focus on the caret again. Nothing is sent
/// throughout.
#[gpui::test]
fn a_caret_menu_walks_its_choices_and_escape_or_tab_returns_to_the_caret(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], false));
    pending(&mut fake);
    let plain = "session-header-restart-options-plain";
    let with = "session-header-restart-options-with";

    // The macOS rule first: the click opens the menu without focusing the caret, so closing it goes back to whatever
    // held focus before the click.
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    for close in ["escape", "tab"] {
        let before = focused_id(cx);
        assert_ne!(
            before.as_deref(),
            Some(RESTART_CARET),
            "the premise: focus is off the caret"
        );
        test_support::click(cx, RESTART_CARET);
        assert_eq!(
            focused_id(cx).as_deref(),
            Some(plain),
            "the premise: the menu opened ({close})"
        );
        test_support::keys(cx, close);
        assert!(!any_layer(cx), "{close} closed the menu");
        assert_eq!(focused_id(cx), before, "{close} under the macOS rule");
    }

    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    test_support::click(cx, RESTART_CARET);
    let caret = test_support::bounds(cx, RESTART_CARET);
    let menu = test_support::bounds(cx, "session-header-restart-options-menu");
    assert!(
        menu.top() >= caret.bottom(),
        "{menu:?} hangs under {caret:?}"
    );
    assert_eq!(focused_id(cx).as_deref(), Some(plain));
    assert_eq!(label_of(cx, plain).as_deref(), Some("Restart"));
    assert_eq!(label_of(cx, with).as_deref(), Some("Restart with…"));
    assert!(
        texts(cx)
            .iter()
            .any(|text| text == "Resume a conversation in this session")
    );
    for (key, target) in [
        ("down", with),
        ("down", plain),
        ("up", with),
        ("home", plain),
        ("end", with),
    ] {
        test_support::keys(cx, key);
        assert_eq!(focused_id(cx).as_deref(), Some(target), "after {key}");
    }
    test_support::keys(cx, "escape");
    assert!(!any_layer(cx));
    assert_eq!(focused_id(cx).as_deref(), Some(RESTART_CARET), "Escape");

    test_support::keys(cx, "up");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(with),
        "Up opens on the variant"
    );
    test_support::keys(cx, "tab");
    assert!(!any_layer(cx), "Tab closed the menu");
    assert_eq!(focused_id(cx).as_deref(), Some(RESTART_CARET), "Tab");
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("session-header-replace"));

    test_support::keys(cx, "shift-tab");
    assert_eq!(focused_id(cx).as_deref(), Some(RESTART_CARET));
    test_support::keys(cx, "enter");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(plain),
        "Enter opens on Restart"
    );
    test_support::keys(cx, "shift-tab");
    assert!(!any_layer(cx));
    assert_eq!(focused_id(cx).as_deref(), Some(RESTART_CARET), "Shift+Tab");
    assert_eq!(pending(&mut fake), []);
}

/// R-9GM3R: "A dropdown or context menu has one highlight, set by whichever moved last (pointer or keys), and Enter
/// acts on it." The old `menu-highlight.spec.ts` pinned it for the split menus ("restart and replace menus keep one
/// highlight and Enter uses the hovered choice", reference commit `24bc0580`): with two choices the arrows wrap at once
/// while the pointer rests on the variant, which is where a hover fill of its own once lit a second item. Restart's
/// menu stands for Replace's, which is the same menu type. The fill is read from the painted frame ([`lit`]), so a
/// second fill fails even when focus is right.
///
/// Specified, on a running session under the Linux click rule: a click on Restart's caret opens its menu on Restart,
/// the only choice filled; the pointer entering Restart with… moves focus and the fill there; with the pointer resting
/// on it, Down, Up and Up move focus to Restart, Restart with… and Restart, the focused one alone filled each time; the
/// pointer leaving the menu moves nothing, and coming back onto Restart with… moves focus there; Enter then opens the
/// launcher in restart mode (its action starting "Stop and restart"), never Restart's question. Nothing is sent.
#[gpui::test]
fn a_caret_menus_pointer_and_arrows_move_one_fill_and_enter_runs_the_hovered_choice(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], false));
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    pending(&mut fake);
    let menu = "session-header-restart-options-menu";
    let plain = "session-header-restart-options-plain";
    let with = "session-header-restart-options-with";

    test_support::click(cx, RESTART_CARET);
    assert_eq!(focused_id(cx).as_deref(), Some(plain), "the premise");
    assert_eq!(lit(cx, menu), [plain]);
    let on_with = test_support::center(cx, with);
    cx.simulate_mouse_move(on_with, None, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some(with));
    assert_eq!(lit(cx, menu), [with]);
    for (key, target) in [("down", plain), ("up", with), ("up", plain)] {
        test_support::keys(cx, key);
        assert_eq!(focused_id(cx).as_deref(), Some(target), "after {key}");
        assert_eq!(lit(cx, menu), [target], "after {key}");
    }

    // Left of the menu, level with the variant: over the terminal, which shows no help.
    let bounds = test_support::bounds(cx, menu);
    let away = point(bounds.left() - px(40.), on_with.y);
    assert!(!bounds.contains(&away), "the premise: outside the menu");
    cx.simulate_mouse_move(away, None, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(plain),
        "leaving moved nothing"
    );
    assert_eq!(lit(cx, menu), [plain], "leaving left the fill where it was");
    cx.simulate_mouse_move(on_with, None, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some(with));

    test_support::show_next_frame(cx);
    test_support::keys(cx, "enter");
    assert!(launcher_drawn(cx), "Enter ran the hovered choice");
    assert!(!drawn(cx, menu), "and closed the menu");
    assert!(!drawn(cx, "prompt"), "not Restart's question");
    let action = launch_action(cx);
    assert!(action.starts_with("Stop and restart"), "{action}");
    assert!(
        fake.commands().iter().all(|command| !is_lifecycle(command)),
        "nothing was sent"
    );
}

/// Help the pointer calls up stays the pointer's after keyboard use: it waits for the pointer to rest, motion inside
/// the item restarts the wait, and the pointer leaving takes it down while the item keeps the highlight. Were the
/// highlight's focus move taken for keyboard focus, the help would ignore the motion and outlive the pointer
/// (`layers/tooltip.rs`, `focus_drawn`). The old `menu-highlight.spec.ts` "menu hover help stays pointer owned after
/// keyboard focus" (reference commit `24bc0580`), its sequence followed on Restart's caret menu by the executor's
/// clock; `components/tests/hover_help.rs` `a_pointer_moving_over_a_control_leaves_a_wait_keyboard_focus_began` is
/// the converse.
///
/// Specified, with the pointer parked over the terminal: Down on the focused caret opens the menu on Restart, and Down
/// moves to Restart with…, with no help showing; the pointer entering Restart moves focus there; 200 ms later no help
/// shows, the pointer moves 2 pixels inside Restart, and 200 ms after that still none shows; Down moves focus to
/// Restart with…, and the pointer moving 2 pixels more inside Restart brings focus back to it; 299 ms later no help
/// shows, and 1 ms after that Restart's help shows, including the warning about jobs. Going back to the parking
/// point takes the help down and leaves focus on Restart.
#[gpui::test]
fn a_menus_hover_help_stays_the_pointers_after_keyboard_focus(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], false));
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    pending(&mut fake);
    let plain = "session-header-restart-options-plain";
    let with = "session-header-restart-options-with";
    let shown = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| layers::shown_tooltip(window, cx))
            .map(|shown| shown.text.to_string())
    };
    let ms = Duration::from_millis;

    // The click focuses the caret and opens its menu; Escape closes it with focus left on the caret.
    test_support::click(cx, RESTART_CARET);
    test_support::keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(RESTART_CARET),
        "the premise: the caret holds focus"
    );
    let grid = node_bounds(cx, "terminal-grid");
    let park = point(grid.left() + px(10.), grid.bottom() - px(10.));
    cx.simulate_mouse_move(park, None, Modifiers::none());
    test_support::settle(cx);

    test_support::keys(cx, "down down");
    assert_eq!(focused_id(cx).as_deref(), Some(with), "the premise");
    assert!(
        !test_support::bounds(cx, "session-header-restart-options-menu").contains(&park),
        "the premise: the parking point is outside the menu"
    );
    assert_eq!(shown(cx), None, "no time has passed, so no help shows");
    // The first paragraph is the line the item paints under its label.
    let words = crate::session_list::host_rail::tests::texts_within(&frame(cx), plain)
        .into_iter()
        .map(|text| text.text.to_string())
        .find(|text| text != "Restart")
        .expect("Restart paints a description");

    let at = test_support::center(cx, plain);
    cx.simulate_mouse_move(at, None, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(plain),
        "the pointer took the highlight"
    );
    test_support::advance(cx, ms(200));
    assert_eq!(shown(cx), None);
    cx.simulate_mouse_move(at + point(px(2.), px(0.)), None, Modifiers::none());
    test_support::advance(cx, ms(200));
    assert_eq!(
        shown(cx),
        None,
        "moving inside Restart started the pointer's wait again"
    );

    test_support::keys(cx, "down");
    assert_eq!(focused_id(cx).as_deref(), Some(with));
    cx.simulate_mouse_move(at + point(px(4.), px(0.)), None, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(plain),
        "the pointer moved last, so it has the highlight"
    );
    test_support::advance(cx, layers::HOVER_DELAY - ms(1));
    assert_eq!(
        shown(cx),
        None,
        "nothing just before the pointer's wait ends"
    );
    test_support::advance(cx, ms(1));
    assert_eq!(
        shown(cx),
        Some(format!("{words}\n\n{RESTART_WARNING}")),
        "Restart's help, a full delay after the pointer came to rest"
    );

    cx.simulate_mouse_move(park, None, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(shown(cx), None, "the pointer leaving took the help down");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(plain),
        "and left the highlight where it was"
    );
}

/// The menu's plain choice is the main part's action, not a copy of it: the same ask-or-send rule, the same question
/// hung under the main part (the old menu called the same handler), so the two cannot warn about different things.
/// On a running session, Restart's caret menu's Restart closes the menu and explains what stops
/// and what stays open below the Restart button. Nothing is sent. Cancel
/// returns focus to the caret (where it was when the question opened); Replace's caret menu's Replace asks below the
/// Replace button, and Confirm replace sends the Replace.
#[gpui::test]
fn a_menus_plain_choice_asks_the_main_parts_question(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], false));
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    pending(&mut fake);
    test_support::click(cx, RESTART_CARET);
    test_support::click(cx, "session-header-restart-options-plain");
    assert!(
        !drawn(cx, "session-header-restart-options-menu"),
        "the menu closed"
    );
    assert!(drawn(cx, "prompt"), "Restart asked");
    let button = test_support::bounds(cx, "session-header-restart");
    assert!(test_support::bounds(cx, "prompt").top() >= button.bottom());
    assert!(texts(cx).iter().any(|text| text
        == "The agent is working. Restart stops it and its processes, then resumes this conversation. Terminal tabs stay open."));
    assert_eq!(pending(&mut fake), []);
    test_support::click(cx, "prompt-cancel");
    assert_eq!(focused_id(cx).as_deref(), Some(RESTART_CARET));

    test_support::click(cx, REPLACE_CARET);
    test_support::click(cx, "session-header-replace-options-plain");
    assert!(drawn(cx, "prompt"), "Replace asked");
    let button = test_support::bounds(cx, "session-header-replace");
    assert!(test_support::bounds(cx, "prompt").top() >= button.bottom());
    test_support::click(cx, "prompt-confirm");
    let [(_, path, _)] = &pending(&mut fake)[..] else {
        panic!("one Replace was sent");
    };
    assert_eq!(path, "/api/sessions/a/replace");
}

/// The "with…" choices and Clone are the header's ways into the launcher (its Clone, Replace with and Restart with),
/// and cancelling one returns focus where it was before (R-DK175): under Linux's click rule, the caret or Clone the
/// click focused.
/// Specified, under the Linux click rule on a running session: Restart with… closes the menu and opens the launcher in
/// restart mode (its action "Stop and restart …", the agent being at work); Escape closes it with focus on Restart's
/// caret; Replace with… opens it in Replace with mode (its action "Replace …"), Escape returning to Replace's caret;
/// Clone opens it with the session's title in its Name field and the action "Launch …", Escape returning to Clone.
/// No lifecycle request is sent.
#[gpui::test]
fn the_with_choices_and_clone_open_the_launcher_and_return_focus_on_cancel(
    cx: &mut TestAppContext,
) {
    // An ordinary folder session: Clone of one in a managed checkout names its new checkout `<title>-clone` instead
    // (`launcher::checkout_tests` covers that), and this test is about the header's way in, not the name.
    let a = session("a").unmanaged().not_launched_as_checkout();
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&a, 0)], false));
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    pending(&mut fake);
    for (caret, with, verb) in [
        (
            RESTART_CARET,
            "session-header-restart-options-with",
            "Stop and restart",
        ),
        (
            REPLACE_CARET,
            "session-header-replace-options-with",
            "Replace",
        ),
    ] {
        test_support::click(cx, caret);
        test_support::click(cx, with);
        assert!(launcher_drawn(cx), "{with} opened the launcher");
        assert!(!drawn(cx, "session-header-restart-options-menu"));
        let action = launch_action(cx);
        assert!(action.starts_with(verb), "{with}: {action}");
        test_support::keys(cx, "escape");
        assert!(!any_layer(cx));
        assert_eq!(focused_id(cx).as_deref(), Some(caret), "{with}");
    }

    test_support::click(cx, "session-header-clone");
    assert!(launcher_drawn(cx), "Clone opened the launcher");
    let action = launch_action(cx);
    assert!(action.starts_with("Launch"), "{action}");
    let name: Vec<String> =
        crate::session_list::host_rail::tests::texts_within(&frame(cx), "launcher-name")
            .into_iter()
            .map(|text| text.text.to_string())
            .collect();
    assert_eq!(name, ["a"], "the source's title");
    test_support::keys(cx, "escape");
    assert_eq!(focused_id(cx).as_deref(), Some("session-header-clone"));
    assert!(
        fake.commands().iter().all(|command| !is_lifecycle(command)),
        "nothing was sent"
    );
}

/// R-CTR2H: "An unavailable plain Restart does not hide an independently available Restart with; the menu stays
/// available to inspect reasons", and R-GAJC1: the "Restart with entry stays visible, greyed, with a tooltip saying
/// why", which is "both a hover tooltip and the entry's accessible description". So the caret opens even when nothing
/// in it can run, and each choice keeps its reason as its description and help. Specified: for a command launch without
/// a resume command, Restart's caret says "Neither option is available — open the menu to see why."; its menu says
/// "Unavailable for this session", the plain choice's help is "This command isn't configured for Resume, so use Replace
/// to start over" and the variant's "This command has no resume command, so it can't be restarted. Use Replace with…
/// instead" (both also painted as descriptions); a click on either leaves the menu open and opens and sends nothing.
#[gpui::test]
fn an_unavailable_choice_stays_in_its_menu_with_its_reason(cx: &mut TestAppContext) {
    let mut row = offering(&session("a"), 0, "no_resume_command", "claude");
    row.value["launch"] = json!({"kind": "command", "command": "make watch", "yolo": false, "agent": null,
        "resume": null});
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![row], false));
    pending(&mut fake);
    assert_eq!(
        hover(cx, RESTART_CARET).as_deref(),
        Some("Neither option is available — open the menu to see why.")
    );
    test_support::click(cx, RESTART_CARET);
    assert!(
        texts(cx)
            .iter()
            .any(|text| text == "Unavailable for this session")
    );
    let plain_reason = "This command isn't configured for Resume, so use Replace to start over";
    let with_reason =
        "This command has no resume command, so it can't be restarted. Use Replace with… instead";
    let painted = texts(cx);
    for reason in [plain_reason, with_reason] {
        assert!(
            painted.iter().any(|text| text == reason),
            "{reason} is painted"
        );
    }
    assert_eq!(
        hover(cx, "session-header-restart-options-plain").as_deref(),
        Some(plain_reason)
    );
    assert_eq!(
        hover(cx, "session-header-restart-options-with").as_deref(),
        Some(with_reason)
    );
    for choice in [
        "session-header-restart-options-plain",
        "session-header-restart-options-with",
    ] {
        test_support::click(cx, choice);
        assert!(
            drawn(cx, "session-header-restart-options-menu"),
            "{choice} ignored the click; the menu is still open"
        );
        assert!(!launcher_drawn(cx));
    }
    assert_eq!(pending(&mut fake), []);
}

/// `a`, idle and resumable, as an agent launch of the custom agent `acme-code`.
fn acme_session() -> KeyedEntry {
    let a = idle("a").agent_kind("custom").launch(json!({
        "kind": "agent", "selection": {"harness": "custom", "custom_agent": "acme-code"},
        "start": ["acme-code", "{farhelm_args}"], "resume": ["acme-code", "{conversation}", "{farhelm_args}"],
    }));
    offering(&a, 0, "resume", "custom")
}

/// The custom agents the helm lists: `acme-code`, resuming conversations as `resumes` says, or none.
fn acme_listed(resumes: Option<bool>) -> CollectionState {
    let entries: Vec<KeyedEntry> = resumes
        .into_iter()
        .map(|resumes| KeyedEntry {
            key: "acme-code".into(),
            value: json!({
                "id": "acme-code", "display_name": "Acme Code", "command": "acme-code",
                "supports_resumption": resumes, "supports_reporting": true,
            }),
        })
        .collect();
    let order: Vec<&str> = entries.iter().map(|entry| entry.key.as_str()).collect();
    CollectionState {
        collection: Collection::CustomAgents,
        meta: meta(&order),
        entries,
    }
}

/// A stored resume command suffices while the catalog is unread. Once the helm knows a registration is gone
/// or cannot resume, neither the card nor the header should send the user to a disabled choice. Reporting is
/// independent of resumption, so an agent that never reports can still reopen a named conversation.
#[gpui::test]
fn custom_restart_advice_follows_the_menu_even_without_reporting(cx: &mut TestAppContext) {
    for (case, catalog, offered) in [
        ("unread", None, true),
        ("deleted", Some(acme_listed(None)), false),
        ("resumption off", Some(acme_listed(Some(false))), false),
        ("registered", Some(acme_listed(Some(true))), true),
    ] {
        for offer in ["not_captured", "no_conversation_reporting"] {
            let mut app = cx.new_app();
            let mut row = acme_session();
            row.value["status"] = json!({"state": "interrupted"});
            row.value["restart_offer"] = json!(offer);
            let mut snapshot = snapshot_of(vec![row], false);
            if let Some(mut catalog) = catalog.clone() {
                if let Some(agent) = catalog.entries.first_mut() {
                    agent.value["supports_reporting"] = json!(offer == "not_captured");
                }
                snapshot.push(catalog);
            }
            let (_fake, cx) = open_main(&mut app, snapshot);
            let card = label_of(cx, "session-interrupted-card").unwrap();
            let header = hover(cx, "session-header-restart").unwrap();
            test_support::click(cx, RESTART_CARET);
            let choice = hover(cx, "session-header-restart-options-with").unwrap();
            assert_eq!(
                choice.starts_with("Resume this conversation with different settings"),
                offered,
                "{case} {offer}: {choice}"
            );
            let plain = hover(cx, "session-header-restart-options-plain").unwrap();
            for words in [card, header, plain] {
                assert_eq!(
                    words.contains("Restart with…"),
                    offered,
                    "{case} {offer}: {words}"
                );
                if offered {
                    let before_replace = words.split_once("Replace").unwrap().0;
                    assert!(
                        before_replace.contains(
                            "choose Restart with… in the Restart menu and enter the conversation ID"
                        ),
                        "{case} {offer}: {words}"
                    );
                }
            }
        }
    }
}

/// Restart's menu entry that opens a setting, and the same entry's id if Replace's menu ever drew one.
const RESTART_SETTING: &str = "session-header-restart-options-settings";
const REPLACE_SETTING: &str = "session-header-replace-options-settings";

/// R-3TSBX: the entry says "this setting gives Restart with… back", so under any other reason, or in Replace's menu,
/// it would send the user to change something that does not help. Specified: Restart's menu draws it for a custom agent
/// that lost resumption, under a greyed Restart with…; not for one that resumes, for a deleted one, or for a session
/// that already has another reason beside the lost resumption (it stored no way to resume); and Replace's menu never
/// draws one. Each case first shows what Restart with… says of itself, so that a missing entry is the case's own doing.
#[gpui::test]
fn only_lost_resumption_adds_a_setting_to_restarts_menu(cx: &mut TestAppContext) {
    let no_resume_stored = {
        let mut row = acme_session();
        row.value["restart_offer"] = json!("no_resume_command");
        row.value["launch"]["resume"] = json!(null);
        row
    };
    for (name, row, resumes, says, offers) in [
        (
            "lost resumption",
            acme_session(),
            Some(false),
            "This custom agent no longer supports resuming conversations.",
            true,
        ),
        (
            "resumes",
            acme_session(),
            Some(true),
            "Resume this conversation with different settings",
            false,
        ),
        (
            "deleted",
            acme_session(),
            None,
            "The custom agent with ID acme-code was deleted.",
            false,
        ),
        (
            "another reason",
            no_resume_stored,
            Some(false),
            "This session doesn't have a way to resume",
            false,
        ),
    ] {
        let mut app = cx.new_app();
        let mut snapshot = snapshot_of(vec![row], false);
        snapshot.push(acme_listed(resumes));
        let (mut fake, cx) = open_main(&mut app, snapshot);
        pending(&mut fake);
        test_support::click(cx, RESTART_CARET);
        assert!(
            drawn(cx, "session-header-restart-options-menu"),
            "{name}: the premise"
        );
        let said = hover(cx, "session-header-restart-options-with").unwrap_or_default();
        assert!(said.starts_with(says), "{name}: the premise, not {said:?}");
        assert_eq!(drawn(cx, RESTART_SETTING), offers, "{name}");
        if offers {
            assert!(
                test_support::bounds(cx, RESTART_SETTING).top()
                    >= test_support::bounds(cx, "session-header-restart-options-with").bottom(),
                "{name}: the entry is under Restart with…"
            );
        }
        test_support::keys(cx, "escape");
        test_support::click(cx, REPLACE_CARET);
        assert!(
            drawn(cx, "session-header-replace-options-menu"),
            "{name}: the premise"
        );
        assert!(!drawn(cx, REPLACE_SETTING), "{name}");
        assert_eq!(pending(&mut fake), [], "{name}");
    }
}

/// A deleted Agent registration keeps the editor closed, so the menu itself must say which ID and capability
/// to restore. A malformed ID from a session must not reorder the instructions, on screen or in spoken help.
#[gpui::test]
fn a_deleted_agents_restart_menu_names_the_escaped_id(cx: &mut TestAppContext) {
    let mut row = acme_session();
    row.value["launch"]["selection"]["custom_agent"] = json!("old\u{202e}id");
    let mut snapshot = snapshot_of(vec![row], false);
    snapshot.push(acme_listed(None));
    let (_fake, cx) = open_main(cx, snapshot);
    test_support::click(cx, RESTART_CARET);
    let item = "session-header-restart-options-with";
    let reason = hover(cx, item).expect("the disabled menu item explains the refusal");
    assert!(reason.contains("old<U+202E>id"), "{reason}");
    assert!(reason.contains("Supports session resumption"));
    assert_eq!(
        label_of(cx, "restart-with-menu-reason"),
        Some(reason.clone())
    );
    assert_eq!(
        test_support::spoken_description(cx, "Restart with…"),
        Some(reason)
    );
    assert!(!drawn(cx, RESTART_SETTING));
}

/// An upgrade can reserve a formerly valid ID. Deleting the registration after that leaves no way to
/// add it back, even though a plain Restart can still use the saved launch.
#[gpui::test]
fn a_reserved_restart_id_does_not_suggest_registering_it_again(cx: &mut TestAppContext) {
    let mut row = acme_session();
    row.value["launch"]["selection"]["custom_agent"] = json!("grok-build");
    let mut snapshot = snapshot_of(vec![row], false);
    snapshot.push(acme_listed(None));
    let (_fake, cx) = open_main(cx, snapshot);
    test_support::click(cx, RESTART_CARET);
    let reason = hover(cx, "session-header-restart-options-with").unwrap();
    assert!(reason.contains("grok-build"), "{reason}");
    assert!(reason.contains("can't register this ID again"), "{reason}");
    assert!(reason.contains("Supports session resumption"), "{reason}");
    assert!(reason.contains("If Restart is available"), "{reason}");
}

/// R-3TSBX, R-TB8SP, R-9BKQW: the entry is the menu's last one, so every key that means "last" has to reach it, or a
/// keyboard user would find the greyed Restart with… and stop there. Specified, under the Linux click rule: from
/// Restart, Down and Down reach the entry and a third wraps to Restart; Up from there and End reach it; Up on the closed
/// caret opens the menu on it. It is named "Open Settings → Custom agents" and its help is "Turn on session resumption
/// for this agent". Enter closes the menu and opens that agent's page with focus on "Supports session resumption"; Escape
/// returns focus to the caret. Under the macOS rule, where a click focuses neither the caret nor the entry, a click on
/// the entry lands on the same control and Escape returns focus to where it was before the menu opened. Nothing is
/// sent for the session.
#[gpui::test]
fn the_setting_in_restarts_menu_is_its_last_entry_and_opens_the_checkbox(cx: &mut TestAppContext) {
    let mut snapshot = snapshot_of(vec![acme_session()], false);
    snapshot.push(acme_listed(Some(false)));
    let (mut fake, cx) = open_main(cx, snapshot);
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    pending(&mut fake);
    let plain = "session-header-restart-options-plain";
    let with = "session-header-restart-options-with";
    let on_the_checkbox = |cx: &mut VisualTestContext, way_in: &str| {
        assert!(
            !drawn(cx, "session-header-restart-options-menu"),
            "{way_in}: the menu closed"
        );
        assert_eq!(
            label_of(cx, "settings-heading").as_deref(),
            Some("Acme Code"),
            "{way_in}"
        );
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("custom-agent-resumption"),
            "{way_in}"
        );
    };

    test_support::click(cx, RESTART_CARET);
    assert_eq!(focused_id(cx).as_deref(), Some(plain), "the premise");
    for (key, target) in [
        ("down", with),
        ("down", RESTART_SETTING),
        ("down", plain),
        ("up", RESTART_SETTING),
        ("home", plain),
        ("end", RESTART_SETTING),
    ] {
        test_support::keys(cx, key);
        assert_eq!(focused_id(cx).as_deref(), Some(target), "after {key}");
    }
    assert_eq!(
        label_of(cx, RESTART_SETTING).as_deref(),
        Some("Open Settings → Custom agents")
    );
    assert_eq!(
        hover(cx, RESTART_SETTING).as_deref(),
        Some("Turn on session resumption for this agent")
    );
    test_support::keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(RESTART_CARET),
        "the premise"
    );
    test_support::keys(cx, "up");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(RESTART_SETTING),
        "Up opens on the last entry"
    );

    test_support::keys(cx, "enter");
    on_the_checkbox(cx, "Enter");
    test_support::keys(cx, "escape");
    assert!(!any_layer(cx), "Settings closed");
    assert_eq!(focused_id(cx).as_deref(), Some(RESTART_CARET));

    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    test_support::keys(cx, "tab");
    let before = focused_id(cx);
    assert_eq!(
        before.as_deref(),
        Some("session-header-replace"),
        "the premise: focus is off the caret"
    );
    test_support::click(cx, RESTART_CARET);
    test_support::click(cx, RESTART_SETTING);
    on_the_checkbox(cx, "a click");
    test_support::keys(cx, "escape");
    assert!(!any_layer(cx), "Settings closed");
    assert_eq!(focused_id(cx), before, "back to where it was");
    assert_eq!(pending(&mut fake), []);
}

/// A command with Resume needs a capture for both choices. A known host opt-out explains
/// both without promising a later report or asking for feedback, including to a screen reader.
#[gpui::test]
fn a_skipped_command_explains_both_restart_choices(cx: &mut TestAppContext) {
    use farhelm_proto::{AgentKind, ReadinessWording, TrackingSkip};

    let mut row = offering(&session("a"), 0, "not_captured", "codex");
    row.value["launch"] = json!({
        "kind": "command", "agent": "codex", "yolo": false,
        "command": "codex {farhelm_args}", "resume": "codex resume {conversation} {farhelm_args}"
    });
    row.value["tracking_skip"] = json!("host_policy");
    let (_fake, cx) = open_main(cx, snapshot_of(vec![row], false));
    let blocker = TrackingSkip::HostPolicy
        .restart_blocker(AgentKind::Codex, ReadinessWording::ToTheUser)
        .unwrap();
    assert!(blocker.contains("FARHELM_AGENT_HOOKS") && blocker.contains("Codex"));
    let plain = format!("{blocker}. Replace starts the session over");
    assert_eq!(
        hover(cx, "session-header-restart"),
        Some(format!("Restart unavailable — {plain}."))
    );
    test_support::click(cx, RESTART_CARET);
    assert!(drawn(cx, "session-header-restart-options-menu"));
    for (item, label, expected) in [
        ("session-header-restart-options-plain", "Restart", plain),
        (
            "session-header-restart-options-with",
            "Restart with…",
            blocker,
        ),
    ] {
        assert_eq!(hover(cx, item).as_ref(), Some(&expected));
        assert_eq!(test_support::spoken_description(cx, label), Some(expected));
    }
}

/// A failed hook on a declared command keeps both Restart actions greyed. Its reason may include right-to-left
/// host text. Check that the drawn tooltip and each menu description isolate the error. The description passed to
/// accessibility spells the hidden character visibly and omits the drawing-only isolate. The GPUI test driver
/// exposes tooltip text and sentence labels. The component test covers how hover help supplies the description.
#[gpui::test]
fn restart_help_and_menu_isolate_a_failed_hook_reason(cx: &mut TestAppContext) {
    use crate::session_list::host_rail::tests::texts_within;

    let mut row = offering(&session("a"), 0, "not_captured", "antigravity");
    row.value["launch"] = json!({
        "kind": "command", "command": "agy {farhelm_args}", "yolo": false, "agent": "antigravity",
        "resume": "agy --conversation {conversation} {farhelm_args}"
    });
    row.value["persistent_hook_setup"] = json!({"status": "failed", "reason": "تعذّر\u{202e}"});
    let (_fake, cx) = open_main(cx, snapshot_of(vec![row], false));
    let blocker = "Farhelm could not set up its Antigravity conversation hooks (تعذّر<U+202E>)";
    let isolated = "\u{2066}تعذّر<U+202E>\u{2069})";
    assert_eq!(
        label_of(cx, "session-header-restart").as_deref(),
        Some("Restart"),
        "the premise: the uncaptured session cannot restart"
    );
    assert_eq!(
        hover(cx, "session-header-restart").as_deref(),
        Some(format!("Restart unavailable — {blocker}. Replace starts the session over.").as_str())
    );
    assert!(
        texts_within(&frame(cx), "header-restart-help")
            .iter()
            .any(|line| line.text.contains(isolated)),
        "the drawn tooltip isolates the error inside the parentheses"
    );

    test_support::click(cx, RESTART_CARET);
    assert!(drawn(cx, "session-header-restart-options-menu"));
    let plain = format!("{blocker}. Replace starts the session over");
    for (item, description, expected) in [
        (
            "session-header-restart-options-plain",
            "restart-menu-reason",
            plain.as_str(),
        ),
        (
            "session-header-restart-options-with",
            "restart-with-menu-reason",
            blocker,
        ),
    ] {
        assert_eq!(hover(cx, item).as_deref(), Some(expected));
        assert_eq!(label_of(cx, description).as_deref(), Some(expected));
        assert!(
            texts_within(&frame(cx), description)
                .iter()
                .any(|line| line.text.contains(isolated)),
            "{item}'s description isolates the error inside the app's words"
        );
    }
}

/// Clone and the "with…" choices open the launcher, which R-0762X keeps from opening while a launch is pending or a
/// host change runs ("Launches and changes to the host registry still exclude each other"), so they are drawn
/// unavailable then, as New's button is, and say why: a greyed entry's "tooltips and accessible descriptions explain
/// the specific reason". Clone keeps its place in Tab's order, as Restart and Replace do while they wait. A host probe
/// stands in for both causes. Specified: with Add host's probe in flight, the header's Clone is still focusable, its
/// help is "Wait for the host change to finish", and a click on it opens nothing; Replace's caret still opens its menu,
/// whose two choices' help is "Wait for the host change to finish" and each of which ignores a click (the menu stays
/// open, the launcher closed, nothing sent); Restart's menu says the same for Restart with…; once the probe is
/// answered, Clone's help is its own again and it takes clicks.
#[gpui::test]
fn clone_and_the_with_choices_wait_while_a_host_change_runs(cx: &mut TestAppContext) {
    use crate::launcher::launch_tests::{HostChange, start_host_change};
    const WAIT: &str = "Wait for the host change to finish";
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&session("a"), 0)], false));
    pending(&mut fake);
    let path = start_host_change(cx, HostChange::Probe);
    let probe = fake
        .commands()
        .into_iter()
        .find(|command| command.path == path)
        .expect("the premise: the probe is in flight")
        .id;
    let clone = |cx: &mut VisualTestContext| {
        frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some("session-header-clone"))
            .expect("Clone is drawn")
    };
    assert!(clone(cx).flags.focusable, "Clone stays keyboard-reachable");
    assert_eq!(hover(cx, "session-header-clone").as_deref(), Some(WAIT));
    test_support::click(cx, "session-header-clone");
    assert!(!launcher_drawn(cx), "a click on Clone opens nothing");

    test_support::click(cx, REPLACE_CARET);
    assert!(
        drawn(cx, "session-header-replace-options-menu"),
        "the caret opens"
    );
    for choice in [
        "session-header-replace-options-plain",
        "session-header-replace-options-with",
    ] {
        assert_eq!(hover(cx, choice).as_deref(), Some(WAIT), "{choice}");
        test_support::click(cx, choice);
        assert!(
            drawn(cx, "session-header-replace-options-menu") && !launcher_drawn(cx),
            "{choice} ignored the click"
        );
    }
    test_support::keys(cx, "escape");
    test_support::click(cx, RESTART_CARET);
    assert_eq!(
        hover(cx, "session-header-restart-options-with").as_deref(),
        Some(WAIT)
    );
    test_support::keys(cx, "escape");
    assert!(
        fake.commands().iter().all(|command| !is_lifecycle(command)),
        "nothing was sent"
    );

    fake.reply(probe, 200, Some(json!({})));
    test_support::settle(cx);
    let away = test_support::center(cx, TABS_SLOT);
    cx.simulate_mouse_move(away, None, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(
        hover(cx, "session-header-clone").as_deref(),
        Some("Open the session launcher with these settings (keeps this session running)")
    );
    assert!(clone(cx).flags.click, "Clone takes clicks again");
}

/// The old `hosts-panel.spec.ts` case "header Clone from Hosts reveals Sessions and restores launcher focus". R-84SW3
/// has "an accepted ... New handoff" return the sidebar to Sessions and "a refused handoff" leave the panel, and the
/// header's Clone, Restart with… and Replace with… count as New handoffs (decided by the GPUI migration's orchestrator
/// on 2026-11-16, as the old app behaved): otherwise a launch started while Hosts shows makes a session the user cannot
/// see. The focus half of the old case is a recorded deviation (the launcher returns focus to what held it).
/// Specified, under the Linux click rule: with Hosts shown each time, Restart with… and Replace with… from their carets'
/// menus and Clone each open the launcher with Sessions shown in place of the panel; with Hosts shown again and Add
/// host's probe in flight, Clone's own handler (a press that beats the frame drawing Clone busy, since the busy button
/// takes no click) opens nothing and Hosts still shows.
#[gpui::test]
fn clone_and_the_with_choices_from_hosts_show_sessions_and_a_refusal_leaves_hosts(
    cx: &mut TestAppContext,
) {
    let a = session("a").unmanaged().not_launched_as_checkout();
    let (mut fake, _connection) = started(cx);
    fake.connect(snapshot_of(vec![entry(&a, 0)], false));
    cx.run_until_parked();
    let (main, cx) = test_support::open_view(cx, MainView::new);
    let pane = cx.update(|_, cx| main.read(cx).session_pane().clone());
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    pending(&mut fake);
    for (caret, choice) in [
        (Some(RESTART_CARET), "session-header-restart-options-with"),
        (Some(REPLACE_CARET), "session-header-replace-options-with"),
        (None, "session-header-clone"),
    ] {
        test_support::click(cx, "hosts-panel-toggle");
        assert!(panel_shown(cx), "the premise: Hosts shows");
        if let Some(caret) = caret {
            test_support::click(cx, caret);
        }
        test_support::click(cx, choice);
        assert!(launcher_drawn(cx), "{choice} opened the launcher");
        assert!(!panel_shown(cx), "{choice} showed Sessions");
        test_support::keys(cx, "escape");
        assert!(!launcher_drawn(cx), "the premise: the launcher closed");
    }

    test_support::click(cx, "hosts-panel-toggle");
    test_support::show_next_frame(cx);
    let captured = cx.update(|_, cx| pane.read(cx).header.action().unwrap());
    let target = captured.shown().expect("Clone was shown before the probe");
    start_host_change(cx, HostChange::Probe);
    cx.update(|window, cx| {
        let mark = Mark::take(cx);
        pane.update(cx, |pane, cx| {
            pane.act_from_header(Action::Clone, target, &mark, window, cx)
        });
    });
    test_support::settle(cx);
    assert!(!launcher_drawn(cx), "the premise: Clone was refused");
    assert!(panel_shown(cx), "a refused Clone leaves Hosts");
}

/// The helm's pinned host list as a hosts collection, so a launcher opened from the header has a host to launch on.
fn hosts_state() -> CollectionState {
    let hosts: Value = serde_json::from_str(include_str!(
        "../../../../farhelm-helm/http-contract/host-list.json"
    ))
    .unwrap();
    let entries: Vec<KeyedEntry> = hosts["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|host| KeyedEntry {
            key: farhelm_proto::ui_channel::HostView::key(host["id"].as_i64().unwrap()),
            value: host.clone(),
        })
        .collect();
    let keys: Vec<String> = entries.iter().map(|entry| entry.key.clone()).collect();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    CollectionState {
        collection: Collection::Hosts,
        meta: meta(&keys),
        entries,
    }
}

/// The creates (`POST /api/sessions`) the window sent since the last call, round after round until a round sends
/// nothing else. Every other command is answered at once, the launcher's catalog read as unavailable, so that no
/// stored choice is refused for missing from a catalog.
fn creates(fake: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<FakeCommand> {
    let mut creates = Vec::new();
    loop {
        cx.run_until_parked();
        let mut answered = false;
        for command in fake.commands() {
            if command.path == "/api/sessions" {
                creates.push(command);
            } else if command.path.ends_with("launch-catalog") {
                fake.reply(
                    command.id,
                    503,
                    Some(json!("catalog unavailable in this test")),
                );
                answered = true;
            } else {
                fake.reply(command.id, 200, None);
                answered = true;
            }
        }
        test_support::settle(cx);
        if !answered {
            return creates;
        }
    }
}

/// The other cause of the launcher's wait: a launch the user has asked for and the helm has not answered. The launcher
/// holds one launch at a time, so Clone waits for it, and must say so rather than read as ready. Specified: on a
/// command launch's session with the helm's hosts listed, Clone from the header opens the launcher, and its Launch
/// sends one create, which stays unanswered; the header's Clone, still focusable, then says "Wait for the pending
/// launch to finish", and a click on it opens nothing.
#[gpui::test]
fn clone_says_why_it_waits_while_a_launch_is_pending(cx: &mut TestAppContext) {
    // An ordinary folder session, so that Launch sends its create at once: a Clone of one in a managed checkout opens on
    // a new checkout, whose Launch waits for a checkout preview this test does not answer.
    let mut row = entry(&session("a").unmanaged().not_launched_as_checkout(), 0);
    row.value["launch"] = json!({"kind": "command", "command": "make watch", "yolo": false, "agent": null,
        "resume": null});
    let mut snapshot = without_hosts(vec![row], false);
    snapshot.push(hosts_state());
    let (mut fake, cx) = open_main(cx, snapshot);
    creates(&mut fake, cx);
    test_support::click(cx, "session-header-clone");
    assert!(launcher_drawn(cx), "the premise: Clone opened the launcher");
    assert!(
        creates(&mut fake, cx).is_empty(),
        "the premise: opening sends no create"
    );
    test_support::click(cx, "launcher-launch");
    let sent = creates(&mut fake, cx);
    assert_eq!(
        sent.len(),
        1,
        "the premise: one create is pending (the launcher says {:?})",
        label_of(cx, "launcher-refusal")
    );
    let clone = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("session-header-clone"))
        .expect("Clone is drawn");
    assert!(clone.flags.focusable, "Clone stays keyboard-reachable");
    assert_eq!(
        hover(cx, "session-header-clone").as_deref(),
        Some("Wait for the pending launch to finish")
    );
    test_support::click(cx, "session-header-clone");
    assert!(!launcher_drawn(cx), "a click on Clone opens nothing");
}

/// R-2805S: a menu goes away "when the thing it is about is gone (a deleted session's open menu,
/// say)". A caret menu is about the open session, and the command line or an agent can delete that session while the
/// menu is open; the next session then opens under the same carets, and a menu left open would act on the wrong
/// session or show nothing. Specified: with a's Restart caret menu open, a complete listing pushed without a opens b,
/// and the menu is no longer drawn nor any layer open.
#[gpui::test]
fn a_caret_menu_closes_when_its_session_is_deleted_elsewhere(cx: &mut TestAppContext) {
    let rows = vec![entry(&session("a"), 0), entry(&session("b"), 0)];
    let (mut fake, cx) = open_main(cx, snapshot_of(rows, false));
    pending(&mut fake);
    test_support::click(cx, RESTART_CARET);
    assert!(
        drawn(cx, "session-header-restart-options-menu"),
        "the premise: a's Restart menu is open"
    );
    fake.push(change(listing_meta(&["b"], 1, false), &[], &["a"]));
    test_support::settle(cx);
    test_support::redraw(cx);
    assert_eq!(selected(cx).as_deref(), Some("b"), "b opened");
    assert!(!drawn(cx, "session-header-restart-options-menu"));
    assert!(!any_layer(cx), "the menu went with its session");
}

// ---- Layout at the 650-pixel floor -----------------------------------------------------------------------------------

/// The node drawn for `action`'s button in `nodes`; panics, naming what was drawn, when there is none.
fn drawn_node(nodes: &[gpui::DriverNode], action: Action) -> &gpui::DriverNode {
    nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(action.id()))
        .unwrap_or_else(|| {
            let ids: Vec<_> = nodes
                .iter()
                .filter_map(|node| node.element_id.clone())
                .collect();
            panic!("{action:?} was not drawn; drawn: {ids:?}")
        })
}

/// Each of the five actions and both split carets in `nodes` is drawn whole (nothing of it clipped) inside a 650-pixel
/// pane, and all of them sit on one line; so are the text size group's two buttons and readout, which share that line
/// and whose buttons track a focus handle, so Tab reaches them (R-57121 names text size first among what must stay
/// whole and reachable at 650 pixels, and "both parts of each split button" among the rest).
fn assert_whole_on_one_line(nodes: &[gpui::DriverNode]) {
    use crate::terminal::text_size::{LARGER_ID, READOUT_ID, SMALLER_ID};
    let action_row = drawn_node(nodes, Action::Stop).bounds;
    let middle = action_row.origin.y + action_row.size.height / 2.;
    for id in [SMALLER_ID, READOUT_ID, LARGER_ID] {
        let node = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("{id} was drawn"));
        let bounds = node.bounds;
        assert!(
            bounds.size.width > px(0.)
                && node.visible_bounds == bounds
                && bounds.origin.x >= px(0.)
                && bounds.origin.x + bounds.size.width <= px(650.),
            "{id} is drawn whole inside the pane: {bounds:?}, visible {:?}",
            node.visible_bounds
        );
        assert!(
            bounds.origin.y <= middle && middle <= bounds.origin.y + bounds.size.height,
            "{id} is on the actions' line: {bounds:?}, the line's middle at {middle:?}"
        );
        if id != READOUT_ID {
            assert!(node.focus.is_some(), "{id} tracks a focus handle");
        }
    }
    let mut tops = Vec::new();
    let carets = CARETS.map(|id| {
        nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("{id} was drawn"))
    });
    let actions = Action::ALL.map(|action| drawn_node(nodes, action));
    for node in actions.iter().chain(carets.iter()) {
        let name = node.element_id.as_deref().unwrap_or_default();
        let bounds = node.bounds;
        assert!(
            bounds.size.width > px(0.) && node.visible_bounds == bounds,
            "{name} is drawn whole: {bounds:?}, visible {:?}",
            node.visible_bounds
        );
        assert!(
            bounds.origin.x >= px(0.) && bounds.origin.x + bounds.size.width <= px(650.),
            "{name} is inside the pane: {bounds:?}"
        );
        tops.push(bounds.origin.y);
    }
    assert!(
        tops.windows(2).all(|pair| pair[0] == pair[1]),
        "one line: {tops:?}"
    );
}

/// A root view drawing the pane alone across the window, wired as every root view is. It also keeps a session list,
/// undrawn, because the list owns the selection rules: without one nothing opens a session, and the pane has no top row
/// to draw.
struct PaneOnly {
    pane: Entity<SessionPane>,
    _list: Entity<SessionList>,
    root: root::Attachment,
}

impl Render for PaneOnly {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        root::wrap(
            div().size_full().child(self.pane.clone()),
            &self.root,
            window,
            cx,
        )
    }
}

/// R-57121, R-C4V0D: "Text size, Stop, both parts of each split button, Clone, Delete and the tunnel pill remain fully
/// visible and keyboard reachable from a 650px main pane", and "Panes narrower than 650px may clip the top row, which
/// never wraps." Text width decides this, and the test context's text system gives every character the same width, so
/// this runs with the real text system and the bundled fonts (laid out, not rendered). Nothing else in the top row
/// competes for its width yet (the tab strip that will is the terminal area's), so what this pins today is that the
/// five actions and the two carets fit whole on one line at 650 pixels; it becomes a real guard once the left region
/// fills. The one thing that could already push them is a long host name, which a Restart's wait line names: the line
/// sits below the row, so it must not. Specified: in a 650-pixel pane, with an idle session on a host with a long name,
/// each of the five actions and both carets is drawn whole inside the pane, all on one line, and each tracks a focus
/// handle, so Tab reaches it; once its Restart has waited three seconds (the wait line drawn), they are still drawn
/// whole on one line.
#[test]
fn every_action_is_whole_and_reachable_in_a_650_pixel_pane() {
    let text_system = Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
        assets::UI_FONT,
    ));
    let mut cx =
        HeadlessAppContext::with_platform(text_system, Arc::new(assets::Assets), || Ok(None));
    cx.update(bootstrap::install).unwrap();
    let (mut fake, handle, events) = FakeHelm::new();
    let _connection = cx.update(|cx| crate::session::start(handle, events, None, cx));
    cx.run_until_parked();
    let mut long = entry(&idle("a"), 0);
    long.value["host_name"] = json!(format!(
        "a-very-long-host-name{}.example.internal",
        "-x".repeat(40)
    ));
    fake.connect(snapshot_of(vec![long], false));
    cx.run_until_parked();
    let pane = Rc::new(RefCell::new(None));
    let kept = pane.clone();
    let window = cx
        .open_window(size(px(650.), px(300.)), |window, cx| {
            let view = cx.new(|cx| {
                let list = cx.new(SessionList::new);
                let pane = cx.new(|cx| SessionPane::new(window, cx));
                kept.replace(Some(pane.clone()));
                PaneOnly {
                    pane,
                    _list: list,
                    root: root::attach(window, cx),
                }
            });
            cx.new(|cx| Root::new(view, window, cx))
        })
        .unwrap();
    let pane = pane.borrow().clone().expect("the pane was built");
    let draw = |cx: &mut HeadlessAppContext| {
        for _ in 0..3 {
            cx.run_until_parked();
            cx.update_window(window.into(), |_, window, cx| {
                window.set_driver_enabled(true);
                window.draw(cx).clear(cx);
            })
            .unwrap();
        }
        cx.update_window(window.into(), |_, window, _| window.driver_nodes().to_vec())
            .unwrap()
    };
    // Before the Restart: every action enabled, so each tracks its focus handle and Tab reaches it.
    let idle_nodes = draw(&mut cx);
    assert_whole_on_one_line(&idle_nodes);
    for action in Action::ALL {
        let node = drawn_node(&idle_nodes, action);
        assert!(node.focus.is_some(), "{action:?} tracks a focus handle");
    }
    for caret in CARETS {
        let node = idle_nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(caret))
            .expect("the caret is drawn");
        assert!(node.focus.is_some(), "{caret} tracks a focus handle");
    }
    cx.update_window(window.into(), |_, window, cx| {
        window.simulate_next_frame(cx);
        let mark = Mark::take(cx);
        pane.update(cx, |pane, cx| {
            pane.header_action(Action::Restart, &mark, window, cx)
        });
    })
    .unwrap();
    cx.run_until_parked();
    cx.advance_clock(Duration::from_secs(3));
    // While the Restart waits: the actions are unavailable (so not Tab stops), and the line naming the long host is
    // drawn below the row without moving them.
    let waiting_nodes = draw(&mut cx);
    assert!(
        waiting_nodes
            .iter()
            .any(|node| node.element_id.as_deref()
                == Some("session-header-restart-progress-label-a")),
        "the premise: the Restart's wait line, naming the long host, is drawn"
    );
    assert_whole_on_one_line(&waiting_nodes);
}

/// A session pane alone in a window of a given width, laid out with the real text system and the bundled fonts (text
/// width decides every fit here; the test context's fake text system gives every character the same width), over a
/// fake helm, with its first session open: the setup of the tests of the row under a tunnel pill.
struct RealPane {
    /// Declared first, so it drops before `cx`: GPUI's leak check, run as the app context drops, fails on a handle
    /// still held then.
    _connection: Entity<crate::session::Connection>,
    cx: HeadlessAppContext,
    fake: FakeHelm,
    window: gpui::AnyWindowHandle,
    /// The pane, weakly: a strong handle held as the app context drops would fail GPUI's leak check.
    pane: gpui::WeakEntity<SessionPane>,
}

impl RealPane {
    /// The pane `width` pixels wide over `snapshot`, not yet drawn.
    fn open(width: f32, snapshot: Vec<CollectionState>) -> RealPane {
        RealPane::open_with(width, snapshot, |_| {})
    }

    /// [`RealPane::open`], with `before` run on the app once it is set up and before the pane is made: for state the
    /// pane reads as it opens, such as a remembered shell tab.
    fn open_with(
        width: f32,
        snapshot: Vec<CollectionState>,
        before: impl FnOnce(&mut gpui::App),
    ) -> RealPane {
        let text_system = Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
            assets::UI_FONT,
        ));
        let mut cx =
            HeadlessAppContext::with_platform(text_system, Arc::new(assets::Assets), || Ok(None));
        cx.update(bootstrap::install).unwrap();
        cx.update(before);
        let (mut fake, handle, events) = FakeHelm::new();
        let connection = cx.update(|cx| crate::session::start(handle, events, None, cx));
        cx.run_until_parked();
        fake.connect(snapshot);
        cx.run_until_parked();
        let built = Rc::new(RefCell::new(None));
        let kept = built.clone();
        let window = cx
            .open_window(size(px(width), px(300.)), |window, cx| {
                let view = cx.new(|cx| {
                    let list = cx.new(SessionList::new);
                    let pane = cx.new(|cx| SessionPane::new(window, cx));
                    kept.replace(Some(pane.downgrade()));
                    PaneOnly {
                        pane,
                        _list: list,
                        root: root::attach(window, cx),
                    }
                });
                cx.new(|cx| Root::new(view, window, cx))
            })
            .unwrap();
        let pane = built.borrow_mut().take().expect("the pane was built");
        RealPane {
            _connection: connection,
            cx,
            fake,
            window: window.into(),
            pane,
        }
    }

    /// Run the header's `action` as a press on its button would, with a fresh input mark.
    fn header_action(&mut self, action: Action) {
        let pane = self.pane.clone();
        self.cx
            .update_window(self.window, |_, window, cx| {
                window.simulate_next_frame(cx);
                let mark = Mark::take(cx);
                pane.update(cx, |pane, cx| pane.header_action(action, &mark, window, cx))
                    .expect("the pane is alive");
            })
            .unwrap();
    }

    /// Press Enter where focus is, as the keyboard would: on an open question's Confirm, which is where a question's
    /// focus starts, it confirms. The frame drawn last is shown first, since Confirm waits for its question to be on
    /// screen (R-45WFZ). Reports whether a binding or the focused control took the key.
    fn enter(&mut self) -> bool {
        self.cx
            .update_window(self.window, |_, window, cx| {
                window.simulate_next_frame(cx);
                let key = Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap();
                window.dispatch_keystroke(key, cx)
            })
            .unwrap()
    }

    /// Press Tab: dispatch the action Tab is bound to from wherever focus is.
    fn tab(&mut self) {
        self.cx
            .update_window(self.window, |_, window, cx| {
                window.dispatch_action(Box::new(crate::actions::FocusNext), cx)
            })
            .unwrap();
    }

    /// Draw a few frames, letting what each asked for run, and return the driver record of the last one.
    fn draw(&mut self) -> Vec<gpui::DriverNode> {
        for _ in 0..3 {
            self.cx.run_until_parked();
            self.cx
                .update_window(self.window, |_, window, cx| {
                    window.set_driver_enabled(true);
                    window.draw(cx).clear(cx);
                })
                .unwrap();
        }
        self.cx
            .update_window(self.window, |_, window, _| window.driver_nodes().to_vec())
            .unwrap()
    }

    /// Draw exactly one frame, without first running what the last one asked for, and return its driver record: for a
    /// test of what the first frame after a change shows, which [`RealPane::draw`]'s later frames would mend.
    fn draw_once(&mut self) -> Vec<gpui::DriverNode> {
        self.cx
            .update_window(self.window, |_, window, cx| {
                window.set_driver_enabled(true);
                window.draw(cx).clear(cx);
                window.driver_nodes().to_vec()
            })
            .unwrap()
    }

    /// The open session's terminal set.
    fn terminal_set(&mut self) -> Entity<crate::terminal::set::TerminalSet> {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.update(cx, |pane, cx| pane.terminal_set(cx))
                .expect("the pane is alive")
                .expect("a session is open")
        })
    }

    /// The shell tab the open session shows, `None` for its main terminal.
    fn chosen(&mut self) -> Option<String> {
        let set = self.terminal_set();
        self.cx
            .update(|cx| set.read(cx).chosen().map(str::to_owned))
    }

    /// Make the window `width` pixels wide, as the platform reports a resize.
    fn resize(&mut self, width: f32) {
        self.cx
            .update_window(self.window, |_, window, cx| {
                window.resize(size(px(width), px(300.)));
                window.bounds_changed(cx);
            })
            .unwrap();
    }

    /// Answer what the app sent, in order: the open session's tunnel read lists one tunnel to `host`, and everything
    /// else succeeds with no body. Panics unless the read was sent, the premise of every pill these tests draw.
    fn open_tunnel(&mut self, host: &str) {
        self.open_tunnels(host, 1);
    }

    /// [`RealPane::open_tunnel`], with `count` tunnels listed: two or more draw the pill as a count rather than one
    /// tunnel's mapping.
    fn open_tunnels(&mut self, host: &str, count: u16) {
        let tunnels: Vec<Value> = (1..=count)
            .map(|n| json!({ "id": format!("t{n}"), "local_port": 54320 + n, "remote_port": 5172 + n }))
            .collect();
        let mut read = false;
        for command in self.fake.commands() {
            if command.method == Method::Get && command.path == "/api/sessions/a/tunnels" {
                read = true;
                self.fake.reply(
                    command.id,
                    200,
                    Some(json!({
                        "available": true,
                        "host_name": host,
                        "consent": true,
                        "tunnels": tunnels,
                    })),
                );
            } else {
                self.fake.reply(command.id, 200, None);
            }
        }
        assert!(
            read,
            "the premise: the remote session's terminal read its tunnels"
        );
    }
}

/// The node drawn with `id` in `nodes`; panics, naming what was drawn, when there is none or more than one, since each
/// control must be drawn once (the fit lays out a copy of the actions it never draws).
fn only_node<'a>(nodes: &'a [gpui::DriverNode], id: &str) -> &'a gpui::DriverNode {
    let found: Vec<_> = nodes
        .iter()
        .filter(|node| node.element_id.as_deref() == Some(id))
        .collect();
    match found.as_slice() {
        [node] => node,
        _ => panic!("{id} was drawn {} times", found.len()),
    }
}

/// The short tooltip cuts off the end of Grok Build's Restart explanation, including the invitation to send
/// feedback. A command launch needs a captured conversation for both choices. The button and both menu items
/// must all use the wider, unclamped tooltip. The driver records the full string even when the text is cut,
/// so check the width laid out with the bundled fonts as well as the words.
#[test]
fn grok_build_restart_help_keeps_the_feedback_invitation_visible() {
    let row = session("a")
        .agent_kind("grok")
        .launch(json!({
            "kind": "command", "agent": "grok-build", "yolo": false,
            "command": "grok --no-leader {farhelm_args}",
            "resume": "grok --no-leader --resume {conversation} {farhelm_args}"
        }))
        .waiting_for_hooks(farhelm_proto::PersistentHookSetup::Installed);
    let mut pane = RealPane::open(1100., snapshot_of(vec![row.entry()], false));
    // Leave room for both descriptions in the open menu.
    pane.cx
        .update_window(pane.window, |_, window, cx| {
            window.resize(size(px(1100.), px(900.)));
            window.bounds_changed(cx);
        })
        .unwrap();
    let nodes = pane.draw();
    let button = drawn_node(&nodes, Action::Restart);
    assert_eq!(button.label.as_deref(), Some("Restart"));
    let check = |pane: &mut RealPane, target: &str, help: &str| {
        let at = only_node(&pane.draw(), target).bounds.center();
        pane.cx
            .update_window(pane.window, |_, window, cx| {
                window.simulate_mouse_move(at, cx)
            })
            .unwrap();
        pane.cx.run_until_parked();
        pane.cx.advance_clock(layers::HOVER_DELAY);
        let nodes = pane.draw();
        let tooltip = only_node(&nodes, help);
        let words = tooltip.label.as_deref().unwrap();
        for part in [
            "ID at startup",
            "after the first reply",
            "when an existing conversation opens",
            "send feedback",
        ] {
            assert!(words.contains(part), "{target}: {words}");
        }
        assert!(
            tooltip.bounds.size.width > crate::theme::metrics::TOOLTIP_MAX_WIDTH,
            "{target} used the short tooltip: {:?}",
            tooltip.bounds
        );
        assert_eq!(tooltip.visible_bounds, tooltip.bounds, "{target}");
    };
    check(&mut pane, Action::Restart.id(), "header-restart-help");

    let caret = only_node(&nodes, RESTART_CARET).bounds.center();
    pane.cx
        .update_window(pane.window, |_, window, cx| {
            window.simulate_next_frame(cx);
            window.simulate_mouse_move(caret, cx);
            test_support::click_before_redraw(caret, window, cx);
        })
        .unwrap();
    for choice in ["plain", "with"] {
        let id = format!("{RESTART_CARET}-{choice}");
        check(&mut pane, &id, &format!("{id}-help"));
    }
}

/// A snapshot with an idle session `a` on the pinned host list's SSH host 2, so its terminal reads its tunnels as it
/// opens.
fn remote_session() -> Vec<CollectionState> {
    remote_session_skipping(false)
}

/// [`remote_session`], with **Skip session confirmations** set to `skip`, so the header's Delete can be sent unasked.
fn remote_session_skipping(skip: bool) -> Vec<CollectionState> {
    let mut remote = entry(&idle("a"), 0);
    remote.value["host"] = json!(2);
    let hosts: Value = serde_json::from_str(include_str!(
        "../../../../farhelm-helm/http-contract/host-list.json"
    ))
    .unwrap();
    let host_entries: Vec<KeyedEntry> = hosts["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|host| KeyedEntry {
            key: farhelm_proto::ui_channel::HostView::key(host["id"].as_i64().unwrap()),
            value: host.clone(),
        })
        .collect();
    let keys: Vec<String> = host_entries.iter().map(|entry| entry.key.clone()).collect();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    let mut snapshot = without_hosts(vec![remote], skip);
    snapshot.push(CollectionState {
        collection: Collection::Hosts,
        meta: meta(&keys),
        entries: host_entries,
    });
    snapshot
}

/// A snapshot with an idle session `a` on a container environment's host (host 2, remote), whose header draws Suspend
/// left of Stop.
fn environment_session() -> Vec<CollectionState> {
    environment_session_with_tabs(&[])
}

/// [`environment_session`], its session listing the shell tabs `tabs` (by id, in the helm's order).
fn environment_session_with_tabs(tabs: &[&str]) -> Vec<CollectionState> {
    use crate::session_list::environment_tests::{Provider, connected, environment_host, registry};
    let mut row = entry(&idle("a"), 0);
    row.value["tabs"] = json!(
        tabs.iter()
            .map(|id| json!({ "id": id }))
            .collect::<Vec<_>>()
    );
    let mut snapshot = without_hosts(vec![row], false);
    snapshot.push(registry(&environment_host(
        Provider::Container,
        connected(),
    )));
    snapshot
}

/// Both phases keep the combined Stop label. Resume takes a different amount of space than Suspend.
fn sandbox_session(suspended: bool) -> Vec<CollectionState> {
    use crate::session_list::environment_tests::{
        Provider, connected, environment_host, registry, suspended_at,
    };
    let mut snapshot = without_hosts(vec![entry(&idle("a"), 0)], false);
    let state = if suspended {
        suspended_at(0)
    } else {
        connected()
    };
    snapshot.push(registry(&environment_host(Provider::Sandbox, state)));
    snapshot
}

/// A tunnel host's name long enough that the pill would show it past the pill's widest (280 pixels).
fn long_host() -> String {
    format!("a-very-long-host-name{}.example.internal", "-x".repeat(40))
}

/// R-57121, R-C4V0D: "Text size, Stop, both parts of each split button, Clone, Delete and the tunnel pill remain fully
/// visible and keyboard reachable from a 650px main pane", and "Panes narrower than 650px may clip the top row, which
/// never wraps." Before the actions could condense, a pill at its floor (154 pixels, which keeps both ports readable)
/// was drawn over the first 49 pixels of the actions at 650 pixels; the old app condensed its actions instead
/// (`header-layout.js` and `.actions-compact`), and the terminal area agreed on 2026-11-16 that the pill keeps its
/// floor. The tab strip's old 112-pixel floor beside a pill competes for the same width, and at 650 pixels neither row
/// has room for all of it: kept fixed, it draws the pill over the first action, and dropped, it lets the pill take
/// width from the strip that the pill's own floor does not need, so it gives way only as far as the pill's floor needs
/// (decided with the session view's owner on 2026-11-16). Specified: in a 650-pixel pane, for a remote session and for
/// container and sandbox sessions, once the terminal lists one tunnel to a very long host name, every action, both
/// carets, the text size group and the environment's control are drawn once each, whole, inside the pane, on one line,
/// each enabled button tracking a focus handle so Tab reaches it. The pill is drawn whole, no narrower than its floor
/// and ending left of the actions. At 650 pixels without a pill the actions and a scrollable strip also fit. With the
/// pill, the tab strip is narrower than 112 pixels and ends left of the pill by the same gap as the pill and actions.
/// That clearance can shrink from 6 to 2 pixels so the strip has room to reveal more than a sliver of a tab. The pill
/// stays exactly its 154-pixel floor wide, so the strip has all the room the pill's floor leaves; Stop is narrower than
/// it was at 1400 pixels by more than its side padding (the condensed look). Three more frames draw Stop and the pill
/// in the same place, so the look does not flip between frames. The same row widened to 1400 pixels draws Stop at its
/// ordinary width, and narrowed to 650 again draws it condensed as before, so a condensed look neither sticks nor fails
/// to come back.
#[test]
fn a_pill_at_650_pixels_condenses_the_actions_beside_it() {
    use super::header::ENVIRONMENT_ID;
    use crate::terminal::set::{STRIP_FLOOR_BESIDE_PILL, STRIP_ID};
    use crate::terminal::text_size::SMALLER_ID;
    for (name, snapshot, environment) in [
        ("remote", remote_session(), false),
        ("environment", environment_session(), true),
        ("sandbox", sandbox_session(false), true),
        ("suspended", sandbox_session(true), true),
    ] {
        let mut pane = RealPane::open(1400., snapshot);
        let before = pane.draw();
        assert!(
            !before
                .iter()
                .any(|node| node.element_id.as_deref() == Some("session-tunnel-pill")),
            "the premise: no pill before the tunnel read is answered ({name})"
        );
        let ordinary_stop = only_node(&before, Action::Stop.id()).bounds;
        assert_eq!(
            ordinary_stop.size.height,
            px(26.),
            "the ordinary toolbar is drawn"
        );
        pane.resize(650.);
        let without_pill = pane.draw();
        assert_whole_on_one_line(&without_pill);
        assert!(
            only_node(&without_pill, STRIP_ID).bounds.size.width > px(0.),
            "the scrollable strip has room without a pill ({name})"
        );
        pane.open_tunnel(&long_host());
        let nodes = pane.draw();
        assert_whole_on_one_line(&nodes);
        let mut controls: Vec<&str> = Action::ALL.iter().map(|action| action.id()).collect();
        controls.extend(CARETS);
        if environment {
            controls.push(ENVIRONMENT_ID);
        }
        for id in &controls {
            let node = only_node(&nodes, id);
            // Button disables an action by omitting its focus tracking and click listener.
            // The split carets still open the choices that can resume the environment.
            let frozen = name == "suspended"
                && [Action::Stop, Action::Restart, Action::Replace]
                    .iter()
                    .any(|action| action.id() == *id);
            assert_eq!(node.focus.is_some(), !frozen, "{id} focus handle ({name})");
            if frozen {
                assert!(!node.flags.click, "{id} takes no clicks while suspended");
            }
        }
        if environment {
            let control = only_node(&nodes, ENVIRONMENT_ID);
            assert!(
                control.bounds.size.width > px(0.)
                    && control.visible_bounds == control.bounds
                    && control.bounds.origin.x + control.bounds.size.width <= px(650.),
                "the environment's control is whole inside the pane ({name}): {:?}",
                control.bounds
            );
        }
        let pill = only_node(&nodes, "session-tunnel-pill").bounds;
        let first = only_node(&nodes, SMALLER_ID).bounds;
        assert!(
            pill.size.width >= px(154.) && pill.origin.x + pill.size.width <= first.origin.x,
            "the pill keeps its floor and ends left of the actions ({name}): pill {pill:?}, first action {first:?}"
        );
        assert_eq!(
            only_node(&nodes, "session-tunnel-pill").visible_bounds,
            pill,
            "the pill is drawn whole ({name})"
        );
        // The strip's floor beside the pill: neither row has room for all 112 pixels of it beside the pill at its
        // floor and the condensed actions, so it gives way, but only that far: the strip has every pixel the pill's
        // floor leaves, the pill no more than its floor, with the row's measured gap between them (the module docs of
        // `header/fit.rs`).
        let strip = only_node(&nodes, STRIP_ID).bounds;
        assert!(
            strip.size.width < px(STRIP_FLOOR_BESIDE_PILL),
            "the premise: the strip gives up part of its floor ({name}): {strip:?}"
        );
        let before_pill = pill.left() - strip.right();
        let after_pill = first.left() - pill.right();
        assert!(
            pill.size.width == px(154.)
                && (px(2.)..=px(6.)).contains(&before_pill)
                && (before_pill - after_pill).abs() <= px(1.),
            "the strip takes all the room the pill's floor leaves ({name}): strip {strip:?}, pill {pill:?}"
        );
        let stop = only_node(&nodes, Action::Stop.id()).bounds;
        if matches!(name, "sandbox" | "suspended") {
            let combined = only_node(&nodes, Action::Stop.id());
            assert_eq!(combined.label.as_deref(), Some("Stop & suspend"));
            assert_eq!(combined.flags.click, name == "sandbox");
            assert_eq!(
                only_node(&before, Action::Stop.id()).label.as_deref(),
                Some("Stop and suspend")
            );
        }
        assert_eq!(
            stop.size.height,
            px(21.),
            "the pill forces condensed actions"
        );
        if environment {
            assert_eq!(
                only_node(&nodes, ENVIRONMENT_ID).bounds.size.height,
                px(23.)
            );
        }
        assert!(
            stop.size.width + px(16.) < ordinary_stop.size.width,
            "Stop is condensed ({name}): {stop:?}, ordinary {ordinary_stop:?}"
        );
        for _ in 0..3 {
            let again = pane.draw();
            assert_eq!(
                (
                    only_node(&again, Action::Stop.id()).bounds,
                    only_node(&again, "session-tunnel-pill").bounds
                ),
                (stop, pill),
                "the next frame keeps the look ({name})"
            );
        }
        pane.resize(1400.);
        let wide = pane.draw();
        assert_eq!(
            only_node(&wide, Action::Stop.id()).bounds.size,
            ordinary_stop.size,
            "a wide pane brings the ordinary look back ({name})"
        );
        pane.resize(650.);
        let narrow = pane.draw();
        assert_eq!(
            only_node(&narrow, Action::Stop.id()).bounds,
            stop,
            "narrowed again, the row condenses again ({name})"
        );
    }
}

/// The old app condensed its actions only for measured pressure: "a wide row keeps its ordinary spacing even with
/// tunnels" (the old stylesheet's comment on `.actions-compact`). Even with only the Agent tab, the strip needs to
/// take the free width or the pill would follow New terminal across the row (R-VH1YW).
///
/// At 1400 pixels, opening a tunnel to a very long host name leaves New terminal beside the Agent tab and keeps
/// Stop, Restart and their spacing unchanged. The pill sits across the usual six-pixel gap from the actions.
#[test]
fn a_wide_pane_keeps_the_ordinary_actions_beside_a_pill() {
    use crate::terminal::set::{ADD_ID, AGENT_TAB_ID, STRIP_FLOOR_BESIDE_PILL, STRIP_ID};
    let check_placement = |nodes: &[gpui::DriverNode]| {
        let strip = only_node(nodes, STRIP_ID).bounds;
        let last = only_node(nodes, AGENT_TAB_ID).bounds;
        let add = only_node(nodes, ADD_ID).bounds;
        // A 1-pixel divider with a 2-pixel margin and a 4-pixel strip gap on each side.
        assert!(
            (add.left() - last.right() - px(13.)).abs() < px(1.) && add.right() < strip.right(),
            "New terminal follows the last tab with room to spare: {last:?}, {add:?}, {strip:?}"
        );
    };
    let mut pane = RealPane::open(1400., remote_session());
    let before = pane.draw();
    let gap = |nodes: &[gpui::DriverNode]| {
        let stop = only_node(nodes, Action::Stop.id()).bounds;
        let restart = only_node(nodes, Action::Restart.id()).bounds;
        (
            stop.size.width,
            restart.size.width,
            restart.origin.x - (stop.origin.x + stop.size.width),
        )
    };
    let ordinary = gap(&before);
    check_placement(&before);
    pane.open_tunnel(&long_host());
    let nodes = pane.draw();
    let pill = only_node(&nodes, "session-tunnel-pill").bounds;
    assert_eq!(
        gap(&nodes),
        ordinary,
        "the actions keep their ordinary look"
    );
    let strip = only_node(&nodes, STRIP_ID).bounds;
    assert!(
        strip.size.width >= px(STRIP_FLOOR_BESIDE_PILL)
            && strip.origin.x + strip.size.width <= pill.origin.x,
        "the strip keeps its floor beside the pill: strip {strip:?}, pill {pill:?}"
    );
    check_placement(&nodes);
    let actions = only_node(&nodes, "session-header-actions").bounds;
    assert!(
        (actions.left() - pill.right() - px(6.)).abs() < px(1.),
        "the pill stays beside the actions: {pill:?}, actions {actions:?}"
    );
}

/// The strip grows to keep the pill beside the actions (R-VH1YW), but a short row still takes width from the strip
/// and the pill in proportion to their content, as the old app's `.tab-strip { flex: 0 1 auto; min-width: 112px }`
/// did, and the 112-pixel floor keeps a strip with little content from shrinking below it while the pill has width to
/// give. A strip that grew with no basis of its own (`flex_1`) would leave the pill its whole content width until the
/// strip was down to its floor; a floor that went missing would let a short strip shrink below 112 pixels beside a pill
/// still wider than its own 154-pixel floor. Specified: with one tunnel to a very long host name, narrowing the pane
/// from 1399 pixels in 10-pixel steps down to 709: for a container environment's session with no shell tabs (a strip
/// whose content is narrower than its floor), at every width where the pill is wider than 154 pixels the strip is at
/// least 112 pixels wide, and at some such width exactly 112; and for the same session with two shell tabs, at the
/// first width where the pill is narrower than it was at the start, the strip is wider than 112 pixels.
#[test]
fn a_short_row_shares_its_width_with_the_strip_down_to_its_floor() {
    use crate::terminal::set::{STRIP_FLOOR_BESIDE_PILL, STRIP_ID};
    let floor = px(STRIP_FLOOR_BESIDE_PILL);
    // Each width of the sweep with the strip's and the pill's widths there, after the pill's widest.
    let sweep = |snapshot: Vec<CollectionState>| {
        let mut pane = RealPane::open(1400., snapshot);
        pane.draw();
        pane.open_tunnel(&long_host());
        let widest = only_node(&pane.draw(), "session-tunnel-pill")
            .bounds
            .size
            .width;
        let widths: Vec<(u32, gpui::Pixels, gpui::Pixels)> = (709..1400)
            .rev()
            .step_by(10)
            .map(|width| {
                pane.resize(width as f32);
                let nodes = pane.draw();
                (
                    width,
                    only_node(&nodes, STRIP_ID).bounds.size.width,
                    only_node(&nodes, "session-tunnel-pill").bounds.size.width,
                )
            })
            .collect();
        (widest, widths)
    };

    let (_, bare) = sweep(environment_session());
    let beside_a_wide_pill: Vec<_> = bare
        .iter()
        .filter(|(_, _, pill)| *pill > px(154.))
        .collect();
    for (width, strip, pill) in &beside_a_wide_pill {
        assert!(
            *strip >= floor - px(0.5),
            "at {width} pixels a tabless strip keeps its floor beside a pill above its own: strip {strip:?}, pill \
             {pill:?}"
        );
    }
    assert!(
        beside_a_wide_pill
            .iter()
            .any(|(_, strip, _)| (*strip - floor).abs() < px(0.5)),
        "some width holds a tabless strip at exactly its floor: {bare:?}"
    );

    let (widest, tabbed) = sweep(environment_session_with_tabs(&["t1", "t2"]));
    let (width, strip, pill) = tabbed
        .iter()
        .find(|(_, _, pill)| *pill < widest - px(1.))
        .copied()
        .unwrap_or_else(|| panic!("the premise: some width narrows the pill: {tabbed:?}"));
    assert!(
        strip > floor + px(1.),
        "the pill gives up width while the strip still has more than its floor, at {width} pixels: strip {strip:?}, \
         pill {pill:?} (widest {widest:?})"
    );
}

/// Opening more terminals than fit used to leave New terminal at the end of the tabs, scrolled out of view, so the user
/// could not reach it to open another (TODO.md's "Keep the new-terminal button reachable when terminal tabs
/// overflow"). While tabs overflow, the strip keeps New terminal at the right and the main tab at the left
/// (R-VH1YW). Specified: in a 900-pixel pane, for a container
/// environment's session with twelve shell tabs, the last tab is not wholly visible (the premise: the tabs overflow the
/// strip), while New terminal is drawn whole, ends inside the strip, and ends left of the first text size control; and
/// the Agent tab is drawn whole, starting the strip, outside the part that scrolls, which holds the last shell tab.
#[test]
fn many_tabs_keep_new_terminal_in_view_at_the_strips_end() {
    use crate::terminal::set::{ADD_ID, AGENT_TAB_ID, STRIP_ID, STRIP_TABS_ID, tab_element_id};
    use crate::terminal::text_size::SMALLER_ID;
    let ids: Vec<String> = (1..=12).map(|n| format!("t{n}")).collect();
    let tabs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut pane = RealPane::open(900., environment_session_with_tabs(&tabs));
    let nodes = pane.draw();
    let last = only_node(&nodes, &tab_element_id("t12"));
    assert!(
        last.visible_bounds.size.width < last.bounds.size.width,
        "the premise: the tabs overflow the strip: last tab {:?}, visible {:?}",
        last.bounds,
        last.visible_bounds
    );
    let strip = only_node(&nodes, STRIP_ID).bounds;
    let add = only_node(&nodes, ADD_ID);
    let first_action = only_node(&nodes, SMALLER_ID).bounds;
    assert!(
        add.visible_bounds == add.bounds
            && add.bounds.size.width > px(0.)
            && add.bounds.right() <= strip.right() + px(0.5)
            && add.bounds.right() <= first_action.left(),
        "New terminal is whole, inside the strip and left of the actions: New terminal {:?}, visible {:?}, strip \
         {strip:?}, first action {first_action:?}",
        add.bounds,
        add.visible_bounds
    );
    let agent = only_node(&nodes, AGENT_TAB_ID);
    assert!(
        agent.visible_bounds == agent.bounds
            && (agent.bounds.left() - strip.left()).abs() < px(0.5)
            && !drawn_under(&nodes, AGENT_TAB_ID, STRIP_TABS_ID),
        "the Agent tab is whole, starts the strip and is pinned: Agent {:?}, visible {:?}, strip {strip:?}",
        agent.bounds,
        agent.visible_bounds
    );
    assert!(
        drawn_under(&nodes, &tab_element_id("t12"), STRIP_TABS_ID),
        "a shell tab is in the part that scrolls, so the Agent tab's place outside it means something"
    );
}

/// Whether the element `id` in `nodes` is drawn under the element `ancestor`, by the frame's own parent links: here,
/// whether a strip control sits in the part that scrolls or at a pinned end.
fn drawn_under(nodes: &[gpui::DriverNode], id: &str, ancestor: &str) -> bool {
    let mut at = nodes
        .iter()
        .position(|node| node.element_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("{id} was not drawn"));
    while let Some(parent) = nodes[at].parent {
        if nodes[parent].element_id.as_deref() == Some(ancestor) {
            return true;
        }
        at = parent;
    }
    false
}

/// The terminal strip's overflow controls take width from its tabs, and beside a tunnel pill the row shares a short
/// width between the strip and the pill in proportion to their content, so controls that only added to the strip's
/// content would widen it and might let the tabs fit again: they would then come and go on alternate frames, or stay
/// with nothing hidden (the overflowing-tabs plan: they must neither oscillate nor stick). The strip gives back their
/// width while they show (`terminal::set`'s `Overflow`). Specified: for a container environment's session with four
/// shell tabs beside a one-tunnel pill to a very long host name, at every fifth pane width from 1400 down to 710
/// pixels, two successive draws agree on whether the controls show; where they show (in the pinned layout) the tabs,
/// first tab's start to last tab's end, are wider than the room they would have without them (the visible part and the
/// controls' place, less a pixel's slack), and where they do not, the tabs fit the visible part, unless that part is
/// the narrowest pinned tier's, with no room for the all-tabs button beside a control's width of tabs; and the sweep
/// finds both cases (the premise).
#[test]
fn overflow_controls_settle_beside_a_pill_at_every_width() {
    use crate::terminal::set::{
        AGENT_TAB_ID, MENU_ROOM, OVERFLOW_CONTROLS_ID, PINNED_TABS_FLOOR, STRIP_TABS_ID,
        tab_element_id,
    };
    let mut pane = RealPane::open(
        1400.,
        environment_session_with_tabs(&["t1", "t2", "t3", "t4"]),
    );
    pane.draw();
    pane.open_tunnel(&long_host());
    let (first_tab, last_tab) = (tab_element_id("t1"), tab_element_id("t4"));
    let shows = |nodes: &[gpui::DriverNode]| {
        nodes
            .iter()
            .any(|node| node.element_id.as_deref() == Some(OVERFLOW_CONTROLS_ID))
    };
    let (mut shown, mut hidden) = (0, 0);
    for width in (710..=1400).rev().step_by(5) {
        pane.resize(width as f32);
        let before = shows(&pane.draw());
        let nodes = pane.draw();
        assert_eq!(
            before,
            shows(&nodes),
            "the controls settle at {width} pixels"
        );
        if drawn_under(&nodes, AGENT_TAB_ID, STRIP_TABS_ID) {
            continue;
        }
        let viewport = only_node(&nodes, STRIP_TABS_ID).bounds;
        let tabs = only_node(&nodes, &last_tab).bounds.right()
            - only_node(&nodes, &first_tab).bounds.left();
        if before {
            let controls = only_node(&nodes, OVERFLOW_CONTROLS_ID).bounds;
            assert!(
                tabs > controls.right() - viewport.left() - px(1.5),
                "at {width} pixels the tabs ({tabs:?}) would not fit without the controls: visible {viewport:?}, \
                 controls {controls:?}"
            );
            shown += 1;
        } else {
            // A strip in the narrowest pinned tier has no room for the controls, and keeps its tabs' floor instead.
            let no_room = viewport.size.width < px(PINNED_TABS_FLOOR + MENU_ROOM + 0.5);
            assert!(
                tabs <= viewport.size.width + px(0.5) || no_room,
                "at {width} pixels the tabs ({tabs:?}) fit without controls: visible {viewport:?}"
            );
            hidden += 1;
        }
    }
    assert!(
        shown > 0 && hidden > 0,
        "the premise: the sweep crosses the overflow, {shown} widths with controls, {hidden} without"
    );
}

/// R-57121 keeps the tunnel pill fully visible down to a 650-pixel pane, and a pill counting two or more tunnels has
/// no floor of its own (unlike one showing a mapping, which shrinks to 154 pixels by cutting the host's name): any
/// width it gives up cuts its words. So beside such a pill the strip's floor must leave the pill its whole content
/// width, not its floor of nothing, or the strip's 112 pixels squeeze it (to 58 of its 100 pixels, measured), and the
/// pill must keep that width as a floor of its own, or it shrinks alongside the strip (to 88). Specified: for a
/// container environment's session whose terminal lists two tunnels, the pill drawn in a 1400-pixel pane (where
/// nothing presses on it) has the same width when the pane is narrowed to 650 pixels; there it is drawn whole and ends
/// left of the first action, and the strip ends the row's 6-pixel gap left of it.
#[test]
fn a_count_pill_at_650_pixels_keeps_its_whole_width() {
    use crate::terminal::set::STRIP_ID;
    use crate::terminal::text_size::SMALLER_ID;
    let mut pane = RealPane::open(1400., environment_session());
    pane.draw();
    pane.open_tunnels(&long_host(), 2);
    let wide = only_node(&pane.draw(), "session-tunnel-pill").bounds;
    pane.resize(650.);
    let nodes = pane.draw();
    let pill = only_node(&nodes, "session-tunnel-pill");
    let first = only_node(&nodes, SMALLER_ID).bounds;
    let strip = only_node(&nodes, STRIP_ID).bounds;
    assert!(
        pill.bounds.size.width < px(154.),
        "the premise: the pill is a count, narrower than a mapping's floor: {:?}",
        pill.bounds
    );
    assert_eq!(
        pill.bounds.size.width, wide.size.width,
        "the pill keeps its whole width at 650 pixels: {:?}, at 1400 {wide:?}",
        pill.bounds
    );
    assert!(
        pill.visible_bounds == pill.bounds && pill.bounds.right() <= first.origin.x,
        "the pill is drawn whole, left of the first action: {:?}, visible {:?}, first action {first:?}",
        pill.bounds,
        pill.visible_bounds
    );
    assert_eq!(
        strip.right() + px(6.),
        pill.bounds.origin.x,
        "the strip ends the gap left of the pill: strip {strip:?}"
    );
}

/// R-57121 keeps every control of the top row keyboard reachable from a 650-pixel pane, and the tab strip is the part
/// of the row that scrolls rather than drops a control. Beside a pill at 650 pixels, an environment session's strip
/// gives up nearly all of its 112-pixel floor (`header/fit.rs`), leaving it narrower than a single tab, so its controls
/// stay usable only through that scrolling: one that took focus out of view would be invisible. Specified: in a
/// 650-pixel pane, for a container environment's session with one shell tab, once the terminal lists one tunnel to a
/// very long host name, the strip is narrower than its Agent tab alone; too narrow to pin its ends, it draws the Agent
/// tab and New terminal inside the part that scrolls (`TerminalSet`'s narrow-strip fallback: pinned, an Agent tab
/// wider than the strip would leave the shell tab no room at all); the Agent tab, the shell tab, its × and New
/// terminal are each drawn once and track a focus handle; pressing Tab from where focus starts reaches each of them
/// within 40 presses (their order is the terminal set's tests',
/// `tab_reaches_each_tab_then_its_close_then_new_terminal`). Each focused control reveals a recognizable portion,
/// including the centered marks on × and New terminal. The × sits a few pixels into the start of an item wider than
/// the strip, so scrolling to the item alone would leave most of it out of a strip this narrow; it is lined up with the
/// strip's own edge instead (`TerminalSet::reveal_close`). Whether the focused × shows is the terminal set's tests'
/// (`keyboard_focus_on_a_tab_or_its_close_shows_the_close`).
#[test]
fn a_narrowed_strip_keeps_its_tabs_reachable_at_650_pixels() {
    use crate::terminal::set::{
        ADD_ID, AGENT_TAB_ID, STRIP_ID, STRIP_TABS_ID, close_element_id, tab_element_id,
    };
    let mut pane = RealPane::open(650., environment_session_with_tabs(&["t1"]));
    pane.draw();
    pane.open_tunnel(&long_host());
    let nodes = pane.draw();
    only_node(&nodes, "session-tunnel-pill");
    let strip = only_node(&nodes, STRIP_ID).bounds;
    let agent = only_node(&nodes, AGENT_TAB_ID).bounds;
    assert!(
        strip.size.width < agent.size.width,
        "the premise: the strip is narrower than its Agent tab alone: strip {strip:?}, Agent {agent:?}"
    );
    for id in [AGENT_TAB_ID, ADD_ID] {
        assert!(
            drawn_under(&nodes, id, STRIP_TABS_ID),
            "{id} falls back into the part that scrolls"
        );
    }
    let close = close_element_id("t1");
    let controls = [
        AGENT_TAB_ID.to_owned(),
        tab_element_id("t1"),
        close.clone(),
        ADD_ID.to_owned(),
    ];
    for id in &controls {
        assert!(
            only_node(&nodes, id).focus.is_some(),
            "{id} is drawn and tracks a focus handle"
        );
    }
    let mut reached: Vec<String> = Vec::new();
    for _ in 0..40 {
        pane.tab();
        let nodes = pane.draw();
        let Some(focused) = nodes
            .iter()
            .find(|node| node.flags.focused && node.element_id.is_some())
        else {
            continue;
        };
        let id = focused.element_id.as_deref().unwrap_or_default().to_owned();
        if controls.contains(&id) {
            let visible = focused.visible_bounds;
            assert!(
                visible.size.width >= px(12.) && visible.size.height > px(0.),
                "{id}, focused, is scrolled into view: visible {visible:?}, bounds {:?}, strip {strip:?}",
                focused.bounds
            );
            if id == close || id == ADD_ID {
                let center = focused.bounds.center().x;
                assert!(
                    visible.left() < center && visible.right() > center,
                    "{id} reveals the center of its mark: visible {visible:?}, bounds {:?}",
                    focused.bounds
                );
            }
        }
        if controls.contains(&id) && !reached.contains(&id) {
            reached.push(id);
        }
        if reached.len() == controls.len() {
            break;
        }
    }
    assert_eq!(
        reached.len(),
        controls.len(),
        "Tab reaches each of the strip's controls; reached {reached:?}"
    );
}

/// A tunnel pill appears a few frames after a pane opens, and at 650 pixels it narrows the strip so far that the strip
/// changes layout, from pinning its ends to scrolling everything. The restored tab had been revealed in the pinned
/// layout, and the change kept the strip's offset, which in a strip that narrow left the tab past its end, wholly out of
/// view, against the overflowing-tabs plan's criterion that a restored tab is always scrolled into view. So a change of
/// layout reveals the chosen tab again; and since GPUI places that reveal against the viewport the frame before left,
/// which was the old layout's, the strip asks once more after a frame that moved the viewport (`TerminalSet::strip`).
/// Specified: in a 650-pixel pane, for a container environment's session with three shell tabs and Terminal 3
/// remembered, with the terminal's one tunnel (to a very long host name) listed before the pane first draws, once the
/// pane has drawn and settled, Terminal 3 is restored, the pill is drawn, and the strip is narrower than its Agent tab
/// and scrolls the Agent tab with the shell tabs (the premises: at the strip's start the Agent tab fills it and no shell
/// tab shows); the Agent tab is out of view, so the strip scrolled; and Terminal 3, wider than the strip, is drawn from
/// its start, at the scrolling part's left edge, with some of it visible.
#[test]
fn a_tab_restored_beside_a_pill_at_650_pixels_is_scrolled_into_view() {
    use crate::terminal::set::{
        AGENT_TAB_ID, STRIP_ID, STRIP_TABS_ID, remember_shown, tab_element_id,
    };
    let mut pane = RealPane::open_with(
        650.,
        environment_session_with_tabs(&["t1", "t2", "t3"]),
        |cx| remember_shown("a", "t3", cx),
    );
    pane.cx.run_until_parked();
    pane.open_tunnel(&long_host());
    pane.draw();
    let nodes = pane.draw();
    assert_eq!(
        pane.chosen().as_deref(),
        Some("t3"),
        "the premise: restored"
    );
    only_node(&nodes, "session-tunnel-pill");
    let strip = only_node(&nodes, STRIP_ID).bounds;
    let agent = only_node(&nodes, AGENT_TAB_ID);
    assert!(
        strip.size.width < agent.bounds.size.width
            && drawn_under(&nodes, AGENT_TAB_ID, STRIP_TABS_ID),
        "the premise: the strip is narrower than its Agent tab and scrolls it: strip {strip:?}, Agent {:?}",
        agent.bounds
    );
    assert!(
        agent.visible_bounds.size.width <= px(0.),
        "the strip scrolled away from its start: Agent {:?}, visible {:?}",
        agent.bounds,
        agent.visible_bounds
    );
    let tabs = only_node(&nodes, STRIP_TABS_ID).bounds;
    let t3 = only_node(&nodes, &tab_element_id("t3"));
    assert!(
        t3.visible_bounds.size.width > px(0.) && (t3.bounds.left() - tabs.left()).abs() < px(0.5),
        "the restored tab is drawn from its start at the strip's edge: Terminal 3 {:?}, visible {:?}, scrolling \
         part {tabs:?}",
        t3.bounds,
        t3.visible_bounds
    );
}

/// The overflowing-tabs plan asks for a tab New terminal opens to be scrolled into view on the very frame it first
/// enters the strip's layout, not a frame later: until then the user would see the new shell's terminal with no tab
/// for it. GPUI places the reveal against that frame's item positions, so it lands at once whenever the frame leaves
/// the strip's visible part where the last one did (`TerminalSet::reveal_chosen`); a later frame would hide a reveal
/// that missed, so this draws only the one. Specified: in a 1400-pixel pane (whose strip is wider than a tab), for a
/// container environment's session with twenty shell tabs (the premise: the last is not wholly visible), New terminal's
/// request answered with t21 and the row then listing t1 to t21, the one frame drawn after that shows t21 chosen (the
/// premise) and its tab drawn whole.
#[test]
fn a_tab_new_terminal_opens_is_whole_in_the_first_frame_that_draws_it() {
    use crate::terminal::set::{TerminalSet, tab_element_id};
    let mut ids: Vec<String> = (1..=20).map(|n| format!("t{n}")).collect();
    let tabs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut pane = RealPane::open(1400., environment_session_with_tabs(&tabs));
    let nodes = pane.draw();
    let last = only_node(&nodes, &tab_element_id("t20"));
    assert!(
        last.visible_bounds.size.width < last.bounds.size.width,
        "the premise: the tabs overflow the strip: last tab {:?}, visible {:?}",
        last.bounds,
        last.visible_bounds
    );
    let set = pane.terminal_set();
    pane.cx
        .update_window(pane.window, |_, window, cx| {
            TerminalSet::open_from_shortcut(&set, window, cx)
        })
        .unwrap();
    pane.cx.run_until_parked();
    // The fake helm answers in order: whatever the pane sent before New terminal's request succeeds with no body.
    let mut opened = false;
    for command in pane.fake.commands() {
        if command.method == Method::Post && command.path == "/api/sessions/a/tabs" {
            opened = true;
            pane.fake
                .reply(command.id, 200, Some(json!({ "tab": { "id": "t21" } })));
        } else {
            pane.fake.reply(command.id, 200, None);
        }
    }
    assert!(opened, "the premise: New terminal sent its request");
    pane.cx.run_until_parked();
    ids.push("t21".to_owned());
    let tabs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let sessions = environment_session_with_tabs(&tabs).remove(0);
    pane.fake.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: sessions.meta,
        upsert: sessions.entries,
        remove: Vec::new(),
    });
    pane.cx.run_until_parked();
    let nodes = pane.draw_once();
    assert_eq!(pane.chosen().as_deref(), Some("t21"), "the premise: chosen");
    let new = only_node(&nodes, &tab_element_id("t21"));
    assert!(
        new.visible_bounds == new.bounds && new.bounds.size.width > px(0.),
        "the new tab is whole in its first frame: {:?}, visible {:?}",
        new.bounds,
        new.visible_bounds
    );
}

/// The strip's floor beside a pill is the fit's to apply, and the row draws its left region without the fit when it
/// has no actions to fit: no store, no session row, or a Delete in flight, whose progress then shows in place of the
/// actions. Those rows were not part of the decision on the floor, so they keep the layout they had before it.
/// A running Delete is the one a user meets with a pill showing. The strip takes the region's free width either way,
/// so the floor's absence shows in the layout's shape rather than in a width: without the fit there is no floor box,
/// and the strip is the region's own child. Specified: in a 1400-pixel pane with **Skip session confirmations** on,
/// for a remote session, once the terminal lists one tunnel to a very long host name the strip is at least 112 pixels
/// wide and sits in a floor box inside the region (the floor applies while the actions show); once the header's Delete
/// is sent and left unanswered, the Delete's progress and the pill are drawn, no action is, the strip is the region's
/// own child (no floor box) and still ends left of the pill.
#[test]
fn a_running_delete_draws_the_strip_beside_a_pill_without_its_floor() {
    use crate::terminal::set::{STRIP_FLOOR_BESIDE_PILL, STRIP_ID};
    // The element id of the strip's parent node in `nodes`, if it has one.
    let parent_of_strip = |nodes: &[gpui::DriverNode]| {
        let strip = only_node(nodes, STRIP_ID);
        strip
            .parent
            .and_then(|parent| nodes.get(parent))
            .and_then(|parent| parent.element_id.as_deref().map(str::to_owned))
    };
    let mut pane = RealPane::open(1400., remote_session_skipping(true));
    pane.draw();
    pane.open_tunnel(&long_host());
    let nodes = pane.draw();
    let floored = only_node(&nodes, STRIP_ID).bounds;
    assert!(
        floored.size.width >= px(STRIP_FLOOR_BESIDE_PILL)
            && parent_of_strip(&nodes).as_deref() != Some(TABS_SLOT),
        "the premise: beside the pill and the actions the strip has its floor, in a box of its own: {floored:?}"
    );
    pane.header_action(Action::Delete);
    let nodes = pane.draw();
    assert!(
        pane.fake
            .commands()
            .iter()
            .any(|command| command.method == Method::Delete
                && command.path.starts_with("/api/sessions/a")),
        "the premise: the Delete was sent unasked and is unanswered"
    );
    only_node(&nodes, "session-header-delete-progress-a");
    only_node(&nodes, "session-tunnel-pill");
    for action in Action::ALL {
        assert!(
            !nodes
                .iter()
                .any(|node| node.element_id.as_deref() == Some(action.id())),
            "{action:?} gave way to the progress"
        );
    }
    assert_eq!(
        parent_of_strip(&nodes).as_deref(),
        Some(TABS_SLOT),
        "the strip is the region's own child: no floor box"
    );
    let strip = only_node(&nodes, STRIP_ID).bounds;
    let pill = only_node(&nodes, "session-tunnel-pill").bounds;
    assert!(
        strip.right() <= pill.left(),
        "the strip ends left of the pill: strip {strip:?}, pill {pill:?}"
    );
}

/// On a row with no actions to fit, neither the strip nor the pill is wrapped in a floor box, so the pill keeps its own
/// floor and the strip, which scrolls, gives way, as before floors existed. A box with no floor shrank alongside the
/// strip and let the pill spill out of it over the Delete's progress.
///
/// Spec: in a 650-pixel pane with **Skip session confirmations** on, for a remote session listing fifteen shell tabs,
/// once the terminal lists one tunnel to a very long host name and the header's Delete is confirmed (open tabs ask even
/// with the switch on), sent and left unanswered, the pill is at least 154 pixels wide and ends left of the Delete's
/// progress.
#[test]
fn a_running_delete_in_a_narrow_pane_keeps_the_pill_whole_beside_many_tabs() {
    let mut snapshot = remote_session_skipping(true);
    let tabs: Vec<Value> = (1..=15).map(|n| json!({ "id": format!("t{n}") })).collect();
    let row = snapshot
        .iter_mut()
        .flat_map(|collection| collection.entries.iter_mut())
        .find(|entry| entry.value.get("host").is_some() && entry.value.get("tabs").is_some())
        .expect("the premise: the snapshot holds session a's row");
    row.value["tabs"] = json!(tabs);
    let mut pane = RealPane::open(650., snapshot);
    pane.open_tunnel(&long_host());
    pane.draw();
    pane.header_action(Action::Delete);
    let asked = pane.draw();
    assert!(
        asked
            .iter()
            .any(|node| node.element_id.as_deref() == Some("prompt-confirm")),
        "the premise: Delete of a session with open tabs asks"
    );
    assert!(pane.enter(), "Enter on the question's Confirm confirms it");
    let sent: Vec<String> = pending(&mut pane.fake)
        .into_iter()
        .map(|(_, path, _)| path)
        .collect();
    assert_eq!(
        sent,
        ["/api/sessions/a"],
        "Enter confirmed the Delete, which is left unanswered"
    );
    let nodes = pane.draw();
    let progress = only_node(&nodes, "session-header-delete-progress-a").bounds;
    let pill = only_node(&nodes, "session-tunnel-pill").bounds;
    assert!(
        pill.size.width >= px(154.) && pill.origin.x + pill.size.width <= progress.origin.x,
        "the pill keeps its floor and ends left of the progress: pill {pill:?}, progress {progress:?}"
    );
}

/// R-57121's 650-pixel rule holds for an environment session too, whose header carries one more control, Suspend or
/// Resume, left of Stop, and whose pending states once widened that control until Delete was cut off (the review of
/// 2026-11-16 measured Delete 52 of 72 pixels visible while suspending). Specified: in a 650-pixel pane with an idle
/// session on a container host, the environment control, each of the five actions and both carets are drawn whole
/// inside the pane on one line while the host is connected (Suspend), suspending, suspended (Resume) and resuming.
/// Its height matches the toolbar's layout on every frame. The tunnel-pill case pins both condensed heights.
/// Starting a request keeps the width of the control that started it.
#[test]
fn an_environment_sessions_actions_stay_whole_in_a_650_pixel_pane() {
    use super::header::ENVIRONMENT_ID;
    use crate::session_list::environment_tests::{
        Provider, changing, connected, environment_host, registry, suspended_at,
    };
    use farhelm_proto::LifecycleDirection;
    let text_system = Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
        assets::UI_FONT,
    ));
    let mut cx =
        HeadlessAppContext::with_platform(text_system, Arc::new(assets::Assets), || Ok(None));
    cx.update(bootstrap::install).unwrap();
    let (mut fake, handle, events) = FakeHelm::new();
    let _connection = cx.update(|cx| crate::session::start(handle, events, None, cx));
    cx.run_until_parked();
    let mut snapshot = without_hosts(vec![entry(&idle("a"), 0)], false);
    snapshot.push(registry(&environment_host(
        Provider::Container,
        connected(),
    )));
    fake.connect(snapshot);
    cx.run_until_parked();
    let window = cx
        .open_window(size(px(650.), px(300.)), |window, cx| {
            let view = cx.new(|cx| {
                let list = cx.new(SessionList::new);
                let pane = cx.new(|cx| SessionPane::new(window, cx));
                PaneOnly {
                    pane,
                    _list: list,
                    root: root::attach(window, cx),
                }
            });
            cx.new(|cx| Root::new(view, window, cx))
        })
        .unwrap();
    let draw = |cx: &mut HeadlessAppContext| {
        for _ in 0..3 {
            cx.run_until_parked();
            cx.update_window(window.into(), |_, window, cx| {
                window.set_driver_enabled(true);
                window.draw(cx).clear(cx);
            })
            .unwrap();
        }
        cx.update_window(window.into(), |_, window, _| window.driver_nodes().to_vec())
            .unwrap()
    };
    let mut widths = Vec::new();
    for (name, state) in [
        ("connected", connected()),
        ("suspending", changing(LifecycleDirection::Suspending)),
        ("suspended", suspended_at(0)),
        ("resuming", changing(LifecycleDirection::Resuming)),
    ] {
        let host = environment_host(Provider::Container, state);
        fake.push(CollectionChanges {
            collection: Collection::Hosts,
            meta: registry(&host).meta,
            upsert: vec![registry(&host).entries.remove(1)],
            remove: Vec::new(),
        });
        for command in fake.commands() {
            fake.reply(command.id, 200, None);
        }
        let nodes = draw(&mut cx);
        assert_whole_on_one_line(&nodes);
        let control = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(ENVIRONMENT_ID))
            .unwrap_or_else(|| panic!("the environment control is drawn ({name})"));
        let stop = drawn_node(&nodes, Action::Stop).bounds;
        let bounds = control.bounds;
        assert!(
            bounds.size.width > px(0.)
                && control.visible_bounds == bounds
                && bounds.origin.x >= px(0.)
                && bounds.origin.x + bounds.size.width <= stop.origin.x,
            "the control is whole and left of Stop ({name}): {bounds:?}, visible {:?}",
            control.visible_bounds
        );
        assert_eq!(
            bounds.center().y,
            stop.center().y,
            "centered on the actions' line ({name})"
        );
        let expected_height = match f32::from(stop.size.height) {
            21. => px(23.),
            26. => px(26.),
            height => panic!("unexpected Stop height {height} ({name})"),
        };
        assert_eq!(
            bounds.size.height, expected_height,
            "the environment control keeps its layout's height ({name})"
        );
        widths.push((name, bounds.size.width));
    }
    let (_, suspend) = widths[0];
    let (_, resume) = widths[2];
    assert_eq!(
        widths[1].1, suspend,
        "suspending keeps Suspend's width: {widths:?}"
    );
    assert_eq!(
        widths[3].1, resume,
        "resuming keeps Resume's width: {widths:?}"
    );
}

// ---- The terminal text size ----------------------------------------------------------------------------------------

/// A snapshot with session `a` open and the shared `terminal_text_size` preference at `points` (unset for `None`).
fn sized(points: Option<u32>) -> Vec<CollectionState> {
    let mut snapshot = snapshot_of(vec![entry(&session("a"), 0)], false);
    if let Some(points) = points {
        snapshot[1].entries[0].value["terminal_text_size"] = json!(points);
    }
    snapshot
}

/// Push the shared `terminal_text_size` preference at `points`, as the helm does once it stores a write, with session
/// `a` still the last visited.
fn push_size(fake: &mut FakeHelm, points: u32, cx: &mut VisualTestContext) {
    let mut preferences = preferences_entry(&["a"], false);
    preferences.value["terminal_text_size"] = json!(points);
    fake.push(CollectionChanges {
        collection: Collection::Preferences,
        meta: meta(&[PREFERENCES_KEY]),
        upsert: vec![preferences],
        remove: Vec::new(),
    });
    test_support::settle(cx);
}

/// The size the group's readout paints.
fn readout(cx: &mut VisualTestContext) -> String {
    let nodes = frame(cx);
    let at = nodes
        .iter()
        .position(|node| node.element_id.as_deref() == Some(crate::terminal::text_size::READOUT_ID))
        .expect("the readout is drawn");
    nodes
        .iter()
        .enumerate()
        .filter(|(index, node)| *index == at || node.parent == Some(at))
        .flat_map(|(_, node)| node.texts.iter().map(|text| text.text.to_string()))
        .collect()
}

/// The text size writes the window sent since the last call, by their ids and sizes, left unanswered; anything else it
/// sent (a seen mark) is answered with success at once.
pub(super) fn size_writes(fake: &mut FakeHelm) -> Vec<(u64, Value)> {
    let mut found = Vec::new();
    for command in fake.commands() {
        let body = command.body.clone().unwrap_or_default();
        if command.method == Method::Put
            && command.path == "/api/preferences"
            && body.get("terminal_text_size").is_some()
        {
            found.push((command.id, body["terminal_text_size"].clone()));
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    found
}

/// R-1G35Z: the magnifier − / + buttons "step every open terminal's text size together ...
/// within a fixed range", with the display-only readout between them following every change; the size is the helm's
/// shared preference, unset meaning 14 points. The size must show the step at once and survive the helm's answer, or a
/// press would flicker back until the push lands, and a held key would step from a stale size. Specified: with the
/// preference unset the readout shows 14; Larger sends `terminal_text_size: 15` and shows 15 before any answer; with
/// the helm's push of 15 and its answer it still shows 15; two quick Smaller presses send 14 then 13 and show 13; the
/// answer to the first alone leaves 13 shown; the push of 13 and the second answer leave 13.
#[gpui::test]
fn the_text_size_buttons_step_the_shared_size_and_the_readout_follows(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, sized(None));
    size_writes(&mut fake);
    assert_eq!(readout(cx), "14", "unset is the old default");

    test_support::click(cx, crate::terminal::text_size::LARGER_ID);
    let writes = size_writes(&mut fake);
    assert_eq!(
        writes
            .iter()
            .map(|(_, size)| size.clone())
            .collect::<Vec<_>>(),
        [json!(15)]
    );
    assert_eq!(readout(cx), "15", "the step shows before the helm answers");
    push_size(&mut fake, 15, cx);
    fake.reply(writes[0].0, 204, None);
    test_support::settle(cx);
    assert_eq!(readout(cx), "15");

    test_support::click(cx, crate::terminal::text_size::SMALLER_ID);
    test_support::click(cx, crate::terminal::text_size::SMALLER_ID);
    let writes = size_writes(&mut fake);
    assert_eq!(
        writes
            .iter()
            .map(|(_, size)| size.clone())
            .collect::<Vec<_>>(),
        [json!(14), json!(13)],
        "the second press steps from the first's size, not the stored one"
    );
    assert_eq!(readout(cx), "13");
    fake.reply(writes[0].0, 204, None);
    test_support::settle(cx);
    assert_eq!(
        readout(cx),
        "13",
        "an answer to an earlier step leaves the latest held"
    );
    push_size(&mut fake, 13, cx);
    fake.reply(writes[1].0, 204, None);
    test_support::settle(cx);
    assert_eq!(readout(cx), "13");
}

/// A refused or failed write must not leave the terminals at a size the helm never stored, which the next start would
/// disagree with: the hold ends with the helm's answer whatever it is, and the size falls back to the stored one.
/// Specified: at a stored 16, Larger shows 17; the helm's refusal brings back 16 and nothing more is sent.
#[gpui::test]
fn a_refused_text_size_falls_back_to_the_stored_one(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, sized(Some(16)));
    size_writes(&mut fake);
    assert_eq!(readout(cx), "16");
    test_support::click(cx, crate::terminal::text_size::LARGER_ID);
    let writes = size_writes(&mut fake);
    assert_eq!(writes.len(), 1);
    assert_eq!(readout(cx), "17");
    fake.reply(
        writes[0].0,
        400,
        Some(json!({"error": "terminal_text_size out of range"})),
    );
    test_support::settle(cx);
    assert_eq!(readout(cx), "16", "back to what the helm stores");
    assert_eq!(size_writes(&mut fake), []);
}

/// The range is fixed (9 to 28 points, the glyph atlas's bound), and the helm refuses a size outside it, so a step past
/// an end must send nothing rather than a write certain to be refused. A stored size outside the range (an older or
/// foreign client) draws at the default rather than at a size the terminal was never meant to take. Specified: at 28,
/// Larger sends nothing and the readout stays 28. At 9, Smaller sends nothing and it stays 9. This holds for
/// shortcuts too, which reach the step even when the button is disabled. A stored 40 reads 14.
#[gpui::test]
fn the_text_size_stops_at_the_ends_of_its_range(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, sized(Some(28)));
    size_writes(&mut fake);
    assert!(cx.update(|_, cx| crate::terminal::text_size::any_terminal_open(cx)));
    test_support::click(cx, crate::terminal::text_size::LARGER_ID);
    cx.dispatch_action(crate::actions::IncreaseTerminalTextSize);
    test_support::settle(cx);
    assert_eq!(size_writes(&mut fake), [], "nothing past the top");
    assert_eq!(readout(cx), "28");
    push_size(&mut fake, 9, cx);
    assert_eq!(readout(cx), "9");
    test_support::click(cx, crate::terminal::text_size::SMALLER_ID);
    cx.dispatch_action(crate::actions::DecreaseTerminalTextSize);
    test_support::settle(cx);
    assert_eq!(size_writes(&mut fake), [], "nothing past the bottom");
    assert_eq!(readout(cx), "9");
    push_size(&mut fake, 40, cx);
    assert_eq!(
        readout(cx),
        "14",
        "a stored size out of range draws at the default"
    );
}

/// A no-op at either end looks like a broken button. Both pointer and screen reader users should
/// get the reason, and the button should work again as soon as the readout moves off that limit,
/// even before the helm has answered the step.
#[gpui::test]
fn the_text_size_buttons_explain_the_limits_and_reenable_after_a_step(cx: &mut TestAppContext) {
    use crate::terminal::text_size::{LARGER_ID, SMALLER_ID};

    let (mut fake, cx) = open_main(cx, sized(None));
    size_writes(&mut fake);
    for (limit, inside, button, other, label, reason) in [
        (
            9,
            10,
            SMALLER_ID,
            LARGER_ID,
            "Smaller terminal text",
            "Smallest text size",
        ),
        (
            28,
            27,
            LARGER_ID,
            SMALLER_ID,
            "Larger terminal text",
            "Largest text size",
        ),
    ] {
        push_size(&mut fake, limit, cx);
        assert_eq!(readout(cx), limit.to_string());
        let nodes = frame(cx);
        let unavailable = only_node(&nodes, button);
        assert!(unavailable.disabled);
        assert_eq!(
            unavailable.label.as_deref(),
            Some(crate::components::unavailable_name(label, reason).as_str())
        );
        assert_eq!(hover(cx, button).as_deref(), Some(reason));
        assert!(!only_node(&nodes, other).disabled);
        // Move off the disabled button so the next hover has to fetch its new help.
        let at = test_support::center(cx, other);
        cx.simulate_mouse_move(at, None, Modifiers::none());
        test_support::click(cx, other);
        assert_eq!(readout(cx), inside.to_string());
        let nodes = frame(cx);
        let available = only_node(&nodes, button);
        assert!(!available.disabled);
        assert_eq!(available.label.as_deref(), Some(label));
        assert!(hover(cx, button).unwrap().starts_with(label));

        let writes = size_writes(&mut fake);
        assert_eq!(writes.len(), 1);
        fake.reply(writes[0].0, 204, None);
        test_support::settle(cx);
    }
}

/// R-WQ1JJ: "While a terminal is open, the text size shortcut works wherever focus is"; with none open it has nothing
/// to size and must not write the shared preference behind the user's back. The chord's binding is the physical-key
/// table's (its own tests); this is what the action does once dispatched. Specified: with session `a`'s terminal open,
/// the Larger and Smaller actions dispatched to the window send 15 and then 14 (stepping from the held size). The
/// window without a terminal is the next test.
#[gpui::test]
fn the_text_size_shortcut_steps_only_while_a_terminal_is_open(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, sized(None));
    size_writes(&mut fake);
    assert!(
        cx.update(|_, cx| crate::terminal::text_size::any_terminal_open(cx)),
        "the premise: a terminal is open"
    );
    cx.dispatch_action(crate::actions::IncreaseTerminalTextSize);
    test_support::settle(cx);
    cx.dispatch_action(crate::actions::DecreaseTerminalTextSize);
    test_support::settle(cx);
    assert_eq!(
        size_writes(&mut fake)
            .into_iter()
            .map(|(_, size)| size)
            .collect::<Vec<_>>(),
        [json!(15), json!(14)]
    );
}

/// [`the_text_size_shortcut_steps_only_while_a_terminal_is_open`]'s other half, in a window with no session open, so
/// no terminal: the shortcut sends nothing.
#[gpui::test]
fn the_text_size_shortcut_does_nothing_without_a_terminal(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot_of(Vec::new(), false));
    size_writes(&mut fake);
    assert!(
        !cx.update(|_, cx| crate::terminal::text_size::any_terminal_open(cx)),
        "the premise: no terminal is open"
    );
    cx.dispatch_action(crate::actions::IncreaseTerminalTextSize);
    test_support::settle(cx);
    assert_eq!(size_writes(&mut fake), []);
}

/// A terminal opened while the size is not the default must start at that size: it takes a size change only when the
/// size moves, so one measured at the default would stay at 14 points while the readout said otherwise, until the next
/// step. Specified: with the shared preference stored at 20, the open session's terminal fits and draws its grid at the
/// font measured at 20 points.
#[gpui::test]
fn a_terminal_opens_at_the_current_text_size(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, sized(Some(20)));
    let (opened, wanted) = cx.update(|_, cx| {
        let opened: Vec<_> = crate::terminal::text_size::open_terminals(cx)
            .iter()
            .map(|terminal| terminal.read(cx).metrics())
            .collect();
        let wanted = crate::terminal::CellMetrics::measure(crate::terminal::TextSize::new(20), cx);
        (opened, wanted)
    });
    assert_eq!(opened.len(), 1, "the premise: the open session's terminal");
    assert!(Some(opened[0]) == wanted, "it opened at 20 points");
}

/// The text size buttons are pressed in runs (a few Smaller presses in a row), so they must not move under the
/// pointer when the readout between them goes from one digit to two, or the next press lands beside the button; and
/// the group is drawn again for every session, which must not put it somewhere else (old `terminal-tabs.spec.ts`,
/// "terminal text size readout survives switching sessions with fixed button positions"). The readout's fixed width is
/// what holds them still. Specified: with sessions a and b alike, a open and the stored size 9, Smaller and Larger are
/// drawn at the same bounds when the readout shows 9, after Larger shows 10, after the helm's push of 18, and after
/// choosing session b, whose readout shows 18 too.
#[gpui::test]
fn the_text_size_buttons_keep_their_places_as_the_readout_and_the_session_change(
    cx: &mut TestAppContext,
) {
    use crate::terminal::text_size::{LARGER_ID, SMALLER_ID};
    let mut snapshot = snapshot_of(
        vec![entry(&session("a"), 0), entry(&session("b"), 0)],
        false,
    );
    snapshot[1].entries[0].value["terminal_text_size"] = json!(9);
    let (mut fake, cx) = open_main(cx, snapshot);
    size_writes(&mut fake);
    assert_eq!(readout(cx), "9", "the premise: the stored size");
    let places = |cx: &mut VisualTestContext| {
        (
            test_support::bounds(cx, SMALLER_ID),
            test_support::bounds(cx, LARGER_ID),
        )
    };
    let at_nine = places(cx);

    test_support::click(cx, LARGER_ID);
    assert_eq!(readout(cx), "10", "the premise: two digits now");
    assert_eq!(places(cx), at_nine, "at 10");
    let writes = size_writes(&mut fake);
    assert_eq!(writes.len(), 1, "the premise: one write");
    push_size(&mut fake, 10, cx);
    fake.reply(writes[0].0, 204, None);
    push_size(&mut fake, 18, cx);
    assert_eq!(readout(cx), "18", "the premise: the pushed size");
    assert_eq!(places(cx), at_nine, "at 18");

    test_support::click(cx, "session-row-b");
    assert_eq!(selected(cx).as_deref(), Some("b"), "the premise: b is open");
    assert_eq!(readout(cx), "18");
    assert_eq!(places(cx), at_nine, "in session b");
}

/// A size change mid-command used to send the next Space to the button on Linux. Both buttons must leave
/// the terminal focused under either platform's rule, even when the size has already reached its limit.
/// Reaching a limit by keyboard must leave the next Enter or Space on that button. Sending it to
/// the terminal instead could run a command. Both unavailable buttons must still be tab stops.
#[gpui::test]
fn a_text_size_press_leaves_focus_on_the_terminal(cx: &mut TestAppContext) {
    use crate::terminal::text_size::{LARGER_ID, SMALLER_ID};

    let (mut fake, cx) = open_main(cx, sized(Some(28)));
    size_writes(&mut fake);
    for focuses in [false, true] {
        cx.update(|_, cx| focus::set_click_focuses_controls(focuses, cx));
        assert_eq!(readout(cx), "28");
        assert_eq!(focused_id(cx).as_deref(), Some("terminal-grid"));
        test_support::click(cx, LARGER_ID);
        assert_eq!(size_writes(&mut fake), [], "already at the limit");
        assert_eq!(focused_id(cx).as_deref(), Some("terminal-grid"));
        for (button, size) in [(SMALLER_ID, 27), (LARGER_ID, 28)] {
            test_support::click(cx, button);
            let writes = size_writes(&mut fake);
            assert_eq!(writes.len(), 1);
            assert_eq!(readout(cx), size.to_string());
            assert_eq!(focused_id(cx).as_deref(), Some("terminal-grid"));
            push_size(&mut fake, size, cx);
            fake.reply(writes[0].0, 204, None);
            test_support::settle(cx);
        }
    }

    // The terminal keeps the Tab key. Walk backwards with the coordinator's action, allowing room for
    // the lifecycle buttons between it and the size controls.
    for _ in 0..20 {
        cx.dispatch_action(crate::actions::FocusPreviousControl);
        if focused_id(cx).as_deref() == Some(LARGER_ID) {
            break;
        }
    }
    for (button, other, limit, inside) in [
        (LARGER_ID, SMALLER_ID, 28, 27),
        (SMALLER_ID, LARGER_ID, 9, 10),
    ] {
        if button == SMALLER_ID {
            push_size(&mut fake, limit, cx);
            assert_eq!(focused_id(cx).as_deref(), Some(LARGER_ID));
            cx.dispatch_action(crate::actions::FocusPreviousControl);
        }
        assert_eq!(readout(cx), limit.to_string());
        assert_eq!(focused_id(cx).as_deref(), Some(button));
        test_support::click(cx, other);
        assert_eq!(readout(cx), inside.to_string());
        assert_eq!(focused_id(cx).as_deref(), Some(button));
        test_support::keys(cx, "enter");
        assert_eq!(readout(cx), limit.to_string());
        assert_eq!(focused_id(cx).as_deref(), Some(button));
        assert!(only_node(&frame(cx), button).disabled);
        let writes = size_writes(&mut fake);
        assert_eq!(writes.len(), 2);
        test_support::keys(cx, "enter space");
        assert_eq!(focused_id(cx).as_deref(), Some(button));
        assert_eq!(size_writes(&mut fake), []);

        // Release the hold on the latest step so a pushed size can put us at the other limit.
        for (id, _) in writes {
            fake.reply(id, 204, None);
        }
        test_support::settle(cx);
    }
}

/// R-KG94Z: a step held ahead of the store is forgotten on a reset, as R-TH7YZ has the sidebar's hold forgotten, since
/// the reset drops the UI session (R-PFA82) and with it the reply that would end the hold. A hold that outlived the
/// reset would keep every terminal at a size the helm may never have stored, with nothing left to release it.
/// Specified: Larger shows 15 with its write unanswered; after the channel breaks and the reconnect's snapshot still
/// has the size unset, the readout shows 14 and the reopened terminal draws at the font measured at 14 points.
#[gpui::test]
fn a_reset_forgets_an_unanswered_text_size_step(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, sized(None));
    size_writes(&mut fake);
    test_support::click(cx, crate::terminal::text_size::LARGER_ID);
    assert_eq!(
        size_writes(&mut fake).len(),
        1,
        "the premise: one write, unanswered"
    );
    assert_eq!(readout(cx), "15");

    fake.break_channel();
    test_support::settle(cx);
    fake.connect(sized(None));
    test_support::settle(cx);
    size_writes(&mut fake);
    assert_eq!(readout(cx), "14", "the reset forgot the step");
    let (newest, wanted) = cx.update(|_, cx| {
        let newest = crate::terminal::text_size::open_terminals(cx)
            .last()
            .map(|terminal| terminal.read(cx).metrics());
        let wanted = crate::terminal::CellMetrics::measure(crate::terminal::TextSize::DEFAULT, cx);
        (newest, wanted)
    });
    assert!(
        newest.is_some() && newest == wanted,
        "the reopened terminal draws at 14 points"
    );
}

/// The text size group sits in the header's row of buttons, and a group taller than its neighbors reads as a different
/// control: the port's first group was 30 pixels against the buttons' 23, and the old app's was shorter than its
/// buttons, which the maintainer counted as a bug too (decided on 2026-11-16 that it matches them). The group's height
/// comes from `Button::toolbar_height`, so this also checks that figure against the drawn buttons.
///
/// Spec: in a 1400-pixel pane for a remote session with no tunnel pill, the toolbar uses 26-pixel buttons. A long
/// tunnel mapping in a 650-pixel pane brings Stop down to 21 pixels. The text size group's cells line up with Stop
/// in both rows, with a one-pixel gap on each side of the readout.
#[test]
fn the_text_size_group_is_as_tall_as_the_header_buttons_in_both_looks() {
    use crate::components::Condensed;
    use crate::terminal::text_size::{GROUP_ID, LARGER_ID, READOUT_ID, SMALLER_ID};
    let check = |look: &str, nodes: &[gpui::DriverNode], condensed: Option<Condensed>| {
        let stop = only_node(nodes, Action::Stop.id()).bounds;
        assert_eq!(
            stop.size.height,
            if condensed.is_some() {
                px(21.)
            } else {
                px(26.)
            },
            "the premise: Stop is drawn in the {look} look"
        );
        let group = only_node(nodes, GROUP_ID).bounds;
        assert_eq!(
            (group.top(), group.bottom()),
            (stop.top(), stop.bottom()),
            "the {look} text size group spans Stop's height: group {group:?}, Stop {stop:?}"
        );
        let smaller = only_node(nodes, SMALLER_ID).bounds;
        let readout = only_node(nodes, READOUT_ID).bounds;
        let larger = only_node(nodes, LARGER_ID).bounds;
        assert_eq!(readout.left() - smaller.right(), px(1.));
        assert_eq!(larger.left() - readout.right(), px(1.));
        for cell in [smaller, readout, larger] {
            assert_eq!(
                (cell.top(), cell.bottom()),
                (group.top(), group.bottom()),
                "the {look} cells fill the group"
            );
        }
    };

    let mut wide = RealPane::open(1400., remote_session());
    let nodes = wide.draw();
    assert!(
        !nodes
            .iter()
            .any(|node| node.element_id.as_deref() == Some("session-tunnel-pill")),
        "the premise: no pill in the ordinary look"
    );
    check("ordinary", &nodes, None);

    let mut narrow = RealPane::open(650., remote_session());
    narrow.draw();
    narrow.open_tunnel(&long_host());
    let nodes = narrow.draw();
    only_node(&nodes, "session-tunnel-pill");
    check("condensed", &nodes, Some(Condensed::Words));
}

/// Stop can act without a question. Raising the window over it must send nothing,
/// while a fresh click still stops the session shown under the pointer.
#[gpui::test]
fn activation_click_cannot_stop_a_session(cx: &mut TestAppContext) {
    let (mut fake, _pane, cx) = two_ended_sessions(cx);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    let at = test_support::center(cx, "session-header-stop");
    test_support::activation_click(cx, at, at);
    assert!(pending(&mut fake).is_empty());
    test_support::click(cx, "session-header-stop");
    assert_eq!(answered(&mut fake), [stop("a", true, true)]);
}

/// The header already asked about ended sessions. On interruption it must also explain
/// why Delete matters even though the agent stopped.
#[gpui::test]
fn header_delete_warns_about_losing_resume(cx: &mut TestAppContext) {
    let row = session("a").status(json!({"state":"interrupted"}));
    let (mut fake, cx) = open_main(cx, snapshot_of(vec![entry(&row, 0)], false));
    pending(&mut fake);
    test_support::click(cx, "session-header-delete");
    assert!(
        texts(cx)
            .iter()
            .any(|text| text.contains("resume this interrupted session in Farhelm"))
    );
    assert!(pending(&mut fake).is_empty());
}
