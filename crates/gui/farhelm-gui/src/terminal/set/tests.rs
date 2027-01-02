//! Tests of the session view's terminal set: which streams it opens for a session's tabs and under which lease, what
//! the strip lists and chooses, where focus goes, how tabs opened, closed and reaped elsewhere come and go, that a
//! terminal whose stream stopped holds back no other, the bound on attached tabs, and New terminal and each tab's ×
//! (where it sits and when it shows, its question, which tab it closes, and a refused close).
//!
//! The window is the real main view over the helm client's fake channel, and its connection hands out fake terminals
//! (`Connection::serve_terminals`), which play the helm's side of every stream and record what each was asked. A tab
//! list changes the way the helm changes it: a pushed change to the open session's row.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use farhelm_helm_client::fake::FakeHelm;
use farhelm_helm_client::fake::terminal::{FakePhase, FakeTerminal, FakeTerminalRequest};
use farhelm_helm_client::fake::transfers::{FakeAnswer, FakeTransfer, FakeTransfers};
use farhelm_helm_client::terminal::TerminalAttach;
use farhelm_helm_client::transfers::Transfers;
use farhelm_proto::DetachCode;
use farhelm_proto::grid::{GridInput, GridOutput};
use farhelm_proto::notices::{LateAction, LateOutcome};
use farhelm_proto::ui_channel::{Collection, CollectionChanges, CollectionState, KeyedEntry};
use gpui::{
    Bounds, Entity, FocusHandle, Modifiers, Pixels, Point, SharedString, TestAppContext,
    VisualTestContext, WeakEntity,
};
use serde_json::json;

use super::{
    AGENT_TAB_ID, MAX_ATTACHED_TABS, NOT_ATTACHED_ID, STRIP_ID, TerminalSet, tab_element_id,
};
use crate::focus::Mark;
use crate::main_view::MainView;
use crate::notices::{self, Notice};
use crate::operations::HelmMarker;
use crate::session::Connection;
use crate::session_list::host_rail::tests::{answer_everything, filtered, hover_help, one_query};
use crate::session_list::lifecycle_tests::late_problem;
use crate::session_list::tests::{
    change, listing_meta, painted, preferences, selected, session, within,
};
use crate::session_pane::SessionPane;
use crate::terminal::attached::{AttachedTerminal, STATUS_RECONNECT_ID};
use crate::terminal::attachments::{self, Offered};
use crate::test_support::{self, click, drawn, keys, settle, started};
use crate::voice::files::{Stopped, Undelivered};
use crate::voice::recordings;

mod away;
mod ending;
mod keys;

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// Tab t1's element id, as [`tab_element_id`] names it (the click helper takes a static id).
const T1_TAB: &str = "session-terminal-tab-t1";

/// Tab t2's element id, as the strip names it.
const T2_TAB: &str = "session-terminal-tab-t2";

/// Tab t3's element id, as the strip names it.
const T3_TAB: &str = "session-terminal-tab-t3";

/// The real main view receives the local platform's chords. The physical-key tests cover both native key identities.
fn tab_chords() -> (&'static str, &'static str) {
    if cfg!(target_os = "macos") {
        ("cmd-shift-[", "cmd-shift-]")
    } else {
        ("ctrl-shift-[", "ctrl-shift-]")
    }
}

/// Every fake terminal the connection handed out, in the order they were opened, with the attach each was for.
type Opened = Rc<RefCell<Vec<(FakeTerminal, TerminalAttach)>>>;

/// The main window over the fake helm, and the terminals it opened.
struct Window<'a> {
    cx: &'a mut VisualTestContext,
    helm: FakeHelm,
    /// The main view, for the tests that drive its Delete shortcut on another platform than the build's
    /// ([`MainView::delete_or_close_tab`]).
    main: Entity<MainView>,
    pane: Entity<SessionPane>,
    opened: Opened,
}

/// Session `key`'s row listing the tabs `tabs` (by id, in the helm's order).
fn row(key: &'static str, tabs: &[&str]) -> KeyedEntry {
    let mut entry = session(key).entry();
    entry.value["tabs"] = json!(
        tabs.iter()
            .map(|id| json!({ "id": id }))
            .collect::<Vec<_>>()
    );
    entry
}

/// Sessions a (open, with `tabs`) and b (no tabs).
fn snapshot(tabs: &[&str]) -> Vec<CollectionState> {
    vec![
        CollectionState {
            collection: Collection::Sessions,
            meta: listing_meta(&["a", "b"], 2, false),
            entries: vec![row("a", tabs), row("b", &[])],
        },
        preferences(&["a"], None),
    ]
}

/// The app connected with `snapshot`, its connection handing out fake terminals, and the main view open.
fn open(cx: &mut TestAppContext, snapshot: Vec<CollectionState>) -> Window<'_> {
    open_with_transfers(cx, snapshot, None)
}

/// Set up a live view with optional fake transfers to hold an upload or a copy open across a remount.
fn open_with_transfers(
    cx: &mut TestAppContext,
    snapshot: Vec<CollectionState>,
    transfers: Option<Transfers>,
) -> Window<'_> {
    let (mut helm, connection) = started(cx);
    let opened = serve_terminals(&connection, cx);
    if let Some(transfers) = transfers {
        cx.update(|cx| {
            connection.update(cx, |connection, _| connection.serve_transfers(transfers));
        });
    }
    helm.connect(snapshot);
    cx.run_until_parked();
    let (main, cx) = test_support::open_view(cx, MainView::new);
    let pane = cx.update(|_, cx| main.read(cx).session_pane().clone());
    Window {
        cx,
        helm,
        main,
        pane,
        opened,
    }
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

/// A complete first screen of `cols` by `rows` showing `text`, as the supervisor replays one.
fn screen(cols: u16, rows: u16, text: &str) -> Vec<GridOutput> {
    [
        json!({"t":"hello","cols":cols,"rows":rows,"history_cap":0}),
        json!({"t":"state","mouse":"off","focus":false,"alt_screen":false,
            "default_fg":null,"default_bg":null,"history_trimmed":false,"exit":null}),
        json!({"t":"rows","rows":[[0,{"w":false,"r":[[0,text.chars().count(),text,[0,-1,-1]]]}]]}),
        json!({"t":"frame","rev":1,"cols":cols,"rows":rows,
            "cursor":{"x":0,"y":0,"visible":true,"shape":"block","blink":false}}),
    ]
    .into_iter()
    .map(|json| serde_json::from_value(json).unwrap())
    .collect()
}

impl Window<'_> {
    /// The tab each stream opened so far was for (`None` for the agent terminal), in order.
    fn tabs_attached(&self) -> Vec<Option<String>> {
        self.opened
            .borrow()
            .iter()
            .map(|(_, attach)| attach.tab.clone())
            .collect()
    }

    /// The index of the stream opened for `tab` (`None` for the agent terminal); panics if there is none.
    fn stream_of(&self, tab: Option<&str>) -> usize {
        self.opened
            .borrow()
            .iter()
            .position(|(_, attach)| attach.tab.as_deref() == tab)
            .unwrap_or_else(|| panic!("no stream for {tab:?}"))
    }

    /// Find session a's replacement stream after a remount or connection reset, avoiding the retired stream.
    fn reopened_stream(&self, first: usize, tab: Option<&str>) -> usize {
        self.opened
            .borrow()
            .iter()
            .enumerate()
            .skip(first)
            .find(|(_, (_, attach))| attach.session == "a" && attach.tab.as_deref() == tab)
            .unwrap_or_else(|| panic!("session a did not reopen {tab:?}"))
            .0
    }

    /// The upload notice strip of the named terminal, including when that terminal is hidden.
    fn upload_lines(&mut self, id: Option<&str>) -> Vec<SharedString> {
        let set = self.set();
        self.cx.update(|_, cx| {
            let set = set.read(cx);
            let terminal = if let Some(id) = id {
                set.tabs
                    .iter()
                    .find(|tab| tab.id == id)
                    .and_then(|tab| tab.terminal.as_ref())
                    .expect("the shell has an attached-terminal view")
            } else {
                set.agent()
            };
            terminal.read(cx).attachments().read(cx).lines_shown()
        })
    }

    /// Stream `index`'s attach opens and replays a screen showing `text`, so its terminal goes live.
    fn go_live(&mut self, index: usize, text: &str) {
        {
            let mut opened = self.opened.borrow_mut();
            let terminal = &mut opened[index].0;
            let asked = terminal.attach();
            for message in screen(asked.cols, asked.rows, text) {
                terminal.output(message);
            }
            terminal.replay_complete();
        }
        settle(self.cx);
    }

    /// What stream `index` received since the last call.
    fn received(&self, index: usize) -> Vec<FakeTerminalRequest> {
        self.opened.borrow_mut()[index].0.received()
    }

    /// Stream `index`'s phase.
    fn phase(&self, index: usize) -> FakePhase {
        self.opened.borrow_mut()[index].0.phase()
    }

    /// Whether stream `index` received any typed input since the last call.
    fn typed_into(&self, index: usize) -> bool {
        self.received(index)
            .iter()
            .any(|request| matches!(request, FakeTerminalRequest::Input { .. }))
    }

    /// Check the whole stream of terminal input. A second paste or a stray Enter
    /// would be just as wrong as typing the path into a different terminal.
    #[track_caller]
    fn assert_only_paste(&self, index: usize, expected: &str) {
        let input: Vec<_> = self
            .received(index)
            .into_iter()
            .filter_map(|request| match request {
                FakeTerminalRequest::Input { input, delivered } => Some((input, delivered)),
                _ => None,
            })
            .collect();
        assert_eq!(
            input,
            [(
                GridInput::Paste {
                    data: expected.into(),
                    last: true
                },
                true
            )]
        );
    }

    /// Have the program behind stream `index` ask for focus reports (mode 1004), or stop asking.
    fn ask_for_focus(&mut self, index: usize, asking: bool) {
        self.opened.borrow_mut()[index].0.output(
            serde_json::from_value(
                json!({"t":"state","mouse":"off","focus":asking,"alt_screen":false,
                "default_fg":null,"default_bg":null,"history_trimmed":false,"exit":null}),
            )
            .unwrap(),
        );
        settle(self.cx);
    }

    /// The focus reports among what stream `index` received since the last call, in order. Everything else it received
    /// is taken and dropped.
    fn focus_reports(&self, index: usize) -> Vec<bool> {
        self.received(index)
            .into_iter()
            .filter_map(|request| match request {
                FakeTerminalRequest::Input {
                    input: GridInput::Focus { focused },
                    ..
                } => Some(focused),
                _ => None,
            })
            .collect()
    }

    /// Push session a's row listing `tabs`, as the helm does when its tabs change.
    fn push_tabs(&mut self, tabs: &[&str]) {
        self.push_row(row("a", tabs));
    }

    /// Keep the other session and the listing order unchanged when the helm updates a's row.
    fn push_row(&mut self, entry: KeyedEntry) {
        self.helm.push(CollectionChanges {
            collection: Collection::Sessions,
            meta: listing_meta(&["a", "b"], 2, false),
            upsert: vec![entry],
            remove: Vec::new(),
        });
        settle(self.cx);
    }

    /// The set the pane shows.
    fn set(&mut self) -> Entity<TerminalSet> {
        let pane = self.pane.clone();
        self.cx
            .update(|_, cx| pane.update(cx, |pane, cx| pane.terminal_set(cx)))
            .expect("a session is open")
    }

    /// The chosen tab's id, `None` for the agent terminal.
    fn chosen(&mut self) -> Option<String> {
        let set = self.set();
        self.cx
            .update(|_, cx| set.read(cx).chosen().map(str::to_owned))
    }

    /// The shell tab a new pane would try to restore for session a.
    fn remembered(&mut self) -> Option<String> {
        self.cx.update(|_, cx| {
            cx.try_global::<super::ShownTerminals>()
                .and_then(|shown| shown.0.get("a"))
                .cloned()
        })
    }

    /// The words the strip's tabs paint, in order.
    fn strip_labels(&mut self) -> Vec<String> {
        let nodes = test_support::frame(self.cx);
        let mut labels: Vec<(f32, String)> = nodes
            .iter()
            .filter(|node| {
                node.element_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with("session-terminal-tab-"))
            })
            .filter_map(|node| {
                node.label
                    .as_ref()
                    .map(|label| (f32::from(node.bounds.origin.x), label.to_string()))
            })
            .collect();
        labels.sort_by(|a, b| a.0.total_cmp(&b.0));
        labels.into_iter().map(|(_, label)| label).collect()
    }

    /// Whether the element holding focus, in a fresh frame, is drawn under the element `ancestor` (or is it), by the
    /// frame's own parent links. The id the app gives a text field (`rename-title`, say) is on a wrapper `div` that
    /// tracks no focus handle, with GPUI Kit's input drawn inside it tracking its own (`components/text_input.rs`), so
    /// a field's focus is looked for under that id rather than only at it.
    fn focus_inside(&mut self, ancestor: &str) -> bool {
        let nodes = test_support::frame(self.cx);
        let Some(mut at) = nodes.iter().position(|node| node.flags.focused) else {
            return false;
        };
        loop {
            if nodes[at].element_id.as_deref() == Some(ancestor) {
                return true;
            }
            match nodes[at].parent {
                Some(parent) => at = parent,
                None => return false,
            }
        }
    }

    /// Where every close control in the strip is drawn, left to right. Found by an accessible name starting with
    /// "Close" anywhere inside the strip rather than by the shell tabs' close ids, so a close control beside the Agent
    /// tab counts whatever it is named; the × is an icon now, so there is no painted "×" to look for.
    fn strip_closes(&mut self) -> Vec<Bounds<Pixels>> {
        let nodes = test_support::frame(self.cx);
        let in_strip = |mut at: usize| loop {
            if nodes[at].element_id.as_deref() == Some(STRIP_ID) {
                return true;
            }
            match nodes[at].parent {
                Some(parent) => at = parent,
                None => return false,
            }
        };
        let mut closes: Vec<Bounds<Pixels>> = nodes
            .iter()
            .enumerate()
            .filter(|(at, node)| {
                node.label
                    .as_ref()
                    .is_some_and(|label| label.starts_with("Close"))
                    && in_strip(*at)
            })
            .map(|(_, node)| node.bounds)
            .collect();
        closes.sort_by(|a, b| f32::from(a.origin.x).total_cmp(&f32::from(b.origin.x)));
        closes
    }

    /// Whether shell tab `tab`'s × shows (`Some(true)`) or is drawn transparent (`Some(false)`) in a fresh frame, by
    /// its wrapper's `:shown` or `:hidden` debug selector, since the frame's record carries no opacity. `None` when the
    /// strip draws neither, which no caller expects. Only the tabs these tests use have selectors here, because the
    /// test context looks selectors up by `&'static str`.
    fn close_shown(&mut self, tab: &str) -> Option<bool> {
        let (shown, hidden) = match tab {
            "t1" => (
                "session-terminal-close-t1:shown",
                "session-terminal-close-t1:hidden",
            ),
            "t2" => (
                "session-terminal-close-t2:shown",
                "session-terminal-close-t2:hidden",
            ),
            "t3" => (
                "session-terminal-close-t3:shown",
                "session-terminal-close-t3:hidden",
            ),
            _ => panic!("no reveal selectors for {tab}"),
        };
        test_support::redraw(self.cx);
        match (drawn(self.cx, shown), drawn(self.cx, hidden)) {
            (true, false) => Some(true),
            (false, true) => Some(false),
            _ => None,
        }
    }

    /// Rest the pointer at `at`, as a real pointer reaches a place: one move, then whatever it wakes.
    fn point_at(&mut self, at: Point<Pixels>) {
        self.cx.simulate_mouse_move(at, None, Modifiers::none());
        settle(self.cx);
    }

    /// Put keyboard focus on `handle` through the focus coordinator, as Tab would.
    fn focus(&mut self, handle: &FocusHandle) {
        self.cx
            .update(|w, cx| crate::focus::focus_control(handle, &Mark::take(cx), w, cx));
        settle(self.cx);
    }

    /// Shell tab `id`'s button's and ×'s focus handles.
    fn tab_handles(&mut self, id: &str) -> (FocusHandle, FocusHandle) {
        let set = self.set();
        self.cx.update(|_, cx| {
            let set = set.read(cx);
            let tab = set
                .tabs
                .iter()
                .find(|tab| tab.id == id)
                .unwrap_or_else(|| panic!("{id} is listed"));
            (tab.focus.clone(), tab.close_focus.clone())
        })
    }

    /// The accessible name of the open question (its title, "Close Terminal 2?" for a tab's close), and how many
    /// questions are drawn, so a test can tell one question that moved from a second one beside the first.
    fn questions(&mut self) -> (Option<String>, usize) {
        let nodes = test_support::frame(self.cx);
        let mut drawn = nodes
            .iter()
            .filter(|node| node.element_id.as_deref() == Some("prompt"));
        let first = drawn
            .next()
            .and_then(|node| node.label.as_ref().map(ToString::to_string));
        (first.clone(), drawn.count() + usize::from(first.is_some()))
    }
}

// ---- Attaching -----------------------------------------------------------------------------------------------------

/// R-W8CDF: "Tabs survive client disconnects and supervisor restarts like the agent terminal", and the old app kept
/// every tab attached, choosing one only by showing it, because attaching on each choice would pay a full replay. The
/// helm groups a view's streams by lease, so the agent terminal and its tabs must share one, or the view's own tabs
/// would take each other over. Specified: with session a listing tabs t1 and t2, the window opens three streams, for the
/// agent terminal, t1 and t2 in that order, all under one lease, the hidden tabs at the agent terminal's size; the strip
/// paints "Agent", "Terminal 1" and "Terminal 2" left to right, and the agent terminal is the one shown.
#[gpui::test]
fn every_tab_attaches_under_the_views_lease_at_the_shown_terminals_size(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2"]));
    assert_eq!(
        window.tabs_attached(),
        [None, Some("t1".to_owned()), Some("t2".to_owned())]
    );
    {
        let opened = window.opened.borrow();
        let lease = &opened[0].1.lease;
        assert!(
            opened.iter().all(|(_, attach)| &attach.lease == lease),
            "one lease"
        );
        let size = (opened[0].1.cols, opened[0].1.rows);
        assert!(
            size.0 > 0 && size.1 > 0,
            "the premise: the agent terminal was fitted"
        );
        for (_, attach) in opened.iter() {
            assert_eq!(
                (attach.cols, attach.rows),
                size,
                "{:?} at the agent terminal's size",
                attach.tab
            );
        }
    }
    assert_eq!(window.strip_labels(), ["Agent", "Terminal 1", "Terminal 2"]);
    assert_eq!(window.chosen(), None);
}

/// R-1TMAS: a shell tab can be closed individually, which ends its shell and cleans up what it started; the
/// agent terminal is not such a tab, and its agent stops only through the session's own Stop or Delete, each with its
/// own question. A × beside Agent would offer to kill the agent from a control that reads as closing a shell (old
/// `terminal-tabs.spec.ts`, "the strip labels tabs positionally and gives the agent terminal no close control"). And
/// a shell tab's × sits at its tab's left, inside the tab, so that none sits beside New terminal, where a press meant
/// for New terminal used to close the last shell. Specified: with no shell tabs the strip draws "Agent" and no close
/// control; once the row lists t1 and t2, it draws "Agent", "Terminal 1" and "Terminal 2" and exactly two close
/// controls, the first inside Terminal 1's tab and the second inside Terminal 2's, each in the left half of its tab,
/// none over the Agent tab, and New terminal right of both.
#[gpui::test]
fn the_agent_terminals_tab_has_no_close_control(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&[]));
    assert_eq!(window.strip_labels(), ["Agent"]);
    assert_eq!(window.strip_closes(), [], "no close control beside Agent");

    window.push_tabs(&["t1", "t2"]);
    assert_eq!(window.strip_labels(), ["Agent", "Terminal 1", "Terminal 2"]);
    let closes = window.strip_closes();
    assert_eq!(
        closes.len(),
        2,
        "one close control per shell tab: {closes:?}"
    );
    let agent = test_support::bounds(window.cx, AGENT_TAB_ID);
    let add = test_support::bounds(window.cx, super::ADD_ID);
    for (close, tab) in closes.iter().zip([T1_TAB, T2_TAB]) {
        let tab = test_support::bounds(window.cx, tab);
        assert!(
            close.left() >= tab.left()
                && close.right() <= tab.center().x
                && close.top() >= tab.top()
                && close.bottom() <= tab.bottom(),
            "a close control inside the left half of its own tab: {close:?} in {tab:?}"
        );
        assert!(close.left() >= agent.right(), "none over Agent: {close:?}");
        assert!(
            close.right() < add.left(),
            "none beside New terminal: {close:?}"
        );
    }
}

/// The shell has no conversation to resume. Use the same launch for its running and recovery views.
fn shell_session() -> crate::session_list::tests::Fixture {
    session("a")
        .launch(json!({
            "kind": "agent",
            "selection": {"harness": "bash", "permissions": null},
            "start": ["bash", "{farhelm_args}"],
            "resume": null,
        }))
        .restart_offer("no_conversation_reporting")
        .agent_kind("generic")
}

/// A shell session's main terminal runs the shell itself, and its row reads "Bash shell · No agent"; a tab called Agent
/// beside that would name something the session does not have. Specified: with the open session launched as Bash and
/// one tab listed, the strip paints "Shell" then "Terminal 1", and session b, an agent session, still paints "Agent".
#[gpui::test]
fn a_shell_sessions_main_tab_names_the_shell(cx: &mut TestAppContext) {
    let mut shell = shell_session().entry();
    shell.value["tabs"] = json!([{ "id": "t1" }]);
    let snapshot = vec![
        CollectionState {
            collection: Collection::Sessions,
            meta: listing_meta(&["a", "b"], 2, false),
            entries: vec![shell, row("b", &[])],
        },
        preferences(&["a"], None),
    ];
    let mut window = open(cx, snapshot);
    assert_eq!(window.strip_labels(), ["Shell", "Terminal 1"]);
    click(window.cx, "session-row-b");
    assert_eq!(window.strip_labels(), ["Agent"]);
}

/// Choosing a tab shows its terminal and puts focus there, so typing reaches its shell without a click on the pane
/// (the old spec's "selecting a terminal focuses it"); it attaches nothing new, since the tab was attached all along.
/// Specified: with the agent terminal and t1 live and the agent terminal focused, a click on Terminal 1 chooses t1,
/// opens no stream, and a typed key reaches t1 and not the agent; a click on Agent goes back the same way.
#[gpui::test]
fn choosing_a_tab_shows_and_focuses_its_terminal(cx: &mut TestAppContext) {
    assert_eq!(tab_element_id("t1"), T1_TAB);
    let mut window = open(cx, snapshot(&["t1"]));
    let (agent, t1) = (window.stream_of(None), window.stream_of(Some("t1")));
    window.go_live(agent, "agent");
    window.go_live(t1, "shell");
    keys(window.cx, "x");
    assert!(
        window.typed_into(agent),
        "the premise: the agent terminal has focus"
    );

    click(window.cx, T1_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert_eq!(
        window.opened.borrow().len(),
        2,
        "nothing attaches on a choice"
    );
    keys(window.cx, "y");
    assert!(window.typed_into(t1));
    assert!(!window.typed_into(agent));

    click(window.cx, AGENT_TAB_ID);
    assert_eq!(window.chosen(), None);
    keys(window.cx, "z");
    assert!(window.typed_into(agent));
    assert!(!window.typed_into(t1));
}

/// An editor that asked for focus reports (mode 1004) saves or reloads its file on them, so it must hear that the user
/// went to another tab, as it would over SSH in a terminal of its own (R-CAP7W). The terminal left behind stays attached
/// but is no longer drawn, and drawing is where a focus change is otherwise noticed.
///
/// Specified: with the agent's program asking, a step to Terminal 1 sends it one report that focus was lost, and a step
/// back one that it was gained. The steps are by the keyboard, which moves the choice and the focus at once. A click
/// could draw the agent's terminal unfocused between its press and its release, and that draw reports by itself. While
/// its tab is hidden, a program that starts asking hears that it is unfocused, and the window going to the background and
/// back tells it nothing. The shell never asked and hears nothing.
#[gpui::test]
fn a_program_hears_that_its_tab_was_left_and_chosen_again(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let (agent, t1) = (window.stream_of(None), window.stream_of(Some("t1")));
    window.go_live(agent, "agent");
    window.go_live(t1, "shell");
    window.ask_for_focus(agent, true);
    assert_eq!(window.focus_reports(agent), [true], "the premise: focused");

    let (_, next) = tab_chords();
    keys(window.cx, next);
    assert_eq!(window.chosen().as_deref(), Some("t1"), "the premise: left");
    assert_eq!(window.focus_reports(agent), [false]);
    window.ask_for_focus(agent, false);
    window.ask_for_focus(agent, true);
    assert_eq!(window.focus_reports(agent), [false], "asking while hidden");
    window.cx.deactivate_window();
    settle(window.cx);
    window.cx.update(|w, _| w.activate_window());
    settle(window.cx);
    assert_eq!(window.focus_reports(agent), [false; 0], "still hidden");

    keys(window.cx, next);
    assert_eq!(window.chosen(), None, "the premise: back");
    assert_eq!(window.focus_reports(agent), [true]);
    assert_eq!(window.focus_reports(t1), [false; 0]);
}

/// The pointer that leaves a terminal while another tab shows leaves no trace there. The hidden terminal hears no
/// pointer moves, so what it lit up for the pointer, its scrollbar and the underline of the link beneath it, stayed lit
/// when the user came back with the pointer somewhere else.
///
/// Specified: with the pointer on a printed link, the link is hovered and the scrollbar shows. After a step to Terminal 1
/// and back, by the keyboard and with the pointer moved to the tab strip meanwhile, neither does. The same holds if the
/// pointer reached the link just after the step, through the frame drawn before it. Once the pointer is over the link
/// again, both do.
#[gpui::test]
fn a_tab_chosen_again_shows_no_hover_the_pointer_left_behind(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let (agent, t1) = (window.stream_of(None), window.stream_of(Some("t1")));
    window.go_live(agent, "https://example.com/");
    window.go_live(t1, "shell");
    let terminal = window.set();
    let terminal = window.cx.update(|_, cx| terminal.read(cx).agent().clone());
    let lit = |window: &mut Window| {
        window.cx.update(|_, cx| {
            let terminal = terminal.read(cx);
            (
                terminal.scrollbar_shown(),
                !terminal.underlined_rows(cx).is_empty(),
            )
        })
    };
    let link = window.cx.update(|_, cx| {
        terminal
            .read(cx)
            .place_of("example.com", cx)
            .expect("the link is on screen")
    });
    window.point_at(link);
    assert_eq!(lit(&mut window), (true, true), "the premise: hovered");

    let (_, next) = tab_chords();
    keys(window.cx, next);
    assert_eq!(window.chosen().as_deref(), Some("t1"), "the premise: left");
    let strip = test_support::center(window.cx, AGENT_TAB_ID);
    window.point_at(strip);
    keys(window.cx, next);
    assert_eq!(window.chosen(), None, "the premise: back");
    assert_eq!(lit(&mut window), (false, false));

    let set = window.set();
    window.cx.update(|w, cx| {
        let mark = Mark::take(cx);
        set.update(cx, |set, cx| set.choose(Some("t1".into()), &mark, w, cx));
        let late = gpui::MouseMoveEvent {
            position: link,
            pressed_button: None,
            modifiers: Modifiers::none(),
        };
        w.dispatch_event(gpui::PlatformInput::MouseMove(late), cx);
    });
    settle(window.cx);
    window.point_at(strip);
    keys(window.cx, next);
    assert_eq!(window.chosen(), None, "the premise: back again");
    assert_eq!(lit(&mut window), (false, false), "after a late move");

    window.point_at(link);
    assert_eq!(lit(&mut window), (true, true), "the hover works again");
}

impl Window<'_> {
    /// A plain drag across the shown terminal, well past the drag threshold. The points are placed from the tab
    /// strip above the terminal.
    fn drag_in_shown_terminal(&mut self) {
        let strip = test_support::bounds(self.cx, STRIP_ID);
        let from = strip.bottom_left() + gpui::point(gpui::px(40.), gpui::px(200.));
        let to = from + gpui::point(gpui::px(200.), gpui::px(0.));
        let none = Modifiers::none();
        self.cx.simulate_mouse_move(from, None, none);
        self.cx
            .simulate_mouse_down(from, gpui::MouseButton::Left, none);
        self.cx
            .simulate_mouse_move(to, gpui::MouseButton::Left, none);
        self.cx.simulate_mouse_up(to, gpui::MouseButton::Left, none);
        settle(self.cx);
    }

    /// Let `duration` pass and draw the frames in which a drag notice would open.
    fn wait(&mut self, duration: Duration) {
        test_support::advance(self.cx, duration);
        test_support::redraw(self.cx);
        test_support::redraw(self.cx);
    }

    /// Whether the agent terminal's drag notice is open.
    fn agents_notice(&mut self) -> bool {
        let set = self.set();
        self.cx
            .update(|window, cx| set.read(cx).agent().read(cx).drag_notice_open(window, cx))
    }
}

/// Why this matters: a hidden terminal draws no frames, so a drag notice that came due there would wait, and could still
/// open if the tab came back while the notice's time ran and no key or click had come since: about a drag well in the
/// past (R-5QGED).
///
/// Specified: with the agent's program taking the mouse, a drag there followed by a change to another tab raises no
/// notice when the waiting time ends, nor when the tab is shown again later without any input. Coming back before the
/// time ends still shows it: the click on the tabs doesn't count against it, since only a press in the terminal does.
#[gpui::test]
fn a_drag_notice_due_while_its_tab_is_hidden_never_opens(cx: &mut TestAppContext) {
    let grace = crate::terminal::drag_notice::GRACE;
    let mut window = open(cx, snapshot(&["t1"]));
    let (agent, t1) = (window.stream_of(None), window.stream_of(Some("t1")));
    window.go_live(agent, "agent");
    window.go_live(t1, "shell");
    window.opened.borrow_mut()[agent]
        .0
        .output(crate::terminal::attached::tests::mouse_mode("click"));
    settle(window.cx);
    let _ = window.received(agent);

    window.drag_in_shown_terminal();
    assert!(
        window.typed_into(agent),
        "the premise: the program took the drag"
    );
    click(window.cx, T1_TAB);
    window.wait(grace);
    assert!(!window.agents_notice(), "while the tab is hidden");
    let set = window.set();
    window.cx.update(|w, cx| {
        let mark = Mark::take(cx);
        set.update(cx, |set, cx| set.choose(None, &mark, w, cx));
    });
    settle(window.cx);
    window.wait(grace);
    assert_eq!(window.chosen(), None, "the premise: the tab is back");
    assert!(!window.agents_notice(), "nor when it is shown again");

    window.drag_in_shown_terminal();
    click(window.cx, T1_TAB);
    window.wait(grace / 2);
    click(window.cx, AGENT_TAB_ID);
    window.wait(grace / 2);
    assert!(window.agents_notice(), "back before the time ended");
}

/// The shortcut follows the displayed order, including the main terminal. A confirmed close can precede its roster
/// push. The closed shell must be skipped in either direction while its button still occupies a strip position.
#[gpui::test]
fn tab_shortcuts_wrap_skip_a_confirmed_close_and_focus_the_destination(cx: &mut TestAppContext) {
    let (previous, next) = tab_chords();
    let mut window = open(cx, skipping(&["t1", "t2", "t3"]));
    let agent = window.stream_of(None);
    let t1 = window.stream_of(Some("t1"));
    let t3 = window.stream_of(Some("t3"));
    for (stream, text) in [(agent, "agent"), (t1, "first"), (t3, "last")] {
        window.go_live(stream, text);
        window.received(stream);
    }
    tab_requests(&mut window.helm);
    click(window.cx, "session-terminal-close-t2");
    let requests = tab_requests(&mut window.helm);
    assert_eq!(requests.len(), 1, "one close request");
    assert_eq!(requests[0].2, "/api/sessions/a/tabs/t2");
    window.helm.reply(requests[0].0, 200, Some(json!({})));
    settle(window.cx);
    let set = window.set();
    window.cx.update(|w, cx| {
        let set = set.read(cx);
        assert!(set.confirmed_closed.contains("t2"), "close is confirmed");
        assert_eq!(
            set.tab_ids(),
            ["t1", "t2", "t3"],
            "the roster still lists t2"
        );
        let focus = set.agent_focus.clone();
        crate::focus::focus_control(&focus, &Mark::take(cx), w, cx);
        assert!(focus.is_focused(w), "focus starts on the tab strip");
    });
    assert_eq!(window.chosen(), None);

    for (chord, shown) in [
        (previous, Some("t3")),
        (previous, Some("t1")),
        (next, Some("t3")),
        (next, None),
        (next, Some("t1")),
    ] {
        keys(window.cx, chord);
        assert_eq!(window.chosen().as_deref(), shown, "{chord}");
        for stream in [agent, t1, t3] {
            assert!(!window.typed_into(stream), "{chord} leaked to {stream}");
        }
    }
    keys(window.cx, "x");
    assert!(window.typed_into(t1), "typing follows the new tab");
    assert!(!window.typed_into(agent));
    assert!(!window.typed_into(t3));
}

/// Choosing a tab from the keyboard puts focus in its terminal. The strip has to reveal the chosen button even
/// though that button never takes focus.
#[gpui::test]
fn a_tab_shortcut_reveals_the_chosen_button(cx: &mut TestAppContext) {
    let ids: Vec<String> = (1..=20).map(|n| format!("t{n}")).collect();
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    let tab_is_visible = |window: &mut Window| {
        test_support::frame(window.cx)
            .iter()
            .find(|node| node.element_id.as_deref() == Some("session-terminal-tab-t20"))
            .is_some_and(|node| {
                node.visible_bounds == node.bounds && node.bounds.size.width > gpui::px(0.)
            })
    };
    assert!(!tab_is_visible(&mut window), "the last tab starts clipped");
    keys(window.cx, tab_chords().0);
    assert_eq!(window.chosen().as_deref(), Some("t20"));
    assert!(
        tab_is_visible(&mut window),
        "the chosen tab was scrolled into view"
    );
}

/// With only the main terminal, either bracket chord is consumed without changing focus or feeding the program.
#[gpui::test]
fn tab_shortcuts_do_nothing_with_only_the_main_terminal(cx: &mut TestAppContext) {
    let (previous, next) = tab_chords();
    let mut window = open(cx, snapshot(&[]));
    let agent = window.stream_of(None);
    window.go_live(agent, "agent");
    let set = window.set();
    window.cx.update(|w, cx| {
        let set = set.read(cx);
        assert!(
            set.tab_ids().is_empty(),
            "the premise: only the main terminal"
        );
        let focus = set.agent_focus.clone();
        crate::focus::focus_control(&focus, &Mark::take(cx), w, cx);
        assert!(focus.is_focused(w));
    });

    keys(window.cx, previous);
    keys(window.cx, next);
    assert_eq!(window.chosen(), None);
    assert!(
        window
            .cx
            .update(|w, cx| set.read(cx).agent_focus.is_focused(w))
    );
    assert!(!window.typed_into(agent));
}

// ---- Tabs that come and go -----------------------------------------------------------------------------------------

/// The tab list is the helm's: a tab opened elsewhere (by an agent, say) must appear and attach without a reload, and
/// one closed elsewhere must go, with its stream, while its siblings stay attached. These older tabs have no
/// stored numbers, so their names follow their places.
/// Specified: from t1 and t2, a push of t1, t2 and t3 opens one stream, for t3, at the shared size, and the strip lists
/// three terminals; a push of t1 and t3 closes t2's stream, leaves t1's and t3's open, and the strip names t3 "Terminal
/// 2".
#[gpui::test]
fn tabs_opened_and_closed_elsewhere_come_and_go(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2"]));
    window.push_tabs(&["t1", "t2", "t3"]);
    assert_eq!(window.opened.borrow().len(), 4, "one more stream");
    let t3 = window.stream_of(Some("t3"));
    {
        let opened = window.opened.borrow();
        assert_eq!(
            (opened[t3].1.cols, opened[t3].1.rows),
            (opened[0].1.cols, opened[0].1.rows),
            "attached at once at the shared size"
        );
    }
    assert_eq!(
        window.strip_labels(),
        ["Agent", "Terminal 1", "Terminal 2", "Terminal 3"]
    );

    window.push_tabs(&["t1", "t3"]);
    let (t1, t2) = (window.stream_of(Some("t1")), window.stream_of(Some("t2")));
    assert_eq!(
        window.phase(t2),
        FakePhase::Closed,
        "the closed tab's stream ends"
    );
    assert_ne!(window.phase(t1), FakePhase::Closed);
    assert_ne!(window.phase(t3), FakePhase::Closed);
    assert_eq!(window.strip_labels(), ["Agent", "Terminal 1", "Terminal 2"]);
}

/// A live program must never see the approval shortcut, even with no card or during composition.
/// Typing through a change of cards leaves focus in the terminal. After an explicit visit to Copy ID,
/// a quick double Escape returns to the terminal without interrupting its program.
#[gpui::test]
fn approval_shortcut_from_terminal(cx: &mut TestAppContext) {
    use crate::actions::FOCUS_APPROVAL_CHORD;
    use crate::approvals::region_tests::{push, stop, waiting};
    use crate::test_support::{focus_in, terminal_focused};

    let mut state = snapshot(&[]);
    state.push(waiting(&[]));
    let mut window = open(cx, state);
    window.go_live(0, "agent");
    assert!(terminal_focused(window.cx));
    test_support::press(window.cx, FOCUS_APPROVAL_CHORD, false);
    assert!(terminal_focused(window.cx));
    assert!(!window.typed_into(0));

    push(
        &mut window.helm,
        &[stop("first", "box"), stop("next", "box")],
        &[],
    );
    settle(window.cx);
    assert!(drawn(window.cx, "approval-first-from-copy"));
    // A card arriving under a held shortcut must wait for a fresh press.
    test_support::press(window.cx, FOCUS_APPROVAL_CHORD, true);
    test_support::release(window.cx, FOCUS_APPROVAL_CHORD);
    assert!(terminal_focused(window.cx));
    assert!(!window.typed_into(0));
    keys(window.cx, "x");
    assert!(window.typed_into(0));
    push(&mut window.helm, &[stop("next", "box")], &["first"]);
    settle(window.cx);
    assert!(drawn(window.cx, "approval-next-from-copy"));
    assert!(terminal_focused(window.cx));

    let set = window.set();
    let terminal = window.cx.update(|_, cx| set.read(cx).agent().clone());
    window.cx.update(|w, cx| {
        terminal.update(cx, |agent, _| agent.mark_text("日本"));
        assert!(terminal.read(cx).is_composing(w));
    });
    keys(window.cx, FOCUS_APPROVAL_CHORD);
    assert!(window.cx.update(|w, cx| terminal.read(cx).is_composing(w)));
    assert!(!window.typed_into(0));
    window
        .cx
        .update(|_, cx| terminal.update(cx, |agent, _| agent.mark_text("")));
    keys(window.cx, FOCUS_APPROVAL_CHORD);
    assert!(focus_in(window.cx, "approval-next-from-copy"));
    keys(window.cx, "escape");
    assert!(terminal_focused(window.cx));
    keys(window.cx, "escape");
    assert!(!window.typed_into(0));
    keys(window.cx, "x");
    assert!(
        window.typed_into(0),
        "ordinary typing still reaches the program"
    );
}

/// A directly integrated agent owns a text editor instead of a terminal. Its draft and composition
/// survive the refused shortcut, and the committed draft survives a trip to Copy ID and back.
#[gpui::test]
fn approval_shortcut_from_prompt_editor(cx: &mut TestAppContext) {
    use crate::actions::FOCUS_APPROVAL_CHORD;
    use crate::approvals::region_tests::{stop, waiting};

    let mut state = direct_snapshot(&[]);
    state.push(waiting(&[stop("r", "box")]));
    let (mut window, agents) = open_direct_with(cx, state, None);
    attach_direct(&mut window, &agents, 0);
    let set = window.set();
    let view = window
        .cx
        .update(|_, cx| set.read(cx).main().direct_agent().unwrap().clone());
    choose_direct(&mut window, &view);
    let editor = window
        .cx
        .update(|_, cx| view.read(cx).composer_state().unwrap());
    assert!(drawn(window.cx, "approval-r-from-copy"));
    window.cx.update(|w, cx| {
        assert!(editor.focus_handle(cx).is_focused(w));
        editor.compose_for_test(Some("日本"), w, cx);
        assert!(editor.is_composing(w, cx));
    });
    keys(window.cx, FOCUS_APPROVAL_CHORD);
    window.cx.update(|w, cx| {
        assert!(editor.is_composing(w, cx));
        editor.compose_for_test(None, w, cx);
        assert_eq!(editor.text(cx).as_ref(), "日本");
    });
    keys(window.cx, FOCUS_APPROVAL_CHORD);
    assert!(test_support::focus_in(window.cx, "approval-r-from-copy"));
    keys(window.cx, "escape");
    window.cx.update(|w, cx| {
        assert!(editor.focus_handle(cx).is_focused(w));
        assert_eq!(editor.text(cx).as_ref(), "日本");
    });
}

/// At dispatch, Delete, Rename and Keyboard shortcuts leave a focused terminal's marked text alone, including when
/// Delete would send immediately. Clearing the mark lets the same chord open the overview.
#[gpui::test]
fn session_shortcuts_ignore_a_focused_terminal_composition(cx: &mut TestAppContext) {
    let overview = if cfg!(target_os = "macos") {
        "cmd-/"
    } else {
        "ctrl-shift-/"
    };
    for skip in [false, true] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, if skip { skipping(&[]) } else { snapshot(&[]) });
        let agent = window.stream_of(None);
        window.go_live(agent, "agent");
        let set = window.set();
        let composition = |window: &mut Window<'_>, marked: &str| {
            window.cx.update(|window, cx| {
                let agent = set.read(cx).agent().clone();
                agent.update(cx, |agent, _| {
                    assert!(agent.is_live(), "the terminal can send input");
                    assert!(
                        agent.focus_handle().is_focused(window),
                        "the terminal has focus"
                    );
                    agent.mark_text(marked);
                    assert_eq!(agent.is_composing(window), !marked.is_empty());
                });
            });
        };
        composition(&mut window, "日本");
        window.helm.commands();
        keys(window.cx, crate::actions::RENAME_SESSION_CHORD);
        keys(window.cx, crate::actions::DELETE_SESSION_CHORD);
        keys(window.cx, overview);
        assert!(!test_support::any_open(window.cx));
        window.cx.update(|window, cx| {
            assert!(set.read(cx).agent().read(cx).is_composing(window));
        });
        assert!(
            window
                .helm
                .commands()
                .iter()
                .all(|cmd| cmd.method != farhelm_helm_client::Method::Delete)
        );
        assert!(!window.typed_into(agent));
        composition(&mut window, "");
        keys(window.cx, overview);
        assert!(
            test_support::frame(window.cx)
                .iter()
                .any(|node| node.element_id.as_deref() == Some("keyboard-shortcuts")),
            "the same chord opens the overview after composition"
        );
        keys(window.cx, "escape");
        keys(window.cx, crate::actions::DELETE_SESSION_CHORD);
        assert_eq!(test_support::any_open(window.cx), !skip);
        assert_eq!(
            window
                .helm
                .commands()
                .iter()
                .any(|cmd| cmd.method == farhelm_helm_client::Method::Delete),
            skip
        );
        app.quit();
    }
}

/// A tab shortcut stays consumed while a dialog owns the keyboard or the shown terminal holds marked text.
/// Leaving those states makes the same shortcut choose and focus the shell.
#[gpui::test]
fn tab_shortcuts_leave_dialog_focus_and_terminal_composition_alone(cx: &mut TestAppContext) {
    let (previous, next) = tab_chords();
    let mut window = open(cx, snapshot(&["t1"]));
    let agent = window.stream_of(None);
    let shell = window.stream_of(Some("t1"));
    window.go_live(agent, "agent");
    window.go_live(shell, "shell");
    let set = window.set();

    keys(window.cx, crate::actions::RENAME_SESSION_CHORD);
    assert!(window.focus_inside("rename-title"), "Rename owns focus");
    // One chord at a time: with one shell tab, previous then next would come back to the main terminal anyway.
    for chord in [next, previous] {
        keys(window.cx, chord);
        assert_eq!(window.chosen(), None, "the dialog prevents switching");
    }
    assert!(window.focus_inside("rename-title"), "Rename keeps focus");
    keys(window.cx, "escape");

    let mark_text = |window: &mut Window, text: &str| {
        window.cx.update(|w, cx| {
            let terminal = set.read(cx).agent().clone();
            terminal.update(cx, |terminal, _| {
                assert!(terminal.is_live() && terminal.focus_handle().is_focused(w));
                terminal.mark_text(text);
                assert_eq!(terminal.is_composing(w), !text.is_empty());
            });
        });
    };
    mark_text(&mut window, "日本");
    for chord in [next, previous] {
        keys(window.cx, chord);
        assert_eq!(window.chosen(), None, "marked text prevents switching");
    }
    assert!(
        window
            .cx
            .update(|w, cx| set.read(cx).agent().read(cx).is_composing(w))
    );
    assert!(
        !window.typed_into(agent),
        "the chords never reached the agent"
    );
    assert!(
        !window.typed_into(shell),
        "the chords never reached the shell"
    );
    mark_text(&mut window, "");

    keys(window.cx, next);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    keys(window.cx, "x");
    assert!(window.typed_into(shell));
}

/// A reaped tab goes quietly and the preceding shell takes over typing. The
/// exit and then the detach can both arrive before the roster changes.
/// Neither should shift the screen or announce the shell's departure.
#[gpui::test]
fn a_reaped_tab_goes_silently_and_its_predecessor_takes_focus(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2"]));
    let (agent, t1, t2) = (
        window.stream_of(None),
        window.stream_of(Some("t1")),
        window.stream_of(Some("t2")),
    );
    window.go_live(agent, "agent");
    window.go_live(t1, "first shell");
    window.go_live(t2, "second shell");
    click(window.cx, T2_TAB);
    keys(window.cx, "x");
    assert!(window.typed_into(t2), "the premise: t2 has focus");

    let set = window.set();
    let exit = serde_json::from_value(json!({
        "t": "state", "mouse": "off", "focus": false, "alt_screen": false,
        "default_fg": null, "default_bg": null, "history_trimmed": false,
        "exit": {"code": 3}
    }))
    .unwrap();
    window.opened.borrow_mut()[t2].0.output(exit);
    settle(window.cx);
    window.cx.update(|_, cx| {
        let shell = set.read(cx).shown().unwrap().read(cx);
        assert_eq!(
            shell.shown_exit(cx),
            Some(farhelm_proto::grid::ExitState::Code(3))
        );
        assert_eq!(shell.shown_lift(cx), Some(0.));
    });
    assert!(!drawn(window.cx, "terminal-exit"));
    assert_eq!(test_support::label(window.cx, "terminal-exit"), None);

    window.opened.borrow_mut()[t2]
        .0
        .detach(Some(DetachCode::TabClosed), "the tab was closed");
    settle(window.cx);
    assert!(!drawn(window.cx, "terminal-exit"));
    let painted = painted(&test_support::frame(window.cx));
    assert!(
        !painted.iter().any(|text| text.contains("Detached")),
        "no Detached line: {painted:?}"
    );

    window.push_tabs(&["t1"]);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert_eq!(window.remembered().as_deref(), Some("t1"));
    assert_eq!(window.strip_labels(), ["Agent", "Terminal 1"]);
    keys(window.cx, "y");
    assert!(window.typed_into(t1), "focus is on the preceding shell");
    assert!(!window.typed_into(agent), "the agent received no input");
}

/// A reaped tab makes its predecessor home while the header question holds
/// focus. The next key belongs to the question. Dismissing the question
/// restores focus to the shell that now shows.
#[gpui::test]
fn a_reaped_tab_leaves_focus_on_an_open_header_question(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2"]));
    let (t1, t2) = (window.stream_of(Some("t1")), window.stream_of(Some("t2")));
    window.go_live(t1, "first shell");
    window.go_live(t2, "second shell");
    click(window.cx, T2_TAB);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t2"),
        "the premise: the tab is chosen"
    );
    click(window.cx, "session-header-delete");
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("prompt-confirm"),
        "the premise: the question has focus"
    );

    window.opened.borrow_mut()[t2]
        .0
        .detach(Some(DetachCode::TabClosed), "the tab was closed");
    settle(window.cx);
    window.push_tabs(&["t1"]);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("prompt-confirm"),
        "the question kept focus"
    );

    keys(window.cx, "escape");
    assert!(
        window.cx.debug_bounds("prompt").is_none(),
        "the question closed"
    );
    keys(window.cx, "y");
    assert!(window.typed_into(t1), "focus is on the preceding shell");
}

/// The old app's settled focus case with Rename open (old `modal-focus.spec.ts`, "rename keeps focus in its field when
/// the selected tab goes away"). A reaped tab changes the chosen terminal under the dialog without the user doing
/// anything, and that spec's comment at the reference commit records that before the old terminal's veto covered
/// every open modal dialog, "the agent terminal took focus here and the rest of the typed title went to the agent".
/// Rename is about the session, which outlives its tab, so it stays open (R-2805S: "Nothing closes a dialog ... it did
/// not open"), and its field keeps focus (R-QTNR6: the terminal "never takes focus from a control that holds it").
/// Specified: with t1 chosen and live and Rename opened from a's row menu with "draft" typed into its title field, t1's
/// stream detaching as a closed tab and a row listing no tabs choose the agent terminal and leave focus inside the
/// title field; typing "ok" and Enter then sends one rename of a titled "draftok", and the agent terminal got no key.
#[gpui::test]
fn a_reaped_tab_leaves_focus_in_an_open_rename_field(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let (agent, t1) = (window.stream_of(None), window.stream_of(Some("t1")));
    window.go_live(agent, "agent");
    window.go_live(t1, "shell");
    click(window.cx, T1_TAB);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t1"),
        "the premise: the tab is chosen"
    );
    click(window.cx, "session-menu-a");
    click(window.cx, "session-menu-rename");
    assert!(
        window.focus_inside("rename-title"),
        "the premise: Rename's title field has focus"
    );
    crate::test_support::select_all_text(window.cx);
    keys(window.cx, "d r a f t");

    window.opened.borrow_mut()[t1]
        .0
        .detach(Some(DetachCode::TabClosed), "the tab was closed");
    settle(window.cx);
    window.push_tabs(&[]);
    assert_eq!(window.chosen(), None, "the agent terminal is chosen");
    assert!(
        window.focus_inside("rename-title"),
        "the title field kept focus"
    );

    keys(window.cx, "o k enter");
    let renames: Vec<_> = window
        .helm
        .commands()
        .into_iter()
        .filter(|command| command.path == "/api/sessions/a/rename")
        .collect();
    assert_eq!(renames.len(), 1, "one rename was sent: {renames:?}");
    assert_eq!(
        renames[0].body.as_ref().map(|body| body["title"].clone()),
        Some(json!("draftok")),
        "the typing before and after the reap both landed in the field"
    );
    assert!(!window.typed_into(agent), "the agent terminal got no key");
}

// ---- Staged replay -------------------------------------------------------------------------------------------------

/// Each tab has its own catch-up (old `terminal-replay-rename.spec.ts`, "reattach-lands-at-tail (tab)"). The tab's
/// replay must stay behind its own placeholder until the helm says it is complete: shown early it would draw half a
/// replay, and showing the agent terminal in its place would put typing meant for the shell into the agent. Specified:
/// with the agent terminal live and t1's replay delivered (a screen with "shell" on its first row and 100 history lines
/// above it) but not complete, choosing t1 shows t1's catch-up placeholder and no screen; once t1's replay completes,
/// t1 shows its screen (following the bottom, so no history line is in view), and a typed key reaches t1 and not the
/// agent terminal.
#[gpui::test]
fn a_tabs_replay_is_staged_on_its_own_and_shown_at_the_bottom(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let (agent, t1) = (window.stream_of(None), window.stream_of(Some("t1")));
    window.go_live(agent, "agent");
    {
        let mut opened = window.opened.borrow_mut();
        let terminal = &mut opened[t1].0;
        let asked = terminal.attach();
        let mut replay = screen(asked.cols, asked.rows, "shell");
        replay[0] = serde_json::from_value(
            json!({"t":"hello","cols":asked.cols,"rows":asked.rows,"history_cap":1000}),
        )
        .unwrap();
        let rows: Vec<_> = (0..100)
            .map(|i| {
                let text = format!("h{i}");
                json!({"w":false,"r":[[0,text.len(),text,[0,-1,-1]]]})
            })
            .collect();
        replay.push(
            serde_json::from_value(json!({"t":"history","first":0,"rows":rows,"cols":asked.cols}))
                .unwrap(),
        );
        for message in replay {
            terminal.output(message);
        }
    }
    settle(window.cx);

    click(window.cx, T1_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    let shown_text = |window: &mut Window| {
        let set = window.set();
        window.cx.update(|_, cx| {
            set.read(cx)
                .shown()
                .and_then(|terminal| terminal.read(cx).terminal_text(cx))
        })
    };
    assert!(
        window.cx.debug_bounds("terminal-connecting").is_some(),
        "t1's placeholder is drawn"
    );
    assert_eq!(shown_text(&mut window), None, "no half replay");

    window.opened.borrow_mut()[t1].0.replay_complete();
    settle(window.cx);
    assert!(window.cx.debug_bounds("terminal-connecting").is_none());
    let text = shown_text(&mut window).expect("t1's screen is shown");
    assert_eq!(text.lines().next(), Some("shell"));
    assert!(
        !text.lines().any(|line| line.starts_with('h')),
        "following the bottom: {text:?}"
    );
    keys(window.cx, "x");
    assert!(window.typed_into(t1));
    assert!(!window.typed_into(agent));
}

// ---- A stopped stream -----------------------------------------------------------------------------------------------

/// One UI holds the helm at a time, so no other window can hold this view's terminals, and a terminal whose stream
/// stopped waits alone, for its own Reconnect (decided by the migration's orchestrator on 2026-11-15). The set once
/// kept new tabs from attaching, and reconnected every waiting terminal together, while one of them waited to take the
/// session back; this is the fence against either coming back for a stream that merely stopped. Specified: with the
/// agent terminal, t1 and t3 live and all three detached as stalled, a push adding t2 opens t2's stream; a push without
/// t1 sends the agent terminal's stream nothing, and the agent terminal still offers Reconnect; Reconnect there asks
/// the agent terminal's stream to attach again, and neither t3's, which waits too, nor t2's.
#[gpui::test]
fn a_stalled_terminal_holds_back_no_other(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t3"]));
    let (agent, t1) = (window.stream_of(None), window.stream_of(Some("t1")));
    let t3 = window.stream_of(Some("t3"));
    window.go_live(agent, "agent");
    window.go_live(t1, "shell");
    window.go_live(t3, "other shell");
    for index in [agent, t1, t3] {
        window.opened.borrow_mut()[index].0.detach(
            Some(DetachCode::Stalled),
            farhelm_proto::DETACH_REASON_STALLED,
        );
    }
    settle(window.cx);
    let set = window.set();
    let offers_reconnect = |window: &mut Window| {
        window.cx.update(|_, cx| {
            set.read(cx)
                .agent()
                .read(cx)
                .status_line()
                .is_some_and(|line| line.offers_reconnect)
        })
    };
    assert!(
        offers_reconnect(&mut window),
        "the premise: the agent terminal waits"
    );

    window.push_tabs(&["t1", "t3", "t2"]);
    assert_eq!(
        window.tabs_attached().last().cloned().flatten().as_deref(),
        Some("t2"),
        "t2 attaches"
    );
    let t2 = window.stream_of(Some("t2"));
    window.received(agent);
    window.push_tabs(&["t3", "t2"]);
    assert_eq!(window.phase(t1), FakePhase::Closed, "the premise: t1 went");
    assert_eq!(
        window.received(agent),
        [],
        "a tab leaving reconnects nothing"
    );
    assert!(offers_reconnect(&mut window));

    assert_eq!(
        window.phase(t3),
        FakePhase::Detached,
        "the premise: t3 waits too"
    );
    window.received(t2);
    window.received(t3);
    click(window.cx, STATUS_RECONNECT_ID);
    assert!(
        window
            .received(agent)
            .contains(&FakeTerminalRequest::TakeControl)
    );
    settle(window.cx);
    assert!(
        !window
            .received(t3)
            .contains(&FakeTerminalRequest::TakeControl),
        "the waiting tab is not reconnected with the agent terminal"
    );
    assert!(
        !window
            .received(t2)
            .contains(&FakeTerminalRequest::TakeControl)
    );
}

// ---- The bound -----------------------------------------------------------------------------------------------------

/// The window builds terminals from a tab list it did not write (a supervisor reached over SSH, say), so it attaches at
/// most 32 tabs, as the old app did, while still listing every one so none is hidden from the user. Specified: with 35
/// tabs listed (t1 to t35), 33 streams open (the agent terminal and t1 to t32), the strip draws a tab for the agent
/// terminal and each of the 35. The shortcuts wrap through the attached tabs, where there is a terminal to focus.
/// Choosing t35 still shows the not-attached notice, which a screen reader can read (R-R6TZG), and reopening shows the
/// agent terminal.
#[gpui::test]
fn tabs_past_the_bound_are_listed_but_not_attached(cx: &mut TestAppContext) {
    let ids: Vec<String> = (1..=35).map(|n| format!("t{n}")).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&ids));
    assert_eq!(window.opened.borrow().len(), MAX_ATTACHED_TABS + 1);
    let set = window.set();
    let listed = window.cx.update(|_, cx| set.read(cx).tab_ids().len());
    assert_eq!(listed, 35);
    assert_eq!(window.strip_labels().len(), 36, "the strip lists every tab");
    let (previous, next) = tab_chords();
    keys(window.cx, previous);
    assert_eq!(window.chosen().as_deref(), Some("t32"));
    assert!(test_support::terminal_focused(window.cx));
    keys(window.cx, next);
    assert_eq!(window.chosen(), None);

    // Chosen through the set rather than a click: t35's tab is scrolled out of the strip's view.
    window.cx.update(|w, cx| {
        set.update(cx, |set, cx| {
            set.choose(Some("t35".to_owned()), &Mark::take(cx), w, cx)
        })
    });
    settle(window.cx);
    assert_eq!(
        test_support::label(window.cx, NOT_ATTACHED_ID).as_deref(),
        Some(
            "This session has more than 32 terminal tabs open. Close another tab to view this one."
        ),
        "a screen reader gets the notice too"
    );
    keys(window.cx, previous);
    keys(window.cx, next);
    assert_eq!(window.chosen().as_deref(), Some("t35"));
    assert!(window.cx.debug_bounds(NOT_ATTACHED_ID).is_some());
    drop(set);

    click(window.cx, "session-row-b");
    click(window.cx, "session-row-a");
    assert_eq!(window.chosen(), None);
    assert!(test_support::terminal_focused(window.cx));
}

/// The bound counts places, not tabs: when an attached tab goes, the first one past the bound moves into its place and
/// must attach then, or it would stay unattached for as long as the session lives. Specified: with 33 tabs listed (32
/// attached), a push without t1 opens one stream, for t33.
#[gpui::test]
fn a_tab_moving_under_the_bound_attaches(cx: &mut TestAppContext) {
    let ids: Vec<String> = (1..=33).map(|n| format!("t{n}")).collect();
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    assert_eq!(
        window.opened.borrow().len(),
        MAX_ATTACHED_TABS + 1,
        "the premise"
    );
    window.push_tabs(&refs[1..]);
    assert_eq!(window.opened.borrow().len(), MAX_ATTACHED_TABS + 2);
    assert_eq!(
        window.tabs_attached().last().cloned().flatten().as_deref(),
        Some("t33")
    );
}

// ---- Size, switching and the inert state -----------------------------------------------------------------------

/// R-1G35Z: a text size step reaches "every open terminal's text size together, hidden tabs
/// included", and each is resized; the window's own resize reaches hidden tabs the same way (the old spec's "a viewport
/// resize reflows every island, hidden ones included"). A hidden tab left at the old size would show a mangled screen
/// when chosen. Specified: with the agent terminal and t1 live and the agent terminal shown, a text size step up sends
/// t1's stream exactly one resize, to the agent terminal's new size.
#[gpui::test]
fn a_hidden_tab_is_resized_with_the_shown_terminal(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let (agent, t1) = (window.stream_of(None), window.stream_of(Some("t1")));
    window.go_live(agent, "agent");
    window.go_live(t1, "shell");
    assert_eq!(
        window.received(t1),
        [],
        "the premise: t1 is live at its size"
    );
    window.received(agent);

    window
        .cx
        .update(|_, cx| crate::terminal::text_size::step(1, cx));
    settle(window.cx);
    let agent_resize: Vec<_> = window
        .received(agent)
        .into_iter()
        .filter(|request| matches!(request, FakeTerminalRequest::Resize { .. }))
        .collect();
    assert_eq!(
        agent_resize.len(),
        1,
        "the premise: the shown terminal resized"
    );
    assert_eq!(
        window.received(t1),
        agent_resize,
        "the hidden tab follows it"
    );
}

/// Choosing another session ends the open session's terminals, tabs included (the old spec's "leaving a session with
/// tabs tears down every island"): a tab left attached would keep a stream, and a viewer, for a session no longer
/// shown. Specified: with a's agent terminal and t1 attached, selecting b closes both streams and opens b's agent
/// terminal alone.
#[gpui::test]
fn choosing_another_session_ends_every_terminal_of_the_open_one(cx: &mut TestAppContext) {
    let window = open(cx, snapshot(&["t1"]));
    let (agent, t1) = (window.stream_of(None), window.stream_of(Some("t1")));
    click(window.cx, "session-row-b");
    assert_eq!(window.phase(agent), FakePhase::Closed);
    assert_eq!(window.phase(t1), FakePhase::Closed);
    let opened = window.opened.borrow();
    assert_eq!(opened.len(), 3);
    assert_eq!(
        (opened[2].1.session.as_str(), opened[2].1.tab.as_deref()),
        ("b", None)
    );
}

impl Window<'_> {
    /// Replay the same history to both terminals so a mix-up of their keys
    /// restores a real but different line. A cut keeps the screen and only
    /// the oldest few rows, as in a stall during an initial replay.
    fn replay_history(&mut self, stream: usize, generation: Option<i64>, cut: bool) {
        {
            let mut opened = self.opened.borrow_mut();
            let terminal = &mut opened[stream].0;
            let asked = terminal.attach();
            for message in crate::terminal::attached::tests::first_screen_for(
                asked.cols,
                asked.rows,
                "live",
                generation,
                Some(crate::terminal::attached::tests::history_origin(0, 200)),
            ) {
                terminal.output(message);
            }
            terminal.output(crate::terminal::attached::tests::history(
                if cut { 3 } else { 200 },
                asked.cols,
            ));
            if cut {
                terminal.detach(Some(DetachCode::Stalled), "stalled");
            } else {
                terminal.replay_complete();
            }
        }
        settle(self.cx);
    }

    /// Only the agent's stream identifies a run. Leave the shell unnumbered
    /// even when both streams belong to the same visit.
    fn replay_both(&mut self, [main, shell]: [usize; 2], generation: Option<i64>, cut: bool) {
        self.replay_history(main, generation, cut);
        self.replay_history(shell, None, cut);
    }

    /// Read both grids, including the hidden tab. Switching to it
    /// before checking would let a restore on tab selection pass the test.
    fn reading_lines(&mut self) -> Vec<String> {
        let set = self.set();
        self.cx.update(|_, cx| {
            set.read(cx)
                .terminals()
                .map(|terminal| {
                    terminal
                        .read(cx)
                        .terminal_text(cx)
                        .unwrap()
                        .lines()
                        .next()
                        .unwrap()
                        .to_owned()
                })
                .collect()
        })
    }

    /// Start with two distinct reading places and the main tab selected.
    fn scroll_both(&mut self) -> Vec<String> {
        self.replay_both(
            [self.stream_of(None), self.stream_of(Some("t1"))],
            Some(1),
            false,
        );
        assert_eq!(self.reading_lines(), ["live", "live"]);
        assert!(test_support::terminal_focused(self.cx));
        keys(self.cx, "shift-pageup");
        click(self.cx, T1_TAB);
        assert!(test_support::terminal_focused(self.cx));
        keys(self.cx, "shift-pageup shift-pageup");
        click(self.cx, AGENT_TAB_ID);
        let lines = self.reading_lines();
        assert!(lines.iter().all(|line| line.starts_with('h')));
        assert_ne!(lines[0], lines[1]);
        lines
    }

    /// A new visit must use fresh streams. Replaying a retired stream
    /// would say nothing about the places handed off on departure.
    fn revisit(&mut self) -> [usize; 2] {
        click(self.cx, "session-row-b");
        let first = self.opened.borrow().len();
        click(self.cx, "session-row-a");
        [
            self.reopened_stream(first, None),
            self.reopened_stream(first, Some("t1")),
        ]
    }

    /// Start Restart through the header so the test can control when
    /// the helm stops waiting and when the terminal changes runs.
    fn send_restart(&mut self) -> u64 {
        click(self.cx, "session-header-restart");
        click(self.cx, "prompt-confirm");
        // Switching tabs can queue earlier commands in the same ordered
        // lane. Answer those before replying to Restart.
        for command in self.helm.commands() {
            if command.path.ends_with("/restart") {
                return command.id;
            }
            self.helm.reply(command.id, 200, None);
        }
        panic!("confirming Restart sent no request");
    }
}

/// Both tabs can be left during replay. Neither an empty staging view nor
/// the partial snapshot shown on a stall can erase the last real place.
#[gpui::test]
fn session_switch_keeps_both_places_through_unfinished_replays(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let places = window.scroll_both();
    let first = window.revisit();
    for stream in first {
        assert_eq!(window.phase(stream), FakePhase::Attaching);
    }
    let cut = window.revisit();
    window.replay_both(cut, Some(1), true);
    assert_eq!(
        window.reading_lines(),
        ["live", "live"],
        "the partial snapshots are visible"
    );
    let complete = window.revisit();
    window.replay_both(complete, Some(1), false);
    assert_eq!(window.reading_lines(), places);
}

/// A stalled replay shows a real, scrollable snapshot. Choosing to follow
/// output there supersedes the previous visit, even before the first
/// complete replay. The untouched shell still gets its old place back.
#[gpui::test]
fn scrolling_a_stalled_snapshot_supersedes_the_saved_place(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let places = window.scroll_both();
    let cut = window.revisit();
    window.replay_both(cut, Some(1), true);
    assert_eq!(window.reading_lines(), ["live", "live"]);
    let position = window.node("terminal-grid").unwrap().bounds.center();
    for lines in [10., -10.] {
        window.cx.simulate_event(gpui::ScrollEvent {
            position,
            delta: gpui::ScrollDelta::Lines(gpui::point(0., lines)),
            ..Default::default()
        });
        settle(window.cx);
        // The status band can leave a blank row above the oldest line.
        let set = window.set();
        let shown = window.cx.update(|_, cx| {
            set.read(cx)
                .shown()
                .unwrap()
                .read(cx)
                .terminal_text(cx)
                .unwrap()
        });
        assert_eq!(
            shown.lines().any(|line| line.starts_with('h')),
            lines > 0.,
            "{shown:?}"
        );
    }
    click(window.cx, STATUS_RECONNECT_ID);
    assert!(
        window
            .received(cut[0])
            .contains(&FakeTerminalRequest::TakeControl)
    );
    window.replay_history(cut[0], Some(1), false);
    assert_eq!(window.reading_lines()[0], "live");
    let complete = window.revisit();
    window.replay_both(complete, Some(1), false);
    assert_eq!(window.reading_lines(), ["live", places[1].as_str()]);
}

/// The last frame's tab buttons can keep the old set alive after a switch.
/// A reconnect finishing then must leave the saved place for the next visit.
#[gpui::test]
fn a_late_replay_cannot_take_the_place_handed_off_on_departure(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let places = window.scroll_both();
    let main = window.stream_of(None);
    window.opened.borrow_mut()[main].0.drop_link();
    settle(window.cx);

    // Hold the set ourselves so the scheduler can draw any number of frames
    // without closing the old stream before its replay has reached the viewer.
    let old = window.set();
    let main_live = |window: &mut Window<'_>| {
        window
            .cx
            .update(|_, cx| old.read(cx).main().terminal().unwrap().read(cx).is_live())
    };
    assert!(!main_live(&mut window));
    click(window.cx, "session-row-b");
    assert_ne!(window.set().entity_id(), old.entity_id());
    window.replay_history(main, Some(1), false);
    assert!(main_live(&mut window));
    drop(old);
    settle(window.cx);
    assert_eq!(window.phase(main), FakePhase::Closed);

    let first = window.opened.borrow().len();
    click(window.cx, "session-row-a");
    window.replay_both(
        [
            window.reopened_stream(first, None),
            window.reopened_stream(first, Some("t1")),
        ],
        Some(1),
        false,
    );
    assert_eq!(window.reading_lines(), places);
}

/// A protected set can return from parking without replaying. Typing in
/// its shell supersedes the place saved on departure, even on reconnect.
#[gpui::test]
fn a_resumed_shell_can_follow_again_before_reconnecting(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    window.scroll_both();
    let set = window.set();
    window
        .cx
        .update(|_, cx| set.update(cx, |set, cx| set.leave_session(cx)));
    click(window.cx, T1_TAB);
    keys(window.cx, "x");
    assert_eq!(window.reading_lines()[1], "live");
    let tab = window.stream_of(Some("t1"));
    window.opened.borrow_mut()[tab].0.drop_link();
    settle(window.cx);
    window.replay_history(tab, None, false);
    assert_eq!(window.reading_lines()[1], "live");
}

/// A window reset forgets even a place already saved for a session the
/// pane no longer shows. Remembered tab choices have a different lifetime.
#[gpui::test]
fn a_window_reset_drops_saved_reading_places(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    window.scroll_both();
    click(window.cx, "session-row-b");
    window.helm.break_channel();
    settle(window.cx);
    let first = window.opened.borrow().len();
    window.helm.connect(snapshot(&["t1"]));
    settle(window.cx);
    click(window.cx, "session-row-a");
    window.replay_both(
        [
            window.reopened_stream(first, None),
            window.reopened_stream(first, Some("t1")),
        ],
        Some(1),
        false,
    );
    assert_eq!(window.reading_lines(), ["live", "live"]);
}

/// A Restart while away needn't come through this window at all. The
/// agent carries the old history into the new run, so a text match alone
/// would hide the new screen. The shell still shows the same passage.
#[gpui::test]
fn a_restart_elsewhere_returns_only_the_agent_to_live_output(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let places = window.scroll_both();
    let streams = window.revisit();
    window.replay_both(streams, Some(2), false);
    assert_eq!(window.reading_lines(), ["live", places[1].as_str()]);
}

/// The host can still be working on Restart when we come back. Keep the
/// place on that visit, then show the new run when it replaces the old
/// one, even if the reader has scrolled farther up in the meantime.
#[gpui::test]
fn a_slow_restart_after_returning_reveals_the_new_run(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let places = window.scroll_both();
    let id = window.send_restart();
    still_waiting(&mut window, id);
    let streams = window.revisit();
    window.replay_both(streams, Some(1), false);
    assert_eq!(window.reading_lines(), places);
    assert!(test_support::terminal_focused(window.cx));
    keys(window.cx, "shift-pageup");
    let fresh = window.reading_lines();
    assert!(fresh[0].starts_with('h'));
    assert_ne!(fresh[0], places[0]);

    let main = streams[0];
    window.opened.borrow_mut()[main]
        .0
        .detach(Some(DetachCode::Other), "session restarted");
    settle(window.cx);
    assert_eq!(window.phase(main), FakePhase::Reconnecting);
    window.replay_history(main, Some(2), false);
    assert_eq!(window.reading_lines(), ["live", places[1].as_str()]);

    // Once the run changes, scrolling in it must survive an ordinary
    // connection loss even if the Restart still has no final reply.
    assert!(test_support::terminal_focused(window.cx));
    keys(window.cx, "shift-pageup");
    let new_places = window.reading_lines();
    assert!(new_places[0].starts_with('h'));
    window.opened.borrow_mut()[main].0.drop_link();
    settle(window.cx);
    window.replay_history(main, Some(2), false);
    assert_eq!(window.reading_lines(), new_places);
}

/// An older supervisor can be on either side of a session switch.
/// Exercise known to missing, missing to missing, and missing to known.
/// Only the shell can restore without a run number.
#[gpui::test]
fn a_missing_run_on_either_visit_leaves_only_the_agent_following(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let places = window.scroll_both();
    for next in [None, None, Some(1)] {
        assert!(window.reading_lines()[0].starts_with('h'));
        let streams = window.revisit();
        window.replay_both(streams, next, false);
        assert_eq!(window.reading_lines(), ["live", places[1].as_str()]);
        assert!(test_support::terminal_focused(window.cx));
        keys(window.cx, "shift-pageup");
    }
}

/// The remembered tab should get the user's next keystroke after the pane opens again, including when the agent
/// is waiting. Re-selecting that session keeps the tab shown, and explicitly choosing Agent clears the memory.
#[gpui::test]
fn reopening_a_session_focuses_the_remembered_tab_until_agent_is_chosen(cx: &mut TestAppContext) {
    let mut state = snapshot(&["t1"]);
    state[0].entries[0].value["status"] = json!({"state": "waiting"});
    let mut window = open(cx, state);
    click(window.cx, T1_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t1"));

    click(window.cx, "session-row-b");
    let first_new_stream = window.opened.borrow().len();
    click(window.cx, "session-row-a");
    let (agent, tab) = {
        let opened = window.opened.borrow();
        let find = |tab: Option<&str>| {
            opened[first_new_stream..]
                .iter()
                .position(|(_, attach)| attach.session == "a" && attach.tab.as_deref() == tab)
                .expect("the reopened session attaches both terminals")
                + first_new_stream
        };
        (find(None), find(Some("t1")))
    };
    window.go_live(agent, "agent");
    window.go_live(tab, "shell");
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert!(test_support::terminal_focused(window.cx));
    keys(window.cx, "x");
    assert!(window.typed_into(tab));
    assert!(!window.typed_into(agent));

    click(window.cx, "session-row-a");
    keys(window.cx, "y");
    assert!(window.typed_into(tab));
    assert!(!window.typed_into(agent));

    click(window.cx, AGENT_TAB_ID);
    assert_eq!(window.chosen(), None, "Agent is an explicit choice");
    click(window.cx, "session-row-b");
    click(window.cx, "session-row-a");
    assert_eq!(window.chosen(), None);
    assert!(test_support::terminal_focused(window.cx));
}

/// A short tab list can hide an open tab during remount. The pane shows Agent, and a later visit that can attach the
/// originally chosen tab still restores it.
#[gpui::test]
fn a_missing_tab_falls_back_to_agent_without_erasing_the_choice(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    click(window.cx, T1_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    click(window.cx, "session-row-b");
    window.push_tabs(&[]);

    click(window.cx, "session-row-a");
    assert_eq!(window.chosen(), None);
    assert!(test_support::terminal_focused(window.cx));
    click(window.cx, "session-row-b");
    window.push_tabs(&["t1"]);
    click(window.cx, "session-row-a");
    assert_eq!(window.chosen().as_deref(), Some("t1"));
}

/// A temporary disconnect while restoring a remembered tab must leave that tab selected and trying. If the next
/// attach gets a definitive refusal, the main terminal takes focus. A deliberate selection still explains the
/// tab's refusal and gives the user a Reconnect button.
#[gpui::test]
fn a_remembered_shell_tab_falls_back_after_a_retry_is_refused(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    click(window.cx, T1_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    click(window.cx, "session-row-b");
    let first = window.opened.borrow().len();
    click(window.cx, "session-row-a");
    let main = window.reopened_stream(first, None);
    let shell = window.reopened_stream(first, Some("t1"));
    window.go_live(main, "main terminal");
    assert_eq!(window.chosen().as_deref(), Some("t1"));

    window.opened.borrow_mut()[shell].0.drop_link();
    settle(window.cx);
    assert_eq!(window.phase(shell), FakePhase::Reconnecting);
    assert_eq!(window.chosen().as_deref(), Some("t1"));

    let reason = "The shell tab's terminal cannot be read";
    {
        let mut opened = window.opened.borrow_mut();
        let terminal = &mut opened[shell].0;
        terminal.attach();
        terminal.refuse_tab_attach(reason);
    }
    settle(window.cx);
    assert_eq!(window.chosen(), None, "the main terminal is shown");
    assert_eq!(window.phase(shell), FakePhase::Detached);
    assert!(
        window.cx.debug_bounds(T1_TAB).is_some(),
        "the shell remains listed"
    );
    keys(window.cx, "x");
    assert!(window.typed_into(main), "focus follows the fallback");
    assert!(!window.typed_into(shell));
    assert_eq!(
        window
            .cx
            .update(|_, cx| cx.global::<super::ShownTerminals>().0.get("a").cloned())
            .as_deref(),
        Some("t1"),
        "automatic fallback preserves the user's remembered tab"
    );

    click(window.cx, T1_TAB);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t1"),
        "deliberate choice remains shown"
    );
    assert_eq!(window.phase(shell), FakePhase::Detached);
    let text = painted(&test_support::frame(window.cx)).join(" ");
    assert!(
        text.contains("Detached:") && text.contains(reason),
        "{text}"
    );
    click(window.cx, STATUS_RECONNECT_ID);
    assert_eq!(window.phase(shell), FakePhase::Attaching);
}

/// Dismiss on a tab that didn't open puts the agent back on screen, but the user never chose the agent over the
/// shell they used last. That shell only failed to attach, often because of the same host trouble, and must still be
/// the one shown on returning. Dismiss has to keep it both after a refused open and while waiting for a tab that
/// was never listed (R-Z88Y9).
#[gpui::test]
fn dismissing_an_unopened_tab_keeps_the_shell_hidden_by_a_fallback(cx: &mut TestAppContext) {
    for refused in [true, false] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, snapshot(&["t1"]));
        click(window.cx, T1_TAB);
        click(window.cx, "session-row-b");
        let first = window.opened.borrow().len();
        click(window.cx, "session-row-a");
        window.go_live(window.reopened_stream(first, None), "main terminal");
        let shell = window.reopened_stream(first, Some("t1"));
        {
            let mut opened = window.opened.borrow_mut();
            let terminal = &mut opened[shell].0;
            terminal.attach();
            terminal.refuse_tab_attach("The shell tab's terminal cannot be read");
        }
        settle(window.cx);
        assert_eq!(window.chosen(), None, "the agent stands in for the shell");
        assert_eq!(window.remembered().as_deref(), Some("t1"));

        let request = window.start_opening();
        if refused {
            window
                .helm
                .reply(request, 409, Some(json!({"error":"No shell"})));
            settle(window.cx);
        } else {
            window.reply_open(request, "t2");
        }
        click(window.cx, "terminal-opening-dismiss");
        assert!(!drawn(window.cx, "terminal-opening"));
        assert_eq!(window.chosen(), None);
        assert!(test_support::terminal_focused(window.cx));
        assert_eq!(window.remembered().as_deref(), Some("t1"));

        click(window.cx, "session-row-b");
        click(window.cx, "session-row-a");
        assert_eq!(window.chosen().as_deref(), Some("t1"));
    }
}

/// The agent stays attached behind a shell tab. Switching back before the upload completes must still leave the
/// recording waiting for a new Send, and the shell itself must never accept a dictation request.
#[gpui::test]
fn a_tab_switch_disarms_pending_voice_uploads(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    let main = window.stream_of(None);
    let shell = window.stream_of(Some("t1"));
    window.go_live(main, "agent");
    window.go_live(shell, "shell");
    let set = window.set();
    let id = window.cx.update(|window, cx| {
        let terminal = set.read(cx).shown().unwrap().clone();
        let (id, _) = recordings::six_seconds("s1", "Listen.", cx);
        terminal.update(cx, |owner, cx| {
            owner.voice_ready(window, cx).unwrap();
            owner.voice_attach(id, None, window, cx);
        });
        id
    });
    settle(window.cx);
    let [FakeTransfer::Upload { answer, .. }]: [FakeTransfer; 1] =
        transfers.take().try_into().unwrap()
    else {
        panic!("expected a recording upload");
    };
    click(window.cx, T1_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    window.cx.update(|window, cx| {
        let owner = set.read(cx).shown().unwrap().read(cx);
        assert!(owner.is_live());
        assert!(owner.voice_ready(window, cx).is_err());
    });
    click(window.cx, AGENT_TAB_ID);
    assert_eq!(window.chosen(), None);
    answer.answer(Ok("/state/voice.wav".into()));
    settle(window.cx);
    assert!(!window.typed_into(main));
    assert!(!window.typed_into(shell));
    assert_eq!(
        window.cx.update(|_, cx| recordings::stopped(id, cx)),
        Some(Stopped::NotSent(Undelivered::Switched))
    );
}

/// Leave a sent upload waiting for an answer in the first shell tab. Its cancellation can then be distinguished
/// from a queued upload that never reached the fake.
fn pending_upload_in_first_tab(
    window: &mut Window<'_>,
    transfers: &mut FakeTransfers,
) -> FakeAnswer<String> {
    click(window.cx, T1_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    let tab = window.stream_of(Some("t1"));
    window.go_live(tab, "shell");
    pending_upload_in_shown(window, transfers)
}

/// Leave one unanswered copy in the terminal or chat the pane shows. Hold no view handles across the action that
/// should release it. Seeing the request makes cancellation distinguishable from never starting the read.
fn pending_copy(window: &mut Window<'_>, transfers: &mut FakeTransfers) -> FakeAnswer<Vec<u8>> {
    let set = window.set();
    window.cx.update(|_, cx| {
        if let Some(chat) = set.read(cx).main().direct_agent().cloned() {
            chat.update(cx, |chat, cx| chat.start_test_copy(cx));
        } else {
            let files = set.read(cx).shown().unwrap().read(cx).files().clone();
            files.update(cx, |files, cx| files.start_test_copy(cx));
        }
    });
    settle(window.cx);
    let [FakeTransfer::DownloadBytes { answer, .. }]: [FakeTransfer; 1] =
        transfers.take().try_into().expect("one pending request")
    else {
        panic!("expected a contents copy");
    };
    assert!(!answer.abandoned());
    assert!(notice_texts(window).is_empty());
    answer
}

/// A cancellation has to reach the window even after the session row that supplied its title has gone.
#[track_caller]
fn assert_copy_cancelled(window: &mut Window<'_>, read: FakeAnswer<Vec<u8>>) {
    assert!(read.abandoned());
    assert_eq!(
        notice_texts(window),
        ["Copying notes.txt from a was cancelled. Nothing was copied."]
    );
}

/// Let the real pane release the terminal during reset. Keeping it alive here could mask
/// an extra cancellation notice on release. Only the connection notice should appear.
#[gpui::test]
fn a_reset_that_drops_the_terminal_reports_only_the_connection_loss(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&[]), Some(handle));
    let main = window.stream_of(None);
    window.go_live(main, "notes.txt");
    let read = pending_copy(&mut window, &mut transfers);
    let terminal = {
        let set = window.set();
        window
            .cx
            .update(|_, cx| set.read(cx).shown().unwrap().downgrade())
    };

    window.helm.break_channel();
    settle(window.cx);
    assert!(terminal.upgrade().is_none(), "the pane let the terminal go");
    assert!(read.abandoned(), "the reset ended the read");
    assert!(notice_texts(&mut window).is_empty());

    window.helm.connect(snapshot(&[]));
    settle(window.cx);
    assert_eq!(
        window.cx.update(|_, cx| notices::posted(cx)),
        [Notice::ConnectionLost]
    );
}

/// Closing a shell tab ends its copy even though the containing session stays selected.
#[gpui::test]
fn closing_a_tab_cancels_its_copy(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    click(window.cx, T1_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    let tab = window.stream_of(Some("t1"));
    window.go_live(tab, "notes.txt");
    let read = pending_copy(&mut window, &mut transfers);
    window.push_tabs(&[]);
    settle(window.cx);
    assert_copy_cancelled(&mut window, read);
}

/// Finish a save on the selected surface. Starting with an empty list distinguishes
/// a later handoff from an outcome already waiting when the window was inactive.
fn finish_shown_save(
    window: &mut Window<'_>,
    transfers: &mut FakeTransfers,
    result: Result<farhelm_helm_client::SavedDownload, farhelm_helm_client::TransferError>,
) {
    let set = window.set();
    window.cx.update(|w, cx| {
        let handle = w.window_handle();
        if let Some(terminal) = set.read(cx).shown() {
            let files = terminal.read(cx).files().clone();
            files.update(cx, |files, cx| files.start_test_save(handle, cx));
        } else {
            let chat = set.read(cx).main().direct_agent().unwrap().clone();
            chat.update(cx, |chat, cx| chat.start_test_save(handle, cx));
        }
    });
    settle(window.cx);
    let [FakeTransfer::Download { answer, .. }]: [FakeTransfer; 1] =
        transfers.take().try_into().expect("one save")
    else {
        panic!("expected a download");
    };
    answer.answer(result);
    settle(window.cx);
    assert!(test_support::drawn(window.cx, "terminal-file-message-line"));
    assert!(waiting_saves(window).is_empty());
}

/// Track occurrences rather than file names. The two tabs can save the same path.
fn waiting_saves(window: &mut Window<'_>) -> Vec<u64> {
    window.cx.update(|_, cx| {
        crate::store::downloads::waiting(cx)
            .unwrap()
            .read(cx)
            .rows()
            .iter()
            .map(|row| row.key())
            .collect()
    })
}

/// A successful transfer can still leave the user looking for the file when opening failed.
fn saved_without_opening() -> farhelm_helm_client::SavedDownload {
    farhelm_helm_client::SavedDownload {
        path: "/Downloads/notes (1).txt".into(),
        open: farhelm_helm_client::OpenOutcome::NotOpened("no app".into()),
    }
}

/// Leave the surface lifetime to the pane. The fading save must reach Downloads
/// even when the reset also drops the last reference to the terminal or chat.
#[gpui::test]
fn a_reset_keeps_the_save_even_when_the_pane_releases_the_surface(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&[]), Some(handle));
    let main = window.stream_of(None);
    window.go_live(main, "notes.txt");
    finish_shown_save(&mut window, &mut transfers, Ok(saved_without_opening()));
    let terminal = {
        let set = window.set();
        window
            .cx
            .update(|_, cx| set.read(cx).shown().unwrap().downgrade())
    };
    window.helm.break_channel();
    settle(window.cx);
    assert!(terminal.upgrade().is_none());
    assert_eq!(waiting_saves(&mut window).len(), 1);

    let mut app = cx.new_app();
    let (mut transfers, handle) = FakeTransfers::new();
    let (mut window, _agents, view) = sent_while_starting_with(&mut app, &[], Some(handle));
    finish_shown_save(&mut window, &mut transfers, Ok(saved_without_opening()));
    window.helm.break_channel();
    settle(window.cx);
    assert!(view.upgrade().is_none());
    assert_eq!(waiting_saves(&mut window).len(), 1);
}

/// Give saves and copies the same reason so that only the surrounding text distinguishes them.
fn refused_transfer() -> farhelm_helm_client::TransferError {
    farhelm_helm_client::TransferError::Refused {
        status: 403,
        message: "permission denied".into(),
    }
}

/// Reconnect the same chat and shell. The connection notice accounts for any work still in
/// flight. A finished download must never add a second notice on this path.
fn reset_chat_and_shell(window: &mut Window<'_>) {
    window.helm.break_channel();
    settle(window.cx);
    assert!(
        window
            .cx
            .update(|_, cx| crate::session::current_store(cx).is_none())
    );
    window.helm.connect(direct_snapshot(&["t1"]));
    settle(window.cx);
    assert!(
        window
            .cx
            .update(|_, cx| crate::session::current_store(cx).is_some())
    );
    assert_eq!(
        window.cx.update(|_, cx| notices::posted(cx)),
        [Notice::ConnectionLost]
    );
}

/// The pane drops the whole set on reset. Keep only weak handles so the test cannot
/// extend the time available for handoff. Both failures must survive once, even with identical file names,
/// titles and reasons, whichever tab the user was reading (R-9XT34).
#[gpui::test]
fn a_reset_keeps_the_shell_and_chat_failures_once(cx: &mut TestAppContext) {
    for show_chat in [false, true] {
        let mut app = cx.new_app();
        let (mut transfers, handle) = FakeTransfers::new();
        let (mut window, _agents, chat) = sent_while_starting_with(&mut app, &["t1"], Some(handle));
        let failure = "Download failed: permission denied, File: notes.txt";
        finish_shown_save(&mut window, &mut transfers, Err(refused_transfer()));
        assert_eq!(
            test_support::label(window.cx, "terminal-file-message-line").as_deref(),
            Some(failure)
        );
        click(window.cx, T1_TAB);
        assert_eq!(window.chosen().as_deref(), Some("t1"));
        let tab = window.stream_of(Some("t1"));
        window.go_live(tab, "shell");
        finish_shown_save(&mut window, &mut transfers, Err(refused_transfer()));
        let shell = {
            let set = window.set();
            window
                .cx
                .update(|_, cx| set.read(cx).shown().unwrap().downgrade())
        };
        if show_chat {
            click(window.cx, AGENT_TAB_ID);
            assert_eq!(window.chosen(), None);
        }
        assert_eq!(
            test_support::label(window.cx, "terminal-file-message-line").as_deref(),
            Some(failure)
        );
        assert!(waiting_saves(&mut window).is_empty());
        assert!(notice_texts(&mut window).is_empty());

        reset_chat_and_shell(&mut window);
        assert!(chat.upgrade().is_none());
        assert!(shell.upgrade().is_none());
        let ids = waiting_saves(&mut window);
        assert_eq!(ids.len(), 2);

        // A second reset keeps the same two occurrences. Only closing the panel after
        // both came into view clears them, and a third reset must leave them cleared.
        reset_chat_and_shell(&mut window);
        assert_eq!(waiting_saves(&mut window), ids);
        click(window.cx, "rail-downloads");
        settle(window.cx);
        let nodes = test_support::frame(window.cx);
        for id in ids {
            let words = "Downloading notes.txt from a failed: permission denied";
            assert!(
                within(&nodes, &format!("download-result-{id}"))
                    .iter()
                    .any(|node| test_support::spoken(node) == Some(words)),
                "missing failure for download {id}"
            );
        }
        click(window.cx, "downloads-close");
        settle(window.cx);
        assert!(waiting_saves(&mut window).is_empty());
        reset_chat_and_shell(&mut window);
        assert!(waiting_saves(&mut window).is_empty());
    }
}

/// Another window taking over also retires the session. A finished failure
/// must already be in Downloads while this window waits to reconnect.
#[gpui::test]
fn displacement_keeps_a_finished_download_failure(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&[]), Some(handle));
    let main = window.stream_of(None);
    window.go_live(main, "notes.txt");
    finish_shown_save(&mut window, &mut transfers, Err(refused_transfer()));
    window.helm.displace();
    settle(window.cx);
    assert_eq!(waiting_saves(&mut window).len(), 1);
    assert!(notice_texts(&mut window).is_empty());
}

/// A copy that fails after a save can replace its failure on the same line. The old failure
/// still has a pending notice for a host outage. Rebuilding Downloads from those notices would
/// resurrect the row the user cleared. The copy itself never belongs in Downloads.
#[gpui::test]
fn a_reset_leaves_a_cleared_download_and_its_replacing_copy_failure_alone(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&[]), Some(handle));
    let main = window.stream_of(None);
    window.go_live(main, "notes.txt");
    let copy = pending_copy(&mut window, &mut transfers);
    finish_shown_save(&mut window, &mut transfers, Err(refused_transfer()));
    copy.answer(Err(refused_transfer()));
    settle(window.cx);
    assert_eq!(waiting_saves(&mut window).len(), 1);
    click(window.cx, "rail-downloads");
    settle(window.cx);
    click(window.cx, "downloads-close");
    settle(window.cx);
    assert!(waiting_saves(&mut window).is_empty());
    assert_eq!(
        test_support::label(window.cx, "terminal-file-message-line").as_deref(),
        Some("Copy failed: permission denied, File: notes.txt")
    );
    window.helm.break_channel();
    settle(window.cx);
    window.helm.connect(snapshot(&[]));
    settle(window.cx);
    assert!(waiting_saves(&mut window).is_empty());
    assert_eq!(
        window.cx.update(|_, cx| notices::posted(cx)),
        [Notice::ConnectionLost]
    );
}

/// Hiding the chat voluntarily already took its fading success off screen. A reset must
/// preserve neither that save nor a failure the user explicitly dismissed on the shell.
#[gpui::test]
fn a_reset_leaves_a_dismissed_failure_and_a_hidden_success_alone(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let (mut window, _agents, _chat) = sent_while_starting_with(cx, &["t1"], Some(handle));
    finish_shown_save(&mut window, &mut transfers, Ok(saved_without_opening()));
    click(window.cx, T1_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    let tab = window.stream_of(Some("t1"));
    window.go_live(tab, "shell");
    finish_shown_save(&mut window, &mut transfers, Err(refused_transfer()));
    click(window.cx, "terminal-file-message-line");
    settle(window.cx);
    assert!(!drawn(window.cx, "terminal-file-message-line"));
    assert!(waiting_saves(&mut window).is_empty());
    reset_chat_and_shell(&mut window);
    assert!(waiting_saves(&mut window).is_empty());
}

/// A voluntary switch drops the same terminal without retaining a success.
#[gpui::test]
fn sidebar_departure_leaves_a_fading_terminal_save_alone(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&[]), Some(handle));
    let main = window.stream_of(None);
    window.go_live(main, "notes.txt");
    finish_shown_save(&mut window, &mut transfers, Ok(saved_without_opening()));
    click(window.cx, "session-row-b");
    settle(window.cx);
    assert!(waiting_saves(&mut window).is_empty());
    assert!(notice_texts(&mut window).is_empty());
}

/// The rail can draw before the reconnect card. Without a notification outside that
/// frame the result exists but observers miss it until an unrelated redraw (R-6A4K7).
#[gpui::test]
fn a_reconnect_notifies_downloads_after_covering_the_save(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&[]), Some(handle));
    let main = window.stream_of(None);
    window.go_live(main, "notes.txt");
    finish_shown_save(&mut window, &mut transfers, Ok(saved_without_opening()));
    let notified = Rc::new(std::cell::Cell::new(false));
    let seen = notified.clone();
    let _watch = window.cx.update(|_, cx| {
        crate::ticker::set_active_override(Some(false), cx);
        let waiting = crate::store::downloads::waiting(cx).unwrap();
        cx.observe(&waiting, move |_, _| seen.set(true))
    });
    window.opened.borrow_mut()[main].0.drop_link();
    settle(window.cx);
    assert!(notified.get());
    assert_eq!(
        test_support::label(window.cx, "rail-downloads").as_deref(),
        Some("Downloads (0 running, 1 saved, 0 failed)")
    );
}

/// A shell hides the chat without leaving the session. Only switching in the sidebar
/// moves both failures. The held prompt keeps both owners alive to expose a second handoff
/// if either forgets that the user already read the rows (R-9XT34).
#[gpui::test]
fn sidebar_departure_moves_the_shell_and_parked_chats_failures_once(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let (mut window, _agents, view) = sent_while_starting_with(cx, &["t1"], Some(handle));
    let failed = || Err(farhelm_helm_client::TransferError::Lost("link lost".into()));
    finish_shown_save(&mut window, &mut transfers, failed());
    click(window.cx, T1_TAB);
    let tab = window.stream_of(Some("t1"));
    window.go_live(tab, "shell");
    assert!(waiting_saves(&mut window).is_empty());
    finish_shown_save(&mut window, &mut transfers, failed());
    click(window.cx, "session-row-b");
    settle(window.cx);
    assert!(still_holds(&mut window, &view));
    let ids = waiting_saves(&mut window);
    assert_eq!(ids.len(), 2);
    click(window.cx, "rail-downloads");
    settle(window.cx);
    for id in ids {
        assert!(window.node(&format!("download-result-{id}")).is_some());
    }
    click(window.cx, "downloads-close");
    settle(window.cx);
    assert!(waiting_saves(&mut window).is_empty());
    click(window.cx, "session-row-a");
    settle(window.cx);
    assert!(!test_support::drawn(
        window.cx,
        "terminal-file-message-line"
    ));
    click(window.cx, "session-row-b");
    settle(window.cx);
    assert!(waiting_saves(&mut window).is_empty());
    assert!(notice_texts(&mut window).is_empty());
}

/// Switching away from an ordinary terminal must explain why the clipboard still has its old contents.
#[gpui::test]
fn switching_sessions_cancels_the_terminals_copy(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&[]), Some(handle));
    let main = window.stream_of(None);
    window.go_live(main, "notes.txt");
    let read = pending_copy(&mut window, &mut transfers);
    click(window.cx, "session-row-b");
    settle(window.cx);
    assert_eq!(
        window
            .cx
            .update(|_, cx| crate::local_state::selected(cx))
            .as_deref(),
        Some("b")
    );
    assert_copy_cancelled(&mut window, read);
}

/// Deleting the session removes its title from the listing before the terminal can report its cancellation.
#[gpui::test]
fn deleting_a_session_cancels_its_copy(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&[]), Some(handle));
    let main = window.stream_of(None);
    window.go_live(main, "notes.txt");
    let read = pending_copy(&mut window, &mut transfers);
    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["b"], 1, false),
        upsert: Vec::new(),
        remove: vec!["a".into()],
    });
    settle(window.cx);
    assert!(!drawn(window.cx, "session-row-a"));
    assert_copy_cancelled(&mut window, read);
}

/// [`pending_upload_in_first_tab`] in whichever terminal is shown, which must be live.
fn pending_upload_in_shown(
    window: &mut Window<'_>,
    transfers: &mut FakeTransfers,
) -> FakeAnswer<String> {
    offer_files(window, &["Cargo.toml"]);
    one_upload(transfers, "Cargo.toml")
}

/// Offer a batch to the current terminal without keeping the terminal alive past a switch.
fn offer_files(window: &mut Window<'_>, files: &[&str]) {
    {
        let set = window.set();
        window.cx.update(|_, cx| {
            let owner = set.read(cx).shown().expect("a terminal is shown").read(cx);
            assert!(owner.is_live(), "it can take an upload");
            owner.attachments().clone().update(cx, |attachments, cx| {
                attachments.attach(
                    files
                        .iter()
                        .map(|name| Offered::File(PathBuf::from(*name)))
                        .collect(),
                    cx,
                );
            });
        });
    }
    settle(window.cx);
}

/// The fake sees only the head of the queue. Checking its name catches both premature
/// starts and a file overtaking its predecessor.
fn one_upload(transfers: &mut FakeTransfers, expected: &str) -> FakeAnswer<String> {
    let requests = transfers.take();
    let [
        FakeTransfer::Upload {
            answer, filename, ..
        },
    ]: [FakeTransfer; 1] = requests.try_into().expect("one pending request")
    else {
        panic!("the pending request was an upload");
    };
    assert!(!answer.abandoned(), "the upload is still in flight");
    assert_eq!(filename, expected);
    answer
}

/// A connection reset keeps the selected session. Return its new two streams while the remembered tab is still
/// attaching, with the retired tab's upload waiting to be reported.
fn reset_with_interrupted_tab_upload(
    window: &mut Window<'_>,
    transfers: &mut FakeTransfers,
) -> (usize, usize) {
    let answer = pending_upload_in_first_tab(window, transfers);
    window.helm.break_channel();
    settle(window.cx);
    assert!(answer.abandoned(), "the old tab's upload was interrupted");
    let first = window.opened.borrow().len();
    window.helm.connect(snapshot(&["t1"]));
    settle(window.cx);
    let main = window.reopened_stream(first, None);
    let shell = window.reopened_stream(first, Some("t1"));
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert_eq!(window.phase(shell), FakePhase::Attaching);
    assert!(window.upload_lines(None).is_empty());
    assert!(window.upload_lines(Some("t1")).is_empty());
    (main, shell)
}

/// Even if the roster still lists a tab that has closed, its initial detach settles the restore. The main
/// terminal receives the pending notice once, and a deliberate visit to the stale tab cannot consume it.
#[gpui::test]
fn a_closed_remembered_tab_routes_the_upload_notice_to_main(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    let (main, shell) = reset_with_interrupted_tab_upload(&mut window, &mut transfers);
    window.go_live(main, "main terminal");
    {
        let mut opened = window.opened.borrow_mut();
        let terminal = &mut opened[shell].0;
        terminal.attach();
        terminal.detach(Some(DetachCode::TabClosed), "the shell has closed");
    }
    settle(window.cx);
    assert_eq!(window.chosen(), None);
    let lines = window.upload_lines(None);
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].contains("Attaching Cargo.toml was interrupted"),
        "{lines:?}"
    );
    assert!(window.upload_lines(Some("t1")).is_empty());
    assert_eq!(
        window.cx.update(|_, cx| notices::posted(cx)),
        [Notice::ConnectionLost]
    );
}

/// Close can settle before the roster drops the tab or the in-flight attach answers. Its success must release
/// the carried notice to the main terminal immediately, because the tab may never report another attach state.
#[gpui::test]
fn closing_a_restoring_tab_releases_the_notice_before_the_roster_changes(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    let (_, shell) = reset_with_interrupted_tab_upload(&mut window, &mut transfers);
    click(window.cx, "session-terminal-close-t1");
    click(window.cx, "prompt-confirm");
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1, "one tab close: {sent:?}");
    assert_eq!(
        (sent[0].1, sent[0].2.as_str()),
        (
            farhelm_helm_client::Method::Delete,
            "/api/sessions/a/tabs/t1"
        )
    );
    window.helm.reply(sent[0].0, 200, None);
    settle(window.cx);

    assert_eq!(window.chosen(), None);
    assert!(
        window.cx.debug_bounds(T1_TAB).is_some(),
        "the roster has not changed"
    );
    assert_eq!(
        window.phase(shell),
        FakePhase::Attaching,
        "no initial attach result"
    );
    let lines = window.upload_lines(None);
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].contains("Attaching Cargo.toml was interrupted"),
        "{lines:?}"
    );
    window.push_tabs(&[]);
    assert_eq!(window.upload_lines(None), lines);
}

/// A single roster push can remove the remembered shell and list the shell the user just opened. Route the
/// carried notice after honoring that choice, so it reaches the new shell instead of a hidden main terminal.
#[gpui::test]
fn replacing_the_restoring_tab_in_one_push_routes_the_notice_to_the_new_shell(
    cx: &mut TestAppContext,
) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    reset_with_interrupted_tab_upload(&mut window, &mut transfers);
    click(window.cx, super::ADD_ID);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1, "one tab open: {sent:?}");
    assert_eq!(
        (sent[0].1, sent[0].2.as_str()),
        (farhelm_helm_client::Method::Post, "/api/sessions/a/tabs")
    );
    window
        .helm
        .reply(sent[0].0, 200, Some(json!({ "tab": { "id": "t2" } })));
    settle(window.cx);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert!(window.upload_lines(None).is_empty());

    window.push_tabs(&["t2"]);
    window.go_live(window.stream_of(Some("t2")), "new shell");
    assert_eq!(window.chosen().as_deref(), Some("t2"));
    let lines = window.upload_lines(Some("t2"));
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].contains("Attaching Cargo.toml was interrupted"),
        "{lines:?}"
    );
    assert!(window.upload_lines(None).is_empty());
}

/// If the remembered tab's attachment succeeds, the upload notice goes to that tab even if the main terminal
/// connected first.
#[gpui::test]
fn a_restored_shell_tab_receives_its_interrupted_upload_notice(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    let (main, shell) = reset_with_interrupted_tab_upload(&mut window, &mut transfers);
    window.go_live(main, "main terminal");
    assert!(window.upload_lines(None).is_empty());
    assert!(window.upload_lines(Some("t1")).is_empty());
    window.go_live(shell, "shell terminal");
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    let lines = window.upload_lines(Some("t1"));
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].contains("Attaching Cargo.toml was interrupted"),
        "{lines:?}"
    );
    assert!(window.upload_lines(None).is_empty());
}

/// Leaving while the restored tab is still trying moves the pending upload notice to the main window, where it
/// remains visible without a terminal of the source session mounted.
#[gpui::test]
fn leaving_during_tab_restore_posts_the_pending_upload_notice(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    let (_, shell) = reset_with_interrupted_tab_upload(&mut window, &mut transfers);
    window.opened.borrow_mut()[shell].0.drop_link();
    settle(window.cx);
    assert_eq!(window.phase(shell), FakePhase::Reconnecting);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    click(window.cx, "session-row-b");
    let posted = window.cx.update(|_, cx| notices::posted(cx));
    assert!(
        matches!(
            posted.as_slice(),
            [Notice::ConnectionLost, Notice::InterruptedUpload(_)]
        ),
        "{posted:?}"
    );
    assert_eq!(
        posted[1].text().as_ref(),
        "1 upload was interrupted. The file may or may not have arrived. Session: a. File: Cargo.toml"
    );
}

/// The only record of a file can be its untyped path. Switching sessions, resetting the window and losing the main
/// terminal to the recovery card must all preserve it, including the raw value Copy needs. A dismissed path stays gone.
#[gpui::test]
fn a_shown_path_survives_switch_reset_and_recovery(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut state = snapshot(&[]);
    state[0].entries[0].value["status"] = json!({"state": "waiting"});
    let mut window = open_with_transfers(cx, state, Some(handle));
    let main = window.stream_of(None);
    window.go_live(main, "agent");
    let answer = pending_upload_in_shown(&mut window, &mut transfers);
    let path = "/state/a \u{202E}b";
    answer.answer(Ok(path.into()));
    settle(window.cx);
    let shown = window.upload_lines(None);
    assert_eq!(shown.len(), 1);
    assert!(shown[0].contains("/state/a <U+202E>b"));
    assert!(!window.typed_into(main));

    click(window.cx, "session-row-b");
    assert!(!drawn(window.cx, attachments::STRIP_ID));
    let first = window.opened.borrow().len();
    click(window.cx, "session-row-a");
    window.go_live(window.reopened_stream(first, None), "back");
    assert_eq!(window.upload_lines(None), shown);

    window.helm.break_channel();
    settle(window.cx);
    let first = window.opened.borrow().len();
    window.helm.connect(snapshot(&[]));
    settle(window.cx);
    window.go_live(window.reopened_stream(first, None), "reset");
    assert_eq!(window.upload_lines(None), shown);

    window.push_missing(&[]);
    assert!(drawn(window.cx, CARD));
    let first = window.opened.borrow().len();
    window.push_tabs(&[]);
    window.go_live(window.reopened_stream(first, None), "recovered");
    assert_eq!(window.upload_lines(None), shown);
    click(window.cx, "terminal-attachment-copy-0");
    assert_eq!(
        window
            .cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(path)
    );
    click(window.cx, attachments::DISMISS_ID);
    assert!(window.upload_lines(None).is_empty());
    click(window.cx, "session-row-b");
    click(window.cx, "session-row-a");
    assert!(window.upload_lines(None).is_empty());
}

/// A recovery card can come up as the last shell tab goes, with the session still selected. The tab's pending upload
/// then needs a window banner, because no terminal will show it. Specified: a push that lists a as interrupted with no
/// tabs cuts t1's upload off, draws the card and posts one notice.
#[gpui::test]
fn a_recovery_card_reports_the_selected_sessions_interrupted_upload(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    let answer = pending_upload_in_first_tab(&mut window, &mut transfers);
    let mut interrupted = row("a", &[]);
    interrupted.value["status"] = json!({"state": "interrupted"});
    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["a", "b"], 2, false),
        upsert: vec![interrupted],
        remove: Vec::new(),
    });
    settle(window.cx);
    assert_eq!(
        window
            .cx
            .update(|_, cx| crate::local_state::selected(cx))
            .as_deref(),
        Some("a")
    );
    assert!(answer.abandoned());
    let posted = window.cx.update(|_, cx| notices::posted(cx));
    let [Notice::InterruptedUpload(upload)] = posted.as_slice() else {
        panic!("expected an interrupted upload above the recovery card: {posted:?}");
    };
    let dismiss = format!("notice-dismiss-interrupted-upload-{}", upload.key());
    assert_eq!(
        test_support::label(window.cx, &dismiss).as_deref(),
        Some("Dismiss")
    );
    assert!(test_support::drawn(window.cx, "session-interrupted-card"));
}

/// Losing the selected shell and retiring its session in one push leaves no strip to take
/// the interruption. The fallback terminal can still exist when the tab list changes.
#[gpui::test]
fn retiring_the_open_session_reports_its_closed_shells_upload_once(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    let answer = pending_upload_in_first_tab(&mut window, &mut transfers);
    assert_eq!(selected(window.cx).as_deref(), Some("a"));
    assert!(!answer.abandoned());
    let mut retired = row("a", &[]);
    retired.value["launch"] = crate::session_list::retired_tests::retired_launch();
    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["a", "b"], 2, false),
        upsert: vec![retired],
        remove: vec![],
    });
    settle(window.cx);
    assert!(answer.abandoned());
    let posted = window.cx.update(|_, cx| notices::posted(cx));
    assert!(
        matches!(posted.as_slice(), [Notice::InterruptedUpload(_)]),
        "{posted:?}"
    );
}

/// Leaving closes the stream. Only the shell's disappearance from the roster ends the
/// upload. The banner remains the only report when the user returns to the surviving tab.
#[gpui::test]
fn an_interrupted_upload_is_reported_once_across_a_tab_restore(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1", "t2"]), Some(handle));
    let answer = pending_upload_in_first_tab(&mut window, &mut transfers);
    click(window.cx, T2_TAB);
    click(window.cx, "session-row-b");
    assert_eq!(
        window.phase(window.stream_of(Some("t1"))),
        FakePhase::Closed
    );
    assert!(!answer.abandoned());
    assert!(notice_texts(&mut window).is_empty());
    window.push_tabs(&["t2"]);
    assert!(answer.abandoned());
    let posted = window.cx.update(|_, cx| notices::posted(cx));
    assert!(matches!(posted.as_slice(), [Notice::InterruptedUpload(_)]));
    assert_eq!(
        posted[0].text().as_ref(),
        "1 upload was interrupted. The file may or may not have arrived. Session: a. File: Cargo.toml"
    );
    let first = window.opened.borrow().len();
    click(window.cx, "session-row-a");
    assert_eq!(window.chosen().as_deref(), Some("t2"));
    window.go_live(window.reopened_stream(first, Some("t2")), "restored");
    assert!(
        test_support::frame(window.cx)
            .iter()
            .all(|node| { node.element_id.as_deref() != Some(attachments::STRIP_ID) })
    );
    assert_eq!(window.cx.update(|_, cx| notices::posted(cx)), posted);
}

/// The same session and kind can name a different terminal. Even after it
/// goes live, neither a paste nor either file from the previous terminal can
/// reach it. Both files should finish, with their paths available for Copy.
#[gpui::test]
fn a_replaced_terminal_keeps_paths_but_takes_no_pending_input(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&[]), Some(handle));
    let original = window.stream_of(None);
    window.go_live(original, "agent");
    offer_files(&mut window, &["Cargo.toml", "src/lib.rs"]);
    let file = one_upload(&mut transfers, "Cargo.toml");
    window
        .cx
        .simulate_foreign_clipboard(gpui::ClipboardItem::new_string("old".into()));
    let set = window.set();
    window.cx.update(|_, cx| {
        let terminal = set.read(cx).agent().clone();
        terminal.update(cx, |owner, cx| owner.start_paste(false, cx));
    });
    settle(window.cx);
    let first = window.opened.borrow().len();
    let mut entry = row("a", &[]);
    entry.value["agent_instance"] = json!("next");
    window.push_row(entry);
    let next = window.reopened_stream(first, None);
    window.go_live(next, "next");
    assert_eq!(window.phase(original), FakePhase::Closed);
    assert_eq!(window.phase(next), FakePhase::Attached);
    assert_eq!(window.cx.answer_clipboard_reads(), 1);
    assert!(!file.abandoned());
    file.answer(Ok("/state/one file".into()));
    settle(window.cx);
    one_upload(&mut transfers, "lib.rs").answer(Ok("/state/lib.rs".into()));
    settle(window.cx);
    assert!(!window.typed_into(original));
    assert!(!window.typed_into(next));
    assert_eq!(
        window.upload_lines(None),
        [
            "Cargo.toml uploaded to /state/one file — path not inserted because the agent changed",
            "lib.rs uploaded to /state/lib.rs — path not inserted because the agent changed",
        ]
    );
    click(window.cx, "terminal-attachment-copy-0");
    assert_eq!(
        window
            .cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("/state/one file")
    );
    offer_files(&mut window, &["Cargo.toml"]);
    one_upload(&mut transfers, "Cargo.toml").answer(Ok("/state/fresh".into()));
    settle(window.cx);
    window.assert_only_paste(next, "/state/fresh ");
}

/// A recording can finish after another agent has already attached. Keep
/// the host's copy for a fresh Send, even though the terminal is writable.
#[gpui::test]
fn replacing_a_terminal_disarms_a_recording(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&[]), Some(handle));
    let original = window.stream_of(None);
    window.go_live(original, "agent");
    let set = window.set();
    let id = window.cx.update(|window, cx| {
        let terminal = set.read(cx).agent().clone();
        let (id, _) = recordings::six_seconds("a", "Listen.", cx);
        terminal.update(cx, |owner, cx| {
            owner.voice_ready(window, cx).unwrap();
            owner.voice_attach(id, None, window, cx);
        });
        id
    });
    settle(window.cx);
    let voice = one_upload(&mut transfers, "voice-1.wav");
    let first = window.opened.borrow().len();
    let mut entry = row("a", &[]);
    entry.value["agent_instance"] = json!("next");
    window.push_row(entry);
    let next = window.reopened_stream(first, None);
    window.go_live(next, "next");
    assert!(!voice.abandoned());
    voice.answer(Ok("/state/voice.wav".into()));
    settle(window.cx);
    assert!(!window.typed_into(next));
    window.cx.update(|_, cx| {
        assert_eq!(
            recordings::stopped(id, cx),
            Some(Stopped::NotSent(Undelivered::AgentEnded))
        );
        assert_eq!(
            recordings::host_path(id, cx).as_deref(),
            Some("/state/voice.wav")
        );
    });
}

/// Only the file that completes back in the live terminal may be typed. The earlier
/// path must remain copyable even after its successor lands, with no deferred paste.
#[gpui::test]
fn a_returning_terminal_takes_only_the_path_that_arrives_after_return(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&[]), Some(handle));
    let original = window.stream_of(None);
    window.go_live(original, "agent");
    offer_files(&mut window, &["Cargo.toml", "src/lib.rs"]);
    let file = one_upload(&mut transfers, "Cargo.toml");
    click(window.cx, "session-row-b");
    assert_eq!(window.phase(original), FakePhase::Closed);
    let other = window.opened.borrow().len() - 1;
    window.go_live(other, "other");
    assert!(!file.abandoned());
    file.answer(Ok("/state/one file".into()));
    settle(window.cx);
    let next = one_upload(&mut transfers, "lib.rs");
    assert!(!window.typed_into(original));
    assert!(!window.typed_into(other));
    assert!(window.upload_lines(None).is_empty());

    let first = window.opened.borrow().len();
    click(window.cx, "session-row-a");
    let back = window.reopened_stream(first, None);
    window.go_live(back, "back");
    let line = format!(
        "Cargo.toml uploaded to /state/one file{}",
        attachments::LANDED_WHILE_AWAY
    );
    assert_eq!(
        window.upload_lines(None),
        ["Attaching lib.rs…", line.as_str()]
    );
    assert!(!window.typed_into(back));
    assert!(!next.abandoned());
    next.answer(Ok("/state/lib.rs".into()));
    settle(window.cx);
    window.assert_only_paste(back, "/state/lib.rs ");
    assert_eq!(window.upload_lines(None), [line.as_str()]);
    click(window.cx, "terminal-attachment-copy-0");
    assert_eq!(
        window
            .cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("/state/one file")
    );
    click(window.cx, attachments::DISMISS_ID);
    assert!(window.upload_lines(None).is_empty());
    assert!(!window.typed_into(back));
    assert!(transfers.take().is_empty());
    assert!(notice_texts(&mut window).is_empty());
}

/// A restored set attaches t1 while showing the main tab. A live socket alone is no
/// permission to paste into that shell, even before its first hide transition.
#[gpui::test]
fn a_returned_shell_that_has_never_been_shown_keeps_its_path(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    let answer = pending_upload_in_first_tab(&mut window, &mut transfers);
    click(window.cx, AGENT_TAB_ID);
    click(window.cx, "session-row-b");
    let first = window.opened.borrow().len();
    click(window.cx, "session-row-a");
    let shell = window.reopened_stream(first, Some("t1"));
    let main = window.reopened_stream(first, None);
    window.go_live(main, "agent");
    window.go_live(shell, "shell");
    assert_eq!(window.chosen(), None);
    assert_eq!(window.upload_lines(Some("t1")), ["Attaching Cargo.toml…"]);
    assert!(!answer.abandoned());
    answer.answer(Ok("/state/shell".into()));
    settle(window.cx);
    assert!(window.upload_lines(None).is_empty());
    click(window.cx, T1_TAB);
    let line = format!(
        "Cargo.toml uploaded to /state/shell{}",
        attachments::LANDED_WHILE_AWAY
    );
    assert_eq!(window.upload_lines(Some("t1")), [line.as_str()]);
    assert!(!window.typed_into(shell));
    assert!(!window.typed_into(main));
    assert!(notice_texts(&mut window).is_empty());
}

/// Once the last upload finishes off screen, the queue itself can go away.
/// Its path has to wait for the user's next visit and survive a second switch.
#[gpui::test]
fn a_background_path_waits_for_dismiss_without_ever_being_typed(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    let answer = pending_upload_in_first_tab(&mut window, &mut transfers);
    click(window.cx, "session-row-b");
    assert!(!answer.abandoned());
    answer.answer(Ok("/state/review".into()));
    settle(window.cx);
    assert!(notice_texts(&mut window).is_empty());
    let line = format!(
        "Cargo.toml uploaded to /state/review{}",
        attachments::LANDED_WHILE_AWAY
    );
    for visit in 1..=2 {
        let first = window.opened.borrow().len();
        click(window.cx, "session-row-a");
        let shell = window.reopened_stream(first, Some("t1"));
        window.go_live(shell, "shell");
        assert_eq!(window.chosen().as_deref(), Some("t1"));
        assert_eq!(window.upload_lines(Some("t1")), [line.as_str()]);
        assert!(drawn(window.cx, "terminal-attachment-copy-0"));
        if visit == 1 {
            click(window.cx, "session-row-b");
        } else {
            click(window.cx, attachments::DISMISS_ID);
            assert!(window.upload_lines(Some("t1")).is_empty());
        }
        assert!(!window.typed_into(shell));
    }
    assert!(transfers.take().is_empty());
}

/// A shell can disappear while the set is mounted. The surviving main terminal can
/// report the interruption immediately, so a second report in a banner would be wrong.
#[gpui::test]
fn removing_an_open_shell_reports_its_upload_only_in_the_strip(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    let answer = pending_upload_in_first_tab(&mut window, &mut transfers);
    window.push_tabs(&[]);
    assert!(answer.abandoned());
    assert_eq!(window.chosen(), None);
    let lines = window.upload_lines(None);
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].contains("Attaching Cargo.toml was interrupted"),
        "{lines:?}"
    );
    click(window.cx, "session-row-b");
    assert!(notice_texts(&mut window).is_empty());
}

/// Both queues belong to a even when neither stream is attached. Keep the filenames
/// distinct so an interruption posted for the wrong target can't satisfy the test.
fn leave_two_uploads(
    window: &mut Window<'_>,
    transfers: &mut FakeTransfers,
) -> (FakeAnswer<String>, FakeAnswer<String>) {
    window.go_live(window.stream_of(None), "agent");
    offer_files(window, &["src/lib.rs"]);
    let main = one_upload(transfers, "lib.rs");
    let tab = pending_upload_in_first_tab(window, transfers);
    click(window.cx, "session-row-b");
    assert_eq!(selected(window.cx).as_deref(), Some("b"));
    assert!(!main.abandoned() && !tab.abandoned());
    assert!(notice_texts(window).is_empty());
    (main, tab)
}

/// A missing agent is evidence only about the main terminal. The user may still
/// be counting on the shell's file when they return.
#[gpui::test]
fn a_background_recovery_card_spares_the_listed_shell_upload(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    let (main, shell) = leave_two_uploads(&mut window, &mut transfers);
    window.push_missing(&["t1"]);
    assert!(main.abandoned());
    assert!(!shell.abandoned());
    let posted = notice_texts(&mut window);
    assert_eq!(posted.len(), 1);
    assert!(posted[0].contains("lib.rs") && !posted[0].contains("Cargo.toml"));
    let first = window.opened.borrow().len();
    click(window.cx, "session-row-a");
    window.go_live(window.reopened_stream(first, Some("t1")), "shell");
    assert_eq!(window.upload_lines(Some("t1")), ["Attaching Cargo.toml…"]);
    assert_eq!(notice_texts(&mut window), posted);
}

/// When a replacement fails to start, the recovery card is for the next agent.
/// The old terminal's upload and its shell's should both finish, even when
/// neither view was around to see the change.
#[gpui::test]
fn a_replacement_on_the_recovery_card_keeps_both_background_uploads(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    let (main, shell) = leave_two_uploads(&mut window, &mut transfers);
    let mut entry = missing_row(&["t1"]);
    entry.value["agent_instance"] = json!("next");
    window.push_row(entry);
    assert!(!main.abandoned() && !shell.abandoned());
    let first = window.opened.borrow().len();
    click(window.cx, "session-row-a");
    let tab = window.reopened_stream(first, Some("t1"));
    window.go_live(tab, "shell");
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    main.answer(Ok("/state/old".into()));
    shell.answer(Ok("/state/tab".into()));
    settle(window.cx);
    window.assert_only_paste(tab, "/state/tab ");
    assert_eq!(
        window.upload_lines(Some("t1")),
        ["lib.rs uploaded to /state/old — path not inserted because the agent changed"]
    );
}

/// Retirement denies access even to a shell that is still listed. A roster change
/// alone would miss it, and neither view is alive to notice the retirement.
#[gpui::test]
fn retiring_a_background_session_interrupts_all_its_uploads(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    let (main, shell) = leave_two_uploads(&mut window, &mut transfers);
    let mut a = row("a", &["t1"]);
    a.value["launch"] = crate::session_list::retired_tests::retired_launch();
    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["a", "b"], 2, false),
        upsert: vec![a],
        remove: vec![],
    });
    settle(window.cx);
    assert!(main.abandoned() && shell.abandoned());
    let posted = notice_texts(&mut window).join("\n");
    for file in ["lib.rs", "Cargo.toml"] {
        assert_eq!(posted.matches(file).count(), 1, "{posted}");
    }
}

/// A single reset has two destinations. The hidden session gets a window notice
/// immediately, and the selected one gets a line when it reattaches.
#[gpui::test]
fn a_reset_reports_open_and_background_uploads_once(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&[]), Some(handle));
    window.go_live(window.stream_of(None), "agent");
    let hidden = pending_upload_in_shown(&mut window, &mut transfers);
    click(window.cx, "session-row-b");
    let b = window.opened.borrow().len() - 1;
    window.go_live(b, "other");
    offer_files(&mut window, &["src/lib.rs"]);
    let open = one_upload(&mut transfers, "lib.rs");
    assert!(!hidden.abandoned());
    window.helm.break_channel();
    settle(window.cx);
    assert!(open.abandoned() && hidden.abandoned());
    let reports = notice_texts(&mut window);
    assert_eq!(reports.len(), 1);
    assert!(reports[0].contains("Cargo.toml") && !reports[0].contains("lib.rs"));
    let mut state = snapshot(&[]);
    state[1] = preferences(&["b"], None);
    window.helm.connect(state);
    settle(window.cx);
    assert_eq!(selected(window.cx).as_deref(), Some("b"));
    let lines = window.upload_lines(None);
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].contains("Attaching lib.rs was interrupted"),
        "{lines:?}"
    );
    click(window.cx, "session-row-a");
    assert!(window.upload_lines(None).is_empty());
    let posted = window.cx.update(|_, cx| notices::posted(cx));
    assert_eq!(posted.len(), 2);
    assert!(posted.contains(&Notice::ConnectionLost));
    assert!(notice_texts(&mut window).contains(&reports[0]));
    assert!(transfers.take().is_empty());
}

/// The query naming b can push an omission of a after the user has already returned.
/// That omission becomes evidence only after the helm answers the query naming a.
/// The selection moves in that same update, so the upload must see the list's verdict.
#[gpui::test]
fn an_upload_survives_an_unanswered_query_but_not_a_proven_removal(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&[]), Some(handle));
    window.go_live(window.stream_of(None), "agent");
    let upload = pending_upload_in_shown(&mut window, &mut transfers);
    filter_running(&mut window);
    click(window.cx, "session-row-b");
    click(window.cx, "session-row-a");
    let commands = window.helm.commands();
    let naming = |key: &str| {
        commands
            .iter()
            .position(|command| command.body == Some(json!({"status":"running","selected": key})))
            .unwrap()
    };
    let (b, a) = (naming("b"), naming("a"));
    assert!(b < a);
    window
        .helm
        .push(change(filtered(&["b"], 2, 1), &[], &["a"]));
    for cmd in &commands[..=b] {
        window.helm.reply(cmd.id, 204, None);
    }
    settle(window.cx);
    assert_eq!(selected(window.cx).as_deref(), Some("a"));
    assert!(!drawn(window.cx, "session-row-a"));
    assert!(!upload.abandoned());
    assert!(notice_texts(&mut window).is_empty());

    window.helm.push(change(filtered(&["b"], 1, 1), &[], &[]));
    for cmd in &commands[b + 1..] {
        window.helm.reply(cmd.id, 204, None);
    }
    settle(window.cx);
    assert!(upload.abandoned());
    assert_eq!(selected(window.cx).as_deref(), Some("b"));
    let posted = window.cx.update(|_, cx| notices::posted(cx));
    assert!(
        matches!(posted.as_slice(), [Notice::InterruptedUpload(_)]),
        "{posted:?}"
    );
}

/// Start with a settled filter matching both rows. This makes a subsequent omission
/// ambiguous until either a query naming the session or our own command settles.
fn filter_running(window: &mut Window<'_>) {
    answer_everything(&mut window.helm);
    settle(window.cx);
    click(window.cx, "session-status-Running");
    let (query, body) = one_query(&mut window.helm);
    assert_eq!(
        body,
        json!({"status":"running","selected":selected(window.cx)})
    );
    window
        .helm
        .push(change(filtered(&["a", "b"], 2, 2), &[], &[]));
    window.helm.reply(query.id, 204, None);
    settle(window.cx);
}

/// A Replace begun on a must still interrupt its upload if the user moves
/// to b before the reply. Opening the replacement would steal the selection.
#[gpui::test]
fn a_late_replace_interrupts_the_filtered_sources_upload(cx: &mut TestAppContext) {
    remove_during_upload(
        cx,
        "session-menu-replace",
        farhelm_helm_client::Method::Post,
        "/api/sessions/a/replace",
    );
}

/// With the query for b still in flight, only our own Delete reply establishes
/// what happened to a. It must end the upload without another listing.
#[gpui::test]
fn a_late_delete_interrupts_the_filtered_sources_upload(cx: &mut TestAppContext) {
    remove_during_upload(
        cx,
        "session-menu-delete",
        farhelm_helm_client::Method::Delete,
        "/api/sessions/a?refuse_if_tabs_open=true",
    );
}

/// Hold the command reply until after a push omitting a. The push still belongs
/// to the filter naming a, but a is no longer the open session.
fn remove_during_upload(
    cx: &mut TestAppContext,
    action: &'static str,
    method: farhelm_helm_client::Method,
    path: &str,
) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&[]), Some(handle));
    window.go_live(window.stream_of(None), "agent");
    let upload = pending_upload_in_shown(&mut window, &mut transfers);
    filter_running(&mut window);
    click(window.cx, "session-menu-a");
    click(window.cx, action);
    click(window.cx, "prompt-confirm");
    let (id, _) = test_support::one_command(&mut window.helm, method, path);
    assert_eq!(selected(window.cx).as_deref(), Some("a"));
    click(window.cx, "session-row-b");
    let (push, reply) = if method == farhelm_helm_client::Method::Delete {
        (change(filtered(&["b"], 1, 1), &[], &["a"]), json!({}))
    } else {
        (
            change(filtered(&["n", "b"], 2, 2), &[session("n")], &["a"]),
            session("n").entry().value,
        )
    };
    window.helm.push(push);
    settle(window.cx);
    assert_eq!(selected(window.cx).as_deref(), Some("b"));
    assert!(!upload.abandoned());
    window.helm.reply(id, 200, Some(reply));
    settle(window.cx);
    assert!(upload.abandoned());
    assert_eq!(selected(window.cx).as_deref(), Some("b"));
    let posted = window.cx.update(|_, cx| notices::posted(cx));
    assert!(
        matches!(posted.as_slice(), [Notice::InterruptedUpload(_)]),
        "{posted:?}"
    );
}

/// A hidden tab has no strip the user can see. Two identical failures there need
/// distinct, persistent banners, with the title captured before a rename.
#[gpui::test]
fn identical_upload_failures_survive_reset_and_dismiss_separately(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut state = snapshot(&["t1"]);
    state[0].entries[0].value["title"] = json!("Build logs");
    let mut window = open_with_transfers(cx, state, Some(handle));
    click(window.cx, T1_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    window.go_live(window.stream_of(Some("t1")), "shell");
    offer_files(&mut window, &["Cargo.toml", "Cargo.toml"]);
    let first = one_upload(&mut transfers, "Cargo.toml");
    click(window.cx, AGENT_TAB_ID);
    assert_eq!(window.chosen(), None);
    window.push_tabs(&["t1"]);
    let error = || farhelm_helm_client::TransferError::UnpublishedUpload {
        status: 500,
        message: "disk full".into(),
    };
    first.answer(Err(error()));
    settle(window.cx);
    let second = one_upload(&mut transfers, "Cargo.toml");
    second.answer(Err(error()));
    settle(window.cx);
    let posted = window.cx.update(|_, cx| notices::posted(cx));
    let [Notice::UploadFailed(one), Notice::UploadFailed(two)] = posted.as_slice() else {
        panic!("two upload notices: {posted:?}");
    };
    assert_ne!(one.key(), two.key());
    assert_eq!(posted[0].text(), posted[1].text());
    assert_eq!(
        posted[0].text().as_ref(),
        "Attaching Cargo.toml to Build logs failed: disk full — not uploaded, and no path was inserted"
    );
    click(window.cx, T1_TAB);
    assert!(window.upload_lines(Some("t1")).is_empty());
    window.helm.break_channel();
    settle(window.cx);
    assert_eq!(window.cx.update(|_, cx| notices::posted(cx)), posted);
    window.helm.connect(snapshot(&["t1"]));
    settle(window.cx);
    for (index, key) in [one.key(), two.key()].into_iter().enumerate() {
        let dismiss = format!("notice-dismiss-failed-upload-{key}").leak();
        click(window.cx, dismiss);
        let remaining = window.cx.update(|_, cx| notices::posted(cx));
        assert_eq!(remaining.len(), 2 - index);
        assert!(remaining.contains(&Notice::ConnectionLost));
        assert!(!remaining.contains(&posted[index]));
    }
}

/// A mounted terminal can still be unreachable. The overlay covers its strip,
/// so the failure must be reported outside it and stay out of it on recovery.
#[gpui::test]
fn a_dimmed_terminal_reports_upload_failure_in_a_notice(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&[]), Some(handle));
    window.go_live(window.stream_of(None), "agent");
    let answer = pending_upload_in_shown(&mut window, &mut transfers);
    window.helm.push(change(
        listing_meta(&["a", "b"], 2, false),
        &[session("a").stale()],
        &[],
    ));
    settle(window.cx);
    assert!(drawn(window.cx, "session-unavailable"));
    assert_eq!(window.upload_lines(None), ["Attaching Cargo.toml…"]);
    assert!(!answer.abandoned());
    answer.answer(Err(farhelm_helm_client::TransferError::Lost(
        "interrupted".into(),
    )));
    settle(window.cx);
    let posted = window.cx.update(|_, cx| notices::posted(cx));
    assert!(
        matches!(posted.as_slice(), [Notice::UploadFailed(_)]),
        "{posted:?}"
    );
    assert!(
        posted[0]
            .text()
            .contains("couldn't confirm whether it uploaded")
    );
    window.push_tabs(&[]);
    assert!(window.upload_lines(None).is_empty());
    assert_eq!(window.cx.update(|_, cx| notices::posted(cx)), posted);
}

/// Session suffixes are local to a host. While both transfers are live, an answer
/// from the first host must neither reach the second nor consume its queue.
#[gpui::test]
fn two_hosts_with_the_same_bare_session_id_keep_separate_uploads(cx: &mut TestAppContext) {
    const A: &str = "00000000-0000-0000-0000-000000000001:work";
    const B: &str = "00000000-0000-0000-0000-000000000002:work";
    let mut state = snapshot(&[]);
    state[0] = crate::session_list::tests::listing(
        &[A, B],
        &[
            session(A).host(2).title("First"),
            session(B).host(3).title("Second"),
        ],
    );
    state[1] = preferences(&[A], None);
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, state, Some(handle));
    assert_eq!(selected(window.cx).as_deref(), Some(A));
    window.go_live(window.stream_of(None), "first");
    let first = pending_upload_in_shown(&mut window, &mut transfers);
    click(
        window.cx,
        "session-row-00000000-0000-0000-0000-000000000002:work",
    );
    assert_eq!(selected(window.cx).as_deref(), Some(B));
    let other = window.opened.borrow().len() - 1;
    window.go_live(other, "second");
    assert!(window.upload_lines(None).is_empty());
    let second = pending_upload_in_shown(&mut window, &mut transfers);
    assert!(!first.abandoned());
    first.answer(Ok("/first/file".into()));
    settle(window.cx);
    assert!(!second.abandoned());
    assert!(!window.typed_into(other));
    assert_eq!(window.upload_lines(None), ["Attaching Cargo.toml…"]);
    second.answer(Ok("/second/file".into()));
    settle(window.cx);
    window.assert_only_paste(other, "/second/file ");
    click(
        window.cx,
        "session-row-00000000-0000-0000-0000-000000000001:work",
    );
    let lines = window.upload_lines(None);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("/first/file"), "{lines:?}");
}

/// A closed shell's interruption has to wait while the chosen tab is beyond the attach limit. A hidden Agent
/// strip cannot report it. Leaving then shows the banner, which stays visible when a later Delete removes the
/// source under a filter without the user reopening it.
#[gpui::test]
fn leaving_an_unattached_tab_reports_an_upload_even_after_a_filtered_delete(
    cx: &mut TestAppContext,
) {
    let ids: Vec<String> = (1..=MAX_ATTACHED_TABS + 2)
        .map(|n| format!("t{n}"))
        .collect();
    let tabs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&tabs), Some(handle));
    let answer = pending_upload_in_first_tab(&mut window, &mut transfers);
    let set = window.set();
    let last = tabs.last().unwrap().to_string();
    window.cx.update(|w, cx| {
        set.update(cx, |set, cx| set.choose(Some(last), &Mark::take(cx), w, cx));
    });
    drop(set);
    settle(window.cx);
    assert!(
        window.cx.debug_bounds(NOT_ATTACHED_ID).is_some(),
        "the chosen tab has no terminal"
    );
    window.push_tabs(&tabs[1..]);
    assert!(
        window.cx.debug_bounds(NOT_ATTACHED_ID).is_some(),
        "the chosen tab remains beyond the attach limit"
    );
    assert!(
        answer.abandoned(),
        "closing the uploading tab interrupted it"
    );
    assert!(
        window.cx.update(|_, cx| notices::posted(cx)).is_empty(),
        "the source session is still open"
    );

    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: filtered(&["a", "b"], 3, 2),
        upsert: Vec::new(),
        remove: Vec::new(),
    });
    settle(window.cx);
    click(window.cx, "session-row-b");
    let posted = window.cx.update(|_, cx| notices::posted(cx));
    let [Notice::InterruptedUpload(upload)] = posted.as_slice() else {
        panic!("expected an upload notice on departure, got {posted:?}");
    };
    let wanted = format!("notice-dismiss-interrupted-upload-{}", upload.key());
    let banner_is_drawn = |cx: &mut VisualTestContext| {
        test_support::frame(cx)
            .iter()
            .any(|node| node.element_id.as_deref() == Some(wanted.as_str()))
    };
    assert!(banner_is_drawn(window.cx));

    answer_everything(&mut window.helm);
    click(window.cx, "session-menu-a");
    click(window.cx, "session-menu-delete");
    click(window.cx, "prompt-confirm");
    let (id, _) = test_support::one_command(
        &mut window.helm,
        farhelm_helm_client::Method::Delete,
        "/api/sessions/a",
    );
    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: filtered(&["b"], 2, 1),
        upsert: Vec::new(),
        remove: vec!["a".into()],
    });
    window.helm.reply(id, 200, None);
    settle(window.cx);
    assert_eq!(
        window
            .cx
            .update(|_, cx| crate::local_state::selected(cx))
            .as_deref(),
        Some("b")
    );
    assert_eq!(window.cx.update(|_, cx| notices::posted(cx)), posted);
    assert!(banner_is_drawn(window.cx));
}

/// Old `terminal-reconnect.spec.ts`, "leaving-a-session-cancels-a-pending-reconnect". Why: a wait to reattach that
/// outlived the view would attach later for a session no longer shown, under a lease nothing on screen uses, and every
/// attach takes the terminal from whatever holds it. Two waits can be running when the user leaves: a stream's own
/// reconnect wait, which ends with its stream (helm-client
/// `letting_go_of_a_stream_during_its_reconnect_wait_cancels_the_reconnect`), and the wait before a stream closed over
/// a protocol fault is opened again, which is the terminal's own timer and must end with the terminal.
///
/// Spec: with session a's agent terminal and its tab t1 live, t1's link drops, so its stream waits to reconnect, and
/// the agent terminal's stream breaks the grid format, so it is closed and its restart waits; choosing b closes t1's
/// stream and opens one for b's agent terminal; a minute later, past every wait, no other stream has been opened.
#[gpui::test]
fn leaving_a_session_cancels_its_terminals_pending_reconnects(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let (agent, t1) = (window.stream_of(None), window.stream_of(Some("t1")));
    window.go_live(agent, "agent");
    window.go_live(t1, "shell");
    window.opened.borrow_mut()[t1].0.drop_link();
    // A second hello on one attachment, which the grid model refuses.
    let hello: GridOutput =
        serde_json::from_value(json!({"t":"hello","cols":80,"rows":24,"history_cap":0})).unwrap();
    window.opened.borrow_mut()[agent].0.output(hello);
    settle(window.cx);
    assert_eq!(
        window.phase(t1),
        FakePhase::Reconnecting,
        "the premise: t1's stream waits"
    );
    assert_eq!(
        window.phase(agent),
        FakePhase::Closed,
        "the premise: the faulted stream is closed"
    );
    {
        // Scoped: a handle kept on the set would keep its terminals alive past the switch.
        let set = window.set();
        assert!(
            window
                .cx
                .update(|_, cx| set.read(cx).agent().read(cx).reconnecting()),
            "the premise: the agent terminal's restart waits"
        );
    }

    click(window.cx, "session-row-b");
    assert_eq!(window.phase(t1), FakePhase::Closed);
    test_support::advance(window.cx, std::time::Duration::from_secs(60));
    let opened: Vec<(String, Option<String>)> = window
        .opened
        .borrow()
        .iter()
        .map(|(_, attach)| (attach.session.clone(), attach.tab.clone()))
        .collect();
    assert_eq!(
        opened,
        [
            ("a".to_owned(), None),
            ("a".to_owned(), Some("t1".to_owned())),
            ("b".to_owned(), None)
        ]
    );
}

/// R-WHJ9X: a terminal of an unreachable host "keeps its last screen and tab strip dimmed and inert
/// beneath the card", and the card covers whichever terminal is shown, so every terminal goes inert, hidden tabs
/// included, and the strip takes no presses (choosing a tab would show a terminal the card does not explain).
/// Specified: once the set is made inert, every terminal reports inert, and neither a click on Terminal 1 nor a tab
/// shortcut chooses anything; made usable again, the click chooses t1, and from the main terminal a single next-tab
/// press chooses t1, so the inert assertions above would fail if the set stopped ignoring the shortcut.
#[gpui::test]
fn an_inert_set_makes_every_terminal_and_the_strip_inert(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let set = window.set();
    window
        .cx
        .update(|_, cx| set.update(cx, |set, cx| set.set_inert(true, cx)));
    settle(window.cx);
    let all_inert = window.cx.update(|_, cx| {
        set.read(cx)
            .terminals()
            .all(|terminal| terminal.read(cx).is_inert())
    });
    assert!(all_inert);
    click(window.cx, T1_TAB);
    assert_eq!(window.chosen(), None, "the strip takes no presses");
    let (previous, next) = tab_chords();
    for chord in [next, previous] {
        keys(window.cx, chord);
        assert_eq!(
            window.chosen(),
            None,
            "the shortcuts leave the inert set alone"
        );
    }

    window
        .cx
        .update(|_, cx| set.update(cx, |set, cx| set.set_inert(false, cx)));
    settle(window.cx);
    click(window.cx, T1_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    keys(window.cx, next);
    assert_eq!(
        window.chosen(),
        None,
        "next wraps around to the main terminal"
    );
    keys(window.cx, next);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t1"),
        "one press from the main terminal chooses t1"
    );
}

/// R-57121: the strip "scrolls horizontally when needed", and every control stays keyboard reachable.
/// A tab that Tab reaches while scrolled out of view would hold focus where the user cannot see it, so the strip scrolls
/// it into view, as a browser does for a focused element, once: a strip that scrolled back to the focused tab every
/// frame would undo every wheel turn while a tab holds focus. Specified: with 35 tabs, Terminal 35's button is clipped
/// by the strip; once keyboard focus moves to it, it is drawn whole; a wheel turn over the strip then scrolls it out of
/// view again, and it stays out over the next frames.
#[gpui::test]
fn a_tab_keyboard_focus_reaches_is_scrolled_into_view(cx: &mut TestAppContext) {
    let ids: Vec<String> = (1..=35).map(|n| format!("t{n}")).collect();
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    let whole = |window: &mut Window| {
        test_support::frame(window.cx)
            .iter()
            .find(|node| node.element_id.as_deref() == Some("session-terminal-tab-t35"))
            .is_some_and(|node| {
                node.visible_bounds == node.bounds && node.bounds.size.width > gpui::px(0.)
            })
    };
    assert!(
        !whole(&mut window),
        "the premise: Terminal 35 is out of view"
    );
    let set = window.set();
    let handle = window
        .cx
        .update(|_, cx| set.read(cx).tab_focus("t35"))
        .unwrap();
    // Through the focus coordinator, as the keyboard would reach it.
    window
        .cx
        .update(|w, cx| crate::focus::focus_control(&handle, &Mark::take(cx), w, cx));
    // One frame sees the focus and asks the strip to scroll, the next lays the strip out scrolled.
    test_support::redraw(window.cx);
    test_support::redraw(window.cx);
    assert!(whole(&mut window), "focus scrolled it into view");

    let strip = window
        .cx
        .debug_bounds(super::STRIP_ID)
        .expect("the strip is drawn");
    window.cx.simulate_event(gpui::ScrollEvent {
        position: strip.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(2000.), gpui::px(0.))),
        ..Default::default()
    });
    test_support::redraw(window.cx);
    test_support::redraw(window.cx);
    assert!(
        !whole(&mut window),
        "the wheel moved the strip, and focus did not pull it back"
    );
    assert!(
        window.cx.update(|w, _| handle.is_focused(w)),
        "the premise: Terminal 35 still holds focus"
    );
}

// ---- The pinned main tab and the chosen tab's reveal ---------------------------------------------------------------

/// Whether the element `id` in `nodes` is drawn under the element `ancestor`, by the frame's own parent links: which
/// part of the strip holds a control, the scrolling part ([`super::STRIP_TABS_ID`]) or a pinned end.
fn drawn_under(nodes: &[gpui::DriverNode], id: &str, ancestor: &str) -> bool {
    let Some(mut at) = nodes
        .iter()
        .position(|node| node.element_id.as_deref() == Some(id))
    else {
        panic!("{id} was not drawn");
    };
    while let Some(parent) = nodes[at].parent {
        if nodes[parent].element_id.as_deref() == Some(ancestor) {
            return true;
        }
        at = parent;
    }
    false
}

impl Window<'_> {
    /// Whether the element `id` is drawn whole in a fresh frame: nothing of it clipped, as a tab the strip has scrolled
    /// into view is, and at a real width.
    fn drawn_whole(&mut self, id: &str) -> bool {
        test_support::frame(self.cx)
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .is_some_and(|node| {
                node.visible_bounds == node.bounds && node.bounds.size.width > gpui::px(0.)
            })
    }

    /// Turn the wheel over the strip far enough to bring it back to its start, as a user scrolling away from the
    /// chosen tab would, and draw twice, so a reveal still pending would have had its frame to pull the strip back.
    fn wheel_strip_to_start(&mut self) {
        let strip = self.cx.debug_bounds(STRIP_ID).expect("the strip is drawn");
        self.cx.simulate_event(gpui::ScrollEvent {
            position: strip.center(),
            delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(20000.), gpui::px(0.))),
            ..Default::default()
        });
        test_support::redraw(self.cx);
        test_support::redraw(self.cx);
    }
}

/// The maintainer chose to pin the main tab so the main terminal stays one press away however many shell tabs are open
/// (the overflowing-tabs plan's decision); a main tab that scrolled with the shell tabs went out of view as soon as the
/// user reached a tab near the end. Specified: with 35 tabs, once Terminal 35 is chosen (so the strip has scrolled to
/// its end, the premise: Terminal 35 drawn whole and Terminal 1 not), the main tab is still drawn whole, at the strip's
/// left edge and outside the scrolling part (Terminal 35 is inside it, New terminal outside), and a press on the main
/// tab shows the agent terminal.
#[gpui::test]
fn the_main_tab_stays_pinned_while_the_shell_tabs_scroll(cx: &mut TestAppContext) {
    let ids: Vec<String> = (1..=35).map(|n| format!("t{n}")).collect();
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    let set = window.set();
    window.cx.update(|w, cx| {
        let mark = Mark::take(cx);
        set.update(cx, |set, cx| {
            set.choose(Some("t35".to_owned()), &mark, w, cx)
        });
    });
    assert!(
        window.drawn_whole(&tab_element_id("t35")) && !window.drawn_whole(T1_TAB),
        "the premise: the strip scrolled to Terminal 35, Terminal 1 out of view"
    );
    assert!(window.drawn_whole(AGENT_TAB_ID), "the main tab is in view");
    let nodes = test_support::frame(window.cx);
    let strip = test_support::bounds(window.cx, STRIP_ID);
    let agent = test_support::bounds(window.cx, AGENT_TAB_ID);
    assert!(
        (agent.left() - strip.left()).abs() < gpui::px(0.5),
        "the main tab starts the strip: Agent {agent:?}, strip {strip:?}"
    );
    assert!(
        !drawn_under(&nodes, AGENT_TAB_ID, super::STRIP_TABS_ID),
        "the main tab is pinned"
    );
    assert!(
        drawn_under(&nodes, &tab_element_id("t35"), super::STRIP_TABS_ID),
        "a shell tab scrolls"
    );
    assert!(
        !drawn_under(&nodes, super::ADD_ID, super::STRIP_TABS_ID),
        "New terminal is pinned"
    );

    click(window.cx, AGENT_TAB_ID);
    assert_eq!(
        window.chosen(),
        None,
        "the pinned main tab still chooses the agent terminal"
    );
}

/// A tab New terminal opens lands after every other tab, so in a strip that already overflows it would appear out of
/// view, and the user would be typing into a shell whose tab they cannot see (TODO.md's "Overflowing terminal tabs go
/// invisible"). Specified: with 20 tabs (the premise: Terminal 20 is clipped), a press on New terminal answered with
/// t21, and the row then listing t1 to t21, t21 is chosen and its tab is drawn whole.
#[gpui::test]
fn a_tab_new_terminal_opens_is_scrolled_into_view(cx: &mut TestAppContext) {
    let mut ids: Vec<String> = (1..=20).map(|n| format!("t{n}")).collect();
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    let agent = window.stream_of(None);
    window.go_live(agent, "agent");
    assert!(
        !window.drawn_whole(&tab_element_id("t20")),
        "the premise: the tabs overflow the strip"
    );
    tab_requests(&mut window.helm);

    click(window.cx, super::ADD_ID);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1, "one open request");
    window
        .helm
        .reply(sent[0].0, 200, Some(json!({ "tab": { "id": "t21" } })));
    settle(window.cx);
    ids.push("t21".to_owned());
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    window.push_tabs(&refs);
    assert_opening_focused(&mut window);
    assert_eq!(window.remembered().as_deref(), Some("t21"));
    assert!(
        window.drawn_whole(&tab_element_id("t21")),
        "the new tab was scrolled into view"
    );
    // The reveal belongs to the first frame with a selected tab, even if
    // its shell is still attaching. Delivery must respect a later scroll.
    window.wheel_strip_to_start();
    assert!(!window.drawn_whole(&tab_element_id("t21")));
    window.go_live(window.stream_of(Some("t21")), "ready");
    assert_eq!(window.chosen().as_deref(), Some("t21"));
    assert!(!window.drawn_whole(&tab_element_id("t21")));
}

/// When the shown tab goes (closed here or elsewhere, or reaped), its fallback becomes the shown terminal, and its tab
/// must come into view, or the strip would show no tab as chosen. The reveal is spent once per choice, so a wheel turn
/// after it is not pulled back. Specified: with 35 tabs and Terminal 35 chosen (the premise: drawn whole), a wheel turn
/// back to the strip's start leaves Terminal 35 and Terminal 34 out of view over the next frames; once the row stops
/// listing t35, t34 is chosen and drawn whole.
#[gpui::test]
fn a_close_fallback_is_scrolled_into_view_and_the_wheel_is_not_pulled_back(
    cx: &mut TestAppContext,
) {
    let ids: Vec<String> = (1..=35).map(|n| format!("t{n}")).collect();
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    let set = window.set();
    window.cx.update(|w, cx| {
        let mark = Mark::take(cx);
        set.update(cx, |set, cx| {
            set.choose(Some("t35".to_owned()), &mark, w, cx)
        });
    });
    let (t34, t35) = (tab_element_id("t34"), tab_element_id("t35"));
    assert!(
        window.drawn_whole(&t35),
        "the premise: the choice was revealed"
    );

    window.wheel_strip_to_start();
    assert!(
        !window.drawn_whole(&t35) && !window.drawn_whole(&t34),
        "the wheel moved the strip, and the spent reveal did not pull it back"
    );
    assert_eq!(
        window.chosen().as_deref(),
        Some("t35"),
        "the premise: still chosen"
    );

    window.push_tabs(&refs[..34]);
    assert_eq!(window.chosen().as_deref(), Some("t34"));
    assert!(
        window.drawn_whole(&t34),
        "the fallback was scrolled into view"
    );
}

/// Reopening a session shows the tab the user last chose (R-5H8MK), which in a long strip sits far past
/// what the new strip shows at its start; restoring it without bringing it into view would show a terminal whose tab
/// the user cannot find. Specified: with 30 tabs (all attached) and Terminal 30 chosen, leaving for session b and
/// coming back restores t30 (the premise); the new strip no longer shows Terminal 1 whole, so it scrolled away from its
/// start, where Terminal 30 would be out of view; and Terminal 30's tab is drawn whole.
#[gpui::test]
fn a_restored_tab_is_scrolled_into_view(cx: &mut TestAppContext) {
    let ids: Vec<String> = (1..=30).map(|n| format!("t{n}")).collect();
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    let set = window.set();
    window.cx.update(|w, cx| {
        let mark = Mark::take(cx);
        set.update(cx, |set, cx| {
            set.choose(Some("t30".to_owned()), &mark, w, cx)
        });
    });
    drop(set);
    assert_eq!(
        window.remembered().as_deref(),
        Some("t30"),
        "the premise: remembered"
    );

    click(window.cx, "session-row-b");
    click(window.cx, "session-row-a");
    assert_eq!(
        window.chosen().as_deref(),
        Some("t30"),
        "the premise: restored"
    );
    assert!(
        !window.drawn_whole(T1_TAB),
        "the new strip scrolled away from its start"
    );
    assert!(
        window.drawn_whole(&tab_element_id("t30")),
        "the restored tab was scrolled into view"
    );
}

/// The width tiers decide which ends of the strip stay put, and they must leave every control reachable: pinning both
/// ends in a strip that cannot also show a control's width of shell tabs would leave a focused tab nowhere to be
/// scrolled into view (R-57121 keeps the top row reachable down to a 650-pixel pane). Specified, for a main tab 50
/// pixels wide: a strip not laid out yet (zero width) pins; with shell tabs, a strip exactly as wide as the main tab, a
/// gap, a control's width of tabs and the pinned New terminal (115 pixels) pins and one a pixel narrower scrolls
/// everything; without shell tabs, the main tab and New terminal alone (87 pixels) pin and a pixel less scrolls.
#[test]
fn the_strip_pins_its_ends_only_with_room_for_a_control_of_shell_tabs() {
    use super::StripLayout::{self, Pinned, Scrolling};
    let agent = gpui::px(50.);
    let with_tabs = 50. + super::STRIP_GAP + super::PINNED_TABS_FLOOR + super::PINNED_ADD_WIDTH;
    let without_tabs = 50. + super::PINNED_ADD_WIDTH;
    assert_eq!(
        (with_tabs, without_tabs),
        (115., 87.),
        "the premise: the widths named"
    );
    assert_eq!(StripLayout::at(gpui::px(0.), agent, true), Pinned);
    assert_eq!(StripLayout::at(gpui::px(with_tabs), agent, true), Pinned);
    assert_eq!(
        StripLayout::at(gpui::px(with_tabs - 1.), agent, true),
        Scrolling
    );
    assert_eq!(
        StripLayout::at(gpui::px(without_tabs), agent, false),
        Pinned
    );
    assert_eq!(
        StripLayout::at(gpui::px(without_tabs - 1.), agent, false),
        Scrolling
    );
}

// ---- The overflow controls and the all-tabs list -------------------------------------------------------------------

/// Session a's tab ids `t1` to `t{count}`.
fn tab_ids(count: usize) -> Vec<String> {
    (1..=count).map(|n| format!("t{n}")).collect()
}

impl Window<'_> {
    /// The node drawn with element id `id` in a fresh frame, if any.
    fn node(&mut self, id: &str) -> Option<gpui::DriverNode> {
        test_support::frame(self.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id))
    }

    /// Whether the button `id`, drawn in a fresh frame, is disabled: it reports so, and neither tracks a focus handle
    /// nor takes a click. Panics if it is not drawn, or if what it reports and what it takes differ.
    fn disabled(&mut self, id: &str) -> bool {
        let node = self
            .node(id)
            .unwrap_or_else(|| panic!("{id} was not drawn"));
        let inert = !(node.flags.focusable && node.flags.click);
        assert_eq!(node.disabled, inert, "{id} reports the state it is in");
        inert
    }

    /// Where Terminal 1's tab starts, in a fresh frame: how far the shell tabs are scrolled, read from what is drawn.
    fn first_tab_left(&mut self) -> Pixels {
        self.node(T1_TAB)
            .expect("Terminal 1 is drawn")
            .bounds
            .left()
    }

    /// Choose shell tab `id` as a press on its tab would, with a fresh mark.
    fn choose(&mut self, id: &str) {
        let set = self.set();
        let id = id.to_owned();
        self.cx.update(|w, cx| {
            let mark = Mark::take(cx);
            set.update(cx, |set, cx| set.choose(Some(id), &mark, w, cx));
        });
        settle(self.cx);
    }
}

/// Only the divider and its usual spacing belong between the last tab and New terminal. Require spare room too,
/// since a strip that fits exactly would also pass with New terminal pinned to the right.
fn assert_new_terminal_follows_last_tab(window: &mut Window, last: &'static str) {
    assert!(window.drawn_whole(last));
    assert!(window.node(super::OVERFLOW_CONTROLS_ID).is_none());
    let last = test_support::bounds(window.cx, last);
    let add = test_support::bounds(window.cx, super::ADD_ID);
    let strip = test_support::bounds(window.cx, STRIP_ID);
    assert!(add.right() < strip.right(), "New {add:?}, strip {strip:?}");
    assert!(
        (add.right() - last.right() - gpui::px(super::PINNED_ADD_WIDTH)).abs() < gpui::px(1.),
        "last tab {last:?}, New {add:?}"
    );
}

/// While overflow controls show, the strip has to measure the room it would have without them. A lead box that
/// stopped growing too early would leave the controls stuck on screen even after widening to fit all three tabs.
#[gpui::test]
fn widening_the_strip_returns_new_terminal_to_the_last_tab(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2", "t3"]));
    window
        .cx
        .simulate_resize(gpui::size(gpui::px(1000.), gpui::px(700.)));
    settle(window.cx);
    assert!(window.drawn_whole(super::ALL_TABS_ID));
    assert!(!window.drawn_whole(T3_TAB));
    window
        .cx
        .simulate_resize(gpui::size(gpui::px(1600.), gpui::px(700.)));
    settle(window.cx);
    assert!(!drawn(window.cx, super::OVERFLOW_CONTROLS_ID));
    assert_new_terminal_follows_last_tab(&mut window, T3_TAB);
}

/// The overflow controls appear only when the shell tabs actually overflow and go
/// again once they fit, rather than sticking because the controls themselves took the room the tabs needed. Specified:
/// with three tabs (the premise: Terminal 3 drawn whole) no overflow control is drawn; listing twenty (the premise:
/// Terminal 20 not drawn whole) draws the scroll buttons and the all-tabs button, each whole, between the last visible
/// tab and New terminal, the back button disabled at the strip's start and the forward one enabled; listing three
/// again puts New terminal back beside Terminal 3. Only while overflowing does New terminal end the strip.
#[gpui::test]
fn overflow_controls_show_only_while_the_shell_tabs_overflow(cx: &mut TestAppContext) {
    use super::{ADD_ID, ALL_TABS_ID, OVERFLOW_CONTROLS_ID, SCROLL_BACK_ID, SCROLL_FORWARD_ID};
    let mut window = open(cx, snapshot(&["t1", "t2", "t3"]));
    assert_new_terminal_follows_last_tab(&mut window, T3_TAB);

    let ids = tab_ids(20);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    window.push_tabs(&refs);
    assert!(
        !window.drawn_whole(&tab_element_id("t20")),
        "the premise: twenty tabs overflow"
    );
    for id in [SCROLL_BACK_ID, SCROLL_FORWARD_ID, ALL_TABS_ID] {
        assert!(window.drawn_whole(id), "{id} is drawn whole");
    }
    let controls = test_support::bounds(window.cx, OVERFLOW_CONTROLS_ID);
    let add = test_support::bounds(window.cx, ADD_ID);
    let strip = test_support::bounds(window.cx, STRIP_ID);
    assert!(
        (strip.right() - add.right()).abs() < gpui::px(1.),
        "New {add:?}, strip {strip:?}"
    );
    let tabs = test_support::bounds(window.cx, super::STRIP_TABS_ID);
    assert!(
        controls.left() >= tabs.right() && controls.right() <= add.left(),
        "the controls sit between the tabs and New terminal: tabs {tabs:?}, controls {controls:?}, New {add:?}"
    );
    assert!(window.disabled(SCROLL_BACK_ID), "nothing before the start");
    assert!(!window.disabled(SCROLL_FORWARD_ID), "tabs after the end");

    window.push_tabs(&["t1", "t2", "t3"]);
    assert_new_terminal_follows_last_tab(&mut window, T3_TAB);
}

/// The scroll buttons are the pointer's way through an overflowing strip without a wheel; they must move it a useful
/// step, stop at each end with the button that has nothing left to do disabled, and leave the choice and its reveal
/// alone (the plan: manual scrolling is never fought). Specified: with twenty tabs and the main terminal shown, a press
/// on forward moves Terminal 1 left by most of the scrolling part's width (between 70 and 90 percent of it) and a
/// further frame leaves it there; pressing forward until it is disabled (at most 40 presses) brings Terminal 20 in
/// whole with back enabled; pressing back until it is disabled brings Terminal 1 in whole with forward enabled; and
/// the main terminal is still the one shown.
#[gpui::test]
fn the_scroll_buttons_step_the_tabs_and_stop_at_each_end(cx: &mut TestAppContext) {
    use super::{SCROLL_BACK_ID, SCROLL_FORWARD_ID, STRIP_TABS_ID};
    let ids = tab_ids(20);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    let viewport = test_support::bounds(window.cx, STRIP_TABS_ID).size.width;
    let start = window.first_tab_left();

    click(window.cx, SCROLL_FORWARD_ID);
    let moved = start - window.first_tab_left();
    assert!(
        moved > viewport * 0.7 && moved < viewport * 0.9,
        "one step is most of the visible width: moved {moved:?} of {viewport:?}"
    );
    let stepped = window.first_tab_left();
    test_support::redraw(window.cx);
    assert_eq!(
        window.first_tab_left(),
        stepped,
        "nothing pulls the step back"
    );

    for _ in 0..40 {
        if window.disabled(SCROLL_FORWARD_ID) {
            break;
        }
        click(window.cx, SCROLL_FORWARD_ID);
    }
    assert!(
        window.disabled(SCROLL_FORWARD_ID),
        "forward stops at the end"
    );
    assert!(
        window.drawn_whole(&tab_element_id("t20")),
        "the last tab is in view"
    );
    assert!(!window.disabled(SCROLL_BACK_ID), "back has tabs to show");

    for _ in 0..40 {
        if window.disabled(SCROLL_BACK_ID) {
            break;
        }
        click(window.cx, SCROLL_BACK_ID);
    }
    assert!(window.disabled(SCROLL_BACK_ID), "back stops at the start");
    assert!(window.drawn_whole(T1_TAB), "the first tab is in view");
    assert!(
        !window.disabled(SCROLL_FORWARD_ID),
        "forward has tabs to show"
    );
    assert_eq!(window.chosen(), None, "scrolling chose nothing");
}

/// A scroll button's state is drawn before the frame lays the strip out, and a reveal of the chosen tab moves the strip
/// only during that layout; without a second look the forward button would stay enabled at the very end it was scrolled
/// to, and a press would do nothing. Specified: with twenty tabs (the premise: forward enabled), choosing Terminal 20
/// scrolls it into view (the premise) and, in the frames the choice settles in, disables forward and enables back.
#[gpui::test]
fn the_scroll_buttons_follow_a_reveal_in_the_same_frame(cx: &mut TestAppContext) {
    use super::{SCROLL_BACK_ID, SCROLL_FORWARD_ID};
    let ids = tab_ids(20);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    assert!(
        !window.disabled(SCROLL_FORWARD_ID),
        "the premise: forward starts enabled"
    );
    window.choose("t20");
    assert!(
        window.drawn_whole(&tab_element_id("t20")),
        "the premise: the choice was revealed"
    );
    assert!(window.disabled(SCROLL_FORWARD_ID), "forward is at its end");
    assert!(!window.disabled(SCROLL_BACK_ID), "back is not");
}

/// The all-tabs list is the one control that reaches any tab in a press however far the strip is scrolled (the plan's
/// decision), so it must list every tab, say which is shown, start where the user is, and show what they pick. The
/// shown one is reported pressed, as the strip's tabs are: the rows are buttons in a group (a menu could not hold their
/// ×s), and a button's selected state is one assistive technology does not announce. Specified: with twenty tabs and
/// Terminal 5 chosen, a press on the all-tabs button opens a list holding the main terminal's row and one row per shell
/// tab, each a button, only Terminal 5's reported pressed and none reported selected; exactly one × per shell tab, each
/// beside its own row, so none beside the main terminal's; focus on Terminal 5's row; a press on Terminal 17's row
/// closes the list, shows Terminal 17, whose tab is drawn whole, and focuses the terminal.
#[gpui::test]
fn the_all_tabs_list_lists_every_tab_and_shows_the_one_chosen(cx: &mut TestAppContext) {
    use super::{
        ALL_TABS_AGENT_ID, ALL_TABS_ID, ALL_TABS_MENU_ID, all_tabs_close_id, all_tabs_row_id,
    };
    let ids = tab_ids(20);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    window.choose("t5");

    click(window.cx, ALL_TABS_ID);
    let nodes = test_support::frame(window.cx);
    let in_list = |node: &&gpui::DriverNode| {
        node.element_id
            .as_deref()
            .is_some_and(|id| id.starts_with("session-terminal-all-tabs-"))
    };
    let pressed: Vec<String> = nodes
        .iter()
        .filter(in_list)
        .filter(|node| node.toggled == Some(gpui::Toggled::True))
        .filter_map(|node| node.element_id.as_ref().map(ToString::to_string))
        .collect();
    assert_eq!(
        pressed,
        [all_tabs_row_id("t5")],
        "only the shown tab is ticked"
    );
    assert!(
        !nodes
            .iter()
            .filter(in_list)
            .any(|node| node.selected.is_some()),
        "no row reports a selected state, which a button does not announce"
    );
    let row_roles: Vec<_> = std::iter::once(ALL_TABS_AGENT_ID.to_owned())
        .chain(ids.iter().map(|id| all_tabs_row_id(id)))
        .map(|row| {
            nodes
                .iter()
                .find(|node| node.element_id.as_deref() == Some(row.as_str()))
                .and_then(|node| node.role)
        })
        .collect();
    assert!(
        row_roles
            .iter()
            .all(|role| *role == Some(gpui::Role::Button)),
        "every row is a button: {row_roles:?}"
    );
    let drawn = |id: &str| {
        nodes
            .iter()
            .any(|node| node.element_id.as_deref() == Some(id))
    };
    assert!(drawn(ALL_TABS_MENU_ID), "the list opened");
    assert!(drawn(ALL_TABS_AGENT_ID), "the main terminal's row");
    for id in &ids {
        assert!(drawn(&all_tabs_row_id(id)), "{id}'s row");
        assert!(drawn(&all_tabs_close_id(id)), "{id}'s ×");
    }
    let closes = nodes
        .iter()
        .filter(|node| {
            node.element_id
                .as_deref()
                .is_some_and(|id| id.starts_with("session-terminal-all-tabs-close-"))
        })
        .count();
    assert_eq!(
        closes,
        ids.len(),
        "one × per shell tab, so none for the main terminal's row"
    );
    assert_eq!(
        test_support::focused_id(window.cx),
        Some(all_tabs_row_id("t5")),
        "focus starts on the shown tab's row"
    );

    click(window.cx, "session-terminal-all-tabs-tab-t17");
    assert!(
        !test_support::drawn(window.cx, ALL_TABS_MENU_ID),
        "choosing closes the list"
    );
    assert_eq!(window.chosen().as_deref(), Some("t17"));
    assert!(
        window.drawn_whole(&tab_element_id("t17")),
        "the chosen tab was scrolled into view"
    );
    assert!(
        test_support::terminal_focused(window.cx),
        "its terminal has focus"
    );
}

/// The last stop in the list can close a shell. End then Enter must switch to that shell instead. Open on
/// a late tab so the test also catches a wrapper that breaks the initial scroll to the shown row.
#[gpui::test]
fn home_and_end_in_all_tabs_switch_to_rows_and_skip_close_buttons(cx: &mut TestAppContext) {
    use super::{ALL_TABS_AGENT_ID, ALL_TABS_ID, ALL_TABS_MENU_ID, all_tabs_row_id};
    let ids = tab_ids(30);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    window
        .cx
        .simulate_resize(gpui::size(gpui::px(1000.), gpui::px(700.)));
    settle(window.cx);
    window.choose("t29");
    assert_eq!(window.chosen().as_deref(), Some("t29"));
    click(window.cx, ALL_TABS_ID);
    assert_eq!(
        test_support::focused_id(window.cx),
        Some(all_tabs_row_id("t29"))
    );
    assert!(!window.drawn_whole(ALL_TABS_AGENT_ID), "the list overflows");
    assert!(window.drawn_whole(&all_tabs_row_id("t29")));

    keys(window.cx, "home");
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some(ALL_TABS_AGENT_ID)
    );
    assert!(window.drawn_whole(ALL_TABS_AGENT_ID));
    keys(window.cx, "shift-end");
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some(ALL_TABS_AGENT_ID)
    );
    keys(window.cx, "end");
    assert_eq!(
        test_support::focused_id(window.cx),
        Some(all_tabs_row_id("t30"))
    );
    assert!(window.drawn_whole(&all_tabs_row_id("t30")));
    assert_eq!(window.chosen().as_deref(), Some("t29"), "only focus moved");
    keys(window.cx, "enter");
    assert!(!drawn(window.cx, ALL_TABS_MENU_ID));
    assert_eq!(window.chosen().as_deref(), Some("t30"));
    assert!(test_support::terminal_focused(window.cx));
}

/// End highlights a tab, but Enter must leave it alone once the wheel has scrolled it away.
/// A second End asks for the same row again. The very next Enter must work even before the
/// screen catches up, though focus never left that row.
#[gpui::test]
fn end_in_all_tabs_can_reveal_a_scrolled_away_row_again(cx: &mut TestAppContext) {
    use super::{ALL_TABS_ID, ALL_TABS_MENU_ID, all_tabs_row_id};
    let ids = tab_ids(30);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    window
        .cx
        .simulate_resize(gpui::size(gpui::px(1000.), gpui::px(700.)));
    settle(window.cx);
    assert_eq!(window.chosen(), None);
    click(window.cx, ALL_TABS_ID);
    let position = test_support::bounds(window.cx, ALL_TABS_MENU_ID).center();
    window.point_at(position);
    keys(window.cx, "end");
    let last = all_tabs_row_id("t30");
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some(last.as_str())
    );
    assert!(window.drawn_whole(&last));
    test_support::show_next_frame(window.cx);
    assert_eq!(window.cx.update(|w, _| w.mouse_position()), position);
    window.cx.simulate_event(gpui::ScrollEvent {
        position,
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(2000.))),
        ..Default::default()
    });
    test_support::show_next_frame(window.cx);
    let nodes = test_support::frame(window.cx);
    let row = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(last.as_str()))
        .unwrap();
    assert!(row.flags.focused && row.visible_bounds.is_empty());
    keys(window.cx, "enter");
    assert!(drawn(window.cx, ALL_TABS_MENU_ID));
    assert_eq!(window.chosen(), None);
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some(last.as_str())
    );

    // No presentation between the new reveal request and the press that depends on it.
    window.cx.update(|w, cx| {
        for key in ["end", "enter"] {
            assert!(w.dispatch_keystroke(gpui::Keystroke::parse(key).unwrap(), cx));
        }
    });
    settle(window.cx);
    assert!(!drawn(window.cx, ALL_TABS_MENU_ID));
    assert_eq!(window.chosen().as_deref(), Some("t30"));
}

/// The list is a menu its button opens, so Escape must close it and give focus back where it was before the list
/// opened, as R-DK175 has every menu do (R-CVYYR), or a keyboard user would land somewhere else in the window. Under
/// the macOS click rule the click that opens the list never focuses the button, so focus goes back to whatever held it
/// before; under the Linux rule the click focuses the button, so that is where it goes. Specified: with twenty tabs and
/// the main terminal shown, under each click rule in turn (macOS first, so the Linux pass starts with focus off the
/// button), a click on the all-tabs button opens its list with focus on its main terminal's row (the premise: Escape
/// starts inside the list), and Escape closes it with focus where it was before the click under the macOS rule and
/// on the all-tabs button under the Linux rule.
#[gpui::test]
fn escape_closes_the_all_tabs_list_with_focus_back_on_its_button(cx: &mut TestAppContext) {
    use super::{ALL_TABS_ID, ALL_TABS_MENU_ID};
    let ids = tab_ids(20);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let window = open(cx, snapshot(&refs));
    for click_focuses in [false, true] {
        window
            .cx
            .update(|_, cx| crate::focus::set_click_focuses_controls(click_focuses, cx));
        let before = test_support::focused_id(window.cx);
        assert_ne!(
            before.as_deref(),
            Some(ALL_TABS_ID),
            "the premise: focus starts off the all-tabs button"
        );
        click(window.cx, ALL_TABS_ID);
        assert!(
            test_support::drawn(window.cx, ALL_TABS_MENU_ID),
            "the premise: open"
        );
        assert_eq!(
            test_support::focused_id(window.cx).as_deref(),
            Some(super::ALL_TABS_AGENT_ID),
            "the premise: focus is in the list, on the shown tab's row"
        );
        keys(window.cx, "escape");
        test_support::redraw(window.cx);
        assert!(!test_support::drawn(window.cx, ALL_TABS_MENU_ID), "closed");
        let expected = if click_focuses {
            Some(ALL_TABS_ID.to_owned())
        } else {
            before
        };
        assert_eq!(
            test_support::focused_id(window.cx),
            expected,
            "click_focuses_controls = {click_focuses}"
        );
    }
}

/// A × in the all-tabs list closes a tab that may be scrolled far out of the strip, from a list that must go before the
/// question opens; a question hung from the list's row would hang from nothing, and one hung from the tab's own × from
/// a place off screen (the plan's acceptance criterion). Specified: with twenty tabs, the list open, a press on
/// the third tab's × asks about its stored number, Terminal 23, below the all-tabs button and across it.
/// Confirming sends exactly one DELETE, for t3.
#[gpui::test]
fn closing_from_the_all_tabs_list_asks_under_the_all_tabs_button(cx: &mut TestAppContext) {
    use super::{ALL_TABS_ID, ALL_TABS_MENU_ID};
    let ids = tab_ids(20);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut initial = snapshot(&refs);
    initial[0].entries[0].value["tabs"][2]["number"] = json!(23);
    let mut window = open(cx, initial);
    tab_requests(&mut window.helm);
    click(window.cx, ALL_TABS_ID);
    click(window.cx, "session-terminal-all-tabs-close-t3");
    assert!(
        !test_support::drawn(window.cx, ALL_TABS_MENU_ID),
        "the list closed first"
    );
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 23?".to_owned()), 1)
    );
    let toggle = test_support::bounds(window.cx, ALL_TABS_ID);
    let question = test_support::bounds(window.cx, "prompt");
    assert!(
        question.top() >= toggle.bottom()
            && question.left() <= toggle.right()
            && question.right() >= toggle.left(),
        "the question hangs under the all-tabs button: button {toggle:?}, question {question:?}"
    );
    assert_eq!(
        deleted(&mut window.helm),
        [] as [String; 0],
        "nothing sent yet"
    );

    click(window.cx, "prompt-confirm");
    assert_eq!(deleted(&mut window.helm), ["t3"]);
}

/// With Skip session confirmations on, the list's × closes the tab at once, as the strip's × does (R-CR7XB: the switch
/// skips "terminal-tab Close"). Specified: with twenty tabs and the switch on, the list's × for Terminal 3 closes the
/// list, asks nothing and sends exactly one DELETE, for t3.
#[gpui::test]
fn closing_from_the_all_tabs_list_skips_the_question_when_confirmations_are_skipped(
    cx: &mut TestAppContext,
) {
    use super::{ALL_TABS_ID, ALL_TABS_MENU_ID};
    let ids = tab_ids(20);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, skipping(&refs));
    tab_requests(&mut window.helm);
    click(window.cx, ALL_TABS_ID);
    click(window.cx, "session-terminal-all-tabs-close-t3");
    assert!(!test_support::drawn(window.cx, ALL_TABS_MENU_ID), "closed");
    assert_eq!(window.questions(), (None, 0), "nothing asked");
    assert_eq!(deleted(&mut window.helm), ["t3"]);
}

/// The width tiers decide which overflow controls a pinned strip keeps, and the scroll buttons go first so the
/// all-tabs button, which reaches any tab, stays (the plan's acceptance criterion); the all-tabs button in turn never
/// takes the control's width of shell tabs the pinned layout keeps for a focused tab ([`super::PINNED_TABS_FLOOR`]).
/// Specified, for a main tab 50 pixels wide: a strip not laid out yet gets every control; a strip exactly as wide as
/// the main tab, the gap, a tab's width of shell tabs, both scroll buttons, the all-tabs button and New terminal gets
/// every control, and one a pixel narrower only the all-tabs button; a strip exactly as wide as the main tab, the gap,
/// a control's width of shell tabs, the all-tabs button and New terminal keeps the all-tabs button, and one a pixel
/// narrower none.
#[test]
fn a_tight_strip_drops_the_scroll_buttons_before_the_all_tabs_button() {
    use super::OverflowTier::{self, ArrowsAndMenu, Menu, NoRoom};
    let agent = gpui::px(50.);
    let beside = |tabs: f32, controls: f32| {
        50. + super::STRIP_GAP + tabs + controls + super::PINNED_ADD_WIDTH
    };
    let full = beside(
        super::ARROWS_TABS_FLOOR,
        super::ARROWS_ROOM + super::MENU_ROOM,
    );
    let menu = beside(super::PINNED_TABS_FLOOR, super::MENU_ROOM);
    assert_eq!((full, menu), (271., 143.), "the premise: the widths named");
    assert_eq!(OverflowTier::at(gpui::px(0.), agent), ArrowsAndMenu);
    assert_eq!(OverflowTier::at(gpui::px(full), agent), ArrowsAndMenu);
    assert_eq!(OverflowTier::at(gpui::px(full - 1.), agent), Menu);
    assert_eq!(OverflowTier::at(gpui::px(menu), agent), Menu);
    assert_eq!(OverflowTier::at(gpui::px(menu - 1.), agent), NoRoom);
}

impl Window<'_> {
    /// The largest number of shell tabs, `t1` onwards, that session a's strip shows without the overflow controls, found
    /// by listing one more at a time (up to 40) until the controls appear; the strip is left listing that many. For a
    /// test that needs a strip on the very edge of overflowing, whatever the test text system makes a tab's width.
    fn most_tabs_that_fit(&mut self) -> usize {
        for count in 1..=40 {
            let ids = tab_ids(count);
            let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
            self.push_tabs(&refs);
            if self.node(super::OVERFLOW_CONTROLS_ID).is_some() {
                let fit = tab_ids(count - 1);
                let refs: Vec<&str> = fit.iter().map(String::as_str).collect();
                self.push_tabs(&refs);
                assert!(
                    self.node(super::OVERFLOW_CONTROLS_ID).is_none(),
                    "the premise: {} tabs fit again",
                    count - 1
                );
                return count - 1;
            }
        }
        panic!("forty tabs never overflowed the strip");
    }
}

/// GPUI places a reveal against the viewport the frame before left, and the frame that first draws the overflow
/// controls narrows that viewport by their width. A tab New terminal opens in a strip it makes overflow is revealed in
/// the frame that first lays it out, flush with the wide viewport's right edge, and the next frame's controls would
/// then cover it, unless the frame that decides to show them asks for the reveal again (`TerminalSet::strip`'s layout
/// check: that frame moves nothing, so only the request it carries into the next lets that frame see the viewport
/// move). This is the review finding that the controls could leave a chosen tab clipped on the frame they appear.
/// Specified: with as many tabs as fit without the controls (the premise: none drawn), New terminal answered with one
/// more tab and the row then listing it, that tab is chosen, the controls are drawn (the premise: the strip now
/// overflows), and the new tab is drawn whole.
#[gpui::test]
fn a_tab_that_makes_the_strip_overflow_stays_whole_beside_the_controls(cx: &mut TestAppContext) {
    use super::{ADD_ID, OVERFLOW_CONTROLS_ID};
    let mut window = open(cx, snapshot(&["t1"]));
    let fit = window.most_tabs_that_fit();
    // The fit probe already opened and retired a stream with this tab id.
    let first = window.opened.borrow().len();
    let agent = window.stream_of(None);
    window.go_live(agent, "agent");
    tab_requests(&mut window.helm);

    click(window.cx, ADD_ID);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1, "the premise: one open request");
    let new = format!("t{}", fit + 1);
    window
        .helm
        .reply(sent[0].0, 200, Some(json!({ "tab": { "id": new } })));
    settle(window.cx);
    let ids = tab_ids(fit + 1);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    window.push_tabs(&refs);
    assert_eq!(window.remembered().as_deref(), Some(new.as_str()));
    assert!(
        window.node(OVERFLOW_CONTROLS_ID).is_some(),
        "the premise: the new tab made the strip overflow"
    );
    assert!(
        window.drawn_whole(&tab_element_id(&new)),
        "the new tab is whole beside the controls"
    );
    window.go_live(window.reopened_stream(first, Some(&new)), "shell");
    assert_eq!(window.chosen().as_deref(), Some(new.as_str()));
    assert!(window.drawn_whole(&tab_element_id(&new)));
}

/// The review's concrete path for the same clipping: reopening a session whose remembered tab ends in the part of the
/// strip the overflow controls take once they show. The new strip's first frames reveal that tab against a viewport
/// without the controls, where it is already in view, so nothing scrolls, and the controls then cover it; the reveal
/// must be asked again in the frame after the one that moved the viewport, against the narrower one. Specified: with
/// twenty tabs and the main terminal shown, some tab, Terminal k, lies wholly inside the strip as it would be without
/// the controls but ends under them (the premise, read from the drawn frame: its left edge inside the scrolling part,
/// its right edge past the part's end and no further than the controls' end); with Terminal k chosen, leaving for
/// session b and coming back restores it (the premise), the controls are drawn, and Terminal k is drawn whole.
#[gpui::test]
fn a_restored_tab_under_the_overflow_controls_is_scrolled_into_view(cx: &mut TestAppContext) {
    use super::{OVERFLOW_CONTROLS_ID, STRIP_TABS_ID};
    let ids = tab_ids(20);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    let nodes = test_support::frame(window.cx);
    let bounds_of = |id: &str| {
        nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .map(|node| node.bounds)
            .unwrap_or_else(|| panic!("{id} was drawn"))
    };
    let viewport = bounds_of(STRIP_TABS_ID);
    let controls = bounds_of(OVERFLOW_CONTROLS_ID);
    let under = ids
        .iter()
        .find(|id| {
            let tab = bounds_of(&tab_element_id(id));
            tab.left() >= viewport.left()
                && tab.right() > viewport.right()
                && tab.right() <= controls.right()
        })
        .expect("the premise: some tab ends where the controls are drawn")
        .clone();
    window.choose(&under);
    assert_eq!(
        window.remembered().as_deref(),
        Some(under.as_str()),
        "the premise: remembered"
    );

    click(window.cx, "session-row-b");
    click(window.cx, "session-row-a");
    assert_eq!(
        window.chosen().as_deref(),
        Some(under.as_str()),
        "the premise: restored"
    );
    assert!(
        window.node(OVERFLOW_CONTROLS_ID).is_some(),
        "the premise: the controls show"
    );
    assert!(
        window.drawn_whole(&tab_element_id(&under)),
        "the restored tab was scrolled out from under the controls"
    );
}

/// A disabled button takes no focus, so a keyboard user stepping a scroll button to its end would lose focus to the
/// focus coordinator's recovery, which on the page goes to the session's terminal: their next Space or Enter, still
/// meant for the button, would reach the shell, where Enter runs the command line. The step hands focus to the other
/// scroll button instead, which the step has just enabled. Specified: with twenty tabs, keyboard focus on the forward
/// button (the premise), Space pressed until forward is disabled (at most 40 presses) leaves focus on the back button
/// and not in the terminal; Space then pressed until back is disabled leaves focus on the forward button.
#[gpui::test]
fn a_scroll_button_reaching_its_end_hands_focus_to_the_other(cx: &mut TestAppContext) {
    use super::{SCROLL_BACK_ID, SCROLL_FORWARD_ID};
    let ids = tab_ids(20);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    let set = window.set();
    let [back, forward] = window.cx.update(|_, cx| set.read(cx).scroll_focus.clone());
    window.focus(&forward);
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some(SCROLL_FORWARD_ID),
        "the premise: forward holds focus"
    );

    for _ in 0..40 {
        if window.disabled(SCROLL_FORWARD_ID) {
            break;
        }
        keys(window.cx, "space");
    }
    assert!(
        window.disabled(SCROLL_FORWARD_ID),
        "the premise: forward reached its end"
    );
    assert!(
        test_support::focused(window.cx, &back),
        "focus moved to back"
    );
    assert!(
        !test_support::terminal_focused(window.cx),
        "focus did not fall into the terminal"
    );

    for _ in 0..40 {
        if window.disabled(SCROLL_BACK_ID) {
            break;
        }
        keys(window.cx, "space");
    }
    assert!(
        window.disabled(SCROLL_BACK_ID),
        "the premise: back reached its end"
    );
    assert!(
        test_support::focused(window.cx, &forward),
        "focus moved back to forward"
    );
}

/// A close question needs somewhere to hang: asked against an anchor that is no longer drawn, it opens in the middle
/// of the window rather than not at all, which is what the plan's criterion asks of a close from the all-tabs list
/// whose button has gone ("or centered fallback"); before this, an undrawn anchor opened nothing. Specified: with three
/// tabs, Terminal 3's × anchor as the strip drew it, then the row listing only t1 and t2 so that × is gone (the
/// premise: the anchor reports no bounds), asking to close Terminal 2 against that anchor opens one question, "Close
/// Terminal 2?", centered across the window to within a pixel, with nothing sent; confirming sends exactly one DELETE,
/// for t2.
#[gpui::test]
fn a_close_question_without_its_anchor_opens_in_the_middle_of_the_window(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2", "t3"]));
    let set = window.set();
    let gone = window.cx.update(|_, cx| {
        set.read(cx)
            .close_anchors
            .borrow()
            .get("t3")
            .cloned()
            .expect("the premise: Terminal 3's × was drawn")
    });
    window.push_tabs(&["t1", "t2"]);
    test_support::redraw(window.cx);
    assert!(
        gone.drawn_bounds().is_none(),
        "the premise: the anchor is gone"
    );
    tab_requests(&mut window.helm);

    window.cx.update(|w, cx| {
        super::ask_to_close(&set, "t2", "Terminal 2", false, &gone, w, cx);
    });
    settle(window.cx);
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 2?".to_owned()), 1)
    );
    let question = test_support::bounds(window.cx, "prompt");
    let width = window.cx.update(|w, _| w.viewport_size().width);
    assert!(
        (question.center().x - width / 2.).abs() <= gpui::px(1.),
        "the question is centered: {question:?} in a window {width:?} wide"
    );
    assert_eq!(
        deleted(&mut window.helm),
        [] as [String; 0],
        "nothing sent yet"
    );
    click(window.cx, "prompt-confirm");
    assert_eq!(deleted(&mut window.helm), ["t2"]);
}

/// A shell can end by itself while its close question waits. The question must go with it (R-2805S, R-GQ2XD): left
/// open, it would name a tab that has gone, or, once the strip renumbers, one that is another shell, and confirming it
/// would do nothing and say nothing. The strip's own × goes with its tab and takes the question along, so what needs
/// proof is a question that hangs elsewhere. Specified: with twenty tabs, Terminal 3's question asked from the all-tabs
/// list goes when a push drops t3, although the all-tabs button it hangs from is still drawn; asked against an anchor
/// that is not drawn, so in the middle of the window, Terminal 2's stays when a push drops another tab and goes when
/// one drops t2, and Terminal 1's goes when the user opens another session, which drops the whole set. Nothing is sent.
#[gpui::test]
fn a_close_question_goes_when_its_tab_does_wherever_it_hangs(cx: &mut TestAppContext) {
    use super::ALL_TABS_ID;
    let ids = tab_ids(20);
    let mut refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    tab_requests(&mut window.helm);
    let set = window.set();
    let gone = window
        .cx
        .update(|_, cx| set.read(cx).close_anchors.borrow()["t3"].clone());
    click(window.cx, ALL_TABS_ID);
    click(window.cx, "session-terminal-all-tabs-close-t3");
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 3?".to_owned()), 1)
    );
    refs.retain(|id| *id != "t3");
    window.push_tabs(&refs);
    assert_eq!(window.questions(), (None, 0), "gone with t3");
    assert!(drawn(window.cx, ALL_TABS_ID), "its anchor is still there");

    let ask = |window: &mut Window, set: &Entity<TerminalSet>, id: &str, label: &str| {
        assert!(gone.drawn_bounds().is_none(), "the premise: no anchor");
        window
            .cx
            .update(|w, cx| super::ask_to_close(set, id, label, false, &gone, w, cx));
        settle(window.cx);
        assert_eq!(window.questions(), (Some(format!("Close {label}?")), 1));
    };
    ask(&mut window, &set, "t2", "Terminal 2");
    window.push_tabs(&["t1", "t2"]);
    assert_eq!(window.questions().1, 1, "another tab's end leaves it open");
    window.push_tabs(&["t1"]);
    assert_eq!(window.questions(), (None, 0), "gone with t2");

    ask(&mut window, &set, "t1", "Terminal 1");
    drop(set);
    window
        .cx
        .update(|_, cx| assert!(crate::local_state::select("b", cx)));
    settle(window.cx);
    assert_eq!(window.questions(), (None, 0), "gone with the whole set");
    assert_eq!(deleted(&mut window.helm), [] as [String; 0]);
}

/// Keyboard focus reaches a × or a tab scrolled only just into view, against the strip's edge, where an edge fade
/// starts fully opaque; Shift+Tab back through an overflowing strip would land on controls half painted over, focus
/// ring and all. So a fade yields to the control focus is on, and only that one. Specified, for a scrolling part 400
/// pixels wide from x = 100, scrolled away from both ends: with nothing focused, both fades are painted, each 16 pixels
/// wide along its edge; with a 20-pixel × focused 3 pixels in from the left edge, the left fade is left out and the
/// right one kept; with it focused 30 pixels in (its ring clear of the fade), both are kept; with a control focused
/// against the right edge, only the left fade is kept; and at the start, the left fade is never painted, focus or not.
#[test]
fn an_edge_fade_leaves_out_only_the_control_focus_is_on() {
    use super::fade_edges;
    let viewport = test_support::rect(100., 0., 400., 24.);
    let close_at = |x: f32| Some(test_support::rect(x, 2., 20., 20.));
    let (left, right) = fade_edges(viewport, (false, false), None);
    assert_eq!(
        (left, right),
        (
            Some(test_support::rect(100., 0., 16., 24.)),
            Some(test_support::rect(484., 0., 16., 24.))
        ),
        "both edges fade with nothing focused"
    );
    assert_eq!(
        fade_edges(viewport, (false, false), close_at(103.)),
        (None, right),
        "a × against the left edge clears the left fade only"
    );
    assert_eq!(
        fade_edges(viewport, (false, false), close_at(130.)),
        (left, right),
        "a × clear of the fade, ring and all, leaves both"
    );
    assert_eq!(
        fade_edges(viewport, (false, false), close_at(477.)),
        (left, None),
        "a control against the right edge clears the right fade only"
    );
    assert_eq!(
        fade_edges(viewport, (true, false), close_at(300.)),
        (None, right),
        "nothing is scrolled out past the start"
    );
}

/// The overflow tier is chosen from the last frame's widths, so the frame that first sees a pinned strip widen out of
/// the tier with no room for the controls still draws without them, and changes no layout either: unless that frame
/// asks for another itself, the controls stay missing until something unrelated redraws the window (a cursor blink, a
/// pointer move). Only `settle` runs here, which draws whatever the strip asked for and nothing more, unlike the
/// step helpers that force fresh frames and would hide a missing request. Specified: with eight tabs in a window 980
/// pixels wide, the strip is pinned and too tight for the controls (the premise: pinned, no room, none drawn); once the
/// window is 1000 pixels wide and the app has settled, without a frame forced, the strip has room for the all-tabs
/// button (the premise) and the last frame drew the controls.
#[gpui::test]
fn a_strip_widening_into_room_for_the_controls_shows_them_unprompted(cx: &mut TestAppContext) {
    use super::{OVERFLOW_CONTROLS_ID, OverflowTier, StripLayout};
    let ids = tab_ids(8);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    let set = window.set();
    let tier = |window: &mut Window| {
        window.cx.update(|_, cx| {
            let set = set.read(cx);
            (
                set.layout(),
                OverflowTier::at(
                    set.strip_bounds.bounds().size.width,
                    set.agent_bounds.bounds().size.width,
                ),
            )
        })
    };
    window
        .cx
        .simulate_resize(gpui::size(gpui::px(980.), gpui::px(700.)));
    settle(window.cx);
    assert_eq!(
        tier(&mut window),
        (StripLayout::Pinned, OverflowTier::NoRoom),
        "the premise: a pinned strip without room for the controls"
    );
    assert!(
        !test_support::drawn(window.cx, OVERFLOW_CONTROLS_ID),
        "the premise: no controls drawn"
    );

    window
        .cx
        .simulate_resize(gpui::size(gpui::px(1000.), gpui::px(700.)));
    settle(window.cx);
    assert_eq!(
        tier(&mut window),
        (StripLayout::Pinned, OverflowTier::Menu),
        "the premise: the strip now has room for the all-tabs button"
    );
    assert!(
        test_support::drawn(window.cx, OVERFLOW_CONTROLS_ID),
        "the strip asked for the frames that show the controls"
    );
}

/// Tunnels belong to the session (R-AJBAY: the top row's pill lists the session's tunnels), so a tunnel a tab opens
/// must show in the pill, which reads the agent terminal's list, and a remote session's tabs must not each read the
/// list again. Specified: every tab's terminal uses the agent terminal's tunnel list.
#[gpui::test]
fn the_tabs_share_the_agent_terminals_tunnels(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2"]));
    let set = window.set();
    let shared = window.cx.update(|_, cx| {
        let set = set.read(cx);
        let agent = set.agent().read(cx).tunnels().entity_id();
        set.terminals()
            .all(|terminal| terminal.read(cx).tunnels().entity_id() == agent)
    });
    assert!(shared);
}

/// Session a on the pinned list's SSH host 2, so the main view reads and displays its tunnels.
fn remote_with_tabs() -> Vec<CollectionState> {
    let hosts: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../farhelm-helm/http-contract/host-list.json"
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
    let mut snapshot = snapshot(&["t1", "t2"]);
    let mut a = session("a").host(2).entry();
    a.value["tabs"] = json!([{ "id": "t1" }, { "id": "t2" }]);
    snapshot[0].entries[0] = a;
    snapshot.push(CollectionState {
        collection: Collection::Hosts,
        meta: test_support::meta(&keys),
        entries,
    });
    snapshot
}

/// The tunnel list holds focus but lets the user leave it. Its close on blur must never undo
/// the shortcut's move to Copy ID.
#[gpui::test]
fn approval_shortcut_from_tunnel_list(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::{push, stop, waiting};
    use crate::terminal::tunnels;

    let mut state = remote_with_tabs();
    state.push(waiting(&[]));
    let mut window = open(cx, state);
    for command in window.helm.commands() {
        let body = (command.path == "/api/sessions/a/tunnels").then(|| {
            json!({
                "available": true, "host_name": "box", "consent": true,
                "tunnels": [{"id": "one", "local_port": 54321, "remote_port": 5173}]
            })
        });
        window.helm.reply(command.id, 200, body);
    }
    settle(window.cx);
    click(window.cx, tunnels::PILL_ID);
    push(&mut window.helm, &[stop("r", "box")], &[]);
    settle(window.cx);
    assert!(drawn(window.cx, "approval-r-from-copy"));
    assert!(test_support::focus_in(window.cx, tunnels::CLOSE_ALL_ID));
    keys(window.cx, crate::actions::FOCUS_APPROVAL_CHORD);
    assert!(test_support::focus_in(window.cx, "approval-r-from-copy"));
    assert!(!drawn(window.cx, tunnels::LIST_ID));
}

/// The other half of sharing the tunnel list: a remote session's terminals all hear the same pushed change and all find
/// the list due, and the helm should hear one read, not one per tab (up to 33 for a session at the bound). Specified:
/// with session a on the pinned host list's SSH host 2 and two tabs, opening it sends exactly one read of a's tunnels.
#[gpui::test]
fn a_remote_sessions_terminals_read_their_tunnels_once(cx: &mut TestAppContext) {
    let snapshot = remote_with_tabs();
    let mut window = open(cx, snapshot);
    assert_eq!(
        window.opened.borrow().len(),
        3,
        "the premise: the agent terminal and two tabs"
    );
    let reads = window
        .helm
        .commands()
        .into_iter()
        .filter(|command| command.path == "/api/sessions/a/tunnels")
        .count();
    assert_eq!(reads, 1);
}

// ---- New terminal and Close ----------------------------------------------------------------------------------------

/// The tab requests the window sent since the last call, as (id, method, path), left unanswered; anything else it sent
/// (a seen mark, a tunnel read) is answered with success at once, since the fake answers in order.
fn tab_requests(helm: &mut FakeHelm) -> Vec<(u64, farhelm_helm_client::Method, String)> {
    let mut found = Vec::new();
    for command in helm.commands() {
        if command.path.starts_with("/api/sessions/a/tabs") {
            found.push((command.id, command.method, command.path));
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    found
}

/// [`snapshot`] with the helm-wide Skip session confirmations switch on.
fn skipping(tabs: &[&str]) -> Vec<CollectionState> {
    let mut snapshot = snapshot(tabs);
    snapshot[1].entries[0].value["skip_session_confirmations"] = json!(true);
    snapshot
}

/// R-DR3QM: the view "supports additional terminal tabs", and the old strip's New terminal opened one
/// and showed it; the helm's reply and its push of the new tab list can come in either order, and when the user waits
/// the tab must be chosen either way, or a press would leave the user looking at the old terminal. Specified: New terminal sends one
/// `POST /api/sessions/a/tabs`; answered with tab t1 before the row lists it, nothing is chosen yet; once the push lists
/// t1, t1 is remembered and a typed key reaches its live stream. A second press, answered after the push of t2,
/// remembers t2 at once. That shell is shown on returning to the session even if the user left before it attached.
#[gpui::test]
fn new_terminal_opens_a_tab_and_shows_it(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&[]));
    let agent = window.stream_of(None);
    window.go_live(agent, "agent");
    tab_requests(&mut window.helm);

    click(window.cx, super::ADD_ID);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(
        sent.iter()
            .map(|(_, method, path)| (*method, path.as_str()))
            .collect::<Vec<_>>(),
        [(farhelm_helm_client::Method::Post, "/api/sessions/a/tabs")]
    );
    window
        .helm
        .reply(sent[0].0, 200, Some(json!({ "tab": { "id": "t1" } })));
    settle(window.cx);
    assert_eq!(window.chosen(), None, "not listed yet");
    window.push_tabs(&["t1"]);
    assert_eq!(window.remembered().as_deref(), Some("t1"));
    let t1 = window.stream_of(Some("t1"));
    window.go_live(t1, "shell");
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    keys(window.cx, "x");
    assert!(window.typed_into(t1), "the new tab has focus");

    click(window.cx, super::ADD_ID);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1);
    window.push_tabs(&["t1", "t2"]);
    window
        .helm
        .reply(sent[0].0, 200, Some(json!({ "tab": { "id": "t2" } })));
    settle(window.cx);
    assert_eq!(window.remembered().as_deref(), Some("t2"));
    assert_opening_focused(&mut window);
    click(window.cx, "session-row-b");
    click(window.cx, "session-row-a");
    assert_eq!(window.chosen().as_deref(), Some("t2"));
}

/// When the new tab replaces New terminal under the pointer, pressing again must neither ask to close that tab
/// nor close it. Leaving the whole tab once restores the ordinary hover and close behavior.
#[gpui::test]
fn a_second_press_at_new_terminals_old_spot_cannot_close_the_new_tab(cx: &mut TestAppContext) {
    second_new_terminal_press(cx, false);
}

/// With Skip session confirmations enabled a stray click would kill the shell outright. The same click must send
/// nothing until the pointer leaves, then send exactly one close without a question.
#[gpui::test]
fn a_second_press_at_new_terminals_old_spot_cannot_skip_consent(cx: &mut TestAppContext) {
    second_new_terminal_press(cx, true);
}

/// Leave the open request pending so the test can choose when the pointer moves and which arrives first, the
/// session row or the reply. Keep the press point in window coordinates across the change of layout.
fn press_new_terminal(window: &mut Window) -> (Point<Pixels>, u64) {
    let agent = window.stream_of(None);
    window.go_live(agent, "agent");
    tab_requests(&mut window.helm);
    let at = test_support::center(window.cx, super::ADD_ID);
    window.point_at(at);
    window.cx.simulate_click(at, Modifiers::none());
    settle(window.cx);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].1, farhelm_helm_client::Method::Post);
    assert_eq!(sent[0].2, "/api/sessions/a/tabs");
    (at, sent[0].0)
}

/// The accident requires the new tab's close slot to land under the stationary pointer. Check the actual target
/// so a change in spacing can't turn the test into a press on the tab's name.
fn assert_disarmed_slot(window: &mut Window, at: Point<Pixels>) {
    let close = test_support::bounds(window.cx, "session-terminal-close-t2");
    assert!(close.contains(&at), "old + at {at:?}, close slot {close:?}");
    assert_eq!(window.close_shown("t2"), Some(false));
}

/// Push the row first with Skip on, and answer first with Skip off. The pushed row can already
/// put the close slot under the pointer while the reply identifying the new shell is still outstanding.
fn second_new_terminal_press(cx: &mut TestAppContext, skip: bool) {
    let mut window = open(
        cx,
        if skip {
            skipping(&["t1"])
        } else {
            snapshot(&["t1"])
        },
    );
    let (at, request) = press_new_terminal(&mut window);
    if skip {
        window.push_tabs(&["t1", "t2"]);
        assert_disarmed_slot(&mut window, at);
        window.cx.simulate_click(at, Modifiers::none());
        settle(window.cx);
        assert_eq!(tab_requests(&mut window.helm), []);
        assert_eq!(window.questions(), (None, 0));
    }
    window
        .helm
        .reply(request, 200, Some(json!({ "tab": { "id": "t2" } })));
    settle(window.cx);
    if !skip {
        window.push_tabs(&["t1", "t2"]);
    }
    assert_disarmed_slot(&mut window, at);
    window.cx.simulate_click(at, Modifiers::none());
    settle(window.cx);
    assert_eq!(tab_requests(&mut window.helm), []);
    assert_eq!(window.questions(), (None, 0));
    assert_disarmed_slot(&mut window, at);

    // Moving off the slot onto the name is still inside the tab. Returning to the slot must offer no close help.
    let name = on_name(&mut window, T2_TAB);
    window.point_at(name);
    assert_eq!(window.close_shown("t2"), Some(false));
    window.point_at(at);
    let help = |window: &mut Window| {
        test_support::advance(window.cx, crate::layers::HOVER_DELAY);
        window
            .cx
            .update(|w, cx| crate::layers::shown_tooltip(w, cx))
            .expect("the slot has hover help")
            .text
            .to_string()
    };
    assert_eq!(help(&mut window), "Terminal 2");
    assert_disarmed_slot(&mut window, at);
    window.cx.simulate_click(at, Modifiers::none());
    settle(window.cx);
    assert!(
        window
            .cx
            .update(|w, cx| crate::layers::shown_tooltip(w, cx))
            .is_none()
    );
    assert_eq!(window.questions(), (None, 0));
    assert_eq!(tab_requests(&mut window.helm), []);

    let away = away_from_the_strip(&mut window);
    window.point_at(away);
    window.point_at(at);
    assert_eq!(window.close_shown("t2"), Some(true));
    assert!(help(&mut window).starts_with("Close Terminal 2"));
    window.cx.simulate_click(at, Modifiers::none());
    settle(window.cx);
    if skip {
        assert_eq!(window.questions(), (None, 0));
        assert_eq!(deleted(&mut window.helm), ["t2"]);
    } else {
        assert_eq!(
            window.questions(),
            (Some("Close Terminal 2?".to_owned()), 1)
        );
        assert_eq!(tab_requests(&mut window.helm), []);
    }
}

/// An answer frees the session for another open even when the first tab hasn't appeared yet. The
/// shortcut supersedes the first choice of focus, but can't make a stationary click safe (R-Z8SP5).
#[gpui::test]
fn another_open_does_not_arm_a_tab_still_waiting_for_its_row(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1"]));
    let (at, request) = press_new_terminal(&mut window);
    window
        .helm
        .reply(request, 200, Some(json!({ "tab": { "id": "t2" } })));
    settle(window.cx);
    keys(window.cx, crate::actions::NEW_TERMINAL_TAB_CHORD);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].1, farhelm_helm_client::Method::Post);
    window
        .helm
        .reply(sent[0].0, 200, Some(json!({ "tab": { "id": "t3" } })));
    settle(window.cx);
    window.push_tabs(&["t1", "t2", "t3"]);
    window.go_live(window.stream_of(Some("t3")), "shell");
    assert_eq!(window.chosen().as_deref(), Some("t3"));
    assert_disarmed_slot(&mut window, at);
    window.cx.simulate_click(at, Modifiers::none());
    settle(window.cx);
    assert_eq!(tab_requests(&mut window.helm), []);
    assert_eq!(window.questions(), (None, 0));
}

/// The first mouse move after the tab appears can take the pointer straight off it. Re-entry
/// must reveal the close even if no movement within the tab preceded the exit.
#[gpui::test]
fn leaving_a_new_tab_directly_arms_its_close(cx: &mut TestAppContext) {
    let mut window = open_under_pointer(cx);
    let at = window.cx.update(|w, _| w.mouse_position());
    let away = away_from_the_strip(&mut window);
    window.point_at(away);
    window.point_at(at);
    assert_eq!(window.close_shown("t2"), Some(true));
}

/// The keyboard tab's row can beat both its reply and a timed-out pointer open. Only the reply
/// tells us it can take clicks immediately. The later shell still needs protection with Skip on.
#[gpui::test]
fn a_keyboard_reply_after_a_timeout_arms_only_its_own_tab(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1"]));
    let (at, request) = press_new_terminal(&mut window);
    window
        .helm
        .reply(request, 504, Some(json!({"error":"still opening"})));
    settle(window.cx);
    keys(window.cx, crate::actions::NEW_TERMINAL_TAB_CHORD);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].1, farhelm_helm_client::Method::Post);
    window.push_tabs(&["t1", "t2"]);
    assert_disarmed_slot(&mut window, at);
    window
        .helm
        .reply(sent[0].0, 200, Some(json!({"tab":{"id":"t2"}})));
    settle(window.cx);
    assert_eq!(window.close_shown("t2"), Some(true));
    let next = test_support::center(window.cx, super::ADD_ID);
    window.point_at(next);
    window.push_tabs(&["t1", "t2", "t3"]);
    assert!(test_support::bounds(window.cx, "session-terminal-close-t3").contains(&next));
    assert_eq!(window.close_shown("t3"), Some(false));
    window.cx.simulate_click(next, Modifiers::none());
    settle(window.cx);
    assert_eq!(tab_requests(&mut window.helm), []);
    assert_eq!(window.questions(), (None, 0));
}

/// A timeout leaves the host working. If the shell shows up later, the same stationary click
/// would still kill it without asking when Skip is on.
#[gpui::test]
fn a_late_tab_after_a_timeout_keeps_its_close_disarmed(cx: &mut TestAppContext) {
    late_tab_after_error(cx, 504);
}

/// The supervisor can start the shell and lose its reply on the way back to the helm. The
/// first row after reconnect still needs the guard even though the window received a 500.
#[gpui::test]
fn a_late_tab_after_a_lost_host_reply_keeps_its_close_disarmed(cx: &mut TestAppContext) {
    late_tab_after_error(cx, 500);
}

/// Deliver the ambiguous reply before listing the tab, keeping the pointer at the collision point.
fn late_tab_after_error(cx: &mut TestAppContext, status: u16) {
    let mut window = open(cx, skipping(&["t1"]));
    let (at, request) = press_new_terminal(&mut window);
    window
        .helm
        .reply(request, status, Some(json!({"error": "no answer"})));
    settle(window.cx);
    // The shell may be running, so the opening tab must not say that it failed (R-W9SPS).
    let words = test_support::label(window.cx, "terminal-opening").expect("the opening tab stays");
    assert!(
        words.starts_with("The terminal may not have opened."),
        "{words}"
    );
    window.push_tabs(&["t1", "t2"]);
    assert_disarmed_slot(&mut window, at);
    window.cx.simulate_click(at, Modifiers::none());
    settle(window.cx);
    assert_eq!(tab_requests(&mut window.helm), []);
    assert_eq!(window.questions(), (None, 0));
}

/// A modal's backdrop takes hover away without the pointer leaving the tab. Dismissing it by
/// keyboard must not turn the next click at New terminal's old position into a close.
#[gpui::test]
fn covering_a_new_tab_with_a_dialog_does_not_arm_its_close(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1"]));
    let (at, request) = press_new_terminal(&mut window);
    window
        .helm
        .reply(request, 200, Some(json!({"tab":{"id":"t2"}})));
    settle(window.cx);
    window.push_tabs(&["t1", "t2"]);
    assert_disarmed_slot(&mut window, at);
    keys(window.cx, crate::actions::RENAME_SESSION_CHORD);
    assert!(window.focus_inside("rename-title"));
    keys(window.cx, "escape");
    assert!(!test_support::any_open(window.cx));
    assert_disarmed_slot(&mut window, at);
    window.cx.simulate_click(at, Modifiers::none());
    settle(window.cx);
    assert_eq!(tab_requests(&mut window.helm), []);
    assert_eq!(window.questions(), (None, 0));
}

/// If the pointer moved away before the shell appeared, there's no accidental second press to guard against.
/// The first deliberate hover must reveal the close button.
#[gpui::test]
fn a_tab_opened_away_from_the_pointer_arms_on_first_hover(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let (at, request) = press_new_terminal(&mut window);
    let away = away_from_the_strip(&mut window);
    window.point_at(away);
    window
        .helm
        .reply(request, 200, Some(json!({ "tab": { "id": "t2" } })));
    settle(window.cx);
    window.push_tabs(&["t1", "t2"]);
    window.go_live(window.stream_of(Some("t2")), "shell");
    assert_eq!(window.chosen().as_deref(), Some("t2"));
    assert_eq!(window.close_shown("t2"), Some(false));
    window.point_at(at);
    assert_eq!(window.close_shown("t2"), Some(true));
}

/// Enter on New terminal can also put a close slot under a stationary pointer. There's no second pointer press
/// to guard against in that case, so the ordinary hover should work immediately.
#[gpui::test]
fn opening_with_enter_keeps_the_new_tabs_hover_close_live(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let agent = window.stream_of(None);
    window.go_live(agent, "agent");
    tab_requests(&mut window.helm);
    let at = test_support::center(window.cx, super::ADD_ID);
    window.point_at(at);
    let set = window.set();
    let add = window.cx.update(|_, cx| set.read(cx).add_focus.clone());
    window.focus(&add);
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some(super::ADD_ID)
    );
    keys(window.cx, "enter");
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].1, farhelm_helm_client::Method::Post);
    window
        .helm
        .reply(sent[0].0, 200, Some(json!({ "tab": { "id": "t2" } })));
    settle(window.cx);
    window.push_tabs(&["t1", "t2"]);
    assert!(test_support::bounds(window.cx, "session-terminal-close-t2").contains(&at));
    assert_eq!(window.close_shown("t2"), Some(true));
}

/// Leave the pointer over the disarmed slot for keyboard input. Keyboard users shouldn't have to move it to
/// get at either the button or the shortcut.
fn open_under_pointer(cx: &mut TestAppContext) -> Window<'_> {
    let mut window = open(cx, snapshot(&["t1"]));
    let (at, request) = press_new_terminal(&mut window);
    window.push_tabs(&["t1", "t2"]);
    window
        .helm
        .reply(request, 200, Some(json!({ "tab": { "id": "t2" } })));
    settle(window.cx);
    window.go_live(window.stream_of(Some("t2")), "shell");
    assert_eq!(window.chosen().as_deref(), Some("t2"));
    assert_disarmed_slot(&mut window, at);
    window
}

/// Disabling the button would take it out of Tab order. Tab from the new tab must reach and reveal its close,
/// and Enter there must ask to close that shell without first moving the pointer.
#[gpui::test]
fn a_new_tabs_disarmed_close_still_takes_tab_and_enter(cx: &mut TestAppContext) {
    let mut window = open_under_pointer(cx);
    let (tab, _) = window.tab_handles("t2");
    window.focus(&tab);
    assert_eq!(test_support::focused_id(window.cx).as_deref(), Some(T2_TAB));
    keys(window.cx, "tab");
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("session-terminal-close-t2")
    );
    assert_eq!(window.close_shown("t2"), Some(true));
    // Revealing the button by keyboard doesn't mean the pointer has left the tab.
    let at = window.cx.update(|w, _| w.mouse_position());
    assert!(test_support::bounds(window.cx, "session-terminal-close-t2").contains(&at));
    window.cx.simulate_click(at, Modifiers::none());
    settle(window.cx);
    assert_eq!(window.questions(), (None, 0));
    assert_eq!(tab_requests(&mut window.helm), []);
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("session-terminal-close-t2")
    );
    keys(window.cx, "enter");
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 2?".to_owned()), 1)
    );
}

/// The close chord acts on the shown shell independently of hover. It must ask about the new tab immediately
/// and reveal the button the question hangs from. A press on that anchor must reach the window's input
/// tracker without answering the question. Stopping it in capture would leave the keyboard ring up.
#[gpui::test]
fn the_close_chord_works_before_the_pointer_leaves_a_new_tab(cx: &mut TestAppContext) {
    let mut window = open_under_pointer(cx);
    let set = window.set();
    assert!(window.cx.update(|w, cx| {
        set.read(cx)
            .shown()
            .is_some_and(|shown| shown.read(cx).focus_handle().is_focused(w))
    }));
    keys(window.cx, close_chord());
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 2?".to_owned()), 1)
    );
    assert_eq!(window.close_shown("t2"), Some(true));
    let at = window.cx.update(|w, _| w.mouse_position());
    assert!(test_support::bounds(window.cx, "session-terminal-close-t2").contains(&at));
    assert!(!test_support::bounds(window.cx, "prompt").contains(&at));
    assert!(
        window
            .cx
            .update(|w, cx| crate::focus::last_input_was_keyboard(w, cx))
    );
    window.cx.simulate_click(at, Modifiers::none());
    settle(window.cx);
    assert!(
        !window
            .cx
            .update(|w, cx| crate::focus::last_input_was_keyboard(w, cx))
    );
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 2?".to_owned()), 1)
    );
    assert_eq!(tab_requests(&mut window.helm), []);
}

/// R-V4P1S: once the user has moved on, a result moves no focus. Here the reply comes before the
/// row lists the new shell, and the user has clicked back into the agent and typed; when the row arrives the shell must
/// not be chosen, because hiding the agent would send focus home to the shell, where Enter could run the rest of what
/// the user was typing.
#[gpui::test]
fn new_terminal_reply_before_row_preserves_agent_input_after_moving_on(cx: &mut TestAppContext) {
    new_terminal_preserves_agent_input_after_moving_on(cx, false);
}

/// R-V4P1S, with the row listing the new shell before the reply arrives: once the user has moved
/// on, the reply must leave the agent shown and typing routed to it. The immediate selection path can redirect input
/// just as the deferred one can.
#[gpui::test]
fn new_terminal_row_before_reply_preserves_agent_input_after_moving_on(cx: &mut TestAppContext) {
    new_terminal_preserves_agent_input_after_moving_on(cx, true);
}

/// Hold both helm messages until the user has resumed typing, then prove where the rest of the input lands with
/// both streams live. An attaching shell would drop input and could conceal a redirect.
fn new_terminal_preserves_agent_input_after_moving_on(cx: &mut TestAppContext, row_first: bool) {
    let mut window = open(cx, snapshot(&[]));
    let agent = window.stream_of(None);
    window.go_live(agent, "agent");
    tab_requests(&mut window.helm);

    click(window.cx, super::ADD_ID);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1, "the open request is pending");
    click(window.cx, AGENT_TAB_ID);
    assert!(test_support::terminal_focused(window.cx));
    keys(window.cx, "x");
    assert!(window.typed_into(agent), "typing resumed in the agent");

    if row_first {
        window.push_tabs(&["t1"]);
    }
    window
        .helm
        .reply(sent[0].0, 200, Some(json!({ "tab": { "id": "t1" } })));
    settle(window.cx);
    if !row_first {
        window.push_tabs(&["t1"]);
    }
    let shell = window.stream_of(Some("t1"));
    window.go_live(shell, "shell");
    assert_eq!(window.phase(shell), FakePhase::Attached);

    keys(window.cx, "y enter");
    let agent_input: Vec<_> = window
        .received(agent)
        .into_iter()
        .filter(|request| matches!(request, FakeTerminalRequest::Input { .. }))
        .collect();
    let shell_input = window.typed_into(shell);
    assert!(
        matches!(agent_input.as_slice(), [
            FakeTerminalRequest::Input { input: GridInput::Key { key: letter, .. }, delivered: true },
            FakeTerminalRequest::Input { input: GridInput::Key { key: enter, .. }, delivered: true },
        ] if letter == "y" && enter == "Enter"),
        "the agent must receive the rest of the typing and Enter: {agent_input:?}; shell received input: {shell_input}"
    );
    assert!(!shell_input, "the shell received no input");
    assert_eq!(window.chosen(), None, "the agent stays chosen");

    click(window.cx, T1_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
}

// ---- Typing while a shell opens -----------------------------------------------------------------------------------

const OPENING_TEXT: &str =
    "Opening terminal… You can start typing. What you type is sent when it’s ready.";
const WAITING_TEXT: &str = "Waiting for the terminal to appear. It may have closed already. What you type will be sent if it becomes ready.";
const DISCARDED_TEXT: &str = "Your input couldn't be sent to the new terminal and was discarded. If the terminal is \
    open or opens later, it appears as a separate tab where you can try again. Typing here has no effect. Dismiss \
    this message or choose another tab.";

impl Window<'_> {
    /// Leave the request unanswered, with the opening tab taking keys. A
    /// refused shortcut must fail here, before an input test types anything.
    #[track_caller]
    fn start_opening(&mut self) -> u64 {
        keys(self.cx, crate::actions::NEW_TERMINAL_TAB_CHORD);
        self.pending_open()
    }

    /// The same check for a pointer press or a shortcut.
    #[track_caller]
    fn pending_open(&mut self) -> u64 {
        let sent = tab_requests(&mut self.helm);
        assert_eq!(sent.len(), 1, "{sent:?}");
        assert_eq!(sent[0].1, farhelm_helm_client::Method::Post);
        assert_eq!(sent[0].2, "/api/sessions/a/tabs");
        self.assert_opening(OPENING_TEXT);
        sent[0].0
    }

    /// Identify the tab without listing it. The two messages can arrive in either order.
    fn reply_open(&mut self, request: u64, id: &str) {
        self.helm
            .reply(request, 200, Some(json!({"tab":{"id":id}})));
        settle(self.cx);
    }

    /// Check the accessible message and the keyboard destination independently.
    #[track_caller]
    fn assert_opening(&mut self, text: &str) {
        assert_eq!(
            test_support::label(self.cx, "terminal-opening").as_deref(),
            Some(text)
        );
        assert_opening_focused(self);
    }

    /// A discard that leaves the tab visible must keep swallowing input.
    #[track_caller]
    fn assert_discarded(&mut self) {
        self.assert_opening(DISCARDED_TEXT);
    }

    /// A platform commit can still address the last frame's handler
    /// after selection changes. Save that handler before changing tabs.
    fn last_opening_commit(&mut self) -> impl FnOnce(&mut gpui::Window, &mut gpui::App) + use<> {
        let set = self.set();
        self.cx
            .update(|_, cx| set.read(cx).opening.as_ref().unwrap().input.late_commit())
    }

    /// Drain the whole input stream for a keys-only test. A dropped key, or
    /// a second copy delivered as text, must fail even if the keys match.
    #[track_caller]
    fn delivered_keys(&self, stream: usize) -> Vec<String> {
        self.received(stream)
            .into_iter()
            .filter_map(|request| match request {
                FakeTerminalRequest::Input {
                    input: GridInput::Key { key, .. },
                    delivered: true,
                } => Some(key),
                FakeTerminalRequest::Input { .. } => {
                    panic!("unexpected input on stream {stream}: {request:?}")
                }
                _ => None,
            })
            .collect()
    }
}

/// Tab and Enter typed while opening a shell belong to that shell alone.
/// Even after its socket attaches, the first replay must finish before the
/// keys go out. The next key must follow them, once, on the same stream.
#[gpui::test]
fn new_terminal_sends_early_typing_once_in_order(cx: &mut TestAppContext) {
    for (button, row_first) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, snapshot(&[]));
        let agent = window.stream_of(None);
        window.go_live(agent, "agent");
        let request = if button {
            click(window.cx, super::ADD_ID);
            window.pending_open()
        } else {
            window.start_opening()
        };
        keys(window.cx, "y tab enter shift-tab");
        window.assert_opening(OPENING_TEXT);
        if row_first {
            window.push_tabs(&["t1"]);
            keys(window.cx, "a");
            window.reply_open(request, "t1");
        } else {
            window.reply_open(request, "t1");
            window.assert_opening(WAITING_TEXT);
            keys(window.cx, "a");
            window.push_tabs(&["t1"]);
        }
        window.assert_opening(OPENING_TEXT);
        let shell = window.stream_of(Some("t1"));
        {
            let mut opened = window.opened.borrow_mut();
            let asked = opened[shell].0.attach();
            assert!(asked.cols > 0 && asked.rows > 0);
            assert_eq!(
                (asked.cols, asked.rows),
                (opened[agent].1.cols, opened[agent].1.rows)
            );
            for message in screen(asked.cols, asked.rows, "shell") {
                opened[shell].0.output(message);
            }
        }
        settle(window.cx);
        assert_eq!(window.phase(shell), FakePhase::Attached);
        window.assert_opening(OPENING_TEXT);
        keys(window.cx, "b enter");
        assert!(!window.typed_into(shell), "replay is still in progress");
        window.opened.borrow_mut()[shell].0.replay_complete();
        settle(window.cx);
        assert_eq!(window.chosen().as_deref(), Some("t1"));
        assert!(!drawn(window.cx, "terminal-opening"));
        assert!(test_support::terminal_focused(window.cx));
        keys(window.cx, "x");
        assert_eq!(
            window.delivered_keys(shell),
            ["y", "Tab", "Enter", "Tab", "a", "b", "Enter", "x"]
        );
        assert!(!window.typed_into(agent));
        window.opened.borrow_mut()[shell].0.drop_link();
        settle(window.cx);
        window.go_live(shell, "reconnected");
        assert!(
            !window.typed_into(shell),
            "a new connection must never replay typing"
        );
    }
}

/// Choosing a live sibling changes where subsequent keystrokes go. It
/// doesn't redirect the pending command, even before it has a tab id.
/// A direct agent doesn't supply a terminal size for the new shell.
#[gpui::test]
fn early_typing_is_sent_behind_another_tab(cx: &mut TestAppContext) {
    for (direct, leave_early) in [(false, true), (false, false), (true, true), (true, false)] {
        let mut app = cx.new_app();
        let state = if direct {
            direct_snapshot(&["t1"])
        } else {
            snapshot(&["t1"])
        };
        let (mut window, agents) = open_direct_with(&mut app, state, None);
        if direct {
            attach_direct(&mut window, &agents, 0);
        } else {
            window.go_live(window.stream_of(None), "agent");
        }
        let sibling = window.stream_of(Some("t1"));
        window.go_live(sibling, "other shell");
        let request = window.start_opening();
        keys(window.cx, "a enter");
        if leave_early {
            click(window.cx, T1_TAB);
        }
        window.reply_open(request, "t2");
        if direct {
            push_direct_tabs(&mut window, &["t1", "t2"]);
        } else {
            window.push_tabs(&["t1", "t2"]);
        }
        if !leave_early {
            window.assert_opening(OPENING_TEXT);
            click(window.cx, T1_TAB);
        }
        assert_eq!(window.chosen().as_deref(), Some("t1"));
        let focus = test_support::focused_handle(window.cx);
        keys(window.cx, "b");
        let shell = window.stream_of(Some("t2"));
        window.go_live(shell, "new shell");
        assert!(test_support::focused(window.cx, &focus));
        assert_eq!(window.chosen().as_deref(), Some("t1"));
        assert_eq!(window.remembered().as_deref(), Some("t1"));
        keys(window.cx, "c");
        assert_eq!(window.delivered_keys(sibling), ["b", "c"]);
        assert_eq!(window.delivered_keys(shell), ["a", "Enter"]);
        if direct {
            assert!(sent_inputs(&agents, 0).is_empty());
        } else {
            assert!(!window.typed_into(window.stream_of(None)));
        }
        assert!(notice_texts(&mut window).is_empty());
    }
}

/// Returning to a listed shell before its first screen must restore the
/// same input. An ordinary connecting terminal would lose the suffix.
#[gpui::test]
fn returning_to_a_waiting_tab_keeps_typing_in_order(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&[]));
    let agent = window.stream_of(None);
    window.go_live(agent, "agent");
    let request = window.start_opening();
    keys(window.cx, "a");
    click(window.cx, AGENT_TAB_ID);
    window.push_tabs(&["t1"]);
    window.reply_open(request, "t1");
    click(window.cx, T1_TAB);
    window.assert_opening(OPENING_TEXT);
    keys(window.cx, "b");
    window.cx.deactivate_window();
    settle(window.cx);
    window.cx.update(|w, _| w.activate_window());
    settle(window.cx);
    window.assert_opening(OPENING_TEXT);
    keys(window.cx, crate::actions::RENAME_SESSION_CHORD);
    assert!(window.focus_inside("rename-title"));
    keys(window.cx, "escape");
    assert!(!test_support::any_open(window.cx));
    click(window.cx, "session-row-a");
    click(window.cx, T1_TAB);
    window.assert_opening(OPENING_TEXT);
    keys(window.cx, "enter");
    let shell = window.stream_of(Some("t1"));
    window.go_live(shell, "shell");
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert!(test_support::terminal_focused(window.cx));
    keys(window.cx, "c");
    assert_eq!(window.delivered_keys(shell), ["a", "b", "Enter", "c"]);
    assert!(!window.typed_into(agent));
}

/// The shell that opens first needn't finish attaching first. Each must
/// receive its own keys even if the second request predates the first row.
#[gpui::test]
fn simultaneous_openings_deliver_only_their_own_input(cx: &mut TestAppContext) {
    for (list_first, ready_first) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, snapshot(&[]));
        let agent = window.stream_of(None);
        window.go_live(agent, "agent");
        let first = window.start_opening();
        keys(window.cx, "a");
        window.reply_open(first, "t1");
        if list_first {
            window.push_tabs(&["t1"]);
        }
        let second = window.start_opening();
        keys(window.cx, "b");
        window.push_tabs(&["t1", "t2"]);
        window.reply_open(second, "t2");
        let one = window.stream_of(Some("t1"));
        let two = window.stream_of(Some("t2"));
        assert_eq!(window.remembered().as_deref(), Some("t2"));
        if ready_first {
            window.go_live(one, "first");
            window.assert_opening(OPENING_TEXT);
            keys(window.cx, "enter");
            window.go_live(two, "second");
        } else {
            window.go_live(two, "second");
            let focus = test_support::focused_handle(window.cx);
            window.go_live(one, "first");
            assert!(test_support::focused(window.cx, &focus));
            keys(window.cx, "enter");
        }
        assert_eq!(window.chosen().as_deref(), Some("t2"));
        assert_eq!(window.delivered_keys(one), ["a"]);
        assert_eq!(window.delivered_keys(two), ["b", "Enter"]);
        assert!(!window.typed_into(agent));
    }
}

/// A failed second open may leave the first still attaching. Dismissing
/// the failure must return to the first opening with its input intact.
#[gpui::test]
fn dismissing_a_second_open_returns_to_the_first_wait(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&[]));
    let first = window.start_opening();
    keys(window.cx, "a");
    window.reply_open(first, "t1");
    window.push_tabs(&["t1"]);
    let second = window.start_opening();
    keys(window.cx, "b");
    window
        .helm
        .reply(second, 409, Some(json!({"error":"No shell"})));
    settle(window.cx);
    click(window.cx, "terminal-opening-dismiss");
    window.assert_opening(OPENING_TEXT);
    keys(window.cx, "c");
    let one = window.stream_of(Some("t1"));
    window.go_live(one, "first");
    assert_eq!(window.delivered_keys(one), ["a", "c"]);
    assert_eq!(window.remembered().as_deref(), Some("t1"));
}

/// Pressing New terminal again is the natural retry after typing is discarded. The first shell is
/// already remembered by then, but the press gives it up. If the retry fails too, the session must
/// return to the tab Dismiss shows, whether or not the user pressed Dismiss before leaving (R-5H8MK).
#[gpui::test]
fn another_new_terminal_after_a_discard_gives_up_the_first_shell(cx: &mut TestAppContext) {
    for (behind, dismiss) in [
        (None, true),
        (None, false),
        (Some("t1"), true),
        (Some("t1"), false),
    ] {
        let mut app = cx.new_app();
        let tabs: &[&str] = if behind.is_some() {
            &["t1", "t2"]
        } else {
            &["t2"]
        };
        let mut window = open(&mut app, snapshot(&tabs[..tabs.len() - 1]));
        if behind.is_some() {
            click(window.cx, T1_TAB);
        }
        let shell = window.wait_for_shell("t2", tabs, "a");
        window.opened.borrow_mut()[shell].0.drop_link();
        settle(window.cx);
        window.assert_discarded();
        assert_eq!(window.chosen().as_deref(), behind);
        assert_eq!(window.remembered().as_deref(), Some("t2"));

        let second = window.start_opening();
        window
            .helm
            .reply(second, 409, Some(json!({"error":"No shell"})));
        settle(window.cx);
        if dismiss {
            click(window.cx, "terminal-opening-dismiss");
            assert_eq!(window.chosen().as_deref(), behind);
        }
        assert_eq!(window.remembered().as_deref(), behind);
        click(window.cx, "session-row-b");
        click(window.cx, "session-row-a");
        assert_eq!(window.chosen().as_deref(), behind);
    }
}

/// An exit behind the opening tab can change where Dismiss would land.
/// It can't move the selection, overwrite the remembered tab or swallow
/// the next key.
#[gpui::test]
fn a_shell_exiting_behind_the_wait_leaves_the_new_tab_alone(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&[]));
    let first = window.start_opening();
    keys(window.cx, "a");
    window.reply_open(first, "t1");
    window.push_tabs(&["t1", "t2"]);
    window.go_live(window.stream_of(Some("t2")), "middle");
    click(window.cx, T2_TAB);
    let last = window.start_opening();
    keys(window.cx, "b");
    window.reply_open(last, "t3");
    window.push_tabs(&["t1", "t2", "t3"]);
    assert_eq!(window.remembered().as_deref(), Some("t3"));
    window.push_tabs(&["t1", "t3"]);
    window.assert_opening(OPENING_TEXT);
    assert_eq!(window.remembered().as_deref(), Some("t3"));
    keys(window.cx, "c");
    let one = window.stream_of(Some("t1"));
    let three = window.stream_of(Some("t3"));
    window.go_live(three, "third");
    window.go_live(one, "first");
    assert_eq!(window.chosen().as_deref(), Some("t3"));
    assert_eq!(window.delivered_keys(three), ["b", "c"]);
    assert_eq!(window.delivered_keys(one), ["a"]);
}

/// Until the new tab is listed the remembered tab is still the one behind the placeholder. If that
/// shell ends, coming back to the session must show the neighbor Dismiss would show, or the agent if
/// there is none. A refused open leaves the placeholder up, so the same has to hold there (R-5H8MK).
#[gpui::test]
fn a_shell_exiting_before_the_new_tab_is_listed_remembers_the_fallback(cx: &mut TestAppContext) {
    for (refused, neighbor) in [(false, true), (true, true), (false, false)] {
        let mut app = cx.new_app();
        let tabs: &[&str] = if neighbor { &["t1", "t2"] } else { &["t2"] };
        let mut window = open(&mut app, snapshot(tabs));
        click(window.cx, T2_TAB);
        assert_eq!(window.remembered().as_deref(), Some("t2"));
        let request = window.start_opening();
        if refused {
            window
                .helm
                .reply(request, 409, Some(json!({"error":"No shell"})));
            settle(window.cx);
        }
        window.push_tabs(&tabs[..tabs.len() - 1]);
        assert_opening_focused(&mut window);
        let expected = neighbor.then_some("t1");
        assert_eq!(window.remembered().as_deref(), expected);
        click(window.cx, "session-row-b");
        click(window.cx, "session-row-a");
        assert_eq!(window.chosen().as_deref(), expected);
    }
}

impl Window<'_> {
    /// Count only reports about typing. A failed host action has a separate
    /// report of its own and a channel reset can leave its own banner.
    #[track_caller]
    fn assert_discard_notices(&mut self, expected: usize) {
        let count = self.cx.update(|_, cx| {
            notices::posted(cx)
                .iter()
                .filter(|n| matches!(n, Notice::TypingDiscarded(_)))
                .count()
        });
        assert_eq!(count, expected, "{:?}", notice_texts(self));
    }

    /// Finish the host request but hold the first attachment open.
    /// The strip must already name the shell that the user can close.
    #[track_caller]
    fn wait_for_shell(&mut self, id: &str, tabs: &[&str], typing: &str) -> usize {
        let request = self.start_opening();
        if !typing.is_empty() {
            keys(self.cx, typing);
        }
        self.reply_open(request, id);
        self.push_tabs(tabs);
        self.assert_opening(OPENING_TEXT);
        test_support::show_next_frame(self.cx);
        assert_eq!(self.strip_on_screen(), Some(Some((id.to_owned(), true))));
        let stream = self.stream_of(Some(id));
        assert_eq!(self.phase(stream), FakePhase::Attaching);
        stream
    }
}

/// Even if a shell appears after an inconclusive reply there is no proof
/// it's the one the user meant. Keep the failure on screen, or report the
/// lost typing once if the user has already moved on.
#[gpui::test]
fn an_unsuccessful_open_never_sends_to_a_later_tab(cx: &mut TestAppContext) {
    let failed = "Couldn't open the terminal. Nothing you typed was sent. Typing here has no effect. Dismiss this message or choose another tab.";
    let unconfirmed = "The terminal may not have opened. If it did, it appears as a separate tab. Nothing you typed was sent. Typing here has no effect. Dismiss this message or choose another tab.";
    let delayed = "The host didn't confirm the new terminal in time to switch to it. If it opened or opens later, it appears as a separate tab. Check Notifications if opening it fails or can't be confirmed. Nothing you typed was sent. Typing here has no effect. Dismiss this message or choose another tab.";
    for (status, text) in [
        (Some(409), failed),
        (Some(500), unconfirmed),
        (Some(504), unconfirmed),
        (None, delayed),
    ] {
        for leave in [false, true] {
            let mut app = cx.new_app();
            let mut window = open(&mut app, snapshot(&[]));
            let agent = window.stream_of(None);
            window.go_live(agent, "agent");
            let request = window.start_opening();
            keys(window.cx, "a enter");
            if leave {
                click(window.cx, AGENT_TAB_ID);
            }
            if let Some(status) = status {
                window.helm.reply(
                    request,
                    status,
                    Some(json!({"error":"Failed to open shell"})),
                );
                settle(window.cx);
            } else {
                still_waiting(&mut window, request);
            }
            if !leave {
                window.assert_opening(text);
                assert_eq!(
                    test_support::announced(window.cx, "terminal-opening"),
                    Some((text.to_owned(), gpui::accesskit::Live::Polite))
                );
                keys(window.cx, "b enter");
            }
            window.push_tabs(&["t1"]);
            let shell = window.stream_of(Some("t1"));
            window.go_live(shell, "late shell");
            if leave {
                assert!(!drawn(window.cx, "terminal-opening"));
                assert_eq!(window.chosen(), None);
            } else {
                window.assert_opening(text);
            }
            click(window.cx, T1_TAB);
            assert!(!window.typed_into(shell));
            assert!(!window.typed_into(agent));
            window.assert_discard_notices(usize::from(leave));
        }
    }
}

/// A row can arrive before the reply names it. If the user picks that
/// shell and types, the held prefix could run after the suffix. Leaving
/// that shell again mustn't hide the fact that it was already shown.
#[gpui::test]
fn choosing_a_shell_before_its_reply_discards_the_earlier_input(cx: &mut TestAppContext) {
    for leave in [false, true] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, snapshot(&[]));
        let agent = window.stream_of(None);
        window.go_live(agent, "agent");
        let request = window.start_opening();
        keys(window.cx, "a enter");
        window.push_tabs(&["t1"]);
        let shell = window.stream_of(Some("t1"));
        window.go_live(shell, "shell");
        click(window.cx, T1_TAB);
        assert_eq!(window.chosen().as_deref(), Some("t1"));
        keys(window.cx, "b");
        assert_eq!(window.delivered_keys(shell), ["b"]);
        if leave {
            click(window.cx, AGENT_TAB_ID);
        }
        window.reply_open(request, "t1");
        assert_eq!(window.chosen().as_deref(), (!leave).then_some("t1"));
        window.assert_discard_notices(1);
        assert!(!window.typed_into(shell));
        assert!(!window.typed_into(agent));
    }
}

/// A hidden, unlisted shell can wait indefinitely. It must stay out of
/// the way of the next command, the close question and tab navigation.
#[gpui::test]
fn a_wait_behind_the_strip_has_no_shortcuts_of_its_own(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let first = window.stream_of(Some("t1"));
    window.go_live(first, "first");
    let never = window.start_opening();
    keys(window.cx, "a enter");
    window.reply_open(never, "t2");
    window.assert_opening(WAITING_TEXT);
    click(window.cx, T1_TAB);
    test_support::show_next_frame(window.cx);
    keys(window.cx, close_chord());
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 1?".to_owned()), 1)
    );
    click(window.cx, "prompt-cancel");
    let (previous, next) = tab_chords();
    keys(window.cx, next);
    assert_eq!(window.chosen(), None);
    keys(window.cx, previous);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    let third = window.wait_for_shell("t3", &["t1", "t3"], "b");
    window.go_live(third, "third");
    assert_eq!(window.delivered_keys(third), ["b"]);
    assert!(!window.typed_into(first));
    window.assert_discard_notices(0);
}

/// A later connection can take ordinary keys but can never inherit a
/// command the first one didn't take. Without a command, the same events
/// should reveal the ordinary terminal or follow the normal exit fallback.
#[gpui::test]
fn a_failed_first_connection_ends_the_wait(cx: &mut TestAppContext) {
    #[derive(Clone, Copy, PartialEq)]
    enum End {
        Reconnect,
        Refused,
        Exited,
        Gone,
    }
    for end in [End::Reconnect, End::Refused, End::Exited, End::Gone] {
        for (typed, behind) in [(true, false), (true, true), (false, false)] {
            let mut app = cx.new_app();
            let mut window = open(&mut app, skipping(&[]));
            let agent = window.stream_of(None);
            window.go_live(agent, "agent");
            let shell = window.wait_for_shell("t1", &["t1"], if typed { "a enter" } else { "" });
            if behind {
                click(window.cx, AGENT_TAB_ID);
            }
            match end {
                End::Reconnect => window.opened.borrow_mut()[shell].0.drop_link(),
                End::Refused => {
                    let mut opened = window.opened.borrow_mut();
                    let terminal = &mut opened[shell].0;
                    terminal.attach();
                    terminal.refuse_tab_attach("The shell was closed");
                }
                End::Exited => {
                    // The replay itself already contains the exit. An exit
                    // *after* replay would be too late to stop delivery.
                    let mut opened = window.opened.borrow_mut();
                    let terminal = &mut opened[shell].0;
                    let asked = terminal.attach();
                    let mut replay = screen(asked.cols, asked.rows, "shell");
                    replay[1] = serde_json::from_value(json!({
                        "t":"state","mouse":"off","focus":false,"alt_screen":false,
                        "default_fg":null,"default_bg":null,"history_trimmed":false,"exit":{"code":3}
                    })).unwrap();
                    for output in replay {
                        terminal.output(output);
                    }
                    terminal.replay_complete();
                }
                End::Gone => window.push_tabs(&[]),
            }
            settle(window.cx);
            if typed && !behind {
                window.assert_discarded();
                keys(window.cx, "b enter");
            } else {
                assert!(!drawn(window.cx, "terminal-opening"));
                assert_eq!(
                    window.chosen().as_deref(),
                    (!behind && end != End::Gone).then_some("t1")
                );
            }
            if end == End::Reconnect {
                assert_eq!(window.phase(shell), FakePhase::Reconnecting);
                window.go_live(shell, "reconnected");
                if typed && !behind {
                    window.assert_discarded();
                    keys(window.cx, "c");
                }
            }
            assert!(!window.typed_into(agent));
            assert!(!window.typed_into(shell));
            window.assert_discard_notices(usize::from(behind));
            if end == End::Gone && !typed {
                assert_eq!(window.remembered(), None);
                test_support::show_next_frame(window.cx);
                type_mac_cmd_w(&mut window);
                assert_asks_to_delete(&mut window);
            }
        }
    }
}

/// A listed tab over the attachment limit has no first connection to
/// wait for. Letting it attach later can't revive the command.
#[gpui::test]
fn a_new_tab_past_the_attach_limit_ends_the_wait(cx: &mut TestAppContext) {
    let ids = tab_ids(MAX_ATTACHED_TABS + 1);
    let tabs: Vec<_> = ids.iter().map(String::as_str).collect();
    let id = tabs[MAX_ATTACHED_TABS];
    for typed in [false, true] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, snapshot(&tabs[..MAX_ATTACHED_TABS]));
        let request = window.start_opening();
        if typed {
            keys(window.cx, "a enter");
        }
        window.reply_open(request, id);
        window.push_tabs(&tabs);
        assert!(
            !window
                .tabs_attached()
                .iter()
                .any(|tab| tab.as_deref() == Some(id))
        );
        if typed {
            window.assert_discarded();
            keys(window.cx, "b");
        } else {
            assert_eq!(window.chosen().as_deref(), Some(id));
            assert!(drawn(window.cx, NOT_ATTACHED_ID));
        }
        window.push_tabs(&tabs[1..]);
        let shell = window.stream_of(Some(id));
        window.go_live(shell, "now attached");
        assert!(!window.typed_into(shell));
        window.assert_discard_notices(0);
    }
}

/// The tab in the middle replaces the opening entry as soon as the
/// reply and row agree. A discard puts the separate placeholder back
/// at the end, so Next wraps to the agent again.
#[gpui::test]
fn tab_shortcuts_count_from_the_visible_opening(cx: &mut TestAppContext) {
    let (previous, next) = tab_chords();
    for (listed, discard) in [(false, false), (true, false), (true, true)] {
        for chord in [previous, next] {
            let mut app = cx.new_app();
            let mut window = open(&mut app, snapshot(&["t1", "t3"]));
            let request = window.start_opening();
            keys(window.cx, "a");
            window.reply_open(request, "t2");
            if listed {
                window.push_tabs(&["t1", "t2", "t3"]);
                window.assert_opening(OPENING_TEXT);
                assert_eq!(window.strip_labels().len(), 4);
                if discard {
                    let shell = window.stream_of(Some("t2"));
                    window.opened.borrow_mut()[shell].0.drop_link();
                    settle(window.cx);
                    window.assert_discarded();
                    assert!(drawn(window.cx, "terminal-opening-tab"));
                    assert_eq!(window.strip_labels().len(), 4);
                }
            }
            keys(window.cx, chord);
            let expected = match (listed && !discard, chord == previous) {
                (true, true) => Some("t1"),
                (true, false) | (false, true) => Some("t3"),
                (false, false) => None,
            };
            assert_eq!(window.chosen().as_deref(), expected);
            assert!(!drawn(window.cx, "terminal-opening"));
        }
    }
}

/// Only the selected shell in the frame on screen is a close target.
/// After a discard the shell is still listed, but the message has focus.
/// On macOS a fall-through would be particularly bad: it could delete
/// the session instead.
#[gpui::test]
fn close_shortcut_only_closes_a_listed_waiting_tab(cx: &mut TestAppContext) {
    for discard in [false, true] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, skipping(&[]));
        let shell = window.wait_for_shell("t1", &["t1"], "a");
        if discard {
            window.opened.borrow_mut()[shell].0.drop_link();
            settle(window.cx);
            window.assert_discarded();
            test_support::show_next_frame(window.cx);
            keys(window.cx, close_chord());
            type_mac_cmd_w(&mut window);
            assert!(deletes_sent(&mut window).is_empty());
            assert_eq!(window.questions().1, 0);
            window.assert_discarded();
        } else {
            keys(window.cx, close_chord());
            assert_eq!(deleted(&mut window.helm), ["t1"]);
        }
    }
}

/// A local close can cancel typing before we know the new tab's id. Once
/// the view is gone, only a matching reply can excuse the missing notice.
/// A refusal needs the same notice even if it ends a hidden wait itself.
#[gpui::test]
fn closing_before_the_open_reply_silences_only_the_matching_discard(cx: &mut TestAppContext) {
    #[derive(Clone, Copy, PartialEq)]
    enum Reply {
        Matching,
        Different,
        Refused,
        RefusedWhileHidden,
        Reset,
    }
    for reply in [
        Reply::Matching,
        Reply::Different,
        Reply::Refused,
        Reply::RefusedWhileHidden,
        Reply::Reset,
    ] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, skipping(&[]));
        let old = window.set().downgrade();
        let request = window.start_opening();
        keys(window.cx, "a enter");
        window.push_tabs(&["t1", "t2"]);
        let shell = window.stream_of(Some("t1"));
        assert_eq!(window.phase(shell), FakePhase::Attaching);
        if reply == Reply::RefusedWhileHidden {
            click(window.cx, AGENT_TAB_ID);
            assert!(!drawn(window.cx, "terminal-opening"));
        }
        press_close(&mut window, "t1");
        if reply != Reply::RefusedWhileHidden {
            click(window.cx, "session-row-b");
            // Leave the row so its hover card has no timer left at app.quit().
            window.point_at(Point::default());
            assert_eq!(selected(window.cx).as_deref(), Some("b"));
            assert!(old.upgrade().is_none());
            assert_eq!(window.phase(shell), FakePhase::Closed);
        }
        window.assert_discard_notices(0);
        match reply {
            Reply::Matching => window.reply_open(request, "t1"),
            Reply::Different => window.reply_open(request, "t2"),
            Reply::Refused | Reply::RefusedWhileHidden => {
                window
                    .helm
                    .reply(request, 409, Some(json!({"error":"No shell"})));
            }
            Reply::Reset => {
                window.helm.break_channel();
                settle(window.cx);
                window.helm.connect(snapshot(&[]));
            }
        }
        settle(window.cx);
        window.assert_discard_notices(usize::from(!matches!(
            reply,
            Reply::Matching | Reply::Reset
        )));
        assert!(!window.typed_into(shell));
        app.quit();
    }
}

/// An older shell can't be the new one, even if the host only listed it
/// after the press. Its × must remain a safe return from an approval and
/// closing it mustn't delay a notice for typing lost on leaving the session.
#[gpui::test]
fn a_known_older_shell_cannot_discard_typing_for_an_unidentified_one(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1", "t2"]));
    click(window.cx, T2_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t2"));
    click(window.cx, "session-row-b");
    window.push_tabs(&["t1"]);
    click(window.cx, "session-row-a");
    window.point_at(Point::default());
    // The strip knows t1, only the saved choice knows t2, and the first
    // reply below names t3 before the row has ever listed it.
    assert_eq!(window.chosen(), None);
    assert!(!drawn(window.cx, T2_TAB));
    assert_eq!(window.remembered().as_deref(), Some("t2"));
    let first = window.start_opening();
    window.reply_open(first, "t3");
    window.assert_opening(WAITING_TEXT);
    let next = window.start_opening();
    keys(window.cx, "a enter");
    window.push_tabs(&["t1", "t2", "t3", "t4"]);
    window.assert_opening(OPENING_TEXT);
    let candidate = window.tab_handles("t4").1;
    assert!(
        window
            .cx
            .update(|w, cx| crate::focus::discards_immediately(&candidate, w, cx))
    );
    for id in ["t1", "t2", "t3"] {
        let close = window.tab_handles(id).1;
        window.focus(&close);
        assert!(test_support::focused(window.cx, &close));
        crate::layers_tests::cancel_card_warning(window.cx);
        assert!(test_support::focused(window.cx, &close), "{id}");
    }
    press_close(&mut window, "t2");
    press_close(&mut window, "t3");
    click(window.cx, "session-row-b");
    window.point_at(Point::default());
    assert_eq!(selected(window.cx).as_deref(), Some("b"));
    window.assert_discard_notices(1);
    window.reply_open(next, "t4");
    window.assert_discard_notices(1);
}

/// An approval can return focus to either ×. Only a close without a
/// question can drop the command immediately. Once the open answers,
/// the other tab's × must be an ordinary return target again.
#[gpui::test]
fn both_close_buttons_protect_typing_behind_another_tab(cx: &mut TestAppContext) {
    for skip in [false, true] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, if skip { skipping(&[]) } else { snapshot(&[]) });
        let request = window.start_opening();
        keys(window.cx, "a enter");
        click(window.cx, AGENT_TAB_ID);
        assert!(!drawn(window.cx, "terminal-opening"));
        let ids = tab_ids(20);
        let tabs: Vec<_> = ids.iter().map(String::as_str).collect();
        window.push_tabs(&tabs);
        let shell = window.stream_of(Some("t2"));
        assert_eq!(window.phase(shell), FakePhase::Attaching);
        let first = window.tab_handles("t1").1;
        let second = window.tab_handles("t2").1;
        assert_eq!(
            window
                .cx
                .update(|w, cx| crate::focus::discards_immediately(&first, w, cx)),
            skip
        );
        window.reply_open(request, "t2");
        assert!(
            !window
                .cx
                .update(|w, cx| crate::focus::discards_immediately(&first, w, cx))
        );
        assert_eq!(
            window
                .cx
                .update(|w, cx| crate::focus::discards_immediately(&second, w, cx)),
            skip
        );
        click(window.cx, super::ALL_TABS_ID);
        for (tab, expected) in [("t1", false), ("t2", skip)] {
            keys(window.cx, "down down");
            assert_eq!(
                test_support::focused_id(window.cx),
                Some(super::all_tabs_close_id(tab))
            );
            let close = test_support::focused_handle(window.cx);
            assert_eq!(
                window
                    .cx
                    .update(|w, cx| crate::focus::discards_immediately(&close, w, cx)),
                expected
            );
        }
        keys(window.cx, "escape");
        window.go_live(shell, "shell");
        assert_eq!(window.delivered_keys(shell), ["a", "Enter"]);
        app.quit();
    }
}

/// A close counts from its confirmation, including an implicit one
/// when questions are skipped. Readiness in the gap before the answer
/// from the helm must never run the command, even if the close fails.
#[gpui::test]
fn closing_a_waiting_or_discarded_tab_cancels_its_input(cx: &mut TestAppContext) {
    #[derive(Clone, Copy, PartialEq)]
    enum How {
        Button,
        Menu,
        Shortcut,
        Behind,
        Discarded,
    }
    for how in [
        How::Button,
        How::Menu,
        How::Shortcut,
        How::Behind,
        How::Discarded,
    ] {
        for skip in [false, true] {
            let mut app = cx.new_app();
            let mut window = open(
                &mut app,
                if skip {
                    skipping(&["t1"])
                } else {
                    snapshot(&["t1"])
                },
            );
            let first = window.stream_of(Some("t1"));
            window.go_live(first, "first");
            let ids = tab_ids(if how == How::Menu { 20 } else { 2 });
            let tabs: Vec<_> = ids.iter().map(String::as_str).collect();
            let shell = window.wait_for_shell("t2", &tabs, "a enter");
            let commit = window.last_opening_commit();
            match how {
                How::Shortcut => keys(window.cx, close_chord()),
                How::Menu => {
                    click(window.cx, super::ALL_TABS_ID);
                    let nodes = test_support::frame(window.cx);
                    let selected: Vec<_> = nodes
                        .iter()
                        .filter(|n| n.toggled == Some(gpui::Toggled::True))
                        .filter_map(|n| n.element_id.as_deref())
                        .filter(|id| id.starts_with("session-terminal-all-tabs-"))
                        .collect();
                    assert_eq!(selected, ["session-terminal-all-tabs-tab-t2"]);
                    assert!(!drawn(window.cx, "session-terminal-all-tabs-opening"));
                    click(window.cx, "session-terminal-all-tabs-close-t2");
                }
                How::Behind | How::Button | How::Discarded => {
                    if how == How::Behind {
                        click(window.cx, T1_TAB);
                    } else if how == How::Discarded {
                        window.opened.borrow_mut()[shell].0.drop_link();
                        settle(window.cx);
                        window.assert_discarded();
                    }
                    click(window.cx, "session-terminal-close-t2");
                }
            }
            if !skip {
                assert_eq!(
                    window.questions(),
                    (Some("Close Terminal 2?".to_owned()), 1)
                );
                assert!(tab_requests(&mut window.helm).is_empty());
                click(window.cx, "prompt-confirm");
            }
            let sent = tab_requests(&mut window.helm);
            assert_eq!(sent.len(), 1, "{sent:?}");
            assert_eq!(sent[0].1, farhelm_helm_client::Method::Delete);
            assert_eq!(sent[0].2, "/api/sessions/a/tabs/t2");
            assert!(!drawn(window.cx, "terminal-opening"));
            assert_eq!(
                window.chosen().as_deref(),
                Some(if how == How::Behind { "t1" } else { "t2" })
            );
            window.go_live(shell, "closing");
            window.cx.update(commit);
            settle(window.cx);
            if how == How::Button && skip {
                refuse_close(&mut window, sent[0].0, 409, "Still running");
                assert_eq!(window.chosen().as_deref(), Some("t2"));
                click(window.cx, T1_TAB);
                click(window.cx, T2_TAB);
            } else {
                window.helm.reply(sent[0].0, 200, Some(json!({})));
                settle(window.cx);
                assert_eq!(window.chosen().as_deref(), Some("t1"));
                assert!(!drawn(window.cx, "terminal-opening-tab"));
            }
            assert!(!window.typed_into(shell));
            assert!(!window.typed_into(first));
            window.assert_discard_notices(0);
        }
    }
}

/// A close question doesn't call off a command. But a shell becoming
/// ready under the question must discard instead of running it. Cancel
/// leaves that explanation in place, confirmation ends the placeholder.
#[gpui::test]
fn readiness_under_a_close_question_discards_before_the_answer(cx: &mut TestAppContext) {
    for (behind, confirm) in [(false, false), (false, true), (true, false)] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, snapshot(&["t1"]));
        let shell = window.wait_for_shell("t2", &["t1", "t2"], "a enter");
        if behind {
            click(window.cx, T1_TAB);
            test_support::show_next_frame(window.cx);
        }
        keys(window.cx, close_chord());
        assert_eq!(window.questions().1, 1);
        window.go_live(shell, "ready");
        assert_eq!(window.questions().1, 1);
        assert!(!window.typed_into(shell));
        if confirm {
            click(window.cx, "prompt-confirm");
            let sent = tab_requests(&mut window.helm);
            assert_eq!(sent.len(), 1);
            assert_eq!(sent[0].2, "/api/sessions/a/tabs/t2");
            window.helm.reply(sent[0].0, 200, Some(json!({})));
            settle(window.cx);
            assert_eq!(window.chosen().as_deref(), Some("t1"));
        } else {
            click(window.cx, "prompt-cancel");
            if behind {
                click(window.cx, T2_TAB);
                assert_eq!(window.chosen().as_deref(), Some("t2"));
            } else {
                window.assert_discarded();
                click(window.cx, "terminal-opening-dismiss");
                assert_eq!(window.chosen(), None);
                assert_eq!(window.remembered(), None);
            }
        }
        assert!(!window.typed_into(shell));
        assert!(!drawn(window.cx, "terminal-opening"));
        window.assert_discard_notices(usize::from(behind));
    }
}

/// An opening tab is local to the pane. Its listed shell must already
/// be remembered, even if that pane still shows a discard explanation.
/// Dismiss is different: it deliberately returns to the previous tab.
#[gpui::test]
fn the_listed_shell_is_remembered_before_its_first_screen(cx: &mut TestAppContext) {
    for (reset, discard) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, snapshot(&[]));
        let agent = window.stream_of(None);
        window.go_live(agent, "agent");
        let shell = window.wait_for_shell("t1", &["t1"], if discard { "a enter" } else { "" });
        if discard {
            window.opened.borrow_mut()[shell].0.drop_link();
            settle(window.cx);
            window.assert_discarded();
        }
        assert_eq!(window.remembered().as_deref(), Some("t1"));
        let first = window.opened.borrow().len();
        if reset {
            window.helm.break_channel();
            settle(window.cx);
            window.helm.connect(snapshot(&["t1"]));
            settle(window.cx);
        } else {
            click(window.cx, "session-row-b");
            click(window.cx, "session-row-a");
        }
        assert_eq!(window.chosen().as_deref(), Some("t1"));
        assert!(!drawn(window.cx, "terminal-opening"));
        let new_agent = window.reopened_stream(first, None);
        let restored = window.reopened_stream(first, Some("t1"));
        window.go_live(new_agent, "agent");
        window.go_live(restored, "restored");
        assert!(!window.typed_into(agent));
        assert!(!window.typed_into(shell));
        assert!(!window.typed_into(new_agent));
        assert!(!window.typed_into(restored));
        window.assert_discard_notices(0);
        keys(window.cx, "b");
        assert_eq!(window.delivered_keys(restored), ["b"]);
    }
}

/// The handler from the last painted frame can outlive the opening
/// tab. It must forward a commit to the shell that took over, in order.
/// The close and Dismiss tests exercise the same handler after cancellation.
#[gpui::test]
fn a_commit_to_the_last_opening_frame_follows_the_held_keys(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&[]));
    let shell = window.wait_for_shell("t1", &["t1"], "a");
    let commit = window.last_opening_commit();
    window.go_live(shell, "ready");
    window.cx.update(commit);
    settle(window.cx);
    keys(window.cx, "enter");
    let inputs: Vec<_> = window
        .received(shell)
        .into_iter()
        .filter_map(|request| {
            if let FakeTerminalRequest::Input { input, delivered } = request {
                assert!(delivered);
                Some(input)
            } else {
                None
            }
        })
        .collect();
    assert!(
        matches!(inputs.as_slice(), [
        GridInput::Key {key:first,..},
        GridInput::Text {data},
        GridInput::Key {key:last,..}
    ] if first=="a" && data=="late" && last=="Enter"),
        "{inputs:?}"
    );
}

/// An opening tab has no shell id, but is the selected tab in the overflow menu too.
/// A tick on the agent instead could suggest the next keys would go there.
#[gpui::test]
fn new_terminal_is_selected_in_all_tabs(cx: &mut TestAppContext) {
    let ids = tab_ids(20);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let window = open(cx, snapshot(&refs));
    click(window.cx, super::ADD_ID);
    click(window.cx, super::ALL_TABS_ID);
    let nodes = test_support::frame(window.cx);
    let pressed: Vec<_> = nodes
        .iter()
        .filter(|node| node.toggled == Some(gpui::Toggled::True))
        .filter_map(|node| node.element_id.as_deref())
        .filter(|id| id.starts_with("session-terminal-all-tabs-"))
        .collect();
    assert_eq!(pressed, ["session-terminal-all-tabs-opening"]);
}

/// The local selection cannot keep an empty strip alive after the agent disappears.
/// A real sibling, however, lets the opening tab stay beside the recovery card.
#[gpui::test]
fn new_terminal_respects_the_recovery_card(cx: &mut TestAppContext) {
    for tabs in [vec![], vec!["t1"]] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, snapshot(&tabs));
        click(window.cx, super::ADD_ID);
        assert!(drawn(window.cx, "terminal-opening"));
        window.push_missing(&tabs);
        assert_eq!(drawn(window.cx, CARD), tabs.is_empty());
        assert_eq!(drawn(window.cx, "terminal-opening"), !tabs.is_empty());
    }
}

/// R-M0DN7: the opening tab has no shell to close yet, and a Mac's Cmd+W must not fall through to deleting the
/// session behind it. Specified: with confirmations skipped, Cmd+W on the opening tab asks nothing, sends nothing and
/// leaves the tab.
#[gpui::test]
fn the_close_chord_does_nothing_on_the_opening_tab(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&[]));
    click(window.cx, super::ADD_ID);
    test_support::show_next_frame(window.cx);
    deletes_sent(&mut window);
    type_mac_cmd_w(&mut window);
    assert_eq!(window.questions(), (None, 0));
    assert_eq!(deletes_sent(&mut window), [""; 0]);
    assert!(drawn(window.cx, "terminal-opening"));
}

/// Even one letter can answer a permission request. Exercise the chord with a live
/// chat whose permission buttons have already been shown long enough to take input.
#[gpui::test]
fn new_terminal_takes_input_away_from_a_permission_request(cx: &mut TestAppContext) {
    use crate::direct_agent::{tests::three_way_ask, view::ASK_GUARD};
    use farhelm_proto::direct_agent::DirectAgentOutput;

    let (mut window, agents) = open_direct(cx, &[]);
    attach_direct(&mut window, &agents, 0);
    let set = window.set();
    let view = window
        .cx
        .update(|_, cx| set.read(cx).main().direct_agent().cloned().unwrap());
    choose_direct(&mut window, &view);
    let request = DirectAgentOutput::PermissionRequested(three_way_ask("r1", None));
    agent_says(&mut window, &agents, 0, vec![request]);
    test_support::show_next_frame(window.cx);
    test_support::advance(window.cx, ASK_GUARD * 2);
    assert!(
        window
            .cx
            .update(|_, cx| view.read(cx).rendered_request().is_some())
    );
    assert_eq!(sent_inputs(&agents, 0), []);
    keys(window.cx, crate::actions::NEW_TERMINAL_TAB_CHORD);
    keys(window.cx, "y a enter");
    assert!(window.cx.debug_bounds("terminal-opening").is_some());
    assert_eq!(sent_inputs(&agents, 0), []);
}

/// A failed open keeps swallowing shell input until dismissal. A refusal after an
/// explicit switch must leave the agent's keyboard alone instead.
#[gpui::test]
fn new_terminal_failure_waits_for_dismissal(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&[]));
    let agent = window.stream_of(None);
    window.go_live(agent, "agent");
    tab_requests(&mut window.helm);
    for leave in [false, true] {
        click(window.cx, super::ADD_ID);
        let sent = tab_requests(&mut window.helm);
        if leave {
            click(window.cx, AGENT_TAB_ID);
        }
        window
            .helm
            .reply(sent[0].0, 409, Some(json!({"error":"No shell"})));
        settle(window.cx);
        if !leave {
            keys(window.cx, "y tab enter a enter");
            assert_opening_focused(&mut window);
            assert!(!window.typed_into(agent));
            click(window.cx, "terminal-opening-dismiss");
        }
        assert!(window.cx.debug_bounds("terminal-opening").is_none());
        keys(window.cx, "x");
        assert!(window.typed_into(agent));
    }
}

/// No input at the agent isn't enough: Tab completion could have moved the next
/// keystroke to a page button or a filter instead.
#[track_caller]
fn assert_opening_focused(window: &mut Window<'_>) {
    let set = window.set();
    assert!(
        window
            .cx
            .update(|w, cx| set.read(cx).opening.as_ref().unwrap().focus.is_focused(w))
    );
}

/// A reply can name a tab that already came and went. Losing that placeholder
/// must still guard the first Cmd+W against deleting the whole session.
#[gpui::test]
fn a_shell_gone_before_its_reply_guards_the_close_shortcut(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&[]));
    window.go_live(window.stream_of(None), "agent");
    let request = window.start_opening();
    window.push_tabs(&["t1"]);
    let shell = window.stream_of(Some("t1"));
    assert_eq!(window.phase(shell), FakePhase::Attaching);
    window.push_tabs(&[]);
    assert_eq!(window.phase(shell), FakePhase::Closed);
    window.assert_opening(OPENING_TEXT);
    window.reply_open(request, "t1");
    assert!(!drawn(window.cx, "terminal-opening"));
    test_support::show_next_frame(window.cx);
    type_mac_cmd_w(&mut window);
    assert_asks_to_delete(&mut window);
}

/// The new shell and its neighbor can both go before the open names its tab.
/// Return to their nearest surviving predecessor, even with Agent underneath
/// the placeholder and a newer shell to the right. Only a close here authorizes
/// closing the next shell without a question.
#[gpui::test]
fn a_shell_gone_before_its_reply_reveals_its_predecessor(cx: &mut TestAppContext) {
    for (closed_here, discarded, close_neighbor) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (false, false, true),
    ] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, skipping(&["t1", "t2"]));
        assert_eq!(window.chosen(), None);
        // Send the neighbor's close first so it can already be confirmed when New terminal names its tab (R-17MA0).
        let neighbor = close_neighbor.then(|| press_close(&mut window, "t2"));
        let request = window.start_opening();
        window.push_tabs(&["t1", "t2", "t3", "t4"]);
        let shell = window.stream_of(Some("t3"));
        assert_eq!(window.phase(shell), FakePhase::Attaching);
        window.assert_opening(OPENING_TEXT);
        if discarded {
            window
                .cx
                .write_to_clipboard(gpui::ClipboardItem::new_string("a\nb".into()));
            window.cx.dispatch_action(crate::actions::Paste);
            settle(window.cx);
            window.assert_discarded();
        }
        if closed_here {
            press_close(&mut window, "t3");
        }
        window.push_tabs(&["t1", "t2", "t4"]);
        assert_eq!(window.phase(shell), FakePhase::Closed);
        if let Some(close) = neighbor {
            window.helm.reply(close, 200, None);
            settle(window.cx);
            let set = window.set();
            window.cx.update(|_, cx| {
                let set = set.read(cx);
                assert!(set.confirmed_closed.contains("t2"));
                assert!(set.tabs.iter().any(|tab| tab.id == "t2"));
            });
        } else {
            window.push_tabs(&["t1", "t4"]);
        }
        assert!(drawn(window.cx, "terminal-opening"));
        window.reply_open(request, "t3");
        assert!(!drawn(window.cx, "terminal-opening"));
        assert_eq!(window.chosen().as_deref(), Some("t1"));
        assert_eq!(window.remembered().as_deref(), Some("t1"));
        window.assert_discard_notices(0);
        first_tab_on_screen(&mut window);
        type_mac_cmd_w(&mut window);
        if closed_here {
            assert_closed_first_tab(&mut window);
        } else {
            assert_asks_to_close_first_tab(&mut window);
        }
        app.quit();
    }
}

/// A transient host drop covers the tab, but must not send focus back to the agent
/// on recovery. Exercise both a pending request and one refused under the card.
#[gpui::test]
fn new_terminal_survives_the_unavailable_card(cx: &mut TestAppContext) {
    for (failed, leave) in [(false, false), (true, false), (true, true)] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, snapshot(&[]));
        let agent = window.stream_of(None);
        window.go_live(agent, "agent");
        tab_requests(&mut window.helm);
        click(window.cx, super::ADD_ID);
        let sent = tab_requests(&mut window.helm);
        window.helm.push(change(
            listing_meta(&["a", "b"], 2, false),
            &[session("a").stale()],
            &[],
        ));
        settle(window.cx);
        assert!(drawn(window.cx, "session-unavailable"));
        if failed {
            window
                .helm
                .reply(sent[0].0, 409, Some(json!({"error":"No shell"})));
            settle(window.cx);
        }
        if leave {
            // A failure hidden under the card doesn't mean any typing was lost.
            assert!(drawn(window.cx, "session-unavailable"));
            click(window.cx, "session-row-b");
            assert_eq!(selected(window.cx).as_deref(), Some("b"));
            window.assert_discard_notices(0);
            continue;
        }
        window.push_tabs(&[]);
        assert!(!drawn(window.cx, "session-unavailable"));
        keys(window.cx, "y tab enter");
        assert_opening_focused(&mut window);
        assert!(!window.typed_into(agent));
    }
}

/// An empty clipboard leaves no writing for Dismiss to throw away. The read
/// itself reserves a place until it answers. After that a warning must give
/// focus back to Dismiss, or Enter meant for it could run in the new shell.
#[gpui::test]
fn an_empty_paste_leaves_dismiss_safe_to_return_to(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&[]));
    let request = window.start_opening();
    window.reply_open(request, "t1");
    window.assert_opening(WAITING_TEXT);
    let set = window.set();
    let dismiss = window.cx.update(|_, cx| {
        set.read(cx)
            .opening
            .as_ref()
            .expect("waiting")
            .dismiss
            .clone()
    });
    let marked = |cx: &mut VisualTestContext| {
        cx.update(|w, cx| crate::focus::discards_immediately(&dismiss, w, cx))
    };
    assert!(!marked(window.cx));
    window.cx.simulate_foreign_clipboard(gpui::ClipboardItem {
        entries: Vec::new(),
    });
    window.cx.dispatch_action(crate::actions::Paste);
    settle(window.cx);
    assert!(marked(window.cx));
    assert_eq!(window.cx.answer_clipboard_reads(), 1);
    settle(window.cx);
    assert!(!marked(window.cx));
    window.focus(&dismiss);
    assert!(test_support::focused(window.cx, &dismiss));
    crate::layers_tests::cancel_card_warning(window.cx);
    assert!(test_support::focused(window.cx, &dismiss));
    window.push_tabs(&["t1"]);
    let close = window.tab_handles("t1").1;
    assert!(
        !window
            .cx
            .update(|w, cx| crate::focus::discards_immediately(&close, w, cx))
    );
}

/// A shell can exit before it ever reaches the session list. Dismiss calls off
/// the typing, so an approval mustn't leave the keyboard on that button.
#[gpui::test]
fn new_terminal_can_leave_a_wait_for_a_missing_row(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&[]));
    tab_requests(&mut window.helm);
    click(window.cx, super::ADD_ID);
    let sent = tab_requests(&mut window.helm);
    window
        .helm
        .reply(sent[0].0, 200, Some(json!({"tab":{"id":"t1"}})));
    settle(window.cx);
    window.push_tabs(&[]);
    assert_opening_focused(&mut window);
    keys(window.cx, "a enter");
    // Dismiss can erase this command. Returning from a card must leave
    // the keyboard on the opening, where Enter can't dismiss it.
    let set = window.set();
    let dismiss = window.cx.update(|_, cx| {
        set.read(cx)
            .opening
            .as_ref()
            .expect("waiting")
            .dismiss
            .clone()
    });
    window.focus(&dismiss);
    assert!(test_support::focused(window.cx, &dismiss));
    let card = crate::layers_tests::install_card(
        window.cx,
        Rc::new(|_| Some(gpui::point(gpui::px(10.), gpui::px(100.)))),
    );
    assert!(test_support::focused(window.cx, &dismiss));
    card.take_focus(window.cx);
    card.disappear(window.cx);
    assert_opening_focused(&mut window);
    let commit = window.last_opening_commit();
    click(window.cx, "terminal-opening-dismiss");
    window.push_tabs(&["t1"]);
    assert_eq!(window.chosen(), None);
    assert!(window.cx.debug_bounds("terminal-opening").is_none());
    let shell = window.stream_of(Some("t1"));
    window.go_live(shell, "shell");
    click(window.cx, T1_TAB);
    window.cx.update(commit);
    settle(window.cx);
    assert!(!window.typed_into(shell));
    window.assert_discard_notices(0);
}

/// R-DEXZZ: a pending request refuses "another lifecycle action, New terminal or Clone on that
/// session", and the old spec counted the POSTs: repeated presses while an open is in flight make one tab. A refusal
/// must say why in the helm's words (a vanished folder, a shell that died at once) and leave the button usable.
/// Specified: two presses send one POST; a 409 with the helm's words draws "Open tab: " and the words, and a third press
/// sends another POST.
#[gpui::test]
fn new_terminal_sends_once_and_a_refusal_says_why(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&[]));
    tab_requests(&mut window.helm);
    click(window.cx, super::ADD_ID);
    click(window.cx, super::ADD_ID);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1, "one open while one is in flight");
    window.helm.reply(
        sent[0].0,
        409,
        Some(json!({ "error": "the session's folder is gone" })),
    );
    settle(window.cx);
    let painted = painted(&test_support::frame(window.cx)).join(" ");
    assert!(
        painted.contains("Open tab: ") && painted.contains("the session's folder is gone"),
        "{painted}"
    );
    click(window.cx, super::ADD_ID);
    assert_eq!(tab_requests(&mut window.helm).len(), 1, "usable again");
}

/// Closing a tab kills its shell and whatever it started, which the window cannot see, so the × asks first, naming the
/// tab and that consequence (the old `CLOSE_TAB_CONSEQUENCE`), with Confirm close focused; Cancel sends nothing. A
/// chosen tab that closed shows the agent terminal. Specified: with t1 chosen, the × draws the question with the
/// consequence and "Terminal 1", focus on its confirming answer; Cancel sends nothing; asked again and confirmed, one
/// `DELETE /api/sessions/a/tabs/t1` goes out, and its success shows the agent terminal.
#[gpui::test]
fn closing_a_tab_asks_first_then_sends_one_delete(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    tab_requests(&mut window.helm);
    click(window.cx, T1_TAB);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t1"),
        "the premise: t1 is shown"
    );
    assert_eq!(window.remembered().as_deref(), Some("t1"));
    click(window.cx, "session-terminal-close-t1");
    let painted = painted(&test_support::frame(window.cx));
    assert!(
        painted
            .iter()
            .any(|text| text == super::CLOSE_TAB_CONSEQUENCE),
        "{painted:?}"
    );
    // Once in the strip and once in the question's own line.
    assert_eq!(
        painted.iter().filter(|text| *text == "Terminal 1").count(),
        2,
        "the question names the tab"
    );
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("prompt-confirm")
    );
    click(window.cx, "prompt-cancel");
    assert_eq!(tab_requests(&mut window.helm), []);

    click(window.cx, "session-terminal-close-t1");
    click(window.cx, "prompt-confirm");
    let sent = tab_requests(&mut window.helm);
    assert_eq!(
        sent.iter()
            .map(|(_, method, path)| (*method, path.as_str()))
            .collect::<Vec<_>>(),
        [(
            farhelm_helm_client::Method::Delete,
            "/api/sessions/a/tabs/t1"
        )]
    );
    window.helm.reply(sent[0].0, 200, Some(json!({})));
    settle(window.cx);
    assert_eq!(window.chosen(), None, "the agent terminal shows");
    assert_eq!(window.remembered(), None);
}

/// Closing the second of three tabs chooses the first in strip order, even
/// when the third was the user's previous choice. A pane remount must
/// restore that fallback so the next keystroke reaches the first shell.
#[gpui::test]
fn closing_the_second_tab_remembers_its_predecessor_after_remount(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1", "t2", "t3"]));
    tab_requests(&mut window.helm);
    click(window.cx, T3_TAB);
    click(window.cx, T2_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t2"));
    click(window.cx, "session-terminal-close-t2");
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].1, farhelm_helm_client::Method::Delete);
    assert_eq!(sent[0].2, "/api/sessions/a/tabs/t2");
    window.helm.reply(sent[0].0, 200, Some(json!({})));
    settle(window.cx);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert_eq!(
        window.strip_labels(),
        ["Agent", "Terminal 1", "Terminal 2", "Terminal 3"]
    );

    window.push_tabs(&["t1", "t3"]);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert_eq!(window.strip_labels(), ["Agent", "Terminal 1", "Terminal 2"]);
    click(window.cx, "session-row-b");
    let first_new_stream = window.opened.borrow().len();
    click(window.cx, "session-row-a");
    let remounted = window.opened.borrow()[first_new_stream..]
        .iter()
        .position(|(_, attach)| attach.session == "a" && attach.tab.as_deref() == Some("t1"))
        .expect("t1 has a freshly attached stream")
        + first_new_stream;
    window.go_live(remounted, "first shell after remount");
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    keys(window.cx, "x");
    assert!(window.typed_into(remounted));
}

/// A roster push can complete the visible close before its reply. The push saves the fallback, and the later reply
/// leaves the user's newer selection in place.
#[gpui::test]
fn an_explicit_close_can_reach_the_roster_before_its_reply(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1", "t2", "t3"]));
    tab_requests(&mut window.helm);
    click(window.cx, T2_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t2"));
    click(window.cx, "session-terminal-close-t2");
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].1, farhelm_helm_client::Method::Delete);
    assert_eq!(sent[0].2, "/api/sessions/a/tabs/t2");

    window.push_tabs(&["t1", "t3"]);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert_eq!(window.remembered().as_deref(), Some("t1"));
    click(window.cx, T3_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t3"));
    window.helm.reply(sent[0].0, 200, Some(json!({})));
    settle(window.cx);
    assert_eq!(window.chosen().as_deref(), Some("t3"));
    assert_eq!(window.remembered().as_deref(), Some("t3"));
}

/// Sibling closes have independent replies. A completed background close
/// keeps the active tab and rules out that sibling as a fallback even while
/// the pushed strip still lists it.
#[gpui::test]
fn concurrent_closes_skip_an_acknowledged_predecessor(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1", "t2", "t3"]));
    tab_requests(&mut window.helm);
    click(window.cx, T3_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t3"));
    click(window.cx, "session-terminal-close-t2");
    click(window.cx, "session-terminal-close-t3");
    let sent = tab_requests(&mut window.helm);
    assert_eq!(
        sent.iter()
            .map(|(_, method, path)| (*method, path.as_str()))
            .collect::<Vec<_>>(),
        [
            (
                farhelm_helm_client::Method::Delete,
                "/api/sessions/a/tabs/t2"
            ),
            (
                farhelm_helm_client::Method::Delete,
                "/api/sessions/a/tabs/t3"
            ),
        ],
    );
    window.helm.reply(sent[0].0, 200, Some(json!({})));
    settle(window.cx);
    assert_eq!(window.chosen().as_deref(), Some("t3"));
    assert_eq!(
        window.strip_labels(),
        ["Agent", "Terminal 1", "Terminal 2", "Terminal 3"]
    );
    click(window.cx, T2_TAB);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t3"),
        "a completed close cannot be selected"
    );
    window.helm.reply(sent[1].0, 200, Some(json!({})));
    settle(window.cx);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    window.push_tabs(&["t1"]);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
}

/// The DELETE requests for session a's tabs among [`tab_requests`], as the closed tabs' ids, in the order sent.
fn deleted(helm: &mut FakeHelm) -> Vec<String> {
    tab_requests(helm)
        .into_iter()
        .filter(|(_, method, _)| *method == farhelm_helm_client::Method::Delete)
        .filter_map(|(_, _, path)| {
            path.strip_prefix("/api/sessions/a/tabs/")
                .map(str::to_owned)
        })
        .collect()
}

/// A user who opened one tab's close question and then presses another tab's × has changed their mind about which shell
/// to kill. The second press must leave one question, about the second tab, with its confirming answer focused, so that
/// Enter closes the tab the user last pointed at and nothing else (old `terminal-tabs.spec.ts`, "retargeting an open
/// tab-close question focuses the new answer"). A first question left behind, or Enter still bound to it, would kill
/// the shell the user moved away from. "Retargeting" here is close-then-open: the second × is a press outside the open
/// question, which closes it unanswered on the mouse-down, so by the ×'s click no question is open, and
/// `ask_to_close`'s guard against an open question, which is for the same tab's ×, does not apply. Specified: with t1
/// and t2, Terminal 1's × opens one question named "Close Terminal 1?", hung under that ×, with focus on its confirm;
/// Terminal 2's × then leaves one question, named "Close Terminal 2?" and hung under Terminal 2's ×, with focus on its
/// confirm and nothing sent; Enter sends exactly one DELETE, for t2.
#[gpui::test]
fn a_second_tabs_close_takes_over_the_question_and_enter_closes_that_tab(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2"]));
    tab_requests(&mut window.helm);
    // Where a question hangs: an anchored question sits aligned with the left edge of the control it is about.
    let hangs_under = |window: &mut Window, close: &'static str| {
        test_support::bounds(window.cx, "prompt").left()
            == test_support::bounds(window.cx, close).left()
    };
    click(window.cx, "session-terminal-close-t1");
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 1?".to_owned()), 1),
        "the premise: Terminal 1's question is open"
    );
    assert!(
        hangs_under(&mut window, "session-terminal-close-t1"),
        "the premise: it hangs under Terminal 1's ×"
    );
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("prompt-confirm"),
        "the premise: its confirm has focus"
    );

    click(window.cx, "session-terminal-close-t2");
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 2?".to_owned()), 1),
        "one question, now Terminal 2's"
    );
    assert!(
        hangs_under(&mut window, "session-terminal-close-t2"),
        "it hangs under Terminal 2's ×"
    );
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("prompt-confirm"),
        "the new question's confirm has focus"
    );
    assert_eq!(
        deleted(&mut window.helm),
        [] as [String; 0],
        "nothing sent yet"
    );

    keys(window.cx, "enter");
    assert_eq!(deleted(&mut window.helm), ["t2"]);
}

/// A double-click on a ×, or a second press while the question it opened waits for an answer, must not stack a second
/// copy of the question over the first: the user would answer one and find the same question still there. The press
/// also must not close the question, or a double-click would show nothing at all, nor take the keyboard out of it, where
/// a click focuses buttons, or Enter would press the × again and do nothing (R-KR9GC). Specified: with t1 and t2, a
/// click on Terminal 1's × opens "Close Terminal 1?"; the second click of that double-click, and then a separate click
/// on the same ×, each leave exactly that one question with its confirming answer focused; one Cancel leaves none, with
/// nothing sent; and the × then asks again.
#[gpui::test]
fn a_second_press_on_a_tabs_close_leaves_its_one_question_open(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2"]));
    tab_requests(&mut window.helm);
    let one = (Some("Close Terminal 1?".to_owned()), 1);
    let confirm = Some("prompt-confirm".to_owned());
    click(window.cx, "session-terminal-close-t1");
    assert_eq!(window.questions(), one, "the premise: the question is open");
    assert_eq!(test_support::focused_id(window.cx), confirm, "the premise");

    let at = test_support::center(window.cx, "session-terminal-close-t1");
    test_support::click_again(window.cx, at);
    assert_eq!(window.questions(), one, "after a double-click");
    assert_eq!(test_support::focused_id(window.cx), confirm);
    click(window.cx, "session-terminal-close-t1");
    assert_eq!(window.questions(), one, "after a separate click");
    assert_eq!(test_support::focused_id(window.cx), confirm);

    click(window.cx, "prompt-cancel");
    assert_eq!(window.questions(), (None, 0), "one Cancel closes it");
    assert_eq!(deleted(&mut window.helm), [] as [String; 0]);
    click(window.cx, "session-terminal-close-t1");
    assert_eq!(window.questions(), one, "an answered question asks again");
}

/// A question asked from the all-tabs list hangs from the list's button, so opening the list again leaves it open
/// under the list, and a × there would put a second question on top: the user answers one and finds another, about a
/// tab they had moved on from. Specified, with twenty tabs and each × pressed in the reopened list: Terminal 3's asks;
/// Terminal 5's replaces that question with its own; pressed again it leaves that one question; one Cancel leaves none.
#[gpui::test]
fn the_all_tabs_list_leaves_one_close_question_open(cx: &mut TestAppContext) {
    use super::{ALL_TABS_ID, ALL_TABS_MENU_ID};
    let ids = tab_ids(20);
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    tab_requests(&mut window.helm);
    for (close, question) in [
        ("session-terminal-all-tabs-close-t3", "Close Terminal 3?"),
        ("session-terminal-all-tabs-close-t5", "Close Terminal 5?"),
        ("session-terminal-all-tabs-close-t5", "Close Terminal 5?"),
    ] {
        click(window.cx, ALL_TABS_ID);
        assert!(
            test_support::drawn(window.cx, ALL_TABS_MENU_ID),
            "the premise: the list opens"
        );
        click(window.cx, close);
        assert_eq!(
            window.questions(),
            (Some(question.to_owned()), 1),
            "{close}"
        );
    }
    click(window.cx, "prompt-cancel");
    assert_eq!(window.questions(), (None, 0), "one Cancel closes it");
    assert_eq!(deleted(&mut window.helm), [] as [String; 0]);
}

/// An older supervisor gives tabs no numbers. When t1 goes, t2 becomes Terminal 1 and "Close Terminal 2?"
/// would now seem to mean t3. Withdraw it without closing either shell (R-2805S).
#[gpui::test]
fn a_close_question_goes_when_its_tab_is_renamed(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2", "t3"]));
    tab_requests(&mut window.helm);
    click(window.cx, "session-terminal-close-t2");
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 2?".to_owned()), 1)
    );

    window.push_tabs(&["t2", "t3"]);
    let set = window.set();
    assert_eq!(
        window.cx.update(|_, cx| set.read(cx).tab_ids()),
        ["t2", "t3"]
    );
    assert_eq!(window.strip_labels(), ["Agent", "Terminal 1", "Terminal 2"]);
    assert_eq!(window.questions(), (None, 0));
    assert_eq!(deleted(&mut window.helm), [] as [String; 0]);
}

/// The close chord reads the last frame on screen. If the row already gave Terminal 2's name to
/// another shell, even a question opened in that same update must go away unanswered.
#[gpui::test]
fn a_close_chord_between_a_rename_and_its_draw_leaves_no_question(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2", "t3"]));
    click(window.cx, T2_TAB);
    test_support::show_next_frame(window.cx);
    assert_eq!(
        window.strip_on_screen(),
        Some(Some(("t2".to_owned(), true)))
    );
    tab_requests(&mut window.helm);
    let set = window.set();
    window.cx.update(|w, cx| {
        push_tabs_undrawn(&set, &["t2", "t3"], cx);
        assert_eq!(set.read(cx).chosen(), Some("t2"));
        assert_eq!(set.read(cx).tabs[0].label, "Terminal 1");
        assert!(TerminalSet::close_shown(&set, w, cx));
    });
    settle(window.cx);
    assert_eq!(window.questions(), (None, 0));
    assert_eq!(deleted(&mut window.helm), [] as [String; 0]);
}

/// Skip lets the shortcut go through before a rename reaches the screen.
/// A later refusal must identify the shell by the name the user saw.
#[gpui::test]
fn a_refusal_names_the_tab_as_drawn_before_the_rename(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1", "t2", "t3"], T2_TAB);
    assert_eq!(
        window.strip_labels(),
        ["Agent", "Terminal 1", "Terminal 2", "Terminal 3"]
    );
    let set = window.set();
    window.cx.update(|w, cx| {
        push_tabs_undrawn(&set, &["t2", "t3"], cx);
        assert_eq!(set.read(cx).tabs[0].label, "Terminal 1");
        assert!(TerminalSet::close_shown(&set, w, cx));
    });
    settle(window.cx);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].2, "/api/sessions/a/tabs/t2");
    window.push_tabs(&["t3"]);
    refuse_close(&mut window, sent[0].0, 500, "cleanup failed");
    assert_eq!(
        notice_texts(&mut window),
        ["Problem closing Terminal 2 in a: cleanup failed"]
    );
}

/// A supervisor that can read a tab's tag again can supply the number without changing a single id.
/// The question about the placeholder's old name must go, even though its anchor hasn't moved.
#[gpui::test]
fn a_close_question_goes_when_a_placeholder_learns_its_number(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    tab_requests(&mut window.helm);
    click(window.cx, "session-terminal-close-t1");
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 1?".to_owned()), 1)
    );

    let mut learned = row("a", &["t1"]);
    learned.value["tabs"][0]["number"] = json!(7);
    window.push_row(learned);
    assert_eq!(window.strip_labels(), ["Agent", "Terminal 7"]);
    assert_eq!(window.questions(), (None, 0));
    assert_eq!(deleted(&mut window.helm), [] as [String; 0]);
}

/// Losing an earlier tab moves the anchor but leaves the name and the user's choice intact. The
/// confirmation must still close t2, even though t3 now occupies the second slot.
#[gpui::test]
fn a_close_question_survives_a_change_of_position_with_the_same_number(cx: &mut TestAppContext) {
    let mut initial = snapshot(&["t1", "t2", "t3"]);
    for i in 0..3 {
        initial[0].entries[0].value["tabs"][i]["number"] = json!(i + 1);
    }
    let mut window = open(cx, initial);
    tab_requests(&mut window.helm);
    click(window.cx, "session-terminal-close-t2");
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 2?".to_owned()), 1)
    );

    let mut remaining = row("a", &["t2", "t3"]);
    remaining.value["tabs"][0]["number"] = json!(2);
    remaining.value["tabs"][1]["number"] = json!(3);
    window.push_row(remaining);
    assert_eq!(window.strip_labels(), ["Agent", "Terminal 2", "Terminal 3"]);
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 2?".to_owned()), 1)
    );
    click(window.cx, "prompt-confirm");
    assert_eq!(deleted(&mut window.helm), ["t2"]);
}

/// A refused close must change nothing but say so: the tab stays listed, its terminal stays attached and takes typing,
/// the reason shows on that tab, and its × works again (old `terminal-tabs.spec.ts`, "a failed close surfaces on that
/// tab and leaves it attached"). A view that dropped the tab's terminal on the press, ahead of the helm's answer, would
/// leave a shell running that the window no longer shows, and a × left busy would leave no way to try again. The old
/// case's other half, a later successful close of the other tab leaving the refusal shown, is covered in part by
/// [`skipped_questions_close_at_once_side_by_side_and_a_refusal_shows_on_its_tab`], where the sibling's close succeeds
/// alongside the refused one. Specified: with t1 and t2 live, Terminal 1's close confirmed and refused with a 500 and
/// the helm's words draws t1's refusal line with "Problem closing Terminal 1: " and those words. It stays listed and
/// attached. Choosing Terminal 1 and typing reaches t1's stream. Terminal 1's × then opens "Close Terminal 1?" again.
#[gpui::test]
fn a_refused_close_leaves_its_tab_listed_attached_and_live(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2"]));
    let (agent, t1) = (window.stream_of(None), window.stream_of(Some("t1")));
    window.go_live(agent, "agent");
    window.go_live(t1, "shell");
    assert_eq!(
        window.phase(t1),
        FakePhase::Attached,
        "the premise: t1 is live"
    );
    tab_requests(&mut window.helm);

    click(window.cx, "session-terminal-close-t1");
    click(window.cx, "prompt-confirm");
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1, "the premise: one DELETE, for t1: {sent:?}");
    window.helm.reply(
        sent[0].0,
        500,
        Some(json!({ "error": "injected close failure" })),
    );
    settle(window.cx);

    assert!(
        window
            .cx
            .debug_bounds("session-terminal-close-refusal-t1")
            .is_some(),
        "t1's refusal line"
    );
    let painted = painted(&test_support::frame(window.cx)).join(" ");
    assert!(
        painted.contains("Problem closing Terminal 1: ")
            && painted.contains("injected close failure"),
        "{painted}"
    );
    assert_eq!(window.strip_labels(), ["Agent", "Terminal 1", "Terminal 2"]);
    assert_eq!(window.phase(t1), FakePhase::Attached, "t1 stays attached");

    window.received(t1);
    click(window.cx, T1_TAB);
    keys(window.cx, "x");
    assert!(window.typed_into(t1), "t1 still takes typing");

    click(window.cx, "session-terminal-close-t1");
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 1?".to_owned()), 1),
        "t1's × asks again"
    );
}

/// A clipped refusal can lose the reason for a failed close, and a line without a name is invisible to a
/// screen reader (R-R6TZG). Even a 600-character word must wrap inside the pane. A screen reader gets
/// "Problem closing Terminal 1: " and the whole reason. Wrapping needs the real text system (R-VE9DD).
#[test]
fn a_long_close_refusal_wraps_in_the_pane_and_can_be_read_aloud() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut window = open(cx, skipping(&["t1"]));
        tab_requests(&mut window.helm);
        click(window.cx, "session-terminal-close-t1");
        let close = tab_requests(&mut window.helm)[0].0;
        window.helm.reply(close, 500, Some(json!("short")));
        settle(window.cx);
        let refusal = "session-terminal-close-refusal-t1";
        let one_line = test_support::bounds(window.cx, refusal).size.height;

        click(window.cx, "session-terminal-close-t1");
        let close = tab_requests(&mut window.helm)[0].0;
        let why = "x".repeat(600);
        window.helm.reply(close, 500, Some(json!(why)));
        settle(window.cx);
        let pane = test_support::bounds(window.cx, "main-pane");
        // The sentence itself: the padded box around it is as wide as the pane whatever the words do.
        let words = window.node(refusal).expect("the refusal").bounds;
        assert!(
            words.left() >= pane.left() && words.right() <= pane.right(),
            "{words:?} inside {pane:?}"
        );
        let line = test_support::bounds(window.cx, refusal);
        assert!(
            line.size.height > one_line * 1.5,
            "{line:?} is taller than one line, {one_line:?}"
        );
        assert_eq!(
            test_support::label(window.cx, refusal),
            Some(format!("Problem closing Terminal 1: {why}"))
        );
    });
}

// ---- A refused close that outlives its tab -------------------------------------------------------------------------

/// Press the × of shell tab `tab` in a window that skips session confirmations, and return the id of the request it
/// sent, for the test to answer.
fn press_close(window: &mut Window<'_>, tab: &str) -> u64 {
    let close: &'static str = format!("session-terminal-close-{tab}").leak();
    click(window.cx, close);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(
        sent.iter()
            .map(|(_, _, path)| path.as_str())
            .collect::<Vec<_>>(),
        [format!("/api/sessions/a/tabs/{tab}")],
        "the premise: one DELETE, for {tab}"
    );
    sent[0].0
}

/// Answer the close `request` with `status` and `why`, as the helm refuses one.
fn refuse_close(window: &mut Window<'_>, request: u64, status: u16, why: &str) {
    window.helm.reply(request, status, Some(json!(why)));
    settle(window.cx);
}

// ---- Dismissing a tab's close outcome -------------------------------------------------------------------------------

const T1_DISMISS: &str = "session-terminal-close-dismiss-t1";
const T1_REFUSAL: &str = "session-terminal-close-refusal-t1";

/// Give the tab a real pending notice as well as an operation store entry. A
/// synthetic line alone wouldn't detect a second report after leaving the session.
fn refused_first_tab(window: &mut Window<'_>) {
    tab_requests(&mut window.helm);
    let close = press_close(window, "t1");
    refuse_close(window, close, 500, "still running");
    assert_eq!(
        test_support::label(window.cx, T1_REFUSAL).as_deref(),
        Some("Problem closing Terminal 1: still running")
    );
    test_support::show_next_frame(window.cx);
    assert!(drawn(window.cx, T1_DISMISS));
}

/// The next line moves under the pointer when Dismiss removes the first.
/// Only that second refusal should follow the user to another session.
#[gpui::test]
fn dismissed_close_leaves_only_the_other_tabs_notice(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1", "t2"]));
    refused_first_tab(&mut window);
    let close = press_close(&mut window, "t2");
    refuse_close(&mut window, close, 500, "still running");
    let second = "session-terminal-close-dismiss-t2";
    assert!(drawn(window.cx, second));
    let at = test_support::center(window.cx, T1_DISMISS);
    window.point_at(at);
    click(window.cx, T1_DISMISS);
    assert!(!drawn(window.cx, T1_REFUSAL));
    assert!(test_support::bounds(window.cx, second).contains(&at));
    test_support::click_again(window.cx, at);
    assert!(
        drawn(window.cx, second),
        "the second press must not dismiss Terminal 2"
    );
    click(window.cx, "session-row-b");
    assert_eq!(
        notice_texts(&mut window),
        ["Problem closing Terminal 2 in a: still running"]
    );
}

/// A late problem belongs in Notifications even after Dismiss. Learning a
/// baseline changes no words, so a press against the earlier frame still counts.
#[gpui::test]
fn dismissing_a_tab_wait_keeps_its_late_report(cx: &mut TestAppContext) {
    let mut window = open(cx, with_empty_bell(&["t1"]));
    tab_requests(&mut window.helm);
    let close = press_close(&mut window, "t1");
    still_waiting(&mut window, close);
    assert_eq!(
        test_support::label(window.cx, T1_REFUSAL).as_deref(),
        Some("Terminal 1: Waiting for the host.")
    );
    test_support::show_next_frame(window.cx);
    let at = test_support::center(window.cx, T1_DISMISS);
    window.cx.update(|w, cx| {
        let key = super::OpKey::tab("a", "t1");
        let operations = crate::session::current_operations(cx).unwrap();
        let drawn = operations.read(cx).failure(&key).unwrap().tone;
        operations.update(cx, |store, cx| {
            store.forget_settled(
                |wait, session, tab, _| {
                    assert_eq!((session, tab), ("a", Some("t1")));
                    wait.seen = Some(42);
                    false
                },
                cx,
            );
        });
        assert_ne!(drawn, operations.read(cx).failure(&key).unwrap().tone);
        test_support::click_before_redraw(at, w, cx);
    });
    settle(window.cx);
    assert!(!drawn(window.cx, T1_REFUSAL));
    let bell = crate::rail_notices::BELL_ID;
    assert_eq!(
        test_support::label(window.cx, bell).as_deref(),
        Some("Notifications: 0 unread")
    );
    push_late_close(&mut window);
    assert_eq!(
        test_support::label(window.cx, bell).as_deref(),
        Some("Notifications: 1 unread")
    );
    assert!(notice_texts(&mut window).is_empty());
}

/// The operation can finish while the previous refusal is still painted. A
/// press against the old words must not clear the new ones from the same slot.
#[gpui::test]
fn a_tab_dismiss_press_rejects_a_replacement_refusal(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1"]));
    refused_first_tab(&mut window);
    let at = test_support::center(window.cx, T1_DISMISS);
    window.cx.update(|w, cx| {
        crate::session::current_operations(cx)
            .unwrap()
            .update(cx, |store, cx| {
                store.note(
                    &super::OpKey::tab("a", "t1"),
                    super::Work::TabClose,
                    crate::host_text::HostText::from_host("cleanup failed"),
                    cx,
                );
            });
        test_support::click_before_redraw(at, w, cx);
    });
    settle(window.cx);
    assert_eq!(
        test_support::label(window.cx, T1_REFUSAL).as_deref(),
        Some("Problem closing Terminal 1: cleanup failed")
    );
    click(window.cx, T1_DISMISS);
    assert!(!drawn(window.cx, T1_REFUSAL));
}

/// An unavailable session still shows the refusal. The button comes back
/// with the host, and removing it under keyboard focus returns focus home.
#[gpui::test]
fn tab_dismiss_waits_for_a_live_strip_and_yields_focus(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1"]));
    window.go_live(window.stream_of(None), "agent");
    refused_first_tab(&mut window);
    let set = window.set();
    let at = test_support::center(window.cx, T1_DISMISS);
    window.cx.update(|w, cx| {
        set.update(cx, |set, cx| set.set_inert(true, cx));
        test_support::click_before_redraw(at, w, cx);
    });
    settle(window.cx);
    assert!(drawn(window.cx, T1_REFUSAL));
    assert!(!drawn(window.cx, T1_DISMISS));
    window
        .cx
        .update(|_, cx| set.update(cx, |set, cx| set.set_inert(false, cx)));
    settle(window.cx);
    assert!(drawn(window.cx, T1_DISMISS));
    let add = window.cx.update(|_, cx| set.read(cx).add_focus.clone());
    window.focus(&add);
    for _ in 0..12 {
        if test_support::focus_in(window.cx, T1_DISMISS) {
            break;
        }
        keys(window.cx, "tab");
    }
    assert!(test_support::focus_in(window.cx, T1_DISMISS));
    keys(window.cx, "enter");
    assert!(!drawn(window.cx, T1_REFUSAL));
    assert!(test_support::terminal_focused(window.cx));
}

/// Leave focus on the sidebar so an unintended press on the surface exposed
/// by Dismiss can be detected even without an active command there.
fn dismiss_over_surface(window: &mut Window<'_>) {
    refused_first_tab(window);
    focus_sidebar(window);
    click(window.cx, T1_DISMISS);
    assert!(!drawn(window.cx, T1_REFUSAL));
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("session-menu-a")
    );
}

/// A repeat must not move the keyboard to the grid. An independent click
/// in the same place should give the user their terminal back immediately.
#[gpui::test]
fn double_clicking_tab_dismiss_spares_the_terminal(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1"]));
    window.go_live(window.stream_of(None), "agent");
    dismiss_over_surface(&mut window);
    let grid = window
        .node("terminal-grid")
        .expect("the shown terminal")
        .bounds;
    let at = grid.center();
    window.point_at(at);
    test_support::click_again(window.cx, at);
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("session-menu-a")
    );
    window.cx.simulate_click(at, Modifiers::none());
    settle(window.cx);
    assert!(test_support::terminal_focused(window.cx));
}

/// The recovery card draws the line itself, outside the terminal set's render.
/// A second press in its padding must not focus it until a fresh click.
#[gpui::test]
fn double_clicking_tab_dismiss_spares_the_recovery_card(cx: &mut TestAppContext) {
    let mut window = open(cx, with_missing_terminal(skipping(&["t1"]), &["t1"]));
    assert!(window.card_focused());
    dismiss_over_surface(&mut window);
    let card = test_support::bounds(window.cx, CARD);
    let at = card.origin + gpui::point(gpui::px(10.), gpui::px(10.));
    window.point_at(at);
    test_support::click_again(window.cx, at);
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("session-menu-a")
    );
    window.cx.simulate_click(at, Modifiers::none());
    settle(window.cx);
    assert!(window.card_focused());
}

/// The transcript hears presses in capture, before the root's guard. A
/// download error makes an accidental handoff observable even on blank text.
#[gpui::test]
fn double_clicking_tab_dismiss_spares_the_chat(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut state = skipping(&["t1"]);
    state[0].entries[0] = direct_row("a", &["t1"]);
    let (mut window, agents) = open_direct_with(cx, state, Some(handle));
    attach_direct(&mut window, &agents, 0);
    refused_first_tab(&mut window);
    finish_shown_save(&mut window, &mut transfers, Err(refused_transfer()));
    let status = "terminal-file-message-line";
    let failure = test_support::label(window.cx, status).expect("a failed download");
    assert!(failure.contains("permission denied"), "{failure}");
    click(window.cx, T1_DISMISS);
    assert!(!drawn(window.cx, T1_REFUSAL));
    let at = test_support::center(window.cx, crate::direct_agent::view::TRANSCRIPT_ID);
    window.point_at(at);
    assert_eq!(
        test_support::label(window.cx, status).as_ref(),
        Some(&failure)
    );
    test_support::click_again(window.cx, at);
    assert_eq!(test_support::label(window.cx, status), Some(failure));
    window.cx.simulate_click(at, Modifiers::none());
    settle(window.cx);
    test_support::redraw(window.cx);
    assert_eq!(test_support::label(window.cx, status), None);
}

/// What the window's notices say now, oldest first.
fn notice_texts(window: &mut Window<'_>) -> Vec<String> {
    window.cx.update(|_, cx| {
        notices::posted(cx)
            .iter()
            .map(|notice| notice.text().to_string())
            .collect()
    })
}

/// A disappearing tab moves the reason from the strip into a banner. Both must
/// keep the same spelling of the reported ID and escape a newline in a host name.
#[gpui::test]
fn a_duplicate_identity_survives_the_move_from_tab_to_notice(cx: &mut TestAppContext) {
    use farhelm_proto::ui_channel::{DuplicateIdentityRefusal, DuplicateIdentitySurface};

    let mut window = open(cx, skipping(&["t1"]));
    tab_requests(&mut window.helm);
    let close = press_close(&mut window, "t1");
    window.helm.reply_duplicate(
        close,
        409,
        vec![],
        Some(json!("prod<U+0020>1")),
        DuplicateIdentityRefusal {
            identity: "prod 1".into(),
            holder_name: Some("other\nhost".into()),
            surface: DuplicateIdentitySurface::HostAction {
                host_name: "target".into(),
            },
        },
    );
    settle(window.cx);
    let strip = test_support::label(window.cx, T1_REFUSAL).unwrap();
    let reason = strip.strip_prefix("Problem closing Terminal 1: ").unwrap();
    assert!(reason.contains("prod<U+0020>1"), "{reason}");
    assert!(reason.contains("other<U+000A>host"), "{reason}");
    assert!(
        reason.contains("Hosts panel in the main window"),
        "{reason}"
    );
    assert!(notice_texts(&mut window).is_empty());
    window.push_tabs(&[]);
    assert_eq!(
        notice_texts(&mut window),
        [format!("Problem closing Terminal 1 in a: {reason}")]
    );
}

/// Why this matters: a close can end a tab's shell and still fail to confirm that what the shell started is gone. The
/// host then hides the tab and refuses the close, and since the reason shows only on a line of the tab's own, the user
/// was never told that something may still run (R-W9PAV, R-A2RY0). The helm answers before it refreshes the list, but
/// the push can win. Specified: t1's close refused with a 500 while the row still lists t1 shows the reason under the
/// strip and posts nothing. The push that drops t1 then posts one notice naming Terminal 8, session a and the reason.
/// Dropped before its refusal comes, t2 gets one notice even for a 504. Without the helm's marker that's a final
/// answer from the host and no report will follow in Notifications.
#[gpui::test]
fn a_refused_close_leaves_one_notice_in_either_order(cx: &mut TestAppContext) {
    let mut state = skipping(&["t1", "t2"]);
    state[0].entries[0].value["tabs"][0]["number"] = json!(8);
    let mut window = open(cx, state);
    tab_requests(&mut window.helm);
    assert_eq!(window.strip_labels(), ["Agent", "Terminal 8", "Terminal 2"]);
    let first = "Problem closing Terminal 8 in a: still running".to_owned();
    let close = press_close(&mut window, "t1");
    refuse_close(&mut window, close, 500, "still running");
    assert_eq!(
        test_support::label(window.cx, "session-terminal-close-refusal-t1").as_deref(),
        Some("Problem closing Terminal 8: still running")
    );
    assert_eq!(notice_texts(&mut window), Vec::<String>::new());
    window.push_tabs(&["t2"]);
    assert_eq!(notice_texts(&mut window), std::slice::from_ref(&first));
    assert_eq!(window.strip_labels(), ["Agent", "Terminal 1"]);

    let close = press_close(&mut window, "t2");
    window.push_tabs(&[]);
    assert_eq!(
        notice_texts(&mut window),
        std::slice::from_ref(&first),
        "no answer yet"
    );
    refuse_close(&mut window, close, 504, "could not confirm cleanup");
    assert_eq!(
        notice_texts(&mut window),
        [
            first,
            "Problem closing Terminal 1 in a: could not confirm cleanup".to_owned()
        ]
    );
}

/// A close answered with 404 was refused before it began, because the tab, the session or its host was already gone, so
/// no cleanup is left unconfirmed; a notice would report a problem that is not one each time two windows close the same
/// tab. Specified: a 404 before the push that drops the tab, and one after it, post nothing.
#[gpui::test]
fn a_close_refused_because_the_tab_was_gone_posts_nothing(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1", "t2"]));
    tab_requests(&mut window.helm);
    let close = press_close(&mut window, "t1");
    refuse_close(&mut window, close, 404, "no such terminal tab");
    window.push_tabs(&["t2"]);
    let close = press_close(&mut window, "t2");
    window.push_tabs(&[]);
    refuse_close(&mut window, close, 404, "no such terminal tab");
    assert_eq!(notice_texts(&mut window), Vec::<String>::new());
}

/// A refusal is reported a second time only when its tab goes because of that close. A tab that goes much later went
/// for a reason of its own (its shell exited, say), which is silent (R-X6VMT), and a refusal the user read long ago
/// would then be wrong. The push can take about three seconds when the helm has to repeat its read, so the wait has to
/// cover that. Specified: t1, dropped three seconds after its refusal, leaves a notice; t2, dropped four seconds after
/// its own, and t3, closed with success on a second try right after a refusal, leave none.
#[gpui::test]
fn a_refusal_is_forgotten_once_its_tab_goes_for_another_reason(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1", "t2", "t3"]));
    tab_requests(&mut window.helm);
    let close = press_close(&mut window, "t1");
    refuse_close(&mut window, close, 500, "slow push");
    test_support::advance(window.cx, Duration::from_secs(3));
    window.push_tabs(&["t2", "t3"]);
    let slow = ["Problem closing Terminal 1 in a: slow push".to_owned()];
    assert_eq!(notice_texts(&mut window), slow);

    let close = press_close(&mut window, "t2");
    refuse_close(&mut window, close, 500, "read long ago");
    test_support::advance(window.cx, Duration::from_secs(4));
    window.push_tabs(&["t3"]);
    assert_eq!(notice_texts(&mut window), slow);

    let close = press_close(&mut window, "t3");
    refuse_close(&mut window, close, 500, "first try");
    let close = press_close(&mut window, "t3");
    window.helm.reply(close, 200, Some(json!({})));
    window.push_tabs(&[]);
    assert_eq!(notice_texts(&mut window), slow);
}

/// Opening another session takes the strip and its refusal lines away, so a refusal the user has had no time to read,
/// or that comes after they left, has to follow them (R-W9PAV); once, however the tab goes later. Specified: with t1
/// live and its close refused, choosing session b posts one notice, and the push that drops t1 afterwards adds none. A
/// close of t2 still unanswered when the user leaves posts one as its refusal comes.
#[gpui::test]
fn a_refused_close_follows_the_user_to_another_session_once(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1", "t2"]));
    let t1 = window.stream_of(Some("t1"));
    window.go_live(t1, "shell");
    tab_requests(&mut window.helm);
    let close = press_close(&mut window, "t1");
    refuse_close(&mut window, close, 500, "the shell still runs");
    assert_eq!(
        window.phase(t1),
        FakePhase::Attached,
        "the premise: t1 lives"
    );
    click(window.cx, "session-row-b");
    let first = "Problem closing Terminal 1 in a: the shell still runs".to_owned();
    assert_eq!(notice_texts(&mut window), std::slice::from_ref(&first));
    window.push_tabs(&["t2"]);
    assert_eq!(notice_texts(&mut window), std::slice::from_ref(&first));

    click(window.cx, "session-row-a");
    let close = press_close(&mut window, "t2");
    click(window.cx, "session-row-b");
    assert_eq!(
        notice_texts(&mut window),
        std::slice::from_ref(&first),
        "no answer yet"
    );
    refuse_close(&mut window, close, 500, "too late");
    assert_eq!(
        notice_texts(&mut window),
        [
            first,
            "Problem closing Terminal 1 in a: too late".to_owned()
        ]
    );
}

/// A session can leave the list altogether (its host was removed) with a close refused or still on its way. That
/// confirms no cleanup, so both must be reported. The recovery card alone takes neither the tabs nor their lines away
/// (R-S4T8H), so it must not report a line the user can still read. Specified: t1's refusal stays under the strip, with
/// no notice, as a push puts session a on its recovery card with both tabs listed; the push that drops a from the list
/// then posts one notice for t1, and t2's refusal, which comes after it, leaves another, each naming a by the title it
/// had.
#[gpui::test]
fn a_refused_close_is_reported_when_its_session_loses_its_terminals(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1", "t2"]));
    tab_requests(&mut window.helm);
    let close = press_close(&mut window, "t1");
    refuse_close(&mut window, close, 500, "then the card");
    let mut interrupted = row("a", &["t1", "t2"]);
    interrupted.value["status"] = json!({"state": "interrupted"});
    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["a", "b"], 2, false),
        upsert: vec![interrupted],
        remove: Vec::new(),
    });
    settle(window.cx);
    assert!(
        drawn(window.cx, "session-interrupted-card"),
        "the premise: the card shows"
    );
    assert!(
        drawn(window.cx, "session-terminal-close-refusal-t1"),
        "the line stays, above the card"
    );
    assert_eq!(notice_texts(&mut window), Vec::<String>::new());

    let gone = press_close(&mut window, "t2");
    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["b"], 1, false),
        upsert: Vec::new(),
        remove: vec!["a".into()],
    });
    settle(window.cx);
    assert!(
        !drawn(window.cx, "session-row-a"),
        "the premise: a has left the list"
    );
    let first = "Problem closing Terminal 1 in a: then the card".to_owned();
    assert_eq!(notice_texts(&mut window), std::slice::from_ref(&first));
    refuse_close(&mut window, gone, 500, "its session is gone");
    assert_eq!(
        notice_texts(&mut window),
        [
            first,
            "Problem closing Terminal 2 in a: its session is gone".to_owned()
        ]
    );
}

/// A directly integrated agent with an unsent prompt keeps its session's terminals alive out of view, strip and all, so
/// a refusal remembered or arriving there would show to nobody (`SessionPane::park`). Back in view, the strip shows
/// refusals again and needs no notice. Specified: with such a session a and its tabs t1, t2 and t3, t1's refusal and a
/// switch to b leave one notice, and t2's refusal, which comes while b is open, another; back in a, on the same
/// surface, t3's refusal shows under the strip and adds none.
#[gpui::test]
fn a_refused_close_of_a_session_held_out_of_view_is_a_notice(cx: &mut TestAppContext) {
    let (mut window, agents, _view) = sent_while_starting_beside(cx, &["t1", "t2", "t3"]);
    tab_requests(&mut window.helm);
    let close = |window: &mut Window<'_>, tab: &str| {
        let button: &'static str = format!("session-terminal-close-{tab}").leak();
        click(window.cx, button);
        click(window.cx, "prompt-confirm");
        let sent = tab_requests(&mut window.helm);
        assert_eq!(
            sent.len(),
            1,
            "the premise: one DELETE, for {tab}: {sent:?}"
        );
        sent[0].0
    };
    let t1 = close(&mut window, "t1");
    let t2 = close(&mut window, "t2");
    refuse_close(&mut window, t1, 500, "before the switch");
    click(window.cx, "session-row-b");
    settle(window.cx);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "the premise: a is held out of view"
    );
    let first = "Problem closing Terminal 1 in a: before the switch".to_owned();
    assert_eq!(notice_texts(&mut window), std::slice::from_ref(&first));
    refuse_close(&mut window, t2, 500, "while b is open");
    let both = [
        first,
        "Problem closing Terminal 2 in a: while b is open".to_owned(),
    ];
    assert_eq!(notice_texts(&mut window), both);

    click(window.cx, "session-row-a");
    settle(window.cx);
    assert_eq!(agents.borrow().len(), 1, "the premise: the same surface");
    let t3 = close(&mut window, "t3");
    refuse_close(&mut window, t3, 500, "back in view");
    assert!(drawn(window.cx, "session-terminal-close-refusal-t3"));
    assert_eq!(notice_texts(&mut window), both);
}

/// Two closes can fail for the same reason, such as a host too busy to answer either, and each may have left something
/// running. Notices that read the same show once, so without an identity of its own the second would hide behind the
/// first, and one Dismiss would answer for both (R-HNHN8). Drop the first unnumbered tab before closing the
/// second, so both read "Terminal 1" at the time of the close. Dismissing the first must leave the second.
#[gpui::test]
fn two_refusals_in_the_same_words_are_dismissed_one_by_one(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1", "t2"]));
    tab_requests(&mut window.helm);
    for (tab, remaining) in [("t1", &["t2"][..]), ("t2", &[][..])] {
        let close = press_close(&mut window, tab);
        refuse_close(&mut window, close, 500, "the host is busy");
        window.push_tabs(remaining);
    }
    let posted = window.cx.update(|_, cx| notices::posted(cx));
    let [
        Notice::TabCloseRefused(first),
        Notice::TabCloseRefused(second),
    ] = posted.as_slice()
    else {
        panic!("expected two refused closes: {posted:?}");
    };
    assert_eq!(posted[0].text(), posted[1].text(), "the same words");
    let dismiss: &'static str = format!("notice-dismiss-refused-tab-close-{}", first.key()).leak();
    click(window.cx, dismiss);
    assert_eq!(
        window.cx.update(|_, cx| notices::posted(cx)),
        [Notice::TabCloseRefused(second.clone())]
    );
}

/// Losing the helm rebuilds the window and drops every answer it was showing, the refusal under the strip included. The
/// notice is then the only account of a cleanup nobody confirmed, so it must be there while the window is disconnected
/// and after it is back, until the user dismisses it (R-53H0K). Specified: t1 is refused and the connection breaks; one
/// notice tells of it, and the next connection, whose list no longer has t1, still draws its banner and adds no other.
/// Only the notice survives. Retiring the old operations must forget the close even before its grace period ends.
#[gpui::test]
fn a_refused_closes_notice_outlives_a_reset(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1"]));
    tab_requests(&mut window.helm);
    let close = press_close(&mut window, "t1");
    refuse_close(&mut window, close, 500, "then the break");
    let key = super::OpKey::tab("a", "t1");
    let old = window.cx.update(|_, cx| {
        let ops = crate::session::current_operations(cx).unwrap();
        assert!(ops.read(cx).recently_closed_tab(&key, cx));
        ops
    });
    window.helm.break_channel();
    settle(window.cx);
    window
        .cx
        .update(|_, cx| assert!(!old.read(cx).recently_closed_tab(&key, cx)));
    let refused = |window: &mut Window<'_>| {
        window
            .cx
            .update(|_, cx| notices::posted(cx))
            .into_iter()
            .filter(|notice| matches!(notice, Notice::TabCloseRefused(_)))
            .collect::<Vec<_>>()
    };
    let before = refused(&mut window);
    assert_eq!(before.len(), 1, "{before:?}");
    window.helm.connect(skipping(&[]));
    settle(window.cx);
    assert_eq!(refused(&mut window), before);
    let painted = painted(&test_support::frame(window.cx)).join(" ");
    assert!(painted.contains("then the break"), "{painted}");
}

// ---- Tab actions past the host reply bound -------------------------------------------------------------------------

/// The store ignores pushes for collections absent from the connection's initial snapshot.
/// Install an empty bell on each connection so a late problem is the first notice.
fn with_empty_bell(tabs: &[&str]) -> Vec<CollectionState> {
    let mut state = skipping(tabs);
    state.push(CollectionState {
        collection: Collection::Notices,
        meta: test_support::meta(&[]),
        entries: vec![],
    });
    state
}

/// The marker is what distinguishes this wait from a supervisor's own 504 (R-0AM7N).
fn still_waiting(window: &mut Window<'_>, request: u64) {
    window.helm.reply_marked(
        request,
        504,
        vec![HelmMarker::HostReplyBound],
        Some(json!("Waiting for the host.")),
    );
    settle(window.cx);
}

/// A late close names its tab even if the shell is still running. A session reference alone is ambiguous.
fn push_late_close(window: &mut Window<'_>) {
    let mut entry = late_problem(
        1,
        "a",
        LateAction::CloseTab,
        LateOutcome::Failed,
        "Still running.",
    );
    entry.value["content"]["problem"]["tab_id"] = json!("t1");
    window.helm.push(CollectionChanges {
        collection: Collection::Notices,
        meta: test_support::meta(&["1"]),
        upsert: vec![entry],
        remove: vec![],
    });
    settle(window.cx);
}

/// A late open only adds the shell to the strip, since no reply says which tab it is. Until the user dismisses the
/// opening tab, which must not claim that the open failed, their typing reaches neither the agent nor the shell.
/// The roster alone could have come from another open, so only the success number clears the header's line (R-Z6GFB).
#[gpui::test]
fn a_tab_that_opens_late_leaves_focus_and_selection_alone(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&[]));
    let agent = window.stream_of(None);
    window.go_live(agent, "agent");
    keys(window.cx, "x");
    assert!(window.typed_into(agent));
    tab_requests(&mut window.helm);
    keys(window.cx, crate::actions::NEW_TERMINAL_TAB_CHORD);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].2, "/api/sessions/a/tabs");
    still_waiting(&mut window, sent[0].0);
    let words = test_support::label(window.cx, "terminal-opening").expect("the opening tab stays");
    assert!(
        words.contains("didn't confirm the new terminal in time"),
        "{words}"
    );
    assert!(!words.contains("Couldn't"), "{words}");
    window.push_tabs(&["t1"]);
    let header = "session-header-outcome-a";
    assert_eq!(
        test_support::label(window.cx, header).as_deref(),
        Some("Waiting for the host.")
    );
    let mut updated = row("a", &["t1"]);
    updated.value["late_successes"] = json!({"open_tab": 1});
    window.push_row(updated);
    assert_eq!(test_support::label(window.cx, header), None);
    assert_opening_focused(&mut window);
    keys(window.cx, "z tab enter");
    assert_opening_focused(&mut window);
    assert!(!window.typed_into(agent));
    click(window.cx, "terminal-opening-dismiss");
    assert!(!drawn(window.cx, "terminal-opening"));
    assert_eq!(window.strip_labels(), ["Agent", "Terminal 1"]);
    assert_eq!(window.chosen(), None);
    let shell = window.stream_of(Some("t1"));
    window.go_live(shell, "shell");
    keys(window.cx, "y");
    assert!(window.typed_into(agent));
    assert!(!window.typed_into(shell));
}

/// A close's waiting line names its tab, but New terminal belongs to the session. Settle one close through a problem,
/// the other through removal and the open through a lost answer. None may turn into a window notice (R-W9PAV).
#[gpui::test]
fn timed_out_closes_and_a_session_action_settle_independently(cx: &mut TestAppContext) {
    let mut window = open(cx, with_empty_bell(&["t1", "t2"]));
    tab_requests(&mut window.helm);
    let first = press_close(&mut window, "t1");
    let second = press_close(&mut window, "t2");
    click(window.cx, super::ADD_ID);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].2, "/api/sessions/a/tabs");
    for request in [first, second, sent[0].0] {
        still_waiting(&mut window, request);
    }
    let t1 = "session-terminal-close-refusal-t1";
    let t2 = "session-terminal-close-refusal-t2";
    let header = "session-header-outcome-a";
    for (line, expected) in [
        (t1, "Terminal 1: Waiting for the host."),
        (t2, "Terminal 2: Waiting for the host."),
        (header, "Waiting for the host."),
    ] {
        assert_eq!(
            test_support::label(window.cx, line).as_deref(),
            Some(expected),
            "{line}"
        );
    }
    push_late_close(&mut window);
    assert_eq!(test_support::label(window.cx, t1), None);
    assert!(test_support::label(window.cx, t2).is_some());
    window.push_tabs(&["t1"]);
    // No line could draw on a missing tab. Check that the operation store itself let go of it.
    window.cx.update(|_, cx| {
        let operations = crate::session::current_operations(cx).unwrap();
        assert!(
            operations
                .read(cx)
                .failure(&super::OpKey::tab("a", "t2"))
                .is_none()
        );
    });
    assert!(test_support::label(window.cx, header).is_some());
    window.helm.push(CollectionChanges {
        collection: Collection::Notices,
        meta: test_support::meta(&["2", "1"]),
        upsert: vec![late_problem(
            2,
            "a",
            LateAction::OpenTab,
            LateOutcome::Unconfirmed,
            "Lost reply.",
        )],
        remove: vec![],
    });
    settle(window.cx);
    assert_eq!(test_support::label(window.cx, header), None);
    window.push_tabs(&[]);
    assert!(notice_texts(&mut window).is_empty());
}

/// A reset before the bound drops the window's pending close. The helm can still publish a late failure on
/// the new connection. It should appear once in the bell with no local refusal on the strip or in a banner.
#[gpui::test]
fn a_tab_close_cut_off_by_reset_reports_only_in_the_bell(cx: &mut TestAppContext) {
    let mut window = open(cx, with_empty_bell(&["t1"]));
    tab_requests(&mut window.helm);
    press_close(&mut window, "t1");
    window.helm.break_channel();
    settle(window.cx);
    window.helm.connect(with_empty_bell(&["t1"]));
    settle(window.cx);
    let bell = crate::rail_notices::BELL_ID;
    assert_eq!(
        test_support::label(window.cx, bell).as_deref(),
        Some("Notifications: 0 unread")
    );
    push_late_close(&mut window);
    assert_eq!(
        test_support::label(window.cx, bell).as_deref(),
        Some("Notifications: 1 unread")
    );
    assert_eq!(window.strip_labels(), ["Agent", "Terminal 1"]);
    assert!(!drawn(window.cx, "session-terminal-close-refusal-t1"));
    window.push_tabs(&[]);
    assert!(
        window
            .cx
            .update(|_, cx| notices::posted(cx))
            .iter()
            .all(|notice| !matches!(notice, Notice::TabCloseRefused(_)))
    );
}

// ---- Closing without a question ------------------------------------------------------------------------------------

/// R-CR7XB: Skip session confirmations skips "terminal-tab Close", which then runs on the first press; each tab closes
/// under its own key, so a sibling closes alongside one still in flight (the old spec's "a sibling can close alongside
/// it"), a second press on a closing tab sends nothing, and a refused close says why under the strip, on that tab
/// alone. Specified: with the switch on and tabs t1 and t2, the ×s of t1, t1 again and t2 send one DELETE for each tab;
/// t1's refusal names Terminal 1 and gives the helm's words, with no line for t2.
#[gpui::test]
fn skipped_questions_close_at_once_side_by_side_and_a_refusal_shows_on_its_tab(
    cx: &mut TestAppContext,
) {
    let mut window = open(cx, skipping(&["t1", "t2"]));
    tab_requests(&mut window.helm);
    click(window.cx, "session-terminal-close-t1");
    click(window.cx, "session-terminal-close-t1");
    click(window.cx, "session-terminal-close-t2");
    assert!(window.cx.debug_bounds("prompt").is_none(), "no question");
    let sent = tab_requests(&mut window.helm);
    assert_eq!(
        sent.iter()
            .map(|(_, _, path)| path.as_str())
            .collect::<Vec<_>>(),
        ["/api/sessions/a/tabs/t1", "/api/sessions/a/tabs/t2"]
    );
    window.helm.reply(
        sent[0].0,
        404,
        Some(json!({ "error": "no such terminal tab" })),
    );
    window.helm.reply(sent[1].0, 200, Some(json!({})));
    settle(window.cx);
    let refusal = window
        .cx
        .debug_bounds("session-terminal-close-refusal-t1")
        .is_some();
    assert!(refusal, "t1's refusal line");
    assert!(
        window
            .cx
            .debug_bounds("session-terminal-close-refusal-t2")
            .is_none()
    );
    let painted = painted(&test_support::frame(window.cx)).join(" ");
    assert!(
        painted.contains("Problem closing Terminal 1: ")
            && painted.contains("no such terminal tab"),
        "{painted}"
    );
}

/// Why this matters: a tab's close can finish between the two clicks of a double-click, and the next tab then slides
/// under the pointer. With Skip session confirmations on, the second click used to end that shell too, with whatever
/// ran in it. The guard must not cost the user their quick way through several tabs, so a separate click there still
/// closes. Specified, with the switch on and tabs t1, t2 and t3: a click on t1's × closes t1; once t2 has taken its
/// place, a second click of a double-click at the same point sends nothing, asks nothing and leaves focus where it was;
/// a separate click there then sends one DELETE for t2. Focus matters because a press on Linux focuses the button it
/// hits: with focus on t2's ×, the next Space typed for the terminal would close t2 after all.
#[gpui::test]
fn a_double_click_on_a_close_button_closes_one_tab(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1", "t2", "t3"]));
    tab_requests(&mut window.helm);
    let at = test_support::center(window.cx, "session-terminal-close-t1");
    window.point_at(at);
    click(window.cx, "session-terminal-close-t1");
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1, "the premise: one DELETE, for t1: {sent:?}");
    assert_eq!(sent[0].2, "/api/sessions/a/tabs/t1");
    window.helm.reply(sent[0].0, 200, Some(json!({})));
    window.push_tabs(&["t2", "t3"]);
    let moved = test_support::bounds(window.cx, "session-terminal-close-t2");
    assert!(
        moved.contains(&at),
        "the premise: t2's × is where t1's was: {at:?} in {moved:?}"
    );

    let focus = test_support::focused_id(window.cx);
    test_support::click_again(window.cx, at);
    assert_eq!(
        tab_requests(&mut window.helm),
        [],
        "the second click of the double-click closes nothing"
    );
    assert_eq!(
        test_support::focused_id(window.cx),
        focus,
        "and leaves focus where it was"
    );
    assert_eq!(window.questions(), (None, 0), "and asks nothing");

    click(window.cx, "session-terminal-close-t2");
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1, "a separate click closes t2: {sent:?}");
    assert_eq!(sent[0].2, "/api/sessions/a/tabs/t2");
}

/// Cmd+W can make the close button busy while the pointer is down. After a refusal, releasing an
/// unrelated press over the same button must not retry the DELETE. A new click may retry it.
#[gpui::test]
fn a_refused_close_needs_a_fresh_press_after_the_busy_frame(cx: &mut TestAppContext) {
    use gpui::{point, px};
    let mut window = open(cx, skipping(&["t1"]));
    click(window.cx, T1_TAB);
    let close = "session-terminal-close-t1";
    let at = test_support::center(window.cx, close);
    window.point_at(at);
    test_support::show_next_frame(window.cx);
    tab_requests(&mut window.helm);
    let left = gpui::MouseButton::Left;
    let plain = Modifiers::none();
    window.cx.simulate_mouse_down(at, left, plain);
    press_mac_cmd_w(&mut window);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].2, "/api/sessions/a/tabs/t1");
    test_support::show_next_frame(window.cx);
    assert_eq!(
        window.strip_on_screen(),
        Some(Some(("t1".to_owned(), false)))
    );
    assert!(!window.node(close).unwrap().flags.click);
    window.cx.simulate_mouse_up(at, left, plain);
    refuse_close(&mut window, sent[0].0, 500, "still running");
    test_support::show_next_frame(window.cx);
    assert_eq!(
        window.strip_on_screen(),
        Some(Some(("t1".to_owned(), true)))
    );
    assert!(window.node(close).unwrap().flags.click);
    let again = test_support::center(window.cx, close);
    window
        .cx
        .simulate_mouse_down(point(px(1.), px(1.)), left, plain);
    window.cx.simulate_mouse_up(again, left, plain);
    settle(window.cx);
    assert!(
        tab_requests(&mut window.helm).is_empty(),
        "a release alone retried the close"
    );

    click(window.cx, close);
    let retried = tab_requests(&mut window.helm);
    assert_eq!(retried.len(), 1);
    assert_eq!(retried[0].2, "/api/sessions/a/tabs/t1");
}

// ---- The ×'s place and when it shows ---------------------------------------------------------------------------------

/// A point on shell tab `tab`'s name, clear of the leading slot the × covers: its right end.
fn on_name(window: &mut Window, tab: &'static str) -> Point<Pixels> {
    let tab = test_support::bounds(window.cx, tab);
    gpui::point(tab.right() - gpui::px(4.), tab.center().y)
}

/// A point well away from the strip, in the shown terminal.
fn away_from_the_strip(window: &mut Window) -> Point<Pixels> {
    let strip = test_support::bounds(window.cx, STRIP_ID);
    gpui::point(strip.center().x, strip.bottom() + gpui::px(200.))
}

/// The × moved from the always-shown right end of its tab, where the last tab's × sat beside New terminal, to the
/// tab's leading slot, so that a press meant for New terminal stops closing shells. It must still show the moment the
/// user points at the tab, on any shell tab and only that one, and stay while the pointer moves onto it; a key typed
/// with the pointer resting there must not hide it (GPUI's own hover styles stand down after a key press, which is why
/// the strip records the hover itself). An inert strip takes no presses, so pointing at it shows nothing. Specified:
/// with t1 and t2 and the pointer away from the strip, both ×s are hidden; with the pointer on Terminal 2's name,
/// Terminal 2's × shows and Terminal 1's does not; on Terminal 2's × it still shows, and still after a typed key; on
/// the Agent tab both are hidden; once the set is inert, the pointer on Terminal 1's name leaves its × hidden.
#[gpui::test]
fn a_tabs_close_shows_while_the_pointer_is_over_its_tab(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2"]));
    let away = away_from_the_strip(&mut window);
    window.point_at(away);
    assert_eq!(window.close_shown("t1"), Some(false), "hidden at rest");
    assert_eq!(window.close_shown("t2"), Some(false), "hidden at rest");

    let name = on_name(&mut window, T2_TAB);
    window.point_at(name);
    assert_eq!(window.close_shown("t2"), Some(true), "the pointed-at tab's");
    assert_eq!(window.close_shown("t1"), Some(false), "only that tab's");

    let close = test_support::center(window.cx, "session-terminal-close-t2");
    window.point_at(close);
    assert_eq!(window.close_shown("t2"), Some(true), "on the × itself");
    keys(window.cx, "x");
    assert_eq!(
        window.close_shown("t2"),
        Some(true),
        "a key typed with the pointer resting there"
    );

    let agent = test_support::center(window.cx, AGENT_TAB_ID);
    window.point_at(agent);
    assert_eq!(window.close_shown("t1"), Some(false));
    assert_eq!(window.close_shown("t2"), Some(false));

    let set = window.set();
    window
        .cx
        .update(|_, cx| set.update(cx, |set, cx| set.set_inert(true, cx)));
    settle(window.cx);
    let name = on_name(&mut window, T1_TAB);
    window.point_at(name);
    assert_eq!(
        window.close_shown("t1"),
        Some(false),
        "an inert strip shows none"
    );
}

/// A keyboard user never points at a tab, so keyboard focus on a tab or on its × must show the ×: Tab reaches the × even
/// while it is hidden, and focus on a control the user cannot see is the failure this rules out. Specified: with t1 and
/// t2 and the pointer away from the strip, focus on Terminal 1's button shows Terminal 1's × and not Terminal 2's;
/// focus on Terminal 1's × shows it; focus on New terminal hides both.
#[gpui::test]
fn keyboard_focus_on_a_tab_or_its_close_shows_the_close(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2"]));
    let away = away_from_the_strip(&mut window);
    window.point_at(away);
    let (tab, close) = window.tab_handles("t1");

    window.focus(&tab);
    assert_eq!(window.close_shown("t1"), Some(true), "focus on the tab");
    assert_eq!(window.close_shown("t2"), Some(false), "only that tab's");
    window.focus(&close);
    assert_eq!(window.close_shown("t1"), Some(true), "focus on the ×");

    let set = window.set();
    let add = window.cx.update(|_, cx| set.read(cx).add_focus.clone());
    window.focus(&add);
    assert_eq!(window.close_shown("t1"), Some(false));
    assert_eq!(window.close_shown("t2"), Some(false));
}

/// The close question hangs under the ×, and the user's pointer leaves the tab to reach the question's answers. A ×
/// that vanished then would leave the question hanging from nothing and hide whose shell it is about to kill.
/// Specified: with t1 and t2, a click on Terminal 1's × opens "Close Terminal 1?" with focus on its confirm; with the
/// pointer on the question, off the strip, Terminal 1's × shows and Terminal 2's does not; once Cancel closes the
/// question and focus is on New terminal, with the pointer off the strip, Terminal 1's × is hidden.
#[gpui::test]
fn an_open_close_question_keeps_its_close_shown(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2"]));
    click(window.cx, "session-terminal-close-t1");
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 1?".to_owned()), 1),
        "the premise: Terminal 1's question is open"
    );
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("prompt-confirm"),
        "the premise: focus is in the question, not on the tab or its ×"
    );
    let question = test_support::bounds(window.cx, "prompt");
    let strip = test_support::bounds(window.cx, STRIP_ID);
    assert!(
        question.top() >= strip.bottom(),
        "the premise: the question is off the strip: {question:?}, strip {strip:?}"
    );
    window.point_at(question.center());
    assert_eq!(window.close_shown("t1"), Some(true), "its question is open");
    assert_eq!(window.close_shown("t2"), Some(false));

    click(window.cx, "prompt-cancel");
    let set = window.set();
    let add = window.cx.update(|_, cx| set.read(cx).add_focus.clone());
    window.focus(&add);
    let away = away_from_the_strip(&mut window);
    window.point_at(away);
    assert_eq!(window.questions(), (None, 0), "the premise: no question");
    assert_eq!(window.close_shown("t1"), Some(false), "the question closed");
}

/// A close in flight draws its × busy, and the user must still see which tab is going while the helm answers, wherever
/// the pointer and focus have gone since. The × is also drawn over its tab, so a press on it lands on the tab too, and
/// the tab must not take it: closing a tab the user is not looking at must not first show it and move focus into its
/// shell. Specified: with Skip session confirmations on, t1 and t2 listed and the Agent terminal shown, a click on
/// Terminal 1's × sends one DELETE for t1 and leaves the Agent terminal shown; with focus on New terminal and the
/// pointer on the Agent tab, Terminal 1's × shows and Terminal 2's does not; once the helm refuses the close, Terminal
/// 1's × is hidden.
#[gpui::test]
fn a_closing_tabs_close_stays_shown_until_the_helm_answers(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1", "t2"]));
    tab_requests(&mut window.helm);
    assert_eq!(window.chosen(), None, "the premise: Agent is shown");
    click(window.cx, "session-terminal-close-t1");
    let sent = tab_requests(&mut window.helm);
    assert_eq!(
        sent.iter()
            .map(|(_, _, path)| path.as_str())
            .collect::<Vec<_>>(),
        ["/api/sessions/a/tabs/t1"]
    );
    assert_eq!(window.chosen(), None, "the press did not choose Terminal 1");

    let set = window.set();
    let add = window.cx.update(|_, cx| set.read(cx).add_focus.clone());
    window.focus(&add);
    let agent = test_support::center(window.cx, AGENT_TAB_ID);
    window.point_at(agent);
    assert_eq!(
        window.close_shown("t1"),
        Some(true),
        "its close is in flight"
    );
    assert_eq!(window.close_shown("t2"), Some(false));

    window.helm.reply(
        sent[0].0,
        500,
        Some(json!({ "error": "injected close failure" })),
    );
    settle(window.cx);
    assert_eq!(window.close_shown("t1"), Some(false), "the close settled");
}

/// A press on Terminal N's × must not also choose Terminal N, in the asking case too: the question takes focus, and a
/// tab chosen by the same press would show a terminal the user did not ask for behind it. Specified: with t1 and t2 and
/// the Agent terminal shown, a click on Terminal 2's × opens "Close Terminal 2?" with focus on its confirm, and the
/// Agent terminal is still the one shown.
#[gpui::test]
fn pressing_a_tabs_close_does_not_choose_the_tab(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2"]));
    assert_eq!(window.chosen(), None, "the premise: Agent is shown");
    click(window.cx, "session-terminal-close-t2");
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 2?".to_owned()), 1)
    );
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("prompt-confirm")
    );
    assert_eq!(window.chosen(), None, "Terminal 2 was not chosen");
}

/// The point of moving the × was to stop presses landing on the wrong control. A × that pushed tabs or New terminal
/// aside as it appeared would move targets under the pointer again, and a strip whose layout followed the pointer
/// would also break GPUI's frame (`components::copy_field` has the rule). Specified: with t1 and t2, the bounds of both
/// tabs, both ×s and New terminal are the same with the pointer off the strip, with the pointer on Terminal 2's name
/// (its × shown), and with focus on Terminal 1's × (its × shown).
#[gpui::test]
fn showing_a_close_moves_nothing_in_the_strip(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2"]));
    let away = away_from_the_strip(&mut window);
    let layout = |window: &mut Window| {
        test_support::redraw(window.cx);
        [
            T1_TAB,
            T2_TAB,
            "session-terminal-close-t1",
            "session-terminal-close-t2",
            super::ADD_ID,
        ]
        .map(|id| test_support::bounds(window.cx, id))
    };
    window.point_at(away);
    assert_eq!(
        (window.close_shown("t1"), window.close_shown("t2")),
        (Some(false), Some(false)),
        "the premise: both hidden"
    );
    let rest = layout(&mut window);

    let name = on_name(&mut window, T2_TAB);
    window.point_at(name);
    assert_eq!(window.close_shown("t2"), Some(true), "the premise: shown");
    assert_eq!(layout(&mut window), rest, "pointing at a tab");

    window.point_at(away);
    let (_, close) = window.tab_handles("t1");
    window.focus(&close);
    assert_eq!(window.close_shown("t1"), Some(true), "the premise: shown");
    assert_eq!(layout(&mut window), rest, "focus on a ×");
}

/// The × must stay reachable from the keyboard while it is hidden, and come right after its own tab, so a keyboard user
/// meets each tab's close where they expect it; drawing it over the tab must not reorder Tab. Specified: with t1 and t2
/// and focus on the Agent tab, five Tab presses reach Terminal 1, Close Terminal 1, Terminal 2, Close Terminal 2 and New
/// terminal, in that order.
#[gpui::test]
fn tab_reaches_each_tab_then_its_close_then_new_terminal(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2"]));
    let set = window.set();
    let agent = window.cx.update(|_, cx| set.read(cx).agent_focus.clone());
    window.focus(&agent);
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some(AGENT_TAB_ID),
        "the premise: focus starts on Agent"
    );
    let mut reached = Vec::new();
    for _ in 0..5 {
        keys(window.cx, "tab");
        reached.push(test_support::focused_id(window.cx).unwrap_or_default());
    }
    assert_eq!(
        reached,
        [
            T1_TAB,
            "session-terminal-close-t1",
            T2_TAB,
            "session-terminal-close-t2",
            super::ADD_ID,
        ]
    );
}

/// Opening and closing a tab touch neither a session's creation nor the host registry, which launches and registry
/// changes refuse each other on (R-0762X, "Launches and host-registry changes exclude each other"); a wrong answer
/// would block a launch during a tab's close or let one race a registry change. Specified: both kinds of tab work
/// answer no to both questions.
#[test]
fn tab_work_neither_creates_a_session_nor_changes_the_host_registry() {
    use crate::operations::Work;
    for work in [Work::TabOpen, Work::TabClose] {
        assert!(!work.creates_a_session(), "{work:?}");
        assert!(!work.changes_host_registry(), "{work:?}");
    }
}

/// A press outside the header's Stop question dismisses it. Until then New terminal must stay disabled
/// without replacing its usual help with a request to wait. No Stop has gone out yet (R-C1C20).
#[gpui::test]
fn new_terminal_is_refused_while_a_lifecycle_question_is_open(cx: &mut TestAppContext) {
    let mut state = snapshot(&["t1"]);
    state.push(crate::session_list::menu_tests::plain_hosts());
    let mut window = open(cx, state);
    tab_requests(&mut window.helm);
    assert!(!window.disabled(super::ADD_ID));
    let usual = hover_help(window.cx, super::ADD_ID).expect("New terminal has hover help");
    // A redraw leaves a showing tooltip alone. Start a fresh hover after the question opens.
    let stop = test_support::center(window.cx, "session-header-stop");
    window.point_at(stop);
    click(window.cx, "session-header-stop");
    assert!(
        window.cx.debug_bounds("prompt").is_some(),
        "the premise: Stop asks"
    );
    assert!(window.disabled(super::ADD_ID));
    assert_eq!(hover_help(window.cx, super::ADD_ID), Some(usual));
    click(window.cx, super::ADD_ID);
    assert_eq!(tab_requests(&mut window.helm), []);
}

/// [`new_terminal_is_refused_while_a_lifecycle_question_is_open`]'s other half: a pending request on the session.
/// Specified: with Skip session confirmations on, the header's Stop goes out at once and, while it is unanswered, New
/// terminal explains the wait and a press on it sends nothing. Check the button itself since the operation store
/// would refuse a second request even if the button still offered to open a tab.
#[gpui::test]
fn new_terminal_is_refused_while_a_lifecycle_request_is_pending(cx: &mut TestAppContext) {
    let mut state = skipping(&["t1"]);
    state.push(crate::session_list::menu_tests::plain_hosts());
    let mut window = open(cx, state);
    tab_requests(&mut window.helm);
    click(window.cx, "session-header-stop");
    let stops = window
        .helm
        .commands()
        .into_iter()
        .filter(|command| command.path == "/api/sessions/a/stop")
        .count();
    assert_eq!(stops, 1, "the premise: the Stop is out, unanswered");
    assert!(window.disabled(super::ADD_ID));
    assert_eq!(
        hover_help(window.cx, super::ADD_ID).as_deref(),
        Some("Wait for the current action on this session to finish.")
    );
    click(window.cx, super::ADD_ID);
    assert_eq!(tab_requests(&mut window.helm), []);
}

/// The inline YOLO question still owns the session after the Replace request has returned. Clicking
/// elsewhere won't dismiss it, so New terminal must still explain the wait (R-C1C20).
#[gpui::test]
fn new_terminal_explains_an_inline_replace_question(cx: &mut TestAppContext) {
    use crate::session_list::{delete, environment_tests, lifecycle_tests, replace_yolo};

    let mut window = open(cx, snapshot(&[]));
    tab_requests(&mut window.helm);
    click(window.cx, "session-header-replace");
    click(window.cx, "prompt-confirm");
    let (id, _) = environment_tests::one(
        &mut window.helm,
        farhelm_helm_client::Method::Post,
        "/api/sessions/a/replace",
    );
    lifecycle_tests::refuse_for_yolo(&mut window.helm, window.cx, id);
    window.cx.update(|_, cx| {
        assert!(replace_yolo::open("a", cx));
        assert!(!delete::busy("a", cx), "the request itself has finished");
    });
    assert!(window.disabled(super::ADD_ID));
    assert_eq!(
        hover_help(window.cx, super::ADD_ID).as_deref(),
        Some("Wait for the current action on this session to finish.")
    );
}

/// A provider can still be suspending the environment with no request in flight in this window.
/// The specific reason from the header must take precedence over the generic wait (R-C1C20).
#[gpui::test]
fn new_terminal_explains_a_suspending_environment(cx: &mut TestAppContext) {
    use crate::session_list::environment_tests::{
        Provider, changing, connected, environment_host, push_host, registry,
    };

    let mut state = snapshot(&[]);
    state.push(registry(&environment_host(
        Provider::Container,
        connected(),
    )));
    let mut window = open(cx, state);
    assert!(!window.disabled(super::ADD_ID));
    push_host(
        &mut window.helm,
        &environment_host(
            Provider::Container,
            changing(farhelm_proto::LifecycleDirection::Suspending),
        ),
        window.cx,
    );
    assert!(window.disabled(super::ADD_ID));
    assert_eq!(
        hover_help(window.cx, super::ADD_ID).as_deref(),
        Some("Suspending…")
    );
}

/// A Restart detaches only the agent's terminal, so the pane's hold of the reconnect card during it must not reach the
/// session's tabs: a tab whose own stream drops meanwhile has an outage of its own, and holding its card would leave
/// its screen taking no input with nothing saying so until the helm answered. Specified: with a's agent terminal and
/// tab t1 live and t1 shown, a Restart of a confirmed and unanswered, t1's link drops and its reconnect card is drawn.
#[gpui::test]
fn a_restart_does_not_hold_a_tabs_reconnect_card(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let (agent, t1) = (window.stream_of(None), window.stream_of(Some("t1")));
    window.go_live(agent, "agent");
    window.go_live(t1, "shell");
    click(window.cx, T1_TAB);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t1"),
        "the premise: t1 is shown"
    );
    click(window.cx, "session-header-restart");
    click(window.cx, "prompt-confirm");
    let restarts = window
        .helm
        .commands()
        .into_iter()
        .filter(|command| command.path.ends_with("/restart"))
        .count();
    assert_eq!(restarts, 1, "the premise: a Restart is in flight");

    window.opened.borrow_mut()[t1].0.drop_link();
    settle(window.cx);
    assert!(
        window.cx.debug_bounds("terminal-reconnect-card").is_some(),
        "the tab's own outage shows its card"
    );
}

// ---- New terminal tab and Close terminal tab shortcuts -------------------------------------------------------------

/// The close chord of this build: Ctrl+Shift+W on Linux, and on a Mac Cmd+W, the Delete chord, which closes the shown
/// shell tab (R-453WA). Either way the chord closes a shown shell tab, which is what the tests that
/// press it check; what the Mac's Cmd+W does on the main terminal is checked through the main view's own entry point.
fn close_chord() -> &'static str {
    if cfg!(target_os = "macos") {
        crate::actions::DELETE_SESSION_CHORD
    } else {
        crate::actions::CLOSE_TERMINAL_TAB_LINUX
    }
}

/// R-C1C20: Cmd+T on a Mac and Ctrl+Shift+T on Linux open a terminal tab like a terminal emulator's, from wherever
/// focus is, the terminal included, and the chord never reaches the program (a shell would read a stray Ctrl+T as
/// transpose). It is New terminal's press, so the tab it opens is chosen and takes the keyboard when the user waited.
/// Specified: with a's agent terminal live and focused (the premise), the chord sends one `POST /api/sessions/a/tabs`
/// and types nothing into the agent; once the reply names t1 and the row lists it, t1 is shown and a typed key reaches
/// its stream.
#[gpui::test]
fn the_new_terminal_tab_chord_opens_a_tab_from_a_focused_terminal(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&[]));
    let agent = window.stream_of(None);
    window.go_live(agent, "agent");
    let set = window.set();
    assert!(
        window
            .cx
            .update(|w, cx| set.read(cx).agent().read(cx).focus_handle().is_focused(w)),
        "the premise: the agent terminal has focus"
    );
    tab_requests(&mut window.helm);

    keys(window.cx, crate::actions::NEW_TERMINAL_TAB_CHORD);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(
        sent.iter()
            .map(|(_, method, path)| (*method, path.as_str()))
            .collect::<Vec<_>>(),
        [(farhelm_helm_client::Method::Post, "/api/sessions/a/tabs")]
    );
    assert!(
        !window.typed_into(agent),
        "the chord never reached the agent"
    );
    window
        .helm
        .reply(sent[0].0, 200, Some(json!({ "tab": { "id": "t1" } })));
    window.push_tabs(&["t1"]);
    let t1 = window.stream_of(Some("t1"));
    window.go_live(t1, "shell");
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    keys(window.cx, "x");
    assert!(window.typed_into(t1), "the new tab has focus");
}

/// The chord is New terminal's press, so it is refused where the button is (R-DEXZZ: an open
/// lifecycle confirmation or a pending request refuses New terminal on that session), and silently, since a chord has
/// no hover help to say why. A chord that slipped past would open a shell beside a Stop the user is about to confirm.
/// Specified: with the header's Stop question open, the chord sends nothing and leaves the question open; with Skip
/// session confirmations on and the header's Stop sent and unanswered (the premise), the chord sends nothing. The
/// operation store refuses a second request on the session's key by itself, so the second half holds even without the
/// shortcut's own check, which keeps the chord in step with the button's disabled state (a mutation run that removed
/// the check still passed).
#[gpui::test]
fn the_new_terminal_tab_chord_is_refused_where_new_terminal_is(cx: &mut TestAppContext) {
    let mut state = snapshot(&["t1"]);
    state.push(crate::session_list::menu_tests::plain_hosts());
    let mut window = open(cx, state);
    tab_requests(&mut window.helm);
    click(window.cx, "session-header-stop");
    assert!(
        window.cx.debug_bounds("prompt").is_some(),
        "the premise: Stop asks"
    );
    keys(window.cx, crate::actions::NEW_TERMINAL_TAB_CHORD);
    assert_eq!(tab_requests(&mut window.helm), []);
    assert!(
        window.cx.debug_bounds("prompt").is_some(),
        "the question stays open"
    );

    let mut app = cx.new_app();
    let mut state = skipping(&["t1"]);
    state.push(crate::session_list::menu_tests::plain_hosts());
    let mut window = open(&mut app, state);
    tab_requests(&mut window.helm);
    click(window.cx, "session-header-stop");
    let stops = window
        .helm
        .commands()
        .into_iter()
        .filter(|command| command.path == "/api/sessions/a/stop")
        .count();
    assert_eq!(stops, 1, "the premise: the Stop is out, unanswered");
    keys(window.cx, crate::actions::NEW_TERMINAL_TAB_CHORD);
    assert_eq!(tab_requests(&mut window.helm), []);
    app.quit();
}

/// R-453WA: the close chord closes only the shown shell tab, through the ×'s own close, so it asks
/// first under that × unless session confirmations are skipped, and never reaches the shell. A chord that asked
/// somewhere else, or closed a tab other than the one on screen, would kill the wrong shell. Specified: with t1 and t2
/// listed, t2 shown and its terminal live and focused, the chord opens one question, "Close Terminal 2?", hung under
/// Terminal 2's × with focus on its confirm, sends nothing and types nothing into t2; Enter then sends exactly one
/// `DELETE /api/sessions/a/tabs/t2`.
#[gpui::test]
fn the_close_chord_asks_under_the_shown_tabs_close_and_enter_closes_it(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1", "t2"]));
    let t2 = window.stream_of(Some("t2"));
    click(window.cx, T2_TAB);
    window.go_live(t2, "second");
    assert_eq!(
        window.chosen().as_deref(),
        Some("t2"),
        "the premise: t2 is shown"
    );
    let set = window.set();
    assert!(
        window.cx.update(|w, cx| {
            let set = set.read(cx);
            set.shown()
                .is_some_and(|shown| shown.read(cx).focus_handle().is_focused(w))
        }),
        "the premise: t2's terminal has focus"
    );
    window.received(t2);
    tab_requests(&mut window.helm);

    keys(window.cx, close_chord());
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 2?".to_owned()), 1)
    );
    assert_eq!(
        test_support::bounds(window.cx, "prompt").left(),
        test_support::bounds(window.cx, "session-terminal-close-t2").left(),
        "the question hangs under Terminal 2's ×"
    );
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("prompt-confirm")
    );
    assert_eq!(tab_requests(&mut window.helm), []);
    assert!(!window.typed_into(t2), "the chord never reached the shell");
    keys(window.cx, "enter");
    assert_eq!(deleted(&mut window.helm), ["t2"]);
}

/// With Skip session confirmations on, a × closes its tab at once (R-CR7XB: the switch skips "terminal-tab Close"), and
/// the chord is that ×'s press, so it does too. Specified: with the switch on and t1 shown, the chord sends one
/// `DELETE /api/sessions/a/tabs/t1` and draws no question.
#[gpui::test]
fn the_close_chord_closes_at_once_with_questions_skipped(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1"]));
    click(window.cx, T1_TAB);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t1"),
        "the premise: t1 is shown"
    );
    tab_requests(&mut window.helm);
    keys(window.cx, close_chord());
    assert!(window.cx.debug_bounds("prompt").is_none(), "no question");
    assert_eq!(deleted(&mut window.helm), ["t1"]);
}

/// A tab scrolled out of the strip can still be the shown one (the wheel moved the strip after it was chosen), and its
/// close question must hang from its × on screen rather than from a place the user cannot see, so the chord scrolls the
/// × into view before it asks. Specified: with 35 tabs, Terminal 35 chosen, and the strip then wheeled back to its start
/// so Terminal 35's × is out of view (the premise), the chord draws Terminal 35's question, its × drawn whole in the
/// strip and the question aligned with that ×'s left edge.
#[gpui::test]
fn the_close_chord_scrolls_an_off_screen_tab_into_view_before_asking(cx: &mut TestAppContext) {
    let ids: Vec<String> = (1..=35).map(|n| format!("t{n}")).collect();
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, snapshot(&refs));
    let set = window.set();
    window.cx.update(|w, cx| {
        let mark = Mark::take(cx);
        set.update(cx, |set, cx| {
            set.choose(Some("t35".to_owned()), &mark, w, cx)
        });
    });
    // The choice's reveal is spent in this frame, so the wheel after it is not undone.
    test_support::redraw(window.cx);
    window.wheel_strip_to_start();
    let close_whole = |window: &mut Window| {
        test_support::frame(window.cx)
            .iter()
            .find(|node| node.element_id.as_deref() == Some("session-terminal-close-t35"))
            .is_some_and(|node| {
                node.visible_bounds == node.bounds && node.bounds.size.width > gpui::px(0.)
            })
    };
    assert_eq!(window.chosen().as_deref(), Some("t35"));
    assert!(
        !close_whole(&mut window),
        "the premise: Terminal 35's × is out of view"
    );
    tab_requests(&mut window.helm);

    keys(window.cx, close_chord());
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 35?".to_owned()), 1)
    );
    assert!(close_whole(&mut window), "the × was scrolled into view");
    assert_eq!(
        test_support::bounds(window.cx, "prompt").left(),
        test_support::bounds(window.cx, "session-terminal-close-t35").left(),
        "the question hangs under Terminal 35's ×"
    );
    assert_eq!(tab_requests(&mut window.helm), []);
}

/// On the main terminal there is no shell tab to close, and the close action must do nothing rather than reach for
/// some other tab or the session (R-XEHXG: Ctrl+Shift+W is a no-op on the main tab). Dispatched as the
/// action rather than typed, so the Linux rule is checked whichever build runs it. Specified: with t1 listed and the
/// agent terminal shown, Close terminal tab draws no question and sends no request.
#[gpui::test]
fn close_terminal_tab_on_the_main_terminal_does_nothing(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    assert_eq!(
        window.chosen(),
        None,
        "the premise: the agent terminal shows"
    );
    window.helm.commands();
    window.cx.dispatch_action(crate::actions::CloseTerminalTab);
    settle(window.cx);
    assert!(window.cx.debug_bounds("prompt").is_none(), "no question");
    assert!(window.helm.commands().is_empty(), "nothing sent");
}

/// The Delete shortcut per platform (R-453WA, R-X3S14): on a Mac, Cmd+W closes the
/// shown shell tab as a terminal emulator's does, and deletes the session only from its main tab; on Linux the
/// Delete chord is Ctrl+Shift+Backspace, which deletes whatever is shown, since Ctrl+Shift+W closes tabs there. Driven
/// through the main view's own entry point with each platform named, so a Linux run checks the Mac's rule too.
/// Specified: with t1 shown, the Mac's Delete asks "Close Terminal 1?" and sends nothing, and Escape closes it; the
/// Linux Delete with t1 still shown asks the Delete question; with the agent terminal shown, the Mac's Delete asks the
/// Delete question too.
#[gpui::test]
fn the_delete_shortcut_closes_the_shown_tab_on_a_mac_and_deletes_elsewhere(
    cx: &mut TestAppContext,
) {
    use farhelm_input_mapping::Platform;
    let mut window = open(cx, snapshot(&["t1"]));
    click(window.cx, T1_TAB);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t1"),
        "the premise: t1 is shown"
    );
    tab_requests(&mut window.helm);
    // Each press is against the frame on screen, as a real key is once the user has seen it: the Mac's close acts
    // only on a tab its frame showed (R-M0DN7).
    let delete = |window: &mut Window, platform: Platform| {
        test_support::show_next_frame(window.cx);
        let main = window.main.clone();
        window
            .cx
            .update(|w, cx| main.update(cx, |main, cx| main.delete_or_close_tab(platform, w, cx)));
        settle(window.cx);
        window.questions().0
    };

    assert_eq!(
        delete(&mut window, Platform::Mac).as_deref(),
        Some("Close Terminal 1?")
    );
    assert_eq!(tab_requests(&mut window.helm), []);
    keys(window.cx, "escape");

    let asked = delete(&mut window, Platform::Linux);
    assert!(
        asked
            .as_deref()
            .is_some_and(|title| title.starts_with("Delete")),
        "the Linux chord deletes from a shell tab too: {asked:?}"
    );
    keys(window.cx, "escape");

    click(window.cx, AGENT_TAB_ID);
    assert_eq!(
        window.chosen(),
        None,
        "the premise: the agent terminal shows"
    );
    let asked = delete(&mut window, Platform::Mac);
    assert!(
        asked
            .as_deref()
            .is_some_and(|title| title.starts_with("Delete")),
        "the Mac's Cmd+W deletes from the main terminal: {asked:?}"
    );
}

/// New terminal names its shortcut in its hover help, as the header's Delete does, so a mouse user learns the chord
/// without opening the Keyboard shortcuts dialog (R-C1C20). The same help warns about detached jobs before the
/// user starts one, since exiting the shell closes the tab without a question (R-X6VMT).
/// Keep the shortcut and both warnings, including the risk to work added from another login.
#[gpui::test]
fn new_terminal_names_its_shortcut(cx: &mut TestAppContext) {
    let window = open(cx, snapshot(&[]));
    let at = test_support::center(window.cx, super::ADD_ID);
    window.cx.simulate_mouse_move(at, None, Modifiers::none());
    test_support::advance(window.cx, crate::layers::HOVER_DELAY);
    let help = window
        .cx
        .update(|w, cx| crate::layers::shown_tooltip(w, cx))
        .map(|shown| shown.text.to_string());
    assert_eq!(
        help,
        Some(format!(
            "Open a new shell tab in this session's folder ({})\n\n\
             Exiting the new tab's shell can stop even detached jobs started in it.\n\n\
             If a tmux server first starts in the new tab, closing the tab or exiting its shell \
             can end the server and work you started in it from another login.",
            crate::actions::NEW_TERMINAL_TAB_SHORTCUT_NAME
        ))
    );
}

/// The first of three moments a Mac's Cmd+W double tap on a shell tab can land in: while the tab's close is still in
/// flight. With session confirmations skipped the first press closes the tab at once, and a second press that fell
/// through to Delete here would end the session too (R-XEHXG: with a shell tab shown whose close is already in flight,
/// Cmd+W does nothing). Specified: with the switch on and t1 shown, the Mac's Delete shortcut sends
/// `DELETE /api/sessions/a/tabs/t1` and is left unanswered; a second press then sends nothing and draws no question.
///
/// This test leaves the close unanswered, so it says nothing about what follows it.
/// [`a_cmd_w_after_its_tabs_close_lands_is_refused_until_the_main_terminal_shows`] covers the second moment: the close
/// has landed and the main terminal is chosen, but its frame is not on screen yet (R-M0DN7). The third moment is
/// once that frame is on screen, when no earlier tab survived to take over. There a Cmd+W is the session's Delete, and
/// the first one asks even with confirmations skipped (R-X3S14):
/// [`with_confirmations_skipped_cmd_w_asks_after_it_closed_the_shown_tab`].
#[gpui::test]
fn a_second_cmd_w_while_the_tabs_close_is_in_flight_does_nothing(cx: &mut TestAppContext) {
    use farhelm_input_mapping::Platform;
    let mut window = open(cx, skipping(&["t1"]));
    click(window.cx, T1_TAB);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t1"),
        "the premise: t1 is shown"
    );
    window.helm.commands();
    // Each press is against the frame on screen, so the second one is refused for its close in flight, not for a
    // frame the user has not seen (R-M0DN7).
    let press = |window: &mut Window| {
        test_support::show_next_frame(window.cx);
        let main = window.main.clone();
        window.cx.update(|w, cx| {
            main.update(cx, |main, cx| {
                main.delete_or_close_tab(Platform::Mac, w, cx)
            })
        });
        settle(window.cx);
    };
    press(&mut window);
    let first: Vec<String> = window
        .helm
        .commands()
        .into_iter()
        .map(|command| command.path)
        .collect();
    assert_eq!(
        first,
        ["/api/sessions/a/tabs/t1"],
        "the first press closes t1"
    );
    press(&mut window);
    assert!(window.cx.debug_bounds("prompt").is_none(), "no question");
    assert!(
        window.helm.commands().is_empty(),
        "the second press sends nothing"
    );
}

/// Press the Mac's Cmd+W through the main view's own entry point (`MainView::delete_or_close_tab`), whatever the build,
/// against whatever frame the window last drew, shown or not, and settle.
fn press_mac_cmd_w(window: &mut Window) {
    let main = window.main.clone();
    window.cx.update(|w, cx| {
        main.update(cx, |main, cx| {
            main.delete_or_close_tab(farhelm_input_mapping::Platform::Mac, w, cx)
        })
    });
    settle(window.cx);
}

/// Apply a push of session a's row listing `tabs` to the store and let `set` follow it, inside the caller's update, so
/// that a press in the same update is handled before anything is drawn. [`Window::push_tabs`] cannot model that: the
/// test app draws every dirty window when an update ends, so a pushed change is always drawn before the next press.
fn push_tabs_undrawn(set: &Entity<TerminalSet>, tabs: &[&str], cx: &mut gpui::App) {
    use farhelm_helm_client::collections::decode_changes;
    let store = crate::session::current_store(cx).expect("connected");
    let changes = decode_changes(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["a", "b"], 2, false),
        upsert: vec![row("a", tabs)],
        remove: Vec::new(),
    })
    .expect("a valid row");
    store.update(cx, |store, cx| store.apply(&changes, cx));
    set.update(cx, |set, cx| set.follow_tabs(cx));
}

impl Window<'_> {
    /// What the strip's record of its shown terminal, which the close chord reads (`TerminalSet::close_shown`), says
    /// is on screen: `None` while the strip's latest frame is drawn but not on screen yet (or before its first draw),
    /// else the shown shell tab with whether its × was enabled, or `Some(None)` for the main terminal.
    fn strip_on_screen(&mut self) -> Option<Option<(String, bool)>> {
        let set = self.set();
        self.cx.update(|_, cx| {
            let frame = set.read(cx).shown_choice.borrow().current()?;
            frame
                .shown()
                .map(|drawn| drawn.tab.as_ref().map(|tab| (tab.id.clone(), tab.closable)))
        })
    }

    /// Whether the frame on screen drew its shown shell tab with **Skip session confirmations** on: `None` when no
    /// frame is on screen or it shows no shell tab. The race tests need it to tell "the frame on screen drew the switch
    /// this way" from "the store says so now", which differ by design for a frame.
    fn shown_tab_skips(&mut self) -> Option<bool> {
        let set = self.set();
        self.cx.update(|_, cx| {
            let frame = set.read(cx).shown_choice.borrow().current()?;
            frame.shown()?.tab.as_ref().map(|tab| tab.skips_questions)
        })
    }
}

/// R-M0DN7, R-TS3VJ, R-2TZ5M: the shown tab can change with no press of the user's (here another window closes it and
/// the strip falls back to the tab on its left), and GPUI can draw that change just to dispatch a key pressed against
/// the frame before. With session confirmations skipped, a chord that acted on the tab chosen when it is handled would
/// end a shell, and every process it started, that the user never saw on screen, which is why the trailing review
/// recorded it as process loss. Specified: with the switch on, t1 and t2 listed and t2 shown on screen, a push that
/// drops t2 makes t1 the chosen tab, drawn but not on screen (the premise); then Close terminal tab and the Mac's Cmd+W
/// each send nothing and draw no question; showing that frame replays neither press; a fresh Close terminal tab then
/// asks about t1 (R-453WA). Clicking its × leaves the question focused despite Skip (R-Z8SP5).
/// Only confirming sends one `DELETE /api/sessions/a/tabs/t1`.
#[gpui::test]
fn the_close_chord_refuses_a_tab_shown_on_its_own_until_it_is_on_screen(cx: &mut TestAppContext) {
    let mut window = open(cx, skipping(&["t1", "t2"]));
    click(window.cx, T2_TAB);
    test_support::show_next_frame(window.cx);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t2"),
        "the premise: t2 is shown"
    );
    window.push_tabs(&["t1"]);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t1"),
        "the premise: t2's close fell back to t1"
    );
    assert_eq!(
        window.strip_on_screen(),
        None,
        "the premise: the frame showing t1 is drawn, not on screen"
    );
    window.helm.commands();

    window.cx.dispatch_action(crate::actions::CloseTerminalTab);
    settle(window.cx);
    press_mac_cmd_w(&mut window);
    assert!(window.cx.debug_bounds("prompt").is_none(), "no question");
    assert!(
        window.helm.commands().is_empty(),
        "neither chord sends anything before t1 is on screen"
    );

    test_support::show_next_frame(window.cx);
    assert_eq!(
        window.strip_on_screen(),
        Some(Some(("t1".to_owned(), true)))
    );
    assert!(
        window.helm.commands().is_empty(),
        "a refused press is not replayed once the frame shows"
    );
    window.cx.dispatch_action(crate::actions::CloseTerminalTab);
    settle(window.cx);
    assert_asks_to_close_first_tab(&mut window);
    assert_eq!(window.close_shown("t1"), Some(true));
    click(window.cx, "session-terminal-close-t1");
    assert_asks_to_close_first_tab(&mut window);
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("prompt-confirm")
    );
    keys(window.cx, "enter");
    assert_eq!(deleted(&mut window.helm), ["t1"], "only after confirmation");
}

/// R-M0DN7, R-2TZ5M: a press aimed at a shell tab that is gone when the press is handled does nothing. On a Mac that
/// matters twice over, since Cmd+W deletes the session from the main terminal: a tab reaped or closed elsewhere just
/// before the press would otherwise turn a press meant to close that shell into the session's Delete, on a main
/// terminal the user had not seen. The push and the press share one update, so the press meets the new choice while
/// the frame on screen still shows t1 (as an action dispatched before the window redraws would): this is the "gone"
/// case, not the "drawn but not yet shown" one. Specified: with t1 shown on screen, in one update a push that drops t1
/// makes the main terminal the chosen one (the premise) and the Mac's Cmd+W then sends nothing and draws no question;
/// once a frame showing the main terminal is on screen, Cmd+W asks the Delete question.
#[gpui::test]
fn cmd_w_aimed_at_a_tab_that_has_gone_does_not_delete_the_session(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    click(window.cx, T1_TAB);
    test_support::show_next_frame(window.cx);
    assert_eq!(
        window.strip_on_screen(),
        Some(Some(("t1".to_owned(), true))),
        "the premise: t1 is on screen"
    );
    window.helm.commands();
    let (set, main) = (window.set(), window.main.clone());
    let (chosen, on_screen) = window.cx.update(|w, cx| {
        push_tabs_undrawn(&set, &[], cx);
        let chosen = set.read(cx).chosen().map(str::to_owned);
        // What the strip's record says is on screen, before anything is drawn: still t1, which is what makes this the
        // "gone" case rather than "not on screen yet".
        let on_screen = set
            .read(cx)
            .shown_choice
            .borrow()
            .current()
            .and_then(|frame| {
                frame
                    .shown()
                    .map(|drawn| drawn.tab.as_ref().map(|tab| tab.id.clone()))
            });
        main.update(cx, |main, cx| {
            main.delete_or_close_tab(farhelm_input_mapping::Platform::Mac, w, cx)
        });
        (chosen, on_screen)
    });
    settle(window.cx);
    assert_eq!(
        chosen, None,
        "the premise: t1 went and the main terminal is chosen"
    );
    assert_eq!(
        on_screen,
        Some(Some("t1".to_owned())),
        "the premise: the frame on screen at the press still shows t1"
    );
    assert!(window.cx.debug_bounds("prompt").is_none(), "no question");
    assert!(window.helm.commands().is_empty(), "nothing sent");

    test_support::show_next_frame(window.cx);
    assert_eq!(window.strip_on_screen(), Some(None), "the premise");
    press_mac_cmd_w(&mut window);
    let asked = window.questions().0;
    assert!(
        asked
            .as_deref()
            .is_some_and(|title| title.starts_with("Delete")),
        "once the main terminal shows, Cmd+W deletes from it: {asked:?}"
    );
}

/// R-M0DN7: on a Mac a double tap of Cmd+W whose first press closed the tab must not turn the second, also meant for
/// that tab, into the session's Delete on a main terminal the user has not seen yet. The window drops a closed tab from
/// its choice as soon as the helm confirms the close, before the session's row stops listing it, so the session's own
/// Delete has nothing new to refuse in that moment; the tab's chord has to. This is the "drawn but not yet shown" case
/// with the main terminal chosen. Specified: with Skip session confirmations on and t1 shown on screen, Cmd+W sends
/// `DELETE /api/sessions/a/tabs/t1`; its success makes the main terminal the chosen one, drawn but not on screen, while
/// the row still lists t1 (the premise); a second Cmd+W then sends nothing and draws no question; once that frame is on
/// screen, Cmd+W asks the Delete question.
#[gpui::test]
fn a_cmd_w_after_its_tabs_close_lands_is_refused_until_the_main_terminal_shows(
    cx: &mut TestAppContext,
) {
    let mut window = open(cx, skipping(&["t1"]));
    click(window.cx, T1_TAB);
    test_support::show_next_frame(window.cx);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t1"),
        "the premise: t1 is shown"
    );
    tab_requests(&mut window.helm);
    press_mac_cmd_w(&mut window);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(
        sent.iter()
            .map(|(_, method, path)| (*method, path.as_str()))
            .collect::<Vec<_>>(),
        [(
            farhelm_helm_client::Method::Delete,
            "/api/sessions/a/tabs/t1"
        )],
        "the premise: the first press closes t1"
    );
    window.helm.reply(sent[0].0, 200, None);
    settle(window.cx);
    assert_eq!(
        window.chosen(),
        None,
        "the premise: t1's close fell back to the main terminal"
    );
    assert_eq!(
        window.strip_on_screen(),
        None,
        "the premise: drawn, not on screen"
    );
    let set = window.set();
    assert!(
        window
            .cx
            .update(|_, cx| set.read(cx).tabs.iter().any(|tab| tab.id == "t1")),
        "the premise: the row still lists t1"
    );

    press_mac_cmd_w(&mut window);
    assert!(window.cx.debug_bounds("prompt").is_none(), "no question");
    assert!(window.helm.commands().is_empty(), "nothing sent");

    test_support::show_next_frame(window.cx);
    press_mac_cmd_w(&mut window);
    let asked = window.questions().0;
    assert!(
        asked
            .as_deref()
            .is_some_and(|title| title.starts_with("Delete")),
        "once the main terminal shows, Cmd+W deletes from it: {asked:?}"
    );
}

/// Press Cmd+W as a Mac user does, on any build: the key itself, which the input count sees before the shortcut's
/// handler runs, and then the handler, which only a Mac build binds to that key. Unlike [`keys`], this puts no frame on
/// screen first, so a test can press against a frame the user has not seen.
fn type_mac_cmd_w(window: &mut Window) {
    window.cx.simulate_keystrokes("cmd-w");
    if crate::actions::THIS_PLATFORM == farhelm_input_mapping::Platform::Mac {
        settle(window.cx);
    } else {
        press_mac_cmd_w(window);
    }
}

/// The DELETE requests the window sent since the last call, as their paths. The rest (a seen mark, say) is answered,
/// since the fake helm takes a test's replies only in the order the commands were sent.
fn deletes_sent(window: &mut Window) -> Vec<String> {
    let mut paths = Vec::new();
    for command in window.helm.commands() {
        if command.method == farhelm_helm_client::Method::Delete {
            paths.push(command.path);
        } else {
            window.helm.reply(command.id, 200, None);
        }
    }
    paths
}

/// With Skip session confirmations on, show `shown`, one of `tabs`, on screen: where the Cmd+W tests below start.
fn skipping_with_shown<'a>(
    cx: &'a mut TestAppContext,
    tabs: &[&str],
    shown: &'static str,
) -> Window<'a> {
    let mut window = open(cx, skipping(tabs));
    click(window.cx, shown);
    test_support::show_next_frame(window.cx);
    assert!(
        window.chosen().is_some(),
        "the premise: a shell tab is shown"
    );
    deletes_sent(&mut window);
    window
}

/// The open question asks to delete the session, and nothing was sent yet.
fn assert_asks_to_delete(window: &mut Window) {
    let (title, count) = window.questions();
    assert!(
        title
            .as_deref()
            .is_some_and(|title| title.starts_with("Delete")),
        "the session's Delete asks: {title:?}"
    );
    assert_eq!(count, 1);
    assert_eq!(deletes_sent(window), [""; 0], "nothing sent unasked");
}

/// The session's Delete went out with no question.
fn assert_deleted_unasked(window: &mut Window) {
    assert_eq!(window.questions(), (None, 0), "nothing asked");
    let sent = deletes_sent(window);
    assert!(
        matches!(&sent[..], [path] if path.starts_with("/api/sessions/a") && !path.contains("/tabs/")),
        "one Delete of the session: {sent:?}"
    );
}

/// R-X3S14, R-CR7XB: the shell the user is looking at can end just before their Cmd+W (they typed `exit`, then closed
/// the tab out of habit). The key then means the session's Delete, and with confirmations skipped it would end the
/// session and its running agent on a press meant for a tab. Specified: with the switch on and t1 shown, a push that
/// drops t1 leaves the main terminal on screen; Cmd+W then asks the Delete question and sends nothing.
#[gpui::test]
fn with_confirmations_skipped_cmd_w_asks_after_the_shown_tab_exits(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1"], T1_TAB);
    window.push_tabs(&[]);
    test_support::show_next_frame(window.cx);
    assert_eq!(window.strip_on_screen(), Some(None), "the premise");
    type_mac_cmd_w(&mut window);
    assert_asks_to_delete(&mut window);
}

/// R-X3S14, R-CR7XB: the same after the user's own Cmd+W closed the tab, which is the slow double tap: the second press
/// comes once the main terminal shows. The row has stopped listing the tab by then, so the rule that a session with
/// open tabs always asks (R-PAD9D) no longer covers it. Specified: with the switch on and t1 shown, Cmd+W closes t1;
/// the helm confirms it and the row drops t1; the next Cmd+W asks the Delete question and sends nothing.
#[gpui::test]
fn with_confirmations_skipped_cmd_w_asks_after_it_closed_the_shown_tab(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1"], T1_TAB);
    type_mac_cmd_w(&mut window);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1, "the premise: the first press closes t1");
    window.helm.reply(sent[0].0, 200, None);
    settle(window.cx);
    window.push_tabs(&[]);
    test_support::show_next_frame(window.cx);
    assert_eq!(window.strip_on_screen(), Some(None), "the premise");
    let set = window.set();
    assert_eq!(
        window.cx.update(|_, cx| set.read(cx).tab_ids()),
        [""; 0],
        "the premise: no open tab makes the Delete ask"
    );
    type_mac_cmd_w(&mut window);
    assert_asks_to_delete(&mut window);
}

/// R-X3S14: reopening a session shows its remembered tab while that tab attaches, and a shell that has just ended
/// refuses the attach before the session's row drops the tab. The main terminal has taken over by the time the row
/// changes, so the row alone would not show that a tab went. Specified: with the switch on, a returns to t1, whose
/// attach is refused; the row then drops t1, and Cmd+W asks the Delete question and sends nothing.
#[gpui::test]
fn with_confirmations_skipped_cmd_w_asks_after_a_remembered_tab_refuses_its_attach(
    cx: &mut TestAppContext,
) {
    let mut window = skipping_with_shown(cx, &["t1"], T1_TAB);
    click(window.cx, "session-row-b");
    let first = window.opened.borrow().len();
    click(window.cx, "session-row-a");
    let shell = window.reopened_stream(first, Some("t1"));
    assert_eq!(window.chosen().as_deref(), Some("t1"), "the premise");
    {
        let mut opened = window.opened.borrow_mut();
        let terminal = &mut opened[shell].0;
        terminal.attach();
        terminal.refuse_tab_attach("The tab is closed");
    }
    settle(window.cx);
    assert_eq!(window.chosen(), None, "the premise: the main terminal");
    window.push_tabs(&[]);
    test_support::show_next_frame(window.cx);
    type_mac_cmd_w(&mut window);
    assert_asks_to_delete(&mut window);
}

/// R-X3S14, R-M0DN7: a Cmd+W that does nothing, because the main terminal is not on screen yet, makes the user press
/// again, and that press is as likely to be meant for the tab. If the refused one counted as other input, the question
/// would be lost exactly when the user hurries. Specified: with the switch on, t1 goes and the main terminal is drawn
/// but not on screen; two Cmd+W presses do nothing; once it is on screen, the next one asks and sends nothing.
#[gpui::test]
fn a_refused_cmd_w_does_not_use_up_the_question(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1"], T1_TAB);
    window.push_tabs(&[]);
    for _ in 0..2 {
        assert_eq!(
            window.strip_on_screen(),
            None,
            "the premise: the main terminal is drawn, not on screen"
        );
        type_mac_cmd_w(&mut window);
        assert_eq!(window.questions(), (None, 0), "no question");
        assert_eq!(deletes_sent(&mut window), [""; 0], "nothing sent");
    }
    test_support::show_next_frame(window.cx);
    type_mac_cmd_w(&mut window);
    assert_asks_to_delete(&mut window);
}

/// R-X3S14: the added question has to stay rare, so it ends with the first other key: the user has gone on in the main
/// terminal, and a later Cmd+W is a Delete they chose to have without questions. Specified: with the switch on and t1
/// gone, a letter typed into the main terminal and then Cmd+W sends the session's Delete with no question.
#[gpui::test]
fn after_another_key_cmd_w_deletes_at_once_again(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1"], T1_TAB);
    window.push_tabs(&[]);
    keys(window.cx, "x");
    test_support::show_next_frame(window.cx);
    type_mac_cmd_w(&mut window);
    assert_deleted_unasked(&mut window);
}

/// R-X3S14: a click ends the added question as a key does. Specified: with the switch on and t1 gone, a click on the
/// main terminal's tab and then Cmd+W sends the session's Delete with no question.
#[gpui::test]
fn after_a_click_cmd_w_deletes_at_once_again(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1"], T1_TAB);
    window.push_tabs(&[]);
    click(window.cx, AGENT_TAB_ID);
    test_support::show_next_frame(window.cx);
    type_mac_cmd_w(&mut window);
    assert_deleted_unasked(&mut window);
}

/// R-X3S14: a refused Cmd+W keeps the question waiting ([`a_refused_cmd_w_does_not_use_up_the_question`]) but must not
/// bring back one that another key had ended. Specified: with the switch on and t1 gone, a letter and then a Cmd+W
/// that does nothing, both before the main terminal is on screen; once it is, Cmd+W sends the session's Delete with no
/// question.
#[gpui::test]
fn a_refused_cmd_w_does_not_bring_back_a_question_another_key_ended(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1"], T1_TAB);
    window.push_tabs(&[]);
    window.cx.simulate_keystrokes("x");
    assert_eq!(
        window.strip_on_screen(),
        None,
        "the premise: the main terminal is drawn, not on screen"
    );
    type_mac_cmd_w(&mut window);
    assert_eq!(window.questions(), (None, 0), "no question");
    assert_eq!(deletes_sent(&mut window), [""; 0], "nothing sent");
    test_support::show_next_frame(window.cx);
    type_mac_cmd_w(&mut window);
    assert_deleted_unasked(&mut window);
}

/// R-X3S14, R-CR7XB: only the shortcut asks, since only its meaning changed. A click on the header's Delete was aimed
/// at Delete, and the user turned its question off. Specified: with the switch on and t1 gone, the header's Delete
/// button sends the session's Delete with no question, as the first input after the tab went.
#[gpui::test]
fn after_the_shown_tab_exits_the_headers_delete_still_follows_the_switch(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1"], T1_TAB);
    window.push_tabs(&[]);
    click(window.cx, "session-header-delete");
    settle(window.cx);
    assert_deleted_unasked(&mut window);
}

/// Drop t2 and establish that the next shortcut can close t1 without a question unless
/// it still counts as a press meant for t2 (R-453WA).
fn reveal_first_tab(window: &mut Window) {
    assert_eq!(window.chosen().as_deref(), Some("t2"));
    window.push_tabs(&["t1"]);
    first_tab_on_screen(window);
}

/// A drawn frame alone would leave the shortcut inert, masking which question it would ask.
fn first_tab_on_screen(window: &mut Window) {
    test_support::show_next_frame(window.cx);
    assert_eq!(
        window.strip_on_screen(),
        Some(Some(("t1".to_owned(), true)))
    );
    assert_eq!(window.shown_tab_skips(), Some(true));
}

/// Only the tab question is appropriate here, even on a Mac where Cmd+W doubles as Delete.
fn assert_asks_to_close_first_tab(window: &mut Window) {
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 1?".to_owned()), 1)
    );
    assert_eq!(deletes_sent(window), [""; 0], "nothing sent unasked");
}

/// Check both the absence of a prompt and the target. An ignored shortcut would also ask nothing.
fn assert_closed_first_tab(window: &mut Window) {
    assert_eq!(window.questions(), (None, 0));
    assert_eq!(deletes_sent(window), ["/api/sessions/a/tabs/t1"]);
}

/// A press just after exit was likely meant for the shell that went. On Linux the shortcut
/// asks about its replacement once, then respects the switch after Cancel (R-453WA).
#[gpui::test]
fn after_a_shell_exits_the_close_chord_asks_once_about_the_revealed_tab(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1", "t2"], T2_TAB);
    if crate::actions::THIS_PLATFORM == farhelm_input_mapping::Platform::Mac {
        window
            .cx
            .update(|_, cx| cx.bind_keys([crate::actions::close_terminal_tab_binding()]));
    }
    reveal_first_tab(&mut window);
    keys(window.cx, crate::actions::CLOSE_TERMINAL_TAB_LINUX);
    assert_asks_to_close_first_tab(&mut window);
    keys(window.cx, "escape");
    assert_eq!(window.questions(), (None, 0));
    keys(window.cx, crate::actions::CLOSE_TERMINAL_TAB_LINUX);
    assert_closed_first_tab(&mut window);
}

/// On a Mac the session's Delete checks the same key first. It must leave the tab
/// question intact, even when the first two presses beat the redraw (R-M0DN7, R-453WA).
#[gpui::test]
fn ignored_close_chords_keep_the_question_for_the_revealed_tab(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1", "t2"], T2_TAB);
    window.push_tabs(&["t1"]);
    for _ in 0..2 {
        assert_eq!(
            window.strip_on_screen(),
            None,
            "t1 has not reached the screen"
        );
        type_mac_cmd_w(&mut window);
        assert_eq!(window.questions(), (None, 0));
        assert_eq!(deletes_sent(&mut window), [""; 0]);
    }
    first_tab_on_screen(&mut window);
    type_mac_cmd_w(&mut window);
    assert_asks_to_close_first_tab(&mut window);
    keys(window.cx, "escape");
    first_tab_on_screen(&mut window);
    type_mac_cmd_w(&mut window);
    assert_closed_first_tab(&mut window);
}

/// R-X3S14, R-453WA: the user can close several tabs in a row. When the reply to Cmd+W
/// arrives first, it chooses t1 and the push must leave the next Cmd+W unasked.
#[gpui::test]
fn when_another_tab_takes_over_cmd_w_closes_it_unasked(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1", "t2"], T2_TAB);
    type_mac_cmd_w(&mut window);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].2, "/api/sessions/a/tabs/t2");
    window.helm.reply(sent[0].0, 200, None);
    settle(window.cx);
    assert_eq!(window.chosen().as_deref(), Some("t1"), "the reply chose t1");
    window.push_tabs(&["t1"]);
    first_tab_on_screen(&mut window);
    type_mac_cmd_w(&mut window);
    assert_closed_first_tab(&mut window);
}

/// A push can drop t2 before its × gets a reply. The pending close still tells us
/// that the user closed it here, so the next shortcut closes t1 at once.
#[gpui::test]
fn closing_tabs_in_a_row_stays_unasked_when_the_push_wins(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1", "t2"], T2_TAB);
    press_close(&mut window, "t2");
    reveal_first_tab(&mut window);
    keys(window.cx, close_chord());
    assert_closed_first_tab(&mut window);
}

/// A refusal may mean only that cleanup failed after the shell ended. Posting its
/// notice must not make a push a moment later look like an unrelated exit.
#[gpui::test]
fn a_recently_refused_or_timed_out_close_still_counts_as_ours(cx: &mut TestAppContext) {
    let mut window = open(cx, with_empty_bell(&["t1", "t2", "t3"]));
    click(window.cx, T3_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t3"));
    tab_requests(&mut window.helm);
    let request = press_close(&mut window, "t3");
    refuse_close(&mut window, request, 500, "cleanup failed");
    window.push_tabs(&["t1", "t2"]);
    assert_eq!(
        notice_texts(&mut window),
        ["Problem closing Terminal 3 in a: cleanup failed"]
    );
    keys(window.cx, close_chord());
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].2, "/api/sessions/a/tabs/t2");

    // A timeout has the same effect on the next shortcut, but only the bell owns its result.
    still_waiting(&mut window, sent[0].0);
    assert!(test_support::label(window.cx, "session-terminal-close-refusal-t2").is_some());
    reveal_first_tab(&mut window);
    assert_eq!(
        notice_texts(&mut window),
        ["Problem closing Terminal 3 in a: cleanup failed"]
    );
    keys(window.cx, close_chord());
    assert_closed_first_tab(&mut window);
}

/// Parking posts a refusal immediately, whether it came before or after
/// the switch. On return a late push still belongs to that close, so it
/// must neither repeat the notice nor interrupt consecutive closes.
#[gpui::test]
fn a_refused_close_still_counts_after_parking(cx: &mut TestAppContext) {
    for parked in [false, true] {
        let mut app = cx.new_app();
        let (mut window, agents, _view) = sent_while_starting_beside(&mut app, &["t1", "t2"]);
        window.cx.update(|_, cx| push_skips_undrawn(true, cx));
        settle(window.cx);
        click(window.cx, T2_TAB);
        test_support::show_next_frame(window.cx);
        assert_eq!(window.shown_tab_skips(), Some(true));
        tab_requests(&mut window.helm);
        let request = press_close(&mut window, "t2");
        if !parked {
            refuse_close(&mut window, request, 500, "cleanup failed");
        }
        click(window.cx, "session-row-b");
        settle(window.cx);
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attached);
        if parked {
            refuse_close(&mut window, request, 500, "cleanup failed");
        }
        let expected = ["Problem closing Terminal 2 in a: cleanup failed"];
        assert_eq!(notice_texts(&mut window), expected);
        click(window.cx, "session-row-a");
        settle(window.cx);
        assert_eq!(window.chosen().as_deref(), Some("t2"));
        test_support::show_next_frame(window.cx);
        window.push_row(direct_row("a", &["t1"]));
        first_tab_on_screen(&mut window);
        assert_eq!(notice_texts(&mut window), expected);
        keys(window.cx, close_chord());
        assert_closed_first_tab(&mut window);
        drop(window);
        app.quit();
    }
}

/// An ordinary terminal drops its pane on switch. The replacement pane
/// still has to recognize our own close, even if nobody was showing the
/// session when the refusal arrived.
#[gpui::test]
fn a_refused_close_still_counts_after_remount(cx: &mut TestAppContext) {
    for away in [false, true] {
        let mut app = cx.new_app();
        let mut window = skipping_with_shown(&mut app, &["t1", "t2"], T2_TAB);
        let old = window.set().downgrade();
        let request = press_close(&mut window, "t2");
        if !away {
            refuse_close(&mut window, request, 500, "cleanup failed");
        }
        click(window.cx, "session-row-b");
        settle(window.cx);
        assert!(old.upgrade().is_none());
        if away {
            refuse_close(&mut window, request, 500, "cleanup failed");
        }
        let first = window.opened.borrow().len();
        click(window.cx, "session-row-a");
        settle(window.cx);
        let restored = window.reopened_stream(first, Some("t2"));
        window.go_live(restored, "shell");
        test_support::show_next_frame(window.cx);
        reveal_first_tab(&mut window);
        keys(window.cx, close_chord());
        assert_closed_first_tab(&mut window);
        drop(window);
        app.quit();
    }
}

/// A shell may run on after a failed close. If it exits much later, the earlier
/// attempt no longer explains its disappearance and the next shortcut must ask.
#[gpui::test]
fn a_close_refused_long_ago_does_not_suppress_the_exit_question(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1", "t2"], T2_TAB);
    let request = press_close(&mut window, "t2");
    refuse_close(&mut window, request, 500, "still running");
    assert!(test_support::label(window.cx, "session-terminal-close-refusal-t2").is_some());
    test_support::advance(window.cx, Duration::from_secs(4));
    reveal_first_tab(&mut window);
    keys(window.cx, close_chord());
    assert_asks_to_close_first_tab(&mut window);
}

/// Typing in the new tab means the user has moved on. The next shortcut should
/// respect the switch even though they never explicitly selected that tab.
#[gpui::test]
fn a_key_ends_the_question_for_the_revealed_tab(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1", "t2"], T2_TAB);
    reveal_first_tab(&mut window);
    keys(window.cx, "x");
    keys(window.cx, close_chord());
    assert_closed_first_tab(&mut window);
}

/// Selecting the revealed tab is a deliberate choice even when the choice stays
/// the same. The shortcut can close it without asking again.
#[gpui::test]
fn a_click_ends_the_question_for_the_revealed_tab(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1", "t2"], T2_TAB);
    reveal_first_tab(&mut window);
    click(window.cx, T1_TAB);
    keys(window.cx, close_chord());
    assert_closed_first_tab(&mut window);
}

/// The previous shell can exit behind an opening tab. Its fallback is
/// never shown and can't make the shortcut ask about the newly listed tab.
#[gpui::test]
fn a_new_terminal_reply_ends_the_question_for_the_revealed_tab(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1", "t2"], T2_TAB);
    let (_, request) = press_new_terminal(&mut window);
    window.push_tabs(&["t1"]);
    assert_opening_focused(&mut window);
    window
        .helm
        .reply(request, 200, Some(json!({ "tab": { "id": "t3" } })));
    settle(window.cx);
    window.push_tabs(&["t1", "t3"]);
    test_support::show_next_frame(window.cx);
    assert_eq!(window.remembered().as_deref(), Some("t3"));
    assert_eq!(
        window.strip_on_screen(),
        Some(Some(("t3".to_owned(), true)))
    );
    keys(window.cx, close_chord());
    assert_eq!(window.questions(), (None, 0));
    assert_eq!(deletes_sent(&mut window), ["/api/sessions/a/tabs/t3"]);
}

/// The × targets a particular tab. Only the shortcut needs the question when
/// an exit changed its target (R-453WA).
#[gpui::test]
fn the_revealed_tabs_close_button_still_follows_the_switch(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1", "t2"], T2_TAB);
    reveal_first_tab(&mut window);
    press_close(&mut window, "t1");
    assert_eq!(window.questions(), (None, 0));
}

/// R-XEHXG, R-TS3VJ: with a shell tab's close in flight the close chord does nothing, and the user saw that close's
/// busy × when they pressed. If the helm then refuses the close, the × is enabled again in a redraw; a press handled
/// before that redraw is on screen was aimed at the busy tab, and acting on it would retry a close the user did not ask
/// to retry (with session confirmations skipped, at once). Specified: with the switch on and t1 shown on screen, Cmd+W
/// sends `DELETE /api/sessions/a/tabs/t1` and the frame showing its busy × goes on screen (the premise); the helm
/// refuses it with a 500, and the frame re-enabling the × is drawn, not on screen (the premise); then neither the
/// Mac's Cmd+W nor Close terminal tab sends anything or draws a question; once that frame is on screen, Cmd+W sends the
/// DELETE again.
#[gpui::test]
fn a_press_against_a_busy_close_is_not_retried_after_a_refusal_the_user_has_not_seen(
    cx: &mut TestAppContext,
) {
    let mut window = open(cx, skipping(&["t1"]));
    click(window.cx, T1_TAB);
    test_support::show_next_frame(window.cx);
    tab_requests(&mut window.helm);
    press_mac_cmd_w(&mut window);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(
        sent.iter()
            .map(|(_, method, path)| (*method, path.as_str()))
            .collect::<Vec<_>>(),
        [(
            farhelm_helm_client::Method::Delete,
            "/api/sessions/a/tabs/t1"
        )],
        "the premise: the press closes t1"
    );
    test_support::show_next_frame(window.cx);
    assert_eq!(
        window.strip_on_screen(),
        Some(Some(("t1".to_owned(), false))),
        "the premise: t1's busy × is on screen"
    );
    window.helm.reply(
        sent[0].0,
        500,
        Some(json!({ "error": "injected close failure" })),
    );
    settle(window.cx);
    assert!(
        window
            .cx
            .debug_bounds("session-terminal-close-refusal-t1")
            .is_some(),
        "the premise: the refusal landed and is drawn"
    );
    assert_eq!(
        window.strip_on_screen(),
        None,
        "the premise: the frame re-enabling t1's × is drawn, not on screen"
    );

    press_mac_cmd_w(&mut window);
    window.cx.dispatch_action(crate::actions::CloseTerminalTab);
    settle(window.cx);
    assert!(window.cx.debug_bounds("prompt").is_none(), "no question");
    assert_eq!(tab_requests(&mut window.helm), [], "nothing sent");

    test_support::show_next_frame(window.cx);
    press_mac_cmd_w(&mut window);
    assert_eq!(deleted(&mut window.helm), ["t1"], "the press once it shows");
}

/// A held chord auto-repeats, and New terminal tab is a once-per-press shortcut (`actions.rs`, `ONCE_PER_PRESS`): a
/// held Cmd+T that opened a tab per repeat would fill the strip. The first tab's request has to be answered before the
/// repeats arrive, or the operation store's own refusal of a second request on the session would hide a repeat that
/// got through. Specified: with a's agent terminal live and focused, a press of the chord sends one
/// `POST /api/sessions/a/tabs`, answered with t1 and listed; two held repeats and the release then send nothing more;
/// a fresh press after the release sends a second POST.
#[gpui::test]
fn a_held_new_terminal_tab_chord_opens_one_tab(cx: &mut TestAppContext) {
    let chord = crate::actions::NEW_TERMINAL_TAB_CHORD;
    let mut window = open(cx, snapshot(&[]));
    let agent = window.stream_of(None);
    window.go_live(agent, "agent");
    let set = window.set();
    assert!(
        window
            .cx
            .update(|w, cx| set.read(cx).agent().read(cx).focus_handle().is_focused(w)),
        "the premise: the agent terminal has focus"
    );
    tab_requests(&mut window.helm);
    test_support::press(window.cx, chord, false);
    let sent = tab_requests(&mut window.helm);
    assert_eq!(sent.len(), 1, "the press opens one tab");
    window
        .helm
        .reply(sent[0].0, 200, Some(json!({ "tab": { "id": "t1" } })));
    window.push_tabs(&["t1"]);
    test_support::press(window.cx, chord, true);
    test_support::press(window.cx, chord, true);
    test_support::release(window.cx, chord);
    assert_eq!(
        tab_requests(&mut window.helm),
        [],
        "the repeats open nothing"
    );
    test_support::press(window.cx, chord, false);
    test_support::release(window.cx, chord);
    assert_eq!(
        tab_requests(&mut window.helm).len(),
        1,
        "a fresh press opens another"
    );
}

/// While a card covers the terminals the strip is inert and takes no presses (R-WHJ9X: a terminal "keeps its last
/// screen and tab strip dimmed and inert beneath the card"), so its shortcuts must not act on it either: the new-tab
/// chord does nothing, and a Mac's Cmd+W, with no tab it could close, deletes as it does from the main terminal.
/// Specified: with t1 shown and the set made inert, as the unavailable card makes it, the new-tab chord sends nothing,
/// and the Mac's Delete shortcut asks the Delete question rather than "Close Terminal 1?".
#[gpui::test]
fn the_tab_shortcuts_leave_an_inert_strip_alone(cx: &mut TestAppContext) {
    use farhelm_input_mapping::Platform;
    let mut window = open(cx, snapshot(&["t1"]));
    click(window.cx, T1_TAB);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t1"),
        "the premise: t1 is shown"
    );
    let set = window.set();
    window
        .cx
        .update(|_, cx| set.update(cx, |set, cx| set.set_inert(true, cx)));
    settle(window.cx);
    assert!(
        window.cx.update(|_, cx| set.read(cx).is_inert()),
        "the premise: the set is inert"
    );
    tab_requests(&mut window.helm);
    keys(window.cx, crate::actions::NEW_TERMINAL_TAB_CHORD);
    assert_eq!(tab_requests(&mut window.helm), [], "no tab opened");
    let main = window.main.clone();
    window.cx.update(|w, cx| {
        main.update(cx, |main, cx| {
            main.delete_or_close_tab(Platform::Mac, w, cx)
        })
    });
    settle(window.cx);
    let asked = window.questions().0;
    assert!(
        asked
            .as_deref()
            .is_some_and(|title| title.starts_with("Delete")),
        "Cmd+W over an inert strip deletes: {asked:?}"
    );
}

/// Turn the helm-wide Skip session confirmations switch to `skips` in the store, inside the caller's update, so that a
/// press in the same update is handled before any frame draws the new value (as [`push_tabs_undrawn`] does for tabs).
fn push_skips_undrawn(skips: bool, cx: &mut gpui::App) {
    use farhelm_helm_client::collections::decode_changes;
    let store = crate::session::current_store(cx).expect("connected");
    let mut state = preferences(&["a"], None);
    let mut entry = state.entries.remove(0);
    entry.value["skip_session_confirmations"] = json!(skips);
    let changes = decode_changes(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: vec![entry],
        remove: Vec::new(),
    })
    .expect("a valid preferences row");
    store.update(cx, |store, cx| store.apply(&changes, cx));
}

/// R-DT3YT ("Its handlers carry the drawn ... skip preference") and R-CR7XB (a skipped close runs "with consent from
/// the state shown by that render"): whether a tab's close asks first is the frame's answer, not the store's at the
/// press. Reading it live let a switch turned on in another window make a press the user made expecting a question
/// close a shell, and everything it started, at once; or the reverse. The press and the change share one update, so
/// the press meets the new value while the frame on screen still shows the old one. Specified: with t1 shown on screen
/// and the switch off, in one update the switch turns on (the premise: the store says so) and the close chord is
/// handled: it asks "Close Terminal 1?" and sends nothing. Cancelled, and with the switch on and shown, in one update it
/// turns off and the chord is handled: it sends `DELETE /api/sessions/a/tabs/t1` and asks nothing.
#[gpui::test]
fn the_close_chord_asks_or_skips_as_the_frame_on_screen_drew_the_switch(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    click(window.cx, T1_TAB);
    test_support::show_next_frame(window.cx);
    assert_eq!(
        window.strip_on_screen(),
        Some(Some(("t1".to_owned(), true))),
        "the premise: t1 is on screen"
    );
    tab_requests(&mut window.helm);
    let set = window.set();
    let switched = window.cx.update(|w, cx| {
        push_skips_undrawn(true, cx);
        let switched = super::skips_questions(cx);
        TerminalSet::close_shown(&set, w, cx);
        switched
    });
    settle(window.cx);
    assert!(
        switched,
        "the premise: the store skips questions at the press"
    );
    assert_eq!(
        window.questions(),
        (Some("Close Terminal 1?".to_owned()), 1),
        "the frame on screen asked"
    );
    assert_eq!(tab_requests(&mut window.helm), [], "nothing sent");

    keys(window.cx, "escape");
    test_support::show_next_frame(window.cx);
    assert_eq!(window.questions().1, 0, "the premise: the question closed");
    assert_eq!(
        window.strip_on_screen(),
        Some(Some(("t1".to_owned(), true))),
        "the premise: t1 is on screen"
    );
    assert_eq!(
        window.shown_tab_skips(),
        Some(true),
        "the premise: the frame on screen drew the switch on"
    );
    let switched = window.cx.update(|w, cx| {
        push_skips_undrawn(false, cx);
        let switched = super::skips_questions(cx);
        TerminalSet::close_shown(&set, w, cx);
        switched
    });
    settle(window.cx);
    assert!(
        !switched,
        "the premise: the store asks questions at the press"
    );
    assert_eq!(window.questions().1, 0, "no question");
    let sent = tab_requests(&mut window.helm);
    assert_eq!(
        sent.iter()
            .map(|(_, _, path)| path.as_str())
            .collect::<Vec<_>>(),
        ["/api/sessions/a/tabs/t1"],
        "the frame on screen skipped the question"
    );
}

/// R-M0DN7 ("while a card covers every tab, ... the Mac's Cmd+W still deletes the session"), R-TS3VJ and R-2TZ5M: the
/// set goes inert as soon as the session pane learns the session is unavailable, a frame before the card that covers
/// the strip is on screen. A Mac's Cmd+W in that frame is aimed at the shell tab the user still sees, so it must not
/// fall through to deleting the whole session from under a card the user has not seen; and since that tab's session is
/// unavailable now, the close is refused rather than asked. Once the card's frame is on screen, Cmd+W deletes as the
/// card's rule says. Specified: with t1 shown on screen, in one update the set turns inert (the premise: it reports
/// inert) and the Mac's Cmd+W is handled: it asks nothing (neither "Close Terminal 1?" nor the Delete question) and
/// sends no tab request. Once the inert strip's frame is on screen (the premise: it shows t1 with its × disabled),
/// Cmd+W asks the Delete question.
#[gpui::test]
fn a_cmd_w_in_the_frame_before_the_card_shows_neither_closes_the_tab_nor_deletes(
    cx: &mut TestAppContext,
) {
    let mut window = open(cx, snapshot(&["t1"]));
    click(window.cx, T1_TAB);
    test_support::show_next_frame(window.cx);
    assert_eq!(
        window.strip_on_screen(),
        Some(Some(("t1".to_owned(), true))),
        "the premise: t1 is on screen"
    );
    tab_requests(&mut window.helm);
    let (set, main) = (window.set(), window.main.clone());
    let inert = window.cx.update(|w, cx| {
        set.update(cx, |set, cx| set.set_inert(true, cx));
        let inert = set.read(cx).is_inert();
        main.update(cx, |main, cx| {
            main.delete_or_close_tab(farhelm_input_mapping::Platform::Mac, w, cx)
        });
        inert
    });
    settle(window.cx);
    assert!(inert, "the premise: the set was inert at the press");
    assert_eq!(
        window.questions(),
        (None, 0),
        "refused: no tab question and no Delete question"
    );
    assert_eq!(tab_requests(&mut window.helm), [], "nothing sent");

    test_support::show_next_frame(window.cx);
    assert_eq!(
        window.strip_on_screen(),
        Some(Some(("t1".to_owned(), false))),
        "the premise: the inert strip is on screen"
    );
    press_mac_cmd_w(&mut window);
    let asked = window.questions().0;
    assert!(
        asked
            .as_deref()
            .is_some_and(|title| title.starts_with("Delete")),
        "once the inert strip shows, Cmd+W deletes: {asked:?}"
    );
}

// ---- A direct agent's main surface ---------------------------------------------------------------------------------

/// Every direct-agent stream the connection handed out, in order, with the attach each was for.
type OpenedAgents = Rc<
    RefCell<
        Vec<(
            farhelm_helm_client::fake::terminal::FakeDirectAgent,
            farhelm_helm_client::terminal::DirectAgentAttach,
        )>,
    >,
>;

/// A direct session, with the same harness on the row and in its stored launch.
fn direct_row(key: &'static str, tabs: &[&str]) -> KeyedEntry {
    let mut entry = row(key, tabs);
    entry.value["agent_kind"] = json!("antigravity-acp");
    entry.value["launch"]["selection"]["harness"] = json!("antigravity-acp");
    entry
}

/// [`snapshot`] with session a listed as an Antigravity (Farhelm) session, a directly integrated agent's.
fn direct_snapshot(tabs: &[&str]) -> Vec<CollectionState> {
    let mut state = snapshot(tabs);
    state[0].entries[0] = direct_row("a", tabs);
    state
}

/// The app connected with session a listed as an Antigravity (Farhelm) session with tabs `tabs`, its connection handing
/// out fake terminals and fake direct-agent streams (recorded in the list returned), and the main view open.
fn open_direct<'a>(cx: &'a mut TestAppContext, tabs: &[&str]) -> (Window<'a>, OpenedAgents) {
    open_direct_with(cx, direct_snapshot(tabs), None)
}

/// [`open_direct`] connected with `state` instead, for tests that need session a listed some other way first
/// or a transfer left pending.
fn open_direct_with(
    cx: &mut TestAppContext,
    state: Vec<CollectionState>,
    transfers: Option<Transfers>,
) -> (Window<'_>, OpenedAgents) {
    let (mut helm, connection) = started(cx);
    let terminals = serve_terminals(&connection, cx);
    let agents: OpenedAgents = Rc::default();
    let record = agents.clone();
    cx.update(|cx| {
        connection.update(cx, |connection, _| {
            connection.serve_direct_agents(move |attach| {
                let (agent, handle, events) =
                    farhelm_helm_client::fake::terminal::FakeDirectAgent::open(&attach);
                record.borrow_mut().push((agent, attach));
                (handle, events)
            });
            if let Some(transfers) = transfers {
                connection.serve_transfers(transfers);
            }
        })
    });
    helm.connect(state);
    cx.run_until_parked();
    let (main, cx) = test_support::open_view(cx, MainView::new);
    let pane = cx.update(|_, cx| main.read(cx).session_pane().clone());
    let window = Window {
        cx,
        helm,
        main,
        pane,
        opened: terminals,
    };
    (window, agents)
}

/// R-GB343: a directly integrated agent's session shows the direct-agent surface where a terminal session shows its
/// agent terminal, and its shell tabs stay ordinary terminals. The set decides from the agent's kind, and the surface
/// and the tabs must share the view's lease, or the helm would treat the surface and the tabs as viewers taking each
/// other over. Specified: with session a listed as an Antigravity (Farhelm) session with tab t1, the window opens one
/// direct-agent stream for session a and one terminal stream, for t1 only, both under one lease; the set's main surface
/// is the direct-agent view, which is drawn, and the strip still lists "Agent" and "Terminal 1". Its Agent tab carries
/// the `exp` chip inside the button (R-X7A0R), which leaves the tab's label, and so the strip's labels, as they were.
#[gpui::test]
fn a_direct_agents_main_surface_is_its_transcript_and_its_tabs_stay_terminals(
    cx: &mut TestAppContext,
) {
    let (mut window, agents) = open_direct(cx, &["t1"]);

    assert_eq!(window.tabs_attached(), [Some("t1".to_owned())]);
    {
        let agents = agents.borrow();
        assert_eq!(agents.len(), 1, "one direct-agent stream");
        assert_eq!(agents[0].1.session, "a");
        assert_eq!(
            agents[0].1.lease,
            window.opened.borrow()[0].1.lease,
            "the surface and the tab share the view's lease"
        );
    }
    let set = window.set();
    assert!(
        window
            .cx
            .update(|_, cx| set.read(cx).main().direct_agent().is_some()),
        "the main surface is the direct-agent view"
    );
    assert!(drawn(window.cx, crate::direct_agent::view::VIEW_ID));
    assert_eq!(window.strip_labels(), ["Agent", "Terminal 1"]);
    assert!(
        drawn(window.cx, super::AGENT_TAB_EXP_ID),
        "the experimental agent's tab carries the exp chip"
    );
}

/// A change of agent updates just the main surface. Exercise both a kind change and a
/// same-kind replacement while typing in a shell. A recreated shell would have to replay
/// again before it could accept the next key.
#[gpui::test]
fn replacing_an_agent_keeps_the_chosen_shell_live_and_focused(cx: &mut TestAppContext) {
    let (mut window, agents) = open_direct(cx, &["t1"]);
    attach_direct(&mut window, &agents, 0);
    let shell = window.stream_of(Some("t1"));
    window.go_live(shell, "shell");
    click(window.cx, T1_TAB);
    keys(window.cx, "x");
    assert!(window.typed_into(shell));
    let set = window.set();
    for (i, id) in ["second", "third"].into_iter().enumerate() {
        let mut entry = row("a", &["t1"]);
        entry.value["agent_instance"] = json!(id);
        window.push_row(entry.clone());
        assert_eq!(window.set(), set);
        assert_eq!(window.chosen().as_deref(), Some("t1"));
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Closed);
        assert_eq!(window.opened.borrow().len(), i + 2);
        assert_eq!(
            window.opened.borrow()[i + 1].1.agent_instance.as_deref(),
            Some(id)
        );
        assert_eq!(
            window.opened.borrow()[i + 1].1.lease,
            window.opened.borrow()[shell].1.lease
        );
        window.go_live(i + 1, id);
        window.push_row(entry);
        assert_eq!(window.opened.borrow().len(), i + 2, "same agent");
        keys(window.cx, "y");
        assert!(window.typed_into(shell));
    }
    assert_eq!(window.phase(1), FakePhase::Closed);
    click(window.cx, AGENT_TAB_ID);
    keys(window.cx, "z");
    assert!(window.typed_into(2));
}

/// Pending work keeps a whole set alive. A replacement while it is hidden must not unmount
/// its shell or let the previous conversation settle the new view's work.
#[gpui::test]
fn replacing_a_protected_chat_preserves_its_shell_attachment(cx: &mut TestAppContext) {
    let (mut window, agents, old) = sent_while_starting(cx);
    window.push_row(direct_row("a", &["t1"]));
    let shell = window.stream_of(Some("t1"));
    window.go_live(shell, "shell");
    click(window.cx, T1_TAB);
    click(window.cx, "session-row-b");
    settle(window.cx);
    assert!(still_holds(&mut window, &old));
    assert_eq!(window.phase(shell), FakePhase::Attached);
    let mut entry = direct_row("a", &["t1"]);
    entry.value["agent_instance"] = json!("second");
    window.push_row(entry);
    assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Closed);
    assert_eq!(
        agents.borrow()[1].1.agent_instance.as_deref(),
        Some("second")
    );
    assert_eq!(window.phase(shell), FakePhase::Attached);
    click(window.cx, "session-row-a");
    settle(window.cx);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    keys(window.cx, "x");
    assert!(window.typed_into(shell));
}

/// The Agent tab of an experimental agent's session explains its `exp` chip on hover (R-X7A0R), in words that hold for
/// every experimental agent: they once named the only one there was, which would have been wrong for the next (R-48XTJ).
/// Specified: with session a listed as a directly integrated agent's, the Agent tab's hover help says it shows the
/// session's agent view and that the view is experimental, and holds no agent's product name.
#[gpui::test]
fn an_experimental_agents_tab_help_names_no_agent(cx: &mut TestAppContext) {
    let (window, _agents) = open_direct(cx, &[]);
    assert!(
        drawn(window.cx, super::AGENT_TAB_EXP_ID),
        "the premise: the tab is marked experimental"
    );
    let at = test_support::center(window.cx, super::AGENT_TAB_ID);
    window.cx.simulate_mouse_move(at, None, Modifiers::none());
    test_support::advance(window.cx, crate::layers::HOVER_DELAY);
    let help = window
        .cx
        .update(|w, cx| crate::layers::shown_tooltip(w, cx))
        .map(|shown| shown.text.to_string())
        .expect("the Agent tab has hover help");
    assert_eq!(help, "Show the session's agent view (experimental)");
    for agent in farhelm_proto::LaunchHarness::ALL {
        let name = agent.display_name();
        assert!(!help.contains(name), "the help names {name}");
    }
}

/// R-VDCN9: GPUI's key events do not say whether an input method is composing, and the session shortcuts can reach the
/// main view before the shown surface sees their keys. A directly integrated agent's prompt editor is the shown surface
/// as much as a terminal is, so a Delete or Rename chord typed while its input method composes must not act: the keys
/// belong to the composition.
///
/// Specified: with session a's direct-agent surface live, chosen and its editor focused and composing `日本`, the
/// Rename, Delete and Keyboard shortcuts chords open nothing and send no Delete. Once the composition commits, the
/// Keyboard shortcuts chord opens the overview and the Rename chord opens Rename; on a Mac, the Delete chord then asks
/// its question. The Delete leg's after-commit control runs on a Mac only: Linux's Delete chord leaves a focused prompt
/// editor alone whether or not it composes (R-QZBPF), so there it cannot tell the composition check from that rule.
#[gpui::test]
fn session_shortcuts_ignore_a_composing_direct_agent_editor(cx: &mut TestAppContext) {
    let overview = if cfg!(target_os = "macos") {
        "cmd-/"
    } else {
        "ctrl-shift-/"
    };
    let (mut window, agents) = open_direct(cx, &[]);
    attach_direct(&mut window, &agents, 0);
    let set = window.set();
    let view = window.cx.update(|_, cx| {
        set.read(cx)
            .main()
            .direct_agent()
            .cloned()
            .expect("the premise: the main surface is the direct-agent view")
    });
    choose_direct(&mut window, &view);
    let editor = window.cx.update(|_, cx| {
        view.read(cx)
            .composer_state()
            .expect("the premise: the direct-agent surface drew its editor")
    });
    window.cx.update(|window, cx| {
        assert!(view.read(cx).is_live(), "the premise: the surface is live");
        assert!(
            editor.focus_handle(cx).is_focused(window),
            "the premise: the editor has focus"
        );
        editor.compose_for_test(Some("日本"), window, cx);
        assert!(editor.is_composing(window, cx), "the premise: composing");
    });
    window.helm.commands();
    keys(window.cx, crate::actions::RENAME_SESSION_CHORD);
    keys(window.cx, crate::actions::DELETE_SESSION_CHORD);
    keys(window.cx, overview);
    assert!(!test_support::any_open(window.cx), "nothing opened");
    assert!(
        window
            .helm
            .commands()
            .iter()
            .all(|cmd| cmd.method != farhelm_helm_client::Method::Delete),
        "no Delete went out"
    );
    window.cx.update(|window, cx| {
        assert!(
            editor.is_composing(window, cx),
            "the composition is still the user's"
        );
        editor.compose_for_test(None, window, cx);
    });
    keys(window.cx, overview);
    assert!(
        test_support::frame(window.cx)
            .iter()
            .any(|node| node.element_id.as_deref() == Some("keyboard-shortcuts")),
        "the same chord opens the overview after composition"
    );
    keys(window.cx, "escape");
    assert!(
        !test_support::any_open(window.cx),
        "the premise: Escape closed the overview"
    );
    choose_direct(&mut window, &view);
    keys(window.cx, crate::actions::RENAME_SESSION_CHORD);
    assert!(
        test_support::any_open(window.cx),
        "the Rename chord opens Rename after composition"
    );
    if cfg!(target_os = "macos") {
        keys(window.cx, "escape");
        assert!(
            !test_support::any_open(window.cx),
            "the premise: Escape closed Rename"
        );
        choose_direct(&mut window, &view);
        keys(window.cx, crate::actions::DELETE_SESSION_CHORD);
        assert!(
            test_support::any_open(window.cx),
            "the Delete chord asks its question after composition"
        );
    }
}

/// Why: a form's text field stands where the prompt editor was, and its keys belong to an input method that composes in
/// it just as much (R-DKAHM, R-M0DN7, R-VDCN9). A check that only knew the editor would switch tabs, or open Rename, in
/// the middle of a word.
///
/// Specified: with a form's text field focused and composing `日本`, the next-tab, Rename and Delete chords do nothing.
/// After the commit the Rename chord opens Rename, and the next-tab chord shows t1.
#[gpui::test]
fn shortcuts_ignore_a_composing_form(cx: &mut TestAppContext) {
    let (_, next) = tab_chords();
    let (mut window, agents) = open_direct(cx, &["t1"]);
    attach_direct(&mut window, &agents, 0);
    let shell = window.stream_of(Some("t1"));
    window.go_live(shell, "shell");
    let view = open_form(&mut window, &agents, asked_for_text("q1"));
    let field = window.cx.update(|_, cx| {
        view.read(cx)
            .question_input_state()
            .expect("the premise: the form drew its text field")
    });
    window.cx.update(|window, cx| {
        assert!(
            field.focus_handle(cx).is_focused(window),
            "the premise: the field has focus"
        );
        field.compose_for_test(Some("日本"), window, cx);
        assert!(field.is_composing(window, cx), "the premise: composing");
    });
    keys(window.cx, next);
    assert_eq!(window.chosen(), None, "the tab stays");
    for chord in [
        crate::actions::RENAME_SESSION_CHORD,
        crate::actions::DELETE_SESSION_CHORD,
    ] {
        keys(window.cx, chord);
        assert!(!test_support::any_open(window.cx), "{chord} opened nothing");
    }
    window.cx.update(|window, cx| {
        assert!(
            field.is_composing(window, cx),
            "the composition is still the user's"
        );
        field.compose_for_test(None, window, cx);
    });
    keys(window.cx, crate::actions::RENAME_SESSION_CHORD);
    assert!(
        test_support::any_open(window.cx),
        "the control: after the commit the chord works"
    );
    keys(window.cx, "escape");
    keys(window.cx, next);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
}

/// Why this matters: a table's Copy table button is drawn inside the transcript but comes before it in the Tab order, so
/// that the transcript stays one Shift+Tab from the prompt editor (R-7Q1B1). GPUI orders stops across the whole window.
/// A way of doing that which works for the surface alone can still send Tab from the editor to the other end of the
/// window here.
///
/// Specified: in a session's window, going back from the editor reaches the transcript, then a table's Copy table, then
/// whatever comes before the transcript when there is no table. Tab goes the same way back to the editor.
#[gpui::test]
fn a_reply_tables_controls_sit_before_the_transcript_in_the_windows_tab_order(
    cx: &mut TestAppContext,
) {
    use farhelm_proto::direct_agent::{DirectAgentOutput, NoticeKind};
    let (mut window, agents) = open_direct(cx, &["t1"]);
    attach_direct(&mut window, &agents, 0);
    let set = window.set();
    let view = window.cx.update(|_, cx| {
        set.read(cx)
            .main()
            .direct_agent()
            .cloned()
            .expect("the premise: the main surface is the direct-agent view")
    });
    let path = |window: &mut Window<'_>, chord: &str, steps: usize| -> Vec<String> {
        (0..steps)
            .map(|_| {
                keys(window.cx, chord);
                test_support::focused_id(window.cx).expect("a focused control")
            })
            .collect()
    };
    choose_direct(&mut window, &view);
    let editor = test_support::focused_id(window.cx).expect("the editor");
    let stop = crate::direct_agent::view::TRANSCRIPT_STOP_ID;
    let without = path(&mut window, "shift-tab", 2);
    assert_eq!(without[0], stop, "the premise");
    assert_ne!(without[1], editor, "the premise: something comes before it");

    choose_direct(&mut window, &view);
    agent_says(
        &mut window,
        &agents,
        0,
        vec![
            DirectAgentOutput::AssistantTextDelta {
                item_id: "reply".into(),
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                observed_at_ms: None,
                text: "| A | B |\n|---|---|\n| 1 | 2 |\n".into(),
            },
            DirectAgentOutput::Notice {
                kind: NoticeKind::Info,
                text: "after".into(),
            },
        ],
    );
    let back = path(&mut window, "shift-tab", 3);
    assert_eq!(back[0], stop);
    assert!(back[1].ends_with("-copy"), "{back:?}");
    assert_eq!(back[2], without[1]);
    assert_eq!(
        path(&mut window, "tab", 3),
        [back[1].clone(), stop.to_owned(), editor]
    );
}

/// Why this matters: a scroll in a waiting session tells the helm that the user is there, which holds back the alert to
/// their phone (R-8XZ82). A wide table takes sideways scrolls for itself, and must not keep them from being counted.
///
/// Specified: with a direct agent's session waiting, a sideways swipe over a table too wide for the pane pans the table
/// and sends one interaction signal.
#[gpui::test]
fn panning_a_reply_table_counts_as_attending_to_the_session(cx: &mut TestAppContext) {
    use crate::session_pane::interaction_tests::interactions;
    use farhelm_proto::direct_agent::{DirectAgentOutput, NoticeKind};
    let mut state = direct_snapshot(&[]);
    state[0].entries[0].value["blocked"] = json!(true);
    let (mut window, agents) = open_direct_with(cx, state, None);
    attach_direct(&mut window, &agents, 0);
    let line = |cell: &str| format!("|{}\n", format!(" {cell} |").repeat(40));
    let table = format!("{}{}{}", line("title"), line("---"), line("value"));
    agent_says(
        &mut window,
        &agents,
        0,
        vec![
            DirectAgentOutput::AssistantTextDelta {
                item_id: "reply".into(),
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                observed_at_ms: None,
                text: table,
            },
            DirectAgentOutput::Notice {
                kind: NoticeKind::Info,
                text: "after".into(),
            },
        ],
    );
    window
        .cx
        .update(|_, cx| crate::ticker::set_active_override(Some(true), cx));
    settle(window.cx);
    crate::session_list::tests::acknowledge_commands(&mut window.helm);
    let cell = |window: &mut Window<'_>| {
        test_support::frame(window.cx)
            .into_iter()
            .find(|node| node.label.as_deref() == Some("title: value"))
            .expect("the table's first cell")
            .bounds
    };
    let before = cell(&mut window);
    window.cx.simulate_event(gpui::ScrollEvent {
        position: before.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(-50.), gpui::px(0.))),
        ..Default::default()
    });
    settle(window.cx);
    assert_eq!(
        cell(&mut window).left(),
        before.left() - gpui::px(50.),
        "the premise: it panned"
    );
    assert_eq!(
        interactions(&mut window.helm),
        ["/api/sessions/a/attention"]
    );
}

/// R-VDCN9, R-DKAHM (with R-SSWX3): the session shortcuts and the tab chords wait out a composition only while it can
/// still be one. An input method's marked text left in a direct agent's prompt editor once held back Rename, Delete and
/// the tab chords for as long as the surface lived, after the user had tabbed away or an ended run had taken the editor
/// off the screen, where nothing could commit or cancel it. GPUI Kit now commits the marked text as typed when the
/// field loses focus, so nothing is left to hold a shortcut back, and the text the user composed is kept in the draft.
///
/// Specified: with session a's direct-agent surface live beside live tab t1, and its editor focused and composing
/// `日本`, the next-tab chord switches nothing. Shift+Tab, which moves focus to the transcript's stop, commits `日本` to
/// the draft, and the same chord shows t1. Back on the agent, with the editor focused and composing `語` after it, the
/// agent exits, which hides the editor and sends focus to the transcript's stop. That commits `語` too, and the next-tab
/// chord shows t1; back on the agent, the Rename chord opens Rename.
#[gpui::test]
fn leaving_or_hiding_a_composing_direct_agent_editor_commits_the_text_and_blocks_no_shortcut(
    cx: &mut TestAppContext,
) {
    let (previous, next) = tab_chords();
    let (mut window, agents) = open_direct(cx, &["t1"]);
    attach_direct(&mut window, &agents, 0);
    let shell = window.stream_of(Some("t1"));
    window.go_live(shell, "shell");
    let set = window.set();
    let view = window.cx.update(|_, cx| {
        set.read(cx)
            .main()
            .direct_agent()
            .cloned()
            .expect("the premise: the main surface is the direct-agent view")
    });
    choose_direct(&mut window, &view);
    let editor = window.cx.update(|_, cx| {
        view.read(cx)
            .composer_state()
            .expect("the premise: the direct-agent surface drew its editor")
    });
    window.cx.update(|window, cx| {
        assert!(
            editor.focus_handle(cx).is_focused(window),
            "the premise: the editor has focus"
        );
        editor.compose_for_test(Some("日本"), window, cx);
        assert!(editor.is_composing(window, cx), "the premise: composing");
    });
    keys(window.cx, next);
    assert_eq!(
        window.chosen(),
        None,
        "the premise: a focused composition holds the chord back"
    );
    let on_transcript_stop = |window: &mut Window<'_>| {
        test_support::focused_id(window.cx).as_deref()
            == Some(crate::direct_agent::view::TRANSCRIPT_STOP_ID)
    };
    let committed = |window: &mut Window<'_>| {
        window.cx.update(|_, cx| {
            assert!(!editor.holds_marked_text(cx), "the composition ended");
            editor.text(cx)
        })
    };

    keys(window.cx, "shift-tab");
    assert!(
        on_transcript_stop(&mut window),
        "the premise: Shift+Tab moved focus to the transcript's stop"
    );
    assert_eq!(
        committed(&mut window),
        "日本",
        "leaving the editor kept the composed text as typed"
    );
    keys(window.cx, next);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t1"),
        "an editor left mid-composition does not hold the chord back"
    );

    keys(window.cx, previous);
    assert_eq!(window.chosen(), None, "the premise: back on the agent");
    window.cx.update(|window, cx| {
        assert!(
            editor.focus_handle(cx).is_focused(window),
            "the premise: the editor has focus again"
        );
        editor.compose_for_test(Some("語"), window, cx);
        assert!(editor.is_composing(window, cx), "the premise: composing");
    });
    agent_says(
        &mut window,
        &agents,
        0,
        vec![farhelm_proto::direct_agent::DirectAgentOutput::Exited {
            code: Some(0),
            signal: None,
        }],
    );
    test_support::redraw(window.cx);
    assert!(
        window.cx.update(|_, cx| view.read(cx).closed().is_some()),
        "the premise: the run ended"
    );
    assert!(
        on_transcript_stop(&mut window),
        "the premise: focus left the hidden editor for the transcript's stop"
    );
    assert_eq!(
        committed(&mut window),
        "日本語",
        "hiding the editor kept the composed text as typed"
    );
    keys(window.cx, next);
    assert_eq!(
        window.chosen().as_deref(),
        Some("t1"),
        "an editor hidden mid-composition does not hold the chord back"
    );
    keys(window.cx, previous);
    assert_eq!(window.chosen(), None, "the premise: back on the agent");
    keys(window.cx, crate::actions::RENAME_SESSION_CHORD);
    assert!(
        test_support::any_open(window.cx),
        "nor does it hold back the Rename chord"
    );
}

/// Direct-agent stream `index` attaches, catches up on an empty transcript with no turn running, and goes live.
fn attach_direct(window: &mut Window<'_>, agents: &OpenedAgents, index: usize) {
    attach_direct_in(
        window,
        agents,
        index,
        farhelm_proto::direct_agent::DirectAgentPhase::Ready,
        FIRST_RUN,
    );
}

/// A history index may go away or name something else after replacement.
/// Hold one upload for it and one for the kept draft. Only the draft gets
/// its chip, even after the new chat takes over the very same queue.
#[gpui::test]
fn a_replaced_chat_keeps_only_the_current_drafts_uploads(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let (mut window, agents) = open_direct_with(cx, direct_snapshot(&[]), Some(handle));
    attach_direct(&mut window, &agents, 0);
    let set = window.set();
    let queue = window.cx.update(|_, cx| {
        let chat = set.read(cx).main().direct_agent().unwrap().read(cx);
        assert!(chat.is_live());
        chat.attachments().clone()
    });
    window.cx.update(|_, cx| {
        queue.update(cx, |queue, cx| {
            queue.attach(
                vec![
                    Offered::File(PathBuf::from("Cargo.toml")),
                    Offered::File(PathBuf::from("src/lib.rs")),
                ],
                cx,
            );
            queue.displace(0, 1);
            assert_eq!(queue.uploads_for(Some(0)), 1);
            assert_eq!(queue.draft_uploads(), 1);
        })
    });
    settle(window.cx);
    let history = one_upload(&mut transfers, "Cargo.toml");
    push_direct_a(&mut window, |row| row["agent_instance"] = json!("next"));
    attach_direct(&mut window, &agents, 1);
    window.cx.update(|_, cx| {
        queue.update(cx, |queue, _| {
            assert_eq!(queue.uploads_for(Some(0)), 0);
            queue.resume_uploads(0);
            assert_eq!(queue.draft_uploads(), 1);
        })
    });
    assert!(!history.abandoned());
    history.answer(Ok("/state/old".into()));
    settle(window.cx);
    one_upload(&mut transfers, "lib.rs").answer(Ok("/state/kept".into()));
    settle(window.cx);
    let set = window.set();
    window.cx.update(|_, cx| {
        let chat = set.read(cx).main().direct_agent().unwrap().read(cx);
        assert!(chat.is_live());
        assert_eq!(chat.chips(), ["/state/kept"]);
        assert_eq!(
            chat.attachment_lines(cx),
            ["Cargo.toml uploaded to /state/old — path not inserted because the agent changed"]
        );
    });
}

/// A chat keeps its draft when its agent changes. That shouldn't give a
/// clipboard read or a Send for the old agent permission to edit the draft.
/// The recording waits with its host path and the new editor explains the paste.
#[gpui::test]
fn a_replaced_chat_leaves_the_recording_and_paste_out_of_the_draft(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let (mut window, agents) = open_direct_with(cx, direct_snapshot(&[]), Some(handle));
    attach_direct(&mut window, &agents, 0);
    let set = window.set();
    let view = window
        .cx
        .update(|_, cx| set.read(cx).main().direct_agent().unwrap().clone());
    choose_direct(&mut window, &view);
    keys(window.cx, "a b");
    let id = window.cx.update(|window, cx| {
        let (id, _) = recordings::six_seconds("a", "Listen.", cx);
        view.update(cx, |chat, cx| {
            assert_eq!(chat.draft(cx).as_deref(), Some("ab"));
            assert!(chat.voice_focused(window, cx));
            chat.voice_ready(window, cx).unwrap();
            chat.voice_attach(id, None, cx);
        });
        id
    });
    settle(window.cx);
    let voice = one_upload(&mut transfers, "voice-1.wav");
    window
        .cx
        .simulate_foreign_clipboard(gpui::ClipboardItem::new_string("late".into()));
    window.cx.dispatch_action(crate::actions::Paste);
    settle(window.cx);
    assert!(window.cx.update(|_, cx| view.read(cx).paste_waits()));
    drop(view);
    push_direct_a(&mut window, |row| row["agent_instance"] = json!("next"));
    attach_direct(&mut window, &agents, 1);
    assert_eq!(window.cx.answer_clipboard_reads(), 1);
    assert!(!voice.abandoned());
    voice.answer(Ok("/state/voice.wav".into()));
    settle(window.cx);
    let set = window.set();
    window.cx.update(|_, cx| {
        let chat = set.read(cx).main().direct_agent().unwrap().read(cx);
        assert!(chat.is_live());
        assert_eq!(chat.draft(cx).as_deref(), Some("ab"));
        assert!(chat.chips().is_empty());
        assert_eq!(
            chat.attachment_lines(cx),
            ["The agent changed before your paste finished. The text wasn't added."]
        );
        assert_eq!(
            recordings::stopped(id, cx),
            Some(Stopped::NotSent(Undelivered::AgentEnded))
        );
        assert_eq!(
            recordings::host_path(id, cx).as_deref(),
            Some("/state/voice.wav")
        );
    });
    assert!(sent_inputs(&agents, 1).is_empty());
}

/// The run every attach names unless a test replaces the run on purpose, so a second attach with it is a reconnect to
/// the same run (R-6A50T).
const FIRST_RUN: [u8; 16] = [1; 16];

/// [`attach_direct`] with the agent in `phase` and the snapshot naming `run`, for the tests that need an agent still
/// starting or a replacement run. Also serves a stream coming back from a dropped link, since the fake attaches from
/// `Reconnecting` as from `Attaching`.
fn attach_direct_in(
    window: &mut Window<'_>,
    agents: &OpenedAgents,
    index: usize,
    phase: farhelm_proto::direct_agent::DirectAgentPhase,
    run: [u8; 16],
) {
    attach_direct_holding(window, agents, index, phase, run, Vec::new());
}

/// [`attach_direct_in`] with the supervisor holding `held` in its prompt queue, oldest first ([`queue`] builds it):
/// what a snapshot shows of prompts the host queued, for the tests of a prompt the host already holds or one the user
/// takes back.
fn attach_direct_holding(
    window: &mut Window<'_>,
    agents: &OpenedAgents,
    index: usize,
    phase: farhelm_proto::direct_agent::DirectAgentPhase,
    run: [u8; 16],
    held: Vec<farhelm_proto::direct_agent::QueuedPrompt>,
) {
    {
        let mut agents = agents.borrow_mut();
        let agent = &mut agents[index].0;
        agent.attach();
        crate::direct_agent::tests::deliver(
            agent,
            farhelm_proto::direct_agent::DirectAgentOutput::Snapshot(Box::new(
                farhelm_proto::direct_agent::DirectAgentSnapshot {
                    conversation: 0,
                    unexpected_reset: false,
                    phase,
                    run: farhelm_proto::FailedRun::Id(run),
                    meta: farhelm_proto::direct_agent::SessionMeta::default(),
                    plan: Vec::new(),
                    turn: None,
                    pending_permissions: Vec::new(),
                    pending_questions: Vec::new(),
                    subagents: Default::default(),
                    unread_prompts: Vec::new(),
                    queued_prompts: held,
                    pending: None,
                    transcript: Vec::new(),
                    earlier_omitted: false,
                },
            )),
        );
        agent.replay_complete();
    }
    settle(window.cx);
    test_support::redraw(window.cx);
}

/// Reattach the first agent after enough other prompts that the host can't say
/// whether it saw our send. Its note should keep the parked view around.
fn attach_after_eviction(window: &mut Window<'_>, agents: &OpenedAgents, run: [u8; 16]) {
    use farhelm_proto::direct_agent::DirectAgentOutput as Event;
    let Event::Snapshot(mut snapshot) =
        crate::direct_agent::tests::snapshot(Vec::new(), None, Vec::new())
    else {
        unreachable!()
    };
    snapshot.run = farhelm_proto::FailedRun::Id(run);
    {
        let mut agents = agents.borrow_mut();
        let agent = &mut agents[0].0;
        agent.attach();
        crate::direct_agent::tests::deliver_after_eviction(agent, Event::Snapshot(snapshot));
        agent.replay_complete();
    }
    settle(window.cx);
    test_support::redraw(window.cx);
}

/// The prompts `texts` as the supervisor lists them in a snapshot or a queue update, ids counting up from `first`.
fn queue(texts: &[&str], first: u64) -> Vec<farhelm_proto::direct_agent::QueuedPrompt> {
    texts
        .iter()
        .zip(first..)
        .map(|(text, id)| farhelm_proto::direct_agent::QueuedPrompt {
            wait: None,
            synthetic: false,
            checkpoint_bytes: farhelm_proto::direct_agent::queued_prompt_bytes(
                text,
                &[],
                &[],
                Some(&id.to_string()),
            ),
            text: (*text).into(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: id.to_string(),
        })
        .collect()
}

/// The user chooses the direct-agent surface `view`: the focus coordinator focuses its handle, which hands focus to
/// its editor, as a click on the session's Agent tab does.
fn choose_direct(window: &mut Window<'_>, view: &Entity<crate::direct_agent::DirectAgentView>) {
    let handle = window
        .cx
        .update(|_, cx| view.read(cx).focus_handle().clone());
    window.cx.update(|window, cx| {
        let chosen = Mark::take(cx);
        crate::focus::choose_terminal(&handle, &chosen, window, cx);
    });
    settle(window.cx);
}

// ---- A direct agent's submitted work across a session switch -------------------------------------------------------

/// The input direct-agent stream `index` carried to the helm since the last call, in order. Input the stream dropped
/// for want of an attachment is not input the helm got, so only delivered input counts.
fn sent_inputs(
    agents: &OpenedAgents,
    index: usize,
) -> Vec<farhelm_proto::direct_agent::DirectAgentInput> {
    use farhelm_helm_client::fake::terminal::FakeStreamRequest;
    agents.borrow_mut()[index]
        .0
        .received()
        .into_iter()
        .filter_map(|request| match request {
            FakeStreamRequest::Input {
                input,
                delivered: true,
            } => Some(input),
            _ => None,
        })
        .collect()
}

/// The texts of the prompts direct-agent stream `index` carried to the helm since the last call, in order
/// ([`sent_inputs`]; other input is dropped unread).
fn sent_prompts(agents: &OpenedAgents, index: usize) -> Vec<String> {
    use farhelm_proto::direct_agent::DirectAgentInput;
    sent_inputs(agents, index)
        .into_iter()
        .filter_map(|input| match input {
            DirectAgentInput::SendPrompt { text, .. } => Some(text),
            _ => None,
        })
        .collect()
}

/// Direct-agent stream `index` delivers `outputs` as the supervisor would, live.
fn agent_says(
    window: &mut Window<'_>,
    agents: &OpenedAgents,
    index: usize,
    outputs: Vec<farhelm_proto::direct_agent::DirectAgentOutput>,
) {
    {
        let mut agents = agents.borrow_mut();
        for output in outputs {
            crate::direct_agent::tests::deliver(&mut agents[index].0, output);
        }
    }
    settle(window.cx);
}

/// [`agent_says`] with answers to what the surface `view` sent: each prompt in them with the text of one of its prompts
/// on their way carries that prompt's ID. No strong handle outlives the lookup, so the pane can still let the surface
/// go.
fn agent_answers(
    window: &mut Window<'_>,
    agents: &OpenedAgents,
    index: usize,
    view: &WeakEntity<crate::direct_agent::DirectAgentView>,
    outputs: Vec<farhelm_proto::direct_agent::DirectAgentOutput>,
) {
    let outputs = {
        let view = view.upgrade().expect("the surface is still held");
        window.cx.update(|_, cx| {
            let view = view.read(cx);
            outputs
                .into_iter()
                .map(|output| crate::direct_agent::tests::answering(view, output))
                .collect()
        })
    };
    agent_says(window, agents, index, outputs);
}

/// A form with one required text field.
fn asked_for_text(request_id: &str) -> farhelm_proto::direct_agent::QuestionRequest {
    use farhelm_proto::direct_agent::{QuestionField, QuestionFieldKind, QuestionRequest};
    QuestionRequest {
        blocking: true,
        submit_only: false,
        consequential: false,
        request_id: request_id.into(),
        message: "What should the branch be called?".into(),
        title: None,
        description: None,
        fields: vec![QuestionField {
            id: "f1".into(),
            title: "Name".into(),
            description: None,
            required: true,
            kind: QuestionFieldKind::Text {
                min_length: None,
                max_length: None,
                format: None,
                default: None,
            },
        }],
        tool_call: None,
        requested_at_ms: None,
    }
}

/// Have session a's live agent ask `form` in a running turn, with its prompt editor focused and left alone for long
/// enough that the form opens by itself, and move into the form's text field. Returns the surface.
fn open_form(
    window: &mut Window<'_>,
    agents: &OpenedAgents,
    form: farhelm_proto::direct_agent::QuestionRequest,
) -> Entity<crate::direct_agent::DirectAgentView> {
    use crate::direct_agent::view::{ASK_GUARD, question_dock::IDLE_AFTER};
    use farhelm_proto::direct_agent::DirectAgentOutput;
    let set = window.set();
    let view = window.cx.update(|_, cx| {
        set.read(cx)
            .main()
            .direct_agent()
            .cloned()
            .expect("the premise: the main surface is the direct-agent view")
    });
    choose_direct(window, &view);
    agent_says(
        window,
        agents,
        0,
        vec![DirectAgentOutput::TurnStarted {
            turn: 1,
            started_at_ms: 0,
        }],
    );
    test_support::show_next_frame(window.cx);
    test_support::advance(window.cx, IDLE_AFTER);
    agent_says(
        window,
        agents,
        0,
        vec![DirectAgentOutput::QuestionRequested(form)],
    );
    test_support::show_next_frame(window.cx);
    test_support::advance(window.cx, ASK_GUARD);
    keys(window.cx, "tab");
    assert!(
        window.cx.update(|window, cx| view
            .read(cx)
            .question_input_state()
            .is_some_and(|field| field.focus_handle(cx).is_focused(window))),
        "the premise: the form opened and its text field has focus"
    );
    view
}

/// The agent moving to ready, live.
fn ready() -> farhelm_proto::direct_agent::DirectAgentOutput {
    farhelm_proto::direct_agent::DirectAgentOutput::PhaseChanged {
        phase: farhelm_proto::direct_agent::DirectAgentPhase::Ready,
    }
}

/// The supervisor's live queue update listing `texts`, ids counting up from `first`, with `retracted` naming the prompt
/// a viewer took back, if one did.
fn queue_updated(
    texts: &[&str],
    first: u64,
    retracted: Option<u64>,
) -> farhelm_proto::direct_agent::DirectAgentOutput {
    farhelm_proto::direct_agent::DirectAgentOutput::QueueUpdated {
        prompts: queue(texts, first),
        retracted: retracted.map(|id| id.to_string()),
    }
}

/// The supervisor relaying `text` as it sends it to the agent, with its turn's start right after (R-6A50T).
fn echo(text: &str) -> Vec<farhelm_proto::direct_agent::DirectAgentOutput> {
    use farhelm_proto::direct_agent::DirectAgentOutput;
    vec![
        DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: text.to_owned(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: None,
        },
        DirectAgentOutput::TurnStarted {
            turn: 1,
            started_at_ms: 0,
        },
    ]
}

/// Session a's direct-agent surface, open and live with the agent still starting, and a prompt typed into it and
/// submitted. It goes to the host at once (R-ATSYP), and the surface keeps it as on its way until the supervisor's
/// answer settles it (R-A70GF): the moment a session switch must not drop the surface, or a cut-off prompt would never
/// be settled or named.
///
/// The surface comes back as a weak handle on purpose. The pane's release of a settled surface is what closes its
/// stream, and a strong handle held by the test would keep the surface, and so the stream, alive whatever the pane
/// did: the "stays attached" checks would pass for the wrong reason and the "lets it go" checks could never pass.
fn sent_while_starting(
    cx: &mut TestAppContext,
) -> (
    Window<'_>,
    OpenedAgents,
    WeakEntity<crate::direct_agent::DirectAgentView>,
) {
    sent_while_starting_beside(cx, &[])
}

/// [`sent_while_starting`] in a session that also has the shell tabs `tabs`; the agent's surface is the one shown.
fn sent_while_starting_beside<'a>(
    cx: &'a mut TestAppContext,
    tabs: &[&str],
) -> (
    Window<'a>,
    OpenedAgents,
    WeakEntity<crate::direct_agent::DirectAgentView>,
) {
    sent_while_starting_with(cx, tabs, None)
}

/// As [`sent_while_starting_beside`], with optional fake transfers to distinguish parking a chat from releasing it.
fn sent_while_starting_with<'a>(
    cx: &'a mut TestAppContext,
    tabs: &[&str],
    transfers: Option<Transfers>,
) -> (
    Window<'a>,
    OpenedAgents,
    WeakEntity<crate::direct_agent::DirectAgentView>,
) {
    let (mut window, agents) = open_direct_with(cx, direct_snapshot(tabs), transfers);
    attach_direct_in(
        &mut window,
        &agents,
        0,
        farhelm_proto::direct_agent::DirectAgentPhase::Starting,
        FIRST_RUN,
    );
    let set = window.set();
    let view = window.cx.update(|_, cx| {
        let view = set.read(cx).main().direct_agent().expect("direct agent");
        assert!(view.read(cx).is_live(), "the premise: the surface is live");
        view.clone()
    });
    choose_direct(&mut window, &view);
    keys(window.cx, "f i r s t enter");
    assert_eq!(
        sent_prompts(&agents, 0),
        ["first"],
        "the premise: the prompt goes to the host at once"
    );
    assert!(
        window
            .cx
            .update(|_, cx| view.read(cx).holds_submitted_work()),
        "the premise: the surface keeps it as on its way"
    );
    (window, agents, view.downgrade())
}

/// Whether the surface `view` still holds submitted work, read through the test's weak handle; panics if the pane
/// let the surface go, which every caller treats as a broken premise.
fn still_holds(
    window: &mut Window<'_>,
    view: &WeakEntity<crate::direct_agent::DirectAgentView>,
) -> bool {
    let view = view
        .upgrade()
        .expect("the surface is still held by the pane");
    window
        .cx
        .update(|_, cx| view.read(cx).holds_submitted_work())
}

/// List five more conversations and open each of them once.
fn visit_five(window: &mut Window<'_>, agents: &OpenedAgents) {
    let others = ["c", "d", "e", "f", "g"];
    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["a", "b", "c", "d", "e", "f", "g"], 7, false),
        upsert: others.map(|key| direct_row(key, &[])).into(),
        remove: Vec::new(),
    });
    settle(window.cx);
    for key in others {
        window
            .cx
            .update(|_, cx| crate::session_list::selection::choose(key, cx));
        settle(window.cx);
        assert_eq!(agents.borrow().last().unwrap().1.session, key);
    }
}

/// Leave protected a outside the five recent conversations, with terminal b open. A simple switch to b would keep
/// even an idle a attached, masking a failure to protect work that only a's stream can settle.
fn visit_five_then_b(window: &mut Window<'_>, agents: &OpenedAgents) {
    let original = window.set().downgrade();
    visit_five(window, agents);
    click(window.cx, "session-row-b");
    settle(window.cx);
    assert_eq!(agents.borrow().len(), 6, "one stream per conversation");
    assert!(
        original.upgrade().is_some(),
        "protection keeps the whole set"
    );
    assert_eq!(
        window
            .cx
            .update(|_, cx| crate::local_state::selected(cx))
            .as_deref(),
        Some("b")
    );
}

/// A quick-switcher pick can open a chat before the list supplies its row. After eviction there's no old
/// view to reuse. Opening a placeholder terminal then would interrupt the chat's upload (R-DYVZK).
/// The request must survive both the pick and the late row, and its answer must make one chip.
#[gpui::test]
fn a_filtered_out_chat_keeps_its_upload_on_return_before_its_row(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let (mut window, agents) = open_direct_with(cx, direct_snapshot(&[]), Some(handle));
    attach_direct(&mut window, &agents, 0);
    let original = {
        let set = window.set();
        window.cx.update(|_, cx| {
            let chat = set.read(cx).main().direct_agent().unwrap().clone();
            assert!(chat.read(cx).is_live());
            chat.read(cx).attachments().clone().update(cx, |queue, cx| {
                queue.attach(vec![Offered::File(PathBuf::from("Cargo.toml"))], cx);
            });
            chat.downgrade()
        })
    };
    settle(window.cx);
    let upload = one_upload(&mut transfers, "Cargo.toml");
    visit_five(&mut window, &agents);
    assert!(original.upgrade().is_none(), "the old chat has gone");

    answer_everything(&mut window.helm);
    settle(window.cx);
    click(window.cx, "session-status-Running");
    let (query, body) = one_query(&mut window.helm);
    assert_eq!(body, json!({"status":"running","selected":"g"}));
    let order = ["b", "c", "d", "e", "f", "g"];
    window
        .helm
        .push(change(filtered(&order, 7, 6), &[], &["a"]));
    window.helm.reply(query.id, 204, None);
    settle(window.cx);
    let store = window
        .cx
        .update(|_, cx| crate::session::current_store(cx).unwrap());
    let listed = |cx: &gpui::App| {
        store
            .read(cx)
            .collections()
            .get::<farhelm_proto::ui_channel::SessionRow>("a")
            .is_some()
    };
    assert!(!window.cx.update(|_, cx| listed(cx)));
    assert!(!upload.abandoned());

    // Leave the query naming a unanswered until the pane has had to choose its main surface.
    window
        .cx
        .update(|_, cx| crate::session_list::selection::choose("a", cx));
    settle(window.cx);
    assert_eq!(selected(window.cx).as_deref(), Some("a"));
    assert!(!upload.abandoned());
    assert_eq!(agents.borrow().last().unwrap().1.session, "a");
    let index = agents.borrow().len() - 1;
    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: filtered(&order, 7, 6),
        upsert: vec![direct_row("a", &[])],
        remove: Vec::new(),
    });
    answer_everything(&mut window.helm);
    settle(window.cx);
    assert!(window.cx.update(|_, cx| listed(cx)));
    assert!(!upload.abandoned());
    attach_direct(&mut window, &agents, index);
    upload.answer(Ok("/srv/up/file".into()));
    settle(window.cx);
    let set = window.set();
    window.cx.update(|_, cx| {
        let chat = set.read(cx).main().direct_agent().unwrap().read(cx);
        assert_eq!(chat.chips(), ["/srv/up/file"]);
        assert!(chat.attachment_lines(cx).is_empty());
    });
    assert!(notice_texts(&mut window).is_empty());
}

/// Outside the five recent conversations the prompt keeps the chat alive, the copy doesn't. The copy runs until the
/// prompt settles and is then cancelled exactly once, even though the user left this session earlier (R-CZFGC).
#[gpui::test]
fn a_parked_chat_cancels_its_copy_when_the_prompt_settles(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let (mut window, agents, view) = sent_while_starting_with(cx, &[], Some(handle));
    let read = pending_copy(&mut window, &mut transfers);
    visit_five_then_b(&mut window, &agents);
    assert!(still_holds(&mut window, &view));
    assert!(!read.abandoned());
    assert!(notice_texts(&mut window).is_empty());
    // The weak handle stops upgrading when the last strong handle goes. GPUI runs the release callbacks when it
    // flushes effects, and dropping the copy task there queues the disposal of its future on the executor.
    let released = Rc::new(std::cell::Cell::new(false));
    let seen = released.clone();
    let _watch = window
        .cx
        .update(|_, cx| cx.observe_release(&view.upgrade().unwrap(), move |_, _| seen.set(true)));
    agent_answers(
        &mut window,
        &agents,
        0,
        &view,
        vec![queue_updated(&["first"], 1, None)],
    );
    assert!(view.upgrade().is_none());
    window.cx.update(|_, _| {});
    assert!(released.get(), "the chat's release callbacks ran");
    settle(window.cx);
    assert_copy_cancelled(&mut window, read);
}

/// Being recent is enough to keep a chat's copy going, with nothing submitted to protect it. Only losing its place
/// among the five drops the chat, and that cancels the copy with its notice (R-CZFGC, R-NY7J3).
#[gpui::test]
fn a_recent_chat_keeps_its_copy_until_it_leaves_the_five(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let (mut window, agents, view) = sent_while_starting_with(cx, &[], Some(handle));
    let read = pending_copy(&mut window, &mut transfers);
    agent_answers(
        &mut window,
        &agents,
        0,
        &view,
        vec![queue_updated(&["first"], 1, None)],
    );
    let protected = window.cx.update(|_, cx| {
        let view = view.upgrade().unwrap();
        view.read(cx).parks_on_switch()
    });
    assert!(!protected, "only the recent visit can keep this chat");

    click(window.cx, "session-row-b");
    settle(window.cx);
    assert!(view.upgrade().is_some(), "the chat is still recent");
    assert!(!read.abandoned());
    assert!(notice_texts(&mut window).is_empty());

    visit_five(&mut window, &agents);
    assert!(view.upgrade().is_none(), "five later visits drop the chat");
    assert_copy_cancelled(&mut window, read);
}

/// Only a's attachment can settle the prompt. Even outside the five, it stays until the host
/// reports the prompt queued and saved, then closes while b is still open. Nothing is sent again.
#[gpui::test]
fn a_prompt_on_its_way_settles_while_another_session_is_open(cx: &mut TestAppContext) {
    let (mut window, agents, view) = sent_while_starting(cx);

    visit_five_then_b(&mut window, &agents);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "a's stream stays attached while its prompt is on its way"
    );

    agent_answers(
        &mut window,
        &agents,
        0,
        &view,
        vec![queue_updated(&["first"], 1, None)],
    );
    assert_eq!(
        window
            .cx
            .update(|_, cx| crate::local_state::selected(cx))
            .as_deref(),
        Some("b"),
        "settled while b is open"
    );
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Closed,
        "settled work lets the stream go"
    );
    assert_eq!(
        sent_prompts(&agents, 0),
        Vec::<String>::new(),
        "never resent"
    );
}

/// Why: an answer to a form is submitted work like a prompt (R-CZFGC). Dropped with its surface, nothing would tell the
/// user whether the agent got it, and what they wrote would be gone if it did not.
///
/// With an answer on its way, five later visits leave a's stream attached. The form's settlement closes it
/// while b is open, and nothing is sent again.
#[gpui::test]
fn an_answer_on_its_way_settles_while_another_session_is_open(cx: &mut TestAppContext) {
    use farhelm_proto::direct_agent::{
        AnsweredField, DirectAgentInput, DirectAgentOutput, QuestionOutcome, QuestionValue,
    };
    let (mut window, agents) = open_direct(cx, &[]);
    attach_direct(&mut window, &agents, 0);
    let form = asked_for_text("q1");
    let view = open_form(&mut window, &agents, form.clone()).downgrade();
    sent_inputs(&agents, 0);
    window.cx.simulate_keystrokes("a b enter");
    settle(window.cx);
    let sent = sent_inputs(&agents, 0);
    assert!(
        matches!(&sent[..], [DirectAgentInput::RespondQuestion { request_id, .. }] if request_id == "q1"),
        "{sent:?}"
    );

    visit_five_then_b(&mut window, &agents);
    assert!(still_holds(&mut window, &view));
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "a's stream stays attached while the answer is on its way"
    );
    agent_says(
        &mut window,
        &agents,
        0,
        vec![DirectAgentOutput::QuestionResolved {
            request_id: "q1".into(),
            message: form.message.clone(),
            outcome: QuestionOutcome::Answered {
                title: None,
                description: None,
                fields: vec![AnsweredField {
                    field: form.fields[0].clone(),
                    value: Some(QuestionValue::Text { text: "ab".into() }),
                }],
            },
            tool_call: None,
            resolved_at_ms: None,
        }],
    );
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Closed,
        "a settled answer lets the stream go"
    );
    assert_eq!(sent_inputs(&agents, 0), [], "never resent");
}

/// Why: a kept recording's window notice opens its session to show the bar, which is only on the main tab (R-3J7J9). A set
/// built anew follows the remembered tab, but a parked one comes back with its own choice.
///
/// Spec: with a prompt on its way that keeps a's surface parked, leave a on shell tab t1. A return as usual shows t1
/// again. After [`forget_shown`], a returns on its main tab, with the same surface, and typing goes to
/// its prompt.
#[gpui::test]
fn a_parked_set_returns_on_the_main_tab_once_its_choice_is_forgotten(cx: &mut TestAppContext) {
    let (mut window, _agents, view) = sent_while_starting(cx);
    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["a", "b"], 2, false),
        upsert: vec![direct_snapshot(&["t1"])[0].entries[0].clone()],
        remove: Vec::new(),
    });
    settle(window.cx);
    click(window.cx, T1_TAB);
    settle(window.cx);
    for forget in [false, true] {
        click(window.cx, "session-row-b");
        settle(window.cx);
        assert!(still_holds(&mut window, &view), "the premise: a is parked");
        if forget {
            window.cx.update(|_, cx| super::forget_shown("a", cx));
        }
        click(window.cx, "session-row-a");
        settle(window.cx);
        let set = window.set();
        let main = window.cx.update(|_, cx| set.read(cx).shows_main());
        assert_eq!(main, forget);
    }
    let view = view.upgrade().expect("the same surface came back");
    keys(window.cx, "n e x t");
    let draft = window.cx.update(|_, cx| view.read(cx).draft(cx));
    assert_eq!(draft.as_deref(), Some("next"));
}

/// Why: a parked surface stays attached with its waiting request, so nothing about the request changes while the user
/// looks at another session. Its guard used to run out there, and an Enter on return could approve a request before the
/// bar was back on screen (R-N40W8, R-K1HWE).
///
/// Spec: a request waits on a past the guard, beside a prompt on its way that keeps a's surface parked. After a switch to
/// b and back, Alt+1 answers nothing before the returned frame is shown, nor within the guard after it, and then answers
/// with the first option.
#[gpui::test]
fn a_parked_surfaces_waiting_request_gets_a_new_guard_on_return(cx: &mut TestAppContext) {
    check_return_guard(cx, true);
}

/// With only the recent visit keeping the conversation open, a new tab strip must not inherit
/// permission to answer a request from its previous presentation.
#[gpui::test]
fn a_recent_conversations_waiting_request_gets_a_new_guard_on_return(cx: &mut TestAppContext) {
    check_return_guard(cx, false);
}

/// Leave the same request pending across a switch, varying only whether the host has already
/// saved the prompt. Both paths must wait for a new presentation and the full guard after it.
fn check_return_guard(cx: &mut TestAppContext, protected: bool) {
    use crate::direct_agent::{tests::three_way_ask, view::ASK_GUARD};
    use farhelm_proto::direct_agent::{DirectAgentInput, DirectAgentOutput};

    let (mut window, agents, view) = sent_while_starting(cx);
    if !protected {
        agent_answers(
            &mut window,
            &agents,
            0,
            &view,
            vec![queue_updated(&["first"], 1, None)],
        );
    }
    let request = DirectAgentOutput::PermissionRequested(three_way_ask("r1", None));
    agent_says(&mut window, &agents, 0, vec![request]);
    test_support::show_next_frame(window.cx);
    let drawn = view.upgrade().expect("a's surface is open");
    assert!(
        window
            .cx
            .update(|_, cx| drawn.read(cx).rendered_request().is_some()),
        "the premise: the request is drawn before the switch"
    );
    drop(drawn);
    test_support::advance(window.cx, ASK_GUARD);

    let original = window.set().downgrade();
    click(window.cx, "session-row-b");
    settle(window.cx);
    assert_eq!(still_holds(&mut window, &view), protected);
    assert_eq!(original.upgrade().is_some(), protected);
    test_support::advance(window.cx, ASK_GUARD * 2);
    click(window.cx, "session-row-a");
    settle(window.cx);
    let answer = |window: &mut Window<'_>| {
        window.cx.simulate_keystrokes("alt-1");
        settle(window.cx);
        sent_inputs(&agents, 0)
    };
    assert_eq!(answer(&mut window), [], "drawn again but not shown yet");
    test_support::show_next_frame(window.cx);
    assert_eq!(answer(&mut window), [], "shown only now");
    test_support::advance(window.cx, ASK_GUARD);
    assert_eq!(
        answer(&mut window),
        [DirectAgentInput::RespondPermission {
            request_id: "r1".into(),
            option_id: "o-once".into(),
        }]
    );
}

/// Why: whether a session's surface is parked or built anew on a switch is Farhelm's own business, so a waiting form has
/// to behave the same either way (R-YC4WY). A review found that a parked surface remembered having left the form a strip,
/// and the form never opened for a user who came back to it with an empty editor.
///
/// Spec: with a prompt on its way that keeps a's surface parked, a form that a draft held back opens in the first frame
/// after the draft is gone and the user has been to b and back.
#[gpui::test]
fn a_parked_surface_decides_again_whether_its_form_opens(cx: &mut TestAppContext) {
    assert!(form_is_open_after_parking(true, cx));
}

/// Why: deciding again on return must not undo what the user decided. Someone who put the form away to look something up
/// in another session would find it over their editor again (R-YC4WY).
///
/// Spec: as above, but the form opened by itself and was put away with Escape. It is still a strip on return.
#[gpui::test]
fn a_form_put_away_before_parking_stays_put_away(cx: &mut TestAppContext) {
    assert!(!form_is_open_after_parking(false, cx));
}

/// Why: a form the user took up with a click wasn't recorded as taken up. Coming back then judged again whether it opens,
/// and with a prompt waiting to be put back in the editor it closed, still holding the keys: no form, no editor, and an
/// Answer button that did nothing (R-YC4WY, R-40VYY).
///
/// Spec: a form opened by itself and the user clicked into it. The host refused an earlier prompt meanwhile, which waits
/// for the editor. After a visit to session b the form is open and has focus.
#[gpui::test]
fn a_form_taken_up_by_a_click_is_open_after_parking(cx: &mut TestAppContext) {
    use crate::direct_agent::view::question_dock::DOCK_BODY_ID;
    a_form_taken_up_survives_parking(|cx| click(cx, DOCK_BODY_ID), cx);
}

/// Why: as above, for the other way in that wasn't recorded. A click on Submit takes the form up even where clicks don't
/// move focus, and an answer that isn't ready is never sent, so sending didn't record it either.
///
/// Spec: as above, with a click on Submit while the required answer is missing.
#[gpui::test]
fn a_form_taken_up_by_a_refused_submit_is_open_after_parking(cx: &mut TestAppContext) {
    use crate::direct_agent::view::question_dock::DOCK_ACT_ID;
    a_form_taken_up_survives_parking(
        |cx| {
            cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
            let submit = format!("{DOCK_ACT_ID}-submit");
            let at = test_support::frame(cx)
                .into_iter()
                .find(|node| {
                    node.element_id
                        .as_deref()
                        .is_some_and(|id| id.starts_with(&submit))
                })
                .expect("the premise: Submit is drawn")
                .bounds
                .center();
            cx.simulate_click(at, gpui::Modifiers::none());
        },
        cx,
    );
}

/// Open a form by itself in session a, take it up with `take_up`, have the host refuse the prompt still on its way, so
/// that it waits for the editor and parks the surface, and go to b and back. The form has to be open and in use.
///
/// NOTE: the bugs these guard against show as a test that times out, not as a failed assertion. With neither the form nor
/// the editor on screen, the window never settled.
fn a_form_taken_up_survives_parking(
    take_up: impl FnOnce(&mut VisualTestContext),
    cx: &mut TestAppContext,
) {
    use crate::direct_agent::view::{
        ASK_GUARD,
        question_dock::{DOCK_ID, IDLE_AFTER},
    };
    use farhelm_proto::direct_agent::DirectAgentOutput;

    let (mut window, agents, view) = sent_while_starting(cx);
    test_support::advance(window.cx, IDLE_AFTER);
    let form = DirectAgentOutput::QuestionRequested(asked_for_text("q1"));
    agent_says(&mut window, &agents, 0, vec![form]);
    test_support::show_next_frame(window.cx);
    assert!(
        drawn(window.cx, DOCK_ID),
        "the premise: it opened by itself"
    );
    test_support::advance(window.cx, ASK_GUARD);
    take_up(window.cx);
    settle(window.cx);
    let in_use = |window: &mut Window<'_>| {
        let view = view.upgrade().expect("the surface is still held");
        window
            .cx
            .update(|_, cx| view.read(cx).question_input_state().is_some())
    };
    assert!(in_use(&mut window), "the premise: it was taken up");
    let refused = {
        let view = view.upgrade().expect("the surface is still held");
        window.cx.update(|_, cx| DirectAgentOutput::PromptRefused {
            prompt_id: view.read(cx).in_flight_ids().remove(0),
            text: "Input refused".into(),
        })
    };
    agent_says(&mut window, &agents, 0, vec![refused]);

    click(window.cx, "session-row-b");
    settle(window.cx);
    assert!(
        still_holds(&mut window, &view),
        "the premise: b is open and a's surface is parked with the prompt"
    );
    click(window.cx, "session-row-a");
    settle(window.cx);
    assert!(drawn(window.cx, DOCK_ID));
    assert!(in_use(&mut window));
}

/// Leave session a with a form waiting as a strip and its surface parked, come back, and return whether the first frame
/// has the form open. It is a strip because a draft since cleared held it back (`held_back`), or because the user put it
/// away with Escape.
fn form_is_open_after_parking(held_back: bool, cx: &mut TestAppContext) -> bool {
    use crate::direct_agent::view::question_dock::{DOCK_ID, IDLE_AFTER};
    use farhelm_proto::direct_agent::DirectAgentOutput;

    let (mut window, agents, view) = sent_while_starting(cx);
    if held_back {
        keys(window.cx, "x");
    }
    test_support::advance(window.cx, IDLE_AFTER);
    let form = DirectAgentOutput::QuestionRequested(asked_for_text("q1"));
    agent_says(&mut window, &agents, 0, vec![form]);
    test_support::show_next_frame(window.cx);
    assert_eq!(
        drawn(window.cx, DOCK_ID),
        !held_back,
        "the premise: only a draft holds the form back"
    );
    keys(window.cx, if held_back { "backspace" } else { "escape" });
    test_support::advance(window.cx, IDLE_AFTER);
    settle(window.cx);
    assert!(!drawn(window.cx, DOCK_ID), "the premise: a strip");

    click(window.cx, "session-row-b");
    settle(window.cx);
    assert!(
        still_holds(&mut window, &view),
        "the premise: b is open and a's surface is parked"
    );
    click(window.cx, "session-row-a");
    settle(window.cx);
    drawn(window.cx, DOCK_ID)
}

/// Why: a parked surface usually comes back showing what it showed before, so Escape used to count that as on screen
/// already. A press on its way during the switch back could stop the turn before the session was visible (R-ATSYP,
/// R-DBDAA, R-TS3VJ).
///
/// Spec: with "first" on its way to a ready agent, which parks a's surface, the user switches to b and back. An Escape
/// before the returned frame is shown sends nothing. One after it stops the turn of "first".
#[gpui::test]
fn escape_waits_for_a_parked_surface_to_be_shown_again(cx: &mut TestAppContext) {
    use farhelm_proto::direct_agent::{DirectAgentInput, StopTarget};

    let (mut window, agents) = open_direct(cx, &[]);
    attach_direct(&mut window, &agents, 0);
    let set = window.set();
    let view = window
        .cx
        .update(|_, cx| set.read(cx).main().direct_agent().cloned())
        .expect("direct agent");
    drop(set);
    choose_direct(&mut window, &view);
    keys(window.cx, "f i r s t enter");
    assert_eq!(sent_prompts(&agents, 0), ["first"], "the premise");
    test_support::show_next_frame(window.cx);
    let shown = |window: &mut Window<'_>| {
        window
            .cx
            .update(|_, cx| view.read(cx).escape_shows_a_queued_prompt())
    };
    assert_eq!(
        shown(&mut window),
        Some(true),
        "the premise: Escape would stop the prompt on its way"
    );

    click(window.cx, "session-row-b");
    settle(window.cx);
    assert!(
        !drawn(window.cx, crate::direct_agent::view::VIEW_ID),
        "the premise: b is open and a's surface is parked"
    );
    click(window.cx, "session-row-a");
    settle(window.cx);
    assert_eq!(
        agents.borrow().len(),
        1,
        "the premise: a was parked, not reopened"
    );
    assert!(
        drawn(window.cx, crate::direct_agent::view::VIEW_ID),
        "the premise: a's surface is back"
    );
    assert!(
        window.cx.update(|window, cx| {
            let editor = view.read(cx).composer_focus(cx).expect("a's editor");
            editor.is_focused(window)
        }),
        "the premise: Escape reaches a's editor"
    );
    assert_eq!(shown(&mut window), None, "drawn again but not shown yet");
    window.cx.simulate_keystrokes("escape");
    settle(window.cx);
    assert_eq!(
        sent_inputs(&agents, 0),
        [],
        "nothing before the frame is shown"
    );
    keys(window.cx, "escape");
    let sent = sent_inputs(&agents, 0);
    assert!(
        matches!(
            &sent[..],
            [DirectAgentInput::Stop {
                target: StopTarget::Prompt {
                    if_waiting: Some(farhelm_proto::direct_agent::IfWaiting::TakeBack),
                    ..
                }
            }]
        ),
        "the press stops the prompt still on its way: {sent:?}"
    );
}

/// R-CZFGC: reopening reuses the owner, on the same attachment. A pane that made a new surface on return would have
/// lost the prompt on its way, and a second attach would displace the first. The settle watch the first switch set up
/// must also stay quiet once the surface is back in view: a late call into the pane would drop the set it now shows.
/// Specified: with "first" sent while a starts, switching to b and back to a mounts the very surface that holds the
/// prompt and opens no second direct-agent stream; the supervisor's queue update listing it settles it, and the move to
/// ready and its echo then send nothing again and leave the open session's stream attached.
#[gpui::test]
fn returning_before_the_agent_is_ready_reuses_the_surface_and_its_stream(cx: &mut TestAppContext) {
    let (mut window, agents, view) = sent_while_starting(cx);

    click(window.cx, "session-row-b");
    settle(window.cx);
    click(window.cx, "session-row-a");
    settle(window.cx);
    let set = window.set();
    let shown = window.cx.update(|_, cx| {
        set.read(cx)
            .main()
            .direct_agent()
            .expect("direct agent")
            .clone()
    });
    assert_eq!(
        shown.entity_id(),
        view.entity_id(),
        "the same surface comes back"
    );
    drop(shown);
    assert_eq!(agents.borrow().len(), 1, "on the same stream");
    assert!(
        still_holds(&mut window, &view),
        "the prompt is still on its way"
    );

    agent_answers(
        &mut window,
        &agents,
        0,
        &view,
        vec![queue_updated(&["first"], 1, None)],
    );
    assert!(
        !still_holds(&mut window, &view),
        "the queue update settled it"
    );
    let mut released = vec![ready(), queue_updated(&[], 1, None)];
    released.extend(echo("first"));
    agent_says(&mut window, &agents, 0, released);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "the open session keeps its stream"
    );
    assert_eq!(
        sent_prompts(&agents, 0),
        Vec::<String>::new(),
        "never resent"
    );
}

/// A recent conversation keeps its stream and lease. Its shell has a separate lifetime. Leaving drops
/// the grid, and returning restores the chosen shell under that same lease with focus ready for input.
/// Once Agent is shown again, its measurements must reach the new set to resize the hidden shell.
#[gpui::test]
fn a_recent_conversation_restores_its_shell_with_a_fresh_grid(cx: &mut TestAppContext) {
    let (mut window, agents) = open_direct(cx, &["t1"]);
    attach_direct(&mut window, &agents, 0);
    let shell = window.stream_of(Some("t1"));
    window.go_live(shell, "shell");
    click(window.cx, T1_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert_eq!(window.phase(shell), FakePhase::Attached);
    let old = window.set().downgrade();

    click(window.cx, "session-row-b");
    settle(window.cx);
    assert!(old.upgrade().is_none());
    assert_eq!(window.phase(shell), FakePhase::Closed);
    assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attached);
    let first = window.opened.borrow().len();
    click(window.cx, "session-row-a");
    settle(window.cx);
    assert_eq!(window.opened.borrow().len(), first + 1);
    let restored = window.reopened_stream(first, Some("t1"));
    assert_eq!(agents.borrow().len(), 1);
    assert_eq!(
        window.opened.borrow()[restored].1.lease,
        agents.borrow()[0].1.lease
    );
    window.go_live(restored, "shell");
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert!(test_support::terminal_focused(window.cx));
    window.received(restored);
    keys(window.cx, "x");
    assert!(window.typed_into(restored));
    assert!(sent_inputs(&agents, 0).is_empty());

    click(window.cx, AGENT_TAB_ID);
    settle(window.cx);
    assert!(drawn(window.cx, crate::direct_agent::view::VIEW_ID));
    window.received(restored);
    window
        .cx
        .simulate_resize(gpui::size(gpui::px(1600.), gpui::px(930.)));
    settle(window.cx);
    assert!(
        window
            .received(restored)
            .iter()
            .any(|r| matches!(r, FakeTerminalRequest::Resize { .. }))
    );
}

/// Once the host saves the prompt, a recent session needs only its conversation. The shell viewer
/// must stop receiving output at settlement, even if the user never switches sessions again.
/// If the shell replayed while parked, the new viewer must still open at the same line.
#[gpui::test]
fn settling_a_recent_send_releases_only_the_shell(cx: &mut TestAppContext) {
    let (mut window, agents, view) = sent_while_starting_beside(cx, &["t1"]);
    let shell = window.stream_of(Some("t1"));
    window.replay_history(shell, None, false);
    click(window.cx, T1_TAB);
    assert!(test_support::terminal_focused(window.cx));
    keys(window.cx, "shift-pageup");
    let lines = window.reading_lines();
    assert!(lines[0].starts_with('h'));
    let old = window.set().downgrade();
    click(window.cx, "session-row-b");
    settle(window.cx);
    assert!(old.upgrade().is_some());
    assert_eq!(window.phase(shell), FakePhase::Attached);
    // The fake socket alone can't establish that the parked viewer consumed the replay.
    let shell_live = |window: &mut Window<'_>| {
        window.cx.update(|_, cx| {
            let set = old.upgrade().unwrap();
            set.read(cx).terminals().next().unwrap().read(cx).is_live()
        })
    };
    window.opened.borrow_mut()[shell].0.drop_link();
    settle(window.cx);
    assert!(!shell_live(&mut window));
    window.replay_history(shell, None, false);
    assert!(shell_live(&mut window));
    agent_answers(
        &mut window,
        &agents,
        0,
        &view,
        vec![queue_updated(&["first"], 1, None)],
    );
    assert!(!still_holds(&mut window, &view));
    assert!(old.upgrade().is_none());
    assert_eq!(window.phase(shell), FakePhase::Closed);
    assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attached);
    let first = window.opened.borrow().len();
    click(window.cx, "session-row-a");
    settle(window.cx);
    let reopened = window.reopened_stream(first, Some("t1"));
    window.replay_history(reopened, None, false);
    assert_eq!(window.reading_lines(), lines);
    let set = window.set();
    assert_eq!(
        window
            .cx
            .update(|_, cx| set.read(cx).main().direct_agent().unwrap().entity_id()),
        view.entity_id()
    );
    assert_eq!(agents.borrow().len(), 1);
    assert!(sent_prompts(&agents, 0).is_empty());
}

/// R-CZFGC's other boundary: switching back while a prompt is on its way must keep it on its way, never put it back
/// or send it again (R-A70GF). Specified: with "first" sent while a starts and the agent then ready, its echo not yet
/// come, a switch to b keeps a's stream attached; switching back mounts the same surface, and the echo then settles
/// the prompt with nothing sent again.
#[gpui::test]
fn switching_back_during_a_send_settles_it_without_resending(cx: &mut TestAppContext) {
    let (mut window, agents, view) = sent_while_starting(cx);
    agent_says(&mut window, &agents, 0, vec![ready()]);
    assert!(
        still_holds(&mut window, &view),
        "the premise: still on its way"
    );

    click(window.cx, "session-row-b");
    settle(window.cx);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "a send on its way keeps the stream"
    );
    click(window.cx, "session-row-a");
    settle(window.cx);
    assert_eq!(agents.borrow().len(), 1, "on the same stream");
    agent_answers(&mut window, &agents, 0, &view, echo("first"));
    assert!(!still_holds(&mut window, &view), "the echo settled it");
    assert_eq!(
        sent_prompts(&agents, 0),
        Vec::<String>::new(),
        "never resent"
    );
}

/// A parked surface reconnects like any other, and the new attachment's snapshot settles what the old one cut off
/// (R-A70GF). After five more visits, a reconnects to the same run with "first" saved in its queue.
/// Nothing is sent again, and the pane lets the settled surface go, closing a's stream.
#[gpui::test]
fn a_parked_surface_settles_after_a_reconnect_to_the_same_run(cx: &mut TestAppContext) {
    let (mut window, agents, view) = sent_while_starting(cx);
    visit_five_then_b(&mut window, &agents);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "the premise: a is parked, still attached"
    );

    // The host's queue names the prompt by the ID this view sent it with, and only that settles it.
    let mut held = queue(&["first"], 1);
    held[0].prompt_id = window.cx.update(|_, cx| {
        let view = view.upgrade().expect("the premise: a's surface is parked");
        view.read(cx)
            .in_flight_ids()
            .pop()
            .expect("the premise: on its way")
    });
    held[0].checkpoint_bytes = farhelm_proto::direct_agent::queued_prompt_bytes(
        "first",
        &[],
        &[],
        Some(&held[0].prompt_id),
    );
    agents.borrow_mut()[0].0.drop_link();
    settle(window.cx);
    attach_direct_holding(
        &mut window,
        &agents,
        0,
        farhelm_proto::direct_agent::DirectAgentPhase::Ready,
        FIRST_RUN,
        held,
    );
    assert_eq!(sent_prompts(&agents, 0), Vec::<String>::new());
    assert!(
        view.upgrade().is_none(),
        "the pane let the settled surface go"
    );
    assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Closed);
}

/// R-CZFGC: a UI-session reset still retires a parked surface and its stream (R-KD04V: a whole UI reset drops unsaved
/// state without replay). A parked set that outlived the reset would go on sending from a connection the window no
/// longer has. The surface closes its own stream when its UI session retires, so the closed stream alone does not show
/// the pane let the set go; the surface no longer existing does. Specified: with "first" sent while a starts and b
/// open, a broken channel closes a's direct-agent stream and the pane drops the surface; after the helm reconnects,
/// opening a and its new stream going live with the agent ready sends nothing on either stream.
#[gpui::test]
fn a_reset_retires_a_parked_surface(cx: &mut TestAppContext) {
    let (mut window, agents, view) = sent_while_starting(cx);
    click(window.cx, "session-row-b");
    settle(window.cx);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "the premise: a is parked"
    );

    window.helm.break_channel();
    settle(window.cx);
    assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Closed);
    assert!(
        view.upgrade().is_none(),
        "the pane let the parked surface go"
    );
    window.helm.connect(direct_snapshot(&[]));
    settle(window.cx);
    click(window.cx, "session-row-a");
    settle(window.cx);
    assert_eq!(
        agents.borrow().len(),
        2,
        "the premise: a opened a new stream"
    );
    attach_direct(&mut window, &agents, 1);
    assert_eq!(sent_prompts(&agents, 0), Vec::<String>::new());
    assert_eq!(sent_prompts(&agents, 1), Vec::<String>::new());
}

/// Session a's row as the helm lists it after `change`, pushed live: a direct agent's session, as [`direct_snapshot`]
/// lists it, with whatever the test changes on top.
fn push_direct_a(window: &mut Window<'_>, change: impl FnOnce(&mut serde_json::Value)) {
    let mut entry = direct_snapshot(&[]).remove(0).entries.remove(0);
    change(&mut entry.value);
    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["a", "b"], 2, false),
        upsert: vec![entry],
        remove: Vec::new(),
    });
    settle(window.cx);
}

/// R-WHJ9X: a session opened while its host is away has no terminal or tab strip, and a set the pane parked for it is
/// no exception; R-CZFGC: once the host answers, the session gets that very set back, on the same attachment, rather
/// than new terminals that would displace it. Specified: with "first" sent while a starts and b open, a's row goes
/// stale (its host stops answering); opening a then draws no direct-agent surface, opens no second stream and leaves
/// a's stream attached. Once the row is fresh again, a's surface is drawn, it is the surface holding the prompt on its
/// way, and the supervisor's queue update listing "first" settles it with nothing sent again.
#[gpui::test]
fn a_parked_surface_waits_behind_the_unavailable_card_and_returns_when_the_host_answers(
    cx: &mut TestAppContext,
) {
    let (mut window, agents, view) = sent_while_starting(cx);
    click(window.cx, "session-row-b");
    settle(window.cx);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "the premise: a is parked"
    );

    push_direct_a(&mut window, |row| row["stale"] = json!(true));
    click(window.cx, "session-row-a");
    settle(window.cx);
    test_support::redraw(window.cx);
    assert_eq!(
        window
            .cx
            .update(|_, cx| crate::local_state::selected(cx))
            .as_deref(),
        Some("a"),
        "the premise: a is open"
    );
    assert!(
        !drawn(window.cx, crate::direct_agent::view::VIEW_ID),
        "no surface behind the unavailable card"
    );
    assert_eq!(agents.borrow().len(), 1, "no second stream");
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "the parked stream stays"
    );

    push_direct_a(&mut window, |row| row["stale"] = json!(false));
    test_support::redraw(window.cx);
    assert!(drawn(window.cx, crate::direct_agent::view::VIEW_ID));
    let set = window.set();
    let shown = window.cx.update(|_, cx| {
        set.read(cx)
            .main()
            .direct_agent()
            .expect("direct agent")
            .entity_id()
    });
    assert_eq!(shown, view.entity_id(), "the parked surface comes back");
    assert_eq!(agents.borrow().len(), 1, "on the same stream");
    agent_answers(
        &mut window,
        &agents,
        0,
        &view,
        vec![queue_updated(&["first"], 1, None)],
    );
    assert!(
        !still_holds(&mut window, &view),
        "the queue update settled it"
    );
    assert_eq!(sent_prompts(&agents, 0), Vec::<String>::new());
}

/// How often direct-agent stream `index` was asked to end a reconnect's wait since its requests were last read.
fn agent_reconnect_nows(agents: &OpenedAgents, index: usize) -> usize {
    use farhelm_helm_client::fake::terminal::FakeDirectAgentRequest;
    agents.borrow_mut()[index]
        .0
        .received()
        .iter()
        .filter(|request| **request == FakeDirectAgentRequest::ReconnectNow)
        .count()
}

/// R-58N4A: returning to a session kept in the background ends its stream's reconnect wait.
///
/// Why: nobody watches the host of a parked session, so its return went unnoticed. A user who came back to the session
/// on a connected host looked at "reconnecting" for up to 30 seconds. The host has to come back while the other session
/// is open: with a's own card showing, the pane sees it happen and asked for the reconnect already.
///
/// Specified: with "first" sent while a starts and b open, a's stream loses its link and fails attempts until it waits
/// 15 seconds, and a's row goes stale and fresh again. Nothing is asked of the stream meanwhile. Opening a then asks it
/// once to end its wait, and opens no second stream.
#[gpui::test]
fn returning_to_a_parked_session_reconnects_it_at_once(cx: &mut TestAppContext) {
    let (mut window, agents, _view) = sent_while_starting(cx);
    click(window.cx, "session-row-b");
    settle(window.cx);
    push_direct_a(&mut window, |row| row["stale"] = json!(true));
    for _ in 0..6 {
        agents.borrow_mut()[0].0.drop_link();
        settle(window.cx);
    }
    push_direct_a(&mut window, |row| row["stale"] = json!(false));
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Reconnecting,
        "the premise: a is parked, waiting out a reconnect"
    );
    assert_eq!(
        agent_reconnect_nows(&agents, 0),
        0,
        "the premise: nothing watches a parked session's host"
    );

    click(window.cx, "session-row-a");
    settle(window.cx);
    assert_eq!(agent_reconnect_nows(&agents, 0), 1);
    assert_eq!(agents.borrow().len(), 1, "on the same stream");
}

/// A parked session that comes back with a live stream is left on it.
///
/// Why: the pane takes a parked set back as if its host had just answered (R-58N4A), and a stream that never lost its
/// link has nothing to reconnect: ending a live attachment would close what the user is reading.
///
/// Specified: with "first" sent while a starts and b open, opening a again leaves a's stream attached, and the surface
/// shows no reconnect card. The stream is asked for nothing.
#[gpui::test]
fn returning_to_a_live_parked_session_reconnects_nothing(cx: &mut TestAppContext) {
    let (window, agents, view) = sent_while_starting(cx);
    click(window.cx, "session-row-b");
    settle(window.cx);
    click(window.cx, "session-row-a");
    settle(window.cx);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "the same attachment"
    );
    let view = view.upgrade().expect("the surface came back");
    assert!(
        window
            .cx
            .update(|_, cx| view.read(cx).is_live() && !view.read(cx).reconnecting())
    );
    assert_eq!(agent_reconnect_nows(&agents, 0), 0);
    assert_eq!(agents.borrow().len(), 1, "no second stream");
}

/// A parked set exists only so its session can be selected again; once the store proves the session gone (a Delete
/// from another window, say), nothing can, and a set kept anyway would hold its lease and stream for nobody.
/// Specified: with "first" sent while a starts and b open, a complete listing without a closes a's direct-agent
/// stream and the pane lets the surface go, with nothing sent again. A listing whose filter hides a comes first and
/// leaves it parked, since only a complete listing proves it gone (R-269TH). It also takes up the report the pane's
/// follower makes on the first update after any switch.
#[gpui::test]
fn a_parked_surface_goes_when_its_session_does(cx: &mut TestAppContext) {
    let (mut window, agents, view) = sent_while_starting(cx);
    click(window.cx, "session-row-b");
    settle(window.cx);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "the premise: a is parked"
    );
    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: filtered(&["b"], 2, 1),
        upsert: Vec::new(),
        remove: vec!["a".into()],
    });
    settle(window.cx);
    assert!(view.upgrade().is_some(), "a filter proves nothing gone");

    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["b"], 1, false),
        upsert: Vec::new(),
        remove: Vec::new(),
    });
    settle(window.cx);
    assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Closed);
    assert!(view.upgrade().is_none(), "the pane let the surface go");
    assert_eq!(sent_prompts(&agents, 0), Vec::<String>::new());
}

/// A replacement can have a record too short to settle a prompt. Releasing the parked surface as soon as its
/// work settled would leave the prompt in history without the note explaining what happened to it. The new
/// run takes prompts, so the note lasts until the user's next send, and the release that follows is what keeps a parked
/// set from outliving it.
///
/// After five more visits, a reconnects to another run whose record no longer covers "first".
/// Nothing is sent, the surface holds no submitted work but names the prompt, and
/// its stream stays attached. Opening a mounts that same surface, still naming it, and switching to b parks it again.
/// Back on a, the new run echoes "again". The note is gone, so switching to b releases the set
/// while the recent visit keeps the conversation.
#[gpui::test]
fn a_note_naming_a_recovered_prompt_parks_the_surface_until_the_next_send(cx: &mut TestAppContext) {
    let (mut window, agents, view) = sent_while_starting(cx);
    let original = window.set().downgrade();
    visit_five_then_b(&mut window, &agents);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "the premise: a is parked"
    );

    agents.borrow_mut()[0].0.drop_link();
    settle(window.cx);
    attach_after_eviction(&mut window, &agents, [2; 16]);
    assert_eq!(
        sent_prompts(&agents, 0),
        Vec::<String>::new(),
        "nothing reaches the new run"
    );
    {
        let view = view.upgrade().expect("the pane keeps the surface");
        window.cx.update(|_, cx| {
            let view = view.read(cx);
            assert!(
                !view.holds_submitted_work(),
                "the new attachment has no answer pending for this prompt"
            );
            assert!(
                view.names_unsent_work(),
                "the note names the recovered prompt"
            );
        });
    }
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "kept, stream and all"
    );

    click(window.cx, "session-row-a");
    settle(window.cx);
    let set = window.set();
    let shown = window.cx.update(|_, cx| {
        set.read(cx)
            .main()
            .direct_agent()
            .expect("direct agent")
            .entity_id()
    });
    drop(set);
    assert_eq!(shown, view.entity_id(), "the same surface comes back");
    assert_eq!(window.set().entity_id(), original.entity_id());
    assert_eq!(agents.borrow().len(), 6, "no second stream for a");
    {
        let view = view.upgrade().expect("shown");
        assert!(
            window.cx.update(|_, cx| view.read(cx).names_unsent_work()),
            "the note is still there to read"
        );
    }

    // On a run that takes prompts, the note stays until the next send, even after the user has seen it.
    click(window.cx, "session-row-b");
    settle(window.cx);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "the note parks the surface again"
    );
    assert!(view.upgrade().is_some());
    assert!(
        original.upgrade().is_some(),
        "the note still protects the set"
    );

    click(window.cx, "session-row-a");
    settle(window.cx);
    assert_eq!(window.set().entity_id(), original.entity_id());
    {
        let view = view.upgrade().expect("the same surface comes back");
        choose_direct(&mut window, &view);
    }
    keys(window.cx, "a g a i n enter");
    assert_eq!(
        sent_prompts(&agents, 0),
        ["again"],
        "the premise: the new run takes the prompt"
    );
    agent_answers(&mut window, &agents, 0, &view, echo("again"));
    {
        let view = view.upgrade().expect("shown");
        window.cx.update(|_, cx| {
            let view = view.read(cx);
            assert!(!view.holds_submitted_work(), "the premise: settled");
            assert!(!view.names_unsent_work(), "the send cleared the note");
        });
    }

    click(window.cx, "session-row-b");
    settle(window.cx);
    assert!(original.upgrade().is_none(), "no note to protect the set");
    assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attached);
}

/// R-CZFGC: a note on a run that takes no prompts cannot be cleared, since that run refuses every send. Parking for it
/// on every switch would hold the whole set, its streams and its lease for as long as the session lists, so such a
/// note parks the set only until the user has seen it once. After five more visits a's agent exits.
/// Nothing is sent, the surface names the unconfirmed prompt and its stream stays attached. Opening a
/// mounts that same set, still naming it. Switching to b then releases the set but keeps the recent conversation.
#[gpui::test]
fn a_note_on_an_agent_that_ended_parks_the_surface_only_until_the_user_returns(
    cx: &mut TestAppContext,
) {
    let (mut window, agents, view) = sent_while_starting(cx);
    let original = window.set().downgrade();
    visit_five_then_b(&mut window, &agents);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "the premise: a is parked"
    );

    agent_says(
        &mut window,
        &agents,
        0,
        vec![farhelm_proto::direct_agent::DirectAgentOutput::Exited {
            code: Some(0),
            signal: None,
        }],
    );
    {
        let view = view.upgrade().expect("the pane keeps the surface");
        window.cx.update(|_, cx| {
            let view = view.read(cx);
            assert!(view.closed().is_some(), "the premise: the run is closed");
            assert!(
                !view.holds_submitted_work(),
                "the closed run can no longer answer"
            );
            assert!(view.names_unsent_work(), "the note names it");
        });
    }
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "kept, stream and all, until the user has seen the note"
    );

    click(window.cx, "session-row-a");
    settle(window.cx);
    test_support::redraw(window.cx);
    {
        let view = view.upgrade().expect("the same surface comes back");
        assert!(
            window.cx.update(|_, cx| view.read(cx).names_unsent_work()),
            "the note is there to read"
        );
    }
    assert_eq!(window.set().entity_id(), original.entity_id());
    assert_eq!(agents.borrow().len(), 6, "no second stream for a");

    click(window.cx, "session-row-b");
    settle(window.cx);
    assert!(
        original.upgrade().is_none(),
        "seen once, the note no longer protects the set"
    );
    assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attached);
    assert_eq!(sent_prompts(&agents, 0), Vec::<String>::new());
}

/// R-S4T8H: the agent's surface never attaches while the recovery card applies, so a set parked for that surface is not
/// kept, whatever shell tabs it also has. One kept there would go on retrying a terminal that is gone, never settling
/// its prompt, and after a Restart would meet the new run only on its next retry instead of a fresh attach. Specified:
/// with "first" sent while a starts and b open, and after an unrelated update as in
/// `a_parked_surface_goes_when_its_session_does`, a's row turning Interrupted closes a's direct-agent stream and the
/// pane lets the surface go, with nothing sent again.
#[gpui::test]
fn a_parked_surface_goes_when_its_session_shows_the_recovery_card(cx: &mut TestAppContext) {
    let (mut window, agents, view) = sent_while_starting(cx);
    click(window.cx, "session-row-b");
    settle(window.cx);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "the premise: a is parked"
    );
    push_direct_a(&mut window, |row| row["title"] = json!("renamed"));
    assert!(view.upgrade().is_some(), "the premise: a stays parked");

    push_direct_a(&mut window, |row| {
        row["status"] = json!({"state": "interrupted"});
    });
    assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Closed);
    assert!(view.upgrade().is_none(), "the pane let the surface go");
    assert_eq!(sent_prompts(&agents, 0), Vec::<String>::new());
}

/// R-S4T8H, for a session that shows its recovery card by the time it is left: its set is never parked. Specified: a
/// runs again after a Restart, though its row still says Interrupted, and holds "first" on its way. The terminal is then
/// reported missing, which brings the card back, as b opens. The pane holds nothing for a as soon as it has switched,
/// before its follower could have a parked set dropped, and a's stream closes.
#[gpui::test]
fn leaving_a_session_in_its_recovery_card_parks_nothing(cx: &mut TestAppContext) {
    use crate::session_pane::card::restart_finished;
    let (mut window, agents) = open_direct(cx, &[]);
    push_direct_a(&mut window, |row| {
        row["status"] = json!({"state": "interrupted"});
    });
    window.cx.update(|_, cx| restart_finished("a", None, cx));
    settle(window.cx);
    attach_direct(&mut window, &agents, 1);
    let set = window.set();
    let view = window
        .cx
        .update(|_, cx| set.read(cx).main().direct_agent().cloned())
        .expect("direct agent");
    choose_direct(&mut window, &view);
    keys(window.cx, "f i r s t enter");
    assert_eq!(sent_prompts(&agents, 1), ["first"], "the premise: sent");
    drop((set, view));
    // Whether the pane parks a's set after each change of the selection. This observer comes after the pane's own.
    let parked = Rc::new(RefCell::new(Vec::new()));
    let (seen, pane) = (Rc::clone(&parked), window.pane.downgrade());
    window.cx.update(|_, cx| {
        cx.observe_global::<crate::local_state::LocalState>(move |cx| {
            let parks = pane.read_with(cx, |pane, cx| pane.parks_in_vain(cx));
            seen.borrow_mut().push(parks.expect("the pane"));
        })
        .detach();
        restart_finished("a", Some(&json!({"terminal_missing": true})), cx);
        assert!(crate::local_state::select("b", cx));
    });
    settle(window.cx);
    assert_eq!(parked.borrow().first(), Some(&false), "never parked");
    assert_eq!(agents.borrow_mut()[1].0.phase(), FakePhase::Closed);
}

/// R-A70GF names a send outstanding at a `/clear` as uncertain when the next record may have evicted it,
/// and that note is all the user has to decide whether to send it again; a parked surface released once its work
/// settled would take the note away unread. Specified: with a's agent ready, "first" sent and stopped and a `/clear`
/// dispatched before its echo, five later visits leave the surface parked. It reconnects to the same run with
/// no trace of the prompt. The surface then holds no submitted work but names the uncertain send and stays attached.
#[gpui::test]
fn an_uncertain_send_before_clear_keeps_the_parked_surface(cx: &mut TestAppContext) {
    let (mut window, agents) = open_direct(cx, &[]);
    attach_direct(&mut window, &agents, 0);
    let set = window.set();
    let view = window.cx.update(|_, cx| {
        set.read(cx)
            .main()
            .direct_agent()
            .expect("direct agent")
            .clone()
    });
    choose_direct(&mut window, &view);
    keys(window.cx, "f i r s t enter");
    assert_eq!(
        sent_prompts(&agents, 0),
        ["first"],
        "the premise: on its way"
    );
    // `/clear` waits for a busy agent to be stopped, and goes past a prompt only after Escape has asked for that.
    keys(window.cx, "escape");
    window.cx.simulate_input("/clear");
    settle(window.cx);
    keys(window.cx, "enter");
    let weak = view.downgrade();
    drop((set, view));
    visit_five_then_b(&mut window, &agents);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "the premise: a is parked with its send on the way"
    );

    agents.borrow_mut()[0].0.drop_link();
    settle(window.cx);
    attach_after_eviction(&mut window, &agents, FIRST_RUN);
    {
        let view = weak.upgrade().expect("the pane keeps the surface");
        window.cx.update(|_, cx| {
            let view = view.read(cx);
            assert!(
                !view.holds_submitted_work(),
                "the send settled as uncertain"
            );
            assert!(
                view.names_unsent_work(),
                "the note names the uncertain send"
            );
        });
    }
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "kept, stream and all"
    );
    assert_eq!(
        sent_prompts(&agents, 0),
        Vec::<String>::new(),
        "never resent"
    );
}

/// R-CZFGC: a retraction is submitted work too. Escape asked the host to take a queued prompt back, and the host's
/// confirmation is what puts the prompt back in the editor (R-ATSYP); a surface dropped while it waited would leave
/// the prompt in neither the queue nor the editor. Specified: with a's agent ready and the host holding "first", Escape
/// in the empty editor asks to take it back. Five later visits leave a's stream attached. The confirmation
/// arrives while b is open. Switching back to a mounts the same surface with "first" in its editor,
/// and nothing else is sent.
#[gpui::test]
fn a_pending_retraction_keeps_the_parked_surface_until_it_settles(cx: &mut TestAppContext) {
    use farhelm_proto::direct_agent::DirectAgentInput;
    let (mut window, agents) = open_direct(cx, &[]);
    attach_direct_holding(
        &mut window,
        &agents,
        0,
        farhelm_proto::direct_agent::DirectAgentPhase::Ready,
        FIRST_RUN,
        queue(&["first"], 1),
    );
    let set = window.set();
    let view = window.cx.update(|_, cx| {
        set.read(cx)
            .main()
            .direct_agent()
            .expect("direct agent")
            .clone()
    });
    choose_direct(&mut window, &view);
    keys(window.cx, "escape");
    assert_eq!(
        sent_inputs(&agents, 0),
        [DirectAgentInput::Stop {
            target: farhelm_proto::direct_agent::StopTarget::Queued {
                prompt_id: "1".into()
            }
        }],
        "the premise: Escape asked for the queued prompt back"
    );
    let weak = view.downgrade();
    drop((set, view));
    visit_five_then_b(&mut window, &agents);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "a retraction waiting for its answer keeps the stream"
    );
    assert!(still_holds(&mut window, &weak));

    agent_says(
        &mut window,
        &agents,
        0,
        vec![queue_updated(&[], 1, Some(1))],
    );
    assert!(
        still_holds(&mut window, &weak),
        "the prompt waits to go back into the editor"
    );
    assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attached);

    click(window.cx, "session-row-a");
    settle(window.cx);
    test_support::redraw(window.cx);
    let view = weak.upgrade().expect("the same surface comes back");
    assert_eq!(
        window.cx.update(|_, cx| view.read(cx).draft(cx)).as_deref(),
        Some("first"),
        "the retracted prompt is back in the editor"
    );
    assert!(
        !window
            .cx
            .update(|_, cx| view.read(cx).holds_submitted_work())
    );
    assert!(sent_inputs(&agents, 0).is_empty());
}

/// A prompt taken back beside a draft goes to the session's prompt history. Dropping the surface on a switch would
/// lose the user's only pointer to it (R-CZFGC, R-ATSYP).
///
/// With a's agent ready and the host holding "first", Escape in the empty editor asks to take it back. The user types
/// "new", and the confirmation names "first" beside the draft. Five later visits keep a's surface and stream. Switching
/// back to a mounts the same surface, still naming it, with "new" in the editor, and Up brings "first" back. Nothing
/// else is sent.
#[gpui::test]
fn a_note_naming_a_prompt_taken_back_beside_a_draft_keeps_the_surface(cx: &mut TestAppContext) {
    use farhelm_proto::direct_agent::DirectAgentInput;
    let (mut window, agents) = open_direct(cx, &[]);
    attach_direct_holding(
        &mut window,
        &agents,
        0,
        farhelm_proto::direct_agent::DirectAgentPhase::Ready,
        FIRST_RUN,
        queue(&["first"], 1),
    );
    let set = window.set();
    let view = window.cx.update(|_, cx| {
        set.read(cx)
            .main()
            .direct_agent()
            .expect("direct agent")
            .clone()
    });
    choose_direct(&mut window, &view);
    keys(window.cx, "escape");
    assert_eq!(
        sent_inputs(&agents, 0),
        [DirectAgentInput::Stop {
            target: farhelm_proto::direct_agent::StopTarget::Queued {
                prompt_id: "1".into()
            }
        }],
        "the premise: Escape asked for the queued prompt back"
    );
    window.cx.simulate_input("new");
    settle(window.cx);
    agent_says(
        &mut window,
        &agents,
        0,
        vec![queue_updated(&[], 1, Some(1))],
    );
    test_support::redraw(window.cx);
    window.cx.update(|_, cx| {
        let view = view.read(cx);
        assert_eq!(view.draft(cx).as_deref(), Some("new"), "the premise");
        assert!(!view.holds_submitted_work(), "the premise: put back");
        assert!(view.names_unsent_work(), "the note names \"first\"");
    });
    let weak = view.downgrade();
    drop((set, view));
    visit_five_then_b(&mut window, &agents);
    assert_eq!(
        agents.borrow_mut()[0].0.phase(),
        FakePhase::Attached,
        "kept, stream and all"
    );

    click(window.cx, "session-row-a");
    settle(window.cx);
    test_support::redraw(window.cx);
    let view = weak.upgrade().expect("the same surface comes back");
    assert!(window.cx.update(|_, cx| view.read(cx).names_unsent_work()));
    assert_eq!(
        window.cx.update(|_, cx| view.read(cx).draft(cx)).as_deref(),
        Some("new")
    );
    choose_direct(&mut window, &view);
    keys(window.cx, "up");
    assert_eq!(
        window.cx.update(|_, cx| view.read(cx).draft(cx)).as_deref(),
        Some("first")
    );
    assert!(sent_inputs(&agents, 0).is_empty());
}

/// Ordinary web links and tunnel offers share the press. Use a plain URL so a missing preview can't mask a stale press.
const REPLY_URL: &str = "https://example.com/docs";

/// A live shell tab beside the agent, with the agent shown and the pointer over its reply's link.
fn direct_with_link(
    cx: &mut TestAppContext,
) -> (
    Window<'_>,
    Entity<crate::direct_agent::DirectAgentView>,
    Point<Pixels>,
) {
    let (mut window, agents) = open_direct(cx, &["t1"]);
    attach_direct(&mut window, &agents, 0);
    let shell = window.stream_of(Some("t1"));
    window.go_live(shell, "shell");
    assert_eq!(window.phase(shell), FakePhase::Attached);
    let set = window.set();
    let view = window.cx.update(|_, cx| {
        let view = set.read(cx).main().direct_agent().expect("direct agent");
        assert!(view.read(cx).is_live());
        view.clone()
    });
    choose_direct(&mut window, &view);
    agents.borrow_mut()[0].0.output(
        farhelm_proto::direct_agent::DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: REPLY_URL.into(),
        },
    );
    settle(window.cx);
    test_support::redraw(window.cx);
    let on = window.cx.update(|_, cx| {
        view.read(cx)
            .link_point(0, 0)
            .expect("the reply's painted link")
    });
    window.cx.simulate_mouse_move(on, None, Modifiers::none());
    settle(window.cx);
    (window, view, on)
}

/// The same link can still be under the pointer on return. A release there must not finish a
/// click begun before a session switch, even when the transcript survived with no work pending.
#[gpui::test]
fn leaving_a_recent_conversation_cancels_a_transcript_link_press(cx: &mut TestAppContext) {
    use gpui::MouseButton::Left;
    let (window, view, on) = direct_with_link(cx);
    let cmd = Modifiers {
        platform: true,
        ..Modifiers::none()
    };
    window.cx.simulate_mouse_down(on, Left, cmd);
    settle(window.cx);
    assert_eq!(
        window.cx.update(|_, cx| view.read(cx).pending_gestures()),
        (true, true)
    );
    let weak = view.downgrade();
    drop(view);
    // A second mouse press would itself cancel the first.
    window
        .cx
        .update(|_, cx| crate::session_list::selection::choose("b", cx));
    settle(window.cx);
    assert!(!drawn(window.cx, crate::direct_agent::view::VIEW_ID));
    let view = weak.upgrade().expect("the recent conversation");
    assert_eq!(
        window.cx.update(|_, cx| view.read(cx).pending_gestures()),
        (false, false)
    );
    window
        .cx
        .update(|_, cx| crate::session_list::selection::choose("a", cx));
    settle(window.cx);
    assert_eq!(
        window.cx.update(|_, cx| view.read(cx).link_point(0, 0)),
        Some(on)
    );
    window.cx.simulate_mouse_up(on, Left, cmd);
    settle(window.cx);
    assert_eq!(window.cx.opened_url(), None);
}

/// A keyboard switch can hide the entire drag from the transcript, or even a release and a second press.
/// In either case Cmd-release back on the same link must do nothing. A fresh click there still opens it.
#[gpui::test]
fn switching_to_a_shell_tab_cancels_a_transcript_link_press(cx: &mut TestAppContext) {
    use gpui::{MouseButton::Left, point, px};

    let (mut window, view, on) = direct_with_link(cx);
    let (previous, next) = tab_chords();
    let cmd = Modifiers {
        platform: true,
        ..Modifiers::none()
    };
    let away = on + point(px(40.), px(0.));
    let near = on + point(px(1.), px(0.));
    for release_on_shell in [false, true] {
        window.cx.simulate_mouse_down(on, Left, cmd);
        settle(window.cx);
        assert_eq!(
            window.cx.update(|_, cx| view.read(cx).pending_gestures()),
            (true, true)
        );
        keys(window.cx, next);
        assert_eq!(window.chosen().as_deref(), Some("t1"));
        assert!(!drawn(window.cx, crate::direct_agent::view::VIEW_ID));
        assert_eq!(
            window.cx.update(|_, cx| view.read(cx).pending_gestures()),
            (false, false)
        );
        if release_on_shell {
            window
                .cx
                .simulate_mouse_move(near, Some(Left), Modifiers::none());
            window.cx.simulate_mouse_up(on, Left, Modifiers::none());
            window.cx.simulate_mouse_down(on, Left, Modifiers::none());
        } else {
            window
                .cx
                .simulate_mouse_move(away, Some(Left), Modifiers::none());
            window
                .cx
                .simulate_mouse_move(on, Some(Left), Modifiers::none());
        }
        keys(window.cx, previous);
        assert_eq!(window.chosen(), None);
        assert_eq!(
            window.cx.update(|_, cx| view.read(cx).link_point(0, 0)),
            Some(on)
        );
        // A keyboard switch suppresses hover. Restore mouse input inside the click jitter before releasing.
        window.cx.simulate_mouse_move(near, Some(Left), cmd);
        window.cx.simulate_mouse_up(on, Left, cmd);
        settle(window.cx);
        assert_eq!(window.cx.opened_url(), None);
    }
    window.cx.simulate_mouse_down(on, Left, cmd);
    window.cx.simulate_mouse_up(on, Left, cmd);
    settle(window.cx);
    assert_eq!(window.cx.opened_url().as_deref(), Some(REPLY_URL));
}

/// A hidden terminal misses a drag made on the tab shown in its place, so a link press must not outlive the switch,
/// whether the main terminal or a shell tab is hidden (R-Y6G4A). The unfinished selection goes with it. A finished one
/// survives the switch, and a late press on the old frame too.
#[gpui::test]
fn a_tab_switch_cancels_a_terminal_link_press(cx: &mut TestAppContext) {
    use gpui::{MouseButton::Left, point, px};

    let mut window = open(cx, snapshot(&["t1"]));
    for tab in [None, Some("t1")] {
        window.go_live(window.stream_of(tab), REPLY_URL);
    }
    let on = window.node("terminal-grid").unwrap().bounds.origin + point(px(24.), px(14.));
    let away = on + point(px(40.), px(0.));
    let (set, plain, cx) = (window.set(), Modifiers::none(), window.cx);
    let choose = |tab: Option<&str>, window: &mut gpui::Window, cx: &mut gpui::App| {
        let (id, mark) = (tab.map(Into::into), Mark::take(cx));
        set.update(cx, |set, cx| set.choose(id, &mark, window, cx));
        set.read(cx).shown().expect("a live terminal").clone()
    };
    for (tab, other) in [(None, Some("t1")), (Some("t1"), None)] {
        let terminal = cx.update(|window, cx| choose(tab, window, cx));
        settle(cx);
        cx.simulate_mouse_down(on, Left, plain);
        cx.simulate_mouse_move(away, Some(Left), plain);
        cx.simulate_mouse_up(away, Left, plain);
        cx.update(|window, cx| {
            choose(other, window, cx);
            let [late, _] = test_support::click_at(on);
            window.dispatch_event(late, cx);
            assert_eq!(terminal.read(cx).gestures(cx), (false, false, true));
            choose(tab, window, cx);
        });
        settle(cx);
        cx.simulate_mouse_move(on, None, plain);
        cx.simulate_mouse_down(on, Left, plain);
        cx.update(|window, cx| {
            assert_eq!(terminal.read(cx).gestures(cx), (true, true, true));
            choose(other, window, cx);
            assert_eq!(terminal.read(cx).gestures(cx), (false, false, false));
        });
        settle(cx);
        cx.simulate_mouse_move(away, Some(Left), plain);
        cx.simulate_mouse_move(on, Some(Left), plain);
        cx.update(|window, cx| choose(tab, window, cx));
        settle(cx);
        cx.simulate_mouse_up(on, Left, plain);
        assert_eq!(cx.opened_url(), None);
    }
    cx.simulate_click(on, plain);
    assert_eq!(cx.opened_url().as_deref(), Some(REPLY_URL));
}

/// A double-click selects its word at the press, so switching tabs before the release must still copy it. Left
/// highlighted but not copied, it would look like a finished selection (R-DVRZ1, R-TASG4).
#[gpui::test]
fn a_tab_switch_copies_a_word_double_clicked_and_still_held(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    window.go_live(window.stream_of(None), "hello world");
    let on = window.node("terminal-grid").unwrap().bounds.origin
        + gpui::point(gpui::px(24.), gpui::px(14.));
    let (set, cx) = (window.set(), window.cx);
    let terminal = cx.update(|_, cx| set.read(cx).shown().expect("a live terminal").clone());
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("before".into()));
    cx.simulate_event(gpui::MouseDownEvent {
        position: on,
        click_count: 2,
        ..gpui::MouseDownEvent::default()
    });
    cx.update(|window, cx| {
        assert_eq!(terminal.read(cx).gestures(cx), (false, true, true));
        let mark = Mark::take(cx);
        set.update(cx, |set, cx| {
            set.choose(Some("t1".into()), &mark, window, cx)
        });
        assert_eq!(terminal.read(cx).gestures(cx), (false, false, true));
    });
    settle(cx);
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("hello"));
}

/// Leave session a for b and come back, each by a choice that presses no mouse button, as the quick switcher makes it.
/// `away` runs while b is shown. A prompt on its way keeps a's set mounted meanwhile, so the terminal that comes back
/// is the one that was left; without that premise there would be nothing for a held press to survive in.
fn leave_and_return(
    window: &mut Window<'_>,
    view: &WeakEntity<crate::direct_agent::DirectAgentView>,
    away: impl FnOnce(&mut VisualTestContext),
) {
    let set = window.set();
    let choose = |key: &'static str, cx: &mut VisualTestContext| {
        cx.update(|_, cx| crate::session_list::selection::choose(key, cx));
        settle(cx);
        let open = cx.update(|_, cx| crate::local_state::selected(cx));
        assert_eq!(open.as_deref(), Some(key), "the premise: {key} is open");
    };
    choose("b", window.cx);
    assert!(
        still_holds(window, view),
        "the premise: a's set stays mounted out of view"
    );
    away(window.cx);
    choose("a", window.cx);
    assert_eq!(window.set(), set, "the premise: the same set came back");
}

/// A shell tab beside a direct agent whose prompt is on its way, live and shown with `text` on its first row, and a
/// point inside that text.
fn shell_beside_a_pending_prompt<'a>(
    cx: &'a mut TestAppContext,
    text: &str,
) -> (
    Window<'a>,
    WeakEntity<crate::direct_agent::DirectAgentView>,
    Entity<AttachedTerminal>,
    Point<Pixels>,
) {
    let (mut window, _, view) = sent_while_starting_beside(cx, &["t1"]);
    window.go_live(window.stream_of(Some("t1")), text);
    let set = window.set();
    let terminal = window.cx.update(|window, cx| {
        let mark = Mark::take(cx);
        set.update(cx, |set, cx| {
            set.choose(Some("t1".into()), &mark, window, cx)
        });
        set.read(cx).shown().expect("a live terminal").clone()
    });
    settle(window.cx);
    let on = window.node("terminal-grid").unwrap().bounds.origin
        + gpui::point(gpui::px(24.), gpui::px(14.));
    (window, view, terminal, on)
}

/// With Skip session confirmations on, leave session a with its shell tab t1 shown and its set parked, let b show, and
/// come back: a's strip is drawn again, as it was left, but that frame is not on screen yet.
fn return_to_an_unshown_tab(cx: &mut TestAppContext) -> Window<'_> {
    let (mut window, view, _, _) = shell_beside_a_pending_prompt(cx, "shell");
    window.cx.update(|_, cx| push_skips_undrawn(true, cx));
    settle(window.cx);
    test_support::show_next_frame(window.cx);
    assert_eq!(
        window.strip_on_screen(),
        Some(Some(("t1".to_owned(), true))),
        "the premise: t1 is on screen"
    );
    leave_and_return(&mut window, &view, test_support::show_next_frame);
    assert_eq!(
        window.strip_on_screen(),
        None,
        "the returning frame is drawn, not on screen"
    );
    deletes_sent(&mut window);
    window
}

/// Press the close-tab shortcut of either platform against the frame last drawn, shown or not: nothing may be asked or
/// sent.
fn assert_close_shortcuts_do_nothing(window: &mut Window) {
    window.cx.dispatch_action(crate::actions::CloseTerminalTab);
    settle(window.cx);
    type_mac_cmd_w(window);
    assert_eq!(window.questions(), (None, 0), "nothing asked");
    assert_eq!(deletes_sent(window), [""; 0], "nothing sent");
}

/// R-M0DN7, R-TS3VJ: a parked set usually comes back exactly as it was left, so the close shortcut used to count its
/// tab as on screen already. Farhelm can also switch back by itself, when the open session is deleted elsewhere, so a
/// press meant for that session could end a shell, and everything it runs, before the user saw it again.
///
/// Specified: with confirmations skipped and t1 shown, leave a for b and return. Before the returning frame is on
/// screen, Close terminal tab and the Mac's Cmd+W each ask nothing and send nothing, and showing the frame replays
/// neither. After that, Close terminal tab closes t1.
#[gpui::test]
fn the_close_shortcut_waits_for_a_parked_sessions_tab_to_be_shown_again(cx: &mut TestAppContext) {
    let mut window = return_to_an_unshown_tab(cx);
    assert_close_shortcuts_do_nothing(&mut window);

    test_support::show_next_frame(window.cx);
    assert_eq!(deletes_sent(&mut window), [""; 0], "nothing replayed");
    window.cx.dispatch_action(crate::actions::CloseTerminalTab);
    settle(window.cx);
    assert_eq!(deletes_sent(&mut window), ["/api/sessions/a/tabs/t1"]);
}

/// R-M0DN7: over an inert strip the user can see, the Mac's Cmd+W deletes the session. A session can also become
/// unavailable while its returning frame is not on screen yet, and the user has then seen neither the tab nor the card,
/// so the press must not start that Delete. Specified: as above, but a's host stops answering before the returning
/// frame shows; both shortcuts then ask nothing and send nothing. Once the frame shows, Cmd+W asks the Delete question.
#[gpui::test]
fn the_close_shortcut_does_nothing_when_a_returning_session_becomes_unavailable(
    cx: &mut TestAppContext,
) {
    let mut window = return_to_an_unshown_tab(cx);
    push_direct_a(&mut window, |row| {
        row["tabs"] = json!([{ "id": "t1" }]);
        row["stale"] = json!(true);
    });
    let set = window.set();
    assert!(
        window.cx.update(|_, cx| set.read(cx).is_inert()),
        "the premise: a became unavailable"
    );
    assert_eq!(window.strip_on_screen(), None, "the premise: not shown yet");
    assert_close_shortcuts_do_nothing(&mut window);

    test_support::show_next_frame(window.cx);
    type_mac_cmd_w(&mut window);
    assert_asks_to_delete(&mut window);
}

/// Switching sessions hides a shell tab as switching tabs does, whenever the session left behind stays mounted for its
/// agent's submitted work. The hidden tab misses the drag away and the release, so a link press that outlived the
/// switch would open the link on return, with no preview of its target (R-DVRZ1, R-Y6G4A). Specified: with a link in
/// a's shell tab pressed and held, leaving for b drops the press and its selection at once; dragging there, coming back
/// and releasing on the link opens nothing; a fresh click opens the link.
#[gpui::test]
fn leaving_the_session_cancels_a_shell_tabs_link_press(cx: &mut TestAppContext) {
    use gpui::{MouseButton::Left, point, px};

    let (mut window, view, terminal, on) = shell_beside_a_pending_prompt(cx, REPLY_URL);
    let (away, plain) = (on + point(px(40.), px(0.)), Modifiers::none());
    let gestures = |cx: &mut VisualTestContext| cx.update(|_, cx| terminal.read(cx).gestures(cx));
    window.cx.simulate_mouse_move(on, None, plain);
    window.cx.simulate_mouse_down(on, Left, plain);
    assert_eq!(
        gestures(window.cx),
        (true, true, true),
        "the premise: the press is held on the link"
    );
    leave_and_return(&mut window, &view, |cx| {
        assert_eq!(gestures(cx), (false, false, false));
        cx.simulate_mouse_move(away, Some(Left), plain);
    });
    let cx = window.cx;
    cx.simulate_mouse_up(on, Left, plain);
    settle(cx);
    assert_eq!(cx.opened_url(), None);
    cx.simulate_click(on, plain);
    assert_eq!(cx.opened_url().as_deref(), Some(REPLY_URL));
}

/// The same switch must abandon a selection still being dragged. The hidden tab never sees the button go up, so the
/// first move after coming back would end the drag there and copy it over whatever the user copied meanwhile
/// (R-DVRZ1). Specified: with "hello" being dragged over in a's shell tab, leaving for b drops the selection; after
/// something else is copied and the user comes back, moving with no button held leaves the clipboard alone and nothing
/// selected.
#[gpui::test]
fn leaving_the_session_abandons_a_shell_tabs_selection_drag(cx: &mut TestAppContext) {
    use gpui::{MouseButton::Left, point, px};

    let (mut window, view, terminal, on) = shell_beside_a_pending_prompt(cx, "hello world");
    let (along, plain) = (on + point(px(40.), px(0.)), Modifiers::none());
    let gestures = |cx: &mut VisualTestContext| cx.update(|_, cx| terminal.read(cx).gestures(cx));
    window.cx.simulate_mouse_down(on, Left, plain);
    window.cx.simulate_mouse_move(along, Some(Left), plain);
    assert_eq!(
        gestures(window.cx),
        (false, true, true),
        "the premise: text is being dragged over"
    );
    leave_and_return(&mut window, &view, |cx| {
        assert_eq!(gestures(cx), (false, false, false));
        cx.write_to_clipboard(gpui::ClipboardItem::new_string("since".into()));
    });
    let cx = window.cx;
    cx.simulate_mouse_move(on, None, plain);
    settle(cx);
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("since"));
    assert_eq!(gestures(cx), (false, false, false));
}

/// A word a double-click selected is finished at the press, so leaving the session before the release copies it, as
/// leaving the tab does ([`a_tab_switch_copies_a_word_double_clicked_and_still_held`]). Specified: a double-click held
/// on "hello" in a's shell tab, then a switch to b, puts "hello" on the clipboard while b is still shown, and the word
/// is still selected on return.
#[gpui::test]
fn leaving_the_session_copies_a_word_double_clicked_and_still_held(cx: &mut TestAppContext) {
    let (mut window, view, terminal, on) = shell_beside_a_pending_prompt(cx, "hello world");
    let gestures = |cx: &mut VisualTestContext| cx.update(|_, cx| terminal.read(cx).gestures(cx));
    window
        .cx
        .write_to_clipboard(gpui::ClipboardItem::new_string("before".into()));
    window.cx.simulate_event(gpui::MouseDownEvent {
        position: on,
        click_count: 2,
        ..gpui::MouseDownEvent::default()
    });
    assert_eq!(
        gestures(window.cx),
        (false, true, true),
        "the premise: the word is selected and the button held"
    );
    leave_and_return(&mut window, &view, |cx| {
        let copied = cx.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(copied.as_deref(), Some("hello"));
    });
    assert_eq!(gestures(window.cx), (false, false, true));
}

/// A press can reach the transcript's old listeners after the choice but before the shell paints.
/// It must neither start a gesture nor clear the rows the user already selected for Copy.
#[gpui::test]
fn a_late_press_on_a_hidden_transcript_leaves_the_selection_alone(cx: &mut TestAppContext) {
    use gpui::{MouseButton::Left, point, px};

    let (mut window, view, on) = direct_with_link(cx);
    let along = on + point(px(40.), px(0.));
    let copies =
        |cx: &mut VisualTestContext| cx.update(|_, cx| crate::components::clipboard_writes(cx));
    let before = copies(window.cx);
    window.cx.simulate_mouse_down(on, Left, Modifiers::none());
    window
        .cx
        .simulate_mouse_move(along, Some(Left), Modifiers::none());
    window.cx.simulate_mouse_up(along, Left, Modifiers::none());
    settle(window.cx);
    let selected = copies(window.cx);
    assert_ne!(selected, before, "the completed drag copied the row");

    window.cx.simulate_mouse_move(on, None, Modifiers::none());
    settle(window.cx);
    assert!(
        drawn(window.cx, crate::direct_agent::view::VIEW_ID),
        "the late press must reach a frame that still shows the transcript"
    );
    assert_eq!(
        window.cx.update(|_, cx| view.read(cx).link_point(0, 0)),
        Some(on)
    );
    let set = window.set();
    window.cx.update(|w, cx| {
        let mark = Mark::take(cx);
        set.update(cx, |set, cx| set.choose(Some("t1".into()), &mark, w, cx));
        assert_eq!(set.read(cx).chosen(), Some("t1"));
        let [down, _] = test_support::click_at(on);
        w.dispatch_event(down, cx);
        assert_eq!(view.read(cx).pending_gestures(), (false, false));
    });
    settle(window.cx);
    window.cx.simulate_mouse_up(on, Left, Modifiers::none());
    keys(window.cx, tab_chords().0);
    assert_eq!(window.chosen(), None);
    assert!(
        window.cx.update(|w, cx| {
            view.read(cx)
                .composer_focus(cx)
                .is_some_and(|focus| focus.is_focused(w))
        }),
        "the editor has focus for Copy"
    );
    keys(
        window.cx,
        if cfg!(target_os = "macos") {
            "cmd-c"
        } else {
            "ctrl-shift-c"
        },
    );
    assert_ne!(
        copies(window.cx),
        selected,
        "Copy still has the selected row"
    );
}

/// A chat normally gets attachments as chips. Once a shell tab closes, though, the chat can be the only place
/// to copy a path the shell couldn't take. It must inherit the raw path along with the escaped message.
#[gpui::test]
fn a_chat_copies_the_path_left_by_a_closed_shell(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let (mut window, agents) = open_direct_with(cx, direct_snapshot(&["t1"]), Some(handle));
    attach_direct(&mut window, &agents, 0);
    let answer = pending_upload_in_first_tab(&mut window, &mut transfers);
    let shell = window.stream_of(Some("t1"));
    window.opened.borrow_mut()[shell].0.drop_link();
    settle(window.cx);
    assert_eq!(window.phase(shell), FakePhase::Reconnecting);
    let path = "/a\u{202e}b";
    answer.answer(Ok(path.into()));
    settle(window.cx);
    let shown = window.upload_lines(Some("t1"));
    assert_eq!(shown.len(), 1);
    assert!(shown[0].contains("/a<U+202E>b"));

    push_direct_tabs(&mut window, &[]);
    assert_eq!(window.phase(shell), FakePhase::Closed);
    assert_eq!(window.chosen(), None);
    let set = window.set();
    assert!(
        window
            .cx
            .update(|_, cx| set.read(cx).main().direct_agent().is_some())
    );
    assert_eq!(
        test_support::label(window.cx, attachments::STRIP_ID).as_deref(),
        Some(shown[0].as_ref())
    );
    click(window.cx, "terminal-attachment-copy-0");
    assert_eq!(
        window
            .cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(path)
    );
}

/// R-6YTCT, R-P79B4: upload notices an old view left go to what the pane ends up showing once a remembered tab's
/// restore settles. In a direct agent's session that is a shell tab, and the direct-agent surface, which now has
/// attachments of its own, must not take them while hidden: an interruption shown on a surface nobody sees is one the
/// user never learns of.
///
/// Specified: with session a a direct agent's, its shell tab t1 chosen and an upload in flight there, a connection reset
/// restores t1; while t1 attaches, neither t1 nor the direct-agent surface shows anything; once t1 is live, t1 shows the
/// interrupted upload and the direct-agent surface still shows nothing.
#[gpui::test]
fn a_direct_agent_sessions_restored_tab_takes_the_carried_upload_notice(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let (mut window, agents) = open_direct_with(cx, direct_snapshot(&["t1"]), Some(handle));
    attach_direct(&mut window, &agents, 0);
    let answer = pending_upload_in_first_tab(&mut window, &mut transfers);
    window.helm.break_channel();
    settle(window.cx);
    assert!(answer.abandoned(), "the old tab's upload was interrupted");
    let first = window.opened.borrow().len();
    window.helm.connect(direct_snapshot(&["t1"]));
    settle(window.cx);
    let shell = window.reopened_stream(first, Some("t1"));
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert_eq!(window.phase(shell), FakePhase::Attaching);
    let surface_lines = |window: &mut Window<'_>| {
        let set = window.set();
        window.cx.update(|_, cx| {
            set.read(cx)
                .main()
                .direct_agent()
                .expect("the premise: the main surface is the direct-agent view")
                .read(cx)
                .attachment_lines(cx)
        })
    };
    assert!(window.upload_lines(Some("t1")).is_empty());
    assert!(surface_lines(&mut window).is_empty());
    window.go_live(shell, "shell terminal");
    let lines = window.upload_lines(Some("t1"));
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains("Attaching Cargo.toml was interrupted"),
        "{lines:?}"
    );
    assert!(
        surface_lines(&mut window).is_empty(),
        "the hidden direct-agent surface took nothing"
    );
}

/// R-GB343: the main surface follows the agent's kind, and the set can be made before its session's row says what
/// that is (a session opened before its first row is listed starts on a terminal). When the row then names a directly
/// integrated agent, the set must make the direct-agent surface and let the terminal's stream go, or the session
/// would show a terminal its agent never writes to.
///
/// Specified: with session a first listed as a terminal agent's, its agent terminal's stream is open and no
/// direct-agent stream is; a push of a's row naming Antigravity (Farhelm) makes the main surface the direct-agent view,
/// opens one direct-agent stream for session a, and closes the agent terminal's stream. The push stands in for the row
/// listed late: both reach the set through the same row update (`follow_tabs`).
#[gpui::test]
fn a_row_naming_a_direct_agent_after_the_set_was_made_rebuilds_its_main_surface(
    cx: &mut TestAppContext,
) {
    let (mut window, agents) = open_direct_with(cx, snapshot(&[]), None);
    let terminal = window.stream_of(None);
    assert!(
        agents.borrow().is_empty(),
        "the premise: no direct-agent stream yet"
    );
    let mut direct = row("a", &[]);
    direct.value["agent_kind"] = json!("antigravity-acp");
    direct.value["launch"]["selection"]["harness"] = json!("antigravity-acp");
    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["a", "b"], 2, false),
        upsert: vec![direct],
        remove: Vec::new(),
    });
    settle(window.cx);
    let set = window.set();
    assert!(
        window
            .cx
            .update(|_, cx| set.read(cx).main().direct_agent().is_some()),
        "the main surface is the direct-agent view"
    );
    assert_eq!(agents.borrow().len(), 1, "one direct-agent stream opened");
    assert_eq!(agents.borrow()[0].1.session, "a");
    assert_eq!(
        window.phase(terminal),
        FakePhase::Closed,
        "the agent terminal's stream closed"
    );
}

/// R-Q52B9, R-XJGTX (with R-WQ1JJ, R-1G35Z): a direct agent's surface counts as an open terminal for the text size
/// shortcut, and its transcript and editor are drawn at the terminal text size. A direct agent's session may have no
/// shell tab at all; the shortcut must still step the size there, the transcript must follow it, and the chord must not
/// type into the prompt editor.
///
/// Specified: with session a a direct agent's, no shell tab, and its editor focused, the platform's Larger chord sends
/// `terminal_text_size: 15`, the direct-agent surface draws at 15 points, and the editor stays empty.
#[gpui::test]
fn the_text_size_shortcut_steps_a_direct_agent_session_with_no_shell_tab(cx: &mut TestAppContext) {
    let larger = if cfg!(target_os = "macos") {
        "cmd-shift-="
    } else {
        "ctrl-shift-="
    };
    let (mut window, agents) = open_direct(cx, &[]);
    attach_direct(&mut window, &agents, 0);
    let set = window.set();
    let view = window.cx.update(|_, cx| {
        set.read(cx)
            .main()
            .direct_agent()
            .cloned()
            .expect("the premise: the main surface is the direct-agent view")
    });
    choose_direct(&mut window, &view);
    assert!(
        window
            .cx
            .update(|_, cx| crate::terminal::text_size::open_terminals(cx).is_empty()),
        "the premise: no terminal is open"
    );
    window.helm.commands();
    keys(window.cx, larger);
    let writes: Vec<_> = window
        .helm
        .commands()
        .into_iter()
        .filter(|command| {
            command.method == farhelm_helm_client::Method::Put && command.path == "/api/preferences"
        })
        .filter_map(|command| command.body)
        .collect();
    assert_eq!(writes, [json!({ "terminal_text_size": 15 })]);
    test_support::redraw(window.cx);
    assert_eq!(
        window.cx.update(|_, cx| view.read(cx).text_size().points()),
        15,
        "the transcript follows the size"
    );
    assert_eq!(
        window.cx.update(|_, cx| view
            .read(cx)
            .composer_state()
            .map(|editor| editor.text(cx).to_string())),
        Some(String::new()),
        "the chord typed nothing into the editor"
    );
}

// ---- A key held while focus moves into an agent -------------------------------------------------------------------

/// Put focus on `session`'s row with the keyboard, as a user who Tabs to it does, from the actions button beside it.
fn focus_row(window: &mut Window<'_>, menu: &'static str, chord: &str, row: &str) {
    window
        .cx
        .update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    click(window.cx, menu);
    keys(window.cx, "escape");
    keys(window.cx, chord);
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some(row),
        "the premise: focus is on the row"
    );
}

/// Why this matters: opening a session from its row with Enter puts focus in its terminal at once, so holding that Enter
/// a little too long used to submit whatever draft the agent's prompt held (R-TJPYT, R-CAC7H).
///
/// Specified: with a open and focus on b's row, Enter opens b and focuses its terminal. Repeats of that Enter send b's
/// terminal nothing, once it is live too. After the release a fresh Enter reaches it at once, and so does its repeat.
#[gpui::test]
fn enter_held_on_a_session_row_types_nothing_into_the_terminal_it_opens(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&[]));
    let agent = window.stream_of(None);
    window.go_live(agent, "agent a");
    focus_row(&mut window, "session-menu-a", "tab", "session-row-b");

    test_support::press(window.cx, "enter", false);
    let b = window
        .opened
        .borrow()
        .iter()
        .position(|(_, attach)| attach.session == "b")
        .expect("Enter opened b");
    window.go_live(b, "agent b");
    assert!(
        test_support::terminal_focused(window.cx),
        "the premise: b's terminal has focus"
    );
    window.received(b);
    test_support::press(window.cx, "enter", true);
    test_support::press(window.cx, "enter", true);
    assert!(!window.typed_into(b), "no repeat reached b's agent");

    test_support::release(window.cx, "enter");
    test_support::press(window.cx, "enter", false);
    assert!(window.typed_into(b), "a fresh Enter counts at once");
    test_support::press(window.cx, "enter", true);
    assert!(window.typed_into(b), "and so does its own repeat");
}

/// Why this matters: losing the helm's connection throws the terminals away and forgets what held a key back until then
/// (a dictation chord, a launch sequence), and once it is back a new terminal takes focus by itself. A key still down
/// from before used to type into it (R-TJPYT, R-6VHWT). A plain letter stands in for all of them here: the check asks
/// only where the key went down, not what it was doing there.
///
/// Specified: with a letter pressed in a's terminal and held, the connection breaks and comes back, and a's new
/// terminal has focus. The letter's repeats send it nothing, and a fresh press types.
#[gpui::test]
fn a_key_held_through_a_reconnect_reaches_no_terminal(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&[]));
    window.go_live(0, "agent");
    test_support::press(window.cx, "x", false);
    assert!(window.typed_into(0), "the premise: the letter was typed");

    window.helm.break_channel();
    settle(window.cx);
    let first = window.opened.borrow().len();
    window.helm.connect(snapshot(&[]));
    settle(window.cx);
    let again = window.reopened_stream(first, None);
    window.go_live(again, "agent");
    assert!(
        test_support::terminal_focused(window.cx),
        "the premise: the new terminal has focus"
    );
    window.received(again);
    test_support::press(window.cx, "x", true);
    test_support::press(window.cx, "x", true);
    assert!(!window.typed_into(again), "no repeat reached the agent");
    test_support::release(window.cx, "x");
    test_support::press(window.cx, "x", false);
    assert!(window.typed_into(again), "a fresh press counts at once");
}

/// Why this matters: the tab chords are meant to be held, stepping from tab to tab (R-T9ZRX), and each step moves focus
/// into another terminal. The guard against a key held since before focus moved must not end the walk after one step,
/// nor let any of it into a terminal on the way.
///
/// Specified: with the agent terminal and tabs t1 to t3 live, the next-tab chord pressed on the agent terminal and held
/// shows t1, t2, t3 and the agent terminal again, one per event, and none of the terminals receives anything typed.
#[gpui::test]
fn a_held_tab_chord_walks_from_terminal_to_terminal(cx: &mut TestAppContext) {
    let (_, next) = tab_chords();
    let mut window = open(cx, snapshot(&["t1", "t2", "t3"]));
    let streams = [None, Some("t1"), Some("t2"), Some("t3")].map(|tab| window.stream_of(tab));
    for stream in streams {
        window.go_live(stream, "ready");
        window.received(stream);
    }
    assert!(
        test_support::terminal_focused(window.cx),
        "the premise: the agent terminal has focus"
    );
    for (step, shown) in [Some("t1"), Some("t2"), Some("t3"), None]
        .into_iter()
        .enumerate()
    {
        test_support::press(window.cx, next, step > 0);
        assert_eq!(window.chosen().as_deref(), shown, "step {step}");
        assert!(test_support::terminal_focused(window.cx), "step {step}");
    }
    for stream in streams {
        assert!(!window.typed_into(stream), "stream {stream} got a key");
    }
}

/// Why this matters: a directly integrated agent's prompt editor keeps the user's draft between visits, and a request
/// may be waiting when the user arrives. Enter held on the session's row must neither send the one nor approve the other
/// (R-TJPYT, R-N40W8). The editor itself refuses a held Enter too, so this also holds two keys it would take: a held
/// Backspace would delete the draft and a held letter would run on into it.
///
/// For a session with a kept draft and one where a request arrived while hidden, Enter on
/// the row opens the session with focus in its editor, and its repeats send the agent nothing. Backspace and a letter
/// pressed on the row and held while the app moves focus into the editor leave the draft as it was. A fresh Enter sends
/// the draft in the first case and leaves the request alone in the second, even when Alt+1 can answer it.
#[gpui::test]
fn enter_held_on_a_direct_agents_row_neither_sends_nor_answers(cx: &mut TestAppContext) {
    use crate::direct_agent::{tests::three_way_ask, view::ASK_GUARD};
    use crate::focus_tests::held;
    use farhelm_proto::direct_agent::{DirectAgentInput, DirectAgentOutput};

    for draft in [Some("d"), None] {
        // An app for each case: the prompt the first one sends would keep its surface parked for the second.
        let mut app = cx.new_app();
        let (mut window, agents) = open_direct(&mut app, &[]);
        attach_direct(&mut window, &agents, 0);
        let surface = |window: &mut Window<'_>| {
            let set = window.set();
            window
                .cx
                .update(|_, cx| set.read(cx).main().direct_agent().cloned())
                .expect("the premise: a's surface is open")
        };
        let view = surface(&mut window);
        choose_direct(&mut window, &view);
        drop(view);
        if let Some(draft) = draft {
            keys(window.cx, draft);
        }
        click(window.cx, "session-row-b");
        settle(window.cx);
        assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Attached);
        if draft.is_none() {
            let request = DirectAgentOutput::PermissionRequested(three_way_ask("r1", None));
            agent_says(&mut window, &agents, 0, vec![request]);
            test_support::advance(window.cx, ASK_GUARD * 2);
        }
        focus_row(&mut window, "session-menu-a", "shift-tab", "session-row-a");

        test_support::press(window.cx, "enter", false);
        assert_eq!(agents.borrow().len(), 1, "the same stream");
        {
            let view = surface(&mut window);
            assert!(window.cx.update(|w, cx| {
                view.read(cx)
                    .composer_focus(cx)
                    .is_some_and(|focus| focus.is_focused(w))
            }));
        }
        test_support::show_next_frame(window.cx);
        test_support::advance(window.cx, ASK_GUARD * 2);
        assert_eq!(sent_inputs(&agents, 0), [], "opening the session");
        test_support::press(window.cx, "enter", true);
        test_support::press(window.cx, "enter", true);
        assert_eq!(sent_inputs(&agents, 0), [], "{draft:?}: the repeats");
        test_support::release(window.cx, "enter");

        if let Some(draft) = draft {
            let view = surface(&mut window);
            for key in ["backspace", "x"] {
                focus_row(&mut window, "session-menu-a", "shift-tab", "session-row-a");
                keys(window.cx, key);
                choose_direct(&mut window, &view);
                assert!(!held(window.cx, key), "held {key} goes no further");
                assert!(!held(window.cx, key), "nor does its next repeat");
                let text = window.cx.update(|_, cx| {
                    let editor = view.read(cx).composer_state()?;
                    Some(editor.text(cx).to_string())
                });
                assert_eq!(text.as_deref(), Some(draft), "held {key} edited the draft");
            }
        }

        test_support::press(window.cx, "enter", false);
        if draft.is_none() {
            assert_eq!(sent_inputs(&agents, 0), [], "a fresh Enter in chat");
            test_support::release(window.cx, "enter");
            keys(window.cx, "alt-1");
        }
        let sent = sent_inputs(&agents, 0);
        match (draft, sent.as_slice()) {
            (Some(draft), [DirectAgentInput::SendPrompt { text, .. }]) => assert_eq!(text, draft),
            (None, [DirectAgentInput::RespondPermission { option_id, .. }]) => {
                assert_eq!(option_id, "o-once");
            }
            _ => panic!("{draft:?}: unexpected input {sent:?}"),
        }
        app.quit();
    }
}

/// Why this matters: Tab held to walk through a session's window must not walk on out of the prompt editor, where Tab
/// can complete a command, but must still get there through the surface's other stops, which share the surface's key
/// context (R-TJPYT, R-7Q1B1). Held arrows recall earlier prompts in the editor, so they stop there as well.
///
/// Specified: with focus two stops before a direct agent's prompt editor, Tab goes to the transcript, its first repeat
/// to the editor, and further repeats leave focus there. Up held since before focus came to the editor recalls nothing,
/// while a fresh Up recalls the prompt sent before. A fresh Tab goes on.
#[gpui::test]
fn tab_held_into_a_prompt_editor_stops_there(cx: &mut TestAppContext) {
    let (mut window, agents) = open_direct(cx, &["t1"]);
    attach_direct(&mut window, &agents, 0);
    let set = window.set();
    let view = window
        .cx
        .update(|_, cx| set.read(cx).main().direct_agent().cloned())
        .expect("the premise: a's surface is open");
    choose_direct(&mut window, &view);
    let draft = |window: &mut Window<'_>| {
        window.cx.update(|_, cx| {
            view.read(cx)
                .composer_state()
                .map(|editor| editor.text(cx).to_string())
        })
    };
    let editor = test_support::focused_id(window.cx);
    keys(window.cx, "h i enter");
    assert_eq!(
        sent_prompts(&agents, 0),
        ["hi"],
        "the premise: a prompt went"
    );

    keys(window.cx, "shift-tab");
    test_support::press(window.cx, "up", false);
    choose_direct(&mut window, &view);
    test_support::press(window.cx, "up", true);
    assert_eq!(
        draft(&mut window).as_deref(),
        Some(""),
        "held Up recalls nothing"
    );
    test_support::press(window.cx, "up", false);
    assert_eq!(draft(&mut window).as_deref(), Some("hi"), "a fresh Up does");
    test_support::press(window.cx, "down", false);

    keys(window.cx, "shift-tab shift-tab");
    test_support::press(window.cx, "tab", false);
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some(crate::direct_agent::view::TRANSCRIPT_STOP_ID),
        "the press goes to the transcript"
    );
    for _ in 0..3 {
        test_support::press(window.cx, "tab", true);
        assert_eq!(test_support::focused_id(window.cx), editor);
    }
    test_support::press(window.cx, "tab", false);
    assert_ne!(
        test_support::focused_id(window.cx),
        editor,
        "a fresh Tab goes on"
    );
}

/// Put focus on the sidebar's actions button for session a, for a walk with [`walk_back_to`].
fn focus_sidebar(window: &mut Window<'_>) {
    click(window.cx, "session-menu-a");
    keys(window.cx, "escape");
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("session-menu-a"),
        "the premise: focus is in the sidebar"
    );
}

/// Shift+Tab until `id` has focus. Backwards, and from the sidebar ([`focus_sidebar`]), because a live terminal keeps
/// Tab for its program, so a walk that enters one never leaves it: from the sidebar the walk goes up to the banners and
/// then round to what is drawn after the session pane.
fn walk_back_to(window: &mut Window<'_>, id: &str) {
    for _ in 0..80 {
        if test_support::focused_id(window.cx).as_deref() == Some(id) {
            return;
        }
        keys(window.cx, "shift-tab");
    }
    panic!("Shift+Tab never reached {id}");
}

/// Hold `key`, already down since before focus came home, for two more repeats, then press it afresh. Panics unless
/// a's agent terminal (stream 0) holds focus, gets nothing from the repeats, and gets the fresh press at once.
fn only_a_fresh_press_arrives(window: &mut Window<'_>, key: &'static str, case: &str) {
    assert!(
        test_support::terminal_focused(window.cx),
        "the premise: {case}: focus went home to the terminal"
    );
    assert!(
        !window.typed_into(0),
        "the premise: {case}: nothing reached the agent before the repeats"
    );
    test_support::press(window.cx, key, true);
    test_support::press(window.cx, key, true);
    assert!(!window.typed_into(0), "{case}: a repeat reached the agent");
    test_support::release(window.cx, key);
    test_support::press(window.cx, key, false);
    assert!(window.typed_into(0), "{case}: a fresh press counts at once");
    test_support::release(window.cx, key);
}

/// Why this matters: a control outside any dialog that goes away when it is pressed leaves focus to go home on its own,
/// with no layer closing to arm a guard. The rest of a held Enter then went to the session's agent, where it could send
/// a half-written draft or accept a prompt (R-S0XCJ, R-TJPYT). The user is not made to wait for it: the accepted gap in
/// R-S0XCJ is for new presses, which count at once.
///
/// Specified, with a's agent terminal as home and nothing open over the page: Enter on Clear of the marked sessions'
/// bar, on a notice's Dismiss, and on Deny of an approval reached from the terminal (R-EN4P4)
/// takes the control away and moves focus to the terminal. The repeats of that Enter reach nothing, and a fresh Enter
/// reaches the agent.
#[gpui::test]
fn enter_held_on_a_control_that_vanishes_reaches_nothing(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::{push, stop, waiting};
    let mut state = snapshot(&[]);
    state.push(waiting(&[]));
    let mut window = open(cx, state);
    window.go_live(0, "agent");
    window
        .cx
        .update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));

    mark_b(&mut window);
    walk_back_to(&mut window, CLEAR_MARKED);
    test_support::press(window.cx, "enter", false);
    assert!(!drawn(window.cx, CLEAR_MARKED), "the premise: Clear went");
    only_a_fresh_press_arrives(&mut window, "enter", "Clear");

    window
        .cx
        .update(|_, cx| notices::post(Notice::ConnectionLost, cx));
    settle(window.cx);
    focus_sidebar(&mut window);
    walk_back_to(&mut window, "notice-dismiss-ConnectionLost");
    test_support::press(window.cx, "enter", false);
    assert!(
        window.cx.update(|_, cx| notices::posted(cx)).is_empty(),
        "the premise: Enter dismissed the notice"
    );
    only_a_fresh_press_arrives(&mut window, "enter", "Dismiss");

    push(&mut window.helm, &[stop("r", "box")], &[]);
    settle(window.cx);
    test_support::advance(window.cx, crate::approvals::answers::ARM_DELAY);
    // Enter from the terminal so that it's the control at risk when the request goes away.
    assert!(test_support::terminal_focused(window.cx));
    keys(window.cx, crate::actions::FOCUS_APPROVAL_CHORD);
    assert_eq!(
        test_support::focused_id(window.cx).as_deref(),
        Some("approval-r-from-copy")
    );
    crate::approvals::region_tests::tab_to(window.cx, "approval-r-answer-deny");
    window.helm.commands();
    test_support::press(window.cx, "enter", false);
    assert!(
        window
            .helm
            .commands()
            .iter()
            .any(|command| command.path == "/api/approvals/r"),
        "the premise: Enter answered the request"
    );
    push(&mut window.helm, &[], &["r"]);
    settle(window.cx);
    only_a_fresh_press_arrives(&mut window, "enter", "Deny");
}

/// The marked sessions' bar's Clear.
const CLEAR_MARKED: &str = "session-marked-clear";

/// Mark session b with a modified click on its row, which brings up the bar with [`CLEAR_MARKED`].
fn mark_b(window: &mut Window<'_>) {
    let at = test_support::center(window.cx, "session-row-b");
    let marks = window.cx.update(|_, cx| Modifiers::secondary_key(cx));
    window.cx.simulate_click(at, marks);
    settle(window.cx);
    assert!(
        drawn(window.cx, CLEAR_MARKED),
        "the premise: b is marked and the bar shows"
    );
}

/// Why this matters: a control can also go because of something the user did not do, such as the helm dropping the
/// session it was about, while the user holds a key on it for a reason of its own. Nothing about the key's own handling
/// moved focus then, so a guard set by the press's action would miss it (R-S0XCJ).
///
/// Specified: with focus on Clear of the marked sessions' bar and a letter held there, the one marked session leaves the
/// list, the bar goes and focus goes home. The letter's repeats reach nothing, and a fresh press of it types into the
/// agent's terminal.
#[gpui::test]
fn a_key_held_on_a_control_an_update_takes_away_reaches_nothing(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&[]));
    window.go_live(0, "agent");
    mark_b(&mut window);
    walk_back_to(&mut window, CLEAR_MARKED);
    test_support::press(window.cx, "x", false);
    assert!(
        drawn(window.cx, CLEAR_MARKED),
        "the premise: the letter did nothing to Clear"
    );
    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["a"], 1, false),
        upsert: Vec::new(),
        remove: vec!["b".into()],
    });
    settle(window.cx);
    assert!(
        !drawn(window.cx, CLEAR_MARKED),
        "the premise: the bar went with b"
    );
    only_a_fresh_press_arrives(&mut window, "x", "a pushed update");
}

/// [`Window::push_tabs`] for a directly integrated agent's session: the row it pushes names an ordinary terminal agent,
/// which would replace the surface under test.
fn push_direct_tabs(window: &mut Window<'_>, tabs: &[&str]) {
    let row = direct_snapshot(tabs).swap_remove(0).entries.swap_remove(0);
    window.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing_meta(&["a", "b"], 2, false),
        upsert: vec![row],
        remove: Vec::new(),
    });
    settle(window.cx);
}

/// Why this matters: a shell tab can exit under a key the user is holding in it, and in a directly integrated agent's
/// session focus then goes to the prompt editor, where a held Backspace would delete a kept draft and a held letter
/// would run on into it (R-S0XCJ, R-Y35VV).
///
/// Specified: with a draft in a direct agent's editor, a letter is pressed in a shell tab and the tab exits. Focus goes
/// to the editor, and the key's repeats leave the draft as it was. A fresh press edits it at once. The same goes for
/// Backspace in a second tab.
#[gpui::test]
fn a_shell_tab_exiting_under_a_held_key_leaves_the_draft_alone(cx: &mut TestAppContext) {
    use crate::focus_tests::held;
    let (mut window, agents) = open_direct(cx, &[]);
    attach_direct(&mut window, &agents, 0);
    let set = window.set();
    let view = window
        .cx
        .update(|_, cx| set.read(cx).main().direct_agent().cloned())
        .expect("the premise: a's surface is open");
    let draft = |window: &mut Window<'_>| {
        window.cx.update(|_, cx| {
            let editor = view.read(cx).composer_state()?;
            Some(editor.text(cx).to_string())
        })
    };
    choose_direct(&mut window, &view);
    keys(window.cx, "d r a f t");

    for (tab, button, key, before, after) in [
        ("t1", T1_TAB, "x", "draft", "draftx"),
        ("t2", T2_TAB, "backspace", "draftx", "draft"),
    ] {
        push_direct_tabs(&mut window, &[tab]);
        let shell = window.stream_of(Some(tab));
        window.go_live(shell, "shell");
        click(window.cx, button);
        assert_eq!(window.chosen().as_deref(), Some(tab), "the premise");
        window.received(shell);
        keys(window.cx, key);
        assert!(
            window.typed_into(shell),
            "the premise: {key} went to the shell"
        );
        window.opened.borrow_mut()[shell]
            .0
            .detach(Some(DetachCode::TabClosed), "the shell exited");
        settle(window.cx);
        push_direct_tabs(&mut window, &[]);
        assert_eq!(window.chosen(), None, "the premise: the tab went");
        // Focus goes home to the surface, which hands it on to its editor with the frame after.
        test_support::redraw(window.cx);
        let editor = view.clone();
        assert!(
            window.cx.update(|window, cx| {
                editor
                    .read(cx)
                    .composer_state()
                    .is_some_and(|editor| editor.focus_handle(cx).is_focused(window))
            }),
            "the premise: focus went to the prompt editor"
        );
        assert!(!held(window.cx, key), "held {key} goes no further");
        assert!(!held(window.cx, key), "nor does its next repeat");
        assert_eq!(draft(&mut window).as_deref(), Some(before), "held {key}");
        keys(window.cx, key);
        assert_eq!(draft(&mut window).as_deref(), Some(after), "a fresh {key}");
    }
}

// ---- Beside the recovery card --------------------------------------------------------------------------------------

/// The recovery card's element id.
const CARD: &str = "session-interrupted-card";

/// Session a's row listing `tabs`, on a reachable host that has no terminal for its agent: what brings up the recovery
/// card (R-ZW3YM).
fn missing_row(tabs: &[&str]) -> KeyedEntry {
    let mut entry = row("a", tabs);
    entry.value["status"] = json!({"state": "exited", "exit_code": 0});
    entry.value["terminal_missing"] = json!(true);
    entry
}

/// `state` with session a listed as [`missing_row`] lists it.
fn with_missing_terminal(mut state: Vec<CollectionState>, tabs: &[&str]) -> Vec<CollectionState> {
    state[0].entries[0] = missing_row(tabs);
    state
}

impl Window<'_> {
    /// Push session a's row as [`missing_row`] lists it.
    fn push_missing(&mut self, tabs: &[&str]) {
        self.helm.push(CollectionChanges {
            collection: Collection::Sessions,
            meta: listing_meta(&["a", "b"], 2, false),
            upsert: vec![missing_row(tabs)],
            remove: Vec::new(),
        });
        settle(self.cx);
    }

    /// Whether focus is on the recovery card itself.
    fn card_focused(&mut self) -> bool {
        test_support::focused_id(self.cx).as_deref() == Some(CARD)
    }
}

/// R-S4T8H, R-KE5VJ, R-KGT1P: a shell tab outlives its agent's terminal, and a card over the whole pane kept the user
/// from a shell that was still running their work. The agent's own terminal must still not be dialed, since there is
/// none. Specified: a opened with its agent's terminal missing and t1 listed draws the strip and the card, with the
/// card focused, and opens one stream, for t1, before the user chooses it. Terminal 1 shows t1's terminal in the card's
/// place and a typed key reaches it; the tab shortcuts lead back to the card, which is focused again, and from there to
/// t1.
#[gpui::test]
fn a_shell_tab_works_beside_the_recovery_card(cx: &mut TestAppContext) {
    let (previous, next) = tab_chords();
    let mut window = open(cx, with_missing_terminal(snapshot(&["t1"]), &["t1"]));
    assert!(drawn(window.cx, STRIP_ID), "the strip stays");
    assert!(drawn(window.cx, CARD));
    assert!(window.card_focused());
    assert_eq!(window.tabs_attached(), [Some("t1".to_owned())]);

    click(window.cx, T1_TAB);
    assert!(!drawn(window.cx, CARD), "the shell is shown instead");
    window.go_live(0, "shell");
    window.received(0);
    keys(window.cx, "x");
    assert!(window.typed_into(0), "the shell takes typing");

    keys(window.cx, next);
    assert_eq!(window.chosen(), None);
    assert!(drawn(window.cx, CARD));
    assert!(window.card_focused(), "the card is home again");
    keys(window.cx, previous);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert!(!drawn(window.cx, CARD));
    assert!(!window.typed_into(0), "the shortcuts reach no shell");
    assert_eq!(window.tabs_attached().len(), 1, "nothing else attached");
}

/// Read the hover help actually displayed, including on an unavailable control. Moving away first
/// matters when a push changes the help for a button that's still under the pointer.
fn card_tab_help(window: &mut Window<'_>, id: &'static str) -> String {
    let away = test_support::center(window.cx, CARD);
    window.point_at(away);
    let at = test_support::center(window.cx, id);
    window.point_at(at);
    test_support::advance(window.cx, crate::layers::HOVER_DELAY);
    window
        .cx
        .update(|w, cx| crate::layers::shown_tooltip(w, cx))
        .unwrap_or_else(|| panic!("no hover help on {id}"))
        .text
        .to_string()
}

/// The main tab leads back to recovery while the session has no main terminal (R-S4T8H).
/// Both routes to that tab must say what is there and keep explaining the experimental chip.
#[gpui::test]
fn the_main_tab_describes_the_recovery_card_in_both_lists(cx: &mut TestAppContext) {
    use super::{AGENT_TAB_EXP_ID, ALL_TABS_AGENT_ID, ALL_TABS_ID};
    let ids = tab_ids(20);
    let tabs: Vec<_> = ids.iter().map(String::as_str).collect();
    let mut window = open(cx, with_missing_terminal(snapshot(&tabs), &tabs));
    for (mut entry, label, experimental) in [
        (row("a", &tabs), "Agent", false),
        (direct_row("a", &tabs), "Agent", true),
        (shell_session().tabs(tabs.len()).entry(), "Shell", false),
    ] {
        entry.value["status"] = json!({"state":"interrupted"});
        window.push_row(entry);
        assert!(drawn(window.cx, CARD));
        assert_eq!(
            test_support::label(window.cx, AGENT_TAB_ID).as_deref(),
            Some(label)
        );
        assert_eq!(drawn(window.cx, AGENT_TAB_EXP_ID), experimental);
        let expected = if experimental {
            "Show recovery options for this agent (experimental)"
        } else {
            "Show recovery options for this session"
        };
        assert_eq!(card_tab_help(&mut window, AGENT_TAB_ID), expected);
        click(window.cx, ALL_TABS_ID);
        assert_eq!(card_tab_help(&mut window, ALL_TABS_AGENT_ID), expected);
        keys(window.cx, "escape");
    }
}

/// Restart with… can accept a conversation even if plain Restart can't resume one. Conversely,
/// a retired launch's cached Resume offer says nothing about what this app can do (R-S4T8H).
#[gpui::test]
fn new_terminal_help_checks_both_ways_to_restart(cx: &mut TestAppContext) {
    let mut window = open(cx, with_missing_terminal(snapshot(&["t1"]), &["t1"]));
    for (fixture, restart, restart_with) in [
        (session("a").legacy_claude(true), true, false),
        (session("a").restart_offer("not_captured"), false, true),
        (
            session("a").cursor_agent().restart_offer("resume"),
            false,
            false,
        ),
        (shell_session(), false, false),
    ] {
        window.push_row(
            fixture
                .status(json!({"state":"interrupted"}))
                .tabs(1)
                .entry(),
        );
        assert!(drawn(window.cx, CARD));
        window.cx.update(|_, cx| {
            let store = crate::session::current_store(cx).expect("connected");
            let row = store
                .read(cx)
                .collections()
                .get::<farhelm_proto::ui_channel::SessionRow>("a")
                .expect("a is listed");
            assert_eq!(crate::session_list::restart::offered(row), restart);
            assert_eq!(
                crate::launcher::entry::restart_with_unavailable("a", cx).is_none(),
                restart_with
            );
        });
        let expected = if restart || restart_with {
            "Can't open a new shell tab until this session is running again"
        } else {
            "Can't open a new shell tab. This session isn't running and can't be restarted."
        };
        assert_eq!(card_tab_help(&mut window, super::ADD_ID), expected);
    }
}

/// R-M0DN7, R-HHQBD: a tab opens only beside a running main terminal, so New terminal would send a request the host
/// refuses. Specified: beside the card New terminal's help says that the session has to be running again, and neither
/// its press nor its shortcut sends anything, from the card or from a shown shell tab. Once the agent's terminal is
/// back, the shortcut sends one request.
#[gpui::test]
fn new_terminal_is_refused_beside_the_recovery_card(cx: &mut TestAppContext) {
    let mut window = open(cx, with_missing_terminal(snapshot(&["t1"]), &["t1"]));
    tab_requests(&mut window.helm);
    for shown in [AGENT_TAB_ID, T1_TAB] {
        click(window.cx, shown);
        click(window.cx, super::ADD_ID);
        keys(window.cx, crate::actions::NEW_TERMINAL_TAB_CHORD);
        assert_eq!(tab_requests(&mut window.helm), [], "with {shown} shown");
    }
    let add = test_support::center(window.cx, super::ADD_ID);
    window.point_at(add);
    test_support::advance(window.cx, crate::layers::HOVER_DELAY);
    let help = window
        .cx
        .update(|w, cx| crate::layers::shown_tooltip(w, cx))
        .map(|shown| shown.text.to_string());
    assert_eq!(
        help.as_deref(),
        Some("Can't open a new shell tab until this session is running again")
    );

    window.push_tabs(&["t1"]);
    keys(window.cx, crate::actions::NEW_TERMINAL_TAB_CHORD);
    assert_eq!(tab_requests(&mut window.helm).len(), 1);
}

/// R-S4T8H, R-75PZX: losing the agent's terminal must not take the shell the user is working in off the screen, and a
/// Restart must bring the agent back without a replay of that shell. Specified: with t1 shown and live, a push that
/// says a's terminal is missing closes the agent's stream alone, t1 stays shown and takes typing, and the main tab
/// shows the card. The card's Restart, answered, then attaches one new stream, for the agent and under the lease t1
/// attached with, takes the card away and focuses the new terminal, while t1 keeps the stream it had.
#[gpui::test]
fn a_shown_shell_tab_stays_as_the_agents_terminal_goes_and_comes_back(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    let (agent, t1) = (window.stream_of(None), window.stream_of(Some("t1")));
    window.go_live(agent, "agent");
    window.go_live(t1, "shell");
    click(window.cx, T1_TAB);

    window.push_missing(&["t1"]);
    assert_eq!(window.phase(agent), FakePhase::Closed);
    assert_eq!(window.phase(t1), FakePhase::Attached);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert!(!drawn(window.cx, CARD));
    window.received(t1);
    keys(window.cx, "x");
    assert!(window.typed_into(t1), "the shell goes on");

    click(window.cx, AGENT_TAB_ID);
    assert!(drawn(window.cx, CARD));
    tab_requests(&mut window.helm);
    click(window.cx, "session-card-restart");
    let (id, _) = test_support::one_command(
        &mut window.helm,
        farhelm_helm_client::Method::Post,
        "/api/sessions/a/restart",
    );
    window.helm.reply(id, 200, Some(json!({})));
    settle(window.cx);
    window.push_tabs(&["t1"]);
    assert!(!drawn(window.cx, CARD));
    assert_eq!(
        window.tabs_attached(),
        [None, Some("t1".to_owned()), None],
        "one new stream, for the agent"
    );
    {
        let opened = window.opened.borrow();
        assert_eq!(opened[2].1.lease, opened[t1].1.lease);
    }
    assert_eq!(window.phase(t1), FakePhase::Attached, "the shell's own");
    window.go_live(2, "agent again");
    window.received(2);
    keys(window.cx, "y");
    assert!(window.typed_into(2), "the agent's terminal is home");
}

/// R-S4T8H holds for a directly integrated agent's surface as for a terminal. Specified: with t1 listed, a push that
/// says the agent was interrupted closes the direct-agent stream, draws the card beside the strip and keeps t1's
/// stream; a push that says it is idle again opens a second direct-agent stream and draws that surface.
#[gpui::test]
fn a_direct_agents_surface_gives_way_to_the_card_beside_its_tabs(cx: &mut TestAppContext) {
    let (mut window, agents) = open_direct(cx, &["t1"]);
    attach_direct(&mut window, &agents, 0);
    let t1 = window.stream_of(Some("t1"));
    window.go_live(t1, "shell");

    let push = |window: &mut Window<'_>, state: &str| {
        push_direct_a(window, |row| {
            row["tabs"] = json!([{ "id": "t1" }]);
            row["status"] = json!({ "state": state });
        });
    };
    push(&mut window, "interrupted");
    assert_eq!(agents.borrow_mut()[0].0.phase(), FakePhase::Closed);
    assert!(drawn(window.cx, CARD) && drawn(window.cx, STRIP_ID));
    assert_eq!(window.phase(t1), FakePhase::Attached);

    push(&mut window, "idle");
    assert_eq!(agents.borrow().len(), 2, "one new stream");
    assert!(!drawn(window.cx, CARD));
    assert!(drawn(window.cx, crate::direct_agent::view::VIEW_ID));
    assert_eq!(window.phase(t1), FakePhase::Attached);
}

/// R-S4T8H: a strip with no shell tab in it would offer nothing but an unavailable New terminal. Specified: closing the
/// only tab from beside the card, once the row drops it, leaves the card alone and focused with no strip, and New
/// terminal's shortcut sends nothing there. A tab that the row lists later brings the strip back.
#[gpui::test]
fn closing_the_last_tab_leaves_the_recovery_card_alone(cx: &mut TestAppContext) {
    let mut window = open(cx, with_missing_terminal(skipping(&["t1"]), &["t1"]));
    tab_requests(&mut window.helm);
    click(window.cx, T1_TAB);
    let close = press_close(&mut window, "t1");
    window.helm.reply(close, 200, None);
    window.push_missing(&[]);
    assert!(!drawn(window.cx, STRIP_ID), "no strip");
    assert!(drawn(window.cx, CARD));
    assert!(window.card_focused());
    keys(window.cx, crate::actions::NEW_TERMINAL_TAB_CHORD);
    assert_eq!(tab_requests(&mut window.helm), []);

    window.push_missing(&["t2"]);
    assert!(drawn(window.cx, STRIP_ID) && drawn(window.cx, T2_TAB));
}

/// R-X3S14, R-M0DN7: beside the card too, a Cmd+W can be meant for a shell tab that has just gone, and the card in its
/// place turns the key into the session's Delete. The frame that draws the card alone draws no strip, which is what
/// used to record what was on screen. Specified: with confirmations skipped and t1 shown, its shell exits and the card
/// stands alone. Until that frame is on screen Cmd+W does nothing; after that it asks and sends nothing. After another
/// key press instead, it deletes at once, as the setting says.
#[gpui::test]
fn cmd_w_asks_after_the_last_tab_beside_the_recovery_card_goes(cx: &mut TestAppContext) {
    let mut window = open(cx, with_missing_terminal(skipping(&["t1"]), &["t1"]));
    click(window.cx, T1_TAB);
    test_support::show_next_frame(window.cx);
    deletes_sent(&mut window);
    window.push_missing(&[]);
    assert!(drawn(window.cx, CARD), "the premise: the card took over");
    assert_eq!(window.strip_on_screen(), None, "the premise: not shown yet");
    type_mac_cmd_w(&mut window);
    assert_eq!(window.questions(), (None, 0), "nothing asked");
    assert_eq!(deletes_sent(&mut window), [""; 0], "nothing sent");

    test_support::show_next_frame(window.cx);
    type_mac_cmd_w(&mut window);
    assert_asks_to_delete(&mut window);
    keys(window.cx, "escape");
    test_support::show_next_frame(window.cx);
    type_mac_cmd_w(&mut window);
    assert_deleted_unasked(&mut window);
}

/// R-X3S14: on the main tab the Mac's Cmd+W deletes the session, and the recovery card there changes nothing.
/// Specified: with t1 listed and the card shown, Cmd+W asks the session's Delete question and closes no tab.
#[gpui::test]
fn cmd_w_on_the_recovery_card_beside_a_tab_is_the_sessions_delete(cx: &mut TestAppContext) {
    let mut window = open(cx, with_missing_terminal(snapshot(&["t1"]), &["t1"]));
    test_support::show_next_frame(window.cx);
    assert!(
        drawn(window.cx, CARD) && drawn(window.cx, T1_TAB),
        "the premise: the card beside a tab"
    );
    deletes_sent(&mut window);
    type_mac_cmd_w(&mut window);
    assert_asks_to_delete(&mut window);
}

/// R-X3S14: a host that restarts ends the shell and the agent's terminal together, and one push says both. The card
/// then stands alone, with no strip and nothing else to say that a tab was there, while the user's Cmd+W for the tab is
/// on its way. Specified: with confirmations skipped and t1 shown, a push lists neither; Cmd+W on the card asks and
/// sends nothing.
#[gpui::test]
fn cmd_w_asks_when_the_shown_tab_goes_with_the_agents_terminal(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1"], T1_TAB);
    window.push_missing(&[]);
    assert_card_alone_asks(&mut window);
}

/// As [`cmd_w_asks_when_the_shown_tab_goes_with_the_agents_terminal`], but the tab's exit arrives first, so the card
/// replaces a main terminal the user has seen for a moment.
#[gpui::test]
fn cmd_w_asks_when_the_shown_tab_goes_just_before_the_agents_terminal(cx: &mut TestAppContext) {
    let mut window = skipping_with_shown(cx, &["t1"], T1_TAB);
    window.push_tabs(&[]);
    test_support::show_next_frame(window.cx);
    assert!(!drawn(window.cx, CARD), "the premise: the main terminal");
    window.push_missing(&[]);
    assert_card_alone_asks(&mut window);
}

/// R-X3S14: the opening tab is what the user sees as the shown shell tab, so a Cmd+W aimed at it can also land on the
/// recovery card that replaces it. Specified: with confirmations skipped, New terminal is pressed with no shell or with
/// t1 listed; the agent's terminal goes missing, then t1 does; Cmd+W on the card asks and sends nothing.
#[gpui::test]
fn cmd_w_asks_when_the_opening_tab_goes_with_the_agents_terminal(cx: &mut TestAppContext) {
    for tabs in [vec![], vec!["t1"]] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, skipping(&tabs));
        click(window.cx, super::ADD_ID);
        test_support::show_next_frame(window.cx);
        assert!(drawn(window.cx, "terminal-opening"), "the premise");
        deletes_sent(&mut window);
        if !tabs.is_empty() {
            window.push_missing(&tabs);
            assert!(
                drawn(window.cx, "terminal-opening"),
                "t1 keeps the strip beside the card"
            );
        }
        window.push_missing(&[]);
        assert_card_alone_asks(&mut window);
    }
}

/// The recovery card stands alone, and Cmd+W on it asks before deleting.
fn assert_card_alone_asks(window: &mut Window) {
    test_support::show_next_frame(window.cx);
    assert!(
        drawn(window.cx, CARD) && !drawn(window.cx, STRIP_ID),
        "the premise: the card alone"
    );
    type_mac_cmd_w(window);
    assert_asks_to_delete(window);
}

/// R-DYVZK, R-6YTCT: the agent's terminal takes its uploads with it, and the card in its place has no strip to report
/// them on, while a shown shell tab does. Exactly one of the two may report each, or the user reads one loss twice.
/// Specified: with an upload pending in the agent's terminal, a push that says that terminal is missing, with t1
/// listed, cuts it off. With the main tab shown the window posts one notice and t1's strip says nothing; with t1 shown,
/// its strip reports it and the window posts nothing.
#[gpui::test]
fn an_upload_the_recovery_card_cuts_off_is_reported_once(cx: &mut TestAppContext) {
    let (mut transfers, handle) = FakeTransfers::new();
    let mut window = open_with_transfers(cx, snapshot(&["t1"]), Some(handle));
    let t1 = window.stream_of(Some("t1"));
    window.go_live(t1, "shell");
    let agent = window.stream_of(None);
    window.go_live(agent, "agent");
    let answer = pending_upload_in_shown(&mut window, &mut transfers);
    window.push_missing(&["t1"]);
    assert!(answer.abandoned());
    let posted = window.cx.update(|_, cx| notices::posted(cx));
    assert!(
        matches!(posted.as_slice(), [Notice::InterruptedUpload(_)]),
        "{posted:?}"
    );
    assert!(window.upload_lines(Some("t1")).is_empty());

    let first = window.opened.borrow().len();
    window.push_tabs(&["t1"]);
    let agent = window.reopened_stream(first, None);
    window.go_live(agent, "agent again");
    let answer = pending_upload_in_shown(&mut window, &mut transfers);
    click(window.cx, T1_TAB);
    window.push_missing(&["t1"]);
    assert!(answer.abandoned());
    let lines = window.upload_lines(Some("t1"));
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].contains("Attaching Cargo.toml was interrupted"),
        "{lines:?}"
    );
    assert_eq!(window.cx.update(|_, cx| notices::posted(cx)), posted);
}

/// The supervisor can save a queue and then lose it in a reboot. Even a discarded chat must leave its
/// last observed messages on the right session's card. Copy returns all the original text, never a new send.
#[gpui::test]
fn reboot_queue_survives_leaving_the_session(cx: &mut TestAppContext) {
    let (mut window, agents) = open_direct(cx, &[]);
    attach_direct(&mut window, &agents, 0);
    let text = format!("first\n{}\u{202e}", "more ".repeat(50));
    agent_says(
        &mut window,
        &agents,
        0,
        vec![queue_updated(&[&text, "second"], 1, None)],
    );
    click(window.cx, "session-row-b");
    settle(window.cx);
    push_direct_a(&mut window, |row| {
        row["status"] = json!({"state": "interrupted"})
    });
    assert!(!drawn(window.cx, "waiting-unknown"));
    click(window.cx, "session-row-a");
    settle(window.cx);
    assert_eq!(agents.borrow().len(), 1);
    assert!(drawn(window.cx, CARD));
    assert_eq!(
        test_support::label(window.cx, "waiting-unknown").as_deref(),
        Some("Farhelm last saw 2 messages waiting and can't tell whether they were delivered.")
    );
    assert!(
        test_support::label(window.cx, "waiting-copy-first").is_some(),
        "a screen reader hears that Restart and Replace lose the text"
    );
    click(window.cx, "copy-waiting-1");
    assert_eq!(
        window.cx.read_from_clipboard().and_then(|item| item.text()),
        Some(text)
    );
    click(window.cx, "copy-waiting-2");
    assert_eq!(
        window
            .cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("second")
    );
    assert!(sent_prompts(&agents, 0).is_empty());
    window
        .cx
        .update(|_, cx| crate::session_pane::card::restart_finished("a", None, cx));
    settle(window.cx);
    attach_direct_holding(
        &mut window,
        &agents,
        1,
        farhelm_proto::direct_agent::DirectAgentPhase::Ready,
        [2; 16],
        Vec::new(),
    );
    assert!(sent_prompts(&agents, 1).is_empty());
    window.cx.update(|_, cx| {
        let waiting = crate::drafts::last_queue("a", cx).unwrap();
        assert!(waiting.borrow().messages.is_empty());
    });
}

/// Only the returned ID leaves the queue. A second copy of the same words and a files-only
/// message still count. A UI reset must retire both, even while the card is visible.
#[gpui::test]
fn reboot_queue_excludes_returns_by_id(cx: &mut TestAppContext) {
    use farhelm_proto::direct_agent::{After, DirectAgentOutput, Undelivered};
    let (mut window, agents) = open_direct(cx, &[]);
    attach_direct(&mut window, &agents, 0);
    let mut prompts = queue(&["same", "same", ""], 1);
    prompts[2].attachments.push("image.png".into());
    agent_says(
        &mut window,
        &agents,
        0,
        vec![
            DirectAgentOutput::QueueUpdated {
                prompts,
                retracted: None,
            },
            DirectAgentOutput::Prompts {
                ledger: "test-ledger".into(),
                accepted: 3,
                record: Vec::new(),
                undelivered: vec![Undelivered {
                    prompt_id: "1".into(),
                    synthetic: false,
                    text: Some("same".into()),
                    attachments: Vec::new(),
                    missing_files: 0,
                    uncertain: false,
                    after: After::First,
                }],
                last: true,
            },
        ],
    );
    push_direct_a(&mut window, |row| {
        row["status"] = json!({"state": "interrupted"})
    });
    window.cx.update(|_, cx| {
        let waiting = crate::drafts::last_queue("a", cx).unwrap();
        let queue = waiting.borrow();
        assert_eq!(queue.messages.len(), 2);
        assert_eq!(queue.messages[0].prompt_id, "2");
        assert_eq!(queue.messages[1].attachments.len(), 1);
    });
    // Named by message, not by place: the first message left is still "2".
    assert!(drawn(window.cx, "copy-waiting-2"));
    assert!(!drawn(window.cx, "copy-waiting-1"));
    assert!(
        !drawn(window.cx, "copy-waiting-3"),
        "files alone have no text to copy"
    );
    window.helm.break_channel();
    settle(window.cx);
    window
        .cx
        .update(|_, cx| assert!(crate::drafts::last_queue("a", cx).is_none()));
}

/// Stop the reconnect between the complete queue and the prompt record. The normal
/// delivery helper supplies both at once, hiding the window in which a reboot can lose text.
fn reconnect_at_queue_snapshot(window: &mut Window<'_>, agents: &OpenedAgents, texts: &[&str]) {
    use farhelm_proto::direct_agent::DirectAgentOutput;
    agents.borrow_mut()[0].0.drop_link();
    settle(window.cx);
    let DirectAgentOutput::Snapshot(mut snapshot) =
        crate::direct_agent::tests::snapshot(Vec::new(), None, Vec::new())
    else {
        unreachable!()
    };
    snapshot.run = farhelm_proto::FailedRun::Id(FIRST_RUN);
    snapshot.queued_prompts = queue(texts, 2);
    {
        let mut agents = agents.borrow_mut();
        let agent = &mut agents[0].0;
        agent.attach();
        agent.output(DirectAgentOutput::Snapshot(snapshot));
    }
    settle(window.cx);
}

/// A reboot during catch-up must offer the latest waiting text for copying,
/// even if the host never finishes telling us which prompts it saved.
#[gpui::test]
fn reboot_queue_replaces_old_text_before_catch_up_finishes(cx: &mut TestAppContext) {
    check_interrupted_snapshot(cx, &["new"]);
}

/// An empty snapshot is also conclusive. Showing the previous queue could
/// invite someone to send an already delivered message a second time.
#[gpui::test]
fn reboot_queue_clears_old_text_before_catch_up_finishes(cx: &mut TestAppContext) {
    check_interrupted_snapshot(cx, &[]);
}

/// Check the saved copy and the card independently so a stale button cannot
/// conceal a correct queue, or vice versa.
fn check_interrupted_snapshot(cx: &mut TestAppContext, texts: &[&str]) {
    let (mut window, agents) = open_direct(cx, &[]);
    attach_direct_holding(
        &mut window,
        &agents,
        0,
        farhelm_proto::direct_agent::DirectAgentPhase::Ready,
        FIRST_RUN,
        queue(&["old"], 1),
    );
    window.cx.update(|_, cx| {
        let waiting = crate::drafts::last_queue("a", cx).unwrap();
        assert_eq!(waiting.borrow().messages, queue(&["old"], 1));
    });
    reconnect_at_queue_snapshot(&mut window, &agents, texts);
    agents.borrow_mut()[0].0.drop_link();
    settle(window.cx);
    push_direct_a(&mut window, |row| {
        row["status"] = json!({"state": "interrupted"})
    });
    window.cx.update(|_, cx| {
        let waiting = crate::drafts::last_queue("a", cx).unwrap();
        assert_eq!(waiting.borrow().messages, queue(texts, 2));
    });
    assert!(drawn(window.cx, CARD));
    assert!(!drawn(window.cx, "copy-waiting-1"));
    assert_eq!(drawn(window.cx, "waiting-unknown"), !texts.is_empty());
    assert_eq!(drawn(window.cx, "copy-waiting-2"), !texts.is_empty());
    if let Some(text) = texts.first() {
        click(window.cx, "copy-waiting-2");
        assert_eq!(
            window
                .cx
                .read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some(*text)
        );
    }
    assert!(sent_prompts(&agents, 0).is_empty());
}

/// An earlier attachment's returns must not filter a new snapshot. Only the
/// completed record for this attachment can retire a waiting ID.
#[gpui::test]
fn reboot_queue_filters_only_the_new_attachments_returns(cx: &mut TestAppContext) {
    use farhelm_proto::direct_agent::{After, DirectAgentOutput, Undelivered};
    let (mut window, agents) = open_direct(cx, &[]);
    attach_direct(&mut window, &agents, 0);
    let returned = |id: &str| DirectAgentOutput::Prompts {
        ledger: "test-ledger".into(),
        accepted: 3,
        record: Vec::new(),
        undelivered: vec![Undelivered {
            synthetic: false,
            prompt_id: id.into(),
            text: Some("same".into()),
            attachments: Vec::new(),
            missing_files: 0,
            uncertain: false,
            after: After::First,
        }],
        last: true,
    };
    agent_says(
        &mut window,
        &agents,
        0,
        vec![queue_updated(&["same"], 2, None)],
    );
    let waiting = window
        .cx
        .update(|_, cx| crate::drafts::last_queue("a", cx).unwrap());
    assert_eq!(waiting.borrow().messages, queue(&["same"], 2));
    agent_says(&mut window, &agents, 0, vec![returned("2")]);
    assert!(waiting.borrow().messages.is_empty());
    reconnect_at_queue_snapshot(&mut window, &agents, &["same", "same"]);
    assert_eq!(waiting.borrow().messages, queue(&["same", "same"], 2));
    agent_says(&mut window, &agents, 0, vec![returned("3")]);
    assert_eq!(waiting.borrow().messages, queue(&["same"], 2));
}

/// A reconnect alone is no evidence of loss. Its full queue replaces the old one and a later
/// empty listing must retire even the last saved message before a subsequent reboot.
#[gpui::test]
fn reboot_queue_follows_reconnect_and_an_empty_update(cx: &mut TestAppContext) {
    use farhelm_proto::direct_agent::DirectAgentPhase;
    let (mut window, agents) = open_direct(cx, &[]);
    attach_direct_holding(
        &mut window,
        &agents,
        0,
        DirectAgentPhase::Ready,
        FIRST_RUN,
        queue(&["first"], 1),
    );
    agents.borrow_mut()[0].0.drop_link();
    settle(window.cx);
    assert!(!drawn(window.cx, "waiting-unknown"));
    attach_direct_holding(
        &mut window,
        &agents,
        0,
        DirectAgentPhase::Ready,
        FIRST_RUN,
        queue(&["second"], 2),
    );
    window.cx.update(|_, cx| {
        let waiting = crate::drafts::last_queue("a", cx).unwrap();
        assert_eq!(waiting.borrow().messages, queue(&["second"], 2));
    });
    assert!(sent_prompts(&agents, 0).is_empty());
    agent_says(
        &mut window,
        &agents,
        0,
        vec![queue_updated(&[], 1, Some(2))],
    );
    push_direct_a(&mut window, |row| {
        row["status"] = json!({"state": "interrupted"})
    });
    assert!(drawn(window.cx, CARD));
    assert!(!drawn(window.cx, "waiting-unknown"));
}
