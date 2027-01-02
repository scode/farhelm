//! Tests of the main pane's terminal: which session it attaches and when it lets go of a stream, where focus goes when
//! the user or the selection rules open a session, what a Delete of the open session draws over it, and what a reset
//! does to the terminal. The recent module exercises the same pane with both terminals and direct agents,
//! including the cases where a session keeps receiving replies while another session is open.
//!
//! The window is the real main view over the helm client's fake channel, and its connection hands out the fake terminal
//! (`Connection::serve_terminals`), which plays the helm's side of every stream the pane opens and records it. The
//! tests about a text field holding focus while a terminal arrives use a field of their own beside the list and pane.
//! This lets them exercise typing across the terminal handoff. The shared step helpers check the focus and layer
//! invariants after each step.

use std::cell::RefCell;
use std::rc::Rc;

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_helm_client::fake::terminal::{FakePhase, FakeTerminal, FakeTerminalRequest};
use farhelm_helm_client::fake::transfers::{FakeTransfer, FakeTransfers};
use farhelm_helm_client::terminal::TerminalAttach;
use farhelm_input_mapping::Platform;
use farhelm_proto::DetachCode;
use farhelm_proto::grid::{GridInput, GridOutput};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionState, HostView,
};
use gpui::{
    AppContext as _, ClipboardEntry, ClipboardItem, Context, Entity, ExternalPaths,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext,
    VisualTestContext, Window, div, px,
};

use super::SessionPane;
use crate::actions::{DELETE_SESSION_CHORD, THIS_PLATFORM};
use crate::components::{HoverHelp, TextInput, TextInputState};
use crate::launcher::launch_tests::{
    HostChange, command_draft, creates_answering, start_host_change,
};
use crate::launcher::view_tests::fixture_hosts;
use crate::main_view::MainView;
use crate::notices::{self, Notice};
use crate::operations::{Command, OpKey, Work};
use crate::session::Connection;
use crate::session_list::SessionList;
use crate::session_list::host_rail::tests::{
    answer_everything, filtered, hover_help, node, one_query,
};
use crate::session_list::tests::{
    carrying, change, listing, listing_meta, painted, preferences, preferences_state, session,
};
use crate::terminal::attached::{AttachedTerminal, STATUS_RECONNECT_ID};
use crate::test_support::{self, click, keys, settle, terminal_focused};
use crate::test_support::{frame, meta, started};
use crate::welcome::PANE_START_ID;
use crate::{focus, local_state, root};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// Every fake terminal the connection handed out, in the order the pane opened them, with the attach each was for.
type Opened = Rc<RefCell<Vec<(FakeTerminal, TerminalAttach)>>>;

/// A window over the fake helm, the pane in it, and the terminals the pane opened.
struct Fleet<'a> {
    cx: &'a mut VisualTestContext,
    helm: FakeHelm,
    pane: Entity<SessionPane>,
    opened: Opened,
}

/// The two sessions most tests use, a and b, with a the last visited, so a is open at startup.
fn a_and_b() -> Vec<CollectionState> {
    vec![
        listing(&["a", "b"], &[session("a"), session("b")]),
        preferences(&["a"], None),
    ]
}

/// The app connected to the fake helm with `snapshot`, its connection handing out fake terminals, and a root view that
/// `build` makes (which must hold a [`SessionPane`] and return it from `pane`) open in an active window.
fn open<V: Render>(
    cx: &mut TestAppContext,
    snapshot: Vec<CollectionState>,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V,
    pane: impl FnOnce(&V) -> Entity<SessionPane>,
) -> Fleet<'_> {
    let (mut helm, connection) = started(cx);
    let opened = serve_terminals(&connection, cx);
    helm.connect(snapshot);
    cx.run_until_parked();
    let (view, cx) = test_support::open_view(cx, build);
    let pane = cx.update(|_, cx| pane(view.read(cx)));
    Fleet {
        cx,
        helm,
        pane,
        opened,
    }
}

/// [`open`] with the real main view.
fn open_main(cx: &mut TestAppContext, snapshot: Vec<CollectionState>) -> Fleet<'_> {
    open(cx, snapshot, MainView::new, |main| {
        main.session_pane().clone()
    })
}

/// Have `connection` hand out a fake terminal for every stream opened from now on, recorded in the list returned.
fn serve_terminals(connection: &Entity<Connection>, cx: &mut TestAppContext) -> Opened {
    let opened: Opened = Rc::default();
    let record = opened.clone();
    cx.update(|cx| {
        connection.update(cx, |connection, _| {
            connection.serve_terminals(move |attach| {
                let (terminal, handle, events) = FakeTerminal::open(&attach);
                record.borrow_mut().push((terminal, attach));
                (handle, events)
            })
        })
    });
    opened
}

impl Fleet<'_> {
    /// The sessions of the streams opened so far, in order.
    fn attached(&self) -> Vec<String> {
        self.opened
            .borrow()
            .iter()
            .map(|(_, attach)| attach.session.clone())
            .collect()
    }

    /// The phase of the `index`th stream opened.
    fn phase(&self, index: usize) -> FakePhase {
        self.opened.borrow_mut()[index].0.phase()
    }

    /// The `index`th stream's attach opens and replays a complete screen, so its terminal goes live.
    fn go_live(&mut self, index: usize) {
        {
            let mut opened = self.opened.borrow_mut();
            let terminal = &mut opened[index].0;
            let asked = terminal.attach();
            for message in screen(asked.cols, asked.rows) {
                terminal.output(message);
            }
            terminal.replay_complete();
        }
        settle(self.cx);
    }

    /// The input the `index`th stream received since the last call, with whether it was delivered to its program.
    fn input(&self, index: usize) -> Vec<(GridInput, bool)> {
        self.opened.borrow_mut()[index]
            .0
            .received()
            .into_iter()
            .filter_map(|request| match request {
                FakeTerminalRequest::Input { input, delivered } => Some((input, delivered)),
                _ => None,
            })
            .collect()
    }

    /// The session selected now.
    fn selected(&mut self) -> Option<String> {
        self.cx.update(|_, cx| local_state::selected(cx))
    }
}

// ---- Terminal input warnings ---------------------------------------------------------------------------------------

const DISMISS_INPUT: &str = "terminal-input-warning-dismiss";

impl Fleet<'_> {
    /// Drive the failure on a live attachment. Replaying immediately, without a settle in
    /// between, exercises a reconnect that can finish before the window gets another frame.
    fn fail_input(&self, index: usize) {
        assert_eq!(self.phase(index), FakePhase::Attached);
        self.opened.borrow_mut()[index]
            .0
            .detach(Some(DetachCode::InputFailed), "input backlog");
    }

    /// Read the polite live region so a painted strip without an accessible name fails too.
    fn warning(&mut self) -> Option<String> {
        test_support::label(self.cx, "terminal-input-warning-copy")
    }
}

/// A reconnect can erase the card before it paints. Keep the warning through that reconnect
/// and a round trip to another host with the same bare session id. Nothing should keep the
/// first stream open or repeat the user's keystroke.
#[gpui::test]
fn input_warning_survives_fast_success_and_view_eviction(cx: &mut TestAppContext) {
    const A: &str = "00000000-0000-4000-8000-000000000002:same";
    const B: &str = "00000000-0000-4000-8000-000000000003:same";
    let mut fleet = open_main(
        cx,
        vec![
            listing(
                &[A, B],
                &[
                    session(A).host(2).title("same"),
                    session(B).host(3).title("same"),
                ],
            ),
            preferences(&[A], None),
        ],
    );
    assert_eq!(fleet.attached(), [A]);
    fleet.go_live(0);
    assert!(terminal_focused(fleet.cx));
    keys(fleet.cx, "x");
    assert_eq!(fleet.input(0), [letter("x", 88)]);
    fleet.fail_input(0);
    fleet.go_live(0);
    assert!(!fleet.drawn(CARD));
    let warning = fleet.warning().expect("the warning outlives the card");
    assert!(warning.contains("main terminal") && warning.contains("Check before sending"));
    assert!(terminal_focused(fleet.cx));
    assert_eq!(fleet.input(0), []);

    click(
        fleet.cx,
        "session-row-00000000-0000-4000-8000-000000000003:same",
    );
    settle(fleet.cx);
    assert_eq!(fleet.attached(), [A, B]);
    assert_eq!(fleet.phase(0), FakePhase::Closed);
    assert_eq!(fleet.warning(), None);
    click(
        fleet.cx,
        "session-row-00000000-0000-4000-8000-000000000002:same",
    );
    settle(fleet.cx);
    assert_eq!(fleet.attached(), [A, B, A]);
    fleet.go_live(2);
    assert_eq!(fleet.warning(), Some(warning));
    assert_eq!(fleet.input(2), []);
}

/// A plain disconnect has no input-loss evidence. A typed report survives even a lasting refusal, but
/// dismissing it takes effect immediately and the retry ladder can't bring it back.
#[gpui::test]
fn input_warning_is_independent_of_the_retry_reason(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    fleet.opened.borrow_mut()[0].0.drop_link();
    settle(fleet.cx);
    assert!(fleet.drawn(CARD));
    assert_eq!(fleet.warning(), None);
    fleet.go_live(0);
    fleet.fail_input(0);
    settle(fleet.cx);
    let warning = fleet.warning().expect("typed report");
    {
        let mut opened = fleet.opened.borrow_mut();
        let peer = &mut opened[0].0;
        peer.attach();
        peer.detach(Some(DetachCode::Other), "not ready");
    }
    settle(fleet.cx);
    assert_eq!(fleet.warning(), Some(warning.clone()));
    {
        let mut opened = fleet.opened.borrow_mut();
        let peer = &mut opened[0].0;
        peer.attach();
        peer.refuse_lasting_attach("Update Farhelm on this host.");
    }
    settle(fleet.cx);
    assert!(fleet.drawn(CARD));
    assert_eq!(fleet.warning(), Some(warning.clone()));
    click(fleet.cx, DISMISS_INPUT);
    assert_eq!(fleet.warning(), None);
    fleet.opened.borrow_mut()[0].0.drop_link();
    settle(fleet.cx);
    assert!(fleet.drawn(CARD));
    assert_eq!(fleet.warning(), None);
    fleet.go_live(0);
    fleet.fail_input(0);
    fleet.go_live(0);
    assert_eq!(fleet.warning(), Some(warning));
}

/// A second failure can replace the first with identical words beneath a pressed button.
/// Only a new press can dismiss it. A pointer dismissal leaves typing in the terminal.
#[gpui::test]
fn input_warning_dismissal_covers_only_the_report_seen(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    fleet.fail_input(0);
    fleet.go_live(0);
    test_support::show_next_frame(fleet.cx);
    let at = test_support::center(fleet.cx, DISMISS_INPUT);
    let left = gpui::MouseButton::Left;
    let none = gpui::Modifiers::none();
    assert!(terminal_focused(fleet.cx));
    fleet.cx.simulate_mouse_down(at, left, none);
    fleet.fail_input(0);
    fleet.go_live(0);
    let end = test_support::nudge_held_pointer(fleet.cx, at);
    assert_eq!(test_support::center(fleet.cx, DISMISS_INPUT), at);
    fleet.cx.simulate_mouse_up(end, left, none);
    assert!(fleet.warning().is_some());
    click(fleet.cx, DISMISS_INPUT);
    assert_eq!(fleet.warning(), None);
    assert!(terminal_focused(fleet.cx));
}

/// Neither a host outage nor an unconfirmed Delete establishes removal. Hold the strip
/// during each, restore it on recovery or refusal, and forget it on UI session reset.
#[gpui::test]
fn input_warning_is_held_during_outage_and_delete_then_reset(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    fleet.fail_input(0);
    fleet.go_live(0);
    let warning = fleet.warning().unwrap();
    fleet.helm.push(change(
        listing_meta(&["a", "b"], 2, false),
        &[session("a").stale()],
        &[],
    ));
    settle(fleet.cx);
    assert_eq!(fleet.warning(), None);
    fleet.helm.push(change(
        listing_meta(&["a", "b"], 2, false),
        &[session("a")],
        &[],
    ));
    settle(fleet.cx);
    assert_eq!(fleet.warning().as_ref(), Some(&warning));
    let id = fleet.delete_open_session();
    assert!(fleet.drawn("terminal-delete-scrim"));
    assert_eq!(fleet.warning(), None);
    fleet
        .helm
        .reply(id, 409, Some(serde_json::json!("still running")));
    settle(fleet.cx);
    assert_eq!(fleet.warning(), Some(warning));
    fleet.helm.break_channel();
    settle(fleet.cx);
    fleet.helm.connect(a_and_b());
    settle(fleet.cx);
    assert_eq!(fleet.selected().as_deref(), Some("a"));
    assert_eq!(fleet.warning(), None);
}

/// A complete first screen of `cols` by `rows`, as the supervisor replays one: hello, state, one row of text, a frame.
fn screen(cols: u16, rows: u16) -> Vec<GridOutput> {
    [
        serde_json::json!({"t":"hello","cols":cols,"rows":rows,"history_cap":0}),
        serde_json::json!({"t":"state","mouse":"off","focus":false,"alt_screen":false,
            "default_fg":null,"default_bg":null,"history_trimmed":false,"exit":null}),
        serde_json::json!({"t":"rows","rows":[[0,{"w":false,"r":[[0,2,"$ ",[0,-1,-1]]]}]]}),
        serde_json::json!({"t":"frame","rev":1,"cols":cols,"rows":rows,
            "cursor":{"x":2,"y":0,"visible":true,"shape":"block","blink":false}}),
    ]
    .into_iter()
    .map(|json| serde_json::from_value(json).unwrap())
    .collect()
}

/// The `Key` message a plain letter sends on this platform, delivered.
fn letter(key: &str, kc: u32) -> (GridInput, bool) {
    let input = GridInput::Key {
        key: key.into(),
        code: String::new(),
        kc,
        mods: 0,
        mac: THIS_PLATFORM == Platform::Mac,
    };
    (input, true)
}

// ---- Attaching -----------------------------------------------------------------------------------------------------

/// Opening a session shows its agent's terminal (R-SXBM3, R-5H8MK), and only that one: a pane that attached
/// every listed session, or attached before the selection settled, would hold terminals nobody is looking at. The
/// startup choice is automatic, and its terminal is home, so with nothing else holding focus it takes focus. Specified:
/// with a and b listed and a last visited, the pane opens exactly one stream, for a's agent terminal (no tab), and that
/// terminal holds focus.
#[gpui::test]
fn selecting_a_session_attaches_it_and_only_it(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    assert_eq!(fleet.selected().as_deref(), Some("a"), "the premise");
    assert_eq!(fleet.attached(), ["a"]);
    assert_eq!(fleet.opened.borrow()[0].1.tab, None, "the agent terminal");
    assert!(terminal_focused(fleet.cx));
}

/// The old app remounted its session view on every switch, which tore the old terminal down and attached the new one
/// (old `sidebar.spec.ts`, "switching sessions directly tears the old view down and mounts the new one"). Keeping the
/// old stream would hold the old session's terminal attached from a window that no longer shows it, and reusing its
/// lease would make the new attach a reconnect of the old view rather than a view of its own. Specified: with a open,
/// a click on b's row closes a's stream and opens one stream for b under another lease.
#[gpui::test]
fn switching_sessions_drops_the_old_stream_and_attaches_the_new_one(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    assert_eq!(
        fleet.phase(0),
        FakePhase::Attached,
        "the premise: a is live"
    );

    click(fleet.cx, "session-row-b");
    settle(fleet.cx);
    assert_eq!(fleet.attached(), ["a", "b"]);
    assert_eq!(fleet.phase(0), FakePhase::Closed);
    assert_eq!(fleet.phase(1), FakePhase::Attaching);
    let opened = fleet.opened.borrow();
    assert_ne!(opened[0].1.lease, opened[1].1.lease, "a lease per view");
}

/// The old app once mounted the first session's socket into the second session's view when the user switched before
/// the first terminal was ready: a mount retry for the first session outlived the switch (old `terminal.spec.ts`,
/// "switching sessions before the first terminal is ready mounts the second session's socket"). Here the moment is a
/// switch while the first stream is still attaching, which the test above does not reach because it makes a live
/// first. A stream left open then would keep a's terminal attached and keep feeding a view nobody shows. Specified:
/// with a's stream still attaching (no socket open, nothing replayed), a click on b's row closes a's stream, so nothing
/// a's side sends later has a reader, and opens one stream, for b; once b is live, a typed letter reaches b's program,
/// and a's stream never received anything.
#[gpui::test]
fn switching_while_the_first_stream_attaches_closes_it(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    assert_eq!(
        fleet.phase(0),
        FakePhase::Attaching,
        "the premise: a is still attaching"
    );

    click(fleet.cx, "session-row-b");
    settle(fleet.cx);
    assert_eq!(fleet.phase(0), FakePhase::Closed, "a's stream ended");
    assert_eq!(fleet.attached(), ["a", "b"], "one stream for b");
    assert_eq!(fleet.phase(1), FakePhase::Attaching);

    fleet.go_live(1);
    keys(fleet.cx, "x");
    assert_eq!(fleet.input(1), [letter("x", 88)]);
    assert_eq!(fleet.input(0), [], "a's stream never carried anything");
}

/// The old `sidebar.spec.ts` case "filtering out the active session preserves its terminal and restores its selected
/// row", which held the very terminal element across a filter and back. R-MQ0PF: "hiding the selected session changes
/// neither selection nor its terminal", and R-KFDYW: "the main pane stays put". Here the terminal's identity is its
/// stream: a pane that rebuilt the terminal when the list stopped drawing its row would open a second stream and replay
/// the screen, and one that let go of it would close the first. `carried_tests.rs` pins that the terminal stays drawn;
/// this pins that it is the same one. Specified: with a open and live, Waiting (which matches neither session, the helm
/// carrying a outside the list) leaves a's row undrawn and a selected; All and the helm's listing of a and b then draw
/// a's row selected again; across both, the pane opened no other stream and a's stream stayed attached.
#[gpui::test]
fn a_filter_that_hides_the_open_session_keeps_its_stream_and_reselects_its_row(
    cx: &mut TestAppContext,
) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    answer_everything(&mut fleet.helm);

    click(fleet.cx, "session-status-Waiting");
    let (query, _) = one_query(&mut fleet.helm);
    fleet
        .helm
        .push(change(carrying(filtered(&[], 2, 0), "a"), &[], &["b"]));
    fleet.helm.reply(query.id, 204, None);
    settle(fleet.cx);
    assert!(
        node(&frame(fleet.cx), "session-row-a").is_none(),
        "the premise: Waiting hides a"
    );
    assert_eq!(fleet.selected().as_deref(), Some("a"), "a stays open");

    click(fleet.cx, "session-status-All");
    let (query, _) = one_query(&mut fleet.helm);
    fleet.helm.push(change(
        listing_meta(&["a", "b"], 2, false),
        &[session("a"), session("b")],
        &[],
    ));
    fleet.helm.reply(query.id, 204, None);
    settle(fleet.cx);
    let item = node(&frame(fleet.cx), "session-item-a").map(|item| item.selected);
    assert_eq!(item, Some(Some(true)), "a's row is back, selected");
    assert_eq!(fleet.attached(), ["a"], "no second stream");
    assert_eq!(fleet.phase(0), FakePhase::Attached, "a's stream stayed");
}

// ---- Focus ---------------------------------------------------------------------------------------------------------

/// The list can take the keyboard without opening the row you Tab to. An editor with mode 1004 should
/// see both focus changes, so an empty input stream would be just as wrong as leaking the shortcut.
#[gpui::test]
fn session_list_keys_keep_marks_and_return_to_the_terminal(cx: &mut TestAppContext) {
    use crate::actions::SESSION_LIST_FOCUS_CHORD as TOGGLE;
    use crate::test_support::{focused_id, press, release};

    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    assert!(terminal_focused(fleet.cx));
    fleet.opened.borrow_mut()[0].0.output(
        serde_json::from_value(serde_json::json!({
            "t":"state", "mouse":"off", "focus":true, "alt_screen":false,
            "default_fg":null, "default_bg":null, "history_trimmed":false, "exit":null
        }))
        .unwrap(),
    );
    settle(fleet.cx);
    let report = |focused| (GridInput::Focus { focused }, true);
    assert_eq!(fleet.input(0), [report(true)]);
    press(fleet.cx, TOGGLE, false);
    press(fleet.cx, TOGGLE, true);
    release(fleet.cx, TOGGLE);
    assert_eq!(focused_id(fleet.cx).as_deref(), Some("session-row-a"));
    keys(fleet.cx, "m");
    assert!(fleet.drawn("session-marked-a"));
    keys(fleet.cx, "tab");
    assert_eq!(focused_id(fleet.cx).as_deref(), Some("session-menu-a"));
    keys(fleet.cx, "m");
    assert!(fleet.drawn("session-marked-a"));
    keys(fleet.cx, "tab");
    assert_eq!(focused_id(fleet.cx).as_deref(), Some("session-row-b"));
    keys(fleet.cx, "m");
    keys(fleet.cx, TOGGLE);
    assert!(terminal_focused(fleet.cx));
    assert_eq!(fleet.selected().as_deref(), Some("a"));
    assert_eq!(fleet.attached(), ["a"]);
    assert!(fleet.drawn("session-marked-a") && fleet.drawn("session-marked-b"));
    keys(fleet.cx, "m");
    assert_eq!(
        fleet.input(0),
        [report(false), report(true), letter("m", 77)]
    );

    keys(fleet.cx, TOGGLE);
    assert_eq!(focused_id(fleet.cx).as_deref(), Some("session-row-a"));
    keys(fleet.cx, "m");
    assert!(!fleet.drawn("session-marked-a") && fleet.drawn("session-marked-b"));
    keys(fleet.cx, "escape");
    assert!(!fleet.drawn("session-marked-count"));
}

/// The menu owns the keyboard, but the gear is still clickable. A press and release in the
/// same frame must open Settings even though the menu disabled the Mac command in that frame.
#[gpui::test]
fn session_list_keys_yield_to_layers_and_the_gear_still_opens(cx: &mut TestAppContext) {
    use crate::actions::SESSION_LIST_FOCUS_CHORD as TOGGLE;
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    click(fleet.cx, "session-menu-a");
    let menu = test_support::bounds(fleet.cx, "session-menu");
    let gear = test_support::bounds(fleet.cx, "app-settings-toggle");
    assert!(!menu.intersects(&gear));
    let before = test_support::focused_handle(fleet.cx);
    keys(fleet.cx, TOGGLE);
    assert!(test_support::focused(fleet.cx, &before));
    assert!(fleet.drawn("session-menu"));
    fleet
        .cx
        .simulate_mouse_move(gear.center(), None, gpui::Modifiers::none());
    settle(fleet.cx);
    assert!(fleet.drawn("session-menu"));
    fleet
        .cx
        .update(|window, cx| test_support::click_before_redraw(gear.center(), window, cx));
    settle(fleet.cx);
    let first = Some("settings-skip-session-confirmations");
    assert_eq!(test_support::focused_id(fleet.cx).as_deref(), first);
    keys(fleet.cx, TOGGLE);
    assert_eq!(test_support::focused_id(fleet.cx).as_deref(), first);
    keys(fleet.cx, "escape");
    assert!(!test_support::any_open(fleet.cx));
}

/// A window manager can ignore the minimum width. Once the pane has scrolled the sidebar
/// off the left edge, neither the toggle nor M should leave the user guessing which row has focus.
#[gpui::test]
fn session_list_keys_reveal_both_sides_of_a_narrow_window(cx: &mut TestAppContext) {
    use crate::actions::SESSION_LIST_FOCUS_CHORD as TOGGLE;
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    let width = px(400.);
    fleet.cx.simulate_resize(gpui::size(width, px(640.)));
    settle(fleet.cx);
    assert!(terminal_focused(fleet.cx));
    let show_pane = |cx: &mut VisualTestContext| {
        let pane = test_support::bounds(cx, "main-pane");
        assert!(pane.right() > width);
        cx.update(|window, cx| crate::main_view::reveal_main_pane(window, cx));
        test_support::redraw(cx);
        assert!(test_support::bounds(cx, "session-row-a").left() < px(0.));
    };
    show_pane(fleet.cx);
    keys(fleet.cx, TOGGLE);
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some("session-row-a")
    );
    assert!(test_support::bounds(fleet.cx, "session-row-a").left() >= px(0.));
    show_pane(fleet.cx);
    keys(fleet.cx, "m");
    assert!(test_support::bounds(fleet.cx, "session-row-a").left() >= px(0.));
    assert!(!fleet.drawn("session-marked-a"));
    keys(fleet.cx, "m");
    assert!(fleet.drawn("session-marked-a"));
    keys(fleet.cx, TOGGLE);
    assert!(terminal_focused(fleet.cx));
    assert!(test_support::bounds(fleet.cx, "main-pane").right() <= width);
}

/// Scroll away until the last session has no rendered button. Focusing a container, or moving focus without
/// scrolling, would leave the user unable to see which row the next M would mark.
#[gpui::test]
fn session_list_keys_reveal_an_unmounted_row(cx: &mut TestAppContext) {
    let order = [
        "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r",
        "s", "t", "u", "v", "w", "x", "y", "z",
    ];
    let mut fleet = open_main(
        cx,
        vec![
            listing(&order, &order.map(session)),
            preferences(&["z"], None),
        ],
    );
    assert_eq!(fleet.attached(), ["z"]);
    fleet.go_live(0);
    crate::session_list::tests::scroll_list(fleet.cx, px(-100_000.));
    assert!(terminal_focused(fleet.cx));
    assert!(!fleet.drawn("session-row-z"));
    keys(fleet.cx, crate::actions::SESSION_LIST_FOCUS_CHORD);
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some("session-row-z")
    );
    let button = test_support::bounds(fleet.cx, "session-row-z");
    let view = test_support::bounds(fleet.cx, "session-rows");
    assert!(button.top() >= view.top() && button.bottom() <= view.bottom());
    keys(fleet.cx, "m");
    assert!(fleet.drawn("session-marked-z"));
    keys(fleet.cx, "space");
    assert!(terminal_focused(fleet.cx));
    assert!(!fleet.drawn("session-marked-z"));
}

/// Resizing the sidebar leaves focus on its divider, which sits outside the list. The shortcut has to
/// bring the user back to typing from there too (R-59R82).
#[gpui::test]
fn session_list_keys_return_from_the_sidebar_divider(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    click(fleet.cx, "sidebar-divider");
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some("sidebar-divider")
    );
    keys(fleet.cx, crate::actions::SESSION_LIST_FOCUS_CHORD);
    assert!(terminal_focused(fleet.cx));
}

/// A row can keep its measured height after the list jumps past rows it has never drawn. The estimates for
/// those are too small for ended sessions, so a scroll that adds them up stops above the open one. Its button
/// is then not drawn, focus falls back to the terminal and the next M goes to the program. The row above the
/// open one has to be drawn too, or Shift+Tab skips every session above it (R-W4PPP).
#[gpui::test]
fn session_list_keys_reveal_a_measured_row_past_unmeasured_ones(cx: &mut TestAppContext) {
    use crate::actions::SESSION_LIST_FOCUS_CHORD as TOGGLE;
    use crate::session_list::menu_tests::ended;
    const ROWS: usize = 60;
    const FAR: usize = 30;
    let order: Vec<&'static str> = (0..ROWS)
        .map(|index| &*Box::leak(format!("s{index}").into_boxed_str()))
        .collect();
    let rows: Vec<_> = order
        .iter()
        .enumerate()
        .map(|(index, key)| match index {
            0 | FAR => session(key),
            _ => ended(key),
        })
        .collect();
    let mut fleet = open_main(
        cx,
        vec![listing(&order, &rows), preferences(&[order[FAR]], None)],
    );
    fleet.go_live(0);
    // The automatic pick already measured the far row. Jump back without measuring the rows in
    // between and leave the pointer over the list. The hold keeps the following selection changes
    // from revealing the rows before the shortcut has a chance to.
    crate::session_list::tests::scroll_list(fleet.cx, px(-100_000.));
    for (visit, index) in [FAR, 0, FAR].into_iter().enumerate() {
        if visit > 0 {
            fleet
                .cx
                .update(|_, cx| assert!(local_state::select(order[index], cx)));
            settle(fleet.cx);
            fleet.go_live(visit);
        }
        assert!(terminal_focused(fleet.cx), "visit {visit}");
        let row = &*Box::leak(format!("session-row-{}", order[index]).into_boxed_str());
        assert!(!fleet.drawn(row), "visit {visit} starts offscreen");
        keys(fleet.cx, TOGGLE);
        if visit == 2 {
            // Look before `focused_id` redraws. In an idle window the list has to ask for the frame that draws the
            // row above.
            let above = &*Box::leak(format!("session-row-{}", order[index - 1]).into_boxed_str());
            assert!(fleet.drawn(above));
        }
        assert_eq!(
            test_support::focused_id(fleet.cx).as_deref(),
            Some(row),
            "visit {visit}"
        );
        let button = test_support::bounds(fleet.cx, row);
        let view = test_support::bounds(fleet.cx, "session-rows");
        assert!(
            button.top() >= view.top() && button.bottom() <= view.bottom(),
            "visit {visit}: {button:?} in {view:?}"
        );
        if visit == 2 {
            keys(fleet.cx, "shift-tab");
            let above = &*Box::leak(format!("session-menu-{}", order[index - 1]).into_boxed_str());
            assert_eq!(test_support::focused_id(fleet.cx).as_deref(), Some(above));
            // An estimate as tall as these rows would hide the first problem from this test.
            let above = &*Box::leak(format!("session-row-{}", order[index - 1]).into_boxed_str());
            let height = test_support::bounds(fleet.cx, row).top()
                - test_support::bounds(fleet.cx, above).top();
            assert!(height > px(crate::session_list::ROW_HEIGHT_HINT));
        }
        keys(fleet.cx, TOGGLE);
    }
}

/// Hosts replaces the list. Its last measured height can put a previously visible session below
/// the bottom of the window when the user comes back.
#[gpui::test]
fn session_list_keys_return_from_hosts_after_resize(cx: &mut TestAppContext) {
    let order = [
        "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n",
    ];
    let mut fleet = open_main(
        cx,
        vec![
            listing(&order, &order.map(session)),
            preferences(&["j"], None),
        ],
    );
    fleet.go_live(0);
    fleet.cx.simulate_resize(gpui::size(px(1100.), px(1500.)));
    settle(fleet.cx);
    assert!(
        fleet.drawn("session-row-j"),
        "expected a measured row before opening Hosts"
    );
    let old = test_support::bounds(fleet.cx, "session-row-j");
    assert!(old.bottom() <= test_support::bounds(fleet.cx, "session-rows").bottom());
    assert!(old.top() > px(440.));
    click(fleet.cx, "hosts-panel-toggle");
    fleet.cx.simulate_resize(gpui::size(px(1100.), px(440.)));
    settle(fleet.cx);
    assert!(!fleet.drawn("session-rows"));
    click(fleet.cx, "main-pane");
    assert!(terminal_focused(fleet.cx));
    keys(fleet.cx, crate::actions::SESSION_LIST_FOCUS_CHORD);
    let row = test_support::bounds(fleet.cx, "session-row-j");
    let view = test_support::bounds(fleet.cx, "session-rows");
    assert!(row.top() >= view.top() && row.bottom() <= view.bottom());
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some("session-row-j")
    );
}

/// A screen reader can click without sending the native mouse press that ends composition.
/// Only the key should yield to the input method. The menu and gear still open Settings.
#[gpui::test]
fn session_list_keys_settings_during_composition(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    let terminal = fleet.cx.update(|_, cx| {
        crate::focus::set_click_focuses_controls(false, cx);
        if THIS_PLATFORM != Platform::Mac {
            cx.bind_keys([crate::actions::open_settings_binding()]);
        }
        let set = fleet.pane.read(cx).mounted_set(cx).unwrap();
        set.read(cx).shown().unwrap().clone()
    });
    for gear in [true, false] {
        assert!(terminal_focused(fleet.cx));
        terminal.update(fleet.cx, |terminal, _| terminal.mark_text("に"));
        assert!(
            fleet
                .cx
                .update(|window, cx| terminal.read(cx).is_composing(window))
        );
        keys(fleet.cx, "cmd-,");
        assert!(
            fleet
                .cx
                .update(|window, cx| terminal.read(cx).is_composing(window))
        );
        assert!(!test_support::any_open(fleet.cx));
        if gear {
            click(fleet.cx, "app-settings-toggle");
        } else {
            fleet
                .cx
                .cx
                .update(|cx| cx.dispatch_action(&crate::actions::OpenSettings));
            settle(fleet.cx);
        }
        assert_eq!(
            test_support::focused_id(fleet.cx).as_deref(),
            Some("settings-skip-session-confirmations")
        );
        keys(fleet.cx, "escape");
        assert!(terminal_focused(fleet.cx));
    }
}

/// An approval can own the keyboard without a dialog. Check it separately from the terminal's
/// composition guard, which has to work before any approval appears.
#[gpui::test]
fn session_list_keys_respect_composition_and_approval_focus(cx: &mut TestAppContext) {
    use crate::actions::{FOCUS_APPROVAL_CHORD, SESSION_LIST_FOCUS_CHORD as TOGGLE};
    use crate::approvals::region_tests::{push, stop, waiting};
    let mut state = a_and_b();
    state.push(waiting(&[]));
    let mut fleet = open_main(cx, state);
    fleet.go_live(0);
    let terminal = fleet.cx.update(|_, cx| {
        let set = fleet.pane.read(cx).mounted_set(cx).unwrap();
        set.read(cx).shown().unwrap().clone()
    });
    terminal.update(fleet.cx, |terminal, _| terminal.mark_text("に"));
    assert!(
        fleet
            .cx
            .update(|window, cx| terminal.read(cx).is_composing(window))
    );
    keys(fleet.cx, TOGGLE);
    assert!(terminal_focused(fleet.cx));
    assert!(
        fleet
            .cx
            .update(|window, cx| terminal.read(cx).is_composing(window))
    );
    terminal.update(fleet.cx, |terminal, _| terminal.mark_text(""));
    push(&mut fleet.helm, &[stop("r", "box")], &[]);
    settle(fleet.cx);
    keys(fleet.cx, FOCUS_APPROVAL_CHORD);
    assert!(test_support::focus_in(fleet.cx, "approval-r-from-copy"));
    keys(fleet.cx, TOGGLE);
    assert!(test_support::focus_in(fleet.cx, "approval-r-from-copy"));
    assert!(fleet.input(0).is_empty());
}

/// Count the originating press exactly once. A duplicate or a press attributed to the pane after
/// returning from the sidebar would show up as a second, delayed signal.
#[gpui::test]
fn session_list_keys_count_only_the_press_in_the_waiting_pane(cx: &mut TestAppContext) {
    use crate::actions::SESSION_LIST_FOCUS_CHORD as TOGGLE;
    use crate::session_pane::{INTERACTION_GAP, interaction_tests::interactions, reads_waiting};
    let mut fleet = open_main(
        cx,
        vec![
            listing(&["a"], &[session("a").blocked()]),
            preferences(&["a"], None),
        ],
    );
    fleet
        .cx
        .update(|_, cx| crate::ticker::set_active_override(Some(true), cx));
    fleet.go_live(0);
    assert!(terminal_focused(fleet.cx));
    assert!(fleet.cx.update(|_, cx| reads_waiting("a", cx)));
    assert!(interactions(&mut fleet.helm).is_empty());
    keys(fleet.cx, TOGGLE);
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some("session-row-a")
    );
    assert_eq!(interactions(&mut fleet.helm), ["/api/sessions/a/attention"]);
    keys(fleet.cx, TOGGLE);
    assert!(terminal_focused(fleet.cx));
    test_support::press(fleet.cx, TOGGLE, true);
    test_support::release(fleet.cx, TOGGLE);
    assert!(terminal_focused(fleet.cx));
    test_support::advance(fleet.cx, INTERACTION_GAP * 2);
    assert!(interactions(&mut fleet.helm).is_empty());

    // Opening Settings moves focus out of the pane too. Count the press where it started.
    if THIS_PLATFORM != Platform::Mac {
        fleet
            .cx
            .update(|_, cx| cx.bind_keys([crate::actions::open_settings_binding()]));
    }
    assert!(terminal_focused(fleet.cx));
    assert!(fleet.cx.update(|_, cx| reads_waiting("a", cx)));
    keys(fleet.cx, "cmd-,");
    assert!(fleet.drawn("settings-skip-session-confirmations"));
    assert_eq!(interactions(&mut fleet.helm), ["/api/sessions/a/attention"]);
    test_support::advance(fleet.cx, INTERACTION_GAP * 2);
    assert!(interactions(&mut fleet.helm).is_empty());
}

/// Returning from Hosts may replace the entire sidebar. A filtered-out row still has an open
/// terminal, and focusing All must leave the filter in place.
#[gpui::test]
fn session_list_keys_leave_hosts_and_keep_a_hidden_selection(cx: &mut TestAppContext) {
    use crate::actions::SESSION_LIST_FOCUS_CHORD as TOGGLE;
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    answer_everything(&mut fleet.helm);
    click(fleet.cx, "session-status-Waiting");
    let (query, _) = one_query(&mut fleet.helm);
    fleet
        .helm
        .push(change(carrying(filtered(&[], 2, 0), "a"), &[], &["b"]));
    fleet.helm.reply(query.id, 204, None);
    settle(fleet.cx);
    assert!(!fleet.drawn("session-row-a"));
    click(fleet.cx, "hosts-panel-toggle");
    assert!(!fleet.drawn("session-status-Waiting"));
    click(fleet.cx, "main-pane");
    assert!(terminal_focused(fleet.cx));
    keys(fleet.cx, TOGGLE);
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some("host-rail-all")
    );
    assert!(fleet.drawn("session-status-Waiting"));
    assert!(!fleet.drawn("session-row-a"));
    assert!(crate::session_list::host_rail::tests::queries(&mut fleet.helm).is_empty());
    keys(fleet.cx, TOGGLE);
    assert!(terminal_focused(fleet.cx));
    assert_eq!(fleet.attached(), ["a"]);
}

/// R-CAC7H: "Choosing a session, including the one already selected, focuses its terminal", taking
/// focus from whatever holds it. The click rule is set so that a press on a row focuses the row, as on Linux: focus is
/// then on a control, which home alone never takes it from, so only the choice can move it to the terminal.
/// Specified: a click on b's row focuses b's terminal; once live, a typed letter reaches b's program and nothing
/// reaches a's; a click on b's row again, the open session, focuses b's terminal again and opens no new stream.
#[gpui::test]
fn a_click_focuses_the_terminal_and_typed_keys_reach_its_program(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet
        .cx
        .update(|_, cx| focus::set_click_focuses_controls(true, cx));

    click(fleet.cx, "session-row-b");
    settle(fleet.cx);
    assert!(terminal_focused(fleet.cx), "the click focused b's terminal");
    fleet.go_live(1);
    keys(fleet.cx, "x");
    assert_eq!(fleet.input(1), [letter("x", 88)]);
    assert_eq!(fleet.input(0), [], "nothing reached a's program");

    click(fleet.cx, "session-row-b");
    settle(fleet.cx);
    assert!(
        terminal_focused(fleet.cx),
        "choosing the open session focuses it"
    );
    assert_eq!(fleet.attached(), ["a", "b"], "and opens nothing");
}

/// A root view with its own text field for testing that a newly live terminal leaves focus where the user is typing.
struct WithField {
    list: Entity<SessionList>,
    pane: Entity<SessionPane>,
    field: TextInputState,
    root: root::Attachment,
}

impl WithField {
    /// The pane and session list share a root so the test can move between Welcome, the terminal and sidebar controls.
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let root = root::attach(window, cx);
        crate::approvals::region::install(window, cx);
        let list = cx.new(SessionList::new);
        WithField {
            root,
            list,
            pane: cx.new(|cx| SessionPane::new(window, cx)),
            field: TextInputState::new(window, cx),
        }
    }
}

impl Render for WithField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Like MainView, give the independent approval region the pane's bounds and handle the
        // shortcut above the sidebar, where a composing page field must not let it bubble.
        let anchor = crate::layers::Anchor::for_element("test-pane", window, cx);
        crate::approvals::region::set_pane(anchor.clone(), cx);
        let sidebar = div()
            .w(px(300.))
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .debug_selector(|| "filter".into())
                    .child(TextInput::new(
                        "field",
                        &self.field,
                        "Filter",
                        HoverHelp::tooltip("Filter the sessions"),
                    )),
            )
            .child(self.list.clone());
        let content = div()
            .size_full()
            .flex()
            .flex_row()
            .child(sidebar)
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .relative()
                    .child(self.pane.clone())
                    .child(anchor.track()),
            )
            .on_action(|_: &crate::actions::FocusApprovalCard, window, cx| {
                focus::focus_approval_card(window, cx);
            });
        root::wrap(content, &self.root, window, cx)
    }
}

/// [`open`] with a and b over [`WithField`], and the field's state, to read what was typed into it.
fn open_with_field(cx: &mut TestAppContext) -> (Fleet<'_>, TextInputState) {
    let field = Rc::new(RefCell::new(None));
    let kept = field.clone();
    let mut state = a_and_b();
    state.push(crate::approvals::region_tests::waiting(&[]));
    let fleet = open(cx, state, WithField::new, move |view| {
        *kept.borrow_mut() = Some(view.field.clone());
        view.pane.clone()
    });
    let field = field.borrow_mut().take().expect("the view was built");
    (fleet, field)
}

/// The session filter here stands for a page text field outside the session pane. Nothing
/// about a dialog or terminal can guard its composition. Once committed, the same key works.
#[gpui::test]
fn approval_shortcut_from_filter(cx: &mut TestAppContext) {
    use crate::actions::FOCUS_APPROVAL_CHORD;
    use crate::approvals::region_tests::{push, stop};
    let (mut fleet, field) = open_with_field(cx);
    let cx = fleet.cx;
    click(cx, "filter");
    push(&mut fleet.helm, &[stop("r", "box")], &[]);
    settle(cx);
    assert!(test_support::drawn(cx, "approval-r-from-copy"));
    cx.update(|window, cx| {
        assert!(field.focus_handle(cx).is_focused(window));
        field.compose_for_test(Some("日本"), window, cx);
        assert!(field.is_composing(window, cx));
    });
    keys(cx, FOCUS_APPROVAL_CHORD);
    cx.update(|window, cx| {
        assert!(field.is_composing(window, cx));
        field.compose_for_test(None, window, cx);
    });
    keys(cx, FOCUS_APPROVAL_CHORD);
    assert!(test_support::focus_in(cx, "approval-r-from-copy"));
}

/// A case R-QTNR6 settles: "The user selects a session and, before its terminal finishes
/// loading, types in the session filter. The filter keeps focus when the terminal arrives." The terminal arriving is
/// the moment a later focus move would be tempting, and the user has moved on by then. Specified: after a click on b's
/// row, a click on the field and two letters typed there before b's terminal is live, the terminal going live leaves
/// focus in the field: a third letter lands there too, and b's program gets nothing.
#[gpui::test]
fn a_click_then_typing_elsewhere_before_the_terminal_is_live_keeps_focus_there(
    cx: &mut TestAppContext,
) {
    let (mut fleet, field) = open_with_field(cx);
    click(fleet.cx, "session-row-b");
    settle(fleet.cx);
    assert_eq!(fleet.attached(), ["a", "b"], "the premise: b is attaching");

    click(fleet.cx, "filter");
    keys(fleet.cx, "a b");
    fleet.go_live(1);
    keys(fleet.cx, "c");
    assert!(!terminal_focused(fleet.cx));
    assert_eq!(fleet.input(1), [], "b's program got nothing");
    let text = fleet.cx.update(|_, cx| field.text(cx));
    assert_eq!(text.as_ref(), "abc", "every letter landed in the field");
}

/// R-S0XCJ, R-QTNR6: the terminal is home, and "The terminal never takes focus from a control that holds
/// it", whatever made the selection move. Only the user's own choice takes focus; a session the selection rules open
/// because the open one went away must not pull focus out of a field the user is typing in. Specified: with the field
/// focused and a open, a complete listing pushed without a opens b and attaches its terminal, and a letter typed then
/// lands in the field, not in b's live program.
#[gpui::test]
fn an_automatic_choice_never_takes_focus_from_a_control(cx: &mut TestAppContext) {
    let (mut fleet, field) = open_with_field(cx);
    click(fleet.cx, "filter");
    assert!(
        !terminal_focused(fleet.cx),
        "the premise: the field has focus"
    );

    fleet.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: meta(&["b"]),
        upsert: Vec::new(),
        remove: vec!["a".into()],
    });
    settle(fleet.cx);
    assert_eq!(fleet.attached(), ["a", "b"], "the premise: b opened");
    fleet.go_live(1);
    keys(fleet.cx, "x");
    assert!(!terminal_focused(fleet.cx));
    assert_eq!(fleet.input(1), []);
    let text = fleet.cx.update(|_, cx| field.text(cx));
    assert_eq!(text.as_ref(), "x");
}

/// A case R-S0XCJ settles: "The user's session is deleted from the command line or by an agent
/// while they type in it. The next session is selected and its terminal takes the rest of their typing (the terminal is
/// home)." Specified: with a's terminal live and typed into, a complete listing pushed without a opens b, closes a's
/// stream and attaches b's, whose terminal holds focus; once live, a typed letter reaches b's program.
#[gpui::test]
fn a_removal_pushed_from_elsewhere_selects_the_next_session_whose_terminal_takes_focus(
    cx: &mut TestAppContext,
) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    keys(fleet.cx, "x");
    assert_eq!(
        fleet.input(0),
        [letter("x", 88)],
        "the premise: typing in a"
    );

    fleet.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: meta(&["b"]),
        upsert: Vec::new(),
        remove: vec!["a".into()],
    });
    settle(fleet.cx);
    assert_eq!(fleet.selected().as_deref(), Some("b"));
    assert_eq!(fleet.attached(), ["a", "b"]);
    assert_eq!(fleet.phase(0), FakePhase::Closed);
    assert!(terminal_focused(fleet.cx), "the next terminal is home");
    fleet.go_live(1);
    keys(fleet.cx, "y");
    assert_eq!(fleet.input(1), [letter("y", 89)]);
}

/// A deletion elsewhere can change both the menu and the terminal underneath it. An Enter aimed at a sidebar
/// menu must not submit to the next agent. The header's Restart menu shares the same anchor-loss path but opts out.
#[gpui::test]
fn only_the_sidebar_menu_guards_the_next_session(cx: &mut TestAppContext) {
    let mut fleet = open_main(
        cx,
        vec![
            listing(
                &["a", "b", "c"],
                &[session("a"), session("b"), session("c")],
            ),
            preferences(&["a"], None),
        ],
    );
    fleet
        .cx
        .update(|_, cx| focus::set_click_focuses_controls(false, cx));
    fleet.go_live(0);
    for (menu, gone, remaining, index) in [
        ("session-menu-a", "a", &["b", "c"][..], 1),
        ("session-header-restart-options", "b", &["c"][..], 2),
    ] {
        assert_eq!(fleet.selected().as_deref(), Some(gone));
        assert!(terminal_focused(fleet.cx));
        click(fleet.cx, menu);
        assert!(test_support::any_open(fleet.cx));
        fleet.helm.push(change(meta(remaining), &[], &[gone]));
        settle(fleet.cx);
        assert!(!test_support::any_open(fleet.cx));
        assert_eq!(fleet.selected().as_deref(), Some(remaining[0]));
        fleet.go_live(index);
        assert!(terminal_focused(fleet.cx));
        keys(fleet.cx, "enter");
        assert_eq!(fleet.input(index).len(), usize::from(gone == "b"), "{menu}");
        keys(fleet.cx, "y");
        assert_eq!(fleet.input(index), [letter("y", 89)]);
    }
}

impl Fleet<'_> {
    /// The paths of the Deletes and Replaces the window sent since the last call. Every other command (the open
    /// session's seen mark, the remembered selection) is answered with success at once, as [`Fleet::deletes`] does.
    fn deletes_and_replaces(&mut self) -> Vec<String> {
        let mut found = Vec::new();
        for command in self.helm.commands() {
            if command.method == Method::Delete || command.path.ends_with("/replace") {
                found.push(command.path);
            } else {
                self.helm.reply(command.id, 200, None);
            }
        }
        found
    }
}

/// [`a_delete_question_keeps_the_keyboard_while_the_terminal_goes_live`] and its Replace twin: the header question
/// `button` asks, opened while a's terminal is still catching up, keeps focus when the terminal goes live.
fn a_question_keeps_the_keyboard_while_the_terminal_goes_live(
    cx: &mut TestAppContext,
    button: &'static str,
) {
    let mut fleet = open_main(cx, a_and_b());
    fleet
        .cx
        .update(|_, cx| focus::set_click_focuses_controls(true, cx));
    fleet.deletes_and_replaces();
    assert_eq!(
        fleet.phase(0),
        FakePhase::Attaching,
        "the premise: a is catching up"
    );
    click(fleet.cx, button);
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some("prompt-confirm"),
        "the premise: the question has focus"
    );

    fleet.go_live(0);
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some("prompt-confirm"),
        "the terminal going live left focus on the question"
    );
    keys(fleet.cx, "tab");
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some("prompt-cancel")
    );
    keys(fleet.cx, "enter");
    assert!(
        !fleet.drawn("prompt"),
        "Enter on Cancel closed the question"
    );
    assert_eq!(fleet.input(0), [], "and sent the program no Enter");

    click(fleet.cx, button);
    assert!(fleet.drawn("prompt"), "the premise: asked again");
    keys(fleet.cx, "escape");
    assert!(terminal_focused(fleet.cx), "Escape returns to the terminal");
    keys(fleet.cx, "x");
    assert_eq!(
        fleet.input(0),
        [letter("x", 88)],
        "only the key typed after it"
    );
    assert_eq!(fleet.deletes_and_replaces(), [] as [String; 0]);
}

/// A replay completing is automatic: nothing the user did moved focus then, so it must not move it either (R-QTNR6:
/// the terminal "never takes focus from a control that holds it"). A question the user opened
/// while the terminal was still catching up owns the keyboard, and an Enter meant for it must not reach the agent
/// (old `terminal-replay-rename.spec.ts`, "replay reveal preserves a header delete question's keyboard ownership").
/// Specified: with a's terminal still attaching, a click on the header's Delete focuses the question's confirm button,
/// which keeps focus when the terminal goes live; Tab moves to Cancel, and Enter there closes the question and sends
/// the program nothing; asked again and dismissed with Escape, focus is on the terminal, a letter typed then is all
/// the program receives, and no Delete was sent.
#[gpui::test]
fn a_delete_question_keeps_the_keyboard_while_the_terminal_goes_live(cx: &mut TestAppContext) {
    a_question_keeps_the_keyboard_while_the_terminal_goes_live(cx, "session-header-delete");
}

/// [`a_delete_question_keeps_the_keyboard_while_the_terminal_goes_live`] for the header's Replace question (old
/// `terminal-replay-rename.spec.ts`, "replay reveal preserves a header replace question's keyboard ownership"), which
/// is asked and answered the same way. Specified: the same steps through the Replace question, and no Replace sent.
#[gpui::test]
fn a_replace_question_keeps_the_keyboard_while_the_terminal_goes_live(cx: &mut TestAppContext) {
    a_question_keeps_the_keyboard_while_the_terminal_goes_live(cx, "session-header-replace");
}

// ---- Welcome as home with no sessions -----------------------------------------------------------------------------

/// A keyboard user can open New from a proven empty fleet. The same action in the pane returns the sidebar to
/// Sessions while Hosts is showing, so the new session will be visible there when it starts.
#[gpui::test]
fn with_no_sessions_enter_opens_the_launcher_from_welcome(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, vec![listing(&[], &[]), fixture_hosts(&[0])]);
    assert_eq!(fleet.selected(), None, "the premise: nothing is open");
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some(PANE_START_ID)
    );
    test_support::keys(fleet.cx, "enter");
    assert!(node(&frame(fleet.cx), "launcher-launch").is_some());
    test_support::keys(fleet.cx, "escape");

    click(fleet.cx, "hosts-panel-toggle");
    assert!(node(&frame(fleet.cx), "hosts-panel").is_some());
    click(fleet.cx, PANE_START_ID);
    let shown = frame(fleet.cx);
    assert!(node(&shown, "launcher-launch").is_some());
    assert!(node(&shown, "hosts-panel").is_none());
    assert!(node(&shown, crate::session_list::NEW_ID).is_some());
    assert!(fleet.attached().is_empty());
}

/// The secondary actions follow Start a session in the Tab order. Dialogs return to their own links, so a keyboard
/// user can continue along the row. The guide goes through the platform opener and leaves the pane available.
#[gpui::test]
fn welcome_links_open_their_destinations_and_keep_the_users_place(cx: &mut TestAppContext) {
    let fleet = open_main(cx, vec![listing(&[], &[]), fixture_hosts(&[0])]);
    let window = fleet.cx;
    assert_eq!(
        test_support::focused_id(window).as_deref(),
        Some(PANE_START_ID)
    );

    test_support::keys(window, "tab");
    assert_eq!(
        test_support::focused_id(window).as_deref(),
        Some("welcome-pane-add-host")
    );
    test_support::keys(window, "enter");
    assert!(node(&frame(window), "add-host-cancel").is_some());
    test_support::keys(window, "escape");
    assert_eq!(
        test_support::focused_id(window).as_deref(),
        Some("welcome-pane-add-host")
    );

    test_support::keys(window, "tab");
    assert_eq!(
        test_support::focused_id(window).as_deref(),
        Some("welcome-pane-get-started")
    );
    test_support::keys(window, "enter");
    assert_eq!(
        window.opened_url().as_deref(),
        Some(crate::welcome::GET_STARTED_URL)
    );
    assert_eq!(
        test_support::focused_id(window).as_deref(),
        Some("welcome-pane-get-started")
    );

    test_support::keys(window, "tab");
    assert_eq!(
        test_support::focused_id(window).as_deref(),
        Some("welcome-pane-feedback")
    );
    test_support::keys(window, "enter");
    assert!(node(&frame(window), "feedback-cancel").is_some());
    test_support::keys(window, "escape");
    assert_eq!(
        test_support::focused_id(window).as_deref(),
        Some("welcome-pane-feedback")
    );
}

/// The marks introduce every built-in agent in the launcher's order, leaving out shells and experimental agents
/// (R-TSY1J). Names stay available to a screen reader, even when the row shows only pictures.
#[gpui::test]
fn welcome_marks_name_the_built_in_agents_in_launcher_order(cx: &mut TestAppContext) {
    let fleet = open_main(cx, vec![listing(&[], &[])]);
    let expected = crate::launcher::HARNESS_PICKER_ORDER
        .into_iter()
        .filter(|agent| !agent.is_shell() && !agent.is_experimental())
        .map(|agent| agent.display_name())
        .collect::<Vec<_>>();
    let nodes = frame(fleet.cx);
    let names = nodes
        .iter()
        .filter(|node| {
            node.element_id
                .as_deref()
                .is_some_and(|id| id.starts_with("welcome-pane-mark-"))
        })
        .map(|node| node.label.as_deref().expect("each mark names its agent"))
        .collect::<Vec<_>>();
    assert_eq!(names, expected);
    assert_eq!(
        node(&nodes, "welcome-pane-marks").and_then(|group| group.label.as_deref()),
        Some(format!("Works with {}", expected.join(", ")).as_str()),
    );
    // The expectation above repeats the pane's own filter, so check the exclusion against the agent list directly: an
    // experimental agent is in the launcher's order, and no mark names it.
    let experimental = crate::launcher::HARNESS_PICKER_ORDER
        .into_iter()
        .filter(|agent| agent.is_experimental())
        .map(|agent| agent.display_name())
        .collect::<Vec<_>>();
    assert!(
        !experimental.is_empty(),
        "the premise: the launcher offers an experimental agent"
    );
    for name in experimental {
        assert!(!names.contains(&name), "{name} has a Welcome mark");
    }
}

/// Removing the last session closes the focused terminal and transfers focus to Start a session. This lets someone
/// who deletes their last session immediately start another.
#[gpui::test]
fn removing_the_last_session_sends_focus_to_welcome(cx: &mut TestAppContext) {
    let mut fleet = open_main(
        cx,
        vec![listing(&["a"], &[session("a")]), preferences(&["a"], None)],
    );
    fleet.go_live(0);
    assert!(
        terminal_focused(fleet.cx),
        "the premise: a's terminal is home"
    );

    fleet.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: meta(&[]),
        upsert: Vec::new(),
        remove: vec!["a".into()],
    });
    settle(fleet.cx);
    assert_eq!(fleet.selected(), None);
    assert_eq!(fleet.phase(0), FakePhase::Closed);
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some(PANE_START_ID)
    );
}

/// When a session created elsewhere replaces Welcome, its terminal becomes the keyboard's resting place. Focus
/// would otherwise still name the Start button whose pane has gone away.
#[gpui::test]
fn the_first_session_pushed_into_an_empty_fleet_can_take_focus(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, vec![listing(&[], &[]), fixture_hosts(&[0])]);
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some(PANE_START_ID)
    );

    fleet.push_b();
    assert_eq!(fleet.selected().as_deref(), Some("b"));
    assert!(node(&frame(fleet.cx), PANE_START_ID).is_none());
    assert!(terminal_focused(fleet.cx));
}

/// The fleet can become empty while nothing is open and nothing else the pane watches moves: a listing that failed
/// (the helm could not read it, so it claimed nothing and opened nothing) comes back complete and empty. Only the card
/// follower's empty-fleet flag tells the pane then, so this is the test that keeps it. (The helm cannot deliver a first
/// listing after the snapshot: a push to a collection no snapshot installed is a protocol violation, and the reset
/// that follows syncs the pane anyway.) Its opening check also keeps the rule that Start a session is home only on proof that the
/// fleet is empty; the unread listing's case of that rule is pinned on the shared proof itself
/// (`session_list::tests::only_a_complete_available_empty_listing_is_an_empty_fleet`). Specified: a window whose
/// snapshot holds a failed session listing with no rows opens nothing and does not focus Start a session; once an available,
/// complete, empty listing is pushed, Start a session holds focus and still nothing is open.
#[gpui::test]
fn a_listing_that_comes_back_empty_sends_focus_to_welcome(cx: &mut TestAppContext) {
    let mut failed = listing(&[], &[]);
    failed.meta.availability = Availability::Unavailable {
        error: "down".into(),
    };
    let mut fleet = open_main(cx, vec![failed, preferences(&[], None)]);
    assert_eq!(fleet.selected(), None, "the premise: nothing is open");
    assert_ne!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some(PANE_START_ID),
        "the premise: a failed listing does not make Start a session home"
    );

    fleet
        .helm
        .push(change(listing_meta(&[], 0, false), &[], &[]));
    settle(fleet.cx);
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some(PANE_START_ID)
    );
    assert_eq!(fleet.selected(), None);
    assert!(fleet.attached().is_empty());
}

/// R-R9CNH. Keep the wait explanation reachable and consume activation
/// over an empty fleet until a host change settles.
#[gpui::test]
fn busy_start_stays_home_over_an_empty_fleet(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, vec![listing(&[], &[]), preferences(&[], None)]);
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some(PANE_START_ID),
        "the premise: Start a session is home"
    );

    let probe = fleet.probe_in_flight();
    let start = node(&frame(fleet.cx), PANE_START_ID)
        .cloned()
        .expect("Start a session is drawn");
    assert!(start.flags.focusable && !start.flags.click);
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some(PANE_START_ID)
    );
    test_support::keys(fleet.cx, "enter space");
    assert!(!test_support::any_open(fleet.cx));
    fleet.helm.reply(probe, 200, Some(serde_json::json!({})));
    settle(fleet.cx);
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some(PANE_START_ID),
        "Start a session drawn enabled again takes focus back"
    );
}

/// The opening both empty-fleet launch tests share: the main window over an empty fleet, with Start a session home; the launcher
/// opened on a complete Command draft (sending nothing); Launch pressed, which sends one create. Returns the fleet and
/// that create's envelope id, to answer it by.
fn launched_over_an_empty_fleet(cx: &mut TestAppContext) -> (Fleet<'_>, u64) {
    let mut fleet = open_main(
        cx,
        vec![
            listing(&[], &[]),
            fixture_hosts(&[0]),
            preferences(&[], None),
        ],
    );
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some(PANE_START_ID),
        "the premise: Start a session is home over an empty fleet"
    );
    fleet.cx.update(|window, cx| {
        let mark = focus::Mark::take(cx);
        assert!(
            crate::launcher::view::open(command_draft(), &mark, window, cx).is_some(),
            "the premise: the launcher opened"
        );
    });
    settle(fleet.cx);
    let none = serde_json::json!([]);
    assert!(
        creates_answering(&mut fleet.helm, fleet.cx, &none).is_empty(),
        "the premise: opening sends no create"
    );
    click(fleet.cx, "launcher-launch");
    let [create] = &creates_answering(&mut fleet.helm, fleet.cx, &none)[..] else {
        panic!("Launch sent one create");
    };
    let create = create.id;
    (fleet, create)
}

impl Fleet<'_> {
    /// The helm pushes the listing that holds the launched session b, as it does before it answers the create.
    fn push_b(&mut self) {
        let state = listing(&["b"], &[session("b")]);
        self.helm.push(CollectionChanges {
            collection: state.collection,
            meta: state.meta,
            upsert: state.entries,
            remove: Vec::new(),
        });
        settle(self.cx);
    }
}

/// A key press counts as moving on (R-PZA4M), so exercise activation
/// separately from the uninterrupted launch that must select its terminal.
#[gpui::test]
fn busy_start_swallows_activation_during_the_first_launch(cx: &mut TestAppContext) {
    let (mut fleet, _create) = launched_over_an_empty_fleet(cx);
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some(PANE_START_ID)
    );
    test_support::keys(fleet.cx, "enter space");
    assert!(!test_support::any_open(fleet.cx));
    assert!(
        !fleet
            .helm
            .commands()
            .iter()
            .any(|command| command.path == "/api/sessions")
    );
}

/// A first launch over an empty fleet ends with focus on the new terminal. Exercise the ordering in R-6XCCZ.
/// Busy Start must yield before selection so the first terminal can take focus (R-7MQW1).
#[gpui::test]
fn a_first_launch_over_an_empty_fleet_ends_on_the_new_sessions_terminal(cx: &mut TestAppContext) {
    let (mut fleet, create) = launched_over_an_empty_fleet(cx);
    let start_focused = |fleet: &mut Fleet<'_>| {
        test_support::focused_id(fleet.cx).as_deref() == Some(PANE_START_ID)
    };
    assert!(start_focused(&mut fleet));
    fleet.push_b();
    assert!(
        !start_focused(&mut fleet),
        "after the listing, Start a session does not hold focus"
    );
    fleet
        .helm
        .reply(create, 200, Some(session("b").entry().value));
    settle(fleet.cx);
    assert_eq!(fleet.selected().as_deref(), Some("b"));
    assert!(
        terminal_focused(fleet.cx),
        "the new session's terminal holds focus"
    );
    assert!(
        !start_focused(&mut fleet),
        "after the reply, Start a session does not hold focus"
    );
}

/// Over an empty fleet, moving on to Hosts must leave nothing selected and the Started report must not blame
/// a filter (R-PZA4M, R-KYPFG). The list would ordinarily select a session as soon as the helm pushes the
/// first row, before the launch's reply can check whether the user moved on. The old app
/// guarded exactly this race (its `nonblocking-launch.spec.ts` "New from an empty visible fleet preserves no selection
/// after opening Hosts"). Specified: over an empty fleet, Launch sends one create and Hosts is pressed; the listing
/// holding b selects nothing; the create's reply naming b still selects nothing, Hosts still shows and the "Started"
/// report names b.
#[gpui::test]
fn a_first_launch_the_user_moved_on_from_selects_nothing(cx: &mut TestAppContext) {
    let (mut fleet, create) = launched_over_an_empty_fleet(cx);
    click(fleet.cx, "hosts-panel-toggle");
    let hosts_shown = |fleet: &mut Fleet<'_>| node(&frame(fleet.cx), "hosts-panel").is_some();
    assert!(hosts_shown(&mut fleet), "the premise: Hosts shows");

    fleet.push_b();
    assert_eq!(fleet.selected(), None, "the pushed row opened nothing");

    fleet
        .helm
        .reply(create, 200, Some(session("b").entry().value));
    settle(fleet.cx);
    assert_eq!(fleet.selected(), None, "the reply opened nothing");
    assert!(hosts_shown(&mut fleet), "Hosts still shows");
    let report = node(&frame(fleet.cx), "launch-started-report")
        .and_then(|node| node.label.as_ref().map(ToString::to_string));
    assert_eq!(report.as_deref(), Some("Started “b”"));
}

impl Fleet<'_> {
    /// Start Add host's probe, which makes New unavailable, and return its envelope id, to answer it by. Every other
    /// command sent meanwhile is answered with success, as [`Fleet::deletes`] does.
    fn probe_in_flight(&mut self) -> u64 {
        let path = start_host_change(self.cx, HostChange::Probe);
        let mut probe = None;
        for command in self.helm.commands() {
            if command.path == path {
                probe = Some(command.id);
            } else {
                self.helm.reply(command.id, 200, None);
            }
        }
        probe.expect("the premise: the probe is in flight")
    }
}

// ---- The Delete shortcut ------------------------------------------------------------------------------------------

/// R-SSWX3: the session shortcuts "work from terminal focus without sending their chord to the
/// program", and Delete keeps its ordinary confirmation there. The terminal is where focus usually is, so this is the
/// shortcut's common case; the key table names the chord an app shortcut, which is what lets the binding take it before
/// the terminal does. Specified: with a's terminal live and focused, the chord asks the Delete question and the program
/// receives nothing; Enter confirms, which sends a's Delete, and focus goes back to a's terminal.
#[gpui::test]
fn the_delete_shortcut_from_a_focused_terminal_asks_and_never_reaches_the_program(
    cx: &mut TestAppContext,
) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    assert!(
        terminal_focused(fleet.cx),
        "the premise: a's terminal has focus"
    );
    fleet.helm.commands();

    keys(fleet.cx, DELETE_SESSION_CHORD);
    assert!(
        fleet.cx.debug_bounds("prompt").is_some(),
        "the question opened"
    );
    assert_eq!(fleet.input(0), [], "the chord never reached the program");

    let deletes = |helm: &mut farhelm_helm_client::fake::FakeHelm| {
        helm.commands()
            .into_iter()
            .filter(|command| command.method == Method::Delete)
            .map(|command| command.path)
            .collect::<Vec<_>>()
    };
    assert!(
        deletes(&mut fleet.helm).is_empty(),
        "the question waits for consent"
    );
    keys(fleet.cx, "enter");
    assert_eq!(
        deletes(&mut fleet.helm),
        ["/api/sessions/a?refuse_if_tabs_open=true"]
    );
    assert!(
        terminal_focused(fleet.cx),
        "closing the question gave focus back"
    );
}

/// The old `session-action-shortcuts.spec.ts` case "browser Delete chord honors skipped confirmations and deletes the
/// open session". The chord is the header's Delete "with its ordinary confirmation" (R-X3S14),
/// and Skip session confirmations is part of that: a chord that still asked would make the setting useless from the
/// terminal, where the user's hands are. Specified: with Skip on and a's terminal live and focused, the chord sends
/// one Delete of a guarded against new tabs, opens no question and reaches the program with nothing. The row stays
/// drawn while the Delete is unanswered. Once the helm removes a and answers, b is open.
#[gpui::test]
fn the_delete_shortcut_with_questions_skipped_deletes_the_open_session_at_once(
    cx: &mut TestAppContext,
) {
    let skipping = farhelm_proto::ui_channel::Preferences {
        visit_history: vec!["a".to_owned()],
        skip_session_confirmations: Some(true),
        welcome_seen: Some(true),
        ..Default::default()
    };
    let mut fleet = open_main(
        cx,
        vec![
            listing(&["a", "b"], &[session("a"), session("b")]),
            preferences_state(skipping),
        ],
    );
    fleet.go_live(0);
    assert!(
        terminal_focused(fleet.cx),
        "the premise: a's terminal has focus"
    );
    fleet.deletes();

    keys(fleet.cx, DELETE_SESSION_CHORD);
    // As `Fleet::deletes`, but keeping each Delete's path: every other command is answered at once, in order.
    let mut deletes = Vec::new();
    for command in fleet.helm.commands() {
        if command.method == Method::Delete {
            deletes.push(command);
        } else {
            fleet.helm.reply(command.id, 200, None);
        }
    }
    let [delete] = &deletes[..] else {
        panic!("one Delete was sent, not {}", deletes.len());
    };
    assert_eq!(delete.path, "/api/sessions/a?refuse_if_tabs_open=true");
    assert!(fleet.cx.debug_bounds("prompt").is_none(), "nothing asked");
    assert_eq!(fleet.input(0), [], "the chord never reached the program");
    assert!(
        node(&frame(fleet.cx), "session-row-a").is_some(),
        "a's row stays while the Delete runs"
    );

    fleet
        .helm
        .push(change(listing_meta(&["b"], 1, false), &[], &["a"]));
    fleet.helm.reply(delete.id, 200, None);
    settle(fleet.cx);
    assert_eq!(fleet.selected().as_deref(), Some("b"));
}

/// The exception to the case above: a session with an open terminal tab asks even with Skip session confirmations on
/// (R-PAD9D). On a Mac the Delete chord, ⌘W, is the chord terminal emulators close a tab with,
/// so it is the one most easily pressed by accident. Specified: with Skip on (asserted as the premise), a's agent
/// terminal live and focused and a listing one shell tab, the chord opens the Delete question, sends no Delete and
/// reaches the program with nothing; with focus on the question's Confirm, Enter then sends a's Delete.
#[gpui::test]
fn the_delete_shortcut_asks_with_questions_skipped_while_tabs_are_open(cx: &mut TestAppContext) {
    let skipping = farhelm_proto::ui_channel::Preferences {
        visit_history: vec!["a".to_owned()],
        skip_session_confirmations: Some(true),
        welcome_seen: Some(true),
        ..Default::default()
    };
    let mut fleet = open_main(
        cx,
        vec![
            listing(&["a", "b"], &[session("a").tabs(1), session("b")]),
            preferences_state(skipping),
        ],
    );
    let agent = fleet
        .opened
        .borrow()
        .iter()
        .position(|(_, attach)| attach.session == "a" && attach.tab.is_none())
        .expect("the premise: a's agent terminal is attached");
    fleet.go_live(agent);
    assert!(
        fleet.cx.update(|_, cx| {
            let store = crate::session::current_store(cx).unwrap();
            crate::session_list::menu::skips_questions(store.read(cx).collections())
        }),
        "the premise: Skip session confirmations is on"
    );
    assert!(
        terminal_focused(fleet.cx),
        "the premise: a's agent terminal has focus"
    );
    fleet.deletes();

    keys(fleet.cx, DELETE_SESSION_CHORD);
    assert!(
        fleet.cx.debug_bounds("prompt").is_some(),
        "the question opened despite the preference"
    );
    assert!(
        fleet.deletes().is_empty(),
        "nothing was sent before the answer"
    );
    assert_eq!(
        fleet.input(agent),
        [],
        "the chord never reached the program"
    );
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some("prompt-confirm"),
        "the premise: the question's focus starts on Confirm"
    );
    keys(fleet.cx, "enter");
    assert_eq!(fleet.deletes_and_replaces(), ["/api/sessions/a"]);
}

/// The modal half of the old `session-action-shortcuts.spec.ts` case "browser Delete chord yields to a visible modal
/// and an ordinary text field" (the text field half is `actions_tests.rs`'s): R-QZBPF, "A visible modal keeps keyboard
/// ownership". A chord that reached the header from under a dialog would ask, or with questions skipped delete, behind
/// the dialog the user is working in. The session list's tests pin an open menu; this pins a dialog over a live
/// terminal. Specified, under the Linux click rule: with a's terminal live, a click on the Settings gear opens
/// Settings with focus on its first switch; the chord then leaves Settings open with focus on that switch, opens no
/// question, sends no Delete and reaches the program with nothing.
#[gpui::test]
fn the_delete_shortcut_does_nothing_under_an_open_dialog(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet
        .cx
        .update(|_, cx| focus::set_click_focuses_controls(true, cx));
    fleet.go_live(0);
    fleet.deletes();
    click(fleet.cx, "app-settings-toggle");
    let first_switch = "settings-skip-session-confirmations";
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some(first_switch),
        "the premise: Settings is open with focus on its first switch"
    );

    keys(fleet.cx, DELETE_SESSION_CHORD);
    assert!(test_support::any_open(fleet.cx), "Settings is still open");
    assert_eq!(
        test_support::focused_id(fleet.cx).as_deref(),
        Some(first_switch)
    );
    assert!(fleet.cx.debug_bounds("prompt").is_none(), "nothing asked");
    assert!(fleet.deletes().is_empty(), "no Delete was sent");
    assert_eq!(fleet.input(0), [], "the chord never reached the program");
}

// ---- A Delete of the open session ---------------------------------------------------------------------------------

/// What the reconnect card says once a Delete's detach has dropped the stream: the detach the supervisor sends when it
/// deletes a session carries `other`, which the stream answers by reconnecting.
const RECONNECTING: &str = "Session unavailable — reconnecting";

/// The reconnect card's and the red status band's selectors, which the tests tell apart: a drop the stream recovers
/// from shows the card, and must never show the band.
const CARD: &str = "terminal-reconnect-card";
const BAND: &str = "terminal-status-banner";

/// What the row and the scrim say while a Delete that stops the running agent is in flight.
const STOPPING: &str = "Stopping agent…";

/// The state message of a program that a signal ended: what the agent's terminal sends when a Delete kills it.
fn ended_by_signal(signal: i32) -> GridOutput {
    serde_json::from_value(
        serde_json::json!({"t":"state","mouse":"off","focus":false,"alt_screen":false,
        "default_fg":null,"default_bg":null,"history_trimmed":false,"exit":{"signal":signal}}),
    )
    .unwrap()
}

impl Fleet<'_> {
    /// The ids of the Deletes the window sent since the last call. Every other command (the open session's seen mark,
    /// the remembered selection) is answered with success at once, because the fake answers in order and a test
    /// answers its Delete after them.
    fn deletes(&mut self) -> Vec<u64> {
        let mut found = Vec::new();
        for command in self.helm.commands() {
            if command.method == Method::Delete {
                found.push(command.id);
            } else {
                self.helm.reply(command.id, 200, None);
            }
        }
        found
    }

    /// With a open and live, delete it with the shortcut and its confirmation, and return the Delete's id, unanswered.
    fn delete_open_session(&mut self) -> u64 {
        self.deletes();
        keys(self.cx, DELETE_SESSION_CHORD);
        keys(self.cx, "enter");
        let [id] = self.deletes()[..] else {
            panic!("one Delete was sent");
        };
        id
    }

    /// The `index`th stream sees what a Delete does to its session, or anything else that kills the agent and detaches
    /// the viewer: the agent is ended by SIGTERM, then the viewer is detached with `other`, which drops the stream into
    /// a reconnect.
    fn delete_happens_to(&mut self, index: usize) {
        {
            let mut opened = self.opened.borrow_mut();
            let terminal = &mut opened[index].0;
            terminal.output(ended_by_signal(15));
            terminal.detach(Some(DetachCode::Other), "session deleted");
        }
        settle(self.cx);
    }

    /// How far the pane's terminal lifts its shown screen now; `None` before a screen is shown and measured.
    fn lift(&mut self) -> Option<f32> {
        let pane = self.pane.clone();
        self.cx.update(|_, cx| {
            let terminal = pane.update(cx, |pane, cx| {
                pane.mounted
                    .current(cx)
                    .as_ref()
                    .and_then(|mounted| mounted.set.as_ref())
                    .map(|set| set.read(cx).agent().clone())
            });
            terminal.and_then(|terminal| terminal.read(cx).shown_lift(cx))
        })
    }

    /// The pane's agent terminal, under the current UI session; `None` while the pane shows none.
    fn agent(&mut self) -> Option<Entity<AttachedTerminal>> {
        let pane = self.pane.clone();
        self.cx.update(|_, cx| {
            pane.update(cx, |pane, cx| {
                pane.mounted
                    .current(cx)
                    .as_ref()
                    .and_then(|mounted| mounted.set.as_ref())
                    .map(|set| set.read(cx).agent().clone())
            })
        })
    }

    /// Whether the pane's terminal's stream is coming back from a drop, held or not: what its reconnect card says,
    /// whether or not the card is drawn.
    fn reconnecting(&mut self) -> bool {
        let terminal = self.agent();
        self.cx
            .update(|_, cx| terminal.is_some_and(|terminal| terminal.read(cx).reconnecting()))
    }

    /// The pane's terminal's own status line, held or not: the stream's state as the terminal knows it.
    fn status_words(&mut self) -> Option<String> {
        let pane = self.pane.clone();
        self.cx.update(|_, cx| {
            let terminal = pane.update(cx, |pane, cx| {
                pane.mounted
                    .current(cx)
                    .as_ref()
                    .and_then(|mounted| mounted.set.as_ref())
                    .map(|set| set.read(cx).agent().clone())
            });
            terminal
                .and_then(|terminal| terminal.read(cx).status_line())
                .map(|line| line.words.to_string())
        })
    }

    /// How many times a fresh frame painted `text`.
    fn painted_count(&mut self, text: &str) -> usize {
        painted(&frame(self.cx))
            .iter()
            .filter(|painted| *painted == text)
            .count()
    }

    /// Whether the last frame drew the element under `selector`.
    fn drawn(&mut self, selector: &'static str) -> bool {
        self.cx.debug_bounds(selector).is_some()
    }
}

/// R-GDF5Z: from the moment a Delete is committed until the helm answers, "a scrim over its
/// terminal says it again", as an expected wait. Without it a user watching the terminal sees nothing happen for the
/// seconds an agent takes to stop. The scrim must not take the terminal's keys or presses: the old overlay took no
/// pointer events, and focus belongs where the user left it. Specified: once a's Delete is confirmed, the scrim is
/// drawn and "Stopping agent…" is painted three times (the row, the header in place of its actions, and the scrim); a's
/// terminal holds focus and a typed letter reaches its program; after focus moves to b's menu button, a click on the
/// scrim focuses a's terminal; once the helm refuses, the scrim is gone.
#[gpui::test]
fn a_pending_delete_puts_a_scrim_over_the_terminal_until_the_helm_answers(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    assert!(!fleet.drawn("terminal-delete-scrim"), "the premise");

    let id = fleet.delete_open_session();
    assert!(fleet.drawn("terminal-delete-scrim"));
    assert_eq!(
        fleet.painted_count(STOPPING),
        3,
        "the row, the header and the scrim"
    );
    assert!(terminal_focused(fleet.cx));
    keys(fleet.cx, "x");
    assert_eq!(fleet.input(0), [letter("x", 88)], "keys still reach a");

    click(fleet.cx, "session-menu-b");
    keys(fleet.cx, "escape");
    assert!(
        !terminal_focused(fleet.cx),
        "the premise: focus is on b's menu button"
    );
    click(fleet.cx, "terminal-delete-scrim");
    assert!(
        terminal_focused(fleet.cx),
        "the press went through the scrim"
    );

    fleet
        .helm
        .reply(id, 409, Some(serde_json::json!("the agent is busy")));
    settle(fleet.cx);
    assert!(!fleet.drawn("terminal-delete-scrim"));
    assert_eq!(fleet.painted_count(STOPPING), 0);
}

/// Delete asks about the shell, so its progress must keep naming the shell after the user confirms. The row,
/// the header in place of its actions, and the scrim over the live Bash terminal each show "Stopping shell…".
#[gpui::test]
fn a_pending_shell_delete_names_the_shell_on_all_three_surfaces(cx: &mut TestAppContext) {
    let bash = session("a").launch(serde_json::json!({
        "kind": "agent",
        "selection": {"harness": "bash", "permissions": null},
        "start": ["bash", "{farhelm_args}"],
        "resume": null,
    }));
    let mut fleet = open_main(
        cx,
        vec![listing(&["a"], &[bash]), preferences(&["a"], None)],
    );
    fleet.go_live(0);
    let shell = fleet.agent().expect("the shell terminal is mounted");
    assert!(
        fleet.cx.update(|_, cx| shell.read(cx).is_live()),
        "the premise: the shell has finished replaying"
    );
    assert!(!fleet.drawn("terminal-delete-scrim"), "the premise");

    fleet.delete_open_session();
    assert!(fleet.drawn("terminal-delete-scrim"));
    assert_eq!(fleet.painted_count("Stopping shell…"), 3);
    assert_eq!(fleet.painted_count(STOPPING), 0);
}

/// R-GDF5Z: "The terminal's own 'Detached' notice, which the Delete itself causes, is held back meanwhile". The Delete
/// kills the agent and detaches the viewer, and both would otherwise show as failures (an exit line, the "Session
/// unavailable" reconnect card) under a Delete that is going exactly as asked. Specified: with a's Delete in flight,
/// the agent ended by signal 15 and the viewer detached with `other`, the terminal's stream is reconnecting (the
/// premise), yet no exit line and no card are drawn, the card's words are not painted, and the screen is not lifted to
/// make room for either; the scrim still shows.
#[gpui::test]
fn the_terminal_holds_back_what_the_delete_does_to_it(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    fleet.delete_open_session();

    fleet.delete_happens_to(0);
    assert!(fleet.reconnecting(), "the premise");
    assert!(!fleet.drawn(CARD));
    assert_eq!(fleet.painted_count(RECONNECTING), 0);
    assert!(!fleet.drawn("terminal-exit"));
    assert_eq!(fleet.lift(), Some(0.), "no room taken for hidden lines");
    assert!(fleet.drawn("terminal-delete-scrim"));
}

/// R-GDF5Z: "If the Delete fails, the row and header come back with the refusal shown, and a held notice appears". A
/// Delete can fail after it has killed the agent, and then what it did to the terminal is real and stays: the user
/// needs to see that the agent is gone and the terminal is not live. Specified: with a's Delete in flight and the
/// agent killed and detached as above, a refusal takes the scrim away and the held exit line appears in the frame the
/// app draws on its own (checked before any frame the test forces, so a terminal that missed the release would fail),
/// with the screen lifted for it; the row and the header show the helm's words, and the reconnect card shows "Session
/// unavailable — reconnecting", with no red band.
#[gpui::test]
fn a_refused_delete_shows_the_notices_it_held(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    let id = fleet.delete_open_session();
    fleet.delete_happens_to(0);
    assert!(!fleet.drawn("terminal-exit"), "the premise: held");

    fleet.helm.reply(
        id,
        409,
        Some(serde_json::json!("the session's tabs did not close")),
    );
    settle(fleet.cx);
    assert!(!fleet.drawn("terminal-delete-scrim"));
    assert!(fleet.drawn("terminal-exit"));
    assert!(
        fleet.lift().is_some_and(|lift| lift > 0.),
        "the exit line takes its row"
    );
    assert_eq!(
        fleet.painted_count("the session's tabs did not close"),
        2,
        "the row and the header"
    );
    assert_eq!(fleet.painted_count(RECONNECTING), 1);
    assert!(fleet.drawn(CARD));
    assert!(!fleet.drawn(BAND));
}

/// A Delete that succeeds removes its session, and the selection rules open the next one once it has settled
/// (R-Y9ZAR). Nothing of the deleted session's hold may reach the next terminal: its own exit and
/// detach are real news. Specified: after a's Delete, a's death and detach, a pushed listing without a and the
/// helm's success, b is open and its stream attached; once live, no scrim is drawn, and b's own agent ending and its
/// viewer detaching show the exit line and the reconnect card ("Session unavailable — reconnecting"), with no red band.
#[gpui::test]
fn after_a_successful_delete_the_next_terminal_shows_normally(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    let id = fleet.delete_open_session();
    fleet.delete_happens_to(0);
    fleet.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: meta(&["b"]),
        upsert: Vec::new(),
        remove: vec!["a".into()],
    });
    settle(fleet.cx);
    fleet.helm.reply(id, 200, None);
    settle(fleet.cx);
    assert_eq!(fleet.selected().as_deref(), Some("b"));
    assert_eq!(fleet.attached(), ["a", "b"]);
    assert_eq!(fleet.phase(0), FakePhase::Closed);

    fleet.go_live(1);
    assert!(!fleet.drawn("terminal-delete-scrim"));
    assert!(terminal_focused(fleet.cx));
    fleet.delete_happens_to(1);
    assert_eq!(fleet.painted_count(RECONNECTING), 1);
    assert!(fleet.drawn(CARD));
    assert!(!fleet.drawn(BAND));
    assert!(fleet.drawn("terminal-exit"));
}

/// Uploads leave the terminal when an acknowledged Delete takes away the last open session, even under a
/// filter where omission cannot prove the session gone. The window still has to tell the user which files
/// were interrupted and what is known about each outcome. A reconnect keeps both banners until Dismiss.
#[gpui::test]
fn deleting_the_only_filtered_session_shows_interrupted_uploads_without_a_terminal(
    cx: &mut TestAppContext,
) {
    let (mut helm, connection) = started(cx);
    let opened = serve_terminals(&connection, cx);
    let (mut transfers, served) = FakeTransfers::new();
    cx.update(|cx| connection.update(cx, |connection, _| connection.serve_transfers(served)));

    let mut sessions = listing(&["a"], &[session("a").title("Build artifacts")]);
    sessions.meta = filtered(&["a"], 2, 1);
    helm.connect(vec![sessions, preferences(&["a"], None)]);
    cx.run_until_parked();
    let (main, cx) = test_support::open_view(cx, MainView::new);
    let pane = cx.update(|_, cx| main.read(cx).session_pane().clone());
    let mut fleet = Fleet {
        cx,
        helm,
        pane,
        opened,
    };
    fleet.go_live(0);
    assert_eq!(fleet.selected().as_deref(), Some("a"));
    assert!(
        terminal_focused(fleet.cx),
        "Paste goes to the live terminal"
    );
    let files = [
        "Cargo.toml",
        "src/lib.rs",
        "src/bootstrap.rs",
        "src/main_view.rs",
        "src/session.rs",
    ]
    .map(|file| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file));
    fleet.cx.write_to_clipboard(ClipboardItem {
        entries: vec![ClipboardEntry::ExternalPaths(ExternalPaths(
            files.to_vec().into(),
        ))],
    });
    fleet.cx.dispatch_action(crate::actions::Paste);
    settle(fleet.cx);
    let started_uploads = transfers.take();
    let [
        FakeTransfer::Upload {
            session,
            filename,
            answer,
            ..
        },
    ] = started_uploads.as_slice()
    else {
        panic!("expected only the first upload to have been sent, got {started_uploads:?}");
    };
    assert_eq!(session, "a");
    assert_eq!(filename, "Cargo.toml");
    assert!(
        !answer.abandoned(),
        "the first upload is still waiting for its reply"
    );
    assert_eq!(fleet.painted_count("Attaching 5 files…"), 1);

    let id = fleet.delete_open_session();
    fleet.helm.push(change(filtered(&[], 1, 0), &[], &["a"]));
    settle(fleet.cx);
    fleet.cx.update(|_, cx| {
        let store = crate::session::current_store(cx).expect("the helm remains connected");
        assert!(
            !crate::session::listing_proves_gone(store.read(cx).collections(), "a"),
            "the remaining listing cannot prove disappearance"
        );
    });
    fleet.helm.reply(id, 200, None);
    settle(fleet.cx);
    assert_eq!(fleet.selected(), None);
    assert!(
        fleet.agent().is_none(),
        "the pane has no terminal to take the lines"
    );
    assert!(answer.abandoned(), "the request went with its terminal");
    assert!(
        transfers.take().is_empty(),
        "the waiting uploads never went out"
    );

    let posted = fleet.cx.update(|_, cx| notices::posted(cx));
    let [
        Notice::InterruptedUpload(sent),
        Notice::InterruptedUpload(waiting),
    ] = posted.as_slice()
    else {
        panic!("expected two interrupted-upload banners, got {posted:?}")
    };
    assert_eq!(
        sent.sentence().accessible_name().as_ref(),
        "1 upload was interrupted. The file may or may not have arrived. Session: Build artifacts. File: Cargo.toml"
    );
    assert_eq!(
        waiting.sentence().accessible_name().as_ref(),
        "4 uploads were interrupted before they were sent. Session: Build artifacts. Files: lib.rs, bootstrap.rs, main_view.rs and session.rs"
    );

    let sent_dismiss = format!("notice-dismiss-interrupted-upload-{}", sent.key());
    let waiting_dismiss = format!("notice-dismiss-interrupted-upload-{}", waiting.key());
    assert_eq!(
        test_support::label(fleet.cx, &sent_dismiss).as_deref(),
        Some("Dismiss")
    );
    assert_eq!(
        test_support::label(fleet.cx, &waiting_dismiss).as_deref(),
        Some("Dismiss")
    );
    fleet.helm.break_channel();
    settle(fleet.cx);
    let mut empty = listing(&[], &[]);
    empty.meta = filtered(&[], 1, 0);
    fleet.helm.connect(vec![empty, preferences(&[], None)]);
    settle(fleet.cx);
    let dismiss = |cx: &mut VisualTestContext, id: &str| {
        test_support::show_next_frame(cx);
        let button = frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .expect("the upload banner still shows its Dismiss button after the reset");
        cx.simulate_click(button.bounds.center(), gpui::Modifiers::none());
        settle(cx);
    };
    dismiss(fleet.cx, &sent_dismiss);
    assert_eq!(
        fleet.cx.update(|_, cx| notices::posted(cx)),
        [posted[1].clone(), Notice::ConnectionLost],
        "Dismiss withdraws only the banner clicked after the reconnect"
    );
    dismiss(fleet.cx, &waiting_dismiss);
    assert_eq!(
        fleet.cx.update(|_, cx| notices::posted(cx)),
        [Notice::ConnectionLost]
    );
}

/// A single batch can exceed the space for all notices. With real font metrics the user must be able to scroll
/// from the outcome to the last escaped name and dismiss the banner without losing the terminal's focus to it.
#[test]
fn a_long_upload_banner_wraps_and_scrolls_to_the_last_file() {
    use crate::host_text::{HostText, tests::paints_isolated};

    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut fleet = open_main(cx, a_and_b());
        fleet.go_live(0);
        assert!(terminal_focused(fleet.cx));
        let long = "x".repeat(180);
        let mut files = vec![HostText::from_host(long.clone()); 32];
        files.push(HostText::from_host("last\u{202e}.log"));
        let upload = Rc::new(notices::InterruptedUploads::new(None, files, false));
        let dismiss = format!("notice-dismiss-interrupted-upload-{}", upload.key());
        let notice = Notice::InterruptedUpload(upload);
        fleet.cx.update(|_, cx| {
            // Start below another banner so leaving the scroll offset at zero cannot pass for revealing the batch.
            notices::post(Notice::ConnectionLost, cx);
            notices::post(notice.clone(), cx);
        });
        settle(fleet.cx);
        assert!(terminal_focused(fleet.cx));
        let viewport = test_support::bounds(fleet.cx, "window-notice-banners");
        assert!(
            viewport.size.height <= fleet.cx.update(|window, _| window.viewport_size().height) / 2.
        );
        let expected = format!(
            "33 uploads were interrupted before they were sent. Files: {} and last<U+202E>.log",
            vec![long; 32].join(", ")
        );
        assert_eq!(test_support::notice_words(fleet.cx), Some(expected));

        let pointer = viewport.center();
        fleet
            .cx
            .simulate_mouse_move(pointer, None, gpui::Modifiers::none());
        let scroll = |cx: &mut VisualTestContext, delta| {
            cx.simulate_event(gpui::ScrollEvent {
                position: pointer,
                delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(delta))),
                ..Default::default()
            });
            settle(cx);
            frame(cx)
        };
        // GPUI records one box for the entire wrapped sentence. Its two ends are visible in different frames.
        let words = |nodes: Vec<gpui::DriverNode>| {
            nodes
                .into_iter()
                .flat_map(|node| node.texts)
                .find(|line| {
                    line.text
                        .contains("33 uploads were interrupted before they were sent")
                })
                .expect("the painted upload banner")
        };
        let arrival = frame(fleet.cx);
        assert!(!arrival.iter().any(|node| {
            node.element_id.as_deref() == Some("notice-dismiss-ConnectionLost")
                && node.bounds.bottom() > viewport.top()
        }));
        let top = words(arrival);
        assert_eq!(top.visible_bounds.top(), top.bounds.top());
        assert!(top.visible_bounds.bottom() < top.bounds.bottom());
        let bottom = scroll(fleet.cx, -10000.);
        let button = bottom
            .iter()
            .find(|node| node.element_id.as_deref() == Some(&dismiss))
            .expect("Dismiss")
            .bounds;
        let end = words(bottom);
        assert!(paints_isolated(&end.text, "last<U+202E>.log"));
        assert_eq!(end.visible_bounds.bottom(), end.bounds.bottom());
        assert_eq!(end.visible_bounds.size.width, end.bounds.size.width);
        assert!(button.top() >= viewport.top() && button.bottom() <= viewport.bottom());
        assert!(terminal_focused(fleet.cx));
        fleet
            .cx
            .simulate_click(button.center(), gpui::Modifiers::none());
        settle(fleet.cx);
        assert!(terminal_focused(fleet.cx));
        assert!(
            !fleet
                .cx
                .update(|_, cx| notices::posted(cx))
                .contains(&notice)
        );
    });
}

/// Undismissed uploads can outnumber the window's available lines. A second interruption of the same file must
/// scroll into view on its own without moving focus. The pane keeps its working area and older notices stay reachable.
/// Reposting the same connection warning moves its single banner to the bottom and reveals it again, including at
/// reconnect when the region is rebuilt.
#[gpui::test]
fn a_full_notice_stack_reveals_the_latest_upload_without_hiding_the_pane(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    let pane_before = test_support::bounds(fleet.cx, "main-pane");
    assert!(terminal_focused(fleet.cx));
    let uploads: Vec<_> = (1..=48)
        .map(|index| {
            Rc::new(notices::InterruptedUploads::new(
                Some(crate::host_text::HostText::from_host("Build artifacts")),
                vec![crate::host_text::HostText::from_host(format!(
                    "report-{}.zip",
                    index.min(47)
                ))],
                true,
            ))
        })
        .collect();
    let (latest, earlier) = uploads.split_last().unwrap();
    let previous = earlier.last().unwrap();
    assert_eq!(
        latest.sentence().accessible_name(),
        previous.sentence().accessible_name(),
        "the two occurrences have identical text"
    );
    fleet.cx.update(|_, cx| {
        notices::post(Notice::ConnectionLost, cx);
        for upload in earlier {
            notices::post(Notice::InterruptedUpload(upload.clone()), cx);
        }
    });
    settle(fleet.cx);
    let viewport = test_support::bounds(fleet.cx, "window-notice-banners");
    let pane = test_support::bounds(fleet.cx, "main-pane");
    let window_height = fleet.cx.update(|window, _| window.viewport_size().height);
    assert!(
        viewport.size.height <= window_height / 2.,
        "the notice region is capped"
    );
    assert!(
        pane.size.height >= pane_before.size.height * 0.4,
        "the notices leave room to use the terminal"
    );
    assert!(
        pane.top() >= viewport.bottom(),
        "the pane stays below the notices"
    );
    let visible_dismiss = |cx: &mut VisualTestContext, upload: &notices::InterruptedUploads| {
        let id = format!("notice-dismiss-interrupted-upload-{}", upload.key());
        frame(cx)
            .into_iter()
            .find(|node| {
                node.element_id.as_deref() == Some(id.as_str())
                    && node.bounds.top() >= viewport.top()
                    && node.bounds.bottom() <= viewport.bottom()
            })
            .map(|node| node.bounds)
    };
    assert!(visible_dismiss(fleet.cx, previous).is_some());
    assert!(
        visible_dismiss(fleet.cx, &earlier[0]).is_none(),
        "the existing banners overflow"
    );
    let pointer = viewport.center();
    fleet
        .cx
        .simulate_mouse_move(pointer, None, gpui::Modifiers::none());
    fleet.cx.simulate_event(gpui::ScrollEvent {
        position: pointer,
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(10000.))),
        ..Default::default()
    });
    settle(fleet.cx);
    assert!(
        visible_dismiss(fleet.cx, &earlier[0]).is_some(),
        "the oldest banner is still reachable"
    );
    assert!(
        visible_dismiss(fleet.cx, previous).is_none(),
        "the user is looking at old notices"
    );
    fleet
        .cx
        .update(|_, cx| notices::post(Notice::InterruptedUpload(latest.clone()), cx));
    settle(fleet.cx);
    let dismiss =
        visible_dismiss(fleet.cx, latest).expect("the newly posted interruption is visible");
    assert!(
        terminal_focused(fleet.cx),
        "revealing the notice leaves focus on the terminal"
    );
    fleet
        .cx
        .simulate_click(dismiss.center(), gpui::Modifiers::none());
    settle(fleet.cx);
    let posted = fleet.cx.update(|_, cx| notices::posted(cx));
    assert!(!posted.contains(&Notice::InterruptedUpload(latest.clone())));
    assert!(posted.contains(&Notice::InterruptedUpload(previous.clone())));

    let latest_visible = |cx: &mut VisualTestContext| {
        frame(cx).iter().any(|node| {
            node.element_id.as_deref() == Some("notice-dismiss-ConnectionLost")
                && node.bounds.top() >= viewport.top()
                && node.bounds.bottom() <= viewport.bottom()
        })
    };
    assert!(
        !latest_visible(fleet.cx),
        "the earlier connection warning is out of view"
    );
    fleet
        .cx
        .update(|_, cx| notices::post(Notice::ConnectionLost, cx));
    settle(fleet.cx);
    assert!(
        latest_visible(fleet.cx),
        "the repeated warning scrolled into view"
    );
    let posted = fleet.cx.update(|_, cx| notices::posted(cx));
    assert_eq!(posted.last(), Some(&Notice::ConnectionLost));
    assert_eq!(
        posted
            .iter()
            .filter(|notice| **notice == Notice::ConnectionLost)
            .count(),
        1
    );
    fleet.helm.break_channel();
    settle(fleet.cx);
    assert!(!fleet.drawn("window-notice-banners"));
    fleet.helm.connect(a_and_b());
    settle(fleet.cx);
    assert!(
        latest_visible(fleet.cx),
        "the rebuilt stack reveals the same latest notice"
    );
}

/// The hold and the scrim belong to the open session's own Delete: R-NJQ00 lets Deletes of other sessions run while
/// the user works in this one, and what happens to this one's agent then is real news. Specified: with a open and
/// live, b's Delete confirmed from its row and unanswered, a's agent ending and its viewer detaching show the exit line
/// and the reconnect card, and no scrim and no red band are drawn.
#[gpui::test]
fn a_delete_of_another_session_leaves_the_open_terminal_alone(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    fleet.deletes();
    click(fleet.cx, "session-menu-b");
    click(fleet.cx, "session-menu-delete");
    click(fleet.cx, "prompt-confirm");
    assert_eq!(
        fleet.deletes().len(),
        1,
        "the premise: b's Delete is in flight"
    );

    fleet.delete_happens_to(0);
    assert!(!fleet.drawn("terminal-delete-scrim"));
    assert_eq!(fleet.painted_count(RECONNECTING), 1);
    assert!(fleet.drawn(CARD));
    assert!(!fleet.drawn(BAND));
    assert!(fleet.drawn("terminal-exit"));
}

// ---- A Restart of the open session --------------------------------------------------------------------------------

impl Fleet<'_> {
    /// The ids of the Restarts the window sent since the last call; every other command is answered with success at
    /// once, as [`Fleet::deletes`] does.
    fn restarts(&mut self) -> Vec<u64> {
        let mut found = Vec::new();
        for command in self.helm.commands() {
            if command.method == Method::Post && command.path.ends_with("/restart") {
                found.push(command.id);
            } else {
                self.helm.reply(command.id, 200, None);
            }
        }
        found
    }

    /// With a open and live and its agent working, restart it from the header and confirm, and return the Restart's
    /// id, unanswered.
    fn restart_open_session(&mut self) -> u64 {
        self.restarts();
        click(self.cx, "session-header-restart");
        click(self.cx, "prompt-confirm");
        let [id] = self.restarts()[..] else {
            panic!("one Restart was sent");
        };
        id
    }

    /// The `index`th stream sees what a Restart does to its session: the supervisor moves the viewer to the relaunched
    /// terminal with a detach carrying `other`, which drops the stream into a reconnect.
    fn restart_happens_to(&mut self, index: usize) {
        self.opened.borrow_mut()[index]
            .0
            .detach(Some(DetachCode::Other), "session restarted");
        settle(self.cx);
    }

    /// Neither the reconnect card nor the red band is drawn, and the terminal has no status line of its own: what the
    /// pane must show at every step of a Restart that reattaches while it is pending.
    fn shows_no_outage(&mut self, step: &str) {
        assert!(!self.drawn(CARD), "{step}: no card");
        assert!(!self.drawn(BAND), "{step}: no red band");
        assert_eq!(self.status_words(), None, "{step}: no status line");
        assert_eq!(self.painted_count(RECONNECTING), 0, "{step}");
    }
}

/// The old app's `terminal-restart.spec.ts`, "a restarted session reconnects without a detach banner": a Restart moves
/// the viewer to the relaunched terminal with a detach that reconnects, and showing an outage for the reattach the user
/// just asked for reads as a failure. The old spec watched every banner change through the Restart, since a final check
/// alone would miss a flash; here every step is checked, in the order the real stream gives them: the supervisor
/// detaches the viewer, the helm answers the Restart while the stream still waits its first rung, and only then does
/// the reattach happen. Holding the reconnect card for the Restart was decided by the migration's orchestrator on
/// 2026-11-15; it covers the whole recovery the Restart began, since the helm's answer comes before the reattach.
/// Specified: with a's Restart confirmed and unanswered, the viewer's `other` detach puts the stream into a reconnect
/// (the premise), and neither the card nor the red band is drawn, nor any status line; the same holds once the helm
/// answers the Restart, while the reattach's attempt runs, while its replay arrives and once it is live; a typed key
/// then reaches the new attachment.
#[gpui::test]
fn a_restart_reattaches_without_a_card_or_a_red_band(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    let id = fleet.restart_open_session();
    fleet.shows_no_outage("restart sent");

    fleet.restart_happens_to(0);
    assert!(
        fleet.reconnecting(),
        "the premise: the restart's detach reconnects"
    );
    fleet.shows_no_outage("reconnecting");

    fleet.helm.reply(id, 200, None);
    settle(fleet.cx);
    assert!(
        fleet.reconnecting(),
        "the premise: answered before the reattach"
    );
    fleet.shows_no_outage("answered, still waiting to reattach");

    fleet.opened.borrow_mut()[0].0.end_wait();
    settle(fleet.cx);
    fleet.shows_no_outage("the reattach's attempt");

    let replay = {
        let mut opened = fleet.opened.borrow_mut();
        let asked = opened[0].0.attach();
        let replay = screen(asked.cols, asked.rows);
        opened[0].0.output(replay[0].clone());
        replay
    };
    settle(fleet.cx);
    fleet.shows_no_outage("catching up");
    {
        let mut opened = fleet.opened.borrow_mut();
        for message in replay.into_iter().skip(1) {
            opened[0].0.output(message);
        }
        opened[0].0.replay_complete();
    }
    settle(fleet.cx);
    assert!(!fleet.reconnecting(), "the premise: live again");
    fleet.shows_no_outage("live");

    // Choosing the open session again focuses its terminal, wherever the Restart's question left focus.
    click(fleet.cx, "session-row-a");
    assert!(
        terminal_focused(fleet.cx),
        "the premise: a's terminal has focus"
    );
    fleet.input(0);
    keys(fleet.cx, "x");
    assert_eq!(fleet.input(0), [letter("x", 88)]);
}

/// The hold covers the reattach the Restart asked for, not an outage: once that reattach fails, the stream is down for
/// reasons of its own, and the user needs the card and its Reconnect now (decided by the migration's orchestrator on
/// 2026-11-15: show the card if the reattach fails). The card must appear in the frame the app draws on its own when
/// the attempt fails, or a window the user only watches would keep hiding it. Specified: with a's Restart confirmed,
/// the viewer detached with `other` and the helm's answer in, no card is drawn; when the reattach's first attempt
/// fails, the card is drawn (checked before any frame the test forces) with its words painted once, and no red band;
/// once the stream reattaches and goes live, the card goes.
#[gpui::test]
fn a_restarts_failed_reattach_shows_the_card(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    let id = fleet.restart_open_session();
    fleet.restart_happens_to(0);
    fleet.helm.reply(id, 200, None);
    settle(fleet.cx);
    assert!(fleet.reconnecting(), "the premise: reconnecting");
    assert!(!fleet.drawn(CARD), "the premise: held past the answer");

    fleet.opened.borrow_mut()[0].0.drop_link();
    settle(fleet.cx);
    assert!(fleet.drawn(CARD));
    assert_eq!(fleet.painted_count(RECONNECTING), 1);
    assert!(!fleet.drawn(BAND));

    fleet.go_live(0);
    assert!(!fleet.drawn(CARD));
}

/// A reattach can also fail after its socket attached: it drops in the middle of its replay. The stream then starts
/// its ladder over (an attachment resets it), so the next wait is numbered attempt 1 again and the attempt number
/// alone never shows the failure; held, the old screen would sit there taking no input with nothing saying so, for as
/// long as the reattaches keep dropping. Specified: with a's Restart confirmed, the viewer detached with `other` and
/// the helm's answer in, no card is drawn; the reattach attaches and its replay begins (still no card), then its link
/// drops before the replay completes, and the card is drawn with no red band.
#[gpui::test]
fn a_restarts_reattach_that_drops_mid_replay_shows_the_card(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    let id = fleet.restart_open_session();
    fleet.restart_happens_to(0);
    fleet.helm.reply(id, 200, None);
    settle(fleet.cx);
    assert!(!fleet.drawn(CARD), "the premise: held past the answer");

    {
        let mut opened = fleet.opened.borrow_mut();
        let asked = opened[0].0.attach();
        opened[0]
            .0
            .output(screen(asked.cols, asked.rows)[0].clone());
    }
    settle(fleet.cx);
    assert!(!fleet.drawn(CARD), "the premise: catching up, still held");

    fleet.opened.borrow_mut()[0].0.drop_link();
    settle(fleet.cx);
    assert!(fleet.reconnecting(), "the premise: reconnecting again");
    assert!(fleet.drawn(CARD));
    assert!(!fleet.drawn(BAND));
}

/// The Restart hold is narrower than the Delete's on purpose: a Restart detaches the viewer only to move it, with a
/// detach the stream recovers from by itself, so a stall that lands while it is pending is not the Restart's doing,
/// and its band and Reconnect are the user's only way back. Specified: with a's Restart confirmed and unanswered, a
/// detach as stalled draws the red band with Reconnect.
#[gpui::test]
fn a_restart_does_not_hold_back_a_stall(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    fleet.restart_open_session();
    fleet.opened.borrow_mut()[0].0.detach(
        Some(DetachCode::Stalled),
        farhelm_proto::DETACH_REASON_STALLED,
    );
    settle(fleet.cx);
    assert!(fleet.drawn(BAND));
    assert!(fleet.drawn(STATUS_RECONNECT_ID));
    assert!(!fleet.drawn(CARD));
}

/// Old `terminal-restart.spec.ts`, "a restart whose response is lost still recovers the terminal", the pane's half.
/// Why: a Restart relaunches the agent whether or not its answer gets back, and the supervisor has moved the viewer by
/// then, so a terminal whose recovery waited on that answer would sit dead for a session that is running perfectly
/// well. The stream reattaches by itself, and no part of showing the reattach may wait on the answer. The helm's half,
/// what it records from a restart's reply, is farhelm-helm `a_reply_carrying_unknown_never_erases_a_known_status`; a
/// reply lost to a broken channel is a reset, whose reattach is `a_reset_reattaches_the_surviving_selection`. The old
/// case's other assertion, that the failure is surfaced, is the header's
/// `a_restart_says_after_two_seconds_how_long_it_has_waited_and_then_its_refusal`.
///
/// Spec: with a's Restart confirmed and never answered, the viewer's `other` detach puts the stream into a reconnect
/// (the premise); its reattach attaches and replays, and the terminal is live with no card, no red band and no status
/// line, while the Restart is still in flight; a typed key reaches the new attachment.
#[gpui::test]
fn a_restart_whose_answer_never_comes_still_recovers_the_terminal(cx: &mut TestAppContext) {
    let mut fleet = open_main(cx, a_and_b());
    fleet.go_live(0);
    fleet.restart_open_session();
    fleet.restart_happens_to(0);
    assert!(
        fleet.reconnecting(),
        "the premise: the restart's detach reconnects"
    );

    fleet.go_live(0);
    assert!(!fleet.reconnecting(), "live again");
    fleet.shows_no_outage("live, the Restart unanswered");
    assert!(
        fleet
            .cx
            .update(|_, cx| crate::session_list::restart::in_flight("a", cx)),
        "the premise: the Restart is still in flight"
    );

    click(fleet.cx, "session-row-a");
    assert!(
        terminal_focused(fleet.cx),
        "the premise: a's terminal has focus"
    );
    fleet.input(0);
    keys(fleet.cx, "x");
    assert_eq!(fleet.input(0), [letter("x", 88)]);
}

// ---- A Suspend of the open session's host -------------------------------------------------------------------------

impl Fleet<'_> {
    /// Start `work` on `key` in the window's operation store, as the control that sends it would, after answering
    /// whatever else the window sent, and return its id, unanswered. The path is a stand-in: the pane's hold reads only
    /// the work and the key.
    fn start_work(&mut self, key: OpKey, work: Work) -> u64 {
        self.restarts();
        self.cx.update(|_, cx| {
            let operations = crate::session::current_operations(cx).expect("a UI session");
            let path = farhelm_helm_client::ApiPath::api(&["work"]).unwrap();
            let command = Command::new(work, Method::Post, path, None, "POST /api/work");
            operations.update(cx, |operations, cx| {
                operations.start(&key, command, cx, |_, _| {}).unwrap();
            });
        });
        settle(self.cx);
        let sent = self.helm.commands();
        let [command] = &sent[..] else {
            panic!("one command was sent");
        };
        command.id
    }
}

/// During Suspend the terminal stream can end before the pushed session row goes stale. The window's own request
/// holds back the reconnect card during that gap. The sidebar-and-session-view area decided on the hold on
/// 2026-11-16, extending the orchestrator's 2026-11-15 Restart hold. Specified: with
/// a, on host 2, live, and its Suspend in flight on a's key (what the header and row send), a's `other` detach puts the
/// stream into a reconnect (the premise) and no card is drawn; once the helm refuses it and the stream's next attempt
/// fails, the card is drawn; with the stream still reconnecting (the premise before each check), a Stop and suspend on
/// a's key hides it until its refusal, a Suspend on host 2's key (the Hosts panel's) hides it again, and the push that
/// lists a stale before that Suspend's answer leaves it hidden after.
#[gpui::test]
fn a_suspend_from_this_window_holds_back_the_reconnect_card(cx: &mut TestAppContext) {
    let snapshot = vec![
        listing(&["a", "b"], &[session("a").host(2), session("b")]),
        preferences(&["a"], None),
    ];
    let mut fleet = open_main(cx, snapshot);
    fleet.go_live(0);
    let id = fleet.start_work(OpKey::session("a"), Work::Suspend);
    fleet.opened.borrow_mut()[0]
        .0
        .detach(Some(DetachCode::Other), "host suspending");
    settle(fleet.cx);
    assert!(fleet.reconnecting(), "the premise: the stream ended");
    assert!(!fleet.drawn(CARD), "the session's Suspend");

    fleet.helm.reply(id, 409, None);
    fleet.opened.borrow_mut()[0].0.drop_link();
    settle(fleet.cx);
    assert!(fleet.drawn(CARD), "refused, and the next attempt failed");

    let id = fleet.start_work(OpKey::session("a"), Work::StopAndSuspend);
    assert!(fleet.reconnecting(), "the premise");
    assert!(!fleet.drawn(CARD), "the session's Stop and suspend");
    fleet.helm.reply(id, 409, None);
    settle(fleet.cx);
    assert!(fleet.drawn(CARD), "refused");

    let id = fleet.start_work(OpKey::host(&HostView::key(2)), Work::Suspend);
    assert!(fleet.reconnecting(), "the premise");
    assert!(!fleet.drawn(CARD), "the Hosts panel's Suspend");
    let stale = [session("a").host(2).stale()];
    fleet
        .helm
        .push(change(listing_meta(&["a", "b"], 2, false), &stale, &[]));
    fleet.helm.reply(id, 200, None);
    settle(fleet.cx);
    assert!(fleet.reconnecting(), "the premise");
    assert!(!fleet.drawn(CARD), "stale once answered");
}

// ---- Resets --------------------------------------------------------------------------------------------------------

/// R-PFA82: nothing made for an old connection outlives it, and R-TQH4R keeps the selection by id. So the terminal
/// attached under the old UI session goes, and the session the snapshot builds attaches the same selection again, under
/// a new lease, with its own terminal home. Specified: with b open and live, a break closes b's stream and opens
/// nothing; the reconnect's snapshot, still listing b, opens one new stream for b, and once it is live a typed letter
/// reaches it and not the old one.
#[gpui::test]
fn a_reset_reattaches_the_surviving_selection(cx: &mut TestAppContext) {
    let snapshot = || {
        vec![
            listing(&["a", "b"], &[session("a"), session("b")]),
            preferences(&["b"], None),
        ]
    };
    let mut fleet = open_main(cx, snapshot());
    fleet.go_live(0);
    assert_eq!(fleet.attached(), ["b"], "the premise: b is open");

    fleet.helm.break_channel();
    settle(fleet.cx);
    assert_eq!(fleet.phase(0), FakePhase::Closed);
    assert_eq!(fleet.attached(), ["b"], "nothing attaches while inert");

    fleet.helm.connect(snapshot());
    settle(fleet.cx);
    assert_eq!(fleet.attached(), ["b", "b"]);
    {
        let opened = fleet.opened.borrow();
        assert_ne!(opened[0].1.lease, opened[1].1.lease);
    }
    fleet.go_live(1);
    assert!(terminal_focused(fleet.cx));
    keys(fleet.cx, "x");
    assert_eq!(fleet.input(1), [letter("x", 88)]);
    assert_eq!(fleet.input(0), []);
}

/// The reconnect creates fresh terminal streams while the tab choice outlives the UI session. After replay, typing
/// reaches the remembered shell through its new stream and the agent receives nothing.
#[gpui::test]
fn a_reset_restores_the_chosen_tab_on_its_new_stream(cx: &mut TestAppContext) {
    let snapshot = || {
        vec![
            listing(&["a", "b"], &[session("a"), session("b").tabs(1)]),
            preferences(&["b"], None),
        ]
    };
    let mut fleet = open_main(cx, snapshot());
    assert_eq!(
        fleet.attached(),
        ["b", "b"],
        "the premise: b and its tab are attached"
    );
    assert!(
        fleet
            .opened
            .borrow()
            .iter()
            .any(|(_, attach)| attach.tab.as_deref() == Some("tab-0")),
        "the snapshot listed the shell tab"
    );
    click(fleet.cx, "session-terminal-tab-tab-0");
    assert!(
        terminal_focused(fleet.cx),
        "the tab accepted focus before reset"
    );

    fleet.helm.break_channel();
    settle(fleet.cx);
    assert_eq!(fleet.phase(0), FakePhase::Closed);
    assert_eq!(fleet.phase(1), FakePhase::Closed);
    assert_eq!(fleet.attached(), ["b", "b"]);

    fleet.helm.connect(snapshot());
    settle(fleet.cx);
    let (agent, tab) = {
        let opened = fleet.opened.borrow();
        assert_eq!(opened.len(), 4);
        let find = |tab: Option<&str>| {
            opened[2..]
                .iter()
                .position(|(_, attach)| attach.session == "b" && attach.tab.as_deref() == tab)
                .expect("the reconnect attaches both terminals of b")
                + 2
        };
        (find(None), find(Some("tab-0")))
    };
    fleet.go_live(agent);
    fleet.go_live(tab);
    assert!(terminal_focused(fleet.cx));
    keys(fleet.cx, "x");
    assert_eq!(fleet.input(tab), [letter("x", 88)]);
    assert_eq!(fleet.input(agent), []);
}

/// Exercise the controller against the actual focused main surface. The fake
/// owns the sender so the test can hold back Ready and the final buffer
/// independently, including after the GUI stopped or discarded a recording.
mod voice {
    use super::*;
    use crate::direct_agent::DirectAgentView;
    use crate::test_support::{advance, press, release};
    use crate::voice::{
        self, InputDevice, Level, MAX_SAMPLES, Recording, VoiceEvent, VoiceEvents, VoiceRecorder,
        controller, files::Stopped, recordings,
    };
    use farhelm_helm_client::fake::terminal::{FakeDirectAgent, FakeDirectAgentRequest};
    use farhelm_helm_client::fake::transfers::FakeAnswer;
    use farhelm_helm_client::transfers::UploadSource;
    use farhelm_proto::direct_agent::{DirectAgentInput, PermissionRequest};
    use gpui::accesskit::Live;
    use std::cell::Cell;
    use std::time::Duration;

    #[derive(Default)]
    struct Mic {
        starts: RefCell<Vec<Start>>,
        /// What macOS calls the one device, or "USB".
        name: Cell<Option<&'static str>>,
        /// A missing default still leaves the USB microphone available to pin.
        default: Cell<bool>,
        list_error: Cell<bool>,
    }

    struct Start {
        uid: Option<String>,
        remaining: usize,
        events: VoiceEvents,
        stopped: Rc<Cell<bool>>,
    }

    struct Handle(Rc<Cell<bool>>);
    impl Recording for Handle {
        fn stop(&self) {
            assert!(!self.0.replace(true), "one stop per stream");
        }
    }

    impl VoiceRecorder for Mic {
        fn devices(&self) -> Result<Vec<InputDevice>, String> {
            if self.list_error.get() {
                return Err("Can't list microphones.".into());
            }
            Ok(vec![InputDevice {
                uid: "usb".into(),
                name: self.name.get().unwrap_or("USB").into(),
                default: self.default.get(),
            }])
        }
        fn start(
            &self,
            uid: Option<String>,
            remaining: usize,
            _level: Level,
            events: VoiceEvents,
        ) -> Result<Box<dyn Recording>, String> {
            let stopped = Rc::default();
            self.starts.borrow_mut().push(Start {
                uid,
                remaining,
                events,
                stopped: Rc::clone(&stopped),
            });
            Ok(Box::new(Handle(stopped)))
        }
        fn quit(&self) {}
    }

    /// Give the connection both real GUI paths before its first snapshot,
    /// so a successful send must reach the fake transfer service.
    fn live(cx: &mut TestAppContext) -> (Fleet<'_>, Rc<Mic>, FakeTransfers) {
        let (mut helm, connection) = started(cx);
        let opened = serve_terminals(&connection, cx);
        let (transfers, served) = FakeTransfers::new();
        let mic = Rc::new(Mic::default());
        cx.update(|cx| {
            voice::install(mic.clone(), cx);
            connection.update(cx, |connection, _| connection.serve_transfers(served));
        });
        // A collection absent from the opening snapshot ignores all
        // later pushes, including the suspension these tests exercise.
        let mut snapshot = a_and_b();
        snapshot.push(crate::hosts::tests::hosts(&[]));
        snapshot.push(crate::approvals::region_tests::waiting(&[]));
        helm.connect(snapshot);
        cx.run_until_parked();
        let (main, cx) = test_support::open_view(cx, MainView::new);
        let pane = cx.update(|_, cx| main.read(cx).session_pane().clone());
        let mut fleet = Fleet {
            cx,
            helm,
            pane,
            opened,
        };
        fleet.go_live(0);
        assert!(terminal_focused(fleet.cx));
        assert_eq!(fleet.phase(0), FakePhase::Attached);
        (fleet, mic, transfers)
    }

    /// A voice press can outlast an alert's grace period without ever
    /// sending input to the program. Count the press immediately and
    /// Escape independently, but only while focus is inside the pane.
    #[gpui::test]
    fn voice_keys_report_attention_only_inside_the_waiting_pane(cx: &mut TestAppContext) {
        use crate::session_pane::{
            INTERACTION_GAP, interaction_tests::interactions, reads_waiting,
        };
        use crate::test_support::focused_id;

        let (mut fleet, mic, mut transfers) = live(cx);
        fleet.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a").blocked()],
            &[],
        ));
        fleet
            .cx
            .update(|_, cx| crate::ticker::set_active_override(Some(true), cx));
        settle(fleet.cx);
        assert!(terminal_focused(fleet.cx));
        assert!(fleet.cx.update(|_, cx| reads_waiting("a", cx)));
        assert!(interactions(&mut fleet.helm).is_empty());

        fleet.cx.simulate_event(option(61, true));
        settle(fleet.cx);
        assert_eq!(mic.starts.borrow().len(), 1);
        assert_eq!(interactions(&mut fleet.helm), ["/api/sessions/a/attention"]);
        fleet.cx.simulate_event(option(61, false));
        advance(fleet.cx, INTERACTION_GAP);
        assert!(interactions(&mut fleet.helm).is_empty());
        assert!(terminal_focused(fleet.cx));
        assert!(fleet.cx.update(|_, cx| controller::active(cx)));
        keys(fleet.cx, "escape");
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert_eq!(interactions(&mut fleet.helm), ["/api/sessions/a/attention"]);

        let prefs = preferences_state(farhelm_proto::ui_channel::Preferences {
            visit_history: vec!["a".into()],
            welcome_seen: Some(true),
            voice_shortcut: Some("f5".into()),
            ..Default::default()
        });
        fleet.helm.push(CollectionChanges {
            collection: Collection::Preferences,
            meta: prefs.meta,
            upsert: prefs.entries,
            remove: Vec::new(),
        });
        advance(fleet.cx, INTERACTION_GAP);
        assert_eq!(fleet.cx.update(|_, cx| controller::shortcut(cx)), "f5");
        assert!(terminal_focused(fleet.cx));
        assert!(interactions(&mut fleet.helm).is_empty());
        press(fleet.cx, "f5", false);
        check_hint(fleet.cx, "Opening microphone…", false);
        assert_eq!(mic.starts.borrow().len(), 2);
        assert_eq!(interactions(&mut fleet.helm), ["/api/sessions/a/attention"]);
        press(fleet.cx, "f5", true);
        release(fleet.cx, "f5");

        click(fleet.cx, "sidebar-divider");
        advance(fleet.cx, INTERACTION_GAP);
        assert_eq!(focused_id(fleet.cx).as_deref(), Some("sidebar-divider"));
        assert!(
            fleet
                .cx
                .update(|_, cx| reads_waiting("a", cx) && controller::active(cx))
        );
        keys(fleet.cx, "escape");
        settle(fleet.cx);
        assert!(mic.starts.borrow()[1].events.is_closed());
        assert!(interactions(&mut fleet.helm).is_empty());
        assert!(fleet.input(0).is_empty());
        assert!(transfers.take().is_empty());
    }

    /// A frozen empty meter looks like a dead input. Hide it without moving
    /// the buttons across activation, and keep reporting time even without motion.
    #[gpui::test]
    fn voice_meter_leaves_the_buttons_in_place(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        let motion = |cx: &mut VisualTestContext, active, reduced| {
            cx.update(|_, cx| crate::ticker::set_reduced_motion(reduced, cx));
            if active {
                cx.update(|window, _| window.activate_window());
            } else {
                cx.deactivate_window();
            }
            settle(cx);
            cx.update(|window, cx| assert_eq!(crate::ticker::is_active(window, cx), active));
        };
        let buttons = |cx: &mut VisualTestContext| {
            ["voice-send", "voice-cancel"].map(|id| test_support::bounds(cx, id))
        };
        motion(fleet.cx, true, false);
        listen(&mut fleet, &mic, 0);
        let positions = buttons(fleet.cx);
        assert!(test_support::drawn(fleet.cx, "voice-level"));
        for (active, reduced) in [(true, true), (false, false)] {
            motion(fleet.cx, active, reduced);
            assert!(!test_support::drawn(fleet.cx, "voice-level"));
            assert_eq!(buttons(fleet.cx), positions);
            let before = test_support::label(fleet.cx, "voice-elapsed").unwrap();
            test_support::advance(fleet.cx, Duration::from_secs(1));
            assert_ne!(
                test_support::label(fleet.cx, "voice-elapsed").unwrap(),
                before
            );
            motion(fleet.cx, true, false);
            assert!(test_support::drawn(fleet.cx, "voice-level"));
            assert_eq!(buttons(fleet.cx), positions);
        }
    }

    /// Permission can take long enough for the default to change. Name the
    /// input we opened first on the narrow chip and in full on hover and
    /// for assistive technology. Binding alone doesn't mean we have audio.
    #[test]
    fn voice_pill_names_the_bound_default() {
        use crate::host_text::tests::paints_isolated;
        use crate::session_list::tests::texts_within;
        use crate::test_support::label;

        crate::launcher::view_tests::with_real_text_system(|cx| {
            let (mut fleet, mic, _transfers) = live(cx);
            mic.default.set(true);
            hands_free_opening(&mut fleet);
            assert_eq!(mic.starts.borrow()[0].uid, None);
            assert_eq!(
                label(fleet.cx, "voice-input").as_deref(),
                Some("Microphone: USB (System Default)")
            );
            mic.starts.borrow()[0]
                .events
                .try_send(VoiceEvent::Bound(Some(
                    "Desk\u{202e} studio microphone".into(),
                )))
                .unwrap();
            settle(fleet.cx);
            assert_eq!(
                label(fleet.cx, "voice-readiness").as_deref(),
                Some("Opening microphone…")
            );
            let expected = "Microphone: Desk<U+202E> studio microphone (System Default)";
            assert_eq!(label(fleet.cx, "voice-input").as_deref(), Some(expected));
            // Truncation can cut the closing isolate off the driver's text.
            // Check which end survived here and the full isolation in the tooltip.
            let chip = texts_within(&frame(fleet.cx), "voice-input-name");
            assert!(
                chip.iter()
                    .any(|line| line.text.contains("Desk") && line.text.ends_with('…')),
                "{chip:?}"
            );
            ready(&mut fleet, &mic, 0);
            assert_eq!(
                hover_help(fleet.cx, "voice-input").as_deref(),
                Some(expected)
            );
            assert!(
                texts_within(&frame(fleet.cx), "voice-mic")
                    .iter()
                    .any(|line| paints_isolated(&line.text, "Desk<U+202E> studio microphone"))
            );
        });
    }

    /// Cancel can beat the event task even after the backend has reported
    /// the bound name. The next stream must keep its own provisional name
    /// until its own reply, and clear it if that lookup failed.
    #[gpui::test]
    fn voice_pill_forgets_an_unconfirmed_default(cx: &mut TestAppContext) {
        use crate::test_support::label;

        let (mut fleet, mic, _transfers) = live(cx);
        hands_free_opening(&mut fleet);
        assert_eq!(
            label(fleet.cx, "voice-input").as_deref(),
            Some("Microphone: System Default")
        );
        fleet.cx.update(|window, cx| {
            mic.starts.borrow()[0]
                .events
                .try_send(VoiceEvent::Bound(Some("Cancelled".into())))
                .unwrap();
            controller::cancel(cx);
            mic.default.set(true);
            assert!(controller::press(window, cx));
            controller::release(window, cx);
        });
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert_eq!(mic.starts.borrow()[1].uid, None);
        assert_eq!(
            label(fleet.cx, "voice-input").as_deref(),
            Some("Microphone: USB (System Default)")
        );
        mic.starts.borrow()[1]
            .events
            .try_send(VoiceEvent::Bound(None))
            .unwrap();
        settle(fleet.cx);
        assert_eq!(
            label(fleet.cx, "voice-input").as_deref(),
            Some("Microphone: System Default")
        );
        assert_eq!(
            label(fleet.cx, "voice-readiness").as_deref(),
            Some("Opening microphone…")
        );
    }

    /// The menu previews a new choice. A change in macOS should reach
    /// the next menu without changing the identity of an open stream.
    #[gpui::test]
    fn voice_menu_refreshes_the_default_without_relabelling_the_recording(cx: &mut TestAppContext) {
        use crate::host_text::tests::paints_isolated;
        use crate::session_list::tests::texts_within;
        use crate::test_support::label;

        let (mut fleet, mic, _transfers) = live(cx);
        hands_free_opening(&mut fleet);
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Bound(Some("Desk".into())))
            .unwrap();
        ready(&mut fleet, &mic, 0);
        click(fleet.cx, "voice-input");
        assert_eq!(
            label(fleet.cx, "voice-default").as_deref(),
            Some("System Default")
        );
        assert_eq!(label(fleet.cx, "voice-device-usb").as_deref(), Some("USB"));
        keys(fleet.cx, "escape");

        mic.default.set(true);
        mic.name.set(Some("Air\u{202e}"));
        click(fleet.cx, "voice-input");
        assert_eq!(
            label(fleet.cx, "voice-default").as_deref(),
            Some("System Default (Air<U+202E>)")
        );
        assert!(
            texts_within(&frame(fleet.cx), "voice-default")
                .iter()
                .any(|line| paints_isolated(&line.text, "Air<U+202E>"))
        );
        assert_eq!(
            label(fleet.cx, "voice-device-usb").as_deref(),
            Some("Air<U+202E>")
        );
        keys(fleet.cx, "escape");

        mic.list_error.set(true);
        click(fleet.cx, "voice-input");
        assert_eq!(
            label(fleet.cx, "voice-default").as_deref(),
            Some("System Default")
        );
        assert!(label(fleet.cx, "voice-device-usb").is_none());
        assert!(
            test_support::notice_words(fleet.cx)
                .unwrap()
                .contains("Can't list microphones.")
        );
        keys(fleet.cx, "escape");
        assert_eq!(
            label(fleet.cx, "voice-input").as_deref(),
            Some("Microphone: Desk (System Default)")
        );
        assert_eq!(mic.starts.borrow().len(), 1);
    }

    /// A pointer aimed at Send must never end up over Cancel as the timer grows.
    /// Leave the recorder open past the cap to exercise a delayed final buffer.
    /// Only readiness should be announced, even when the warning appears.
    #[test]
    fn voice_final_minute_keeps_the_buttons_in_place() {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let (mut fleet, mic, _transfers) = live(cx);
            listen(&mut fleet, &mic, 0);
            fleet.cx.simulate_accessibility_activation();
            // Skip the intervening animation frames while keeping the shared
            // seconds clock running, as for hands-free dictation in the background.
            fleet.cx.deactivate_window();
            settle(fleet.cx);
            advance(fleet.cx, Duration::from_secs(539));
            fleet.cx.update(|window, _| window.activate_window());
            settle(fleet.cx);
            let mut before = None;
            for (step, expected) in [
                (0, "8:59"),
                (1, "9:00 / 10:00"),
                (12, "9:12 / 10:00"),
                (48, "10:00 / 10:00"),
                (1, "10:00 / 10:00"),
            ] {
                advance(fleet.cx, Duration::from_secs(step));
                let nodes = test_support::frame(fleet.cx);
                let timer = node(&nodes, "voice-elapsed").unwrap();
                assert_eq!(timer.role, Some(gpui::Role::Label));
                assert_eq!(test_support::spoken(timer), Some(expected));
                let lines = crate::session_list::tests::texts_within(&nodes, "voice-elapsed");
                assert_eq!(lines.len(), 1);
                assert_eq!(lines[0].text.as_ref(), expected);
                assert!(lines[0].bounds.size.width <= timer.bounds.size.width);
                let buttons =
                    ["voice-cancel", "voice-send"].map(|id| node(&nodes, id).unwrap().bounds);
                assert_eq!(buttons, *before.get_or_insert(buttons), "{expected}");
                let tree = test_support::accessibility_tree(fleet.cx);
                let live: Vec<_> = tree
                    .iter()
                    .filter(|node| !node["aria"]["live"].is_null())
                    .map(|node| node["element_id"].as_str())
                    .collect();
                assert_eq!(live, [Some("voice-readiness")]);
            }
        });
    }

    /// The pill must announce real readiness without resizing the PTY.
    /// A refused choice leaves that same recording live and cancellable.
    /// Each state is announced politely as it comes. The clock beside it is not, or a screen reader
    /// would count the seconds into the recording.
    #[gpui::test]
    fn voice_pill_waits_for_ready_and_keeps_the_mic_after_refusal(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet.opened.borrow_mut()[0].0.received();
        assert!(fleet.cx.update(controller::press));
        fleet.cx.update(controller::release);
        settle(fleet.cx);
        let said = |cx: &mut VisualTestContext| test_support::announced(cx, "voice-readiness");
        assert_eq!(
            said(fleet.cx),
            Some(("Opening microphone…".into(), Live::Polite))
        );
        assert!(test_support::label(fleet.cx, "voice-send").is_some());
        assert!(
            test_support::frame(fleet.cx)
                .iter()
                .any(|node| node.element_id.as_deref() == Some("voice-readiness")
                    && node.role == Some(gpui::Role::Status))
        );
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Ready)
            .unwrap();
        settle(fleet.cx);
        assert_eq!(
            said(fleet.cx),
            Some(("Listening — speak now".into(), Live::Polite))
        );
        assert!(test_support::label(fleet.cx, "voice-elapsed").is_some());
        // Whatever is inside a live element is live too, so look at the whole window, not only at the clock.
        let tree = test_support::accessibility_tree(fleet.cx);
        let live: Vec<_> = tree
            .iter()
            .filter(|node| !node["aria"]["live"].is_null())
            .map(|node| node["element_id"].as_str())
            .collect();
        assert_eq!(live, [Some("voice-readiness")]);
        assert!(
            !fleet.opened.borrow_mut()[0]
                .0
                .received()
                .iter()
                .any(|r| matches!(r, FakeTerminalRequest::Resize { .. }))
        );
        // The preference write shares the ordered lane with opening the session.
        crate::session_list::tests::acknowledge_commands(&mut fleet.helm);
        settle(fleet.cx);
        click(fleet.cx, "voice-input");
        assert_eq!(
            test_support::label(fleet.cx, "voice-device-usb").as_deref(),
            Some("USB")
        );
        click(fleet.cx, "voice-device-usb");
        settle(fleet.cx);
        let (id, body) = test_support::one_command(
            &mut fleet.helm,
            farhelm_helm_client::Method::Put,
            "/api/preferences",
        );
        assert_eq!(body, serde_json::json!({"voice_input_device_uid":"usb"}));
        assert!(!mic.starts.borrow()[0].stopped.get());
        fleet.helm.reply(id, 400, None);
        settle(fleet.cx);
        assert!(fleet.cx.update(|_, cx| {
            crate::notices::posted(cx)
                .iter()
                .any(|notice| matches!(notice, Notice::MicrophoneNotChanged(..)))
        }));
        assert!(!mic.starts.borrow()[0].stopped.get());
        click(fleet.cx, "voice-cancel");
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert!(test_support::label(fleet.cx, "voice-readiness").is_none());
        assert!(transfers.take().is_empty());
    }

    /// All pickers write the same preference. A push can arrive before the
    /// reply, but only the successful reply to our choice may stop the old
    /// stream and start another one on the chosen device.
    fn check_live_switch(
        cx: &mut TestAppContext,
        choose: impl FnOnce(&mut VisualTestContext),
    ) -> (Fleet<'_>, Rc<Mic>, FakeTransfers) {
        let (mut fleet, mic, transfers) = live(cx);
        fleet.cx.simulate_resize(gpui::size(px(1600.), px(1000.)));
        settle(fleet.cx);
        assert!(fleet.cx.update(controller::press));
        fleet.cx.update(controller::release);
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Ready)
            .unwrap();
        crate::session_list::tests::acknowledge_commands(&mut fleet.helm);
        settle(fleet.cx);
        assert_eq!(mic.starts.borrow()[0].uid, None);
        assert_eq!(
            test_support::label(fleet.cx, "voice-readiness").as_deref(),
            Some("Listening — speak now")
        );
        choose(fleet.cx);
        settle(fleet.cx);
        let (id, body) = test_support::one_command(
            &mut fleet.helm,
            farhelm_helm_client::Method::Put,
            "/api/preferences",
        );
        assert_eq!(body, serde_json::json!({"voice_input_device_uid":"usb"}));
        let prefs = preferences_state(farhelm_proto::ui_channel::Preferences {
            visit_history: vec!["a".into()],
            welcome_seen: Some(true),
            voice_input_device_uid: Some("usb".into()),
            ..Default::default()
        });
        fleet.helm.push(CollectionChanges {
            collection: Collection::Preferences,
            meta: prefs.meta,
            upsert: prefs.entries,
            remove: Vec::new(),
        });
        settle(fleet.cx);
        assert!(!mic.starts.borrow()[0].stopped.get());
        fleet.helm.reply(id, 200, None);
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].stopped.get());
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![1],
                capped: false,
            })
            .unwrap();
        settle(fleet.cx);
        assert_eq!(mic.starts.borrow().len(), 2);
        assert_eq!(mic.starts.borrow()[1].uid.as_deref(), Some("usb"));
        (fleet, mic, transfers)
    }

    /// The recording pill must switch the current prompt, even though
    /// its menu has already closed by the time the save completes.
    #[gpui::test]
    fn voice_pill_switches_the_live_microphone_after_save(cx: &mut TestAppContext) {
        let (fleet, _, _) = check_live_switch(cx, |cx| {
            click(cx, "voice-input");
            click(cx, "voice-device-usb");
        });
        fleet.cx.update(|_, cx| controller::cancel(cx));
        settle(fleet.cx);
    }

    /// Settings can switch a hands-free recording behind the dialog. Once
    /// the switch fails, even reselecting that input must leave the mic off.
    #[gpui::test]
    fn voice_settings_switches_the_live_microphone_after_save(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = check_live_switch(cx, |cx| {
            click(cx, "app-settings-toggle");
            click(cx, "settings-section-voice");
            click(cx, "settings-voice-device");
            click(cx, "settings-voice-device-option-usb");
        });

        mic.starts.borrow()[1]
            .events
            .try_send(VoiceEvent::Failed("Disconnected.".into()))
            .unwrap();
        settle(fleet.cx);
        let interrupted = kept(&mut fleet).unwrap();
        assert!(interrupted.reason.as_ref().is_some_and(Stopped::microphone));
        click(fleet.cx, "settings-voice-device");
        click(fleet.cx, "settings-voice-device-option-usb");
        confirm_usb(&mut fleet);
        assert_eq!(mic.starts.borrow().len(), 2);
        assert_eq!(fleet.helm.recording_host(), None);
        assert_eq!(kept(&mut fleet), Some(interrupted));
    }

    /// Check that the choice reached the helm and let the save complete.
    /// An unopened mic alone could also mean the menu never sent the choice.
    fn confirm_usb(fleet: &mut Fleet<'_>) {
        settle(fleet.cx);
        let (id, body) = test_support::one_command(
            &mut fleet.helm,
            farhelm_helm_client::Method::Put,
            "/api/preferences",
        );
        assert_eq!(body, serde_json::json!({"voice_input_device_uid":"usb"}));
        fleet.helm.reply(id, 200, None);
        settle(fleet.cx);
    }

    /// Only macOS shows the microphone in the session bar. It switches a
    /// live input but leaves a stopped recording alone, even with its bar
    /// in plain view.
    #[cfg(target_os = "macos")]
    #[gpui::test]
    fn voice_session_bar_switches_only_a_live_microphone(cx: &mut TestAppContext) {
        let choose = |cx: &mut VisualTestContext| {
            click(cx, voice::overlay::DETAILS_ID);
            click(cx, "voice-device-usb");
        };
        let (mut fleet, mic, _transfers) = check_live_switch(cx, choose);
        mic.starts.borrow()[1]
            .events
            .try_send(VoiceEvent::Failed("Disconnected.".into()))
            .unwrap();
        settle(fleet.cx);
        assert_kept(&mut fleet, "Disconnected.");
        choose(fleet.cx);
        confirm_usb(&mut fleet);
        assert_eq!(mic.starts.borrow().len(), 2);
        assert_kept(&mut fleet, "Disconnected.");
    }

    /// A switch from the live pill can race a disconnect. A late reply
    /// must not turn that switch into a request to resume the recording.
    #[gpui::test]
    fn voice_pill_choice_does_not_reopen_a_lost_input(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Samples(vec![1]))
            .unwrap();
        crate::session_list::tests::acknowledge_commands(&mut fleet.helm);
        settle(fleet.cx);
        click(fleet.cx, "voice-input");
        click(fleet.cx, "voice-device-usb");
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Failed("Disconnected.".into()))
            .unwrap();
        settle(fleet.cx);
        assert_kept(&mut fleet, "Disconnected.");
        confirm_usb(&mut fleet);
        assert_eq!(mic.starts.borrow().len(), 1);
        assert_kept(&mut fleet, "Disconnected.");
    }

    /// The interrupted recording's own Mic offers to continue it. The
    /// choice starts hands-free only after the save. Cancel must get both
    /// earlier samples back just as it would after Continue.
    #[gpui::test]
    fn voice_kept_mic_continues_after_save(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        let folder = save_recordings(fleet.cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        let before = kept(&mut fleet).unwrap();
        crate::session_list::tests::acknowledge_commands(&mut fleet.helm);
        settle(fleet.cx);
        click(fleet.cx, "voice-kept-input");
        click(fleet.cx, "voice-device-usb");
        assert_kept(&mut fleet, "Unplugged.");
        confirm_usb(&mut fleet);
        assert_eq!(mic.starts.borrow().len(), 2);
        assert_eq!(mic.starts.borrow()[1].remaining, MAX_SAMPLES - 2);
        assert_eq!(mic.starts.borrow()[1].uid.as_deref(), Some("usb"));
        ready(&mut fleet, &mic, 1);
        assert!(
            fleet
                .cx
                .update(|_, cx| controller::status(cx).unwrap().toggle)
        );
        assert_eq!(kept(&mut fleet), None);
        say(&mut fleet, &mic, 1, vec![3]);
        click(fleet.cx, "voice-cancel");
        settle(fleet.cx);
        assert_kept(&mut fleet, "Unplugged.");
        assert_eq!(saved_audio(&folder, before.id), [1, 0, 2, 0]);
        assert_eq!(kept(&mut fleet), Some(before));
    }

    /// A held key can outlast the tap deadline before the device opens.
    /// That must neither announce readiness nor turn the release into a tap.
    /// Once released, the prompt survives an unrelated chord while the
    /// recorder is still delivering its final buffer.
    #[gpui::test]
    fn voice_hold_waits_for_pcm_then_hands_off_one_wav(cx: &mut TestAppContext) {
        let (fleet, mic, mut transfers) = live(cx);
        fleet.cx.simulate_event(option(61, true));
        settle(fleet.cx);
        test_support::advance(fleet.cx, Duration::from_millis(350));
        assert!(fleet.cx.update(|_, cx| matches!(
            controller::status(cx).unwrap().phase,
            controller::Phase::Opening
        )));
        let starts = mic.starts.borrow();
        let first = &starts[0];
        first.events.try_send(VoiceEvent::Ready).unwrap();
        settle(fleet.cx);
        assert!(fleet.cx.update(|_, cx| matches!(
            controller::status(cx).unwrap().phase,
            controller::Phase::Listening { .. }
        )));
        fleet.cx.simulate_event(option(61, false));
        assert!(first.stopped.get());
        assert!(fleet.cx.update(|_, cx| controller::status(cx).is_none()));
        drop(starts);
        fleet.cx.simulate_event(option(61, true));
        keys(fleet.cx, "alt-backspace");
        fleet.cx.simulate_event(option(61, false));
        settle(fleet.cx);
        let starts = mic.starts.borrow();
        assert_eq!(starts.len(), 1);
        let first = &starts[0];
        assert!(!first.events.is_closed());
        assert!(matches!(
            fleet.input(0).as_slice(),
            [(GridInput::Key { key, .. }, true)] if key == "Backspace"
        ));
        first
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![17, -1],
                capped: false,
            })
            .unwrap();
        settle(fleet.cx);
        let sent = transfers.take();
        let [
            FakeTransfer::Upload {
                session,
                filename,
                source: UploadSource::Bytes(bytes),
                ..
            },
        ] = sent.as_slice()
        else {
            panic!("expected one upload, got {sent:?}")
        };
        assert_eq!(session, "a");
        assert_eq!(filename, "voice-1.wav");
        assert_eq!(*bytes, voice::wav(&[17, -1]));
    }

    /// Leave the first buffer outstanding. A tap lets the user leave the
    /// window without cancelling on blur as a held key would.
    fn hands_free_opening(fleet: &mut Fleet<'_>) {
        assert!(fleet.cx.update(controller::press));
        fleet.cx.update(controller::release);
        settle(fleet.cx);
        let status = fleet.cx.update(|_, cx| controller::status(cx).unwrap());
        assert!(status.toggle && matches!(status.phase, controller::Phase::Opening));
        assert_eq!(fleet.helm.recording_host(), Some(2));
    }

    /// Check both sides of the deadline. An expired pill alone wouldn't
    /// tell us whether the helm can restart its idle interval. `expected`
    /// is what the notice says became of the audio.
    fn expire_wait(fleet: &mut Fleet<'_>, remaining: Duration, expected: &str) {
        let last_second = Duration::from_secs(1);
        test_support::advance(fleet.cx, remaining - last_second);
        assert!(fleet.cx.update(|_, cx| controller::active(cx)));
        assert_eq!(fleet.helm.recording_host(), Some(2));
        test_support::advance(fleet.cx, last_second);
        assert!(!fleet.cx.update(|_, cx| controller::active(cx)));
        assert_eq!(fleet.helm.recording_host(), None);
        assert_timeout_notice(fleet.cx, expected);
    }

    /// The user may only see the window notice after coming back.
    fn assert_timeout_notice(cx: &mut VisualTestContext, expected: &str) {
        let posted = cx.update(|_, cx| notices::posted(cx));
        assert!(
            matches!(posted.as_slice(), [Notice::VoiceInputFailed(message)]
            if message.contains("10 minutes") && message.contains("microphone access") && message.contains(expected)),
            "{posted:?}"
        );
    }

    /// A forgotten permission prompt must release the host even while the
    /// window is inactive. A late grant can't revive the recording and
    /// the explanation must outlast the eight-second pill.
    #[gpui::test]
    fn voice_opening_times_out_in_an_inactive_window(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        hands_free_opening(&mut fleet);
        fleet.cx.deactivate_window();
        settle(fleet.cx);
        assert!(!fleet.cx.update(|window, _| window.is_window_active()));
        assert!(!mic.starts.borrow()[0].events.is_closed());
        expire_wait(&mut fleet, Duration::from_secs(600), "discarded");
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert!(
            mic.starts.borrow()[0]
                .events
                .try_send(VoiceEvent::Ready)
                .is_err()
        );
        test_support::advance(fleet.cx, Duration::from_secs(9));
        assert_timeout_notice(fleet.cx, "discarded");
        assert!(!fleet.cx.update(|_, cx| controller::active(cx)));
        assert_eq!(fleet.helm.recording_host(), None);
        assert!(transfers.take().is_empty());
    }

    /// Send hides the pill immediately. A blocked native start may never
    /// answer the stop request, so the original deadline still has to
    /// release the hold even if a late Ready arrives in the meantime.
    #[gpui::test]
    fn voice_send_cannot_extend_a_stalled_opening(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        hands_free_opening(&mut fleet);
        // Skip unrelated active-window animation frames during the wait.
        fleet.cx.deactivate_window();
        settle(fleet.cx);
        test_support::advance(fleet.cx, Duration::from_secs(540));
        fleet.cx.update(|window, cx| controller::send(window, cx));
        assert!(mic.starts.borrow()[0].stopped.get());
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Ready)
            .unwrap();
        settle(fleet.cx);
        assert!(!fleet.cx.update(|_, cx| controller::active(cx)));
        test_support::advance(fleet.cx, Duration::from_secs(59));
        assert_eq!(fleet.helm.recording_host(), Some(2));
        test_support::advance(fleet.cx, Duration::from_secs(1));
        assert_eq!(fleet.helm.recording_host(), None);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert_timeout_notice(fleet.cx, "discarded");
        assert!(transfers.take().is_empty());
    }

    /// Once Send has hidden the pill, only the recorder's answer ends the
    /// recording. Should macOS never close the microphone, the user would be
    /// left with a dead shortcut and no word about their prompt. After ten
    /// seconds what they said waits for them instead, the host may sleep and
    /// they can record again. A second Send mustn't push that moment back, and
    /// an answer after it mustn't send anything.
    #[gpui::test]
    fn voice_send_gives_up_on_a_microphone_that_never_closes(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1, 2]);
        fleet.cx.update(|window, cx| controller::send(window, cx));
        settle(fleet.cx);
        assert_draining(&mut fleet, &mic, 0, &mut transfers);
        test_support::advance(fleet.cx, Duration::from_secs(9));
        fleet.cx.update(|window, cx| controller::send(window, cx));
        settle(fleet.cx);
        assert_draining(&mut fleet, &mic, 0, &mut transfers);
        assert_eq!(fleet.helm.recording_host(), Some(2));
        test_support::advance(fleet.cx, Duration::from_secs(1));
        assert_kept(
            &mut fleet,
            "The microphone didn't close in time, so nothing was sent. What was recorded so far is kept so you can send it. If your Mac still shows the microphone in use, send the recording first if you can, then quit and reopen Farhelm.",
        );
        assert!(
            mic.starts.borrow()[0]
                .events
                .try_send(VoiceEvent::Finished {
                    samples: vec![3],
                    capped: false,
                })
                .is_err(),
            "a late answer has nobody to go to"
        );
        settle(fleet.cx);
        assert!(transfers.take().is_empty());
        let first = kept(&mut fleet).unwrap().id;
        assert_eq!(fleet.cx.update(|_, cx| recordings::recorded(first, cx)), 2);

        listen(&mut fleet, &mic, 1);
        assert_eq!(mic.starts.borrow()[1].remaining, MAX_SAMPLES);
        assert_eq!(fleet.helm.recording_host(), Some(2));
    }

    /// Closing can be slow without being stuck. An answer within the ten
    /// seconds is an ordinary Send, and its deadline must not strike the next
    /// recording.
    #[gpui::test]
    fn voice_send_waits_for_a_slow_close(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        fleet.cx.update(|window, cx| controller::send(window, cx));
        settle(fleet.cx);
        assert_draining(&mut fleet, &mic, 0, &mut transfers);
        test_support::advance(fleet.cx, Duration::from_secs(9));
        let answer = hand_off(&mut fleet, &mic, 0, false, &mut transfers);
        assert_delivery(&mut fleet, answer, true, "slow close");

        listen(&mut fleet, &mic, 1);
        test_support::advance(fleet.cx, Duration::from_secs(2));
        assert!(fleet.cx.update(|_, cx| controller::active(cx)));
        assert!(!mic.starts.borrow()[1].events.is_closed());
    }

    /// With nothing heard there is no recording to carry the reason, so the
    /// pill has to come back with it.
    #[gpui::test]
    fn voice_send_that_heard_nothing_still_explains_a_stuck_microphone(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        fleet.cx.update(|window, cx| controller::send(window, cx));
        settle(fleet.cx);
        assert_draining(&mut fleet, &mic, 0, &mut transfers);
        test_support::advance(fleet.cx, Duration::from_secs(10));
        let status = fleet.cx.update(|_, cx| controller::status(cx).unwrap());
        assert!(
            matches!(&status.phase, controller::Phase::Error(reason) if reason.contains("so nothing was recorded or sent"))
        );
        assert_eq!(kept(&mut fleet), None);
        assert_eq!(fleet.helm.recording_host(), None);
        assert!(transfers.take().is_empty());
    }

    /// Five minutes opening and eight listening exceed the opening deadline.
    /// The controller must keep listening until the recorder reports the
    /// sample limit or the user ends the recording.
    #[gpui::test]
    fn voice_listening_outlasts_the_opening_deadline(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        hands_free_opening(&mut fleet);
        // A hands-free recording keeps listening in the background. Avoid
        // drawing thirteen minutes of meter and cursor updates.
        fleet.cx.deactivate_window();
        settle(fleet.cx);
        test_support::advance(fleet.cx, Duration::from_secs(5 * 60));
        assert!(fleet.cx.update(|_, cx| matches!(
            controller::status(cx).unwrap().phase,
            controller::Phase::Opening
        )));
        assert_eq!(mic.starts.borrow()[0].remaining, MAX_SAMPLES);
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Ready)
            .unwrap();
        settle(fleet.cx);
        test_support::advance(fleet.cx, Duration::from_secs(8 * 60));
        assert!(fleet.cx.update(|_, cx| matches!(
            controller::status(cx).unwrap().phase,
            controller::Phase::Listening { .. }
        )));
        assert!(!mic.starts.borrow()[0].stopped.get());
        assert_eq!(fleet.helm.recording_host(), Some(2));
        assert!(transfers.take().is_empty());
    }

    /// Leave a saved segment and a replacement mic that hasn't produced
    /// audio yet. Draining the first mic takes a second of the switch's
    /// ten minutes, so a fresh deadline on its final buffer would be late.
    fn switch_with_audio(fleet: &mut Fleet<'_>, mic: &Mic) {
        hands_free_opening(fleet);
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Ready)
            .unwrap();
        settle(fleet.cx);
        // Separate the original opening deadline from the switch's.
        test_support::advance(fleet.cx, Duration::from_secs(2));
        fleet
            .cx
            .update(|_, cx| choose_input(Some("usb".into()), cx));
        assert!(mic.starts.borrow()[0].stopped.get());
        test_support::advance(fleet.cx, Duration::from_secs(1));
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![4],
                capped: false,
            })
            .unwrap();
        settle(fleet.cx);
        assert_eq!(mic.starts.borrow()[1].remaining, MAX_SAMPLES - 1);
        assert!(fleet.cx.update(|_, cx| matches!(
            controller::status(cx).unwrap().phase,
            controller::Phase::Opening
        )));
    }

    /// Host text meets Farhelm's own words only in a host sentence (R-N9C6S,
    /// R-95RYK), which isolates its direction wherever it stands in the line.
    /// Screen readers get the same words without the marks.
    #[gpui::test]
    fn voice_hebrew_names_and_refusals_are_isolated(cx: &mut TestAppContext) {
        use crate::session_list::tests::{acknowledge_commands, texts_within};
        let (mut fleet, mic, _transfers) = live(cx);
        let (name, reason) = ("מיקרופון", "אין הרשאה");
        mic.name.set(Some(name));
        acknowledge_commands(&mut fleet.helm);
        switch_with_audio(&mut fleet, &mic);
        let isolated = |cx: &mut VisualTestContext, id: &str, value| {
            let texts = texts_within(&frame(cx), id);
            let apart = |text| crate::host_text::tests::paints_isolated(text, value);
            assert!(texts.iter().any(|line| apart(&line.text)));
        };
        let help = hover_help(fleet.cx, "voice-input").unwrap();
        assert_eq!(help, format!("Microphone: {name}"));
        assert_eq!(test_support::label(fleet.cx, "voice-input"), Some(help));
        isolated(fleet.cx, "voice-mic", name);

        click(fleet.cx, "voice-input");
        click(fleet.cx, "voice-device-usb");
        settle(fleet.cx);
        let (id, _) = test_support::one_command(&mut fleet.helm, Method::Put, "/api/preferences");
        fleet.helm.reply(id, 400, Some(serde_json::json!(reason)));
        settle(fleet.cx);
        let text = format!("Couldn’t change the microphone. {reason}").into();
        assert!(frame(fleet.cx).iter().any(|node| {
            node.role == Some(gpui::Role::Label) && node.value.as_ref() == Some(&text)
        }));
        isolated(fleet.cx, "window-notice-banners", reason);
    }

    /// A stalled switch must let the host sleep without costing the user what
    /// they said before it. The microphone was the problem, so choosing one
    /// on the kept bar continues the recording.
    #[gpui::test]
    fn voice_live_switch_opening_times_out(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        switch_with_audio(&mut fleet, &mic);
        expire_wait(&mut fleet, Duration::from_secs(599), "kept in its session");
        // Dismiss alone tells a screen reader nothing about the audio.
        let explanation = fleet.cx.update(|_, cx| notices::posted(cx)[0].text());
        assert!(frame(fleet.cx).iter().any(|node| {
            node.role == Some(gpui::Role::Label) && node.value.as_ref() == Some(&explanation)
        }));
        assert!(mic.starts.borrow()[1].events.is_closed());
        assert_eq!(kept(&mut fleet).unwrap().reason, Some(Stopped::NotReady));
        assert!(transfers.take().is_empty());
        fleet.cx.update(|_, cx| choose_input(None, cx));
        assert_eq!(mic.starts.borrow()[2].remaining, MAX_SAMPLES - 1);
        assert_eq!(kept(&mut fleet), None);
    }

    /// Simulate an immediate save from the live pill or, for the retry
    /// tests, from the bar of the recording kept at session a. Tests of
    /// which menu can reopen a microphone click the actual menus instead.
    fn choose_input(uid: Option<String>, cx: &mut gpui::App) {
        controller::switch(uid, recordings::kept("a", cx).map(|kept| kept.id), cx);
    }

    /// The recording waiting at the session the fleet opens first.
    fn kept(fleet: &mut Fleet<'_>) -> Option<recordings::Kept> {
        fleet.cx.update(|_, cx| recordings::kept("a", cx))
    }

    /// A device error after the first segment leaves audio worth saving.
    fn keep_after_switch(fleet: &mut Fleet<'_>, mic: &Mic) {
        switch_with_audio(fleet, mic);
        mic.starts.borrow()[1]
            .events
            .try_send(VoiceEvent::Failed("Disconnected.".into()))
            .unwrap();
        settle(fleet.cx);
        assert_kept(fleet, "Disconnected.");
    }

    /// The microphone is closed, the host may sleep, and the user is no longer
    /// dictating. Only the recording is left, with the reason on its bar.
    #[track_caller]
    fn assert_kept(fleet: &mut Fleet<'_>, reason: &str) {
        assert!(
            fleet
                .cx
                .update(|_, cx| !controller::active(cx) && controller::status(cx).is_none())
        );
        assert_eq!(fleet.helm.recording_host(), None);
        let words = test_support::label(fleet.cx, "voice-kept-status").unwrap();
        assert!(words.starts_with(reason), "{words}");
    }

    /// Waiting for the user to choose another microphone used to run out after
    /// ten minutes and take the audio along. It holds nothing now, so there is
    /// nothing to run out, and a choice on its bar still continues the same recording.
    #[gpui::test]
    fn voice_kept_audio_waits_without_a_limit(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        keep_after_switch(&mut fleet, &mic);
        fleet.cx.deactivate_window();
        test_support::advance(fleet.cx, Duration::from_secs(60 * 60));
        assert!(fleet.cx.update(|_, cx| notices::posted(cx)).is_empty());
        assert_kept(&mut fleet, "Disconnected.");
        fleet.cx.update(|_, cx| choose_input(None, cx));
        assert_eq!(mic.starts.borrow()[2].remaining, MAX_SAMPLES - 1);
        assert!(transfers.take().is_empty());
    }

    /// Time spent choosing a replacement must not shorten the next
    /// opening attempt. The deadline of the failed one would fire halfway
    /// through.
    #[gpui::test]
    fn voice_retry_gets_a_full_opening_wait(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        keep_after_switch(&mut fleet, &mic);
        test_support::advance(fleet.cx, Duration::from_secs(300));
        fleet.cx.update(|_, cx| choose_input(None, cx));
        settle(fleet.cx);
        assert_eq!(mic.starts.borrow().len(), 3);
        assert_eq!(mic.starts.borrow()[2].remaining, MAX_SAMPLES - 1);
        expire_wait(&mut fleet, Duration::from_secs(600), "kept in its session");
        assert!(transfers.take().is_empty());
    }

    /// The second mic must earn its own green indicator. The first segment
    /// still counts against the ten minutes and is the first part of the WAV.
    #[gpui::test]
    fn voice_switch_keeps_the_audio_and_the_limit(cx: &mut TestAppContext) {
        let (fleet, mic, mut transfers) = live(cx);
        fleet.cx.simulate_event(option(61, true));
        fleet.cx.simulate_event(option(61, false));
        fleet.cx.update(|_, cx| controller::blur(cx));
        assert!(
            fleet
                .cx
                .update(|_, cx| controller::status(cx).unwrap().toggle)
        );
        fleet
            .cx
            .update(|_, cx| choose_input(Some("usb".into()), cx));
        {
            let starts = mic.starts.borrow();
            assert!(starts[0].stopped.get());
            starts[0].events.try_send(VoiceEvent::Ready).unwrap();
            starts[0]
                .events
                .try_send(VoiceEvent::Finished {
                    samples: vec![1],
                    capped: false,
                })
                .unwrap();
        }
        settle(fleet.cx);
        assert!(fleet.cx.update(|_, cx| matches!(
            controller::status(cx).unwrap().phase,
            controller::Phase::Opening
        )));
        let starts = mic.starts.borrow();
        assert_eq!(starts[1].uid.as_deref(), Some("usb"));
        assert_eq!(starts[1].remaining, MAX_SAMPLES - 1);
        starts[1].events.try_send(VoiceEvent::Ready).unwrap();
        settle(fleet.cx);
        fleet.cx.simulate_event(option(61, true));
        fleet.cx.simulate_event(option(61, false));
        assert!(starts[1].stopped.get());
        starts[1]
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![2],
                capped: false,
            })
            .unwrap();
        settle(fleet.cx);
        let sent = transfers.take();
        let [
            FakeTransfer::Upload {
                source: UploadSource::Bytes(bytes),
                ..
            },
        ] = sent.as_slice()
        else {
            panic!("expected one upload, got {sent:?}")
        };
        assert_eq!(*bytes, voice::wav(&[1, 2]));
    }

    /// Hands-free recording can outlast the start of a Shift sweep. Escape must
    /// discard both before releasing the mouse can commit the new marks.
    #[gpui::test]
    fn voice_escape_cancels_a_sidebar_sweep_and_recording(cx: &mut TestAppContext) {
        use gpui::{Modifiers, MouseButton};

        let (mut fleet, mic, mut transfers) = live(cx);
        fleet.cx.simulate_event(option(61, true));
        fleet.cx.simulate_event(option(61, false));
        settle(fleet.cx);
        assert!(
            fleet
                .cx
                .update(|_, cx| controller::status(cx).unwrap().toggle)
        );
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        let start = test_support::center(fleet.cx, "session-row-b");
        fleet.cx.simulate_mouse_move(start, None, shift);
        fleet
            .cx
            .simulate_mouse_down(start, MouseButton::Left, shift);
        settle(fleet.cx);
        let end = test_support::center(fleet.cx, "session-row-a");
        fleet
            .cx
            .simulate_mouse_move(end, Some(MouseButton::Left), shift);
        settle(fleet.cx);
        assert!(fleet.cx.debug_bounds("session-marked-a").is_some());
        assert!(fleet.cx.debug_bounds("session-marked-b").is_some());
        assert!(fleet.cx.update(|_, cx| controller::active(cx)));

        keys(fleet.cx, "escape");
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert!(fleet.cx.debug_bounds("session-marked-b").is_none());
        fleet
            .cx
            .simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
        settle(fleet.cx);
        assert!(fleet.cx.debug_bounds("session-marked-a").is_none());
        assert!(fleet.cx.debug_bounds("session-marked-b").is_none());
        assert_eq!(fleet.selected().as_deref(), Some("a"));
        assert!(fleet.input(0).is_empty());
        assert!(transfers.take().is_empty());
    }

    /// Keep the whole window in the dispatch path. The editor alone has
    /// no session pane to route the shortcut to a recording. Retain both
    /// fake endpoints so a key can reach a live, focused editor.
    fn live_editor<'a>(
        cx: &'a mut TestAppContext,
        shortcut: Option<&str>,
        pending_permissions: Vec<PermissionRequest>,
    ) -> (
        &'a mut VisualTestContext,
        Entity<DirectAgentView>,
        Rc<Mic>,
        FakeDirectAgent,
        FakeHelm,
    ) {
        let (cx, view, mic, agent, helm, _) = open_chat(cx, shortcut, pending_permissions);
        (cx, view, mic, agent, helm)
    }

    /// What a chat view gets when it attaches to an idle agent.
    fn ready_snapshot(
        pending_permissions: Vec<PermissionRequest>,
    ) -> farhelm_proto::direct_agent::DirectAgentOutput {
        use farhelm_proto::direct_agent::{
            DirectAgentOutput, DirectAgentPhase, DirectAgentSnapshot,
        };

        DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot {
            conversation: 0,
            unexpected_reset: false,
            phase: DirectAgentPhase::Ready,
            run: farhelm_proto::FailedRun::Id([7; 16]),
            meta: Default::default(),
            plan: Vec::new(),
            turn: None,
            pending_permissions,
            pending_questions: Vec::new(),
            subagents: Default::default(),
            unread_prompts: Vec::new(),
            queued_prompts: Vec::new(),
            pending: None,
            transcript: Vec::new(),
            earlier_omitted: false,
        }))
    }

    /// [`live_editor`] with uploads to look at.
    fn live_chat(
        cx: &mut TestAppContext,
    ) -> (
        &mut VisualTestContext,
        Entity<DirectAgentView>,
        Rc<Mic>,
        FakeDirectAgent,
        FakeHelm,
        FakeTransfers,
    ) {
        open_chat(cx, None, vec![])
    }

    fn open_chat<'a>(
        cx: &'a mut TestAppContext,
        shortcut: Option<&str>,
        pending_permissions: Vec<PermissionRequest>,
    ) -> (
        &'a mut VisualTestContext,
        Entity<DirectAgentView>,
        Rc<Mic>,
        FakeDirectAgent,
        FakeHelm,
        FakeTransfers,
    ) {
        let (mut helm, connection) = started(cx);
        let mic = Rc::new(Mic::default());
        let stream = Rc::new(RefCell::new(None));
        let opened = stream.clone();
        let (transfers, served) = FakeTransfers::new();
        cx.update(|cx| {
            voice::install(mic.clone(), cx);
            connection.update(cx, |connection, _| {
                connection.serve_transfers(served);
                connection.serve_direct_agents(move |attach| {
                    let (agent, handle, events) = FakeDirectAgent::open(&attach);
                    *opened.borrow_mut() = Some(agent);
                    (handle, events)
                });
            });
        });
        let mut sessions = listing(&["a"], &[session("a").agent_kind("antigravity-acp")]);
        sessions.entries[0].value["launch"]["selection"]["harness"] = "antigravity-acp".into();
        helm.connect(vec![
            sessions,
            // As in live(), include the collection so a later Add host request reaches the pane.
            crate::approvals::region_tests::waiting(&[]),
            preferences_state(farhelm_proto::ui_channel::Preferences {
                visit_history: vec!["a".into()],
                welcome_seen: Some(true),
                voice_shortcut: shortcut.map(Into::into),
                ..Default::default()
            }),
        ]);
        cx.run_until_parked();
        let (main, cx) = test_support::open_view(cx, MainView::new);
        let mut agent = stream.borrow_mut().take().unwrap();
        agent.attach();
        crate::direct_agent::tests::deliver(&mut agent, ready_snapshot(pending_permissions));
        agent.replay_complete();
        settle(cx);
        let view = cx.update(|_, cx| {
            let pane = main.read(cx).session_pane().clone();
            let (_, set) = pane.read(cx).voice_set(cx).unwrap();
            set.read(cx).main().direct_agent().unwrap().clone()
        });
        cx.update(|window, cx| {
            assert!(view.read(cx).is_live());
            let handle = view.read(cx).focus_handle().clone();
            focus::choose_terminal(&handle, &focus::Mark::take(cx), window, cx);
        });
        settle(cx);
        assert!(cx.update(|window, cx| view.read(cx).voice_focused(window, cx)));
        (cx, view, mic, agent, helm, transfers)
    }

    /// When another session disappears, Escape and Enter aimed at its menu must neither stop the current turn nor
    /// send the draft. Keep the real prompt editor and the fake agent stream in the dispatch path so both outcomes
    /// would be observable even though the editor keeps focus after sending.
    #[gpui::test]
    fn auto_close_protects_the_live_prompt_and_turn(cx: &mut TestAppContext) {
        let (cx, view, _mic, mut agent, mut helm) = live_editor(cx, None, vec![]);
        cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
        helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("b")],
            &[],
        ));
        agent.output(
            farhelm_proto::direct_agent::DirectAgentOutput::TurnStarted {
                turn: 1,
                started_at_ms: 0,
            },
        );
        settle(cx);
        cx.simulate_input("next step");
        test_support::show_next_frame(cx);
        assert!(cx.update(|_, cx| view.read(cx).transcript().turn().is_some()));
        assert_eq!(
            cx.update(|_, cx| view.read(cx).draft(cx)).as_deref(),
            Some("next step")
        );
        click(cx, "session-menu-b");
        assert!(test_support::any_open(cx));
        helm.push(change(listing_meta(&["a"], 1, false), &[], &["b"]));
        settle(cx);
        assert!(!test_support::any_open(cx));
        assert!(cx.update(|window, cx| view.read(cx).voice_focused(window, cx)));
        agent.received();
        advance(cx, Duration::from_millis(500));
        keys(cx, "escape enter");
        assert!(agent.received().is_empty());
        assert_eq!(
            cx.update(|_, cx| view.read(cx).draft(cx)).as_deref(),
            Some("next step")
        );
        advance(cx, Duration::from_millis(1));
        keys(cx, "enter");
        let sent = agent.received();
        assert!(
            matches!(
                sent.as_slice(),
                [FakeDirectAgentRequest::Input {
                    input: DirectAgentInput::SendPrompt { text, .. },
                    delivered: true,
                }] if text == "next step"
            ),
            "{sent:?}"
        );
    }

    /// The slash menu leaves focus in the editor. Escape must discard
    /// dictation without dismissing that menu, which a later press can
    /// still close once the double-Escape guard expires.
    #[gpui::test]
    fn voice_escape_leaves_the_slash_menu_open(cx: &mut TestAppContext) {
        let (cx, view, mic, _agent, _helm) = live_editor(cx, None, vec![]);
        assert!(cx.update(controller::press));
        cx.update(controller::release);
        cx.simulate_input("/mo");
        settle(cx);
        assert!(!mic.starts.borrow()[0].events.is_closed());
        assert!(
            cx.update(|window, cx| controller::active(cx) && view.read(cx).slash_open(window, cx))
        );

        keys(cx, "escape");
        settle(cx);
        assert!(!cx.update(|_, cx| controller::active(cx)));
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert!(cx.update(|window, cx| view.read(cx).slash_open(window, cx)));
        test_support::advance(cx, Duration::from_millis(600));
        keys(cx, "escape");
        assert!(!cx.update(|window, cx| view.read(cx).slash_open(window, cx)));
        assert_eq!(
            cx.update(|_, cx| view.read(cx).draft(cx)),
            Some("/mo".into())
        );
    }

    /// Following the hint to stop a turn or close the menu would discard speech.
    /// Hide the whole hint from the moment the microphone starts opening. Escape
    /// should bring it back with both the turn and any open menu intact.
    #[gpui::test]
    fn voice_hides_the_prompt_hint_until_escape_or_send(cx: &mut TestAppContext) {
        use crate::direct_agent::view::MENU_HINT_ID;
        use crate::direct_agent::view::prompt_strip::HINT_ID;

        let (cx, view, mic, mut agent, _helm) = live_editor(cx, None, vec![]);
        agent.output(
            farhelm_proto::direct_agent::DirectAgentOutput::TurnStarted {
                turn: 1,
                started_at_ms: 0,
            },
        );
        settle(cx);
        for (index, id, expected) in [
            (0, HINT_ID, "Esc cancels the turn"),
            (1, MENU_HINT_ID, "Esc closes"),
        ] {
            if index == 1 {
                // Start the second case outside the first cancellation's double-Escape guard.
                test_support::advance(cx, Duration::from_millis(501));
                cx.simulate_input("/");
                settle(cx);
                assert!(cx.update(|window, cx| view.read(cx).slash_open(window, cx)));
            }
            let hint = test_support::label(cx, id).unwrap();
            assert!(hint.contains(expected), "{hint}");
            assert!(cx.update(|window, cx| view.read(cx).voice_focused(window, cx)));
            assert!(cx.update(controller::press));
            cx.update(controller::release);
            settle(cx);
            assert!(cx.update(|_, cx| matches!(
                controller::status(cx).unwrap().phase,
                controller::Phase::Opening
            )));
            assert_eq!(test_support::label(cx, HINT_ID), None);
            assert_eq!(test_support::label(cx, MENU_HINT_ID), None);

            mic.starts.borrow()[index]
                .events
                .try_send(VoiceEvent::Ready)
                .unwrap();
            settle(cx);
            assert!(cx.update(|_, cx| matches!(
                controller::status(cx).unwrap().phase,
                controller::Phase::Listening { .. }
            )));
            assert_eq!(test_support::label(cx, HINT_ID), None);
            assert_eq!(test_support::label(cx, MENU_HINT_ID), None);

            agent.received();
            keys(cx, "escape");
            settle(cx);
            assert!(!cx.update(|_, cx| controller::active(cx)));
            assert!(agent.received().is_empty());
            assert_eq!(test_support::label(cx, id), Some(hint));
        }

        // After Send, Escape belongs to the menu again even while the last audio is due.
        test_support::advance(cx, Duration::from_millis(501));
        let hint = test_support::label(cx, MENU_HINT_ID).unwrap();
        assert!(cx.update(controller::press));
        cx.update(controller::release);
        settle(cx);
        assert_eq!(test_support::label(cx, MENU_HINT_ID), None);
        cx.update(|window, cx| controller::send(window, cx));
        settle(cx);
        assert!(cx.update(|_, cx| controller::draining(cx) && !controller::active(cx)));
        assert_eq!(test_support::label(cx, MENU_HINT_ID), Some(hint));
    }

    /// The permission menu names its keys in its own footer, and the editor behind it still owns Escape. While that
    /// Escape would discard speech, neither the footer nor the empty result may offer it to close the menu (R-P8XKC).
    #[gpui::test]
    fn voice_hides_the_permission_menus_escape(cx: &mut TestAppContext) {
        use farhelm_proto::direct_agent::{DirectAgentOutput, SessionMeta, permissions::*};

        const KEYS: &str = "permission-keys";
        let (cx, view, _mic, mut agent, _helm) = live_editor(cx, None, vec![]);
        agent.output(DirectAgentOutput::SessionMetaUpdated(SessionMeta {
            permissions: Some(Box::new(PermissionOffer {
                binding: Some(PermissionBinding {
                    viewer: [1; 16],
                    run: [2; 16],
                    conversation: 1,
                    revision: 1,
                }),
                scope: PermissionScope::Immediately,
                choices: vec![PermissionChoice {
                    id: "plan".into(),
                    name: "Plan".into(),
                    explanation: None,
                    risk: PermissionRisk::Unknown,
                }],
                current: None,
                pending: None,
                summary: Default::default(),
                restore_on_clear: None,
                clear_unavailable: None,
                unavailable: None,
            })),
            ..Default::default()
        }));
        settle(cx);
        cx.simulate_input("/permission ");
        settle(cx);
        assert!(test_support::label(cx, KEYS).unwrap().contains("Esc Close"));
        assert!(cx.update(controller::press));
        cx.update(controller::release);
        settle(cx);
        assert!(cx.update(|window, cx| view.read(cx).slash_open(window, cx)));
        assert_eq!(test_support::label(cx, KEYS), None);
        keys(cx, "escape");
        settle(cx);
        assert!(!cx.update(|_, cx| controller::active(cx)));
        assert!(cx.update(|window, cx| view.read(cx).slash_open(window, cx)));
        assert!(test_support::label(cx, KEYS).unwrap().contains("Esc Close"));
    }

    /// Hands-free dictation keeps listening through an Escape aimed at the vanished menu. A deliberate later
    /// Escape must still cancel it before it reaches the program.
    #[gpui::test]
    fn auto_close_keeps_dictation_listening(cx: &mut TestAppContext) {
        let (mut fleet, mic, _) = live(cx);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(false, cx));
        assert!(fleet.cx.update(controller::press));
        fleet.cx.update(controller::release);
        click(fleet.cx, "session-menu-b");
        assert!(test_support::any_open(fleet.cx));
        fleet.helm.push(change(meta(&["a"]), &[], &["b"]));
        settle(fleet.cx);
        assert!(!test_support::any_open(fleet.cx));
        assert!(terminal_focused(fleet.cx));
        assert!(fleet.cx.update(|_, cx| controller::active(cx)));
        keys(fleet.cx, "escape");
        assert!(fleet.cx.update(|_, cx| controller::active(cx)));
        test_support::advance(fleet.cx, Duration::from_millis(501));
        keys(fleet.cx, "escape");
        assert!(!fleet.cx.update(|_, cx| controller::active(cx)));
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert!(fleet.input(0).is_empty());
    }

    /// A focus-taking menu owns the first Escape. After it closes, Escape discards
    /// dictation and a quick second press must not reach the program.
    #[gpui::test]
    fn voice_escape_after_the_open_menu(cx: &mut TestAppContext) {
        let (fleet, mic, _) = live(cx);
        assert!(fleet.cx.update(controller::press));
        fleet.cx.update(controller::release);
        click(fleet.cx, "session-menu-b");
        assert!(
            fleet
                .cx
                .update(|window, cx| crate::layers::focus_layer_open(window, cx))
        );
        keys(fleet.cx, "escape");
        settle(fleet.cx);
        assert!(fleet.cx.update(
            |window, cx| !crate::layers::focus_layer_open(window, cx) && controller::active(cx)
        ));
        test_support::advance(fleet.cx, Duration::from_millis(600));
        click(fleet.cx, "session-row-a");
        assert!(terminal_focused(fleet.cx));
        keys(fleet.cx, "escape");
        settle(fleet.cx);
        assert!(!fleet.cx.update(|_, cx| controller::active(cx)));
        assert!(mic.starts.borrow()[0].events.is_closed());
        keys(fleet.cx, "escape");
        settle(fleet.cx);
        assert!(fleet.input(0).is_empty());
    }

    /// Push only the host row. A stale session listing can trail the
    /// suspension itself and the terminal stream travels independently.
    fn suspend(fleet: &mut Fleet<'_>, id: i64) {
        use crate::hosts::tests::{host, hosts};
        use farhelm_proto::ui_channel::HostStateView;
        let state = hosts(&[host(
            id,
            "tensorlake",
            HostStateView::Suspended {
                observed_at: 0,
                suspended_by_farhelm_at: None,
                suspend_cause: farhelm_proto::SuspendCause::Unknown,
                resume_failed: None,
            },
        )]);
        fleet.helm.push(CollectionChanges {
            collection: state.collection,
            meta: state.meta,
            upsert: state.entries,
            remove: Vec::new(),
        });
        settle(fleet.cx);
    }

    /// Another host suspending leaves the recording alone. The target
    /// suspending must stop capture even before the terminal disconnects, and
    /// keep what was said. The recording has to stay within reach when the
    /// unavailable card replaces the agent and its bar.
    #[gpui::test]
    fn voice_suspension_keeps_recording(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        assert!(fleet.cx.update(controller::press));
        assert_eq!(fleet.helm.recording_host(), Some(2));
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Ready)
            .unwrap();
        settle(fleet.cx);
        suspend(&mut fleet, 3);
        assert!(fleet.cx.update(|_, cx| matches!(
            controller::status(cx).unwrap().phase,
            controller::Phase::Listening { .. }
        )));
        assert_eq!(fleet.helm.recording_host(), Some(2));
        say(&mut fleet, &mic, 0, vec![1, 2]);
        suspend(&mut fleet, 2);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert_kept(
            &mut fleet,
            "Recording stopped because the host was suspended.",
        );
        assert_eq!(kept_notices(fleet.cx), [""; 0]);

        fleet.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a").title("fix login").stale()],
            &[],
        ));
        settle(fleet.cx);
        assert!(test_support::label(fleet.cx, "voice-kept-status").is_none());
        assert_eq!(
            kept_notices(fleet.cx),
            [
                "Voice recording for \"fix login\" (0:00) is not saved and will be lost if \
                 Farhelm quits. Recording stopped because the host was suspended."
            ]
        );
        // The session is open already. Opening it can't bring the bar back.
        assert_eq!(notice_buttons(fleet.cx), ["discard", "dismiss"]);
        assert!(transfers.take().is_empty());
    }

    /// Hand over audio as the recorder does, about every 100 ms.
    fn say(fleet: &mut Fleet<'_>, mic: &Mic, index: usize, samples: Vec<i16>) {
        mic.starts.borrow()[index]
            .events
            .try_send(VoiceEvent::Samples(samples))
            .unwrap();
        settle(fleet.cx);
    }

    /// What the window notices about kept recordings say.
    fn kept_notices(cx: &mut VisualTestContext) -> Vec<String> {
        cx.update(|_, cx| notices::posted(cx))
            .iter()
            .filter(|notice| matches!(notice, Notice::KeptRecording(_)))
            .map(|notice| plain(&notice.text()))
            .collect()
    }

    /// Text without the marks that isolate a host's words from the app's.
    fn plain(text: &str) -> String {
        text.replace(['\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}'], "")
    }

    /// The kept-recording notices' buttons, in the order drawn, by action.
    fn notice_buttons(cx: &mut VisualTestContext) -> Vec<String> {
        frame(cx)
            .iter()
            .filter_map(|node| {
                let id = node.element_id.as_deref()?.strip_prefix("voice-notice-")?;
                (node.role == Some(gpui::Role::Button))
                    .then(|| id.split('-').next().unwrap_or_default().to_owned())
            })
            .collect()
    }

    /// The first notice's button for `action`. Its full ID changes when another recording takes its place.
    #[track_caller]
    fn notice_button(cx: &mut VisualTestContext, action: &str) -> gpui::Point<gpui::Pixels> {
        let prefix = format!("voice-notice-{action}-");
        frame(cx)
            .iter()
            .find(|node| {
                node.role == Some(gpui::Role::Button)
                    && node
                        .element_id
                        .as_deref()
                        .is_some_and(|id| id.starts_with(&prefix))
            })
            .unwrap_or_else(|| panic!("no {action} button on a notice"))
            .bounds
            .center()
    }

    /// Press the presented notice's button for `action` and let the presenter update the notices.
    #[track_caller]
    fn press_notice(cx: &mut VisualTestContext, action: &str) {
        test_support::show_next_frame(cx);
        let at = notice_button(cx, action);
        cx.simulate_click(at, gpui::Modifiers::none());
        settle(cx);
    }

    /// The bytes of the one upload since the last look, and the session it went to.
    #[track_caller]
    fn one_upload(transfers: &mut FakeTransfers) -> (String, Vec<u8>) {
        let (session, bytes, _) = recording_upload(transfers);
        (session, bytes)
    }

    /// The same with its answer, which the test then owes.
    #[track_caller]
    fn recording_upload(transfers: &mut FakeTransfers) -> (String, Vec<u8>, FakeAnswer<String>) {
        let mut sent = transfers.take();
        assert_eq!(sent.len(), 1, "{sent:?}");
        let FakeTransfer::Upload {
            session,
            source: UploadSource::Bytes(bytes),
            answer,
            ..
        } = sent.remove(0)
        else {
            panic!("expected a recording upload");
        };
        (session, bytes, answer)
    }

    /// The finding this behavior exists for: an agent that ends while the user
    /// talks used to take their speech along. The microphone has to close, since
    /// there is nobody to listen, but the words can go to the restarted agent.
    /// Nothing sends them by itself when it comes back.
    #[gpui::test]
    fn voice_agent_exit_keeps_the_speech_for_a_restart(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1, 2]);
        fleet.opened.borrow_mut()[0].0.output(ended_by_signal(15));
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert_kept(&mut fleet, "Recording stopped because the agent ended.");
        assert_eq!(
            hover_help(fleet.cx, "voice-kept-send").as_deref(),
            Some("Restart the agent first")
        );
        click(fleet.cx, "voice-kept-send");
        settle(fleet.cx);
        assert!(transfers.take().is_empty());

        fleet.restart_happens_to(0);
        fleet.go_live(0);
        assert_kept(&mut fleet, "Recording stopped because the agent ended.");
        assert!(transfers.take().is_empty());
        click(fleet.cx, "voice-kept-send");
        settle(fleet.cx);
        assert_eq!(
            one_upload(&mut transfers),
            ("a".to_owned(), voice::wav(&[1, 2]))
        );
    }

    /// A card replaces the terminal once the session list knows that the agent
    /// is gone. The recording's bar goes with the terminal, so a notice has to
    /// take over until a Restart brings a new one.
    #[gpui::test]
    fn voice_recovery_card_leaves_a_notice(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1, 2]);
        fleet.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a").status(serde_json::json!({"state": "interrupted"}))],
            &[],
        ));
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert_eq!(fleet.helm.recording_host(), None);
        let notices = kept_notices(fleet.cx);
        assert_eq!(notices.len(), 1);
        assert!(notices[0].ends_with("Recording stopped because the agent ended."));
        assert_eq!(notice_buttons(fleet.cx), ["discard", "dismiss"]);

        fleet.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a")],
            &[],
        ));
        settle(fleet.cx);
        fleet.go_live(1);
        assert_kept(&mut fleet, "Recording stopped because the agent ended.");
        assert_eq!(kept_notices(fleet.cx), [""; 0]);
        assert!(transfers.take().is_empty());
        click(fleet.cx, "voice-kept-send");
        settle(fleet.cx);
        assert_eq!(
            one_upload(&mut transfers),
            ("a".to_owned(), voice::wav(&[1, 2]))
        );
    }

    /// The chat view hears of its agent's end in the conversation, not from a
    /// terminal. The speech must survive there too, for the agent's next run.
    #[gpui::test]
    fn voice_chat_agent_exit_keeps_the_speech_for_a_restart(cx: &mut TestAppContext) {
        use farhelm_proto::direct_agent::{DirectAgentOutput, NoticeKind, RESTART_SEPARATOR};

        let (cx, _view, mic, mut agent, _helm, mut transfers) = live_chat(cx);
        assert!(cx.update(controller::press));
        cx.update(controller::release);
        for event in [VoiceEvent::Ready, VoiceEvent::Samples(vec![1, 2])] {
            mic.starts.borrow()[0].events.try_send(event).unwrap();
        }
        settle(cx);
        agent.output(DirectAgentOutput::Exited {
            code: Some(1),
            signal: None,
        });
        settle(cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        let words = test_support::label(cx, "voice-kept-status").unwrap();
        assert!(
            words.starts_with("Recording stopped because the agent ended."),
            "{words}"
        );
        assert_eq!(
            hover_help(cx, "voice-kept-send").as_deref(),
            Some("Restart the agent first")
        );

        // A Restart carries the conversation on below this notice, which is
        // what tells the view that the exit above belongs to an earlier run.
        agent.output(DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: RESTART_SEPARATOR.into(),
        });
        settle(cx);
        assert!(transfers.take().is_empty());
        click(cx, "voice-kept-send");
        settle(cx);
        assert_eq!(
            one_upload(&mut transfers),
            ("a".to_owned(), voice::wav(&[1, 2]))
        );
    }

    /// The draft had room when the user began to speak, and other uploads took
    /// it before Send. The recording says what happened, and the button what to
    /// do about it. The button's advice as the reason would read as an error
    /// from the host.
    #[gpui::test]
    fn voice_chat_without_a_free_slot_keeps_the_recording(cx: &mut TestAppContext) {
        let (cx, view, mic, _agent, _helm, _transfers) = live_chat(cx);
        assert!(cx.update(controller::press));
        cx.update(controller::release);
        for event in [VoiceEvent::Ready, VoiceEvent::Samples(vec![1, 2])] {
            mic.starts.borrow()[0].events.try_send(event).unwrap();
        }
        settle(cx);
        cx.update(|_, cx| {
            for _ in 0..farhelm_proto::direct_agent::DIRECT_AGENT_MAX_ATTACHMENTS {
                let (id, _) = recordings::six_seconds("a", "Listen.", cx);
                view.update(cx, |view, cx| view.voice_attach(id, None, cx));
            }
        });
        click(cx, "voice-send");
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![],
                capped: false,
            })
            .unwrap();
        settle(cx);
        let words = test_support::label(cx, "voice-kept-status").unwrap();
        assert!(
            words.starts_with("Not sent to the agent because all attachment slots are in use."),
            "{words}"
        );
        assert!(
            words.ends_with(" · 32 other recordings uploading"),
            "{words}"
        );
        assert_eq!(
            hover_help(cx, "voice-kept-send").as_deref(),
            Some("All 32 attachment slots are in use. Remove an attachment first.")
        );
    }

    /// Looking at another session while talking used to throw the speech away.
    /// It stays with the session it was meant for. The notice says where it is
    /// and leads back, even if the user dismissed an earlier one.
    #[gpui::test]
    fn voice_switching_sessions_keeps_the_speech_where_it_belongs(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        let _folder = save_recordings(fleet.cx);
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1, 2]);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert_eq!(fleet.helm.recording_host(), None);
        fleet.go_live(1);
        assert!(test_support::label(fleet.cx, "voice-kept-status").is_none());
        let title = fleet
            .cx
            .update(|_, cx| recordings::waiting(cx)[0].title.clone());
        assert_eq!(
            kept_notices(fleet.cx),
            [format!(
                "Voice recording for \"{title}\" (0:00) is saved on this computer. \
                 Recording stopped when you switched away."
            )]
        );
        assert_eq!(notice_buttons(fleet.cx), ["open", "discard", "dismiss"]);

        // The name must make clear that this button hides the notice and leaves the recording alone.
        let id = kept(&mut fleet).unwrap().id;
        assert_eq!(
            test_support::label(fleet.cx, &format!("voice-notice-dismiss-{id}")).as_deref(),
            Some("Hide notice")
        );
        press_notice(fleet.cx, "dismiss");
        assert_eq!(kept_notices(fleet.cx), [""; 0]);
        click(fleet.cx, "session-row-a");
        settle(fleet.cx);
        fleet.go_live(2);
        assert_kept(&mut fleet, "Recording stopped when you switched away.");

        // Continuing and stopping again is a new stop, with a new notice.
        click(fleet.cx, "voice-continue");
        ready(&mut fleet, &mic, 1);
        say(&mut fleet, &mic, 1, vec![3]);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        fleet.go_live(3);
        press_notice(fleet.cx, "open");
        assert_eq!(fleet.selected().as_deref(), Some("a"));
        fleet.go_live(4);
        assert_kept(&mut fleet, "Recording stopped when you switched away.");
        assert_eq!(kept_notices(fleet.cx), [""; 0]);
        assert!(transfers.take().is_empty());
        click(fleet.cx, "voice-kept-send");
        settle(fleet.cx);
        assert_eq!(
            one_upload(&mut transfers),
            ("a".to_owned(), voice::wav(&[1, 2, 3]))
        );
    }

    /// Cancelling a continuation is a fresh stop even though the reason is the same. Hiding the earlier
    /// notice mustn't leave the user without a way back while looking at another session.
    #[gpui::test]
    fn voice_cancel_brings_back_a_hidden_notice(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        fleet.go_live(1);
        let original = kept_notices(fleet.cx);
        assert_eq!(original.len(), 1);
        press_notice(fleet.cx, "dismiss");
        assert!(kept_notices(fleet.cx).is_empty());
        click(fleet.cx, "session-row-a");
        settle(fleet.cx);
        fleet.go_live(2);
        click(fleet.cx, "voice-continue");
        ready(&mut fleet, &mic, 1);
        click(fleet.cx, "voice-cancel");
        settle(fleet.cx);
        assert_kept(&mut fleet, "Unplugged.");
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        fleet.go_live(3);
        assert_eq!(kept_notices(fleet.cx), original);
    }

    /// Hiding a notice that says the recording is saved mustn't silence a later warning that
    /// quitting loses it. Once the user hides that warning, further write failures stay quiet.
    #[gpui::test]
    fn voice_a_failed_save_brings_back_a_hidden_notice_once(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        let folder = save_recordings(fleet.cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        fleet.go_live(1);
        assert_eq!(saved_files(&folder), 2);
        let notices = kept_notices(fleet.cx);
        assert_eq!(notices.len(), 1);
        assert!(notices[0].contains("is saved on this computer."));
        press_notice(fleet.cx, "dismiss");
        assert!(kept_notices(fleet.cx).is_empty());

        // A rename writes the new title, so we can make a write fail after Hide notice
        // without racing the writer or stopping the recording again.
        let path = folder.path().join("voice-recordings");
        std::fs::rename(&path, folder.path().join("saved")).unwrap();
        std::fs::write(&path, "").unwrap();
        let rename = |fleet: &mut Fleet<'_>, title: &str| {
            fleet.helm.push(change(
                listing_meta(&["a", "b"], 2, false),
                &[session("a").title(title)],
                &[],
            ));
            settle(fleet.cx);
            assert_eq!(
                fleet
                    .cx
                    .update(|_, cx| recordings::waiting(cx)[0].title.clone()),
                title
            );
        };
        rename(&mut fleet, "fix login");
        assert_eq!(
            kept_notices(fleet.cx),
            [
                "Voice recording for \"fix login\" (0:00) is not saved and will be lost if Farhelm quits. Unplugged."
            ]
        );
        press_notice(fleet.cx, "dismiss");
        assert!(kept_notices(fleet.cx).is_empty());
        rename(&mut fleet, "fix logout");
        assert!(kept_notices(fleet.cx).is_empty());
    }

    /// Hold Hide across the writer's first failure. GPUI may deliver the release to either
    /// frame. Both must leave the warning up and the same button ready for a deliberate press.
    fn hide_across_failure(cx: &mut TestAppContext, redraw_before_release: bool) {
        let (mut fleet, mic, _transfers) = live(cx);
        fleet.cx.simulate_resize(gpui::size(px(1600.), px(1000.)));
        let _folder = save_recordings(fleet.cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        let id = kept(&mut fleet).unwrap().id;
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        fleet.go_live(1);
        let button = format!("voice-notice-dismiss-{id}");
        test_support::focus_without_pressing(fleet.cx, &button);
        assert!(kept_notices(fleet.cx)[0].contains("is saved on this computer."));
        let at = notice_button(fleet.cx, "dismiss");
        let (left, none) = (gpui::MouseButton::Left, gpui::Modifiers::none());
        fleet.cx.simulate_mouse_down(at, left, none);
        if redraw_before_release {
            fleet
                .cx
                .update(|_, cx| recordings::report_save_failure(id, cx));
            test_support::show_next_frame(fleet.cx);
            assert!(kept_notices(fleet.cx)[0].contains("will be lost if Farhelm quits"));
            // Release over Hide even if the longer sentence moved the button.
            let end = notice_button(fleet.cx, "dismiss");
            fleet.cx.simulate_mouse_move(end, left, none);
            fleet.cx.simulate_mouse_up(end, left, none);
        } else {
            let [_, up] = test_support::click_at(at);
            fleet.cx.update(|window, cx| {
                recordings::report_save_failure(id, cx);
                assert!(!recordings::is_saved(id, cx));
                window.dispatch_event(up, cx);
            });
        }
        test_support::show_next_frame(fleet.cx);
        assert!(kept_notices(fleet.cx)[0].contains("will be lost if Farhelm quits"));
        assert!(test_support::focus_in(fleet.cx, &button));

        if redraw_before_release {
            keys(fleet.cx, "enter");
        } else {
            // Redrawing the same warning must not restart its wait for a fresh press.
            let at = notice_button(fleet.cx, "dismiss");
            fleet.cx.simulate_mouse_down(at, left, none);
            test_support::redraw(fleet.cx);
            test_support::show_next_frame(fleet.cx);
            assert_eq!(notice_button(fleet.cx, "dismiss"), at);
            fleet.cx.simulate_mouse_up(at, left, none);
        }
        settle(fleet.cx);
        assert!(kept_notices(fleet.cx).is_empty());
        assert_eq!(kept(&mut fleet).unwrap().id, id);
    }

    /// The saved notice's old handler must see a write failure even before the presenter
    /// replaces it. A later press can hide the warning across an unchanged redraw.
    #[gpui::test]
    fn voice_hide_checks_for_failure_before_redraw(cx: &mut TestAppContext) {
        hide_across_failure(cx, false);
    }

    /// A release over an already presented failure still belongs to the press on “saved”.
    /// Keep focus so Enter can then hide the warning deliberately.
    #[gpui::test]
    fn voice_hide_requires_a_new_press_after_redraw(cx: &mut TestAppContext) {
        hide_across_failure(cx, true);
    }

    /// Without audio there is nothing to keep, and leaving is no news to the
    /// user who just did it.
    #[gpui::test]
    fn voice_switching_before_any_audio_keeps_nothing(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        hands_free_opening(&mut fleet);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert_eq!(fleet.helm.recording_host(), None);
        assert!(
            fleet.cx.update(
                |_, cx| recordings::waiting(cx).is_empty() && notices::posted(cx).is_empty()
            )
        );
    }

    /// After a Restart the session's row can say exited until the host's next
    /// refresh, while its terminal is already live again. The status alone must
    /// not refuse a recording then. Delivery is the place that asks.
    #[gpui::test]
    fn voice_records_while_the_row_still_says_exited(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        let exited = serde_json::json!({"state": "exited", "exit_code": 0});
        fleet.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a").status(exited)],
            &[],
        ));
        settle(fleet.cx);
        let ended = fleet.cx.update(|_, cx| {
            let store = crate::session::current_store(cx).unwrap().read(cx);
            let row = store
                .collections()
                .get::<farhelm_proto::ui_channel::SessionRow>("a")
                .unwrap();
            matches!(row.info.status, farhelm_proto::SessionStatus::Exited { .. })
        });
        assert!(ended, "the premise: the row says exited");
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1]);
        assert!(fleet.cx.update(|_, cx| controller::active(cx)));
    }

    /// A shell tab hides the agent. The microphone may not go on listening
    /// behind it, and the notice leads back to the tab that has the bar.
    #[gpui::test]
    fn voice_switching_tabs_keeps_the_speech(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a").tabs(1)],
            &[],
        ));
        settle(fleet.cx);
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1]);
        click(fleet.cx, "session-terminal-tab-tab-0");
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert_eq!(fleet.helm.recording_host(), None);
        let notices = kept_notices(fleet.cx);
        assert_eq!(notices.len(), 1);
        assert!(notices[0].ends_with("Recording stopped when you switched away."));
        assert_eq!(notice_buttons(fleet.cx), ["open", "discard", "dismiss"]);
        press_notice(fleet.cx, "open");
        assert_kept(&mut fleet, "Recording stopped when you switched away.");
        assert_eq!(kept_notices(fleet.cx), [""; 0]);

        // From another session too, where opening this one would normally bring back the shell.
        click(fleet.cx, "session-terminal-tab-tab-0");
        settle(fleet.cx);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        press_notice(fleet.cx, "open");
        assert!(fleet.cx.update(|_, cx| controller::main_tab_open("a", cx)));
        assert!(transfers.take().is_empty());
    }

    /// The release of a held key can go to another app and never arrive here,
    /// so a hold has to end with the window's focus. This goes through the real
    /// activation event: calling the controller would pass without the observer.
    #[gpui::test]
    fn voice_leaving_the_window_during_a_hold_keeps_the_speech(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet.cx.simulate_event(option(61, true));
        ready(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1, 2]);
        fleet.cx.deactivate_window();
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert_kept(&mut fleet, "Recording stopped when you left Farhelm.");
        fleet.cx.simulate_event(option(61, false));
        settle(fleet.cx);
        assert!(transfers.take().is_empty());
        assert_eq!(kept(&mut fleet).unwrap().length, recordings::length(2));
    }

    /// Attach the main view after the harness activates its window. There
    /// won't be another activation to tell the new pane Command is down.
    #[gpui::test]
    fn voice_already_active_at_attachment(cx: &mut TestAppContext) {
        let cx = test_support::open(cx, |_, _| div().size_full().into_any_element());
        cx.update(|window, cx| {
            assert!(window.is_window_active());
            assert!(!crate::actions::voice_modifier_held(cx));
            cx.set_global(crate::actions::MacActivationModifiers(gpui::Modifiers {
                platform: true,
                ..Default::default()
            }));
            window.replace_root(cx, |window, cx| {
                let main = cx.new(|cx| MainView::new(window, cx));
                gpui_component::Root::new(main, window, cx)
            });
        });
        settle(cx);
        assert!(cx.update(|_, cx| crate::actions::voice_modifier_held(cx)));
    }

    /// Drive the window observer with the flags GPUI would read from macOS.
    /// A stop asks the recorder for its last buffer before any upload, so
    /// check the microphone itself as well as what reached the host.
    fn return_with_command(cx: &mut TestAppContext, held: bool, hands_free: bool) {
        use crate::actions::MacActivationModifiers;
        let (mut fleet, mic, mut transfers) = live(cx);
        let prefs = preferences_state(farhelm_proto::ui_channel::Preferences {
            visit_history: vec!["a".into()],
            welcome_seen: Some(true),
            voice_shortcut: Some("left-command".into()),
            ..Default::default()
        });
        fleet.helm.push(CollectionChanges {
            collection: Collection::Preferences,
            meta: prefs.meta,
            upsert: prefs.entries,
            remove: Vec::new(),
        });
        settle(fleet.cx);
        assert_eq!(
            fleet.cx.update(|_, cx| controller::shortcut(cx)),
            "left-command"
        );
        if hands_free {
            hands_free_opening(&mut fleet);
            ready(&mut fleet, &mic, 0);
            say(&mut fleet, &mic, 0, vec![1, 2]);
        }
        fleet.cx.deactivate_window();
        settle(fleet.cx);
        assert!(!fleet.cx.update(|window, _| window.is_window_active()));
        let command = gpui::Modifiers {
            platform: true,
            ..Default::default()
        };
        let up = gpui::Modifiers::none();
        // Make the old state wrong in both directions. Either the press
        // happened elsewhere or we saw the press and missed the release.
        if !held {
            fleet.cx.simulate_event(modifier(55, command));
            assert!(
                fleet
                    .cx
                    .update(|_, cx| crate::actions::voice_modifier_held(cx))
            );
        }
        fleet.cx.update(|window, cx| {
            cx.set_global(MacActivationModifiers(if held { command } else { up }));
            window.activate_window();
        });
        settle(fleet.cx);
        assert!(fleet.cx.update(|window, _| window.is_window_active()));
        assert!(terminal_focused(fleet.cx));
        let unchanged = |mic: &Mic| {
            let starts = mic.starts.borrow();
            assert_eq!(starts.len(), usize::from(hands_free));
            if hands_free {
                assert!(!starts[0].stopped.get() && !starts[0].events.is_closed());
            }
        };
        unchanged(&mic);
        if held {
            // A reset while Command is down must not rearm it.
            if !hands_free {
                fleet
                    .cx
                    .update(|_, cx| crate::actions::reset_key_capture(cx));
            }
            fleet.cx.simulate_event(modifier(55, command));
            unchanged(&mic);
            fleet.cx.simulate_event(modifier(55, up));
            // On the next return macOS reports only the release.
            fleet.cx.deactivate_window();
            settle(fleet.cx);
            fleet.cx.update(|window, _| window.activate_window());
            settle(fleet.cx);
            assert!(terminal_focused(fleet.cx));
            fleet.cx.simulate_event(modifier(55, up));
            fleet.cx.simulate_event(modifier(54, command));
            fleet.cx.simulate_event(modifier(54, up));
            settle(fleet.cx);
            unchanged(&mic);
        }
        assert!(transfers.take().is_empty());
        fleet.cx.simulate_event(modifier(55, command));
        settle(fleet.cx);
        assert_eq!(mic.starts.borrow().len(), 1);
        assert!(!mic.starts.borrow()[0].stopped.get());
        fleet.cx.simulate_event(modifier(55, up));
        settle(fleet.cx);
        if hands_free {
            assert_draining(&mut fleet, &mic, 0, &mut transfers);
            mic.starts.borrow()[0]
                .events
                .try_send(VoiceEvent::Finished {
                    samples: vec![3],
                    capped: false,
                })
                .unwrap();
            settle(fleet.cx);
            assert_eq!(
                one_upload(&mut transfers),
                ("a".into(), voice::wav(&[1, 2, 3]))
            );
        } else {
            assert!(
                fleet
                    .cx
                    .update(|_, cx| controller::status(cx).unwrap().toggle)
            );
            assert!(transfers.take().is_empty());
            keys(fleet.cx, "escape");
        }
    }

    /// A duplicate Left Command after a switch must not open the microphone.
    #[gpui::test]
    fn voice_held_command_on_return_cannot_start(cx: &mut TestAppContext) {
        return_with_command(cx, true, false);
    }

    /// Releasing the switcher's Command must leave unfinished speech alone.
    #[gpui::test]
    fn voice_held_command_on_return_cannot_send(cx: &mut TestAppContext) {
        return_with_command(cx, true, true);
    }

    /// A missed release elsewhere must not cost the first deliberate press.
    #[gpui::test]
    fn voice_command_released_away_allows_start(cx: &mut TestAppContext) {
        return_with_command(cx, false, false);
    }

    /// The first deliberate tap after a release elsewhere sends the original audio once.
    #[gpui::test]
    fn voice_command_released_away_allows_send(cx: &mut TestAppContext) {
        return_with_command(cx, false, true);
    }

    /// With session b open, finish the upload that was under way for a, and come
    /// back: one Send has to insert the prompt without a second upload.
    #[track_caller]
    fn return_to_the_upload(
        fleet: &mut Fleet<'_>,
        transfers: &mut FakeTransfers,
        answer: FakeAnswer<String>,
    ) {
        answer.answer(Ok("/state/voice.wav".into()));
        settle(fleet.cx);
        let notices = kept_notices(fleet.cx);
        assert_eq!(notices.len(), 1);
        assert!(notices[0].ends_with("Not sent to the agent because you switched away."));
        click(fleet.cx, "session-row-a");
        settle(fleet.cx);
        fleet.go_live(2);
        assert_kept(fleet, "Not sent to the agent because you switched away.");
        for index in 0..=2 {
            assert_eq!(fleet.input(index), [], "typed into terminal {index}");
        }
        click(fleet.cx, "voice-kept-send");
        settle(fleet.cx);
        assert!(transfers.take().is_empty());
        assert!(
            matches!(
                fleet.input(2).as_slice(),
                [(GridInput::Paste { data, .. }, true), ..] if data.contains("/state/voice.wav")
            ),
            "the prompt is in"
        );
        assert_eq!(kept(fleet), None);
    }

    /// The pill is gone as soon as the user presses Send, so they can't tell
    /// whether the microphone has finished. Leaving in that moment used to
    /// throw the prompt away. What was heard goes to the host without another
    /// Send, but nothing is typed for a user who isn't looking.
    #[gpui::test]
    fn voice_leaving_right_after_send_still_uploads(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1, 2]);
        click(fleet.cx, "voice-send");
        settle(fleet.cx);
        assert_draining(&mut fleet, &mic, 0, &mut transfers);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert_eq!(fleet.helm.recording_host(), None);
        fleet.go_live(1);
        // On its way there is nothing to decide, so no notice either.
        assert_eq!(kept_notices(fleet.cx), [""; 0]);
        let (session, bytes, answer) = recording_upload(&mut transfers);
        assert_eq!((session.as_str(), bytes), ("a", voice::wav(&[1, 2])));
        return_to_the_upload(&mut fleet, &mut transfers, answer);
    }

    /// The upload belongs to nobody's view, so it goes on when the user opens
    /// another session, and doesn't start again.
    #[gpui::test]
    fn voice_leaving_during_the_upload_finishes_it(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        click(fleet.cx, "voice-send");
        settle(fleet.cx);
        let answer = hand_off(&mut fleet, &mic, 0, false, &mut transfers);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        fleet.go_live(1);
        assert!(transfers.take().is_empty());
        return_to_the_upload(&mut fleet, &mut transfers, answer);
    }

    /// An upload that finished while the user was away already covers the kept audio. After Cancel the
    /// next Send must insert its path without uploading a second copy. A restart needs the path on disk too.
    #[gpui::test]
    fn voice_cancel_restores_the_uploaded_copy(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        let folder = save_recordings(fleet.cx);
        listen(&mut fleet, &mic, 0);
        click(fleet.cx, "voice-send");
        settle(fleet.cx);
        let answer = hand_off(&mut fleet, &mic, 0, false, &mut transfers);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        fleet.go_live(1);
        answer.answer(Ok("/state/voice.wav".into()));
        settle(fleet.cx);
        click(fleet.cx, "session-row-a");
        settle(fleet.cx);
        fleet.go_live(2);
        let before = kept(&mut fleet).unwrap();
        let path = |cx: &mut gpui::App| recordings::host_path(before.id, cx);
        assert_eq!(
            fleet.cx.update(|_, cx| path(cx)).as_deref(),
            Some("/state/voice.wav")
        );
        click(fleet.cx, "voice-continue");
        ready(&mut fleet, &mic, 1);
        say(&mut fleet, &mic, 1, vec![42]);
        assert_eq!(fleet.cx.update(|_, cx| path(cx)), None);
        click(fleet.cx, "voice-cancel");
        settle(fleet.cx);
        assert_eq!(kept(&mut fleet).as_ref(), Some(&before));
        assert_eq!(
            fleet.cx.update(|_, cx| path(cx)).as_deref(),
            Some("/state/voice.wav")
        );
        assert_eq!(saved_audio(&folder, before.id), [17, 0]);
        // Read the saved path independently. Keep the original holder and its observers for the real Send.
        let saved: voice::files::Description = serde_json::from_slice(
            &std::fs::read(
                folder
                    .path()
                    .join("voice-recordings")
                    .join(format!("{}.json", before.id)),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(saved.uploaded.unwrap().path, "/state/voice.wav");
        assert_eq!(saved.stopped, before.reason);
        click(fleet.cx, "voice-kept-send");
        settle(fleet.cx);
        assert!(transfers.take().is_empty());
        assert!(matches!(fleet.input(2).as_slice(),
            [(GridInput::Paste { data, .. }, true), ..] if data.contains("/state/voice.wav")));
        assert_eq!(kept(&mut fleet), None);
    }

    /// Sending to an agent that ends in that moment still gets the file to the
    /// host, and gives the true reason why nothing was typed.
    #[gpui::test]
    fn voice_agent_exit_right_after_send_still_uploads(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1, 2]);
        click(fleet.cx, "voice-send");
        settle(fleet.cx);
        fleet.opened.borrow_mut()[0].0.output(ended_by_signal(15));
        settle(fleet.cx);
        let (_, bytes, answer) = recording_upload(&mut transfers);
        assert_eq!(bytes, voice::wav(&[1, 2]));
        answer.answer(Ok("/state/voice.wav".into()));
        settle(fleet.cx);
        assert_kept(&mut fleet, "Not sent because the agent ended.");
        assert_eq!(fleet.input(0), []);
    }

    /// A chat's draft is as invisible behind a shell tab as a terminal is. The
    /// recording waits for the user to come back, and then becomes an ordinary
    /// prompt of theirs. If they cancel a continuation before sending it,
    /// the file already on the host is still the right one.
    #[gpui::test]
    fn voice_leaving_a_chat_right_after_send_still_uploads(cx: &mut TestAppContext) {
        let (cx, view, mic, mut agent, mut helm, mut transfers) = live_chat(cx);
        let mut tabbed = change(
            listing_meta(&["a"], 1, false),
            &[session("a").agent_kind("antigravity-acp").tabs(1)],
            &[],
        );
        tabbed.upsert[0].value["launch"]["selection"]["harness"] = "antigravity-acp".into();
        helm.push(tabbed);
        settle(cx);
        send_from_chat(cx, &mic, 0);
        assert!(transfers.take().is_empty(), "the recorder isn't done");
        click(cx, "session-terminal-tab-tab-0");
        settle(cx);
        let (session, bytes, answer) = recording_upload(&mut transfers);
        assert_eq!((session.as_str(), bytes), ("a", voice::wav(&[1, 2])));
        answer.answer(Ok("/srv/voice.wav".into()));
        settle(cx);
        assert_eq!(
            view.read_with(cx, |view, cx| view.draft(cx)).as_deref(),
            Some("")
        );
        click(cx, "session-terminal-tab-agent");
        settle(cx);
        let words = test_support::label(cx, "voice-kept-status").unwrap();
        assert!(
            words.starts_with("Not sent to the agent because you switched away."),
            "{words}"
        );
        let id = cx.update(|_, cx| recordings::kept("a", cx).unwrap().id);
        click(cx, "voice-continue");
        for event in [VoiceEvent::Ready, VoiceEvent::Samples(vec![3])] {
            mic.starts.borrow()[1].events.try_send(event).unwrap();
        }
        settle(cx);
        assert_eq!(cx.update(|_, cx| recordings::recorded(id, cx)), 3);
        click(cx, "voice-cancel");
        settle(cx);
        assert_eq!(cx.update(|_, cx| recordings::recorded(id, cx)), 2);
        agent.received();
        click(cx, "voice-kept-send");
        settle(cx);
        assert!(transfers.take().is_empty());
        assert!(test_support::label(cx, "voice-kept-status").is_none());
        let sent = agent.received();
        assert!(
            matches!(
                sent.as_slice(),
                [FakeDirectAgentRequest::Input {
                    input: DirectAgentInput::SendPrompt { attachments, .. },
                    delivered: true,
                }]
                    if attachments.as_slice() == ["/srv/voice.wav"]
            ),
            "{sent:?}"
        );
    }

    /// Run `/clear` in the open chat and check that it reached the agent.
    fn clear_chat(cx: &mut VisualTestContext, agent: &mut FakeDirectAgent) {
        agent.received();
        cx.simulate_input("/clear");
        settle(cx);
        keys(cx, "enter");
        settle(cx);
        let sent = agent.received();
        assert!(
            matches!(
                sent.as_slice(),
                [FakeDirectAgentRequest::Input {
                    input: DirectAgentInput::NewConversation,
                    delivered: true,
                }]
            ),
            "{sent:?}"
        );
    }

    /// The fresh conversation makes the chat attach again, as a dropped link does.
    fn reattach_chat(cx: &mut VisualTestContext, agent: &mut FakeDirectAgent) {
        agent.drop_proven_link();
        settle(cx);
        agent.attach();
        crate::direct_agent::tests::deliver(agent, ready_snapshot(vec![]));
        agent.replay_complete();
        settle(cx);
    }

    /// The dictated prompts the agent was given since the last look, by attachment.
    fn dictated_prompts(agent: &mut FakeDirectAgent) -> Vec<String> {
        agent
            .received()
            .into_iter()
            .filter_map(|request| match request {
                FakeDirectAgentRequest::Input {
                    input: DirectAgentInput::SendPrompt { attachments, .. },
                    delivered: true,
                } => Some(attachments.join(" ")),
                _ => None,
            })
            .collect()
    }

    /// Send counts from the press, not from the upload that follows once the
    /// recorder has delivered its last audio. A `/clear` in that gap ends the
    /// conversation the prompt was for, so it may not send itself.
    /// A warning over Remove must leave that recovered recording in the
    /// editor too, even on the next Enter.
    #[gpui::test]
    fn voice_clear_while_the_last_audio_drains_sends_nothing(cx: &mut TestAppContext) {
        let (cx, view, mic, mut agent, _helm, mut transfers) = live_chat(cx);
        send_from_chat(cx, &mic, 0);
        clear_chat(cx, &mut agent);
        assert!(transfers.take().is_empty(), "the recorder isn't done");
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![3],
                capped: false,
            })
            .unwrap();
        settle(cx);
        let (_, bytes, answer) = recording_upload(&mut transfers);
        assert_eq!(bytes, voice::wav(&[1, 2, 3]));
        answer.answer(Ok("/srv/voice.wav".into()));
        settle(cx);
        assert_eq!(dictated_prompts(&mut agent), [""; 0]);
        assert_eq!(
            view.read_with(cx, |view, _| view.chips()),
            ["/srv/voice.wav"]
        );
        assert_eq!(
            view.read_with(cx, |view, cx| view.draft(cx)).as_deref(),
            Some(farhelm_proto::voice::DEFAULT_VOICE_PREAMBLE)
        );
        assert!(test_support::label(cx, "voice-kept-status").is_none());

        cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
        test_support::focus_without_pressing(cx, "direct-agent-chip-0");
        crate::layers_tests::cancel_card_warning(cx);
        keys(cx, "enter");
        settle(cx);
        assert_eq!(dictated_prompts(&mut agent), [""; 0]);
        assert_eq!(
            view.read_with(cx, |view, _| view.chips()),
            ["/srv/voice.wav"]
        );
    }

    /// The fresh conversation makes the view attach again, which closes the
    /// microphone whether the user was still talking or had just pressed Send.
    /// Either way what they said waits at the session, and one Send of theirs
    /// puts it into the new conversation.
    #[gpui::test]
    fn voice_clear_that_reattaches_keeps_the_recording(cx: &mut TestAppContext) {
        let (cx, _view, mic, mut agent, _helm, mut transfers) = live_chat(cx);
        for (index, sent) in [false, true].into_iter().enumerate() {
            if sent {
                send_from_chat(cx, &mic, index);
            } else {
                speak_in_chat(cx, &mic, index);
            }
            clear_chat(cx, &mut agent);
            assert_eq!(
                cx.update(|_, cx| controller::active(cx)),
                !sent,
                "a clear alone leaves an open recording running"
            );
            assert!(!mic.starts.borrow()[index].events.is_closed());
            reattach_chat(cx, &mut agent);
            assert!(mic.starts.borrow()[index].events.is_closed());
            assert!(transfers.take().is_empty());
            assert!(test_support::label(cx, "voice-kept-status").is_some());
            click(cx, "voice-kept-send");
            settle(cx);
            let (_, bytes, answer) = recording_upload(&mut transfers);
            assert_eq!(bytes, voice::wav(&[1, 2]));
            answer.answer(Ok("/srv/voice.wav".into()));
            settle(cx);
            let mut sent = agent.received();
            let Some(FakeDirectAgentRequest::Input {
                input:
                    DirectAgentInput::SendPrompt {
                        text,
                        attachments,
                        recordings,
                        prompt_id,
                        ..
                    },
                delivered: true,
            }) = sent.pop()
            else {
                panic!("the recording should have gone out as a prompt")
            };
            assert!(sent.is_empty(), "{sent:?}");
            assert_eq!(attachments, ["/srv/voice.wav"]);
            assert!(test_support::label(cx, "voice-kept-status").is_none());
            // The agent has to get this prompt before the next round. A reattach whose record
            // lacks it would put it back in the editor (R-A70GF), and a recording only sends
            // itself from an empty one.
            crate::direct_agent::tests::deliver(
                &mut agent,
                farhelm_proto::direct_agent::DirectAgentOutput::UserPrompt {
                    synthetic: false,
                    text,
                    attachments,
                    recordings,
                    prompt_id: Some(prompt_id),
                },
            );
            // `/clear` also waits for the turn that prompt began.
            for output in [
                farhelm_proto::direct_agent::DirectAgentOutput::TurnStarted {
                    turn: 1,
                    started_at_ms: 0,
                },
                farhelm_proto::direct_agent::DirectAgentOutput::TurnFinished {
                    turn: 1,
                    stop_reason: farhelm_proto::direct_agent::StopReason::EndTurn,
                    finished_at_ms: Some(1),
                },
            ] {
                agent.output(output);
            }
            settle(cx);
        }
    }

    /// Opening another session takes a chat's view apart, unlike opening a tab
    /// of its own. The upload that Send started goes out once, for the chat's
    /// session, and the recording waits for the user to return.
    #[gpui::test]
    fn voice_leaving_a_chat_for_another_session_uploads_once(cx: &mut TestAppContext) {
        let (cx, view, mic, _agent, mut helm, mut transfers) = live_chat(cx);
        helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("b")],
            &[],
        ));
        settle(cx);
        send_from_chat(cx, &mic, 0);
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![3],
                capped: false,
            })
            .unwrap();
        settle(cx);
        let (session, bytes, answer) = recording_upload(&mut transfers);
        assert_eq!((session.as_str(), bytes), ("a", voice::wav(&[1, 2, 3])));
        click(cx, "session-row-b");
        settle(cx);
        assert!(transfers.take().is_empty());
        answer.answer(Ok("/srv/voice.wav".into()));
        settle(cx);
        assert_eq!(
            view.read_with(cx, |view, cx| view.draft(cx)).as_deref(),
            Some("")
        );
        let notices = kept_notices(cx);
        assert_eq!(notices.len(), 1);
        assert!(notices[0].ends_with("Not sent to the agent because you switched away."));
    }

    /// Leave the microphone open with enough audio to keep even if the recorder never finishes.
    fn speak_in_chat(cx: &mut VisualTestContext, mic: &Mic, index: usize) {
        assert!(cx.update(controller::press));
        cx.update(controller::release);
        for event in [VoiceEvent::Ready, VoiceEvent::Samples(vec![1, 2])] {
            mic.starts.borrow()[index].events.try_send(event).unwrap();
        }
        settle(cx);
    }

    /// Dictate two samples into the open chat and press Send. The recorder
    /// still owes its last buffer.
    fn send_from_chat(cx: &mut VisualTestContext, mic: &Mic, index: usize) {
        speak_in_chat(cx, mic, index);
        click(cx, "voice-send");
        settle(cx);
    }

    /// Dispatch the confirmed Replace without moving focus out of the editor. The fake helm
    /// waits for the test to answer so the upload can finish before or after that reply.
    fn replace_chat(cx: &mut VisualTestContext, helm: &mut FakeHelm) -> u64 {
        answer_everything(helm);
        cx.update(|window, cx| {
            crate::session_list::replace::send(
                "a",
                farhelm_proto::DeleteGuard::NoTabs,
                crate::session_list::replace_yolo::Surface::Row,
                window.window_handle(),
                cx,
            )
        });
        settle(cx);
        let sent = helm.commands();
        let [replace] = sent.as_slice() else {
            panic!("expected one Replace, got {sent:?}");
        };
        assert_eq!(replace.path, "/api/sessions/a/replace");
        replace.id
    }

    /// Replace keeps both a live recording and one closing after Send for a new Send.
    /// Treating the latter as leaving the chat would upload it behind the user's back.
    #[test]
    fn voice_replace_stops_recording_before_and_after_send() {
        for sent in [false, true] {
            crate::launcher::view_tests::with_real_text_system(|cx| {
                let (cx, _view, mic, _agent, mut helm, mut transfers) = live_chat(cx);
                let folder = save_recordings(cx);
                if sent {
                    send_from_chat(cx, &mic, 0);
                } else {
                    speak_in_chat(cx, &mic, 0);
                }
                assert_eq!(mic.starts.borrow()[0].stopped.get(), sent);
                assert!(!mic.starts.borrow()[0].events.is_closed());
                assert!(helm.recording_host().is_some());
                let replace = replace_chat(cx, &mut helm);
                assert!(mic.starts.borrow()[0].events.is_closed());
                assert_eq!(helm.recording_host(), None);
                let kept = cx.update(|_, cx| recordings::kept("a", cx).unwrap());
                assert_eq!(
                    kept.reason,
                    Some(Stopped::Microphone(Stopped::REPLACING.into()))
                );
                let words = test_support::label(cx, "voice-kept-status").unwrap();
                assert!(words.starts_with(Stopped::REPLACING), "{words}");
                assert_eq!(saved_audio(&folder, kept.id), [1, 0, 2, 0]);
                assert!(transfers.take().is_empty());

                helm.reply(replace, 409, None);
                settle(cx);
                assert!(transfers.take().is_empty());
                click(cx, "voice-kept-send");
                settle(cx);
                assert_eq!(
                    one_upload(&mut transfers),
                    ("a".to_owned(), voice::wav(&[1, 2]))
                );
            });
        }
    }

    /// The shortcut must explain the lock even though the editor still has focus.
    /// A kept recording's controls and a press from the preceding frame must respect it too.
    #[gpui::test]
    fn voice_replace_refuses_new_and_kept_recordings(cx: &mut TestAppContext) {
        let (cx, view, mic, _agent, mut helm, mut transfers) = live_chat(cx);
        interrupt_chat_mic(cx, &mic);
        let kept = cx.update(|_, cx| recordings::kept("a", cx).unwrap());
        let buttons = ["voice-kept-send", "voice-continue"];
        for button in buttons {
            assert!(!node(&frame(cx), button).unwrap().disabled);
        }
        replace_chat(cx, &mut helm);
        let help = voice::overlay::Refusal::Replacing.help();
        assert!(help.contains("Replace"), "{help}");
        for button in buttons {
            assert!(node(&frame(cx), button).unwrap().disabled);
            assert_eq!(hover_help(cx, button).as_ref(), Some(&help));
        }
        assert!(cx.update(|window, cx| view.read(cx).voice_focused(window, cx)));
        assert!(cx.update(controller::press));
        cx.update(controller::release);
        settle(cx);
        assert_eq!(test_support::label(cx, "voice-message"), Some(help));

        // Exercise both callbacks directly. A disabled button alone can't reject a stale press.
        cx.update(|window, cx| {
            controller::resume(kept.id, cx);
            controller::send_kept(kept.id, window, cx);
        });
        settle(cx);
        assert_eq!(mic.starts.borrow().len(), 1);
        assert!(transfers.take().is_empty());
        assert_eq!(
            cx.update(|_, cx| recordings::stopped(kept.id, cx)),
            kept.reason
        );
    }

    /// Replace doesn't cancel an upload. If the upload finishes while locked, the recording
    /// keeps its host path for the next Send. If Replace already failed, the draft takes it
    /// immediately. Neither case is a switch away from the chat. Even an otherwise empty draft
    /// then waits for the user, since the lock withdrew the earlier Send (R-27FD6).
    #[test]
    fn voice_replace_keeps_an_upload_that_finishes_while_locked() {
        for (locked, draft) in [(true, "draft"), (false, "draft"), (false, "")] {
            crate::launcher::view_tests::with_real_text_system(|cx| {
                let (cx, view, mic, mut agent, mut helm, mut transfers) = live_chat(cx);
                cx.simulate_input(draft);
                settle(cx);
                assert_eq!(
                    view.read_with(cx, |v, cx| v.draft(cx)).as_deref(),
                    Some(draft)
                );
                send_from_chat(cx, &mic, 0);
                mic.starts.borrow()[0]
                    .events
                    .try_send(VoiceEvent::Finished {
                        samples: vec![3],
                        capped: false,
                    })
                    .unwrap();
                settle(cx);
                let (session, bytes, answer) = recording_upload(&mut transfers);
                assert_eq!((session.as_str(), bytes), ("a", voice::wav(&[1, 2, 3])));
                let id = cx.update(|_, cx| recordings::kept("a", cx).unwrap().id);
                let replace = replace_chat(cx, &mut helm);
                assert!(cx.update(|_, cx| recordings::uploading(id, cx)));
                if !locked {
                    helm.reply(replace, 409, None);
                    settle(cx);
                }
                answer.answer(Ok("/srv/voice.wav".into()));
                settle(cx);
                if locked {
                    let words = test_support::label(cx, "voice-kept-status").unwrap();
                    assert!(words.starts_with(Stopped::NOT_SENT_REPLACING), "{words}");
                    assert_eq!(
                        cx.update(|_, cx| recordings::stopped(id, cx)),
                        Some(Stopped::Microphone(Stopped::NOT_SENT_REPLACING.into()))
                    );
                    assert_eq!(
                        cx.update(|_, cx| recordings::host_path(id, cx)).as_deref(),
                        Some("/srv/voice.wav")
                    );
                    assert!(view.read_with(cx, |v, _| v.chips()).is_empty());
                    assert_eq!(
                        view.read_with(cx, |v, cx| v.draft(cx)).as_deref(),
                        Some("draft")
                    );
                    helm.reply(replace, 409, None);
                    settle(cx);
                    assert!(view.read_with(cx, |v, _| v.chips()).is_empty());
                    click(cx, "voice-kept-send");
                    settle(cx);
                }
                assert!(transfers.take().is_empty());
                assert_eq!(view.read_with(cx, |v, _| v.chips()), ["/srv/voice.wav"]);
                assert!(dictated_prompts(&mut agent).is_empty());
                assert_eq!(cx.update(|_, cx| recordings::kept("a", cx)), None);
            });
        }
    }

    /// The complete listing in `live_chat` proves this recording's session is gone.
    /// Check that its notice offers to send to the open chat before Replace changes that.
    fn gone_recording(cx: &mut VisualTestContext) -> (recordings::RecordingId, String, Vec<u8>) {
        let (id, wav) = cx.update(|_, cx| {
            let (id, wav) = recordings::six_seconds("gone", "Listen.", cx);
            recordings::keep(id, Stopped::Switched, cx);
            (id, wav)
        });
        settle(cx);
        let button = format!("voice-notice-send-a-{id}");
        assert!(!node(&frame(cx), &button).unwrap().disabled);
        (id, button, wav)
    }

    /// A recording whose session is gone can only be sent through the window notice.
    /// It must follow the open chat's Replace even without a new listing or a tab switch.
    #[gpui::test]
    fn voice_replace_disables_send_from_a_gone_session(cx: &mut TestAppContext) {
        let (cx, _view, _mic, _agent, mut helm, mut transfers) = live_chat(cx);
        let (id, button, wav) = gone_recording(cx);
        let replace = replace_chat(cx, &mut helm);
        assert!(node(&frame(cx), &button).unwrap().disabled);
        let words = kept_notices(cx);
        assert!(words[0].contains("Replace"), "{words:?}");
        press_notice(cx, "send");
        cx.update(|window, cx| controller::send_to_open(id, "a", window, cx));
        settle(cx);
        assert!(transfers.take().is_empty());
        assert_eq!(
            cx.update(|_, cx| recordings::subject(id, cx).unwrap().session),
            "gone"
        );
        helm.reply(replace, 409, None);
        settle(cx);
        assert!(!node(&frame(cx), &button).unwrap().disabled);
        assert!(!kept_notices(cx)[0].contains("Replace"));
        press_notice(cx, "send");
        assert_eq!(one_upload(&mut transfers), ("a".to_owned(), wav));
    }

    /// The helm has already replied when the YOLO question opens. The notice must keep
    /// Send disabled until the user cancels on the row, then offer it again without
    /// waiting for another reply or a change of session.
    #[gpui::test]
    fn voice_replace_cancelling_yolo_on_the_row_restores_send_from_a_gone_session(
        cx: &mut TestAppContext,
    ) {
        use crate::session_list::lifecycle_tests::{drawn_inside, refuse_for_yolo};

        let (cx, _view, _mic, _agent, mut helm, mut transfers) = live_chat(cx);
        let (_, button, wav) = gone_recording(cx);
        let replace = replace_chat(cx, &mut helm);
        refuse_for_yolo(&mut helm, cx, replace);
        assert!(drawn_inside(cx, "prompt-cancel", "session-item-a"));
        assert!(node(&frame(cx), &button).unwrap().disabled);
        assert!(kept_notices(cx)[0].contains("Replace"));

        click(cx, "prompt-cancel");
        settle(cx);
        assert!(!cx.update(|_, cx| crate::session_list::replace_yolo::open("a", cx)));
        assert!(!node(&frame(cx), &button).unwrap().disabled);
        assert!(!kept_notices(cx)[0].contains("Replace"));
        assert!(transfers.take().is_empty());
        press_notice(cx, "send");
        assert_eq!(one_upload(&mut transfers), ("a".to_owned(), wav));
    }

    /// Quitting asks nothing and saves nothing extra, so what is on disk during
    /// an upload already has to tell the next start that it may have arrived.
    #[gpui::test]
    fn voice_quit_during_an_upload_offers_the_recording_again(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        let folder = save_recordings(fleet.cx);
        listen(&mut fleet, &mic, 0);
        click(fleet.cx, "voice-send");
        settle(fleet.cx);
        let _upload = hand_off(&mut fleet, &mic, 0, false, &mut transfers);
        fleet.cx.update(|_, cx| {
            recordings::install(cx);
            recordings::open(folder.path().join("voice-recordings"), cx);
        });
        settle(fleet.cx);
        assert_kept(
            &mut fleet,
            "The upload was cut off, so the recording may already be on the host. Sending again may add a second copy.",
        );
        assert!(transfers.take().is_empty());
    }

    /// The connection can break while a sent recording uploads. Nobody can say
    /// whether it arrived, so the rebuilt window offers it with a warning and
    /// starts no second upload of its own.
    #[gpui::test]
    fn voice_reset_during_an_upload_keeps_the_recording(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        let folder = save_recordings(fleet.cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        click(fleet.cx, "voice-kept-send");
        settle(fleet.cx);
        let words = test_support::label(fleet.cx, "voice-kept-status").unwrap();
        assert!(words.starts_with("Uploading the recording…"), "{words}");
        // Held so that only the reset can end it.
        let _upload = transfers.take();
        assert_eq!(saved_files(&folder), 2, "the copy stays until delivery");

        fleet.helm.break_channel();
        settle(fleet.cx);
        fleet.helm.connect(a_and_b());
        settle(fleet.cx);
        fleet.go_live(1);
        assert_kept(
            &mut fleet,
            "The upload was cut off, so the recording may already be on the host. Sending again may add a second copy.",
        );
        assert!(transfers.take().is_empty());
        let notices = fleet.cx.update(|_, cx| notices::posted(cx));
        assert!(
            !notices
                .iter()
                .any(|notice| matches!(notice, Notice::InterruptedUpload(_))),
            "{notices:?}"
        );
        click(fleet.cx, "voice-kept-send");
        settle(fleet.cx);
        assert_eq!(
            one_upload(&mut transfers),
            ("a".to_owned(), voice::wav(&[1, 2]))
        );
    }

    /// A waiting file gives the upload queue a lifetime of its own. Even if the
    /// queue sees the card before the terminal does, the kept recording must say
    /// the agent ended. The file never starts, and gets its own interruption.
    #[gpui::test]
    fn voice_card_during_an_upload_blames_the_agent(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        click(fleet.cx, "voice-send");
        settle(fleet.cx);
        let answer = hand_off(&mut fleet, &mic, 0, false, &mut transfers);
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        assert!(terminal_focused(fleet.cx));
        fleet.cx.write_to_clipboard(ClipboardItem {
            entries: vec![ClipboardEntry::ExternalPaths(ExternalPaths(
                vec![file].into(),
            ))],
        });
        fleet.cx.dispatch_action(crate::actions::Paste);
        settle(fleet.cx);
        assert_eq!(
            test_support::label(fleet.cx, "terminal-attachment-status").as_deref(),
            Some("Attaching Cargo.toml…")
        );
        assert!(transfers.take().is_empty());
        fleet.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a").status(serde_json::json!({"state": "interrupted"}))],
            &[],
        ));
        settle(fleet.cx);
        assert!(!answer.abandoned());
        answer.answer(Ok("/state/voice.wav".into()));
        settle(fleet.cx);
        assert!(transfers.take().is_empty());
        let interruptions = fleet
            .cx
            .update(|_, cx| notices::posted(cx))
            .into_iter()
            .filter(|notice| matches!(notice, Notice::InterruptedUpload(_)))
            .collect::<Vec<_>>();
        assert_eq!(interruptions.len(), 1);
        assert!(interruptions[0].text().contains("Cargo.toml"));
        let notices = kept_notices(fleet.cx);
        assert_eq!(notices.len(), 1);
        assert!(
            notices[0].ends_with("Not sent because the agent ended."),
            "{notices:?}"
        );
    }

    /// The saved copy goes only once the prompt is in, not when the host has
    /// the file: until then Farhelm could still quit and lose the speech.
    #[gpui::test]
    fn voice_delivery_deletes_the_saved_copy(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        let folder = save_recordings(fleet.cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        click(fleet.cx, "voice-kept-send");
        settle(fleet.cx);
        let FakeTransfer::Upload { answer, .. } = transfers.take().remove(0) else {
            panic!("expected an upload");
        };
        assert_eq!(saved_files(&folder), 2);
        answer.answer(Ok("/state/voice.wav".into()));
        settle(fleet.cx);
        assert!(
            matches!(
                fleet.input(0).as_slice(),
                [(GridInput::Paste { data, .. }, true), ..] if data.contains("/state/voice.wav")
            ),
            "the prompt is in"
        );
        assert_eq!(kept(&mut fleet), None);
        assert_eq!(saved_files(&folder), 0);
    }

    /// Losing the helm rebuilds the window, terminals and all. The recording is
    /// offered again in the rebuilt one, and the reconnect sends nothing.
    #[gpui::test]
    fn voice_recording_survives_a_rebuilt_window(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1, 2]);
        fleet.helm.break_channel();
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        fleet.helm.connect(a_and_b());
        settle(fleet.cx);
        fleet.go_live(1);
        assert_kept(
            &mut fleet,
            "Recording stopped because the session disconnected.",
        );
        assert!(transfers.take().is_empty());
    }

    /// The stream can break first, and the suspension that explains it follow.
    /// The recording's reason has to catch up, but a notice the user has
    /// dismissed stays away.
    #[gpui::test]
    fn voice_a_late_suspension_corrects_the_kept_reason(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1]);
        fleet.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a").stale()],
            &[],
        ));
        settle(fleet.cx);
        let notices = kept_notices(fleet.cx);
        assert!(notices[0].ends_with("because the session disconnected."));
        press_notice(fleet.cx, "dismiss");
        suspend(&mut fleet, 2);
        assert_eq!(kept(&mut fleet).unwrap().reason, Some(Stopped::Suspended));
        assert!(fleet.cx.update(|_, cx| notices::posted(cx)).is_empty());
    }

    /// Once its session is deleted, nothing but the notice can reach the
    /// recording. It comes back even after Hide notice, can't be hidden, and
    /// offers the session on screen by name. The prompt goes there and nowhere
    /// else, once, also when Send is pressed again before the notice is gone:
    /// the second press must not strand the upload the first one started.
    #[gpui::test]
    fn voice_recording_of_a_deleted_session_goes_to_the_open_one(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        let folder = save_recordings(fleet.cx);
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1, 2]);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        fleet.go_live(1);
        press_notice(fleet.cx, "dismiss");
        assert_eq!(kept_notices(fleet.cx), [""; 0]);
        // Renamed since the user spoke.
        fleet.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a").title("fix login")],
            &[],
        ));
        settle(fleet.cx);
        let docs = || session("b").title("docs cleanup").tabs(1);
        fleet
            .helm
            .push(change(listing_meta(&["b"], 1, false), &[docs()], &["a"]));
        settle(fleet.cx);
        // A filter afterwards proves nothing, but it doesn't bring the session back either.
        for listed in [listing_meta(&["b"], 1, false), filtered(&["b"], 1, 1)] {
            fleet.helm.push(change(listed, &[docs()], &[]));
            settle(fleet.cx);
            assert_eq!(
                kept_notices(fleet.cx),
                [
                    "The session \"fix login\" is gone. Its voice recording (0:00) is still saved \
                     on this computer."
                ]
            );
            assert_eq!(notice_buttons(fleet.cx), ["send", "discard"]);
        }
        let label = frame(fleet.cx)
            .iter()
            .find(|node| {
                node.element_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with("voice-notice-send-"))
            })
            .and_then(|node| test_support::spoken(node).map(plain));
        assert_eq!(label.as_deref(), Some("Send to \"docs cleanup\""));
        // A press meant for another session than the open one does nothing.
        fleet.cx.update(|window, cx| {
            let id = recordings::waiting(cx)[0].id;
            controller::send_to_open(id, "c", window, cx);
        });
        settle(fleet.cx);
        assert_eq!(kept_notices(fleet.cx).len(), 1);
        assert!(transfers.take().is_empty());
        // The prompt goes to the agent, so Send leaves the shell tab for it.
        click(fleet.cx, "session-terminal-tab-tab-0");
        settle(fleet.cx);
        let id = fleet.cx.update(|_, cx| recordings::waiting(cx)[0].id);
        press_notice(fleet.cx, "send");
        assert!(fleet.cx.update(|_, cx| controller::main_tab_open("b", cx)));
        let (session, bytes, answer) = recording_upload(&mut transfers);
        assert_eq!((session.as_str(), bytes), ("b", voice::wav(&[1, 2])));
        fleet
            .cx
            .update(|window, cx| controller::send_to_open(id, "b", window, cx));
        settle(fleet.cx);
        assert!(transfers.take().is_empty(), "one press, one upload");
        // It belongs to that session now, on disk too, until the prompt is in.
        assert_eq!(kept_notices(fleet.cx), [""; 0]);
        assert_eq!(
            fleet
                .cx
                .update(|_, cx| recordings::kept("b", cx).unwrap().reason),
            None
        );
        assert_eq!(saved_files(&folder), 2);
        answer.answer(Ok("/srv/voice.wav".into()));
        settle(fleet.cx);
        assert_eq!(
            fleet.cx.update(|_, cx| recordings::kept("b", cx)),
            None,
            "the first press's upload was delivered"
        );
        assert_eq!(saved_files(&folder), 0);
    }

    /// With no agent to send to, the notice still has to say how to get one, and
    /// Discard still has to work.
    #[gpui::test]
    fn voice_recording_without_any_session_waits_for_one(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1, 2]);
        fleet
            .helm
            .push(change(listing_meta(&[], 0, false), &[], &["a", "b"]));
        settle(fleet.cx);
        assert_eq!(fleet.selected(), None);
        assert_eq!(notice_buttons(fleet.cx), ["send", "discard"]);
        press_notice(fleet.cx, "send");
        assert!(transfers.take().is_empty());
        assert_eq!(kept_notices(fleet.cx).len(), 1);
        press_notice(fleet.cx, "discard");
        assert_eq!(kept_notices(fleet.cx), [""; 0]);
        assert!(fleet.cx.update(|_, cx| recordings::waiting(cx).is_empty()));
    }

    /// After the original session disappears, Send must be visibly disabled for Claude.
    /// Refusing only on click would still invite the user to send a recording that can't be used.
    #[gpui::test]
    fn voice_recording_is_not_offered_to_direct_claude(cx: &mut TestAppContext) {
        let (cx, _view, _mic, _agent, mut helm, mut transfers) = live_chat(cx);
        cx.update(|_, cx| {
            let (id, _) = recordings::six_seconds("gone", "Listen.", cx);
            recordings::keep(id, Stopped::Switched, cx);
        });
        settle(cx);
        let send_disabled = |cx: &mut VisualTestContext| {
            frame(cx)
                .iter()
                .find(|node| {
                    node.role == Some(gpui::Role::Button)
                        && node
                            .element_id
                            .as_deref()
                            .is_some_and(|id| id.starts_with("voice-notice-send-"))
                })
                .expect("Send on the missing session's recording")
                .disabled
        };
        assert!(!send_disabled(cx), "the open ACP agent accepts dictation");

        // Vary the listed kind in place to isolate the notice's destination check.
        // Use a legacy row until the new launch selection can be decoded.
        let claude = session("a")
            .agent_kind("claude-direct")
            .launch(serde_json::json!({
                "kind": "legacy", "invocation": "claude", "agent_kind": "claude-direct"
            }));
        helm.push(change(listing_meta(&["a"], 1, false), &[claude], &[]));
        settle(cx);
        assert!(cx.update(|_, cx| controller::main_tab_open("a", cx)));
        assert!(cx.update(|_, cx| controller::open_agent(cx).is_none()));
        assert!(send_disabled(cx));
        press_notice(cx, "send");
        assert!(transfers.take().is_empty());
        assert_eq!(kept_notices(cx).len(), 1);
    }

    /// The recovery card can stand beside shell tabs, and then the session's
    /// last known status may still say "running" (R-3J7J9, R-S4T8H). There is
    /// no agent to send to, so the notice must say how to get one instead of
    /// naming a session whose Send would do nothing. That holds with the card
    /// shown and with a shell tab shown.
    #[gpui::test]
    fn voice_recording_is_not_offered_to_a_session_on_its_recovery_card(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1, 2]);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        fleet.go_live(1);
        fleet.helm.push(change(
            listing_meta(&["b"], 1, false),
            &[session("b").tabs(1)],
            &["a"],
        ));
        settle(fleet.cx);
        let offered = |cx: &mut VisualTestContext| {
            cx.update(|_, cx| controller::open_agent(cx).map(|agent| agent.key))
        };
        assert_eq!(offered(fleet.cx).as_deref(), Some("b"), "the premise");

        fleet.helm.push(change(
            listing_meta(&["b"], 1, false),
            &[session("b").terminal_missing().tabs(1)],
            &[],
        ));
        settle(fleet.cx);
        assert!(fleet.drawn("session-interrupted-card"), "the premise");
        assert_eq!(notice_buttons(fleet.cx), ["send", "discard"]);
        assert_eq!(offered(fleet.cx), None, "with the card shown");
        click(fleet.cx, "session-terminal-tab-tab-0");
        settle(fleet.cx);
        assert_eq!(offered(fleet.cx), None, "with the shell tab shown");
        press_notice(fleet.cx, "send");
        assert!(
            !fleet.cx.update(|_, cx| controller::main_tab_open("b", cx)),
            "a disabled Send does not move the user off the shell tab"
        );
        assert!(transfers.take().is_empty());
        assert_eq!(kept_notices(fleet.cx).len(), 1);
    }

    /// The card can take the main tab while the session's shell tabs stay. What
    /// was said is kept then too, and the notice gives the agent's end as the
    /// reason (R-2P4J5).
    #[gpui::test]
    fn voice_card_beside_shell_tabs_keeps_the_speech(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1, 2]);
        fleet.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a").terminal_missing().tabs(1)],
            &[],
        ));
        settle(fleet.cx);
        assert!(fleet.drawn("session-interrupted-card"), "the premise");
        assert!(fleet.drawn("session-terminal-tab-tab-0"), "the premise");
        assert!(mic.starts.borrow()[0].events.is_closed());
        let notices = kept_notices(fleet.cx);
        assert_eq!(notices.len(), 1);
        assert!(
            notices[0].ends_with("Recording stopped because the agent ended."),
            "{notices:?}"
        );
        assert!(transfers.take().is_empty());
    }

    /// A cut-off recording's reason may still change to "suspended" during the
    /// same outage only (R-2P4J5). The recovery card ends that outage: the agent
    /// is gone, whatever its host does later. The user may have moved to a shell
    /// tab before the card came, so the card has to end the wait there too.
    #[gpui::test]
    fn voice_card_behind_a_shell_tab_settles_the_kept_reason(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        fleet.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a").tabs(1)],
            &[],
        ));
        settle(fleet.cx);
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1]);
        fleet.opened.borrow_mut()[0]
            .0
            .detach(Some(DetachCode::Other), "the agent is gone");
        settle(fleet.cx);
        let reason = |cx: &mut VisualTestContext| {
            cx.update(|_, cx| recordings::kept("a", cx).unwrap().reason)
        };
        assert_eq!(reason(fleet.cx), Some(Stopped::Disconnected), "the premise");
        click(fleet.cx, "session-terminal-tab-tab-0");
        settle(fleet.cx);
        fleet.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a").terminal_missing().tabs(1)],
            &[],
        ));
        settle(fleet.cx);
        suspend(&mut fleet, 2);
        assert_eq!(reason(fleet.cx), Some(Stopped::Disconnected));
    }

    /// A list that is filtered or cut doesn't prove that a session is gone.
    /// Calling it gone would offer the speech to the wrong agent.
    #[gpui::test]
    fn voice_recording_of_a_hidden_session_still_belongs_to_it(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1]);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        for hidden in [filtered(&["b"], 2, 1), listing_meta(&["b"], 2, true)] {
            fleet.helm.push(change(hidden, &[], &["a"]));
            settle(fleet.cx);
            let notices = kept_notices(fleet.cx);
            assert_eq!(notices.len(), 1);
            assert!(notices[0].starts_with("Voice recording for"), "{notices:?}");
            assert_eq!(notice_buttons(fleet.cx), ["open", "discard", "dismiss"]);
        }
    }

    /// A stream failure alone tells us nothing about suspension. Discard
    /// at once and update the one banner when the cause becomes known.
    #[gpui::test]
    fn voice_disconnect_before_suspension_reports_the_reason(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        assert!(fleet.cx.update(controller::press));
        assert_eq!(fleet.helm.recording_host(), Some(2));
        fleet.opened.borrow_mut()[0]
            .0
            .detach(Some(DetachCode::Other), "connection lost");
        settle(fleet.cx);
        assert!(fleet.reconnecting());
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert_eq!(fleet.helm.recording_host(), None);
        assert!(
            fleet
                .cx
                .update(|_, cx| notices::posted(cx).iter().any(|notice| notice
                    .text()
                    .contains("Recording discarded because the session disconnected")))
        );
        suspend(&mut fleet, 2);
        let posted = fleet.cx.update(|_, cx| notices::posted(cx));
        assert_eq!(
            posted
                .iter()
                .filter(|n| n.text().contains("Recording discarded"))
                .count(),
            1
        );
        assert!(
            posted
                .iter()
                .any(|n| n.text().contains("host was suspended"))
        );
        assert!(transfers.take().is_empty());
    }

    /// The stream can recover without a single change to the host row.
    /// A later suspension must not be blamed for that earlier outage.
    #[gpui::test]
    fn voice_reattachment_ends_the_wait_for_a_cause(cx: &mut TestAppContext) {
        let (mut fleet, mic, _) = live(cx);
        assert!(fleet.cx.update(controller::press));
        assert_eq!(fleet.helm.recording_host(), Some(2));
        fleet.opened.borrow_mut()[0]
            .0
            .detach(Some(DetachCode::Other), "connection lost");
        settle(fleet.cx);
        assert!(fleet.reconnecting());
        assert!(mic.starts.borrow()[0].events.is_closed());
        fleet.go_live(0);
        assert_eq!(fleet.phase(0), FakePhase::Attached);
        assert!(!fleet.reconnecting());
        suspend(&mut fleet, 2);
        let posted = fleet.cx.update(|_, cx| notices::posted(cx));
        assert!(
            posted
                .iter()
                .any(|n| n.text().contains("session disconnected"))
        );
        assert!(
            !posted
                .iter()
                .any(|n| n.text().contains("host was suspended"))
        );
    }

    /// A session switch drops the reconnecting terminal. A later
    /// suspension must not rewrite the cause of that earlier loss,
    /// even if the two sessions share a host.
    #[gpui::test]
    fn voice_session_switch_ends_the_wait_for_a_cause(cx: &mut TestAppContext) {
        let (mut fleet, mic, _) = live(cx);
        assert!(fleet.cx.update(controller::press));
        assert_eq!(fleet.helm.recording_host(), Some(2));
        fleet.opened.borrow_mut()[0]
            .0
            .detach(Some(DetachCode::Other), "connection lost");
        settle(fleet.cx);
        assert!(fleet.reconnecting());
        assert!(mic.starts.borrow()[0].events.is_closed());
        let before = fleet.cx.update(|_, cx| notices::posted(cx));
        assert!(
            before
                .iter()
                .any(|n| n.text().contains("session disconnected"))
        );
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        assert_eq!(fleet.selected().as_deref(), Some("b"));
        suspend(&mut fleet, 2);
        assert_eq!(fleet.cx.update(|_, cx| notices::posted(cx)), before);
    }

    /// The session listing can turn stale before either the stream or
    /// the host registry reports the outage. That first push must also
    /// stop the microphone without losing the eventual explanation.
    #[gpui::test]
    fn voice_stale_row_before_suspension_reports_the_reason(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet.cx.simulate_event(option(61, true));
        check_hint(fleet.cx, "Opening microphone…", true);
        assert_eq!(fleet.helm.recording_host(), Some(2));
        fleet.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a").stale()],
            &[],
        ));
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert!(
            fleet
                .cx
                .update(|_, cx| controller::status(cx).is_none_or(|status| !status.cancel_hint()))
        );
        fleet.cx.simulate_event(option(61, false));
        assert_eq!(fleet.helm.recording_host(), None);
        suspend(&mut fleet, 2);
        assert!(
            fleet
                .cx
                .update(|_, cx| notices::posted(cx).iter().any(|notice| notice
                    .text()
                    .contains("Recording discarded because the host was suspended")))
        );
        assert!(transfers.take().is_empty());
    }

    /// The recovery card has no prompt to dictate into (R-2P4J5, R-S4T8H).
    /// A recording under way must end with the surface it was meant for, and
    /// none may start on the card, even though the session's terminals stay
    /// mounted for its shell tab. The row can change before or after the
    /// agent's stream ends, so check both orders. Nothing may be uploaded.
    /// When the stream ended first, that is why the recording was cut off, and
    /// suspending the host afterwards must not rewrite the notice.
    #[gpui::test]
    fn voice_ends_as_the_recovery_card_takes_the_main_tab(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        let push = |fleet: &mut Fleet<'_>, row: crate::session_list::tests::Fixture| {
            fleet.helm.push(change(
                listing_meta(&["a", "b"], 2, false),
                &[row.tabs(1)],
                &[],
            ));
            settle(fleet.cx);
        };
        for (recording, stream_ends_first) in [false, true].into_iter().enumerate() {
            assert!(terminal_focused(fleet.cx), "the premise");
            assert!(fleet.cx.update(controller::press));
            fleet.cx.update(controller::release);
            settle(fleet.cx);
            assert!(fleet.cx.update(|_, cx| controller::active(cx)));
            if stream_ends_first {
                let agent = fleet.opened.borrow().len() - 1;
                fleet.opened.borrow_mut()[agent]
                    .0
                    .detach(Some(DetachCode::Other), "the agent is gone");
                settle(fleet.cx);
            }
            push(&mut fleet, session("a").terminal_missing());
            assert!(fleet.drawn("session-interrupted-card"), "the premise");
            assert!(fleet.drawn("session-terminal-tab-tab-0"), "the premise");
            assert!(mic.starts.borrow()[recording].events.is_closed());
            assert_eq!(fleet.helm.recording_host(), None);
            fleet.cx.update(controller::press);
            settle(fleet.cx);
            assert_eq!(mic.starts.borrow().len(), recording + 1, "no new one");
            if stream_ends_first {
                let before = fleet.cx.update(|_, cx| notices::posted(cx));
                assert!(
                    (before.iter()).any(|n| n.text().contains("session disconnected")),
                    "the premise: the lost recording was reported"
                );
                suspend(&mut fleet, 2);
                assert_eq!(fleet.cx.update(|_, cx| notices::posted(cx)), before);
                break;
            }

            push(&mut fleet, session("a"));
            let agent = fleet.opened.borrow().len() - 1;
            fleet.go_live(agent);
        }
        assert!(transfers.take().is_empty());
    }

    /// Losing a key-up, switching away and losing the seat all end the
    /// receiver. No pending callback can then deliver a different prompt.
    #[gpui::test]
    fn voice_cancellation_drops_pending_streams(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        assert!(fleet.cx.update(controller::press));
        assert_eq!(fleet.helm.recording_host(), Some(2));
        fleet.cx.update(|_, cx| controller::blur(cx));
        assert_eq!(fleet.helm.recording_host(), None);
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        mic.starts.borrow()[0].events.shutdown_failed(-1234);
        settle(fleet.cx);
        assert!(fleet.cx.update(|_, cx| {
            crate::notices::posted(cx)
                .iter()
                .any(|notice| notice.text().contains("macOS error -1234"))
        }));
        assert!(fleet.cx.update(controller::press));
        fleet.cx.update(controller::release);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        assert_eq!(fleet.selected().as_deref(), Some("b"));
        assert!(mic.starts.borrow()[1].events.is_closed());
        assert_eq!(fleet.helm.recording_host(), None);
        fleet.go_live(1);
        assert!(terminal_focused(fleet.cx));
        assert!(fleet.cx.update(controller::press));
        fleet.helm.break_channel();
        settle(fleet.cx);
        assert!(mic.starts.borrow()[2].events.is_closed());
        assert_eq!(fleet.helm.recording_host(), None);
        assert!(transfers.take().is_empty());
    }

    /// Waiting starts too late for the modifier press to count. The
    /// intercepted key has to report interaction itself, once, even
    /// if it repeats past the throttle interval.
    #[gpui::test]
    fn voice_cancel_counts_attention_when_waiting_begins_during_the_hold(cx: &mut TestAppContext) {
        use crate::session_pane::{
            INTERACTION_GAP, interaction_tests::interactions, reads_waiting,
        };
        let (mut fleet, mic, _transfers) = live(cx);
        fleet
            .cx
            .update(|_, cx| crate::ticker::set_active_override(Some(true), cx));
        assert!(!fleet.cx.update(|_, cx| reads_waiting("a", cx)));
        fleet.cx.simulate_event(option(61, true));
        fleet.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a").blocked()],
            &[],
        ));
        settle(fleet.cx);
        assert!(terminal_focused(fleet.cx));
        assert!(
            fleet
                .cx
                .update(|_, cx| reads_waiting("a", cx) && controller::active(cx))
        );
        assert!(interactions(&mut fleet.helm).is_empty());
        press(fleet.cx, "alt-backspace", false);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert_eq!(interactions(&mut fleet.helm), ["/api/sessions/a/attention"]);
        fleet.cx.simulate_event(option(61, false));
        press(fleet.cx, "backspace", true);
        advance(fleet.cx, INTERACTION_GAP);
        assert!(fleet.cx.update(|_, cx| reads_waiting("a", cx)));
        press(fleet.cx, "backspace", true);
        release(fleet.cx, "backspace");
        assert!(interactions(&mut fleet.helm).is_empty());
        assert!(fleet.input(0).is_empty());
    }

    /// Escape belongs to the microphone menu, but it still breaks
    /// the hold. Releasing after the tap deadline must send nothing.
    #[gpui::test]
    fn voice_menu_escape_disqualifies_a_hold(cx: &mut TestAppContext) {
        let (fleet, mic, mut transfers) = live(cx);
        fleet.cx.simulate_event(option(61, true));
        check_hint(fleet.cx, "Opening microphone…", true);
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Ready)
            .unwrap();
        settle(fleet.cx);
        advance(fleet.cx, Duration::from_millis(350));
        check_hint(fleet.cx, "Listening — speak now", true);
        click(fleet.cx, "voice-input");
        assert!(
            fleet
                .cx
                .update(|window, cx| crate::layers::focus_layer_open(window, cx)
                    && controller::status(cx).unwrap().cancel_hint())
        );
        keys(fleet.cx, "escape");
        settle(fleet.cx);
        assert!(
            !fleet
                .cx
                .update(|window, cx| crate::layers::focus_layer_open(window, cx))
        );
        assert!(mic.starts.borrow()[0].events.is_closed());
        fleet.cx.simulate_event(option(61, false));
        settle(fleet.cx);
        assert!(!fleet.cx.update(|_, cx| controller::active(cx)));
        assert!(fleet.input(0).is_empty());
        assert!(transfers.take().is_empty());
    }

    /// An already repeating key can join a hold. Unlike a repeat
    /// of a previous cancellation it has to end this recording.
    #[gpui::test]
    fn voice_unrelated_repeat_disqualifies_a_hold(cx: &mut TestAppContext) {
        let (fleet, mic, mut transfers) = live(cx);
        press(fleet.cx, "backspace", false);
        assert!(matches!(
            fleet.input(0).as_slice(),
            [(GridInput::Key { key, .. }, true)] if key == "Backspace"
        ));
        fleet.cx.simulate_event(option(61, true));
        check_hint(fleet.cx, "Opening microphone…", true);
        press(fleet.cx, "alt-backspace", true);
        assert!(mic.starts.borrow()[0].events.is_closed());
        fleet.cx.simulate_event(option(61, false));
        press(fleet.cx, "backspace", true);
        release(fleet.cx, "backspace");
        assert!(fleet.input(0).is_empty());
        assert!(transfers.take().is_empty());
    }

    /// Capture gets the key first. Even a key it keeps disqualifies
    /// the modifier, or releasing it can latch the microphone.
    #[gpui::test]
    fn voice_capture_disqualifies_a_hold(cx: &mut TestAppContext) {
        let (fleet, mic, _transfers) = live(cx);
        fleet.cx.simulate_event(option(61, true));
        check_hint(fleet.cx, "Opening microphone…", true);
        let captured = Rc::new(Cell::new(false));
        let seen = captured.clone();
        assert!(fleet.cx.update(|_, cx| crate::actions::arm_key_capture(
            move |down, _, _| {
                assert_eq!(down.keystroke.key, "backspace");
                seen.set(true);
                crate::actions::Captured::Consumed
            },
            |_| {},
            cx,
        )));
        keys(fleet.cx, "alt-backspace");
        settle(fleet.cx);
        assert!(captured.get());
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert!(
            fleet
                .cx
                .update(|_, cx| crate::actions::disarm_key_capture(cx))
        );
        fleet.cx.simulate_event(option(61, false));
        settle(fleet.cx);
        assert!(!fleet.cx.update(|_, cx| controller::active(cx)));
        assert!(fleet.input(0).is_empty());
    }

    /// Cancel two holds with separate presses of the same chord.
    /// The second falls inside the first guard, so it must not count
    /// as moving on, but it still discards a new recording.
    fn guarded_cancellation(fleet: &mut Fleet<'_>, mic: &Mic) {
        fleet.cx.simulate_event(option(61, true));
        check_hint(fleet.cx, "Opening microphone…", true);
        press(fleet.cx, "alt-escape", false);
        release(fleet.cx, "alt-escape");
        fleet.cx.simulate_event(option(61, false));
        assert!(mic.starts.borrow()[0].events.is_closed());
        advance(fleet.cx, Duration::from_millis(400));
        fleet.cx.simulate_event(option(61, true));
        check_hint(fleet.cx, "Opening microphone…", true);
        let before = fleet.cx.update(|_, cx| focus::Mark::take(cx));
        press(fleet.cx, "alt-escape", false);
        assert!(!fleet.cx.update(|_, cx| focus::has_moved_on(&before, cx)));
        assert!(mic.starts.borrow()[1].events.is_closed());
        assert!(fleet.input(0).is_empty());
    }

    /// A guarded Escape that cancels another recording protects the
    /// terminal for a full interval from that second cancellation.
    #[gpui::test]
    fn voice_guarded_escape_disqualifies_a_new_hold(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        guarded_cancellation(&mut fleet, &mic);
        check_escape_after_release(&mut fleet);
    }

    /// A fresh key ends the closing guard. It must not let auto-repeat
    /// of a guarded cancellation through before Escape itself comes up.
    #[gpui::test]
    fn voice_guarded_escape_keeps_its_repeats_after_another_key(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        guarded_cancellation(&mut fleet, &mic);
        fleet.cx.simulate_event(option(61, false));
        press(fleet.cx, "backspace", false);
        release(fleet.cx, "backspace");
        assert!(matches!(
            fleet.input(0).as_slice(),
            [(GridInput::Key { key, .. }, true)] if key == "Backspace"
        ));
        press(fleet.cx, "escape", true);
        release(fleet.cx, "escape");
        assert!(fleet.input(0).is_empty());
    }

    /// A plain Escape ends hands-free dictation. Its guard must not
    /// take a different chord that belongs to the terminal.
    #[gpui::test]
    fn voice_hands_free_escape_leaves_modified_escape_alone(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        hands_free_opening(&mut fleet);
        press(fleet.cx, "escape", false);
        release(fleet.cx, "escape");
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert!(terminal_focused(fleet.cx));
        press(fleet.cx, "escape", false);
        release(fleet.cx, "escape");
        assert!(fleet.input(0).is_empty());
        fleet.cx.simulate_event(option(58, true));
        press(fleet.cx, "alt-escape", false);
        release(fleet.cx, "alt-escape");
        fleet.cx.simulate_event(option(58, false));
        settle(fleet.cx);
        assert!(matches!(
            fleet.input(0).as_slice(),
            [(GridInput::Key { key, mods: farhelm_proto::grid::modifiers::ALT, .. }, true)] if key == "Escape"
        ));
    }

    /// Escape while Option is down must guard the next plain tap,
    /// even when the modifier is released before Escape.
    #[gpui::test]
    fn voice_escape_guard_survives_modifier_release(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        fleet.cx.simulate_event(option(61, true));
        check_hint(fleet.cx, "Opening microphone…", true);
        press(fleet.cx, "alt-escape", false);
        assert!(mic.starts.borrow()[0].events.is_closed());
        check_escape_after_release(&mut fleet);
    }

    /// A repeat can cancel a hold long after the original Escape
    /// reached the program. Protect the next tap from the repeat's
    /// timestamp without treating the repeat as fresh input.
    #[gpui::test]
    fn voice_repeating_escape_guards_from_cancellation(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        press(fleet.cx, "escape", false);
        assert!(matches!(
            fleet.input(0).as_slice(),
            [(GridInput::Key { key, .. }, true)] if key == "Escape"
        ));
        advance(fleet.cx, Duration::from_secs(1));
        fleet.cx.simulate_event(option(61, true));
        check_hint(fleet.cx, "Opening microphone…", true);
        let before = fleet.cx.update(|_, cx| focus::Mark::take(cx));
        press(fleet.cx, "alt-escape", true);
        assert!(!fleet.cx.update(|_, cx| focus::has_moved_on(&before, cx)));
        assert!(mic.starts.borrow()[0].events.is_closed());
        check_escape_after_release(&mut fleet);
    }

    /// Start with Option and Escape still down. Neither releasing
    /// them later nor tapping at the inclusive endpoint may extend
    /// the interval. Only the tap at 501 ms reaches the program.
    fn check_escape_after_release(fleet: &mut Fleet<'_>) {
        advance(fleet.cx, Duration::from_millis(100));
        fleet.cx.simulate_event(option(61, false));
        release(fleet.cx, "escape");
        assert!(!fleet.cx.update(|_, cx| controller::active(cx)));
        advance(fleet.cx, Duration::from_millis(400));
        assert!(terminal_focused(fleet.cx));
        let before = fleet.cx.update(|_, cx| focus::Mark::take(cx));
        press(fleet.cx, "escape", false);
        release(fleet.cx, "escape");
        assert!(!fleet.cx.update(|_, cx| focus::has_moved_on(&before, cx)));
        assert!(fleet.input(0).is_empty());
        advance(fleet.cx, Duration::from_millis(1));
        press(fleet.cx, "escape", false);
        release(fleet.cx, "escape");
        assert!(fleet.cx.update(|_, cx| focus::has_moved_on(&before, cx)));
        assert!(matches!(
            fleet.input(0).as_slice(),
            [(GridInput::Key { key, .. }, true)] if key == "Escape"
        ));
    }

    /// Releasing and pressing Option again before releasing the
    /// cancelling key must neither leak a repeat nor let the old key
    /// cancel or finish the new recording.
    #[gpui::test]
    fn voice_cancel_repeats_cannot_affect_the_next_hold(cx: &mut TestAppContext) {
        let (fleet, mic, _transfers) = live(cx);
        fleet.cx.simulate_event(option(61, true));
        check_hint(fleet.cx, "Opening microphone…", true);
        press(fleet.cx, "alt-backspace", false);
        assert!(mic.starts.borrow()[0].events.is_closed());
        fleet.cx.simulate_event(option(61, false));
        press(fleet.cx, "backspace", true);
        fleet.cx.simulate_event(option(61, true));
        check_hint(fleet.cx, "Opening microphone…", true);
        press(fleet.cx, "alt-backspace", true);
        release(fleet.cx, "alt-backspace");
        assert!(!mic.starts.borrow()[1].stopped.get());
        check_hint(fleet.cx, "Opening microphone…", true);
        assert!(fleet.input(0).is_empty());
        keys(fleet.cx, "alt-backspace");
        fleet.cx.simulate_event(option(61, false));
        settle(fleet.cx);
        assert!(mic.starts.borrow()[1].events.is_closed());
        assert!(fleet.input(0).is_empty());
        keys(fleet.cx, "backspace");
        settle(fleet.cx);
        assert!(
            matches!(fleet.input(0).as_slice(),[(GridInput::Key{key,..},true)] if key=="Backspace")
        );
    }

    /// A second Option cancels without a key-down. The next key is
    /// ordinary input even if the aggregate Option flag never changed.
    #[gpui::test]
    fn voice_second_modifier_leaves_the_next_key_alone(cx: &mut TestAppContext) {
        let (fleet, mic, _transfers) = live(cx);
        fleet.cx.simulate_event(option(61, true));
        check_hint(fleet.cx, "Opening microphone…", true);
        fleet.cx.simulate_event(option(58, true));
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        keys(fleet.cx, "alt-backspace");
        fleet.cx.simulate_event(option(58, true));
        fleet.cx.simulate_event(option(61, false));
        settle(fleet.cx);
        assert!(
            matches!(fleet.input(0).as_slice(),[(GridInput::Key{key,..},true)] if key=="Backspace")
        );
    }

    /// A rendered instruction and an accessible announcement have to
    /// agree, including in the short interval before a tap latches.
    /// The state's words are the same with and without the hint. If the
    /// hint were part of them, releasing a tap would announce the state again.
    fn check_hint(cx: &mut VisualTestContext, readiness: &str, held: bool) {
        settle(cx);
        let polite = |words: &str| Some((words.to_owned(), Live::Polite));
        assert_eq!(
            test_support::announced(cx, "voice-readiness"),
            polite(readiness)
        );
        assert_eq!(
            test_support::announced(cx, "voice-cancel-hint"),
            held.then(|| polite("Keep holding and press any other key to cancel."))
                .flatten()
        );
        let nodes = frame(cx);
        assert!(
            nodes
                .iter()
                .any(|node| node.element_id.as_deref() == Some("voice-readiness")
                    && node.role == Some(gpui::Role::Status))
        );
        assert_eq!(
            nodes.iter().any(
                |node| node.element_id.as_deref() == Some("voice-cancel-hint")
                    && !node.visible_bounds.is_empty()
            ),
            held
        );
    }

    /// Both phases of a terminal hold advertise cancellation. Tapping
    /// switches to hands-free even when the microphone was quick to open.
    /// The state stays the same element when the hint goes, or a screen
    /// reader would announce it a second time.
    #[gpui::test]
    fn voice_cancel_hint_follows_the_hold(cx: &mut TestAppContext) {
        let (fleet, mic, _transfers) = live(cx);
        fleet.cx.simulate_event(option(61, true));
        check_hint(fleet.cx, "Opening microphone…", true);
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Ready)
            .unwrap();
        check_hint(fleet.cx, "Listening — speak now", true);
        assert!(terminal_focused(fleet.cx));
        let state = test_support::accessible_node(fleet.cx, "voice-readiness");
        fleet.cx.simulate_event(option(61, false));
        check_hint(fleet.cx, "Listening — speak now", false);
        assert!(state.is_some());
        assert_eq!(
            test_support::accessible_node(fleet.cx, "voice-readiness"),
            state
        );
        assert!(
            fleet
                .cx
                .update(|_, cx| controller::status(cx).unwrap().toggle)
        );
        keys(fleet.cx, "escape");
    }

    /// A permission question can be live when the user starts talking.
    /// Right Option must neither reveal a hidden answer nor accept one.
    /// Left Option proves both actions were available with the draft.
    /// Scroll the real list to the bottom for the second press. How
    /// many rows fit at the top depends on the text and recording bar.
    #[test]
    fn voice_cancel_precedes_permission_answers() {
        use crate::direct_agent::{option_node, overflowing_ask};
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut ask = overflowing_ask();
            // This window can fit more answers per row than the
            // minimum pane. Keep the list scrollable at either width.
            for answer in &mut ask.options {
                answer.label.push_str(" in the current session");
            }
            let (cx, view, mic, mut agent, _helm) = live_editor(cx, None, vec![ask]);
            cx.simulate_resize(gpui::size(px(720.), px(560.)));
            settle(cx);
            cx.simulate_input("draft");
            // The 400 ms guard starts when the request reaches the
            // screen. Drawing alone would leave both Option keys inert.
            test_support::redraw(cx);
            test_support::show_next_frame(cx);
            advance(cx, Duration::from_millis(401));
            assert_eq!(
                cx.update(|_, cx| view.read(cx).draft(cx)).as_deref(),
                Some("draft")
            );
            agent.received();
            for (index, hidden) in [false, true].into_iter().enumerate() {
                if hidden {
                    let position =
                        test_support::center(cx, crate::direct_agent::view::ASK_OPTIONS_ID);
                    cx.simulate_event(gpui::ScrollEvent {
                        position,
                        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-10_000.))),
                        ..Default::default()
                    });
                    settle(cx);
                    // Removing the bar must leave the first answer
                    // hidden unless the key itself scrolls back to it.
                    assert!(option_node(&frame(cx), 0).visible_bounds.is_empty());
                }
                cx.simulate_event(option(61, true));
                check_hint(cx, "Opening microphone…", true);
                mic.starts.borrow()[index]
                    .events
                    .try_send(VoiceEvent::Ready)
                    .unwrap();
                check_hint(cx, "Listening — speak now", true);
                assert!(cx.update(|window, cx| view.read(cx).voice_focused(window, cx)));
                let nodes = frame(cx);
                let first = option_node(&nodes, 0);
                if hidden {
                    assert!(first.visible_bounds.is_empty());
                } else {
                    assert!(!first.bounds.is_empty());
                    assert_eq!(first.visible_bounds, first.bounds);
                }
                keys(cx, "alt-1");
                cx.simulate_event(option(61, false));
                settle(cx);
                assert!(mic.starts.borrow()[index].events.is_closed());
                assert!(agent.received().is_empty());
                assert_eq!(option_node(&frame(cx), 0).visible_bounds.is_empty(), hidden);
            }
            cx.simulate_event(option(58, true));
            keys(cx, "alt-1");
            settle(cx);
            assert!(agent.received().is_empty());
            let nodes = frame(cx);
            let first = option_node(&nodes, 0);
            assert_eq!(first.visible_bounds, first.bounds);
            // Give the newly revealed answer a frame on screen. The
            // earlier press could only scroll, even on the unbound side.
            keys(cx, "alt-1");
            cx.simulate_event(option(58, false));
            settle(cx);
            assert_eq!(
                agent.received(),
                [FakeDirectAgentRequest::Input {
                    input: DirectAgentInput::RespondPermission {
                        request_id: "r1".into(),
                        option_id: "o-once".into(),
                    },
                    delivered: true,
                }]
            );
            assert_eq!(
                cx.update(|_, cx| view.read(cx).draft(cx)).as_deref(),
                Some("draft")
            );
        });
    }

    /// The same editor keys would clear or edit the draft or move
    /// focus. Exercise the configured side and its unbound counterpart.
    #[test]
    fn voice_cancel_precedes_editor_keys() {
        for (shortcut, right, left, key) in [
            ("right-control", 62, 59, "ctrl-c"),
            ("right-shift", 60, 56, "shift-enter"),
            ("right-shift", 60, 56, "shift-tab"),
        ] {
            crate::launcher::view_tests::with_real_text_system(|cx| {
                let (cx, view, mic, mut agent, _helm) = live_editor(cx, Some(shortcut), vec![]);
                cx.simulate_input("draft");
                settle(cx);
                let draft = |cx: &mut VisualTestContext| {
                    cx.update(|_, cx| view.read(cx).draft(cx).unwrap())
                };
                assert_eq!(draft(cx), "draft");
                agent.received();
                let modifiers = gpui::Keystroke::parse(key).unwrap().modifiers;
                cx.simulate_event(modifier(right, modifiers));
                check_hint(cx, "Opening microphone…", true);
                keys(cx, key);
                cx.simulate_event(modifier(right, Default::default()));
                settle(cx);
                assert!(mic.starts.borrow()[0].events.is_closed());
                assert!(agent.received().is_empty());
                assert_eq!(draft(cx), "draft");
                assert!(cx.update(|window, cx| view.read(cx).voice_focused(window, cx)));
                cx.simulate_event(modifier(left, modifiers));
                keys(cx, key);
                cx.simulate_event(modifier(left, Default::default()));
                settle(cx);
                match key {
                    "ctrl-c" => assert_eq!(draft(cx), ""),
                    "shift-enter" => assert_eq!(draft(cx), "draft\n"),
                    _ => assert!(!cx.update(|window, cx| view.read(cx).voice_focused(window, cx))),
                }
            });
        }
    }

    /// Shift is the key that cancels the hold. The A that follows it is a fresh press,
    /// so it still reaches Copy ID (R-6VHWT) without typing into the terminal.
    #[gpui::test]
    fn voice_shift_cancels_right_command_before_the_approval_shortcut(cx: &mut TestAppContext) {
        use crate::actions::{CONTEXT, FocusApprovalCard};
        use crate::approvals::region_tests::{push, stop};
        let (mut fleet, mic, mut transfers) = live(cx);
        let prefs = preferences_state(farhelm_proto::ui_channel::Preferences {
            visit_history: vec!["a".into()],
            welcome_seen: Some(true),
            voice_shortcut: Some("right-command".into()),
            ..Default::default()
        });
        fleet.helm.push(CollectionChanges {
            collection: Collection::Preferences,
            meta: prefs.meta,
            upsert: prefs.entries,
            remove: Vec::new(),
        });
        push(&mut fleet.helm, &[stop("r", "box")], &[]);
        settle(fleet.cx);
        // Exercise the Mac event sequence on Linux too. Only the Mac binding is missing there.
        if THIS_PLATFORM == Platform::Linux {
            fleet.cx.update(|_, cx| {
                cx.bind_keys([gpui::KeyBinding::new(
                    "cmd-shift-a",
                    FocusApprovalCard,
                    Some(CONTEXT),
                )])
            });
        }
        assert!(test_support::drawn(fleet.cx, "approval-r-from-copy"));
        assert!(terminal_focused(fleet.cx));
        let command = gpui::Modifiers {
            platform: true,
            ..Default::default()
        };
        fleet.cx.simulate_event(modifier(54, command));
        settle(fleet.cx);
        assert!(fleet.cx.update(|_, cx| controller::active(cx)));
        assert_eq!(mic.starts.borrow().len(), 1);
        fleet.cx.simulate_event(modifier(
            56,
            gpui::Modifiers {
                shift: true,
                ..command
            },
        ));
        settle(fleet.cx);
        assert!(!fleet.cx.update(|_, cx| controller::active(cx)));
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert!(terminal_focused(fleet.cx));
        let native_key = Some(gpui::NativeKey {
            identity: gpui::NativeKeyIdentity::Mac(0),
            shift: true,
        });
        let keystroke = gpui::Keystroke::parse("cmd-shift-a").unwrap();
        fleet.cx.simulate_event(gpui::KeyDownEvent {
            native_key: native_key.clone(),
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        fleet.cx.simulate_event(gpui::KeyUpEvent {
            native_key,
            keystroke,
        });
        fleet.cx.simulate_event(modifier(56, command));
        fleet.cx.simulate_event(modifier(54, Default::default()));
        settle(fleet.cx);
        assert!(test_support::focus_in(fleet.cx, "approval-r-from-copy"));
        assert!(fleet.input(0).is_empty());
        assert!(transfers.take().is_empty());
    }

    /// A card takes no layer. Hands-free recording can continue through the shortcut and
    /// must still take the first Escape, leaving focus on Copy ID.
    #[gpui::test]
    fn voice_escape_on_an_approval_card_cancels_recording_first(cx: &mut TestAppContext) {
        use crate::approvals::region_tests::{push, stop};
        let (mut fleet, mic, mut transfers) = live(cx);
        push(&mut fleet.helm, &[stop("r", "box")], &[]);
        settle(fleet.cx);
        assert!(terminal_focused(fleet.cx));
        fleet.cx.simulate_event(option(61, true));
        fleet.cx.simulate_event(option(61, false));
        settle(fleet.cx);
        assert!(
            fleet
                .cx
                .update(|_, cx| controller::status(cx).unwrap().toggle)
        );
        keys(fleet.cx, crate::actions::FOCUS_APPROVAL_CHORD);
        assert!(test_support::focus_in(fleet.cx, "approval-r-from-copy"));
        assert!(fleet.cx.update(|_, cx| controller::active(cx)));
        keys(fleet.cx, "escape");
        assert!(!fleet.cx.update(|_, cx| controller::active(cx)));
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert!(transfers.take().is_empty());
        assert!(test_support::focus_in(fleet.cx, "approval-r-from-copy"));
    }

    /// Mac bindings and physical rows must both yield to a hold.
    /// On the unbound side the Mac keymap opens the switcher and
    /// Templates or Settings, or focuses the session list. Linux routes Command differently.
    #[gpui::test]
    fn voice_cancel_precedes_command_shortcuts(cx: &mut TestAppContext) {
        let (cx, view, mic, _agent, _helm) = live_editor(cx, Some("right-command"), vec![]);
        let command = gpui::Modifiers {
            platform: true,
            ..Default::default()
        };
        for (index, (key, code)) in [("cmd-k", 40), ("cmd-1", 18), ("cmd-,", 43), ("cmd-b", 11)]
            .into_iter()
            .enumerate()
        {
            let native_key = Some(gpui::NativeKey {
                identity: gpui::NativeKeyIdentity::Mac(code),
                shift: false,
            });
            let keystroke = gpui::Keystroke::parse(key).unwrap();
            for side in [54, 55] {
                assert!(cx.update(|window, cx| view.read(cx).voice_focused(window, cx)));
                cx.simulate_event(modifier(side, command));
                if side == 54 {
                    check_hint(cx, "Opening microphone…", true);
                }
                cx.simulate_event(gpui::KeyDownEvent {
                    native_key: native_key.clone(),
                    keystroke: keystroke.clone(),
                    is_held: false,
                    prefer_character_input: false,
                });
                cx.simulate_event(gpui::KeyUpEvent {
                    native_key: native_key.clone(),
                    keystroke: keystroke.clone(),
                });
                cx.simulate_event(modifier(side, Default::default()));
                settle(cx);
                let opened = cx.update(|window, cx| crate::layers::focus_layer_open(window, cx));
                let runs = side == 55 && THIS_PLATFORM == Platform::Mac;
                assert_eq!(opened, runs && key != "cmd-b");
                if key == "cmd-b" {
                    if runs {
                        assert_eq!(
                            test_support::focused_id(cx).as_deref(),
                            Some("session-row-a")
                        );
                        keys(cx, "cmd-b");
                    }
                    assert!(cx.update(|window, cx| view.read(cx).voice_focused(window, cx)));
                }
                assert_eq!(mic.starts.borrow().len(), index + 1);
                assert!(mic.starts.borrow()[index].events.is_closed());
                if opened {
                    keys(cx, "escape");
                    settle(cx);
                }
            }
        }
    }

    /// After an opening failure or timeout there is no recording to
    /// cancel, even if the tracker still remembers the press. The message a
    /// failure left goes when the key joins.
    #[test]
    fn voice_failed_hold_leaves_the_key_to_the_terminal() {
        for timeout in [false, true] {
            crate::launcher::view_tests::with_real_text_system(|cx| {
                let (mut fleet, mic, _transfers) = live(cx);
                fleet.cx.simulate_event(option(61, true));
                check_hint(fleet.cx, "Opening microphone…", true);
                if timeout {
                    fleet
                        .cx
                        .update(|_, cx| crate::ticker::set_active_override(Some(false), cx));
                    expire_wait(&mut fleet, Duration::from_secs(600), "discarded");
                } else {
                    mic.starts.borrow()[0]
                        .events
                        .try_send(VoiceEvent::Failed("Disconnected.".into()))
                        .unwrap();
                    settle(fleet.cx);
                    assert!(fleet.cx.update(|_, cx| !controller::active(cx)
                        && !controller::status(cx).unwrap().cancel_hint()));
                }
                assert!(mic.starts.borrow()[0].events.is_closed());
                assert!(terminal_focused(fleet.cx));
                keys(fleet.cx, "alt-backspace");
                assert!(
                    fleet.cx.update(|_, cx| controller::status(cx).is_none()),
                    "no message stays, whether or not the failure left one"
                );
                fleet.cx.simulate_event(option(61, false));
                settle(fleet.cx);
                assert!(
                    matches!(fleet.input(0).as_slice(),[(GridInput::Key{key,..},true)] if key=="Backspace")
                );
            });
        }
    }

    /// Show a live shell tab of session `a`, where dictation is refused, and
    /// return the index of its stream.
    fn open_shell(fleet: &mut Fleet<'_>) -> usize {
        list_shell(fleet);
        click(fleet.cx, "session-terminal-tab-tab-0");
        settle(fleet.cx);
        start_shell(fleet)
    }

    /// Leave the terminal attaching so the test can control when the opening tab gives way.
    fn list_shell(fleet: &mut Fleet<'_>) {
        fleet.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a").tabs(1)],
            &[],
        ));
        settle(fleet.cx);
    }

    /// Finish replay on the shell's own stream so any buffered keys would be observable there.
    fn start_shell(fleet: &mut Fleet<'_>) -> usize {
        let shell = fleet
            .opened
            .borrow()
            .iter()
            .position(|(_, attach)| attach.tab.as_deref() == Some("tab-0"))
            .expect("the shell tab attached");
        fleet.go_live(shell);
        assert!(terminal_focused(fleet.cx));
        assert!(!test_support::drawn(fleet.cx, "terminal-opening"));
        shell
    }

    /// Acknowledge New terminal but withhold the row. The next open is allowed, and
    /// dictation has to find the opening tab before there's a shell to draw its refusal.
    fn opening_shell(fleet: &mut Fleet<'_>, id: &str) {
        crate::session_list::tests::acknowledge_commands(&mut fleet.helm);
        keys(fleet.cx, crate::actions::NEW_TERMINAL_TAB_CHORD);
        let request = fleet
            .helm
            .commands()
            .into_iter()
            .find(|cmd| cmd.path == "/api/sessions/a/tabs")
            .expect("New terminal");
        fleet.helm.reply(
            request.id,
            200,
            Some(serde_json::json!({"tab": {"id": id}})),
        );
        settle(fleet.cx);
        assert!(test_support::drawn(fleet.cx, "terminal-opening"));
        assert!(terminal_focused(fleet.cx));
    }

    /// Press Right Option where dictation can't start and check that the
    /// refusal is on screen before testing what clears it.
    fn refused_press(cx: &mut VisualTestContext) {
        cx.simulate_event(option(61, true));
        settle(cx);
        assert!(refusal_shown(cx));
    }

    fn refusal_shown(cx: &mut VisualTestContext) -> bool {
        cx.update(|_, cx| {
            controller::status(cx).is_some_and(
                |status| matches!(status.phase, controller::Phase::Error(message) if message.contains("main tab")),
            )
        })
    }

    const SHELL_REFUSAL: &str = "Voice dictation works only in the main tab of an agent session.";

    /// A configured shortcut could otherwise be sent as a key to the new shell. Consume
    /// the press and its repeats and keep the accessible refusal for its original eight
    /// seconds, even when the terminal takes over with only one second left.
    #[gpui::test]
    fn voice_shortcut_on_an_opening_tab_never_reaches_the_shell(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        let prefs = preferences_state(farhelm_proto::ui_channel::Preferences {
            visit_history: vec!["a".into()],
            welcome_seen: Some(true),
            voice_shortcut: Some("f5".into()),
            ..Default::default()
        });
        fleet.helm.push(CollectionChanges {
            collection: Collection::Preferences,
            meta: prefs.meta,
            upsert: prefs.entries,
            remove: Vec::new(),
        });
        settle(fleet.cx);
        assert_eq!(fleet.cx.update(|_, cx| controller::shortcut(cx)), "f5");
        opening_shell(&mut fleet, "tab-0");
        press(fleet.cx, "f5", false);
        press(fleet.cx, "f5", true);
        release(fleet.cx, "f5");
        check_hint(fleet.cx, SHELL_REFUSAL, false);
        advance(fleet.cx, Duration::from_secs(7));
        list_shell(&mut fleet);
        let shell = start_shell(&mut fleet);
        check_hint(fleet.cx, SHELL_REFUSAL, false);
        advance(fleet.cx, Duration::from_secs(1));
        assert!(!refusal_shown(fleet.cx));
        assert!(mic.starts.borrow().is_empty());
        assert!(fleet.input(shell).is_empty());
        assert!(fleet.input(0).is_empty());
    }

    /// Option can start an ordinary chord on either side of the handoff. A joining key
    /// still types. Both a key and a mouse press clear the refusal.
    #[gpui::test]
    fn voice_refusal_on_an_opening_tab_yields_to_chords(cx: &mut TestAppContext) {
        use gpui::{Modifiers, MouseButton};

        let (mut fleet, mic, _transfers) = live(cx);
        opening_shell(&mut fleet, "tab-0");
        refused_press(fleet.cx);
        press(fleet.cx, "alt-backspace", false);
        assert!(!refusal_shown(fleet.cx));
        release(fleet.cx, "alt-backspace");
        fleet.cx.simulate_event(option(61, false));
        refused_press(fleet.cx);
        let at = test_support::center(fleet.cx, "terminal-opening");
        fleet.cx.simulate_mouse_move(at, None, Modifiers::alt());
        assert!(refusal_shown(fleet.cx));
        fleet
            .cx
            .simulate_mouse_down(at, MouseButton::Left, Modifiers::alt());
        assert!(!refusal_shown(fleet.cx));
        fleet
            .cx
            .simulate_mouse_up(at, MouseButton::Left, Modifiers::alt());
        fleet.cx.simulate_event(option(61, false));
        settle(fleet.cx);

        assert!(terminal_focused(fleet.cx));
        refused_press(fleet.cx);
        list_shell(&mut fleet);
        let shell = start_shell(&mut fleet);
        check_hint(fleet.cx, SHELL_REFUSAL, false);
        let input = fleet.input(shell);
        assert!(
            matches!(input.as_slice(), [(GridInput::Key { key, .. }, true)] if key == "Backspace"),
            "{input:?}"
        );
        press(fleet.cx, "alt-backspace", false);
        assert!(!refusal_shown(fleet.cx));
        release(fleet.cx, "alt-backspace");
        fleet.cx.simulate_event(option(61, false));
        settle(fleet.cx);
        assert_eq!(fleet.input(shell), input);
        assert!(mic.starts.borrow().is_empty());
        assert!(fleet.input(0).is_empty());
    }

    /// Two successive openings share a terminal set. Reusing that set to draw a refusal
    /// must not bring the old one back on the next open.
    #[gpui::test]
    fn voice_refusal_ends_when_leaving_an_opening_tab(cx: &mut TestAppContext) {
        let (mut fleet, _mic, _transfers) = live(cx);
        opening_shell(&mut fleet, "tab-0");
        refused_press(fleet.cx);
        fleet.cx.simulate_event(option(61, false));
        check_hint(fleet.cx, SHELL_REFUSAL, false);
        click(fleet.cx, crate::terminal::set::AGENT_TAB_ID);
        settle(fleet.cx);
        assert!(!test_support::drawn(fleet.cx, "terminal-opening"));
        assert!(!refusal_shown(fleet.cx));
        opening_shell(&mut fleet, "tab-1");
        assert!(node(&frame(fleet.cx), "voice-readiness").is_none());
    }

    /// The dictation modifier also types characters and shortcuts. In a shell
    /// tab the user of such a chord never asked to dictate, so the refusal has
    /// to go as soon as the chord is evident, not when the modifier comes up.
    /// Nothing was cancelled, so the key still reaches the shell.
    #[gpui::test]
    fn voice_refusal_goes_when_a_key_or_press_joins(cx: &mut TestAppContext) {
        use crate::session_list::lifecycle_tests::node_bounds;
        use gpui::{Modifiers, MouseButton};

        let (mut fleet, mic, _transfers) = live(cx);
        let shell = open_shell(&mut fleet);
        fleet.input(shell);

        refused_press(fleet.cx);
        press(fleet.cx, "alt-backspace", false);
        assert!(!refusal_shown(fleet.cx));
        release(fleet.cx, "alt-backspace");
        fleet.cx.simulate_event(option(61, false));
        settle(fleet.cx);
        assert!(!refusal_shown(fleet.cx));
        let input = fleet.input(shell);
        assert!(
            matches!(input.as_slice(), [(GridInput::Key { key, .. }, true)] if key == "Backspace"),
            "{input:?}"
        );

        // A second modifier, as in Option+Command+a key.
        refused_press(fleet.cx);
        let both = Modifiers {
            alt: true,
            platform: true,
            ..Default::default()
        };
        fleet.cx.simulate_event(modifier(55, both));
        settle(fleet.cx);
        assert!(!refusal_shown(fleet.cx));
        fleet.cx.simulate_event(option(55, true));
        fleet.cx.simulate_event(option(61, false));

        // A press on the grid, as at the start of an Option-drag.
        refused_press(fleet.cx);
        let at = node_bounds(fleet.cx, "terminal-grid").center();
        fleet.cx.simulate_mouse_move(at, None, Modifiers::alt());
        assert!(refusal_shown(fleet.cx), "moving the pointer joins nothing");
        fleet
            .cx
            .simulate_mouse_down(at, MouseButton::Left, Modifiers::alt());
        assert!(!refusal_shown(fleet.cx));
        fleet
            .cx
            .simulate_mouse_up(at, MouseButton::Left, Modifiers::alt());
        fleet.cx.simulate_event(option(61, false));
        settle(fleet.cx);
        assert!(mic.starts.borrow().is_empty());
    }

    /// Someone who presses the dictation key alone did ask, and has to be able
    /// to read why nothing is recording. Only a key that joins the press takes
    /// the message down, not one typed after it, and once the message has run
    /// out the held modifier means nothing.
    #[gpui::test]
    fn voice_refusal_stays_after_a_lone_press(cx: &mut TestAppContext) {
        let (mut fleet, _mic, _transfers) = live(cx);
        let shell = open_shell(&mut fleet);
        fleet.input(shell);

        refused_press(fleet.cx);
        fleet.cx.simulate_event(option(61, false));
        settle(fleet.cx);
        keys(fleet.cx, "x");
        test_support::advance(fleet.cx, Duration::from_secs(7));
        assert!(refusal_shown(fleet.cx));
        test_support::advance(fleet.cx, Duration::from_secs(1));
        assert!(!refusal_shown(fleet.cx));
        assert_eq!(fleet.input(shell), [letter("x", 88)]);

        refused_press(fleet.cx);
        test_support::advance(fleet.cx, Duration::from_secs(8));
        assert!(!refusal_shown(fleet.cx));
        keys(fleet.cx, "alt-backspace");
        fleet.cx.simulate_event(option(61, false));
        settle(fleet.cx);
        let input = fleet.input(shell);
        assert!(
            matches!(input.as_slice(), [(GridInput::Key { key, .. }, true)] if key == "Backspace"),
            "{input:?}"
        );
    }

    /// A displaced window loses the recording and its instruction
    /// even if it never sees the release.
    #[gpui::test]
    fn voice_displacement_ends_a_hold(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet.cx.simulate_event(option(61, true));
        check_hint(fleet.cx, "Opening microphone…", true);
        fleet.helm.displace();
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert!(fleet.cx.update(|_, cx| controller::status(cx).is_none()));
        assert!(transfers.take().is_empty());
    }

    /// Losing an input while switching leaves recoverable audio. A
    /// stale key from that hold must not discard it once it's recording again.
    #[gpui::test]
    fn voice_retry_survives_the_original_modifier(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet.cx.simulate_event(option(61, true));
        check_hint(fleet.cx, "Opening microphone…", true);
        fleet
            .cx
            .update(|_, cx| choose_input(Some("gone".into()), cx));
        assert!(mic.starts.borrow()[0].stopped.get());
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![1],
                capped: false,
            })
            .unwrap();
        settle(fleet.cx);
        assert_kept(&mut fleet, "Microphone disconnected.");
        fleet
            .cx
            .update(|_, cx| choose_input(Some("usb".into()), cx));
        check_hint(fleet.cx, "Opening microphone…", false);
        assert_eq!(mic.starts.borrow()[1].remaining, MAX_SAMPLES - 1);
        keys(fleet.cx, "alt-backspace");
        fleet.cx.simulate_event(option(61, false));
        settle(fleet.cx);
        assert!(
            fleet
                .cx
                .update(|_, cx| controller::status(cx).unwrap().toggle)
        );
        assert!(!mic.starts.borrow()[1].stopped.get());
        assert!(
            matches!(fleet.input(0).as_slice(),[(GridInput::Key{key,..},true)] if key=="Backspace")
        );
        assert!(transfers.take().is_empty());
        keys(fleet.cx, "escape");
    }

    /// Both sides set the same flag. The virtual key distinguishes them.
    fn option(code: u16, alt: bool) -> gpui::ModifiersChangedEvent {
        modifier(
            code,
            gpui::Modifiers {
                alt,
                ..Default::default()
            },
        )
    }

    /// AppKit supplies the identity of the changed key and the
    /// aggregate state of all modifiers after that change.
    fn modifier(code: u16, modifiers: gpui::Modifiers) -> gpui::ModifiersChangedEvent {
        gpui::ModifiersChangedEvent {
            native_key: Some(gpui::NativeKeyIdentity::Mac(code)),
            modifiers,
            ..Default::default()
        }
    }

    /// AppKit can consume Option's other key without delivering a normal
    /// key-down. That chord must not latch the microphone on release, but
    /// ordinary IME typing after a clean tap leaves it running.
    #[gpui::test]
    fn voice_ime_consumed_key_disqualifies_only_a_pending_modifier(cx: &mut TestAppContext) {
        let (fleet, mic, mut transfers) = live(cx);
        let option = |alt| option(61, alt);
        fleet.cx.simulate_event(option(true));
        assert!(fleet.cx.update(|_, cx| controller::active(cx)));
        fleet
            .cx
            .simulate_event(gpui::ImeConsumedKeyEvent { is_held: false });
        assert!(!fleet.cx.update(|_, cx| controller::active(cx)));
        fleet.cx.simulate_event(option(false));
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert!(transfers.take().is_empty());

        fleet.cx.simulate_event(option(true));
        fleet.cx.simulate_event(option(false));
        assert!(
            fleet
                .cx
                .update(|_, cx| controller::status(cx).unwrap().toggle)
        );
        fleet
            .cx
            .simulate_event(gpui::ImeConsumedKeyEvent { is_held: false });
        assert!(fleet.cx.update(|_, cx| controller::active(cx)));
        fleet.cx.simulate_event(option(true));
        fleet
            .cx
            .simulate_event(gpui::ImeConsumedKeyEvent { is_held: false });
        fleet.cx.simulate_event(option(false));
        assert!(fleet.cx.update(|_, cx| controller::active(cx)));
        assert_eq!(mic.starts.borrow().len(), 2);
    }

    /// Losing the pin is a refusal, never permission to record with whatever
    /// other device happens to be available. Choosing a replacement by itself
    /// must not start an unattended recording. The reason is announced like
    /// any other state (R-EF4P7).
    #[gpui::test]
    fn voice_missing_pin_never_falls_back(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        let prefs = preferences_state(farhelm_proto::ui_channel::Preferences {
            visit_history: vec!["a".into()],
            welcome_seen: Some(true),
            voice_input_device_uid: Some("missing".into()),
            ..Default::default()
        });
        fleet.helm.push(CollectionChanges {
            collection: Collection::Preferences,
            meta: prefs.meta,
            upsert: prefs.entries,
            remove: Vec::new(),
        });
        settle(fleet.cx);
        assert!(terminal_focused(fleet.cx));
        assert!(fleet.cx.update(controller::press));
        let status = fleet.cx.update(|_, cx| controller::status(cx).unwrap());
        assert_eq!(status.uid.as_deref(), Some("missing"));
        assert_eq!(fleet.helm.recording_host(), None);
        let controller::Phase::Error(reason) = status.phase else {
            panic!("the missing microphone is refused");
        };
        assert!(reason.contains("disconnected"));
        assert_eq!(
            test_support::announced(fleet.cx, "voice-readiness"),
            Some((reason, Live::Polite))
        );
        fleet.cx.update(|_, cx| choose_input(None, cx));
        assert!(fleet.cx.update(|_, cx| controller::status(cx).is_none()));
        assert!(mic.starts.borrow().is_empty());
        assert!(transfers.take().is_empty());
    }

    /// A key after release is unrelated to the initiating modifier. Keep
    /// permission advice visible while that key reaches the terminal.
    #[gpui::test]
    fn voice_error_survives_modifier_release(cx: &mut TestAppContext) {
        let (fleet, mic, _transfers) = live(cx);
        fleet.cx.simulate_event(option(61, true));
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Failed("Disconnected.".into()))
            .unwrap();
        settle(fleet.cx);
        fleet.cx.simulate_event(option(61, false));
        keys(fleet.cx, "x");
        test_support::advance(fleet.cx, Duration::from_secs(10));
        assert_eq!(fleet.input(0), [letter("x", 88)]);
        assert!(test_support::drawn(fleet.cx, "voice-dismiss"));
    }

    /// A send before the first sample leaves a timed message. It must never
    /// offer a picker whose anchor can disappear during device selection.
    #[gpui::test]
    fn voice_no_audio_expires_without_a_picker(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        hands_free_opening(&mut fleet);
        click(fleet.cx, "voice-send");
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![],
                capped: false,
            })
            .unwrap();
        settle(fleet.cx);
        let status = fleet.cx.update(|_, cx| controller::status(cx).unwrap());
        assert!(
            matches!(status.phase, controller::Phase::Error(reason) if reason.contains("No audio recorded"))
        );
        assert!(status.label.is_none() && status.dismiss.is_none());
        test_support::advance(fleet.cx, Duration::from_secs(8));
        assert!(fleet.cx.update(|_, cx| controller::status(cx).is_none()));
    }

    /// A microphone error can outlive the old eight-second timeout. Dismiss
    /// returns to the grid and the second click must not select text underneath.
    #[gpui::test]
    fn voice_dismiss_spares_the_terminal(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        hands_free_opening(&mut fleet);
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Failed("Check microphone access.".into()))
            .unwrap();
        settle(fleet.cx);
        test_support::advance(fleet.cx, Duration::from_secs(10));
        let at = test_support::center(fleet.cx, "voice-dismiss");
        click(fleet.cx, "voice-dismiss");
        settle(fleet.cx);
        assert!(terminal_focused(fleet.cx));
        assert!(fleet.cx.update(|_, cx| controller::status(cx).is_none()));
        test_support::click_again(fleet.cx, at);
        assert!(terminal_focused(fleet.cx));
        assert!(fleet.input(0).is_empty());
    }

    /// Choosing a device can take longer than reading a transient notice.
    /// Keep both the menu and its anchor alive until the user leaves this tab.
    #[gpui::test]
    fn voice_error_outlasts_the_picker(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        hands_free_opening(&mut fleet);
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Failed("Disconnected.".into()))
            .unwrap();
        settle(fleet.cx);
        if cfg!(target_os = "macos") {
            click(fleet.cx, "voice-input");
        }
        test_support::advance(fleet.cx, Duration::from_secs(10));
        if cfg!(target_os = "macos") {
            assert!(test_support::label(fleet.cx, "voice-device-usb").is_some());
            keys(fleet.cx, "escape");
        }
        assert!(test_support::label(fleet.cx, "voice-dismiss").is_some());
        open_shell(&mut fleet);
        assert!(fleet.cx.update(|_, cx| controller::status(cx).is_none()));
    }

    /// Above a composer, an error is drawn in a box that scrolls, not on the
    /// pill, and must be announced there as well (R-EF4P7).
    #[gpui::test]
    fn voice_errors_above_a_composer_are_announced(cx: &mut TestAppContext) {
        let (cx, _view, mic, _agent, _helm) = live_editor(cx, None, vec![]);
        assert!(cx.update(controller::press));
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Failed("Check the microphone.".into()))
            .unwrap();
        settle(cx);
        assert!(test_support::label(cx, "voice-message").is_some());
        assert_eq!(
            test_support::announced(cx, "voice-readiness"),
            Some(("Check the microphone.".into(), Live::Polite))
        );
    }

    /// Model the recorder's final buffer, including all the space left after any earlier take.
    /// A short buffer would leave Continue available and miss the full recording case.
    fn reach_limit(fleet: &mut Fleet<'_>, mic: &Mic, index: usize) {
        let start = &mic.starts.borrow()[index];
        start
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![17; start.remaining],
                capped: true,
            })
            .unwrap();
        settle(fleet.cx);
        assert_kept(fleet, "Recording stopped at the 10-minute limit.");
        assert!(kept(fleet).unwrap().full);
        for id in ["voice-continue", "voice-kept-input"] {
            assert!(test_support::label(fleet.cx, id).is_none());
        }
    }

    /// A hold normally sends on release. Once the recorder stopped on its own, the same
    /// release must leave the user free to discard everything without a copy on the host.
    #[gpui::test]
    fn voice_cap_ends_the_hold_without_sending(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        assert!(fleet.cx.update(controller::press));
        advance(fleet.cx, Duration::from_millis(350));
        ready(&mut fleet, &mic, 0);
        reach_limit(&mut fleet, &mic, 0);
        assert_eq!(
            test_support::announced(fleet.cx, "voice-kept-reason"),
            Some((
                "Recording stopped at the 10-minute limit.".into(),
                Live::Polite
            ))
        );
        fleet.cx.update(controller::release);
        settle(fleet.cx);
        assert!(transfers.take().is_empty());
        click(fleet.cx, "voice-discard");
        settle(fleet.cx);
        assert_eq!(kept(&mut fleet), None);
        assert!(transfers.take().is_empty());
    }

    /// If the old microphone fills the recording while closing, switching can neither
    /// start the new microphone nor stand in for Send.
    #[gpui::test]
    fn voice_cap_during_a_switch_keeps_the_recording(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        fleet
            .cx
            .update(|_, cx| choose_input(Some("usb".into()), cx));
        assert!(mic.starts.borrow()[0].stopped.get());
        reach_limit(&mut fleet, &mic, 0);
        assert_eq!(mic.starts.borrow().len(), 1);
        assert!(transfers.take().is_empty());
    }

    /// Continue records hands-free even behind another app. Filling the remaining time
    /// must keep both takes together without sending either of them.
    #[gpui::test]
    fn voice_cap_keeps_a_continued_recording_in_the_background(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        let id = kept(&mut fleet).unwrap().id;
        click(fleet.cx, "voice-continue");
        settle(fleet.cx);
        ready(&mut fleet, &mic, 1);
        fleet.cx.deactivate_window();
        settle(fleet.cx);
        assert_eq!(mic.starts.borrow()[1].remaining, MAX_SAMPLES - 2);
        reach_limit(&mut fleet, &mic, 1);
        assert_eq!(kept(&mut fleet).unwrap().id, id);
        assert!(transfers.take().is_empty());
    }

    /// Only a live hold takes Option+Backspace. Hands-free, it
    /// disarms the tentative stop and reaches the program as usual.
    #[gpui::test]
    fn voice_option_chords_cancel_only_a_live_hold(cx: &mut TestAppContext) {
        let (fleet, mic, mut transfers) = live(cx);
        fleet.cx.simulate_event(option(58, true));
        fleet.cx.simulate_event(option(58, false));
        assert!(mic.starts.borrow().is_empty(), "Left Option is unbound");
        for hands_free in [false, true] {
            if hands_free {
                fleet.cx.simulate_event(option(61, true));
                fleet.cx.simulate_event(option(61, false));
                assert!(
                    fleet
                        .cx
                        .update(|_, cx| controller::status(cx).unwrap().toggle)
                );
            }
            fleet.cx.simulate_event(option(61, true));
            assert!(fleet.cx.update(|_, cx| controller::active(cx)));
            assert_eq!(
                fleet
                    .cx
                    .update(|_, cx| controller::status(cx).unwrap().cancel_hint()),
                !hands_free
            );
            press(fleet.cx, "alt-backspace", false);
            press(fleet.cx, "alt-backspace", true);
            release(fleet.cx, "alt-backspace");
            fleet.cx.simulate_event(option(61, false));
            settle(fleet.cx);
            assert_eq!(fleet.cx.update(|_, cx| controller::active(cx)), hands_free);
            let input = fleet.input(0);
            if hands_free {
                assert_eq!(input.len(), 2);
                assert!(input.iter().all(|event| matches!(
                    event,
                    (GridInput::Key { key, kc: 8, mods: farhelm_proto::grid::modifiers::ALT, .. }, true)
                        if key == "Backspace"
                )));
            } else {
                assert!(input.is_empty());
                assert!(mic.starts.borrow()[0].events.is_closed());
            }
            assert!(transfers.take().is_empty());
        }
        assert!(!mic.starts.borrow()[1].stopped.get());
    }

    /// Option-drag selects text even when the program owns the mouse on
    /// macOS. The press must disarm both a tentative start and a pending
    /// hands-free stop before releasing Option can send any audio.
    #[gpui::test]
    fn voice_option_drag_disarms_only_the_lone_press(cx: &mut TestAppContext) {
        use crate::session_list::lifecycle_tests::node_bounds;
        use gpui::{Modifiers, MouseButton, point};

        let (fleet, mic, mut transfers) = live(cx);
        for hands_free in [false, true] {
            if hands_free {
                fleet.cx.simulate_event(option(61, true));
                fleet.cx.simulate_event(option(61, false));
                assert!(
                    fleet
                        .cx
                        .update(|_, cx| controller::status(cx).unwrap().toggle)
                );
            }
            fleet.cx.simulate_event(option(61, true));
            settle(fleet.cx);
            assert!(fleet.cx.update(|_, cx| controller::active(cx)));
            let start = node_bounds(fleet.cx, "terminal-grid").center();
            let end = point(start.x + px(40.), start.y);
            let alt = Modifiers::alt();
            fleet.cx.simulate_mouse_move(start, None, alt);
            fleet.cx.simulate_mouse_down(start, MouseButton::Left, alt);
            assert_eq!(fleet.cx.update(|_, cx| controller::active(cx)), hands_free);
            fleet
                .cx
                .simulate_mouse_move(end, Some(MouseButton::Left), alt);
            fleet.cx.simulate_mouse_up(end, MouseButton::Left, alt);
            fleet.cx.simulate_event(option(61, false));
            settle(fleet.cx);
            assert_eq!(fleet.cx.update(|_, cx| controller::active(cx)), hands_free);
            assert_eq!(
                mic.starts.borrow().last().unwrap().events.is_closed(),
                !hands_free
            );
            assert!(transfers.take().is_empty());
        }
    }

    /// A release of Cmd ends the hold even before F8 comes up. Its repeat
    /// then has different flags but is still the same physical press.
    /// Pressing the shortcut again before the final buffer arrives must
    /// neither start another recording nor type into the agent.
    #[gpui::test]
    fn voice_chord_ends_once_on_key_or_modifier_release(cx: &mut TestAppContext) {
        const CHORD: &str = "ctrl-alt-cmd-f8";
        let (mut fleet, mic, _) = live(cx);
        let prefs = preferences_state(farhelm_proto::ui_channel::Preferences {
            visit_history: vec!["a".into()],
            welcome_seen: Some(true),
            voice_shortcut: Some(CHORD.into()),
            ..Default::default()
        });
        fleet.helm.push(CollectionChanges {
            collection: Collection::Preferences,
            meta: prefs.meta,
            upsert: prefs.entries,
            remove: Vec::new(),
        });
        settle(fleet.cx);
        assert!(terminal_focused(fleet.cx));
        assert_eq!(fleet.cx.update(|_, cx| controller::shortcut(cx)), CHORD);
        let native_key = |code| {
            Some(gpui::NativeKey {
                identity: gpui::NativeKeyIdentity::Mac(code),
                shift: false,
            })
        };
        let down = |key: &'static str, is_held| gpui::KeyDownEvent {
            native_key: native_key(100),
            keystroke: gpui::Keystroke::parse(key).unwrap(),
            is_held,
            prefer_character_input: false,
        };
        let up = |code| gpui::KeyUpEvent {
            native_key: native_key(code),
            keystroke: gpui::Keystroke::parse("f8").unwrap(),
        };
        for (index, modifier_first) in [false, true].into_iter().enumerate() {
            fleet.cx.simulate_event(down(CHORD, false));
            assert!(fleet.cx.update(|_, cx| controller::active(cx)));
            check_hint(fleet.cx, "Opening microphone…", false);
            fleet.cx.simulate_event(down(CHORD, true));
            test_support::advance(fleet.cx, Duration::from_millis(350));
            fleet.cx.simulate_event(up(101));
            assert!(
                fleet.cx.update(|_, cx| controller::active(cx)),
                "different physical release"
            );
            if modifier_first {
                fleet.cx.simulate_event(gpui::ModifiersChangedEvent {
                    native_key: Some(gpui::NativeKeyIdentity::Mac(55)),
                    modifiers: gpui::Modifiers {
                        control: true,
                        alt: true,
                        ..Default::default()
                    },
                    ..Default::default()
                });
                assert!(mic.starts.borrow()[index].stopped.get());
                fleet.cx.simulate_event(down("ctrl-alt-f8", true));
            }
            fleet.cx.simulate_event(up(100));
            assert!(mic.starts.borrow()[index].stopped.get());
            fleet.cx.simulate_event(down(CHORD, false));
            fleet.cx.simulate_event(down("f8", true));
            fleet.cx.simulate_event(up(100));
            settle(fleet.cx);
            assert_eq!(mic.starts.borrow().len(), index + 1);
            assert!(fleet.input(0).is_empty());
            mic.starts.borrow()[index]
                .events
                .try_send(VoiceEvent::Finished {
                    samples: Vec::new(),
                    capped: false,
                })
                .unwrap();
            settle(fleet.cx);
        }
    }

    /// An unplug between selecting an input and reopening it must neither
    /// upload half a prompt nor throw away the completed segment. A later
    /// failed open can report asynchronously and must keep the same audio.
    /// The idle timer is blocked only while a microphone is in use.
    #[gpui::test]
    fn voice_failed_switch_waits_for_a_device_before_resuming(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet.cx.simulate_event(option(61, true));
        fleet.cx.simulate_event(option(61, false));
        assert!(
            fleet
                .cx
                .update(|_, cx| controller::status(cx).unwrap().toggle)
        );
        fleet
            .cx
            .update(|_, cx| choose_input(Some("gone".into()), cx));
        assert!(mic.starts.borrow()[0].stopped.get());
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![4],
                capped: false,
            })
            .unwrap();
        settle(fleet.cx);
        assert_eq!(mic.starts.borrow().len(), 1);
        assert_kept(&mut fleet, "Microphone disconnected.");
        assert!(transfers.take().is_empty());
        fleet
            .cx
            .update(|_, cx| choose_input(Some("usb".into()), cx));
        assert_eq!(mic.starts.borrow()[1].remaining, MAX_SAMPLES - 1);
        mic.starts.borrow()[1]
            .events
            .try_send(VoiceEvent::Failed("Disconnected.".into()))
            .unwrap();
        settle(fleet.cx);
        assert_kept(&mut fleet, "Disconnected.");
        fleet.cx.update(|_, cx| choose_input(None, cx));
        assert_eq!(fleet.helm.recording_host(), Some(2));
        let starts = mic.starts.borrow();
        assert_eq!(starts[2].remaining, MAX_SAMPLES - 1);
        starts[2].events.try_send(VoiceEvent::Ready).unwrap();
        settle(fleet.cx);
        assert!(
            fleet
                .cx
                .update(|_, cx| controller::status(cx).unwrap().toggle)
        );
        assert!(transfers.take().is_empty());
        fleet.cx.update(|window, cx| controller::send(window, cx));
        assert!(starts[2].stopped.get());
        assert_eq!(fleet.helm.recording_host(), Some(2));
        starts[2]
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![5],
                capped: false,
            })
            .unwrap();
        settle(fleet.cx);
        let sent = transfers.take();
        let [
            FakeTransfer::Upload {
                source: UploadSource::Bytes(bytes),
                ..
            },
        ] = sent.as_slice()
        else {
            panic!("expected one upload, got {sent:?}")
        };
        assert_eq!(*bytes, voice::wav(&[4, 5]));
        assert_eq!(fleet.helm.recording_host(), None);
    }

    /// Record two samples and lose the microphone. This is the finding this
    /// behavior exists for: they used to be gone.
    fn lose_the_microphone(fleet: &mut Fleet<'_>, mic: &Mic, index: usize) {
        listen(fleet, mic, index);
        {
            let starts = mic.starts.borrow();
            let events = &starts[index].events;
            events.try_send(VoiceEvent::Samples(vec![1])).unwrap();
            events.try_send(VoiceEvent::Samples(vec![2])).unwrap();
            events
                .try_send(VoiceEvent::Failed("Unplugged.".into()))
                .unwrap();
        }
        settle(fleet.cx);
        assert_kept(fleet, "Unplugged.");
    }

    /// Save recordings in a folder of the test's own.
    fn save_recordings(cx: &mut VisualTestContext) -> tempfile::TempDir {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("voice-recordings");
        cx.update(|_, cx| recordings::open(path, cx));
        settle(cx);
        folder
    }

    /// How many files are left in the folder, two per recording.
    fn saved_files(folder: &tempfile::TempDir) -> usize {
        std::fs::read_dir(folder.path().join("voice-recordings"))
            .map(Iterator::count)
            .unwrap_or_default()
    }

    /// A lost microphone must not cost the user what they said. They get it
    /// back with the reason, which a screen reader is told (R-EF4P7), and can
    /// send it, and until then Farhelm sends nothing by itself. Escape and
    /// blur are about dictation, which is over. The program gets its Escape
    /// back and the recording stays.
    #[gpui::test]
    fn voice_lost_microphone_keeps_the_audio_to_send(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(false, cx));
        let folder = save_recordings(fleet.cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        assert!(terminal_focused(fleet.cx));
        assert_eq!(
            test_support::label(fleet.cx, "voice-kept-status").as_deref(),
            Some("Unplugged. Voice recording · 0:00 · Saved on this computer")
        );
        assert_eq!(
            test_support::announced(fleet.cx, "voice-kept-reason"),
            Some(("Unplugged.".to_owned(), Live::Polite))
        );
        assert!(frame(fleet.cx).iter().any(|node| node.element_id.as_deref()
            == Some("voice-kept-status")
            && node.role == Some(gpui::Role::Status)));
        fleet.cx.update(|_, cx| controller::blur(cx));
        keys(fleet.cx, "escape");
        settle(fleet.cx);
        assert!(matches!(
            fleet.input(0).as_slice(),
            [(GridInput::Key { key, .. }, true)] if key == "Escape"
        ));
        assert_kept(&mut fleet, "Unplugged.");
        assert_eq!(saved_files(&folder), 2);
        assert!(transfers.take().is_empty());
        // Two buttons that do more than their labels say: one opens a
        // microphone, the other can't be undone.
        assert_eq!(
            hover_help(fleet.cx, "voice-kept-input").as_deref(),
            Some("Choose a microphone and continue recording")
        );
        assert_eq!(
            hover_help(fleet.cx, "voice-discard").as_deref(),
            Some("Delete this recording permanently")
        );

        click(fleet.cx, "voice-kept-send");
        settle(fleet.cx);
        let [
            FakeTransfer::Upload {
                source: UploadSource::Bytes(bytes),
                answer,
                ..
            },
        ]: [FakeTransfer; 1] = transfers.take().try_into().unwrap()
        else {
            panic!("expected a recording upload");
        };
        assert_eq!(bytes, voice::wav(&[1, 2]));
        assert_eq!(kept(&mut fleet).unwrap().reason, None);
        // The bar is still there while it uploads, but that is no reason to speak.
        assert!(test_support::label(fleet.cx, "voice-kept-status").is_some());
        assert_eq!(test_support::announced(fleet.cx, "voice-kept-reason"), None);
        assert_delivery(&mut fleet, answer, true, "a kept recording");
        assert_eq!(kept(&mut fleet), None);
        assert!(test_support::label(fleet.cx, "voice-kept-status").is_none());
        assert_eq!(saved_files(&folder), 0);
    }

    /// Continue records on into the same prompt and the same ten minutes. The
    /// pill is back meanwhile, hands-free, and the host stays awake again. A
    /// Discard from a bar drawn before the Continue doesn't take the recording
    /// away from under the microphone.
    #[gpui::test]
    fn voice_continue_adds_to_a_kept_recording(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        let id = kept(&mut fleet).unwrap().id;
        click(fleet.cx, "voice-continue");
        settle(fleet.cx);
        fleet.cx.update(|_, cx| recordings::discard(id, cx));
        assert_eq!(mic.starts.borrow()[1].remaining, MAX_SAMPLES - 2);
        assert_eq!(fleet.helm.recording_host(), Some(2));
        assert_eq!(kept(&mut fleet), None);
        assert!(test_support::label(fleet.cx, "voice-kept-status").is_none());
        ready(&mut fleet, &mic, 1);
        click(fleet.cx, "voice-send");
        mic.starts.borrow()[1]
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![3],
                capped: false,
            })
            .unwrap();
        settle(fleet.cx);
        let sent = transfers.take();
        assert!(
            matches!(sent.as_slice(), [FakeTransfer::Upload { source: UploadSource::Bytes(bytes), .. }]
                if *bytes == voice::wav(&[1, 2, 3])),
            "{sent:?}"
        );
    }

    /// Read the private copy without asking the holder, which could still have the entire recording in memory.
    fn saved_audio(folder: &tempfile::TempDir, id: recordings::RecordingId) -> Vec<u8> {
        std::fs::read(
            folder
                .path()
                .join("voice-recordings")
                .join(format!("{id}.pcm")),
        )
        .unwrap()
    }

    /// Cancel and Escape only take back the continuation. Opening alone can already have replaced the old
    /// stop reason on disk. A switch can add audio from both devices before the user cancels.
    #[gpui::test]
    fn voice_cancelling_a_continuation_restores_the_kept_recording(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(false, cx));
        let folder = save_recordings(fleet.cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        let before = kept(&mut fleet).unwrap();
        let description = folder
            .path()
            .join("voice-recordings")
            .join(format!("{}.json", before.id));
        let saved = std::fs::read(&description).unwrap();
        for switch in [false, true] {
            for escape in [false, true] {
                let index = mic.starts.borrow().len();
                click(fleet.cx, "voice-continue");
                settle(fleet.cx);
                assert_eq!(kept(&mut fleet), None);
                assert_eq!(fleet.helm.recording_host(), Some(2));
                assert_eq!(
                    hover_help(fleet.cx, "voice-cancel").as_deref(),
                    Some("Discard only the new audio and keep what you already recorded")
                );
                if switch {
                    ready(&mut fleet, &mic, index);
                    switch_while_recording(&mut fleet, &mic, index);
                    assert_eq!(saved_audio(&folder, before.id), [1, 0, 2, 0, 3, 0, 4, 0]);
                    // The old take would survive an accidental Cancel. Check the new
                    // speech too before deliberately rolling the continuation back.
                    if !escape {
                        fleet
                            .cx
                            .update(|_, cx| focus::set_click_focuses_controls(true, cx));
                        test_support::focus_without_pressing(fleet.cx, "voice-cancel");
                        crate::layers_tests::cancel_card_warning(fleet.cx);
                        assert!(terminal_focused(fleet.cx));
                        keys(fleet.cx, "enter");
                        settle(fleet.cx);
                        assert!(
                            fleet
                                .cx
                                .update(|_, cx| controller::status(cx).unwrap().continuing)
                        );
                        assert_eq!(saved_audio(&folder, before.id), [1, 0, 2, 0, 3, 0, 4, 0]);
                        fleet
                            .cx
                            .update(|_, cx| focus::set_click_focuses_controls(false, cx));
                    }
                }
                if escape {
                    keys(fleet.cx, "escape");
                } else {
                    click(fleet.cx, "voice-cancel");
                }
                settle(fleet.cx);
                assert_kept(&mut fleet, "Unplugged.");
                assert_eq!(kept(&mut fleet).as_ref(), Some(&before));
                assert_eq!(saved_audio(&folder, before.id), [1, 0, 2, 0]);
                assert_eq!(std::fs::read(&description).unwrap(), saved);
                // The next Escape belongs to the next take only after the closing guard expires.
                test_support::advance(fleet.cx, Duration::from_millis(600));
            }
        }
        assert!(transfers.take().is_empty());
    }

    /// End one stream with a final buffer and start its replacement on the same recording. This mustn't
    /// move the boundary between what was kept and what Cancel can still discard.
    fn switch_while_recording(fleet: &mut Fleet<'_>, mic: &Mic, index: usize) {
        fleet
            .cx
            .update(|_, cx| choose_input(Some("usb".into()), cx));
        assert!(mic.starts.borrow()[index].stopped.get());
        mic.starts.borrow()[index]
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![3],
                capped: false,
            })
            .unwrap();
        settle(fleet.cx);
        assert_eq!(mic.starts.borrow()[index + 1].uid.as_deref(), Some("usb"));
        ready(fleet, mic, index + 1);
        say(fleet, mic, index + 1, vec![4]);
    }

    /// Discard on the bar and cancellation of a first recording still leave nothing on disk. Switching
    /// microphones on that first recording doesn't make it a continuation.
    #[gpui::test]
    fn voice_discarding_deletes_the_recording_from_disk(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(false, cx));
        let folder = save_recordings(fleet.cx);
        let mut index = 0;
        for how in [
            "Discard",
            "Escape while recording",
            "Cancel while recording",
            "another key during a hold",
            "Escape after switching",
            "Cancel after switching",
        ] {
            match how {
                "Discard" => lose_the_microphone(&mut fleet, &mic, index),
                "Escape while recording" | "Cancel while recording" => {
                    listen(&mut fleet, &mic, index)
                }
                "another key during a hold" => {
                    fleet.cx.simulate_event(option(61, true));
                    ready(&mut fleet, &mic, index);
                }
                _ => {
                    listen(&mut fleet, &mic, index);
                    switch_while_recording(&mut fleet, &mic, index);
                    index += 1;
                }
            }
            if how != "Discard" {
                mic.starts.borrow()[index]
                    .events
                    .try_send(VoiceEvent::Samples(vec![3]))
                    .unwrap();
                settle(fleet.cx);
            }
            assert_eq!(saved_files(&folder), 2, "{how}");
            if how.starts_with("Cancel") {
                assert_eq!(
                    hover_help(fleet.cx, "voice-cancel").as_deref(),
                    Some("Discard this recording")
                );
            }
            match how {
                "Discard" => click(fleet.cx, "voice-discard"),
                "another key during a hold" => {
                    keys(fleet.cx, "alt-backspace");
                    fleet.cx.simulate_event(option(61, false));
                }
                how if how.starts_with("Escape") => keys(fleet.cx, "escape"),
                _ => click(fleet.cx, "voice-cancel"),
            }
            settle(fleet.cx);
            assert_eq!(saved_files(&folder), 0, "{how}");
            assert_eq!(kept(&mut fleet), None, "{how}");
            assert!(fleet.cx.update(|_, cx| controller::status(cx).is_none()));
            index += 1;
            // Leave the half second in which Escape belongs to nobody.
            test_support::advance(fleet.cx, Duration::from_millis(600));
        }
        assert!(transfers.take().is_empty());
    }

    /// A new recording takes the first one's place while the old menu is
    /// still on screen. A choice there saves the preference but can't give
    /// permission to start recording on the replacement bar.
    #[gpui::test]
    fn voice_a_choice_continues_only_the_recording_it_was_made_for(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(false, cx));
        lose_the_microphone(&mut fleet, &mic, 0);
        lose_the_microphone(&mut fleet, &mic, 1);
        let first = kept(&mut fleet).unwrap();
        assert_eq!(first.count, 2);
        crate::session_list::tests::acknowledge_commands(&mut fleet.helm);
        settle(fleet.cx);
        click(fleet.cx, "voice-kept-input");
        test_support::show_next_frame(fleet.cx);
        let at = test_support::center(fleet.cx, "voice-device-usb");
        let second = fleet.cx.update(|window, cx| {
            recordings::take(first.id, cx).unwrap();
            let second = recordings::kept("a", cx).unwrap();
            assert_ne!(first.id, second.id);
            assert!(second.reason.as_ref().is_some_and(Stopped::microphone));
            // A redraw would close the menu with its missing anchor.
            test_support::click_before_redraw(at, window, cx);
            second
        });
        confirm_usb(&mut fleet);
        assert_eq!(mic.starts.borrow().len(), 2);
        assert_eq!(kept(&mut fleet), Some(second));
    }

    /// Identical recordings keep the buttons in the same place. Track them by ID so we can tell which survived.
    fn queued_recordings<const N: usize>(
        cx: &mut VisualTestContext,
    ) -> [recordings::RecordingId; N] {
        let ids = cx.update(|_, cx| {
            std::array::from_fn(|_| {
                let (id, _) = recordings::six_seconds("a", "Listen.", cx);
                recordings::keep(id, Stopped::Switched, cx);
                id
            })
        });
        settle(cx);
        ids
    }

    /// Continue can put either live control under the second click, even before the microphone opens.
    /// That click must leave both takes alone. A fresh Send combines them and a fresh Cancel keeps only
    /// the earlier take, without waiting out a timer (R-3J7J9, R-6V6DF).
    #[test]
    fn voice_double_click_on_continue_leaves_the_microphone_open() {
        for listening in [false, true] {
            for button in ["voice-send", "voice-cancel"] {
                crate::launcher::view_tests::with_real_text_system(|cx| {
                    let (mut fleet, mic, mut transfers) = live(cx);
                    fleet
                        .cx
                        .update(|_, cx| focus::set_click_focuses_controls(false, cx));
                    fleet.cx.simulate_resize(gpui::size(px(1600.), px(1000.)));
                    settle(fleet.cx);
                    let folder = save_recordings(fleet.cx);
                    lose_the_microphone(&mut fleet, &mic, 0);
                    let before = kept(&mut fleet).unwrap();
                    let at = test_support::center(fleet.cx, "voice-continue");
                    click(fleet.cx, "voice-continue");
                    settle(fleet.cx);
                    assert_eq!(mic.starts.borrow()[1].remaining, MAX_SAMPLES - 2);
                    if listening {
                        ready(&mut fleet, &mic, 1);
                        say(&mut fleet, &mic, 1, vec![3]);
                    } else {
                        assert!(fleet.cx.update(|_, cx| matches!(
                            controller::status(cx).unwrap().phase,
                            controller::Phase::Opening
                        )));
                    }

                    // The terminal centers its controls along the bottom. Move the replacement
                    // under the original click without depending on a particular font's metrics.
                    let live_at = test_support::center(fleet.cx, button);
                    let size = fleet.cx.update(|window, _| window.viewport_size());
                    fleet.cx.simulate_resize(gpui::size(
                        size.width + (at.x - live_at.x) * 2.,
                        size.height + (at.y - live_at.y),
                    ));
                    settle(fleet.cx);
                    assert!(
                        test_support::bounds(fleet.cx, button).contains(&at),
                        "{button}, listening={listening}"
                    );
                    assert!(!mic.starts.borrow()[1].stopped.get());
                    test_support::click_again(fleet.cx, at);
                    assert!(!mic.starts.borrow()[1].stopped.get());
                    assert!(!mic.starts.borrow()[1].events.is_closed());
                    assert_eq!(fleet.helm.recording_host(), Some(2));
                    assert!(kept(&mut fleet).is_none());
                    assert!(transfers.take().is_empty());

                    click(fleet.cx, button);
                    settle(fleet.cx);
                    if button == "voice-cancel" {
                        assert_eq!(kept(&mut fleet).as_ref(), Some(&before));
                        assert_eq!(saved_audio(&folder, before.id), [1, 0, 2, 0]);
                        assert!(transfers.take().is_empty());
                    } else {
                        assert_draining(&mut fleet, &mic, 1, &mut transfers);
                        mic.starts.borrow()[1]
                            .events
                            .try_send(VoiceEvent::Finished {
                                samples: vec![4],
                                capped: false,
                            })
                            .unwrap();
                        settle(fleet.cx);
                        let expected = if listening {
                            vec![1, 2, 3, 4]
                        } else {
                            vec![1, 2, 4]
                        };
                        let sent = transfers.take();
                        assert!(
                            matches!(sent.as_slice(), [FakeTransfer::Upload {source: UploadSource::Bytes(bytes), ..}] if *bytes == voice::wav(&expected)),
                            "{sent:?}"
                        );
                    }
                });
            }
        }
    }

    /// A whole second press can land on the next recording's Discard or Send. Continue can reappear too,
    /// if the microphone fails to open. Only the first click acts, even when the second hits a working button.
    #[gpui::test]
    fn voice_double_click_on_the_kept_bar_acts_once(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(false, cx));
        let [first, second, third] = queued_recordings::<3>(fleet.cx);
        // A disabled replacement would ignore the click even without the guard.
        let assert_enabled = |cx: &mut VisualTestContext, button: &str| {
            assert!(
                frame(cx).iter().any(|node| {
                    node.role == Some(gpui::Role::Button)
                        && node.element_id.as_deref() == Some(button)
                        && !node.disabled
                }),
                "{button} must accept a fresh click"
            );
        };
        assert_eq!(kept(&mut fleet).unwrap().id, first);
        let at = test_support::center(fleet.cx, "voice-continue");
        click(fleet.cx, "voice-continue");
        assert_eq!(mic.starts.borrow().len(), 1);
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Failed("Unplugged.".into()))
            .unwrap();
        settle(fleet.cx);
        assert_kept(&mut fleet, "Unplugged.");
        assert!(test_support::bounds(fleet.cx, "voice-continue").contains(&at));
        assert_enabled(fleet.cx, "voice-continue");
        test_support::click_again(fleet.cx, at);
        assert_eq!(mic.starts.borrow().len(), 1);
        assert_eq!(kept(&mut fleet).unwrap().id, first);

        for (button, next) in [("voice-discard", second), ("voice-kept-send", third)] {
            let at = test_support::center(fleet.cx, button);
            click(fleet.cx, button);
            settle(fleet.cx);
            let replacement = kept(&mut fleet).unwrap();
            assert_eq!(replacement.id, next);
            assert!(test_support::bounds(fleet.cx, button).contains(&at));
            assert_enabled(fleet.cx, button);
            test_support::click_again(fleet.cx, at);
            assert_eq!(kept(&mut fleet), Some(replacement));
        }
        assert_eq!(one_upload(&mut transfers).0, "a");
    }

    /// A live Cancel drops speech even before Ready. Losing a card over it or closing
    /// its warning should let Enter reach the terminal with the microphone still open.
    #[gpui::test]
    fn card_return_skips_live_cancel(cx: &mut TestAppContext) {
        use crate::approvals::region_tests::{push, stop};
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet.cx.simulate_resize(gpui::size(px(1600.), px(1000.)));
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(true, cx));
        assert!(fleet.cx.update(controller::press));
        fleet.cx.update(controller::release);
        settle(fleet.cx);
        assert_eq!(
            test_support::label(fleet.cx, "voice-readiness").as_deref(),
            Some("Opening microphone…")
        );
        for listening in [false, true] {
            if listening {
                ready(&mut fleet, &mic, 0);
            }
            test_support::focus_without_pressing(fleet.cx, "voice-cancel");
            if listening {
                crate::layers_tests::cancel_card_warning(fleet.cx);
            } else {
                push(&mut fleet.helm, &[stop("r", "box")], &[]);
                settle(fleet.cx);
                assert!(test_support::focus_in(fleet.cx, "voice-cancel"));
                keys(fleet.cx, crate::actions::FOCUS_APPROVAL_CHORD);
                assert!(test_support::focus_in(fleet.cx, "approval-r-from-copy"));
                push(&mut fleet.helm, &[], &["r"]);
                settle(fleet.cx);
            }
            assert!(terminal_focused(fleet.cx));
            advance(fleet.cx, Duration::from_millis(600));
            keys(fleet.cx, "enter");
            settle(fleet.cx);
            assert!(matches!(
                fleet.input(0).as_slice(),
                [(GridInput::Key { key, .. }, true)] if key == "Enter"
            ));
            assert!(fleet.cx.update(|_, cx| controller::active(cx)));
        }
        click(fleet.cx, "voice-cancel");
        settle(fleet.cx);
        assert!(mic.starts.borrow()[0].events.is_closed());
        assert!(transfers.take().is_empty());
    }

    /// An interrupted recording has two Discard buttons as the user switches sessions.
    /// After dismissing a card's warning over either one, a fresh Enter reaches the
    /// current terminal and the same audio remains available for deliberate discard.
    #[gpui::test]
    fn card_warning_skips_recording_discard(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet.cx.simulate_resize(gpui::size(px(1600.), px(1000.)));
        let folder = save_recordings(fleet.cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        let id = kept(&mut fleet).unwrap().id;
        let notice = format!("voice-notice-discard-{id}");
        for (index, button) in [(0, "voice-discard"), (1, notice.as_str())] {
            if index == 1 {
                click(fleet.cx, "session-row-b");
                settle(fleet.cx);
                fleet.go_live(index);
            }
            test_support::focus_without_pressing(fleet.cx, button);
            crate::layers_tests::cancel_card_warning(fleet.cx);
            assert!(terminal_focused(fleet.cx));
            keys(fleet.cx, "enter");
            settle(fleet.cx);
            let input = fleet.input(index);
            assert!(
                matches!(
                    input.as_slice(),
                    [(GridInput::Key { key, .. }, true)] if key == "Enter"
                ),
                "after {button}: {input:?}"
            );
            assert_eq!(kept(&mut fleet).unwrap().id, id);
            assert_eq!(saved_audio(&folder, id), [1, 0, 2, 0]);
        }
        assert!(transfers.take().is_empty());
        test_support::focus_without_pressing(fleet.cx, &notice);
        keys(fleet.cx, "enter");
        assert!(fleet.cx.update(|_, cx| recordings::waiting(cx).is_empty()));
    }

    /// Quit inherits the expired dialog's safe return, but not the tunnel warning's place above cards.
    /// After either a warning or Add host, Enter must reach the terminal and leave the recording intact.
    #[gpui::test]
    fn quit_outlives_card_warning_over_recording_discard(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        fleet.cx.simulate_resize(gpui::size(px(1600.), px(1000.)));
        let folder = save_recordings(fleet.cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        let id = kept(&mut fleet).unwrap().id;
        let cx = &mut *fleet.cx;
        let main = cx.update(|window, _| window.window_handle());
        cx.cx.update(|cx| {
            crate::desktop::quit_when_closed(main, cx);
            let mut draft = crate::drafts::PromptDraft::default();
            draft.draft.text = "unfinished".into();
            crate::drafts::keep_prompt("b", draft, cx);
        });
        for expire in [expire_warning_under_quit, expire_add_under_quit] {
            expire(fleet.cx, &mut fleet.helm);
            assert!(terminal_focused(fleet.cx));
            keys(fleet.cx, "enter");
            settle(fleet.cx);
            assert!(matches!(
                fleet.input(0).as_slice(),
                [(GridInput::Key { key, .. }, true)] if key == "Enter"
            ));
            assert_eq!(kept(&mut fleet).unwrap().id, id);
            assert_eq!(saved_audio(&folder, id), [1, 0, 2, 0]);
        }
    }

    /// Only the warning draws above the card. Expiring it leaves Quit open below the cards.
    fn expire_warning_under_quit(cx: &mut VisualTestContext, helm: &mut FakeHelm) {
        use crate::approvals::region_tests::{offer_tunnel, push};
        offer_tunnel(helm, cx);
        test_support::focus_without_pressing(cx, "voice-discard");
        click(cx, "approval-a-answer-tunnel-and-open");
        settle(cx);
        assert!(cx.update(|w, cx| crate::layers::above_approval_region_open(w, cx)));
        cx.dispatch_action(crate::actions::Quit);
        settle(cx);
        push(helm, &[], &["a"]);
        settle(cx);
        assert!(!cx.update(|w, cx| crate::layers::above_approval_region_open(w, cx)));
        assert!(test_support::drawn(cx, "prompt-cancel"));
        click(cx, "prompt-cancel");
        settle(cx);
        assert!(!test_support::any_open(cx));
    }

    /// Add host sits below cards, unlike the raised tunnel warning. Quit must
    /// inherit the approval's return policy even after the request disappears.
    /// The caller leaves a draft to make Quit ask before closing.
    fn expire_add_under_quit(cx: &mut VisualTestContext, helm: &mut FakeHelm) {
        use crate::approvals::region_tests::{host_add, push};
        cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
        push(helm, &[host_add("add", "Build", "ops@new.example")], &[]);
        settle(cx);
        advance(cx, crate::approvals::answers::ARM_DELAY);
        test_support::focus_without_pressing(cx, "voice-discard");
        click(cx, "approval-add-answer-allow");
        settle(cx);
        assert!(test_support::drawn(cx, "add-host-cancel"));
        cx.dispatch_action(crate::actions::Quit);
        settle(cx);
        assert!(test_support::drawn(cx, "prompt-cancel"));
        push(helm, &[], &["add"]);
        settle(cx);
        assert!(!test_support::drawn(cx, "add-host-cancel"));
        assert!(test_support::drawn(cx, "prompt-cancel"));
        click(cx, "prompt-cancel");
        settle(cx);
        assert!(!test_support::any_open(cx));
        advance(cx, Duration::from_millis(600));
    }

    /// The same return in chat has two ways to lose work. Enter must neither
    /// discard the recording nor send the draft through the ordinary home.
    #[gpui::test]
    fn quit_outlives_agent_add_over_chat_discard(cx: &mut TestAppContext) {
        let (cx, view, mic, mut agent, mut helm, _transfers) = live_chat(cx);
        cx.simulate_resize(gpui::size(px(1600.), px(1000.)));
        let main = cx.update(|window, _| window.window_handle());
        cx.cx
            .update(|cx| crate::desktop::quit_when_closed(main, cx));
        cx.simulate_input("unfinished");
        settle(cx);
        assert_eq!(
            view.read_with(cx, |v, cx| v.draft(cx)).as_deref(),
            Some("unfinished")
        );
        interrupt_chat_mic(cx, &mic);
        expire_add_under_quit(cx, &mut helm);
        assert_eq!(
            test_support::focused_id(cx).as_deref(),
            Some(crate::direct_agent::view::TRANSCRIPT_STOP_ID)
        );
        keys(cx, "enter");
        settle(cx);
        assert!(agent.received().is_empty());
        assert_eq!(
            view.read_with(cx, |v, cx| v.draft(cx)).as_deref(),
            Some("unfinished")
        );
        assert!(test_support::drawn(cx, "voice-discard"));
    }

    /// A banner restyles its actions. Discard must still be unsafe for a card return there
    /// and on the original bar. Continue, by contrast, should keep its place (R-XY93X).
    #[gpui::test]
    fn a_card_skips_discard_on_the_recording_bar_and_notice(cx: &mut TestAppContext) {
        use crate::approvals::region_tests::{push, stop};
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet.cx.simulate_resize(gpui::size(px(1600.), px(1000.)));
        let folder = save_recordings(fleet.cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        let id = kept(&mut fleet).unwrap().id;
        push(&mut fleet.helm, &[stop("r", "box")], &[]);
        settle(fleet.cx);

        let visit = |cx: &mut VisualTestContext, button: &str| {
            test_support::focus_without_pressing(cx, button);
            keys(cx, crate::actions::FOCUS_APPROVAL_CHORD);
            assert!(test_support::focus_in(cx, "approval-r-from-copy"));
        };
        visit(fleet.cx, "voice-continue");
        keys(fleet.cx, "escape");
        assert!(test_support::focus_in(fleet.cx, "voice-continue"));
        visit(fleet.cx, "voice-discard");
        // A terminal needs even the key that arrives before deferred focus
        // recovery. Settling between Escape and Enter would hide a lost key.
        fleet.cx.update(|window, cx| {
            use crate::direct_agent::tests::keyboard_event;
            let escape = gpui::Keystroke::parse("escape").unwrap();
            window.dispatch_event(
                gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                    native_key: None,
                    keystroke: escape.clone(),
                    is_held: false,
                    prefer_character_input: false,
                }),
                cx,
            );
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
                    native_key: None,
                    keystroke: escape,
                }),
                cx,
            );
            window.dispatch_event(keyboard_event("enter", false), cx);
        });
        test_support::release(fleet.cx, "enter");
        settle(fleet.cx);
        assert!(terminal_focused(fleet.cx));
        assert!(matches!(
            fleet.input(0).as_slice(),
            [(GridInput::Key { key, .. }, true)] if key == "Enter"
        ));
        assert_eq!(kept(&mut fleet).unwrap().id, id);

        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        fleet.go_live(1);
        visit(fleet.cx, &format!("voice-notice-discard-{id}"));
        push(&mut fleet.helm, &[], &["r"]);
        settle(fleet.cx);
        assert!(terminal_focused(fleet.cx));
        assert_eq!(saved_audio(&folder, id), [1, 0, 2, 0]);
        press_notice(fleet.cx, "discard");
        assert!(fleet.cx.update(|_, cx| recordings::waiting(cx).is_empty()));
        assert!(transfers.take().is_empty());
    }

    /// Both kinds of notice can slide another recording under the pointer. Discard acts at once on either,
    /// and Send on a deleted session's notice must move only the first recording to the open session.
    #[gpui::test]
    fn voice_double_click_on_a_notice_spares_the_next_recording(cx: &mut TestAppContext) {
        let (mut fleet, _mic, mut transfers) = live(cx);
        fleet.cx.simulate_resize(gpui::size(px(1600.), px(1000.)));
        let ids = queued_recordings::<4>(fleet.cx);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        fleet.go_live(1);
        let waiting = |cx: &mut VisualTestContext| {
            cx.update(|_, cx| {
                recordings::waiting(cx)
                    .into_iter()
                    .map(|r| r.id)
                    .collect::<Vec<_>>()
            })
        };
        assert_eq!(waiting(fleet.cx), ids);
        let double_click =
            |cx: &mut VisualTestContext, action: &str, left: &[recordings::RecordingId]| {
                let at = notice_button(cx, action);
                press_notice(cx, action);
                assert_eq!(waiting(cx), left);
                assert_eq!(notice_button(cx, action), at);
                test_support::click_again(cx, at);
                assert_eq!(waiting(cx), left);
            };
        assert_eq!(
            notice_buttons(fleet.cx),
            ["open", "discard", "dismiss"].repeat(4)
        );
        double_click(fleet.cx, "discard", &ids[1..]);

        fleet.helm.push(change(
            listing_meta(&["b"], 1, false),
            &[session("b").title("docs cleanup").tabs(1)],
            &["a"],
        ));
        settle(fleet.cx);
        assert_eq!(notice_buttons(fleet.cx), ["send", "discard"].repeat(3));
        double_click(fleet.cx, "discard", &ids[2..]);
        double_click(fleet.cx, "send", &ids[3..]);
        assert_eq!(one_upload(&mut transfers).0, "b");
    }

    /// Send hides the pill before the microphone has closed. The next recording is already on the
    /// bar then, so even a failure before the upload starts must leave its Discard button alone.
    #[gpui::test]
    fn voice_a_failed_close_after_continue_leaves_the_next_recording_on_screen(
        cx: &mut TestAppContext,
    ) {
        let (mut fleet, mic, mut transfers) = live(cx);
        let [first, second] = queued_recordings::<2>(fleet.cx);
        assert_eq!(kept(&mut fleet).unwrap().id, first);
        click(fleet.cx, "voice-continue");
        ready(&mut fleet, &mic, 0);
        click(fleet.cx, "voice-send");
        settle(fleet.cx);
        assert_draining(&mut fleet, &mic, 0, &mut transfers);
        assert_eq!(kept(&mut fleet).unwrap().id, second);
        assert!(test_support::label(fleet.cx, "voice-kept-status").is_some());
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Failed("Unplugged.".into()))
            .unwrap();
        settle(fleet.cx);
        let shown = kept(&mut fleet).unwrap();
        assert_eq!((shown.id, shown.count), (second, 2));
        click(fleet.cx, "voice-discard");
        settle(fleet.cx);
        assert_kept(&mut fleet, "Unplugged.");
        assert_eq!(kept(&mut fleet).unwrap().id, first);
    }

    /// The next recording's bar draws the same buttons in the same place. If the first recording
    /// goes away while Discard is held down, the release must not throw away a recording the user
    /// never pressed on (R-G9KB0).
    #[gpui::test]
    fn voice_a_press_on_one_recordings_bar_spares_the_next(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(false, cx));
        lose_the_microphone(&mut fleet, &mic, 0);
        lose_the_microphone(&mut fleet, &mic, 1);
        let first = kept(&mut fleet).unwrap().id;
        let at = test_support::center(fleet.cx, "voice-discard");
        let (left, none) = (gpui::MouseButton::Left, gpui::Modifiers::none());
        fleet.cx.simulate_mouse_down(at, left, none);
        fleet.cx.update(|_, cx| recordings::take(first, cx));
        settle(fleet.cx);
        let second = kept(&mut fleet).unwrap();
        assert_eq!(
            test_support::center(fleet.cx, "voice-discard"),
            at,
            "the premise: the pointer is on the next recording's Discard"
        );
        fleet.cx.simulate_mouse_up(at, left, none);
        settle(fleet.cx);
        assert_eq!(kept(&mut fleet), Some(second));
        // A whole press on it still works.
        fleet.cx.simulate_click(at, none);
        settle(fleet.cx);
        assert_eq!(kept(&mut fleet), None);
    }

    /// A fresh dictation silences the old stop reason. Cancelling a continuation stops the kept
    /// recording itself again, so a screen reader needs that reason even if the words haven't changed.
    #[gpui::test]
    fn voice_cancel_announces_the_restored_reason(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(false, cx));
        lose_the_microphone(&mut fleet, &mic, 0);
        test_support::advance(fleet.cx, Duration::from_secs(1));
        listen(&mut fleet, &mic, 1);
        fleet.cx.update(|_, cx| controller::cancel(cx));
        settle(fleet.cx);
        assert_kept(&mut fleet, "Unplugged.");
        assert_eq!(test_support::announced(fleet.cx, "voice-kept-reason"), None);

        click(fleet.cx, "voice-continue");
        settle(fleet.cx);
        click(fleet.cx, "voice-cancel");
        settle(fleet.cx);
        assert_eq!(
            test_support::announced(fleet.cx, "voice-kept-reason"),
            Some(("Unplugged.".to_owned(), Live::Polite))
        );
    }

    /// Dictating again while a recording waits starts a second one. Neither
    /// may end up in the other, and the older one is dealt with first. The new
    /// recording's pill takes the bar's place, so a notice stands in for it.
    /// When the bar comes back, a screen reader is not told the old reason a
    /// second time, which would sound like the new recording's (R-EF4P7).
    #[gpui::test]
    fn voice_new_dictation_leaves_a_kept_recording_alone(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(false, cx));
        lose_the_microphone(&mut fleet, &mic, 0);
        let first = kept(&mut fleet).unwrap().id;
        test_support::advance(fleet.cx, Duration::from_secs(1));
        assert_eq!(kept_notices(fleet.cx), [""; 0]);
        listen(&mut fleet, &mic, 1);
        assert_eq!(kept_notices(fleet.cx).len(), 1);
        // Its session is already open, so there is nothing to open.
        assert_eq!(notice_buttons(fleet.cx), ["discard", "dismiss"]);
        fleet.cx.update(|_, cx| controller::cancel(cx));
        settle(fleet.cx);
        assert_eq!(kept_notices(fleet.cx), [""; 0]);
        assert_kept(&mut fleet, "Unplugged.");
        assert_eq!(test_support::announced(fleet.cx, "voice-kept-reason"), None);
        lose_the_microphone(&mut fleet, &mic, 2);
        assert_eq!(kept_notices(fleet.cx), [""; 0]);
        assert_eq!(mic.starts.borrow()[2].remaining, MAX_SAMPLES);
        let words = test_support::label(fleet.cx, "voice-kept-status").unwrap();
        assert!(words.contains("1 of 2 recordings"), "{words}");
        assert_eq!(kept(&mut fleet).unwrap().id, first);
        click(fleet.cx, "voice-discard");
        settle(fleet.cx);
        let second = kept(&mut fleet).unwrap();
        assert_eq!(second.count, 1);
        assert_ne!(second.id, first);
        assert!(transfers.take().is_empty());
    }

    /// Without a live agent there is nobody to send to and no point in
    /// recording more. Say what to do instead, and keep Discard working. The
    /// recording itself outlasts the outage.
    #[gpui::test]
    fn voice_kept_buttons_wait_for_the_connection(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        fleet.opened.borrow_mut()[0]
            .0
            .detach(Some(DetachCode::Other), "connection lost");
        settle(fleet.cx);
        assert!(fleet.reconnecting());
        for id in ["voice-kept-send", "voice-continue", "voice-kept-input"] {
            click(fleet.cx, id);
        }
        settle(fleet.cx);
        assert!(transfers.take().is_empty());
        assert_eq!(mic.starts.borrow().len(), 1);
        assert!(
            !fleet
                .cx
                .update(|window, cx| crate::layers::focus_layer_open(window, cx))
        );
        assert_kept(&mut fleet, "Unplugged.");
        click(fleet.cx, "voice-discard");
        settle(fleet.cx);
        assert_eq!(kept(&mut fleet), None);
    }

    /// The bar replaces both recordings' notices. A saved first recording must leave the second one's quit
    /// warning visible and readable. Once the first is discarded, the warning belongs to the one shown.
    #[gpui::test]
    fn voice_a_saved_recording_warns_about_an_unsaved_one(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        let folder = save_recordings(fleet.cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        assert_eq!(saved_files(&folder), 2);
        let first = kept(&mut fleet).unwrap();
        assert!(first.saved);

        // Block writes to the second recording, then restore the folder so Discard can delete the first.
        let path = folder.path().join("voice-recordings");
        let parked = folder.path().join("saved");
        std::fs::rename(&path, &parked).unwrap();
        std::fs::write(&path, "").unwrap();
        test_support::advance(fleet.cx, Duration::from_secs(1));
        lose_the_microphone(&mut fleet, &mic, 1);
        assert_eq!(kept(&mut fleet).unwrap().id, first.id);
        let words = test_support::label(fleet.cx, "voice-kept-status").unwrap();
        assert!(words.contains("1 of 2 recordings"), "{words}");
        assert!(test_support::drawn(fleet.cx, "voice-kept-others"));
        assert!(words.contains("Saved on this computer"), "{words}");
        assert!(
            words.contains("Another recording isn't saved. It will be lost if Farhelm quits."),
            "{words}"
        );
        std::fs::remove_file(&path).unwrap();
        std::fs::rename(&parked, &path).unwrap();
        click(fleet.cx, "voice-discard");
        settle(fleet.cx);
        let words = test_support::label(fleet.cx, "voice-kept-status").unwrap();
        assert!(
            words.contains("Not saved: it will be lost if Farhelm quits"),
            "{words}"
        );
        assert!(!words.contains("Another recording"), "{words}");
        assert!(!test_support::drawn(fleet.cx, "voice-kept-others"));
    }

    /// A failed append leaves the entire recording available in memory. Even when saving works again by the
    /// time we switch sessions, only the earlier part will survive a restart. Warn once about each risk, on
    /// the side of the restart where it applies, without announcing readiness again.
    #[gpui::test]
    fn voice_a_failed_append_warns_now_and_after_recovery(cx: &mut TestAppContext) {
        let (mut fleet, mic, _transfers) = live(cx);
        let folder = save_recordings(fleet.cx);
        let path = folder.path().join("voice-recordings");
        let parked = folder.path().join("saved");
        listen(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![1]);
        assert_eq!(saved_files(&folder), 2);
        assert_eq!(test_support::announced(fleet.cx, "voice-not-saved"), None);
        let ready = test_support::accessible_node(fleet.cx, "voice-readiness").unwrap();
        // A regular file in place of the directory blocks the next append even for a privileged test runner.
        std::fs::rename(&path, &parked).unwrap();
        std::fs::write(&path, "").unwrap();
        say(&mut fleet, &mic, 0, vec![2]);
        let warning = Some((
            "Not saved. Quitting loses this recording.".to_owned(),
            Live::Polite,
        ));
        assert_eq!(
            test_support::announced(fleet.cx, "voice-not-saved"),
            warning
        );
        let warned = test_support::accessible_node(fleet.cx, "voice-not-saved").unwrap();
        assert!(
            frame(fleet.cx)
                .iter()
                .any(|node| node.element_id.as_deref() == Some("voice-not-saved")
                    && node.role == Some(gpui::Role::Status)
                    && !node.visible_bounds.is_empty())
        );
        std::fs::remove_file(&path).unwrap();
        std::fs::rename(&parked, &path).unwrap();
        say(&mut fleet, &mic, 0, vec![3]);
        assert_eq!(
            test_support::announced(fleet.cx, "voice-not-saved"),
            warning
        );
        assert_eq!(
            test_support::accessible_node(fleet.cx, "voice-not-saved"),
            Some(warned)
        );
        assert_eq!(
            test_support::announced(fleet.cx, "voice-readiness"),
            Some(("Listening — speak now".into(), Live::Polite))
        );
        assert_eq!(
            test_support::accessible_node(fleet.cx, "voice-readiness"),
            Some(ready)
        );

        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        fleet.go_live(1);
        let notices = kept_notices(fleet.cx);
        assert_eq!(notices.len(), 1);
        assert!(notices[0].contains("not saved") && !notices[0].contains("missing"));
        let kept_now = kept(&mut fleet).unwrap();
        assert_eq!(kept_now.reason, Some(Stopped::Switched));
        assert!(!kept_now.saved && !kept_now.incomplete);
        assert_eq!(
            fleet
                .cx
                .update(|_, cx| recordings::recorded(kept_now.id, cx)),
            3
        );

        // Read back through a fresh holder. The ordinary stop was saved, but no later samples may bridge the gap.
        fleet.cx.update(|_, cx| {
            recordings::install(cx);
            recordings::open(path, cx);
        });
        settle(fleet.cx);
        let recovered = kept(&mut fleet).unwrap();
        assert_eq!(recovered.id, kept_now.id);
        assert_eq!(
            fleet
                .cx
                .update(|_, cx| recordings::recorded(recovered.id, cx)),
            1
        );
        assert!(recovered.saved && recovered.incomplete);
        click(fleet.cx, "session-row-a");
        settle(fleet.cx);
        fleet.go_live(2);
        let reason =
            "Recording stopped when you switched away. Part of the recording may be missing.";
        assert_kept(&mut fleet, reason);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        assert!(kept_notices(fleet.cx)[0].ends_with(reason));
    }

    /// A quit or crash ends the app without a word to the recording, so what a
    /// start finds is a description that still says "recording". Offer it, send
    /// nothing, and don't mistake a choice of microphone for wanting to go on.
    #[gpui::test]
    fn voice_start_offers_what_a_crash_cut_off(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(false, cx));
        let folder = save_recordings(fleet.cx);
        listen(&mut fleet, &mic, 0);
        mic.starts.borrow()[0]
            .events
            .try_send(VoiceEvent::Samples(vec![5, 6]))
            .unwrap();
        settle(fleet.cx);
        // A second holder reads what the first one wrote, as the next launch would.
        fleet.cx.update(|_, cx| {
            recordings::install(cx);
            recordings::open(folder.path().join("voice-recordings"), cx);
            controller::cancel(cx);
        });
        settle(fleet.cx);
        assert_kept(
            &mut fleet,
            "Farhelm closed while you were recording, so the end may be missing.",
        );
        // No microphone problem stopped it, so a choice only sets the input.
        assert_eq!(
            hover_help(fleet.cx, "voice-kept-input").as_deref(),
            Some("Choose microphone")
        );
        fleet.cx.update(|_, cx| choose_input(None, cx));
        settle(fleet.cx);
        assert_eq!(mic.starts.borrow().len(), 1);
        assert!(transfers.take().is_empty());
        click(fleet.cx, "voice-kept-send");
        settle(fleet.cx);
        assert_eq!(
            one_upload(&mut transfers),
            ("a".to_owned(), voice::wav(&[5, 6]))
        );
    }

    /// One sample saved before a crash. Hand the folder to the app only once the test has established
    /// which recording, if any, is on screen when the background read finishes.
    fn crashed_recording() -> tempfile::TempDir {
        use farhelm_common::files::{RealFs, overwrite_private_file_sync};

        let folder = tempfile::tempdir().unwrap();
        let name = "00000000-0000-0000-0000-000000000001";
        let description =
            r#"{"version":1,"session":"a","title":"","preamble":"","started_at":1,"stopped":null}"#;
        for (kind, bytes) in [("json", description.as_bytes()), ("pcm", &[5, 0])] {
            let path = folder.path().join(format!("{name}.{kind}"));
            overwrite_private_file_sync(&path, bytes, &RealFs).unwrap();
        }
        folder
    }

    /// An older recording discovered at startup must wait behind one already shown. Otherwise the
    /// user could discard the recovered audio without ever seeing the warning about the crash.
    #[gpui::test]
    fn voice_a_late_read_leaves_the_recording_on_screen(cx: &mut TestAppContext) {
        let folder = crashed_recording();
        let (mut fleet, mic, _transfers) = live(cx);
        lose_the_microphone(&mut fleet, &mic, 0);
        let first = kept(&mut fleet).unwrap().id;
        fleet
            .cx
            .update(|_, cx| recordings::open(folder.path().to_owned(), cx));
        settle(fleet.cx);
        assert_kept(&mut fleet, "Unplugged.");
        assert_eq!(kept(&mut fleet).unwrap().id, first);
        let words = test_support::label(fleet.cx, "voice-kept-status").unwrap();
        assert!(words.contains("1 of 2 recordings"), "{words}");
        click(fleet.cx, "voice-discard");
        settle(fleet.cx);
        assert_kept(
            &mut fleet,
            "Farhelm closed while you were recording, so the end may be missing.",
        );
    }

    /// The files are read in the background, usually after the window has drawn
    /// its first frame. The bar has to appear by itself then, and a later continuation and ordinary stop
    /// can change the reason but can't fill in what the crash may have lost.
    #[gpui::test]
    fn voice_a_late_read_puts_the_bar_on_screen(cx: &mut TestAppContext) {
        let folder = crashed_recording();
        let (mut fleet, mic, _transfers) = live(cx);
        assert!(test_support::label(fleet.cx, "voice-kept-status").is_none());
        fleet
            .cx
            .update(|_, cx| recordings::open(folder.path().to_owned(), cx));
        settle(fleet.cx);
        assert_kept(
            &mut fleet,
            "Farhelm closed while you were recording, so the end may be missing.",
        );
        click(fleet.cx, "voice-continue");
        ready(&mut fleet, &mic, 0);
        say(&mut fleet, &mic, 0, vec![6]);
        click(fleet.cx, "session-row-b");
        settle(fleet.cx);
        fleet.go_live(1);
        let reason =
            "Recording stopped when you switched away. Part of the recording may be missing.";
        assert!(kept_notices(fleet.cx)[0].ends_with(reason));
        click(fleet.cx, "session-row-a");
        settle(fleet.cx);
        fleet.go_live(2);
        assert_kept(&mut fleet, reason);
    }

    /// Leave audio on the chat bar through the same interruption as a real unplug.
    pub(super) fn interrupt_chat_recording(cx: &mut VisualTestContext) {
        let mic = Rc::new(Mic::default());
        cx.update(|_, cx| voice::install(mic.clone(), cx));
        interrupt_chat_mic(cx, &mic);
    }

    /// Keep the original input device when a test already has a live chat fixture.
    fn interrupt_chat_mic(cx: &mut VisualTestContext, mic: &Mic) {
        assert!(cx.update(controller::press));
        cx.update(controller::release);
        for event in [
            VoiceEvent::Ready,
            VoiceEvent::Samples(vec![1, 2]),
            VoiceEvent::Failed("Unplugged.".into()),
        ] {
            mic.starts.borrow()[0].events.try_send(event).unwrap();
        }
        settle(cx);
        let words = test_support::label(cx, "voice-kept-status").unwrap();
        assert!(words.starts_with("Unplugged."), "{words}");
    }

    /// In the chat view a kept recording goes through the same Send as anywhere
    /// else. It becomes an attachment of the prompt with the audio intact.
    #[gpui::test]
    fn voice_kept_recording_sends_from_the_chat_view(cx: &mut TestAppContext) {
        let (cx, _view, mic, _agent, _helm, mut transfers) = live_chat(cx);
        interrupt_chat_mic(cx, &mic);
        assert!(transfers.take().is_empty());
        click(cx, "voice-kept-send");
        settle(cx);
        let [
            FakeTransfer::Upload {
                source: UploadSource::Bytes(bytes),
                answer,
                ..
            },
        ]: [FakeTransfer; 1] = transfers.take().try_into().unwrap()
        else {
            panic!("expected a recording upload");
        };
        assert_eq!(bytes, voice::wav(&[1, 2]));
        answer.answer(Ok("/srv/voice.wav".into()));
        settle(cx);
        assert!(test_support::label(cx, "voice-kept-status").is_none());
    }

    /// Tap to record and wait until the pill says Listening. `index` is the new stream's.
    fn listen(fleet: &mut Fleet<'_>, mic: &Mic, index: usize) {
        assert!(terminal_focused(fleet.cx));
        assert!(fleet.cx.update(controller::press));
        fleet.cx.update(controller::release);
        ready(fleet, mic, index);
    }

    /// A busy GUI can stop the microphone before its task sees even the first buffer.
    /// Queue and stop in the same update so only the ending itself can save the audio.
    #[gpui::test]
    fn voice_interruption_collects_queued_audio(cx: &mut TestAppContext) {
        use VoiceEvent::{Failed, Finished, Samples};
        let (mut fleet, mic, mut transfers) = live(cx);
        let switch = |cx: &mut gpui::App| controller::interrupt(Stopped::Switched, cx);
        let mut stop = |end: fn(&mut gpui::App), last: Option<VoiceEvent>| {
            listen(&mut fleet, &mic, 0);
            let sender = mic.starts.borrow_mut().pop().unwrap().events;
            fleet.cx.update(|window, cx| {
                sender.try_send(Samples(vec![2])).unwrap();
                if let Some(event) = last {
                    controller::send(window, cx);
                    sender.try_send(event).unwrap();
                    drop(sender); // Only Finished makes a closed stream a successful one.
                }
                end(cx);
            });
            settle(fleet.cx);
            let id = kept(&mut fleet).filter(|take| take.reason.is_some())?.id;
            Some(fleet.cx.update(|_, cx| recordings::take(id, cx).unwrap().0))
        };
        assert_eq!(stop(switch, None).unwrap(), [2]);
        assert_eq!(stop(controller::cancel, None), None);
        assert_eq!(stop(switch, Some(Failed("Lost".into()))).unwrap(), [2]);
        assert_eq!(stop(switch, Some(Samples(vec![3]))).unwrap(), [2, 3]);
        let last = Finished {
            samples: vec![3],
            capped: false,
        };
        assert_eq!(stop(switch, Some(last)), None);
        assert_eq!(one_upload(&mut transfers).1, voice::wav(&[2, 3]));
    }

    fn ready(fleet: &mut Fleet<'_>, mic: &Mic, index: usize) {
        mic.starts.borrow()[index]
            .events
            .try_send(VoiceEvent::Ready)
            .unwrap();
        settle(fleet.cx);
        assert!(fleet.cx.update(|_, cx| matches!(
            controller::status(cx).unwrap().phase,
            controller::Phase::Listening { .. }
        )));
    }

    /// Check that Send took effect and that the recorder still owes the last buffer. Without this a
    /// test could type after the upload had already started and pass on the old guard.
    fn assert_draining(
        fleet: &mut Fleet<'_>,
        mic: &Mic,
        index: usize,
        transfers: &mut FakeTransfers,
    ) {
        assert!(mic.starts.borrow()[index].stopped.get());
        assert!(!mic.starts.borrow()[index].events.is_closed());
        assert!(fleet.cx.update(|_, cx| controller::status(cx).is_none()));
        assert!(transfers.take().is_empty());
    }

    /// Deliver the last buffer and return the upload it starts, still unanswered.
    fn hand_off(
        fleet: &mut Fleet<'_>,
        mic: &Mic,
        index: usize,
        capped: bool,
        transfers: &mut FakeTransfers,
    ) -> FakeAnswer<String> {
        mic.starts.borrow()[index]
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![17],
                capped,
            })
            .unwrap();
        settle(fleet.cx);
        let [FakeTransfer::Upload { answer, .. }]: [FakeTransfer; 1] =
            transfers.take().try_into().unwrap()
        else {
            panic!("expected a recording upload");
        };
        answer
    }

    /// Finish the upload and check what the program receives. The prompt always arrives. `submitted`
    /// says whether Enter follows it. `case` names the round in a test that runs several.
    #[track_caller]
    fn assert_delivery(
        fleet: &mut Fleet<'_>,
        answer: FakeAnswer<String>,
        submitted: bool,
        case: &str,
    ) {
        answer.answer(Ok("/state/voice.wav".into()));
        settle(fleet.cx);
        let mut expected = vec![(
            GridInput::Paste {
                data: format!(
                    "{} /state/voice.wav ",
                    farhelm_proto::voice::DEFAULT_VOICE_PREAMBLE
                ),
                last: true,
            },
            true,
        )];
        if submitted {
            expected.push((GridInput::Text { data: "\r".into() }, true));
        }
        assert_eq!(fleet.input(0), expected, "{case}");
    }

    /// Start a second recording while the first upload still owes the terminal
    /// a paste. Typing after Send makes the first prompt wait for Enter.
    fn late_prompt(
        fleet: &mut Fleet<'_>,
        mic: &Mic,
        transfers: &mut FakeTransfers,
    ) -> FakeAnswer<String> {
        listen(fleet, mic, 0);
        click(fleet.cx, "voice-send");
        keys(fleet.cx, "x");
        assert_eq!(fleet.input(0), [letter("x", 88)]);
        hand_off(fleet, mic, 0, false, transfers)
    }

    /// Cancelling a second recording reveals the prior paste. Choosing a
    /// microphone leaves that note up until the user types in the terminal.
    #[gpui::test]
    fn voice_late_prompt_survives_capture(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        let answer = late_prompt(&mut fleet, &mic, &mut transfers);
        hands_free_opening(&mut fleet);
        assert_delivery(&mut fleet, answer, false, "second recording");
        assert!(test_support::label(fleet.cx, "voice-dismiss").is_none());
        click(fleet.cx, "voice-cancel");
        assert_eq!(
            test_support::announced(fleet.cx, "voice-readiness"),
            Some((
                "Dictated prompt added, not sent. Press Enter to send it.".into(),
                Live::Polite
            ))
        );
        fleet
            .cx
            .update(|_, cx| controller::switch(Some("usb".into()), None, cx));
        settle(fleet.cx);
        assert!(test_support::label(fleet.cx, "voice-dismiss").is_some());
        keys(fleet.cx, "y");
        assert!(fleet.cx.update(|_, cx| controller::status(cx).is_none()));
    }

    /// The kept recording needs a window notice while the earlier prompt
    /// owns the pill. Dismiss must return the bar with the same audio.
    #[gpui::test]
    fn voice_late_prompt_survives_blur(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        let answer = late_prompt(&mut fleet, &mic, &mut transfers);
        assert!(fleet.cx.update(controller::press));
        ready(&mut fleet, &mic, 1);
        assert_delivery(&mut fleet, answer, false, "held");
        // A late paste must leave the new stream's callbacks live. Only
        // audio arriving after the paste can prove this.
        say(&mut fleet, &mic, 1, vec![5]);
        fleet.cx.deactivate_window();
        settle(fleet.cx);
        assert!(test_support::label(fleet.cx, "voice-dismiss").is_some());
        assert_eq!(kept_notices(fleet.cx).len(), 1);
        fleet.cx.update(|window, _| window.activate_window());
        settle(fleet.cx);
        click(fleet.cx, "voice-dismiss");
        assert!(test_support::label(fleet.cx, "voice-kept-status").is_some());
        assert!(kept_notices(fleet.cx).is_empty());
    }

    /// The deadline belongs to the empty recording alone. A subsequent
    /// press retires the prior paste even if the new recording is cancelled.
    #[gpui::test]
    fn voice_late_prompt_outlasts_no_audio(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        let answer = late_prompt(&mut fleet, &mic, &mut transfers);
        hands_free_opening(&mut fleet);
        assert_delivery(&mut fleet, answer, false, "empty");
        assert!(fleet.cx.update(controller::press));
        fleet.cx.update(controller::release);
        assert!(mic.starts.borrow()[1].stopped.get());
        mic.starts.borrow()[1]
            .events
            .try_send(VoiceEvent::Finished {
                samples: vec![],
                capped: false,
            })
            .unwrap();
        settle(fleet.cx);
        let current = fleet.cx.update(|_, cx| controller::status(cx).unwrap());
        assert!(
            matches!(current.phase, controller::Phase::Error(reason) if reason.contains("No audio"))
        );
        assert_eq!(
            test_support::announced(fleet.cx, "voice-readiness"),
            Some((
                "No audio recorded. Wait for Listening before speaking.".into(),
                Live::Polite
            ))
        );
        advance(fleet.cx, Duration::from_secs(8));
        assert!(test_support::label(fleet.cx, "voice-dismiss").is_some());
        hands_free_opening(&mut fleet);
        click(fleet.cx, "voice-cancel");
        assert!(fleet.cx.update(|_, cx| controller::status(cx).is_none()));
    }

    /// An upload must leave the error up until dismissed. Only macOS
    /// offers the picker, so only there can we check the open menu too.
    #[gpui::test]
    fn voice_late_prompt_waits_for_the_picker(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        let answer = late_prompt(&mut fleet, &mic, &mut transfers);
        hands_free_opening(&mut fleet);
        mic.starts.borrow()[1]
            .events
            .try_send(VoiceEvent::Failed("Disconnected.".into()))
            .unwrap();
        settle(fleet.cx);
        if cfg!(target_os = "macos") {
            click(fleet.cx, "voice-input");
        }
        assert_delivery(&mut fleet, answer, false, "picker");
        if cfg!(target_os = "macos") {
            assert!(test_support::label(fleet.cx, "voice-device-usb").is_some());
            keys(fleet.cx, "escape");
        }
        assert_eq!(
            test_support::label(fleet.cx, "voice-readiness").as_deref(),
            Some("Disconnected.")
        );
        click(fleet.cx, "voice-dismiss");
        assert!(
            test_support::label(fleet.cx, "voice-readiness")
                .unwrap()
                .contains("Press Enter")
        );
        open_shell(&mut fleet);
        assert!(fleet.cx.update(|_, cx| controller::status(cx).is_none()));
    }

    /// Input counts even while the user cannot see the paste confirmation.
    /// Cancelling the take must not resurrect obsolete advice.
    #[gpui::test]
    fn voice_input_retires_a_hidden_note(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        let answer = late_prompt(&mut fleet, &mic, &mut transfers);
        hands_free_opening(&mut fleet);
        assert_delivery(&mut fleet, answer, false, "hidden");
        keys(fleet.cx, "y");
        click(fleet.cx, "voice-cancel");
        assert!(fleet.cx.update(|_, cx| controller::status(cx).is_none()));
    }

    /// The paste belongs to one visit to a running terminal. Check that
    /// its advice is visible before exercising each way that visit can end.
    fn leave_pasted_prompt(cx: &mut TestAppContext, leave: impl FnOnce(&mut Fleet<'_>)) {
        let (mut fleet, mic, mut transfers) = live(cx);
        let answer = late_prompt(&mut fleet, &mic, &mut transfers);
        assert_delivery(&mut fleet, answer, false, "leaving");
        assert!(test_support::label(fleet.cx, "voice-dismiss").is_some());
        leave(&mut fleet);
        settle(fleet.cx);
        assert!(fleet.cx.update(|_, cx| controller::status(cx).is_none()));
    }

    /// A parked terminal stays attached, but the next session owns the pill.
    #[gpui::test]
    fn voice_switch_retires_paste(cx: &mut TestAppContext) {
        leave_pasted_prompt(cx, |fleet| click(fleet.cx, "session-row-b"));
    }

    /// The replacement connection may show a different prompt.
    #[gpui::test]
    fn voice_disconnect_retires_paste(cx: &mut TestAppContext) {
        leave_pasted_prompt(cx, |fleet| {
            fleet.opened.borrow_mut()[0]
                .0
                .detach(Some(DetachCode::Other), "connection lost");
        });
    }

    /// Enter can no longer submit anything to an exited agent.
    #[gpui::test]
    fn voice_exit_retires_paste(cx: &mut TestAppContext) {
        leave_pasted_prompt(cx, |fleet| {
            fleet.opened.borrow_mut()[0].0.output(ended_by_signal(15));
        });
    }

    /// The pill disappears at Send, so the user can go back to typing before the recorder delivers its
    /// last buffer. Enter would submit that text along with the prompt (R-D30DP). Releasing a hold,
    /// pressing the shortcut again and clicking Send must all start watching right away. The quiet
    /// round for each shows that Enter would have followed if not for the typing. Neither a repeated
    /// Send nor a last buffer that also reaches the ten-minute limit may start the watch over.
    #[gpui::test]
    fn voice_typing_while_the_last_audio_drains_suppresses_enter(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(false, cx));
        let mut index = 0;
        for trigger in ["release", "shortcut", "pill"] {
            for typed in [false, true] {
                if trigger == "release" {
                    fleet.cx.simulate_event(option(61, true));
                    advance(fleet.cx, Duration::from_millis(350));
                    ready(&mut fleet, &mic, index);
                    fleet.cx.simulate_event(option(61, false));
                } else {
                    listen(&mut fleet, &mic, index);
                    if trigger == "shortcut" {
                        fleet.cx.simulate_event(option(61, true));
                        fleet.cx.simulate_event(option(61, false));
                    } else {
                        click(fleet.cx, "voice-send");
                    }
                }
                settle(fleet.cx);
                assert_draining(&mut fleet, &mic, index, &mut transfers);
                assert!(terminal_focused(fleet.cx), "{trigger}");
                assert!(fleet.input(0).is_empty(), "{trigger}");
                if typed {
                    keys(fleet.cx, "x");
                    assert_eq!(fleet.input(0), [letter("x", 88)], "{trigger}");
                    fleet.cx.update(|window, cx| controller::send(window, cx));
                }
                let capped = typed && trigger == "pill";
                let answer = hand_off(&mut fleet, &mic, index, capped, &mut transfers);
                let case = format!("{trigger}, typed: {typed}");
                assert_delivery(&mut fleet, answer, !typed, &case);
                index += 1;
            }
        }
    }

    /// A dialog can take the keyboard and give it back before the last buffer arrives, leaving nothing
    /// to see once the upload starts. Cover one that opens after Send and one already open at Send
    /// (it appeared during the hold, since the shortcut won't start a recording behind a dialog).
    #[gpui::test]
    fn voice_dialog_while_the_last_audio_drains_suppresses_enter(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        for (index, open_at_send) in [false, true].into_iter().enumerate() {
            let start = test_support::handle(fleet.cx);
            let open = |fleet: &mut Fleet<'_>| {
                let (id, _, _) =
                    test_support::open_dialog(fleet.cx, vec![("inside", start.clone())], &start);
                assert!(test_support::is_open(fleet.cx, id));
                id
            };
            fleet.cx.simulate_event(option(61, true));
            advance(fleet.cx, Duration::from_millis(350));
            ready(&mut fleet, &mic, index);
            let early = open_at_send.then(|| open(&mut fleet));
            fleet.cx.simulate_event(option(61, false));
            settle(fleet.cx);
            assert_draining(&mut fleet, &mic, index, &mut transfers);
            let id = early.unwrap_or_else(|| open(&mut fleet));
            keys(fleet.cx, "escape");
            settle(fleet.cx);
            assert!(!test_support::is_open(fleet.cx, id));
            assert!(terminal_focused(fleet.cx));
            assert!(fleet.input(0).is_empty());
            let answer = hand_off(&mut fleet, &mic, index, false, &mut transfers);
            let case = format!("open at Send: {open_at_send}");
            assert_delivery(&mut fleet, answer, false, &case);
        }
    }

    /// An unfinished composition is input the user hasn't decided on. Giving it up sends nothing to the
    /// program and leaves no trace by the time the upload starts, so only a look at Send can see it.
    /// Send from the pill, since pressing the shortcut leaves the key to the input method.
    #[gpui::test]
    fn voice_composition_at_send_suppresses_enter(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        // As on macOS, clicking Send leaves focus and the composition in the terminal.
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(false, cx));
        listen(&mut fleet, &mic, 0);
        let terminal = fleet.cx.update(|_, cx| {
            let (_, set) = fleet.pane.read(cx).voice_set(cx).unwrap();
            set.read(cx).shown().unwrap().clone()
        });
        terminal.update(fleet.cx, |terminal, _| terminal.mark_text("に"));
        click(fleet.cx, "voice-send");
        settle(fleet.cx);
        assert_draining(&mut fleet, &mic, 0, &mut transfers);
        fleet.cx.update(|window, cx| {
            assert!(terminal.read(cx).is_composing(window));
        });
        terminal.update(fleet.cx, |terminal, _| terminal.mark_text(""));
        let answer = hand_off(&mut fleet, &mic, 0, false, &mut transfers);
        assert!(fleet.input(0).is_empty());
        assert_delivery(&mut fleet, answer, false, "composing at Send");
    }

    /// The user can also start composing after Send, while the recorder still owes its last buffer. If
    /// they give the text up during the upload, the look at Send came too early and the one at delivery
    /// comes too late. The handover for upload is the only check that can catch it (R-D30DP).
    #[gpui::test]
    fn voice_composition_at_the_handover_suppresses_enter(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        listen(&mut fleet, &mic, 0);
        fleet.cx.update(|window, cx| controller::send(window, cx));
        settle(fleet.cx);
        assert_draining(&mut fleet, &mic, 0, &mut transfers);
        let terminal = fleet.cx.update(|_, cx| {
            let (_, set) = fleet.pane.read(cx).voice_set(cx).unwrap();
            set.read(cx).shown().unwrap().clone()
        });
        fleet.cx.update(|window, cx| {
            assert!(!terminal.read(cx).is_composing(window));
        });
        terminal.update(fleet.cx, |terminal, _| terminal.mark_text("に"));
        let answer = hand_off(&mut fleet, &mic, 0, false, &mut transfers);
        fleet.cx.update(|window, cx| {
            assert!(terminal.read(cx).is_composing(window));
        });
        terminal.update(fleet.cx, |terminal, _| terminal.mark_text(""));
        assert!(fleet.input(0).is_empty());
        assert_delivery(&mut fleet, answer, false, "composing at the handover");
    }

    /// The user may keep typing after the limit. Only input after the later Send
    /// should hold back Enter, just as for any other kept recording.
    #[gpui::test]
    fn voice_cap_watches_for_input_from_the_later_send(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        for (index, typed) in [false, true].into_iter().enumerate() {
            listen(&mut fleet, &mic, index);
            reach_limit(&mut fleet, &mic, index);
            assert!(transfers.take().is_empty());
            keys(fleet.cx, "x");
            assert_eq!(fleet.input(0), [letter("x", 88)]);
            click(fleet.cx, "voice-kept-send");
            settle(fleet.cx);
            let [FakeTransfer::Upload { answer, .. }]: [FakeTransfer; 1] =
                transfers.take().try_into().unwrap()
            else {
                panic!("expected a recording upload after Send");
            };
            assert!(!mic.starts.borrow()[index].stopped.get());
            if typed {
                keys(fleet.cx, "x");
                assert_eq!(fleet.input(0), [letter("x", 88)]);
            }
            assert_delivery(&mut fleet, answer, !typed, &format!("typed: {typed}"));
        }
    }

    /// The microphone can fail after Send with earlier audio still worth keeping. The recording waits
    /// for the user, who may type before finishing it. Only what happens after the second Send counts,
    /// or that prompt could never submit itself.
    #[gpui::test]
    fn voice_retry_after_a_failed_send_watches_from_the_new_send(cx: &mut TestAppContext) {
        let (mut fleet, mic, mut transfers) = live(cx);
        switch_with_audio(&mut fleet, &mic);
        ready(&mut fleet, &mic, 1);
        fleet.cx.update(|window, cx| controller::send(window, cx));
        assert_draining(&mut fleet, &mic, 1, &mut transfers);
        mic.starts.borrow()[1]
            .events
            .try_send(VoiceEvent::Failed("Disconnected.".into()))
            .unwrap();
        settle(fleet.cx);
        assert_kept(&mut fleet, "Disconnected.");
        assert!(transfers.take().is_empty());
        keys(fleet.cx, "x");
        assert_eq!(fleet.input(0), [letter("x", 88)]);
        fleet.cx.update(|_, cx| choose_input(None, cx));
        ready(&mut fleet, &mic, 2);
        fleet.cx.update(|window, cx| controller::send(window, cx));
        assert_draining(&mut fleet, &mic, 2, &mut transfers);
        let answer = hand_off(&mut fleet, &mic, 2, false, &mut transfers);
        assert_delivery(&mut fleet, answer, true, "second Send");
    }
}

/// Recent visits keep a direct agent's live conversation. Use ordinary switches throughout so the pane
/// has to decide which owner to keep, including while a query for the new selection is still on its way.
mod recent {
    use super::*;
    use crate::actions::SESSION_LIST_FOCUS_CHORD as TOGGLE;
    use crate::direct_agent::{
        DirectAgentView,
        question::tests::{answer, choice, request, wrote},
        tests::{deliver, keyboard_event, questions::settled, snapshot},
        view::{
            ASK_GUARD, TRANSCRIPT_STOP_ID,
            question_dock::{DOCK_BODY_ID, DOCK_ID, DOCK_INPUT_ID},
        },
    };
    use crate::session_list::{
        selection,
        tests::{Fixture, acknowledge_commands},
    };
    use farhelm_helm_client::fake::terminal::{FakeDirectAgent, FakeDirectAgentRequest};
    use farhelm_helm_client::terminal::DirectAgentAttach;
    use farhelm_proto::direct_agent::{
        DirectAgentInput, DirectAgentOutput, QuestionAction, QuestionFieldKind, QuestionOutcome,
        QuestionRequest,
    };
    use gpui::WeakEntity;
    use serde_json::json;

    /// A row whose launch and current agent agree that its main surface is the conversation.
    fn direct(key: &'static str) -> Fixture {
        direct_as(key, "antigravity-acp")
    }

    /// Vary the stored launch while keeping the command and transcript identical. Neither can
    /// distinguish the agents for the prompt strip.
    fn direct_as(key: &'static str, agent: &'static str) -> Fixture {
        let row = session(key).agent_kind(agent);
        let mut launch = row.entry().value["launch"].take();
        launch["selection"]["harness"] = json!(agent);
        row.launch(launch)
    }

    /// Keep the helm's end of each stream, including the closed ones. Keeping a handle to the GUI's
    /// end would make a test of the pane's ownership pass even if the pane dropped the view.
    type Agents = Rc<RefCell<Vec<(FakeDirectAgent, DirectAgentAttach)>>>;

    /// Like open_main, with both kinds of stream installed before the startup selection can attach.
    fn conversations<'a>(cx: &'a mut TestAppContext, rows: &[Fixture]) -> (Fleet<'a>, Agents) {
        conversations_with_registry(cx, rows, None)
    }

    /// Stop needs an authoritative host in the opening snapshot. A later push to a
    /// collection missing at connection time would leave the button unavailable.
    fn conversations_with_registry<'a>(
        cx: &'a mut TestAppContext,
        rows: &[Fixture],
        hosts: Option<CollectionState>,
    ) -> (Fleet<'a>, Agents) {
        let (mut helm, connection) = started(cx);
        let opened = serve_terminals(&connection, cx);
        let agents = Agents::default();
        let record = agents.clone();
        cx.update(|cx| {
            connection.update(cx, |connection, _| {
                connection.serve_direct_agents(move |attach| {
                    let (fake, handle, events) = FakeDirectAgent::open(&attach);
                    record.borrow_mut().push((fake, attach));
                    (handle, events)
                });
            })
        });
        let order: Vec<_> = rows.iter().map(|row| row.key).collect();
        let mut snapshot = vec![listing(&order, rows), preferences(&order[..1], None)];
        snapshot.extend(hosts);
        helm.connect(snapshot);
        cx.run_until_parked();
        let (main, cx) = test_support::open_view(cx, MainView::new);
        let pane = cx.update(|_, cx| main.read(cx).session_pane().clone());
        let mut fleet = Fleet {
            cx,
            helm,
            pane,
            opened,
        };
        assert_eq!(fleet.selected().as_deref(), Some(order[0]));
        (fleet, agents)
    }

    impl Fleet<'_> {
        /// Read the strip itself. The same name in the header or a session row would hide
        /// a missing or stale launch on the prompt.
        #[track_caller]
        fn assert_prompt_agent(&mut self, expected: &str) {
            assert_eq!(
                test_support::label(self.cx, crate::direct_agent::view::STATUS_ID).as_deref(),
                Some(expected)
            );
        }

        /// Switch as for a quick switcher pick. A key may be absent from the sidebar's current query.
        fn visit(&mut self, key: &str) {
            self.cx
                .update(|window, cx| selection::switch_to(key, None, window, cx));
            settle(self.cx);
            assert_eq!(self.selected().as_deref(), Some(key));
        }

        /// Observe the mounted owner without extending its lifetime past the next switch.
        fn conversation(&mut self) -> WeakEntity<DirectAgentView> {
            self.cx.update(|_, cx| {
                let set = self.pane.read(cx).mounted_set(cx).expect("mounted set");
                set.read(cx)
                    .main()
                    .direct_agent()
                    .expect("direct agent")
                    .downgrade()
            })
        }

        /// A stale key still consumes a slot even after the stream closes. Check the order separately.
        fn recent_visits(&mut self) -> Vec<String> {
            self.cx
                .update(|_, cx| self.pane.read(cx).parked.read(cx).unwrap().recent.clone())
        }

        /// Only the test drives catch-up. A second open can never get a transcript by accident.
        fn ready_agent(&mut self, agents: &Agents, index: usize) {
            {
                let mut streams = agents.borrow_mut();
                let agent = &mut streams[index].0;
                agent.attach();
                deliver(agent, snapshot(vec![], None, vec![]));
                agent.replay_complete();
            }
            settle(self.cx);
            let view = self.conversation().upgrade().unwrap();
            assert!(self.cx.update(|_, cx| view.read(cx).is_live()));
        }

        /// Leave a prompt on its way to the host. Until the host answers, leaving the session
        /// should park the entire set even if the conversation loses its place among the five.
        fn submit_prompt(&mut self) {
            let view = self.conversation().upgrade().unwrap();
            test_support::redraw(self.cx);
            assert!(
                self.cx
                    .update(|window, cx| view.read(cx).voice_focused(window, cx))
            );
            keys(self.cx, "x enter");
            assert!(self.cx.update(|_, cx| view.read(cx).holds_submitted_work()));
        }
    }

    /// The session home here forwards focus to an editor. Type on both sides of a visit to
    /// the list to catch a return to the container or a stray edit from either shortcut.
    #[gpui::test]
    fn session_list_keys_return_to_the_prompt(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a"), session("b")]);
        fleet.ready_agent(&agents, 0);
        let view = fleet.conversation().upgrade().unwrap();
        assert!(
            fleet
                .cx
                .update(|window, cx| view.read(cx).voice_focused(window, cx))
        );
        keys(fleet.cx, "x");
        keys(fleet.cx, TOGGLE);
        assert_eq!(
            test_support::focused_id(fleet.cx).as_deref(),
            Some("session-row-a")
        );
        keys(fleet.cx, "m");
        keys(fleet.cx, TOGGLE);
        assert!(
            fleet
                .cx
                .update(|window, cx| view.read(cx).voice_focused(window, cx))
        );
        keys(fleet.cx, "m");
        assert_eq!(
            fleet.cx.update(|_, cx| view.read(cx).draft(cx)).as_deref(),
            Some("xm")
        );
        assert!(fleet.drawn("session-marked-a"));
        assert_eq!(agents.borrow().len(), 1);
    }

    /// The header and transcript are in the session even though neither is its typing target.
    /// The header shortcut must also bring Sessions back if Hosts has replaced it.
    #[gpui::test]
    fn session_list_keys_from_header_and_transcript(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a"), session("b")]);
        fleet.ready_agent(&agents, 0);
        let view = fleet.conversation().upgrade().unwrap();
        let editor = fleet
            .cx
            .update(|_, cx| view.read(cx).composer_focus(cx).unwrap());
        assert!(test_support::focused(fleet.cx, &editor));
        keys(fleet.cx, "shift-tab");
        assert_eq!(
            test_support::focused_id(fleet.cx).as_deref(),
            Some(TRANSCRIPT_STOP_ID)
        );
        visit_sessions(fleet.cx);
        keys(fleet.cx, TOGGLE);
        assert!(test_support::focused(fleet.cx, &editor));

        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(true, cx));
        click(fleet.cx, "hosts-panel-toggle");
        click(fleet.cx, "session-header-restart-options");
        assert!(test_support::any_open(fleet.cx));
        keys(fleet.cx, "escape");
        assert_eq!(
            test_support::focused_id(fleet.cx).as_deref(),
            Some("session-header-restart-options")
        );
        assert!(!fleet.drawn("session-rows"));
        visit_sessions(fleet.cx);
        click(fleet.cx, "session-row-b");
        assert_eq!(fleet.selected().as_deref(), Some("b"));
        fleet.go_live(0);
        assert!(terminal_focused(fleet.cx));
    }

    /// Check the outbound move separately. Two ignored presses would otherwise look like a round trip.
    #[track_caller]
    fn visit_sessions(cx: &mut VisualTestContext) {
        keys(cx, TOGGLE);
        assert_eq!(
            test_support::focused_id(cx).as_deref(),
            Some("session-row-a")
        );
    }

    /// Open through Answer so the user has taken up the form regardless of editor idle time.
    fn open_question(
        fleet: &mut Fleet<'_>,
        agents: &Agents,
        mut form: QuestionRequest,
    ) -> QuestionRequest {
        form.blocking = false;
        deliver(
            &mut agents.borrow_mut()[0].0,
            DirectAgentOutput::QuestionRequested(form.clone()),
        );
        settle(fleet.cx);
        click(fleet.cx, "direct-agent-question-answer");
        form
    }

    /// A choice with a write-in has two distinct places to return to. Ordinary session selection
    /// focuses the choices, so returning via the session's home would lose the insertion point.
    fn write_in(fleet: &mut Fleet<'_>, agents: &Agents) -> (QuestionRequest, TextInputState) {
        let mut field = choice("format", "Which format?", &["CSV", "JSON"]);
        let QuestionFieldKind::Choice { other, .. } = &mut field.kind else {
            unreachable!()
        };
        *other = true;
        let form = open_question(fleet, agents, request("export", vec![field]));
        assert_eq!(
            test_support::focused_id(fleet.cx).as_deref(),
            Some(DOCK_BODY_ID)
        );
        keys(fleet.cx, "tab");
        assert!(test_support::focus_in(fleet.cx, DOCK_INPUT_ID));
        let view = fleet.conversation().upgrade().unwrap();
        let input = fleet
            .cx
            .update(|_, cx| view.read(cx).question_input_state().unwrap());
        fleet.cx.simulate_input("TSV");
        settle(fleet.cx);
        assert_eq!(fleet.cx.update(|_, cx| input.text(cx).to_string()), "TSV");
        (form, input)
    }

    /// The form treats simulated keys without native identity as input method commits.
    /// Give it a fresh physical press so a misplaced Enter really could send the answers.
    fn question_key(cx: &mut VisualTestContext, key: &'static str) {
        cx.update(|window, cx| window.dispatch_event(keyboard_event(key, false), cx));
        settle(cx);
        test_support::release(cx, key);
    }

    /// Two choices require review. Use an ordinary form because one that could grant access
    /// already puts focus on the review body to prevent an extra Enter from submitting.
    fn review_answers(fleet: &mut Fleet<'_>, agents: &Agents) {
        let form = request(
            "export",
            vec![
                choice("format", "Which format?", &["CSV", "JSON"]),
                choice("scope", "Which rows?", &["All", "Selected"]),
            ],
        );
        open_question(fleet, agents, form);
        for pick in ["1", "2"] {
            assert_eq!(
                test_support::focused_id(fleet.cx).as_deref(),
                Some(DOCK_BODY_ID)
            );
            question_key(fleet.cx, pick);
            question_key(fleet.cx, "enter");
        }
        assert!(
            submit_button(fleet.cx).flags.focused,
            "Review should focus Submit"
        );
    }

    /// The button's ID changes when the guard expires. Look it up on the current frame.
    #[track_caller]
    fn submit_button(cx: &mut VisualTestContext) -> gpui::DriverNode {
        frame(cx)
            .into_iter()
            .find(|node| {
                node.element_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with("direct-agent-question-act-submit-"))
            })
            .expect("Submit is drawn")
    }

    /// Check both the landing and what Enter does once the guard can no longer mask a submission.
    #[track_caller]
    fn assert_neutral_question(fleet: &mut Fleet<'_>, agents: &Agents) {
        assert_eq!(test_support::focused_id(fleet.cx).as_deref(), Some(DOCK_ID));
        test_support::advance(fleet.cx, ASK_GUARD);
        assert!(
            submit_button(fleet.cx).flags.click,
            "Submit is available after the guard"
        );
        question_key(fleet.cx, "enter");
        assert_eq!(test_support::focused_id(fleet.cx).as_deref(), Some(DOCK_ID));
        assert!(agents.borrow_mut()[0].0.received().is_empty());
    }

    /// A harmless Continue can disappear with the recording either before the
    /// warning closes or on the first frame afterwards. Neither loss should put
    /// Enter on the reviewed answers' Submit button.
    #[gpui::test]
    fn card_warning_loses_its_opener_over_review(cx: &mut TestAppContext) {
        use crate::voice::recordings;
        for before_close in [true, false] {
            let mut app = cx.new_app();
            let (mut fleet, agents) = conversations(&mut app, &[direct("a")]);
            fleet.ready_agent(&agents, 0);
            fleet
                .cx
                .update(|_, cx| focus::set_click_focuses_controls(true, cx));
            super::voice::interrupt_chat_recording(fleet.cx);
            review_answers(&mut fleet, &agents);
            test_support::focus_without_pressing(fleet.cx, "voice-continue");
            let warning = crate::layers_tests::open_card_warning(fleet.cx);
            fleet.cx.update(|window, cx| {
                let id = recordings::waiting(cx)[0].id;
                recordings::discard(id, cx);
                if !before_close {
                    crate::layers::close(warning, window, cx);
                }
            });
            settle(fleet.cx);
            assert!(!fleet.drawn("voice-continue"));
            if before_close {
                assert!(test_support::any_open(fleet.cx));
                keys(fleet.cx, "escape");
            }
            assert!(!test_support::any_open(fleet.cx));
            test_support::show_next_frame(fleet.cx);
            assert_neutral_question(&mut fleet, &agents);
            app.quit();
        }
    }

    /// Discard is outside the question. Skipping it must preserve the recording
    /// without sending the reviewed answers through ordinary home forwarding.
    #[gpui::test]
    fn card_warning_protects_both_recording_and_review(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a")]);
        fleet.ready_agent(&agents, 0);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(true, cx));
        super::voice::interrupt_chat_recording(fleet.cx);
        review_answers(&mut fleet, &agents);
        test_support::focus_without_pressing(fleet.cx, "voice-discard");
        crate::layers_tests::cancel_card_warning(fleet.cx);
        assert_neutral_question(&mut fleet, &agents);
        assert!(test_support::label(fleet.cx, "voice-kept-status").is_some());
    }

    /// A blocking form can open by itself with the agent's choice already selected. Until the user takes it
    /// up, home is still the editor behind it, where a fresh Enter would send that choice (R-P8XKC). After
    /// a warning over Discard the keyboard must rest on the transcript instead.
    #[gpui::test]
    fn card_warning_leaves_an_untouched_question_unanswered(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a")]);
        fleet.ready_agent(&agents, 0);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(true, cx));
        super::voice::interrupt_chat_recording(fleet.cx);
        let mut field = choice("format", "Which format?", &["CSV", "JSON"]);
        let QuestionFieldKind::Choice { default, .. } = &mut field.kind else {
            unreachable!()
        };
        *default = Some("opt-0".into());
        deliver(
            &mut agents.borrow_mut()[0].0,
            DirectAgentOutput::QuestionRequested(request("export", vec![field])),
        );
        settle(fleet.cx);
        assert!(fleet.drawn(DOCK_ID), "the form opened by itself");
        test_support::focus_without_pressing(fleet.cx, "voice-discard");
        crate::layers_tests::cancel_card_warning(fleet.cx);
        assert_eq!(
            test_support::focused_id(fleet.cx).as_deref(),
            Some(TRANSCRIPT_STOP_ID)
        );
        test_support::advance(fleet.cx, ASK_GUARD);
        assert!(
            submit_button(fleet.cx).flags.click,
            "the selected choice can be sent"
        );
        question_key(fleet.cx, "enter");
        assert!(agents.borrow_mut()[0].0.received().is_empty());
        assert!(test_support::label(fleet.cx, "voice-kept-status").is_some());
    }

    /// Skip changes which header actions can lose work on one press.
    fn skip_confirmations(fleet: &mut Fleet<'_>) {
        let prefs = preferences_state(farhelm_proto::ui_channel::Preferences {
            visit_history: vec!["a".into()],
            welcome_seen: Some(true),
            skip_session_confirmations: Some(true),
            ..Default::default()
        });
        fleet.helm.push(CollectionChanges {
            collection: Collection::Preferences,
            meta: prefs.meta,
            upsert: prefs.entries,
            remove: Vec::new(),
        });
        settle(fleet.cx);
    }

    /// Delete ordinarily asks first. A card still skips it as a danger button.
    /// Falling back to the composer would put a draft one Enter away from sending.
    #[gpui::test]
    fn card_return_skips_delete_without_sending_the_draft(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a")]);
        fleet.ready_agent(&agents, 0);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(true, cx));
        fleet.cx.simulate_input("keep this draft");
        settle(fleet.cx);
        let view = fleet.conversation().upgrade().unwrap();
        let draft = |cx: &mut VisualTestContext| cx.update(|_, cx| view.read(cx).draft(cx));
        assert_eq!(draft(fleet.cx).as_deref(), Some("keep this draft"));
        test_support::focus_without_pressing(fleet.cx, "session-header-delete");
        let delete = test_support::focused_handle(fleet.cx);
        assert!(
            fleet
                .cx
                .update(|w, cx| focus::is_destructive(&delete, w, cx)
                    && !focus::discards_immediately(&delete, w, cx))
        );
        let card = crate::layers_tests::install_card(
            fleet.cx,
            Rc::new(|_| Some(gpui::point(px(10.), px(100.)))),
        );
        assert!(test_support::focused(fleet.cx, &delete));
        card.take_focus(fleet.cx);
        card.disappear(fleet.cx);
        assert_eq!(
            test_support::focused_id(fleet.cx).as_deref(),
            Some(TRANSCRIPT_STOP_ID)
        );
        question_key(fleet.cx, "enter");
        assert_eq!(draft(fleet.cx).as_deref(), Some("keep this draft"));
        assert!(agents.borrow_mut()[0].0.received().is_empty());
    }

    /// Queue and the permission request's Copy normally hand focus to the
    /// prompt on removal. On the first frame back from a card or its warning, even a
    /// fresh Enter must leave the draft unsent and focus on the transcript.
    #[gpui::test]
    fn card_return_loses_a_chat_button_before_the_next_frame(cx: &mut TestAppContext) {
        use crate::direct_agent::{tests::three_way_ask, view::ASK_COPY_ID};
        use farhelm_proto::direct_agent::{MidTurnBehavior, PermissionOutcome, StopReason};
        for (button, warning) in [
            ("direct-agent-queue", false),
            ("direct-agent-queue", true),
            (ASK_COPY_ID, false),
            (ASK_COPY_ID, true),
        ] {
            let mut app = cx.new_app();
            let (mut fleet, agents) = conversations(&mut app, &[direct("a")]);
            fleet
                .cx
                .update(|_, cx| focus::set_click_focuses_controls(true, cx));
            {
                let mut streams = agents.borrow_mut();
                let agent = &mut streams[0].0;
                agent.attach();
                let DirectAgentOutput::Snapshot(mut initial) = snapshot(vec![], None, vec![])
                else {
                    unreachable!()
                };
                initial.meta.mid_turn_behavior = MidTurnBehavior::Steer;
                deliver(agent, DirectAgentOutput::Snapshot(initial));
                agent.replay_complete();
                deliver(
                    agent,
                    DirectAgentOutput::TurnStarted {
                        turn: 1,
                        started_at_ms: 0,
                    },
                );
            }
            settle(fleet.cx);
            let view = fleet.conversation().upgrade().unwrap();
            assert!(
                fleet
                    .cx
                    .update(|window, cx| view.read(cx).voice_focused(window, cx))
            );
            fleet.cx.simulate_input("keep this draft");
            settle(fleet.cx);
            let draft = |cx: &mut VisualTestContext| cx.update(|_, cx| view.read(cx).draft(cx));
            assert_eq!(draft(fleet.cx).as_deref(), Some("keep this draft"));
            let removal = if button == ASK_COPY_ID {
                deliver(
                    &mut agents.borrow_mut()[0].0,
                    DirectAgentOutput::PermissionRequested(three_way_ask("r1", None)),
                );
                settle(fleet.cx);
                DirectAgentOutput::PermissionResolved {
                    resolved_at_ms: None,
                    request_id: "r1".into(),
                    outcome: PermissionOutcome::Selected {
                        option_id: "o-no".into(),
                    },
                }
            } else {
                DirectAgentOutput::TurnFinished {
                    turn: 1,
                    stop_reason: StopReason::EndTurn,
                    finished_at_ms: Some(1),
                }
            };
            test_support::focus_without_pressing(fleet.cx, button);
            let opener = test_support::focused_handle(fleet.cx);
            let dialog = if warning {
                Some(crate::layers_tests::open_card_warning(fleet.cx))
            } else {
                let card = crate::layers_tests::install_card(
                    fleet.cx,
                    Rc::new(|_| Some(gpui::point(px(10.), px(100.)))),
                );
                assert!(test_support::focused(fleet.cx, &opener));
                card.take_focus(fleet.cx);
                None
            };
            // A separate stream update would draw and settle the button before it vanished.
            fleet.cx.update(|window, cx| {
                if let Some(id) = dialog {
                    crate::layers::close(id, window, cx);
                } else {
                    focus::leave_approval_card(window, cx);
                }
                assert!(opener.is_focused(window));
                view.update(cx, |view, cx| view.deliver_now(removal, cx));
            });
            settle(fleet.cx);
            assert!(!fleet.drawn(button));
            assert_eq!(
                test_support::focused_id(fleet.cx).as_deref(),
                Some(TRANSCRIPT_STOP_ID)
            );
            test_support::advance(fleet.cx, ASK_GUARD);
            question_key(fleet.cx, "enter");
            assert_eq!(draft(fleet.cx).as_deref(), Some("keep this draft"));
            assert!(agents.borrow_mut()[0].0.received().is_empty());
            app.quit();
        }
    }

    /// Without a form, Delete can still lose the prompt. The usual home would
    /// send it, so exercise a fresh Enter on the transcript instead.
    #[gpui::test]
    fn card_warning_preserves_an_unsent_prompt(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a")]);
        fleet.ready_agent(&agents, 0);
        skip_confirmations(&mut fleet);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(true, cx));
        fleet.cx.simulate_input("keep this draft");
        settle(fleet.cx);
        test_support::focus_without_pressing(fleet.cx, "session-header-delete");
        crate::layers_tests::cancel_card_warning(fleet.cx);
        assert_eq!(
            test_support::focused_id(fleet.cx).as_deref(),
            Some(TRANSCRIPT_STOP_ID)
        );
        question_key(fleet.cx, "enter");
        let view = fleet.conversation().upgrade().unwrap();
        assert_eq!(
            fleet.cx.update(|_, cx| view.read(cx).draft(cx)).as_deref(),
            Some("keep this draft")
        );
        assert!(agents.borrow_mut()[0].0.received().is_empty());
    }

    /// A waiting agent can stop without another question even at default settings.
    /// When Delete and Replace also skip confirmation, avoid them too. Going home
    /// would submit the reviewed answers, so each detour must end on the frame.
    #[gpui::test]
    fn card_warning_skips_unconfirmed_header_actions(cx: &mut TestAppContext) {
        let row = direct("a")
            .status(json!({"state": "waiting"}))
            .restart_offer("resume");
        let (mut fleet, agents) = conversations_with_registry(
            cx,
            &[row],
            Some(crate::session_list::menu_tests::plain_hosts()),
        );
        fleet.ready_agent(&agents, 0);
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(true, cx));
        review_answers(&mut fleet, &agents);
        test_support::focus_without_pressing(fleet.cx, "session-header-delete");
        crate::layers_tests::cancel_card_warning(fleet.cx);
        assert!(test_support::focus_in(fleet.cx, "session-header-delete"));
        for id in ["session-header-stop", "session-header-restart"] {
            test_support::focus_without_pressing(fleet.cx, id);
            crate::layers_tests::cancel_card_warning(fleet.cx);
            assert_neutral_question(&mut fleet, &agents);
        }

        skip_confirmations(&mut fleet);
        for caret in [
            "session-header-restart-options",
            "session-header-replace-options",
        ] {
            click(fleet.cx, caret);
            assert!(test_support::focus_in(fleet.cx, &format!("{caret}-plain")));
            crate::layers_tests::cancel_card_warning(fleet.cx);
            assert!(test_support::focus_in(fleet.cx, &format!("{caret}-with")));
            keys(fleet.cx, "escape");
        }
        for id in ["session-header-delete", "session-header-replace"] {
            test_support::focus_without_pressing(fleet.cx, id);
            crate::layers_tests::cancel_card_warning(fleet.cx);
            assert_neutral_question(&mut fleet, &agents);
        }

        // An unsent prompt forces a separate question even when Skip is on.
        fleet.cx.update(|_, cx| {
            let mut draft = crate::drafts::PromptDraft::default();
            draft.draft.text = "keep this prompt".into();
            crate::drafts::keep_prompt("a", draft, cx);
        });
        test_support::redraw(fleet.cx);
        test_support::focus_without_pressing(fleet.cx, "session-header-replace");
        crate::layers_tests::cancel_card_warning(fleet.cx);
        assert!(test_support::focus_in(fleet.cx, "session-header-replace"));
    }

    /// On review, both restoring the old button and going home would put Enter on Submit.
    /// A visit to Sessions from that button must return to the neutral question frame.
    #[gpui::test]
    fn session_list_keys_return_from_submit_to_the_question_frame(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a")]);
        fleet.ready_agent(&agents, 0);
        review_answers(&mut fleet, &agents);
        visit_sessions(fleet.cx);
        keys(fleet.cx, TOGGLE);
        assert_neutral_question(&mut fleet, &agents);
    }

    /// A newly pressed Enter on the neutral frame sends nothing, even with a complete answer.
    /// In the write-in itself it must still submit exactly what the user finished typing.
    #[gpui::test]
    fn session_list_keys_return_to_the_current_answer(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a")]);
        fleet.ready_agent(&agents, 0);
        let (form, input) = write_in(&mut fleet, &agents);
        keys(fleet.cx, "escape");
        assert_eq!(
            test_support::focused_id(fleet.cx).as_deref(),
            Some(DOCK_BODY_ID)
        );
        visit_sessions(fleet.cx);
        keys(fleet.cx, TOGGLE);
        assert_neutral_question(&mut fleet, &agents);

        fleet.cx.update(|window, cx| {
            focus::focus_control(&input.focus_handle(cx), &focus::Mark::take(cx), window, cx)
        });
        settle(fleet.cx);
        assert!(test_support::focus_in(fleet.cx, DOCK_INPUT_ID));
        fleet
            .cx
            .update(|window, cx| input.compose_for_test(Some("X"), window, cx));
        settle(fleet.cx);
        assert!(fleet.cx.update(|window, cx| input.is_composing(window, cx)));
        keys(fleet.cx, TOGGLE);
        assert!(fleet.cx.update(|window, cx| input.is_composing(window, cx)));
        assert!(test_support::focus_in(fleet.cx, DOCK_INPUT_ID));
        fleet
            .cx
            .update(|window, cx| input.compose_for_test(None, window, cx));
        settle(fleet.cx);
        // Leave the caret inside the answer. Restoring it at the end would send TSVX2.
        assert_eq!(fleet.cx.update(|_, cx| input.text(cx).to_string()), "TSVX");
        keys(fleet.cx, "left");
        visit_sessions(fleet.cx);
        keys(fleet.cx, TOGGLE);
        assert!(
            fleet
                .cx
                .update(|window, cx| input.focus_handle(cx).is_focused(window))
        );
        keys(fleet.cx, "2 enter");
        let sent = agents.borrow_mut()[0].0.received();
        let [
            FakeDirectAgentRequest::Input {
                input:
                    DirectAgentInput::RespondQuestion {
                        request_id,
                        action: QuestionAction::Submit,
                        content,
                        ..
                    },
                delivered: true,
            },
        ] = sent.as_slice()
        else {
            panic!("expected one submission, got {sent:?}");
        };
        assert_eq!(request_id, &form.request_id);
        assert_eq!(content, &[answer("format", wrote("TSV2X"))]);
    }

    /// A form can disappear while the keyboard stays on the list. Neither withdrawal nor
    /// Minimize should let an old field take focus from the prompt or resurrect the form.
    #[gpui::test]
    fn session_list_keys_do_not_reopen_a_question(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a")]);
        fleet.ready_agent(&agents, 0);
        let (form, _) = write_in(&mut fleet, &agents);
        let view = fleet.conversation().upgrade().unwrap();
        // A Mac-style click can minimize the form without moving focus off the session row.
        fleet
            .cx
            .update(|_, cx| focus::set_click_focuses_controls(false, cx));
        for withdraw in [false, true] {
            assert!(test_support::focus_in(fleet.cx, DOCK_INPUT_ID));
            visit_sessions(fleet.cx);
            if withdraw {
                deliver(
                    &mut agents.borrow_mut()[0].0,
                    settled(&form, QuestionOutcome::Withdrawn),
                );
                settle(fleet.cx);
            } else {
                click(fleet.cx, "direct-agent-question-minimize");
            }
            assert!(!fleet.drawn(DOCK_ID));
            assert_eq!(
                test_support::focused_id(fleet.cx).as_deref(),
                Some("session-row-a")
            );
            keys(fleet.cx, TOGGLE);
            assert!(
                fleet
                    .cx
                    .update(|window, cx| view.read(cx).voice_focused(window, cx))
            );
            keys(fleet.cx, "enter");
            assert!(!fleet.drawn(DOCK_ID));
            assert!(agents.borrow_mut()[0].0.received().is_empty());
            assert_eq!(fleet.drawn("direct-agent-question-answer"), !withdraw);
            if !withdraw {
                click(fleet.cx, "direct-agent-question-answer");
                keys(fleet.cx, "tab");
                assert_eq!(
                    fleet.cx.update(|_, cx| view
                        .read(cx)
                        .question_input_state()
                        .unwrap()
                        .text(cx)
                        .to_string()),
                    "TSV"
                );
            }
        }
    }

    /// When two hosts report the same bare ID, the strip must still follow the open session's
    /// own launch. It has a name before either agent reports settings and keeps it across a
    /// reconnect. A newly published launch for the same key must replace that name at once.
    #[gpui::test]
    fn the_prompt_agent_follows_the_full_session_key_and_its_current_launch(
        cx: &mut TestAppContext,
    ) {
        const A: &str = "00000000-0000-4000-8000-000000000002:same";
        const B: &str = "00000000-0000-4000-8000-000000000003:same";
        let (mut fleet, agents) = conversations(
            cx,
            &[direct(A).host(2), direct_as(B, "codex-direct").host(3)],
        );
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attaching);
        fleet.assert_prompt_agent("Antigravity");
        fleet.ready_agent(&agents, 0);
        fleet.visit(B);
        assert_eq!(agents.borrow()[1].1.session, B);
        fleet.assert_prompt_agent("Codex");
        fleet.ready_agent(&agents, 1);
        agents.borrow_mut()[1].0.drop_link();
        settle(fleet.cx);
        assert_eq!(agents.borrow_mut()[1].0.phase(), FakePhase::Reconnecting);
        fleet.assert_prompt_agent("Codex");
        fleet.ready_agent(&agents, 1);
        fleet.assert_prompt_agent("Codex");
        fleet.visit(A);
        fleet.assert_prompt_agent("Antigravity");

        fleet.helm.push(change(
            listing_meta(&[A, B], 2, false),
            &[direct_as(A, "codex-direct").host(2)],
            &[],
        ));
        settle(fleet.cx);
        assert_eq!(fleet.selected().as_deref(), Some(A));
        fleet.assert_prompt_agent("Codex");
    }

    /// Exercise Replace and Replace with at the pane's input boundary. The helm publishes a new
    /// session in place of the removed one. Its launch alone must identify the agent on the first
    /// frame, whether it repeats the old choice or switches agents.
    #[gpui::test]
    fn the_prompt_names_the_replacement_before_its_first_snapshot(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a")]);
        fleet.ready_agent(&agents, 0);
        fleet.assert_prompt_agent("Antigravity");
        for (index, old, new, name) in [
            (1, "a", direct("b"), "Antigravity"),
            (2, "b", direct_as("c", "codex-direct"), "Codex"),
        ] {
            answer_everything(&mut fleet.helm);
            settle(fleet.cx);
            let key = new.key;
            fleet
                .helm
                .push(change(listing_meta(&[key], 1, false), &[new], &[old]));
            settle(fleet.cx);
            assert_eq!(fleet.selected().as_deref(), Some(key));
            assert_eq!(agents.borrow()[index].1.session, key);
            assert_eq!(agents.borrow_mut()[index].0.phase(), FakePhase::Attaching);
            fleet.assert_prompt_agent(name);
            fleet.ready_agent(&agents, index);
            fleet.assert_prompt_agent(name);
        }
    }

    /// Chat shares the reconnect card with its shell tabs, but only a terminal can report
    /// uncertain terminal input. Keep that tab's name after switching back and even after closure.
    #[gpui::test]
    fn input_warning_in_chat_belongs_to_the_shell_tab(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a").tabs(1)]);
        fleet.ready_agent(&agents, 0);
        agents.borrow_mut()[0]
            .0
            .detach(Some(DetachCode::Other), "input backlog");
        settle(fleet.cx);
        assert!(fleet.drawn(CARD));
        assert_eq!(fleet.warning(), None);
        fleet.ready_agent(&agents, 0);
        assert_eq!(fleet.attached(), ["a"]);
        assert_eq!(fleet.opened.borrow()[0].1.tab.as_deref(), Some("tab-0"));
        click(fleet.cx, "session-terminal-tab-tab-0");
        fleet.go_live(0);
        fleet.fail_input(0);
        fleet.go_live(0);
        let warning = fleet.warning().expect("shell input failed");
        assert!(warning.contains("Terminal 1"));
        click(fleet.cx, "session-terminal-tab-agent");
        assert_eq!(fleet.warning().as_ref(), Some(&warning));
        fleet
            .helm
            .push(change(listing_meta(&["a"], 1, false), &[direct("a")], &[]));
        settle(fleet.cx);
        assert_eq!(fleet.phase(0), FakePhase::Closed);
        assert_eq!(fleet.warning(), Some(warning));
    }

    /// Failures in different shells can arrive before either has been acknowledged. The
    /// strip must name both, once each even on a repeat, and one Dismiss covers both.
    #[gpui::test]
    fn input_warning_names_both_shells_until_dismissed(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a").tabs(2)]);
        fleet.ready_agent(&agents, 0);
        let [first, second] = ["tab-0", "tab-1"].map(|tab| {
            fleet
                .opened
                .borrow()
                .iter()
                .position(|(_, attach)| attach.tab.as_deref() == Some(tab))
                .expect("both shells attached")
        });
        fleet.go_live(first);
        fleet.go_live(second);
        fleet.fail_input(first);
        fleet.go_live(first);
        let warning = fleet.warning().unwrap();
        assert!(warning.contains("Terminal 1") && !warning.contains("Terminal 2"));
        for index in [second, first] {
            fleet.fail_input(index);
            fleet.go_live(index);
            let warning = fleet.warning().unwrap();
            assert!(
                warning.contains("Terminal 1 and Terminal 2")
                    || warning.contains("Terminal 2 and Terminal 1"),
                "{warning}"
            );
            for name in ["Terminal 1", "Terminal 2"] {
                assert_eq!(warning.matches(name).count(), 1, "{warning}");
            }
        }
        click(fleet.cx, DISMISS_INPUT);
        assert_eq!(fleet.warning(), None);
    }

    /// Closed shells can leave more warnings than fit on screen. Each press
    /// acknowledges only the named pair and uncovers the older reports.
    #[gpui::test]
    fn input_warning_dismisses_only_the_visible_pair(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a").tabs(3)]);
        fleet.ready_agent(&agents, 0);
        for tab in ["tab-0", "tab-1", "tab-2"] {
            let index = fleet
                .opened
                .borrow()
                .iter()
                .position(|(_, attach)| attach.tab.as_deref() == Some(tab))
                .expect("shell attached");
            fleet.go_live(index);
            fleet.fail_input(index);
            fleet.go_live(index);
        }
        let shown = fleet.warning().unwrap();
        assert!(
            shown.contains("Terminal 2 and Terminal 3") && !shown.contains("Terminal 1"),
            "{shown}"
        );
        assert!(shown.contains("one more warning"), "{shown}");
        click(fleet.cx, DISMISS_INPUT);
        let older = fleet.warning().unwrap();
        assert!(
            older.contains("Terminal 1")
                && !older.contains("Terminal 2")
                && !older.contains("Terminal 3"),
            "{older}"
        );
        click(fleet.cx, DISMISS_INPUT);
        assert_eq!(fleet.warning(), None);
    }

    /// A hidden session's terminal is gone. Its warning must survive a filtered listing
    /// and an answered query cut on that host. Only an uncut omission naming the open
    /// session proves removal. Reopen the same id to make that distinction observable.
    #[gpui::test]
    fn input_warning_waits_for_proven_removal(cx: &mut TestAppContext) {
        let a = session("a").status(json!({"state":"idle"}));
        let (mut fleet, _) = conversations(cx, &[a.clone(), session("b").host(3)]);
        fleet.go_live(0);
        fleet.fail_input(0);
        fleet.go_live(0);
        let warning = fleet.warning().unwrap();
        fleet.visit("b");
        assert_eq!(fleet.phase(0), FakePhase::Closed);
        answer_everything(&mut fleet.helm);
        settle(fleet.cx);
        click(fleet.cx, "session-status-Running");
        let (query, body) = one_query(&mut fleet.helm);
        assert_eq!(body, json!({"status":"running", "selected":"b"}));
        fleet.helm.push(change(filtered(&["b"], 2, 1), &[], &["a"]));
        fleet.helm.reply(query.id, 204, None);
        settle(fleet.cx);
        assert!(node(&frame(fleet.cx), "session-row-a").is_none());
        fleet.visit("a");
        fleet
            .helm
            .push(change(carrying(filtered(&["b"], 2, 1), "a"), &[a], &[]));
        let sent = acknowledge_commands(&mut fleet.helm);
        assert!(
            sent.iter()
                .any(|c| c.body == Some(json!({"status":"running", "selected":"a"})))
        );
        settle(fleet.cx);
        let mut cut = filtered(&["b"], 2, 1);
        cut.selected_cut = true;
        fleet.helm.push(change(cut, &[], &["a"]));
        settle(fleet.cx);
        assert_eq!(fleet.selected().as_deref(), Some("a"));
        assert_eq!(fleet.warning(), Some(warning));

        fleet.helm.push(change(filtered(&["b"], 1, 1), &[], &[]));
        settle(fleet.cx);
        assert_eq!(fleet.selected().as_deref(), Some("b"));
        answer_everything(&mut fleet.helm);
        settle(fleet.cx);
        fleet
            .helm
            .push(change(filtered(&["a", "b"], 2, 2), &[session("a")], &[]));
        settle(fleet.cx);
        fleet.visit("a");
        assert_eq!(fleet.warning(), None);
    }

    /// A reply with no prompt on its way from this window, so it can't count as protected work.
    fn reply(text: &str) -> DirectAgentOutput {
        DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: text.into(),
        }
    }

    /// A reply that arrives while the user is elsewhere appears once on return. Two host entries
    /// can have the same bare session id. Neither should see the other's transcript or mark it read.
    #[gpui::test]
    fn a_recent_agent_shows_the_hidden_reply_without_replay(cx: &mut TestAppContext) {
        const A: &str = "00000000-0000-4000-8000-000000000002:same";
        const B: &str = "00000000-0000-4000-8000-000000000003:same";
        let (mut fleet, agents) =
            conversations(cx, &[direct(A).host(2).blocked(), direct(B).host(3)]);
        fleet
            .cx
            .update(|_, cx| crate::ticker::set_active_override(Some(true), cx));
        fleet.ready_agent(&agents, 0);
        let a = fleet.conversation();
        fleet.visit(B);
        fleet.ready_agent(&agents, 1);
        assert_ne!(fleet.conversation().entity_id(), a.entity_id());
        assert_eq!(agents.borrow()[0].1.session, A);
        assert_eq!(agents.borrow()[1].1.session, B);
        answer_everything(&mut fleet.helm);
        settle(fleet.cx);

        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attached);
        agents.borrow_mut()[0].0.output(reply("snowdrop"));
        fleet.helm.push(change(
            listing_meta(&[A, B], 2, false),
            &[direct(A).host(2).blocked().activity(101)],
            &[],
        ));
        settle(fleet.cx);
        // Count the transcript rows by their accessible names. A row can paint its text in several spans.
        let replies = |nodes: &[gpui::DriverNode]| {
            nodes
                .iter()
                .filter(|node| node.label.as_deref() == Some("snowdrop"))
                .count()
        };
        assert_eq!(replies(&frame(fleet.cx)), 0);
        let sent = acknowledge_commands(&mut fleet.helm);
        assert!(
            sent.iter()
                .all(|command| !command.path.ends_with("/seen")
                    && !command.path.ends_with("/attention")),
            "{sent:?}"
        );

        fleet.visit(A);
        assert_eq!(fleet.conversation().entity_id(), a.entity_id());
        let view = a.upgrade().unwrap();
        assert!(
            fleet
                .cx
                .update(|_, cx| view.read(cx).is_live() && !view.read(cx).reconnecting())
        );
        let nodes = frame(fleet.cx);
        assert_eq!(replies(&nodes), 1);
        assert!(
            !painted(&nodes)
                .iter()
                .any(|line| line.contains("Connecting…"))
        );
        assert_eq!(agents.borrow().len(), 2);
        assert!(agents.borrow_mut()[0].0.received().is_empty());
    }

    /// Keeping a recent conversation attached mustn't let the shortcut change the shared text size
    /// while only a recovery card is visible. On return the same view must take the shortcut again.
    #[gpui::test]
    fn a_parked_conversation_does_not_enable_the_text_size_shortcut(cx: &mut TestAppContext) {
        use crate::actions::IncreaseTerminalTextSize;
        use crate::session_pane::header_tests::size_writes;

        let (mut fleet, agents) =
            conversations(cx, &[direct("a"), session("b").terminal_missing()]);
        fleet.ready_agent(&agents, 0);
        let a = fleet.conversation();
        fleet.visit("b");
        test_support::redraw(fleet.cx);
        assert!(fleet.drawn("session-interrupted-card"));
        assert!(
            fleet
                .cx
                .update(|_, cx| fleet.pane.read(cx).mounted_set(cx).is_none())
        );
        assert!(a.upgrade().is_some());
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attached);
        assert_eq!(size_writes(&mut fleet.helm), []);

        fleet.cx.dispatch_action(IncreaseTerminalTextSize);
        settle(fleet.cx);
        assert_eq!(size_writes(&mut fleet.helm), []);

        fleet.visit("a");
        test_support::redraw(fleet.cx);
        assert_eq!(fleet.conversation().entity_id(), a.entity_id());
        fleet.cx.dispatch_action(IncreaseTerminalTextSize);
        settle(fleet.cx);
        let writes = size_writes(&mut fleet.helm);
        assert_eq!(writes.len(), 1);
        assert_eq!(writes[0].1, json!(15));
    }

    /// Keeping a stream alive alone wouldn't preserve the reader's place. Return to
    /// the oldest of five conversations and check its open work, scroll offset and
    /// count of unread lines together, before a sixth visit could evict it (R-SXBM3).
    #[gpui::test]
    fn the_fifth_most_recent_chat_keeps_open_work_and_the_readers_place(cx: &mut TestAppContext) {
        use crate::direct_agent::view::{DRAWER_ID, NEW_LINES_ID};

        let (mut fleet, agents) = conversations(cx, &["a", "b", "c", "d", "e"].map(direct));
        fleet.ready_agent(&agents, 0);
        let a = fleet.conversation();
        {
            let mut streams = agents.borrow_mut();
            let agent = &mut streams[0].0;
            agent.output(reply(&"earlier line\n".repeat(150)));
            agent.output(DirectAgentOutput::ThoughtDelta {
                item_id: "thinking".into(),
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                text: "which\nway".into(),
            });
        }
        settle(fleet.cx);

        // The lone work group starts folded at the bottom. Use the visible
        // heading so the pane handles the opening click just as it would in use.
        let heading = frame(fleet.cx)
            .into_iter()
            .find(|node| {
                node.element_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with(DRAWER_ID))
            })
            .expect("the folded work heading");
        fleet
            .cx
            .simulate_click(heading.bounds.center(), gpui::Modifiers::none());
        settle(fleet.cx);
        // Reacquire the mounted view at each observation. Holding it across
        // the visits could keep the conversation alive after the pane let go.
        let reading = |fleet: &mut Fleet<'_>| {
            test_support::redraw(fleet.cx);
            let view = fleet.conversation().upgrade().unwrap();
            fleet.cx.update(|_, cx| {
                let view = view.read(cx);
                let folds: Vec<_> = view
                    .transcript()
                    .rows()
                    .into_iter()
                    .filter_map(|row| row.drawer.map(|head| head.open))
                    .collect();
                assert_eq!(
                    folds,
                    [true, false],
                    "open work with the thought still folded"
                );
                view.scroll_offset()
            })
        };
        let before = reading(&mut fleet);
        assert!(
            fleet
                .cx
                .update(|window, cx| a.upgrade().unwrap().read(cx).voice_focused(window, cx))
        );
        keys(fleet.cx, "shift-pageup");
        let up = reading(&mut fleet);
        assert!(
            before < up && up < px(0.),
            "partway up the reply, {before:?} to {up:?}"
        );
        assert_eq!(
            test_support::label(fleet.cx, NEW_LINES_ID).as_deref(),
            Some("↓ Latest"),
            "opening the work and paging up added no unread lines"
        );
        agents.borrow_mut()[0].0.output(DirectAgentOutput::Notice {
            kind: farhelm_proto::direct_agent::NoticeKind::Info,
            text: "one\ntwo\nthree".into(),
        });
        settle(fleet.cx);
        assert_eq!(reading(&mut fleet), up);
        assert_eq!(
            test_support::label(fleet.cx, NEW_LINES_ID).as_deref(),
            Some("↓ 3 new lines")
        );

        for key in ["b", "c", "d", "e"] {
            fleet.visit(key);
        }
        assert_eq!(fleet.recent_visits(), ["a", "b", "c", "d", "e"]);
        fleet.visit("a");
        assert_eq!(fleet.conversation().entity_id(), a.entity_id());
        assert_eq!(reading(&mut fleet), up);
        assert_eq!(
            test_support::label(fleet.cx, NEW_LINES_ID).as_deref(),
            Some("↓ 3 new lines")
        );
    }

    /// A visit counts even before the first byte. With five open streams, switching to a terminal
    /// leaves all five alone. Returning to a twice promotes it once, so opening f evicts only b
    /// despite b's new output. Coming back to b needs a fresh lease and a fresh replay.
    #[gpui::test]
    fn five_visits_count_the_open_agent_and_ignore_background_traffic(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(
            cx,
            &[
                direct("a"),
                direct("b"),
                direct("c"),
                direct("d"),
                direct("e"),
                direct("f"),
                session("term"),
            ],
        );
        assert_eq!(agents.borrow().len(), 1, "no preloading");
        let a = fleet.conversation();
        fleet.visit("b");
        fleet.ready_agent(&agents, 1);
        let b = fleet.conversation();
        for key in ["c", "d", "e", "term"] {
            fleet.visit(key);
        }
        assert_eq!(fleet.attached(), ["term"]);
        assert_eq!(agents.borrow().len(), 5);
        assert!(
            agents
                .borrow_mut()
                .iter_mut()
                .all(|(stream, _)| stream.phase() != FakePhase::Closed)
        );
        fleet.visit("a");
        fleet.visit("a");
        assert_eq!(fleet.phase(0), FakePhase::Closed);
        assert_eq!(fleet.conversation().entity_id(), a.entity_id());
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attaching);
        fleet.ready_agent(&agents, 0);
        assert_eq!(agents.borrow_mut()[1].0.phase(), FakePhase::Attached);
        agents.borrow_mut()[1].0.output(reply("still working"));
        settle(fleet.cx);

        fleet.visit("f");
        assert!(b.upgrade().is_none());
        let phases: Vec<_> = agents
            .borrow_mut()
            .iter_mut()
            .map(|(stream, attach)| (attach.session.clone(), stream.phase()))
            .collect();
        use FakePhase::{Attached, Attaching, Closed};
        assert_eq!(
            phases,
            [
                ("a".into(), Attached),
                ("b".into(), Closed),
                ("c".into(), Attaching),
                ("d".into(), Attaching),
                ("e".into(), Attaching),
                ("f".into(), Attaching)
            ]
        );
        fleet.visit("b");
        assert_ne!(fleet.conversation().entity_id(), b.entity_id());
        assert_eq!(agents.borrow().len(), 7);
        assert_eq!(agents.borrow()[6].1.session, "b");
        assert_ne!(agents.borrow()[6].1.lease, agents.borrow()[1].1.lease);
        assert_eq!(agents.borrow_mut()[6].0.phase(), Attaching);
        assert_eq!(
            agents.borrow_mut()[2].0.phase(),
            Closed,
            "c was next oldest"
        );
    }

    /// A row can establish the direct kind after the selection. Subsequent rows can also end the
    /// attachment while the user is elsewhere. Each cause must suffice without another switch.
    #[gpui::test]
    fn a_late_direct_kind_counts_until_the_hidden_session_becomes_ineligible(
        cx: &mut TestAppContext,
    ) {
        use crate::session_list::retired_tests::retired;
        let (mut fleet, agents) = conversations(cx, &[session("a"), session("b")]);
        assert_eq!(fleet.attached(), ["a"]);
        assert!(agents.borrow().is_empty());
        let listing = |row| change(listing_meta(&["a", "b"], 2, false), &[row], &[]);
        for (index, replacement) in [
            direct("a").terminal_missing(),
            retired("a").agent_kind("antigravity-acp"),
            session("a"),
        ]
        .into_iter()
        .enumerate()
        {
            fleet.helm.push(listing(direct("a")));
            settle(fleet.cx);
            if index != 0 {
                fleet.visit("a");
            }
            assert_eq!(agents.borrow().len(), index + 1);
            assert_eq!(fleet.phase(0), FakePhase::Closed);
            fleet.ready_agent(&agents, index);
            let view = fleet.conversation();
            fleet.visit("b");
            assert_eq!(agents.borrow_mut()[index].0.phase(), FakePhase::Attached);
            fleet.helm.push(listing(replacement));
            settle(fleet.cx);
            assert!(view.upgrade().is_none(), "replacement {index}");
            assert_eq!(agents.borrow_mut()[index].0.phase(), FakePhase::Closed);
        }
    }

    /// A filtered query can drop a hidden row before a quick switcher pick names it again. The
    /// missing row supplies neither a new surface kind nor proof of deletion. Once the query has
    /// answered, an uncut omission ends that visit (R-269TH). If the same key comes back, a
    /// later cut must leave it open and filtering must preserve its new attachment and pending send.
    #[gpui::test]
    fn a_recent_agent_returns_before_its_filtered_row_and_goes_on_proven_removal(
        cx: &mut TestAppContext,
    ) {
        let a = direct("a").status(json!({"state":"idle"}));
        let (mut fleet, agents) = conversations(cx, &[a.clone(), session("b").host(3)]);
        fleet.ready_agent(&agents, 0);
        let original = fleet.conversation();
        fleet.visit("b");
        answer_everything(&mut fleet.helm);
        settle(fleet.cx);
        click(fleet.cx, "session-status-Running");
        let (query, body) = one_query(&mut fleet.helm);
        assert_eq!(body, json!({"status":"running", "selected":"b"}));
        fleet.helm.push(change(filtered(&["b"], 2, 1), &[], &["a"]));
        fleet.helm.reply(query.id, 204, None);
        settle(fleet.cx);
        assert!(node(&frame(fleet.cx), "session-row-a").is_none());
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attached);

        fleet.visit("a");
        assert_eq!(fleet.conversation().entity_id(), original.entity_id());
        assert_eq!(fleet.attached(), ["b"], "no speculative grid for a");
        fleet.assert_prompt_agent("Antigravity");
        fleet
            .helm
            .push(change(carrying(filtered(&["b"], 2, 1), "a"), &[a], &[]));
        // An in-flight query would also keep a selected, regardless of the cut. Make the helm
        // answer the query naming a before each cut so both exercise the actual removal rule.
        let cut_after_answer = |fleet: &mut Fleet<'_>| {
            let sent = acknowledge_commands(&mut fleet.helm);
            assert!(
                sent.iter()
                    .any(|c| c.body == Some(json!({"status":"running", "selected":"a"})))
            );
            settle(fleet.cx);
            let mut cut = filtered(&["b"], 2, 1);
            cut.selected_cut = true;
            fleet.helm.push(change(cut, &[], &["a"]));
            settle(fleet.cx);
            assert_eq!(fleet.selected().as_deref(), Some("a"));
        };
        cut_after_answer(&mut fleet);
        assert_eq!(fleet.conversation().entity_id(), original.entity_id());
        fleet.assert_prompt_agent("Antigravity");
        assert_eq!(agents.borrow().len(), 1);

        fleet.helm.push(change(filtered(&["b"], 1, 1), &[], &[]));
        settle(fleet.cx);
        assert_eq!(fleet.selected().as_deref(), Some("b"));
        assert!(original.upgrade().is_none());
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Closed);

        // An identity-less host's rows vanish when it disconnects and can come back under
        // their original keys (R-61YQM). The earlier absence says nothing about this visit.
        answer_everything(&mut fleet.helm);
        settle(fleet.cx);
        fleet
            .helm
            .push(change(filtered(&["a", "b"], 2, 2), &[direct("a")], &[]));
        settle(fleet.cx);
        click(fleet.cx, "session-row-a");
        fleet.ready_agent(&agents, 1);
        let reopened = fleet.conversation();
        assert_ne!(reopened.entity_id(), original.entity_id());
        fleet.submit_prompt();
        cut_after_answer(&mut fleet);
        assert_eq!(fleet.conversation().entity_id(), reopened.entity_id());
        assert_eq!(agents.borrow_mut()[1].0.phase(), FakePhase::Attached);

        fleet.visit("b");
        fleet.helm.push(change(filtered(&["b"], 2, 1), &[], &[]));
        answer_everything(&mut fleet.helm);
        settle(fleet.cx);
        assert_eq!(agents.borrow_mut()[1].0.phase(), FakePhase::Attached);
        fleet.visit("a");
        assert_eq!(fleet.conversation().entity_id(), reopened.entity_id());
        assert_eq!(agents.borrow().len(), 2);
        assert!(
            fleet
                .cx
                .update(|_, cx| reopened.upgrade().unwrap().read(cx).holds_submitted_work())
        );
    }

    /// Open b and act on a from its row under Running. The query names b, so the filtered
    /// listing alone can't tell the pane whether a went idle or was removed.
    /// Hold back the reply to distinguish that push from the successful command itself.
    fn remove_from_row(
        fleet: &mut Fleet<'_>,
        action: &'static str,
    ) -> farhelm_helm_client::fake::FakeCommand {
        fleet.visit("b");
        answer_everything(&mut fleet.helm);
        settle(fleet.cx);
        click(fleet.cx, "session-status-Running");
        let (query, body) = one_query(&mut fleet.helm);
        assert_eq!(body, json!({"status":"running", "selected":"b"}));
        fleet
            .helm
            .push(change(filtered(&["a", "b"], 2, 2), &[], &[]));
        fleet.helm.reply(query.id, 204, None);
        settle(fleet.cx);
        click(fleet.cx, "session-menu-a");
        click(fleet.cx, action);
        click(fleet.cx, "prompt-confirm");
        assert_eq!(fleet.selected().as_deref(), Some("b"));
        let mut commands = fleet.helm.commands();
        assert_eq!(commands.len(), 1, "{commands:?}");
        commands.remove(0)
    }

    /// The filtered query names only b. A successful Delete proves that a is gone after
    /// its terminal view has already closed. Reusing the id would expose the old warning
    /// if the pane missed the reply.
    #[gpui::test]
    fn input_warning_is_cleared_by_a_hidden_sessions_delete(cx: &mut TestAppContext) {
        let mut fleet = open_main(cx, a_and_b());
        fleet.go_live(0);
        fleet.fail_input(0);
        fleet.go_live(0);
        assert!(fleet.warning().is_some());
        let delete = remove_from_row(&mut fleet, "session-menu-delete");
        assert_eq!(delete.method, Method::Delete);
        assert_eq!(delete.path.split('?').next(), Some("/api/sessions/a"));
        assert_eq!(fleet.phase(0), FakePhase::Closed);
        fleet.helm.push(change(filtered(&["b"], 1, 1), &[], &["a"]));
        settle(fleet.cx);
        assert_eq!(fleet.selected().as_deref(), Some("b"));
        fleet.helm.reply(delete.id, 200, Some(json!({})));
        settle(fleet.cx);
        fleet
            .helm
            .push(change(filtered(&["a", "b"], 2, 2), &[session("a")], &[]));
        settle(fleet.cx);
        fleet.visit("a");
        assert_eq!(fleet.attached(), ["a", "b", "a"]);
        fleet.go_live(2);
        assert_eq!(fleet.warning(), None);
    }

    /// No further push or selection change need follow a successful Delete. Its reply alone
    /// must release even a protected conversation whose send was still outstanding.
    #[gpui::test]
    fn deleting_a_hidden_agent_releases_its_protected_set_on_success(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a"), session("b")]);
        fleet.ready_agent(&agents, 0);
        let a = fleet.conversation();
        fleet.submit_prompt();
        let delete = remove_from_row(&mut fleet, "session-menu-delete");
        assert_eq!(delete.method, Method::Delete);
        assert_eq!(delete.path.split('?').next(), Some("/api/sessions/a"));
        fleet.helm.push(change(filtered(&["b"], 1, 1), &[], &["a"]));
        settle(fleet.cx);
        assert!(
            fleet
                .cx
                .update(|_, cx| a.upgrade().unwrap().read(cx).holds_submitted_work())
        );
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attached);

        fleet.helm.reply(delete.id, 200, Some(json!({})));
        settle(fleet.cx);
        assert_eq!(fleet.selected().as_deref(), Some("b"));
        assert!(a.upgrade().is_none());
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Closed);
        assert!(fleet.recent_visits().is_empty());
    }

    /// A successful Replace removes the source even when the user stays in another session.
    /// Its stream and visit must go without selecting or attaching the replacement.
    #[gpui::test]
    fn replacing_a_hidden_agent_releases_the_source_without_opening_its_replacement(
        cx: &mut TestAppContext,
    ) {
        let (mut fleet, agents) = conversations(cx, &[direct("a"), session("b")]);
        fleet.ready_agent(&agents, 0);
        let a = fleet.conversation();
        let replace = remove_from_row(&mut fleet, "session-menu-replace");
        assert_eq!(replace.method, Method::Post);
        assert_eq!(replace.path, "/api/sessions/a/replace");
        fleet
            .helm
            .push(change(filtered(&["n", "b"], 2, 2), &[direct("n")], &["a"]));
        settle(fleet.cx);
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attached);

        fleet
            .helm
            .reply(replace.id, 200, Some(direct("n").entry().value));
        settle(fleet.cx);
        assert_eq!(fleet.selected().as_deref(), Some("b"));
        assert_eq!(agents.borrow().len(), 1);
        assert!(a.upgrade().is_none());
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Closed);
        assert!(fleet.recent_visits().is_empty());
    }

    /// A Replace requested by an agent can reach a hidden conversation through the list alone.
    /// The visit stays in the same place and its stream starts over under the original lease.
    /// A subsequent change to a terminal releases the visit without attaching that terminal.
    #[gpui::test]
    fn replacing_a_hidden_chat_refreshes_only_its_agent(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a"), session("b")]);
        fleet.ready_agent(&agents, 0);
        let a = fleet.conversation();
        fleet.visit("b");
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attached);
        assert_eq!(fleet.recent_visits(), ["a"]);

        let listed = |row, id: &str| {
            let mut push = change(listing_meta(&["a", "b"], 2, false), &[row], &[]);
            push.upsert[0].value["agent_instance"] = json!(id);
            push
        };
        fleet.helm.push(listed(direct("a"), "second"));
        settle(fleet.cx);
        assert_eq!(fleet.selected().as_deref(), Some("b"));
        assert_eq!(fleet.recent_visits(), ["a"]);
        assert!(a.upgrade().is_none());
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Closed);
        assert_eq!(agents.borrow().len(), 2);
        assert_eq!(
            agents.borrow()[1].1.agent_instance.as_deref(),
            Some("second")
        );
        assert_eq!(agents.borrow()[1].1.lease, agents.borrow()[0].1.lease);
        fleet.visit("a");
        fleet.ready_agent(&agents, 1);
        fleet.visit("b");
        let opened = fleet.attached();
        assert_eq!(agents.borrow_mut()[1].0.phase(), FakePhase::Attached);
        fleet.helm.push(listed(session("a"), "third"));
        settle(fleet.cx);
        assert_eq!(agents.borrow_mut()[1].0.phase(), FakePhase::Closed);
        assert!(fleet.recent_visits().is_empty());
        assert_eq!(fleet.attached(), opened);
    }

    /// Opening an unavailable conversation counts as a visit even though the card keeps its
    /// surface off screen. The sixth visit must evict b. Once a can mount, its stream must
    /// skip the reconnect wait without opening a second stream.
    #[gpui::test]
    fn an_unavailable_recent_agent_waits_for_its_host_then_retries_on_the_same_stream(
        cx: &mut TestAppContext,
    ) {
        let keys = ["a", "b", "c", "d", "e", "f"];
        let (mut fleet, agents) = conversations(cx, &keys.map(direct));
        fleet.ready_agent(&agents, 0);
        let a = fleet.conversation();
        for key in &keys[1..5] {
            fleet.visit(key);
        }
        let listing = |row| change(listing_meta(&keys, 6, false), &[row], &[]);
        fleet.helm.push(listing(direct("a").stale()));
        settle(fleet.cx);
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attached);
        agents.borrow_mut()[0].0.drop_link();
        settle(fleet.cx);
        fleet.visit("a");
        assert!(node(&frame(fleet.cx), crate::session_pane::unavailable::CARD_ID).is_some());
        assert!(
            fleet
                .cx
                .update(|_, cx| fleet.pane.read(cx).mounted_set(cx).is_none())
        );
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Reconnecting);
        assert!(agents.borrow_mut()[0].0.received().is_empty());
        assert_eq!(agents.borrow_mut()[1].0.phase(), FakePhase::Attaching);
        fleet.visit("f");
        assert_eq!(agents.borrow_mut()[1].0.phase(), FakePhase::Closed);
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Reconnecting);
        fleet.visit("a");

        fleet.helm.push(listing(direct("a")));
        settle(fleet.cx);
        assert_eq!(fleet.conversation().entity_id(), a.entity_id());
        assert_eq!(
            agents.borrow_mut()[0].0.received(),
            [FakeDirectAgentRequest::ReconnectNow]
        );
        assert!(
            fleet
                .cx
                .update(|_, cx| a.upgrade().unwrap().read(cx).reconnecting())
        );
        fleet.ready_agent(&agents, 0);
        assert_eq!(agents.borrow().len(), 6);
    }

    /// Neither the open conversation nor a hidden one can keep its stream across a UI session.
    /// Even a reconnect with the same selection must open a new lease. Takeover leaves no viewer.
    #[gpui::test]
    fn reset_and_displacement_release_recent_conversations(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a"), direct("b")]);
        for (index, next) in [(0, "b"), (2, "a")] {
            fleet.ready_agent(&agents, index);
            let first = fleet.conversation();
            fleet.visit(next);
            fleet.ready_agent(&agents, index + 1);
            let second = fleet.conversation();
            assert_eq!(agents.borrow_mut()[index].0.phase(), FakePhase::Attached);
            if index == 0 {
                fleet.helm.break_channel();
            } else {
                fleet.helm.displace();
            }
            settle(fleet.cx);
            assert!(first.upgrade().is_none() && second.upgrade().is_none());
            assert_eq!(agents.borrow().len(), index + 2);
            assert!(
                agents
                    .borrow_mut()
                    .iter_mut()
                    .all(|(stream, _)| stream.phase() == FakePhase::Closed)
            );
            if index == 0 {
                fleet.helm.connect(vec![
                    listing(&["a", "b"], &[direct("a"), direct("b")]),
                    preferences(&["b"], None),
                ]);
                settle(fleet.cx);
                assert_eq!(fleet.selected().as_deref(), Some("b"));
                assert_ne!(agents.borrow()[1].1.lease, agents.borrow()[2].1.lease);
                assert_eq!(
                    fleet.recent_visits(),
                    ["b"],
                    "only the restored selection has been visited"
                );
            }
        }
    }

    /// A callback queued for an earlier set can't release the new one filed under the same key.
    /// Exercise the callback's ownership check directly so the test doesn't depend on whether
    /// dropping a subscription also canceled an already queued delivery.
    #[gpui::test]
    fn a_late_settlement_cannot_release_the_replacement_set(cx: &mut TestAppContext) {
        let (mut fleet, agents) = conversations(cx, &[direct("a"), session("b")]);
        fleet.ready_agent(&agents, 0);
        let set = |fleet: &mut Fleet<'_>| {
            fleet
                .cx
                .update(|_, cx| fleet.pane.read(cx).mounted_set(cx).unwrap().entity_id())
        };
        let old = set(&mut fleet);
        fleet.visit("b");
        fleet.visit("a");
        let current = set(&mut fleet);
        assert_ne!(old, current);
        let view = fleet.conversation();
        fleet.submit_prompt();
        fleet.visit("b");
        fleet.cx.update(|_, cx| {
            fleet.pane.update(cx, |pane, cx| {
                pane.parked.current(cx).settled("a", old, cx);
            })
        });
        settle(fleet.cx);
        fleet.visit("a");
        assert_eq!(set(&mut fleet), current);
        assert!(
            fleet
                .cx
                .update(|_, cx| view.upgrade().unwrap().read(cx).holds_submitted_work())
        );
        assert_eq!(agents.borrow().len(), 1);
    }
}
