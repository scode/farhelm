//! Tests of the unavailable card (`unavailable.rs`): what the pane mounts for a session whose host the helm cannot
//! reach, opened that way or gone that way while open; the terminals kept inert beneath the card and their notices held
//! back; where focus goes as the card comes and goes; the card as a keyboard scroll stop; the band that keeps the
//! last-known status and age; and the card's words for every way a host can be out of reach.
//!
//! The window tests run the real main view over the helm client's fake, whose connection hands out fake terminal
//! streams and records them, and read what the window drew from GPUI's driver record of the frame. The card's stop is
//! `session-unavailable`, its lines `session-unavailable-heading`, `-explanation` and `-detail`, and the band
//! `session-stale-band` with `session-stale-status` and `session-stale-age`. The first session of every snapshot is the
//! open one, on the helm fixture's host 2, which the helm names `buildbox`. The words are a pure function
//! ([`notice`]), tested without a window.

use std::cell::RefCell;
use std::rc::Rc;

use farhelm_helm_client::fake::terminal::{FakePhase, FakeTerminal, FakeTerminalRequest};
use farhelm_proto::grid::GridOutput;
use farhelm_proto::http::LOCAL_SUPERVISOR_NOT_RUNNING;
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, CollectionState, ConnectionStage, HostStateView, HostView,
    KeyedEntry, RefreshView, RetryProbe, SessionRow,
};
use farhelm_proto::{DETACH_REASON_STALLED, DetachCode, LifecycleDirection, SessionStatus};
use std::time::Duration;

use gpui::{Entity, TestAppContext, px, size};
use serde_json::json;

use super::SessionPane;
use super::details::{AGE_ID, BAR_ID, DIRECTORY_ID, STATUS_ID, Status};
use super::unavailable::{
    BAND_AGE_ID, BAND_ID, BAND_STATUS_ID, Band, CARD_ID, DETAIL_ID, EXPLANATION_ID, HEADING_ID,
    HOST_SETTINGS_ID, Notice, OPEN_HOSTS_ID, TRY_NOW_ID, notice as notice_in,
};
use crate::actions::{DELETE_SESSION_CHORD, FocusNextControl, FocusPreviousControl};
use crate::host_text::HostText;
use crate::hosts::identity::LOCAL_NAME;
use crate::hosts::tests::{LOCAL_DIAL_FAILURE, start_work};
use crate::layers;
use crate::local_time::{self, Zone};
use crate::main_view::MainView;
use crate::operations::{OpKey, Work};
use crate::render_count;
use crate::session_list::environment_tests::{Provider, deleting, environment_host, suspended_at};
use crate::session_list::host_rail::tests::hover_help;
use crate::session_list::menu_tests::{drawn, label_of, push, snapshot};
use crate::session_list::status::HostLookup;
use crate::session_list::tests::{Fixture, TEST_NOW, change, listing_meta, painted, session};
use crate::terminal::attached::{INERT_SCRIM_ID, STATUS_BANNER_ID};
use crate::terminal::set::STRIP_ID;
use crate::test_support::{self, MainWindow, focused_id, frame, started, terminal_focused};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// What the heading says for the fixture's unreachable host.
const WAITING: &str = "Session unavailable — host unreachable, retrying";
const CONNECTING: &str = "Session unavailable — connecting to host";

/// The transport's words for the fixture's unreachable host.
const REFUSED: &str = "ssh: connect to host build-box.invalid port 22: Connection refused";

/// The open session `a` (running, last active two minutes before the test clock's start), stale when `stale` says so.
fn a(stale: bool) -> Fixture {
    let a = session("a").activity(TEST_NOW - 120);
    if stale { a.stale() } else { a }
}

/// The registry holding the fixtures' host 2 in `state`.
fn host_in(state: HostStateView) -> CollectionState {
    let view = crate::hosts::tests::host(2, "ssh", state);
    CollectionState {
        collection: Collection::Hosts,
        meta: test_support::meta(&[HostView::key(2).as_str()]),
        entries: vec![KeyedEntry {
            key: HostView::key(2),
            value: serde_json::to_value(view).unwrap(),
        }],
    }
}

/// The fixture's host as the helm reports it while it cannot be reached.
fn unreachable() -> HostStateView {
    HostStateView::Unreachable {
        cause: "transport-failure".into(),
        last_error: REFUSED.into(),
    }
}

/// `rows` (the first open) with the fixture's host in `state`.
fn fleet(rows: &[Fixture], state: HostStateView) -> Vec<CollectionState> {
    let rows: Vec<(Fixture, usize)> = rows.iter().cloned().map(|row| (row, 0)).collect();
    let mut snapshot = snapshot(&rows, false);
    snapshot.push(host_in(state));
    snapshot
}

/// The main view over the fake helm with `snapshot`, as [`test_support::open_main`] opens it, and its session pane.
fn open(
    cx: &mut TestAppContext,
    snapshot: Vec<CollectionState>,
) -> (MainWindow<'_>, Entity<SessionPane>) {
    let (mut helm, connection) = started(cx);
    let terminals: Rc<RefCell<Vec<FakeTerminal>>> = Rc::default();
    let record = terminals.clone();
    cx.update(|cx| {
        connection.update(cx, |connection, _| {
            connection.serve_terminals(move |attach| {
                let (terminal, handle, events) = FakeTerminal::open(&attach);
                record.borrow_mut().push(terminal);
                (handle, events)
            })
        })
    });
    helm.connect(snapshot);
    cx.run_until_parked();
    let (main, cx) = test_support::open_view(cx, MainView::new);
    let pane = cx.update(|_, cx| main.read(cx).session_pane().clone());
    (
        MainWindow {
            cx,
            helm,
            terminals,
        },
        pane,
    )
}

/// The phase of every stream the pane opened so far.
fn streams(main: &MainWindow) -> Vec<FakePhase> {
    main.terminals
        .borrow_mut()
        .iter_mut()
        .map(FakeTerminal::phase)
        .collect()
}

/// Whether the pane's terminal set is inert, as the set says and as each of its terminals says; `None` with no set.
fn inert(main: &mut MainWindow, pane: &Entity<SessionPane>) -> Option<(bool, Vec<bool>)> {
    main.cx.update(|_, cx| {
        let set = pane.update(cx, |pane, cx| pane.terminal_set(cx))?;
        let set = set.read(cx);
        let terminals = set
            .terminals()
            .map(|terminal| terminal.read(cx).is_inert())
            .collect();
        Some((set.is_inert(), terminals))
    })
}

/// Push session `a`'s row as `fixture`, with the fixture's host in `state`, under the listing `a`, `b`.
fn push_a(main: &mut MainWindow, fixture: Fixture, state: HostStateView) {
    main.helm.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: test_support::meta(&[HostView::key(2).as_str()]),
        upsert: host_in(state).entries,
        remove: Vec::new(),
    });
    push(&mut main.helm, &["a", "b"], &[(fixture, 0)], main.cx);
}

/// The host as the helm reports it while it cannot be reached, with a transport error long enough that the card
/// overflows its area in a window of the app's minimum height: what a card that has to scroll needs.
fn unreachable_at_length() -> HostStateView {
    HostStateView::Unreachable {
        cause: "transport-failure".into(),
        last_error: format!("{REFUSED}; ").repeat(40),
    }
}

/// The window's size in the scrolling tests: wide, and as short as the app's window may be (`MIN_WINDOW_SIZE`).
fn short_window(main: &mut MainWindow) {
    main.cx
        .simulate_resize(size(px(1000.), crate::bootstrap::MIN_WINDOW_SIZE.height));
    test_support::redraw(main.cx);
}

/// The unavailable card's scroll state, kept by the pane for the open session.
fn card_scroll(main: &mut MainWindow, pane: &Entity<SessionPane>) -> gpui::ScrollHandle {
    main.cx
        .update(|_, cx| {
            pane.update(cx, |pane, cx| {
                pane.mounted
                    .current(cx)
                    .as_ref()
                    .map(|mounted| mounted.scroll.clone())
            })
        })
        .expect("a session is open")
}

/// The id of what holds focus once the frames that move focus home have been drawn: a focus the frame no longer
/// tracks is reported lost on the next frame, and the coordinator may rest it on the root for one frame before home is
/// drawn and takes it.
fn settled_focus(main: &mut MainWindow) -> Option<String> {
    for _ in 0..3 {
        test_support::redraw(main.cx);
    }
    focused_id(main.cx)
}

/// The host as the helm reports it once it answers again.
fn connected() -> HostStateView {
    HostStateView::Connected {
        identity: None,
        build_version: "0.40.0".into(),
        old_version: false,
        newer_version: false,
        refresh: RefreshView::Pending,
    }
}

/// `fixture`'s row as the store holds it.
fn row_of(fixture: Fixture) -> SessionRow {
    serde_json::from_value(fixture.entry().value).unwrap()
}

// ---- The terminal or the card --------------------------------------------------------------------------------------

/// R-WHJ9X and R-08DR0. An attach would only meet a host that does not answer. With a stale a open at
/// startup, the pane opens no stream and draws no terminal and no strip; the card, named "Session unavailable", sits
/// between the top row and the details bar with the heading, the explanation and the host's evidence line; the band
/// names a's last-known Running and its age, whose stamp is the viewer's local time (the app's zone pinned five hours
/// west of UTC), and the details bar names neither; the card holds focus. Once the helm lists a as exited, the card
/// speaks of the host alone, so it does not say that a was running right under a band that says Exited.
#[gpui::test]
fn a_session_opened_unreachable_shows_the_card_and_mounts_no_terminal(cx: &mut TestAppContext) {
    let (mut main, pane) = open(cx, fleet(&[a(true), session("b")], unreachable()));
    main.cx.update(|_, cx| local_time::pin(-5 * 3_600, cx));
    test_support::redraw(main.cx);
    assert_eq!(streams(&main), [], "no stream");
    assert_eq!(inert(&mut main, &pane), None, "no terminals mounted");
    assert!(!drawn(main.cx, STRIP_ID), "no tab strip");
    assert_eq!(
        label_of(main.cx, CARD_ID).as_deref(),
        Some("Session unavailable")
    );
    assert_eq!(label_of(main.cx, HEADING_ID).as_deref(), Some(WAITING));
    assert_eq!(
        label_of(main.cx, EXPLANATION_ID).as_deref(),
        Some(
            "buildbox isn't responding. This session was running when last seen. Farhelm keeps trying to reconnect."
        )
    );
    assert_eq!(
        label_of(main.cx, DETAIL_ID),
        Some(format!("buildbox: {REFUSED}"))
    );
    let card = test_support::bounds(main.cx, CARD_ID);
    assert!(card.top() >= test_support::bounds(main.cx, BAND_ID).bottom());
    assert!(
        test_support::bounds(main.cx, BAND_ID).top()
            >= test_support::bounds(main.cx, "session-header").bottom()
    );
    assert!(card.bottom() <= test_support::bounds(main.cx, BAR_ID).top());
    assert_eq!(
        label_of(main.cx, BAND_STATUS_ID).as_deref(),
        Some("Running")
    );
    assert_eq!(
        label_of(main.cx, BAND_AGE_ID).as_deref(),
        Some("Last activity 2025-07-01 18:57:58")
    );
    assert!(
        !drawn(main.cx, STATUS_ID) && !drawn(main.cx, AGE_ID),
        "the bar leaves them to the band"
    );
    assert_eq!(focused_id(main.cx).as_deref(), Some(CARD_ID));

    let exited = a(true).status(json!({"state": "exited", "exit_code": 0}));
    push_a(&mut main, exited, unreachable());
    assert_eq!(
        label_of(main.cx, BAND_STATUS_ID).as_deref(),
        Some("Exited (code 0)")
    );
    assert_eq!(
        label_of(main.cx, EXPLANATION_ID).as_deref(),
        Some("buildbox isn't responding. Farhelm keeps trying to reconnect.")
    );
}

/// R-WHJ9X: "A terminal already open keeps its last screen and tab strip dimmed and inert beneath the card, clearly not
/// live", and R-58N4A gives them back when the host returns. The old card stood
/// over the panes it found and went once the session read fresh (`terminal-multihost.spec.ts`, "supervisor-outage";
/// "focus returns when replay precedes fresh detail"). Specified: with a live and its terminal focused, a push that
/// lists a stale keeps its one stream attached, makes the set and its terminal inert, draws the card over the terminal,
/// and focus, which the inert terminal no longer holds, settles on the card once the frames that send it home are
/// drawn, so a typed key reaches no program, and a press on the page's empty space leaves focus on the card, which is
/// home; a push that lists a reachable again makes the set live again on the same stream, takes the card away, and
/// gives focus back to the terminal without a click.
#[gpui::test]
fn a_session_whose_host_drops_away_keeps_its_terminal_inert_under_the_card(
    cx: &mut TestAppContext,
) {
    let (mut main, pane) = open(cx, fleet(&[a(false), session("b")], connected()));
    main.terminal_live();
    assert_eq!(
        inert(&mut main, &pane),
        Some((false, vec![false])),
        "the premise"
    );

    push_a(&mut main, a(true), unreachable());
    assert_eq!(streams(&main), [FakePhase::Attached], "the terminal stays");
    assert_eq!(inert(&mut main, &pane), Some((true, vec![true])));
    assert!(
        drawn(main.cx, INERT_SCRIM_ID) && drawn(main.cx, CARD_ID),
        "the card over the veiled terminal"
    );
    assert_eq!(settled_focus(&mut main).as_deref(), Some(CARD_ID));
    test_support::keys(main.cx, "x");
    assert_eq!(main.program_input(), 0, "nothing typed reaches the program");
    // A press on the page's empty space sends focus home, which must still be the card, not the inert terminal.
    test_support::click(main.cx, BAND_ID);
    assert_eq!(
        focused_id(main.cx).as_deref(),
        Some(CARD_ID),
        "home is the card"
    );

    push_a(&mut main, a(false), connected());
    assert_eq!(streams(&main), [FakePhase::Attached], "the same stream");
    assert_eq!(inert(&mut main, &pane), Some((false, vec![false])));
    assert!(!drawn(main.cx, CARD_ID));
    assert!(terminal_focused(main.cx), "the terminal takes focus back");
}

/// The terminal beneath the card is inert, the wheel included (R-WHJ9X). A disconnected terminal scrolls its history by
/// wheel whatever its program had asked for (R-VW7J4), so only the scrim keeps a turn over the card from moving the
/// screen that is meant to stay as it was.
///
/// Specified: a terminal with history, whose program took the mouse and whose stream was detached, scrolls under a
/// wheel turn while its host is reachable (the premise). With the card up, the same turn at the same place leaves its
/// text as it was and sends nothing.
#[gpui::test]
fn a_wheel_turn_over_the_card_leaves_the_terminal_beneath_it_alone(cx: &mut TestAppContext) {
    let output =
        |message: serde_json::Value| -> GridOutput { serde_json::from_value(message).unwrap() };
    let (mut main, pane) = open(cx, fleet(&[a(false), session("b")], connected()));
    {
        let mut terminals = main.terminals.borrow_mut();
        let asked = terminals[0].attach();
        let (cols, rows) = (asked.cols, asked.rows);
        let history: Vec<_> = (0..40)
            .map(|line| {
                let text = format!("h{line}");
                json!({"w":false,"r":[[0,text.len(),text,[0,-1,-1]]]})
            })
            .collect();
        let mut replay = test_support::blank_screen(cols, rows);
        replay[0] = output(json!({"t":"hello","cols":cols,"rows":rows,"history_cap":1000}));
        replay.push(output(
            json!({"t":"history","first":0,"rows":history,"cols":cols}),
        ));
        replay.push(output(
            json!({"t":"state","mouse":"click","focus":false,"alt_screen":false,
            "default_fg":null,"default_bg":null,"history_trimmed":false,"exit":null}),
        ));
        for message in replay {
            terminals[0].output(message);
        }
        terminals[0].replay_complete();
    }
    test_support::settle(main.cx);
    main.terminals.borrow_mut()[0].detach(Some(DetachCode::Stalled), DETACH_REASON_STALLED);
    test_support::settle(main.cx);
    let terminal = main.cx.update(|_, cx| {
        let set = pane.update(cx, |pane, cx| pane.terminal_set(cx)).unwrap();
        set.read(cx).terminals().next().unwrap().clone()
    });
    let text = |main: &mut MainWindow| {
        main.cx
            .update(|_, cx| terminal.read(cx).terminal_text(cx))
            .expect("the terminal keeps its screen")
    };
    // Below the detached terminal's status band, over its rows.
    let banner = test_support::bounds(main.cx, STATUS_BANNER_ID);
    let at = gpui::point(banner.center().x, banner.bottom() + px(100.));
    let turn = |main: &mut MainWindow, notches: f32| {
        main.cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Lines(gpui::point(0., notches)),
            ..Default::default()
        });
        test_support::settle(main.cx);
    };
    let bottom = text(&mut main);
    turn(&mut main, 3.);
    assert_ne!(text(&mut main), bottom, "the premise: it scrolls");
    turn(&mut main, -3.);
    assert_eq!(text(&mut main), bottom, "the premise: back at the bottom");
    main.program_input();

    push_a(&mut main, a(true), unreachable());
    assert_eq!(inert(&mut main, &pane), Some((true, vec![true])));
    turn(&mut main, 3.);
    assert_eq!(text(&mut main), bottom, "the kept screen did not move");
    assert_eq!(main.program_input(), 0);
}

/// R-QTNR6: "The terminal never takes focus from a control that holds it", and things the user did
/// not start never take focus (`terminal-multihost.spec.ts`: "focus left on another control is not taken", "recovery
/// does not steal focus"). The card moves focus only off the session's own terminal. Specified: with a live and focus
/// on the details bar's directory field (reached by keyboard), a push that lists a stale and then one
/// that lists it reachable leave focus on that field throughout.
#[gpui::test]
fn focus_elsewhere_stays_as_the_card_comes_and_goes(cx: &mut TestAppContext) {
    let (mut main, _) = open(cx, fleet(&[a(false), session("b")], connected()));
    main.terminal_live();
    assert!(terminal_focused(main.cx));
    main.cx.dispatch_action(FocusNextControl);
    assert_eq!(
        focused_id(main.cx).as_deref(),
        Some(DIRECTORY_ID),
        "the premise"
    );
    push_a(&mut main, a(true), unreachable());
    assert_eq!(focused_id(main.cx).as_deref(), Some(DIRECTORY_ID));
    push_a(&mut main, a(false), connected());
    assert_eq!(focused_id(main.cx).as_deref(), Some(DIRECTORY_ID));
}

/// The old stylesheet hid the terminal's own banner and reconnect surface under the card (`terminal-multihost.spec.ts`:
/// "the terminal's red banner hidden", "no detach banner ever showed"): a host that drops away drops the stream too,
/// and "Session unavailable — reconnecting" under a card that already says why would say it twice. Specified: with a
/// live, gone stale, and its stream dropped into a reconnect, the terminal is reconnecting (the premise) and nothing
/// paints its reconnect card's heading; once a is listed reachable again with the stream still down, the heading is
/// painted once.
#[gpui::test]
fn the_terminals_own_notices_stay_hidden_while_the_card_shows(cx: &mut TestAppContext) {
    const RECONNECTING: &str = "Session unavailable — reconnecting";
    let (mut main, pane) = open(cx, fleet(&[a(false), session("b")], connected()));
    main.terminal_live();
    push_a(&mut main, a(true), unreachable());
    main.terminals.borrow_mut()[0].detach(Some(DetachCode::Other), "host gone");
    test_support::settle(main.cx);
    let reconnecting = main.cx.update(|_, cx| {
        let set = pane.update(cx, |pane, cx| pane.terminal_set(cx))?;
        Some(set.read(cx).agent().read(cx).reconnecting())
    });
    assert_eq!(reconnecting, Some(true), "the premise");
    let count = |main: &mut MainWindow| {
        painted(&frame(main.cx))
            .iter()
            .filter(|text| *text == RECONNECTING)
            .count()
    };
    assert_eq!(count(&mut main), 0);
    push_a(&mut main, a(false), connected());
    assert_eq!(count(&mut main), 1);
}

/// How many times stream `index` was asked to end its reconnect wait early since the last call.
fn reconnect_nows(main: &MainWindow, index: usize) -> usize {
    main.terminals.borrow_mut()[index]
        .received()
        .iter()
        .filter(|request| **request == FakeTerminalRequest::ReconnectNow)
        .count()
}

/// R-58N4A: the open session's terminal retries at once when its host returns. The stream's own retry knows
/// nothing of the host, and after a Suspend its wait had grown to 15 seconds or more, so a user watched "reconnecting"
/// long after Hosts read Connected; the old app nudged its terminals when the session's `unavailable` flag cleared.
/// Specified: with a live, gone stale, and its stream dropped into a reconnect's wait (the premise, with nothing asked
/// of it meanwhile), a push that lists a reachable asks the stream once to end its wait; a later sync of the pane (a
/// is chosen again) asks nothing more.
#[gpui::test]
fn a_host_that_answers_again_reattaches_the_open_terminal_at_once(cx: &mut TestAppContext) {
    let (mut main, _) = open(cx, fleet(&[a(false), session("b")], connected()));
    main.terminal_live();
    push_a(&mut main, a(true), unreachable());
    main.terminals.borrow_mut()[0].detach(Some(DetachCode::Other), "host gone");
    test_support::settle(main.cx);
    assert_eq!(streams(&main), [FakePhase::Reconnecting], "the premise");
    assert_eq!(reconnect_nows(&main, 0), 0, "the premise");
    push_a(&mut main, a(false), connected());
    assert_eq!(reconnect_nows(&main, 0), 1);
    test_support::click(main.cx, "session-row-a");
    assert_eq!(reconnect_nows(&main, 0), 0, "once");
}

/// The nudge answers the open session's own row turning fresh, never a change of session: leaving a stale session for
/// a reachable one is not its host answering, and a pane that read the edge before dropping the old terminals would
/// dial a host that is still away. Specified: with a gone stale and its stream in a reconnect's wait (the premise), a
/// click opens the fresh b; a's stream is closed and was never asked to end its wait.
#[gpui::test]
fn a_change_of_session_asks_no_terminal_to_reattach(cx: &mut TestAppContext) {
    let (mut main, _) = open(cx, fleet(&[a(false), session("b")], connected()));
    main.terminal_live();
    push_a(&mut main, a(true), unreachable());
    main.terminals.borrow_mut()[0].detach(Some(DetachCode::Other), "host gone");
    test_support::settle(main.cx);
    assert_eq!(streams(&main), [FakePhase::Reconnecting], "the premise");
    test_support::click(main.cx, "session-row-b");
    assert_eq!(streams(&main)[0], FakePhase::Closed);
    assert_eq!(reconnect_nows(&main, 0), 0);
}

/// Opening a stale row mounts no editor. Copy must still recover the exact draft behind
/// its escaped spelling, follow the selection and give focus back when the host answers.
#[gpui::test]
fn offline_copy_follows_the_session_without_an_editor(cx: &mut TestAppContext) {
    use crate::drafts::{Kept, PromptDraft, keep_prompt};
    let (mut main, _) = open(cx, fleet(&[session("b").stale(), a(true)], unreachable()));
    let text = " first\nx\u{202e}y\t ";
    main.cx.update(|_, cx| {
        keep_prompt(
            "a",
            PromptDraft {
                draft: Kept {
                    text: text.into(),
                    ..Default::default()
                },
                ..Default::default()
            },
            cx,
        );
    });
    let copy = "offline-1-a-5-draft-copy";
    assert!(drawn(main.cx, CARD_ID));
    assert!(!drawn(main.cx, copy));
    test_support::click(main.cx, "session-row-a");
    assert_eq!(streams(&main), []);
    assert_eq!(
        label_of(main.cx, "offline-1-a-5-draft-status").as_deref(),
        Some("Unsent draft")
    );
    let label = label_of(main.cx, "offline-1-a-5-draft").unwrap();
    assert!(label.contains("first\nx<U+202E>y"), "{label}");
    test_support::click(main.cx, copy);
    assert_eq!(
        main.cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(text)
    );
    assert_eq!(settled_focus(&mut main).as_deref(), Some(copy));
    push_a(&mut main, a(false), connected());
    assert!(!drawn(main.cx, copy));
    assert_eq!(streams(&main), [FakePhase::Attaching]);
    assert!(terminal_focused(main.cx));
}

/// A file alone is still at risk on Quit. Show the count without offering
/// to copy an empty string or treating a host path as local message text.
#[gpui::test]
fn offline_file_only_draft_has_no_copy_button(cx: &mut TestAppContext) {
    let (main, _) = open(cx, fleet(&[session("b").stale(), a(true)], unreachable()));
    main.cx.update(|_, cx| {
        let draft = crate::drafts::PromptDraft {
            attachments: vec![(HostText::from_host("notes"), "/host/notes".into())],
            ..Default::default()
        };
        crate::drafts::keep_prompt("a", draft, cx);
        assert_eq!(crate::drafts::unfinished(cx), ["a"]);
    });
    test_support::click(main.cx, "session-row-a");
    assert_eq!(
        label_of(main.cx, "offline-1-a-5-draft-status").as_deref(),
        Some("Unsent draft. 1 attached file isn't available offline.")
    );
    assert!(!drawn(main.cx, "offline-1-a-5-draft-copy"));
    assert!(streams(&main).is_empty());
}

/// A failed launch can have no delivery evidence. Keep one copy and warn before
/// resending until the host rules delivery out, even with no stream to ask.
#[gpui::test]
fn offline_first_message_tracks_delivery_evidence(cx: &mut TestAppContext) {
    // A captured conversation would be evidence of startup on ordinary exit.
    let failed = a(true)
        .status(json!({"state": "exited", "exit_code": 1}))
        .restart_offer("not_captured");
    assert!(crate::drafts::offers_first_message(&row_of(failed.clone())));
    let (main, _) = open(cx, fleet(&[failed], unreachable()));
    assert!(drawn(main.cx, CARD_ID));
    main.cx
        .update(|_, cx| crate::drafts::keep_initial("a", "launch text".into(), cx));
    test_support::redraw(main.cx);
    assert!(!drawn(main.cx, "copy-first-message"));
    let status = "offline-1-a-5-first-status";
    assert!(
        label_of(main.cx, status)
            .unwrap()
            .contains("Check before sending")
    );
    test_support::click(main.cx, "offline-1-a-5-first-copy");
    assert_eq!(
        main.cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("launch text")
    );
    main.cx.update(|_, cx| {
        crate::drafts::last_queue("a", cx)
            .unwrap()
            .borrow_mut()
            .observe_initial("run", None, Some(false), cx);
    });
    test_support::redraw(main.cx);
    assert_eq!(
        label_of(main.cx, status).as_deref(),
        Some("Your first message wasn't delivered.")
    );
    assert_eq!(streams(&main), []);
}

/// A session opened unreachable has no terminal only until its host answers; then it is opened as any other, with its
/// terminal home. Specified: from a stale a (no stream), a push that lists a reachable opens one stream, attaching,
/// takes the card and the band away, and the new terminal takes focus from the card that held it.
#[gpui::test]
fn a_session_opened_unreachable_mounts_its_terminal_when_the_host_answers(cx: &mut TestAppContext) {
    let (mut main, _) = open(cx, fleet(&[a(true), session("b")], unreachable()));
    assert_eq!(streams(&main), [], "the premise");
    push_a(&mut main, a(false), connected());
    assert_eq!(streams(&main), [FakePhase::Attaching]);
    assert!(!drawn(main.cx, CARD_ID) && !drawn(main.cx, BAND_ID));
    assert!(terminal_focused(main.cx));
}

/// The inert terminal holds no focus, so focus that would come back to it goes home instead, and home is the card.
/// A layer opened from the terminal returns focus to the terminal when it closes, and the host can drop while it is
/// open, when nothing the pane does can move focus (it is inside the layer). Without that fallback focus would land on
/// a terminal that takes no key, and nothing would move it off. Specified: in a window of the app's minimum height,
/// with diagnostics long enough that the card scrolls, a live and its terminal focused (asserted, since that makes the
/// terminal the question's opener), the Delete shortcut opens the
/// header's Delete question (its focus restores to the terminal); a push lists a stale; the question's Cancel closes
/// it; focus settles on the card, and Page Down, which only the card's stop takes, scrolls the card's region.
#[gpui::test]
fn a_layer_closed_after_the_host_drops_leaves_focus_on_the_card(cx: &mut TestAppContext) {
    let (mut main, pane) = open(cx, fleet(&[a(false), session("b")], connected()));
    short_window(&mut main);
    main.terminal_live();
    assert!(
        terminal_focused(main.cx),
        "the premise: the terminal holds focus, so it is the question's opener"
    );
    test_support::keys(main.cx, DELETE_SESSION_CHORD);
    assert!(
        drawn(main.cx, "prompt-cancel"),
        "the premise: the question is open"
    );
    push_a(&mut main, a(true), unreachable_at_length());
    assert!(
        drawn(main.cx, "prompt-cancel"),
        "the premise: the question stays open"
    );
    test_support::click(main.cx, "prompt-cancel");
    assert_eq!(settled_focus(&mut main).as_deref(), Some(CARD_ID));
    let scroll = card_scroll(&mut main, &pane);
    assert!(
        scroll.max_offset().y > px(0.),
        "the premise: the card can scroll"
    );
    test_support::keys(main.cx, "pagedown");
    assert!(scroll.offset().y < px(0.), "Page Down reached the card");
}

/// A tab the set learns about while the card shows is made inert at once, and the set's notice of it must not make
/// its terminals home again: the pane's home rule is the whole session's, card included. Specified: with a live and its
/// terminal focused, a push lists a stale (focus settles on the card), then a push lists it stale with a tab; the set
/// and both its terminals are inert, focus is still on the card, and a press on the page's empty space, which sends
/// focus home, leaves it on the card.
#[gpui::test]
fn a_tab_that_arrives_under_the_card_leaves_focus_on_the_card(cx: &mut TestAppContext) {
    let (mut main, pane) = open(cx, fleet(&[a(false), session("b")], connected()));
    main.terminal_live();
    push_a(&mut main, a(true), unreachable());
    assert_eq!(
        settled_focus(&mut main).as_deref(),
        Some(CARD_ID),
        "the premise"
    );
    push(&mut main.helm, &["a", "b"], &[(a(true), 1)], main.cx);
    assert_eq!(inert(&mut main, &pane), Some((true, vec![true, true])));
    assert_eq!(settled_focus(&mut main).as_deref(), Some(CARD_ID));
    test_support::click(main.cx, BAND_ID);
    assert_eq!(settled_focus(&mut main).as_deref(), Some(CARD_ID));
}

/// R-CAC7H: "Choosing a session, including the one already selected, focuses" what is home, and
/// for a session on an unreachable host that is the card. Specified: with the reachable b open and its terminal
/// focused, a click on stale a's row opens a with no terminal and focus on the card, not on the row that was clicked.
#[gpui::test]
fn choosing_an_unreachable_session_focuses_its_card(cx: &mut TestAppContext) {
    let (main, _) = open(cx, fleet(&[session("b"), a(true)], connected()));
    test_support::click(main.cx, "session-row-a");
    assert!(
        drawn(main.cx, CARD_ID),
        "the premise: a is open on its card"
    );
    assert_eq!(focused_id(main.cx).as_deref(), Some(CARD_ID));
}

/// The follower tells a stale row from no row at all, because the two differ in what the pane does with the terminals:
/// a stale row shows the card over them, inert; no row (the moment between the helm removing a Replace's source and
/// its reply, while the selection stays on the source) shows no card, so the terminals must not stay inert under
/// nothing. Neither is reachable, so a follower that only knew reachability would not notice the step from one to the
/// other. Specified: with a live, a push lists it stale (the set inert); the header's Replace is confirmed and left
/// unanswered; a push removes a and lists its replacement n; a stays selected (the premise), no card is drawn, and the
/// set is live again.
#[gpui::test]
fn a_stale_row_that_goes_away_leaves_no_inert_terminal_under_nothing(cx: &mut TestAppContext) {
    let (mut main, pane) = open(cx, fleet(&[a(false), session("b")], connected()));
    main.terminal_live();
    push_a(&mut main, a(true), unreachable());
    assert_eq!(
        inert(&mut main, &pane),
        Some((true, vec![true])),
        "the premise"
    );
    test_support::click(main.cx, "session-header-replace");
    test_support::click(main.cx, "prompt-confirm");
    for command in main.helm.commands() {
        if !command.path.ends_with("/replace") {
            main.helm.reply(command.id, 200, None);
        }
    }
    main.helm.push(change(
        listing_meta(&["n", "b"], 2, false),
        &[session("n")],
        &["a"],
    ));
    test_support::settle(main.cx);
    assert_eq!(
        main.cx
            .update(|_, cx| crate::local_state::selected(cx))
            .as_deref(),
        Some("a"),
        "the premise: the source stays open"
    );
    assert!(!drawn(main.cx, CARD_ID));
    assert_eq!(inert(&mut main, &pane), Some((false, vec![false])));
}

/// Background probes can't start a missing service. Wait through the initial attempts,
/// then explain Update without a spinner, even while the menu gives way to Update progress.
#[gpui::test]
fn a_stopped_remote_supervisor_keeps_update_advice_during_update(cx: &mut TestAppContext) {
    use crate::hosts::tests::{connecting, progress, remote_down, run};
    use farhelm_proto::provisioning::{ProvisioningOperation, RunStatus};

    let error = "Farhelm is not running on the remote host";
    let mut initial = fleet(&[a(true), session("b")], connecting(2, Some(error)));
    initial.push(progress(&[]));
    let (mut main, pane) = open(cx, initial);
    assert_eq!(label_of(main.cx, HEADING_ID).as_deref(), Some(CONNECTING));
    assert!(
        !label_of(main.cx, EXPLANATION_ID)
            .unwrap()
            .contains("Update")
    );
    let detail = label_of(main.cx, DETAIL_ID).unwrap();
    assert!(detail.contains(error) && !detail.contains("Update"));
    assert!(main.cx.update(|_, cx| pane.read(cx).spinner.is_some()));

    push_a(&mut main, a(true), remote_down());
    let check = |main: &mut MainWindow| {
        assert_eq!(
            label_of(main.cx, HEADING_ID).as_deref(),
            Some("Session unavailable — host isn't running Farhelm")
        );
        assert_eq!(
            label_of(main.cx, EXPLANATION_ID).as_deref(),
            Some(
                "Farhelm isn't running on this host. Choose Update from its menu in Hosts to start it."
            )
        );
        assert!(label_of(main.cx, DETAIL_ID).unwrap().contains(error));
        // Someone may have started Farhelm on the remote host by hand.
        assert!(drawn(main.cx, TRY_NOW_ID));
        assert!(drawn(main.cx, OPEN_HOSTS_ID));
        assert!(!main.cx.update(|_, cx| pane.read(cx).spinner.is_some()));
    };
    check(&mut main);
    let running = progress(&[run(2, ProvisioningOperation::Update, RunStatus::Running)]);
    main.helm.push(CollectionChanges {
        collection: running.collection,
        meta: running.meta,
        upsert: running.entries,
        remove: Vec::new(),
    });
    test_support::settle(main.cx);
    assert!(drawn(main.cx, "host-attention-progress-2"));
    check(&mut main);
}

/// A provider answer can change without any change in connection progress or the
/// session listing. The card must stop its animation immediately, keep the diagnostic
/// and last-known status, and resume ordinary advice when the answer is withdrawn.
/// A manual retry that discovers the loss still needs a visible result even
/// though the only remaining remedy is to delete the host.
#[gpui::test]
fn the_card_follows_missing_evidence_within_a_connection_phase(cx: &mut TestAppContext) {
    use crate::session_list::environment_tests::{push_host, registry};
    for (provider, owned, noun) in [
        (Provider::Sandbox, false, "sandbox"),
        (Provider::Sandbox, true, "sandbox"),
        (Provider::Container, true, "container"),
    ] {
        let mut app = cx.new_app();
        let mut host =
            environment_host(provider, crate::hosts::tests::connecting(2, Some(REFUSED)));
        host.is_session_owned = owned;
        let mut initial = snapshot(&[(a(true), 0)], false);
        initial.push(registry(&host));
        let (mut main, pane) = open(&mut app, initial);
        assert_eq!(label_of(main.cx, HEADING_ID).as_deref(), Some(CONNECTING));
        assert!(main.cx.update(|_, cx| pane.read(cx).spinner.is_some()));

        let environment = host.environment.as_mut().unwrap();
        environment.running_state = farhelm_proto::EnvironmentRunningState::NotRunning;
        environment.confirmed_missing = true;
        for state in [host.state.clone(), unreachable()] {
            host.state = state;
            push_host(&mut main.helm, &host, main.cx);
            assert_eq!(
                label_of(main.cx, HEADING_ID),
                Some(format!("Session unavailable — {noun} no longer exists"))
            );
            assert_eq!(
                label_of(main.cx, EXPLANATION_ID),
                Some(format!(
                    "In Hosts, open this host’s menu and choose Delete {noun}."
                ))
            );
            assert!(label_of(main.cx, DETAIL_ID).unwrap().contains(REFUSED));
            assert!(drawn(main.cx, BAND_STATUS_ID));
            assert!(!drawn(main.cx, TRY_NOW_ID));
            assert!(drawn(main.cx, OPEN_HOSTS_ID));
            assert!(!main.cx.update(|_, cx| pane.read(cx).spinner.is_some()));
        }

        host.retry_probe = Some(RetryProbe::Failed);
        push_host(&mut main.helm, &host, main.cx);
        assert!(!drawn(main.cx, TRY_NOW_ID));
        assert_eq!(
            label_of(main.cx, EXPLANATION_ID),
            Some(format!(
                "In Hosts, open this host’s menu and choose Delete {noun}. The last manual attempt couldn't connect."
            ))
        );

        let environment = host.environment.as_mut().unwrap();
        environment.running_state = farhelm_proto::EnvironmentRunningState::Uncertain;
        environment.confirmed_missing = false;
        push_host(&mut main.helm, &host, main.cx);
        assert!(!drawn(main.cx, OPEN_HOSTS_ID));
        assert_eq!(label_of(main.cx, HEADING_ID).as_deref(), Some(WAITING));
        assert!(
            label_of(main.cx, EXPLANATION_ID)
                .unwrap()
                .contains("keeps trying")
        );
        assert!(main.cx.update(|_, cx| pane.read(cx).spinner.is_some()));
        assert!(streams(&main).is_empty());
    }
}

/// The ordinary card's heading carries a spinner, which turns while the card shows, as the pane's other spinners
/// do: through the pane's one spinner, which redraws the pane at the ticker's steps. Nothing else here moves: the list
/// is not drawn, a stale row's mark holds still, the bar leaves the stale session's status out, and the clocks' 30
/// seconds are far away. Specified: in an active window drawing the pane alone, with a stale idle session open on its
/// card, a second redraws the pane at least once; the same window made inactive, which stops the spinner, then
/// redraws it not once in a second, so the redraws were the spinner's.
#[gpui::test]
fn the_cards_spinner_turns(cx: &mut TestAppContext) {
    use super::details_tests::PaneOnly;
    let (mut fake, _connection) = started(cx);
    fake.connect(fleet(
        &[a(true).status(json!({"state": "idle"}))],
        unreachable(),
    ));
    cx.run_until_parked();
    let (_view, cx) = test_support::open_view(cx, PaneOnly::new);
    assert!(drawn(cx, CARD_ID), "the premise: the card shows");
    cx.update(|_, cx| render_count::reset(cx));
    test_support::advance(cx, Duration::from_secs(1));
    assert!(cx.update(|_, cx| render_count::count("session-pane", cx)) > 0);
    // The baseline: the same window inactive, where the spinner stands still, draws the pane not once in a second.
    cx.deactivate_window();
    test_support::settle(cx);
    cx.update(|_, cx| render_count::reset(cx));
    test_support::advance(cx, Duration::from_secs(1));
    assert_eq!(
        cx.update(|_, cx| render_count::count("session-pane", cx)),
        0,
        "the baseline: nothing else redraws the pane"
    );
}

/// The band's age moves on by itself, through the ticker's 30-second clock, which the pane holds for the band as it
/// does for the details bar's age; the bar leaves a stale session's age out, so the band is the only age the pane
/// draws then. Specified: in an inactive window drawing the pane alone (so the card's spinner stands still and the
/// list's rows hold no clock), with a stale idle session 59 minutes 40 seconds old, the band paints `59m`; 29 seconds
/// redraw the pane not once; the 30th redraws it (counted before any frame the test draws), and the band then paints
/// `1h`.
#[gpui::test]
fn the_bands_age_moves_on_with_the_shared_clock(cx: &mut TestAppContext) {
    use super::details_tests::{PaneOnly, painted_within};
    let row = a(true)
        .status(json!({"state": "idle"}))
        .activity(TEST_NOW - (59 * 60 + 40));
    let (mut fake, _connection) = started(cx);
    fake.connect(fleet(&[row], unreachable()));
    cx.run_until_parked();
    let (_view, cx) = test_support::open_view(cx, PaneOnly::new);
    assert_eq!(
        painted_within(&frame(cx), BAND_AGE_ID),
        ["59m"],
        "the premise"
    );
    cx.deactivate_window();
    test_support::settle(cx);
    cx.update(|_, cx| render_count::reset(cx));
    test_support::advance(cx, Duration::from_secs(29));
    assert_eq!(
        cx.update(|_, cx| render_count::count("session-pane", cx)),
        0,
        "the premise: nothing else redraws the pane"
    );
    test_support::advance(cx, Duration::from_secs(1));
    assert!(
        cx.update(|_, cx| render_count::count("session-pane", cx)) > 0,
        "the clock redrew the pane"
    );
    assert_eq!(painted_within(&frame(cx), BAND_AGE_ID), ["1h"]);
}

/// R-58N4A: "A rebooted session still shows its interrupted card", and stale beats interrupted only while the host is
/// away. The retained terminal belonged to a run the reboot ended, so it must go when the host answers with the
/// session interrupted, and focus must pass from the unavailable card to the interrupted one without falling through:
/// the two cards share one focus handle for that. Specified: with a live and its terminal focused, a push lists a stale
/// (focus settles on the card, on the pane's card handle); a push then lists a reachable and interrupted: the one
/// stream is closed, no terminals are mounted, the interrupted card shows and the unavailable card does not, and focus
/// is on the interrupted card, still on the same handle.
#[gpui::test]
fn a_host_back_with_the_session_interrupted_hands_focus_to_the_interrupted_card(
    cx: &mut TestAppContext,
) {
    let (mut main, pane) = open(cx, fleet(&[a(false), session("b")], connected()));
    main.terminal_live();
    push_a(&mut main, a(true), unreachable());
    assert_eq!(
        settled_focus(&mut main).as_deref(),
        Some(CARD_ID),
        "the premise"
    );
    let handle = main
        .cx
        .update(|_, cx| {
            pane.update(cx, |pane, cx| {
                pane.mounted
                    .current(cx)
                    .as_ref()
                    .map(|mounted| mounted.card_focus.clone())
            })
        })
        .expect("a session is open");
    assert!(
        test_support::focused(main.cx, &handle),
        "the premise: the cards' handle"
    );

    push_a(
        &mut main,
        a(false).status(json!({"state": "interrupted"})),
        connected(),
    );
    assert_eq!(
        streams(&main),
        [FakePhase::Closed],
        "the retained terminal goes"
    );
    assert_eq!(inert(&mut main, &pane), None, "no terminals mounted");
    assert!(drawn(main.cx, "session-interrupted-card") && !drawn(main.cx, CARD_ID));
    assert_eq!(
        settled_focus(&mut main).as_deref(),
        Some("session-interrupted-card")
    );
    assert!(test_support::focused(main.cx, &handle), "the same handle");
}

/// The card holds focus but no action of its own, so Escape there must do nothing, and a header question asked from
/// the card returns focus home on Escape, which is the card while it shows (`returns_home_on_escape`), a path through
/// the layer manager that Cancel does not take. Specified: with a stale a open and its card focused, Escape opens and
/// closes nothing and leaves focus on the card; the Delete shortcut asks the header's question, and Escape closes it
/// with focus back on the card.
#[gpui::test]
fn escape_at_the_card_does_nothing_and_a_question_escaped_returns_to_it(cx: &mut TestAppContext) {
    let (mut main, _) = open(cx, fleet(&[a(true), session("b")], unreachable()));
    assert_eq!(
        settled_focus(&mut main).as_deref(),
        Some(CARD_ID),
        "the premise"
    );
    test_support::keys(main.cx, "escape");
    assert!(!test_support::any_open(main.cx));
    assert_eq!(settled_focus(&mut main).as_deref(), Some(CARD_ID));
    test_support::keys(main.cx, DELETE_SESSION_CHORD);
    assert!(
        drawn(main.cx, "prompt-cancel"),
        "the premise: the question is open"
    );
    test_support::keys(main.cx, "escape");
    assert!(!drawn(main.cx, "prompt-cancel"));
    assert_eq!(settled_focus(&mut main).as_deref(), Some(CARD_ID));
}

/// A reset throws away everything the window held from the helm but the selection (R-J5DDH,
/// R-TQH4R), so the inert terminals of the session that went stale go with the old UI session, and the new one opens
/// the session as any session opened while its host is away: with no terminals. Specified: with a live, then stale
/// (the set inert), the channel breaks and reconnects with a snapshot that lists a stale; a is still selected, the old
/// stream is closed and no new one opens, no terminals are mounted, and the card shows and holds focus.
#[gpui::test]
fn a_reset_while_stale_mounts_no_terminal(cx: &mut TestAppContext) {
    let (mut main, pane) = open(cx, fleet(&[a(false), session("b")], connected()));
    main.terminal_live();
    push_a(&mut main, a(true), unreachable());
    assert_eq!(
        inert(&mut main, &pane),
        Some((true, vec![true])),
        "the premise"
    );
    main.helm.break_channel();
    test_support::settle(main.cx);
    main.helm
        .connect(fleet(&[a(true), session("b")], unreachable()));
    test_support::settle(main.cx);
    assert_eq!(
        main.cx
            .update(|_, cx| crate::local_state::selected(cx))
            .as_deref(),
        Some("a")
    );
    assert_eq!(streams(&main), [FakePhase::Closed]);
    assert_eq!(inert(&mut main, &pane), None);
    assert!(drawn(main.cx, CARD_ID));
    assert_eq!(settled_focus(&mut main).as_deref(), Some(CARD_ID));
}

// ---- The card as a scroll stop -------------------------------------------------------------------------------------

/// The old card was a keyboard stop so that "a short terminal area never makes reading a long remedy depend on a
/// pointer" (`terminal-multihost.spec.ts`, "stale-session-metadata-view": Shift+Tab from the first copy field reaches
/// the notice, and End and Home scroll it). Specified: in a window of the app's minimum height, with diagnostics long
/// enough that the card overflows its area (the premise, asserted), and focus on the details bar's directory field (its
/// premise asserted too), Shift+Tab goes through Try now to the card. End scrolls to the end and Home back to the top.
#[gpui::test]
fn the_card_is_a_scroll_stop_that_tab_reaches(cx: &mut TestAppContext) {
    let (mut main, pane) = open(cx, fleet(&[a(true), session("b")], unreachable_at_length()));
    short_window(&mut main);
    let scroll = card_scroll(&mut main, &pane);
    assert!(
        scroll.max_offset().y > px(0.),
        "the premise: the card overflows its area"
    );
    assert_eq!(settled_focus(&mut main).as_deref(), Some(CARD_ID));
    main.cx.dispatch_action(FocusNextControl);
    assert_eq!(focused_id(main.cx).as_deref(), Some(TRY_NOW_ID));
    main.cx.dispatch_action(FocusNextControl);
    assert_eq!(
        focused_id(main.cx).as_deref(),
        Some(DIRECTORY_ID),
        "the premise: focus is on the directory field"
    );
    main.cx.dispatch_action(FocusPreviousControl);
    assert_eq!(focused_id(main.cx).as_deref(), Some(TRY_NOW_ID));
    main.cx.dispatch_action(FocusPreviousControl);
    assert_eq!(focused_id(main.cx).as_deref(), Some(CARD_ID));
    test_support::keys(main.cx, "end");
    assert_eq!(scroll.offset().y, -scroll.max_offset().y);
    test_support::keys(main.cx, "home");
    assert_eq!(scroll.offset().y, px(0.));
}

// ---- Try now -------------------------------------------------------------------------------------------------------

/// Reading the end of the diagnostic leaves focus on Try now. The first
/// Enter should show the hidden action without sending a connection request.
#[gpui::test]
fn enter_reveals_a_hidden_try_now_before_retrying(cx: &mut TestAppContext) {
    let (mut main, pane) = open(cx, fleet(&[a(true)], unreachable_at_length()));
    short_window(&mut main);
    let scroll = card_scroll(&mut main, &pane);
    assert_eq!(settled_focus(&mut main).as_deref(), Some(CARD_ID));
    main.cx.dispatch_action(FocusNextControl);
    main.helm.commands();
    test_support::keys(main.cx, "end");
    assert_eq!(focused_id(main.cx).as_deref(), Some(TRY_NOW_ID));
    assert!(!test_support::bounds(main.cx, TRY_NOW_ID).intersects(&scroll.bounds()));
    test_support::keys(main.cx, "enter");
    assert!(main.helm.commands().is_empty());
    assert!(test_support::bounds(main.cx, TRY_NOW_ID).intersects(&scroll.bounds()));
    test_support::keys(main.cx, "enter");
    test_support::one_command(
        &mut main.helm,
        farhelm_helm_client::Method::Post,
        "/api/hosts/2/retry",
    );
}

/// The menu and the card act on the same host. Both must give the same reason
/// for waiting after the request settles and while other work blocks Retry.
#[gpui::test]
fn try_now_shares_retry_availability(cx: &mut TestAppContext) {
    use crate::hosts::tests::{progress, run};
    use crate::session_list::environment_tests::registry;
    use farhelm_proto::provisioning::{ProvisioningOperation, RunStatus};

    for (probe, updating, work, reason) in [
        (
            Some(RetryProbe::Running),
            false,
            None,
            "Already trying to connect to this host",
        ),
        (None, true, None, "Available when the update finishes"),
        (
            None,
            false,
            Some((Work::Save, OpKey::host("2"))),
            crate::hosts::HOST_WORK_PENDING,
        ),
        (
            None,
            false,
            Some((Work::Launch, OpKey::new_launch())),
            crate::session_list::menu::LAUNCH_PENDING,
        ),
    ] {
        let mut app = cx.new_app();
        let mut host = known(unreachable());
        host.retry_probe = probe;
        let mut initial = snapshot(&[(a(true), 0)], false);
        initial.push(registry(&host));
        if updating {
            initial.push(progress(&[run(
                2,
                ProvisioningOperation::Update,
                RunStatus::Running,
            )]));
        }
        let (mut main, _) = open(&mut app, initial);
        main.cx.simulate_resize(size(px(1600.), px(1000.)));
        test_support::settle(main.cx);
        main.helm.commands();
        if let Some((work, key)) = work {
            start_work(&mut main.helm, main.cx, work, key);
        }
        let label = if probe.is_some() {
            "Trying now…"
        } else {
            "Try now"
        };
        for (id, name) in [(TRY_NOW_ID, label), ("host-menu-retry", "Retry")] {
            if id == "host-menu-retry" {
                test_support::click(main.cx, "hosts-panel-toggle");
                if probe.is_some() {
                    assert_eq!(
                        label_of(main.cx, "host-status-2").as_deref(),
                        Some("Unreachable, trying now…")
                    );
                }
                test_support::click(main.cx, "host-menu-toggle-2");
            }
            let node = frame(main.cx)
                .into_iter()
                .find(|node| node.element_id.as_deref() == Some(id))
                .expect(id);
            assert!(node.disabled, "{id} should wait: {reason}");
            // A launch keeps the open menu in place. Only host work replaces
            // Retry's description, so only then can the name omit the reason.
            if id == "host-menu-retry" && reason != crate::session_list::menu::LAUNCH_PENDING {
                assert_eq!(label_of(main.cx, id).as_deref(), Some(name));
                assert_eq!(
                    test_support::spoken_description(main.cx, name).as_deref(),
                    Some(reason)
                );
            } else {
                assert_eq!(
                    label_of(main.cx, id),
                    Some(crate::components::unavailable_name(name, reason))
                );
            }
            assert_eq!(hover_help(main.cx, id).as_deref(), Some(reason));
            test_support::click(main.cx, id);
            assert!(main.helm.commands().is_empty());
        }
    }
}

/// A retry belongs to the connection the user saw. A host can be replaced
/// under a held click without the button or its label moving at all.
#[gpui::test]
fn a_held_try_now_cannot_retry_a_replaced_connection(cx: &mut TestAppContext) {
    use crate::session_list::environment_tests::{push_host, registry};
    let mut host = known(unreachable());
    let mut initial = snapshot(&[(a(true), 0)], false);
    initial.push(registry(&host));
    let (mut main, _) = open(cx, initial);
    test_support::show_next_frame(main.cx);
    assert_eq!(label_of(main.cx, TRY_NOW_ID).as_deref(), Some("Try now"));
    let at = test_support::center(main.cx, TRY_NOW_ID);
    main.helm.commands();
    main.cx
        .simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    host.incarnation += 1;
    push_host(&mut main.helm, &host, main.cx);
    test_support::show_next_frame(main.cx);
    assert!(test_support::bounds(main.cx, TRY_NOW_ID).contains(&at));
    main.cx
        .simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    test_support::settle(main.cx);
    assert!(main.helm.commands().is_empty());
    test_support::click(main.cx, TRY_NOW_ID);
    test_support::one_command(
        &mut main.helm,
        farhelm_helm_client::Method::Post,
        "/api/hosts/2/retry",
    );
}

/// A successful POST only starts the dial. Keep keyboard focus on Try now
/// and ignore Enter until a host push settles the attempt. An unchanged dial
/// error must still leave evidence of the new failure and allow another press.
#[gpui::test]
fn try_now_keeps_focus_until_the_probe_settles(cx: &mut TestAppContext) {
    use crate::session_list::environment_tests::{push_host, registry};
    let mut host = known(unreachable());
    let mut initial = snapshot(&[(a(true), 0)], false);
    initial.push(registry(&host));
    let (mut main, _) = open(cx, initial);
    assert_eq!(settled_focus(&mut main).as_deref(), Some(CARD_ID));
    main.cx.dispatch_action(FocusNextControl);
    assert_eq!(focused_id(main.cx).as_deref(), Some(TRY_NOW_ID));
    main.helm.commands();
    test_support::keys(main.cx, "enter");
    let (id, _) = test_support::one_command(
        &mut main.helm,
        farhelm_helm_client::Method::Post,
        "/api/hosts/2/retry",
    );
    host.retry_probe = Some(RetryProbe::Running);
    push_host(&mut main.helm, &host, main.cx);
    main.helm.reply(id, 200, Some(json!({})));
    test_support::settle(main.cx);
    assert_eq!(settled_focus(&mut main).as_deref(), Some(TRY_NOW_ID));
    assert!(
        label_of(main.cx, TRY_NOW_ID)
            .unwrap()
            .starts_with("Trying now…")
    );
    test_support::keys(main.cx, "enter");
    assert!(main.helm.commands().is_empty());

    host.retry_probe = Some(RetryProbe::Failed);
    push_host(&mut main.helm, &host, main.cx);
    assert_eq!(focused_id(main.cx).as_deref(), Some(TRY_NOW_ID));
    assert_eq!(label_of(main.cx, TRY_NOW_ID).as_deref(), Some("Try now"));
    assert!(
        label_of(main.cx, EXPLANATION_ID)
            .unwrap()
            .contains("last manual attempt")
    );
    assert!(label_of(main.cx, DETAIL_ID).unwrap().contains(REFUSED));
    test_support::keys(main.cx, "enter");
    test_support::one_command(
        &mut main.helm,
        farhelm_helm_client::Method::Post,
        "/api/hosts/2/retry",
    );
}

/// The host can refuse a request before it has even tried to connect. Show
/// that refusal in its own dialog even though the Hosts panel is closed.
#[gpui::test]
fn try_now_uses_the_host_refusal_dialog(cx: &mut TestAppContext) {
    let (mut main, _) = open(cx, fleet(&[a(true), session("b")], unreachable()));
    assert_eq!(label_of(main.cx, TRY_NOW_ID).as_deref(), Some("Try now"));
    main.helm.commands();
    test_support::click(main.cx, TRY_NOW_ID);
    let (id, body) = test_support::one_command(
        &mut main.helm,
        farhelm_helm_client::Method::Post,
        "/api/hosts/2/retry",
    );
    assert_eq!(body, json!(null));
    let reason = "This host is busy with another operation. Try again after it finishes.";
    main.helm.reply(id, 409, Some(json!(reason)));
    test_support::settle(main.cx);
    assert_eq!(
        label_of(main.cx, "host-refusal-reason").as_deref(),
        Some(reason)
    );
    assert_eq!(focused_id(main.cx).as_deref(), Some("host-refusal-done"));
}

/// A late refusal belongs to the host. Switching sessions before it arrives
/// should leave the new session usable and point to the error in Hosts.
#[gpui::test]
fn a_late_try_now_refusal_points_to_hosts(cx: &mut TestAppContext) {
    let (mut main, _) = open(cx, fleet(&[a(true), session("b")], unreachable()));
    main.helm.commands();
    test_support::click(main.cx, TRY_NOW_ID);
    let (id, _) = test_support::one_command(
        &mut main.helm,
        farhelm_helm_client::Method::Post,
        "/api/hosts/2/retry",
    );
    test_support::click(main.cx, "session-row-b");
    assert_eq!(
        main.cx
            .update(|_, cx| crate::local_state::selected(cx))
            .as_deref(),
        Some("b")
    );
    main.helm.reply(id, 409, Some(json!("Host busy")));
    test_support::settle(main.cx);
    assert!(!drawn(main.cx, "host-refusal-done"));
    let words = test_support::notice_words(main.cx).expect("notice after leaving the session");
    assert!(words.ends_with("Open Hosts for details."), "{words}");
}

/// A nudge won't start the local supervisor, so show neither Try now nor a spinner there.
/// Also keep Try now away from an SSH question that arrived before the host phase changed.
#[gpui::test]
fn try_now_leaves_local_and_sign_in_remedies_alone(cx: &mut TestAppContext) {
    let (main, pane) = open(
        cx,
        fleet(
            &[a(true)],
            crate::hosts::tests::local_down(LOCAL_DIAL_FAILURE),
        ),
    );
    assert_eq!(
        label_of(main.cx, HEADING_ID).as_deref(),
        Some("Session unavailable — local supervisor not running")
    );
    assert!(!main.cx.update(|_, cx| pane.read(cx).spinner.is_some()));
    assert!(!drawn(main.cx, TRY_NOW_ID));

    let mut app = cx.new_app();
    let mut initial = fleet(&[a(true)], unreachable());
    initial.push(crate::sign_in::tests::questions(&[
        crate::sign_in::tests::question("q1", 2, "Password:", false),
    ]));
    let (main, _) = open(&mut app, initial);
    assert!(drawn(main.cx, "session-unavailable-sign-in"));
    assert!(!drawn(main.cx, TRY_NOW_ID));
}

// ---- The way to Hosts and Host settings -----------------------------------------------------------------------------

/// The fixture's host as the helm reports it while another installation answers in its place.
fn changed_identity() -> HostStateView {
    HostStateView::IdentityMismatch {
        recorded: "install-1".into(),
        reported: "install-2".into(),
    }
}

/// A changed claim updates the evidence and advice without a session push.
/// The card keeps Open Hosts for Retry, but loses it when the registry itself fails.
#[gpui::test]
fn duplicate_remedy_follows_the_current_host_list(cx: &mut TestAppContext) {
    use crate::hosts::tests::{check_duplicate_changes, duplicate_hosts, hosts};
    let mut initial = snapshot(&[(a(true), 0)], false);
    initial.push(hosts(&duplicate_hosts()));
    let (mut main, _) = open(cx, initial);
    check_duplicate_changes(&mut main.helm, main.cx, |cx| {
        assert_eq!(label_of(cx, OPEN_HOSTS_ID).as_deref(), Some("Open Hosts"));
        format!(
            "{} {}",
            label_of(cx, DETAIL_ID).unwrap(),
            label_of(cx, EXPLANATION_ID).unwrap()
        )
    });
    assert_eq!(label_of(main.cx, OPEN_HOSTS_ID), None);
    assert_eq!(
        label_of(main.cx, EXPLANATION_ID).as_deref(),
        Some("Couldn't refresh host status.")
    );
    assert_eq!(
        label_of(main.cx, DETAIL_ID).as_deref(),
        Some("registry locked")
    );
}

/// A card can send the user to a menu only if there's something to do there. Check
/// the target against the explanation, including the same refusal on different kinds
/// of host and the two different ways of updating an older remote installation.
#[test]
fn open_hosts_follows_the_remedy() {
    use crate::hosts::tests::{host, local_down, remote_down};

    let unverified = HostStateView::IdentityUnverified {
        recorded: "old".into(),
    };
    let duplicate = HostStateView::Duplicate {
        twin: 5,
        identity: "same".into(),
    };
    let other = host(5, "ssh", connected());
    let owned = HostStateView::OwnedElsewhere {
        host_identity: "install-1".into(),
        owner: farhelm_proto::HelmOwnerRefusal {
            tag: "cd34".into(),
            owner_revision: "owner-2".into(),
            connected: true,
            last_connected_at: 42,
        },
        suspending_observed_at: None,
    };
    let skew = |peer_protocol, remedy: &str| HostStateView::VersionSkew {
        peer_protocol,
        peer_build: "0.39.0".into(),
        our_protocol: 8,
        our_build: "0.40.0".into(),
        remediation: remedy.into(),
        other_manager: None,
    };
    let update = skew(
        7,
        "buildbox runs an older version of Farhelm. Choose Update from its menu in Hosts.",
    );
    let mut absolute = known(update.clone());
    absolute.remote_farhelm = Some("/opt/bin/farhelm".into());
    let mut relative = known(skew(
        7,
        "buildbox runs an older version of Farhelm. Update Farhelm on buildbox.",
    ));
    relative.remote_farhelm = Some("bin/farhelm".into());
    for (view, expected) in [
        (known(changed_identity()), true),
        (known(owned), true),
        (
            known(HostStateView::Retired {
                reason: "stopped".into(),
            }),
            true,
        ),
        (host(2, "tensorlake", deleting(Some("failed"))), true),
        (
            environment_host(Provider::Container, deleting(Some("failed"))),
            true,
        ),
        (known(remote_down()), true),
        (known(unverified.clone()), true),
        (host(2, "tensorlake", unverified.clone()), true),
        (host(2, "local", unverified), false),
        (known(duplicate), true),
        (
            known(HostStateView::Duplicate {
                twin: 6,
                identity: "gone".into(),
            }),
            true,
        ),
        (known(update), true),
        (absolute, true),
        (relative, false),
        (
            known(skew(
                9,
                "buildbox runs a newer version of Farhelm. Update Farhelm on this computer.",
            )),
            false,
        ),
        (host(2, "local", skew(7, "Quit and reopen Farhelm.")), false),
        (known(skew(7, "")), false),
        (known(unreachable()), false),
        (host(2, "local", local_down(LOCAL_DIAL_FAILURE)), false),
        (known(HostStateView::SignInNeeded), false),
        (known(crate::hosts::tests::connecting(1, None)), false),
        (known(connected()), false),
        (environment_host(Provider::Sandbox, suspended_at(0)), false),
        (environment_host(Provider::Sandbox, deleting(None)), false),
    ] {
        let card = notice(
            "buildbox",
            &SessionStatus::Running,
            HostLookup::Known(&view),
            None,
            |id| (id == "same").then_some(&other),
        );
        let words = card.explanation.accessible_name();
        assert_eq!(
            words.contains("Hosts"),
            expected,
            "{:?}: {words}",
            view.state
        );
        assert_eq!(card.open_hosts, expected.then_some(view.id), "{words}");
    }
    for lookup in [HostLookup::Pending, HostLookup::Failed, HostLookup::Absent] {
        let card = notice("buildbox", &SessionStatus::Running, lookup, None, |_| None);
        assert_eq!(card.open_hosts, None, "{card:?}");
    }
}

/// A redraw can install another session's handler before presenting its card.
/// Ignore the click at that boundary. A fresh click must reveal the new session's
/// host, even when its menu starts well below the fold.
#[gpui::test]
fn open_hosts_waits_for_the_shown_host_and_reveals_its_menu(cx: &mut TestAppContext) {
    use crate::hosts::tests::{host, hosts};

    let mut listed: Vec<_> = (2..=39).map(|id| host(id, "ssh", connected())).collect();
    listed[0].state = changed_identity();
    listed.last_mut().unwrap().state = changed_identity();
    let mut initial = snapshot(&[(a(true), 0), (session("b").host(39).stale(), 0)], false);
    initial.push(hosts(&listed));
    let (main, pane) = open(cx, initial);
    main.cx.simulate_resize(size(px(1200.), px(600.)));
    test_support::show_next_frame(main.cx);
    assert_eq!(
        label_of(main.cx, OPEN_HOSTS_ID).as_deref(),
        Some("Open Hosts")
    );
    let at = test_support::center(main.cx, OPEN_HOSTS_ID);
    main.cx.update(|window, cx| {
        assert!(crate::local_state::select("b", cx));
        pane.update(cx, |pane, cx| pane.sync(window, cx));
        window.draw(cx).clear(cx);
        let button = window
            .driver_nodes()
            .iter()
            .find(|node| node.element_id.as_deref() == Some(OPEN_HOSTS_ID))
            .unwrap();
        assert!(button.bounds.contains(&at));
        test_support::click_before_redraw(at, window, cx);
    });
    test_support::show_next_frame(main.cx);
    assert!(!drawn(main.cx, "hosts-panel"));
    assert_eq!(
        hover_help(main.cx, OPEN_HOSTS_ID).as_deref(),
        Some("Show this host in Hosts")
    );
    test_support::click(main.cx, OPEN_HOSTS_ID);
    test_support::settle(main.cx);
    assert_eq!(focused_id(main.cx).as_deref(), Some("host-menu-toggle-39"));
    let panel = test_support::bounds(main.cx, "hosts-panel");
    let menu = test_support::bounds(main.cx, "host-menu-toggle-39");
    assert!(menu.top() >= panel.top() && menu.bottom() <= panel.bottom());
    assert!(test_support::bounds(main.cx, "host-menu-toggle-2").bottom() < panel.top());
}

/// R-9BKQW: a session behind a host with a changed identity stays out of reach until the user acts, and one of the two
/// remedies its card names is in Host settings, so the card leads there. Specified: the card has "Open Host settings"
/// under its explanation, with its help below it so that the explanation stays readable (R-RKT1Z); pressing it opens the
/// host's settings with focus on the SSH destination's Edit; Escape gives focus back to the button and leaves the card.
/// A card for a host that merely does not answer has no such button.
#[gpui::test]
fn a_changed_identitys_card_opens_host_settings(cx: &mut TestAppContext) {
    let (mut main, _) = open(cx, fleet(&[a(true), session("b")], changed_identity()));
    assert_eq!(
        label_of(main.cx, HOST_SETTINGS_ID).as_deref(),
        Some("Open Host settings")
    );
    let nodes = frame(main.cx);
    // A line of host text can be found by its element's id only, not by `bounds`.
    let drawn_at = |id: &str| {
        let node = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id));
        node.expect(id).bounds
    };
    assert!(drawn_at(HOST_SETTINGS_ID).top() >= drawn_at(EXPLANATION_ID).bottom());
    assert_eq!(
        drawn_at(OPEN_HOSTS_ID).top(),
        drawn_at(HOST_SETTINGS_ID).top()
    );
    assert!(drawn_at(OPEN_HOSTS_ID).right() < drawn_at(HOST_SETTINGS_ID).left());
    assert_eq!(
        hover_help(main.cx, HOST_SETTINGS_ID).as_deref(),
        Some("Fix this host's SSH destination")
    );
    let help = main
        .cx
        .update(|window, cx| layers::shown_tooltip(window, cx));
    assert_eq!(help.unwrap().side(), layers::TooltipSide::Below);
    test_support::click(main.cx, HOST_SETTINGS_ID);
    assert_eq!(
        focused_id(main.cx).as_deref(),
        Some("host-settings-edit-destination")
    );
    test_support::keys(main.cx, "escape");
    assert_eq!(focused_id(main.cx).as_deref(), Some(HOST_SETTINGS_ID));
    push_a(&mut main, a(true), unreachable());
    assert!(!drawn(main.cx, HOST_SETTINGS_ID));
    assert!(!drawn(main.cx, OPEN_HOSTS_ID));
    assert!(drawn(main.cx, CARD_ID));
}

/// R-KJ5VF: the card finds out for itself whether the host is busy, apart from the Hosts panel, and a live button here
/// would let the host's settings change under its own setup. Specified: while a Retry of the host is in flight a press of
/// the card's button opens nothing, and once the helm answers it opens Host settings.
#[gpui::test]
fn the_cards_host_settings_button_waits_while_the_host_is_busy(cx: &mut TestAppContext) {
    let (mut main, _) = open(cx, fleet(&[a(true), session("b")], changed_identity()));
    main.helm.commands();
    let sent = start_work(&mut main.helm, main.cx, Work::RetryHost, OpKey::host("2"));
    test_support::click(main.cx, HOST_SETTINGS_ID);
    assert!(!test_support::any_open(main.cx), "greyed meanwhile");
    main.helm.reply(sent, 200, Some(json!({})));
    test_support::settle(main.cx);
    test_support::click(main.cx, HOST_SETTINGS_ID);
    assert_eq!(
        focused_id(main.cx).as_deref(),
        Some("host-settings-edit-destination")
    );
}

/// R-1DB87: while the host asks an SSH question, answering it is what the card asks for, and a second button would
/// compete with it. Specified: a card for a changed identity whose host has a question waiting draws the sign-in action
/// and not "Open Host settings".
#[gpui::test]
fn a_waiting_ssh_question_takes_the_host_settings_buttons_place(cx: &mut TestAppContext) {
    let mut snapshot = fleet(&[a(true), session("b")], changed_identity());
    snapshot.push(crate::sign_in::tests::questions(&[
        crate::sign_in::tests::question("q1", 2, "Password:", false),
    ]));
    let (main, _) = open(cx, snapshot);
    assert!(drawn(main.cx, "session-unavailable-sign-in"));
    assert!(!drawn(main.cx, HOST_SETTINGS_ID));
    assert!(!drawn(main.cx, OPEN_HOSTS_ID));
}

// ---- What the card says --------------------------------------------------------------------------------------------

/// A host in `state`, as the registry lists it.
fn known(state: HostStateView) -> HostView {
    crate::hosts::tests::host(2, "ssh", state)
}

/// The notice's three lines as plain text: the heading, the explanation and the diagnostics.
fn lines(notice: &Notice) -> (String, String, Option<String>) {
    (
        notice.heading(),
        notice.explanation.accessible_name().to_string(),
        notice
            .detail
            .as_ref()
            .map(|detail| detail.accessible_name().to_string()),
    )
}

/// [`notice_in`] with its times in UTC, so phase evidence can be compared without the viewer's time zone.
fn notice<'a>(
    host_name: &str,
    last: &SessionStatus,
    lookup: HostLookup<'_>,
    failure: Option<&str>,
    twin: impl Fn(&str) -> Option<&'a HostView>,
) -> Notice {
    let host_name = HostText::from_host(host_name);
    notice_in(Some(&host_name), last, lookup, failure, twin, Zone::UTC)
}

/// The card's words for a session last seen running, with `state` on the host named `buildbox` and a duplicate's twin
/// named `other-box`.
fn words_for(state: HostStateView) -> (String, String, Option<String>) {
    let host = known(state);
    let mut twin = known(connected());
    twin.name = "other-box".into();
    lines(&notice(
        "buildbox",
        &SessionStatus::Running,
        HostLookup::Known(&host),
        None,
        |_| Some(&twin),
    ))
}

/// R-TNNA4: the card and the details bar above it name the same host, so they must not call the local one two different
/// things. Specified: with the local host's supervisor away, the evidence line of a session there starts with
/// "Local (this machine)", and a remote host that calls itself `this machine` keeps that name.
#[gpui::test]
fn the_card_names_the_local_host_as_the_details_bar_does(cx: &mut TestAppContext) {
    for (kind, start) in [
        ("local", "Local (this machine): "),
        ("ssh", "this machine: "),
    ] {
        let mut app = cx.new_app();
        let row = a(true).host_name(LOCAL_NAME);
        let mut snapshot = fleet(&[row, session("b")], unreachable());
        let hosts = snapshot.last_mut().expect("the hosts collection");
        hosts.entries[0].value["kind"] = json!(kind);
        hosts.entries[0].value["name"] = json!(LOCAL_NAME);
        let (main, _) = open(&mut app, snapshot);
        let detail = label_of(main.cx, DETAIL_ID).expect("the card gives its evidence");
        assert!(detail.starts_with(start), "{kind}: {detail}");
    }
}

/// A stopped machine need not have preserved its processes. The card names its provider's machine and says
/// Resume starts it again, using the same evidence as Hosts.
#[test]
fn the_stopped_card_names_the_machine_to_start() {
    for (kind, expected) in [
        (
            "podman",
            "Container is stopped. Resume to start it again — your files are kept.",
        ),
        (
            "tensorlake",
            "Sandbox is stopped. Resume to start it again.",
        ),
    ] {
        let host =
            crate::hosts::tests::host(2, kind, HostStateView::Stopped { start_failed: None });
        let card = notice(
            "buildbox",
            &SessionStatus::Running,
            HostLookup::Known(&host),
            None,
            |_| None,
        );
        assert_eq!(lines(&card).1, expected);
    }
}

/// A failed sign-in can follow a submitted answer. Show SSH's own words while available and make no
/// claim about the answer when only the durable wait for Retry survives. Each diagnostic line gets
/// its own direction isolate. Only Hosts may show the invocation that gives away the address.
#[test]
fn sign_in_uses_the_completed_attempt_or_only_the_known_phase() {
    let mut host = crate::hosts::tests::aliased(
        known(HostStateView::SignInNeeded),
        "buildbox",
        "private.invalid",
    );
    let card = |host: &HostView| {
        notice(
            &host.name,
            &SessionStatus::Running,
            HostLookup::Known(host),
            None,
            |_| None,
        )
    };
    assert_eq!(
        lines(&card(&host)).2.as_deref(),
        Some("buildbox: SSH sign-in did not finish.")
    );
    let error = "stderr: \"connection closed\"";
    let step = "SSH sign-in · SSH started: yes · Exit status: 255";
    let sign_in = format!("{error}\n{step}");
    host.connection_failure = Some(farhelm_proto::ui_channel::ConnectionFailure {
        detail: format!("{sign_in}\nCommand: ssh private.invalid"),
        sign_in: Some(sign_in.clone()),
        sign_in_outcome: None,
        loss_incarnation: None,
    });
    let attempt = card(&host);
    let (_, remedy, detail) = lines(&attempt);
    assert_eq!(remedy, "Choose Sign in to try again.");
    assert_eq!(detail, Some(format!("buildbox: {sign_in}")));
    let drawn = attempt.detail.unwrap().drawn_text();
    assert!(!drawn.contains("private.invalid"));
    for part in [error, step] {
        assert!(crate::host_text::tests::paints_isolated(&drawn, part));
    }
}

/// A session may be the first place someone sees a failed deletion or connection. The
/// card must keep both lines in the diagnosis while the host name remains one value.
#[test]
fn the_unavailable_card_keeps_delete_and_connection_errors_on_separate_lines() {
    let reason = "command failed\nquota exceeded";
    for state in [
        deleting(Some(reason)),
        crate::hosts::tests::connecting(2, Some(reason)),
        HostStateView::Unreachable {
            cause: "transport-failure".into(),
            last_error: reason.into(),
        },
    ] {
        let host = environment_host(Provider::Container, state);
        let card = notice(
            "build\nbox",
            &SessionStatus::Running,
            HostLookup::Known(&host),
            None,
            |_| None,
        );
        let detail = card.detail.unwrap();
        let name = detail.accessible_name();
        assert!(name.starts_with("build<U+000A>box: "), "{name}");
        assert!(name.contains(reason), "{name}");
        let drawn = detail.drawn_text();
        assert_eq!(
            crate::host_text::tests::painted_words(&drawn),
            name.as_ref()
        );
        for part in reason.split('\n') {
            assert!(crate::host_text::tests::paints_isolated(&drawn, part));
        }
    }
}

/// A standalone sandbox uses the ordinary host card. Keep its name and Resume explanation while showing
/// the same cause as Hosts, even though it lacks a session-owned environment.
#[test]
fn a_standalone_sandbox_card_explains_idle_suspension() {
    let host = crate::hosts::tests::host(
        2,
        "tensorlake",
        HostStateView::Suspended {
            observed_at: 120_000,
            suspended_by_farhelm_at: Some(60_000),
            suspend_cause: farhelm_proto::SuspendCause::Idle,
            resume_failed: None,
        },
    );
    assert!(!host.is_session_owned);
    let card = notice(
        "buildbox",
        &SessionStatus::Running,
        HostLookup::Known(&host),
        None,
        |_| None,
    );
    let (_, explanation, detail) = lines(&card);
    assert_eq!(
        explanation,
        "buildbox is suspended. This session will continue when it resumes."
    );
    assert_eq!(
        detail.as_deref(),
        Some(
            "buildbox: Farhelm suspended it automatically at 1970-01-01 00:01:00 because it was idle."
        )
    );
}

/// The unavailable card identifies who is handling the request, so leaving Hosts for a session keeps the same
/// evidence visible. Pin the provider, direction and time for both kinds of environment.
#[test]
fn the_card_names_the_provider_asked_to_change_the_host() {
    for (kind, asked, direction, verb) in [
        (
            "tensorlake",
            "Tensorlake",
            LifecycleDirection::Resuming,
            "resume",
        ),
        (
            "podman",
            "the container host",
            LifecycleDirection::Suspending,
            "suspend",
        ),
    ] {
        let host = crate::hosts::tests::host(
            2,
            kind,
            HostStateView::EnvironmentChanging {
                direction,
                requested_at: Some(1_700_000_000_000),
                observed_at: None,
                starting: false,
            },
        );
        let card = notice(
            "buildbox",
            &SessionStatus::Running,
            HostLookup::Known(&host),
            None,
            |_| None,
        );
        assert_eq!(
            lines(&card).2,
            Some(format!(
                "buildbox: Asked {asked} to {verb} at 2023-11-14 22:13:20. Waiting for confirmation."
            ))
        );
    }
}

/// The card's words are the only place a session on an unreachable host says why and what to do, with the remedy and
/// evidence the Hosts panel shows for the host. The cases began as the old card's (`hosts.rs`'s `stale_session_notice`
/// at the reference commit); its words aren't kept where they claimed more than is known. Specified: an unreachable
/// host that is not answering, the local host with no supervisor (its remedy, to reopen the Farhelm app, as the
/// explanation and a plain cause in place of the socket error), a host being connected to, a version skew (the helm's
/// remedy verbatim), a duplicate before and after its twin is removed, a connected host whose listing is catching up,
/// a suspended, suspending and stopped environment, an unread host list, one not read yet, and a removed host, each with its
/// heading, explanation and diagnostics. [`the_card_words_the_remaining_host_states`] has the identity, ownership and
/// stopped-connection states, and [`a_standalone_sandbox_being_deleted_says_so`] a deletion.
#[test]
fn the_cards_words_name_the_cause_the_remedy_and_the_evidence() {
    assert_eq!(
        words_for(unreachable()),
        (
            WAITING.to_owned(),
            "buildbox isn't responding. This session was running when last seen. Farhelm keeps trying to reconnect.".to_owned(),
            Some(format!("buildbox: {REFUSED}")),
        )
    );
    let local = HostStateView::Unreachable {
        cause: LOCAL_SUPERVISOR_NOT_RUNNING.into(),
        last_error: LOCAL_DIAL_FAILURE.into(),
    };
    assert_eq!(
        words_for(local),
        (
            "Session unavailable — local supervisor not running".to_owned(),
            "Quit and reopen Farhelm to start the local supervisor.".to_owned(),
            Some("buildbox: No supervisor is running on this machine.".to_owned()),
        )
    );
    let connecting = HostStateView::Connecting {
        attempt: 3,
        stage: ConnectionStage::ConnectingToHost,
        last_error: None,
    };
    assert_eq!(
        words_for(connecting),
        (
            CONNECTING.to_owned(),
            "buildbox isn't responding. This session was running when last seen. Farhelm keeps trying to reconnect.".to_owned(),
            Some("buildbox: Attempt 3: connecting to the host…".to_owned()),
        )
    );
    let skew = HostStateView::VersionSkew {
        peer_protocol: 7,
        peer_build: "0.39.0".into(),
        our_protocol: 8,
        our_build: "0.40.0".into(),
        remediation:
            "buildbox runs an older version of Farhelm. Choose Update from its menu in Hosts."
                .into(),
        other_manager: None,
    };
    assert_eq!(
        words_for(skew),
        (
            "Session unavailable — host needs update".to_owned(),
            "buildbox runs an older version of Farhelm. Choose Update from its menu in Hosts.".to_owned(),
            Some(
                "buildbox: Host runs Farhelm 0.39.0 (protocol 7), but this helm runs Farhelm 0.40.0 (protocol 8)."
                    .to_owned()
            ),
        )
    );
    let duplicate = HostStateView::Duplicate {
        twin: 5,
        identity: "install-1".into(),
    };
    assert_eq!(
        words_for(duplicate.clone()),
        (
            "Session unavailable — duplicate host".to_owned(),
            "In Hosts, correct the wrong SSH address or remove whichever entry you don't want. If you keep this entry, choose Retry from its menu.".to_owned(),
            Some(
                "buildbox: This host reported the Farhelm ID (install-1) recorded for other-box, so Farhelm didn't connect."
                    .to_owned()
            ),
        )
    );
    let after_removal = known(duplicate);
    assert_eq!(
        lines(&notice("buildbox", &SessionStatus::Running, HostLookup::Known(&after_removal), None, |_| None)),
        (
            "Session unavailable — duplicate host".to_owned(),
            "Choose Retry from this host's menu in Hosts to check again.".to_owned(),
            Some("buildbox: Another entry had this Farhelm ID (install-1) when Farhelm tried to connect.".to_owned()),
        )
    );
    assert_eq!(
        words_for(connected()),
        (
            "Session unavailable — refreshing session".to_owned(),
            "Refreshing this session's state.".to_owned(),
            None,
        )
    );
    let suspended = HostStateView::Suspended {
        observed_at: 0,
        suspended_by_farhelm_at: None,
        suspend_cause: farhelm_proto::SuspendCause::Unknown,
        resume_failed: None,
    };
    let (heading, explanation, detail) = words_for(suspended);
    assert_eq!(heading, "Session unavailable — host suspended");
    assert_eq!(
        explanation,
        "buildbox is suspended. This session will continue when it resumes."
    );
    assert!(detail.is_some_and(|detail| detail.starts_with("buildbox: Found suspended at ")));
    let suspending = HostStateView::EnvironmentChanging {
        starting: false,
        direction: LifecycleDirection::Suspending,
        requested_at: Some(0),
        observed_at: None,
    };
    assert_eq!(
        words_for(suspending),
        (
            "Session unavailable — host suspending".to_owned(),
            "buildbox is suspending. This session will continue when it resumes.".to_owned(),
            Some(
                "buildbox: Requested suspend at 1970-01-01 00:00:00. Waiting for confirmation."
                    .to_owned()
            ),
        )
    );
    let stopped = HostStateView::Stopped { start_failed: None };
    assert_eq!(
        words_for(stopped),
        (
            "Session unavailable — host stopped".to_owned(),
            "Environment is stopped. Resume to start it again.".to_owned(),
            None,
        )
    );
    let failed = notice(
        "buildbox",
        &SessionStatus::Running,
        HostLookup::Failed,
        Some("the helm's registry is locked"),
        |_| None,
    );
    assert_eq!(
        lines(&failed),
        (
            "Session unavailable — host state unavailable".to_owned(),
            "Couldn't refresh host status.".to_owned(),
            Some("the helm's registry is locked".to_owned()),
        )
    );
    assert_eq!(
        lines(&notice(
            "buildbox",
            &SessionStatus::Running,
            HostLookup::Pending,
            None,
            |_| None
        )),
        (
            "Session unavailable — checking host".to_owned(),
            "Checking buildbox…".to_owned(),
            None
        )
    );
    assert_eq!(
        lines(&notice(
            "buildbox",
            &SessionStatus::Running,
            HostLookup::Absent,
            None,
            |_| None
        )),
        (
            "Session unavailable — host removed".to_owned(),
            "This host was removed from your list of hosts. Add it again to reconnect.".to_owned(),
            Some("buildbox".to_owned()),
        )
    );
}

/// Why this matters: these hosts stay out of reach until something is put right, so the card's advice is what gets the
/// session back, and advice for the wrong cause sends the user the wrong way (R-08DR0). Hosts' own tests pin most of
/// these sentences there; this one pins that the card uses the right ones and shows the evidence under them, and is the
/// only one that checks the advice to take a host over. Specified, for a session on an ordinary SSH host, with the
/// heading, explanation and diagnostics of each: a changed identity (both ids, and Adopt or a corrected destination),
/// an identity the host no longer reports (no Adopt, and Farhelm goes on trying), a connection that was stopped (the
/// helm's reason, and Retry), and a host another Farhelm manages that is connected to it now (that Farhelm's tag, and
/// Take over). A deletion that failed on a session's own sandbox or container is in `environment_tests`,
/// `a_cached_session_card_sends_a_failed_deletion_to_hosts`.
///
/// The words are written out rather than taken from `phase`, which would agree with any mistake made there.
#[test]
fn the_card_words_the_remaining_host_states() {
    let unverified = HostStateView::IdentityUnverified {
        recorded: "install-1".into(),
    };
    let stopped = HostStateView::Retired {
        reason: "the connection task stopped unexpectedly".into(),
    };
    let owned = HostStateView::OwnedElsewhere {
        host_identity: "install-1".into(),
        owner: farhelm_proto::HelmOwnerRefusal {
            tag: "cd34".into(),
            owner_revision: "owner-2".into(),
            connected: true,
            last_connected_at: 42,
        },
        suspending_observed_at: None,
    };
    for (state, heading, explanation, diagnostics) in [
        (
            changed_identity(),
            "Session unavailable — host identity mismatch",
            "Choose Adopt from this host's menu in Hosts, or fix its SSH destination in Host settings. If you adopt, the old \
                sessions disappear from your session list. They may still be running on the old host. Adopting resets \
                all five permissions to ask. Farhelm clears this host's credential choices and outbound tunnels. It \
                clears recent container setups and disables container templates that use this host.",
            "buildbox: Expected host ID install-1, but this address now reports install-2. Farhelm won't connect until you choose what to do from this host's menu in Hosts.",
        ),
        (
            unverified,
            "Session unavailable — host identity unverified",
            "Fix or update Farhelm on this host, or use its menu in Hosts to change its SSH destination or remove it. Farhelm keeps retrying and will reconnect automatically once it reports its ID again.",
            "buildbox: This host didn't report a host ID, so Farhelm can't verify it matches the expected host (install-1).",
        ),
        (
            stopped,
            "Session unavailable — host disconnected",
            "Choose Retry from this host's menu in Hosts to reconnect.",
            "buildbox: the connection task stopped unexpectedly",
        ),
        (
            owned,
            "Session unavailable — host managed by another Farhelm",
            "Use Take over in Hosts to manage this host and its sessions from this Farhelm.",
            "buildbox: Helm cd34, connected now",
        ),
    ] {
        assert_eq!(
            words_for(state.clone()),
            (
                heading.to_owned(),
                explanation.to_owned(),
                Some(diagnostics.to_owned()),
            ),
            "{state:?}"
        );
    }
}

/// Why this matters: the card used to say of every session that it was still running, right under a band saying that it
/// had exited, and a user could wait for something that was never coming back (R-08DR0). Nobody can ask an unreachable
/// host, so the last status is all there is to go by. Specified: on a host that is unreachable, connecting, suspended
/// or suspending, a session last seen running is said to have been running, or to continue, and an exited one and one
/// whose status nobody classified get the host's part of the sentence alone.
#[test]
fn the_card_speaks_of_a_running_session_only_after_a_live_status() {
    let suspending = || HostStateView::EnvironmentChanging {
        starting: false,
        direction: LifecycleDirection::Suspending,
        requested_at: Some(0),
        observed_at: None,
    };
    let silent = (
        "buildbox isn't responding. This session was running when last seen. Farhelm keeps trying to reconnect.",
        "buildbox isn't responding. Farhelm keeps trying to reconnect.",
    );
    let connecting = HostStateView::Connecting {
        attempt: 3,
        stage: ConnectionStage::ConnectingToHost,
        last_error: None,
    };
    let cases = [
        (known(unreachable()), silent),
        (known(connecting), silent),
        (
            known(suspended_at(0)),
            (
                "buildbox is suspended. This session will continue when it resumes.",
                "buildbox is suspended.",
            ),
        ),
        (
            known(suspending()),
            (
                "buildbox is suspending. This session will continue when it resumes.",
                "buildbox is suspending.",
            ),
        ),
        // A session's own sandbox has words of its own only once it is suspended.
        (
            environment_host(Provider::Sandbox, suspending()),
            (
                "buildbox is suspending. This session will continue when it resumes.",
                "buildbox is suspending.",
            ),
        ),
    ];
    for (host, (live, otherwise)) in &cases {
        let words = |last: SessionStatus| {
            lines(&notice(
                "buildbox",
                &last,
                HostLookup::Known(host),
                None,
                |_| None,
            ))
            .1
        };
        let state = &host.state;
        assert_eq!(words(SessionStatus::Running), *live, "{state:?}");
        let exited = SessionStatus::Exited { exit_code: Some(0) };
        assert_eq!(words(exited), *otherwise, "{state:?}");
        assert_eq!(words(SessionStatus::Unknown), *otherwise, "{state:?}");
    }
}

/// The kinds of last status a card can meet: running, ended, and one nobody classified.
fn last_statuses() -> [SessionStatus; 3] {
    [
        SessionStatus::Running,
        SessionStatus::Exited { exit_code: Some(0) },
        SessionStatus::Unknown,
    ]
}

/// Why this matters: a host that answers but may not be used has no reconnecting to wait for, so the sentence for a
/// silent host would be false there. Nearly every such state has advice; these have none (R-08DR0, R-JWFRY).
/// Specified: this computer reporting a sandbox's ID, where neither entry can be given up, and a version mismatch
/// for which the helm sent no remedy each say only that the host isn't connected, over the evidence of why, whatever
/// the session's last status was.
#[test]
fn a_refused_host_without_advice_is_said_to_be_unconnected() {
    let duplicate = HostStateView::Duplicate {
        twin: 5,
        identity: "install-1".into(),
    };
    let skew = HostStateView::VersionSkew {
        peer_protocol: 7,
        peer_build: "0.39.0".into(),
        our_protocol: 8,
        our_build: "0.40.0".into(),
        remediation: String::new(),
        other_manager: None,
    };
    let sandbox = crate::hosts::tests::host(5, "tensorlake", connected());
    for (state, evidence) in [(duplicate, "reported the Farhelm ID"), (skew, "0.39.0")] {
        let host = crate::hosts::tests::host(2, "local", state);
        for last in last_statuses() {
            let card = notice("buildbox", &last, HostLookup::Known(&host), None, |_| {
                Some(&sandbox)
            });
            assert_eq!(card.open_hosts, None);
            let (_, explanation, detail) = lines(&card);
            assert_eq!(explanation, "buildbox isn't connected.");
            assert!(
                detail
                    .as_ref()
                    .is_some_and(|detail| detail.contains(evidence)),
                "{detail:?}"
            );
        }
    }
}

/// Why this matters: while a sandbox is being deleted at the user's request, the card said that its session was still
/// running there and would come back (R-08DR0). A session's own sandbox had words for it already; one that stands on
/// its own in Hosts did not. Specified: a standalone sandbox under deletion says in the heading that the host is being
/// deleted, in the explanation that the session is unavailable for that reason, and in the diagnostics that the deletion
/// is under way, whatever the session's last status was.
#[test]
fn a_standalone_sandbox_being_deleted_says_so() {
    let host = crate::hosts::tests::host(2, "tensorlake", deleting(None));
    assert!(!host.is_session_owned, "the premise");
    for last in last_statuses() {
        let card = notice("buildbox", &last, HostLookup::Known(&host), None, |_| None);
        assert_eq!(
            lines(&card),
            (
                "Session unavailable — host being deleted".to_owned(),
                "buildbox is being deleted, so this session is unavailable.".to_owned(),
                Some("buildbox: Deleting this host…".to_owned()),
            )
        );
    }
}

/// The session list's cause for a host under deletion does not change when the deletion fails, so a heading taken from
/// it said "host being deleted" above advice to retry. Specified: a standalone sandbox whose deletion failed heads the
/// card with "delete failed", the words Hosts has for it. (A session's own environment is checked in
/// `environment_tests`.)
#[test]
fn a_standalone_sandbox_whose_deletion_failed_says_so_in_the_heading() {
    let host = crate::hosts::tests::host(2, "tensorlake", deleting(Some("the provider refused")));
    assert!(!host.is_session_owned, "the premise");
    let card = notice(
        "buildbox",
        &SessionStatus::Running,
        HostLookup::Known(&host),
        None,
        |_| None,
    );
    assert_eq!(lines(&card).0, "Session unavailable — delete failed");
}

/// A session the helm sent without a host name (one from before host names) is still named, in the old card's words,
/// rather than read as a sentence that starts with nothing; and a host's name is a host value, escaped where the
/// screen shows it. Specified: with no name, an unreachable host's explanation starts "This session's host", the
/// diagnostics "This session's host: ", and a host not read yet is "Checking this session's host…"; a name holding a
/// right-to-left override is named with it escaped.
#[test]
fn a_session_without_a_host_name_is_still_named_and_a_name_is_escaped() {
    let host = known(unreachable());
    let unnamed = lines(&notice(
        "",
        &SessionStatus::Running,
        HostLookup::Known(&host),
        None,
        |_| None,
    ));
    assert!(
        unnamed
            .1
            .starts_with("This session's host isn't responding.")
    );
    assert_eq!(unnamed.2, Some(format!("This session's host: {REFUSED}")));
    assert_eq!(
        lines(&notice(
            "",
            &SessionStatus::Running,
            HostLookup::Pending,
            None,
            |_| None
        ))
        .1,
        "Checking this session's host…"
    );
    let spoofed = lines(&notice(
        "evil\u{202e}box",
        &SessionStatus::Running,
        HostLookup::Pending,
        None,
        |_| None,
    ));
    assert_eq!(spoofed.1, "Checking evil<U+202E>box…");
}

// ---- The band ------------------------------------------------------------------------------------------------------

/// R-08DR0: the last-known status and age go "in exactly one band", and the details bar leaves them out while the card
/// shows. What the band holds is decided from the row alone. Specified: a stale running row has the running mark and
/// its age; a stale exited row its ended words and age; a stale row nobody classified only its age; a reachable row no
/// band at all.
#[test]
fn the_band_keeps_the_last_known_status_and_age_of_a_stale_session_only() {
    let now = Some(TEST_NOW);
    let running = Band::of(&row_of(a(true)), now, Zone::UTC, None).expect("a band");
    assert_eq!(
        running.status,
        Some(Status::Live(crate::session_list::status::Live::Running))
    );
    assert_eq!(running.age.map(|age| age.short).as_deref(), Some("2m"));
    let exited = Band::of(
        &row_of(a(true).status(json!({"state": "exited", "exit_code": 0}))),
        now,
        Zone::UTC,
        None,
    )
    .expect("a band");
    let Some(Status::Ended(ended)) = exited.status else {
        panic!("an ended status");
    };
    assert_eq!(ended.words, "Exited (code 0)");
    let unknown = Band::of(
        &row_of(a(true).status(json!({"state": "unknown"}))),
        now,
        Zone::UTC,
        None,
    )
    .expect("a band");
    assert!(unknown.status.is_none() && unknown.age.is_some());
    assert_eq!(Band::of(&row_of(a(false)), now, Zone::UTC, None), None);
}
