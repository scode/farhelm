//! The direct-agent surface against the helm client's fake direct-agent stream: escaping of everything a host or agent
//! wrote (R-07RYQ, R-TVR0D), the ask bar answering with the option it showed (R-N40W8), sending to the host's prompt
//! queue and taking prompts back from it (R-ATSYP), interrupts before a turn appears (R-DBDAA), the `sending…` slot
//! that never resends (R-PXT0D), sticky folds (R-P2FZ3), the ended state (R-0HQSX), and the catch-up's shape, whose
//! breach restarts the stream as a terminal's protocol fault does. Part B's keys and extras follow: the ask's answer
//! keys and their guard, the post-dialog Escape guard, the prompt history and kept draft, attachment admission and
//! chips, markdown and row selection with its copy. Then the transcript's clickable web addresses and file paths, which
//! go through the terminal's own link rules and file links.
//!
//! The fake stream (`farhelm_helm_client::fake::terminal::FakeDirectAgent`) lets a test pause delivery between
//! any two messages from the supervisor. The view is drawn in a fixed pane inside a window from the shared harness
//! (`test_support`), so its editor is a real text input with real focus, its buttons are pressed by position, and the
//! focus and layer invariants are checked after every step.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use farhelm_helm_client::fake::FakeHelm;
use farhelm_helm_client::fake::terminal::{FakeDirectAgent, FakeDirectAgentRequest};
use farhelm_helm_client::fake::transfers::{FakeAnswer, FakeTransfer, FakeTransfers};
use farhelm_helm_client::terminal::AttachmentLease;
use farhelm_helm_client::{TransferError, UploadSource};
use farhelm_proto::FailedRun;
use farhelm_proto::direct_agent::{
    ActiveTurn, CommandInfo, ConfigCategory, ConfigChoice, ConfigOption, DirectAgentInput,
    DirectAgentOutput, DirectAgentPhase, DirectAgentSnapshot, ModeInfo, NoticeKind,
    PermissionOption, PermissionOptionKind, PermissionOutcome, PermissionRequest, PlanEntry,
    PlanStatus, RESTART_SEPARATOR, SessionMeta, StopReason, ToolBody, ToolKind, ToolLocation,
    ToolOutcome,
};
use farhelm_proto::ui_channel::CollectionState;
use gpui::{
    AppContext as _, ClipboardEntry, ClipboardItem, ClipboardString, Context, Entity,
    ExternalPaths, FileDropEvent, Image, ImageFormat, IntoElement, Modifiers, MouseButton,
    ParentElement, Render, SharedString, Styled, TestAppContext, VisualTestContext, Window, div,
    px,
};

use super::transcript::Tone;
use super::view::{
    ASK_BAR_ID, ASK_DETAILS_ID, ASK_GUARD, ATTACHMENT_NOTE_ID, CLEAR_REFUSAL_ID,
    CLOSED_UNSENT_TEXT, COMPOSER_ID, CONNECTING_ID, CONNECTING_TEXT, ENDED_ID, ENDED_TEXT, EXP_ID,
    FAILED_TEXT, HEADER_CONNECTING, HEADER_ENDED, HEADER_FAILED, HEADER_LOST, HEADER_READY,
    HEADER_STARTING, HandedBack, LOST_TEXT, More, NOT_READY_TEXT, NOTE_ID, READY_TEXT, REFUSAL_ID,
    REPLACED_UNSENT_TEXT, TURN_HEADER_ID, UNCERTAIN_ID, UNSENT_TEXT, VIEW_ID, elapsed,
};
use super::{DirectAgentTarget, DirectAgentView, OpenDirectAgent};
use crate::session::Connection;
use crate::terminal::attachments::STRIP_ID;
use crate::terminal::{CellMetrics, text_size};
use crate::test_support::{self, advance, click, keys, settle};
use crate::{focus, root};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// The default pane in logical pixels, roomy enough for the rows here to fit without wrapping.
/// The prompt layout test narrows it to force a wrap.
const PANE: (f32, f32) = (900., 560.);

/// The id of the button the window draws after the view, a tab stop beyond the surface's own.
const AFTER_ID: &str = "direct-agent-test-after";

/// The window's root: the view in a resizable pane, wired through [`root`] as the app's root
/// views are, and a button after it. The button is the window's next tab stop after the surface, as the session pane's
/// bottom bar is in the app, so Tab leaving the surface is told apart from Tab wrapping round within it.
struct Pane {
    view: Entity<DirectAgentView>,
    root: root::Attachment,
    after: gpui::FocusHandle,
    /// The pane's width, [`PANE`]'s unless a test narrows it.
    width: gpui::Pixels,
    /// The pane's height, [`PANE`]'s unless a test resizes it ([`Harness::resize`]).
    height: gpui::Pixels,
    /// Whether the view is drawn. Hidden, it is still alive and receiving its stream, as when a shell tab or another
    /// session is in front of it in the app ([`Harness::show`]).
    shown: bool,
    /// The anchor over the whole pane, as last drawn: where the main view centers the quick-launch sequence pill, which
    /// a test arms over it ([`Harness::arm_sequence`]).
    pane_anchor: Option<crate::layers::Anchor>,
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The pane hands the approval region its bounds, as the app's main view does, so a test that installs the
        // region gets its cards placed over the pane; without the region installed this draws nothing.
        let anchor =
            crate::layers::Anchor::for_element("direct-agent-test-pane-anchor", window, cx);
        crate::approvals::region::set_pane(anchor.clone(), cx);
        self.pane_anchor = Some(anchor.clone());
        let pane = div().relative().w(self.width).h(self.height);
        let content = div()
            .size_full()
            // The armed quick-launch sequence's window-wide press listener, which ends the sequence on any press. The
            // main view draws it last; drawn first here, its capture listener runs before the transcript's, so a press
            // hides the pill before the transcript asks whether the link's display was covered, the order the cover
            // check must not depend on (R-PKRA3). With no sequence armed it does nothing.
            .child(crate::templates::watch_sequence_presses())
            .child(if self.shown {
                pane.child(self.view.clone()).child(anchor.track())
            } else {
                pane.child(anchor.track())
            })
            .child(test_support::button(AFTER_ID, &self.after));
        root::wrap(content, &self.root, window, cx)
    }
}

/// Where the view's opener leaves the fake stream it opened last, and how many it opened.
#[derive(Clone, Default)]
struct Opened {
    fake: Rc<RefCell<Option<FakeDirectAgent>>>,
    count: Rc<Cell<usize>>,
}

/// An opener that hands out a fake stream for each attach and keeps the newest in `slot`.
fn opener(slot: Opened) -> OpenDirectAgent {
    Box::new(move |attach| {
        let (fake, handle, events) = FakeDirectAgent::open(&attach);
        *slot.fake.borrow_mut() = Some(fake);
        slot.count.set(slot.count.get() + 1);
        (handle, events)
    })
}

/// The words a note adds for `count` more prompts that came back for `why` and carried no files, as they follow a note
/// whose own prompt came back for `lead`.
fn more_text(lead: HandedBack, count: usize, why: HandedBack) -> String {
    super::view::more_unsent_text(
        lead,
        More {
            count,
            why: Some(why),
            files: 0,
        },
        true,
    )
}

/// Session `s1` as the helm lists a directly integrated, experimental agent's session: the pinned session fixture with
/// its agent kind and launch harness set to Antigravity (ACP).
fn direct_sessions() -> CollectionState {
    let mut sessions = test_support::sessions(&["s1"]);
    let row = &mut sessions.entries[0].value;
    row["agent_kind"] = serde_json::json!("antigravity-acp");
    row["launch"]["selection"]["harness"] = serde_json::json!("antigravity-acp");
    sessions
}

/// An empty preferences row, as a fresh helm pushes it. A test changes a preference (the tunnel consent) by pushing to
/// it, and the client ignores changes to a collection it has no snapshot of, as the terminal's harness notes.
fn empty_preferences() -> CollectionState {
    CollectionState {
        collection: farhelm_proto::ui_channel::Collection::Preferences,
        meta: test_support::meta(&[farhelm_proto::ui_channel::PREFERENCES_KEY]),
        entries: vec![farhelm_proto::ui_channel::KeyedEntry {
            key: farhelm_proto::ui_channel::PREFERENCES_KEY.into(),
            value: serde_json::json!({}),
        }],
    }
}

/// The view in its window, its fake stream and the helm behind its UI session. Keep the connection so a test can
/// retire the UI session and remount the same agent in the next one.
struct Harness<'a> {
    cx: &'a mut VisualTestContext,
    helm: FakeHelm,
    connection: Entity<Connection>,
    view: Entity<DirectAgentView>,
    /// The window's root, which [`Harness::remount`] hands a new view.
    pane: Entity<Pane>,
    /// The UI session to use on remount. After a channel reset the harness must take the new one from the connection.
    session: Entity<crate::session::UiSession>,
    opened: Opened,
    /// The test's side of the UI session's transfers, which hold each upload's answer (and each file check's) until
    /// the test gives it.
    transfers: FakeTransfers,
}

/// A bootstrapped app connected to the fake helm, listing session `s1` as a direct agent's, with a view of it drawn
/// in a window. The view has opened its stream (it opens at once), which is still attaching.
fn harness(cx: &mut TestAppContext) -> Harness<'_> {
    harness_with(cx, Vec::new())
}

/// [`harness`], with `more` collections in the helm's first snapshot: the client ignores changes to a collection it
/// has no snapshot of, so a test that pushes approvals starts with an empty approvals collection here.
fn harness_with(cx: &mut TestAppContext, more: Vec<CollectionState>) -> Harness<'_> {
    let (mut helm, connection) = test_support::started(cx);
    let (transfers, served) = FakeTransfers::new();
    cx.update(|cx| connection.update(cx, |connection, _| connection.serve_transfers(served)));
    let mut snapshot = vec![direct_sessions(), empty_preferences()];
    snapshot.extend(more);
    helm.connect(snapshot);
    cx.run_until_parked();
    let session = test_support::current(&connection, cx).expect("the snapshot opened a session");
    let opened = Opened::default();
    let slot = opened.clone();
    let made_for = session.clone();
    let (pane, cx) = test_support::open_view(cx, move |window, cx| {
        let metrics = CellMetrics::measure(text_size::current(cx), cx).unwrap();
        let target = DirectAgentTarget {
            session: "s1".into(),
            lease: AttachmentLease::new(),
        };
        let view = cx.new(|cx| DirectAgentView::new(&session, target, metrics, opener(slot), cx));
        Pane {
            view,
            root: root::attach(window, cx),
            after: cx.focus_handle().tab_stop(true),
            width: px(PANE.0),
            height: px(PANE.1),
            shown: true,
            pane_anchor: None,
        }
    });
    let view = cx.update(|_, cx| pane.read(cx).view.clone());
    Harness {
        cx,
        helm,
        connection,
        view,
        pane,
        session: made_for,
        opened,
        transfers,
    }
}

/// The run every fixture snapshot names unless a test replaces it ([`of_run`]): one run throughout, so each reattach
/// is an ordinary one to the same run.
const RUN: FailedRun = FailedRun::Id([7; 16]);

/// A snapshot holding `transcript`, with `turn` running and `asks` waiting.
fn snapshot(
    transcript: Vec<DirectAgentOutput>,
    turn: Option<ActiveTurn>,
    asks: Vec<PermissionRequest>,
) -> DirectAgentOutput {
    DirectAgentOutput::Snapshot(DirectAgentSnapshot {
        phase: DirectAgentPhase::Ready,
        run: RUN,
        meta: SessionMeta::default(),
        plan: Vec::new(),
        turn,
        pending_permissions: asks,
        queued_prompts: Vec::new(),
        transcript,
        earlier_omitted: false,
    })
}

/// Turn 1, started at the epoch.
fn turn_one() -> Option<ActiveTurn> {
    Some(ActiveTurn {
        turn: 1,
        started_at_ms: 0,
    })
}

impl Harness<'_> {
    /// The newest fake stream; panics if the view opened none.
    fn fake(&self) -> std::cell::RefMut<'_, FakeDirectAgent> {
        std::cell::RefMut::map(self.opened.fake.borrow_mut(), |fake| {
            fake.as_mut().expect("the view opened no stream")
        })
    }

    /// The attach opens, its catch-up is `snapshot`, and it goes live, shown on screen ([`Self::present`]).
    fn attach(&mut self, snapshot: DirectAgentOutput) {
        self.fake().attach();
        self.fake().output(snapshot);
        self.fake().replay_complete();
        // A frame, so what the catch-up changed in the editor (a prompt put back) is applied before the test reads it.
        self.present();
    }

    /// Draw a frame and show it. The ask bar's guard starts when the frame that drew a request is shown, not when it
    /// is drawn (R-K1HWE), and the tests have no frame loop to show one, so a test that advances the clock past
    /// [`ASK_GUARD`] presents the request first.
    fn present(&mut self) {
        test_support::redraw(self.cx);
        test_support::show_next_frame(self.cx);
    }

    /// One live event from the supervisor.
    fn send(&mut self, output: DirectAgentOutput) {
        self.fake().output(output);
        settle(self.cx);
    }

    /// The input the view sent since the last call, with whether it reached the attachment it was stamped for.
    fn sent(&mut self) -> Vec<(DirectAgentInput, bool)> {
        self.fake()
            .received()
            .into_iter()
            .filter_map(|request| match request {
                FakeDirectAgentRequest::Input { input, delivered } => Some((input, delivered)),
                _ => None,
            })
            .collect()
    }

    /// Read the view's state now, through the window's context so the read sees what the last step left.
    fn read<R>(&mut self, read: impl FnOnce(&DirectAgentView, &gpui::App) -> R) -> R {
        let view = self.view.clone();
        self.cx.update(|_, cx| read(view.read(cx), cx))
    }

    /// The user chooses the session: the coordinator focuses the view's handle, which hands focus to the editor.
    fn choose(&mut self) {
        let handle = self.read(|view, _| view.focus_handle().clone());
        self.cx.update(|window, cx| {
            let chosen = focus::Mark::take(cx);
            focus::choose_terminal(&handle, &chosen, window, cx);
        });
        settle(self.cx);
    }

    /// Type `text` into the focused editor and press Enter.
    fn submit(&mut self, text: &str) {
        self.cx.simulate_input(text);
        settle(self.cx);
        keys(self.cx, "enter");
    }

    /// Every string the frame painted, and every accessible name it gave, in draw order.
    fn painted(&mut self) -> (Vec<String>, Vec<String>) {
        let nodes = test_support::frame(self.cx);
        let texts = nodes
            .iter()
            .flat_map(|node| node.texts.iter().map(|text| text.text.to_string()))
            .collect();
        let labels = nodes
            .iter()
            .filter_map(|node| node.label.as_ref().map(ToString::to_string))
            .collect();
        (texts, labels)
    }

    /// The transcript's rows as the view lays them out now.
    fn rows(&mut self) -> Vec<super::transcript::Row> {
        self.read(|view, _| view.transcript().rows())
    }

    /// Click the head of the drawer on transcript row `row`, found by its element id in a fresh frame. The drawer's
    /// selector is made from the row, so it is no `&'static str` the shared `click` could take.
    fn click_drawer(&mut self, row: usize) {
        let id = format!("{}-{row}", super::view::DRAWER_ID);
        let at = test_support::frame(self.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id.as_str()))
            .unwrap_or_else(|| panic!("{id} was not drawn"))
            .bounds
            .center();
        self.cx.simulate_click(at, Modifiers::none());
        settle(self.cx);
    }

    /// Whether a fresh frame draws an element with id `id`, for a component (the editor) that records no debug
    /// bounds of its own.
    fn has_element(&mut self, id: &str) -> bool {
        test_support::frame(self.cx)
            .iter()
            .any(|node| node.element_id.as_deref() == Some(id))
    }
}

/// A prompt the user sent.
fn send_prompt(text: &str) -> (DirectAgentInput, bool) {
    send_prompt_with(text, &[])
}

/// A prompt the user sent with the chips `attachments` on it: the paths the uploads came back with, in chip order.
fn send_prompt_with(text: &str, attachments: &[&str]) -> (DirectAgentInput, bool) {
    (
        DirectAgentInput::SendPrompt {
            text: text.into(),
            attachments: attachments.iter().map(|path| (*path).into()).collect(),
        },
        true,
    )
}

/// The start of turn 1, as the supervisor relays it right after the prompt that began it.
fn turn_one_started() -> DirectAgentOutput {
    DirectAgentOutput::TurnStarted {
        turn: 1,
        started_at_ms: 0,
    }
}

/// The prompt `text` as the supervisor relays it once sent to the agent.
fn user_prompt(text: &str) -> DirectAgentOutput {
    DirectAgentOutput::UserPrompt {
        text: text.into(),
        attachments: Vec::new(),
    }
}

/// `snapshot` with `held` as the prompts the supervisor holds for the agent, oldest first, ids counting from 1.
fn holding(snapshot: DirectAgentOutput, held: &[&str]) -> DirectAgentOutput {
    let DirectAgentOutput::Snapshot(mut snapshot) = snapshot else {
        panic!("holding() takes a snapshot");
    };
    snapshot.queued_prompts = queue(held, 1);
    DirectAgentOutput::Snapshot(snapshot)
}

/// The prompts `texts` as the supervisor lists them in a snapshot or a queue update, with ids counting up from
/// `first`.
fn queue(texts: &[&str], first: u64) -> Vec<farhelm_proto::direct_agent::QueuedPrompt> {
    texts
        .iter()
        .zip(first..)
        .map(|(text, id)| farhelm_proto::direct_agent::QueuedPrompt {
            id,
            text: (*text).into(),
            attachments: Vec::new(),
        })
        .collect()
}

/// The supervisor's live queue update listing `texts`, ids counting up from `first`.
fn queue_updated(texts: &[&str], first: u64) -> DirectAgentOutput {
    DirectAgentOutput::QueueUpdated {
        prompts: queue(texts, first),
        retracted: None,
    }
}

/// The supervisor's live queue update after it took prompt `id` back at a viewer's request: the remaining `texts`,
/// ids counting up from `first`, with `id` named as retracted, which is what tells a take-back from a dispatch.
fn retracted(texts: &[&str], first: u64, id: u64) -> DirectAgentOutput {
    DirectAgentOutput::QueueUpdated {
        prompts: queue(texts, first),
        retracted: Some(id),
    }
}

/// The view asking the supervisor to take back held prompt `id`.
fn retract(id: u64) -> (DirectAgentInput, bool) {
    (DirectAgentInput::RetractQueued { id }, true)
}

impl Harness<'_> {
    /// The texts of the prompts the supervisor holds, as the view last heard, oldest first.
    fn held(&mut self) -> Vec<String> {
        self.read(|view, _| {
            view.transcript()
                .held()
                .iter()
                .map(|prompt| prompt.text.clone())
                .collect()
        })
    }

    /// The prompts on their way that the supervisor has not answered yet, oldest first.
    fn in_flight(&mut self) -> Vec<String> {
        self.read(|view, _| view.in_flight())
    }
}

/// The end of turn 1.
fn turn_one_done() -> DirectAgentOutput {
    DirectAgentOutput::TurnFinished {
        turn: 1,
        stop_reason: StopReason::EndTurn,
        finished_at_ms: 1,
    }
}

// ---- Escaping ------------------------------------------------------------------------------------------------------

/// Why: everything in the transcript was written by the agent or relayed by a host, so a right-to-left override in a
/// reply or a diff could make a dangerous command read as a harmless one (R-07RYQ, R-TVR0D); and the escaping must not
/// turn a reply's own line breaks into escapes either.
///
/// Spec: a prompt, a reply and an open edit's title and diff lines that carry U+202E are painted and named with the
/// visible `<U+202E>` spelling and never with the character itself; a reply's two lines are two rows.
#[gpui::test]
fn prompts_prose_and_diffs_are_drawn_escaped(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![
            DirectAgentOutput::UserPrompt {
                text: "check \u{202e}gnp.exe".into(),
                attachments: Vec::new(),
            },
            DirectAgentOutput::AssistantTextDelta {
                text: "line one\nline \u{202e}two".into(),
            },
            DirectAgentOutput::ToolCallStarted {
                id: "e1".into(),
                kind: ToolKind::Edit,
                title: "src/\u{202e}a.rs".into(),
                locations: Vec::new(),
                body: vec![ToolBody::Diff {
                    path: "src/a.rs".into(),
                    old_text: Some("keep\n".into()),
                    new_text: "keep\nrm -rf \u{202e}/\n".into(),
                }],
            },
        ],
        None,
        Vec::new(),
    ));
    let (texts, labels) = h.painted();
    for (what, strings) in [("painted", &texts), ("named", &labels)] {
        assert!(
            strings.iter().all(|text| !text.contains('\u{202e}')),
            "no {what} string holds the override itself: {strings:?}"
        );
    }
    for needle in [
        "check <U+202E>gnp.exe",
        "line <U+202E>two",
        "edit src/<U+202E>a.rs",
        "+ rm -rf <U+202E>/",
    ] {
        assert!(
            labels.iter().any(|label| label == needle),
            "a row is named {needle:?}: {labels:?}"
        );
    }
    assert!(
        labels.iter().any(|label| label == "line one"),
        "the reply's first line is a row of its own: {labels:?}"
    );
}

/// Why: the ask bar is where the user grants the agent a command, so its title and its choices must show hidden
/// characters (R-07RYQ), and the answer must name the option the bar showed, by its ID (R-N40W8), never a position the
/// agent may have reordered. Once resolved, the request leaves exactly one record line.
///
/// Spec: a waiting request's title and option labels are named escaped; pressing the second option before
/// [`ASK_GUARD`] has passed sends nothing, and pressing it after sends `RespondPermission` with the request's ID and
/// that option's ID; the supervisor's resolution takes the bar away and leaves an `asked: … → <label>` row.
#[gpui::test]
fn the_ask_bar_shows_escaped_choices_and_answers_with_the_option_it_showed(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    let ask = PermissionRequest {
        request_id: "r1".into(),
        tool_call: None,
        title: "rm \u{202e}x".into(),
        locations: Vec::new(),
        body: Vec::new(),
        options: vec![
            PermissionOption {
                id: "o-allow".into(),
                label: "Allow \u{202e}once".into(),
                kind: PermissionOptionKind::AllowOnce,
            },
            PermissionOption {
                id: "o-reject".into(),
                label: "Reject".into(),
                kind: PermissionOptionKind::RejectOnce,
            },
        ],
    };
    h.attach(snapshot(Vec::new(), turn_one(), vec![ask]));
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == "rm <U+202E>x"),
        "{labels:?}"
    );
    assert!(
        labels.iter().any(|label| label == "Allow <U+202E>once"),
        "{labels:?}"
    );
    assert!(
        labels.iter().all(|label| !label.contains('\u{202e}')),
        "{labels:?}"
    );
    click(h.cx, "direct-agent-ask-option-1");
    assert!(
        h.sent().is_empty(),
        "a click inside the guard answers nothing, as a key there does"
    );
    advance(h.cx, ASK_GUARD);
    click(h.cx, "direct-agent-ask-option-1");
    assert_eq!(
        h.sent(),
        [(
            DirectAgentInput::RespondPermission {
                request_id: "r1".into(),
                option_id: "o-reject".into(),
            },
            true
        )]
    );
    h.send(DirectAgentOutput::PermissionResolved {
        request_id: "r1".into(),
        outcome: PermissionOutcome::Selected {
            option_id: "o-reject".into(),
        },
    });
    test_support::redraw(h.cx);
    assert!(
        !test_support::drawn(h.cx, ASK_BAR_ID),
        "the bar goes once resolved"
    );
    let (_, labels) = h.painted();
    assert_eq!(
        labels
            .iter()
            .filter(|label| label.starts_with("asked: "))
            .collect::<Vec<_>>(),
        ["asked: rm <U+202E>x → Reject"]
    );
}

// ---- The prompt queue ----------------------------------------------------------------------------------------------

/// Why: a prompt typed while the agent works must not interrupt it or be lost. The app hands it at once to the single
/// queue on the session's host, which sends it when the turn ends (R-ATSYP); the app holds nothing back itself, and its
/// `sending…` row goes once the host's queue update lists the prompt (R-A70GF), so the prompt never shows twice.
///
/// Spec: during a turn, a submitted prompt goes out at once, stamped for the live attachment, empties the editor and is
/// on its way; the supervisor's queue update listing it leaves nothing on its way and shows it held. The update that
/// empties the queue, the turn's end and the prompt's `UserPrompt` then send nothing more and leave nothing held or on
/// its way. Choosing the session puts focus in the editor.
#[gpui::test]
fn a_prompt_typed_during_a_turn_waits_and_goes_when_the_turn_ends(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    let editor = h.read(|view, cx| view.composer_focus(cx)).unwrap();
    assert!(
        h.cx.update(|window, _| editor.is_focused(window)),
        "choosing the session focuses its editor"
    );
    h.submit("next step");
    assert_eq!(h.sent(), [send_prompt("next step")], "it goes at once");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    assert_eq!(h.in_flight(), ["next step"]);
    h.send(queue_updated(&["next step"], 1));
    assert!(h.in_flight().is_empty(), "the queue update settles it");
    assert_eq!(h.held(), ["next step"]);
    // The supervisor sends it on as the turn ends: the emptied queue first, then the end, then the prompt.
    h.fake().output(queue_updated(&[], 1));
    h.fake().output(turn_one_done());
    h.send(user_prompt("next step"));
    assert!(h.held().is_empty());
    assert!(h.in_flight().is_empty());
    assert!(h.sent().is_empty(), "the app sends nothing on its own");
}

/// `snapshot`'s session metadata saying the agent takes a prompt while a turn is open.
fn taking_prompts_mid_turn(snapshot: DirectAgentOutput) -> DirectAgentOutput {
    let DirectAgentOutput::Snapshot(mut snapshot) = snapshot else {
        panic!("taking_prompts_mid_turn() takes a snapshot");
    };
    snapshot.meta.mid_turn_prompts = true;
    DirectAgentOutput::Snapshot(snapshot)
}

/// Why: an agent that takes a prompt mid-turn (Antigravity (ACP)) can hold its turn open for as long as a background
/// command lives, so a prompt queued behind that turn might never go. The supervisor sends it at once instead
/// (R-ATSYP); the app, which holds nothing back, must neither wait for an earlier prompt's echo nor let one echo settle
/// the other's row.
///
/// Spec: with turn 1 running, no request pending, the metadata flag set and the editor focused, two submitted prompts
/// both go out at once, in order, each guessed bound for the agent rather than the queue. Played in the order the
/// supervisor relays prompts that supersede a turn (R-S4ME6), the first's `UserPrompt` settles the first alone and the
/// second's settles the second, with nothing more sent.
#[gpui::test]
fn a_prompt_during_a_turn_goes_at_once_to_an_agent_that_takes_one(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(taking_prompts_mid_turn(snapshot(
        Vec::new(),
        turn_one(),
        Vec::new(),
    )));
    h.choose();
    assert_mid_turn_premise(&mut h, Some(1), false);
    h.submit("first");
    h.submit("second");
    assert_eq!(h.sent(), [send_prompt("first"), send_prompt("second")]);
    assert_eq!(h.in_flight(), ["first", "second"]);
    assert_eq!(
        h.read(|view, _| view.bound_for_queue()),
        [false, false],
        "the premise: both are guessed bound for the agent"
    );
    h.fake().output(turn_one_done());
    h.send(user_prompt("first"));
    assert_eq!(h.in_flight(), ["second"]);
    h.fake().output(DirectAgentOutput::TurnStarted {
        turn: 2,
        started_at_ms: 0,
    });
    h.fake().output(DirectAgentOutput::TurnFinished {
        turn: 2,
        stop_reason: StopReason::EndTurn,
        finished_at_ms: 1,
    });
    h.send(user_prompt("second"));
    assert!(h.in_flight().is_empty());
    assert!(h.sent().is_empty());
}

/// Why: a permission request waits on the user's answer, and the supervisor holds any prompt sent meanwhile even to an
/// agent that takes prompts mid-turn (R-S4ME6). The app sends the prompt all the same: the queue is the host's, and
/// holding it back here would lose it with the app (R-ATSYP).
///
/// Spec: with turn 1 running, the metadata flag set, a permission request pending and the editor focused, a submitted
/// prompt goes out at once, guessed bound for the queue. The supervisor's update listing it shows it held; once the
/// request is resolved and the supervisor sends it on, the app sends nothing more and holds nothing.
#[gpui::test]
fn a_pending_permission_request_holds_a_mid_turn_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(taking_prompts_mid_turn(snapshot(
        Vec::new(),
        turn_one(),
        vec![three_way_ask("r1", None)],
    )));
    h.choose();
    assert_mid_turn_premise(&mut h, Some(1), true);
    h.submit("after the answer");
    assert_eq!(h.sent(), [send_prompt("after the answer")]);
    assert_eq!(h.read(|view, _| view.bound_for_queue()), [true]);
    h.send(queue_updated(&["after the answer"], 1));
    assert_eq!(h.held(), ["after the answer"]);
    assert!(h.in_flight().is_empty());
    h.send(resolved("r1", "o-once"));
    h.fake().output(queue_updated(&[], 1));
    h.send(user_prompt("after the answer"));
    assert!(h.held().is_empty());
    assert!(h.sent().is_empty());
}

/// Why: the agent can ask with no turn open (a request made between turns, or one a checkpoint kept), and the user
/// answers it before any prompt goes. The supervisor holds a prompt sent meanwhile whether a turn runs or not, and the
/// app must still send it rather than keep it.
///
/// Spec: with no turn running, the metadata flag set, a permission request pending and the editor focused, a submitted
/// prompt goes out at once, guessed bound for the queue, and the supervisor's update listing it shows it held.
#[gpui::test]
fn a_pending_permission_request_holds_a_prompt_with_no_turn_running(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(taking_prompts_mid_turn(snapshot(
        Vec::new(),
        None,
        vec![three_way_ask("r1", None)],
    )));
    h.choose();
    assert_mid_turn_premise(&mut h, None, true);
    h.submit("after the answer");
    assert_eq!(h.sent(), [send_prompt("after the answer")]);
    assert_eq!(h.read(|view, _| view.bound_for_queue()), [true]);
    h.send(queue_updated(&["after the answer"], 1));
    assert_eq!(h.held(), ["after the answer"]);
    assert!(h.in_flight().is_empty());
}

/// The state the mid-turn tests start from, asserted before they type: a live attachment whose metadata says the agent
/// takes a prompt mid-turn, `turn` running (by number), a permission request pending or not, and the editor focused.
/// Without it a fixture change could leave a test passing through the ordinary between-turns path instead.
fn assert_mid_turn_premise(h: &mut Harness<'_>, turn: Option<u64>, asking: bool) {
    assert!(h.read(|view, _| view.is_live()), "the attachment is live");
    assert!(
        h.read(|view, _| view.transcript().meta().mid_turn_prompts),
        "the metadata says the agent takes a prompt mid-turn"
    );
    assert_eq!(
        h.read(|view, _| view.transcript().turn().map(|active| active.turn)),
        turn
    );
    assert_eq!(h.read(|view, _| view.transcript().ask().is_some()), asking);
    let editor = h.read(|view, cx| view.composer_focus(cx)).unwrap();
    assert!(
        h.cx.update(|window, _| editor.is_focused(window)),
        "the editor has focus"
    );
}

/// Why: Escape in an empty editor is the user taking something back; the most recent thing they asked for is the
/// newest queued prompt, which comes back into the editor rather than being dropped, and only with none left does
/// Escape stop the agent's turn (R-ATSYP).
///
/// Spec: with the host holding `first` and `second` during a turn, Escape asks it to take back `second` (by its id) and
/// nothing more; the update confirming that puts `second` in the editor. With the draft cleared, Escape takes back
/// `first` the same way, and with that cleared too, Escape sends `CancelTurn`.
#[gpui::test]
fn escape_retracts_the_newest_queued_prompt_before_it_cancels_the_turn(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["first", "second"],
    ));
    h.choose();
    assert_eq!(h.held(), ["first", "second"], "the premise");
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(2)]);
    h.send(retracted(&["first"], 1, 2));
    h.present();
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("second"));
    assert_eq!(h.held(), ["first"]);
    keys(h.cx, "ctrl-c");
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    h.send(retracted(&[], 1, 1));
    h.present();
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("first"));
    keys(h.cx, "ctrl-c");
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [(DirectAgentInput::CancelTurn, true)]);
}

/// Why: R-ATSYP, R-DBDAA, R-TS3VJ. An empty editor's Escape is the user taking back the waiting prompt they see. The
/// supervisor sends the newest held prompt on the moment the turn ahead of it ends, which can be before any frame shows
/// it gone. Read against the live queue, the press would then find nothing to take back and cancel the turn the prompt
/// just started, ending the commands the agent left running (R-7SXR6). A take-back that has gone stale must do nothing.
///
/// The early interrupt must survive the fix: once the frame on screen shows no queue, streaming output that redraws the
/// view leaves what Escape acts on unchanged, so a press that beats the next frame still interrupts. Every other test
/// that expects a cancel presents a frame first, so without that last step a target that changed on every render would
/// silently swallow each interrupt during a streaming turn.
///
/// Spec: with turn 1 running and the host holding `queued`, with a frame showing it on screen, the supervisor sends it
/// on (the emptied queue, turn 1's end, its echo and turn 2's start, in one delivery). An Escape before the next frame
/// is shown sends nothing. Once a frame showing no queue is on screen, agent text arrives and an Escape that beats the
/// frame drawing it sends `CancelTurn`. The stale press is still the editor's: a tooltip showing before it stays open
/// (R-DBDAA).
#[gpui::test]
fn escape_aimed_at_a_queued_prompt_that_went_meanwhile_does_not_interrupt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["queued"],
    ));
    h.choose();
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.read(|view, _| view.escape_shows_a_queued_prompt()),
        Some(true),
        "the premise: the frame on screen shows `queued` waiting"
    );
    h.fake().output(queue_updated(&[], 1));
    h.fake().output(turn_one_done());
    h.fake().output(user_prompt("queued"));
    h.send(DirectAgentOutput::TurnStarted {
        turn: 2,
        started_at_ms: 0,
    });
    assert!(h.held().is_empty(), "the premise: the prompt went on");
    let _tip = h.show_tooltip();
    // Raw input: the press beats the frame that shows `queued` gone.
    h.cx.simulate_keystrokes("escape");
    settle(h.cx);
    assert!(h.sent().is_empty(), "a stale take-back is no interrupt");
    assert_eq!(h.read(|view, _| view.retracting()), None);
    assert!(
        h.tooltip_shown(),
        "a stale take-back is still the editor's, not the tooltip's"
    );
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.read(|view, _| view.escape_shows_a_queued_prompt()),
        Some(false),
        "the premise: the frame on screen shows no queue"
    );
    h.send(DirectAgentOutput::AssistantTextDelta {
        text: "still working".into(),
    });
    // Raw input again: the press beats the frame that draws the new text.
    h.cx.simulate_keystrokes("escape");
    settle(h.cx);
    assert_eq!(h.sent(), [(DirectAgentInput::CancelTurn, true)]);
}

impl Harness<'_> {
    /// Show a tooltip, as a hovered control would, and assert it shows. An empty editor's Escape that the view claims
    /// stops at the editor; one it leaves goes on to the window's Dismiss, which closes the tooltip (R-X7RG1). So
    /// whether the tooltip survives a press tells the tests which answer the press got.
    ///
    /// The owner token handed back stands for a control the test does not draw; the caller keeps it (bound to a named
    /// variable, not `_`) for as long as it reads the tooltip, because its release takes the tooltip down by itself.
    fn show_tooltip(&mut self) -> Entity<crate::layers::TooltipOwner> {
        let owner = self
            .cx
            .update(|_, cx| cx.new(|_| crate::layers::TooltipOwner::default()));
        self.cx.update(|window, cx| {
            crate::layers::show_tooltip_at(
                &owner,
                "help".into(),
                gpui::point(px(5.), px(5.)),
                window,
                cx,
            )
        });
        settle(self.cx);
        assert!(self.tooltip_shown(), "the premise: the tooltip shows");
        owner
    }

    /// Whether a tooltip shows now ([`Self::show_tooltip`]).
    fn tooltip_shown(&mut self) -> bool {
        self.cx
            .update(|window, cx| crate::layers::shown_tooltip(window, cx).is_some())
    }
}

/// Why: R-X7RG1, R-MJM9P. With no layer open, Escape closes a showing tooltip or puts focus help away. An empty
/// editor's Escape belongs to the agent (R-DBDAA), but an idle agent has nothing for it to take back or stop, and an
/// editor that took the key anyway left the tooltip, and the focus help shown on tabbing into it, with no key to put
/// them away. Only a press that does something may stop at the editor.
///
/// Spec: with the agent ready, no turn running and nothing queued, and the empty editor focused, Escape closes a
/// showing tooltip and sends nothing. With turn 1 running, Escape sends `CancelTurn` and leaves a tooltip shown before
/// it open.
#[gpui::test]
fn an_idle_escape_in_an_empty_editor_still_closes_a_tooltip(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    assert!(h.editor_focused(), "the premise: the editor has focus");
    assert_eq!(
        h.read(|view, _| view.escape_shows_a_queued_prompt()),
        Some(false),
        "the premise: the frame on screen shows nothing queued"
    );
    let _tip = h.show_tooltip();
    keys(h.cx, "escape");
    assert!(!h.tooltip_shown(), "an idle Escape closed the tooltip");
    assert!(h.sent().is_empty(), "and sent nothing");

    h.send(turn_one_started());
    let _tip = h.show_tooltip();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [(DirectAgentInput::CancelTurn, true)]);
    assert!(
        h.tooltip_shown(),
        "the interrupt kept the key from the tooltip"
    );
}

/// Why: R-ATSYP, R-TS3VJ. The prompt Escape takes back is the newest one the user was shown. A press that lands after
/// `second` was queued but before any frame shows it was aimed at `first`, which is no longer the newest, and `second`
/// was never seen, so neither is the press's to take.
///
/// Spec: with turn 1 running and the host holding `first`, on screen, an update adding `second` (another viewer's) and
/// an Escape before the next frame is shown send nothing and leave both held; once that frame is on screen, Escape asks
/// to take back `second` alone.
#[gpui::test]
fn escape_takes_back_only_the_newest_prompt_on_screen(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["first"],
    ));
    h.choose();
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.read(|view, _| view.escape_shows_a_queued_prompt()),
        Some(true),
        "the premise: the frame on screen shows `first` waiting"
    );
    h.send(queue_updated(&["first", "second"], 1));
    h.cx.simulate_keystrokes("escape");
    settle(h.cx);
    assert_eq!(h.held(), ["first", "second"]);
    assert!(h.sent().is_empty());
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(2)]);
}

/// Ctrl+C must leave selected text available for copying. With no selection it clears the draft first, so only
/// a press in an empty editor interrupts the turn.
#[gpui::test]
fn ctrl_c_clears_a_draft_and_then_cancels_the_turn(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    assert!(h.editor_focused());
    h.type_in("half a thought");
    let editor = h.read(|view, _| view.composer_state()).unwrap();
    test_support::select_all_text(h.cx);
    assert!(!h.read(|_, cx| editor.selection_empty(cx)));
    keys(h.cx, "ctrl-c");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)),
        Some("half a thought".into())
    );
    assert!(h.sent().is_empty());
    keys(h.cx, "right");
    assert!(h.read(|_, cx| editor.selection_empty(cx)));
    keys(h.cx, "ctrl-c");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    assert!(h.sent().is_empty());
    keys(h.cx, "ctrl-c");
    assert_eq!(h.sent(), [(DirectAgentInput::CancelTurn, true)]);
}

// ---- Held keys (R-DBDAA) --------------------------------------------------------------------------------------------

/// Send a raw key-down of `chord`, an auto-repeat when `held`, once the latest frame is presented. Escape acts only on
/// the queue the user was shown (R-DBDAA), so a press that beat the frame would be ignored as stale and could pass a
/// held-key check for the wrong reason.
fn press_shown(cx: &mut VisualTestContext, chord: &'static str, held: bool) {
    test_support::show_next_frame(cx);
    test_support::press(cx, chord, held);
}

/// Why: GPUI dispatches Kit's Escape again on every auto-repeat of a held key (Wayland sends them), and each Escape
/// in an empty editor acts on what the last one left. Held, one Escape meant to take back the newest queued prompt
/// would take back every prompt in turn and then cancel the turn, background commands and all (R-DBDAA: each
/// retraction or interrupt needs a fresh press).
///
/// Spec: during a turn with the host holding two prompts, a fresh Escape asks to take back the second; held repeats
/// after it send nothing more. With the second confirmed, put back and cleared from the editor, held repeats still take
/// nothing back. A fresh press takes back the first; with it put back and cleared, held repeats cancel nothing and
/// leave a showing tooltip open (a repeat stops at the editor), and a further fresh press sends `CancelTurn`.
#[gpui::test]
fn a_held_escape_takes_back_one_prompt_per_press(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["first", "second"],
    ));
    h.choose();
    assert!(h.editor_focused(), "the premise: the editor has focus");
    assert_eq!(h.held(), ["first", "second"], "the premise");

    press_shown(h.cx, "escape", false);
    assert_eq!(h.sent(), [retract(2)]);
    press_shown(h.cx, "escape", true);
    press_shown(h.cx, "escape", true);
    assert!(h.sent().is_empty(), "repeats asked for nothing more");
    h.send(retracted(&["first"], 1, 2));
    test_support::release(h.cx, "escape");
    keys(h.cx, "ctrl-c");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(""),
        "the premise: `second` came back and was cleared"
    );
    press_shown(h.cx, "escape", true);
    press_shown(h.cx, "escape", true);
    assert!(h.sent().is_empty(), "a repeat starts no retraction");

    press_shown(h.cx, "escape", false);
    assert_eq!(h.sent(), [retract(1)]);
    h.send(retracted(&[], 1, 1));
    test_support::release(h.cx, "escape");
    keys(h.cx, "ctrl-c");
    let _tip = h.show_tooltip();
    press_shown(h.cx, "escape", true);
    press_shown(h.cx, "escape", true);
    assert!(h.sent().is_empty(), "repeats cancelled nothing");
    assert!(h.tooltip_shown(), "and went nowhere else either");
    test_support::release(h.cx, "escape");

    press_shown(h.cx, "escape", false);
    assert_eq!(h.sent(), [(DirectAgentInput::CancelTurn, true)]);
    test_support::release(h.cx, "escape");
    assert!(h.editor_focused());
}

/// Why: Ctrl+C with nothing selected clears the draft, and in an empty editor it interrupts the turn. GPUI dispatches
/// it again on every auto-repeat, so a held Ctrl+C meant to clear a draft cleared it and then interrupted the agent
/// (R-DBDAA: each draft clear or interrupt needs a fresh press).
///
/// Spec: during a turn with a draft typed, a fresh Ctrl+C clears the draft; held repeats after it send nothing. After a
/// release, a fresh press sends `CancelTurn`.
#[gpui::test]
fn a_held_ctrl_c_clears_the_draft_and_interrupts_only_on_fresh_presses(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    assert!(h.editor_focused(), "the premise: the editor has focus");
    h.type_in("half a thought");

    press_shown(h.cx, "ctrl-c", false);
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    press_shown(h.cx, "ctrl-c", true);
    press_shown(h.cx, "ctrl-c", true);
    assert!(h.sent().is_empty(), "repeats interrupted nothing");
    test_support::release(h.cx, "ctrl-c");

    press_shown(h.cx, "ctrl-c", false);
    assert_eq!(h.sent(), [(DirectAgentInput::CancelTurn, true)]);
    test_support::release(h.cx, "ctrl-c");
}

/// Why: the held-key guard is for the editor's two destructive keys alone. Copying a selection and closing the slash
/// menu are not destructive, and a held key there must keep doing what it did (R-DBDAA: keep ordinary copying and menu
/// handling unchanged).
///
/// Spec: during a turn with the host holding one prompt and a draft selected, a fresh press of the platform's copy key
/// (Ctrl+C on Linux, where it is the same Copy the guard sees; Cmd+C on a Mac, where Ctrl+C copies nothing) copies the
/// draft and a held repeat copies it again, leaving the draft. With the draft replaced by `/`, which opens the slash
/// menu, a held Escape reaching the open menu closes it; it and further repeats keep `/` and the held prompt and send
/// nothing.
#[gpui::test]
fn held_keys_still_copy_a_selection_and_close_the_menu(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["queued"],
    ));
    h.choose();
    assert!(h.editor_focused(), "the premise: the editor has focus");
    assert_eq!(h.held(), ["queued"]);
    h.type_in("keep me");
    let editor = h.read(|view, _| view.composer_state()).unwrap();
    test_support::select_all_text(h.cx);
    assert!(
        !h.read(|_, cx| editor.selection_empty(cx)),
        "the premise: the draft is selected"
    );
    let copied = |h: &mut Harness<'_>| h.cx.read_from_clipboard().and_then(|item| item.text());
    let copy = if cfg!(target_os = "macos") {
        "cmd-c"
    } else {
        "ctrl-c"
    };

    h.cx.write_to_clipboard(ClipboardItem::new_string("before".into()));
    press_shown(h.cx, copy, false);
    assert_eq!(copied(&mut h).as_deref(), Some("keep me"));
    h.cx.write_to_clipboard(ClipboardItem::new_string("before".into()));
    press_shown(h.cx, copy, true);
    assert_eq!(
        copied(&mut h).as_deref(),
        Some("keep me"),
        "a held repeat still copies"
    );
    test_support::release(h.cx, copy);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("keep me")
    );

    keys(h.cx, "backspace");
    h.type_in("/");
    assert!(h.menu_open(), "the premise: `/` opened the menu");
    press_shown(h.cx, "escape", true);
    assert!(!h.menu_open(), "a held Escape still closes the menu");
    press_shown(h.cx, "escape", true);
    test_support::release(h.cx, "escape");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/"));
    assert_eq!(h.held(), ["queued"]);
    assert!(h.sent().is_empty());
}

// ---- Sending to the host's queue and taking prompts back (R-ATSYP, R-A70GF) ----------------------------------------

/// `snapshot` with `held` as the prompts the supervisor holds, oldest first, for the tests that need attachments on
/// them ([`holding`] makes bare ones).
fn holding_prompts(
    snapshot: DirectAgentOutput,
    held: Vec<farhelm_proto::direct_agent::QueuedPrompt>,
) -> DirectAgentOutput {
    let DirectAgentOutput::Snapshot(mut snapshot) = snapshot else {
        panic!("holding_prompts() takes a snapshot");
    };
    snapshot.queued_prompts = held;
    DirectAgentOutput::Snapshot(snapshot)
}

/// Why: the app holds no queue of its own any more (R-ATSYP): Enter hands a prompt to the host's single queue at once,
/// whatever the agent is doing, so it survives the app going away. A state that still held prompts back in the app
/// would lose them with it.
///
/// Spec: for each of an agent still starting, one working on a turn and one waiting on a permission request with no
/// turn running, a submitted prompt goes out at once, stamped for the live attachment, empties the editor and is on its
/// way, guessed bound for the host's queue.
#[gpui::test]
fn enter_sends_at_once_while_starting_working_or_waiting_on_a_question(cx: &mut TestAppContext) {
    let cases = [
        (
            "starting",
            in_phase(
                DirectAgentPhase::Starting,
                snapshot(Vec::new(), None, Vec::new()),
            ),
        ),
        ("working", snapshot(Vec::new(), turn_one(), Vec::new())),
        (
            "waiting on a question",
            snapshot(Vec::new(), None, vec![three_way_ask("r1", None)]),
        ),
    ];
    for (state, initial) in cases {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(initial);
        h.choose();
        assert!(
            h.editor_focused(),
            "{state}: the premise: the editor has focus"
        );
        h.submit("go");
        assert_eq!(h.sent(), [send_prompt("go")], "{state}");
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some(""),
            "{state}"
        );
        assert_eq!(h.in_flight(), ["go"], "{state}");
        assert_eq!(h.read(|view, _| view.bound_for_queue()), [true], "{state}");
        app.quit();
    }
}

/// Why: with no queue in the app, a prompt typed while the stream is down has nowhere to wait; clearing the editor
/// anyway would lose it. The app refuses it visibly instead and keeps the draft and its files, so sending it again once
/// the agent is back is one key (R-ATSYP).
///
/// Spec: with a chip attached and `unsent` typed, the link dropping and Enter send nothing, keep the text and the chip
/// and say the agent is not connected. Once the stream is live again the refusal is gone, and Enter sends the prompt
/// with the chip.
#[gpui::test]
fn enter_while_disconnected_is_refused_and_keeps_the_draft_and_chips(cx: &mut TestAppContext) {
    use super::view::NOT_CONNECTED_TEXT;
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo.toml");
    h.type_in("unsent");
    h.fake().drop_proven_link();
    settle(h.cx);
    assert!(
        !h.read(|view, _| view.is_live()),
        "the premise: the link is down"
    );
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("unsent"));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
    assert!(h.in_flight().is_empty());
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some(NOT_CONNECTED_TEXT)
    );
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    assert!(!h.has_element(REFUSAL_ID), "the reconnect answered it");
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [(
            DirectAgentInput::SendPrompt {
                text: "unsent".into(),
                attachments: vec!["/srv/up/Cargo.toml".into()],
            },
            true
        )]
    );
}

/// Why: R-A70GF. A prompt the host queued used to show twice, as the app's `sending…` row and as the host's queued
/// row, until its echo came a whole turn later. The host's queue update listing it is the host's answer, so it settles
/// the prompt there and then.
///
/// Spec: during a turn, a submitted prompt draws one `next  sending…` row and no queued row; the host's update listing
/// it draws one `next  queued` row and no `sending…` row.
#[gpui::test]
fn a_queue_update_listing_a_prompt_settles_its_sending_row(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    h.submit("next");
    assert_eq!(h.sent(), [send_prompt("next")]);
    let queued = format!("next{}", super::view::HELD_SUFFIX);
    let rows =
        |h: &mut Harness<'_>, row: &str| h.painted().1.iter().filter(|label| *label == row).count();
    assert_eq!(rows(&mut h, "next  sending…"), 1);
    assert_eq!(rows(&mut h, &queued), 0);
    h.send(queue_updated(&["next"], 1));
    assert_eq!(rows(&mut h, "next  sending…"), 0);
    assert_eq!(rows(&mut h, &queued), 1);
}

/// Why: the wire does not say which `SendPrompt` an echo or a queue entry answers, so the app settles a prompt on its
/// way by content. An older held prompt with the same text that the host sends on would then settle a newer one of the
/// user's that the host has not even listed yet, and that one, if refused or cut off, would vanish unnamed. The queue
/// update that takes the oldest prompt off the list announces the echo that follows (R-6A50T), so that echo is the
/// held prompt's, not the newer send's.
///
/// Spec: with the host holding `same` during a turn, `same` submitted again goes out. The host then sends the held
/// one on (its emptied queue, the turn's end, the echo): the new `same` is still on its way. The host's update listing
/// it settles it.
#[gpui::test]
fn an_older_held_prompts_dispatch_does_not_settle_a_newer_send_with_its_text(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["same"],
    ));
    h.choose();
    h.submit("same");
    assert_eq!(h.sent(), [send_prompt("same")]);
    assert_eq!(h.in_flight(), ["same"], "the premise: on its way");
    h.fake().output(queue_updated(&[], 1));
    h.fake().output(turn_one_done());
    h.send(user_prompt("same"));
    assert_eq!(
        h.in_flight(),
        ["same"],
        "the held prompt's echo is not ours"
    );
    h.send(queue_updated(&["same"], 2));
    assert!(h.in_flight().is_empty());
}

/// Why: R-A70GF. Several prompts can be on their way at once now that the app sends each at once, and a reconnect cuts
/// them all off. The new snapshot is the only word on them: one it shows delivered or held needs nothing, and resending
/// any would run it twice; the rest must not vanish. Only one fits in the editor, so the oldest goes there and the
/// others stay recallable by Up, with a note saying how many.
///
/// Spec: with the agent idle, `a`, `b`, `c` and `d` sent and none answered, a reattach whose snapshot ends with `a`'s
/// prompt and turn and holds `b` puts `c` back in the editor with the unsent note and "1 more" in it, leaves nothing on
/// its way, and sends nothing; walking Up from there reaches `d`.
#[gpui::test]
fn several_prompts_cut_off_by_a_reconnect_settle_against_the_snapshot(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    for text in ["a", "b", "c", "d"] {
        h.submit(text);
    }
    assert_eq!(
        h.sent(),
        [
            send_prompt("a"),
            send_prompt("b"),
            send_prompt("c"),
            send_prompt("d")
        ]
    );
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(holding(
        snapshot(
            vec![user_prompt("a"), turn_one_started()],
            turn_one(),
            Vec::new(),
        ),
        &["b"],
    ));
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("c"));
    assert!(h.in_flight().is_empty());
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(format!(
            "{UNSENT_TEXT}{}",
            more_text(HandedBack::CutOff, 1, HandedBack::CutOff)
        ))
    );
    assert!(h.sent().is_empty(), "nothing is resent");
    let mut walked = Vec::new();
    for _ in 0..4 {
        keys(h.cx, "up");
        walked.extend(h.read(|view, cx| view.draft(cx)));
    }
    assert!(walked.iter().any(|draft| draft == "d"), "{walked:?}");
}

/// Why: the host refuses a prompt past its queue's bounds (R-ATSYP), but its refusal reaches the app as a warning that
/// cannot name the prompt, which would then show `sending…` until the next reconnect while its text was gone from the
/// editor. The app checks the same bounds first, measuring as the host does, and keeps the draft.
///
/// Spec: during a turn with the host holding 15 prompts, a 16th goes out and a 17th is refused with the queue-full
/// note, its draft kept and nothing sent. With the host holding one escape-heavy prompt just under the byte bound, a
/// prompt that takes the total past it is refused with the too-large note, its draft kept and nothing sent.
#[gpui::test]
fn a_full_host_queue_refuses_the_prompt_and_keeps_the_draft(cx: &mut TestAppContext) {
    use super::view::{QUEUE_FULL_TEXT, QUEUE_TOO_LARGE_TEXT};
    use farhelm_proto::direct_agent::{
        DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES, DIRECT_AGENT_MAX_QUEUED_PROMPTS, queued_prompt_bytes,
    };
    {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let texts: Vec<String> = (0..DIRECT_AGENT_MAX_QUEUED_PROMPTS - 1)
            .map(|n| format!("p{n}"))
            .collect();
        let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
        h.attach(holding(
            snapshot(Vec::new(), turn_one(), Vec::new()),
            &texts,
        ));
        h.choose();
        h.submit("last fits");
        assert_eq!(h.sent(), [send_prompt("last fits")]);
        h.submit("one more");
        assert!(h.sent().is_empty());
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some("one more")
        );
        assert_eq!(
            test_support::label(h.cx, REFUSAL_ID).as_deref(),
            Some(QUEUE_FULL_TEXT)
        );
        app.quit();
    }
    let mut h = harness(cx);
    let heavy = "\u{1}".repeat(21_800);
    let added = "y".repeat(300);
    let held = queued_prompt_bytes(&heavy, &[]);
    assert!(
        held < DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES
            && held + queued_prompt_bytes(&added, &[]) > DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES,
        "the premise: the held prompt fits and the new one takes the total past the bound"
    );
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &[heavy.as_str()],
    ));
    h.choose();
    h.submit(&added);
    assert!(h.sent().is_empty());
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(added));
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some(QUEUE_TOO_LARGE_TEXT)
    );
}

/// Why: R-ATSYP: Escape takes the newest queued prompt back into the editor rather than dropping it, files and all, so
/// the user can edit it and send it again. The restored draft is kept as any draft is (R-F8PMQ), and a text that reads
/// as a command must not open the slash menu over it.
///
/// Spec: with the host holding `look at this` with two files during a turn, Escape in the empty editor asks for it
/// back; the host's confirmation puts the text in the editor and both files back as chips, keeps them as the session's
/// draft, and leaves the menu closed.
#[gpui::test]
fn a_retracted_prompt_returns_with_its_attachments(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let files = vec!["/srv/up/a.png".to_owned(), "/srv/up/b.txt".to_owned()];
    h.attach(holding_prompts(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        vec![farhelm_proto::direct_agent::QueuedPrompt {
            id: 1,
            text: "look at this".into(),
            attachments: files.clone(),
        }],
    ));
    h.choose();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    h.send(retracted(&[], 1, 1));
    h.present();
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("look at this")
    );
    assert_eq!(h.read(|view, _| view.chips()), files);
    let kept =
        h.cx.update(|_, cx| crate::drafts::prompt("s1", cx))
            .unwrap();
    assert_eq!(kept.text, "look at this");
    assert_eq!(
        kept.attachments
            .iter()
            .map(|(_, path)| path.clone())
            .collect::<Vec<_>>(),
        files
    );
    assert!(!h.menu_open());
    assert!(!h.has_element(NOTE_ID), "a clean take-back needs no note");
}

/// Why: a prompt that went out as the agent's own `/clear` must come back as that prompt: Enter on the text alone
/// would run Farhelm's `/clear` and discard everything waiting (R-51AQN, R-P8XKC). A name with a hidden character must
/// come back in its escaped spelling and still go out raw (R-67S0N, R-TVR0D).
///
/// Spec: with the agent's `clear` and `evil<U+202E>cmd` advertised, the host holding `/clear` during a turn, Escape
/// takes it back; it comes back with the menu closed, and Enter sends it as a prompt, not `NewConversation`. Holding
/// `/evil<U+202E>cmd` instead, the prompt taken back shows escaped, and Enter sends it with the raw character.
#[gpui::test]
fn a_retracted_command_prompt_comes_back_escaped_and_stays_a_prompt(cx: &mut TestAppContext) {
    for (held, shown) in [
        ("/clear", "/clear"),
        ("/evil\u{202e}cmd", "/evil<U+202E>cmd"),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let mut meta = settings();
        meta.commands.push(command("clear", None));
        meta.commands.push(command("evil\u{202e}cmd", None));
        h.attach(holding(
            advertising(snapshot(Vec::new(), turn_one(), Vec::new()), meta),
            &[held],
        ));
        h.choose();
        keys(h.cx, "escape");
        assert_eq!(h.sent(), [retract(1)], "{shown}");
        h.send(retracted(&[], 1, 1));
        h.present();
        assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(shown));
        assert!(!h.menu_open(), "{shown}: the take-back opened no menu");
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt(held)], "{shown}");
        app.quit();
    }
}

/// Why: a retraction's confirmation can arrive after the user started typing something new, and putting the prompt in
/// the editor then would overwrite their draft (R-RBT5F). It goes to the prompt history instead, named beside the
/// draft so it is not lost unseen.
///
/// Spec: with the host holding `queued` during a turn, Escape asks for it back; `new draft` is typed before the host
/// confirms; the confirmation leaves `new draft` in the editor and a note naming `queued`, and Up then brings `queued`
/// back.
#[gpui::test]
fn a_retraction_meets_a_draft_typed_meanwhile(cx: &mut TestAppContext) {
    use super::view::RETRACTED_NAMED_TEXT;
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["queued"],
    ));
    h.choose();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    h.type_in("new draft");
    h.send(retracted(&[], 1, 1));
    h.present();
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("new draft")
    );
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(format!("{RETRACTED_NAMED_TEXT}queued"))
    );
    keys(h.cx, "up");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("queued"));
}

/// The host holding `review these` with three screenshots, as the attachments tests below take it back.
fn holding_screenshots(snapshot: DirectAgentOutput) -> DirectAgentOutput {
    holding_prompts(
        snapshot,
        vec![farhelm_proto::direct_agent::QueuedPrompt {
            id: 1,
            text: "review these".into(),
            attachments: vec![
                "/srv/up/a.png".into(),
                "/srv/up/b.png".into(),
                "/srv/up/c.png".into(),
            ],
        }],
    )
}

/// Why: the prompt history keeps text alone, so a taken-back prompt named beside a draft loses its attachments. Up and
/// Enter would then send its text without the files it was written about, and the agent would never see them; the
/// note has to say so, whichever way the editor was taken (R-ATSYP).
///
/// Spec: with the host holding `review these` with three files during a turn, Escape asks for it back and `new draft`
/// is typed before the host confirms; the confirmation leaves `new draft` and no chips in the editor and a note naming
/// `review these` that says to attach its 3 files again; Up brings back its text alone.
#[gpui::test]
fn a_retraction_with_files_meeting_a_draft_says_to_attach_them_again(cx: &mut TestAppContext) {
    use super::view::{HandedBack, named_text};
    let mut h = harness(cx);
    h.attach(holding_screenshots(snapshot(
        Vec::new(),
        turn_one(),
        Vec::new(),
    )));
    h.choose();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    h.type_in("new draft");
    h.send(retracted(&[], 1, 1));
    h.present();
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("new draft")
    );
    assert!(h.read(|view, _| view.chips().is_empty()));
    let note = named_text(HandedBack::Retracted, 0, 3);
    assert!(note.contains("re-attach its 3 files"), "{note}");
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(format!("{note}review these"))
    );
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("review these")
    );
    assert!(h.read(|view, _| view.chips().is_empty()));
}

/// Why: files added while a retraction waits are a draft too. A text-only prompt put back beside them would go out
/// with them on the next Enter, a prompt the user never wrote, and a prompt with files of its own beside an upload
/// under way could come back with only some of them (R-1S9PD). Both go to the prompt history, named, and the editor
/// stays as the user left it (R-RBT5F).
///
/// Spec: with the host holding `queued` (no files) during a turn, Escape asks for it back, and a file attached before
/// the host confirms leaves the editor with that one chip, no text, and a note naming `queued`; Up brings it back.
/// With the host holding `review these` with three files instead, a file dropped before the confirmation whose upload
/// stays under way leaves the editor empty with no chips and a note that says to attach its 3 files again.
#[gpui::test]
fn files_added_meanwhile_keep_a_retraction_out_of_the_editor(cx: &mut TestAppContext) {
    use super::view::{HandedBack, RETRACTED_NAMED_TEXT, named_text};
    {
        let mut h = harness(cx);
        h.attach(holding(
            snapshot(Vec::new(), turn_one(), Vec::new()),
            &["queued"],
        ));
        h.choose();
        keys(h.cx, "escape");
        assert_eq!(h.sent(), [retract(1)]);
        h.attach_file(real_file(), "/srv/keep");
        assert_eq!(
            h.read(|view, _| view.chips()),
            ["/srv/keep"],
            "the premise: a chip, and no text"
        );
        h.send(retracted(&[], 1, 1));
        h.present();
        assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
        assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
        assert_eq!(
            test_support::label(h.cx, NOTE_ID),
            Some(format!("{RETRACTED_NAMED_TEXT}queued"))
        );
        keys(h.cx, "up");
        assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("queued"));
    }

    let mut app = cx.new_app();
    let mut h = harness(&mut app);
    h.attach(holding_screenshots(snapshot(
        Vec::new(),
        turn_one(),
        Vec::new(),
    )));
    h.choose();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    h.drop_file(&real_file());
    assert_eq!(
        h.read(|view, cx| view.attachments().read(cx).outstanding()),
        1,
        "the premise: an upload is under way"
    );
    h.send(retracted(&[], 1, 1));
    h.present();
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert!(h.read(|view, _| view.chips().is_empty()));
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(format!(
            "{}review these",
            named_text(HandedBack::Retracted, 0, 3)
        ))
    );
    app.quit();
}

/// Why: R-DBDAA. A retraction waits for the host's answer, and the queue on screen still shows the prompt until then.
/// A second fresh press would otherwise find the same prompt newest and ask again, or, read as nothing to take back,
/// cancel the turn.
///
/// Spec: with the host holding `a` and `b` during a turn, Escape asks for `b` back; two more fresh presses before the
/// answer send nothing; the confirmation puts `b` in the editor.
#[gpui::test]
fn a_repeat_escape_while_a_retraction_is_pending_sends_nothing_more(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["a", "b"],
    ));
    h.choose();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(2)]);
    assert_eq!(h.read(|view, _| view.retracting()), Some(2));
    keys(h.cx, "escape");
    keys(h.cx, "escape");
    assert!(h.sent().is_empty(), "no second take-back and no cancel");
    h.send(retracted(&["a"], 1, 2));
    h.present();
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("b"));
    assert_eq!(h.read(|view, _| view.retracting()), None);
}

/// Why: another viewer of the same session can take a prompt back too, and the update says only which prompt went.
/// This viewer asked for nothing, so nothing comes into its editor; and a press aimed at the prompt that went, before
/// a frame shows it gone, must neither take back the next one nor cancel the turn (R-DBDAA).
///
/// Spec: with the host holding `a` and `b` during a turn and a frame showing both, an update naming `b` taken back
/// leaves `a` held, the editor empty and no note; an Escape before the next frame is shown sends nothing.
#[gpui::test]
fn another_viewers_retraction_only_updates_the_list(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["a", "b"],
    ));
    h.choose();
    test_support::show_next_frame(h.cx);
    h.send(retracted(&["a"], 1, 2));
    assert_eq!(h.held(), ["a"]);
    h.cx.simulate_keystrokes("escape");
    settle(h.cx);
    assert!(h.sent().is_empty(), "a stale press takes nothing back");
    h.present();
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert!(!h.has_element(NOTE_ID));
}

/// Why: R-A70GF, R-ACCKR. A retraction cut off by a reconnect has no answer, and the new attachment's ids need not be
/// the old one's, so the new snapshot settles it by content: a prompt still held never went (the user can press again);
/// one missing from it was taken back and its confirmation lost, so it comes back into the editor.
///
/// Spec: with the host holding `a` during a turn, Escape asks for it back and the link drops; a reattach still holding
/// `a` restores nothing and leaves no retraction waiting, and Escape asks again on the new attachment. The link drops
/// again, and a reattach holding nothing puts `a` in the editor.
#[gpui::test]
fn a_retraction_cut_off_by_a_reconnect_settles_against_the_snapshot(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["a"],
    ));
    h.choose();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["a"],
    ));
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert_eq!(h.read(|view, _| view.retracting()), None);
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("a"));
    assert!(h.sent().is_empty());
}

/// Why: R-A70GF, R-PXT0D. A retraction whose answer a reconnect cut off may never have reached the host, and the
/// prompt may have gone to the agent meanwhile, followed by others, so it is neither held nor the newest prompt. Put
/// back in the editor, Enter would run it twice; it is named and kept in the prompt history instead. A closed run
/// takes nothing more, and the prompt must still not vanish unnamed.
///
/// Spec: with the host holding `a` during a turn, Escape asks for it back and the link drops; a reattach whose
/// transcript shows `a` and then `b`, holding nothing, leaves the editor empty with a note naming `a` as unconfirmed,
/// and Up brings `a` back. Done again with a reattach showing the agent exited, holding nothing and with no prompt in
/// its transcript, the note names `a` as left unsent by the agent's end.
#[gpui::test]
fn a_cut_off_retraction_that_may_have_gone_is_named_not_put_back(cx: &mut TestAppContext) {
    use super::view::{ENDED_UNSENT_TEXT, UNSENT_NAMED_TEXT};
    // Each case: the reattach's transcript, the note it leaves, and whether the agent exited, in which case the prompt
    // is named as dropped rather than kept in the prompt history for Up.
    for (transcript, note, exited) in [
        (
            vec![user_prompt("a"), user_prompt("b")],
            format!("{UNSENT_NAMED_TEXT}a"),
            false,
        ),
        (
            vec![DirectAgentOutput::Exited {
                code: Some(0),
                signal: None,
            }],
            format!("{ENDED_UNSENT_TEXT}a"),
            true,
        ),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(holding(
            snapshot(Vec::new(), turn_one(), Vec::new()),
            &["a"],
        ));
        h.choose();
        keys(h.cx, "escape");
        assert_eq!(h.sent(), [retract(1)]);
        h.fake().drop_proven_link();
        settle(h.cx);
        h.attach(snapshot(transcript, None, Vec::new()));
        h.present();
        assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
        assert_eq!(h.read(|view, _| view.retracting()), None);
        assert_eq!(test_support::label(h.cx, NOTE_ID), Some(note));
        if !exited {
            keys(h.cx, "up");
            assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("a"));
        }
        assert!(h.sent().is_empty());
        app.quit();
    }
}

/// Why: a reconnect can cut off a retraction and a later prompt together. Both come back, under one note that says
/// what happened to both: the connection dropped before either was confirmed. Labelling the second as taken back from
/// the queue would claim the user took back a prompt whose fate is unknown, and would hide the count of the others.
///
/// Spec: with the host holding `a` during a turn, Escape asks for it back, `b` is sent, and the link drops; a reattach
/// holding nothing with no prompt in its transcript puts `a` in the editor with the unconfirmed note saying 1 more is
/// in the prompt history, and Up brings back `b`.
#[gpui::test]
fn a_cut_off_retraction_and_prompt_come_back_under_one_note(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["a"],
    ));
    h.choose();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    h.submit("b");
    assert_eq!(h.sent(), [send_prompt("b")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.present();
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("a"));
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(format!(
            "{UNSENT_TEXT}{}",
            more_text(HandedBack::CutOff, 1, HandedBack::CutOff)
        ))
    );
    keys(h.cx, "up");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("b"));
}

/// Why: R-A70GF. A refusal reaches the viewer as a warning that names no prompt, so a refused prompt would show as
/// sending until the next reconnect, and while it did, Escape would neither take back a queued prompt nor stop the
/// turn. Input on one attachment is handled in order, so once a later prompt settles, the earlier one was refused:
/// it comes back to the editor, and Escape works again.
///
/// Spec: during a turn, `first` goes out bound for the queue and the host answers with a warning only; `second` goes
/// out and the host's update lists it. `first` is then in the editor with the refused note and no longer on its way;
/// with the draft cleared, Escape asks for `second` back.
#[gpui::test]
fn a_refused_prompt_comes_back_once_a_later_one_settles(cx: &mut TestAppContext) {
    use super::view::REFUSED_TEXT;
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    h.submit("first");
    assert_eq!(h.sent(), [send_prompt("first")]);
    h.send(refusal_warning());
    assert_eq!(
        h.in_flight(),
        ["first"],
        "the premise: the warning settles nothing"
    );
    h.submit("second");
    assert_eq!(h.sent(), [send_prompt("second")]);
    assert_eq!(h.read(|view, _| view.bound_for_queue()), [true, true]);
    h.send(queue_updated(&["second"], 1));
    h.present();
    assert!(h.in_flight().is_empty());
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("first"));
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(REFUSED_TEXT.to_owned())
    );
    keys(h.cx, "ctrl-c");
    h.present();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
}

/// Why: R-A70GF's accepted gap. With nothing sent after it, a refused prompt cannot be told from one still on its way,
/// so it shows as sending until the next reconnect, and Escape, which cannot take back a prompt with no id yet, does
/// nothing meanwhile. Ctrl+C never takes a prompt back, so it must still stop the turn.
///
/// Spec: with the host holding `held` during a turn, `mine` goes out bound for the queue and the host answers with a
/// warning only; `mine` still shows as sending, Escape sends nothing, and Ctrl+C sends `CancelTurn`.
#[gpui::test]
fn a_refused_prompt_alone_holds_escape_back_but_not_ctrl_c(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["held"],
    ));
    h.choose();
    h.submit("mine");
    assert_eq!(h.sent(), [send_prompt("mine")]);
    assert_eq!(h.read(|view, _| view.bound_for_queue()), [true]);
    h.send(refusal_warning());
    h.present();
    assert!(h.read(|view, _| view.sending() == Some("mine")));
    keys(h.cx, "escape");
    assert!(h.sent().is_empty(), "no take-back and no cancel");
    keys(h.cx, "ctrl-c");
    assert_eq!(h.sent(), [(DirectAgentInput::CancelTurn, true)]);
}

/// Why: R-A70GF, R-RBT5F. A refused prompt handed back while the user has started a new draft must neither overwrite
/// nor join it; it goes to the prompt history, and the note says the host did not take it, so the user does not read
/// it as sent or as taken back.
///
/// Spec: during a turn, `first` goes out and the host answers with a warning only; `second` goes out and `draft` is
/// typed; the host's update listing `second` leaves `draft` in the editor, names `first` with the refused words, and
/// walking Up reaches `first`.
#[gpui::test]
fn a_refused_prompt_meeting_a_draft_is_named_not_put_back(cx: &mut TestAppContext) {
    use super::view::REFUSED_NAMED_TEXT;
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    h.submit("first");
    h.send(refusal_warning());
    h.submit("second");
    assert_eq!(h.sent(), [send_prompt("first"), send_prompt("second")]);
    h.cx.simulate_input("draft");
    settle(h.cx);
    h.send(queue_updated(&["second"], 1));
    h.present();
    assert!(h.in_flight().is_empty());
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("draft"));
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(format!("{REFUSED_NAMED_TEXT}first"))
    );
    // The prompt history walks back from the newest prompt sent, so the handed-back one is reached a few presses in.
    let mut walked = Vec::new();
    for _ in 0..3 {
        keys(h.cx, "up");
        walked.extend(h.read(|view, cx| view.draft(cx)));
    }
    assert!(walked.iter().any(|draft| draft == "first"), "{walked:?}");
}

/// Why: R-A70GF. On an agent that takes prompts mid-turn, a prompt goes to the agent rather than the queue, so what
/// settles a later prompt is its `UserPrompt` echo, not a queue update. The refusal inference must hold on that path
/// too, or the refused prompt would show as sending until the next reconnect.
///
/// Spec: with an agent that takes prompts mid-turn running a turn, `first` goes out bound for the agent and the host
/// answers with a warning only; `second` goes out and its echo comes. `first` is then in the editor with the refused
/// note, and nothing is on its way.
#[gpui::test]
fn a_refusal_is_inferred_from_a_later_prompts_echo(cx: &mut TestAppContext) {
    use super::view::REFUSED_TEXT;
    let mut h = harness(cx);
    h.attach(taking_prompts_mid_turn(snapshot(
        Vec::new(),
        turn_one(),
        Vec::new(),
    )));
    h.choose();
    h.submit("first");
    assert_eq!(
        h.read(|view, _| view.bound_for_queue()),
        [false],
        "the premise: bound for the agent"
    );
    h.send(refusal_warning());
    h.submit("second");
    assert_eq!(h.sent(), [send_prompt("first"), send_prompt("second")]);
    h.send(user_prompt("second"));
    h.present();
    assert!(h.in_flight().is_empty());
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("first"));
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(REFUSED_TEXT.to_owned())
    );
}

/// Why: R-A70GF, R-1S9PD. When several prompts with files are refused at once, only the oldest comes back whole; the
/// prompt history keeps the others' text alone, so the note must say how many of their files the user has to attach
/// again, or they would go out without them unremarked.
///
/// Spec: during a turn, `a` goes out with one file and `b` with one file, each answered by a warning only; `c` goes
/// out and the host's update lists it. `a` is in the editor with its chip, and the note gives the refused words and
/// says 1 more is in the prompt history without its 1 file; walking Up from the draft reaches `b`.
#[gpui::test]
fn several_refused_prompts_with_files_say_which_files_to_attach_again(cx: &mut TestAppContext) {
    use super::view::REFUSED_TEXT;
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    h.attach_file(real_file(), "/srv/up/a");
    h.submit("a");
    h.send(refusal_warning());
    h.attach_file(real_file(), "/srv/up/b");
    h.submit("b");
    h.send(refusal_warning());
    h.submit("c");
    assert_eq!(
        h.sent(),
        [
            send_prompt_with("a", &["/srv/up/a"]),
            send_prompt_with("b", &["/srv/up/b"]),
            send_prompt("c"),
        ]
    );
    h.send(queue_updated(&["c"], 1));
    h.present();
    assert!(h.in_flight().is_empty());
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("a"));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/a"]);
    let more = super::view::more_unsent_text(
        HandedBack::Refused,
        More {
            count: 1,
            why: Some(HandedBack::Refused),
            files: 1,
        },
        true,
    );
    assert!(more.contains("without its 1 file"), "the premise: {more}");
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(format!("{REFUSED_TEXT}{more}"))
    );
    // The prompt history walks back from the newest prompt sent, so the handed-back one is reached a few presses in.
    let mut walked = Vec::new();
    for _ in 0..4 {
        keys(h.cx, "up");
        walked.extend(h.read(|view, cx| view.draft(cx)));
    }
    assert!(walked.iter().any(|draft| draft == "b"), "{walked:?}");
}

/// Why: a note has room for one handed-back prompt's words, and the others go to the prompt history under a count.
/// When those others came back for another reason, the count must say so: a refused prompt counted as "taken back"
/// reads as one the user asked for, and the user would not send it again.
///
/// Spec: with the host holding `held` during a turn, Escape asks for it back; `first` goes out and is answered by a
/// warning only, and `second` goes out. One update confirms the retraction and lists `second`: `held` is in the
/// editor, and the note gives the taken-back words and says 1 more, not taken by the agent's host, is in the prompt
/// history.
#[gpui::test]
fn a_prompt_handed_back_for_another_reason_keeps_it_in_the_note(cx: &mut TestAppContext) {
    use super::view::RETRACTED_TEXT;
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["held"],
    ));
    h.choose();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    h.submit("first");
    h.send(refusal_warning());
    h.submit("second");
    assert_eq!(h.sent(), [send_prompt("first"), send_prompt("second")]);
    h.send(retracted(&["second"], 2, 1));
    h.present();
    assert!(h.in_flight().is_empty());
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("held"));
    let note = test_support::label(h.cx, NOTE_ID).expect("a note");
    assert_eq!(
        note,
        format!(
            "{RETRACTED_TEXT}{}",
            more_text(HandedBack::Retracted, 1, HandedBack::Refused)
        )
    );
    assert!(
        note.contains("rejected by the host"),
        "the reason is said: {note}"
    );
}

/// Why: R-DBDAA. The newest waiting prompt on screen can be one still on its way to the host's queue, which has no id
/// to take it back by yet. Taking back the older held prompt instead would take the wrong one, and cancelling the turn
/// would be worse; the press does nothing, and once the host lists the prompt Escape takes it back.
///
/// Spec: with the host holding `held` during a turn, `mine` goes out, bound for the queue, and Escape sends nothing;
/// once the host's update lists `mine` after `held`, Escape asks for `mine` back.
#[gpui::test]
fn escape_over_a_prompt_still_on_its_way_does_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["held"],
    ));
    h.choose();
    h.submit("mine");
    assert_eq!(h.sent(), [send_prompt("mine")]);
    assert_eq!(
        h.read(|view, _| view.bound_for_queue()),
        [true],
        "the premise"
    );
    keys(h.cx, "escape");
    assert!(h.sent().is_empty(), "no take-back and no cancel");
    h.send(queue_updated(&["held", "mine"], 1));
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(2)]);
}

/// Why: chips in the editor, or an upload under way that will become one, are a draft a taken-back prompt would land
/// beside, so they hold a retraction back, as they keep a confirmed one out of the editor; but with nothing queued,
/// Escape is the user stopping the turn, and files waiting to go with the next prompt must not take that away
/// (R-DBDAA).
///
/// Spec: during a turn with nothing queued and either a chip attached or a dropped file still uploading, Escape in the
/// editor with no text sends `CancelTurn`. With the host holding `a` and either of them, Escape sends nothing and `a`
/// stays held.
#[gpui::test]
fn escape_with_chips_or_an_upload_and_nothing_queued_still_cancels(cx: &mut TestAppContext) {
    for uploading in [false, true] {
        for queued in [false, true] {
            let mut app = cx.new_app();
            let mut h = harness(&mut app);
            let initial = snapshot(Vec::new(), turn_one(), Vec::new());
            h.attach(if queued {
                holding(initial, &["a"])
            } else {
                initial
            });
            h.choose();
            if uploading {
                h.drop_file(&real_file());
                assert_eq!(
                    h.read(|view, cx| view.attachments().read(cx).outstanding()),
                    1,
                    "the premise: an upload is under way"
                );
            } else {
                h.attach_file(real_file(), "/srv/up/Cargo.toml");
            }
            assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
            keys(h.cx, "escape");
            if queued {
                assert!(
                    h.sent().is_empty(),
                    "uploading {uploading}: the draft holds the take-back, and nothing cancels"
                );
                assert_eq!(h.held(), ["a"]);
            } else {
                assert_eq!(
                    h.sent(),
                    [(DirectAgentInput::CancelTurn, true)],
                    "uploading {uploading}"
                );
            }
            app.quit();
        }
    }
}

// ---- Interrupting before the turn appears (R-DBDAA) -----------------------------------------------------------------

impl Harness<'_> {
    /// The live editor is empty and the desktop still knows of no turn. Without checking that last part a
    /// mid-turn case could pass by cancelling the old turn.
    fn assert_interrupt_gap(&mut self, phase: DirectAgentPhase) {
        assert!(self.editor_focused());
        self.read(|view, cx| {
            assert!(view.is_live());
            assert_eq!(view.draft(cx).as_deref(), Some(""));
            assert_eq!(view.transcript().phase(), Some(phase));
            assert!(view.transcript().turn().is_none());
        });
    }

    /// Stop delivery at a live startup prompt. A load's history looks exactly like a launch prompt here, so
    /// nothing can go out yet, even if the user repeats the key.
    fn interrupt_startup_prompt(&mut self, text: &str, presses: &str) {
        self.send(user_prompt(text));
        self.assert_interrupt_gap(DirectAgentPhase::Starting);
        assert!(self.read(|view, _| view.transcript().settling_startup_prompt()));
        keys(self.cx, presses);
        assert!(self.sent().is_empty(), "the prompt may still be history");
    }
}

/// Either key must reach the same attachment right after the prompt, even if the supervisor has only told us
/// that the previous turn finished. An idle agent gets the same interrupt whether or not it takes prompts
/// mid-turn. The echo clears the sending slot, so test each side of it separately.
#[gpui::test]
fn both_keys_cancel_before_and_after_the_prompt_echo(cx: &mut TestAppContext) {
    for (key, echoed) in [
        ("escape", false),
        ("escape", true),
        ("ctrl-c", false),
        ("ctrl-c", true),
    ] {
        for (takes_mid_turn, turn) in [(false, None), (true, None), (true, turn_one())] {
            let mut app = cx.new_app();
            let mut h = harness(&mut app);
            let initial = snapshot(Vec::new(), turn, Vec::new());
            h.attach(if takes_mid_turn {
                taking_prompts_mid_turn(initial)
            } else {
                initial
            });
            h.choose();
            if takes_mid_turn {
                assert_mid_turn_premise(&mut h, turn.map(|active| active.turn), false);
            } else {
                h.assert_interrupt_gap(DirectAgentPhase::Ready);
                assert!(!h.read(|view, _| view.transcript().meta().mid_turn_prompts));
            }
            h.submit("work");
            assert_eq!(h.sent(), [send_prompt("work")]);
            if turn.is_some() {
                h.send(turn_one_done());
            }
            if echoed {
                h.send(user_prompt("work"));
            }
            h.assert_interrupt_gap(DirectAgentPhase::Ready);
            assert!(h.sent().is_empty(), "nothing cancelled before the key");
            assert!(
                !h.read(|view, _| view.bound_for_queue().contains(&true)),
                "the premise: the prompt was guessed bound for the agent, so it starts a turn"
            );
            assert_eq!(
                h.read(|view, _| view.sending().map(str::to_owned))
                    .as_deref(),
                (!echoed).then_some("work")
            );
            keys(h.cx, key);
            assert_eq!(
                h.sent(),
                [(DirectAgentInput::CancelTurn, true)],
                "{key}, takes_mid_turn={takes_mid_turn}, turn={turn:?}, echoed={echoed}"
            );
            if !echoed {
                h.send(user_prompt("work"));
            }
            h.send(DirectAgentOutput::TurnStarted {
                turn: if turn.is_some() { 2 } else { 1 },
                started_at_ms: 2,
            });
            assert!(h.sent().is_empty(), "the start must not repeat the key");
            app.quit();
        }
    }
}

/// A prompt held at the supervisor is out of reach of Ctrl+C: it neither withdraws the prompt nor anticipates the turn
/// the prompt will start (Escape takes a held prompt back, which the queue tests cover). Once the prompt goes to the
/// ready agent, its live echo alone suffices to interrupt.
#[gpui::test]
fn a_ready_relay_is_interruptible_without_a_local_send(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["held"],
    ));
    h.choose();
    h.send(turn_one_done());
    h.assert_interrupt_gap(DirectAgentPhase::Ready);
    assert_eq!(h.read(|view, _| view.transcript().held().len()), 1);
    keys(h.cx, "ctrl-c");
    assert!(
        h.sent().is_empty(),
        "Ctrl+C sends nothing for a held prompt"
    );
    assert_eq!(h.read(|view, _| view.transcript().held().len()), 1);
    // The supervisor lists its emptied queue ahead of the prompt it sends, in the same batch.
    h.fake().output(queue_updated(&[], 1));
    h.send(user_prompt("held"));
    h.assert_interrupt_gap(DirectAgentPhase::Ready);
    assert!(h.read(|view, _| view.transcript().held().is_empty() && view.sending().is_none()));
    assert!(h.sent().is_empty());
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [(DirectAgentInput::CancelTurn, true)]);
    h.send(DirectAgentOutput::TurnStarted {
        turn: 2,
        started_at_ms: 2,
    });
    assert!(h.sent().is_empty());
}

/// A viewer gets the refusal as a warning with no prompt identity (R-A70GF).
fn refusal_warning() -> DirectAgentOutput {
    DirectAgentOutput::Notice {
        kind: NoticeKind::Warning,
        text: "Input refused".into(),
    }
}

/// A warning can leave a prompt's fate unknown. Let the supervisor decide whether anything runs, and leave
/// reconciliation to the next snapshot even after the user interrupts.
#[gpui::test]
fn a_warning_does_not_settle_or_prevent_interrupting_a_send(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.assert_interrupt_gap(DirectAgentPhase::Ready);
    keys(h.cx, "escape ctrl-c");
    assert!(h.sent().is_empty(), "idle");
    h.submit("work");
    assert_eq!(h.sent(), [send_prompt("work")]);
    h.send(refusal_warning());
    h.assert_interrupt_gap(DirectAgentPhase::Ready);
    assert!(h.read(|view, _| view.sending() == Some("work")));
    keys(h.cx, "ctrl-c");
    assert_eq!(h.sent(), [(DirectAgentInput::CancelTurn, true)]);
    assert!(h.read(|view, _| view.sending() == Some("work")));
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("work"));
    assert!(h.sent().is_empty());
}

/// A launch can start a turn before the viewer learns that the agent is ready (R-6A50T). Leave the
/// attachment live and the editor focused while the agent still reads as starting.
fn starting_agent(cx: &mut TestAppContext) -> Harness<'_> {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    h.assert_interrupt_gap(DirectAgentPhase::Starting);
    h
}

/// A single Escape in the gap must be enough. Repeating it still asks only once, and a press after the
/// start needs no confirmation even if the agent still reads as starting. A press that arms the interrupt is the
/// editor's: a tooltip showing before it stays open (R-DBDAA).
#[gpui::test]
fn a_launch_prompt_needs_its_turn_start_to_confirm_one_interrupt(cx: &mut TestAppContext) {
    for presses in ["escape", "ctrl-c", "escape escape"] {
        let mut app = cx.new_app();
        let mut h = starting_agent(&mut app);
        let _tip = h.show_tooltip();
        h.interrupt_startup_prompt("launch", presses);
        assert!(
            h.tooltip_shown(),
            "{presses}: an armed interrupt is the editor's key, not the tooltip's"
        );
        h.send(turn_one_started());
        assert_eq!(h.sent(), [(DirectAgentInput::CancelTurn, true)]);
        assert_eq!(h.read(|view, _| view.transcript().turn()), turn_one());
        assert_eq!(
            h.read(|view, _| view.transcript().phase()),
            Some(DirectAgentPhase::Starting)
        );
        keys(h.cx, "ctrl-c");
        assert_eq!(h.sent(), [(DirectAgentInput::CancelTurn, true)]);
        h.send(phase_changed(DirectAgentPhase::Ready));
        assert!(h.sent().is_empty());
        app.quit();
    }
}

/// Why: a prompt the supervisor releases as the agent becomes ready has no turn the app knows of yet, so a press then
/// arms one interrupt that the turn's start confirms (R-DBDAA). The interrupt reaches the host only after the step
/// that started the turn. An agent that takes prompts mid-turn gets every prompt the host still holds in that same
/// step, each taking over the turn before, so an interrupt sent then would stop a prompt the user queued, not the turn
/// the press was aimed at. It is dropped instead. An agent that takes prompts only between turns keeps the others
/// waiting, so there the interrupt stops the released prompt's turn and nothing else.
///
/// Spec: with the agent starting and the host holding `held`, a prompt submitted now goes out, guessed bound for the
/// queue, and the host's update lists it behind `held`. The host releasing `held` (the update leaving `next`, then
/// `held`'s echo) and two Ctrl+C presses send nothing. For an agent that takes prompts only between turns, turn 1's
/// start and Ready in one delivery then send one `CancelTurn` and `next` stays held. For one that takes them mid-turn,
/// turn 1's start, the update leaving nothing, turn 1's end, `next`'s echo, turn 2's start and Ready send nothing.
#[gpui::test]
fn a_startup_interrupt_never_stops_a_queued_prompt_that_takes_over(cx: &mut TestAppContext) {
    for mid_turn in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let starting = in_phase(
            DirectAgentPhase::Starting,
            snapshot(Vec::new(), None, Vec::new()),
        );
        h.attach(holding(
            if mid_turn {
                taking_prompts_mid_turn(starting)
            } else {
                starting
            },
            &["held"],
        ));
        h.choose();
        assert_eq!(
            h.read(|view, _| view.transcript().meta().mid_turn_prompts),
            mid_turn,
            "the premise"
        );
        h.submit("next");
        assert_eq!(h.sent(), [send_prompt("next")]);
        assert_eq!(h.read(|view, _| view.bound_for_queue()), [true]);
        h.send(queue_updated(&["held", "next"], 1));
        assert_eq!(h.held(), ["held", "next"]);
        assert!(h.in_flight().is_empty());
        // The supervisor lists its shortened queue ahead of the prompt it releases, in the same batch.
        h.fake().output(queue_updated(&["next"], 2));
        h.interrupt_startup_prompt("held", "ctrl-c ctrl-c");
        assert_eq!(h.held(), ["next"]);

        if mid_turn {
            h.fake().output(turn_one_started());
            h.fake().output(queue_updated(&[], 3));
            h.fake().output(turn_one_done());
            h.fake().output(user_prompt("next"));
            h.fake().output(DirectAgentOutput::TurnStarted {
                turn: 2,
                started_at_ms: 1,
            });
            h.send(phase_changed(DirectAgentPhase::Ready));
            assert!(h.sent().is_empty(), "the interrupt would stop `next`");
            assert_eq!(
                h.read(|view, _| view.transcript().turn().map(|turn| turn.turn)),
                Some(2)
            );
        } else {
            // Queue both events before giving the pump a turn, so the start and Ready share a batch.
            h.fake().output(turn_one_started());
            h.send(phase_changed(DirectAgentPhase::Ready));
            assert_eq!(h.sent(), [(DirectAgentInput::CancelTurn, true)]);
            assert_eq!(h.held(), ["next"]);
        }
        app.quit();
    }
}

/// Why: the other half of the startup interrupt's disarm (R-DBDAA). A prompt of the user's still on its way when the
/// startup turn starts reaches the supervisor ahead of the interrupt, input on one attachment staying in order, and an
/// agent that takes prompts mid-turn starts it at once, so the interrupt would stop that prompt rather than the
/// startup turn. An agent that takes prompts only between turns queues it, so there the interrupt still stops the
/// startup turn.
///
/// Spec: with the agent starting and nothing held, `next` is submitted and stays on its way, the startup prompt
/// `launch` is echoed, and a Ctrl+C sends nothing. Turn 1's start then sends nothing for an agent that takes prompts
/// mid-turn, and one `CancelTurn` for one that does not; `next` is still on its way either way.
#[gpui::test]
fn a_startup_interrupt_never_stops_a_prompt_on_its_way_that_takes_over(cx: &mut TestAppContext) {
    for mid_turn in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let starting = in_phase(
            DirectAgentPhase::Starting,
            snapshot(Vec::new(), None, Vec::new()),
        );
        h.attach(if mid_turn {
            taking_prompts_mid_turn(starting)
        } else {
            starting
        });
        h.choose();
        assert_eq!(
            h.read(|view, _| view.transcript().meta().mid_turn_prompts),
            mid_turn,
            "the premise"
        );
        h.submit("next");
        assert_eq!(h.sent(), [send_prompt("next")]);
        h.interrupt_startup_prompt("launch", "ctrl-c");
        assert_eq!(h.in_flight(), ["next"], "the premise: still on its way");
        h.send(turn_one_started());
        if mid_turn {
            assert!(h.sent().is_empty(), "the interrupt would stop `next`");
        } else {
            assert_eq!(h.sent(), [(DirectAgentInput::CancelTurn, true)]);
        }
        assert_eq!(h.in_flight(), ["next"]);
        app.quit();
    }
}

/// A replayed prompt and a live one can be identical. Only adjacency to the start matters, even if a
/// viewer's refusal warning slips between a real prompt and its start on the stream.
#[gpui::test]
fn intervening_output_consumes_a_startup_interrupt(cx: &mut TestAppContext) {
    for intervening in [
        user_prompt("same"),
        refusal_warning(),
        phase_changed(DirectAgentPhase::Ready),
    ] {
        let mut app = cx.new_app();
        let mut h = starting_agent(&mut app);
        h.interrupt_startup_prompt("same", "ctrl-c");
        // Put both events in one delivery. After Ready, omit even the next prompt to catch a press that
        // survived the phase change but would be consumed by that prompt.
        h.fake().output(intervening.clone());
        h.send(turn_one_started());
        assert_eq!(h.read(|view, _| view.transcript().turn()), turn_one());
        assert!(
            h.sent().is_empty(),
            "the interrupt survived {intervening:?}"
        );
        app.quit();
    }
}

/// A new submission supersedes a provisional interrupt, though it goes to the host's queue while the agent starts.
/// The earlier key must neither cancel the launch turn nor cost the user the new prompt.
#[gpui::test]
fn a_new_submission_discards_a_startup_interrupt(cx: &mut TestAppContext) {
    let mut h = starting_agent(cx);
    h.interrupt_startup_prompt("launch", "escape");
    h.submit("next");
    assert_eq!(h.sent(), [send_prompt("next")]);
    assert_eq!(h.in_flight(), ["next"]);
    h.send(turn_one_started());
    assert_eq!(h.read(|view, _| view.transcript().turn()), turn_one());
    assert_eq!(h.in_flight(), ["next"]);
    assert!(h.sent().is_empty(), "the earlier press cancels nothing");
}

/// Startup replay is history even when its final item looks exactly like a live prompt. A press during
/// catch-up or after it must leave the next turn alone.
#[gpui::test]
fn an_interrupt_cannot_come_from_a_snapshot(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.fake().attach();
    h.send(in_phase(
        DirectAgentPhase::Starting,
        snapshot(vec![user_prompt("history")], None, Vec::new()),
    ));
    h.choose();
    assert!(h.editor_focused());
    assert!(!h.read(|view, _| view.is_live()));
    assert!(h.read(|view, _| view.transcript().last_prompt() == Some(("history", &[][..]))));
    keys(h.cx, "escape ctrl-c");
    h.fake().replay_complete();
    settle(h.cx);
    h.assert_interrupt_gap(DirectAgentPhase::Starting);
    assert!(!h.read(|view, _| view.transcript().settling_startup_prompt()));
    keys(h.cx, "escape ctrl-c");
    // Deliberately omit a new UserPrompt. It would consume a wrongly remembered key and hide the bug.
    h.send(turn_one_started());
    assert!(h.sent().is_empty());
}

/// A view under the unreachable card can become usable again on the same attachment, with no intervening
/// output. Even that short interruption must discard the press.
#[gpui::test]
fn a_startup_interrupt_requires_an_uninterrupted_live_attachment(cx: &mut TestAppContext) {
    let mut h = starting_agent(cx);
    h.interrupt_startup_prompt("first", "escape");
    let view = h.view.clone();
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(true, cx)));
    settle(h.cx);
    assert!(!h.has_element(COMPOSER_ID));
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(false, cx)));
    h.choose();
    h.assert_interrupt_gap(DirectAgentPhase::Starting);
    h.send(turn_one_started());
    assert!(h.sent().is_empty(), "the view went inert");
}

/// A replacement snapshot can already show a turn. Neither a key from the previous attachment (including one
/// that failed during setup) nor a fresh key during catch-up may interrupt that turn or a later one.
#[gpui::test]
fn a_reconnect_never_replays_a_startup_interrupt(cx: &mut TestAppContext) {
    for failed in [false, true] {
        let mut app = cx.new_app();
        let mut h = starting_agent(&mut app);
        h.interrupt_startup_prompt("earlier", "ctrl-c");
        if failed {
            h.send(phase_changed(DirectAgentPhase::Failed));
            assert!(!h.has_element(COMPOSER_ID));
            assert!(h.read(|view, _| view.closed().is_some()));
            keys(h.cx, "escape ctrl-c");
        }
        h.fake().drop_proven_link();
        settle(h.cx);
        assert!(!h.read(|view, _| view.is_live()));
        h.fake().attach();
        h.send(snapshot(
            vec![user_prompt("now"), turn_one_started()],
            turn_one(),
            Vec::new(),
        ));
        h.choose();
        assert!(!h.read(|view, _| view.is_live()));
        assert_eq!(h.read(|view, _| view.transcript().turn()), turn_one());
        assert!(h.editor_focused());
        keys(h.cx, "escape ctrl-c");
        h.fake().replay_complete();
        settle(h.cx);
        assert!(h.read(|view, _| view.is_live()));
        h.send(turn_one_done());
        h.send(user_prompt("later"));
        h.send(DirectAgentOutput::TurnStarted {
            turn: 2,
            started_at_ms: 2,
        });
        assert!(
            h.sent().is_empty(),
            "no key crosses into the new attachment"
        );
        keys(h.cx, "escape");
        assert_eq!(h.sent(), [(DirectAgentInput::CancelTurn, true)]);

        // Leave the running turn on screen for another press while detached. The fake records even input
        // that it would drop, so an attempt to use the stale attachment fails the test.
        h.fake().detach(
            Some(farhelm_proto::DetachCode::Stalled),
            farhelm_proto::DETACH_REASON_STALLED,
        );
        settle(h.cx);
        assert!(!h.read(|view, _| view.is_live()));
        assert!(h.editor_focused());
        keys(h.cx, "escape ctrl-c");
        assert!(h.sent().is_empty());
        app.quit();
    }
}

/// Retirement must close the stream without sending the remembered interrupt, and the new view of the same
/// agent must leave the next turn alone. The retired view can never send again, so whether it cleared the
/// press internally is unobservable here.
#[gpui::test]
fn a_retired_surface_forgets_a_startup_interrupt(cx: &mut TestAppContext) {
    let mut h = starting_agent(cx);
    h.interrupt_startup_prompt("launch", "ctrl-c");
    h.helm.break_channel();
    settle(h.cx);
    assert!(h.cx.update(|_, cx| h.session.read(cx).is_retired()));
    assert!(!h.read(|view, _| view.is_live()));
    assert_eq!(h.fake().received(), [FakeDirectAgentRequest::Close]);
    h.helm.connect(vec![direct_sessions(), empty_preferences()]);
    settle(h.cx);
    h.session = test_support::current(&h.connection, h.cx).unwrap();
    h.remount();
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.send(user_prompt("later"));
    h.send(turn_one_started());
    assert_eq!(h.read(|view, _| view.transcript().turn()), turn_one());
    assert!(h.sent().is_empty());
}

/// Why: a reset drops the UI's async owners (R-PFA82), but the session pane or a parked set can keep a retired view
/// alive a while (R-CZFGC), so whatever the view runs on its own must stop with its stream. A review found that
/// retiring kept the paste task, so a clipboard read finishing later still offered its file to a surface that can never
/// send and posted a refusal on it, and kept the turn header's one-second clock, which went on redrawing the view.
///
/// Spec: with a paste of another program's file waiting on the clipboard, three seconds redraw an idle view some
/// number of times (whatever else redraws the window) and a view with a turn running more often (the clock); once the
/// UI session retires with the turn still running, three seconds redraw the view exactly as often as the idle one, and
/// once the clipboard answers, no upload starts, no chip appears and the strip says nothing.
#[gpui::test]
fn a_retired_surface_drops_its_waiting_paste_and_its_clock(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    assert!(
        h.editor_focused(),
        "the premise: the editor takes the paste"
    );
    h.cx.simulate_foreign_clipboard(ClipboardItem {
        entries: vec![ClipboardEntry::ExternalPaths(ExternalPaths(
            vec![real_file()].into(),
        ))],
    });
    h.cx.dispatch_action(crate::actions::Paste);
    settle(h.cx);
    let redraws = |h: &mut Harness<'_>| {
        h.cx.update(|_, cx| crate::render_count::reset(cx));
        test_support::advance(h.cx, Duration::from_secs(3));
        h.cx.update(|_, cx| crate::render_count::count("direct-agent", cx))
    };
    let idle = redraws(&mut h);
    h.send(turn_one_started());
    assert!(
        redraws(&mut h) > idle,
        "the premise: the running turn's clock redraws the view"
    );

    h.helm.break_channel();
    settle(h.cx);
    assert!(h.cx.update(|_, cx| h.session.read(cx).is_retired()));
    assert!(!h.read(|view, _| view.is_live()));
    assert_eq!(
        h.read(|view, _| view.transcript().turn()),
        turn_one(),
        "the premise: the turn still reads as running"
    );
    assert_eq!(redraws(&mut h), idle, "no clock redraws a retired view");
    // The test platform counts every read still waiting, its waiter dropped or not, so this also proves the paste's
    // read was still waiting when the view retired.
    h.clipboard_arrives(1);
    h.assert_uploads_done();
    assert!(h.read(|view, _| view.chips()).is_empty());
    assert_eq!(
        h.read(|view, cx| view.attachment_lines(cx)),
        Vec::<SharedString>::new(),
        "a paste that finishes after retiring posts nothing"
    );
}

// ---- Reconnecting with a prompt in flight ---------------------------------------------------------------------------

/// Why: R-PXT0D: input is never resent. A prompt on its way when the connection drops may or may not have reached the
/// agent; sending it again could run it twice, and dropping it silently loses the user's words. The view puts it back
/// in the editor and says so instead, and sends nothing on its own.
///
/// Spec: after a prompt is sent and the stream reconnects, a reattach whose snapshot lacks the prompt leaves it in the
/// empty editor with the note, kept as the UI session's draft, and no second `SendPrompt` goes out; when the snapshot
/// holds it, the slot clears and the editor stays empty.
#[gpui::test]
fn a_prompt_cut_off_by_a_reconnect_returns_to_the_editor_and_is_not_resent(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.submit("deploy it");
    assert_eq!(h.sent(), [send_prompt("deploy it")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("deploy it".into()));
    assert_eq!(
        h.cx.update(|_, cx| crate::drafts::prompt("s1", cx))
            .map(|draft| draft.text),
        Some("deploy it".into()),
        "the put-back prompt is kept as the draft, so a remount still has it"
    );
    assert_eq!(h.read(|view, _| view.sending().map(str::to_owned)), None);
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == UNSENT_TEXT),
        "{labels:?}"
    );
    assert!(h.sent().is_empty(), "nothing is resent");

    // Sent again by the user, and this time the reattach's record holds it.
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("deploy it")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(
        vec![DirectAgentOutput::UserPrompt {
            text: "deploy it".into(),
            attachments: Vec::new(),
        }],
        None,
        Vec::new(),
    ));
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    assert_eq!(h.read(|view, _| view.sending().map(str::to_owned)), None);
    assert!(!h.has_element(NOTE_ID));
    assert!(h.sent().is_empty());
}

/// Why: a reattach's catch-up is a snapshot and then live events, with nothing replayed after it, so the snapshot is
/// the only word on a prompt cut off in flight (R-PXT0D). One the agent did get while the view was away must not come
/// back to the editor as though lost: sending it again would run it twice.
///
/// Spec: a prompt sent while idle, then a reattach whose snapshot ends with its `UserPrompt` and has its turn running,
/// leaves the editor empty, no `sending…` slot, no note, and sends nothing, then or when that turn ends.
#[gpui::test]
fn a_prompt_delivered_while_away_is_not_put_back(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.submit("deploy it");
    assert_eq!(h.sent(), [send_prompt("deploy it")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(
        vec![user_prompt("deploy it"), turn_one_started()],
        turn_one(),
        Vec::new(),
    ));
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    assert_eq!(h.read(|view, _| view.sending().map(str::to_owned)), None);
    assert!(!h.has_element(NOTE_ID), "no unsent note");
    h.send(turn_one_done());
    assert!(h.sent().is_empty(), "nothing is resent");
}

/// Why: a prompt cut off by a reconnect goes back into the editor so the user can send it again (R-A70GF), and Enter
/// sends whatever chips the editor holds. A review found the chips left behind: the text came back alone, so sending it
/// again sent a prompt without its files, with nothing saying they were gone. The chips must come back under the names
/// the user saw, too. The host makes an upload's file name shell-safe and picks a free one (R-YWXPG), so its path can
/// read differently from the file the user offered, and a chip renamed on the way back reads as a different file.
///
/// Spec: with a file `Cargo.toml` uploaded to host path `/srv/up/Cargo-2.toml` and `look at this` sent with it, a
/// reattach whose snapshot lacks the prompt puts `look at this` back in the editor with one chip for that path, named
/// `Cargo.toml` and not `Cargo-2.toml`, kept with the draft under that name, under the unconfirmed note, and sends
/// nothing; Enter then sends the text with the file again.
#[gpui::test]
fn a_cut_off_prompt_comes_back_with_its_chips_under_the_names_they_showed(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo-2.toml");
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label == "Remove attachment Cargo.toml"),
        "the premise: the chip shows the file's own name, not the host's: {labels:?}"
    );
    h.submit("look at this");
    assert_eq!(
        h.sent(),
        [send_prompt_with("look at this", &["/srv/up/Cargo-2.toml"])]
    );
    assert!(h.read(|view, _| view.chips().is_empty()));
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));

    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("look at this")
    );
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo-2.toml"]);
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label == "Remove attachment Cargo.toml"),
        "the chip came back under the name it showed: {labels:?}"
    );
    assert!(
        labels.iter().any(|label| label == UNSENT_TEXT),
        "{labels:?}"
    );
    let kept: Vec<(String, String)> =
        h.cx.update(|_, cx| crate::drafts::prompt("s1", cx))
            .map(|draft| {
                draft
                    .attachments
                    .into_iter()
                    .map(|(name, path)| (name.raw().to_owned(), path))
                    .collect()
            })
            .unwrap_or_default();
    assert_eq!(
        kept,
        [("Cargo.toml".to_owned(), "/srv/up/Cargo-2.toml".to_owned())],
        "the kept draft holds the chip under its name, so a view made again shows it the same"
    );
    assert!(h.sent().is_empty(), "nothing is resent");
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt_with("look at this", &["/srv/up/Cargo-2.toml"])]
    );
}

impl Harness<'_> {
    /// Send `text` (with whatever chips the editor holds) on a live, idle agent, drop the link before any answer, and
    /// reattach to a snapshot that neither delivered nor holds it, so the prompt comes back into the empty editor. The
    /// premise every test of the put-back note's lifetime starts from: the prompt is back, and the note says so.
    fn put_back_by_a_reconnect(&mut self, text: &str) {
        self.put_back_by_a_reconnect_to(text, snapshot(Vec::new(), None, Vec::new()));
    }

    /// [`Self::put_back_by_a_reconnect`] reattaching to `reattach` instead of a bare empty snapshot, for tests that
    /// need the agent's advertised settings or commands, or a transcript entry to walk to, after the reconnect.
    /// `reattach` must hold no prompt reading as `text`, or the reconnect would settle it as delivered.
    fn put_back_by_a_reconnect_to(&mut self, text: &str, reattach: DirectAgentOutput) {
        self.submit(text);
        assert_eq!(self.sent().len(), 1, "the premise: the prompt went out");
        self.fake().drop_proven_link();
        settle(self.cx);
        self.attach(reattach);
        assert_eq!(
            self.read(|view, cx| view.draft(cx)).as_deref(),
            Some(text),
            "the premise: the prompt is back in the editor"
        );
        assert_eq!(
            test_support::label(self.cx, NOTE_ID).as_deref(),
            Some(UNSENT_TEXT),
            "the premise: the note says the prompt is back in the editor"
        );
    }
}

/// Why: the note over a prompt a reconnect put back says "it is back in the editor" (R-A70GF). A review found it
/// outliving the prompt: cleared with Ctrl+C or erased by hand, the editor read empty under a note still claiming the
/// prompt was in it. The note must go once the editor holds nothing of the prompt, and not before, since a prompt
/// partly edited is still the one the note brought back.
///
/// Spec: `deploy it` cut off by a reconnect comes back under the unconfirmed note, and Ctrl+C empties the editor and
/// removes the note. `check it`, cut off the same way, comes back under the note; one Backspace at its end keeps the
/// note, and erasing the rest of the text removes it. Nothing is resent.
#[gpui::test]
fn emptying_the_editor_retires_the_note_that_a_prompt_is_back_in_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();

    h.put_back_by_a_reconnect("deploy it");
    keys(h.cx, "ctrl-c");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert!(!h.has_element(NOTE_ID), "Ctrl+C's clear retired the note");

    h.put_back_by_a_reconnect("check it");
    // A put-back prompt leaves the cursor at its start.
    keys(h.cx, "end backspace");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("check i")
    );
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT),
        "a partly edited prompt is still the one put back"
    );
    keys(h.cx, &["backspace"; 7].join(" "));
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert!(!h.has_element(NOTE_ID), "erasing the text retired the note");
    assert!(h.sent().is_empty(), "nothing is resent");
}

/// Why: Enter sends whatever chips the editor holds, so the chips left from a prompt put back are still that prompt,
/// and Ctrl+C clears only the text (R-DBDAA). The note must stay over them, the same notion of an occupied editor that
/// keeps a put-back out of one holding chips alone (R-A70GF), and go with the last of them: removed by its button, it
/// leaves an empty editor that a note claiming the prompt is there would misdescribe.
///
/// Spec: `look at this` sent with `Cargo.toml` and cut off by a reconnect comes back with its chip under the
/// unconfirmed note. Ctrl+C empties the text and keeps the chip and the note; removing the chip with its button leaves
/// the editor empty and the note gone.
#[gpui::test]
fn the_note_over_a_put_back_prompt_goes_with_its_last_chip(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo.toml");
    h.put_back_by_a_reconnect("look at this");
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);

    keys(h.cx, "ctrl-c");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT),
        "the chip is still the prompt put back"
    );

    // The first chip, sent with the prompt, was 0; the one put back is the next.
    assert!(
        h.has_element("direct-agent-chip-1"),
        "the premise: the put-back chip's button is drawn"
    );
    click(h.cx, "direct-agent-chip-1");
    assert!(h.read(|view, _| view.chips().is_empty()));
    assert!(
        !h.has_element(NOTE_ID),
        "removing the last chip retired the note"
    );
    assert!(h.sent().is_empty(), "nothing is resent");
}

/// Why: `/clear` empties the editor and opens a new conversation, the chips kept for the next prompt (R-QHC43). A
/// review found the note over a prompt a reconnect put back surviving it, so the cleared conversation opened under a
/// claim that the earlier prompt was still in the editor. Typing over the prompt never emptied the editor, so it leaves
/// the note, but dispatching `/clear` must retire it, even with the prompt's chip still there.
///
/// Spec: `look at this` sent with `Cargo.toml` and cut off by a reconnect comes back with its chip under the
/// unconfirmed note. With its text selected and `/clear` typed over it, the note still shows; Enter sends exactly
/// `NewConversation`, empties the editor, keeps the chip and leaves no note.
#[gpui::test]
fn clear_retires_the_note_that_a_prompt_is_back_in_the_editor(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo.toml");
    h.put_back_by_a_reconnect("look at this");

    test_support::select_all_text(h.cx);
    h.type_in("/clear");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT),
        "the premise: typing over the prompt never emptied the editor"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
    assert!(!h.has_element(NOTE_ID), "the clear retired the note");
}

/// Why: R-A70GF. The note naming a prompt beside a draft and the note that a send before `/clear` may not have gone
/// can each be the only trace of their prompt, and neither prompt is in the editor, so emptying the editor or clearing
/// the conversation says nothing about it. Retiring the put-back note on those actions must leave both alone.
///
/// Spec: `same` is sent, `/clear` dispatched and `check` sent, then `draft` typed; a reattach to a snapshot holding
/// none of them names `same` as uncertain and `check` beside the draft. Ctrl+C, then `/clear` and Enter, empty the
/// editor and leave both notes as they were.
#[gpui::test]
fn clearing_the_editor_leaves_the_notes_naming_prompts_never_put_back(cx: &mut TestAppContext) {
    use super::view::UNSENT_NAMED_TEXT;

    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.submit("same");
    h.submit("/clear");
    h.submit("check");
    assert_eq!(
        h.sent(),
        [
            send_prompt("same"),
            (DirectAgentInput::NewConversation, true),
            send_prompt("check")
        ]
    );
    h.type_in("draft");
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    let uncertain = "Not sure if this prompt went through before /clear: same";
    let named = format!("{UNSENT_NAMED_TEXT}check");
    let notes = |h: &mut Harness<'_>| {
        (
            test_support::label(h.cx, UNCERTAIN_ID),
            test_support::label(h.cx, NOTE_ID),
        )
    };
    let both = (Some(uncertain.to_owned()), Some(named.clone()));
    assert_eq!(notes(&mut h), both, "the premise: both prompts are named");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("draft"));

    keys(h.cx, "ctrl-c");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert_eq!(notes(&mut h), both, "Ctrl+C's clear left both notes");
    h.submit("/clear");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert_eq!(notes(&mut h), both, "the clear left both notes");
}

/// Why: the note over a prompt put back can also count others handed back with it, which went to the prompt history
/// alone (R-A70GF). That count is their only mention, and while a note names prompts only this surface holds, the
/// session pane keeps the surface when the user looks away (`names_unsent_work`). Once the put-back prompt leaves the
/// editor the note must stop saying it is there, and keep the count.
///
/// Spec: `a` and `b` sent while idle and cut off by a reconnect whose snapshot holds neither put `a` back under the
/// unconfirmed note counting 1 more. Ctrl+C leaves the note `1 prompt, unconfirmed when the connection dropped, is in
/// the prompt history (Up).`, still naming unsent work, and so does `/clear` after it; Up then reaches `b`.
#[gpui::test]
fn emptying_the_editor_keeps_the_count_of_prompts_left_in_the_history(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.submit("a");
    h.submit("b");
    assert_eq!(h.sent(), [send_prompt("a"), send_prompt("b")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("a"));
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(format!(
            "{UNSENT_TEXT}{}",
            more_text(HandedBack::CutOff, 1, HandedBack::CutOff)
        )),
        "the premise: the note puts one back and counts the other"
    );

    let others =
        "1 prompt, unconfirmed when the connection dropped, is in the prompt history (Up).";
    keys(h.cx, "ctrl-c");
    assert_eq!(test_support::label(h.cx, NOTE_ID).as_deref(), Some(others));
    assert!(h.read(|view, _| view.names_unsent_work()));
    h.submit("/clear");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(others),
        "the clear left the count"
    );
    let mut walked = Vec::new();
    for _ in 0..4 {
        keys(h.cx, "up");
        walked.extend(h.read(|view, cx| view.draft(cx)));
    }
    assert!(walked.iter().any(|draft| draft == "b"), "{walked:?}");
}

impl Harness<'_> {
    /// Leave `text` in the prompt history as a draft cleared with Ctrl+C, so a later walk has an entry to show that is
    /// neither the put-back prompt nor anything on its way.
    fn clear_into_history(&mut self, text: &str) {
        self.type_in(text);
        keys(self.cx, "ctrl-c");
        assert_eq!(
            self.read(|view, cx| view.draft(cx)).as_deref(),
            Some(""),
            "the premise: Ctrl+C cleared the draft into the history"
        );
    }
}

/// Why: an edit during a history walk makes the edited entry the draft and drops the draft the walk set aside for good
/// (R-F8PMQ). When that set-aside draft was a prompt put back by a reconnect, the prompt is gone from the editor though
/// the editor now holds text, so the note claiming it is back there must go. A review found it staying.
///
/// Spec: `earlier` is typed and cleared into the prompt history; `deploy it` cut off by a reconnect comes back under
/// the unconfirmed note. Up shows `earlier` with the note still there; typing into it leaves a draft holding `earlier`
/// and no note, and Down no longer brings `deploy it` back.
#[gpui::test]
fn an_edit_to_a_walked_entry_retires_the_note_over_a_put_back_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.clear_into_history("earlier");
    h.put_back_by_a_reconnect("deploy it");

    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("earlier"),
        "the premise: Up walked to the earlier entry"
    );
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT),
        "a walk is not an edit: the put-back prompt is still the draft it set aside"
    );
    h.type_in("x");
    let draft = h.read(|view, cx| view.draft(cx)).unwrap_or_default();
    assert!(
        draft.contains("earlier") && draft.contains('x'),
        "{draft:?}"
    );
    assert!(
        !h.has_element(NOTE_ID),
        "the edit dropped the put-back prompt"
    );
    keys(h.cx, "end down");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(draft));
    assert!(h.sent().is_empty(), "nothing is resent");
}

/// Why: a chip's remove button works during a history walk, while the editor shows an entry rather than the draft the
/// walk set aside. Whether the put-back note stays depends on that draft, which Down brings back, not on the entry:
/// with the put-back prompt's text still set aside, removing its last chip leaves that text to come back, and the note
/// must stay over it.
///
/// Spec: `earlier` is typed and cleared into the prompt history; `look at this` sent with `Cargo.toml` and cut off by a
/// reconnect comes back with its chip under the unconfirmed note. Up shows `earlier`; removing the chip keeps the note;
/// Down brings `look at this` back, still under the note.
#[gpui::test]
fn removing_the_last_chip_mid_walk_keeps_the_note_while_the_set_aside_draft_has_text(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.clear_into_history("earlier");
    h.attach_file(real_file(), "/srv/up/Cargo.toml");
    h.put_back_by_a_reconnect("look at this");

    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("earlier"),
        "the premise: Up walked to the earlier entry"
    );
    // The first chip, sent with the prompt, was 0; the one put back is the next.
    click(h.cx, "direct-agent-chip-1");
    assert!(h.read(|view, _| view.chips().is_empty()));
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT),
        "the set-aside draft still holds the put-back prompt's text"
    );
    keys(h.cx, "end down");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("look at this")
    );
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT)
    );
}

/// Why: the companion of the test above for a put-back prompt of files alone. Its set-aside draft is empty, so removing
/// its last chip during a walk leaves nothing of it for Down to bring back, and the note claiming it is in the editor
/// must go though the editor shows an entry's text.
///
/// Spec: `earlier` is typed and cleared into the prompt history; `Cargo.toml` sent alone and cut off by a reconnect
/// comes back as a chip under the unconfirmed note. Up shows `earlier`; removing the chip removes the note.
#[gpui::test]
fn removing_the_last_chip_of_a_files_only_put_back_mid_walk_retires_the_note(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.clear_into_history("earlier");
    h.attach_file(real_file(), "/srv/up/Cargo.toml");
    h.put_back_by_a_reconnect("");
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);

    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("earlier"),
        "the premise: Up walked to the earlier entry"
    );
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT),
        "the premise: the walk left the note"
    );
    click(h.cx, "direct-agent-chip-1");
    assert!(h.read(|view, _| view.chips().is_empty()));
    assert!(
        !h.has_element(NOTE_ID),
        "nothing of the put-back prompt is left"
    );
}

/// Why: an upload under way is the user's new offer, not part of the prompt put back, so it must not keep the note
/// claiming that prompt is in the editor once its text and chips are gone; nor may the note come back when the upload
/// lands as a chip.
///
/// Spec: `deploy it` cut off by a reconnect comes back under the unconfirmed note. With a dropped file's upload still
/// under way, Ctrl+C empties the editor and removes the note; the upload then finishes as a chip, and no note returns.
#[gpui::test]
fn an_upload_under_way_does_not_hold_the_note_over_a_cleared_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.put_back_by_a_reconnect("deploy it");

    h.drop_file(&real_file());
    let upload = h.upload(UploadSource::File(real_file()));
    assert!(
        h.read(|view, _| view.chips().is_empty()),
        "the premise: the upload is still under way"
    );
    keys(h.cx, "ctrl-c");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert!(
        !h.has_element(NOTE_ID),
        "the upload under way did not hold the note"
    );

    upload.answer(Ok("/srv/up/Cargo.toml".into()));
    settle(h.cx);
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
    assert!(
        !h.has_element(NOTE_ID),
        "the finished upload brought no note back"
    );
}

// ---- The put-back note across setting changes and pastes ------------------------------------------------------------

impl Harness<'_> {
    /// [`Self::put_back_by_a_reconnect`] on an agent advertising [`settings`] before and after the reconnect, so that
    /// `/model carbon` and `/effort high` go out once the prompt is back.
    fn put_back_advertising_settings(&mut self, text: &str) {
        self.put_back_by_a_reconnect_to(
            text,
            advertising(snapshot(Vec::new(), None, Vec::new()), settings()),
        );
    }

    /// Select all of the editor's text and type `text` over it, then press Enter: the one-step replacement of a
    /// put-back prompt with a command that the original report described.
    fn replace_and_enter(&mut self, text: &str) {
        test_support::select_all_text(self.cx);
        self.type_in(text);
        assert_eq!(
            self.read(|view, cx| view.draft(cx)).as_deref(),
            Some(text),
            "the premise: the command replaced the prompt's text"
        );
        keys(self.cx, "enter");
    }

    /// Press Up until the editor shows `entry`, within a few steps: the history's order beside a put-back prompt (the
    /// transcript's prompts, cleared drafts and prompts handed back to the history) is not what these tests are about.
    fn walk_up_to(&mut self, entry: &str) {
        for _ in 0..4 {
            keys(self.cx, "up");
            if self.read(|view, cx| view.draft(cx)).as_deref() == Some(entry) {
                return;
            }
        }
        panic!("the premise: Up never reached {entry:?}");
    }

    /// Put `text` on the clipboard and paste it into the editor through the Paste action, as Cmd+V or Ctrl+V does.
    fn paste_text(&mut self, text: &str) {
        self.cx
            .write_to_clipboard(ClipboardItem::new_string(text.into()));
        self.cx.dispatch_action(crate::actions::Paste);
        settle(self.cx);
    }
}

/// Why: the original report behind this rule's put-back retirement. A prompt a reconnect put back showed its "it is
/// back in the editor" note; selecting all and replacing it with `/model` or `/effort` and pressing Enter dispatched
/// the setting and left the editor empty, under a note still claiming the prompt was there (R-A70GF). `set_text`
/// raises no change, so nothing else retires the note on that path.
///
/// Spec: on an agent advertising a model and an effort option, `deploy it` cut off by a reconnect comes back under the
/// unconfirmed note; `/model carbon` typed over all of it keeps the note until Enter, which sends exactly the model
/// setting, empties the editor and retires the note. `check it`, put back the same way and replaced by `/effort high`,
/// goes the same way with the effort setting.
#[gpui::test]
fn a_dispatched_setting_change_retires_the_note_over_a_put_back_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();

    h.put_back_advertising_settings("deploy it");
    test_support::select_all_text(h.cx);
    h.type_in("/model carbon");
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT),
        "the premise: typing over the prompt never emptied the editor"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert!(!h.has_element(NOTE_ID), "the model change retired the note");

    h.put_back_advertising_settings("check it");
    h.replace_and_enter("/effort high");
    assert_eq!(h.sent(), [set_config("effort", "high")]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert!(
        !h.has_element(NOTE_ID),
        "the effort change retired the note"
    );
}

/// Why: a put-back note can also count other prompts handed back to the prompt history, and that count is their only
/// mention (R-A70GF); while it shows, the session pane keeps the surface when the user looks away (R-CZFGC). A setting
/// change that empties the editor ends the put-back claim only, and a later setting change, which puts back nothing,
/// must leave the count alone.
///
/// Spec: on an agent advertising settings, `a` and `b` sent while idle and cut off by a reconnect whose snapshot holds
/// neither put `a` back under the unconfirmed note counting 1 more. `/model carbon` over it and Enter leave the note
/// `1 prompt, unconfirmed when the connection dropped, is in the prompt history (Up).`, still naming unsent work;
/// `/effort high` and Enter leave that note as it was.
#[gpui::test]
fn a_setting_change_that_empties_the_editor_keeps_the_count_of_prompts_left_in_the_history(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.submit("a");
    h.submit("b");
    assert_eq!(h.sent(), [send_prompt("a"), send_prompt("b")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("a"));
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(format!(
            "{UNSENT_TEXT}{}",
            more_text(HandedBack::CutOff, 1, HandedBack::CutOff)
        )),
        "the premise: the note puts one back and counts the other"
    );

    let others =
        "1 prompt, unconfirmed when the connection dropped, is in the prompt history (Up).";
    h.replace_and_enter("/model carbon");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    assert_eq!(test_support::label(h.cx, NOTE_ID).as_deref(), Some(others));
    assert!(h.read(|view, _| view.names_unsent_work()));
    h.replace_and_enter("/effort high");
    assert_eq!(h.sent(), [set_config("effort", "high")]);
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(others),
        "a setting change leaves the count of prompts in the history"
    );
}

/// Why: a command that runs keeps the attachment chips for the next prompt, and the chips left from a put-back prompt
/// are still that prompt: Enter would send them (R-1S9PD). A dispatched setting change retires the put-back note only
/// when the editor is left with no text and no chips, unlike `/clear`, which starts a new conversation and retires it
/// regardless (R-A70GF).
///
/// Spec: on an agent advertising settings, `look at this` sent with `Cargo.toml` and cut off by a reconnect comes back
/// with its chip under the unconfirmed note. `/model carbon` over its text and Enter send the setting, empty the text,
/// keep the chip and keep the note.
#[gpui::test]
fn a_setting_change_keeps_the_note_over_a_put_back_prompts_chips(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo.toml");
    h.put_back_advertising_settings("look at this");
    assert_eq!(
        h.read(|view, _| view.chips()),
        ["/srv/up/Cargo.toml"],
        "the premise: the chip came back with the prompt"
    );

    h.replace_and_enter("/model carbon");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT),
        "the chip is still the prompt put back"
    );
}

/// Why: a refused setting change runs nothing and keeps the draft, so the put-back prompt it was typed over is gone
/// from the editor only in the sense that the user typed over it, which never empties the editor; the note must stay
/// beside the refusal rather than retire with a change that did not happen (R-A70GF).
///
/// Spec: on an agent advertising settings, `deploy it` cut off by a reconnect comes back under the unconfirmed note.
/// `/model nope` over it and Enter send nothing, refuse the model, keep the draft and keep the note.
#[gpui::test]
fn a_refused_setting_change_keeps_the_note_over_a_put_back_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.put_back_advertising_settings("deploy it");

    h.replace_and_enter("/model nope");
    assert!(h.sent().is_empty(), "no setting changed");
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some("Unknown model 'nope'. Type /model to see available choices.")
    );
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/model nope")
    );
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT),
        "the refusal left the note"
    );
}

/// Why: a setting change recalled from the prompt history runs from mid-walk, where the put-back prompt is the draft
/// the walk set aside. Dispatching it ends the walk and leaves that draft behind (R-F8PMQ), so with no chips nothing in
/// the editor is the prompt the note names, and the note must go (R-A70GF). Judging the set-aside draft instead, as a
/// chip's removal mid-walk does, would keep a note over an editor that no longer holds the prompt.
///
/// Spec: on an agent advertising settings, `/model carbon` is typed and cleared into the prompt history; `deploy it`
/// cut off by a reconnect comes back under the unconfirmed note. Up shows `/model carbon` with the note still there;
/// Enter sends the model setting, empties the editor and retires the note.
#[gpui::test]
fn a_setting_recalled_mid_walk_retires_the_note_over_a_put_back_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.clear_into_history("/model carbon");
    h.put_back_advertising_settings("deploy it");

    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/model carbon"),
        "the premise: Up recalled the cleared setting change"
    );
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT),
        "the premise: a walk is not an edit"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert!(
        !h.has_element(NOTE_ID),
        "the dispatch ended the walk and left the put-back prompt behind"
    );
}

/// Why: the companion of the test above with the put-back prompt's chip still there. The chips are shared by every
/// entry a walk shows and stay when a command runs, so after the recalled setting change goes out they are still the
/// prompt the note names, and the note must stay (R-1S9PD, R-A70GF).
///
/// Spec: on an agent advertising settings, `/model carbon` is typed and cleared into the prompt history; `look at this`
/// sent with `Cargo.toml` and cut off by a reconnect comes back with its chip under the unconfirmed note. Up shows
/// `/model carbon`; Enter sends the model setting, empties the text, keeps the chip and keeps the note.
#[gpui::test]
fn a_setting_recalled_mid_walk_keeps_the_note_over_a_put_back_prompts_chips(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.clear_into_history("/model carbon");
    h.attach_file(real_file(), "/srv/up/Cargo.toml");
    h.put_back_advertising_settings("look at this");

    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/model carbon"),
        "the premise: Up recalled the cleared setting change"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT),
        "the chip is still the prompt put back"
    );
}

/// What the agent advertises for the paste tests below: one command whose name the escaping changes, so that a paste
/// over its escaped spelling ends the record Farhelm keeps of it, and with that record a history walk (R-3K9DF).
fn escaped_command_meta() -> SessionMeta {
    SessionMeta {
        commands: vec![command("evil\u{202e}cmd", None)],
        ..SessionMeta::default()
    }
}

/// The snapshot the paste tests below attach and reattach to: [`escaped_command_meta`]'s command advertised, and one
/// earlier prompt in the transcript that ran it with the argument `old`.
fn escaped_command_snapshot() -> DirectAgentOutput {
    advertising(
        snapshot(vec![user_prompt("/evil\u{202e}cmd old")], None, Vec::new()),
        escaped_command_meta(),
    )
}

/// How the editor shows [`escaped_command_snapshot`]'s transcript entry when a walk recalls it.
const ESCAPED_ENTRY: &str = "/evil<U+202E>cmd old";

/// The text the paste tests below put over [`ESCAPED_ENTRY`] once a walk shows it: the same text, which raises no
/// change event, and a changed argument, which does.
const CHANGED_ENTRY: &str = "/evil<U+202E>cmd new";

impl Harness<'_> {
    /// The accessible name of `id` in the frame the last step led to, or `None` when that frame did not draw it. Unlike
    /// [`test_support::label`], this draws only if something asked for a redraw: `label` and `has_element` refresh the
    /// window first, which shows the view's current state whether or not anything asked to draw it. The driver record
    /// must already be on (any earlier `label` or `has_element` turns it on).
    fn label_in_the_next_frame(&mut self, id: &str) -> Option<String> {
        test_support::show_next_frame(self.cx);
        self.cx.update(|window, _| {
            window
                .driver_nodes()
                .iter()
                .find(|node| node.element_id.as_deref() == Some(id))
                .map(|node| {
                    node.label
                        .as_ref()
                        .map(|label| label.to_string())
                        .unwrap_or_default()
                })
        })
    }
}

/// Up to [`ESCAPED_ENTRY`] over a put-back `deploy it`, select all and paste `pasted`: the shared body of the two tests
/// below. The next frame, and a fresh one, draw no note.
fn a_paste_over_a_walked_command_name_retires_the_note(cx: &mut TestAppContext, pasted: &str) {
    let mut h = harness(cx);
    h.attach(escaped_command_snapshot());
    h.choose();
    h.put_back_by_a_reconnect_to("deploy it", escaped_command_snapshot());

    h.walk_up_to(ESCAPED_ENTRY);
    assert!(
        h.has_element(NOTE_ID),
        "the premise: a walk is not an edit, so the note is still drawn"
    );
    test_support::select_all_text(h.cx);
    h.paste_text(pasted);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(pasted),
        "the premise: the paste replaced the entry with {pasted:?}"
    );
    assert_eq!(
        h.label_in_the_next_frame(NOTE_ID),
        None,
        "the paste ended the walk, and the next frame drew no note"
    );
    assert!(!h.has_element(NOTE_ID), "nor does a fresh frame");
    assert!(h.sent().is_empty(), "nothing is resent");
}

/// Why: a paste over an escaped command name ends a history walk as an edit does (R-51AQN, R-F8PMQ), dropping the
/// draft the walk set aside. When that draft was a prompt put back by a reconnect, the note claiming it is back in the
/// editor must go. A paste of the very text it replaces raises no change event, so the view asks for the redraw itself
/// (R-6A4K7) rather than counting on one. (In this harness the editor's own paste also redraws the window, so the test
/// cannot tell the view's request from the editor's; a mutation check found that. What it pins is that the next frame,
/// with no other input, draws no note.)
///
/// Spec: with an agent command whose name the escaping changes advertised and a prompt running it in the transcript,
/// `deploy it` cut off by a reconnect comes back under the unconfirmed note. Up reaches the transcript's entry with the
/// note still drawn; select all and a paste of that same text leave the text as it was, and the next drawn frame, with
/// no other input, has no note.
#[gpui::test]
fn an_unchanged_paste_over_a_walked_command_name_retires_the_note_over_a_put_back_prompt(
    cx: &mut TestAppContext,
) {
    a_paste_over_a_walked_command_name_retires_the_note(cx, ESCAPED_ENTRY);
}

/// Why: the companion of the test above for a paste that changes the text, which also raises the editor's change
/// event. Both ways of ending the walk must retire the note, whichever of `composer_pasted` and `composer_changed` runs
/// last.
///
/// Spec: as above, with `/evil<U+202E>cmd new` pasted instead: the editor holds that text, and the next frame has no
/// note.
#[gpui::test]
fn a_changed_paste_over_a_walked_command_name_retires_the_note_over_a_put_back_prompt(
    cx: &mut TestAppContext,
) {
    a_paste_over_a_walked_command_name_retires_the_note(cx, CHANGED_ENTRY);
}

/// `a` and `b` cut off by a reconnect, `a` put back counting `b`; Up to [`ESCAPED_ENTRY`], select all and paste
/// `pasted`: the shared body of the two tests below. The next frame's note counts `b` alone, and the surface still
/// names unsent work.
fn a_paste_over_a_walked_command_name_keeps_the_count(cx: &mut TestAppContext, pasted: &str) {
    let mut h = harness(cx);
    h.attach(escaped_command_snapshot());
    h.choose();
    h.submit("a");
    h.submit("b");
    assert_eq!(h.sent(), [send_prompt("a"), send_prompt("b")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(escaped_command_snapshot());
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("a"));
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(format!(
            "{UNSENT_TEXT}{}",
            more_text(HandedBack::CutOff, 1, HandedBack::CutOff)
        )),
        "the premise: the note puts one back and counts the other"
    );

    h.walk_up_to(ESCAPED_ENTRY);
    test_support::select_all_text(h.cx);
    h.paste_text(pasted);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(pasted),
        "the premise: the paste replaced the entry with {pasted:?}"
    );
    let others =
        "1 prompt, unconfirmed when the connection dropped, is in the prompt history (Up).";
    assert_eq!(
        h.label_in_the_next_frame(NOTE_ID).as_deref(),
        Some(others),
        "the next frame counts the other prompt alone"
    );
    assert_eq!(test_support::label(h.cx, NOTE_ID).as_deref(), Some(others));
    assert!(h.read(|view, _| view.names_unsent_work()));
}

/// Why: when the put-back note also counted other prompts handed back to the prompt history, a paste that ends the
/// walk ends the put-back claim only, and must keep that count, their only mention (R-A70GF, R-CZFGC), drawn without
/// waiting for another edit even though a paste of the same text raises no change event.
///
/// Spec: with the escaped command advertised and a prompt running it in the transcript, `a` and `b` sent while idle and
/// cut off by a reconnect put `a` back under the unconfirmed note counting 1 more. Up reaches the transcript's entry;
/// select all and a paste of that same text leave it as it was, and the next frame's note reads
/// `1 prompt, unconfirmed when the connection dropped, is in the prompt history (Up).`, still naming unsent work.
#[gpui::test]
fn an_unchanged_paste_over_a_walked_command_name_keeps_the_count_of_prompts_left_in_the_history(
    cx: &mut TestAppContext,
) {
    a_paste_over_a_walked_command_name_keeps_the_count(cx, ESCAPED_ENTRY);
}

/// Why: the companion of the test above for a paste that changes the text.
///
/// Spec: as above, with `/evil<U+202E>cmd new` pasted instead: the editor holds that text, and the note counts the
/// other prompt alone.
#[gpui::test]
fn a_changed_paste_over_a_walked_command_name_keeps_the_count_of_prompts_left_in_the_history(
    cx: &mut TestAppContext,
) {
    a_paste_over_a_walked_command_name_keeps_the_count(cx, CHANGED_ENTRY);
}

/// Why: the chips stay through a walk and through the paste that ends it, and they are still the put-back prompt, which
/// the next Enter would send with the pasted text; the note must stay over them, as it does for an edit that ends a
/// walk (R-1S9PD, R-A70GF).
///
/// Spec: with the escaped command advertised and a prompt running it in the transcript, `look at this` sent with
/// `Cargo.toml` and cut off by a reconnect comes back with its chip under the unconfirmed note. Up reaches the
/// transcript's entry; select all and a paste of `/evil<U+202E>cmd new` keep the chip and the note.
#[gpui::test]
fn a_paste_over_a_walked_command_name_keeps_the_note_over_a_put_back_prompts_chips(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(escaped_command_snapshot());
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo.toml");
    h.put_back_by_a_reconnect_to("look at this", escaped_command_snapshot());

    h.walk_up_to(ESCAPED_ENTRY);
    test_support::select_all_text(h.cx);
    h.paste_text(CHANGED_ENTRY);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(CHANGED_ENTRY),
        "the premise: the paste replaced the entry"
    );
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT),
        "the chip is still the prompt put back"
    );
}

/// Why: a prompt of attachments alone has empty text, and so does every other such prompt. A review found a reconnect
/// settling one by text alone (R-A70GF): an earlier prompt of other files at the end of the snapshot's transcript made
/// the lost one read as delivered, so it vanished, files and all, with no note. Its attachments must count as much as
/// its text against the snapshot's newest prompts; the two tests after this one cover what the host holds and a
/// Restart's snapshot.
///
/// Spec: with `/srv/up/Cargo-2.toml` attached and no text, Enter sends a prompt of the file alone. A reattach whose
/// snapshot ends with an empty prompt carrying `/srv/up/Cargo.toml` instead puts the cut-off prompt back: the editor
/// holds no text and the one chip, under the unconfirmed note, and nothing is resent. Sent again, and cut off again by a
/// reattach whose snapshot ends with this very prompt, it settles as delivered: no chip, no note, nothing resent.
#[gpui::test]
fn an_attachment_only_prompt_cut_off_is_never_taken_for_an_earlier_one(cx: &mut TestAppContext) {
    let earlier = DirectAgentOutput::UserPrompt {
        text: String::new(),
        attachments: vec!["/srv/up/Cargo.toml".into()],
    };
    let mut h = harness(cx);
    h.attach(snapshot(vec![earlier.clone()], None, Vec::new()));
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo-2.toml");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt_with("", &["/srv/up/Cargo-2.toml"])]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(vec![earlier.clone()], None, Vec::new()));

    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    assert_eq!(
        h.read(|view, _| view.chips()),
        ["/srv/up/Cargo-2.toml"],
        "the lost prompt came back rather than reading as the earlier one"
    );
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == UNSENT_TEXT),
        "{labels:?}"
    );
    assert!(h.sent().is_empty(), "nothing is resent");

    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt_with("", &["/srv/up/Cargo-2.toml"])]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(
        vec![
            earlier,
            DirectAgentOutput::UserPrompt {
                text: String::new(),
                attachments: vec!["/srv/up/Cargo-2.toml".into()],
            },
        ],
        None,
        Vec::new(),
    ));
    assert!(h.read(|view, _| view.chips().is_empty()));
    assert_eq!(h.read(|view, _| view.sending().map(str::to_owned)), None);
    assert!(!h.has_element(NOTE_ID), "a delivered prompt gets no note");
    assert!(h.sent().is_empty(), "nothing is resent");
}

/// Why: the same empty-text collision as the test above, against what the host holds rather than the transcript. A
/// reconnect settles a cut-off prompt as held when the snapshot's queue lists it (R-A70GF); matched by text alone, a
/// different prompt of files alone waiting there made the lost one read as held, so it vanished with no note.
///
/// Spec: with a turn running and `/srv/up/Cargo-2.toml` attached and no text, Enter sends a prompt of the file alone. A
/// reattach whose snapshot holds an empty prompt carrying `/srv/up/Cargo.toml` instead, and whose transcript has no
/// prompt, puts the cut-off prompt back: no text and the one chip, under the unconfirmed note, and nothing is resent.
#[gpui::test]
fn an_attachment_only_prompt_cut_off_is_never_taken_for_a_held_one(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo-2.toml");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt_with("", &["/srv/up/Cargo-2.toml"])]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(holding_prompts(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        vec![farhelm_proto::direct_agent::QueuedPrompt {
            id: 1,
            text: String::new(),
            attachments: vec!["/srv/up/Cargo.toml".into()],
        }],
    ));

    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    assert_eq!(
        h.read(|view, _| view.chips()),
        ["/srv/up/Cargo-2.toml"],
        "the lost prompt came back rather than reading as the held one"
    );
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == UNSENT_TEXT),
        "{labels:?}"
    );
    assert!(h.sent().is_empty(), "nothing is resent");
}

/// Why: a reattach to another run (a Restart) drops a cut-off prompt the new run's snapshot does not account for and
/// names it, rather than handing it back under a note that would not say a different run would take it (R-A70GF). It
/// first asks whether the snapshot shows the prompt delivered or held; asked by text alone, an empty earlier prompt of
/// other files in the new run's transcript made a prompt of files alone look accounted for, and it was settled as
/// delivered instead of named. The note named such a prompt by its empty first line, so it ended blank and named
/// nothing; it names the prompt by its file now (`with_prompt`).
///
/// Spec: with `Cargo.toml` uploaded to host path `/srv/up/Cargo-2.toml` and no text, Enter sends a prompt of the file
/// alone. A reattach to another run, starting, whose transcript ends with an empty prompt carrying
/// `/srv/up/Cargo.toml`, drops it: the note says the agent restarted and names the prompt by its chip's name,
/// `Cargo.toml` (not the host's `Cargo-2.toml`), the editor holds no chip, and nothing is resent.
#[gpui::test]
fn a_restart_names_an_attachment_only_prompt_rather_than_taking_it_for_an_earlier_one(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo-2.toml");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt_with("", &["/srv/up/Cargo-2.toml"])]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(of_run(
        FailedRun::Id([8; 16]),
        in_phase(
            DirectAgentPhase::Starting,
            snapshot(
                vec![DirectAgentOutput::UserPrompt {
                    text: String::new(),
                    attachments: vec!["/srv/up/Cargo.toml".into()],
                }],
                None,
                Vec::new(),
            ),
        ),
    ));

    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(format!("{REPLACED_UNSENT_TEXT}Cargo.toml")),
        "the note names the prompt the restart left unsent by its file"
    );
    assert!(h.read(|view, _| view.chips().is_empty()));
    assert!(h.sent().is_empty(), "nothing is resent");
}

/// Why: a prompt that reaches the supervisor while the agent is busy is held there, and the snapshot lists it among its
/// queued prompts; it was delivered as far as this view can know, so putting it back in the editor would invite the
/// user to send it twice. It must read as waiting in the host's queue, counted in the status line, and a prompt typed
/// now joins that queue rather than waiting in the app.
///
/// Spec: a prompt sent while idle, then a reattach whose snapshot has another viewer's turn running and holds the
/// prompt, clears the `sending…` row, leaves the editor empty with no note, draws the prompt as `deploy it  queued` and
/// says `1 queued` in the status line. A prompt typed now goes out at once, and once the host's update lists it the
/// status line says `2 queued`. The host then sending the held prompt on (the shortened queue, turn 1's end, the echo,
/// turn 2's start) sends nothing more from the app.
#[gpui::test]
fn a_prompt_the_supervisor_holds_shows_as_queued(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.submit("deploy it");
    assert_eq!(h.sent(), [send_prompt("deploy it")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(holding(
        snapshot(
            vec![user_prompt("theirs"), turn_one_started()],
            turn_one(),
            Vec::new(),
        ),
        &["deploy it"],
    ));
    assert_eq!(h.read(|view, _| view.sending().map(str::to_owned)), None);
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    assert!(!h.has_element(NOTE_ID), "no unsent note");
    let (texts, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label == &format!("deploy it{}", super::view::HELD_SUFFIX)),
        "{labels:?}"
    );
    assert!(
        texts.iter().any(|text| text.ends_with("1 queued")),
        "{texts:?}"
    );
    h.submit("then this");
    assert_eq!(h.sent(), [send_prompt("then this")], "it goes at once");
    h.send(queue_updated(&["deploy it", "then this"], 1));
    assert!(h.in_flight().is_empty());
    let (texts, _) = h.painted();
    assert!(
        texts.iter().any(|text| text.ends_with("2 queued")),
        "{texts:?}"
    );
    h.fake().output(queue_updated(&["then this"], 2));
    h.fake().output(turn_one_done());
    h.fake().output(user_prompt("deploy it"));
    h.send(DirectAgentOutput::TurnStarted {
        turn: 2,
        started_at_ms: 0,
    });
    assert_eq!(h.held(), ["then this"]);
    assert!(h.sent().is_empty());
}

/// Why: R-A70GF settles a prompt cut off by a reattach against the next snapshot, once the attachment is live. A
/// catch-up's snapshot and its end can reach the view in different deliveries; if the agent has exited, the queue is
/// dropped and the first unsent prompt named, and doing that before the snapshot settled the prompt would name one the
/// snapshot shows delivered as never sent.
///
/// Spec: a prompt sent while idle, then a reattach whose snapshot ends with its `UserPrompt` and the agent's exit,
/// delivered alone, and the end of the catch-up in a later delivery, leaves no unsent note, no `sending…` slot and an
/// empty editor.
#[gpui::test]
fn a_delivered_prompt_is_not_named_unsent_when_the_catch_up_ends_late(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.submit("deploy it");
    assert_eq!(h.sent(), [send_prompt("deploy it")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.fake().attach();
    h.fake().output(snapshot(
        vec![
            user_prompt("deploy it"),
            DirectAgentOutput::Exited {
                code: Some(0),
                signal: None,
            },
        ],
        None,
        Vec::new(),
    ));
    settle(h.cx);
    assert!(
        !h.read(|view, _| view.is_live()),
        "the premise: the catch-up has not ended"
    );
    h.fake().replay_complete();
    settle(h.cx);
    test_support::redraw(h.cx);
    assert!(!h.has_element(NOTE_ID), "no unsent note");
    assert_eq!(h.read(|view, _| view.sending().map(str::to_owned)), None);
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
}

/// Why: once the agent has exited nothing can reach it, so prompts still on their way would show `sending…` forever.
/// They go, and the user is told which of their prompts never reached the agent; the host names those it held itself.
///
/// Spec: with `first` and `second` sent during a turn and unanswered, `Exited` drops both, sends nothing more, and the
/// note names `first`, the first unsent prompt.
#[gpui::test]
fn the_agent_ending_drops_the_queue_and_names_the_first_unsent_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    h.submit("first");
    h.submit("second");
    assert_eq!(h.sent(), [send_prompt("first"), send_prompt("second")]);
    assert_eq!(h.in_flight(), ["first", "second"]);
    h.send(DirectAgentOutput::Exited {
        code: Some(0),
        signal: None,
    });
    assert!(h.in_flight().is_empty());
    assert!(h.sent().is_empty());
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label == &format!("{}first", super::view::ENDED_UNSENT_TEXT)),
        "{labels:?}"
    );
    // The other tests' "no unsent note" checks look for the note's element; this is where that check is seen to find
    // a note that is drawn, so a renamed id cannot leave them passing while they test nothing.
    assert!(
        h.has_element(NOTE_ID),
        "the note is found by its element id"
    );
}

/// Why: the editor's keys are the module's rule that Enter sends and Shift+Enter breaks the line, as the hint under
/// the editor says; a multi-line prompt must be typeable without sending half of it.
///
/// Spec: `one`, Shift+Enter, `two` leaves `one\ntwo` in the editor and sends nothing; Enter then sends exactly that.
#[gpui::test]
fn enter_sends_and_shift_enter_breaks_the_line(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.cx.simulate_input("one");
    keys(h.cx, "shift-enter");
    h.cx.simulate_input("two");
    settle(h.cx);
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("one\ntwo".into()));
    assert!(h.sent().is_empty());
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("one\ntwo")]);
}

/// Why: the editor and mark shared a row even when the editor's padding put the caret a line below the mark.
///
/// Spec: the empty caret and the first word line up with the mark after the two-cell gutter (R-P2FZ3).
/// Shift+Enter and wrapping in a narrower pane with larger text (R-Q52B9) keep that column, the mark beside
/// the first row and the caret at the end of the last.
#[test]
fn the_prompt_caret_and_text_start_two_cells_after_the_mark() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(Vec::new(), None, Vec::new()));
        h.choose();
        assert!(h.editor_focused());
        assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
        check_prompt_rows(&mut h, 0);
        h.type_in("hello");
        check_prompt_rows(&mut h, 1);
        keys(h.cx, "shift-enter");
        h.type_in("a second line long enough to wrap");
        check_prompt_rows(&mut h, 2);

        let before = h.read(|view, _| view.text_size());
        h.cx.update(|_, cx| {
            h.pane.update(cx, |pane, cx| {
                pane.width = px(320.);
                cx.notify();
            });
            text_size::step(6, cx);
        });
        settle(h.cx);
        assert!(h.read(|view, _| view.text_size()).points() > before.points());
        check_prompt_rows(&mut h, 3);
    });
}

/// Only the editor in this empty session paints a caret. Its thin rectangle is shorter than the line
/// and centered in it, so compare centers vertically and left edges horizontally, allowing a pixel
/// for rounding. The driver records the shaped lines themselves, including the editor's inner inset.
fn check_prompt_rows(h: &mut Harness<'_>, rows: usize) {
    assert!(h.editor_focused());
    let nodes = test_support::frame(h.cx);
    let mark = nodes
        .iter()
        .flat_map(|node| &node.texts)
        .find(|line| line.text.as_ref() == "›")
        .expect("prompt mark")
        .bounds;
    let metrics = h.read(|view, cx| CellMetrics::measure(view.text_size(), cx).unwrap());
    let column = mark.left() + metrics.char_width() * 2.;
    let lines = crate::session_list::tests::texts_within(&nodes, COMPOSER_ID);
    let field = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(COMPOSER_ID))
        .unwrap()
        .bounds;
    let (scale, quads) =
        h.cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
    let carets: Vec<_> = quads
        .iter()
        .map(|q| q.bounds)
        .filter(|b| b.size.width == px(1.).scale(scale) && field.scale(scale).contains(&b.center()))
        .collect();
    let [caret] = carets.as_slice() else {
        panic!("expected one caret in {field:?}, found {carets:?}")
    };
    // Kit paints an empty line too. All input here is ASCII and the caret is at the end of the draft.
    assert_eq!(lines.len(), rows.max(1), "{lines:?}");
    assert_eq!(lines[0].text.as_ref(), if rows == 0 { "" } else { "hello" });
    let last = lines.last().unwrap().bounds;
    assert!(
        (px(caret.left().0 / scale) - last.right()).abs() <= px(1.)
            && (px(caret.center().y.0 / scale) - last.center().y).abs() <= px(1.),
        "caret {caret:?} should follow the last character on {last:?}"
    );
    // GPUI rounds the line height before stepping to the next row. Rounding after multiplying
    // would accumulate half a pixel per row at some text sizes.
    for (i, line) in lines.iter().enumerate() {
        let y = mark.center().y + metrics.line_height().round() * i as f32;
        assert!(
            (line.bounds.left() - column).abs() <= px(1.)
                && (line.bounds.center().y - y).abs() <= px(1.),
            "row {i} should start at {column:?} beside {mark:?}, got {line:?}"
        );
    }
}

// ---- Folding, the end, the catch-up --------------------------------------------------------------------------------

/// Why: the defaults open and fold drawers as calls run and finish; a fold the user chose must not be undone by the
/// call finishing (R-P2FZ3, "a fold the user changes stays as they left it").
///
/// Spec: a running edit's drawer is open; a press on its head folds it to one row; the call finishing, whose default
/// for an edit is open, leaves it folded.
#[gpui::test]
fn a_drawer_the_user_folded_stays_folded_when_its_call_finishes(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![DirectAgentOutput::ToolCallStarted {
            id: "e1".into(),
            kind: ToolKind::Edit,
            title: "src/a.rs".into(),
            locations: Vec::new(),
            body: vec![ToolBody::Text {
                text: "one\ntwo\nthree".into(),
            }],
        }],
        None,
        Vec::new(),
    ));
    let open = h.rows();
    assert_eq!(
        open.len(),
        4,
        "the running edit is open: its head and three lines"
    );
    let head = open
        .iter()
        .position(|row| row.drawer.is_some())
        .expect("the edit heads a drawer");
    h.click_drawer(head);
    assert_eq!(h.rows().len(), 1, "folded to its head");
    h.send(DirectAgentOutput::ToolCallFinished {
        id: "e1".into(),
        outcome: ToolOutcome::Completed,
        body: None,
    });
    assert_eq!(h.rows().len(), 1, "still folded after it finished");
}

/// Why: an agent that exits leaves its transcript to read (R-0HQSX); the surface should say so calmly and stop offering
/// an editor whose prompts nothing could take.
///
/// Spec: after `Exited`, the ended line is drawn, the editor is not, the header reads `ended`, and the experimental
/// session's `· exp` mark stays on the status line.
#[gpui::test]
fn an_agent_that_exited_leaves_its_transcript_and_a_calm_ended_line(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![DirectAgentOutput::AssistantTextDelta {
            text: "done".into(),
        }],
        None,
        Vec::new(),
    ));
    assert!(h.has_element(COMPOSER_ID), "the premise: an editor");
    h.send(DirectAgentOutput::Exited {
        code: Some(0),
        signal: None,
    });
    assert!(test_support::drawn(h.cx, ENDED_ID));
    assert!(!h.has_element(COMPOSER_ID));
    assert!(
        test_support::drawn(h.cx, EXP_ID),
        "the experimental mark stays"
    );
    let (texts, _) = h.painted();
    assert!(texts.iter().any(|text| text == "ended"), "{texts:?}");
}

/// Why: every attach's catch-up starts with the snapshot that rebuilds the transcript; an event before it would be
/// applied to a stale transcript, so it breaks the format, and the view must recover as a terminal does from a
/// protocol fault (the shared restart ladder) rather than show a wrong transcript.
///
/// Spec: an event before the snapshot closes the stream and shows the reconnect card; after the first rung's wait the
/// view opens a second stream.
#[gpui::test]
fn an_event_before_the_snapshot_restarts_the_stream(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.fake().attach();
    h.send(DirectAgentOutput::AssistantTextDelta {
        text: "too early".into(),
    });
    assert!(
        h.fake().received().contains(&FakeDirectAgentRequest::Close),
        "the faulted stream is closed"
    );
    assert!(h.read(|view, _| view.reconnecting()));
    assert_eq!(h.opened.count.get(), 1);
    let first_rung = crate::terminal::chrome::fault_restart(1)
        .and_then(|status| status.next_attempt_in)
        .expect("the first fault has a rung to wait on");
    advance(h.cx, first_rung);
    assert_eq!(h.opened.count.get(), 2, "the restart opened a new stream");
}

impl Harness<'_> {
    /// The open socket sends a binary message the helm client cannot decode: the stream reports a protocol fault and
    /// ends itself (R-6TMK4).
    fn undecodable(&mut self) {
        self.fake().protocol_fault();
        settle(self.cx);
    }

    /// Fault `fault` (counted from 1) left the view reconnecting with no band: wait out its rung of `ms` milliseconds,
    /// checking that no stream opens a millisecond before it and exactly one opens at it.
    fn restart_after(&mut self, fault: u32, ms: u64) {
        assert!(
            self.read(|view, _| view.reconnecting()),
            "fault {fault}: the card shows"
        );
        assert_eq!(
            self.read(|view, _| view.status_line()),
            None,
            "fault {fault}: no band yet"
        );
        let opened = self.opened.count.get();
        advance(self.cx, Duration::from_millis(ms - 1));
        assert_eq!(
            self.opened.count.get(),
            opened,
            "fault {fault}: no restart before its rung"
        );
        advance(self.cx, Duration::from_millis(1));
        assert_eq!(
            self.opened.count.get(),
            opened + 1,
            "fault {fault}: the restart opened one stream"
        );
    }

    /// Past the bound: the stream error names an undecodable message, with Reconnect and no card, and no stream opens
    /// by itself a minute later.
    fn ended_on_the_undecodable_band(&mut self) {
        let line = self
            .read(|view, _| view.status_line())
            .expect("the stream error shows");
        assert_eq!(line.words, "Agent stream error: unreadable stream data");
        assert!(line.offers_reconnect);
        assert!(!self.read(|view, _| view.reconnecting()));
        let opened = self.opened.count.get();
        advance(self.cx, Duration::from_secs(60));
        assert_eq!(
            self.opened.count.get(),
            opened,
            "nothing restarts by itself past the bound"
        );
    }
}

/// The fault ladder's six rungs in milliseconds (R-MGAHC), written out so a view that waited the wrong one fails.
const RUNGS: [u64; 6] = [500, 1_000, 2_000, 4_000, 8_000, 15_000];

/// Why: R-48NJ4 and R-6TMK4: a message the helm client cannot decode is a protocol fault like a breach of the
/// catch-up's shape, so a peer that sends one on every live attachment must stop on the red band after the bounded
/// restarts. The helm client once reconnected such a stream itself, starting its ladder over after each attachment:
/// a full transcript replay every half second forever, with no fault for the view to count.
///
/// Spec: with a live transcript, an undecodable message leaves the view reconnecting with no band; with each restart
/// attaching live and then sending another, the six faults each wait their rung of the fault ladder and open one new
/// stream; the seventh shows "Agent stream error: an undecodable message" with Reconnect and no card; no stream opens
/// by itself a minute later.
#[gpui::test]
fn undecodable_messages_on_live_attachments_end_in_the_red_band(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    assert!(
        !h.read(|view, _| view.reconnecting()),
        "the premise: attached"
    );
    h.undecodable();
    for (fault, ms) in (1..).zip(RUNGS) {
        h.restart_after(fault, ms);
        h.attach(snapshot(Vec::new(), None, Vec::new()));
        assert!(
            !h.read(|view, _| view.reconnecting()),
            "restart {fault}: the premise: attached"
        );
        h.undecodable();
    }
    h.ended_on_the_undecodable_band();
}

/// Why: R-48NJ4 and R-6TMK4: the same bound for a peer whose every attach sends an undecodable message first, before
/// any snapshot, where the helm client once climbed into probing every 30 s forever behind the reconnect card.
///
/// Spec: with each stream's socket open and nothing received, an undecodable message leaves the view reconnecting with
/// no band; the six faults each wait their rung and open one new stream; the seventh shows "Agent stream error: an
/// undecodable message" with Reconnect and no card; no stream opens by itself a minute later.
#[gpui::test]
fn undecodable_first_messages_end_in_the_red_band(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    for (fault, ms) in (1..).zip(RUNGS) {
        h.fake().attach();
        h.undecodable();
        h.restart_after(fault, ms);
    }
    h.fake().attach();
    h.undecodable();
    h.ended_on_the_undecodable_band();
}

/// Why: the turn header's elapsed time is the user's sense of how long the agent has been at it; it must read as a
/// clock, not a raw count, and survive a host clock that runs ahead of this one.
///
/// Spec: `m:ss` under an hour, `h:mm:ss` from an hour, and `0:00` for a start in the future.
#[test]
fn elapsed_time_reads_as_a_clock() {
    use std::time::{Duration, UNIX_EPOCH};
    let at = |seconds| UNIX_EPOCH + Duration::from_secs(seconds);
    assert_eq!(elapsed(0, at(42)), "0:42");
    assert_eq!(elapsed(0, at(61 * 60 + 5)), "1:01:05");
    assert_eq!(elapsed(10_000, at(1)), "0:00");
}

// ---- Answering by key ----------------------------------------------------------------------------------------------

/// A request with the three answers the keys name, in the agent's order, optionally about tool call `tool_call`.
fn three_way_ask(request_id: &str, tool_call: Option<&str>) -> PermissionRequest {
    let option = |id: &str, label: &str, kind| PermissionOption {
        id: id.into(),
        label: label.into(),
        kind,
    };
    PermissionRequest {
        request_id: request_id.into(),
        tool_call: tool_call.map(Into::into),
        title: "Run make".into(),
        locations: Vec::new(),
        body: Vec::new(),
        options: vec![
            option("o-once", "Allow once", PermissionOptionKind::AllowOnce),
            option(
                "o-always",
                "Allow always",
                PermissionOptionKind::AllowAlways,
            ),
            option("o-no", "Reject", PermissionOptionKind::RejectOnce),
        ],
    }
}

/// The answer the view sent for request `request_id`.
fn answered(request_id: &str, option_id: &str) -> (DirectAgentInput, bool) {
    (
        DirectAgentInput::RespondPermission {
            request_id: request_id.into(),
            option_id: option_id.into(),
        },
        true,
    )
}

/// The supervisor resolves request `request_id` with `option_id`.
fn resolved(request_id: &str, option_id: &str) -> DirectAgentOutput {
    DirectAgentOutput::PermissionResolved {
        request_id: request_id.into(),
        outcome: PermissionOutcome::Selected {
            option_id: option_id.into(),
        },
    }
}

/// Why: a request can appear in the middle of the user's typing. A letter already on its way as the bar appeared must
/// not approve something nobody read, and a draft being typed must never be read as answers; the plan's 400 ms guard
/// and the empty-editor rule are what stand between a typed `y` and an approved command (R-N40W8).
///
/// Spec: within [`ASK_GUARD`] of the request appearing, a keyboard's `y` goes on to the editor to type and answers
/// nothing; past the guard, with that draft in the editor, `n` goes on too and answers nothing; Alt+2 answers with the
/// second option's ID as drawn and leaves the draft as it was. The plain keys come from the keyboard ([`keyboard`]): a
/// simulated key, with no native identity, never answers at all (R-K1HWE), so it could not show the guard or the draft
/// doing the refusing.
#[gpui::test]
fn ask_keys_wait_out_the_guard_and_a_draft_takes_only_alt_digits(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        Vec::new(),
        turn_one(),
        vec![three_way_ask("r1", None)],
    ));
    h.choose();
    assert!(
        keyboard(&mut h, "y", false),
        "a key inside the guard goes on to the editor"
    );
    assert!(
        h.sent().is_empty(),
        "a key inside the guard answers nothing"
    );
    // The test window does not type for a key-down sent this way, so the text it would have typed goes in here.
    h.type_in("y");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("y".into()));
    advance(h.cx, ASK_GUARD);
    assert!(
        keyboard(&mut h, "n", false),
        "a plain key past a draft goes on to the editor"
    );
    assert!(
        h.sent().is_empty(),
        "a plain key past a draft answers nothing"
    );
    h.type_in("n");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("yn".into()));
    keys(h.cx, "alt-2");
    assert_eq!(h.sent(), [answered("r1", "o-always")]);
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("yn".into()));
}

/// Why: with nothing typed, the plan's single keys are the fast path through a stream of requests, and each must
/// answer with the option it names, by the ID the bar drew, not a position (R-N40W8).
///
/// Spec: past the guard with an empty editor, `n` answers with the reject option; for the next request, Down then Enter
/// answers with the second option; neither key types into the editor.
#[gpui::test]
fn an_empty_editors_single_keys_and_arrows_answer_with_the_drawn_option(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        Vec::new(),
        turn_one(),
        vec![three_way_ask("r1", None)],
    ));
    h.choose();
    advance(h.cx, ASK_GUARD);
    // From the keyboard: a simulated key has no native identity, which reads as an input method's commit (R-K1HWE).
    keyboard(&mut h, "n", false);
    assert_eq!(h.sent(), [answered("r1", "o-no")]);
    h.send(resolved("r1", "o-no"));
    h.send(DirectAgentOutput::PermissionRequested(three_way_ask(
        "r2", None,
    )));
    h.present();
    advance(h.cx, ASK_GUARD);
    keys(h.cx, "down");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [answered("r2", "o-always")]);
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
}

/// Why: a completed attachment is part of the draft (R-1S9PD), so Enter with only a file attached means "send this
/// file". The trailing review found it answering a waiting request instead, with the highlighted choice, Allow once by
/// default: a user sending a screenshot approved a command they never chose to (R-N40W8, R-P8XKC).
///
/// Spec: with turn 1 running and a request waiting past [`ASK_GUARD`], Enter with one completed chip and no text sends
/// a prompt with no text and the file's host path, for the host to queue, and answers nothing; the chip leaves the
/// editor with it and the request stays in the bar.
#[gpui::test]
fn enter_sends_an_attachment_only_draft_rather_than_answering(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        Vec::new(),
        turn_one(),
        vec![three_way_ask("r1", None)],
    ));
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo.toml");
    advance(h.cx, ASK_GUARD);
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    assert!(h.editor_focused(), "the premise: Enter reaches the editor");
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [(
            DirectAgentInput::SendPrompt {
                text: String::new(),
                attachments: vec!["/srv/up/Cargo.toml".into()],
            },
            true
        )],
        "Enter sends the file and answers nothing"
    );
    assert_eq!(h.in_flight(), [""]);
    assert!(h.read(|view, _| view.chips().is_empty()));
    assert!(
        test_support::drawn(h.cx, ASK_BAR_ID),
        "the request still waits"
    );
}

/// Why: with a file attached the user is writing a prompt, as with text typed, so the plain answer keys must type and
/// the arrows must leave the request's choice alone, while Alt with a digit stays the deliberate way to answer past a
/// draft. The hints must follow, or they would offer keys that now type (R-N40W8).
///
/// Spec: past [`ASK_GUARD`] with only a completed chip in the editor, the bar's hint names the Alt chord rather than
/// the plain keys, and Down answers nothing and leaves the pick where it was: once the chip is removed, Enter answers
/// with the first option. For the next request, with a chip again, a keyboard's `n` answers nothing and goes on to the
/// editor to type; Alt+2 then answers with the second option's ID as drawn and leaves the chip in the editor.
#[gpui::test]
fn an_attachment_makes_the_plain_answer_keys_type_and_alt_digits_answer(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        Vec::new(),
        turn_one(),
        vec![three_way_ask("r1", None)],
    ));
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo.toml");
    advance(h.cx, ASK_GUARD);
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
    assert!(h.editor_focused());
    let alt_hint = if cfg!(target_os = "macos") {
        "⌥1–3 answers while you type"
    } else {
        "Alt+1–3 answers while you type"
    };
    let (texts, _) = h.painted();
    assert!(texts.iter().any(|text| text == alt_hint), "{texts:?}");
    assert!(
        !texts.iter().any(|text| text.starts_with("y allow")),
        "{texts:?}"
    );
    keys(h.cx, "down");
    assert!(h.sent().is_empty(), "an arrow answers nothing");
    click(h.cx, "direct-agent-chip-0");
    assert!(h.read(|view, _| view.chips().is_empty()));
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [answered("r1", "o-once")],
        "Down past the chip moved no pick"
    );
    h.send(resolved("r1", "o-once"));
    h.send(DirectAgentOutput::PermissionRequested(three_way_ask(
        "r2", None,
    )));
    h.present();
    h.attach_file(real_file(), "/srv/up/Cargo-2.toml");
    advance(h.cx, ASK_GUARD);
    // From the keyboard, so the chip rule is what refuses it: a simulated key never answers (R-K1HWE). The test window
    // does not type for a key-down sent this way, so the editor keeps only the chip.
    assert!(
        keyboard(&mut h, "n", false),
        "a plain key past a chip goes on to the editor"
    );
    assert!(
        h.sent().is_empty(),
        "a plain key past a chip answers nothing"
    );
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    keys(h.cx, "alt-2");
    assert_eq!(h.sent(), [answered("r2", "o-always")]);
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo-2.toml"]);
}

/// Why: only the digits 1 to 9 answer a waiting request, alone or with Alt (R-K1HWE), and the bar's line of keys
/// already stops at 9. A review found the option buttons past the ninth still drawing `10`, `11` (or `⌥10` with a
/// draft) beside their labels: a hint no key answers, which a user would press in vain (R-KJ5VF, R-N40W8).
///
/// Spec: with a request of eleven options waiting and the editor empty, the ninth option's button draws `9` beside its
/// label, while the tenth and eleventh draw their labels and no other text. With a draft typed, the ninth draws the Alt
/// chord with `9`, and the tenth and eleventh still draw only their labels.
#[gpui::test]
fn ask_options_past_the_ninth_show_no_key_hint(cx: &mut TestAppContext) {
    use super::view::ASK_OPTION_ID;
    use crate::session_list::tests::texts_within;

    let mut h = harness(cx);
    let options = (1..=11)
        .map(|n| PermissionOption {
            id: format!("o{n}"),
            label: format!("Choice {n}"),
            kind: PermissionOptionKind::AllowOnce,
        })
        .collect();
    h.attach(snapshot(
        Vec::new(),
        turn_one(),
        vec![PermissionRequest {
            request_id: "r1".into(),
            tool_call: None,
            title: "Pick one".into(),
            locations: Vec::new(),
            body: Vec::new(),
            options,
        }],
    ));
    h.choose();
    let option_texts = |h: &mut Harness<'_>, index: usize| -> Vec<String> {
        let nodes = test_support::frame(h.cx);
        texts_within(&nodes, &format!("{ASK_OPTION_ID}-{index}"))
            .into_iter()
            .map(|text| text.text.to_string())
            .collect()
    };
    let only_labels = |texts: &[String]| texts.iter().all(|text| text.contains("Choice"));

    let ninth = option_texts(&mut h, 8);
    assert!(
        ninth.iter().any(|text| text == "9"),
        "the premise: the ninth option draws its digit: {ninth:?}"
    );
    for index in [9, 10] {
        let texts = option_texts(&mut h, index);
        assert!(
            !texts.is_empty() && only_labels(&texts),
            "option {} draws no key hint: {texts:?}",
            index + 1
        );
    }

    h.type_in("x");
    let alt_nine = if cfg!(target_os = "macos") {
        "⌥9"
    } else {
        "Alt+9"
    };
    let ninth = option_texts(&mut h, 8);
    assert!(
        ninth.iter().any(|text| text == alt_nine),
        "the premise: with a draft the ninth option draws the Alt chord: {ninth:?}"
    );
    for index in [9, 10] {
        let texts = option_texts(&mut h, index);
        assert!(
            !texts.is_empty() && only_labels(&texts),
            "with a draft option {} still draws no key hint: {texts:?}",
            index + 1
        );
    }
}

/// The physical key behind `key` (a keystroke's key name, modifiers left out), as this platform's keyboard reports it:
/// its XKB name on Linux, its virtual keycode on macOS. Only the few keys the fresh-press tests send are known.
fn native_key(key: &str) -> gpui::NativeKey {
    // (key, XKB name, macOS virtual keycode)
    const KEYS: [(&str, &str, u16); 6] = [
        ("a", "AC01", 0x00),
        ("y", "AD06", 0x10),
        ("2", "AE02", 0x13),
        ("n", "AB06", 0x2D),
        ("down", "DOWN", 0x7D),
        ("enter", "RTRN", 0x24),
    ];
    let Some(&(_, xkb, mac)) = KEYS.iter().find(|(name, _, _)| *name == key) else {
        panic!("no native key is known for {key}");
    };
    gpui::NativeKey {
        identity: if cfg!(target_os = "macos") {
            gpui::NativeKeyIdentity::Mac(mac)
        } else {
            gpui::NativeKeyIdentity::Xkb(xkb.into())
        },
        shift: false,
    }
}

/// Send one key-down of `key` from the keyboard, as the platform delivers it: with the key's native identity, the text
/// it types, and `held` saying whether it is an auto-repeat of a key already down. Returns whether the key-down went on
/// past every binding and listener, which is what lets the platform then type that text into the focused editor.
///
/// Neither [`keys`] nor `test_support::press` does this. GPUI's simulated keystrokes carry no native identity, which
/// the answer keys read as an input method's commit and so never answer with (R-K1HWE); and `press` goes through
/// `simulate_event`, which cannot say whether the key reached the editor. GPUI's test window types text only for the
/// keystrokes it simulates itself, so a test of a key-down sent here reads the result rather than the draft.
fn keyboard(h: &mut Harness<'_>, key: &'static str, held: bool) -> bool {
    let keystroke = match gpui::Keystroke::parse(key) {
        Ok(keystroke) => keystroke.with_simulated_ime(),
        Err(error) => panic!("{key} is not a keystroke: {error}"),
    };
    let native = native_key(&keystroke.key);
    let result = h.cx.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                native_key: Some(native),
                keystroke,
                is_held: held,
                prefer_character_input: false,
            }),
            cx,
        )
    });
    settle(h.cx);
    result.propagate
}

/// Why: the guard and the empty-editor rule both pass for a key held since before something else emptied the editor.
/// The trailing review found the path: with a request waiting past the guard, click a `/model` choice while still
/// holding the `a` that filtered the menu; the click sends the setting, clears the editor and leaves focus there, and
/// on Wayland the next auto-repeat answered "Allow always" with no new press. Answering must take a fresh press, even
/// with Alt, while a held key still types as it would anywhere else. A held Down walked the highlighted answer the
/// same way, so the next fresh Enter sent a choice no key had picked (R-N40W8, R-K1HWE).
///
/// Spec: for `a`, `2`, Alt+2 and Enter in turn, each with its own request waiting past [`ASK_GUARD`]: `/model ca` and
/// a click on `Gemini 4 Carbon` send only the model setting and leave the focused editor empty. Two auto-repeats of the
/// key then answer nothing, and those of `a` and `2` go on to the editor to type. A fresh press of the same key then
/// answers with the option it names as drawn: Allow always for the first three and, for Enter, the highlighted first
/// option. Then, for a fifth request: with `/model ` typed, a held Down's repeat moves the menu's highlight from the
/// active Neon to Carbon; a click on Carbon sends the setting and empties the editor; two more repeats of Down are
/// taken and answer nothing; and a fresh Enter answers with the first option, the highlight never having moved.
#[gpui::test]
fn a_held_key_never_answers_across_a_click_and_a_fresh_press_does(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), turn_one(), vec![three_way_ask("r0", None)]),
        settings(),
    ));
    h.choose();
    // Each new request after the first, past its guard.
    let next_request = |h: &mut Harness<'_>, round: usize| {
        let request = format!("r{round}");
        if round > 0 {
            h.send(DirectAgentOutput::PermissionRequested(three_way_ask(
                &request, None,
            )));
            h.present();
        }
        advance(h.cx, ASK_GUARD);
        request
    };
    // The click every round goes through: it empties the editor and leaves focus there, past the guard.
    let click_carbon = |h: &mut Harness<'_>, key: &str| {
        h.click_row("direct-agent-slash-choice-carbon");
        assert_eq!(
            h.sent(),
            [set_config("model", "carbon")],
            "{key}: the click sends the setting alone"
        );
        assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
        assert!(
            h.editor_focused(),
            "the premise: the repeat reaches the editor"
        );
    };
    let rounds = [
        ("a", true, "o-always"),
        ("2", true, "o-always"),
        ("alt-2", false, "o-always"),
        ("enter", false, "o-once"),
    ];
    for (round, (key, types, option)) in rounds.into_iter().enumerate() {
        let request = next_request(&mut h, round);
        h.type_in("/model ca");
        click_carbon(&mut h, key);
        for _ in 0..2 {
            let went_on = keyboard(&mut h, key, true);
            if types {
                assert!(went_on, "{key}: a repeat goes on to the editor to type");
            }
        }
        assert!(h.sent().is_empty(), "{key}: a repeat answers nothing");
        keyboard(&mut h, key, false);
        assert_eq!(
            h.sent(),
            [answered(&request, option)],
            "{key}: a fresh press answers"
        );
        h.send(resolved(&request, option));
    }

    let request = next_request(&mut h, rounds.len());
    h.type_in("/model ");
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Choice { id, .. }) if id.raw() == "neon"),
        "the premise: the active choice is highlighted"
    );
    keyboard(&mut h, "down", true);
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Choice { id, .. }) if id.raw() == "carbon"),
        "a held Down still walks the open menu"
    );
    click_carbon(&mut h, "down");
    for _ in 0..2 {
        keyboard(&mut h, "down", true);
    }
    assert!(h.sent().is_empty(), "down: a repeat answers nothing");
    keyboard(&mut h, "enter", false);
    assert_eq!(
        h.sent(),
        [answered(&request, "o-once")],
        "the held Down left the highlighted answer on the first option"
    );
}

/// Why: on Wayland, a plain ASCII letter an input method commits arrives as a key-down that is never marked held, so
/// the held flag cannot keep that input method's repeats of a held `a` from answering. Such a key-down is the only kind
/// in a real session, besides GPUI's replays, with no native key identity, and the answer keys read that absence as a
/// commit, failing closed: typing still works and Alt with a digit still answers (R-N40W8, R-K1HWE).
///
/// Spec: past [`ASK_GUARD`] with an empty editor, an unmodified `a` with no native key identity and not held, as such
/// a commit arrives, answers nothing and types `a` into the editor. With that letter deleted, the same kind of key-down
/// for Alt+2 answers with the second option's ID as drawn, and a keyboard's fresh `n` for the next request answers with
/// the reject option.
#[gpui::test]
fn an_input_method_commit_types_rather_than_answering(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        Vec::new(),
        turn_one(),
        vec![three_way_ask("r1", None)],
    ));
    h.choose();
    advance(h.cx, ASK_GUARD);
    // GPUI's simulated keystroke has the commit's shape: unmodified, not held, no native identity, typing its text.
    keys(h.cx, "a");
    assert!(h.sent().is_empty(), "a committed letter answers nothing");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("a".into()));
    keys(h.cx, "backspace");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    keys(h.cx, "alt-2");
    assert_eq!(h.sent(), [answered("r1", "o-always")]);
    h.send(resolved("r1", "o-always"));
    h.send(DirectAgentOutput::PermissionRequested(three_way_ask(
        "r2", None,
    )));
    h.present();
    advance(h.cx, ASK_GUARD);
    assert!(!keyboard(&mut h, "n", false), "a keyboard's `n` is taken");
    assert_eq!(h.sent(), [answered("r2", "o-no")]);
}

// ---- Answering only what is on screen ------------------------------------------------------------------------------

/// A request `request_id` titled `title`, offering `options` (ID, label, kind) in that order.
fn ask_offering(
    request_id: &str,
    title: &str,
    options: &[(&str, &str, PermissionOptionKind)],
) -> PermissionRequest {
    PermissionRequest {
        request_id: request_id.into(),
        tool_call: None,
        title: title.into(),
        locations: Vec::new(),
        body: Vec::new(),
        options: options
            .iter()
            .map(|&(id, label, kind)| PermissionOption {
                id: id.into(),
                label: label.into(),
                kind,
            })
            .collect(),
    }
}

/// The ask bar's option labels as the frame names them, in order: each button's accessible name is its label.
fn option_labels(h: &mut Harness<'_>, labels: &[&str]) -> Vec<String> {
    let (_, painted) = h.painted();
    painted
        .into_iter()
        .filter(|label| labels.contains(&label.as_str()))
        .collect()
}

/// The link drops and the view attaches again, with `snapshot` as the new connection's catch-up, without drawing a
/// frame: a test can then press what the last frame showed before the bar draws the new connection's request.
fn reattach_undrawn(h: &mut Harness<'_>, snapshot: DirectAgentOutput) {
    h.fake().drop_proven_link();
    settle(h.cx);
    h.fake().attach();
    h.fake().output(snapshot);
    h.fake().replay_complete();
    settle(h.cx);
    assert!(
        h.read(|view, _| view.is_live()),
        "the premise: the new connection is live"
    );
}

/// Why: after a recovery the supervisor can hand back a request under an ID the bar already showed with its answers in
/// another order, or a different request that reuses the ID and its option IDs. The bar draws what it now holds, so a
/// key or click must act on that and only once the user has had the guard's time to read it. The trailing review
/// found Enter and the digits answering by the old order, past a guard that never restarted, and a click aimed at the
/// old first answer landing on the new request (R-N40W8, R-K1HWE).
///
/// Spec: `r1` offers Allow then Reject and waits past [`ASK_GUARD`]; Down highlights Reject, and the first button's
/// place is noted. The link drops and the new connection's snapshot holds `r1` with Reject first. A click at the noted place before the bar
/// draws again sends nothing. Once the bar shows Reject then Allow, Enter and a click on the first button inside the
/// new guard send nothing. Past it, Alt+1 answers with `o-reject`, the answer now first, as do Enter and then a click on
/// the first button, each after a further reattach with the same snapshot and its guard. Enter answering `o-reject`
/// shows the reordering put the highlight back on the first answer: kept at the second place, it would now sit on
/// Allow. Alt+1 is the digit path a simulated key can take (a plain digit needs a keyboard's native key, R-K1HWE), and
/// it reads the drawn order as the plain digits do.
#[gpui::test]
fn a_reconnect_that_reorders_a_requests_answers_restarts_the_guard_and_keys_follow(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    let allow = ("o-allow", "Allow", PermissionOptionKind::AllowOnce);
    let reject = ("o-reject", "Reject", PermissionOptionKind::RejectOnce);
    h.attach(snapshot(
        Vec::new(),
        turn_one(),
        vec![ask_offering("r1", "Run make", &[allow, reject])],
    ));
    h.choose();
    advance(h.cx, ASK_GUARD);
    assert_eq!(
        option_labels(&mut h, &["Allow", "Reject"]),
        ["Allow", "Reject"]
    );
    // Reject highlighted: a reconnect that reorders the answers must not leave the highlight at this place, where
    // Allow will then be.
    keys(h.cx, "down");
    assert!(h.sent().is_empty(), "Down only moves the highlight");
    let first = test_support::center(h.cx, "direct-agent-ask-option-0");
    reattach_undrawn(
        &mut h,
        snapshot(
            Vec::new(),
            turn_one(),
            vec![ask_offering("r1", "Run make", &[reject, allow])],
        ),
    );
    h.cx.update(|window, cx| test_support::click_before_redraw(first, window, cx));
    settle(h.cx);
    assert!(
        h.sent().is_empty(),
        "a click aimed at the old first answer answers nothing"
    );
    h.present();
    assert_eq!(
        option_labels(&mut h, &["Allow", "Reject"]),
        ["Reject", "Allow"]
    );
    keys(h.cx, "enter");
    click(h.cx, "direct-agent-ask-option-0");
    assert!(
        h.sent().is_empty(),
        "inside the new connection's guard neither a key nor a click answers"
    );
    advance(h.cx, ASK_GUARD);
    keys(h.cx, "alt-1");
    assert_eq!(
        h.sent(),
        [answered("r1", "o-reject")],
        "a digit follows the new order"
    );
    // The answer is cut off by a reattach that shows the same reordered request, so Enter and a click can show the
    // same mapping in turn.
    let reordered = || {
        snapshot(
            Vec::new(),
            turn_one(),
            vec![ask_offering("r1", "Run make", &[reject, allow])],
        )
    };
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(reordered());
    advance(h.cx, ASK_GUARD);
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [answered("r1", "o-reject")],
        "Enter follows the new order"
    );
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(reordered());
    advance(h.cx, ASK_GUARD);
    click(h.cx, "direct-agent-ask-option-0");
    assert_eq!(
        h.sent(),
        [answered("r1", "o-reject")],
        "a click follows the new order"
    );
}

/// Why: a request whose action changed under the same ID is a new question, and a user who read the old one has not
/// read it; the guard must start over when it is shown, or a key or click already on its way approves the changed
/// action unread. Output elsewhere in the transcript redraws the bar too, and must not hold the user back by
/// restarting the guard each time (R-N40W8, R-K1HWE).
///
/// Spec: `r1` "Run make" waits past [`ASK_GUARD`]; a reattach's snapshot holds `r1` with another title and the same
/// answers, and Enter inside the new guard sends nothing. Half the guard later the agent's reply redraws the bar
/// unchanged, and Enter at the guard's full length answers with `o-once`. A reattach whose snapshot holds the same
/// request again restarts the guard too: Enter inside it sends nothing. Past it, Down highlights the second answer, and
/// a further reattach with the same request keeps that highlight while restarting the guard: Enter inside the guard
/// sends nothing, and past it answers with `o-always`. A reconnect must never move a highlighted choice back to the
/// first answer, often Allow, when the request it shows has not changed.
#[gpui::test]
fn a_changed_request_restarts_the_guard_and_an_unchanged_redraw_does_not(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        Vec::new(),
        turn_one(),
        vec![three_way_ask("r1", None)],
    ));
    h.choose();
    advance(h.cx, ASK_GUARD);
    let changed = PermissionRequest {
        title: "Run make clean".into(),
        ..three_way_ask("r1", None)
    };
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), turn_one(), vec![changed.clone()]));
    assert!(
        h.painted().1.iter().any(|label| label == "Run make clean"),
        "the premise: the bar shows the changed action"
    );
    keys(h.cx, "enter");
    assert!(
        h.sent().is_empty(),
        "a changed action waits out a new guard"
    );
    advance(h.cx, ASK_GUARD / 2);
    h.send(DirectAgentOutput::AssistantTextDelta {
        text: "still here".into(),
    });
    h.present();
    advance(h.cx, ASK_GUARD / 2);
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [answered("r1", "o-once")],
        "the unchanged redraw left the guard running from the changed request's presentation"
    );
    // The answer is cut off by the reattach, and the new connection shows the same request again.
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), turn_one(), vec![changed.clone()]));
    keys(h.cx, "enter");
    assert!(
        h.sent().is_empty(),
        "a new connection waits out a new guard"
    );
    advance(h.cx, ASK_GUARD);
    keys(h.cx, "down");
    assert!(h.sent().is_empty(), "Down only moves the highlight");
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), turn_one(), vec![changed]));
    keys(h.cx, "enter");
    assert!(
        h.sent().is_empty(),
        "the identical request on a new connection still waits out a new guard"
    );
    advance(h.cx, ASK_GUARD);
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [answered("r1", "o-always")],
        "the highlight Down moved survived the reconnect"
    );
}

/// Why: the guard exists so a key already on its way as a request appears cannot approve it unread, and a frame drawn
/// is not a frame seen: GPUI can draw a dirty window just to dispatch a key, and a window can draw a frame it has not
/// shown yet. So the guard starts when the frame that drew the request is shown (R-K1HWE, R-TS3VJ), not when the
/// bar was drawn; started at the draw, it could be spent before the user ever saw the request.
///
/// Spec: with the editor focused and empty, a request arrives and the bar is drawn, but the frame is not shown; past
/// [`ASK_GUARD`] a keyboard's `y` answers nothing. Once the frame is shown, `y` still answers nothing at once, and past
/// [`ASK_GUARD`] from then it answers with `o-once`. The keys go through [`keyboard`], which dispatches without showing
/// a frame, unlike [`keys`].
#[gpui::test]
fn the_guard_starts_when_the_request_is_shown_not_drawn(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    h.send(DirectAgentOutput::PermissionRequested(three_way_ask(
        "r1", None,
    )));
    test_support::redraw(h.cx);
    assert!(
        test_support::drawn(h.cx, ASK_BAR_ID),
        "the premise: the bar is drawn"
    );
    advance(h.cx, ASK_GUARD);
    keyboard(&mut h, "y", false);
    assert!(
        h.sent().is_empty(),
        "a request drawn but never shown cannot be answered"
    );
    test_support::show_next_frame(h.cx);
    keyboard(&mut h, "y", false);
    assert!(
        h.sent().is_empty(),
        "the guard starts when the request is shown"
    );
    advance(h.cx, ASK_GUARD);
    keyboard(&mut h, "y", false);
    assert_eq!(h.sent(), [answered("r1", "o-once")]);
}

/// Why: the supervisor answers the first waiting request with the ID an answer names, and the first option with the
/// option ID, so an ID two requests or two answers share can approve something other than what the user chose. Such a
/// choice must do nothing, and the request's history line must name the request the bar showed (R-N40W8).
///
/// Spec: `r1` "Run make" waits, and a second `r1` with another title arrives; past [`ASK_GUARD`] the bar still shows
/// "Run make", and Enter and a click on its first answer send nothing. Resolving `r1` leaves `asked: Run make →
/// Reject`. Then `r2` offers two answers under `o-x` and a third, `o-never`: past its guard, Enter on the first and a
/// click on the second send nothing, and a click on the third answers with `o-never`.
#[gpui::test]
fn ambiguous_requests_and_answers_send_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        Vec::new(),
        turn_one(),
        vec![three_way_ask("r1", None)],
    ));
    h.choose();
    h.send(DirectAgentOutput::PermissionRequested(PermissionRequest {
        title: "Run rm -rf target".into(),
        ..three_way_ask("r1", None)
    }));
    h.present();
    advance(h.cx, ASK_GUARD);
    let (_, labels) = h.painted();
    assert!(labels.iter().any(|label| label == "Run make"), "{labels:?}");
    keys(h.cx, "enter");
    click(h.cx, "direct-agent-ask-option-0");
    assert!(
        h.sent().is_empty(),
        "an ID two waiting requests share answers nothing"
    );
    h.send(resolved("r1", "o-no"));
    h.present();
    let (_, labels) = h.painted();
    assert_eq!(
        labels
            .iter()
            .filter(|label| label.starts_with("asked: "))
            .collect::<Vec<_>>(),
        ["asked: Run make → Reject"]
    );
    h.send(DirectAgentOutput::PermissionRequested(ask_offering(
        "r2",
        "Run make",
        &[
            ("o-x", "Allow", PermissionOptionKind::AllowOnce),
            ("o-x", "Reject", PermissionOptionKind::RejectOnce),
            ("o-never", "Never", PermissionOptionKind::RejectAlways),
        ],
    )));
    h.present();
    advance(h.cx, ASK_GUARD);
    keys(h.cx, "enter");
    click(h.cx, "direct-agent-ask-option-1");
    assert!(
        h.sent().is_empty(),
        "an option ID two answers share answers nothing"
    );
    click(h.cx, "direct-agent-ask-option-2");
    assert_eq!(h.sent(), [answered("r2", "o-never")]);
}

/// Long enough to wrap at the pane's 320 px floor.
const WRAPPING_ASK_TITLE: &str = "Run make check in crates/farhelm-supervisor";

/// Why: the bar is where the user decides whether a command or an edit runs, so it must show all of it; a drawer's
/// twelve-line cap there would hide the part of a diff that matters.
///
/// Spec: a request whose edit adds 20 lines shows every one of them in the bar's details box, the 20th included,
/// where the transcript's drawer of the same call stops at its cap. End reaches that line and Home returns to the
/// start of the wrapping title without leaving the request.
#[test]
fn the_ask_bar_shows_the_whole_call_it_asks_about() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.cx.update(|_, cx| {
            h.pane.update(cx, |pane, cx| {
                pane.width = px(320.);
                cx.notify();
            })
        });
        let mut request = three_way_ask("r1", Some("t1"));
        request.title = WRAPPING_ASK_TITLE.into();
        request.body = long_edit_body();
        h.attach(snapshot(vec![long_edit()], turn_one(), vec![request]));
        assert!(test_support::drawn(h.cx, ASK_DETAILS_ID));
        h.choose();
        assert!(h.editor_focused());
        let start_visible = |cx: &mut gpui::VisualTestContext, text: &str| {
            crate::session_list::tests::texts_within(&test_support::frame(cx), ASK_DETAILS_ID)
                .iter()
                .any(|line| {
                    line.text.contains(text)
                        && !line.visible_bounds.is_empty()
                        && line.visible_bounds.top() == line.bounds.top()
                })
        };
        // On a Mac, button stops depend on the user's keyboard navigation setting.
        for _ in 0..=3 {
            keys(h.cx, "shift-tab");
            if test_support::focused_id(h.cx).as_deref() == Some(ASK_DETAILS_ID) {
                break;
            }
        }
        assert_eq!(
            test_support::focused_id(h.cx).as_deref(),
            Some(ASK_DETAILS_ID)
        );
        assert!(start_visible(h.cx, WRAPPING_ASK_TITLE));
        assert!(!start_visible(h.cx, "line 20"));
        keys(h.cx, "end");
        assert!(start_visible(h.cx, "line 20"));
        assert!(!start_visible(h.cx, WRAPPING_ASK_TITLE));
        keys(h.cx, "home");
        assert!(start_visible(h.cx, WRAPPING_ASK_TITLE));
        assert!(!start_visible(h.cx, "line 20"));
        assert_eq!(
            test_support::focused_id(h.cx).as_deref(),
            Some(ASK_DETAILS_ID)
        );
        assert!(h.sent().is_empty());
    });
}

/// Why: R-N40W8 and R-2G0T3: the bar is where the user consents to a command, so the details it shows must be the
/// action the request asks about, and only that. The transcript's drawer for the same call is not: it can show an
/// earlier state of the call (a command carried over from an earlier turn whose request brings a new diff, the
/// trailing review's stale-details case), an earlier call under the same ID from a transcript an older supervisor
/// wrote, a copy cut to the event bound, or nothing once trimmed. Showing the drawer's command beside the request would
/// ask the user to consent to something the agent is not asking about.
///
/// Spec: with a finished command and a running one under `t1` in the transcript, each with its own output, a request
/// naming `t1` and carrying its own command shows that command and neither drawer's output; a later update to the
/// running drawer changes nothing in the bar; and a request carrying no details shows its title alone, even though
/// the running drawer under its call has output.
#[test]
fn the_ask_bar_shows_the_requests_own_details_never_a_drawers() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let command = |output: &str| DirectAgentOutput::ToolCallStarted {
            id: "t1".into(),
            kind: ToolKind::Execute,
            title: "make".into(),
            locations: Vec::new(),
            body: vec![ToolBody::Text {
                text: output.into(),
            }],
        };
        let mut request = three_way_ask("r1", Some("t1"));
        request.locations = vec![ToolLocation {
            path: "/work/Makefile".into(),
            line: Some(7),
        }];
        request.body = vec![ToolBody::Text {
            text: "make ASKED".into(),
        }];
        let mut h = harness(cx);
        h.attach(snapshot(
            vec![
                command("EARLIER"),
                DirectAgentOutput::ToolCallFinished {
                    id: "t1".into(),
                    outcome: ToolOutcome::Completed,
                    body: None,
                },
                command("RUNNING"),
            ],
            turn_one(),
            vec![request],
        ));
        let details = |cx: &mut gpui::VisualTestContext| {
            crate::session_list::tests::texts_within(&test_support::frame(cx), ASK_DETAILS_ID)
                .into_iter()
                .map(|line| line.text.to_string())
                .collect::<Vec<_>>()
        };
        let showing = |shown: &[String], text: &str| shown.iter().any(|line| line.contains(text));
        let drawers = h.read(|view, _| {
            view.transcript()
                .items()
                .iter()
                .filter(
                    |item| matches!(item, super::transcript::Item::Tool(call) if call.id == "t1"),
                )
                .count()
        });
        assert_eq!(drawers, 2, "premise: both commands are in the transcript");
        let shown = details(h.cx);
        assert!(showing(&shown, "Run make"), "{shown:?}");
        assert!(showing(&shown, "/work/Makefile:7"), "{shown:?}");
        assert!(showing(&shown, "make ASKED"), "{shown:?}");
        assert!(!showing(&shown, "EARLIER"), "{shown:?}");
        assert!(!showing(&shown, "RUNNING"), "{shown:?}");

        h.send(DirectAgentOutput::ToolCallUpdated {
            id: "t1".into(),
            title: None,
            locations: None,
            body: Some(vec![ToolBody::Text {
                text: "LATER".into(),
            }]),
        });
        let shown = details(h.cx);
        assert!(showing(&shown, "make ASKED"), "{shown:?}");
        assert!(!showing(&shown, "LATER"), "{shown:?}");

        h.send(DirectAgentOutput::PermissionResolved {
            request_id: "r1".into(),
            outcome: PermissionOutcome::Cancelled,
        });
        h.send(DirectAgentOutput::PermissionRequested(three_way_ask(
            "r2",
            Some("t1"),
        )));
        let shown = details(h.cx);
        assert!(showing(&shown, "Run make"), "{shown:?}");
        assert!(!showing(&shown, "LATER"), "{shown:?}");
        assert!(!showing(&shown, "RUNNING"), "{shown:?}");
    });
}

/// A request about this call, carrying its body ([`long_edit_body`]), needs a scrolling detail area even with the
/// entire pane to itself.
fn long_edit() -> DirectAgentOutput {
    DirectAgentOutput::ToolCallStarted {
        id: "t1".into(),
        kind: ToolKind::Edit,
        title: "Edit notes.md".into(),
        locations: Vec::new(),
        body: long_edit_body(),
    }
}

/// [`long_edit`]'s body: a new file of 20 lines, more than a drawer shows.
fn long_edit_body() -> Vec<ToolBody> {
    let new_text: String = (1..=20).map(|line| format!("line {line}\n")).collect();
    vec![ToolBody::Diff {
        path: "notes.md".into(),
        old_text: None,
        new_text,
    }]
}

// ---- A waiting request across the transcript's bounds --------------------------------------------------------------

/// The edit [`trimmed_ask`] asks about: `/work/notes.txt`, changing `Draft` to `Approved`.
fn notes_edit() -> Vec<ToolBody> {
    vec![ToolBody::Diff {
        path: "/work/notes.txt".into(),
        old_text: Some("Draft\n".into()),
        new_text: "Approved\n".into(),
    }]
}

/// Request `r1` about call `t1`, carrying its whole action as the supervisor sends it (R-2G0T3): its title, the path
/// and line it names, and the edit ([`notes_edit`]).
fn trimmed_ask() -> PermissionRequest {
    PermissionRequest {
        title: "Edit notes.txt".into(),
        locations: vec![ToolLocation {
            path: "/work/notes.txt".into(),
            line: Some(3),
        }],
        body: notes_edit(),
        ..three_way_ask("r1", Some("t1"))
    }
}

/// The accessible names drawn inside the ask bar's details box (the request's title, its paths and its diff), or
/// nothing when the box is not drawn.
fn ask_detail_labels(h: &mut Harness<'_>) -> Vec<String> {
    let frame = test_support::frame(h.cx);
    if !frame
        .iter()
        .any(|node| node.element_id.as_deref() == Some(ASK_DETAILS_ID))
    {
        return Vec::new();
    }
    crate::session_list::tests::within(&frame, ASK_DETAILS_ID)
        .into_iter()
        .filter_map(|node| node.label.as_ref().map(ToString::to_string))
        .collect()
}

/// The whole action [`trimmed_ask`] carries, as the ask bar names its lines.
const TRIMMED_ASK_LINES: [&str; 5] = [
    "Edit notes.txt",
    "/work/notes.txt:3",
    "/work/notes.txt",
    "- Draft",
    "+ Approved",
];

/// Whether `labels` name every line of [`TRIMMED_ASK_LINES`].
fn shows_whole_trimmed_ask(labels: &[String]) -> bool {
    TRIMMED_ASK_LINES
        .iter()
        .all(|line| labels.iter().any(|label| label == line))
}

impl Harness<'_> {
    /// Deliver `outputs` from the current stream, each as the pump delivers a batch, all with no frame drawn between
    /// them, then settle.
    ///
    /// Sent one by one through the fake stream, the thousands of events it takes to reach the item bound kept a test
    /// running past nextest's five-minute limit. Inside one update no frame can be drawn between them, and those
    /// frames are not what the bound tests exercise: they check what the model holds and what the frames drawn before
    /// and after the flood show.
    fn deliver_between_frames(&mut self, outputs: Vec<DirectAgentOutput>) {
        let view = self.view.clone();
        self.cx.update(|_, cx| {
            view.update(cx, |view, cx| {
                for output in outputs {
                    view.deliver_now(output, cx);
                }
            });
        });
        settle(self.cx);
    }
}

/// The shared body of the two bound tests below. `flood(round)` is output that takes the model past one of its bounds
/// ([`super::transcript::MAX_ITEMS`] or [`super::transcript::MAX_ITEM_BYTES`]); round 0's and round 1's items differ,
/// so a front item gone shows that a trim dropped it. `bound` checks, right after each flood and before anything relies
/// on it, that the bound the test is about is the one that trimmed.
///
/// The session is in the background (a shell tab in front of it) as call `t1`, request `r1` about it
/// ([`trimmed_ask`]) and flood 0 arrive, so the bar holds no drawing of the request when the trim drops `t1`'s drawer
/// from the model. Brought to the front, the bar shows the request's whole action. Past [`ASK_GUARD`], flood 1 trims
/// the model again while the bar is on screen; the bar still shows the whole action, and a click on its first answer,
/// with no new wait, answers `r1` with `o-once`: the trim neither changed the request the bar shows nor restarted its
/// guard. Once the supervisor resolves `r1`, the bar and its details are gone, the view holds no drawing of `r1`, no
/// drawn line names the diff, the model holds no waiting request, and the history keeps the one record line.
fn a_waiting_request_outlives_trims(
    h: &mut Harness<'_>,
    flood: &dyn Fn(usize) -> Vec<DirectAgentOutput>,
    bound: &dyn Fn(&mut Harness<'_>),
) {
    let first = |h: &mut Harness<'_>| h.read(|view, _| view.transcript().items().first().cloned());
    let has_call = |h: &mut Harness<'_>| {
        h.read(|view, _| {
            view.transcript()
                .items()
                .iter()
                .any(|item| matches!(item, super::transcript::Item::Tool(call) if call.id == "t1"))
        })
    };
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    h.show(false);
    h.send(DirectAgentOutput::ToolCallStarted {
        id: "t1".into(),
        kind: ToolKind::Edit,
        title: "Edit notes.txt".into(),
        locations: Vec::new(),
        body: notes_edit(),
    });
    h.send(DirectAgentOutput::PermissionRequested(trimmed_ask()));
    h.deliver_between_frames(flood(0));
    bound(h);
    assert!(
        !has_call(h) && h.read(|view, _| view.transcript().earlier_omitted()),
        "the premise: the trim dropped the call's drawer"
    );
    assert!(
        h.read(|view, _| view.rendered_request().is_none()),
        "the premise: the bar has not drawn the request yet"
    );

    h.show(true);
    h.present();
    let shown = ask_detail_labels(h);
    assert!(shows_whole_trimmed_ask(&shown), "{shown:?}");

    advance(h.cx, ASK_GUARD);
    let before = first(h);
    h.deliver_between_frames(flood(1));
    bound(h);
    h.present();
    assert_ne!(
        first(h),
        before,
        "the premise: flood 1 trimmed the model while the request was on screen"
    );
    let shown = ask_detail_labels(h);
    assert!(shows_whole_trimmed_ask(&shown), "{shown:?}");
    click(h.cx, "direct-agent-ask-option-0");
    assert_eq!(h.sent(), [answered("r1", "o-once")]);

    h.send(resolved("r1", "o-once"));
    assert!(
        h.read(|view, _| view.rendered_request().is_none()),
        "the resolution released the bar's drawing"
    );
    h.present();
    assert!(
        !test_support::drawn(h.cx, ASK_BAR_ID),
        "the bar goes once resolved"
    );
    assert!(h.read(|view, _| view.transcript().ask().is_none()));
    let (texts, labels) = h.painted();
    for line in ["- Draft", "+ Approved"] {
        assert!(
            !texts
                .iter()
                .chain(&labels)
                .any(|drawn| drawn.contains(line)),
            "nothing of the answered request's diff stays drawn: {labels:?}"
        );
    }
    assert!(
        labels
            .iter()
            .any(|label| label == "asked: Edit notes.txt → Allow once"),
        "{labels:?}"
    );
}

/// Why: R-N40W8, R-2G0T3 and R-9AFFA: the desktop keeps at most 8,192 transcript items, and a long run of small
/// output can push out the call a waiting request is about before the request is first shown or while the user reads
/// it. The trailing review found the bar looking its details up in those items, so it lost the command or diff while
/// its answers stayed live. The bar must show and answer the request's own whole action whatever the item bound drops.
///
/// Spec: [`a_waiting_request_outlives_trims`], each flood being [`super::transcript::MAX_ITEMS`] one-line
/// checkout-preparation notices; after each, the model holds only those notices, with far less than
/// [`super::transcript::MAX_ITEM_BYTES`] of text, so the item bound alone trimmed it. The bound counts every item,
/// drawn or not; these notices draw no row once the agent is ready, which keeps the frames before and after a flood
/// cheap (the same test with notices drawn as rows took about 25 s, nearly all of it laying out those rows).
#[gpui::test]
fn a_waiting_request_keeps_its_whole_action_past_the_item_bound(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    a_waiting_request_outlives_trims(
        &mut h,
        &|round| {
            (0..super::transcript::MAX_ITEMS)
                .map(|n| checkout_prep(&format!("{round}-{n}")))
                .collect()
        },
        &|h| {
            let text = h.read(|view, _| {
                view.transcript()
                    .items()
                    .iter()
                    .map(|item| match item {
                        super::transcript::Item::Notice { text, .. } => Some(text.len()),
                        _ => None,
                    })
                    .sum::<Option<usize>>()
            });
            assert!(
                text.is_some_and(|text| text < super::transcript::MAX_ITEM_BYTES / 4),
                "the premise: the model holds only the flood's short notices, so the item bound did the trimming"
            );
        },
    );
}

/// Why: as for the item bound, but for the 2 MiB of item text the desktop keeps (R-9AFFA): a few large thoughts or
/// command outputs push out the call a waiting request is about long before 8,192 items do.
///
/// Spec: [`a_waiting_request_outlives_trims`], each flood being eight thoughts of a little over 300 KiB
/// ([`heavy_thought`]) split by one-line notices; after each, the model holds far fewer than
/// [`super::transcript::MAX_ITEMS`] items, so the byte bound alone trimmed it.
#[gpui::test]
fn a_waiting_request_keeps_its_whole_action_past_the_byte_bound(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    a_waiting_request_outlives_trims(
        &mut h,
        &|round| {
            (0..8)
                .flat_map(|n| {
                    [
                        heavy_thought(round * 8 + n),
                        DirectAgentOutput::Notice {
                            kind: NoticeKind::Info,
                            text: format!("{round}-{n}"),
                        },
                    ]
                })
                .collect()
        },
        &|h| {
            assert!(
                h.read(|view, _| view.transcript().items().len())
                    < super::transcript::MAX_ITEMS / 4,
                "the premise: the byte bound, not the item bound, did the trimming"
            );
        },
    );
}

/// Why: R-N40W8 and R-K1HWE: a request the supervisor resolves and one it then brings under the same ID, with the
/// same action and answers, are two requests; the guard starts again for the second, and the answer given to the
/// first is no longer on its way. Delivered together, with no frame between, the bar compared only what it drew
/// against what waited at its next draw, so it kept the first drawing, past its guard; and when this view had sent the
/// first answer, the busy state that answer left, held by ID until a delivery ended with no request under it, made the
/// second request unanswerable. The supervisor numbers requests afresh for each run only, and a Restart ends the
/// stream, so no known path brings this on one connection; the view still must not rest on how IDs are minted.
///
/// Spec: `r1` is drawn, shown and past [`ASK_GUARD`]; a click answers it with `o-once`. One delivery
/// ([`DirectAgentView::deliver_batch_now`]) then resolves `r1` and brings an identical `r1`. Shown, a click on its
/// first answer at once sends nothing; past [`ASK_GUARD`] the same click answers `r1` with `o-once`.
#[gpui::test]
fn a_request_resolved_and_asked_again_in_one_delivery_is_a_new_request(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        Vec::new(),
        turn_one(),
        vec![three_way_ask("r1", None)],
    ));
    h.choose();
    advance(h.cx, ASK_GUARD);
    click(h.cx, "direct-agent-ask-option-0");
    assert_eq!(h.sent(), [answered("r1", "o-once")]);
    let view = h.view.clone();
    h.cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.deliver_batch_now(
                vec![
                    resolved("r1", "o-once"),
                    DirectAgentOutput::PermissionRequested(three_way_ask("r1", None)),
                ],
                cx,
            );
        });
    });
    settle(h.cx);
    h.present();
    click(h.cx, "direct-agent-ask-option-0");
    assert!(
        h.sent().is_empty(),
        "the new request's guard started when it was shown"
    );
    advance(h.cx, ASK_GUARD);
    click(h.cx, "direct-agent-ask-option-0");
    assert_eq!(h.sent(), [answered("r1", "o-once")]);
}

/// Why: R-9AFFA: a resolution releases every copy of its request, the ask bar's drawing included. A session in the
/// background is not drawn, so a drawing released only at the bar's next draw would keep the resolved request's whole
/// action for as long as the session stays behind another.
///
/// Spec: `r1` is drawn and shown; with the view no longer drawn, the supervisor resolves it; the view holds no drawing
/// of it, and once drawn again, no bar.
#[gpui::test]
fn a_resolution_in_the_background_releases_the_bars_drawing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), vec![trimmed_ask()]));
    assert!(
        h.read(|view, _| view.rendered_request() == Some(&trimmed_ask())),
        "the premise: the bar drew the request"
    );
    h.show(false);
    h.send(resolved("r1", "o-no"));
    assert!(
        h.read(|view, _| view.rendered_request().is_none()),
        "the resolution released the drawing without a draw"
    );
    h.show(true);
    h.present();
    assert!(!test_support::drawn(h.cx, ASK_BAR_ID));
}

// ---- Escape after a dialog -----------------------------------------------------------------------------------------

/// Why: R-REG31: the Escape that closes a dialog over the session repeats while held, and its repeat must not reach
/// the editor behind, where an empty editor's Escape cancels the agent's running turn. The focus module's guard is
/// what prevents that; this pins it for the direct-agent surface, which relies on it rather than a guard of its own.
///
/// Spec: with a turn running and the editor empty, Escape closes a dialog opened over the session; a second Escape
/// within the guard's 500 ms sends nothing; one after it sends `CancelTurn`.
#[gpui::test]
fn an_escape_right_after_a_dialog_closed_does_not_cancel_the_turn(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    let only = test_support::handle(h.cx);
    test_support::open_dialog(h.cx, vec![("only", only.clone())], &only);
    keys(h.cx, "escape");
    let editor = h.read(|view, cx| view.composer_focus(cx)).unwrap();
    assert!(
        h.cx.update(|window, _| editor.is_focused(window)),
        "the premise: the dialog closed and focus went back to the editor"
    );
    keys(h.cx, "escape");
    advance(h.cx, Duration::from_millis(500));
    keys(h.cx, "escape");
    assert!(
        h.sent().is_empty(),
        "no Escape inside the guard reached the turn"
    );
    advance(h.cx, Duration::from_millis(1));
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [(DirectAgentInput::CancelTurn, true)]);
}

// ---- History and the kept draft ------------------------------------------------------------------------------------

/// Why: a prompt history saves retyping a prompt with a small change, and walking it must never lose what the user was
/// writing: Down past the newest entry has to bring the draft back.
///
/// Spec: after `first` was sent and echoed, with `draft` typed, Up shows `first` and Down shows `draft` again. The
/// draft is kept for the UI session while typed, and gone once a prompt is sent.
#[gpui::test]
fn up_and_down_walk_the_prompt_history_back_to_the_draft(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.submit("first");
    h.send(DirectAgentOutput::UserPrompt {
        text: "first".into(),
        attachments: Vec::new(),
    });
    h.cx.simulate_input("draft");
    settle(h.cx);
    assert_eq!(
        h.cx.update(|_, cx| crate::drafts::prompt("s1", cx))
            .map(|draft| draft.text),
        Some("draft".into()),
        "the typed draft is kept for the UI session"
    );
    keys(h.cx, "up");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("first".into()));
    keys(h.cx, "down");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("draft".into()));
    keys(h.cx, "enter");
    assert_eq!(
        h.cx.update(|_, cx| crate::drafts::prompt("s1", cx)),
        None,
        "a sent prompt leaves no draft"
    );
}

impl Harness<'_> {
    /// Clear a typed `/model ` with Ctrl+C, so the prompt history holds it as a cleared draft, then attach one file and
    /// type `draft` beside it, and walk Up onto the cleared `/model `. Leaves the walk on that entry, with the menu
    /// closed, as a recalled bare setting command reachable without any agent text.
    fn walk_onto_a_cleared_model_command(&mut self, draft: &str) {
        self.attach(advertising(
            snapshot(Vec::new(), None, Vec::new()),
            settings(),
        ));
        self.choose();
        self.type_in("/model ");
        keys(self.cx, "ctrl-c");
        assert_eq!(
            self.read(|view, cx| view.draft(cx)).as_deref(),
            Some(""),
            "the premise: Ctrl+C cleared `/model `"
        );
        self.attach_file(real_file(), "/srv/keep");
        self.type_in(draft);
        assert_eq!(
            self.read(|view, _| view.chips()),
            ["/srv/keep"],
            "the premise: the draft carries the chip"
        );
        keys(self.cx, "up");
        assert_eq!(
            self.read(|view, cx| view.draft(cx)).as_deref(),
            Some("/model "),
            "the premise: Up recalled the cleared `/model `"
        );
        assert!(!self.menu_open(), "the premise: a walk opens no menu");
    }
}

/// Why: the user's unsent draft can be a long prompt with no other copy, and a history walk must never replace it. A
/// trailing review found that Enter on a recalled bare `/model` filled the command's choices and kept the filled
/// command as the session's draft while the walk went on: Down then put the user's text back on screen only, and
/// switching to another session and back opened the editor on `/model ` instead (R-F8PMQ: a walk shows entries without
/// touching the kept draft).
///
/// Spec: with `/model ` cleared by Ctrl+C, a chip attached and `my long draft` typed, Up recalls `/model ` and Enter
/// fills it (nothing is sent); Down brings back `my long draft`, the UI session still keeps `my long draft` with the
/// chip, and a view made again for the session, without another edit, opens on `my long draft` with the chip.
#[gpui::test]
fn a_setting_filled_during_a_walk_leaves_the_kept_draft_alone(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.walk_onto_a_cleared_model_command("my long draft");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty(), "the premise: filling sends nothing");
    // The fill leaves the text it found (`/model ` is its own completion), so only the missing refusal tells a fill
    // from an Enter refused for want of a model setting, which would keep nothing and pass on the old code too.
    assert!(
        !h.has_element(REFUSAL_ID),
        "the premise: Enter filled the command rather than refusing it"
    );
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/model "),
        "the premise: Enter filled the recalled command"
    );
    let kept = |h: &mut Harness<'_>| {
        h.cx.update(|_, cx| crate::drafts::prompt("s1", cx))
            .map(|draft| {
                let paths: Vec<String> = draft
                    .attachments
                    .into_iter()
                    .map(|(_, path)| path)
                    .collect();
                (draft.text, paths)
            })
    };
    assert_eq!(
        kept(&mut h),
        Some(("my long draft".into(), vec!["/srv/keep".into()])),
        "the fill kept the draft the walk set aside, not the filled entry"
    );
    keys(h.cx, "down");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("my long draft"),
        "Down past the newest entry brought the draft back"
    );
    assert_eq!(
        kept(&mut h),
        Some(("my long draft".into(), vec!["/srv/keep".into()]))
    );
    h.remount_advertising(settings());
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("my long draft"),
        "the view made again opens on the user's draft"
    );
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
}

/// Why: keeping the set-aside draft during a walk must not swallow the user's own work on a recalled entry. An edit
/// ends the walk where it stands, so the edited entry is the user's new draft (R-F8PMQ), also after a fill the view
/// made over it. This is the neighboring action the fix above must leave alone; it passed before that fix too.
///
/// Spec: with `/model ` cleared by Ctrl+C, a chip attached and `my long draft` typed, Up recalls `/model `, Enter fills
/// it, and typing `x` makes the draft `/model x`; Down then leaves `/model x` in the editor, the UI session keeps
/// `/model x` with the chip, and a view made again opens on `/model x` with the chip.
#[gpui::test]
fn an_edit_after_a_fill_during_a_walk_is_the_new_draft(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.walk_onto_a_cleared_model_command("my long draft");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty(), "the premise: filling sends nothing");
    h.type_in("x");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/model x"),
        "the premise: typing went on after the filled command"
    );
    // No model choice matches `x`, so the edit opens no menu, and Down reaches the walk if one is still under way
    // rather than moving a menu's highlight.
    assert!(!h.menu_open(), "the premise: no menu takes Down");
    keys(h.cx, "down");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/model x"),
        "the edit ended the walk, so Down brought nothing back"
    );
    assert_eq!(
        h.cx.update(|_, cx| crate::drafts::prompt("s1", cx))
            .map(|draft| draft.text),
        Some("/model x".into()),
        "the edited entry is the kept draft"
    );
    h.remount_advertising(settings());
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/model x")
    );
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
}

/// Why: a prompt of attachments alone is an empty entry in the prompt history, so a walk that shows it leaves the
/// editor reading empty while the draft the walk set aside is not. A gate review found that a prompt handed back then
/// went into the editor as if it were empty, its file joining the user's set-aside draft: Down showed the user's text
/// with a file they never attached to it, a view made again opened on the same mix, and Enter would send the two as
/// one prompt the user never wrote (R-RBT5F). A walk is an occupied editor, so the prompt goes to the prompt history
/// with its note, as it does beside any draft.
///
/// Spec: with the host holding a prompt of one file and no text during a turn, Escape asks for it back, `my long
/// draft` is typed, and Up shows the held prompt's empty text. The host's confirmation leaves the editor as it was,
/// with no chip, and a note names the prompt by its file, `f.txt`, and says to attach its 1 file again. Down brings
/// back `my long draft` with no chip, the UI session keeps it without the file, and a view made again opens on it with
/// no chip.
#[gpui::test]
fn a_prompt_handed_back_during_a_walk_never_joins_the_set_aside_draft(cx: &mut TestAppContext) {
    use super::view::{HandedBack, named_text};
    let mut h = harness(cx);
    h.attach(holding_prompts(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        vec![farhelm_proto::direct_agent::QueuedPrompt {
            id: 1,
            text: String::new(),
            attachments: vec!["/srv/up/f.txt".into()],
        }],
    ));
    h.choose();
    keys(h.cx, "escape");
    assert_eq!(
        h.sent(),
        [retract(1)],
        "the premise: Escape asked for it back"
    );
    h.type_in("my long draft");
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(""),
        "the premise: Up shows the held prompt's empty text"
    );
    assert!(
        h.read(|view, _| view.chips().is_empty()),
        "the premise: the walk shows no chip"
    );
    h.send(retracted(&[], 1, 1));
    h.present();
    assert!(
        h.read(|view, _| view.chips().is_empty()),
        "the handed-back file stayed out of the editor"
    );
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(format!("{}f.txt", named_text(HandedBack::Retracted, 0, 1))),
        "the note names the prompt and says to attach its file again"
    );
    keys(h.cx, "down");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("my long draft"),
        "Down brought the user's draft back"
    );
    assert!(h.read(|view, _| view.chips().is_empty()));
    // The prompt history holds the handed-back prompt's text, as the note says: Up recalls it, and Down returns.
    keys(h.cx, "up");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    keys(h.cx, "down");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("my long draft")
    );
    assert_eq!(
        h.cx.update(|_, cx| crate::drafts::prompt("s1", cx))
            .map(|draft| (draft.text, draft.attachments.len())),
        Some(("my long draft".into(), 0)),
        "the kept draft is the user's, without the handed-back file"
    );
    h.remount();
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("my long draft"),
        "the view made again opens on the user's draft"
    );
    assert!(h.read(|view, _| view.chips().is_empty()));
}

impl Harness<'_> {
    /// With the agent still starting and the host holding the prompt `queued prompt`, type `draft` and drop a file,
    /// leaving its upload unanswered so the test can finish it after the setup fails.
    fn starting_draft_with_an_upload_under_way(&mut self, draft: &str) -> FakeAnswer<String> {
        self.attach(holding_prompts(
            in_phase(
                DirectAgentPhase::Starting,
                snapshot(Vec::new(), None, Vec::new()),
            ),
            queue(&["queued prompt"], 1),
        ));
        self.choose();
        self.type_in(draft);
        self.drop_file(&real_file());
        self.upload(UploadSource::File(real_file()))
    }

    /// The draft the UI session keeps for the session, as its text and its chips' host paths: what a view made again
    /// opens on (R-F8PMQ).
    fn kept_draft(&mut self) -> Option<(String, Vec<String>)> {
        self.cx
            .update(|_, cx| crate::drafts::prompt("s1", cx))
            .map(|draft| {
                let paths = draft
                    .attachments
                    .into_iter()
                    .map(|(_, path)| path)
                    .collect();
                (draft.text, paths)
            })
    }
}

impl Harness<'_> {
    /// The reported scenario up to the late upload: with the agent starting and the host holding `queued prompt`,
    /// `my long draft` typed and a file's upload under way, Up shows `queued prompt`, the setup fails, and the upload
    /// then finishes as the chip `/srv/up/Cargo.toml`. Each step's premise is asserted, among them that the walk
    /// still shows the held prompt behind the closed line, so what the upload keeps goes through the walk.
    fn walk_then_fail_with_a_late_upload(&mut self) {
        let upload = self.starting_draft_with_an_upload_under_way("my long draft");
        keys(self.cx, "up");
        assert_eq!(
            self.read(|view, cx| view.draft(cx)).as_deref(),
            Some("queued prompt"),
            "the premise: Up shows the prompt the host holds"
        );
        self.send(phase_changed(DirectAgentPhase::Failed));
        assert!(
            !self.has_element(COMPOSER_ID),
            "the premise: the failed setup replaced the editor"
        );
        assert_eq!(
            self.read(|view, cx| view.draft(cx)).as_deref(),
            Some("queued prompt"),
            "the premise: the walk still shows the held prompt behind the closed line"
        );
        assert_eq!(
            self.kept_draft(),
            Some(("my long draft".into(), Vec::new())),
            "the premise: the kept draft is the typed one, with no chip yet"
        );
        upload.answer(Ok("/srv/up/Cargo.toml".into()));
        settle(self.cx);
        assert_eq!(
            self.read(|view, _| view.chips()),
            ["/srv/up/Cargo.toml"],
            "the premise: the late upload became a chip"
        );
    }
}

/// Why: a failed setup replaces the editor with a calm line (R-0HQSX) but leaves a history walk where it was, and an
/// upload the user started before the failure can still finish afterwards. A trailing review found that the finished
/// upload then kept the entry the walk showed, a prompt the host held, as the session's draft, with the new chip:
/// switching to another session and back lost the user's own unsent draft, which had no other copy (R-F8PMQ: a walk
/// shows entries without touching the kept draft). Nothing can end that walk once the editor is gone, so the draft the
/// walk set aside is what a late upload must keep.
///
/// Spec: with the agent starting, the host holding `queued prompt`, `my long draft` typed and a file's upload under
/// way, Up shows `queued prompt` and the setup then fails, replacing the editor while the walk still shows `queued
/// prompt`. The upload finishing afterwards adds its chip, and the UI session keeps `my long draft` with that chip; a
/// view made again for the session, on the failed run, holds `my long draft` with the chip.
#[gpui::test]
fn a_late_upload_after_a_failed_setup_keeps_the_draft_a_walk_set_aside(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.walk_then_fail_with_a_late_upload();
    assert_eq!(
        h.kept_draft(),
        Some(("my long draft".into(), vec!["/srv/up/Cargo.toml".into()])),
        "the late upload kept the draft the walk set aside, with its chip, not the entry the walk showed"
    );
    h.remount();
    h.attach(in_phase(
        DirectAgentPhase::Failed,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("my long draft"),
        "the view made again holds the user's draft"
    );
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
}

/// Why: a Restart keeps the same view, so its editor comes back still showing the entry a walk showed when the setup
/// failed. The failure dropped what the host held, which was that entry, leaving the history empty under the walk. A
/// gate review found that the arrows then treated the walk as having nothing to walk: Down only moved the caret, the
/// user's draft never came back, and the next edit kept the gone entry over it, its last copy (R-F8PMQ: leaving the
/// walk restores what the user had typed).
///
/// Spec: after the scenario of the test above (a walk onto the held `queued prompt`, a failed setup, a late upload's
/// chip), a replacement run on the same view starts and becomes ready. The editor shows `queued prompt` with the chip;
/// Down brings back `my long draft` with the chip, and the UI session keeps `my long draft` with the chip.
#[gpui::test]
fn down_after_a_restart_brings_back_the_draft_a_failed_run_left_mid_walk(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.walk_then_fail_with_a_late_upload();
    // A Restart reaches the view as a reattach whose snapshot names another run, as the replacement-run tests drive it.
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(of_run(
        FailedRun::Id([8; 16]),
        in_phase(
            DirectAgentPhase::Starting,
            snapshot(Vec::new(), None, Vec::new()),
        ),
    ));
    h.send(phase_changed(DirectAgentPhase::Ready));
    h.choose();
    assert!(
        h.has_element(COMPOSER_ID),
        "the premise: the replacement run's editor is drawn"
    );
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("queued prompt"),
        "the premise: the editor comes back on the entry the walk showed"
    );
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
    keys(h.cx, "down");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("my long draft"),
        "Down ended the walk and brought the user's draft back"
    );
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
    assert_eq!(
        h.kept_draft(),
        Some(("my long draft".into(), vec!["/srv/up/Cargo.toml".into()])),
        "the kept draft is still the user's"
    );
}

/// Why: the same stranded walk without a failure. The prompt history lists what the host holds, so a walk can stand
/// on a held prompt that then leaves the list, taken back by another viewer, while the editor is in plain view. With
/// that the only entry, the history is empty under the walk, and the arrows must still end it back at the draft
/// (R-F8PMQ).
///
/// Spec: with a turn running and the host holding `queued prompt`, `my long draft` typed and Up showing `queued
/// prompt`, the host's queue empties (another viewer took the prompt back). Down brings back `my long draft`, which
/// the UI session keeps.
#[gpui::test]
fn down_brings_back_the_draft_when_the_walked_held_prompt_goes(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding_prompts(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        queue(&["queued prompt"], 1),
    ));
    h.choose();
    h.type_in("my long draft");
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("queued prompt"),
        "the premise: Up shows the prompt the host holds"
    );
    h.send(retracted(&[], 1, 1));
    assert!(
        h.read(|view, _| view.transcript().held().is_empty()),
        "the premise: the host holds nothing now"
    );
    keys(h.cx, "down");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("my long draft"),
        "Down ended the walk and brought the user's draft back"
    );
    assert_eq!(h.kept_draft(), Some(("my long draft".into(), Vec::new())));
}

/// Why: the neighbor of the walk case above. With no walk the editor's own text is the draft, and a late upload after
/// a failed setup must still keep it with the new chip, so a fix aimed at the walk must leave this path alone; it
/// passed before that fix too.
///
/// Spec: with the agent starting, the host holding `queued prompt`, `my long draft` typed and a file's upload under
/// way, the setup fails, replacing the editor. The upload finishing afterwards leaves the UI session keeping `my long
/// draft` with its chip, and a view made again for the session, on the failed run, holds both.
#[gpui::test]
fn a_late_upload_after_a_failed_setup_keeps_its_chip_with_the_draft(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let upload = h.starting_draft_with_an_upload_under_way("my long draft");
    h.send(phase_changed(DirectAgentPhase::Failed));
    assert!(
        !h.has_element(COMPOSER_ID),
        "the premise: the failed setup replaced the editor"
    );
    upload.answer(Ok("/srv/up/Cargo.toml".into()));
    settle(h.cx);
    assert_eq!(
        h.kept_draft(),
        Some(("my long draft".into(), vec!["/srv/up/Cargo.toml".into()])),
        "the late upload kept the typed draft with its chip"
    );
    h.remount();
    h.attach(in_phase(
        DirectAgentPhase::Failed,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("my long draft")
    );
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
}

// ---- Chips beside the closed line -----------------------------------------------------------------------------------

/// The id the first chip a view adds is drawn under: chip ids count from zero per view (`add_chip`).
const FIRST_CHIP_ID: &str = "direct-agent-chip-0";

/// Why: a trailing review found that a file dropped while the agent started, whose upload finished after the setup
/// failed, landed on the host and joined the kept draft with nothing on screen: the failed line had replaced the editor
/// and the chips with it, and the upload's strip went as it finished. An attachment must never disappear silently
/// (R-EDBS2), and the chip appears when the upload completes (R-FSQB0). The maintainer chose to keep removable chips
/// beside the closed line over a notice naming where the file landed (R-1S9PD), so the user sees what the draft carries
/// and can take it off.
///
/// Spec: with the agent starting, `my long draft` typed and a dropped file's upload under way, the setup fails. The
/// upload finishing afterwards draws its chip, named for the file, above the failed line. Focus rests on the
/// transcript's stop, and Tab reaches the chip's remove button (R-40VYY). Pressing it removes the chip, sends focus
/// back to the transcript's stop (R-8GH0R, R-S0XCJ), and leaves the UI session keeping `my long draft` with no chip,
/// so a view made again on the failed run draws none (R-F8PMQ).
#[gpui::test]
fn a_file_finishing_after_a_failed_setup_shows_a_removable_chip_beside_the_failed_line(
    cx: &mut TestAppContext,
) {
    use super::view::{CHIPS_ID, TRANSCRIPT_STOP_ID};

    let mut h = harness(cx);
    let upload = h.starting_draft_with_an_upload_under_way("my long draft");
    h.send(phase_changed(DirectAgentPhase::Failed));
    assert!(
        !h.has_element(COMPOSER_ID),
        "the premise: the failed setup replaced the editor"
    );
    assert!(
        !h.has_element(CHIPS_ID),
        "the premise: no chip before the upload finishes"
    );
    upload.answer(Ok("/srv/up/Cargo.toml".into()));
    settle(h.cx);
    assert_eq!(
        test_support::label(h.cx, FIRST_CHIP_ID).as_deref(),
        Some("Remove attachment Cargo.toml"),
        "the finished upload's chip is drawn on the failed surface"
    );
    let chips = test_support::bounds(h.cx, CHIPS_ID);
    let failed = test_support::bounds(h.cx, ENDED_ID);
    assert!(
        chips.bottom() <= failed.top(),
        "the chips {chips:?} sit above the failed line {failed:?}"
    );
    assert_eq!(
        test_support::label(h.cx, ENDED_ID).as_deref(),
        Some(FAILED_TEXT),
        "the failed line stays"
    );

    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(TRANSCRIPT_STOP_ID),
        "the premise: the failed surface's focus rests on the transcript's stop"
    );
    keys(h.cx, "tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(FIRST_CHIP_ID),
        "Tab reaches the chip's remove button"
    );
    keys(h.cx, "space");
    assert!(h.read(|view, _| view.chips().is_empty()), "the chip went");
    assert!(!h.has_element(CHIPS_ID));
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(TRANSCRIPT_STOP_ID),
        "focus went back to the transcript's stop"
    );
    assert_eq!(
        h.kept_draft(),
        Some(("my long draft".into(), Vec::new())),
        "the removal reached the kept draft"
    );
    h.remount();
    h.attach(in_phase(
        DirectAgentPhase::Failed,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("my long draft"),
        "the premise: the view made again opened on the kept draft"
    );
    assert!(h.read(|view, _| view.chips().is_empty()));
    assert!(!h.has_element(CHIPS_ID));
}

/// Why: the chips a closed surface keeps drawn are buttons, and under the unavailable card's veil a button would be a
/// Tab stop behind the card on a control nobody may use (R-WHJ9X, R-CZFGC, R-40VYY). The veil hides them as it hides
/// the editor and the new-lines pill; the draft keeps them for when the veil goes.
///
/// Spec: with a kept draft holding one chip and a view made again on a failed run, the chip is drawn. Made inert, the
/// chip list is not drawn, so it holds no Tab stop; made live again, the chip is drawn once more.
#[gpui::test]
fn a_closed_surfaces_chips_are_hidden_while_it_is_inert(cx: &mut TestAppContext) {
    use super::view::CHIPS_ID;

    let mut h = harness(cx);
    h.remount_with_chips("draft", 1);
    h.attach(in_phase(
        DirectAgentPhase::Failed,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    assert!(
        h.has_element(FIRST_CHIP_ID),
        "the premise: the kept chip is drawn beside the failed line"
    );
    let view = h.view.clone();
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(true, cx)));
    settle(h.cx);
    assert!(!h.has_element(CHIPS_ID), "no chip under the veil");
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(false, cx)));
    settle(h.cx);
    assert!(
        h.has_element(FIRST_CHIP_ID),
        "the chip is back with the veil gone"
    );
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/f0.txt"]);
}

/// Why: keeping a closed surface's chips on screen must not reopen the door R-1S9PD closes: a run that takes no prompt
/// refuses new files before upload, in the closed line's words, whatever chips the draft already holds.
///
/// Spec: with a kept draft holding one chip and a view made again on a failed run, a dropped file uploads nothing, the
/// chip stays the only one and stays drawn, and the refusal says the failed line's words.
#[gpui::test]
fn a_closed_surface_with_chips_still_refuses_a_new_file(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.remount_with_chips("draft", 1);
    h.attach(in_phase(
        DirectAgentPhase::Failed,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    assert!(h.read(|view, _| view.is_live()), "the premise: still live");
    assert!(
        h.has_element(FIRST_CHIP_ID),
        "the premise: the kept chip is drawn"
    );
    h.drop_file(&real_file());
    h.assert_uploads_done();
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/f0.txt"]);
    assert!(h.has_element(FIRST_CHIP_ID));
    h.assert_attachment_note(FAILED_TEXT);
}

// ---- Attachments ---------------------------------------------------------------------------------------------------

/// A real file of this checkout, so the attachments' directory check finds a regular file; the fake never reads it.
fn real_file() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
}

impl Harness<'_> {
    /// Drop `path` on the surface, as a file manager does, and answer its one upload with host path `landed`.
    fn attach_file(&mut self, path: PathBuf, landed: &str) {
        self.drop_file(&path);
        self.finish_upload(&path, landed);
    }

    /// Finish the file already at the head of the queue. A waiting upload can start only after this answer.
    fn finish_upload(&mut self, path: &Path, landed: &str) {
        self.upload(UploadSource::File(path.to_path_buf()))
            .answer(Ok(landed.into()));
        settle(self.cx);
    }

    /// Hold the one request the serial uploader made since the last answer. Checking the source at each step
    /// catches an extra file even if it would have landed on a full draft and made no chip.
    fn upload(&mut self, expected: UploadSource) -> FakeAnswer<String> {
        let mut uploads = self.transfers.take();
        let lines = self.read(|view, cx| view.attachment_lines(cx));
        assert_eq!(
            uploads.len(),
            1,
            "one upload went out; the strip says {lines:?}"
        );
        let FakeTransfer::Upload {
            session,
            source,
            answer,
            ..
        } = uploads.remove(0)
        else {
            panic!("expected an upload");
        };
        assert_eq!((session.as_str(), source), ("s1", expected));
        answer
    }

    /// Drop `path` on the surface, as a file manager does, and leave whatever that started to the test.
    fn drop_file(&mut self, path: &Path) {
        self.drop_files(&[path.to_path_buf()]);
    }

    /// A single gesture offers all these paths together. Dropping them separately would let a prefix fit.
    fn drop_files(&mut self, paths: &[PathBuf]) {
        let position = test_support::center(self.cx, VIEW_ID);
        self.drop_files_at(paths, position);
    }

    /// Let a test target an uncovered part of the surface when a popover covers the middle of the pane.
    fn drop_files_at(&mut self, paths: &[PathBuf], position: gpui::Point<gpui::Pixels>) {
        // The pointer comes over the window before the drag does. GPUI judges hover by the last input's modality, set
        // from the raw event before it turns a drop into mouse events, so a drop straight after a key press would find
        // nothing hovered and land nowhere.
        self.cx
            .simulate_mouse_move(position, None, Modifiers::default());
        self.cx.simulate_event(FileDropEvent::Entered {
            position,
            paths: ExternalPaths(paths.to_vec().into()),
        });
        self.cx.simulate_event(FileDropEvent::Submit { position });
        settle(self.cx);
    }
}

/// Why: an attachment is how a file reaches the agent with no manual copying, so a dropped file must arrive with the
/// next prompt exactly once, as a host path in `SendPrompt.attachments` rather than typed into the prompt, and a chip
/// the user removes must not go out.
///
/// Spec: a file dropped on the live surface uploads to the session and becomes a chip named after it; the next prompt
/// carries its host path and clears the chips. A second file's chip, removed with its button, leaves the next prompt
/// with no attachments.
#[gpui::test]
fn a_dropped_file_rides_the_next_prompt_as_a_removable_chip(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo.toml");
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label == "Remove attachment Cargo.toml"),
        "{labels:?}"
    );
    h.submit("look at this");
    assert_eq!(
        h.sent(),
        [(
            DirectAgentInput::SendPrompt {
                text: "look at this".into(),
                attachments: vec!["/srv/up/Cargo.toml".into()],
            },
            true
        )]
    );
    assert!(h.read(|view, _| view.chips().is_empty()));
    h.send(DirectAgentOutput::UserPrompt {
        text: "look at this".into(),
        attachments: vec!["/srv/up/Cargo.toml".into()],
    });
    // Its turn runs and ends, as the supervisor relays every prompt's, so the next prompt may go.
    h.send(turn_one_started());
    h.send(turn_one_done());
    h.attach_file(real_file(), "/srv/up/Cargo-2.toml");
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo-2.toml"]);
    // The second chip has its own id even though the first prompt took the first chip with it.
    click(h.cx, "direct-agent-chip-1");
    assert!(h.read(|view, _| view.chips().is_empty()));
    h.submit("never mind");
    assert_eq!(h.sent(), [send_prompt("never mind")]);
}

// ---- Markdown and selection ----------------------------------------------------------------------------------------

/// Why: markdown styling must not become a way around the escaping: a span's markers go, but what is inside a span is
/// still the agent's text and is drawn escaped like the rest (R-07RYQ, R-TVR0D).
///
/// Spec: a reply with a heading, a strong span and a code span holding U+202E draws neither the markers nor the raw
/// character; the spans' text reads with the visible `<U+202E>` spelling.
#[gpui::test]
fn markdown_spans_are_drawn_without_markers_and_still_escaped(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![DirectAgentOutput::AssistantTextDelta {
            text: "# Plan\n**bold \u{202e}x** and `rm \u{202e}y`\n".into(),
        }],
        None,
        Vec::new(),
    ));
    let (_, labels) = h.painted();
    assert!(labels.iter().any(|label| label == "Plan"), "{labels:?}");
    assert!(
        labels
            .iter()
            .any(|label| label == "bold <U+202E>x and rm <U+202E>y"),
        "{labels:?}"
    );
    assert!(
        labels
            .iter()
            .all(|label| !label.contains('\u{202e}') && !label.contains("**")),
        "{labels:?}"
    );
}

/// Why: R-D132T copies a selection as the drag ends, and a copy must hold what the user saw: a folded drawer's summary
/// rather than its hidden body, markdown without its markers, and no gutter glyphs.
///
/// Spec: a drag from a folded read call's row to the reply's row below copies the call's header with its stat, then
/// the reply's line without its `**` markers or its `●` mark, through the tracked clipboard write.
#[gpui::test]
fn a_drag_across_rows_copies_what_they_show(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let read = DirectAgentOutput::ToolCallStarted {
        id: "t1".into(),
        kind: ToolKind::Read,
        title: "src/main.rs".into(),
        locations: Vec::new(),
        body: vec![ToolBody::Text {
            text: "fn main() {}\n".into(),
        }],
    };
    let done = DirectAgentOutput::ToolCallFinished {
        id: "t1".into(),
        outcome: ToolOutcome::Completed,
        body: None,
    };
    let reply = DirectAgentOutput::AssistantTextDelta {
        text: "It **works**".into(),
    };
    h.attach(snapshot(vec![read, done, reply], None, Vec::new()));
    let rows = h.rows();
    assert_eq!(
        rows.len(),
        2,
        "the premise: the read is folded to one row: {rows:?}"
    );
    let writes = h.cx.update(|_, cx| crate::components::clipboard_writes(cx));
    let from = test_support::center(h.cx, "direct-agent-select-0");
    let to = test_support::center(h.cx, "direct-agent-select-1");
    h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    let stat = rows[0].stat.clone().unwrap_or_default();
    let copied = h.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(
        copied.as_deref(),
        Some(format!("read src/main.rs  {stat}\nIt works").as_str())
    );
    assert_ne!(
        h.cx.update(|_, cx| crate::components::clipboard_writes(cx)),
        writes,
        "the copy went through the tracked write"
    );
}

impl Harness<'_> {
    /// The window bounds of the transcript row drawn with exactly `text`, in a fresh frame.
    fn row_bounds(&mut self, text: &str) -> gpui::Bounds<gpui::Pixels> {
        test_support::frame(self.cx)
            .into_iter()
            .find(|node| node.label.as_deref() == Some(text))
            .unwrap_or_else(|| panic!("no row reads {text:?}"))
            .bounds
    }

    /// Press the platform's copy key for transcript rows: Cmd+C on a Mac, which GPUI Kit's window root binds to its Copy
    /// wherever focus is, so it reaches the view as Kit's Copy, and Ctrl+Shift+C elsewhere, which the view's key
    /// listener reads.
    fn copy_key(&mut self) {
        keys(
            self.cx,
            if cfg!(target_os = "macos") {
                "cmd-c"
            } else {
                "ctrl-shift-c"
            },
        );
    }
}

/// Why: R-9AFFA and R-NZ6AQ: a selection is a range of row indices, so when rows above it change (a drawer folds as its
/// call finishes) the same indices name other rows, and a copy would hold text the user never selected. The selection
/// must go instead.
///
/// Spec: with a running read call (open, its body shown) above a two-line reply, a drag across the reply's rows copies
/// them, and the copy key copies them again; once the call finishes and folds, the copy key writes nothing.
#[gpui::test]
fn a_selection_goes_when_the_rows_above_it_change(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let read = DirectAgentOutput::ToolCallStarted {
        id: "t1".into(),
        kind: ToolKind::Read,
        title: "src/main.rs".into(),
        locations: Vec::new(),
        body: vec![ToolBody::Text {
            text: "fn main() {}\nfn two() {}\n".into(),
        }],
    };
    let reply = DirectAgentOutput::AssistantTextDelta {
        text: "one\ntwo".into(),
    };
    h.attach(snapshot(vec![read, reply], None, Vec::new()));
    h.choose();
    let rows = h.rows().len();
    assert!(rows > 3, "the premise: the running read is open");
    let count = |h: &mut Harness<'_>| h.cx.update(|_, cx| crate::components::clipboard_writes(cx));
    let from = h.row_bounds("one").center();
    let to = h.row_bounds("two").center();
    let before = count(&mut h);
    h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    let dragged = count(&mut h);
    assert_ne!(dragged, before, "the premise: the drag copied");
    h.copy_key();
    let copied = count(&mut h);
    assert_ne!(
        copied, dragged,
        "the premise: the copy key copies the selection"
    );
    h.send(DirectAgentOutput::ToolCallFinished {
        id: "t1".into(),
        outcome: ToolOutcome::Completed,
        body: None,
    });
    assert!(h.rows().len() < rows, "the premise: the read folded");
    h.copy_key();
    assert_eq!(
        count(&mut h),
        copied,
        "the selection went with the rows above it"
    );
}

impl Harness<'_> {
    /// Drag across the transcript rows drawn as `from` and `to`, which selects them (and copies them on release).
    fn drag_rows(&mut self, from: &str, to: &str) {
        let (from, to) = (self.row_bounds(from).center(), self.row_bounds(to).center());
        self.cx
            .simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        self.cx
            .simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
        self.cx
            .simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        settle(self.cx);
    }

    /// The Mac Edit menu's Copy, as the menu sends it to whatever holds focus: the terminal's copy action
    /// ([`crate::components::EditCommand`]). Answers whether GPUI would enable the menu item, read before the action is
    /// sent: whether something on the focused path handles the action (R-C65ZF). It says nothing about what the
    /// action then did; the caller checks the clipboard for that.
    fn edit_menu_copy(&mut self) -> bool {
        let enabled = self.cx.update(|window, cx| {
            window.is_action_available(&crate::actions::CopyTerminalSelection, cx)
        });
        self.cx
            .dispatch_action(crate::actions::CopyTerminalSelection);
        settle(self.cx);
        enabled
    }

    /// The clipboard's text, if it holds any.
    fn clipboard_text(&mut self) -> Option<String> {
        self.cx.read_from_clipboard().and_then(|item| item.text())
    }
}

/// Why: R-C65ZF, R-BKMZE, R-KJ5VF. On a Mac the Edit menu's Copy sends the terminal's copy action, and GPUI enables a
/// menu item only while something on the focused path handles its action. The editor's field turns that action into
/// its own Copy, which copies selected rows, but focus also rests on the transcript's stop (a keyboard user who tabbed
/// there to scroll), and there nothing handled it: the menu item stayed disabled over selected rows. It must copy them
/// from there as the copy key does from the editor.
///
/// Spec: with a two-line reply on a live surface, a drag across both rows selects them; with the clipboard then
/// holding other text and focus moved to the transcript's stop by Shift+Tab, the Edit menu's Copy is enabled and copies
/// the two rows.
#[gpui::test]
fn the_edit_menus_copy_copies_selected_rows_from_the_transcripts_stop(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![DirectAgentOutput::AssistantTextDelta {
            text: "one\ntwo".into(),
        }],
        None,
        Vec::new(),
    ));
    h.choose();
    h.drag_rows("one", "two");
    assert_eq!(
        h.clipboard_text().as_deref(),
        Some("one\ntwo"),
        "the premise: the drag selected and copied both rows"
    );
    h.cx.write_to_clipboard(ClipboardItem::new_string("other".into()));
    if test_support::focused_id(h.cx).as_deref() != Some(super::view::TRANSCRIPT_STOP_ID) {
        keys(h.cx, "shift-tab");
    }
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(super::view::TRANSCRIPT_STOP_ID),
        "the premise: the transcript's stop has focus"
    );
    assert!(h.edit_menu_copy(), "the Edit menu's Copy is enabled");
    assert_eq!(
        h.clipboard_text().as_deref(),
        Some("one\ntwo"),
        "and copies the selected rows"
    );
}

/// Why: R-NZ6AQ, R-Z6HX9 (copying copies what the surface shows). A copy goes to the editor's own selection first, but
/// Kit keeps a selection through blur and the editor's state outlives its drawing, so text selected in the draft
/// before a run ended, its editor no longer on screen, still came first and kept the Edit menu's Copy from copying
/// the rows the user selected after. Only an editor that is drawn and holds focus may claim a copy.
///
/// Spec: with a two-line reply and the draft `keep me` selected in the editor, the agent exits, which hides the editor
/// with its selection still in it and puts focus on the transcript's stop. A drag across both rows selects them; with
/// the clipboard then holding other text, the Edit menu's Copy is enabled and copies the two rows.
#[gpui::test]
fn a_selection_left_in_a_hidden_editor_does_not_block_copying_the_rows(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![DirectAgentOutput::AssistantTextDelta {
            text: "one\ntwo".into(),
        }],
        None,
        Vec::new(),
    ));
    h.choose();
    h.type_in("keep me");
    let editor = h.read(|view, _| view.composer_state()).unwrap();
    test_support::select_all_text(h.cx);
    h.send(DirectAgentOutput::Exited {
        code: Some(0),
        signal: None,
    });
    h.present();
    assert!(
        h.read(|view, _| view.closed().is_some()),
        "the premise: the run ended"
    );
    assert!(!h.has_element(COMPOSER_ID), "the premise: no editor drawn");
    assert!(
        !h.read(|_, cx| editor.selection_empty(cx)),
        "the premise: the hidden editor kept its selection"
    );
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(super::view::TRANSCRIPT_STOP_ID),
        "the premise: the transcript's stop has focus"
    );
    h.drag_rows("one", "two");
    h.cx.write_to_clipboard(ClipboardItem::new_string("other".into()));
    assert!(h.edit_menu_copy(), "the Edit menu's Copy is enabled");
    assert_eq!(
        h.clipboard_text().as_deref(),
        Some("one\ntwo"),
        "and copies the rows, not the hidden draft"
    );
}

/// Why: R-NZ6AQ. The editor's selection comes first only while the editor holds focus, not merely while it is drawn:
/// Kit keeps a selection through blur, so draft text selected before the user tabbed to the transcript's stop would
/// otherwise keep the Edit menu's Copy from copying the rows they selected there.
///
/// Spec: with a two-line reply on a live surface and the draft `keep me` selected in the editor, a drag across both
/// rows selects them. With focus then moved to the transcript's stop by Shift+Tab, the editor still drawn and its
/// selection kept, and the clipboard holding other text, the Edit menu's Copy copies the two rows.
#[gpui::test]
fn a_selection_left_in_an_unfocused_editor_does_not_block_copying_the_rows(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![DirectAgentOutput::AssistantTextDelta {
            text: "one\ntwo".into(),
        }],
        None,
        Vec::new(),
    ));
    h.choose();
    h.type_in("keep me");
    let editor = h.read(|view, _| view.composer_state()).unwrap();
    test_support::select_all_text(h.cx);
    h.drag_rows("one", "two");
    // A press on the rows hands focus on through the surface's handle, which lands in the live editor.
    if test_support::focused_id(h.cx).as_deref() != Some(super::view::TRANSCRIPT_STOP_ID) {
        keys(h.cx, "shift-tab");
    }
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(super::view::TRANSCRIPT_STOP_ID),
        "the premise: the transcript's stop has focus"
    );
    assert!(
        h.has_element(COMPOSER_ID),
        "the premise: the editor is drawn"
    );
    assert!(
        !h.read(|_, cx| editor.selection_empty(cx)),
        "the premise: the unfocused editor kept its selection"
    );
    h.cx.write_to_clipboard(ClipboardItem::new_string("other".into()));
    assert!(h.edit_menu_copy(), "the Edit menu's Copy is enabled");
    assert_eq!(
        h.clipboard_text().as_deref(),
        Some("one\ntwo"),
        "and copies the rows, not the unfocused draft"
    );
}

// ---- Kept draft through a remount ----------------------------------------------------------------------------------

impl Harness<'_> {
    /// Replace the view with a new one for the same session, as the session view does when it mounts the session again
    /// (another session was shown in between, say). The old view is dropped; the new one opens its own stream.
    fn remount(&mut self) {
        let (pane, session, slot) = (self.pane.clone(), self.session.clone(), self.opened.clone());
        let view = self.cx.update(|_, cx| {
            let metrics = CellMetrics::measure(text_size::current(cx), cx).unwrap();
            let target = DirectAgentTarget {
                session: "s1".into(),
                lease: AttachmentLease::new(),
            };
            let view =
                cx.new(|cx| DirectAgentView::new(&session, target, metrics, opener(slot), cx));
            pane.update(cx, |pane, cx| {
                pane.view = view.clone();
                cx.notify();
            });
            view
        });
        self.view = view;
        test_support::redraw(self.cx);
    }
}

/// Why: a draft is the user's unsent words, and switching to another session and back makes the session view build the
/// surface again; a draft that lived only in the old view's editor would be lost there. The draft is kept for the UI
/// session, and the new view's editor must open on it.
///
/// Spec: with `half a thought` typed into the live view's editor, a new view for the same session, mounted in its
/// place, opens with `half a thought` in its editor.
#[gpui::test]
fn a_remounted_view_opens_on_the_kept_draft(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.cx.simulate_input("half a thought");
    settle(h.cx);
    h.remount();
    assert_eq!(
        h.opened.count.get(),
        2,
        "the premise: the new view opened its own stream"
    );
    assert_eq!(
        h.read(|view, cx| view.draft(cx)),
        Some("half a thought".into())
    );
}

// ---- Answer keys and an input method -------------------------------------------------------------------------------

/// Why: an input method turns several keys into one character, and while it composes the keys are its, not the user's
/// answer: Alt with a digit answers whatever the editor holds, so without the composition check a key meant for the
/// input method could approve a command (R-N40W8's single-key answers act only with an empty editor and no marked
/// text).
///
/// Spec: past the guard, with an input method composing `日` in the editor, Alt+2 answers nothing; once the composition
/// commits, Alt+2 answers with the second option and the committed text stays in the editor.
#[gpui::test]
fn answer_keys_wait_while_an_input_method_composes(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        Vec::new(),
        turn_one(),
        vec![three_way_ask("r1", None)],
    ));
    h.choose();
    advance(h.cx, ASK_GUARD);
    let editor = h
        .read(|view, _| view.composer_state())
        .expect("the premise: the first draw made the editor");
    h.cx.update(|window, cx| editor.compose_for_test(Some("日"), window, cx));
    settle(h.cx);
    assert!(
        h.cx.update(|window, cx| editor.is_composing(window, cx)),
        "the premise: the input method is composing"
    );
    keys(h.cx, "alt-2");
    assert!(h.sent().is_empty(), "a composing editor answers nothing");
    h.cx.update(|window, cx| editor.compose_for_test(None, window, cx));
    settle(h.cx);
    keys(h.cx, "alt-2");
    assert_eq!(h.sent(), [answered("r1", "o-always")]);
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("日".into()));
}

// ---- Links ---------------------------------------------------------------------------------------------------------

/// A downloadable file as the host describes it: `path` resolved, 4.8 KB, openable.
fn ready_file(path: &str) -> farhelm_helm_client::FileStat {
    farhelm_helm_client::FileStat {
        host: "build-box".into(),
        can_open: Some(true),
        info: farhelm_proto::DownloadFileInfo {
            path: path.into(),
            size: Some(4_800),
            status: farhelm_proto::DownloadFileStatus::Ready,
        },
    }
}

/// The file disclosure's element id (`terminal::files`), which the transcript's file paths share with a terminal's.
const FILE_DISCLOSURE: &str = "terminal-file-disclosure";

impl Harness<'_> {
    /// A point on link `link` (in its row's order) of transcript row `row`, as last drawn; panics if there is none.
    fn link_point(&mut self, row: usize, link: usize) -> gpui::Point<gpui::Pixels> {
        self.read(|view, _| view.links.link_point(row, link))
            .unwrap_or_else(|| panic!("row {row} has no link {link}"))
    }

    /// Rest the pointer at `at` and draw what that changed, the file check's request included.
    fn rest_on(&mut self, at: gpui::Point<gpui::Pixels>) {
        self.cx.simulate_mouse_move(at, None, Modifiers::none());
        settle(self.cx);
        test_support::redraw(self.cx);
    }

    /// A plain primary click at `at`, and what it did.
    fn click_at(&mut self, at: gpui::Point<gpui::Pixels>) {
        self.cx
            .simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        self.cx
            .simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        settle(self.cx);
        test_support::redraw(self.cx);
    }

    /// Whether the pointer is drawn as a pointing hand over row `row`'s link (the test platform does not report the
    /// cursor it was asked for, so this asks what the row's render asks).
    fn points_at(&mut self, row: usize) -> bool {
        self.read(|view, cx| view.links.points_at(row, cx))
    }

    /// The one file check that went out since the last call, as its path and the answer the test gives it.
    fn file_check(
        &mut self,
    ) -> (
        String,
        farhelm_helm_client::fake::transfers::FakeAnswer<farhelm_helm_client::FileStat>,
    ) {
        let mut checks: Vec<_> = self
            .transfers
            .take()
            .into_iter()
            .filter_map(|transfer| match transfer {
                FakeTransfer::Stat {
                    session,
                    path,
                    answer,
                } => {
                    assert_eq!(
                        session, "s1",
                        "a check asks about the transcript's own session"
                    );
                    Some((path, answer))
                }
                _ => None,
            })
            .collect();
        assert_eq!(checks.len(), 1, "one check went out");
        checks.remove(0)
    }
}

/// A reply naming a web address and a file path, as an agent writes them in prose.
fn reply_with_links() -> DirectAgentOutput {
    DirectAgentOutput::AssistantTextDelta {
        text: "See https://example.com/docs and notes/plan.md for details".into(),
    }
}

/// Why: R-Z6HX9 makes the transcript's web links clickable, and a printed address is what it opens (R-2VP7A), so the
/// click is the whole gesture: no destination display stands between the user and the page, and the Terminal settings'
/// link-click choice, which decides between Farhelm and a terminal program, has no program to defer to here.
///
/// Spec: a reply's printed `https://example.com/docs` shows the pointing hand under a resting pointer, and a click on
/// it opens exactly that address through the platform opener; a drag that starts on it opens nothing.
#[gpui::test]
fn a_printed_web_address_opens_on_click(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![reply_with_links()], None, Vec::new()));
    let on = h.link_point(0, 0);
    h.rest_on(on);
    assert!(
        h.points_at(0),
        "the hovered address shows the pointing hand"
    );
    assert!(
        !test_support::drawn(h.cx, FILE_DISCLOSURE),
        "a printed address has no display"
    );
    // Along the row, past the drag threshold, so the drag stays over the address's own row.
    let along = on + gpui::point(px(40.), px(0.));
    h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(along, Some(MouseButton::Left), Modifiers::none());
    h.cx.simulate_mouse_up(along, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.cx.opened_url(), None, "a drag opens nothing");
    h.click_at(on);
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some("https://example.com/docs")
    );
}

/// Why: a printed path is only text an agent wrote; only the session's host can say what it names, and a click
/// transfers whatever it names, so the user must see the resolved file before a click can act
/// (`CONTRACT/file-links.md`, R-F53V8). The transcript must give a path exactly the terminal's disclosure, not a lesser
/// one of its own.
///
/// Spec: resting on the reply's `notes/plan.md` asks the host about that path for session `s1` and shows nothing while
/// the check is pending: no display, no pointing hand. Once the host answers with a downloadable file, the file
/// display is drawn and the pointer is a pointing hand.
#[gpui::test]
fn a_hovered_path_shows_the_file_display_once_the_host_vouches_for_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![reply_with_links()], None, Vec::new()));
    let on = h.link_point(0, 1);
    h.rest_on(on);
    let (path, answer) = h.file_check();
    assert_eq!(path, "notes/plan.md");
    assert!(
        !test_support::drawn(h.cx, FILE_DISCLOSURE),
        "silent while checking"
    );
    assert!(!h.points_at(0), "no pointing hand while checking");
    answer.answer(Ok(ready_file("/work/notes/plan.md")));
    settle(h.cx);
    test_support::redraw(h.cx);
    assert!(
        test_support::drawn(h.cx, FILE_DISCLOSURE),
        "the ready file is disclosed"
    );
    assert!(h.points_at(0));
}

/// Why: the click is where a file leaves the host, so it must go through the terminal's file links, whose judgement of
/// the painted display and whose save path are the ones `CONTRACT/file-links.md` specifies; a second engine here would
/// be a second set of rules to keep in step.
///
/// Spec: with the reply's `notes/plan.md` checked as a downloadable file and its display drawn, a plain click asks the
/// host to save `/work/notes/plan.md` (the resolved path the display showed) for session `s1`, without opening it.
#[gpui::test]
fn a_click_on_a_checked_path_saves_the_disclosed_file(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![reply_with_links()], None, Vec::new()));
    let on = h.link_point(0, 1);
    h.rest_on(on);
    let (_, answer) = h.file_check();
    answer.answer(Ok(ready_file("/work/notes/plan.md")));
    settle(h.cx);
    test_support::redraw(h.cx);
    assert!(
        test_support::drawn(h.cx, FILE_DISCLOSURE),
        "the premise: the display is drawn"
    );
    h.click_at(on);
    let saves: Vec<_> = h
        .transfers
        .take()
        .into_iter()
        .filter_map(|transfer| match transfer {
            FakeTransfer::Download {
                session,
                path,
                open,
                ..
            } => Some((session, path, open)),
            _ => None,
        })
        .collect();
    assert_eq!(
        saves,
        [("s1".to_owned(), "/work/notes/plan.md".to_owned(), false)]
    );
}

/// Why: an agent's reply is where the reported over-limit path was printed, and the transcript must treat it as a
/// terminal does (`CONTRACT/file-links.md`, R-F53V8): it says why the file cannot come back instead of staying silent
/// like a broken link, and nothing about it invites a click that could not transfer anything. A refusal here would tell
/// the user to hover again for a file no hover can make downloadable.
///
/// The clipped half matters because a clipped display is where a downloadable file's click is refused (R-FAJVX), and
/// the transcript has its own press gate in front of the shared one; with the display in full view a click falls
/// through to a check that does nothing anyway, so only a clipped display shows that neither gate lets the over-limit
/// file through to a refusal.
///
/// Spec: with the reply's `notes/plan.md` answered by the host as a file over the download limit, the file display is
/// drawn, the path shows no pointing hand, and a plain click, Shift alone, the opening modifier and the copy chord, on
/// a Mac, each ask the host for no save and no copy and show no refusal, first with the display in full view and then
/// with it drawn again and pushed past the window's edge before each click.
#[gpui::test]
fn a_path_over_the_download_limit_is_disclosed_and_its_clicks_do_nothing(cx: &mut TestAppContext) {
    /// Require that the click just made asked the host for no save or copy and drew no refusal.
    fn assert_nothing_acted(h: &mut Harness<'_>, case: &str) {
        let acted: Vec<_> = h
            .transfers
            .take()
            .into_iter()
            .filter(|transfer| {
                matches!(
                    transfer,
                    FakeTransfer::Download { .. } | FakeTransfer::DownloadBytes { .. }
                )
            })
            .collect();
        assert!(acted.is_empty(), "{case}: {acted:?}");
        assert!(
            h.cx.debug_bounds(super::links::REFUSAL_ID).is_none(),
            "{case}: no refusal"
        );
    }

    let mut h = harness(cx);
    h.on(farhelm_input_mapping::Platform::Mac);
    h.attach(snapshot(vec![reply_with_links()], None, Vec::new()));
    let on = h.link_point(0, 1);
    h.rest_on(on);
    let (_, answer) = h.file_check();
    let mut stat = ready_file("/work/notes/plan.md");
    stat.info.size = Some(250_000_000);
    stat.info.status = farhelm_proto::DownloadFileStatus::TooLarge;
    answer.answer(Ok(stat));
    settle(h.cx);
    test_support::redraw(h.cx);
    assert!(
        test_support::drawn(h.cx, FILE_DISCLOSURE),
        "the file over the limit is disclosed"
    );
    assert!(!h.points_at(0), "with no pointing hand");
    let none = Modifiers::none();
    let chords = [
        none,
        Modifiers {
            shift: true,
            ..none
        },
        Modifiers {
            platform: true,
            ..none
        },
        Modifiers {
            platform: true,
            shift: true,
            ..none
        },
    ];
    for modifiers in chords {
        h.click_with(on, modifiers);
        assert_nothing_acted(&mut h, &format!("in view, {modifiers:?}"));
    }

    let view = h.view.clone();
    for modifiers in chords {
        // A press closes the display, so each click needs it drawn again before it is pushed out of view; no frame
        // may come between the push and the click, or the display would be repainted in full view.
        test_support::show_next_frame(h.cx);
        assert!(
            test_support::drawn(h.cx, FILE_DISCLOSURE),
            "the premise: the display is drawn again, {modifiers:?}"
        );
        h.cx.update(|_, cx| view.read(cx).links.push_display_off_screen());
        assert_eq!(
            h.hover_visibility(),
            Err(crate::terminal::disclosure::Hidden::NotVisible),
            "the premise: the press sees the display clipped, {modifiers:?}"
        );
        h.click_with(on, modifiers);
        assert_nothing_acted(&mut h, &format!("clipped, {modifiers:?}"));
    }
}

/// Why: escaping is what keeps a hidden character from changing what text means (R-07RYQ), and a link that ran into
/// or out of an escape would act on text the user cannot read as drawn: an address cut short at a `<U+202E>` reads as
/// running on past it. Such text stays escaped and plain; only an address the host wrote with nothing hidden in or
/// beside it is a link.
///
/// Spec: in a reply with `https://evil.example/` followed directly by U+202E and then `https://ok.example/`, the row is
/// named with the visible `<U+202E>` spelling, it has exactly one link, and that link opens `https://ok.example/`.
#[gpui::test]
fn a_link_inside_escaped_text_stays_escaped_and_plain(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![DirectAgentOutput::AssistantTextDelta {
            text: "bad https://evil.example/\u{202e}gro and good https://ok.example/".into(),
        }],
        None,
        Vec::new(),
    ));
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label
                == "bad https://evil.example/<U+202E>gro and good https://ok.example/"),
        "{labels:?}"
    );
    assert!(
        h.read(|view, _| view.links.link_point(0, 1)).is_none(),
        "the escaped address is not a link"
    );
    let on = h.link_point(0, 0);
    h.rest_on(on);
    h.click_at(on);
    assert_eq!(h.cx.opened_url().as_deref(), Some("https://ok.example/"));
}

/// **Why** A heading can draw its bold and plain spans identically. Treating the first span as a complete address
/// can open a different host from the one the user sees.
///
/// **Spec** Clicking the start of the address opens the whole hostname. A path split between bold and code is
/// checked and disclosed whole, without its line number. Invalid ports and scheme-bearing tokens leave no clickable
/// fragments. A literal `<U+` split by markup still counts as an escape. Both edges of a path must be clear of escapes.
#[gpui::test]
fn markdown_styles_do_not_cut_web_addresses_or_paths_short(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![DirectAgentOutput::AssistantTextDelta {
            text: "# **https://one.example**.two.example/docs\n\
                   **https://one.example**:bad/docs file:**/tmp/no** //`no.txt`\n\
                   é \u{202e} **notes/plan**`.md`:12:3.\n\
                   **https://one.example/<**U+202E> \u{202e}`bad.txt` **/tmp/no**\u{202e}"
                .into(),
        }],
        None,
        Vec::new(),
    ));
    let url = "https://one.example.two.example/docs";
    let (_, labels) = h.painted();
    for row in [
        url,
        "https://one.example:bad/docs file:/tmp/no //no.txt",
        "é <U+202E> notes/plan.md:12:3.",
        "https://one.example/<U+003C>U+202E> <U+202E>bad.txt /tmp/no<U+202E>",
    ] {
        assert!(labels.iter().any(|label| label == row), "{labels:?}");
    }
    for row in [1, 3] {
        assert!(
            h.read(|view, _| view.links.link_point(row, 0)).is_none(),
            "row {row} must be inert"
        );
    }
    let on = h.link_point(0, 0);
    h.rest_on(on);
    h.click_at(on);
    assert_eq!(h.cx.opened_url().as_deref(), Some(url));
    let on = h.link_point(2, 0);
    h.rest_on(on);
    let (path, answer) = h.file_check();
    assert_eq!(path, "notes/plan.md");
    answer.answer(Ok(ready_file("/work/notes/plan.md")));
    settle(h.cx);
    test_support::redraw(h.cx);
    assert!(
        test_support::drawn(h.cx, FILE_DISCLOSURE),
        "the whole path is disclosed"
    );
}

// ---- Following, trimming, paging and the keyboard's scroll stop ----------------------------------------------------

/// A reply of `lines` numbered lines, long enough to overflow the pane. Its last line has no line break, so a further
/// delta grows that row rather than starting one.
fn long_reply(lines: usize) -> DirectAgentOutput {
    DirectAgentOutput::AssistantTextDelta {
        text: (1..=lines)
            .map(|line| format!("line {line}"))
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

impl Harness<'_> {
    /// The transcript's scroll offset and extent, read after a fresh frame laid it out.
    fn scroll(&mut self) -> (gpui::Pixels, gpui::Pixels) {
        test_support::redraw(self.cx);
        self.read(|view, _| (view.scroll_offset(), view.scroll_max()))
    }
}

/// Why: a reply streams into its last row, which grows by wrapping without adding a row; the reader following the
/// newest output must still see that row's end, or the reply would slide below the view while it is being written.
///
/// Spec: with a 100-line reply followed at the bottom, a delta that adds 4000 characters to its last line grows the
/// scroll extent without adding a row, and the transcript is still at its bottom after the next frame.
#[gpui::test]
fn a_row_growing_at_the_bottom_stays_in_view(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
    let (offset, max) = h.scroll();
    assert!(max > px(0.), "the premise: the transcript overflows");
    assert_eq!(offset, -max, "the premise: it follows the bottom");
    let rows = h.rows().len();
    h.send(DirectAgentOutput::AssistantTextDelta {
        text: "word ".repeat(800),
    });
    assert_eq!(h.rows().len(), rows, "the premise: no row was added");
    let (offset, grown) = h.scroll();
    assert!(grown > max, "the premise: the last row grew by wrapping");
    assert_eq!(offset, -grown, "still at the bottom");
}

/// Why: R-Q76YA: a reader who scrolled up to read is never pulled down by new output, and is told how much arrived
/// instead; the pill takes them back. Shift+PageUp from the editor is how a keyboard user scrolls up while typing
/// (R-W4PPP), as in a terminal's scrollback, and must not type into the editor.
///
/// Spec: with a 100-line reply at the bottom and the editor focused, Shift+PageUp scrolls the transcript up and types
/// nothing; a notice of three lines then leaves the scroll offset where it was and shows `↓ 3 new lines`; pressing the
/// pill brings the transcript to its bottom and the pill goes.
#[gpui::test]
fn a_reader_scrolled_up_stays_put_and_the_pill_counts_what_arrived(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
    h.choose();
    let (bottom, _) = h.scroll();
    keys(h.cx, "shift-pageup");
    let (up, _) = h.scroll();
    assert!(
        up > bottom,
        "Shift+PageUp scrolled up: {up:?} from {bottom:?}"
    );
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    h.send(DirectAgentOutput::Notice {
        kind: farhelm_proto::direct_agent::NoticeKind::Info,
        text: "one\ntwo\nthree".into(),
    });
    let (still, _) = h.scroll();
    assert_eq!(
        still, up,
        "new output does not move a reader who scrolled up"
    );
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == "↓ 3 new lines"),
        "{labels:?}"
    );
    click(h.cx, super::view::NEW_LINES_ID);
    let (offset, max) = h.scroll();
    assert_eq!(offset, -max, "the pill went to the bottom");
    assert!(!test_support::drawn(h.cx, super::view::NEW_LINES_ID));
}

/// Why: R-Q76YA: following is the user's to stop, however small their scroll. A reader nudging the transcript up by a
/// pixel or two (a slow trackpad start) is leaving the bottom, and snapping them back while they were still within the
/// rounding slack would make a gentle scroll impossible to begin.
///
/// Spec: with a 100-line reply followed at the bottom, a one-pixel wheel scroll up over the transcript stops following:
/// a three-line notice then leaves the offset one pixel above where the bottom was and shows `↓ 3 new lines`.
#[gpui::test]
fn a_one_pixel_scroll_up_stops_following(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
    let (bottom, max) = h.scroll();
    assert_eq!(bottom, -max, "the premise: it follows the bottom");
    let over = test_support::center(h.cx, super::view::TRANSCRIPT_ID);
    h.cx.simulate_event(gpui::ScrollEvent {
        position: over,
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(1.))),
        modifiers: Modifiers::none(),
        ..Default::default()
    });
    settle(h.cx);
    h.send(DirectAgentOutput::Notice {
        kind: farhelm_proto::direct_agent::NoticeKind::Info,
        text: "one\ntwo\nthree".into(),
    });
    let (offset, _) = h.scroll();
    assert_eq!(offset, bottom + px(1.), "not pulled back down");
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == "↓ 3 new lines"),
        "{labels:?}"
    );
}

/// A thought of a little over 300 KiB that folds to the one row `thinking: t<n>`, so a few of them bring the model to
/// its byte bound with few rows.
fn heavy_thought(n: usize) -> DirectAgentOutput {
    DirectAgentOutput::ThoughtDelta {
        text: format!("t{n}\n{}", "x".repeat(300 * 1024)),
    }
}

/// A ten-line reply whose lines read `a<n> line <k>`, so each row can be found by its text.
fn tagged_reply(n: usize) -> DirectAgentOutput {
    DirectAgentOutput::AssistantTextDelta {
        text: (1..=10)
            .map(|line| format!("a{n} line {line}"))
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// Why: R-Q76YA and R-9AFFA: once a long session reaches the model's bound, a trim drops rows from the top. A reader
/// who scrolled up must keep the text they are reading where it is, and the pill must count what arrived, not the
/// change in total rows, which a trim can make zero or negative and so hide new output.
///
/// Spec: six heavy thoughts, each followed by a ten-line reply, sit just under the byte bound. Scrolled up a page, a
/// seventh thought crosses it, and the oldest items are dropped with the "Earlier transcript not shown" marker; the row
/// `a4 line 5` is still where it was, give or take a pixel, and the pill reads `↓ 1 new line`, the new thought's row.
#[gpui::test]
fn a_trim_keeps_a_scrolled_up_readers_rows_and_counts_only_new_ones(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let transcript = (0..6)
        .flat_map(|n| [heavy_thought(n), tagged_reply(n)])
        .collect::<Vec<_>>();
    h.attach(snapshot(transcript, None, Vec::new()));
    h.choose();
    assert!(
        !h.read(|view, _| view.transcript().earlier_omitted()),
        "the premise: nothing trimmed yet"
    );
    keys(h.cx, "shift-pageup");
    let (up, max) = h.scroll();
    assert!(up > -max, "the premise: scrolled up");
    let before = h.row_bounds("a4 line 5").top();
    h.send(heavy_thought(6));
    assert!(
        h.read(|view, _| view.transcript().earlier_omitted()),
        "the premise: the seventh thought trimmed the model"
    );
    assert_eq!(
        h.read(|view, _| view.transcript().trimmed_rows()),
        12,
        "the premise: the first thought, its reply and the second thought went"
    );
    let after = h.row_bounds("a4 line 5").top();
    assert!(
        (after - before).abs() <= px(1.),
        "the reader's row stayed put: {before:?} then {after:?}"
    );
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == "↓ 1 new line"),
        "{labels:?}"
    );
}

/// A read call `id` whose body is five numbered lines, running: its drawer is open while it runs and folds by default
/// once it finishes, so its finish takes five rows away. Its title holds no path, so a click on its head is a fold,
/// never a link's.
fn running_read(id: &str) -> DirectAgentOutput {
    DirectAgentOutput::ToolCallStarted {
        id: id.into(),
        kind: ToolKind::Read,
        title: "the plan".into(),
        locations: Vec::new(),
        body: vec![ToolBody::Text {
            text: "1\n2\n3\n4\n5".into(),
        }],
    }
}

/// The read call `id` finishing as completed, its body unchanged.
fn read_finished(id: &str) -> DirectAgentOutput {
    DirectAgentOutput::ToolCallFinished {
        id: id.into(),
        outcome: ToolOutcome::Completed,
        body: None,
    }
}

/// A notice of three lines: three new rows.
fn three_line_notice() -> DirectAgentOutput {
    DirectAgentOutput::Notice {
        kind: farhelm_proto::direct_agent::NoticeKind::Info,
        text: "one\ntwo\nthree".into(),
    }
}

/// A wheel turn of `dy` pixels at `over` (positive scrolls up).
fn wheel_at(over: gpui::Point<gpui::Pixels>, dy: f32) -> gpui::ScrollEvent {
    gpui::ScrollEvent {
        position: over,
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(dy))),
        modifiers: Modifiers::none(),
        ..Default::default()
    }
}

impl Harness<'_> {
    /// A wheel turn of `dy` pixels over the transcript (positive scrolls up), with its handlers run; the frame it
    /// causes may already be drawn.
    fn wheel(&mut self, dy: f32) {
        let over = test_support::center(self.cx, super::view::TRANSCRIPT_ID);
        self.cx.simulate_event(wheel_at(over, dy));
    }

    /// The new-lines pill's words, if a fresh frame draws it.
    fn pill(&mut self) -> Option<String> {
        let (_, labels) = self.painted();
        labels.into_iter().find(|label| label.starts_with("↓ "))
    }
}

/// Why: R-Q76YA: GPUI's wheel handler adds a wheel turn to the offset without clamping it, so an upward nudge over a
/// transcript too short to scroll leaves a positive offset until the next layout clamps it, though nothing moved. Every
/// new session starts that short. Read unclamped, the nudge looked like the user scrolling up, and the session's first
/// long reply then stayed at the top behind a pill.
///
/// Spec: with a one-line transcript that does not scroll, a 3 px upward wheel turn and a 100-line reply landing in the
/// same frame leave the transcript at its bottom with no pill. (In separate frames, the frame between them finds the
/// clamped offset exactly at the bottom, which resumes following by itself; the same frame is where the clamp alone
/// decides.)
#[gpui::test]
fn an_upward_wheel_over_a_short_transcript_keeps_following(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(1)], None, Vec::new()));
    let (offset, max) = h.scroll();
    assert_eq!(
        (offset, max),
        (px(0.), px(0.)),
        "the premise: nothing to scroll"
    );
    let over = test_support::center(h.cx, super::view::TRANSCRIPT_ID);
    let view = h.view.clone();
    let raw = h.cx.update(|window, cx| {
        window.dispatch_event(gpui::PlatformInput::Scroll(wheel_at(over, 3.)), cx);
        let raw = view.read(cx).scroll_offset();
        view.update(cx, |view, cx| view.deliver_now(long_reply(100), cx));
        raw
    });
    assert_eq!(
        raw,
        px(3.),
        "the premise: the wheel left the offset unclamped"
    );
    settle(h.cx);
    let (offset, max) = h.scroll();
    assert!(max > px(0.), "the premise: the reply overflows the pane");
    assert_eq!(offset, -max, "still following the bottom");
    assert_eq!(h.pill(), None);
}

/// Why: R-Q76YA: the pill counts rows that arrived. A drawer the user opens above where they read adds rows that are
/// not new; counted, the pill would announce a diff's lines as new output the moment it opened, and pressing it would
/// jump away from what was just opened.
///
/// Spec: scrolled to the top of a finished read's folded drawer and a 100-line reply, opening the drawer adds its five
/// body rows and draws no pill; a three-line notice after it reads `↓ 3 new lines`.
#[gpui::test]
fn opening_a_drawer_above_a_scrolled_up_reader_is_not_new_output(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![running_read("r1"), read_finished("r1"), long_reply(100)],
        None,
        Vec::new(),
    ));
    h.wheel(100_000.);
    settle(h.cx);
    let (top, _) = h.scroll();
    assert_eq!(top, px(0.), "the premise: scrolled to the top");
    let folded = h.rows().len();
    h.click_drawer(0);
    assert_eq!(h.rows().len(), folded + 5, "the premise: the drawer opened");
    assert_eq!(h.pill(), None, "opening a drawer is no new output");
    h.send(three_line_notice());
    assert_eq!(h.pill().as_deref(), Some("↓ 3 new lines"));
}

/// Why: R-Q76YA: a running read's drawer is open and folds by default when the call finishes, taking its body's rows
/// away while the reader is scrolled up. Counted as a change in total rows, that loss cancelled the output arriving
/// after it, and the pill vanished while new rows sat below the reader.
///
/// Spec: with a 100-line reply and a running read of five body lines, scrolled up a page, the read finishing folds it
/// to its head, and a three-line notice after that reads `↓ 3 new lines`.
#[gpui::test]
fn a_call_folding_as_it_finishes_leaves_the_pill_counting_what_arrives(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![long_reply(100), running_read("r1")],
        None,
        Vec::new(),
    ));
    h.choose();
    keys(h.cx, "shift-pageup");
    let (up, max) = h.scroll();
    assert!(up > -max, "the premise: scrolled up");
    let open = h.rows().len();
    h.send(read_finished("r1"));
    assert_eq!(h.rows().len(), open - 5, "the premise: the read folded");
    h.send(three_line_notice());
    assert_eq!(h.pill().as_deref(), Some("↓ 3 new lines"));
}

/// Why: R-Q76YA: a trim leaves the view's model at three quarters of its bound while the supervisor keeps up to the
/// whole bound, so a reattach's snapshot brings back rows the trim dropped, which the trimmed count already holds.
/// Counted again, a reader scrolled up across a dropped connection (a laptop waking, say) saw the pill jump by rows
/// they had already seen. Across a rebuild the pill keeps its count.
///
/// Spec: the trim test's transcript, scrolled up a page; a seventh heavy thought trims the model and the pill reads
/// `↓ 1 new line`. The stream drops, and the reattach's snapshot holds everything but the first thought (the
/// supervisor's own cut), so it brings back the dropped reply and second thought; the reader is still scrolled up and
/// the pill still reads `↓ 1 new line`.
#[gpui::test]
fn a_reattach_after_a_trim_keeps_the_pill_count(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let transcript = (0..6)
        .flat_map(|n| [heavy_thought(n), tagged_reply(n)])
        .collect::<Vec<_>>();
    h.attach(snapshot(transcript, None, Vec::new()));
    h.choose();
    keys(h.cx, "shift-pageup");
    h.send(heavy_thought(6));
    assert_eq!(
        h.read(|view, _| view.transcript().trimmed_rows()),
        12,
        "the premise: the trim dropped the first thought, its reply and the second thought"
    );
    assert_eq!(h.pill().as_deref(), Some("↓ 1 new line"), "the premise");
    let rows = h.rows().len();
    h.fake().drop_proven_link();
    settle(h.cx);
    let mut kept = (0..6)
        .flat_map(|n| [heavy_thought(n), tagged_reply(n)])
        .skip(1)
        .collect::<Vec<_>>();
    kept.push(heavy_thought(6));
    let DirectAgentOutput::Snapshot(mut cut) = snapshot(kept, None, Vec::new()) else {
        unreachable!("snapshot() makes a snapshot");
    };
    cut.earlier_omitted = true;
    h.attach(DirectAgentOutput::Snapshot(cut));
    assert_eq!(
        h.rows().len(),
        rows + 11,
        "the premise: the snapshot brought back the dropped reply and thought"
    );
    let (offset, max) = h.scroll();
    assert!(offset > -max, "the premise: still scrolled up");
    assert_eq!(h.pill().as_deref(), Some("↓ 1 new line"));
}

/// Why: R-Q76YA: a fold or a resize moves the offset within a frame, as GPUI clamps it to the shorter content, and that
/// is not the user scrolling. Read as one, a call folding at the bottom as it finishes would stop a reader following
/// the newest rows, and the next output would slide in below them. Two rules keep it so, and each covers for the other
/// here: the offset is compared with where the last frame left it after the clamp, and a reader found exactly at the
/// bottom follows again. Only with both gone does this test fail.
///
/// Spec: following the bottom of a 100-line reply and a running read of five body lines, the read finishing folds it,
/// and a three-line notice after that still leaves the transcript at its bottom with no pill.
#[gpui::test]
fn a_fold_at_the_bottom_while_following_keeps_following(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![long_reply(100), running_read("r1")],
        None,
        Vec::new(),
    ));
    let (offset, max) = h.scroll();
    assert_eq!(offset, -max, "the premise: it follows the bottom");
    let open = h.rows().len();
    h.send(read_finished("r1"));
    assert_eq!(h.rows().len(), open - 5, "the premise: the read folded");
    let (_, folded) = h.scroll();
    assert!(
        folded < max,
        "the premise: the fold shortened the transcript"
    );
    h.send(three_line_notice());
    let (offset, max) = h.scroll();
    assert_eq!(offset, -max, "still following the bottom");
    assert_eq!(h.pill(), None);
}

/// Why: R-Q76YA: a reader a few pixels above the bottom is clamped onto it when a fold below shortens the transcript.
/// They then see the newest row, and if following stayed off the next output would slide in below them behind a pill
/// for a scroll they never made. Exactly at the bottom, following resumes, as End or a scroll down there would ask.
///
/// Spec: with a 100-line reply and a running read of five body lines, a 3 px upward wheel turn stops following; the
/// read finishing folds it and clamps the transcript to its bottom; a three-line notice after that is followed to the
/// bottom with no pill.
#[gpui::test]
fn a_clamp_to_the_exact_bottom_resumes_following(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![long_reply(100), running_read("r1")],
        None,
        Vec::new(),
    ));
    let (bottom, _) = h.scroll();
    h.wheel(3.);
    settle(h.cx);
    let (offset, _) = h.scroll();
    assert_eq!(offset, bottom + px(3.), "the premise: scrolled up 3 px");
    h.send(read_finished("r1"));
    let (offset, max) = h.scroll();
    assert_eq!(
        offset, -max,
        "the premise: the fold clamped it to the bottom"
    );
    h.send(three_line_notice());
    let (offset, max) = h.scroll();
    assert_eq!(offset, -max, "following again");
    assert_eq!(h.pill(), None);
}

impl Harness<'_> {
    /// Make the pane `height` tall and draw a frame at that size.
    fn resize(&mut self, height: f32) {
        let pane = self.pane.clone();
        self.cx.update(|_, cx| {
            pane.update(cx, |pane, cx| {
                pane.height = px(height);
                cx.notify();
            });
        });
        settle(self.cx);
    }

    /// Draw the view, or stop drawing it while it stays alive (a shell tab in front of it), and settle.
    fn show(&mut self, shown: bool) {
        let pane = self.pane.clone();
        self.cx.update(|_, cx| {
            pane.update(cx, |pane, cx| {
                pane.shown = shown;
                cx.notify();
            });
        });
        settle(self.cx);
    }
}

/// Why: R-Q76YA names a resize among the clamps that put a reader onto the bottom. A pane made taller (a window
/// enlarged, a bar above it closing) shortens how far the transcript can scroll and clamps a reader who was just above
/// the bottom onto it; they then see the newest row, and if following stayed off, the next output would slide in below
/// them behind a pill for a scroll they never made.
///
/// Spec: with a 100-line reply followed at the bottom, a 3 px upward wheel turn stops following; the pane growing 40 px
/// taller clamps the transcript to its bottom; a three-line notice after that is followed to the bottom with no pill.
#[gpui::test]
fn a_resize_that_clamps_a_reader_onto_the_bottom_resumes_following(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
    let (bottom, max) = h.scroll();
    assert_eq!(bottom, -max, "the premise: it follows the bottom");
    h.wheel(3.);
    settle(h.cx);
    let (offset, _) = h.scroll();
    assert_eq!(offset, bottom + px(3.), "the premise: scrolled up 3 px");
    h.resize(PANE.1 + 40.);
    let (offset, shorter) = h.scroll();
    assert!(shorter < max, "the premise: the taller pane scrolls less");
    assert_eq!(
        offset, -shorter,
        "the premise: the resize clamped it to the bottom"
    );
    h.send(three_line_notice());
    let (offset, max) = h.scroll();
    assert_eq!(offset, -max, "following again");
    assert_eq!(h.pill(), None);
}

/// Why: R-Q76YA: the rows counted as new must survive a reattach's snapshot, which rebuilds every row. A count rebased
/// at the next draw instead took the count the last frame showed, so output delivered after that frame and before the
/// snapshot (here, in the same delivery) was absorbed and the pill never named it.
///
/// Spec: scrolled up over a 100-line reply with no pill, a three-line notice, the link dropping, the reattach and its
/// snapshot (the reply and the notice) all reach the view in one delivery, with no frame between them; the pill then
/// reads `↓ 3 new lines`.
#[gpui::test]
fn output_just_before_a_reattachs_snapshot_is_still_counted(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
    h.wheel(200.);
    settle(h.cx);
    let (up, max) = h.scroll();
    assert!(up > -max, "the premise: scrolled up");
    assert_eq!(h.pill(), None, "the premise: nothing new yet");
    h.cx.update(|_, cx| crate::render_count::reset(cx));
    // Queued before the view's pump runs again, so it takes all of them (fewer than a turn's bound) in one turn.
    {
        let mut fake = h.fake();
        fake.output(three_line_notice());
        fake.drop_proven_link();
        fake.attach();
        fake.output(snapshot(
            vec![long_reply(100), three_line_notice()],
            None,
            Vec::new(),
        ));
        fake.replay_complete();
    }
    settle(h.cx);
    // The last delivery always draws a frame, so a single frame means none came between the notice and the
    // snapshot: with one between them, a rebase at the draw would also have counted the notice.
    assert_eq!(
        h.cx.update(|_, cx| crate::render_count::count("direct-agent", cx)),
        1,
        "the premise: no frame between the notice and the snapshot"
    );
    assert!(
        h.read(|view, _| view.is_live()),
        "the premise: the reattach went live"
    );
    let (offset, max) = h.scroll();
    assert!(offset > -max, "the premise: still scrolled up");
    assert_eq!(h.pill().as_deref(), Some("↓ 3 new lines"));
}

/// Why: R-Q76YA: the view goes on receiving its stream while it is not drawn, as when a shell tab or another session
/// is in front of it. What arrived then is new to the reader when they come back, and a reattach in between (a link
/// that dropped meanwhile) must not erase it: a count carried from the last frame drawn, long before, did.
///
/// Spec: scrolled up over a 100-line reply with no pill, the view stops being drawn; a three-line notice arrives
/// without the view rendering; the link drops and the reattach's snapshot holds the reply and the notice; drawn again,
/// the view shows `↓ 3 new lines`.
#[gpui::test]
fn output_while_the_view_is_not_drawn_is_counted_across_a_reattach(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
    h.wheel(200.);
    settle(h.cx);
    let (up, max) = h.scroll();
    assert!(up > -max, "the premise: scrolled up");
    assert_eq!(h.pill(), None, "the premise: nothing new yet");
    h.show(false);
    h.cx.update(|_, cx| crate::render_count::reset(cx));
    h.send(three_line_notice());
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(
        vec![long_reply(100), three_line_notice()],
        None,
        Vec::new(),
    ));
    assert_eq!(
        h.cx.update(|_, cx| crate::render_count::count("direct-agent", cx)),
        0,
        "the premise: the view was not drawn while hidden"
    );
    assert!(
        h.read(|view, _| view.is_live()),
        "the premise: the reattach went live"
    );
    h.show(true);
    let (offset, max) = h.scroll();
    assert!(offset > -max, "the premise: still scrolled up");
    assert_eq!(h.pill().as_deref(), Some("↓ 3 new lines"));
}

/// A checkout-preparation notice of `lines` rows, `prep 1` to `prep <lines>` prefixed by `tag`.
fn prep_lines(tag: &str, lines: usize) -> DirectAgentOutput {
    checkout_prep(
        &(1..=lines)
            .map(|line| format!("{tag} prep {line}"))
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

/// Why: R-Q76YA: the rows counted as new before a reattach's snapshot are still counted after it. A snapshot that is
/// the first to say the agent is ready hides the startup notices in its rebuild, which no fold change accounts for, so
/// it can hold fewer rows than were counted as new just before it. The view rebased its mark with an unsigned
/// subtraction that stopped at zero there, and the pill shrank to the rows the snapshot holds, though the reader had
/// read none of the rows it had announced.
///
/// Spec: with the agent starting and 40 rows of checkout notices, scrolled to the top; 60 more notice rows arrive and
/// the pill reads `↓ 60 new lines`. The link drops and the reattach's snapshot says the agent is ready, holding both
/// notices (now hidden) and a 40-line reply; the reader is still scrolled up and the pill still reads
/// `↓ 60 new lines`.
#[gpui::test]
fn a_shorter_ready_snapshot_keeps_a_scrolled_up_readers_count(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(vec![prep_lines("a", 40)], None, Vec::new()),
    ));
    h.wheel(100_000.);
    settle(h.cx);
    let (top, max) = h.scroll();
    assert!(
        top == px(0.) && max > px(0.),
        "the premise: scrolled to the top"
    );
    h.send(prep_lines("b", 60));
    assert_eq!(h.pill().as_deref(), Some("↓ 60 new lines"), "the premise");
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(
        vec![prep_lines("a", 40), prep_lines("b", 60), long_reply(40)],
        None,
        Vec::new(),
    ));
    assert_eq!(
        h.rows().len(),
        40,
        "the premise: the ready snapshot hid the notices, leaving fewer rows than were counted"
    );
    let (offset, max) = h.scroll();
    assert!(offset > -max, "the premise: still scrolled up");
    assert_eq!(h.pill().as_deref(), Some("↓ 60 new lines"));
}

/// Why: R-Q76YA: the pill counts rows that arrive, and a drawer the user opened is none. The rows drawers opened stay
/// counted as fold changes across a rebuild, so a snapshot that replaces history whose drawers the reader opened (a
/// load while the agent starts, then the first ready snapshot) can leave fewer rows than the fold changes added. The
/// appended count then fell below zero, a clamp held it at zero, and live output after the reattach drew no pill
/// until it made up the shortfall.
///
/// Spec: with the agent starting, a checkout notice, ten finished reads (folded) and a 40-line reply, scrolled to the
/// top; opening all ten drawers adds 50 rows and draws no pill. The link drops and the reattach's ready snapshot holds
/// the notice (hidden) and a 40-line reply alone, with no pill; the reader is still scrolled up, and a one-line notice
/// after it reads `↓ 1 new line`.
#[gpui::test]
fn live_output_after_a_shorter_ready_snapshot_counts_at_once(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut transcript = vec![checkout_prep("Cloning into 'app'...")];
    for n in 0..10 {
        let id = format!("r{n}");
        transcript.extend([running_read(&id), read_finished(&id)]);
    }
    transcript.push(long_reply(40));
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(transcript, None, Vec::new()),
    ));
    h.wheel(100_000.);
    settle(h.cx);
    let (top, max) = h.scroll();
    assert!(
        top == px(0.) && max > px(0.),
        "the premise: scrolled to the top"
    );
    let heads = h
        .rows()
        .iter()
        .enumerate()
        .filter_map(|(index, row)| row.drawer.as_ref().map(|_| index))
        .collect::<Vec<_>>();
    assert_eq!(heads.len(), 10, "the premise: ten drawers");
    let folded = h.rows().len();
    // From the last up, so opening one moves none of the heads still to open.
    for &head in heads.iter().rev() {
        h.click_drawer(head);
    }
    assert_eq!(
        h.rows().len(),
        folded + 50,
        "the premise: the drawers opened"
    );
    assert_eq!(
        h.pill(),
        None,
        "the premise: opening drawers is no new output"
    );
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(
        vec![checkout_prep("Cloning into 'app'..."), long_reply(40)],
        None,
        Vec::new(),
    ));
    assert_eq!(
        h.rows().len(),
        40,
        "the premise: fewer rows than the opened drawers added"
    );
    let (offset, max) = h.scroll();
    assert!(offset > -max, "the premise: still scrolled up");
    assert_eq!(h.pill(), None, "the premise: nothing new yet");
    h.send(DirectAgentOutput::Notice {
        kind: NoticeKind::Info,
        text: "one".into(),
    });
    assert_eq!(h.pill().as_deref(), Some("↓ 1 new line"));
}

/// Why: R-Q76YA and R-W4Y0S: a fold belongs to one call, and a stream ID names one call (R-5B6V2). A drawer the user
/// opens must not open another call's, and the drawers a call has because the agent reported its start again must
/// fold and open together. Neither counts as new output: the rows a fold opens are not rows that arrived.
///
/// Spec: scrolled to the top of a read `r1` whose start was reported twice (its first drawer still drawn running and
/// open, its second finished and folded), a finished read `r2`, folded, and a 100-line reply: opening `r2` opens only
/// it (five body rows); folding `r1`'s first drawer takes its five rows away; opening it again opens both of `r1`'s
/// drawers (ten rows); none of that draws a pill, and a three-line notice after it reads `↓ 3 new lines`.
#[gpui::test]
fn distinct_calls_fold_apart_and_a_reported_again_call_folds_as_one(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![
            running_read("r1"),
            running_read("r1"),
            read_finished("r1"),
            running_read("r2"),
            read_finished("r2"),
            long_reply(100),
        ],
        None,
        Vec::new(),
    ));
    h.wheel(100_000.);
    settle(h.cx);
    let (top, _) = h.scroll();
    assert_eq!(top, px(0.), "the premise: scrolled to the top");
    let start = h.rows().len();

    h.click_drawer(7);
    assert_eq!(h.rows().len(), start + 5, "only r2 opened");
    assert_eq!(h.pill(), None, "opening a drawer is no new output");

    h.click_drawer(0);
    assert_eq!(h.rows().len(), start, "r1's running drawer folded");
    h.click_drawer(0);
    assert_eq!(
        h.rows().len(),
        start + 10,
        "both of r1's drawers opened, r2 still open"
    );
    assert_eq!(h.pill(), None, "opening drawers is no new output");
    h.send(three_line_notice());
    assert_eq!(h.pill().as_deref(), Some("↓ 3 new lines"));
}

/// Why: R-A06TZ and R-KNSJK: a region whose content holds nothing focusable gets a named tab stop from the component
/// layer's one scroll stop, so a keyboard user can reach the transcript and scroll it; its rows take no focus. R-7Q1B1
/// puts that stop before the editor, as it is drawn, and keeps the view's own handle out of tab order: as a stop it
/// took Shift+Tab from the editor and handed it straight back, so the transcript was unreachable backwards. The window
/// draws a stop after the view, so Tab leaving the editor for the rest of the window is told apart from Tab wrapping
/// round to the transcript.
///
/// Spec: with a 100-line reply at the bottom and the editor focused, Shift+Tab puts focus on the transcript's stop, a
/// region named `Transcript`; Tab from there returns to the editor, and Tab from the editor goes on to the window's
/// next stop. With the transcript's stop focused again, Home scrolls it to the top and End back to the bottom, and
/// nothing is typed into the editor.
#[gpui::test]
fn tab_reaches_the_transcript_and_the_scroll_keys_scroll_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
    h.choose();
    let editor = h.read(|view, cx| view.composer_focus(cx)).unwrap();
    assert!(
        test_support::focused(h.cx, &editor),
        "the premise: the editor has focus"
    );
    keys(h.cx, "shift-tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(super::view::TRANSCRIPT_STOP_ID),
        "Shift+Tab from the editor reached the transcript"
    );
    keys(h.cx, "tab");
    assert!(
        test_support::focused(h.cx, &editor),
        "Tab from the transcript returned to the editor"
    );
    keys(h.cx, "tab");
    let after = h.cx.update(|_, cx| h.pane.read(cx).after.clone());
    assert!(
        test_support::focused(h.cx, &after),
        "Tab from the editor left the surface for the window's next stop"
    );
    keys(h.cx, "shift-tab");
    keys(h.cx, "shift-tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(super::view::TRANSCRIPT_STOP_ID),
        "the premise: the transcript's stop has focus again"
    );
    let stop = test_support::frame(h.cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(super::view::TRANSCRIPT_STOP_ID))
        .expect("the stop is drawn");
    assert_eq!(
        (stop.role, stop.label.as_deref()),
        (
            Some(gpui::Role::Region),
            Some(super::view::TRANSCRIPT_STOP_LABEL)
        )
    );
    keys(h.cx, "home");
    assert_eq!(h.scroll().0, px(0.), "Home scrolled to the top");
    keys(h.cx, "end");
    let (offset, max) = h.scroll();
    assert_eq!(offset, -max, "End scrolled to the bottom");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
}

/// Why: R-4J7VJ: every clickable control says what it does on hover, and a drawer's head folds and opens its drawer
/// on a click.
///
/// Spec: resting the pointer on a finished read call's head shows the drawer's hover help once the hover delay passes.
#[gpui::test]
fn a_drawers_head_says_what_a_click_does(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![
            DirectAgentOutput::ToolCallStarted {
                id: "t1".into(),
                kind: ToolKind::Read,
                title: "src/main.rs".into(),
                locations: Vec::new(),
                body: Vec::new(),
            },
            DirectAgentOutput::ToolCallFinished {
                id: "t1".into(),
                outcome: ToolOutcome::Completed,
                body: None,
            },
        ],
        None,
        Vec::new(),
    ));
    let at = test_support::center(h.cx, "direct-agent-drawer-0");
    h.rest_on(at);
    advance(h.cx, crate::layers::HOVER_DELAY);
    assert_eq!(
        h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
            .map(|shown| shown.text.to_string())
            .as_deref(),
        Some(super::view::DRAWER_HELP)
    );
}

// ---- Words that follow what applies --------------------------------------------------------------------------------

/// Why: the ask bar's key line is how the user learns which keys answer; naming a key whose kind of option the request
/// does not offer, or a digit past its options, promises an answer that does nothing.
///
/// Spec: a request offering Allow once and Reject once says `y allow · n reject · 1–2, or ↑↓ then Enter` with the
/// editor empty, and the Alt chord for `1–2` with a draft typed.
#[gpui::test]
fn the_ask_bar_names_only_the_keys_that_answer(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut ask = three_way_ask("r1", None);
    ask.options.remove(1);
    h.attach(snapshot(Vec::new(), turn_one(), vec![ask]));
    h.choose();
    let (texts, _) = h.painted();
    assert!(
        texts
            .iter()
            .any(|text| text == "y allow · n reject · 1–2, or ↑↓ then Enter"),
        "{texts:?}"
    );
    h.cx.simulate_input("x");
    settle(h.cx);
    let typed = if cfg!(target_os = "macos") {
        "⌥1–2 answers while you type"
    } else {
        "Alt+1–2 answers while you type"
    };
    let (texts, _) = h.painted();
    assert!(texts.iter().any(|text| text == typed), "{texts:?}");
}

/// The hint adds `Esc cancels the turn` once the transcript shows a running turn. Escape can interrupt a
/// prompt earlier, but offering it on an idle session would promise a turn to cancel where there is none.
#[gpui::test]
fn the_status_line_offers_escape_only_while_a_turn_runs(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label == "Enter sends · Shift+Enter new line"),
        "{labels:?}"
    );
    h.send(turn_one_started());
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label == "Enter sends · Shift+Enter new line · Esc cancels the turn"),
        "{labels:?}"
    );
}

/// Why: the triage of `trailing-slash-key-hints`. With nothing advertised for the status line to show, it hints the
/// editor's keys, and it kept saying "Enter sends" (and, during a turn, "Esc cancels the turn") while the slash-command
/// menu was open, where Enter runs the highlighted row and Escape only closes the menu (R-P8XKC).
///
/// Spec: for an agent that advertises no mode or setting, idle and then with a turn running, `/` opens the menu and
/// the status line names the menu's keys and neither the send nor the cancel; Escape closes the menu and the editor's
/// hint for that state is back. A menu that is open with no room to draw a row leaves Enter and Tab to the editor, so
/// with the pane cut to 20 px above the editor the editor's hint stands while the menu stays open.
#[gpui::test]
fn the_status_line_names_the_menus_keys_while_the_menu_is_open(cx: &mut TestAppContext) {
    use super::view::SLASH_KEYS_TEXT;
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    let status = |h: &mut Harness| test_support::label(h.cx, super::view::STATUS_ID);
    for (turn, editor_hint) in [
        (false, "Enter sends · Shift+Enter new line"),
        (
            true,
            "Enter sends · Shift+Enter new line · Esc cancels the turn",
        ),
    ] {
        if turn {
            h.send(turn_one_started());
        }
        assert_eq!(
            status(&mut h).as_deref(),
            Some(editor_hint),
            "the premise: nothing advertised, so the editor's hint shows (turn: {turn})"
        );
        h.type_in("/");
        assert!(h.menu_open(), "the premise: `/` opened the menu");
        assert_eq!(
            status(&mut h).as_deref(),
            Some(SLASH_KEYS_TEXT),
            "the open menu's keys (turn: {turn})"
        );
        keys(h.cx, "escape");
        assert!(!h.menu_open(), "the premise: Escape closed the menu");
        assert_eq!(
            status(&mut h).as_deref(),
            Some(editor_hint),
            "the editor's hint is back once the menu closes (turn: {turn})"
        );
        keys(h.cx, "backspace");
    }
    // Hidden for lack of room: Enter and Tab treat the menu as closed (R-51AQN), so the hint must not name the menu's
    // keys for them.
    h.type_in("/");
    let anchor = test_support::bounds(h.cx, super::slash::ANCHOR_ID);
    h.resize(PANE.1 - f32::from(anchor.top()) + 20.);
    assert!(h.menu_open(), "the premise: the menu is still open");
    assert!(
        !test_support::drawn(h.cx, super::slash::MENU_ID),
        "the premise: no room to draw it"
    );
    test_support::redraw(h.cx);
    assert_eq!(
        status(&mut h).as_deref(),
        Some("Enter sends · Shift+Enter new line · Esc cancels the turn"),
        "a hidden menu leaves the editor's hint"
    );
}

// ---- The attachment bound ------------------------------------------------------------------------------------------

const ONE_REFUSED: &str = "1 file couldn't be attached — only 0 of 32 attachment slots left.";
const TWO_REFUSED: &str = "2 files couldn't be attached — only 0 of 32 attachment slots left.";

impl Harness<'_> {
    /// Keep a draft of `text` with `count` chips for session `s1` and mount a view on it, which opens with them.
    fn remount_with_chips(&mut self, text: &str, count: usize) {
        let attachments = (0..count)
            .map(|n| {
                (
                    crate::host_text::HostText::from_host(format!("f{n}.txt").as_str()),
                    format!("/srv/up/f{n}.txt"),
                )
            })
            .collect();
        self.cx.update(|_, cx| {
            crate::drafts::keep_prompt(
                "s1",
                crate::drafts::PromptDraft {
                    text: text.into(),
                    attachments,
                    completed: None,
                    pick: None,
                },
                cx,
            )
        });
        self.remount();
    }

    /// Start at a known distance from the limit. Return the paths so the test can check exactly what survived
    /// the offer and what the agent got, including the order of the original chips.
    fn live_draft(&mut self, text: &str, count: usize) -> Vec<String> {
        self.remount_with_chips(text, count);
        self.attach(snapshot(Vec::new(), None, Vec::new()));
        self.choose();
        assert!(self.read(|view, _| view.is_live()));
        assert!(self.editor_focused());
        assert_eq!(self.read(|view, cx| view.draft(cx)).as_deref(), Some(text));
        let paths = self.read(|view, _| view.chips());
        assert_eq!(paths.len(), count, "the kept chips");
        paths
    }

    /// Check what the user can read now, even when an earlier upload has yet to finish.
    fn assert_attachment_note(&mut self, words: &str) {
        assert_eq!(
            test_support::label(self.cx, ATTACHMENT_NOTE_ID).as_deref(),
            Some(words)
        );
    }

    /// Check both ends of the queue. The fake sees a file only once the uploader starts the request.
    /// A file still waiting for another upload or for a directory check would be invisible there.
    fn assert_uploads_done(&mut self) {
        let extra = self.transfers.take();
        assert!(extra.is_empty(), "unexpected transfers {extra:?}");
        assert_eq!(
            self.read(|view, cx| view.attachments().read(cx).outstanding()),
            0
        );
    }

    /// Enter must send precisely these chips, in order, with the editor's own text and no inserted paths.
    fn send_chips(&mut self, text: &str, paths: Vec<String>) {
        assert!(self.editor_focused());
        assert_eq!(self.read(|view, _| view.chips()), paths);
        keys(self.cx, "enter");
        assert_eq!(
            self.sent(),
            [(
                DirectAgentInput::SendPrompt {
                    text: text.into(),
                    attachments: paths
                },
                true
            )]
        );
        assert!(self.read(|view, _| view.chips().is_empty()));
    }
}

/// With two slots left, a drop of three uploads nothing. The next two fit exactly. While one runs and
/// the other waits, even a single file must be refused. Making a chip frees no room either (R-1S9PD).
/// Looking only at the final chip count would miss files uploaded and then discarded at the limit.
#[gpui::test]
fn a_drop_must_fit_beside_chips_and_outstanding_uploads(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut paths = h.live_draft("review", 30);
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let refused = [
        src.join("direct_agent.rs"),
        src.join("terminal.rs"),
        src.join("actions.rs"),
    ];
    h.drop_files(&refused);
    h.assert_attachment_note("3 files couldn't be attached — only 2 of 32 attachment slots left.");
    h.assert_uploads_done();
    assert_eq!(h.read(|view, _| view.chips()), paths);

    let second = src.join("lib.rs");
    h.drop_files(&[real_file(), second.clone()]);
    let first = h.upload(UploadSource::File(real_file()));
    assert_eq!(
        test_support::label(h.cx, STRIP_ID).as_deref(),
        Some("Attaching 2 files…")
    );
    h.drop_file(&refused[0]);
    h.assert_attachment_note(ONE_REFUSED);
    assert_eq!(h.read(|view, _| view.chips()), paths);

    first.answer(Ok("/srv/up/Cargo.toml".into()));
    settle(h.cx);
    paths.push("/srv/up/Cargo.toml".into());
    assert_eq!(h.read(|view, _| view.chips()), paths);
    h.assert_attachment_note(ONE_REFUSED);
    h.drop_files(&refused[..2]);
    h.assert_attachment_note(TWO_REFUSED);
    h.finish_upload(&second, "/srv/up/lib.rs");
    paths.push("/srv/up/lib.rs".into());
    h.assert_uploads_done();
    h.assert_attachment_note(TWO_REFUSED);
    h.send_chips("review", paths);
}

/// A connected agent can take files before it can take prompts. With 30 chips and one upload in progress,
/// a pair of files cannot fit. If the upload fails, the pair fits but still waits for a fresh drop.
#[gpui::test]
fn a_starting_agent_can_reuse_a_failed_uploads_slot(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.remount_with_chips("review", 30);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    assert!(h.read(|view, _| view.is_live()));
    assert_eq!(
        h.read(|view, _| view.transcript().phase()),
        Some(DirectAgentPhase::Starting)
    );
    let mut paths = h.read(|view, _| view.chips());
    assert_eq!(paths.len(), 30);
    h.drop_file(&real_file());
    let held = h.upload(UploadSource::File(real_file()));
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let pair = [src.join("lib.rs"), src.join("actions.rs")];
    h.drop_files(&pair);
    h.assert_attachment_note("2 files couldn't be attached — only 1 of 32 attachment slots left.");
    held.answer(Err(TransferError::File("read error".into())));
    settle(h.cx);
    h.assert_uploads_done();
    h.assert_attachment_note("2 files couldn't be attached — only 1 of 32 attachment slots left.");
    assert!(
        test_support::label(h.cx, STRIP_ID)
            .unwrap()
            .contains("read error")
    );
    assert_eq!(h.read(|view, _| view.chips()), paths);

    h.drop_files(&pair);
    h.finish_upload(&pair[0], "/srv/up/lib.rs");
    h.finish_upload(&pair[1], "/srv/up/actions.rs");
    h.assert_uploads_done();
    paths.extend(["/srv/up/lib.rs".to_owned(), "/srv/up/actions.rs".to_owned()]);
    assert_eq!(h.read(|view, _| view.chips()), paths);
}

/// A queued directory has yet to be checked, so it takes the last slot. Once the check fails visibly,
/// only a fresh offer may use that slot. A refused drop must leave the failure on screen. The next
/// directory submitted on its own holds the slot as soon as the uploader starts checking it.
#[gpui::test]
fn a_queued_directory_holds_its_slot_until_it_fails(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut paths = h.live_draft("look", 30);
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let refused = directory.join("lib.rs");
    assert!(directory.is_dir());
    h.drop_files(&[real_file(), directory.clone()]);
    let held = h.upload(UploadSource::File(real_file()));
    assert_eq!(
        test_support::label(h.cx, STRIP_ID).as_deref(),
        Some("Attaching 2 files…")
    );
    h.drop_file(&refused);
    h.assert_attachment_note(ONE_REFUSED);
    held.answer(Ok("/srv/up/Cargo.toml".into()));
    settle(h.cx);
    paths.push("/srv/up/Cargo.toml".into());
    h.assert_uploads_done();
    assert_eq!(h.read(|view, _| view.chips()), paths);
    let failure = "src is a folder — only files can be attached, so nothing was uploaded";
    assert_eq!(
        test_support::label(h.cx, STRIP_ID).as_deref(),
        Some(failure)
    );
    h.drop_files(&[refused.clone(), refused]);
    h.assert_attachment_note("2 files couldn't be attached — only 1 of 32 attachment slots left.");
    assert_eq!(
        test_support::label(h.cx, STRIP_ID).as_deref(),
        Some(failure)
    );
    h.assert_uploads_done();

    // simulate_event runs the executor until parked. Dispatch the submit directly so the background
    // metadata check can't finish before we inspect the slot that a second offer would have to count.
    let position = test_support::center(h.cx, VIEW_ID);
    h.cx.simulate_mouse_move(position, None, Modifiers::default());
    h.cx.simulate_event(FileDropEvent::Entered {
        position,
        paths: ExternalPaths(vec![directory].into()),
    });
    let view = h.view.clone();
    h.cx.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::FileDrop(FileDropEvent::Submit { position }),
            cx,
        );
        assert_eq!(view.read(cx).attachments().read(cx).outstanding(), 1);
    });
    settle(h.cx);
    h.assert_uploads_done();
    assert_eq!(
        test_support::label(h.cx, STRIP_ID).as_deref(),
        Some(failure)
    );
    h.attach_file(real_file(), "/srv/up/Cargo-2.toml");
    paths.push("/srv/up/Cargo-2.toml".into());
    h.assert_uploads_done();
    h.send_chips("look", paths);
}

/// The editor's ordinary paste and the asynchronous Paste via File Upload must both consult the draft.
/// Two files cannot share one slot. While a single file occupies it, text can still be pasted into the
/// editor, and uploading that text takes a fresh action after removing a chip.
#[gpui::test]
fn paste_shares_the_attachment_limit_and_removing_a_chip_frees_a_slot(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut paths = h.live_draft("", 31);
    let files = |paths: Vec<PathBuf>| ClipboardItem {
        entries: vec![ClipboardEntry::ExternalPaths(ExternalPaths(paths.into()))],
    };
    h.cx.write_to_clipboard(files(vec![real_file(), real_file()]));
    h.cx.dispatch_action(crate::actions::Paste);
    settle(h.cx);
    h.assert_attachment_note("2 files couldn't be attached — only 1 of 32 attachment slots left.");
    h.assert_uploads_done();

    h.cx.write_to_clipboard(files(vec![real_file()]));
    h.cx.dispatch_action(crate::actions::Paste);
    settle(h.cx);
    let held = h.upload(UploadSource::File(real_file()));
    let text = "notes é";
    h.cx.write_to_clipboard(ClipboardItem::new_string(text.into()));
    h.cx.dispatch_action(crate::actions::Paste);
    settle(h.cx);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(text));
    h.cx.dispatch_action(crate::actions::PasteViaFileUpload);
    settle(h.cx);
    h.assert_attachment_note(ONE_REFUSED);
    held.answer(Ok("/srv/up/Cargo.toml".into()));
    settle(h.cx);
    h.assert_uploads_done();
    paths.push("/srv/up/Cargo.toml".into());
    assert_eq!(h.read(|view, _| view.chips()), paths);

    click(h.cx, "direct-agent-chip-0");
    paths.remove(0);
    assert_eq!(h.read(|view, _| view.chips()), paths);
    h.assert_uploads_done();
    h.choose();
    assert!(h.editor_focused());
    h.cx.dispatch_action(crate::actions::PasteViaFileUpload);
    settle(h.cx);
    let upload = h.upload(UploadSource::Bytes(text.as_bytes().to_vec()));
    assert_eq!(
        test_support::label(h.cx, STRIP_ID).as_deref(),
        Some("Attaching pasted-1.txt…")
    );
    upload.answer(Ok("/srv/up/pasted-1.txt".into()));
    settle(h.cx);
    paths.push("/srv/up/pasted-1.txt".into());
    h.assert_uploads_done();
    h.send_chips(text, paths);
}

// ---- An ordinary paste reads the clipboard asynchronously ------------------------------------------------------------
//
// These stage another program's clipboard with the test platform's simulation of a Wayland selection
// (`TestAppContext::simulate_foreign_clipboard`): the synchronous read sees nothing, every asynchronous read waits until
// the test answers it, the payload read gets the item whole, and a text field's own read gets only its text (or failing
// that its images), as Wayland's text read takes a mixed offer.

impl Harness<'_> {
    /// Paste into the editor while another program holds the clipboard, and let the clipboard's contents arrive,
    /// checking that exactly `reads` reads were waiting on it.
    fn paste_arriving(&mut self, reads: usize) {
        self.cx.dispatch_action(crate::actions::Paste);
        settle(self.cx);
        self.clipboard_arrives(reads);
    }

    /// Answer every read waiting on another program's clipboard, checking there were `reads` of them, and settle what
    /// the answer wakes.
    fn clipboard_arrives(&mut self, reads: usize) {
        assert_eq!(
            self.cx.answer_clipboard_reads(),
            reads,
            "the premise: the pastes waited on the other program's clipboard"
        );
        settle(self.cx);
    }
}

/// Why: an ordinary paste in the prompt editor offers files and images before the editor takes text (R-ZT4FW,
/// R-PGWZB, R-1S9PD), on Wayland as anywhere (R-6KW0W). A review found that the editor read the clipboard
/// synchronously, which on Wayland sees nothing of another program's clipboard, so the paste fell through to the
/// editor's own text paste: a file copied in a file manager attached nothing, and a pasted screenshot was dropped.
///
/// Spec: with an empty draft and another program holding a copied file, a Paste uploads the file once the clipboard
/// arrives and it becomes the next prompt's chip; the same with another program holding an image, whose bytes upload;
/// neither paste puts any text in the draft.
#[gpui::test]
fn a_file_or_image_another_program_holds_pastes_as_a_chip(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut paths = h.live_draft("", 0);
    h.cx.simulate_foreign_clipboard(ClipboardItem {
        entries: vec![ClipboardEntry::ExternalPaths(ExternalPaths(
            vec![real_file()].into(),
        ))],
    });
    assert!(
        h.cx.read_from_clipboard().is_none(),
        "the premise: the synchronous read sees nothing of another program's clipboard"
    );
    h.paste_arriving(1);
    h.upload(UploadSource::File(real_file()))
        .answer(Ok("/srv/up/Cargo.toml".into()));
    settle(h.cx);
    paths.push("/srv/up/Cargo.toml".into());
    assert_eq!(h.read(|view, _| view.chips()), paths, "the file's chip");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(""),
        "the file pasted no text"
    );

    let png = Image::from_bytes(ImageFormat::Png, b"png bytes".to_vec());
    h.cx.simulate_foreign_clipboard(ClipboardItem {
        entries: vec![ClipboardEntry::Image(png)],
    });
    h.paste_arriving(1);
    h.upload(UploadSource::Bytes(b"png bytes".to_vec()))
        .answer(Ok("/srv/up/pasted-1.png".into()));
    settle(h.cx);
    paths.push("/srv/up/pasted-1.png".into());
    assert_eq!(h.read(|view, _| view.chips()), paths, "the image's chip");
    h.assert_uploads_done();
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(""),
        "the image pasted no text"
    );
}

/// Why: a screenshot another app puts on the clipboard often comes with a text label or address beside the image.
/// Image data goes before plain text (R-ZT4FW), and a review found that on macOS the editor's synchronous read, which
/// is text first there, read such a clipboard as the label and typed it instead of attaching the image.
///
/// Spec: with `look` typed and another program holding an image beside a text address, a Paste uploads the image's
/// bytes as the next prompt's chip once the clipboard arrives, and the draft stays `look`, without the address.
///
/// The test platform cannot reproduce macOS's text-first synchronous read: its synchronous read hands this app's own
/// clipboard back whole, image included. What it shows is which read the paste takes: another program's mixed item
/// reaches a text field's own read as its text alone, and the payload read gets it whole, which is the read macOS
/// serves files, then images, then text from.
#[gpui::test]
fn an_image_beside_a_text_label_pastes_as_the_image(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut paths = h.live_draft("look", 0);
    let png = Image::from_bytes(ImageFormat::Png, b"png bytes".to_vec());
    h.cx.simulate_foreign_clipboard(ClipboardItem {
        entries: vec![
            ClipboardEntry::Image(png),
            ClipboardEntry::String(ClipboardString::new(
                "https://example.invalid/screenshot.png".into(),
            )),
        ],
    });
    h.paste_arriving(1);
    h.upload(UploadSource::Bytes(b"png bytes".to_vec()))
        .answer(Ok("/srv/up/pasted-1.png".into()));
    settle(h.cx);
    paths.push("/srv/up/pasted-1.png".into());
    h.assert_uploads_done();
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("look"));
    h.send_chips("look", paths);
}

/// Why: the editor's paste waits for the clipboard, and on Wayland a slow program may answer long after the user
/// pressed Paste. R-5W6NH drops a paste whose text arrives after the user typed in the field, moved its cursor or left
/// it, rather than landing it where they no longer mean it, and lands only one of two pastes still on their way. While
/// both wait on the view's own read the later one is the one that lands, as pinned here; once a paste has been handed
/// back to the editor's own paste, that paste's reads keep whichever answers first, normally the earlier, which the
/// rule accepts. A paste that does land is an edit like typing, so the draft kept for a view made again has it
/// (R-F8PMQ). The view's read must make these checks ([`PasteTarget`]), and so must GPUI Kit's own paste, which the
/// view hands the paste back to and which reads another program's clipboard a second time.
///
/// Spec: with `ab` typed and another program holding `late`: a Paste, then `c` typed, then the clipboard arriving
/// leaves `abc`; a Paste, `x` typed and deleted again and the clipboard arriving leave `abc`; a Paste, the caret moved
/// left and the clipboard arriving leave `abc`; with the caret back at the end, a Paste whose text the view hands back,
/// the caret moved left and the editor's own read arriving leave `abc`; with the caret at the end again, two Pastes and
/// then both reads arriving put `late` in once (`abclate`); a Paste, Shift+Tab to the transcript and the clipboard
/// arriving leave `abclate`; and a view made again opens on `abclate`.
///
/// [`PasteTarget`]: crate::components::PasteTarget
#[gpui::test]
fn a_late_paste_is_dropped_once_the_user_moved_on_and_one_that_lands_is_kept(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.type_in("ab");
    let draft = |h: &mut Harness<'_>| h.read(|view, cx| view.draft(cx));
    h.cx.simulate_foreign_clipboard(ClipboardItem::new_string("late".into()));

    h.cx.dispatch_action(crate::actions::Paste);
    settle(h.cx);
    h.type_in("c");
    h.clipboard_arrives(1);
    assert_eq!(draft(&mut h).as_deref(), Some("abc"), "typed meanwhile");

    // Typing a character and deleting it again leaves the text and the caret as they were, so only the field's own
    // count of its edits tells this paste from one nobody interrupted.
    h.cx.dispatch_action(crate::actions::Paste);
    settle(h.cx);
    h.type_in("x");
    keys(h.cx, "backspace");
    assert_eq!(
        draft(&mut h).as_deref(),
        Some("abc"),
        "the premise: x is gone"
    );
    h.clipboard_arrives(1);
    assert_eq!(
        draft(&mut h).as_deref(),
        Some("abc"),
        "typed and deleted meanwhile"
    );

    h.cx.dispatch_action(crate::actions::Paste);
    settle(h.cx);
    keys(h.cx, "left");
    h.clipboard_arrives(1);
    assert_eq!(draft(&mut h).as_deref(), Some("abc"), "the caret moved");

    // The view's read finds text and hands it back to the editor's own paste, which reads the other program's
    // clipboard again and drops the paste itself when the caret moved before that read arrived.
    keys(h.cx, "right");
    h.paste_arriving(1);
    keys(h.cx, "left");
    h.clipboard_arrives(1);
    assert_eq!(
        draft(&mut h).as_deref(),
        Some("abc"),
        "the caret moved while the editor's own read waited"
    );

    keys(h.cx, "right");
    h.cx.dispatch_action(crate::actions::Paste);
    h.paste_arriving(2);
    h.clipboard_arrives(1);
    assert_eq!(
        draft(&mut h).as_deref(),
        Some("abclate"),
        "pasted again: only the second paste lands"
    );

    h.cx.dispatch_action(crate::actions::Paste);
    settle(h.cx);
    keys(h.cx, "shift-tab");
    assert!(!h.editor_focused(), "the premise: focus left the editor");
    h.clipboard_arrives(1);
    assert_eq!(
        draft(&mut h).as_deref(),
        Some("abclate"),
        "the field was left"
    );

    h.remount();
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    assert_eq!(
        draft(&mut h).as_deref(),
        Some("abclate"),
        "the view made again opens on the pasted text"
    );
}

/// Why: with several cursors (Alt+click), the editor's own paste puts one line of the clipboard at each cursor when
/// the line and cursor counts match, as every multi-line text field in the app does. Once the view read every paste
/// itself so that files and images come first, it put plain text in through an ordinary edit, which put the whole
/// text at every cursor; a spec review found that regression. Text the view leaves must go back to the editor's own
/// paste, both when it can read the clipboard at once and when it has to wait for another program's.
///
/// Spec: with `ab` typed, the caret at the end and a second cursor added at the start, a Paste of this app's own
/// `x\ny` leaves `xaby`; with the draft back to `ab`, the same cursors and another program holding `x\ny`, a Paste
/// waits on the view's read and then on the editor's own, and leaves `xaby`.
#[gpui::test]
fn a_paste_puts_one_line_at_each_cursor(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.type_in("ab");
    let draft = |h: &mut Harness<'_>| h.read(|view, cx| view.draft(cx));
    let second_cursor_at_start = |h: &mut Harness<'_>| {
        let state = h.read(|view, _| view.composer_state()).unwrap();
        h.cx.update(|_, cx| state.add_cursor_for_test(0, cx));
        settle(h.cx);
    };

    second_cursor_at_start(&mut h);
    h.cx.write_to_clipboard(ClipboardItem::new_string("x\ny".into()));
    h.cx.dispatch_action(crate::actions::Paste);
    settle(h.cx);
    assert_eq!(
        draft(&mut h).as_deref(),
        Some("xaby"),
        "this app's own clipboard: one line at each cursor"
    );

    let state = h.read(|view, _| view.composer_state()).unwrap();
    h.cx.update(|window, cx| state.set_text_at_end("ab", window, cx));
    settle(h.cx);
    second_cursor_at_start(&mut h);
    h.cx.simulate_foreign_clipboard(ClipboardItem::new_string("x\ny".into()));
    h.paste_arriving(1);
    assert_eq!(
        draft(&mut h).as_deref(),
        Some("ab"),
        "the premise: the editor's own paste waits on the other program too"
    );
    h.clipboard_arrives(1);
    assert_eq!(
        draft(&mut h).as_deref(),
        Some("xaby"),
        "another program's clipboard: one line at each cursor"
    );
}

/// Why: text the view leaves to the editor goes back to the editor's own paste past the editor's interceptor, which
/// otherwise sends every paste to the view so that files and images come first (R-ZT4FW, R-6KW0W). That one-shot
/// bypass must not outlive the paste it was armed for. Were it left armed, a later paste made before anything changed
/// the editor (here, while the editor's own read of another program's clipboard was still waiting and then cancelled
/// by a new copy) would skip the view and reach the editor's text-only paste, and a copied file would attach nothing.
///
/// Spec: with `ab` typed and another program holding `late`, a Paste whose text the view hands back to the editor,
/// then another program copying a file before the editor's own read arrives, leaves `ab`; a Paste then uploads the
/// file as the next prompt's chip once the clipboard arrives, and the draft stays `ab`.
#[gpui::test]
fn a_paste_after_text_handed_to_the_editor_still_offers_files_first(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut paths = h.live_draft("ab", 0);
    h.cx.simulate_foreign_clipboard(ClipboardItem::new_string("late".into()));
    h.paste_arriving(1);
    // The editor's own read of `late` is waiting now; a new copy in another program cancels it, so the text never
    // lands and nothing moves the editor's paste revision.
    h.cx.simulate_foreign_clipboard(ClipboardItem {
        entries: vec![ClipboardEntry::ExternalPaths(ExternalPaths(
            vec![real_file()].into(),
        ))],
    });
    settle(h.cx);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("ab"),
        "the premise: the handed-back text never landed"
    );

    h.paste_arriving(1);
    h.upload(UploadSource::File(real_file()))
        .answer(Ok("/srv/up/Cargo.toml".into()));
    settle(h.cx);
    paths.push("/srv/up/Cargo.toml".into());
    assert_eq!(h.read(|view, _| view.chips()), paths, "the file's chip");
    h.assert_uploads_done();
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("ab"),
        "the file pasted no text"
    );
}

/// Enter sends completed chips immediately. Clearing those chips cannot grant the next draft 32 free
/// slots while an earlier upload still needs one, and its path belongs only to that next draft.
#[gpui::test]
fn submitting_leaves_outstanding_uploads_for_the_next_draft(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let paths = h.live_draft("first", 1);
    h.drop_file(&real_file());
    let held = h.upload(UploadSource::File(real_file()));
    h.send_chips("first", paths.clone());
    // The pending upload is the only thing that keeps this entire batch from fitting the empty editor.
    h.drop_files(&vec![real_file(); 32]);
    h.assert_attachment_note(
        "32 files couldn't be attached — only 31 of 32 attachment slots left.",
    );
    h.type_in("second");
    held.answer(Ok("/srv/up/Cargo.toml".into()));
    settle(h.cx);
    h.assert_uploads_done();
    h.send(DirectAgentOutput::UserPrompt {
        text: "first".into(),
        attachments: paths,
    });
    h.send(turn_one_started());
    h.send(turn_one_done());
    h.send_chips("second", vec!["/srv/up/Cargo.toml".into()]);
}

/// Why: a run that failed (or lost its session, or ended) takes no prompt, yet its attachment usually stays live, so a
/// review found that a file dropped on the transcript still uploaded to the session's host and became a chip on a
/// draft the user could no longer see or clear. The surface refuses it instead, in the closed line's words. Chips the
/// draft already holds are now drawn beside that line (R-1S9PD), but a new file is still refused, since the run takes
/// no prompt it could ride (`a_closed_surface_with_chips_still_refuses_a_new_file`).
///
/// Spec: with the attachment live and the agent's start failed (the editor replaced by the failed line), a dropped file
/// uploads nothing, makes no chip, and the failed line's words show a second time, as the refusal.
#[gpui::test]
fn a_file_dropped_on_a_closed_surface_is_refused(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Failed,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    assert!(h.read(|view, _| view.is_live()), "the premise: still live");
    let shown = |h: &mut Harness| {
        h.painted()
            .0
            .iter()
            .filter(|text| *text == FAILED_TEXT)
            .count()
    };
    assert_eq!(shown(&mut h), 1, "the premise: the failed line");
    h.drop_file(&real_file());
    h.assert_uploads_done();
    assert!(h.read(|view, _| view.chips().is_empty()));
    assert_eq!(shown(&mut h), 2, "the refusal says why");
    h.assert_attachment_note(FAILED_TEXT);

    // A later live snapshot brings the editor back. The old refusal would contradict it.
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    assert!(h.has_element(COMPOSER_ID));
    assert!(!h.has_element(ATTACHMENT_NOTE_ID));
}

/// The stream limits the attachment count independently of the prompt's length. Reporting the wrong
/// limit would send the user shortening text that was never the problem (R-0GZCQ).
///
/// With 32 chips kept, a drop uploads nothing and reports the limit. With 33 kept (a draft from before
/// the bound), Enter reports the limit and leaves the text and all the chips available for editing,
/// even after a refused drop whose outcome must stay visible too.
#[gpui::test]
fn a_file_past_the_bound_is_refused_by_the_count(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let full = h.live_draft("", 32);
    h.drop_file(&real_file());
    h.assert_uploads_done();
    assert_eq!(h.read(|view, _| view.chips()), full);
    h.assert_attachment_note(ONE_REFUSED);

    let over = h.live_draft("look", 33);
    keys(h.cx, "enter");
    assert!(h.sent().is_empty(), "nothing was sent");
    assert_eq!(h.read(|view, _| view.chips()), over);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("look"));
    h.assert_attachment_note("At most 32 files per prompt. Remove extra files.");
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .all(|label| label != super::view::TOO_LONG_TEXT),
        "{labels:?}"
    );

    h.drop_file(&real_file());
    h.assert_uploads_done();
    let words = format!("{ONE_REFUSED} Remove extra files.");
    h.assert_attachment_note(&words);
    assert!(h.editor_focused());
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    h.assert_attachment_note(&words);
    assert_eq!(h.read(|view, _| view.chips()), over);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("look"));
}

// ---- A loopback address in a remote session ------------------------------------------------------------------------

/// A reply printing a loopback address, as a dev server's output does.
const LOOPBACK_URL: &str = "http://localhost:5173/app?x=1";

/// The transcript's hover words for [`LOOPBACK_URL`] on the host the fake helm names: the terminal's tunnel hint, word
/// for word (R-EAST9, R-99F5K), since the transcript offers the same tunnel a terminal does.
const LOOPBACK_HINT: &str = "This is port 5173 on build-box, not on this Mac. ⌘-click to open it through a tunnel. \
                             A plain click opens it on this Mac.";

/// Cmd and no other modifier: the tunnel gesture on a Mac.
fn cmd() -> Modifiers {
    Modifiers {
        platform: true,
        ..Modifiers::none()
    }
}

impl Harness<'_> {
    /// Decide the loopback hover and the tunnel gesture as the Mac app does, whatever machine runs the test.
    fn on_a_mac(&mut self) {
        self.on(farhelm_input_mapping::Platform::Mac);
    }

    /// Decide the loopback hover and the tunnel gesture for `platform`, whatever machine runs the test.
    fn on(&mut self, platform: farhelm_input_mapping::Platform) {
        let view = self.view.clone();
        self.cx
            .update(|_, cx| view.update(cx, |view, _| view.links.set_platform(platform)));
    }

    /// A reply printing [`LOOPBACK_URL`], attached and live; the point on its address.
    fn loopback_reply(&mut self) -> gpui::Point<gpui::Pixels> {
        self.reply_printing(&[LOOPBACK_URL]).remove(0)
    }

    /// A reply printing each of `urls`, space apart in one row, attached and live; the point on each address, in order.
    /// The test platform keeps only the last address opened, so a test that clicks several times gives each click an
    /// address of its own, and a click that opened nothing cannot pass on an earlier click's address.
    fn reply_printing(&mut self, urls: &[&str]) -> Vec<gpui::Point<gpui::Pixels>> {
        self.attach(snapshot(
            vec![DirectAgentOutput::AssistantTextDelta {
                text: format!("serving {}", urls.join(" ")),
            }],
            None,
            Vec::new(),
        ));
        (0..urls.len())
            .map(|link| self.link_point(0, link))
            .collect()
    }

    /// Answer the one command the view has sent, which must be its tunnel read, as a helm whose session runs on the
    /// host `build-box`, remote when `available`.
    fn answer_tunnel_read(&mut self, available: bool) {
        self.answer_tunnel_read_naming(available, "build-box");
    }

    /// [`Harness::answer_tunnel_read`], with the session's host named `host`.
    fn answer_tunnel_read_naming(&mut self, available: bool, host: &str) {
        let commands = self.helm.commands();
        self.reply_to_tunnel_read(commands, available, host);
    }

    /// Answer `commands`, taken from the fake helm, which must be the view's one tunnel read, as
    /// [`Harness::answer_tunnel_read_naming`] does.
    fn reply_to_tunnel_read(
        &mut self,
        commands: Vec<farhelm_helm_client::fake::FakeCommand>,
        available: bool,
        host: &str,
    ) {
        assert_eq!(
            commands
                .iter()
                .map(|command| (command.method, command.path.as_str()))
                .collect::<Vec<_>>(),
            [(farhelm_helm_client::Method::Get, "/api/sessions/s1/tunnels")],
            "the premise: the view read its session's tunnels once"
        );
        self.helm.reply(
            commands[0].id,
            200,
            Some(serde_json::json!({
                "available": available,
                "host_name": host,
                "consent": false,
                "tunnels": [],
            })),
        );
        settle(self.cx);
        test_support::redraw(self.cx);
    }

    /// Stop after the first offer has painted, before the platform's presentation callback. Both
    /// the early presses and their control use this same link and panel.
    fn draw_tunnel_offer(&mut self) -> gpui::Point<gpui::Pixels> {
        self.on_a_mac();
        let on = self.loopback_reply();
        self.rest_on(on);
        self.answer_tunnel_read(true);
        assert_eq!(
            self.hint().as_deref(),
            Some(LOOPBACK_HINT),
            "the premise: the display offers the tunnel"
        );
        on
    }

    /// What a press would see, without closing the panel or advancing the frame.
    fn hover_visibility(&mut self) -> Result<(), crate::terminal::disclosure::Hidden> {
        let view = self.view.clone();
        self.cx
            .update(|window, cx| view.read(cx).links.hover_visibility(window, cx))
    }

    /// Presentation alone must make this panel eligible. A clipped or missing panel would give the
    /// same early refusal but would still fail the second check.
    fn tunnel_offered(&mut self) -> gpui::Point<gpui::Pixels> {
        let on = self.draw_tunnel_offer();
        assert_eq!(
            self.hover_visibility(),
            Err(crate::terminal::disclosure::Hidden::NotVisible)
        );
        test_support::show_next_frame(self.cx);
        assert_eq!(self.hover_visibility(), Ok(()));
        on
    }

    /// Model the interval after GPUI has drawn the hint to handle a key but before its next frame
    /// callback. Even if the callback runs before release, this press must open neither destination.
    fn assert_early_press_refused(&mut self, on: gpui::Point<gpui::Pixels>, modifiers: Modifiers) {
        assert!(self.points_at(0));
        assert_eq!(
            self.hover_visibility(),
            Err(crate::terminal::disclosure::Hidden::NotVisible)
        );
        self.cx
            .simulate_mouse_down(on, MouseButton::Left, modifiers);
        assert!(self.read(|view, _| view.links.pressing()));
        test_support::show_next_frame(self.cx);
        self.cx.simulate_mouse_up(on, MouseButton::Left, modifiers);
        settle(self.cx);
        assert_eq!(self.refusal().as_deref(), Some(NOT_VISIBLE));
        assert!(self.cx.debug_bounds("prompt").is_none());
        assert_eq!(self.helm.commands(), []);
        assert_eq!(self.cx.opened_url(), None);
    }

    /// Push the helm's shared tunnel consent preference as `given`, as Settings or another app would save it.
    fn tunnel_consent(&mut self, given: bool) {
        self.helm
            .push(farhelm_proto::ui_channel::CollectionChanges {
                collection: farhelm_proto::ui_channel::Collection::Preferences,
                meta: test_support::meta(&[farhelm_proto::ui_channel::PREFERENCES_KEY]),
                upsert: vec![farhelm_proto::ui_channel::KeyedEntry {
                    key: farhelm_proto::ui_channel::PREFERENCES_KEY.into(),
                    value: serde_json::json!({ "tunnel_consent": given }),
                }],
                remove: Vec::new(),
            });
        settle(self.cx);
    }

    /// A press and release at `at` with `modifiers` held, the pointer at rest there already, and what it did.
    fn click_with(&mut self, at: gpui::Point<gpui::Pixels>, modifiers: Modifiers) {
        self.cx
            .simulate_mouse_down(at, MouseButton::Left, modifiers);
        self.cx.simulate_mouse_up(at, MouseButton::Left, modifiers);
        settle(self.cx);
        test_support::redraw(self.cx);
    }

    /// The loopback hover's accessible name, when the open destination display draws one.
    fn hint(&mut self) -> Option<String> {
        test_support::frame(self.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(crate::terminal::tunnels::HINT_ID))
            .and_then(|node| node.label.map(|label| label.to_string()))
    }

    /// The session's tunnel notice lines, as the shared tunnel state holds them, joined; `None` when there are none.
    fn tunnel_notice(&mut self) -> Option<String> {
        self.read(|view, cx| {
            let lines: Vec<String> = view
                .tunnels()
                .read(cx)
                .notice(cx)
                .iter()
                .map(|line| line.raw().to_string())
                .collect();
            (!lines.is_empty()).then(|| lines.join("\n"))
        })
    }

    /// Whether the session's tunnel notice is drawn over the transcript.
    fn notice_drawn(&mut self) -> bool {
        test_support::drawn(self.cx, crate::terminal::tunnels::NOTICE_ID)
    }

    /// The drawn tunnel notice's accessible name, its failure lines joined, when it is drawn: what the user is told,
    /// as opposed to what the shared tunnel state holds ([`Harness::tunnel_notice`]).
    fn notice_label(&mut self) -> Option<String> {
        test_support::frame(self.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(crate::terminal::tunnels::NOTICE_ID))
            .and_then(|node| node.label.map(|label| label.to_string()))
    }

    /// With consent pushed, a Cmd-click on the offered address and the helm's refusal of the open, so the session's
    /// tunnel notice holds the refusal; the re-read that follows is answered, so nothing is left outstanding.
    fn refused_tunnel(&mut self, on: gpui::Point<gpui::Pixels>) {
        self.click_with(on, cmd());
        let open = self.helm.commands();
        assert_eq!(
            open.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(),
            ["/api/sessions/s1/tunnels/open"],
            "the premise: the Cmd-click asked for a tunnel"
        );
        self.helm.reply(
            open[0].id,
            409,
            Some(serde_json::json!("the helm is shutting down")),
        );
        settle(self.cx);
        self.answer_tunnel_read(true);
    }
}

/// The transcript can arrive before the tunnel list. With the read pending or failed, neither click may open
/// this Mac's localhost or ask for a tunnel. The link must still underline and a refusal must explain the wait.
#[gpui::test]
fn a_loopback_click_needs_a_successful_tunnel_read(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    // Keep the link clear of the failure notice and the previous click's explanation.
    h.attach(snapshot(
        vec![DirectAgentOutput::AssistantTextDelta {
            text: format!("1\n\n2\n\n3\n\n4\n\n5\n\n6\n\n{LOOPBACK_URL}"),
        }],
        None,
        Vec::new(),
    ));
    let (row, on) = (1..64)
        .find_map(|row| {
            h.read(|view, _| view.links.link_point(row, 0))
                .map(|on| (row, on))
        })
        .expect("the reply shows its loopback address");
    h.rest_on(on);
    assert!(h.points_at(row));
    let (read, _) = test_support::one_command(
        &mut h.helm,
        farhelm_helm_client::Method::Get,
        "/api/sessions/s1/tunnels",
    );
    for failed in [false, true] {
        if failed {
            h.helm
                .reply(read, 404, Some(serde_json::json!("no such session")));
            settle(h.cx);
            assert_eq!(h.notice_label().as_deref(), Some("no such session"));
            assert!(
                on.y > test_support::bounds(h.cx, crate::terminal::tunnels::NOTICE_ID).bottom()
            );
        }
        for modifiers in [Modifiers::none(), cmd()] {
            assert_eq!(h.hint(), None);
            h.cx.simulate_mouse_down(on, MouseButton::Left, modifiers);
            assert!(h.read(|view, _| view.links.pressing()));
            assert_eq!(h.refusal(), None, "the previous refusal cleared");
            h.cx.simulate_mouse_up(on, MouseButton::Left, modifiers);
            settle(h.cx);
            assert_eq!(
                h.refusal().as_deref(),
                Some(
                    "Farhelm couldn't tell whether the session is on this Mac. Move the pointer away and hover again."
                )
            );
            assert!(h.cx.debug_bounds("prompt").is_none());
            assert_eq!(h.helm.commands(), []);
            assert_eq!(h.cx.opened_url(), None);
        }
    }
}

/// A tunnel offer first seen during a Cmd-click cannot authorize that press. With consent already given, a
/// mistaken tunnel would send the command immediately, and a mistaken direct open would reach the local browser.
#[gpui::test]
fn a_tunnel_reply_after_a_transcript_press_cannot_authorize_the_click(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.tunnel_consent(true);
    let on = h.loopback_reply();
    h.rest_on(on);
    assert_eq!(h.hint(), None);
    h.cx.simulate_mouse_down(on, MouseButton::Left, cmd());
    assert!(h.read(|view, _| view.links.pressing()));
    h.answer_tunnel_read(true);
    h.cx.simulate_mouse_up(on, MouseButton::Left, cmd());
    settle(h.cx);
    assert!(
        h.refusal()
            .unwrap()
            .contains("whether the session is on this Mac")
    );
    assert!(h.cx.debug_bounds("prompt").is_none());
    assert_eq!(h.helm.commands(), []);
    assert_eq!(h.cx.opened_url(), None);
}

/// Pressing Cmd can itself draw the first offer. With consent already given, neither a plain click nor
/// a Cmd-click would ask before opening a page, so both must wait for presentation.
#[gpui::test]
fn both_clicks_need_the_first_tunnel_hint_to_have_been_shown(cx: &mut TestAppContext) {
    for modifiers in [Modifiers::none(), cmd()] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.tunnel_consent(true);
        let on = h.draw_tunnel_offer();
        h.assert_early_press_refused(on, modifiers);
        app.quit();
    }
}

/// A re-read can change the host named in a still-open panel. A press on the original offer cannot stand in
/// for a click on the new one, even though the printed address is identical.
#[gpui::test]
fn a_changed_tunnel_hint_invalidates_a_transcript_press(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.tunnel_offered();
    h.cx.simulate_mouse_down(on, MouseButton::Left, cmd());
    assert!(h.read(|view, _| view.links.pressing()));
    h.tunnel_consent(true);
    h.answer_tunnel_read_naming(true, "devbox");
    h.cx.simulate_mouse_up(on, MouseButton::Left, cmd());
    settle(h.cx);
    assert!(h.refusal().unwrap().contains("destination changed"));
    assert!(h.cx.debug_bounds("prompt").is_none());
    assert_eq!(h.helm.commands(), []);
    assert_eq!(h.cx.opened_url(), None);
}

/// Why: R-EAST9 and R-Z6HX9 (the maintainer's decision superseding approval 17): a remote session's `localhost` in a
/// directly integrated agent's reply is not this Mac's, so the hover must say whose port it is and offer the tunnel a
/// terminal offers, while a plain click keeps opening the address here, as the hover says.
///
/// Spec: on a Mac, hovering the reply's loopback address reads the session's tunnels once; once the helm says the
/// host is remote, the destination display shows the terminal's tunnel hint; a plain click opens the address unchanged
/// and asks the helm nothing.
#[gpui::test]
fn a_remote_loopback_address_offers_a_tunnel_and_a_plain_click_opens_it_here(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.on_a_mac();
    let on = h.loopback_reply();
    assert_eq!(h.helm.commands(), [], "nothing is read before a hover");
    h.rest_on(on);
    h.answer_tunnel_read(true);
    assert!(
        test_support::drawn(h.cx, "terminal-link-disclosure"),
        "a display, for a printed address"
    );
    assert_eq!(h.hint().as_deref(), Some(LOOPBACK_HINT));
    test_support::show_next_frame(h.cx);
    h.click_at(on);
    assert_eq!(h.cx.opened_url().as_deref(), Some(LOOPBACK_URL));
    assert_eq!(h.helm.commands(), [], "a plain click asks the helm nothing");
}

/// **Why** Losing a tunnel offer to percent encoding would turn Cmd-click into a local open.
///
/// **Spec** A 4096-byte printed address still gets the offer when its serialization is longer. A roomy
/// window shows the whole target and Cmd-click sends the printed address to the helm. In a window too
/// short for the display, the display can only be drawn over the pointer, so it is held back (R-8CCXS), and
/// either click opens nothing and is refused as not visible.
#[test]
fn a_tunnel_at_the_printed_byte_limit_needs_the_whole_encoded_display() {
    // Use a link that would fit the terminal's 2048-unit search too, so the same text qualifies in both.
    let printed = format!("http://localhost:5173/{}", "€".repeat(1358));
    let encoded = format!("http://localhost:5173/{}", "%E2%82%AC".repeat(1358));
    assert_eq!(printed.len(), 4096);
    assert!(printed.encode_utf16().count() < 2048);
    assert!(encoded.len() > 4096);

    for (clipped, modifiers) in [(false, cmd()), (true, Modifiers::none()), (true, cmd())] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            let (width, height) = if clipped {
                (960., 600.)
            } else {
                (2400., 1800.)
            };
            h.cx.simulate_resize(gpui::size(px(width), px(height)));
            h.on_a_mac();
            h.tunnel_consent(true);
            let on = h.reply_printing(&[&printed])[0];
            h.rest_on(on);
            assert!(h.points_at(0));
            h.answer_tunnel_read(true);
            test_support::show_next_frame(h.cx);
            let view = h.view.clone();
            if clipped {
                // Taller than the window, the display was pushed back over the pointer and held back, so the
                // press reaches the link and finds no display.
                assert!(
                    h.read(|view, _| view.links.held_back()),
                    "the display drawn over the pointer is held back"
                );
                assert!(!test_support::drawn(h.cx, "terminal-link-disclosure"));
                assert_eq!(
                    h.hover_visibility(),
                    Err(crate::terminal::disclosure::Hidden::NotVisible)
                );
                h.click_with(on, modifiers);
                assert_eq!(h.cx.opened_url(), None);
                assert!(h.helm.commands().is_empty());
                assert_eq!(h.refusal().as_deref(), Some(NOT_VISIBLE));
                return;
            }
            let panel = test_support::bounds(h.cx, "terminal-link-disclosure");
            let (area, visibility) = h.cx.update(|window, cx| {
                (
                    crate::desktop::linux_title_bar::content_area(window),
                    view.read(cx).links.hover_visibility(window, cx),
                )
            });
            assert_eq!(visibility, Ok(()), "{panel:?} in {area:?}");
            assert_eq!(h.hint().as_deref(), Some(LOOPBACK_HINT));
            // Some of the transcript itself can wrap behind the display. Count only the display's own text.
            let target = test_support::bounds(h.cx, "terminal-link-disclosure-target");
            let painted: String = crate::session_list::tests::texts_within(
                &test_support::frame(h.cx),
                "terminal-link-disclosure",
            )
            .into_iter()
            .filter(|line| target.contains(&line.bounds.center()))
            .map(|line| line.text.to_string())
            .collect();
            assert_eq!(painted, encoded);
            h.click_with(on, modifiers);
            assert_eq!(h.cx.opened_url(), None);
            let (_, body) = test_support::one_command(
                &mut h.helm,
                farhelm_helm_client::Method::Post,
                "/api/sessions/s1/tunnels/open",
            );
            assert_eq!(body, serde_json::json!({ "url": printed }));
        });
    }
}

/// **Why** Resolving `..` can shrink a URL enough to offer a tunnel the helm would refuse.
///
/// **Spec** A 4097-byte address with a short serialization gets no tunnel offer. An ordinary click
/// still opens the parsed browser target.
#[test]
fn a_shorter_serialization_cannot_qualify_an_overlong_link_for_a_tunnel() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.on_a_mac();
        let printed = format!("http://localhost:5173/{}/../end", "€".repeat(1356));
        assert_eq!(printed.len(), 4097);
        let on = h.reply_printing(&[&printed])[0];
        h.rest_on(on);
        assert!(h.points_at(0));
        assert!(h.helm.commands().is_empty());
        assert_eq!(h.hint(), None);
        h.click_at(on);
        assert_eq!(
            h.cx.opened_url().as_deref(),
            Some("http://localhost:5173/end")
        );
        assert!(h.helm.commands().is_empty());
    });
}

/// **Why** A loopback address cut short at a style change could offer a tunnel to the wrong port.
///
/// **Spec** An escape touching either edge across styles leaves the address inert even with consent. The clean
/// address on the next line offers the full port, and Cmd-click sends the whole address to the helm.
#[gpui::test]
fn a_cmd_click_needs_the_whole_unescaped_markdown_address(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.tunnel_consent(true);
    h.attach(snapshot(
        vec![DirectAgentOutput::AssistantTextDelta {
            text: format!(
                "# **{LOOPBACK_URL}**\u{202e}\n# \u{202e}`{LOOPBACK_URL}`\n# **http://localhost**:5173/app?x=1"
            ),
        }],
        None,
        Vec::new(),
    ));
    let escaped = h.row_bounds(&format!("{LOOPBACK_URL}<U+202E>"));
    h.row_bounds(&format!("<U+202E>{LOOPBACK_URL}"));
    let clean = h.row_bounds(LOOPBACK_URL);
    for row in [0, 1] {
        assert!(
            h.read(|view, _| view.links.link_point(row, 0)).is_none(),
            "row {row} touches an escape"
        );
    }
    // The first and last headings begin with the same bold address. Aim at its first glyph in both.
    let on = h.link_point(2, 0);
    let blocked = escaped.origin + (on - clean.origin);
    assert!(escaped.contains(&blocked));
    h.rest_on(blocked);
    assert!(!h.points_at(0));
    h.click_with(blocked, cmd());
    assert!(h.helm.commands().is_empty());
    assert_eq!(h.cx.opened_url(), None);

    h.rest_on(on);
    h.answer_tunnel_read(true);
    assert_eq!(h.hint().as_deref(), Some(LOOPBACK_HINT));
    test_support::show_next_frame(h.cx);
    h.click_with(on, cmd());
    let open = h.helm.commands();
    assert_eq!(
        open.iter()
            .map(|c| (c.path.as_str(), c.body.clone()))
            .collect::<Vec<_>>(),
        [(
            "/api/sessions/s1/tunnels/open",
            Some(serde_json::json!({ "url": LOOPBACK_URL }))
        )]
    );
    assert_eq!(h.cx.opened_url(), None);
}

/// Why: R-EAST9 and R-Z0J91: the first tunnel waits for the user to accept R-NM54E's warning, the consent being the
/// helm's shared preference, and the helm, not the app, opens the browser at the tunnel's own address. The transcript's
/// Cmd-click must go through exactly that path, as a terminal's does (R-KJ5VF), not around it.
///
/// On a Mac without consent, Cmd-click asks above the approval cards and sends nothing. The dialog exposes the
/// whole warning to a screen reader before Allow. Allow saves `tunnel_consent: true`. The helm's push of the saved
/// preference opens nothing. Once the save is answered, the address goes to the helm's open route. Nothing opens
/// in the app, and the tunnels are read again once the open answers.
#[gpui::test]
fn a_cmd_click_asks_the_warning_then_opens_the_tunnel_through_the_helm(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.tunnel_offered();
    h.click_with(on, cmd());
    assert!(
        h.cx.debug_bounds("prompt").is_some(),
        "the warning asks first"
    );
    let raised =
        h.cx.update(|window, cx| crate::layers::top_is_above_approval_region(window, cx));
    assert!(raised, "with its box drawn above the approval cards");
    assert_eq!(
        h.helm.commands(),
        [],
        "and nothing is sent before it is answered"
    );
    crate::terminal::tunnels::assert_accessible_warning(h.cx);
    click(h.cx, "prompt-confirm");
    let save = h.helm.commands();
    assert_eq!(
        save.iter()
            .map(|c| (c.method, c.path.as_str(), c.body.clone()))
            .collect::<Vec<_>>(),
        [(
            farhelm_helm_client::Method::Put,
            "/api/preferences",
            Some(serde_json::json!({ "tunnel_consent": true }))
        )],
        "Allow saves consent"
    );
    // The helm pushes the saved preference before it answers the save (R-6XCCZ). The push alone opens nothing: the
    // open waits for the save's answer.
    h.tunnel_consent(true);
    let pushed = h.helm.commands();
    assert_eq!(
        pushed
            .iter()
            .map(|c| (c.method, c.path.as_str()))
            .collect::<Vec<_>>(),
        [(farhelm_helm_client::Method::Get, "/api/sessions/s1/tunnels")],
        "the pushed consent makes the listing stale, so it is read again; it opens nothing"
    );
    h.helm.reply(save[0].id, 204, None);
    settle(h.cx);
    let open = h.helm.commands();
    // Any tunnel read the push started is answered in its lane's order (after the save, ahead of the open), so the
    // read counted at the end is the one the open itself brings. `commands` hands each command out once, so the push's
    // reads are the ones taken above.
    for read in pushed
        .iter()
        .filter(|c| c.method == farhelm_helm_client::Method::Get)
    {
        h.helm.reply(
            read.id,
            200,
            Some(serde_json::json!({
                "available": true,
                "host_name": "build-box",
                "consent": true,
                "tunnels": [],
            })),
        );
    }
    settle(h.cx);
    assert_eq!(
        open.iter()
            .map(|c| (c.method, c.path.as_str(), c.body.clone()))
            .collect::<Vec<_>>(),
        [(
            farhelm_helm_client::Method::Post,
            "/api/sessions/s1/tunnels/open",
            Some(serde_json::json!({ "url": LOOPBACK_URL }))
        )],
        "then the address goes to the helm"
    );
    h.helm.reply(
        open[0].id,
        200,
        Some(serde_json::json!({
            "tunnel": { "id": "t1", "local_port": 54321, "remote_port": 5173 },
            "url": "http://127.0.0.1:54321/app?x=1",
        })),
    );
    settle(h.cx);
    assert_eq!(
        h.cx.opened_url(),
        None,
        "the helm opened the browser, not the app"
    );
    assert_eq!(
        h.helm
            .commands()
            .iter()
            .map(|c| (c.method, c.path.clone()))
            .collect::<Vec<_>>(),
        [(
            farhelm_helm_client::Method::Get,
            "/api/sessions/s1/tunnels".to_string()
        )],
        "and the tunnels are read again"
    );
    assert!(!h.notice_drawn(), "nothing failed");
}

impl Harness<'_> {
    /// On a Mac without consent, Cmd-click the offered address at `on` and press the warning's Allow: the id of the
    /// consent save Allow sent, with the premises checked (the warning asked, and Allow sent exactly that save).
    fn allow_tunnels(&mut self, on: gpui::Point<gpui::Pixels>) -> u64 {
        self.click_with(on, cmd());
        assert!(
            self.cx.debug_bounds("prompt").is_some(),
            "the premise: the Cmd-click asked the warning"
        );
        click(self.cx, "prompt-confirm");
        let save = self.helm.commands();
        assert_eq!(
            save.iter()
                .map(|c| (c.method, c.path.as_str(), c.body.clone()))
                .collect::<Vec<_>>(),
            [(
                farhelm_helm_client::Method::Put,
                "/api/preferences",
                Some(serde_json::json!({ "tunnel_consent": true }))
            )],
            "the premise: Allow sent the consent save"
        );
        save[0].id
    }

    /// The words of a refused consent save, as the warning draws them inside itself, when it does.
    fn consent_refusal(&mut self) -> Option<String> {
        test_support::label(self.cx, crate::terminal::tunnels::CONSENT_REFUSAL_ID)
    }

    /// Store the consent save `save` as the helm does (its push of the stored preference, then its answer, R-6XCCZ) and
    /// answer any tunnel read the push made due, so the commands left are the ones the stored save brought.
    fn store_consent(&mut self, save: u64) -> Vec<farhelm_helm_client::fake::FakeCommand> {
        self.tunnel_consent(true);
        let pushed = self.helm.commands();
        self.helm.reply(save, 204, None);
        settle(self.cx);
        let after = self.helm.commands();
        for read in pushed
            .iter()
            .filter(|c| c.method == farhelm_helm_client::Method::Get)
        {
            self.helm.reply(
                read.id,
                200,
                Some(serde_json::json!({
                    "available": true,
                    "host_name": "build-box",
                    "consent": true,
                    "tunnels": [],
                })),
            );
        }
        settle(self.cx);
        after
    }
}

/// Why: R-GYPW2 and R-0GZCQ: Allow's consent save can fail, and a dialog must not close as though it succeeded. The
/// warning is the one place the user is deciding about tunnels, so the helm's reason belongs inside it, with Allow
/// ready to press again, rather than in a notice over the transcript after the warning has gone (the transcript's
/// Cmd-click shares the terminal's warning, R-KJ5VF). A refused save must open nothing: consent is off until the helm
/// stores it (R-Z0J91).
///
/// Spec: on a Mac without consent, Cmd-click and Allow send the consent save; while it is out the warning stays up and
/// a second Allow sends nothing. The helm refuses it: the warning stays up with the helm's words inside it, focus stays
/// on the re-armed Allow (the second press was input on the busy warning, which counts as moving on, R-53Q3V), nothing
/// is opened and the session's tunnel notice holds nothing.
/// Allow again sends a second save; once the helm stores it the warning closes and the address goes to the helm's open
/// route as printed.
#[gpui::test]
fn a_refused_consent_save_shows_in_the_warning_and_allow_tries_again(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.tunnel_offered();
    let save = h.allow_tunnels(on);
    assert!(
        h.cx.debug_bounds("prompt").is_some(),
        "the warning stays up while its save is out"
    );
    click(h.cx, "prompt-confirm");
    assert_eq!(h.helm.commands(), [], "a second Allow waits for the first");

    h.helm
        .reply(save, 500, Some(serde_json::json!("the store is read-only")));
    settle(h.cx);
    test_support::redraw(h.cx);
    assert!(
        h.cx.debug_bounds("prompt").is_some(),
        "a refused save leaves the warning up"
    );
    assert_eq!(
        h.consent_refusal().as_deref(),
        Some("the store is read-only"),
        "with the helm's words inside it"
    );
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some("prompt-confirm"),
        "and focus left on the re-armed Allow, as the second press counts as moving on"
    );
    assert_eq!(h.helm.commands(), [], "nothing is opened");
    assert_eq!(h.cx.opened_url(), None);
    assert_eq!(h.tunnel_notice(), None, "and nothing goes to the notice");
    assert!(!h.notice_drawn());

    click(h.cx, "prompt-confirm");
    let retry = h.helm.commands();
    assert_eq!(
        retry
            .iter()
            .map(|c| (c.path.as_str(), c.body.clone()))
            .collect::<Vec<_>>(),
        [(
            "/api/preferences",
            Some(serde_json::json!({ "tunnel_consent": true }))
        )],
        "Allow is armed again and saves again"
    );
    let open = h.store_consent(retry[0].id);
    assert!(
        h.cx.debug_bounds("prompt").is_none(),
        "the stored save closes the warning"
    );
    assert_eq!(
        open.iter()
            .map(|c| (c.method, c.path.as_str(), c.body.clone()))
            .collect::<Vec<_>>(),
        [(
            farhelm_helm_client::Method::Post,
            "/api/sessions/s1/tunnels/open",
            Some(serde_json::json!({ "url": LOOPBACK_URL }))
        )],
        "and the address goes to the helm"
    );
}

/// Why: R-CJBKS and R-PT006: the warning is about the session's tunnel state, so it closes, unanswered, when the user
/// leaves the session and its views go, even with Allow's save out. That save still runs to its answer under the
/// preferences key, but the Allow was given for a warning that is gone, so a stored save must not open a tunnel for
/// a session the user has left.
///
/// Spec: on a Mac without consent, Cmd-click and Allow send the consent save; with a view of session s2 shown in place
/// of s1's, s1's view is gone and the warning closes; the helm then stores the save, and no open is sent for s1.
#[gpui::test]
fn a_warning_closed_with_its_session_mid_save_opens_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.tunnel_offered();
    let save = h.allow_tunnels(on);
    let old = h.view.downgrade();
    h.show_other_session("s2");
    assert!(
        h.cx.update(|_, _| old.upgrade().is_none()),
        "the premise: s1's view is gone"
    );
    assert!(
        h.cx.debug_bounds("prompt").is_none(),
        "the warning closed with s1's tunnel state"
    );
    let after = h.store_consent(save);
    assert!(
        after
            .iter()
            .all(|c| c.path != "/api/sessions/s1/tunnels/open"),
        "the stored save opens nothing: {:?}",
        after.iter().map(|c| c.path.as_str()).collect::<Vec<_>>()
    );
    assert_eq!(h.cx.opened_url(), None);
}

/// Why: R-CJBKS: what follows a stored consent save runs only while the warning that asked it is still up. Leaving the
/// session also drops the tunnel state the open would go to ([`a_warning_closed_with_its_session_mid_save_opens_nothing`]),
/// so that test cannot tell this rule from the state's own absence. Here the warning's layer is closed the way its
/// subject going or a reset closes it, while the session's tunnel state lives on: an Allow for a warning that is gone
/// still must not open a tunnel.
///
/// Spec: on a Mac without consent, Cmd-click and Allow send the consent save; the warning's layer is closed from
/// outside while the transcript stays shown; the helm then stores the save, and no open is sent.
#[gpui::test]
fn a_warning_closed_from_outside_mid_save_opens_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.tunnel_offered();
    let save = h.allow_tunnels(on);
    let warning =
        h.cx.update(|window, cx| crate::layers::top_layer(window, cx))
            .expect("the premise: the warning is the top layer");
    h.cx.update(|window, cx| crate::layers::close(warning, window, cx));
    settle(h.cx);
    assert!(
        h.cx.debug_bounds("prompt").is_none(),
        "the premise: the warning closed"
    );
    let after = h.store_consent(save);
    assert!(
        after
            .iter()
            .all(|c| c.path != "/api/sessions/s1/tunnels/open"),
        "the stored save opens nothing: {:?}",
        after.iter().map(|c| c.path.as_str()).collect::<Vec<_>>()
    );
    assert_eq!(h.cx.opened_url(), None);
}

/// Why: R-Z0J91 makes consent one shared preference, so once given anywhere a Cmd-click needs no second warning; and
/// R-0GZCQ and R-14Z7Z want a failed open shown in a notice that a later read does not put away, which the transcript
/// lacked until now (R-CZFGC shares the terminal's tunnels, so it must show their notice too).
///
/// Spec: on a Mac, with consent pushed, a Cmd-click on an address offered a tunnel sends the open with no warning; the
/// helm's refusal shows in the tunnel notice over the transcript, in the helm's words, and stays after the re-read
/// succeeds; Dismiss puts it away.
#[gpui::test]
fn with_consent_a_cmd_click_opens_at_once_and_a_refusal_shows_until_dismissed(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.tunnel_consent(true);
    let on = h.tunnel_offered();
    h.click_with(on, cmd());
    assert!(
        h.cx.debug_bounds("prompt").is_none(),
        "no warning once consent is given"
    );
    let open = h.helm.commands();
    assert_eq!(
        open.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(),
        ["/api/sessions/s1/tunnels/open"]
    );
    h.helm.reply(
        open[0].id,
        409,
        Some(serde_json::json!("the helm is shutting down")),
    );
    settle(h.cx);
    test_support::redraw(h.cx);
    assert!(h.notice_drawn(), "the refusal shows over the transcript");
    assert_eq!(
        h.notice_label().as_deref(),
        Some("the helm is shutting down"),
        "in the helm's words"
    );
    h.answer_tunnel_read(true);
    assert!(h.notice_drawn(), "a successful read after it leaves it up");
    let dismiss = test_support::center(h.cx, "terminal-tunnel-notice-dismiss");
    h.rest_on(dismiss);
    click(h.cx, "terminal-tunnel-notice-dismiss");
    settle(h.cx);
    test_support::redraw(h.cx);
    assert!(!h.notice_drawn(), "Dismiss puts it away");
    assert_eq!(h.tunnel_notice(), None);
}

impl Harness<'_> {
    /// Show a view of the session filed under `key` in the pane in place of this one, as the session view does when the
    /// user chooses another session: the view shown before is dropped with the harness's handle on it. The new view
    /// opens its stream into a slot of its own; [`Harness::remount`] brings `s1` back.
    fn show_other_session(&mut self, key: &str) {
        let (pane, session) = (self.pane.clone(), self.session.clone());
        let view = self.cx.update(|_, cx| {
            let metrics = CellMetrics::measure(text_size::current(cx), cx).unwrap();
            let target = DirectAgentTarget {
                session: key.into(),
                lease: AttachmentLease::new(),
            };
            let view = cx.new(|cx| {
                DirectAgentView::new(&session, target, metrics, opener(Opened::default()), cx)
            });
            pane.update(cx, |pane, cx| {
                pane.view = view.clone();
                cx.notify();
            });
            view
        });
        self.view = view;
        test_support::redraw(self.cx);
    }
}

/// Why: the transcript shares the terminal's tunnel notice (R-CZFGC), so it must keep the terminal's promise across a
/// session switch too: a tunnel open the user sent from the transcript and the helm refused after they chose another
/// session is shown when they come back, not lost with the view that sent it (R-14Z7Z, R-97RYH).
///
/// Spec: on a Mac, with consent pushed, a Cmd-click on an address offered a tunnel sends the open; with a view of
/// session s2 shown in place of s1's, the helm refuses it, and s2's tunnels hold no notice; a new view of s1, made
/// on return, draws the refusal in the helm's words. s2's side is checked in its tunnel state, not its drawing: a view
/// of a session the listing does not hold may be inert, which hides any notice.
#[gpui::test]
fn a_tunnel_open_refused_after_switching_away_shows_in_the_transcript_on_return(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.tunnel_consent(true);
    let on = h.tunnel_offered();
    h.click_with(on, cmd());
    let open = h.helm.commands();
    assert_eq!(
        open.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(),
        ["/api/sessions/s1/tunnels/open"],
        "the premise: the Cmd-click asked for a tunnel"
    );
    let old = h.view.downgrade();
    h.show_other_session("s2");
    assert!(
        h.cx.update(|_, _| old.upgrade().is_none()),
        "the premise: s1's view is gone"
    );
    h.helm.reply(
        open[0].id,
        409,
        Some(serde_json::json!("the helm is shutting down")),
    );
    settle(h.cx);
    assert_eq!(h.tunnel_notice(), None, "s2's tunnels hold nothing of s1's");

    h.remount();
    assert_eq!(
        h.notice_label().as_deref(),
        Some("the helm is shutting down"),
        "the view made on return shows the refusal"
    );
}

/// Why: the tunnel gesture is a Cmd-click with no other modifier (R-EAST9, R-99F5K; the maintainer chose ⌘-click over
/// the TODO's Shift-click, matching terminals): Cmd with Shift, Option or fn means something else or nothing, and such
/// a click opens the address as printed on this Mac (R-99F5K), as the hint's plain click does. A transcript that
/// tunneled on those would disagree with a terminal (R-KJ5VF).
///
/// Cmd+Control is left out on purpose. The Mac backend turns every Control-left press and release into a right-button
/// event with Control cleared (`vendor/gpui-pre-macos/src/window.rs`), so on a real Mac that chord never reaches the
/// view as a primary click: the test platform does no such translation, and an earlier version of this test claimed
/// a Cmd+Control-click opened the address, which a Mac never does.
/// [`the_tunnel_gesture_is_not_cmd_with_control`] covers the gesture rule for that chord directly, and
/// [`a_secondary_click_with_cmd_on_an_offered_address_does_nothing`] covers what the Mac really delivers.
///
/// Spec: on a Mac, with consent pushed, Cmd+Shift, Cmd+Option and Cmd+fn primary clicks, each on an address of its own
/// offered a tunnel, each open that address as printed, ask no warning and send the helm nothing.
#[gpui::test]
fn cmd_with_another_modifier_opens_the_address_as_printed(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.tunnel_consent(true);
    h.on_a_mac();
    let urls: Vec<String> = (1..=3)
        .map(|n| format!("http://localhost:5173/{n}"))
        .collect();
    let points = h.reply_printing(&urls.iter().map(String::as_str).collect::<Vec<_>>());
    h.rest_on(points[0]);
    h.answer_tunnel_read(true);
    for (index, (name, modifiers)) in [
        (
            "Cmd+Shift",
            Modifiers {
                shift: true,
                ..cmd()
            },
        ),
        ("Cmd+Option", Modifiers { alt: true, ..cmd() }),
        (
            "Cmd+fn",
            Modifiers {
                function: true,
                ..cmd()
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let on = points[index];
        h.rest_on(on);
        assert_eq!(
            h.hint().as_deref(),
            Some(LOOPBACK_HINT),
            "the premise: {name}'s address is offered a tunnel"
        );
        test_support::show_next_frame(h.cx);
        h.click_with(on, modifiers);
        assert_eq!(
            h.cx.opened_url().as_deref(),
            Some(urls[index].as_str()),
            "{name} opens its address as printed"
        );
        assert!(h.cx.debug_bounds("prompt").is_none(), "{name} asks nothing");
        assert_eq!(h.helm.commands(), [], "{name} sends the helm nothing");
    }
}

/// Why: a transcript link acts only on one primary press and its matching release (R-NFHM0), so the link gestures of
/// R-99F5K and R-EAST9 are primary clicks (R-765KA). A Cmd+Control-click reaches the view on a Mac as a right-button
/// press and release with Cmd still held and Control cleared; that secondary click is none of those gestures, and it
/// must neither open the address on this Mac nor start a tunnel. Two separate checks keep it inert today (the rows
/// hear only the primary button, and a release of any other button cancels a pending press), so this test fails only
/// once both stop holding. The press recording its display's visibility only for the primary button would then still
/// keep the click from opening anything, but as a refused click, which the test also catches.
///
/// Spec: on a Mac, with consent pushed and an address offered a tunnel, a right-button press and release with Cmd held
/// asks nothing, explains no refusal, sends the helm nothing and opens nothing; a plain primary click on the same
/// address afterwards opens it as printed, so the address was live and the secondary click was what did nothing.
#[gpui::test]
fn a_secondary_click_with_cmd_on_an_offered_address_does_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.tunnel_consent(true);
    let on = h.tunnel_offered();

    // The buttons and modifiers the Mac backend delivers for a Cmd+Control-click. The test platform does no
    // translation, so the test sends the translated events itself.
    h.cx.simulate_mouse_down(on, MouseButton::Right, cmd());
    h.cx.simulate_mouse_up(on, MouseButton::Right, cmd());
    settle(h.cx);
    test_support::redraw(h.cx);
    assert!(h.cx.debug_bounds("prompt").is_none(), "it asks nothing");
    assert_eq!(h.refusal(), None, "explains no refused click");
    assert_eq!(h.helm.commands(), [], "sends the helm nothing");
    assert_eq!(h.cx.opened_url(), None, "and opens nothing");

    test_support::show_next_frame(h.cx);
    h.click_with(on, Modifiers::none());
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some(LOOPBACK_URL),
        "a plain click on the same address still opens it as printed"
    );
    assert_eq!(h.helm.commands(), [], "without the helm");
}

/// Why: Control never belongs to the tunnel gesture, which is Cmd with no other modifier (R-99F5K). On a Mac the native
/// event path already turns a Cmd+Control-click into a secondary click before the view sees it, so no transcript test
/// can reach this case through input; the rule itself must still refuse the chord in case a platform ever delivers it
/// as a primary click.
///
/// Spec: on a Mac, Cmd alone is the tunnel gesture and Cmd with Control is not.
#[test]
fn the_tunnel_gesture_is_not_cmd_with_control() {
    use crate::terminal::tunnels::is_open_gesture;
    use farhelm_input_mapping::Platform;
    assert!(
        is_open_gesture(cmd(), Platform::Mac),
        "the premise: Cmd alone is the gesture"
    );
    assert!(!is_open_gesture(
        Modifiers {
            control: true,
            ..cmd()
        },
        Platform::Mac
    ));
}

impl Harness<'_> {
    /// On a Mac, with consent pushed, the offered address's display drawn and then pushed past the window's edge, so the
    /// next click on it meets a display the user could not read; the point on the address.
    ///
    /// Nothing may draw a frame between the push and the click: a frame repaints the display where it really is, in
    /// full view, and the click would then open. So the premise is checked before the push.
    fn offered_but_hidden(&mut self) -> gpui::Point<gpui::Pixels> {
        self.tunnel_consent(true);
        let on = self.tunnel_offered();
        assert_eq!(self.refusal(), None, "the premise: no refusal is up yet");
        let view = self.view.clone();
        self.cx
            .update(|_, cx| view.read(cx).links.push_display_off_screen());
        on
    }

    /// The words of the refused click's explanation drawn over the transcript, when one is.
    fn refusal(&mut self) -> Option<String> {
        test_support::frame(self.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(super::links::REFUSAL_ID))
            .and_then(|node| node.label.map(|label| label.to_string()))
    }
}

/// The explanation a click on a link whose display ran past the window's edge gets, the terminal's own words.
const NOT_VISIBLE: &str = crate::terminal::disclosure::Hidden::NotVisible.link_words();

/// Why: R-7RPY1: the hover is what tells the user that a remote session's `localhost` is someone else's port, so, as
/// in a terminal, a click on such an address counts only once that display could be read; a click while it was cut
/// off would open a page the user was never told about.
///
/// Spec: on a Mac, with consent pushed, once the display is drawn, a plain click while it sits past the window's edge
/// opens nothing and draws the terminal's "not visible" explanation over the transcript.
#[gpui::test]
fn a_remote_loopback_click_is_refused_while_its_display_is_not_visible(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.offered_but_hidden();
    h.click_at(on);
    assert_eq!(h.cx.opened_url(), None, "the click opens nothing");
    assert_eq!(h.refusal().as_deref(), Some(NOT_VISIBLE), "and says why");
}

/// Why: R-7RPY1, as for a plain click: a Cmd-click on an address whose display was cut off would open a tunnel to a
/// port the user was never told about. Its own harness, because a refusal's line stays up until the next press, so a
/// Cmd-click after a plain click's refusal could pass on the earlier line.
///
/// Spec: on a Mac, with consent pushed, once the display is drawn, a Cmd-click while it sits past the window's edge
/// asks no warning, sends the helm nothing, opens nothing, and draws the terminal's "not visible" explanation.
#[gpui::test]
fn a_remote_loopback_cmd_click_is_refused_while_its_display_is_not_visible(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    let on = h.offered_but_hidden();
    h.click_with(on, cmd());
    assert!(
        h.cx.debug_bounds("prompt").is_none(),
        "a Cmd-click asks nothing"
    );
    assert_eq!(h.helm.commands(), [], "and sends nothing");
    assert_eq!(h.cx.opened_url(), None, "and opens nothing");
    assert_eq!(
        h.refusal().as_deref(),
        Some(NOT_VISIBLE),
        "and is refused, saying why"
    );
}

/// Why: R-14Z7Z and R-99F5K: a refused link click's explanation and the session's tunnel notice report different
/// things, and a terminal stacks them so neither hides the other; an overlay that drew only one of them would hide a
/// tunnel failure, or the reason a click did nothing, whenever both are up.
///
/// Spec: on a Mac, with consent pushed and the tunnel notice holding a refused open, a plain click on a second loopback
/// address whose display sits past the window's edge draws its refusal; both are drawn in the same frame, the notice
/// below the refusal, each with its own words.
#[gpui::test]
fn a_link_refusal_and_the_tunnel_notice_are_drawn_together(cx: &mut TestAppContext) {
    const OTHER: &str = "http://127.0.0.1:8080/";
    let mut h = harness(cx);
    h.tunnel_consent(true);
    h.on_a_mac();
    // The second address sits rows below the first: the notice covers the transcript's top rows, and nothing under it
    // takes a hover.
    h.attach(snapshot(
        vec![DirectAgentOutput::AssistantTextDelta {
            text: format!("serving {LOOPBACK_URL}\n\n1\n\n2\n\n3\n\n4\n\n5\n\n6\n\nand {OTHER}"),
        }],
        None,
        Vec::new(),
    ));
    let first = h.link_point(0, 0);
    let second = (1..64)
        .find_map(|row| h.read(|view, _| view.links.link_point(row, 0)))
        .expect("the premise: the second address is on a later row");
    h.rest_on(first);
    h.answer_tunnel_read(true);
    test_support::show_next_frame(h.cx);
    h.refused_tunnel(first);
    assert_eq!(
        h.notice_label().as_deref(),
        Some("the helm is shutting down"),
        "the premise: the notice is up"
    );
    let notice =
        h.cx.debug_bounds(crate::terminal::tunnels::NOTICE_ID)
            .expect("the notice has bounds");
    assert!(
        second.y > notice.bottom(),
        "the premise: the second address is clear of the notice: {second:?}, notice {notice:?}"
    );
    h.rest_on(second);
    test_support::show_next_frame(h.cx);
    assert!(
        h.hint().is_some(),
        "the premise: the second display is open"
    );
    let view = h.view.clone();
    // No frame between the push and the click: a frame would repaint the display where it really is, in full view.
    h.cx.update(|_, cx| view.read(cx).links.push_display_off_screen());
    h.click_at(second);
    assert_eq!(
        h.cx.opened_url(),
        None,
        "the premise: the click was refused"
    );
    assert_eq!(
        h.refusal().as_deref(),
        Some(NOT_VISIBLE),
        "the refusal is drawn"
    );
    assert_eq!(
        h.notice_label().as_deref(),
        Some("the helm is shutting down"),
        "and so is the notice"
    );
    let refusal =
        h.cx.debug_bounds(super::links::REFUSAL_ID)
            .expect("the refusal has bounds");
    let notice =
        h.cx.debug_bounds(crate::terminal::tunnels::NOTICE_ID)
            .expect("the notice has bounds");
    assert!(
        notice.top() >= refusal.bottom(),
        "the notice sits below the refusal: refusal {refusal:?}, notice {notice:?}"
    );
}

/// Why: R-KJ5VF and R-99F5K: after a refused click a terminal keeps the link's display closed until the pointer reaches
/// another cell, so the refusal stands. The transcript used to reopen a refused web address's display at once under the
/// still pointer, and a second click there could open the address once whatever hid the first display went away,
/// without the user ever moving to read it.
///
/// Spec: on a Mac, with the offered address's display pushed past the window's edge, a click is refused as not visible;
/// with the pointer still in place, the next frames draw no display, and a second click opens nothing, asks the helm
/// nothing and is refused the same way. Moving off the link and back draws the display again, and a click then opens
/// the address.
#[gpui::test]
fn a_refused_loopback_address_stays_held_back_under_a_still_pointer(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.offered_but_hidden();
    h.click_at(on);
    assert_eq!(
        h.refusal().as_deref(),
        Some(NOT_VISIBLE),
        "the premise: the click was refused"
    );
    test_support::show_next_frame(h.cx);
    assert_eq!(h.hint(), None, "no display reopens under the still pointer");
    h.click_at(on);
    assert_eq!(h.cx.opened_url(), None, "a second click opens nothing");
    assert_eq!(h.helm.commands(), [], "and asks the helm nothing");
    assert_eq!(
        h.refusal().as_deref(),
        Some(NOT_VISIBLE),
        "and is refused again"
    );
    let transcript = test_support::bounds(h.cx, super::view::TRANSCRIPT_ID);
    let off = gpui::point(transcript.center().x, transcript.bottom() - px(4.));
    assert!(
        !h.read(|view, _| view.links.on_link(0, off)),
        "the premise: {off:?} is off the link"
    );
    h.rest_on(off);
    h.rest_on(on);
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.hint().as_deref(),
        Some(LOOPBACK_HINT),
        "hovering again shows the display"
    );
    h.click_at(on);
    assert_eq!(h.cx.opened_url().as_deref(), Some(LOOPBACK_URL));
}

/// Why: R-9XT34, R-NY7J3 and R-0GZCQ: a refused click's explanation and the file links' status line share one place, as
/// in a terminal, and the newer of the two must show. A save that finishes or fails after a refusal used to stay hidden
/// behind the refusal and went with it at the next press, so the user never learned where the file went or why it
/// failed; and the refusal left the older status underneath, to come back once the refusal went.
///
/// Spec: on a Mac, with a save of the reply's `notes/plan.md` under way, a refused click on the reply's loopback address
/// shows its explanation and clears the save's status line. When the save then finishes, the explanation goes and the
/// status line says where the file was saved.
#[gpui::test]
fn a_newer_file_status_replaces_a_link_refusal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.tunnel_consent(true);
    h.on_a_mac();
    h.attach(snapshot(
        vec![DirectAgentOutput::AssistantTextDelta {
            text: format!("serving {LOOPBACK_URL} from notes/plan.md"),
        }],
        None,
        Vec::new(),
    ));
    let (web, file) = (h.link_point(0, 0), h.link_point(0, 1));
    h.rest_on(file);
    let (_, answer) = h.file_check();
    answer.answer(Ok(ready_file("/work/notes/plan.md")));
    settle(h.cx);
    test_support::redraw(h.cx);
    h.click_at(file);
    let mut saves: Vec<_> = h
        .transfers
        .take()
        .into_iter()
        .filter_map(|transfer| match transfer {
            FakeTransfer::Download { answer, .. } => Some(answer),
            _ => None,
        })
        .collect();
    assert_eq!(saves.len(), 1, "the premise: the click started a save");
    assert!(
        h.read(|view, cx| view.links.file_status_pending(cx)),
        "the premise: the save's status line is up"
    );

    h.rest_on(web);
    h.answer_tunnel_read(true);
    test_support::show_next_frame(h.cx);
    let view = h.view.clone();
    h.cx.update(|_, cx| view.read(cx).links.push_display_off_screen());
    h.click_at(web);
    assert_eq!(h.refusal().as_deref(), Some(NOT_VISIBLE));
    assert!(
        !h.read(|view, cx| view.links.file_status_pending(cx)),
        "the refusal took the status line's place"
    );

    saves
        .remove(0)
        .answer(Ok(farhelm_helm_client::SavedDownload {
            path: "/home/u/Downloads/plan.md".into(),
            open: farhelm_helm_client::OpenOutcome::NotAsked,
        }));
    settle(h.cx);
    test_support::redraw(h.cx);
    assert_eq!(h.refusal(), None, "the newer status puts the refusal away");
    let status = test_support::label(h.cx, "terminal-file-message-line");
    assert!(
        status
            .as_deref()
            .is_some_and(|status| status.contains("/home/u/Downloads/plan.md")),
        "and says where the file went: {status:?}"
    );
}

/// Why: R-8CCXS and R-5V0FF, which the transcript shares by R-Z6HX9 and R-KJ5VF: a display taller than the room above
/// and below the pointer is pushed back over the pointer by the layer manager's clamp, so it hides the link it
/// describes. The transcript used to keep such a display open, and a click on the link landed on the display and did
/// nothing, with no word of what would help; a terminal holds the display back so the click reaches the link and is
/// refused with advice to enlarge the window.
///
/// Spec: with the real text system, a reply's `notes/plan.md` checked as a downloadable file whose resolved path is
/// some 2100 characters long is disclosed in full view in a 2400 by 1800 window, and the link is not held back there.
/// In a 520 by 300 window the same display is held back: none is drawn, and a click on the path saves nothing and is
/// refused with the file links' "not visible" words.
#[test]
fn a_file_display_drawn_over_its_pointer_is_held_back_and_a_click_explains_why() {
    for roomy in [true, false] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            let (width, height) = if roomy { (2400., 1800.) } else { (520., 300.) };
            h.cx.simulate_resize(gpui::size(px(width), px(height)));
            h.attach(snapshot(vec![reply_with_links()], None, Vec::new()));
            let on = h.link_point(0, 1);
            h.rest_on(on);
            let (_, answer) = h.file_check();
            answer.answer(Ok(ready_file(&format!(
                "/work/{}plan.md",
                "deep/".repeat(420)
            ))));
            settle(h.cx);
            test_support::redraw(h.cx);
            test_support::show_next_frame(h.cx);
            let held = h.read(|view, _| view.links.held_back());
            if roomy {
                assert!(!held, "the control: a roomy window shows the display");
                assert!(test_support::drawn(h.cx, FILE_DISCLOSURE));
                return;
            }
            assert!(held, "the display drawn over the pointer is held back");
            assert!(
                !test_support::drawn(h.cx, FILE_DISCLOSURE),
                "and is not drawn"
            );
            h.click_at(on);
            let saves: Vec<_> = h
                .transfers
                .take()
                .into_iter()
                .filter(|transfer| matches!(transfer, FakeTransfer::Download { .. }))
                .collect();
            assert!(saves.is_empty(), "nothing is saved: {saves:?}");
            assert_eq!(
                h.refusal().as_deref(),
                Some(
                    crate::terminal::disclosure::Hidden::NotVisible
                        .file_words(crate::terminal::files::ClickAction::Download)
                ),
                "the click says why"
            );
        });
    }
}

/// Why: R-FV5SS and R-2B4KQ, shared with terminals by R-KJ5VF and R-Y1J1E: an approval card is drawn over the top of the
/// transcript, where a refused click's explanation sits, so a click refused because a card covered the link's display
/// could hide its own reason under that card. The explanation goes above the cards while the link stays held back, and
/// drops back once the pointer leaves the link, when the display may open again and must not be painted over.
///
/// Spec: on a Mac, with an approval card up over the top of the transcript and a loopback address offered a tunnel on a
/// row below the card, a click on the address while its display is pushed past the window's edge is refused; the
/// explanation, drawn where the card overlaps it, is drawn once and after the card. Moving the pointer off the link
/// draws it once and before the card, with the same bounds: the raised copy is set in the transcript's own font and
/// line height, so it neither changes font nor wraps differently while raised.
#[gpui::test]
fn a_link_refusal_is_raised_above_an_approval_card_while_the_link_is_held_back(
    cx: &mut TestAppContext,
) {
    use crate::approvals::region_tests::waiting;
    let mut h = harness_with(cx, vec![waiting(&[])]);
    let card = h.refused_under_a_card();
    let raised_at = test_support::bounds(h.cx, super::links::REFUSAL_ID);
    assert!(
        raised_at.intersects(&card),
        "the premise: the card overlaps the explanation's place"
    );
    assert_eq!(h.refusal().as_deref(), Some(NOT_VISIBLE));
    assert!(raised_over_the_card(h.cx), "raised above the card");

    let off = h.off_the_links_and_the_card(card);
    h.rest_on(off);
    assert!(!raised_over_the_card(h.cx), "leaving the link lowers it");
    let lowered_at = test_support::bounds(h.cx, super::links::REFUSAL_ID);
    assert_eq!(lowered_at, raised_at, "with the same bounds");
}

/// Why: R-FV5SS lowers the explanation once the pointer leaves the refused link, and R-KJ5VF holds back only that link.
/// A row rebuilt in place under a resting pointer (a streamed reply growing the address) used to drop the hover but
/// keep the hold and the raise: the next link found at that place, a different address, was held back with no word,
/// and a hold left with no hover outlived the pointer's leaving, keeping the explanation raised over the cards.
///
/// Spec: on a Mac, with an approval card up and a refused loopback address's explanation raised above it, a streamed
/// `1` that lengthens the address under the still pointer ends the hold: the longer address is not held back and the
/// explanation drops back below the card. Moving the pointer off the links then leaves no hold and nothing raised.
#[gpui::test]
fn a_refusal_hold_ends_when_its_row_is_rebuilt_with_another_link(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::waiting;
    let mut h = harness_with(cx, vec![waiting(&[])]);
    let card = h.refused_under_a_card();
    assert!(
        h.read(|view, _| view.links.held_back()),
        "the premise: the refused address is held back"
    );
    assert!(
        raised_over_the_card(h.cx),
        "the premise: its explanation is raised"
    );
    h.send(DirectAgentOutput::AssistantTextDelta { text: "1".into() });
    test_support::redraw(h.cx);
    test_support::show_next_frame(h.cx);
    assert!(
        !h.read(|view, _| view.links.held_back()),
        "the longer address is another link and is not held back"
    );
    assert!(
        !raised_over_the_card(h.cx),
        "the explanation drops back with the hold"
    );
    let off = h.off_the_links_and_the_card(card);
    h.rest_on(off);
    assert!(
        !h.read(|view, _| view.links.held_back()),
        "no hold outlives the pointer leaving"
    );
    assert!(!raised_over_the_card(h.cx), "and nothing is raised");
}

/// Whether the refused click's explanation is drawn after the approval card, that is over it, in the last frame. Both
/// must be drawn, and the explanation must be exposed once, so that a raised copy and its ordinary line are never both
/// announced.
fn raised_over_the_card(cx: &mut VisualTestContext) -> bool {
    let frame = test_support::frame(cx);
    let index = |id: &str| {
        let mut nodes = frame
            .iter()
            .enumerate()
            .filter(|(_, node)| node.element_id.as_deref() == Some(id));
        let (index, _) = nodes.next().unwrap_or_else(|| panic!("{id} was drawn"));
        assert!(nodes.next().is_none(), "{id} was exposed only once");
        index
    };
    index(super::links::REFUSAL_ID) > index("approval-region")
}

impl Harness<'_> {
    /// On a Mac, with consent pushed and an approval card up over the top of the transcript, a reply of sixteen
    /// numbered paragraphs ending in [`LOOPBACK_URL`] (on a row clear of the card), and a click on the address refused
    /// because its display was pushed past the window's edge, with the pointer still on it; the card's bounds. The
    /// harness must have been made with an approvals collection ([`harness_with`]).
    fn refused_under_a_card(&mut self) -> gpui::Bounds<gpui::Pixels> {
        use crate::approvals::region_tests::{push, stop};
        let h = self;
        h.tunnel_consent(true);
        h.on_a_mac();
        h.cx.update(crate::approvals::region::install);
        let lines: Vec<String> = (1..=16).map(|line| line.to_string()).collect();
        h.attach(snapshot(
            vec![DirectAgentOutput::AssistantTextDelta {
                text: format!("{}\n\n{LOOPBACK_URL}", lines.join("\n\n")),
            }],
            None,
            Vec::new(),
        ));
        let on = (1..64)
            .find_map(|row| h.read(|view, _| view.links.link_point(row, 0)))
            .expect("the premise: the address is on a later row");
        push(&mut h.helm, &[stop("cover-fixture", "build-box")], &[]);
        settle(h.cx);
        test_support::redraw(h.cx);
        let card = test_support::bounds(h.cx, "approval-region");
        assert!(
            !card.contains(&on),
            "the premise: the link is clear of the card"
        );
        h.rest_on(on);
        h.answer_tunnel_read(true);
        test_support::show_next_frame(h.cx);
        assert!(h.hint().is_some(), "the premise: the display is open");
        let view = h.view.clone();
        h.cx.update(|_, cx| view.read(cx).links.push_display_off_screen());
        h.click_at(on);
        assert_eq!(
            h.cx.opened_url(),
            None,
            "the premise: the click was refused"
        );
        test_support::redraw(h.cx);
        card
    }

    /// A point near the transcript's bottom, on no link and clear of the approval card at `card`.
    fn off_the_links_and_the_card(
        &mut self,
        card: gpui::Bounds<gpui::Pixels>,
    ) -> gpui::Point<gpui::Pixels> {
        let transcript = test_support::bounds(self.cx, super::view::TRANSCRIPT_ID);
        let off = gpui::point(transcript.center().x, transcript.bottom() - px(4.));
        assert!(
            !card.contains(&off),
            "the premise: {off:?} is clear of the card"
        );
        assert!(
            !(0..256).any(|row| self.read(|view, _| view.links.on_link(row, off))),
            "the premise: {off:?} is on no link"
        );
        off
    }
}

// ---- A display-only surface over a link's display ------------------------------------------------------------------

/// The explanation a click on a link whose display another Farhelm surface covers gets, the terminal's own words.
const COVERED: &str = crate::terminal::disclosure::Hidden::Covered.link_words();

impl Harness<'_> {
    /// Arm the quick-launch sequence, its pill centered over the pane as the main view centers it over the main area;
    /// the pill's capsule as drawn.
    fn arm_sequence(&mut self) -> gpui::Bounds<gpui::Pixels> {
        let anchor = self.read_pane(|pane| pane.pane_anchor.clone());
        test_support::arm_sequence(self.cx, anchor.expect("the pane drew its anchor"))
    }

    /// Read the window's root.
    fn read_pane<R>(&mut self, read: impl FnOnce(&Pane) -> R) -> R {
        let pane = self.pane.clone();
        self.cx.update(|_, cx| read(pane.read(cx)))
    }

    /// Arm the sequence and rest the pointer on the lowest of the reply's links above the pill's capsule, so the
    /// pointer is clear of the pill and the display, opening below and to the right of it, reaches the capsule. Checks
    /// that premise: the display is drawn with its tunnel offer, presented, overlapping the capsule, and the pill is
    /// drawn over it. Returns the point on the link.
    fn rest_under_the_armed_pill(&mut self) -> gpui::Point<gpui::Pixels> {
        let capsule = self.arm_sequence();
        let on = (0..256)
            .filter_map(|row| self.read(|view, _| view.links.link_point(row, 0)))
            .filter(|on| on.y < capsule.top())
            .last()
            .expect("the premise: a link sits above the pill");
        self.rest_on(on);
        // The first hover reads the session's tunnels; a later one may find them read already.
        let pending = self.helm.commands();
        if !pending.is_empty() {
            self.reply_to_tunnel_read(pending, true, "build-box");
        }
        test_support::show_next_frame(self.cx);
        assert_eq!(
            self.hint().as_deref(),
            Some(LOOPBACK_HINT),
            "the premise: the display offers the tunnel"
        );
        let display = test_support::bounds(self.cx, WEB_DISCLOSURE);
        assert!(
            display.intersects(&capsule),
            "the premise: the pill's capsule {capsule:?} overlaps the display {display:?}"
        );
        assert!(
            test_support::drawn_over(self.cx, "sequence-pill", WEB_DISCLOSURE),
            "the premise: the pill is drawn over the display"
        );
        on
    }
}

/// The web link display's element id, which the terminal's displays share.
const WEB_DISCLOSURE: &str = "terminal-link-disclosure";

/// Why: R-7RPY1 and R-99F5K: the hover is what tells the user that a remote session's `localhost` is a port on another
/// machine, and a click counts only while that display can be read in full. The quick-launch sequence pill is drawn
/// above every popover but takes no pointer input, so the cover check, which asked GPUI's hit test only, could not see
/// it: with consent given, a Cmd-click under a pill hiding part of the display opened a tunnel at once (R-PKRA3, the
/// review finding `trailing-tunnel-overlay.md`). A press also ends the armed sequence and hides the pill before the
/// transcript asks (the test pane draws the sequence's press listener first), and the frame the user pressed in had
/// the pill over the display all the same (R-APRGK, R-5MHWF).
///
/// Spec: on a Mac, with tunnel consent given and a sequence armed, its pill overlapping the display of a remote
/// loopback address above it, a plain click and then, with the sequence armed again, a Cmd-click each end the sequence,
/// open nothing, ask the helm nothing and open no warning, and are refused with the terminal's "covered" explanation.
/// Hovered again with no pill, the same address opens on a plain click and asks the helm for a tunnel on a Cmd-click.
#[gpui::test]
fn a_sequence_pill_over_a_remote_loopback_display_refuses_the_click(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.tunnel_consent(true);
    h.on_a_mac();
    let lines: Vec<String> = (1..=12)
        .map(|line| format!("{line} {LOOPBACK_URL}"))
        .collect();
    h.attach(snapshot(
        vec![DirectAgentOutput::AssistantTextDelta {
            text: lines.join("\n\n"),
        }],
        None,
        Vec::new(),
    ));
    let transcript = test_support::bounds(h.cx, super::view::TRANSCRIPT_ID);
    let off = gpui::point(transcript.center().x, transcript.bottom() - px(4.));
    assert!(
        !(0..256).any(|row| h.read(|view, _| view.links.on_link(row, off))),
        "the premise: {off:?} is on no link"
    );

    let mut on = None;
    for modifiers in [Modifiers::none(), cmd()] {
        h.rest_on(off);
        let at = h.rest_under_the_armed_pill();
        on = Some(at);
        assert_eq!(
            h.hover_visibility(),
            Err(crate::terminal::disclosure::Hidden::Covered),
            "a press now would find the display covered"
        );
        h.click_with(at, modifiers);
        assert!(
            !test_support::drawn(h.cx, "sequence-pill"),
            "the press ended the sequence ({modifiers:?})"
        );
        assert_eq!(h.cx.opened_url(), None, "the click opens nothing");
        assert_eq!(h.helm.commands(), [], "and asks the helm nothing");
        assert!(
            h.cx.debug_bounds("prompt").is_none(),
            "and opens no warning"
        );
        assert_eq!(h.refusal().as_deref(), Some(COVERED), "and says why");
    }

    // The control: the same address, its display with no pill over it, lets both clicks through, so the refusals came
    // from the pill.
    let on = on.expect("the loop ran");
    let hover_again = |h: &mut Harness<'_>| {
        h.rest_on(off);
        h.rest_on(on);
        test_support::show_next_frame(h.cx);
        assert_eq!(
            h.hint().as_deref(),
            Some(LOOPBACK_HINT),
            "the premise: the display is open again"
        );
        assert!(
            !test_support::drawn(h.cx, "sequence-pill"),
            "the premise: no pill is up"
        );
    };
    hover_again(&mut h);
    h.click_with(on, Modifiers::none());
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some(LOOPBACK_URL),
        "a plain click opens the address"
    );
    hover_again(&mut h);
    h.click_with(on, cmd());
    assert_eq!(
        h.helm
            .commands()
            .iter()
            .map(|command| command.path.as_str())
            .collect::<Vec<_>>(),
        ["/api/sessions/s1/tunnels/open"],
        "a Cmd-click asks for the tunnel"
    );
}

/// A reply of `lines` numbered lines, then `serving` [`LOOPBACK_URL`] on the last.
fn lines_then_loopback(lines: usize) -> DirectAgentOutput {
    let numbered: Vec<String> = (1..=lines).map(|line| format!("line {line}")).collect();
    DirectAgentOutput::AssistantTextDelta {
        text: format!("{}\nserving {LOOPBACK_URL}", numbered.join("\n")),
    }
}

impl Harness<'_> {
    /// On a Mac, a long reply followed at the bottom whose last row holds [`LOOPBACK_URL`], the pointer resting on it
    /// with its display open; the point on the address and its row.
    fn resting_on_a_followed_loopback(&mut self) -> (gpui::Point<gpui::Pixels>, usize) {
        self.on_a_mac();
        self.attach(snapshot(vec![lines_then_loopback(60)], None, Vec::new()));
        let (offset, _) = self.scroll();
        assert!(
            offset < px(0.),
            "the premise: the transcript follows its scrolled bottom"
        );
        let (row, on) = (0..256)
            .rev()
            .find_map(|row| {
                self.read(|view, _| view.links.link_point(row, 0))
                    .map(|on| (row, on))
            })
            .expect("the premise: the address was drawn");
        self.rest_on(on);
        self.answer_tunnel_read(true);
        test_support::show_next_frame(self.cx);
        assert_eq!(
            self.hint().as_deref(),
            Some(LOOPBACK_HINT),
            "the premise: the display is open"
        );
        assert!(self.points_at(row), "the premise: the address is hovered");
        (on, row)
    }
}

/// Why: a terminal looks again at what lies under a resting pointer after every draw. The transcript only followed
/// pointer moves, so when new output scrolled a followed transcript, or the wheel scrolled it, the link moved away
/// while its hover and its display stayed pinned over whatever rows came under the pointer.
///
/// Spec: on a Mac, with the pointer resting on a loopback address on the last row of a followed transcript and its
/// display open, a three-line notice that scrolls the address up off the pointer, its row still holding it, closes the
/// display and takes the address's pointing hand away; so does, in a fresh transcript, a 60 px wheel turn up at the
/// pointer.
#[gpui::test]
fn the_link_hover_follows_rows_that_move_under_a_still_pointer(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let (on, row) = h.resting_on_a_followed_loopback();
    h.send(three_line_notice());
    test_support::redraw(h.cx);
    test_support::show_next_frame(h.cx);
    // The row still holds the same link, so a draw dropping a changed row cannot be what ends the hover: only looking
    // again under the pointer can.
    let moved = h.read(|view, _| view.links.link_point(row, 0));
    assert!(
        moved.is_some_and(|moved| moved != on),
        "the premise: the address moved off the pointer and its row still holds it: {moved:?}"
    );
    assert_eq!(h.hint(), None, "new output closes the display");
    assert!(!h.points_at(row), "and the address is no longer hovered");
}

/// Why: the other half of looking again under a resting pointer (R-NFHM0): a link that moves under the pointer gains
/// the hover and its display, as in a terminal, rather than waiting for the pointer to move.
///
/// Spec: on a Mac, in a followed transcript whose last row holds a loopback address, with the pointer resting where
/// the address will be after a 60 px wheel turn down (the transcript turned 60 px up first, the address pushed below
/// the pointer), the turn down brings the address under the still pointer: it is hovered and, once the session's
/// tunnels are read, its display shows the tunnel offer.
#[gpui::test]
fn a_link_the_wheel_brings_under_a_still_pointer_gains_the_hover(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.attach(snapshot(vec![lines_then_loopback(60)], None, Vec::new()));
    let (row, on) = (0..256)
        .rev()
        .find_map(|row| {
            h.read(|view, _| view.links.link_point(row, 0))
                .map(|on| (row, on))
        })
        .expect("the premise: the address was drawn");
    h.cx.simulate_event(wheel_at(on, 60.));
    settle(h.cx);
    test_support::redraw(h.cx);
    h.rest_on(on);
    assert!(
        h.read(|view, _| view.links.link_point(row, 0)) != Some(on),
        "the premise: the address moved off the pointer"
    );
    assert!(!h.points_at(row), "the premise: nothing is hovered");
    assert_eq!(h.helm.commands(), [], "and no tunnel read went out");

    h.cx.simulate_event(wheel_at(on, -60.));
    settle(h.cx);
    test_support::redraw(h.cx);
    assert_eq!(
        h.read(|view, _| view.links.link_point(row, 0)),
        Some(on),
        "the premise: the turn down brought the address back under the pointer"
    );
    h.answer_tunnel_read(true);
    test_support::show_next_frame(h.cx);
    assert!(h.points_at(row), "the address is hovered");
    assert_eq!(
        h.hint().as_deref(),
        Some(LOOPBACK_HINT),
        "and its display offers the tunnel"
    );
}

/// [`the_link_hover_follows_rows_that_move_under_a_still_pointer`], for the wheel (Why and Spec there).
#[gpui::test]
fn the_link_hover_follows_rows_the_wheel_moves_under_a_still_pointer(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let (on, row) = h.resting_on_a_followed_loopback();
    h.cx.simulate_event(wheel_at(on, 60.));
    settle(h.cx);
    test_support::redraw(h.cx);
    test_support::show_next_frame(h.cx);
    assert_eq!(h.hint(), None, "the wheel closes the display");
    assert!(!h.points_at(row), "and the address is no longer hovered");
}

/// Why: R-EAST9's hint names the session's host as the helm last reported it; a display left open while a fresh read
/// says something else (the host renamed, say) would keep describing a stale host, as a terminal's display never does.
///
/// Spec: on a Mac, with the display open naming `build-box`, a fresh read of the session's tunnels naming `devbox`
/// redraws the open display with the new host's words. Seeing the old hint cannot authorize a plain
/// click before the new one has been shown, even though both clicks would open the same local URL.
#[gpui::test]
fn an_open_display_takes_the_new_hint_when_the_tunnels_are_read_again(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.tunnel_offered();
    let view = h.view.clone();
    h.cx.update(|_, cx| {
        let tunnels = view.read(cx).tunnels().clone();
        tunnels.update(cx, |tunnels, cx| tunnels.refresh(cx));
    });
    settle(h.cx);
    h.answer_tunnel_read_naming(true, "devbox");
    settle(h.cx);
    test_support::redraw(h.cx);
    assert_eq!(
        h.hint().as_deref(),
        Some(
            "This is port 5173 on devbox, not on this Mac. ⌘-click to open it through a tunnel. A plain click \
             opens it on this Mac."
        )
    );
    h.assert_early_press_refused(on, Modifiers::none());
}

impl Harness<'_> {
    /// On a Mac, a reply printing [`LOOPBACK_URL`] twice on one row, the pointer resting on the first copy with its
    /// display open and presented; the points on the two copies, in order.
    fn resting_on_the_first_of_two_copies(
        &mut self,
    ) -> (gpui::Point<gpui::Pixels>, gpui::Point<gpui::Pixels>) {
        self.on_a_mac();
        let copies = self.reply_printing(&[LOOPBACK_URL, LOOPBACK_URL]);
        let (first, second) = (copies[0], copies[1]);
        assert!(
            first.y == second.y && second.x > first.x,
            "the premise: two copies side by side on one row: {first:?}, {second:?}"
        );
        self.rest_on(first);
        self.answer_tunnel_read(true);
        test_support::show_next_frame(self.cx);
        assert_eq!(
            self.hint().as_deref(),
            Some(LOOPBACK_HINT),
            "the premise: the first copy's display offers the tunnel"
        );
        assert_eq!(
            self.hovered_link(),
            Some(0),
            "the premise: the first copy is hovered"
        );
        (first, second)
    }

    /// Which link of row 0 is hovered, by its number in the row; `None` when none is. It reads the underline, which
    /// equals the hover only for a web link (underlined whenever hovered); a path is underlined only once its check
    /// finds a ready file, so this is for the web-link tests.
    fn hovered_link(&mut self) -> Option<usize> {
        self.read(|view, cx| view.links.underlined(0, cx))
    }
}

/// Why: a reply often prints one address more than once, and a web link's target is only its printed text, so two
/// copies are the same target. A display keyed by target alone survived a move straight from one copy to the other
/// (one mouse move, no frame on no link between them): it stayed anchored by the first copy, beside a link the pointer
/// had left, while R-NFHM0 has a hover be the row and the link's number in it and the display open by the pointer.
///
/// Spec: on a Mac, with the first of two identical remote loopback addresses on one row hovered and its display open,
/// one move onto the second copy hovers the second copy, asks the helm nothing, and redraws the display with the same
/// hint moved right by exactly the distance the pointer moved; once that display is presented, a plain click on the
/// second copy opens the address here.
#[gpui::test]
fn moving_straight_to_another_copy_of_an_address_moves_its_display(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let (first, second) = h.resting_on_the_first_of_two_copies();
    let by_first = test_support::bounds(h.cx, WEB_DISCLOSURE);

    h.rest_on(second);
    assert_eq!(h.hovered_link(), Some(1), "the second copy is hovered");
    assert_eq!(h.helm.commands(), [], "the tunnels are not read again");
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.hint().as_deref(),
        Some(LOOPBACK_HINT),
        "its display shows"
    );
    let by_second = test_support::bounds(h.cx, WEB_DISCLOSURE);
    // Within a pixel: layout positions carry float rounding, while a display left by the first copy would be off by
    // the whole distance between the copies.
    let shift = f32::from(by_second.left() - by_first.left());
    assert!(
        (shift - f32::from(second.x - first.x)).abs() < 1. && by_second.top() == by_first.top(),
        "the display moved with the pointer, to the second copy: {by_first:?} then {by_second:?}"
    );

    h.click_at(second);
    assert_eq!(h.refusal(), None, "the click is not refused");
    assert_eq!(h.cx.opened_url().as_deref(), Some(LOOPBACK_URL));
}

/// Why: Escape puts a display away until the pointer moves on, as in a terminal, and moving to another copy of the
/// same address is moving on. A dismissal keyed by target alone carried over to the second copy: it showed no
/// display, so a click on it was refused as "not visible" though the user had never been shown anything to dismiss
/// there.
///
/// Spec: on a Mac, with the first of two identical remote loopback addresses on one row hovered and its display put
/// away with Escape, a move within the first copy keeps the display closed; one move onto the second copy shows the
/// second copy's display with its tunnel hint, and once that display is presented a plain click on the second copy is
/// not refused and opens the address here. One move back onto the first copy then shows the first copy's display
/// again: a dismissal lasts only while the pointer stays on its copy, as a terminal's lasts only while the pointer
/// stays on its cell, so no surface keeps a record of dismissed copies.
#[gpui::test]
fn moving_straight_to_another_copy_of_an_address_shows_its_own_display_after_the_first_was_dismissed(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    let (first, second) = h.resting_on_the_first_of_two_copies();
    h.cx.update(|window, cx| {
        assert!(
            crate::layers::dismiss_top(window, cx),
            "the premise: Escape put a layer away"
        );
    });
    settle(h.cx);
    test_support::redraw(h.cx);
    assert_eq!(h.hint(), None, "the premise: the display is put away");

    let within = first + gpui::point(px(8.), px(0.));
    h.rest_on(within);
    assert_eq!(
        h.hovered_link(),
        Some(0),
        "the premise: the pointer is still on the first copy"
    );
    test_support::show_next_frame(h.cx);
    assert_eq!(h.hint(), None, "on the same copy it stays put away");

    h.rest_on(second);
    assert_eq!(h.hovered_link(), Some(1), "the second copy is hovered");
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.hint().as_deref(),
        Some(LOOPBACK_HINT),
        "the second copy shows its own display"
    );

    h.click_at(second);
    assert_eq!(h.refusal(), None, "the click is not refused");
    assert_eq!(h.cx.opened_url().as_deref(), Some(LOOPBACK_URL));

    h.rest_on(first);
    assert_eq!(h.hovered_link(), Some(0), "the first copy is hovered again");
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.hint().as_deref(),
        Some(LOOPBACK_HINT),
        "back on the first copy, its display shows again"
    );
}

/// The pinned host list as the helm pushes it, with host 2, session `s1`'s host, named `host` (its alias, so the
/// registry's display name). With it listed, the registry says `s1` is remote, so the view reads its tunnels as it
/// opens, and the hint names the host by the registry.
fn hosts_naming(host: &str) -> CollectionState {
    let hosts: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../farhelm-helm/http-contract/host-list.json"
    ))
    .unwrap();
    let entries: Vec<_> = hosts["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|host_view| {
            let mut host_view = host_view.clone();
            if host_view["id"] == 2 {
                host_view["alias"] = serde_json::json!(host);
                host_view["name"] = serde_json::json!(host);
            }
            farhelm_proto::ui_channel::KeyedEntry {
                key: farhelm_proto::ui_channel::HostView::key(host_view["id"].as_i64().unwrap()),
                value: host_view,
            }
        })
        .collect();
    let keys: Vec<String> = entries.iter().map(|entry| entry.key.clone()).collect();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    CollectionState {
        collection: farhelm_proto::ui_channel::Collection::Hosts,
        meta: test_support::meta(&keys),
        entries,
    }
}

/// Why: R-SD8RV makes a host's alias its name everywhere outside host details, and R-99F5K has the transcript's
/// tunnel hint name the session's host as a terminal's does. The hint once named the host as the last tunnel listing
/// had, which a rename does not read again, so a transcript kept the old name, which another host may have taken
/// since, until a session switch or a consent change.
///
/// Spec: on a Mac, with `s1`'s host listed as `build-box` and the hint drawn open on a loopback address naming it, the
/// helm pushes the host aliased `staging-box`; with nothing read from the helm again and no frame asked for by the test,
/// the window draws the open hint naming `staging-box` (the surface keeps no observer of its own, so the push itself
/// must redraw it), and a fresh hover's hint after the pointer left the address names it too.
#[gpui::test]
fn a_host_renamed_while_its_hint_shows_is_named_anew_at_once(cx: &mut TestAppContext) {
    let mut h = harness_with(cx, vec![hosts_naming("build-box")]);
    h.on_a_mac();
    let on = h.loopback_reply();
    h.answer_tunnel_read(true);
    h.rest_on(on);
    assert_eq!(
        h.hint().as_deref(),
        Some(LOOPBACK_HINT),
        "the premise: the open hint names the host's old name"
    );

    let renamed = hosts_naming("staging-box");
    h.helm.push(farhelm_proto::ui_channel::CollectionChanges {
        collection: renamed.collection,
        meta: renamed.meta,
        upsert: renamed
            .entries
            .into_iter()
            .filter(|entry| entry.key == farhelm_proto::ui_channel::HostView::key(2))
            .collect(),
        remove: Vec::new(),
    });
    assert_eq!(
        test_support::last_label(h.cx, crate::terminal::tunnels::HINT_ID).as_deref(),
        Some(LOOPBACK_HINT),
        "the premise: until the push is delivered, the last frame still shows the old name"
    );
    // Only the push and its settling run here: the frame read next is one the window drew by itself, since the push
    // invalidated what the last frame read from the store.
    settle(h.cx);
    let new_hint = "This is port 5173 on staging-box, not on this Mac. ⌘-click to open it through a tunnel. A \
                    plain click opens it on this Mac.";
    assert_eq!(
        test_support::last_label(h.cx, crate::terminal::tunnels::HINT_ID).as_deref(),
        Some(new_hint),
        "the push alone redraws the open hint with the new name"
    );
    assert_eq!(
        h.helm.commands(),
        [],
        "the rename reads nothing from the helm"
    );

    let transcript = test_support::bounds(h.cx, super::view::TRANSCRIPT_ID);
    let off = gpui::point(transcript.center().x, transcript.bottom() - px(4.));
    assert!(
        !h.read(|view, _| view.links.on_link(0, off)),
        "the premise: {off:?} is off the link"
    );
    h.rest_on(off);
    assert_eq!(h.hint(), None, "the premise: off the address, no hint");
    h.rest_on(on);
    assert_eq!(
        h.hint().as_deref(),
        Some(new_hint),
        "a fresh hover names the new name"
    );
}

/// Why: R-CZFGC and R-WHJ9X: an inert surface (under the unreachable host's card) draws no link or tunnel overlay,
/// since its controls are not to be used there; the tunnel notice's Dismiss is such a control.
///
/// Spec: on a Mac, with the session's tunnel notice holding a refused open, the notice is drawn over the transcript;
/// made inert, the view draws it no more, while the notice itself is kept; made live again, it is drawn again.
#[gpui::test]
fn the_tunnel_notice_is_not_drawn_while_the_view_is_inert(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.tunnel_consent(true);
    let on = h.tunnel_offered();
    h.refused_tunnel(on);
    assert!(h.notice_drawn(), "the premise: the notice is drawn");
    let view = h.view.clone();
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(true, cx)));
    settle(h.cx);
    test_support::redraw(h.cx);
    assert!(!h.notice_drawn(), "not drawn while inert");
    assert!(h.tunnel_notice().is_some(), "but kept");
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(false, cx)));
    settle(h.cx);
    test_support::redraw(h.cx);
    assert!(h.notice_drawn(), "drawn again once live");
}

/// Why: R-CZFGC and R-WHJ9X: an inert surface takes no input, as a terminal under the unreachable host's card takes
/// none, and a terminal drops a link press still pending when it goes inert. A transcript that kept the press would let
/// a release that lands before the scrim is drawn ask the tunnel warning, or open a tunnel, on a session the user was
/// just told is unreachable.
///
/// Spec: on a Mac, with consent pushed and an address offered a tunnel, a Cmd press on it, the view made inert, and the
/// release on the same spot ask nothing, send the helm nothing and open nothing.
///
/// The release is dispatched in the same update that makes the view inert, so the last frame drawn before the scrim
/// takes it ([`test_support::click_before_redraw`] does the same for a whole click): under test every update ends by
/// drawing the window, so a release simulated afterwards would meet the scrim and pass whether or not the press was
/// dropped.
#[gpui::test]
fn a_cmd_press_pending_when_the_view_goes_inert_opens_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.tunnel_consent(true);
    let on = h.tunnel_offered();
    let view = h.view.clone();
    h.cx.simulate_mouse_down(on, MouseButton::Left, cmd());
    assert!(
        h.read(|view, _| view.links.pressing()),
        "the premise: the press is on the link"
    );
    h.cx.update(|window, cx| {
        view.update(cx, |view, cx| view.set_inert(true, cx));
        window.dispatch_event(
            gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                position: on,
                modifiers: cmd(),
                button: MouseButton::Left,
                click_count: 1,
            }),
            cx,
        );
    });
    settle(h.cx);
    assert!(
        h.cx.debug_bounds("prompt").is_none(),
        "the release asks nothing"
    );
    assert_eq!(h.helm.commands(), [], "sends nothing");
    assert_eq!(h.cx.opened_url(), None, "and opens nothing");
}

/// Whether the focused element's key context path, in the last drawn frame, includes the view's own context
/// ([`crate::actions::DIRECT_AGENT_CONTEXT`]): whether the view's key bindings, and its key listeners on the same
/// element, would hear a key now. Asked of the keymap's constant rather than an element id, as
/// [`test_support::terminal_focused`] is, so a renamed id cannot make an absence assertion pass vacuously.
fn direct_agent_keys(cx: &mut gpui::VisualTestContext) -> bool {
    cx.update(|window, _| {
        window
            .context_stack()
            .iter()
            .any(|context| context.contains(crate::actions::DIRECT_AGENT_CONTEXT))
    })
}

/// Why: R-WHJ9X, R-CZFGC and R-40VYY: an inert surface stands dimmed under the unavailable card and holds no focus,
/// as an inert terminal holds none. The `↓ N new lines` pill is a button; drawn under the veil it stayed a Tab stop,
/// so the keyboard could land behind the card on a control nobody may use, and with it inside the view's key context.
///
/// Spec: with a reader scrolled up and three new lines arrived, Tab from the editor reaches the pill while the view is
/// live (the premise that it is a Tab stop); made inert, no Tab press of as many puts focus on it or leaves the view's
/// key context on the focused path; made live again, the pill is drawn with its count kept.
#[gpui::test]
fn the_new_lines_pill_is_no_tab_stop_while_the_view_is_inert(cx: &mut TestAppContext) {
    // More Tab presses than the live view has stops, so a stop under the veil would be met.
    const TABS: usize = 8;
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
    h.choose();
    keys(h.cx, "shift-pageup");
    h.send(DirectAgentOutput::Notice {
        kind: farhelm_proto::direct_agent::NoticeKind::Info,
        text: "one\ntwo\nthree".into(),
    });
    assert!(
        test_support::drawn(h.cx, super::view::NEW_LINES_ID),
        "the premise: the pill is drawn"
    );
    let reached = (0..TABS).any(|_| {
        keys(h.cx, "tab");
        test_support::focused_id(h.cx).as_deref() == Some(super::view::NEW_LINES_ID)
    });
    assert!(reached, "the premise: Tab reaches the pill while live");
    h.choose();
    let view = h.view.clone();
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(true, cx)));
    settle(h.cx);
    test_support::redraw(h.cx);
    for step in 0..TABS {
        keys(h.cx, "tab");
        assert_ne!(
            test_support::focused_id(h.cx).as_deref(),
            Some(super::view::NEW_LINES_ID),
            "Tab {step} reached the pill under the veil"
        );
        assert!(
            !direct_agent_keys(h.cx),
            "Tab {step} put focus inside the inert view's key context"
        );
    }
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(false, cx)));
    settle(h.cx);
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == "↓ 3 new lines"),
        "the pill is back with its count: {labels:?}"
    );
}

/// Why: R-CZFGC, R-99F5K and R-EAST9, under R-WHJ9X's veil: an inert surface draws no link or tunnel control over the
/// unavailable card, as an inert terminal draws none. A destination display is a popover above the scrim and the card,
/// so one left open when the host dropped away offers a tunnel on a session the card says is unreachable. Going inert
/// ends the hover itself, as a terminal's `set_inert` ends its link gestures: today GPUI also clears the hover at the
/// veil's paint, since the scrim now covers the transcript, but that is the hover listener's timing, not the surface's
/// contract, and the display, the hover's file check and the pointing hand all hang off that hover.
///
/// Spec: on a Mac, with a remote loopback address's display open under a resting pointer, making the view inert drops
/// the hover at once, before any frame; once the veil's frame is drawn no popover is left open, and a further frame
/// draws no display and no pointing hand, with the pointer unmoved. Made live again, a move onto the address opens its
/// display again.
#[gpui::test]
fn an_open_link_display_closes_when_the_view_goes_inert(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.draw_tunnel_offer();
    assert!(
        test_support::drawn(h.cx, "terminal-link-disclosure"),
        "the premise: the display is open"
    );
    assert!(h.points_at(0), "the premise: the link is hovered");
    let view = h.view.clone();
    let hovered = h.cx.update(|_, cx| {
        view.update(cx, |view, cx| view.set_inert(true, cx));
        view.read(cx).links.points_at(0, cx)
    });
    assert!(!hovered, "going inert ends the hover itself");
    settle(h.cx);
    assert!(
        !test_support::any_open(h.cx),
        "no display is left open over the veil"
    );
    test_support::redraw(h.cx);
    assert!(
        !test_support::drawn(h.cx, "terminal-link-disclosure"),
        "no display over the veil"
    );
    assert!(!h.points_at(0), "nor after a further frame");
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(false, cx)));
    settle(h.cx);
    h.rest_on(on);
    assert_eq!(
        h.hint().as_deref(),
        Some(LOOPBACK_HINT),
        "a live surface's hover opens the display again"
    );
}

/// Why: R-CZFGC and R-WHJ9X: an inert surface takes no keys, as an inert terminal takes none. Focus resting inside the
/// view when the veil went up (on the `↓ N new lines` pill, the one control drawn there) kept the view's key context and
/// key listener on the focused path, so Shift+PageUp paged a transcript the user was just told is unreachable.
///
/// Spec: with a reader scrolled up, three new lines arrived and focus moved to the pill with Tab, making the view inert
/// takes focus off the view (its key context is no longer on the focused path), and Shift+PageUp then leaves the
/// transcript's scroll offset where it was.
///
/// GPUI draws a dirty window before it dispatches a key (`Window::dispatch_key_event`), so a key cannot race the veil's
/// frame the way a mouse release can ([`a_cmd_press_pending_when_the_view_goes_inert_opens_nothing`]); what matters is
/// what that frame leaves on the focused path. The pill is gone from it as well, so this passes with either the pill
/// or the key context withheld under the veil, and fails only with neither.
#[gpui::test]
fn a_key_pressed_after_the_view_goes_inert_does_nothing(cx: &mut TestAppContext) {
    // More Tab presses than the live view has stops, so the pill is met.
    const TABS: usize = 8;
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
    h.choose();
    keys(h.cx, "shift-pageup");
    h.send(DirectAgentOutput::Notice {
        kind: farhelm_proto::direct_agent::NoticeKind::Info,
        text: "one\ntwo\nthree".into(),
    });
    let reached = (0..TABS).any(|_| {
        keys(h.cx, "tab");
        test_support::focused_id(h.cx).as_deref() == Some(super::view::NEW_LINES_ID)
    });
    assert!(reached, "the premise: focus is on the pill");
    assert!(direct_agent_keys(h.cx), "the premise: the view hears keys");
    let view = h.view.clone();
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(true, cx)));
    settle(h.cx);
    let (before, _) = h.scroll();
    assert!(
        !direct_agent_keys(h.cx),
        "the inert view's key context is off the focused path"
    );
    keys(h.cx, "shift-pageup");
    let (after, _) = h.scroll();
    assert_eq!(after, before, "Shift+PageUp paged the inert transcript");
}

/// Drag `from` to `to` over the transcript's rows and let the drag end, then return how many clipboard writes the app
/// has made, so a caller can tell whether the drag (and a copy after it) wrote anything.
fn drag_rows(
    h: &mut Harness<'_>,
    from: gpui::Point<gpui::Pixels>,
    to: gpui::Point<gpui::Pixels>,
) -> u64 {
    h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    h.cx.update(|_, cx| crate::components::clipboard_writes(cx))
}

/// Why: R-CZFGC and R-WHJ9X: going inert ends whatever the pointer had under way, as an inert terminal keeps no
/// selection. Rows selected before the host dropped away would otherwise stay highlighted under the veil, and the copy
/// key would still copy them once the veil went, long after the user moved on.
///
/// Spec: with a two-line reply selected by a drag (the copy key copies it), making the view inert and live again and
/// giving it focus back leaves the copy key writing nothing; a fresh drag then selects and copies again.
#[gpui::test]
fn a_selection_goes_when_the_view_goes_inert(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![DirectAgentOutput::AssistantTextDelta {
            text: "one\ntwo".into(),
        }],
        None,
        Vec::new(),
    ));
    h.choose();
    let from = h.row_bounds("one").center();
    let to = h.row_bounds("two").center();
    let count = |h: &mut Harness<'_>| h.cx.update(|_, cx| crate::components::clipboard_writes(cx));
    let before = count(&mut h);
    let dragged = drag_rows(&mut h, from, to);
    assert_ne!(dragged, before, "the premise: the drag copied");
    h.copy_key();
    let copied = count(&mut h);
    assert_ne!(
        copied, dragged,
        "the premise: the copy key copies the selection"
    );
    let view = h.view.clone();
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(true, cx)));
    settle(h.cx);
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(false, cx)));
    settle(h.cx);
    h.choose();
    h.copy_key();
    assert_eq!(count(&mut h), copied, "the selection went with the veil");
    let again = drag_rows(&mut h, from, to);
    h.copy_key();
    assert_ne!(count(&mut h), again, "a live view selects and copies again");
}

/// Why: R-CZFGC: GPUI dispatches input against the last frame drawn, so a press and drag can reach the rows in the
/// frame before the scrim. A selection started there would bring back what going inert just ended, and the drag's
/// release would copy rows from a session the user was just told is unreachable.
///
/// Spec: a press, a drag and a release over a two-line reply, dispatched in the same update that makes the view inert,
/// start no selection, copy nothing, and leave nothing for the copy key once the view is live again and focused.
///
/// The events go in the same update as `set_inert` for the reason
/// [`a_cmd_press_pending_when_the_view_goes_inert_opens_nothing`] gives: every update ends by drawing the window, so
/// events simulated afterwards would meet the scrim and pass whether or not the rows refused them.
#[gpui::test]
fn a_drag_on_the_frame_before_the_veil_selects_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![DirectAgentOutput::AssistantTextDelta {
            text: "one\ntwo".into(),
        }],
        None,
        Vec::new(),
    ));
    h.choose();
    let from = h.row_bounds("one").center();
    let to = h.row_bounds("two").center();
    let count = |h: &mut Harness<'_>| h.cx.update(|_, cx| crate::components::clipboard_writes(cx));
    let before = count(&mut h);
    let view = h.view.clone();
    let dragging = h.cx.update(|window, cx| {
        view.update(cx, |view, cx| view.set_inert(true, cx));
        window.dispatch_event(
            gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                button: MouseButton::Left,
                position: from,
                modifiers: Modifiers::none(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
        window.dispatch_event(
            gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position: to,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::none(),
            }),
            cx,
        );
        let dragging = view.read(cx).pending_gestures().1;
        window.dispatch_event(
            gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                position: to,
                modifiers: Modifiers::none(),
                button: MouseButton::Left,
                click_count: 1,
            }),
            cx,
        );
        dragging
    });
    settle(h.cx);
    assert!(!dragging, "the press started no selection");
    assert_eq!(count(&mut h), before, "the release copied nothing");
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(false, cx)));
    settle(h.cx);
    h.choose();
    h.copy_key();
    assert_eq!(count(&mut h), before, "nor is anything left to copy");
}

/// GPUI on macOS turns Control-left into Right and clears Control on each event separately. Pressing
/// Control during one click and trading it for Cmd during the next must never pair the first press's
/// visible offer with the second release's Cmd. A fresh Cmd-click on the same link still works.
#[gpui::test]
fn changing_control_mid_click_cannot_join_two_clicks_into_a_tunnel(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.tunnel_consent(true);
    let on = h.tunnel_offered();

    // Send the buttons the Mac backend delivers to the view. The test platform does no translation.
    h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
    assert_eq!(h.read(|view, _| view.pending_gestures()), (true, true));
    h.cx.simulate_mouse_up(on, MouseButton::Right, Modifiers::none());
    assert_eq!(h.read(|view, _| view.pending_gestures()), (false, false));
    h.cx.simulate_mouse_down(on, MouseButton::Right, Modifiers::none());
    h.cx.simulate_mouse_up(on, MouseButton::Left, cmd());
    settle(h.cx);
    assert_eq!(h.refusal(), None);
    assert!(h.cx.debug_bounds("prompt").is_none());
    assert_eq!(h.helm.commands(), []);
    assert_eq!(h.cx.opened_url(), None);

    test_support::show_next_frame(h.cx);
    assert_eq!(h.hover_visibility(), Ok(()));
    h.click_with(on, cmd());
    let (_, body) = test_support::one_command(
        &mut h.helm,
        farhelm_helm_client::Method::Post,
        "/api/sessions/s1/tunnels/open",
    );
    assert_eq!(body, serde_json::json!({ "url": LOOPBACK_URL }));
    assert_eq!(h.cx.opened_url(), None);
}

/// A second press outside the transcript must end the pending click and drag. Otherwise a later
/// release with Cmd could open a tunnel using the first press's disclosure. Deliver no move or
/// mismatched release that could cancel the first press on its own.
#[gpui::test]
fn another_press_anywhere_ends_the_transcript_click_and_drag(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.tunnel_consent(true);
    let on = h.tunnel_offered();
    let away = test_support::center(h.cx, AFTER_ID);
    assert!(!test_support::bounds(h.cx, super::view::TRANSCRIPT_ID).contains(&away));

    h.cx.simulate_mouse_down(on, MouseButton::Left, cmd());
    assert_eq!(h.read(|view, _| view.pending_gestures()), (true, true));
    h.cx.simulate_mouse_down(away, MouseButton::Right, cmd());
    assert_eq!(h.read(|view, _| view.pending_gestures()), (false, false));
    h.cx.simulate_mouse_up(on, MouseButton::Left, cmd());
    h.cx.simulate_mouse_up(away, MouseButton::Right, cmd());
    settle(h.cx);
    assert!(h.cx.debug_bounds("prompt").is_none());
    assert_eq!(h.helm.commands(), []);
    assert_eq!(h.cx.opened_url(), None);
}

/// Why: R-Y6G4A: dragging never opens a link, in a terminal or (R-Z6HX9's "as in a terminal") a transcript, and a
/// terminal counts any move past the click jitter as a drag wherever the pointer goes. The transcript's rows only hear
/// moves over themselves, so a press dragged off every row and back to where it started used to count as a click,
/// which with Cmd held asks the tunnel warning or opens a tunnel.
///
/// Spec: on a Mac, with consent pushed and an address offered a tunnel, a Cmd press on it, a move with the button down
/// to the blank foot of the pane, a move back onto the press point and the release there ask nothing, send the helm
/// nothing and open nothing.
#[gpui::test]
fn a_cmd_press_dragged_off_the_rows_and_back_opens_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.tunnel_consent(true);
    let on = h.tunnel_offered();
    let away = gpui::point(px(PANE.0 / 2.), px(PANE.1 - 4.));
    // `away` must be on no row: a row's own selection handler drops a press dragged over it, and the test would then
    // pass without the window-level listener it exists for.
    let rows: Vec<_> = test_support::frame(h.cx)
        .into_iter()
        .filter(|node| {
            node.element_id
                .as_deref()
                .is_some_and(|id| id.starts_with(super::view::SELECTION_ID))
        })
        .map(|node| node.bounds)
        .collect();
    assert!(
        !rows.is_empty(),
        "the premise: the transcript's rows are found"
    );
    assert!(
        rows.iter().all(|row| !row.contains(&away)),
        "the premise: {away:?} is on no row: {rows:?}"
    );
    let travel = away - on;
    assert!(
        f32::from(travel.x).hypot(f32::from(travel.y)) > crate::terminal::attached::CLICK_JITTER,
        "the premise: {away:?} is past the click jitter"
    );
    h.cx.simulate_mouse_down(on, MouseButton::Left, cmd());
    assert!(
        h.read(|view, _| view.links.pressing()),
        "the premise: the press is on the link"
    );
    h.cx.simulate_mouse_move(away, Some(MouseButton::Left), cmd());
    assert!(
        !h.read(|view, _| view.links.pressing()),
        "the move away, over no row, drops the press"
    );
    h.cx.simulate_mouse_move(on, Some(MouseButton::Left), cmd());
    h.cx.simulate_mouse_up(on, MouseButton::Left, cmd());
    settle(h.cx);
    assert!(
        h.cx.debug_bounds("prompt").is_none(),
        "the release asks nothing"
    );
    assert_eq!(h.helm.commands(), [], "sends nothing");
    assert_eq!(h.cx.opened_url(), None, "and opens nothing");
}

/// Why: R-RN9SB: a local session's loopback address is this Mac's own, so a plain click is already right, and a hover
/// or a tunnel would be wrong; Cmd-click there is just a click.
///
/// Spec: on a Mac, when the helm answers the hover's tunnel read with `available: false`, the address gets no display
/// and no hover words; a plain click opens it, and a Cmd-click on another such address opens that one as printed,
/// asks no warning and sends the helm nothing.
#[gpui::test]
fn a_local_sessions_loopback_address_gets_no_hover_and_no_tunnel(cx: &mut TestAppContext) {
    const OTHER: &str = "http://127.0.0.1:8080/";
    let mut h = harness(cx);
    h.on_a_mac();
    let points = h.reply_printing(&[LOOPBACK_URL, OTHER]);
    h.rest_on(points[0]);
    h.answer_tunnel_read(false);
    assert!(!test_support::drawn(h.cx, "terminal-link-disclosure"));
    assert_eq!(h.hint(), None);
    h.click_at(points[0]);
    assert_eq!(h.cx.opened_url().as_deref(), Some(LOOPBACK_URL));
    h.rest_on(points[1]);
    h.click_with(points[1], cmd());
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some(OTHER),
        "a Cmd-click opens its address as printed"
    );
    assert!(
        h.cx.debug_bounds("prompt").is_none(),
        "a Cmd-click asks nothing"
    );
    assert_eq!(h.helm.commands(), [], "and sends the helm nothing");
}

/// Why: R-RN9SB: the tunnel offer is the Mac app's only, so off a Mac a hover over the transcript must not even ask the
/// helm about tunnels, and its loopback addresses stay ordinary links.
///
/// Spec: with the platform decided as Linux, hovering a loopback address sends nothing and shows no display, and a
/// click with Super held (GPUI's `platform` modifier there) opens the address as printed and asks nothing.
#[gpui::test]
fn off_a_mac_a_loopback_address_reads_nothing_and_opens_as_printed(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(farhelm_input_mapping::Platform::Linux);
    let on = h.loopback_reply();
    h.rest_on(on);
    assert_eq!(h.helm.commands(), [], "nothing is read");
    assert!(!test_support::drawn(h.cx, "terminal-link-disclosure"));
    h.click_with(on, cmd());
    assert_eq!(h.cx.opened_url().as_deref(), Some(LOOPBACK_URL));
    assert!(h.cx.debug_bounds("prompt").is_none());
    assert_eq!(h.helm.commands(), []);
}

/// Why: R-RN9SB, past the hover: the session's tunnels can be read for other reasons than a hover (the store pushing a
/// remote host, a shell tab of the same session), so the platform check must hold even when a remote snapshot is
/// already there; with only the cold hover covered, a hint that ignored the platform would pass.
///
/// Spec: with a remote snapshot read while the platform was decided as the Mac, then the platform decided as Linux, a
/// fresh hover over another loopback address shows no display, and a click with Super held opens it as printed, asks
/// nothing and sends the helm nothing.
#[gpui::test]
fn off_a_mac_a_remote_snapshot_still_offers_no_tunnel(cx: &mut TestAppContext) {
    const OTHER: &str = "http://127.0.0.1:8080/";
    let mut h = harness(cx);
    h.on_a_mac();
    let points = h.reply_printing(&[LOOPBACK_URL, OTHER]);
    h.rest_on(points[0]);
    h.answer_tunnel_read(true);
    assert_eq!(
        h.hint().as_deref(),
        Some(LOOPBACK_HINT),
        "the premise: the snapshot is a remote host's"
    );
    h.on(farhelm_input_mapping::Platform::Linux);
    h.rest_on(points[1]);
    assert!(!test_support::drawn(h.cx, "terminal-link-disclosure"));
    assert_eq!(h.hint(), None);
    h.click_with(points[1], cmd());
    assert_eq!(h.cx.opened_url().as_deref(), Some(OTHER));
    assert!(h.cx.debug_bounds("prompt").is_none());
    assert_eq!(h.helm.commands(), [], "and sends the helm nothing");
}

// ---- The slash-command menu ----------------------------------------------------------------------------------------

/// `snapshot` with `meta` as what the agent advertises.
fn advertising(snapshot: DirectAgentOutput, meta: SessionMeta) -> DirectAgentOutput {
    let DirectAgentOutput::Snapshot(mut snapshot) = snapshot else {
        panic!("advertising() takes a snapshot");
    };
    snapshot.meta = meta;
    DirectAgentOutput::Snapshot(snapshot)
}

/// A configuration option of `category` with `choices` as (ID, name) pairs, `current` its value.
fn option(
    id: &str,
    category: ConfigCategory,
    current: &str,
    choices: &[(&str, &str)],
) -> ConfigOption {
    ConfigOption {
        id: id.into(),
        name: id.into(),
        category,
        current: current.into(),
        choices: choices
            .iter()
            .map(|(id, name)| ConfigChoice {
                id: (*id).into(),
                name: (*name).into(),
            })
            .collect(),
    }
}

/// An agent command named `name` with `description`.
fn command(name: &str, description: Option<&str>) -> CommandInfo {
    CommandInfo {
        name: name.into(),
        description: description.map(Into::into),
    }
}

/// What an Antigravity-like agent advertises: the Guarded mode, a model and an effort option, and two commands of its
/// own, `compact` (described) and `memory`.
fn settings() -> SessionMeta {
    SessionMeta {
        modes: vec![ModeInfo {
            id: "auto".into(),
            name: "Guarded".into(),
            description: None,
        }],
        current_mode: Some("auto".into()),
        config_options: vec![
            option(
                "model",
                ConfigCategory::Model,
                "neon",
                &[("neon", "Gemini 4 Neon"), ("carbon", "Gemini 4 Carbon")],
            ),
            option(
                "effort",
                ConfigCategory::Effort,
                "low",
                &[("low", "Low"), ("high", "High")],
            ),
        ],
        commands: vec![
            command("compact", Some("Summarize the conversation")),
            command("memory", None),
        ],
        // The slash-menu tests that use this were written for an agent that takes a prompt only between turns, so the
        // mid-turn flag (R-ATSYP) stays off here.
        ..SessionMeta::default()
    }
}

/// `SetConfigOption` for `option_id` and `value`, as delivered.
fn set_config(option_id: &str, value: &str) -> (DirectAgentInput, bool) {
    (
        DirectAgentInput::SetConfigOption {
            option_id: option_id.into(),
            value: value.into(),
        },
        true,
    )
}

/// The fixture session's agent as the slash-command menu names it: the harness's product name for Antigravity (ACP),
/// the launch [`direct_sessions`] lists.
fn agent_name() -> &'static str {
    crate::harness::name(farhelm_proto::LaunchHarness::AntigravityAcp)
}

/// `label` without the origin prefix a command row's accessible name opens with, Farhelm's or the fixture agent's
/// ([`super::slash::origin_prefix`]); a choice row's label, which has none, as it is.
fn without_origin(label: &str) -> &str {
    let farhelm = super::slash::origin_prefix(super::slash::FARHELM_NAME);
    let agent = super::slash::origin_prefix(agent_name());
    label
        .strip_prefix(farhelm.as_str())
        .or_else(|| label.strip_prefix(agent.as_str()))
        .unwrap_or(label)
}

impl Harness<'_> {
    /// Type `text` into the focused editor, as the user does, and settle.
    fn type_in(&mut self, text: &str) {
        self.cx.simulate_input(text);
        settle(self.cx);
    }

    /// Whether the view's slash-command menu is open.
    fn menu_open(&mut self) -> bool {
        let view = self.view.clone();
        self.cx
            .update(|window, cx| view.read(cx).slash_open(window, cx))
    }

    /// The open menu's rows as assistive technology names them, top to bottom, in a fresh frame, with each command
    /// row's origin prefix ("Farhelm command: ") taken off: most slash-menu tests are about which rows are listed and
    /// what they say, and the prefix is pinned on its own ([`Harness::menu_labels`], R-QHC43).
    fn menu_rows(&mut self) -> Vec<String> {
        self.menu_labels()
            .iter()
            .map(|label| without_origin(label).to_owned())
            .collect()
    }

    /// The open menu's rows' whole accessible names, origin prefix included, top to bottom, in a fresh frame.
    fn menu_labels(&mut self) -> Vec<String> {
        test_support::frame(self.cx)
            .into_iter()
            .filter(|node| {
                node.role == Some(gpui::Role::ListBoxOption)
                    && node
                        .element_id
                        .as_deref()
                        .is_some_and(|id| id.starts_with(super::slash::MENU_ID))
            })
            .filter_map(|node| node.label.map(|label| label.to_string()))
            .collect()
    }

    /// The menu's rows for the current draft and the highlighted one, as the view reads them.
    fn highlighted(&mut self) -> Option<super::slash::Entry> {
        self.read(|view, cx| {
            view.slash_shown(cx)
                .and_then(|shown| shown.selected().cloned())
        })
    }

    /// Click the menu row with element id `id`, found in a fresh frame (a row's id is made from what it shows).
    fn click_row(&mut self, id: &str) {
        let at = test_support::frame(self.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("{id} was not drawn"))
            .bounds
            .center();
        self.cx.simulate_click(at, Modifiers::none());
        settle(self.cx);
    }

    /// Whether the prompt editor holds focus.
    fn editor_focused(&mut self) -> bool {
        let editor = self.read(|view, cx| view.composer_focus(cx)).unwrap();
        test_support::focused(self.cx, &editor)
    }
}

/// Why: the menu is how a user finds what the surface can do (R-QHC43): Farhelm's own commands must come first, in a
/// fixed order, so they are always where the user expects, and typing must narrow the list as a command line completes,
/// so a long list of the agent's commands stays usable.
///
/// Spec: with the agent advertising `compact` and `memory`, typing `/` opens the menu listing `/clear`, `/model`,
/// `/effort`, `/compact` (with its description) and `/memory`, in that order; typing `m` narrows it to `/model` and
/// `/memory`; a line break, or an argument after anything but `/model` and `/effort`, reads as no menu.
#[gpui::test]
fn typing_a_slash_lists_the_built_in_commands_first_and_filters_as_you_type(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    assert!(!h.menu_open(), "the premise: no menu before the slash");
    h.type_in("/");
    assert!(h.menu_open(), "a slash opens the menu");
    assert_eq!(
        h.menu_rows(),
        [
            "/clear — Discard queued prompts and start a new conversation if idle",
            "/model — Choose the agent's model",
            "/effort — Choose the agent's reasoning effort",
            "/compact — Summarize the conversation",
            "/memory",
        ]
    );
    assert!(h.editor_focused(), "the menu takes no focus");
    h.type_in("m");
    assert_eq!(
        h.menu_rows(),
        ["/model — Choose the agent's model", "/memory"]
    );
    for (draft, reads) in [
        ("/", true),
        ("/mo", true),
        ("/model hi", true),
        ("/compact now", false),
        ("/mo\nmore", false),
        ("model", false),
    ] {
        assert_eq!(
            super::slash::query(draft).is_some(),
            reads,
            "{draft:?} reads as a menu: {reads}"
        );
    }
}

/// Why: the menu is driven from the editor, which keeps focus, so its arrows must win over the prompt history's for as
/// long as it is open (the draft is one line, where Up would start a walk), and Enter and a click must act on the row the
/// user sees highlighted, with focus left in the editor (R-1A6DV, R-RWZ0K).
///
/// Spec: with `first` in the prompt history, `/` highlights `/clear`; Down highlights `/model` and Up `/clear` again,
/// the draft staying `/`; Up from the first row wraps to the last. Down to `/model` and Enter fills the editor with
/// `/model ` and the menu stays open on the model's choices; a click on `Gemini 4 Carbon` sends `SetConfigOption`
/// for the model option with `carbon`, empties the editor, closes the menu and leaves the editor focused.
#[gpui::test]
fn the_arrows_move_the_menus_highlight_and_enter_or_a_click_runs_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(vec![user_prompt("first")], None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.type_in("/");
    use super::slash::{Builtin, Entry};
    assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Clear)));
    keys(h.cx, "down");
    assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Model)));
    keys(h.cx, "up");
    assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Clear)));
    assert_eq!(
        h.read(|view, cx| view.draft(cx)),
        Some("/".into()),
        "the arrows walked no history"
    );
    keys(h.cx, "up");
    assert!(
        matches!(h.highlighted(), Some(Entry::Agent { name, .. }) if name.raw() == "memory"),
        "Up from the first row wraps to the last"
    );
    keys(h.cx, "down down");
    assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Model)));
    keys(h.cx, "enter");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/model ".into()));
    assert!(h.sent().is_empty(), "choosing /model alone sends nothing");
    assert!(h.menu_open(), "the menu stays open, now on the choices");
    assert_eq!(
        h.menu_rows(),
        ["Gemini 4 Neon (neon) · current", "Gemini 4 Carbon (carbon)"]
    );
    h.click_row("direct-agent-slash-choice-carbon");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    assert!(!h.menu_open());
    assert!(h.editor_focused(), "the click left focus in the editor");
}

/// Why: the slash menu is a field-driven list, not a dropdown, so a pointer resting over it only shades rows for
/// clicking and never moves the highlight Enter runs (R-9GM3R, R-51AQN). Were hover to move it, a pointer left over
/// Farhelm's `/clear` would turn an Enter meant for the row the arrows picked into a discard of the waiting prompts.
///
/// Spec: `/` highlights `/clear` and Down highlights `/model`. With the pointer then moved onto the `/clear` row (and
/// no button held), `/model` stays highlighted, and Enter fills the editor with `/model ` and sends nothing.
#[gpui::test]
fn pointer_hover_never_moves_the_slash_menus_highlight(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.type_in("/");
    use super::slash::{Builtin, Entry};
    keys(h.cx, "down");
    assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Model)));
    let clear = super::slash::row_id(&Entry::Builtin(Builtin::Clear));
    let over = test_support::frame(h.cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(clear.as_ref()))
        .unwrap_or_else(|| panic!("{clear} was not drawn"))
        .bounds;
    h.rest_on(over.center());
    // The row's own hover help is the premise that the pointer really hovers it: only the topmost hitbox under the
    // pointer gets it, so a row covered, clipped or scrolled out of view would fail here rather than pass vacuously.
    advance(h.cx, crate::layers::HOVER_DELAY);
    assert_eq!(
        h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
            .map(|shown| shown.text.to_string())
            .as_deref(),
        Some("Discard queued prompts and start a new conversation if idle"),
        "the premise: the pointer hovers the `/clear` row"
    );
    assert!(h.editor_focused(), "the premise: the keys reach the editor");
    assert_eq!(
        h.highlighted(),
        Some(Entry::Builtin(Builtin::Model)),
        "hover left the highlight on `/model`"
    );
    keys(h.cx, "enter");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/model ".into()));
    assert!(
        h.sent().is_empty(),
        "Enter ran `/model`, not the hovered `/clear`"
    );
}

/// Why: the menu stays open while Shift+Tab takes focus to the transcript (R-7Q1B1), and it never takes focus itself
/// (R-RWZ0K), so a click on a row can arrive with focus outside the editor. A row that fills the editor, `/model`, opens
/// its choice list there, and the keys that pick a choice must reach the editor, not the transcript: a click on a row
/// brings focus back to the editor (R-51AQN, R-1AA63), through the focus coordinator (R-J71VR).
///
/// Spec: with `/mo` typed and Shift+Tab having moved focus to the transcript's stop (the menu still open), a click on
/// the `/model` row fills the editor with `/model `, puts focus in the editor, and leaves the menu open on the model
/// choices; Down then highlights the next choice, `carbon`, and Enter sets the model to it.
#[gpui::test]
fn a_click_on_a_slash_row_brings_focus_back_to_the_editor(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.type_in("/mo");
    keys(h.cx, "shift-tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(super::view::TRANSCRIPT_STOP_ID),
        "the premise: Shift+Tab took focus to the transcript"
    );
    assert!(h.menu_open(), "the premise: the menu is still open");
    use super::slash::{Builtin, Entry};
    h.click_row(&super::slash::row_id(&Entry::Builtin(Builtin::Model)));
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/model ".into()));
    assert!(
        h.editor_focused(),
        "the click brought focus back to the editor"
    );
    assert_eq!(
        h.menu_rows(),
        ["Gemini 4 Neon (neon) · current", "Gemini 4 Carbon (carbon)"],
        "the premise: the menu now lists the model choices"
    );
    keys(h.cx, "down");
    assert!(
        matches!(h.highlighted(), Some(Entry::Choice { id, .. }) if id.raw() == "carbon"),
        "Down reached the editor and moved the menu's highlight"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
}

impl Harness<'_> {
    /// Undo in the prompt editor, as its key would: the edit command's action dispatched to the editor itself, so the
    /// test needs no platform's binding for it.
    fn undo(&mut self) {
        let editor = self
            .read(|view, cx| view.composer_focus(cx))
            .expect("the prompt editor is drawn");
        self.cx.update(|window, cx| {
            let undo = crate::components::EditCommand::Undo.action();
            editor.dispatch_action(&*undo, window, cx);
        });
        settle(self.cx);
    }
}

/// Why: the triage of `trailing-slash-completion-undo`. Tab completion replaced the draft through Kit's `set_value`,
/// which clears the editor's whole undo history, so Undo after a completion did nothing.
///
/// Spec: `/comp` and Tab complete the agent's `/compact ` and close the menu; Undo then brings back `/comp`. That the
/// completion raises no change event (it is no edit of the user's, R-51AQN) cannot be told apart here, since the view
/// would derive the same closed menu either way; the component test
/// `a_completion_joins_the_undo_history_and_reports_no_edit` checks it.
#[gpui::test]
fn undo_takes_back_a_slash_completion(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.type_in("/comp");
    assert_eq!(
        h.menu_rows(),
        ["/compact — Summarize the conversation"],
        "the premise: the agent's `compact` is the only row"
    );
    keys(h.cx, "tab");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/compact ")
    );
    assert!(
        !h.menu_open(),
        "the agent command's completion closed the menu"
    );
    h.undo();
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/comp"),
        "Undo takes back the completion"
    );
}

/// Why: the same triage. A completion that leaves the text as it was (`/clear` and Tab) still went through
/// `set_value` and cleared the undo history, so the user's next Undo did nothing at all.
///
/// Spec: `/clear` and Tab leave the text `/clear`; Undo then still steps back through the typing, to a shorter start
/// of `/clear`.
#[gpui::test]
fn undo_after_a_completion_that_changed_nothing_still_steps_back(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.type_in("/clear");
    assert!(h.menu_open(), "the premise: the menu is open over `/clear`");
    keys(h.cx, "tab");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear"),
        "the premise: Tab left the text as it was"
    );
    h.undo();
    let draft = h.read(|view, cx| view.draft(cx)).unwrap_or_default();
    assert!(
        draft.len() < "/clear".len() && "/clear".starts_with(draft.as_str()),
        "Undo stepped back through the typing: {draft:?}"
    );
}

/// Why: R-Y35VV and R-7Q1B1: plain Tab completes the menu's row only while it is open, and only from the editor; Shift+Tab
/// is never taken, so the transcript stays reachable backwards with the menu open, and Tab there must not complete the
/// editor's draft from afar. Once the menu is closed, Tab moves focus as in any text field.
///
/// Spec: `/mo` and Tab leave `/model ` in the focused editor; Shift+Tab then reaches the transcript's stop with the
/// menu still open, and Tab from there returns to the editor with the draft unchanged. Escape closes the menu, and Tab
/// then leaves the editor for the window's next stop.
#[gpui::test]
fn tab_completes_the_open_menus_row_and_shift_tab_still_reaches_the_transcript(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.type_in("/mo");
    keys(h.cx, "tab");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/model ".into()));
    assert!(h.editor_focused(), "Tab completed rather than moved focus");
    keys(h.cx, "shift-tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(super::view::TRANSCRIPT_STOP_ID),
        "Shift+Tab reached the transcript with the menu open"
    );
    assert!(h.menu_open(), "the premise: the menu is still open");
    keys(h.cx, "tab");
    assert!(
        h.editor_focused(),
        "Tab from the transcript returned to the editor"
    );
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/model ".into()));
    keys(h.cx, "escape");
    assert!(!h.menu_open(), "the premise: Escape closed the menu");
    keys(h.cx, "tab");
    let after = h.cx.update(|_, cx| h.pane.read(cx).after.clone());
    assert!(
        test_support::focused(h.cx, &after),
        "with the menu closed Tab moves focus on"
    );
}

/// Why: R-QHC43 and R-ATSYP: Escape over the menu is the user putting the menu away, nothing more. Their draft, a
/// prompt they queued and the agent's running turn are all things an empty editor's Escape would take back (R-DBDAA),
/// and none of them may go with the menu. Closed, the menu stays closed while they look, and their next keystroke
/// brings it back.
///
/// Spec: with turn 1 running and the host holding `first`, `/mo` opens the menu; Escape closes it, leaving the draft
/// `/mo`, `first` held and nothing sent (no take-back, no cancel); the agent advertising again does not reopen it;
/// typing `d` does.
#[gpui::test]
fn escape_closes_the_menu_and_keeps_the_draft_and_the_turn(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        advertising(snapshot(Vec::new(), turn_one(), Vec::new()), settings()),
        &["first"],
    ));
    h.choose();
    assert_eq!(h.held(), ["first"]);
    h.type_in("/mo");
    assert!(h.menu_open());
    keys(h.cx, "escape");
    assert!(!h.menu_open(), "Escape closed the menu");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/mo".into()));
    assert_eq!(h.held(), ["first"]);
    assert!(h.sent().is_empty(), "no take-back or cancel went out");
    h.send(DirectAgentOutput::SessionMetaUpdated(settings()));
    assert!(
        !h.menu_open(),
        "an update the user did not make does not reopen it"
    );
    h.type_in("d");
    assert!(h.menu_open(), "the next edit opens it again");
}

/// Why: R-N40W8 has the ask bar show a waiting request's details and options in full; a menu opened while it waits must
/// not cover them, and a menu of one row must not land below the editor or on top of it either, which a placement
/// below the editor that flips only when it runs out of room would do.
///
/// Spec: `/clear` (one row) opens the menu wholly above the ask bar and editor's container; with a permission request
/// waiting, the menu ends above the ask bar's top.
#[gpui::test]
fn the_menu_opens_above_the_editor_and_any_waiting_request(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.type_in("/clear");
    assert_eq!(h.menu_rows().len(), 1, "the premise: a one-row menu");
    let menu = test_support::bounds(h.cx, super::slash::MENU_ID);
    let prompt = test_support::bounds(h.cx, super::slash::ANCHOR_ID);
    assert!(
        menu.bottom() <= prompt.top(),
        "the menu {menu:?} sits above the editor {prompt:?}"
    );
    keys(h.cx, "escape");
    h.send(DirectAgentOutput::TurnStarted {
        turn: 1,
        started_at_ms: 0,
    });
    h.send(DirectAgentOutput::PermissionRequested(three_way_ask(
        "r1", None,
    )));
    h.type_in("x");
    h.cx.simulate_keystrokes("backspace");
    settle(h.cx);
    assert!(h.menu_open(), "the premise: the menu is open again");
    let menu = test_support::bounds(h.cx, super::slash::MENU_ID);
    let ask = test_support::bounds(h.cx, ASK_BAR_ID);
    assert!(
        menu.bottom() <= ask.top(),
        "the menu {menu:?} leaves the ask bar {ask:?} uncovered"
    );
}

/// Why: R-35JH4 and R-F8PMQ: only what the user starts opens over their work. A draft that comes back when the view is
/// made again, or a history entry shown by Up, is text the user did not just type, and a menu popping up over the
/// transcript for it would be the app acting on its own.
///
/// Spec: with `/mo` typed and the menu open, a new view for the session opens on `/mo` with no menu; a sent `/foo`
/// (no command matches it) brought back by Up opens none either.
#[gpui::test]
fn a_restored_draft_and_a_history_walk_do_not_open_the_menu(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.type_in("/mo");
    assert!(h.menu_open(), "the premise: typing opened it");
    h.remount();
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/mo".into()));
    assert!(!h.menu_open(), "the restored draft opened no menu");
    assert!(!test_support::drawn(h.cx, super::slash::MENU_ID));
    // A restored draft puts the cursor at its start, so go to the end before erasing it.
    keys(h.cx, "end backspace backspace backspace");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    h.submit("/foo");
    h.send(user_prompt("/foo"));
    keys(h.cx, "up");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/foo".into()));
    assert!(!h.menu_open(), "the history entry opened no menu");
}

/// A clear discards the attachments on queued prompts. The chips still in the editor belong to the next prompt
/// (R-QHC43).
///
/// Spec: with a chip attached, `/clear` and Enter send exactly `NewConversation`, empty the editor, keep the chip and
/// close the menu.
#[gpui::test]
fn clear_asks_for_a_new_conversation_and_keeps_the_attachments(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo.toml");
    h.type_in("/clear");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
    assert!(!h.menu_open());
}

/// The supervisor's discard notice for `prompts` waiting prompts carrying `attachments` attachment references, as it
/// words it (`DiscardCounts::notice` in the supervisor).
fn discard_notice(prompts: usize, attachments: usize) -> DirectAgentOutput {
    let prompt = if prompts == 1 { "prompt" } else { "prompts" };
    let attachment = if attachments == 1 {
        "attachment"
    } else {
        "attachments"
    };
    DirectAgentOutput::Notice {
        kind: NoticeKind::Warning,
        text: format!("Discarded {prompts} waiting {prompt} ({attachments} {attachment})."),
    }
}

/// Why: R-QHC43: `/clear` discards the waiting prompts on the host alone, which reports one count once the discard is
/// saved. The app used to drain a queue of its own too and report a second count, and the two could disagree; it must
/// now discard nothing itself and say nothing of its own, and a discarded prompt must not come back by Up or go out
/// with the next prompt's files.
///
/// Spec: during a turn, `same` (with a chip) and `second` go out and the host lists both. `/clear` picked from the menu
/// sends exactly `NewConversation` and leaves the host's list as it was, with no count drawn. The host's empty queue
/// update and its one notice show the notice once and nothing held; the turn's end sends nothing; Up brings back
/// nothing; and `same` typed again goes with only the chip still in the editor.
#[gpui::test]
fn clear_leaves_the_count_to_the_host(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    assert!(h.editor_focused());
    h.attach_file(real_file(), "/srv/old");
    h.submit("same");
    h.submit("second");
    h.attach_file(real_file(), "/srv/new");
    assert_eq!(
        h.sent(),
        [
            (
                DirectAgentInput::SendPrompt {
                    text: "same".into(),
                    attachments: vec!["/srv/old".into()],
                },
                true
            ),
            send_prompt("second")
        ]
    );
    let mut listed = queue(&["same", "second"], 1);
    listed[0].attachments = vec!["/srv/old".into()];
    h.send(DirectAgentOutput::QueueUpdated {
        prompts: listed,
        retracted: None,
    });
    assert_eq!(
        h.held(),
        ["same", "second"],
        "the premise: the host holds both"
    );
    assert!(h.in_flight().is_empty());
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/new"]);
    h.type_in("/cl");
    assert_eq!(h.menu_rows().len(), 1);
    h.click_row("direct-agent-slash-clear");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert_eq!(h.held(), ["same", "second"], "only the host discards");
    let notice = "Discarded 2 waiting prompts (1 attachment).";
    let drawn = |h: &mut Harness<'_>| {
        let (texts, labels) = h.painted();
        texts
            .iter()
            .chain(&labels)
            .filter(|text| text.contains("Discarded"))
            .cloned()
            .collect::<Vec<_>>()
    };
    assert!(drawn(&mut h).is_empty(), "the app reports no count itself");
    h.fake().output(queue_updated(&[], 1));
    h.send(discard_notice(2, 1));
    assert!(h.held().is_empty());
    let shown = drawn(&mut h);
    assert!(
        !shown.is_empty() && shown.iter().all(|text| text.contains(notice)),
        "only the host's count is drawn: {shown:?}"
    );
    assert_eq!(h.read(|view, _| view.transcript().turn()), turn_one());
    h.send(turn_one_done());
    assert!(h.sent().is_empty());
    assert!(h.editor_focused());
    keys(h.cx, "up");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    h.submit("same");
    assert_eq!(
        h.sent(),
        [(
            DirectAgentInput::SendPrompt {
                text: "same".into(),
                attachments: vec!["/srv/new".into()],
            },
            true
        )]
    );
}

/// Why: a prompt still on its way when `/clear` goes may land on either side of the host's discard (R-A70GF). A
/// reconnect that finds it held settles it: it is the host's, shown as queued, and naming it uncertain or putting it
/// back in the editor would invite sending it twice.
///
/// Spec: with `same` sent while idle and `/clear` dispatched, a reattach whose snapshot holds `same` leaves nothing on
/// its way, no uncertain note, an empty editor and `same  queued` drawn, and sends nothing.
#[gpui::test]
fn a_send_before_clear_that_a_reconnect_finds_held_is_settled(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    assert!(h.editor_focused());
    h.submit("same");
    h.submit("/clear");
    assert_eq!(
        h.sent(),
        [
            send_prompt("same"),
            (DirectAgentInput::NewConversation, true)
        ]
    );
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(holding(snapshot(Vec::new(), None, Vec::new()), &["same"]));
    assert!(h.in_flight().is_empty());
    assert!(!h.has_element(UNCERTAIN_ID));
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    let held = format!("same{}", super::view::HELD_SUFFIX);
    assert!(h.painted().1.contains(&held));
    assert!(h.sent().is_empty());
}

/// A clear can account for a missing send. Restoring it to an empty editor would invite sending it again.
/// The exception belongs to that one send, so the next send of the same text still gets ordinary recovery.
#[gpui::test]
fn clear_leaves_a_missing_send_out_of_an_empty_editor(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    assert!(h.editor_focused());
    h.submit("same");
    assert_eq!(h.sent(), [send_prompt("same")]);
    h.submit("/clear");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    assert!(h.read(|view, _| view.sending().is_none()));
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert_eq!(
        test_support::label(h.cx, UNCERTAIN_ID).as_deref(),
        Some("Not sure if this prompt went through before /clear: same")
    );
    assert!(h.sent().is_empty());
    assert!(h.editor_focused());
    h.submit("same");
    assert_eq!(h.sent(), [send_prompt("same")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    assert!(!h.has_element(UNCERTAIN_ID));
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("same"));
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT)
    );
    assert!(h.sent().is_empty());
}

/// Why: the uncertainty note is the only trace of a send before `/clear` that a reconnect cannot account for, since the
/// clear keeps it out of the editor (R-ATSYP, R-A70GF), so it must say which prompt it means. A review found it naming
/// the prompt by its first line alone: a prompt of attachments alone, or one starting with a blank line, left the note
/// ending in a bare dash. This test and the next pin the two shapes.
///
/// Spec: with `Cargo.toml` uploaded to host path `/srv/up/Cargo-2.toml` and no text, Enter sends a prompt of the file
/// alone; `/clear` is dispatched and the link drops before either is answered. A reattach to a snapshot without the
/// prompt names it as uncertain by the file's name as its chip showed it, `Delivery uncertain for the prompt before
/// /clear — Cargo.toml`, leaves the editor empty and sends nothing.
#[gpui::test]
fn an_uncertain_send_of_attachments_alone_is_named_by_its_file(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo-2.toml");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt_with("", &["/srv/up/Cargo-2.toml"])]);
    h.submit("/clear");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    assert_eq!(
        test_support::label(h.cx, UNCERTAIN_ID).as_deref(),
        Some("Not sure if this prompt went through before /clear: Cargo.toml")
    );
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert!(h.read(|view, _| view.chips().is_empty()));
    assert!(h.sent().is_empty());
}

/// Why: the companion of the test above for a prompt whose text starts with a blank line (Shift+Enter first): its first
/// line is empty, so the note named nothing though the prompt has words.
///
/// Spec: Shift+Enter, then `deploy it` and Enter, sends `\ndeploy it`; `/clear` is dispatched and the link drops before
/// either is answered. A reattach to a snapshot without the prompt names it as uncertain by its first line that is not
/// blank, `Delivery uncertain for the prompt before /clear — deploy it`, and sends nothing.
#[gpui::test]
fn an_uncertain_send_starting_with_a_blank_line_is_named_by_its_words(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    keys(h.cx, "shift-enter");
    h.submit("deploy it");
    assert_eq!(h.sent(), [send_prompt("\ndeploy it")]);
    h.submit("/clear");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    assert_eq!(
        test_support::label(h.cx, UNCERTAIN_ID).as_deref(),
        Some("Not sure if this prompt went through before /clear: deploy it")
    );
    assert!(h.sent().is_empty());
}

/// Why: the note that a prompt sent before `/clear` may not have gone is the only trace of that prompt, since the clear
/// keeps it out of the editor. A setting change sends no prompt and settles none, so it must leave the note (R-A70GF);
/// a successful `/model` used to clear it along with the last refusal.
///
/// Spec: with "same" sent, `/clear` dispatched and the link dropping before either echo, a reattach to an empty snapshot
/// names "same" as uncertain. `/model carbon` and Enter then send the setting, and the uncertainty note still names it.
#[gpui::test]
fn a_setting_change_keeps_the_note_about_a_send_before_clear(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    assert!(h.editor_focused(), "the premise: the editor has focus");
    h.submit("same");
    h.submit("/clear");
    assert_eq!(
        h.sent(),
        [
            send_prompt("same"),
            (DirectAgentInput::NewConversation, true)
        ]
    );
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    let uncertain = "Not sure if this prompt went through before /clear: same";
    assert_eq!(
        test_support::label(h.cx, UNCERTAIN_ID).as_deref(),
        Some(uncertain),
        "the premise: the reattach names the send as uncertain"
    );

    h.type_in("/model carbon");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    assert_eq!(
        test_support::label(h.cx, UNCERTAIN_ID).as_deref(),
        Some(uncertain),
        "the setting change left the note"
    );
}

impl Harness<'_> {
    /// Leave a real upload failure in the upload strip, including host text that must be escaped.
    /// The failure must survive both a refused clear and a successful dispatch.
    fn fail_upload(&mut self) {
        self.drop_file(&real_file());
        let uploads = self.transfers.take();
        assert_eq!(uploads.len(), 1);
        let Some(FakeTransfer::Upload { answer, .. }) = uploads.into_iter().next() else {
            panic!("the drop must start an upload");
        };
        answer.answer(Err(farhelm_helm_client::TransferError::Refused {
            status: 413,
            message: "no\u{202e}space".into(),
        }));
        settle(self.cx);
        let label = test_support::label(self.cx, crate::terminal::attachments::STRIP_ID).unwrap();
        assert!(label.contains("no<U+202E>space"), "{label}");
    }
}

/// A local refusal discards nothing (R-QHC43). The draft and chips survive startup, and the refusal must be readable
/// alongside an existing upload failure. Ready retires the refusal and sends nothing on its own.
#[gpui::test]
fn a_refused_clear_keeps_the_draft_and_the_upload_warning(cx: &mut TestAppContext) {
    use crate::terminal::attachments::STRIP_ID;
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    assert!(h.editor_focused());
    h.submit("keep");
    assert_eq!(h.sent(), [send_prompt("keep")]);
    h.attach_file(real_file(), "/srv/keep");
    h.fail_upload();
    assert_eq!(h.in_flight(), ["keep"]);
    let upload = test_support::label(h.cx, STRIP_ID).unwrap();
    assert!(h.editor_focused());
    h.type_in("/clear");
    assert!(h.editor_focused());
    keys(h.cx, "escape enter");
    assert!(h.sent().is_empty());
    assert_eq!(h.in_flight(), ["keep"]);
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
    assert_eq!(
        test_support::label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
        Some(NOT_READY_TEXT)
    );
    assert_eq!(test_support::label(h.cx, STRIP_ID), Some(upload));
    h.send(phase_changed(DirectAgentPhase::Ready));
    assert!(!h.has_element(CLEAR_REFUSAL_ID));
    assert!(h.sent().is_empty());
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
}

/// The attachment limit warns beside the editor. A refusal of `/clear` needs its own line even with that warning up,
/// or the user can't tell why nothing ran, and a dispatch must leave the warning, or they can't tell why the extra file
/// never became a chip.
#[gpui::test]
fn clear_keeps_the_attachment_limit_warning(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.remount_with_chips("/clear", 32);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    assert_eq!(h.read(|view, _| view.chips().len()), 32);
    h.drop_file(&real_file());
    h.assert_attachment_note(ONE_REFUSED);
    assert!(h.editor_focused());
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert!(h.has_element(CLEAR_REFUSAL_ID));
    h.assert_attachment_note(ONE_REFUSED);
    h.send(phase_changed(DirectAgentPhase::Ready));
    assert!(h.editor_focused());
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    h.assert_attachment_note(ONE_REFUSED);
    assert_eq!(h.read(|view, _| view.chips().len()), 32);
}

/// Reattach can replace every transcript row, so the uncertain send is named beside the editor instead. In a short
/// pane, the failed upload and the escaped uncertain prompt must both stay visible without displacing a later draft or
/// taking focus. Check the actual positions in one frame, as labels alone survive occlusion.
#[test]
fn an_uncertain_send_stays_visible_beside_an_upload_failure() {
    use crate::terminal::attachments::STRIP_ID;
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut meta = settings();
        meta.commands.push(command("evil\u{202e}cmd", None));
        h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
        h.choose();
        assert!(h.editor_focused());
        h.type_in("/ev");
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt("/evil\u{202e}cmd")]);
        h.submit("second");
        assert_eq!(h.sent(), [send_prompt("second")]);
        h.attach_file(real_file(), "/srv/keep");
        h.fail_upload();
        assert!(h.editor_focused());
        h.submit("/clear");
        assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
        h.type_in("next");
        h.fake().drop_proven_link();
        settle(h.cx);
        h.attach(snapshot(Vec::new(), None, Vec::new()));
        h.resize(230.);
        assert!(h.editor_focused());
        assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("next"));
        assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
        assert!(h.sent().is_empty());
        assert_eq!(
            test_support::label(h.cx, UNCERTAIN_ID).as_deref(),
            Some("Not sure if this prompt went through before /clear: /evil<U+202E>cmd")
        );
        assert!(
            test_support::label(h.cx, STRIP_ID)
                .unwrap()
                .contains("no<U+202E>space")
        );
        let nodes = test_support::frame(h.cx);
        let mut end = px(0.);
        for id in [STRIP_ID, UNCERTAIN_ID, "direct-agent-chip-0", COMPOSER_ID] {
            let bounds = nodes
                .iter()
                .find(|node| node.element_id.as_deref() == Some(id))
                .unwrap_or_else(|| panic!("{id} missing"))
                .bounds;
            assert!(
                bounds.top() >= end && bounds.size.height > px(0.) && bounds.bottom() <= px(230.),
                "{id} at {bounds:?} should fit below {end:?}"
            );
            end = bounds.bottom();
        }
        let (texts, labels) = h.painted();
        assert!(
            texts.iter().any(|text| text.contains("/evil<U+202E>cmd")),
            "{texts:?}"
        );
        assert!(
            texts
                .iter()
                .chain(&labels)
                .all(|text| !text.contains('\u{202e}'))
        );
        h.type_in("!");
        assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("next!"));
    });
}

/// Where the element with id `id` lies in a frame's record ([`test_support::frame`]). Looked up by element id rather
/// than through [`test_support::bounds`], which finds only debug selectors, and the editor registers none.
fn node_bounds(nodes: &[gpui::DriverNode], id: &str) -> gpui::Bounds<gpui::Pixels> {
    nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("{id} was not drawn"))
        .bounds
}

/// The supervisor's notice of what a `/clear` discarded, with the reason the conversation stayed open (R-QHC43). It
/// arrives as the newest transcript row when the clear could not start a fresh conversation, so nothing replaces the
/// transcript under it.
const HOST_DISCARD: &str = concat!(
    "Discarded 2 waiting prompts (3 attachments). ",
    "The conversation stays open because the agent is working on a turn. Try /clear again after it ends."
);

/// Why: a `/clear` that cannot start a fresh conversation leaves a long transcript in place, with the supervisor's
/// count of the prompts and attachments it discarded as the newest row (R-QHC43). The upload strip used to be drawn
/// over the bottom right of the transcript, and a failure stays there until the next admitted offer, so it covered
/// that count; scrolling up only moves the bottom row further down, so nothing uncovered it (R-0GZCQ, R-EDBS2).
///
/// Spec: following a long transcript whose last row is the host's discard warning, a failed upload's strip leaves
/// every painted line of that warning wholly inside the transcript's visible area and clear of the strip, and the
/// reader still follows the bottom. Real text, since where the warning wraps decides what the strip could cover.
#[test]
fn a_host_discard_count_at_the_bottom_stays_clear_of_an_upload_failure() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(
            vec![
                long_reply(100),
                DirectAgentOutput::Notice {
                    kind: NoticeKind::Warning,
                    text: HOST_DISCARD.into(),
                },
            ],
            turn_one(),
            Vec::new(),
        ));
        h.choose();
        let (offset, max) = h.scroll();
        assert!(
            max > px(0.) && offset == -max,
            "the premise: a long transcript, followed at its bottom ({offset:?} of {max:?})"
        );
        h.fail_upload();
        let (offset, max) = h.scroll();
        assert_eq!(
            offset, -max,
            "the strip's arrival kept the reader at the bottom"
        );

        let nodes = test_support::frame(h.cx);
        let strip = node_bounds(&nodes, STRIP_ID);
        let transcript = node_bounds(&nodes, super::view::TRANSCRIPT_ID);
        // A wrapped paragraph is recorded as one painted text whose bounds cover all its lines, and every host value
        // is painted inside direction isolates (R-BHA03).
        let warning = nodes
            .iter()
            .flat_map(|node| &node.texts)
            .find(|text| text.text.contains("Discarded"))
            .expect("the premise: the warning is painted");
        assert_eq!(
            warning.text.trim().trim_matches(['\u{2066}', '\u{2069}']),
            HOST_DISCARD,
            "the premise: the warning is painted whole"
        );
        let line_height = h.read(|view, cx| {
            CellMetrics::measure(view.text_size(), cx)
                .unwrap()
                .line_height()
        });
        assert!(
            warning.bounds.size.height > line_height,
            "the premise: the warning wraps, so more than its last line is at stake: {:?}",
            warning.bounds
        );
        assert!(
            warning.visible_bounds == warning.bounds
                && warning.bounds.intersect(&transcript) == warning.bounds,
            "the warning at {:?} is not wholly visible in the transcript at {transcript:?}",
            warning.bounds
        );
        assert!(
            !warning.bounds.intersects(&strip),
            "the warning at {:?} is under the strip at {strip:?}",
            warning.bounds
        );
    });
}

/// Why: the strip takes room from the transcript instead of covering it, and that must cost the transcript nothing in
/// the steady state: a pane with no upload running and no failure standing keeps the transcript as tall as before
/// (R-HD5JQ), and the room comes back when the strip goes.
///
/// Spec: with no strip the transcript reaches down to the prompt area; while a failure shows, the strip sits between
/// them and the transcript is shorter by exactly the strip's height; once an admitted offer clears the failure, the
/// transcript reaches the prompt area again.
#[gpui::test]
fn the_transcript_gives_the_strip_room_only_while_it_shows(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
    h.choose();
    let transcript =
        |h: &mut Harness<'_>| test_support::bounds(h.cx, super::view::TRANSCRIPT_STOP_ID);
    let prompt_area = |h: &mut Harness<'_>| test_support::bounds(h.cx, super::slash::ANCHOR_ID);
    assert!(
        !test_support::drawn(h.cx, STRIP_ID),
        "the premise: nothing to say"
    );
    let before = transcript(&mut h);
    assert_eq!(before.bottom(), prompt_area(&mut h).top());

    h.fail_upload();
    let during = transcript(&mut h);
    let strip = test_support::bounds(h.cx, STRIP_ID);
    assert_eq!(during.bottom(), strip.top());
    assert_eq!(strip.bottom(), prompt_area(&mut h).top());
    assert_eq!(during.size.height, before.size.height - strip.size.height);

    h.attach_file(real_file(), "/srv/keep");
    assert!(
        !test_support::drawn(h.cx, STRIP_ID),
        "the admitted offer cleared the failure"
    );
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
    assert_eq!(transcript(&mut h).bottom(), prompt_area(&mut h).top());
}

impl Harness<'_> {
    /// Answer the upload at the head of the queue, of `path`, with a refusal the strip shows as a failure line.
    fn fail_next_upload(&mut self, path: &Path) {
        self.fail_next_upload_saying(path, "disk full");
    }

    /// [`Self::fail_next_upload`] with the helm's reason `message`, for a test that must tell one failure line from
    /// another.
    fn fail_next_upload_saying(&mut self, path: &Path, message: &str) {
        self.upload(UploadSource::File(path.to_path_buf()))
            .answer(Err(TransferError::Refused {
                status: 507,
                message: message.into(),
            }));
        settle(self.cx);
    }

    /// Check that the prompt area got the height it asked for while the strip shows, and return the strip's bounds:
    /// every one of `rows` (the editor, and the request's parts when one is up) lies wholly inside the prompt area,
    /// the prompt area ends above the status line, and the status line is inside the surface. The prompt area may
    /// shrink (it sets `min_h_0`), so a strip that takes more than its slot shows here as rows spilling out of the
    /// prompt area, not as the prompt area leaving the pane. The caller checks the strip against its slot afterwards
    /// ([`assert_strip_in_its_slot`]), so a squeeze is reported first.
    fn assert_prompt_area_fits(&mut self, rows: &[&str]) -> gpui::Bounds<gpui::Pixels> {
        let nodes = test_support::frame(self.cx);
        let pane = node_bounds(&nodes, VIEW_ID);
        let strip = node_bounds(&nodes, STRIP_ID);
        let area = node_bounds(&nodes, super::slash::ANCHOR_ID);
        let status = node_bounds(&nodes, super::view::STATUS_ID);
        let geometry =
            format!("pane {pane:?}, strip {strip:?}, prompt area {area:?}, status {status:?}");
        assert!(
            strip.bottom() <= area.top() && area.bottom() <= status.top(),
            "{geometry}"
        );
        assert!(status.intersect(&pane) == status, "{geometry}");
        for id in rows {
            let row = node_bounds(&nodes, id);
            assert!(
                !row.is_empty() && row.intersect(&area) == row,
                "{id} at {row:?} spills out of the prompt area: {geometry}"
            );
        }
        strip
    }
}

/// The strip keeps to the one slot the editor's budgets give it and the slash menu together (`STRIP_ROOM`, the menu's
/// least room).
fn assert_strip_in_its_slot(strip: gpui::Bounds<gpui::Pixels>) {
    assert!(
        strip.size.height > px(0.) && strip.size.height <= px(super::slash::MENU_MIN_ROOM),
        "{strip:?}"
    );
}

/// Why: an offer of many files that all fail leaves one failure line per file in the strip (up to the 32 a draft
/// takes), and every one must stay readable (R-EDBS2). As a row of the surface's own layout, a strip that tall would
/// push the editor and the status line out of the pane, so it keeps to its slot and scrolls.
///
/// Spec: after 32 failed uploads from one drop, the strip names all 32 failures, is no taller than its slot, and the
/// editor and the status line stay wholly inside the surface below it. Real text, since line heights decide what fits.
#[test]
fn a_batch_of_failed_uploads_never_pushes_the_editor_out() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
        h.choose();
        let file = real_file();
        h.drop_files(&vec![file.clone(); 32]);
        for _ in 0..32 {
            h.fail_next_upload(&file);
        }
        assert_eq!(h.read(|view, cx| view.attachment_lines(cx)).len(), 32);
        let label = test_support::label(h.cx, STRIP_ID).unwrap();
        assert_eq!(label.matches("disk full").count(), 32, "{label}");
        let strip = h.assert_prompt_area_fits(&[COMPOSER_ID]);
        assert_strip_in_its_slot(strip);
    });
}

/// Why: the editor's height cap (`fit_composer`) and the room a permission request's buttons need (`ASK_CONTROLS`)
/// are budgets of the whole pane that keep one slot for the upload strip and the slash menu together. A strip that
/// took more than that slot would take the difference from the prompt area, which then squeezes: the editor or the
/// request's buttons spill over the status line or are clipped.
///
/// Spec: with 29 failures standing, three chips, the attachment limit's warning and a 20-line draft in a 560 px pane,
/// the editor stays inside the prompt area above the status line; with a permission request up in a 420 px pane, so
/// do the request's details, answers and key hint. The strip keeps to its slot in both. Real text, since line heights
/// decide what fits.
#[test]
fn many_upload_failures_leave_a_long_draft_and_a_request_their_room() {
    use super::view::{ATTACHMENT_NOTE_ROW_ID, CHIPS_ID};
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
        h.choose();
        let file = real_file();
        h.drop_files(&vec![file.clone(); 32]);
        for n in 0..3 {
            h.finish_upload(&file, &format!("/srv/up/{n}.toml"));
        }
        for _ in 3..32 {
            h.fail_next_upload(&file);
        }
        // An offer past the 29 free slots is refused whole, adding its warning without clearing the failures.
        h.drop_files(&vec![file.clone(); 30]);
        assert!(h.transfers.take().is_empty());
        assert!(h.has_element(ATTACHMENT_NOTE_ID));
        assert_eq!(h.read(|view, cx| view.attachment_lines(cx)).len(), 29);
        assert_eq!(h.read(|view, _| view.chips().len()), 3);
        assert!(h.editor_focused());
        for n in 0..20 {
            if n > 0 {
                keys(h.cx, "shift-enter");
            }
            h.type_in(&format!("draft line {n}"));
        }
        assert_eq!(
            h.read(|view, cx| view.draft(cx))
                .map(|draft| draft.lines().count()),
            Some(20),
            "the premise: a draft taller than the editor's cap"
        );
        let drafting = h.assert_prompt_area_fits(&[COMPOSER_ID, CHIPS_ID, ATTACHMENT_NOTE_ROW_ID]);

        let mut request = three_way_ask("r1", Some("t1"));
        request.title = WRAPPING_ASK_TITLE.into();
        request.body = long_edit_body();
        h.send(DirectAgentOutput::PermissionRequested(request));
        h.resize(420.);
        assert!(h.has_element(ASK_BAR_ID), "the premise: the request is up");
        let answers = [0, 1, 2].map(|i| format!("{}-{i}", super::view::ASK_OPTION_ID));
        let mut rows = vec![
            COMPOSER_ID,
            ASK_BAR_ID,
            ASK_DETAILS_ID,
            super::view::ASK_KEYS_ID,
        ];
        rows.extend(answers.iter().map(String::as_str));
        let asking = h.assert_prompt_area_fits(&rows);
        assert_strip_in_its_slot(drafting);
        assert_strip_in_its_slot(asking);
    });
}

impl Harness<'_> {
    /// Drop `count` copies of a real file in one gesture and fail each upload in turn, the `n`th with the reason
    /// `reason n`, so the strip holds one distinguishable failure line per file. One gesture, since a later drop would
    /// clear the lines before it.
    fn fail_uploads(&mut self, count: usize) {
        let file = real_file();
        self.drop_files(&vec![file.clone(); count]);
        for n in 0..count {
            self.fail_next_upload_saying(&file, &format!("reason {n}"));
        }
    }

    /// How far the upload strip is scrolled down and how far it can scroll, as [`Self::scroll`] reports the
    /// transcript's: the offset runs from zero at the top to minus the second value at the end.
    fn strip_scroll(&mut self) -> (gpui::Pixels, gpui::Pixels) {
        test_support::redraw(self.cx);
        let scroll = self.read(|view, cx| view.strip_scroll(cx));
        (scroll.offset().y, scroll.max_offset().y)
    }
}

/// Why: R-W4PPP, R-A06TZ, R-KNSJK and R-7Q1B1: the upload strip keeps to a two-line slot and scrolls past it, and its
/// lines hold nothing focusable. It used to scroll by the wheel alone, so a keyboard user could reach only the failures
/// that happened to fit; as the component layer's scroll stop it is a named Tab stop the scroll keys scroll.
///
/// Spec: with six failures standing, far more than the strip's slot shows, and the editor focused, Shift+Tab puts focus
/// on the strip, a status named by all six lines. Home scrolls it to its top, Down moves it down but short of its end,
/// End to its end and Page Up up again; nothing is typed into the editor, and Tab returns to the editor. Real text,
/// since line heights decide what overflows.
#[test]
fn an_overflowing_upload_strip_is_a_named_tab_stop_the_scroll_keys_scroll() {
    // Six, so the strip hides more than one Down step (40 px): with fewer, Down could land on the end and End would
    // have nothing left to show.
    const FAILURES: usize = 6;
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
        h.choose();
        h.fail_uploads(FAILURES);
        let (_, hidden) = h.strip_scroll();
        assert!(
            hidden > px(0.),
            "the premise: the failures overflow the strip's slot"
        );
        assert!(h.editor_focused(), "the premise: the editor has focus");

        keys(h.cx, "shift-tab");
        assert_eq!(
            test_support::focused_id(h.cx).as_deref(),
            Some(STRIP_ID),
            "Shift+Tab from the editor reached the strip"
        );
        let stop = test_support::frame(h.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(STRIP_ID))
            .expect("the strip is drawn");
        assert_eq!(stop.role, Some(gpui::Role::Status));
        let label = stop.label.expect("the strip is named");
        for n in 0..FAILURES {
            assert!(label.contains(&format!("reason {n}")), "{label}");
        }

        keys(h.cx, "home");
        assert_eq!(h.strip_scroll().0, px(0.), "Home scrolled to the top");
        keys(h.cx, "down");
        let (down, hidden) = h.strip_scroll();
        assert!(down < px(0.), "Down scrolled down, to {down:?}");
        assert!(
            down > -hidden,
            "the premise: Down left the strip short of its end ({down:?} of {hidden:?}), so End has a way to go"
        );
        keys(h.cx, "end");
        let (end, hidden) = h.strip_scroll();
        assert_eq!(end, -hidden, "End scrolled to the end");
        keys(h.cx, "pageup");
        let (up, _) = h.strip_scroll();
        assert!(up > end, "Page Up scrolled up from the end, to {up:?}");
        assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));

        keys(h.cx, "tab");
        assert!(
            h.editor_focused(),
            "Tab from the strip returned to the editor"
        );
    });
}

/// Why: R-EDBS2: an upload's failure must be visible. The strip lists failures oldest first in a two-line slot, so a
/// failure arriving below a full slot used to stay out of view until the user scrolled, with nothing on screen saying
/// it had come; the same held for a reader who had scrolled the strip back up.
///
/// Spec: with three failures from one drop standing and the fourth upload still running, the strip scrolled to its top
/// from the keyboard, the fourth failure's line is painted wholly inside the strip once it arrives. Real text, since
/// line heights decide what overflows.
#[test]
fn a_new_upload_failure_scrolls_into_view_in_a_full_strip() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
        h.choose();
        let file = real_file();
        h.drop_files(&vec![file.clone(); 4]);
        for n in 0..3 {
            h.fail_next_upload_saying(&file, &format!("reason {n}"));
        }
        keys(h.cx, "shift-tab");
        assert_eq!(
            test_support::focused_id(h.cx).as_deref(),
            Some(STRIP_ID),
            "the premise: the strip has focus"
        );
        keys(h.cx, "home");
        let (top, hidden) = h.strip_scroll();
        assert!(
            top == px(0.) && hidden > px(0.),
            "the premise: an overflowing strip scrolled to its top ({top:?} of {hidden:?})"
        );

        h.fail_next_upload_saying(&file, "reason 3");
        let nodes = test_support::frame(h.cx);
        let strip = node_bounds(&nodes, STRIP_ID);
        let newest = nodes
            .iter()
            .flat_map(|node| &node.texts)
            .find(|text| text.text.contains("reason 3"))
            .expect("the premise: the newest failure is painted");
        assert!(
            newest.visible_bounds == newest.bounds
                && strip.intersect(&newest.bounds) == newest.bounds,
            "the newest failure at {:?} (visible {:?}) is not wholly inside the strip at {strip:?}",
            newest.bounds,
            newest.visible_bounds
        );
    });
}

/// Why: R-40VYY, R-CZFGC and R-WHJ9X: an inert surface, under the unreachable host's card, draws no Tab stop, so the
/// keyboard never lands behind the card. The strip still says what failed there, as a status with no stop.
///
/// Spec: with four failures standing, the strip is a Tab stop while live (the premise); made inert, it is still drawn
/// as a status named by its lines but tracks no focus, and no Tab press of more than the live view has stops reaches it
/// or leaves the view's key context on the focused path; made live again, it is a stop again.
#[gpui::test]
fn the_upload_strip_is_no_tab_stop_while_the_view_is_inert(cx: &mut TestAppContext) {
    const TABS: usize = 8;
    let strip_node = |h: &mut Harness<'_>| {
        test_support::frame(h.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(STRIP_ID))
            .expect("the strip is drawn")
    };
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
    h.choose();
    h.fail_uploads(4);
    assert!(
        strip_node(&mut h).focus.is_some(),
        "the premise: the live strip is a stop"
    );
    let view = h.view.clone();
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(true, cx)));
    settle(h.cx);
    test_support::redraw(h.cx);
    let inert = strip_node(&mut h);
    assert_eq!(inert.role, Some(gpui::Role::Status));
    assert!(
        inert
            .label
            .as_deref()
            .is_some_and(|label| label.contains("reason 3")),
        "{:?}",
        inert.label
    );
    assert_eq!(inert.focus, None, "the inert strip tracks no focus");
    for step in 0..TABS {
        keys(h.cx, "tab");
        assert_ne!(
            test_support::focused_id(h.cx).as_deref(),
            Some(STRIP_ID),
            "Tab {step} reached the strip under the veil"
        );
        assert!(
            !direct_agent_keys(h.cx),
            "Tab {step} put focus inside the inert view's key context"
        );
    }
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(false, cx)));
    settle(h.cx);
    assert!(
        strip_node(&mut h).focus.is_some(),
        "the strip is a stop again once live"
    );
}

/// Why: R-7Q1B1 and R-8GH0R: GPUI orders Tab stops as they are drawn, and the upload strip sits between the transcript
/// and the prompt area, which holds the permission request. Reached backwards from the editor, the stops must come in
/// the order they are drawn on screen, bottom to top, so a keyboard user reading a request and then the failures above
/// it never skips one or jumps past the transcript.
///
/// Spec: with a permission request waiting, an upload failure standing and the editor focused, Shift+Tab (past the
/// request's answer buttons where the platform makes them stops) reaches the permission details, the next Shift+Tab
/// the upload strip, and the next the transcript's stop.
#[gpui::test]
fn shift_tab_passes_the_permission_details_and_the_upload_strip_on_its_way_to_the_transcript(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![long_reply(100)],
        turn_one(),
        vec![three_way_ask("r1", Some("t1"))],
    ));
    h.choose();
    h.fail_upload();
    assert!(
        test_support::drawn(h.cx, ASK_DETAILS_ID),
        "the premise: the request is up"
    );
    assert!(h.editor_focused(), "the premise: the editor has focus");
    // Whether the answers are stops depends on the platform's keyboard navigation setting (R-HHRNV), so pass however
    // many there are; the three answers are at most three presses.
    for _ in 0..=3 {
        keys(h.cx, "shift-tab");
        if test_support::focused_id(h.cx).as_deref() == Some(ASK_DETAILS_ID) {
            break;
        }
    }
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(ASK_DETAILS_ID),
        "Shift+Tab from the editor reached the permission details"
    );
    keys(h.cx, "shift-tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(STRIP_ID),
        "then the upload strip"
    );
    keys(h.cx, "shift-tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(super::view::TRANSCRIPT_STOP_ID),
        "then the transcript"
    );
}

/// Why: R-Q76YA: following is the reader's, and a snapshot is not the reader asking for the newest rows. A `/clear`
/// reaches the reader through a fresh snapshot, so it would be tempting to set following on every snapshot; that would
/// snap a reader who scrolled up to the bottom on every ordinary reattach. The cleared conversation is followed because
/// the user asked for it (the view's jump), and its near-empty snapshot clamps onto the bottom.
///
/// Spec: scrolled up over a 100-line reply, a reattach whose snapshot holds the same reply leaves following off and the
/// offset where it was; `/clear` and the cleared conversation's empty snapshot leave following on.
#[gpui::test]
fn an_ordinary_reattach_keeps_a_scrolled_up_reader_where_they_were(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
    h.choose();
    h.wheel(200.);
    settle(h.cx);
    let (up, max) = h.scroll();
    assert!(up > -max, "the premise: scrolled up");
    assert!(!h.read(|view, _| view.following()));
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
    let (offset, _) = h.scroll();
    assert!(
        !h.read(|view, _| view.following()),
        "the reattach did not follow"
    );
    assert_eq!(offset, up, "and did not move the reader");
    h.type_in("/clear");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.scroll();
    assert!(
        h.read(|view, _| view.following()),
        "the cleared conversation is followed"
    );
}

/// Why: R-QHC43: `/model` and `/effort` choose among what the agent advertises, drilling down in the same menu rather
/// than opening another over it (R-9B0KF), with the value in force marked so the user sees what they would change; the
/// value goes out by the ID the agent gave, and a typed value works with the menu closed too.
///
/// Spec: `/model ` lists the model's choices with `Gemini 4 Neon` marked current and highlighted; typing `carb` leaves
/// `Gemini 4 Carbon`, and Enter sends `SetConfigOption` for `model` with `carbon` and empties the editor. `/effort hi`
/// and Enter send `effort` with `high`; `/effort HIGH` with the menu closed by Escape sends the same.
#[gpui::test]
fn model_and_effort_drill_down_in_place_and_set_the_advertised_option(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.type_in("/model ");
    assert_eq!(
        h.menu_rows(),
        ["Gemini 4 Neon (neon) · current", "Gemini 4 Carbon (carbon)"]
    );
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Choice { id, .. }) if id.raw() == "neon"),
        "the current value is highlighted"
    );
    h.type_in("carb");
    assert_eq!(h.menu_rows(), ["Gemini 4 Carbon (carbon)"]);
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    h.type_in("/effort hi");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [set_config("effort", "high")]);
    h.type_in("/effort HIGH");
    assert!(
        h.menu_open(),
        "the premise: the choice matches, so the menu is open"
    );
    keys(h.cx, "escape");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [set_config("effort", "high")]);
}

/// Why: the triage of `trailing-slash-old-setting-note`. A `/effort` refused because the agent offered no effort setting
/// yet kept its note after the agent advertised one, so the note said there was no effort setting beside a status line
/// naming the agent's effort (R-0GZCQ). Retiring it must not take the other notes beside the editor with it (R-1S9PD).
///
/// Spec: with 32 chips kept, a refused drop's limit note up and no setting advertised, `/effort` and Enter note that the
/// agent offers no effort setting; with the menu dismissed (the empty transcript at its bottom), the agent advertising
/// its settings retires that note, while the limit note and the draft stay.
#[gpui::test]
fn a_setting_the_agent_advertises_later_retires_the_note_that_it_was_missing(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.live_draft("", 32);
    h.drop_file(&real_file());
    h.assert_uploads_done();
    h.assert_attachment_note(ONE_REFUSED);
    h.type_in("/effort");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty(), "the premise: nothing was sent");
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some("This agent doesn't have an effort setting."),
        "the premise: the missing-setting note"
    );
    keys(h.cx, "escape");
    assert!(!h.menu_open(), "the premise: the menu is dismissed");
    assert!(
        h.has_element(REFUSAL_ID),
        "the premise: dismissing the menu left the note up"
    );
    assert!(
        h.read(|view, _| view.following()),
        "the premise: the transcript is at its bottom"
    );

    h.send(DirectAgentOutput::SessionMetaUpdated(settings()));
    assert!(
        !h.has_element(REFUSAL_ID),
        "the agent now offers an effort setting, so the note went"
    );
    h.assert_attachment_note(ONE_REFUSED);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/effort"),
        "the draft stays"
    );
}

/// Why: R-QHC43: a value command reaches only what the agent advertises, so the user must be told when there is nothing
/// to change or the value they typed is not one of the choices, rather than have the command vanish or go to the agent
/// as a prompt; the note quotes what they typed, escaped like any text that could carry a hidden character (R-67S0N).
///
/// Spec: with no option advertised, `/effort` and Enter send nothing, keep the draft and note that the agent offers no
/// effort setting. With the model advertised, `/model nope<U+202E>x` and Enter send nothing and note `This agent
/// offers no model called nope<U+202E>x. Type /model to see its choices.`, never with the character itself.
/// A subsequent `/clear` leaves no refusal for the old draft beside what the clear brings.
#[gpui::test]
fn a_value_command_the_agent_does_not_offer_is_refused_with_a_note(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.type_in("/effort");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/effort".into()));
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some("This agent doesn't have an effort setting.")
    );
    h.send(DirectAgentOutput::SessionMetaUpdated(settings()));
    keys(
        h.cx,
        "backspace backspace backspace backspace backspace backspace backspace",
    );
    h.type_in("/model nope\u{202e}x");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some("Unknown model 'nope<U+202E>x'. Type /model to see available choices.")
    );
    assert!(h.editor_focused());
    keys(h.cx, "ctrl-c");
    h.submit("/clear");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert!(!h.has_element(REFUSAL_ID));
}

/// Why: the triage of `trailing-slash-empty-settings`. An agent can advertise its model with a current value but no
/// choices (the supervisor admits an empty or wholly filtered list). Picking `/model` then drilled into an empty list,
/// so the menu closed without a word, and a typed value was refused with advice to look at choices that do not exist.
///
/// Spec: with the model advertised as `neon` and no choices, in a ready session, `/model` and Enter on its highlighted
/// menu row send nothing, leave `/model` as typed (drilling in would have made it `/model `) and note that the agent
/// lists no choices for its model setting. A click on that row, and then Enter with the menu closed, also send nothing
/// and leave `/model` as typed; the note stays up, since nothing retires it. In a fresh session, `/model pro` and Enter
/// send nothing and give that same note, never "Type /model to see its choices". Which refusal each path returns, for
/// both commands, is pinned directly by `a_setting_with_no_choices_refuses_from_its_row_and_when_typed`.
#[gpui::test]
fn a_setting_with_no_choices_is_refused_with_a_note_and_no_retry_hint(cx: &mut TestAppContext) {
    use super::slash::{Builtin, Entry};
    const NO_CHOICES: &str = "This agent doesn't list any model choices.";
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        models_with("neon", &[]),
    ));
    h.choose();
    h.type_in("/model");
    assert_eq!(
        h.highlighted(),
        Some(Entry::Builtin(Builtin::Model)),
        "the premise: the menu is open with Farhelm's /model highlighted"
    );
    let draft = |h: &mut Harness| h.read(|view, cx| view.draft(cx));

    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(draft(&mut h).as_deref(), Some("/model"));
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some(NO_CHOICES),
        "Enter on the row says why nothing happened"
    );

    h.click_row(&super::slash::row_id(&Entry::Builtin(Builtin::Model)));
    assert!(h.sent().is_empty());
    assert_eq!(
        draft(&mut h).as_deref(),
        Some("/model"),
        "a click on the row refuses too, rather than drill into the empty list"
    );

    keys(h.cx, "escape");
    assert!(!h.menu_open(), "the premise: Escape closed the menu");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(
        draft(&mut h).as_deref(),
        Some("/model"),
        "Enter with the menu closed refuses too"
    );

    // A fresh session, so the note below is this Enter's and not the first one's still showing.
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        models_with("neon", &[]),
    ));
    h.choose();
    h.type_in("/model pro");
    assert!(!h.has_element(REFUSAL_ID), "the premise: no note yet");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(draft(&mut h).as_deref(), Some("/model pro"));
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some(NO_CHOICES),
        "a typed value gets the same note, with no hint to look at choices"
    );
}

/// Why: the same triage. The view test above sees one note for every path, and a note once shown stays, so it cannot
/// tell for each path which refusal ran; this pins that the row and the typed command both refuse for the missing
/// list, for both value commands.
///
/// Spec: with the model and effort each advertised with a current value and no choices, running the `/model` or
/// `/effort` row, and the typed command bare or with a value (`/model pro`, `/effort high`), each refuse because the
/// agent lists no choices for that setting.
#[test]
fn a_setting_with_no_choices_refuses_from_its_row_and_when_typed() {
    use super::slash::{Builtin, Entry, Refusal, Run, typed};
    let mut meta = models_with("neon", &[]);
    for option in &mut meta.config_options {
        option.choices.clear();
    }
    for (command, value) in [(Builtin::Model, "pro"), (Builtin::Effort, "high")] {
        let refused = Run::Refuse(Refusal::EmptyChoices(command));
        assert_eq!(
            Entry::Builtin(command).run(&meta),
            refused,
            "the {command:?} row"
        );
        assert_eq!(
            typed(&format!("/{}", command.name()), &meta),
            refused,
            "bare {command:?}"
        );
        assert_eq!(
            typed(&format!("/{} {value}", command.name()), &meta),
            refused,
            "{command:?} with a value"
        );
    }
}

/// Why: the triage of `trailing-slash-old-setting-note`. A value command's refusal must go once what the agent
/// advertises answers it, or its note contradicts the status line beside it (R-0GZCQ); one the agent's settings do not
/// answer must stay.
///
/// Spec: for `/model` and `/effort`, the missing-setting refusal is settled once the agent advertises that setting, with
/// choices or without, and not before, nor when it advertises only the other setting; the no-choices refusal is settled
/// once the setting lists a choice, not while it lists none, is not advertised or only the other setting lists choices;
/// a typed value that matched no choice is never settled, even by a list holding it.
#[test]
fn a_setting_refusal_is_settled_once_the_agent_advertises_what_it_lacked() {
    use super::slash::{Builtin, Refusal};
    let none = SessionMeta::default();
    let listed = settings();
    let mut empty = settings();
    for option in &mut empty.config_options {
        option.choices.clear();
    }
    // Only the given setting advertised, with its choices: a refusal about the other must not count it.
    let only = |category: ConfigCategory| {
        let mut meta = settings();
        meta.config_options
            .retain(|option| option.category == category);
        meta
    };
    for (command, other, own_choice) in [
        (Builtin::Model, ConfigCategory::Effort, "neon"),
        (Builtin::Effort, ConfigCategory::Model, "low"),
    ] {
        let missing = Refusal::NoOption(command);
        assert!(!missing.settled(&none), "{command:?} still not offered");
        assert!(
            !missing.settled(&only(other)),
            "{command:?} not offered, only the other setting"
        );
        assert!(missing.settled(&empty), "{command:?} offered, no choices");
        assert!(missing.settled(&listed), "{command:?} offered with choices");
        let no_choices = Refusal::EmptyChoices(command);
        assert!(!no_choices.settled(&none), "{command:?} gone");
        assert!(!no_choices.settled(&empty), "{command:?} still no choices");
        assert!(
            !no_choices.settled(&only(other)),
            "{command:?} gone, only the other setting lists choices"
        );
        assert!(no_choices.settled(&listed), "{command:?} lists choices");
        assert!(
            !Refusal::NoChoice(command, own_choice.into()).settled(&listed),
            "{command:?}: a typed value is the user's word, even one the list now holds"
        );
    }
}

/// Why: the triage of `trailing-slash-label-handling`. The menu's rows held what the agent wrote as plain strings and
/// wrapped them as host text only when drawing, which every drawing path did, but nothing stopped a new one from
/// forgetting; host text is its own type from the moment the app reads it (R-7KPFS), and the raw value is reached
/// explicitly where the agent's own bytes count (R-3K9DF).
///
/// Spec: for an advertised command `evil<U+202E>cmd` described as `a<U+202E>b`, and a model choice with ID
/// `x<U+202E>y` named `Wide<U+200B>Name`, the rows the menu lists hold each value as host text that keeps the agent's
/// bytes and draws them escaped. Running the command's row sends its raw name, Tab writes its escaped spelling, and
/// running the choice's row sets its raw ID.
#[test]
fn the_menus_rows_hold_what_the_agent_wrote_as_host_text() {
    use super::slash::{Entry, Query, Run, entries};
    let mut meta = models_with("x\u{202e}y", &[("x\u{202e}y", "Wide\u{200b}Name")]);
    meta.commands = vec![command("evil\u{202e}cmd", Some("a\u{202e}b"))];

    let rows = entries(Query::Commands { filter: "evil" }, &meta);
    let [Entry::Agent { name, description }] = rows.as_slice() else {
        panic!("the premise: the one agent command is listed, got {rows:?}");
    };
    assert_eq!(name.raw(), "evil\u{202e}cmd");
    assert!(name.is_escaped(), "the name draws escaped");
    let description = description.as_ref().expect("the description is kept");
    assert_eq!(description.raw(), "a\u{202e}b");
    assert!(description.is_escaped(), "the description draws escaped");
    assert_eq!(
        rows[0].run(&meta),
        Run::Prompt("/evil\u{202e}cmd".into()),
        "running the row sends the agent's own name"
    );
    assert_eq!(
        rows[0].completion(),
        "/evil<U+202E>cmd ",
        "Tab writes the escaped spelling"
    );

    let rows = entries(
        Query::Choices {
            command: super::slash::Builtin::Model,
            filter: "",
        },
        &meta,
    );
    let [Entry::Choice { id, name, .. }] = rows.as_slice() else {
        panic!("the premise: the one model choice is listed, got {rows:?}");
    };
    assert_eq!(id.raw(), "x\u{202e}y");
    assert!(id.is_escaped(), "the ID draws escaped");
    assert_eq!(name.raw(), "Wide\u{200b}Name");
    assert!(name.is_escaped(), "the name draws escaped");
    assert_eq!(
        rows[0].run(&meta),
        Run::SetConfig {
            option_id: "model".into(),
            value: "x\u{202e}y".into(),
        },
        "running the row sets the agent's own ID"
    );
    assert_eq!(
        rows[0].completion(),
        "/model x<U+202E>y",
        "Tab writes the ID's escaped spelling"
    );
}

/// Why: R-A70GF names a prompt a reattach cut off in a note beside the user's new draft, and that note can be the only
/// trace of the prompt left (history skips it, and the transcript never showed it). A refused `/model` used to replace
/// the note with its own reason, so the user lost the prompt to a command that changed nothing; and a refusal drawn
/// among the transcript's rows went with them when the reader scrolled up.
///
/// Spec: with "check the release notes" sent, a draft of `/model nope` typed, and the link dropping before the echo, a
/// reattach to a snapshot without the prompt names it beside the draft. With a long reply scrolled up from, Enter on the
/// draft sends nothing and refuses the model; the note still names the prompt, the refusal has its own accessible name,
/// both rows show above the editor, the note first, and the reader stays where they scrolled.
#[gpui::test]
fn a_refused_setting_leaves_the_note_about_a_prompt_that_may_not_have_gone(
    cx: &mut TestAppContext,
) {
    use super::view::{NOTE_ROW_ID, REFUSAL_ROW_ID, UNSENT_NAMED_TEXT};

    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    assert!(h.editor_focused(), "the premise: the editor has focus");
    h.submit("check the release notes");
    assert_eq!(h.sent(), [send_prompt("check the release notes")]);
    h.type_in("/model nope");
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(advertising(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        settings(),
    ));
    let named = format!("{UNSENT_NAMED_TEXT}check the release notes");
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(named.as_str()),
        "the premise: the cut-off prompt is named beside the draft"
    );
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/model nope")
    );

    h.send(long_reply(60));
    let bottom = h.scroll().0;
    keys(h.cx, "shift-pageup");
    let up = h.scroll().0;
    assert!(up > bottom, "the premise: the reader scrolled up");

    keys(h.cx, "enter");
    assert!(h.sent().is_empty(), "no setting changed");
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some("Unknown model 'nope'. Type /model to see available choices.")
    );
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(named.as_str()),
        "the refusal left the note"
    );
    let nodes = test_support::frame(h.cx);
    let bounds = |id: &str| {
        crate::session_list::tests::within(&nodes, id)
            .first()
            .unwrap_or_else(|| panic!("{id} was not drawn"))
            .bounds
    };
    let note = bounds(NOTE_ROW_ID);
    let refusal = bounds(REFUSAL_ROW_ID);
    let editor = bounds(COMPOSER_ID);
    let pane = bounds(VIEW_ID);
    assert!(
        !note.is_empty() && !refusal.is_empty(),
        "both rows drawn: {note:?} {refusal:?}"
    );
    assert!(
        note.top() >= pane.top()
            && note.bottom() <= refusal.top()
            && refusal.bottom() <= editor.top(),
        "note {note:?}, then refusal {refusal:?}, above the editor {editor:?} in {pane:?}"
    );
    assert_eq!(h.scroll().0, up, "the reader stays where they scrolled");
}

/// Why: the note about a prompt that may not have gone and the editor's refusal share the strip above the editor, and
/// both can quote text of any length: the prompt, and the value the user typed. At the pane's width floor and the
/// largest text size, two clamped rows must still both show what they are about without either covering the other or
/// pushing the editor out (R-A70GF, R-VE9DD). A setting change that goes through sends no prompt and settles none, so
/// it must not take that note away either; it used to clear it.
///
/// Spec, with real text layout: a long prompt cut off by a reattach is named beside a draft of `/model` and a long
/// value; in a 320 by 460 pane at the largest text size, Enter refuses the value. The note and the refusal each draw
/// one clamped sentence whose start shows unclipped, under their own accessible names, the note above the refusal and
/// both above the editor inside the pane. `/model carbon` and Enter then send the setting, and the note still names the
/// prompt while the refusal goes.
#[test]
fn the_note_and_a_long_refusal_both_fit_beside_the_editor_and_outlast_a_setting_change() {
    use super::view::{NOTE_ROW_ID, REFUSAL_ROW_ID, UNSENT_NAMED_TEXT};
    use crate::session_list::tests::within;

    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(advertising(
            snapshot(Vec::new(), None, Vec::new()),
            settings(),
        ));
        h.choose();
        assert!(h.editor_focused(), "the premise: the editor has focus");
        let tail = " review this change".repeat(40);
        let prompt = format!("check{tail}");
        h.submit(&prompt);
        assert_eq!(h.sent(), [send_prompt(&prompt)]);
        let value = format!("ultra{}", " preview".repeat(20));
        h.type_in(&format!("/model {value}"));
        h.fake().drop_proven_link();
        settle(h.cx);
        h.attach(advertising(
            snapshot(Vec::new(), turn_one(), Vec::new()),
            settings(),
        ));
        let named = format!("{UNSENT_NAMED_TEXT}{prompt}");
        assert_eq!(
            test_support::label(h.cx, NOTE_ID).as_deref(),
            Some(named.as_str()),
            "the premise: the cut-off prompt is named beside the draft"
        );

        h.cx.update(|_, cx| {
            h.pane.update(cx, |pane, cx| {
                pane.width = px(320.);
                pane.height = px(460.);
                cx.notify();
            });
            text_size::step(14, cx);
        });
        settle(h.cx);
        assert_eq!(test_support::bounds(h.cx, VIEW_ID).size.width, px(320.));
        assert_eq!(
            h.read(|view, _| view.text_size()).points(),
            crate::terminal::TextSize::MAX
        );
        assert!(
            !h.menu_open(),
            "the premise: Enter goes to the command, not a menu row"
        );
        keys(h.cx, "enter");
        assert!(h.sent().is_empty(), "no setting changed");

        let refusal = format!("Unknown model '{value}'. Type /model to see available choices.");
        let nodes = test_support::frame(h.cx);
        let note = check_warning(
            &nodes,
            NOTE_ROW_ID,
            NOTE_ID,
            &named,
            &format!("{UNSENT_NAMED_TEXT}check"),
        );
        let refused = check_warning(
            &nodes,
            REFUSAL_ROW_ID,
            REFUSAL_ID,
            &refusal,
            "Unknown model 'ultra",
        );
        let bounds = |id: &str| within(&nodes, id)[0].bounds;
        let (pane, editor) = (bounds(VIEW_ID), bounds(COMPOSER_ID));
        for row in [note, refused, editor] {
            assert!(
                !row.is_empty() && row.intersect(&pane) == row,
                "note {note:?}, refusal {refused:?}, editor {editor:?} in {pane:?}"
            );
        }
        assert!(
            note.bottom() <= refused.top() && refused.bottom() <= editor.top(),
            "note {note:?}, then refusal {refused:?}, above the editor {editor:?}"
        );

        let typed = h.read(|view, cx| view.draft(cx)).unwrap_or_default();
        keys(h.cx, &vec!["backspace"; typed.chars().count()].join(" "));
        h.type_in("/model carbon");
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [set_config("model", "carbon")]);
        assert_eq!(
            test_support::label(h.cx, NOTE_ID).as_deref(),
            Some(named.as_str()),
            "the setting change left the note"
        );
        assert!(!h.has_element(REFUSAL_ID), "the answered refusal went");
    });
}

/// Why: R-0GZCQ: a refused submission must say why, and R-A70GF keeps the note about a prompt that may not have gone
/// readable beside it. A review found the note hiding the editor's refusal: with a prompt put back after a reconnect,
/// Enter on a draft too long to send, or with the link down again, did nothing visible, so Enter looked broken.
///
/// Spec: with `deploy it` put back in the editor by a reattach under the unconfirmed note, text that takes the draft
/// past the prompt bound and Enter send nothing and show the too-long refusal, with the note still there. With the link
/// then down, Enter shows the not-connected refusal instead, again with the note.
#[gpui::test]
fn the_editors_refusals_show_beside_the_note_about_a_prompt_put_back(cx: &mut TestAppContext) {
    use super::view::{NOT_CONNECTED_TEXT, TOO_LONG_TEXT};

    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.submit("deploy it");
    assert_eq!(h.sent(), [send_prompt("deploy it")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("deploy it")
    );
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT),
        "the premise: the note says the prompt is back in the editor"
    );

    // Past the 60 KiB bound on an encoded prompt (R-7KWMV), pasted in one piece: typed, it would take minutes.
    let long = format!("deploy it{}", " and more".repeat(8_000));
    keys(h.cx, "end");
    h.cx.write_to_clipboard(ClipboardItem::new_string(long[9..].into()));
    h.cx.dispatch_action(crate::actions::Paste);
    settle(h.cx);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)),
        Some(long),
        "the premise: the paste made the draft too long to send"
    );
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some(TOO_LONG_TEXT)
    );
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT),
        "the refusal left the note"
    );

    h.fake().drop_proven_link();
    settle(h.cx);
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some(NOT_CONNECTED_TEXT)
    );
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(UNSENT_TEXT),
        "the refusal left the note"
    );
}

/// Why: "not connected" is the one editor refusal a reconnect answers. Before the refusal had a row of its own, the
/// note a reattach writes hid it; beside that note it would tell the user the agent is still away while the surface is
/// live again.
///
/// Spec: with the link dropped, `/model carbon` and Enter are refused as not connected and send nothing; once the
/// stream is live again the refusal is gone and the draft stays for the user to send.
#[gpui::test]
fn a_reconnect_retires_the_not_connected_refusal(cx: &mut TestAppContext) {
    use super::view::NOT_CONNECTED_TEXT;

    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.fake().drop_proven_link();
    settle(h.cx);
    h.type_in("/model carbon");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some(NOT_CONNECTED_TEXT),
        "the premise: refused while the link is down"
    );
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    assert!(!h.has_element(REFUSAL_ID), "the reconnect answered it");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/model carbon")
    );
}

/// Why: `/clear` has a refusal row of its own, apart from the editor's other refusal, and going live used to retire
/// neither (#5360 made it retire both), so a `/clear` refused while the view was still connecting kept saying the agent
/// was not connected beside the ready cue until the user edited the draft. The other row's reconnect case has its own
/// test (`a_reconnect_retires_the_not_connected_refusal`); this one pins `/clear`'s row on the first attach.
///
/// Spec: on the view's first attach, before the first snapshot, `/clear` and Enter send nothing and say the agent is
/// not connected; once the Ready snapshot arrives and the catch-up ends, the ready cue shows, the refusal is gone,
/// nothing has been sent, and the draft stays for the user to send.
#[gpui::test]
fn going_live_retires_a_clear_refused_during_the_first_catch_up(cx: &mut TestAppContext) {
    use super::view::NOT_CONNECTED_TEXT;

    let mut h = harness(cx);
    // The socket is open, but the view hears of the attachment only with the
    // first snapshot, which the real stream delivers together with it; until
    // then the view is connecting, the window a user can reach.
    h.fake().attach();
    h.choose();
    assert!(
        !h.read(|view, _| view.is_live()),
        "the premise: connecting, before the first snapshot"
    );
    assert!(h.editor_focused(), "the premise: the editor has focus");
    h.type_in("/clear");
    keys(h.cx, "escape enter");
    assert!(h.sent().is_empty());
    assert_eq!(
        test_support::label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
        Some(NOT_CONNECTED_TEXT),
        "the premise: refused while connecting"
    );
    h.fake().output(snapshot(Vec::new(), None, Vec::new()));
    h.fake().replay_complete();
    h.present();
    assert!(
        h.read(|view, _| view.is_live()),
        "the premise: the catch-up ended"
    );
    let (texts, labels) = h.painted();
    assert!(
        texts.iter().chain(&labels).any(|text| text == READY_TEXT),
        "the premise: the agent is ready"
    );
    assert!(
        !h.has_element(CLEAR_REFUSAL_ID),
        "going live answered the refusal"
    );
    assert!(h.sent().is_empty());
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
}

/// Why: R-QHC43: Farhelm recognizes only its own few commands; everything else typed after a slash is the user's to
/// send, whether a command the agent understands but does not advertise or a pasted path such as `/etc/hosts`, and an
/// advertised command is the agent's to run, so both go to the agent as an ordinary prompt.
///
/// Spec: `/etc/hosts` and Enter send it as a prompt; `/comp` with the menu showing `/compact` and Enter send `/compact`
/// as a prompt.
#[gpui::test]
fn an_unknown_slash_command_and_an_agent_command_go_out_as_prompts(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.type_in("/etc/hosts");
    assert!(!h.menu_open(), "no command matches a path");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/etc/hosts")]);
    h.send(user_prompt("/etc/hosts"));
    h.send(turn_one_started());
    h.send(turn_one_done());
    h.type_in("/comp");
    assert_eq!(h.menu_rows(), ["/compact — Summarize the conversation"]);
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/compact")]);
}

/// Why: R-QHC43 and R-X7A0R: the status line is where the user sees what the agent runs with, so it shows the model and
/// effort in force beside the mode, and it stays one line however long the agent's names are, with `· exp` still at its
/// right. Whether a long name is cut or wraps is a matter of text layout, so the test draws with the real text system
/// (R-VE9DD); under the test text system's made-up glyph widths it could pass with a layout that wraps for real.
///
/// Spec: with Guarded, `Gemini 4 Neon` and `Low` advertised, the status line reads `mode Guarded · model Gemini 4 Neon ·
/// effort Low`; with a 300-character model name its words are cut with an ellipsis that ends before `· exp`, it is
/// still one line (no taller than `· exp`), and `· exp` stays inside the pane.
#[test]
fn the_status_line_shows_the_model_and_effort_beside_the_mode() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(advertising(
            snapshot(Vec::new(), None, Vec::new()),
            settings(),
        ));
        assert_eq!(
            test_support::label(h.cx, super::view::STATUS_ID).as_deref(),
            Some("mode Guarded · model Gemini 4 Neon · effort Low")
        );
        let mut long = settings();
        long.config_options[0].choices[0].name = "very long model ".repeat(20);
        h.send(DirectAgentOutput::SessionMetaUpdated(long));
        let nodes = test_support::frame(h.cx);
        // The cut is what keeps the line to one line: without it a name this long wraps, and with real glyph widths
        // a name that merely fit would make the one-line check pass without testing anything.
        let lines = crate::session_list::tests::texts_within(&nodes, super::view::STATUS_ID);
        let cut = lines
            .iter()
            .find(|line| line.text.ends_with('…'))
            .unwrap_or_else(|| panic!("the status line's words are cut: {lines:?}"));
        let status = nodes
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(super::view::STATUS_ID))
            .expect("the status line is drawn");
        let exp = test_support::bounds(h.cx, EXP_ID);
        let pane = test_support::bounds(h.cx, VIEW_ID);
        assert!(
            status.bounds.size.height <= exp.size.height,
            "the status line {:?} stays one line, as `· exp` {exp:?} is",
            status.bounds
        );
        assert!(
            exp.right() <= pane.right(),
            "`· exp` stays inside the pane {pane:?}: {exp:?}"
        );
        assert!(
            cut.visible_bounds.right() <= exp.left(),
            "the cut words {cut:?} end before `· exp` {exp:?}"
        );
    });
}

/// Why: the triage of `trailing-slash-empty-name`. The protocol bounds a choice's name by length only, so an agent can
/// name its active model `""` or `"   "`; the status line then read `model ` with nothing after it, on screen and to a
/// screen reader, while the slash menu still showed the choice's ID (R-QHC43). The fallback must test the escaped
/// spelling, not the raw text, so a name of escaped characters (whitespace among them) still shows as its escapes
/// (R-67S0N).
///
/// Spec: with the mode named `""`, the active model `m1` named `""` and the active effort `low` named `"   "`, the
/// status line's painted words and its accessible name both read `mode auto · model m1 · effort low`. With the model
/// renamed to a line separator (U+2028, whitespace that is escaped), both read `model <U+2028>` instead of the ID: a
/// test on the raw text would have taken it for blank.
#[gpui::test]
fn the_status_line_names_a_setting_by_its_id_when_its_name_is_blank(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = models_with("m1", &[("m1", ""), ("m2", "Model 2")]);
    meta.modes[0].name = String::new();
    meta.config_options[1] = option(
        "effort",
        ConfigCategory::Effort,
        "low",
        &[("low", "   "), ("high", "High")],
    );
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        meta.clone(),
    ));
    // The words the status line paints, joined, beside the name it gives assistive technology. The painted text
    // carries the host-text element's direction isolates around each agent value (R-V21EK), which draw as nothing.
    let status = |h: &mut Harness| {
        let nodes = test_support::frame(h.cx);
        let painted: String =
            crate::session_list::tests::texts_within(&nodes, super::view::STATUS_ID)
                .iter()
                .map(|text| text.text.replace(['\u{2066}', '\u{2069}'], ""))
                .collect();
        (painted, test_support::label(h.cx, super::view::STATUS_ID))
    };
    let shown = "mode auto · model m1 · effort low";
    assert_eq!(status(&mut h), (shown.to_owned(), Some(shown.to_owned())));
    meta.config_options[0].choices[0].name = "\u{2028}".into();
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    let shown = "mode auto · model <U+2028> · effort low";
    assert_eq!(status(&mut h), (shown.to_owned(), Some(shown.to_owned())));
}

/// Why: R-67S0N and R-07RYQ: command names and descriptions and the configuration's names and IDs are the agent's
/// text, so in the menu, in its accessible names and in the status line a direction override or a zero-width character
/// must show as an escape, or a command could pass for another.
///
/// Spec: with an agent command `evil<U+202E>cmd` described as `zero<U+200B>width`, a model choice named `Neo<U+202E>n`
/// with ID `n<U+200B>eon` (the current one), the menu row, the choice row and the status line are named with the
/// escaped spellings, and no painted or named string holds either character.
#[gpui::test]
fn the_menu_and_the_status_line_draw_the_agents_names_escaped(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let meta = SessionMeta {
        config_options: vec![option(
            "model",
            ConfigCategory::Model,
            "n\u{200b}eon",
            &[("n\u{200b}eon", "Neo\u{202e}n")],
        )],
        commands: vec![command("evil\u{202e}cmd", Some("zero\u{200b}width"))],
        ..SessionMeta::default()
    };
    h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
    h.choose();
    h.type_in("/e");
    assert_eq!(
        h.menu_rows(),
        [
            "/effort — Choose the agent's reasoning effort",
            "/evil<U+202E>cmd — zero<U+200B>width"
        ]
    );
    let hidden = |strings: &[String]| {
        strings
            .iter()
            .all(|text| !text.contains(['\u{202e}', '\u{200b}']))
    };
    let (texts, labels) = h.painted();
    assert!(hidden(&texts) && hidden(&labels), "{texts:?} {labels:?}");
    keys(h.cx, "backspace");
    h.type_in("model ");
    assert_eq!(h.menu_rows(), ["Neo<U+202E>n (n<U+200B>eon) · current"]);
    assert_eq!(
        test_support::label(h.cx, super::view::STATUS_ID).as_deref(),
        Some("model Neo<U+202E>n")
    );
    let (texts, labels) = h.painted();
    assert!(hidden(&texts) && hidden(&labels), "{texts:?} {labels:?}");
}

/// Why: a review found that Enter with the menu closed trimmed the draft before checking it, so `/clear` with a line
/// break after it (Shift+Enter, or a paste), or with spaces before its slash, cleared the conversation, though the menu's
/// own reading treats such a draft as text. Clearing is not undoable, so only a draft that is the command, on one line
/// from its slash, may run it (R-P8XKC).
///
/// Spec: `/clear`, Shift+Enter and Enter send `/clear\n` as a prompt, not `NewConversation`. Read as typed with the
/// menu closed, `/clear` with a trailing space clears, while `  /clear`, and `/clear` followed by a line feed, CR LF,
/// U+2028, U+2029 or U+0085, are prompts sent exactly as written, and none of the latter reads as a menu.
#[gpui::test]
fn a_clear_with_a_line_break_or_leading_spaces_is_sent_as_typed(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.type_in("/clear");
    keys(h.cx, "shift-enter");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/clear\n".into()));
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/clear\n")]);
    use super::slash::{Run, typed};
    let meta = settings();
    assert_eq!(typed("/clear ", &meta), Run::NewConversation);
    for text in [
        "  /clear",
        "/clear\n",
        "/clear\r\n",
        "/clear\u{2028}",
        "/clear\u{2029}",
        "/clear\u{85}",
    ] {
        assert_eq!(
            typed(text, &meta),
            Run::Prompt(text.into()),
            "{text:?} is sent as typed"
        );
        if text.starts_with('/') {
            assert_eq!(super::slash::query(text), None, "{text:?} shows no menu");
        }
    }
}

/// Why: Kit's multi-line editor puts the caret at the start when its text is replaced, so after Tab or Enter filled
/// `/model ` the next letter went in front of the slash (`carbon/model `) and closed the menu. A completion is text the
/// user goes on typing after, so the caret must follow it.
///
/// Spec: `/mo`, Tab and `carb` leave `/model carb` with the menu on `Gemini 4 Carbon`; emptied by Ctrl+C, `/`, Down
/// twice (to `/effort`), Enter and `hi` leave `/effort hi` with the menu on `High`.
#[gpui::test]
fn typing_after_a_completion_goes_on_after_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.type_in("/mo");
    keys(h.cx, "tab");
    h.type_in("carb");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)),
        Some("/model carb".into())
    );
    assert_eq!(h.menu_rows(), ["Gemini 4 Carbon (carbon)"]);
    keys(h.cx, "ctrl-c");
    h.type_in("/");
    keys(h.cx, "down down enter");
    h.type_in("hi");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/effort hi".into()));
    assert_eq!(h.menu_rows(), ["High (high)"]);
}

/// Why: a review found that the active choice was highlighted even when the user had typed another choice's ID exactly,
/// so `/model pro` and Enter kept `pro-preview`, the active one whose ID merely contains `pro`, and silently ignored what
/// they typed. The menu and Enter with the menu closed must agree on which choice a typed value names.
///
/// Spec: with `pro` and the active `pro-preview` advertised, `/model pro` lists both with `pro` highlighted, and Enter
/// sends `SetConfigOption` with `pro`. `/model ` alone still highlights the active choice.
#[gpui::test]
fn a_choice_typed_exactly_is_highlighted_over_a_longer_active_one(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let meta = SessionMeta {
        config_options: vec![option(
            "model",
            ConfigCategory::Model,
            "pro-preview",
            &[("pro", "Pro"), ("pro-preview", "Pro Preview")],
        )],
        ..SessionMeta::default()
    };
    h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
    h.choose();
    h.type_in("/model ");
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Choice { id, .. }) if id.raw() == "pro-preview"),
        "with nothing typed the active choice is highlighted"
    );
    h.type_in("pro");
    assert_eq!(h.menu_rows().len(), 2, "the premise: both choices match");
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Choice { id, .. }) if id.raw() == "pro"),
        "the exact ID wins over the active one"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [set_config("model", "pro")]);
}

/// Why: a review found that Ctrl+C cleared the draft without closing the menu, leaving a blank menu over the empty
/// editor that took the next Escape (which in an empty editor drops a queued prompt or cancels the turn, R-DBDAA) and
/// that a history walk then refilled without an edit (R-51AQN).
///
/// Spec: with `/cl` typed and the menu open, Ctrl+C empties the editor and closes the menu; Up brings `/cl` back from
/// the cleared drafts with the menu still closed.
#[gpui::test]
fn ctrl_c_closes_the_menu_with_the_draft_it_clears(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.type_in("/cl");
    assert!(h.menu_open(), "the premise: typing opened it");
    keys(h.cx, "ctrl-c");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    assert!(!h.menu_open(), "the clear closed the menu");
    assert!(!test_support::drawn(h.cx, super::slash::MENU_ID));
    keys(h.cx, "up");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/cl".into()));
    assert!(!h.menu_open(), "the history entry opened no menu");
}

/// Why: R-N40W8 has a waiting request's details and options shown in full. Reviews found that a menu taller than the
/// room above the ask bar (a tall request in a short window) was clamped down over it, and then that even with the
/// height capped, the first frame after the ask bar arrived under an open menu still placed the old height against the
/// new anchor. The cap must hold in the very frame the anchor moves; where not one row fits the menu must stay out of
/// the way, with the keys acting as if it were closed; and a history walk while it is hidden must not bring it back
/// over the entry once there is room again (R-51AQN).
///
/// Spec: with `/compact` in the history, a pane cut to leave 100 px above the ask bar, and the menu open while no
/// request waits, the first frame drawn after a request arrives has the menu shorter than at full height, ending above
/// the ask bar and starting inside the window. Cut to leave 20 px, the menu is not drawn and Down moves no highlight;
/// back at 100 px it is drawn again, and at 20 px hidden again, the layer manager deciding as it draws. Up then shows
/// `/compact`, and with the full pane back no menu is open or drawn.
#[gpui::test]
fn a_short_window_shrinks_the_menu_rather_than_covering_the_request(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(vec![user_prompt("/compact")], turn_one(), Vec::new()),
        settings(),
    ));
    h.choose();
    h.send(DirectAgentOutput::PermissionRequested(three_way_ask(
        "r1", None,
    )));
    h.type_in("/");
    test_support::show_next_frame(h.cx);
    let full = test_support::bounds(h.cx, super::slash::MENU_ID);
    let anchor = test_support::bounds(h.cx, super::slash::ANCHOR_ID);
    let below_anchor = PANE.1 - f32::from(anchor.top());
    // Without the request the anchor is lower and the menu fits whole; the request's return raises it.
    h.send(resolved("r1", "o-once"));
    h.resize(below_anchor + 100.);
    test_support::show_next_frame(h.cx);
    test_support::redraw(h.cx);
    assert!(h.menu_open(), "the premise: the menu is still open");
    h.send(DirectAgentOutput::PermissionRequested(three_way_ask(
        "r2", None,
    )));
    let menu = test_support::bounds(h.cx, super::slash::MENU_ID);
    let ask = test_support::bounds(h.cx, ASK_BAR_ID);
    assert!(
        menu.size.height < full.size.height,
        "in the request's first frame the menu {menu:?} shrank from {full:?}"
    );
    assert!(
        menu.bottom() <= ask.top() && menu.top() >= px(0.),
        "in the request's first frame the menu {menu:?} sits above the ask bar {ask:?}, inside the window"
    );
    h.resize(below_anchor + 20.);
    assert!(
        !test_support::drawn(h.cx, super::slash::MENU_ID),
        "no room for a row: nothing is drawn over the request"
    );
    use super::slash::{Builtin, Entry};
    assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Clear)));
    keys(h.cx, "down");
    assert_eq!(
        h.highlighted(),
        Some(Entry::Builtin(Builtin::Clear)),
        "Down did not move a highlight the user cannot see"
    );
    h.resize(below_anchor + 100.);
    assert!(
        test_support::drawn(h.cx, super::slash::MENU_ID),
        "with room again the layer manager draws the menu, with no measuring of the view's own"
    );
    h.resize(below_anchor + 20.);
    assert!(!test_support::drawn(h.cx, super::slash::MENU_ID));
    keys(h.cx, "up");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/compact".into()));
    h.resize(PANE.1);
    test_support::show_next_frame(h.cx);
    test_support::redraw(h.cx);
    assert!(!h.menu_open(), "the history walk closed the hidden menu");
    assert!(!test_support::drawn(h.cx, super::slash::MENU_ID));
}

/// Why: a review found that Tab copied the agent's raw command names and choice IDs into the editor, which draws its
/// text as it is, so a direction override or a zero-width character escaped in the menu came back hidden in the draft
/// (R-TVR0D, R-67S0N). Tab now writes the escaped spelling, and sending must read it back, so the agent still gets its
/// own command and choice.
///
/// Spec: with the command `evil<U+202E>cmd` and the current model choice `n<U+200B>eon` advertised, `/ev` and Tab
/// leave `/evil<U+202E>cmd ` spelled out in the editor, with neither character in it, and `now` and Enter send the
/// prompt `/evil` U+202E `cmd now`. `/model ` and Tab leave `/model n<U+200B>eon`, the menu still on that choice, and
/// Enter sends `SetConfigOption` with the raw ID; the same text with the menu closed does too.
#[gpui::test]
fn tab_completes_the_agents_names_escaped_and_sending_reads_them_back(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let meta = SessionMeta {
        config_options: vec![option(
            "model",
            ConfigCategory::Model,
            "n\u{200b}eon",
            &[("n\u{200b}eon", "Neo\u{202e}n")],
        )],
        commands: vec![command("evil\u{202e}cmd", None)],
        ..SessionMeta::default()
    };
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        meta.clone(),
    ));
    h.choose();
    h.type_in("/ev");
    keys(h.cx, "tab");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)),
        Some("/evil<U+202E>cmd ".into())
    );
    h.type_in("now");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/evil\u{202e}cmd now")]);
    h.send(user_prompt("/evil\u{202e}cmd now"));
    h.send(turn_one_started());
    h.send(turn_one_done());
    h.type_in("/model ");
    keys(h.cx, "tab");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)),
        Some("/model n<U+200B>eon".into())
    );
    assert_eq!(h.menu_rows(), ["Neo<U+202E>n (n<U+200B>eon) · current"]);
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [set_config("model", "n\u{200b}eon")]);
    use super::slash::{Run, typed};
    assert_eq!(
        typed("/model n<U+200B>eon", &meta),
        Run::SetConfig {
            option_id: "model".into(),
            value: "n\u{200b}eon".into()
        }
    );
    assert_eq!(
        typed("/other<U+202E>cmd x", &meta),
        Run::Prompt("/other<U+202E>cmd x".into()),
        "text naming no advertised command keeps its literal meaning"
    );
    assert_eq!(
        typed("/evil<U+202E>cmd x", &meta),
        Run::Prompt("/evil<U+202E>cmd x".into()),
        "nor does text naming one: only a name Farhelm wrote is read back"
    );
}

/// Why: a review found that sending read any prompt whose first word matched an advertised command's escaped spelling
/// back to the raw name, whoever wrote that word. A user who typed or pasted the literal notation (`/evil<U+202E>cmd`,
/// all visible ASCII) had a direction override the agent chose put into what they sent, even across several lines and
/// without ever picking the command (R-P8XKC, R-TVR0D, R-3K9DF). Only a name Farhelm itself wrote, and the user left
/// intact, may go back raw.
///
/// Spec: with the command `evil<U+202E>cmd` advertised and the agent idle, each of these sends its text exactly as the
/// editor shows it, literal notation and all: `/evil<U+202E>cmd x` pasted, the same pasted on two lines with `more`
/// under it, and the same typed. `/ev`, Tab and `x` send the raw `/evil` U+202E `cmd x`, and so do `/ev`, Tab,
/// Shift+Enter and `more`, with the line break kept. `/ev`, Tab, then the name's last letter deleted and typed back,
/// sends the literal `/evil<U+202E>cmd ` again: the name is the user's own once edited.
#[gpui::test]
fn typed_or_pasted_text_naming_an_agent_command_goes_out_as_written(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        SessionMeta {
            commands: vec![command("evil\u{202e}cmd", None)],
            ..SessionMeta::default()
        },
    ));
    h.choose();
    // Each prompt is answered by a finished turn, so the next one is sent rather than queued.
    let mut turn = 0;
    let mut enter_sends = |h: &mut Harness<'_>, expected: &str, label: &str| {
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt(expected)], "{label}");
        turn += 1;
        h.send(user_prompt(expected));
        h.send(DirectAgentOutput::TurnStarted {
            turn,
            started_at_ms: 0,
        });
        h.send(DirectAgentOutput::TurnFinished {
            turn,
            stop_reason: StopReason::EndTurn,
            finished_at_ms: 1,
        });
    };
    let paste = |h: &mut Harness<'_>, text: &str| {
        h.cx.write_to_clipboard(ClipboardItem::new_string(text.into()));
        h.cx.dispatch_action(crate::actions::Paste);
        settle(h.cx);
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some(text),
            "the premise: the paste is the draft"
        );
    };

    paste(&mut h, "/evil<U+202E>cmd x");
    enter_sends(&mut h, "/evil<U+202E>cmd x", "a pasted line");
    paste(&mut h, "/evil<U+202E>cmd\nmore");
    enter_sends(&mut h, "/evil<U+202E>cmd\nmore", "pasted lines");
    h.type_in("/evil<U+202E>cmd y");
    enter_sends(&mut h, "/evil<U+202E>cmd y", "typed");

    h.type_in("/ev");
    keys(h.cx, "tab");
    h.type_in("x");
    enter_sends(&mut h, "/evil\u{202e}cmd x", "Tab and an argument");
    h.type_in("/ev");
    keys(h.cx, "tab shift-enter");
    h.type_in("more");
    enter_sends(&mut h, "/evil\u{202e}cmd \nmore", "Tab and a new line");
    h.type_in("/ev");
    keys(h.cx, "tab backspace backspace");
    h.type_in("d ");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/evil<U+202E>cmd "),
        "the premise: the edited draft reads as Tab left it"
    );
    enter_sends(&mut h, "/evil<U+202E>cmd ", "the name edited");
}

/// Why: the name Farhelm wrote into the draft is read back to the agent's raw name only while it is still the one
/// Farhelm wrote. A spec review found that a paste over it of the very same escaped spelling (copied from the
/// transcript, say) left the draft starting with that spelling, so the record held and Enter sent the hidden direction
/// override for text the user pasted as visible notation (R-3K9DF, R-51AQN, R-TVR0D).
///
/// Spec: with the command `evil<U+202E>cmd` advertised and `/ev` and Tab done each time, select all and paste
/// `/evil<U+202E>cmd x`, then Enter, sends that text literally; select all and paste the completion unchanged,
/// `/evil<U+202E>cmd `, then Enter, sends it literally; pasting ` /evil<U+202E>cmd` after the completion (where a
/// second cursor's paste of the name lands, which the editor's active selection does not show) and Enter sends the
/// draft literally too; while pasting `x` after the completion and Enter sends the raw `/evil` U+202E `cmd x`, since a
/// paste after the name that does not spell it leaves it Farhelm's.
#[gpui::test]
fn a_paste_over_a_completed_agent_command_goes_out_as_written(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        SessionMeta {
            commands: vec![command("evil\u{202e}cmd", None)],
            ..SessionMeta::default()
        },
    ));
    h.choose();
    // Each prompt is answered by a finished turn, so the next one is sent rather than queued.
    let mut turn = 0;
    let mut enter_sends = |h: &mut Harness<'_>, expected: &str, label: &str| {
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt(expected)], "{label}");
        turn += 1;
        h.send(user_prompt(expected));
        h.send(DirectAgentOutput::TurnStarted {
            turn,
            started_at_ms: 0,
        });
        h.send(DirectAgentOutput::TurnFinished {
            turn,
            stop_reason: StopReason::EndTurn,
            finished_at_ms: 1,
        });
    };
    let complete = |h: &mut Harness<'_>| {
        h.type_in("/ev");
        keys(h.cx, "tab");
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some("/evil<U+202E>cmd "),
            "the premise: Tab completed the agent's command"
        );
    };
    let paste = |h: &mut Harness<'_>, text: &str, draft: &str| {
        h.cx.write_to_clipboard(ClipboardItem::new_string(text.into()));
        h.cx.dispatch_action(crate::actions::Paste);
        settle(h.cx);
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some(draft),
            "the premise: the paste landed where intended"
        );
    };

    complete(&mut h);
    test_support::select_all_text(h.cx);
    paste(&mut h, "/evil<U+202E>cmd x", "/evil<U+202E>cmd x");
    enter_sends(
        &mut h,
        "/evil<U+202E>cmd x",
        "pasted over the name, with an argument",
    );

    complete(&mut h);
    test_support::select_all_text(h.cx);
    paste(&mut h, "/evil<U+202E>cmd ", "/evil<U+202E>cmd ");
    enter_sends(
        &mut h,
        "/evil<U+202E>cmd ",
        "pasted over the name, unchanged",
    );

    complete(&mut h);
    paste(
        &mut h,
        " /evil<U+202E>cmd",
        "/evil<U+202E>cmd  /evil<U+202E>cmd",
    );
    enter_sends(
        &mut h,
        "/evil<U+202E>cmd  /evil<U+202E>cmd",
        "a paste after the name that spells it",
    );

    complete(&mut h);
    paste(&mut h, "x", "/evil<U+202E>cmd x");
    enter_sends(&mut h, "/evil\u{202e}cmd x", "pasted after the name");
}

/// Why: on Wayland another application's clipboard reaches the editor only after an asynchronous read. A spec review
/// found that the view's paste check never ran for such a paste, back when the editor read the clipboard synchronously
/// and saw nothing, so selecting all and pasting the escaped name copied from a browser kept the record and sent the
/// raw name (R-3K9DF). The view now reads every paste itself, and the check must run on the text once it arrives.
///
/// Spec: with the command `evil<U+202E>cmd` advertised, `/ev`, Tab and select all, a Paste while another program holds
/// `/evil<U+202E>cmd ` on the clipboard leaves the draft unchanged once the clipboard arrives, and Enter sends that
/// text literally rather than the raw name.
#[gpui::test]
fn a_paste_from_another_program_over_a_written_name_ends_its_record(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        SessionMeta {
            commands: vec![command("evil\u{202e}cmd", None)],
            ..SessionMeta::default()
        },
    ));
    h.choose();
    h.type_in("/ev");
    keys(h.cx, "tab");
    test_support::select_all_text(h.cx);
    h.cx.simulate_foreign_clipboard(ClipboardItem::new_string("/evil<U+202E>cmd ".into()));
    h.cx.dispatch_action(crate::actions::Paste);
    settle(h.cx);
    assert_eq!(
        h.cx.answer_clipboard_reads(),
        1,
        "the premise: the paste waited on the other program"
    );
    settle(h.cx);
    assert_eq!(
        h.cx.answer_clipboard_reads(),
        1,
        "the premise: the view handed the text back and the editor's own paste read it again"
    );
    settle(h.cx);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/evil<U+202E>cmd "),
        "the premise: the paste put the same text back"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/evil<U+202E>cmd ")]);
}

/// Why: a paste over a name Farhelm wrote ends its record, and when the paste leaves the text as it was nothing else
/// reports it. A spec review found that during a history walk this kept the walked entry as the draft while the walk
/// went on, so walking back down put the user's own draft in the editor while a view made again opened on the entry
/// (R-F8PMQ: a walk never touches the kept draft).
///
/// Spec: with `/evil` U+202E `cmd old` in the transcript and `mine` typed, Up shows `/evil<U+202E>cmd old`; select all,
/// paste that same text, and Down: the walk has ended, so the editor keeps `/evil<U+202E>cmd old`, and a view made
/// again opens on that same text.
#[gpui::test]
fn a_paste_over_a_walked_entry_ends_the_walk_as_an_edit_does(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let meta = SessionMeta {
        commands: vec![command("evil\u{202e}cmd", None)],
        ..SessionMeta::default()
    };
    h.attach(advertising(
        snapshot(vec![user_prompt("/evil\u{202e}cmd old")], None, Vec::new()),
        meta.clone(),
    ));
    h.choose();
    h.type_in("mine");
    keys(h.cx, "up");
    let shown = "/evil<U+202E>cmd old";
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(shown),
        "the premise: Up recalled the entry"
    );
    test_support::select_all_text(h.cx);
    h.cx.write_to_clipboard(ClipboardItem::new_string(shown.into()));
    h.cx.dispatch_action(crate::actions::Paste);
    settle(h.cx);
    keys(h.cx, "down");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(shown),
        "the paste ended the walk, so Down left the entry"
    );
    h.remount();
    h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
    h.choose();
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(shown),
        "the view made again opens on what the editor showed"
    );
}

/// Why: a Paste that finds nothing on the clipboard inserts nothing, so it must not end a history walk the way an edit
/// does. A code review found that it did, back when the editor could not tell an empty clipboard from another
/// program's it had not read yet: the walked entry became the draft, and the draft the walk had set aside was lost
/// (R-F8PMQ: a walk never touches the kept draft).
///
/// Spec: with `/evil` U+202E `cmd old` in the transcript and `mine` typed, Up shows `/evil<U+202E>cmd old`; select all
/// and a Paste with nothing on the clipboard leave it as it was, and Down brings back `mine`.
#[gpui::test]
fn an_empty_paste_over_a_walked_entry_keeps_the_walk(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(vec![user_prompt("/evil\u{202e}cmd old")], None, Vec::new()),
        SessionMeta {
            commands: vec![command("evil\u{202e}cmd", None)],
            ..SessionMeta::default()
        },
    ));
    h.choose();
    h.type_in("mine");
    keys(h.cx, "up");
    let shown = "/evil<U+202E>cmd old";
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(shown),
        "the premise: Up recalled the entry"
    );
    assert!(
        h.cx.read_from_clipboard().is_none(),
        "the premise: the clipboard holds nothing to read"
    );
    test_support::select_all_text(h.cx);
    h.cx.dispatch_action(crate::actions::Paste);
    settle(h.cx);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(shown),
        "the premise: the paste inserted nothing"
    );
    keys(h.cx, "down");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("mine"),
        "the walk went on, so Down brought back the draft it set aside"
    );
}

/// Why: the paste check ends the record of a name Farhelm wrote when the pasted text spells it, which matters only
/// where the escaping changed the name. A code review found that for the agent's plain `clear` it ended the user's
/// pick too: an argument naming `clear` pasted after it and deleted again left `/clear` with no record, and Enter ran
/// Farhelm's own `/clear`, discarding the queued prompt (R-P8XKC, R-51AQN).
///
/// Spec: with `keep` sent and a chip attached, the agent's `clear` completed by Tab, a space, `clear` pasted after it,
/// the pasted word and the space deleted again, then Escape and Enter send the agent's `/clear` and discard nothing.
#[test]
fn a_pasted_argument_never_ends_the_pick_of_a_plainly_named_agent_command() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.complete_agent_clear();
        h.type_in(" ");
        h.cx.write_to_clipboard(ClipboardItem::new_string("clear".into()));
        h.cx.dispatch_action(crate::actions::Paste);
        settle(h.cx);
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some("/clear clear"),
            "the premise: the paste went after the name"
        );
        keys(
            h.cx,
            "backspace backspace backspace backspace backspace backspace",
        );
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some("/clear"),
            "the premise: the argument and the space are gone"
        );
        keys(h.cx, "escape");
        assert!(!h.menu_open(), "the premise: Escape dismissed the menu");
        keys(h.cx, "enter");
        assert_eq!(
            h.sent(),
            [send_prompt_with("/clear", &["/srv/keep"])],
            "it goes as a prompt"
        );
        assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/clear"]);
    });
}

/// Why: a Paste that finds nothing on the clipboard is no edit. A spec review found that over the agent's plain
/// `clear ` it ended the user's pick although it inserted nothing (when the editor judged a paste it could not read by
/// where it landed alone), so Enter read `/clear  ` as Farhelm's own `/clear` and discarded the queued prompt
/// (R-P8XKC).
///
/// Spec: with `keep` sent and a chip attached, the agent's `clear ` completed by Tab to `/clear  `, select all and a
/// Paste with nothing on the clipboard leave the draft as it was, and Enter sends the agent's prompt `/clear ` and
/// discards nothing.
#[gpui::test]
fn an_empty_paste_over_a_plain_agent_command_keeps_the_pick(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.pick_agent_command("clear ", "/cl");
    keys(h.cx, "tab");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear  "),
        "the premise: Tab completed the agent's command"
    );
    assert!(
        h.cx.read_from_clipboard().is_none(),
        "the premise: the clipboard holds nothing to read"
    );
    let editor = h.read(|view, _| view.composer_state()).unwrap();
    test_support::select_all_text(h.cx);
    assert_eq!(
        h.read(|_, cx| editor.selected_range(cx)),
        0..8,
        "the premise: the paste lands over the whole name"
    );
    h.cx.dispatch_action(crate::actions::Paste);
    settle(h.cx);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear  "),
        "the premise: the paste inserted nothing"
    );
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt_with("/clear ", &["/srv/keep"])],
        "it goes as a prompt"
    );
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/clear "]);
}

/// Why: whether a paste ends the record of a name Farhelm wrote turns on where it lands, and an off-by-one at the
/// name's end would either keep the record for a paste into the name or drop it for every argument pasted after Tab.
///
/// Spec: for Tab's record of `evil<U+202E>cmd`, written as `/evil<U+202E>cmd` (16 bytes), a paste with the caret at 15
/// (the name's last byte) or over 0..16 is over the name; a paste of `x` at 16, right after it, is not; a paste at 16
/// of text holding `evil<U+202E>cmd` is. For the plain `clear`, not even `/clear` pasted over the whole name is.
#[test]
fn a_paste_ends_a_written_names_record_only_inside_the_name_or_spelling_it() {
    use crate::host_text::HostText;
    let completed = super::slash::Completed::of(&super::slash::Entry::Agent {
        name: HostText::from_host("evil\u{202e}cmd"),
        description: None,
    })
    .expect("an agent command has a record");
    assert!(
        completed.pasted_over(&(15..15), "x"),
        "a caret on the name's last byte"
    );
    assert!(
        completed.pasted_over(&(0..16), "x"),
        "a selection over the whole name"
    );
    assert!(
        !completed.pasted_over(&(16..16), "x"),
        "a caret right after the name"
    );
    assert!(
        completed.pasted_over(&(16..16), " /evil<U+202E>cmd"),
        "a paste after the name that spells it"
    );
    let plain = super::slash::Completed::of(&super::slash::Entry::Agent {
        name: HostText::from_host("clear"),
        description: None,
    })
    .expect("an agent command has a record");
    assert!(
        !plain.pasted_over(&(0..6), "/clear"),
        "a name the escaping leaves as it is never counts as pasted over"
    );
}

/// Why: the prompt history shows each entry in the editor's spelling, where a prompt sent with an agent's raw name and
/// the user's own literal notation for it (`/evil<U+202E>cmd`, all visible ASCII) read the same. A gate review found
/// that history merged two such neighbours on their shown text, keeping the first one's record, so recalling the
/// literal prompt sent the hidden direction override the user never typed (R-3K9DF, R-51AQN, R-TVR0D).
///
/// Spec: with the command `evil<U+202E>cmd` advertised, `/ev`, Tab, `x` and Enter send the raw `/evil` U+202E `cmd x`,
/// and the pasted literal `/evil<U+202E>cmd x` and Enter send it literally. Up shows `/evil<U+202E>cmd x` and Enter
/// sends it literally again; Up twice more shows the same text, and Enter sends the raw prompt. The literal text pasted
/// and cleared with Ctrl+C comes back with Up and goes out literally too.
#[gpui::test]
fn a_recalled_literal_prompt_never_takes_a_lookalikes_raw_name(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        SessionMeta {
            commands: vec![command("evil\u{202e}cmd", None)],
            ..SessionMeta::default()
        },
    ));
    h.choose();
    let raw = "/evil\u{202e}cmd x";
    let literal = "/evil<U+202E>cmd x";
    // Each prompt is answered by a finished turn, so the next one is sent rather than queued, and its echo puts it in
    // the transcript's history.
    let mut turn = 0;
    let mut enter_sends = |h: &mut Harness<'_>, expected: &str, label: &str| {
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt(expected)], "{label}");
        turn += 1;
        h.send(user_prompt(expected));
        h.send(DirectAgentOutput::TurnStarted {
            turn,
            started_at_ms: 0,
        });
        h.send(DirectAgentOutput::TurnFinished {
            turn,
            stop_reason: StopReason::EndTurn,
            finished_at_ms: 1,
        });
    };
    let paste = |h: &mut Harness<'_>, text: &str| {
        h.cx.write_to_clipboard(ClipboardItem::new_string(text.into()));
        h.cx.dispatch_action(crate::actions::Paste);
        settle(h.cx);
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some(text),
            "the premise: the paste is the draft"
        );
    };
    let shows = |h: &mut Harness<'_>, label: &str| {
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some(literal),
            "{label}"
        );
    };

    h.type_in("/ev");
    keys(h.cx, "tab");
    h.type_in("x");
    enter_sends(&mut h, raw, "the Tab-completed prompt goes out raw");
    paste(&mut h, literal);
    enter_sends(&mut h, literal, "the pasted notation goes out as written");

    keys(h.cx, "up");
    shows(&mut h, "the premise: Up recalls the literal prompt");
    enter_sends(
        &mut h,
        literal,
        "the recalled literal prompt goes out as written",
    );
    // History now holds raw, literal, literal: the two literal prompts are one entry, the raw one another.
    keys(h.cx, "up up");
    shows(&mut h, "the premise: the raw prompt shows the same text");
    enter_sends(&mut h, raw, "the recalled raw prompt goes out raw");

    paste(&mut h, literal);
    keys(h.cx, "ctrl-c");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(""),
        "the premise: Ctrl+C cleared the draft"
    );
    keys(h.cx, "up");
    shows(&mut h, "the premise: Up recalls the cleared draft");
    enter_sends(
        &mut h,
        literal,
        "the cleared literal draft goes out as written",
    );
}

/// The agent's two look-alike commands for the tests below, and an ordinary one beside them: `evil` U+202E `cmd`, whose
/// name holds a real direction override, and `evil<U+202E>cmd`, whose name is that character's escape notation in plain
/// ASCII, the very text the editor shows for the first. The menu filters by raw name, so `/evil` lists both, the hidden
/// one first, and `/evil<` lists only the literal one.
fn look_alike_commands() -> SessionMeta {
    SessionMeta {
        commands: vec![
            command("evil\u{202e}cmd", None),
            command("evil<U+202E>cmd", None),
            command("review", None),
        ],
        ..SessionMeta::default()
    }
}

/// Why: an agent can advertise a command whose name holds an invisible or direction-changing character next to one
/// named with that character's escape notation in plain ASCII. The menu tells them apart, since the escaping gives a
/// literal `<U+` an escape of its own, but a trailing review found that a prompt coming back to the editor showed the
/// literal one's name unescaped, so the two read the same there, while the history mixed prompts that went out raw with
/// cleared drafts already in the editor's spelling (R-3K9DF, R-67S0N, R-51AQN, R-TVR0D). Each name must be escaped
/// exactly once, as Tab writes it, and each must come back and go out as itself.
///
/// Spec: with `evil` U+202E `cmd`, the literal `evil<U+202E>cmd` and `review` advertised, `/evil`, Tab, `x` and Enter
/// send the raw `/evil` U+202E `cmd x`; `/evil<`, Tab, `x` and Enter send the literal `/evil<U+202E>cmd x`; `/rev`, Tab,
/// `now` and Enter send `/review now`.
/// - Recall: Up shows `/review now`, then `/evil<U+003C>U+202E>cmd x`, then `/evil<U+202E>cmd x`, each name as Tab
///   writes it; Enter on the last sends the raw prompt, Up three times and Enter send the literal prompt, and Up three
///   times and Enter send `/review now` unchanged.
/// - Ctrl+C: the recalled literal prompt cleared with Ctrl+C comes back with Up as `/evil<U+003C>U+202E>cmd x` and goes
///   out literally; so does `/evil<`, Tab, `y` cleared with Ctrl+C, as `/evil<U+003C>U+202E>cmd y`. `/evil`, Tab, `y`
///   cleared with Ctrl+C comes back as `/evil<U+202E>cmd y`, the literal command's raw prompt byte for byte, and Enter
///   sends the raw `/evil` U+202E `cmd y`, never the literal command. The text `/evil<U+202E>cmd z` typed and cleared
///   is the user's own, in the editor's spelling already: Up shows it unchanged, never escaped again, and Enter sends it
///   as written.
#[gpui::test]
fn look_alike_command_names_recall_and_clear_as_themselves(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        look_alike_commands(),
    ));
    h.choose();
    let hidden_raw = "/evil\u{202e}cmd x";
    let hidden_shown = "/evil<U+202E>cmd x";
    let literal_raw = "/evil<U+202E>cmd x";
    let literal_shown = "/evil<U+003C>U+202E>cmd x";
    // Each prompt is answered by a finished turn, so the next one is sent rather than queued, and its echo puts it in
    // the transcript's history.
    let mut turn = 0;
    let mut enter_sends = |h: &mut Harness<'_>, expected: &str, label: &str| {
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt(expected)], "{label}");
        turn += 1;
        h.send(user_prompt(expected));
        h.send(DirectAgentOutput::TurnStarted {
            turn,
            started_at_ms: 0,
        });
        h.send(DirectAgentOutput::TurnFinished {
            turn,
            stop_reason: StopReason::EndTurn,
            finished_at_ms: 1,
        });
    };
    let shows = |h: &mut Harness<'_>, expected: &str, label: &str| {
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some(expected),
            "{label}"
        );
    };

    h.type_in("/evil");
    keys(h.cx, "tab");
    shows(
        &mut h,
        "/evil<U+202E>cmd ",
        "the premise: Tab picked the hidden name",
    );
    h.type_in("x");
    enter_sends(&mut h, hidden_raw, "the hidden name goes out raw");
    h.type_in("/evil<");
    keys(h.cx, "tab");
    shows(
        &mut h,
        "/evil<U+003C>U+202E>cmd ",
        "the premise: Tab picked the literal name, its opener escaped",
    );
    h.type_in("x");
    enter_sends(&mut h, literal_raw, "the literal name goes out raw");
    h.type_in("/rev");
    keys(h.cx, "tab");
    h.type_in("now");
    enter_sends(&mut h, "/review now", "the ordinary command goes out");

    // Recall. History: hidden, literal, review.
    keys(h.cx, "up");
    shows(
        &mut h,
        "/review now",
        "the ordinary command comes back as it went",
    );
    keys(h.cx, "up");
    shows(
        &mut h,
        literal_shown,
        "the literal name shows as Tab writes it",
    );
    keys(h.cx, "up");
    shows(
        &mut h,
        hidden_shown,
        "the hidden name shows as Tab writes it",
    );
    enter_sends(&mut h, hidden_raw, "the recalled hidden name goes out raw");
    // History: hidden, literal, review, hidden.
    keys(h.cx, "up up up");
    shows(
        &mut h,
        literal_shown,
        "the premise: Up reached the literal one",
    );
    enter_sends(
        &mut h,
        literal_raw,
        "the recalled literal name goes out as itself, never as the hidden one",
    );
    // History: hidden, literal, review, hidden, literal.
    keys(h.cx, "up up up");
    shows(
        &mut h,
        "/review now",
        "the premise: Up reached the ordinary one",
    );
    enter_sends(
        &mut h,
        "/review now",
        "the ordinary command goes out unchanged",
    );

    // Ctrl+C. History: hidden, literal, review, hidden, literal, review.
    keys(h.cx, "up up");
    shows(
        &mut h,
        literal_shown,
        "the premise: Up reached the literal one",
    );
    keys(h.cx, "ctrl-c");
    shows(
        &mut h,
        "",
        "the premise: Ctrl+C cleared the recalled prompt",
    );
    keys(h.cx, "up");
    shows(
        &mut h,
        literal_shown,
        "the cleared prompt comes back as it showed",
    );
    enter_sends(
        &mut h,
        literal_raw,
        "the cleared literal prompt goes out as itself",
    );
    h.type_in("/evil<");
    keys(h.cx, "tab");
    h.type_in("y");
    keys(h.cx, "ctrl-c");
    keys(h.cx, "up");
    shows(
        &mut h,
        "/evil<U+003C>U+202E>cmd y",
        "the cleared completion comes back as Tab wrote it",
    );
    enter_sends(
        &mut h,
        "/evil<U+202E>cmd y",
        "the cleared completion goes out as the literal command",
    );
    // The hidden name's cleared completion reads byte for byte as the literal command's raw prompt, so only its record
    // keeps Enter from sending the literal command.
    h.type_in("/evil");
    keys(h.cx, "tab");
    h.type_in("y");
    keys(h.cx, "ctrl-c");
    keys(h.cx, "up");
    shows(
        &mut h,
        "/evil<U+202E>cmd y",
        "the cleared hidden completion comes back as Tab wrote it",
    );
    enter_sends(
        &mut h,
        "/evil\u{202e}cmd y",
        "the cleared hidden completion goes out as the hidden command",
    );
    h.type_in("/evil<U+202E>cmd z");
    keys(h.cx, "ctrl-c");
    keys(h.cx, "up");
    shows(
        &mut h,
        "/evil<U+202E>cmd z",
        "the user's own text is already in the editor's spelling and is not escaped again",
    );
    enter_sends(
        &mut h,
        "/evil<U+202E>cmd z",
        "the typed text goes out as written",
    );
}

/// Why: a prompt on its way when the link drops, and missing from the reattach's snapshot, comes back to the editor
/// (R-A70GF), and so does history from before this UI session, which holds no record of how its prompts went out. A
/// trailing review found that both showed the literal look-alike name unescaped, the same as the hidden one
/// (R-3K9DF, R-67S0N, R-51AQN, R-TVR0D).
///
/// Spec: with `evil` U+202E `cmd`, the literal `evil<U+202E>cmd` and `review` advertised:
/// - Put back: `/evil`, Tab, `x` and Enter, then the link dropping and a snapshot without the prompt reattaching, show
///   `/evil<U+202E>cmd x`, and Enter sends the raw `/evil` U+202E `cmd x` again. `/evil<`, Tab, `x` and Enter, the same
///   drop and reattach, show `/evil<U+003C>U+202E>cmd x`, and Enter sends the literal `/evil<U+202E>cmd x` again.
/// - No record: in a new app whose snapshot holds both raw prompts and `/review now`, Up shows `/review now`, then
///   `/evil<U+003C>U+202E>cmd x`, then `/evil<U+202E>cmd x`; Enter on the last sends the raw prompt, and Up three times
///   and Enter send the literal one.
#[gpui::test]
fn look_alike_command_names_come_back_after_a_reattach_as_themselves(cx: &mut TestAppContext) {
    let hidden_raw = "/evil\u{202e}cmd x";
    let literal_raw = "/evil<U+202E>cmd x";
    let literal_shown = "/evil<U+003C>U+202E>cmd x";
    for (label, filter, raw, shown) in [
        ("hidden", "/evil", hidden_raw, "/evil<U+202E>cmd x"),
        ("literal", "/evil<", literal_raw, literal_shown),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(advertising(
            snapshot(Vec::new(), None, Vec::new()),
            look_alike_commands(),
        ));
        h.choose();
        h.type_in(filter);
        keys(h.cx, "tab");
        h.type_in("x");
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt(raw)], "{label}: the premise");
        h.fake().drop_proven_link();
        settle(h.cx);
        h.attach(advertising(
            snapshot(Vec::new(), None, Vec::new()),
            look_alike_commands(),
        ));
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some(shown),
            "{label}: the put-back prompt shows the name as Tab writes it"
        );
        keys(h.cx, "enter");
        assert_eq!(
            h.sent(),
            [send_prompt(raw)],
            "{label}: the put-back prompt goes out as itself"
        );
        app.quit();
    }

    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(
            vec![
                user_prompt(hidden_raw),
                user_prompt(literal_raw),
                user_prompt("/review now"),
            ],
            None,
            Vec::new(),
        ),
        look_alike_commands(),
    ));
    h.choose();
    // A record of either prompt would give the same display and send, so the no-record reading is only exercised
    // while this app's UI session holds none (the records are an app global, and the put-back cases ran in apps of
    // their own).
    for raw in [hidden_raw, literal_raw] {
        assert_eq!(
            h.cx.update(|_, cx| crate::drafts::sent_command("s1", raw, cx)),
            None,
            "the premise: no record of {raw:?}"
        );
    }
    let shows = |h: &mut Harness<'_>, expected: &str, label: &str| {
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some(expected),
            "{label}"
        );
    };
    keys(h.cx, "up");
    shows(
        &mut h,
        "/review now",
        "no record: the ordinary command is unchanged",
    );
    keys(h.cx, "up");
    shows(
        &mut h,
        literal_shown,
        "no record: the literal name is escaped once",
    );
    keys(h.cx, "up");
    shows(
        &mut h,
        "/evil<U+202E>cmd x",
        "no record: the hidden name is escaped",
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt(hidden_raw)]);
    h.send(user_prompt(hidden_raw));
    h.send(turn_one_started());
    h.send(turn_one_done());
    keys(h.cx, "up up up");
    shows(
        &mut h,
        literal_shown,
        "the premise: Up reached the literal one",
    );
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt(literal_raw)],
        "the literal name goes out as itself, never as the hidden one"
    );
}

/// Why: [`super::slash::put_back`] reads every prompt that went out, and only those, so it must escape a raw command
/// name exactly once, literal openers included, while text in the editor's spelling already (a cleared draft) must
/// never be escaped again. The cases here are the ones the view-level tests above cannot reach cheaply: a name the
/// agent withdrew, and a prompt with no record whose name no advertised command proves (R-3K9DF, R-51AQN).
///
/// Spec, for `put_back` and `put_back_draft`, with `L` the literal name `evil<U+202E>cmd`:
/// - Recorded as `L`, or with no record while `L` is advertised: `/L x` shows `/evil<U+003C>U+202E>cmd x` and reads
///   back to `/L x`.
/// - Recorded as `L`, with `L` withdrawn and the hidden name still advertised: it still shows escaped, and goes out as
///   shown, never as the hidden name's raw prompt.
/// - No record and `L` withdrawn: nothing proves `/L x` holds a command name and nothing in it is hidden, so it shows and
///   reads back unchanged, never as the hidden name's raw prompt.
/// - Recorded as typed: `/L x` comes back byte for byte.
/// - `put_back_draft`, given the escaped spelling of `L` as a cleared draft holds it, leaves it as it is, with no
///   record.
#[test]
fn put_back_escapes_a_literal_look_alike_name_once() {
    use super::slash::{Run, Sent, put_back, put_back_draft};
    let both = look_alike_commands();
    let hidden_only = SessionMeta {
        commands: vec![command("evil\u{202e}cmd", None)],
        ..SessionMeta::default()
    };
    let literal = "evil<U+202E>cmd";
    let raw = "/evil<U+202E>cmd x";
    let shown = "/evil<U+003C>U+202E>cmd x";
    let prompt = |text: &str| Some(Run::Prompt(text.to_owned()));
    let read_back = |text: &str, sent: Sent<'_>, meta: &SessionMeta| {
        let (shown, record) = put_back(text, sent, meta);
        let run = record.and_then(|record| record.run(&shown, meta));
        (shown, run)
    };

    for sent in [Sent::Command(literal), Sent::Unknown] {
        assert_eq!(
            read_back(raw, sent, &both),
            (shown.to_owned(), prompt(raw)),
            "{sent:?}: the literal name is escaped once and reads back raw"
        );
    }
    assert_eq!(
        read_back(raw, Sent::Command(literal), &hidden_only),
        (shown.to_owned(), prompt(shown)),
        "a withdrawn literal name still shows escaped and goes out as shown"
    );
    assert_eq!(
        read_back(raw, Sent::Unknown, &hidden_only),
        (raw.to_owned(), prompt(raw)),
        "an unproven literal name is the prompt's own text"
    );
    assert_eq!(
        read_back(raw, Sent::Typed, &both),
        (raw.to_owned(), prompt(raw)),
        "a typed prompt comes back byte for byte"
    );
    assert_eq!(put_back_draft(shown), (shown.to_owned(), None));
}

/// Why: the agent can change what it advertises while the menu is open. A review found that the highlight was an index,
/// so withdrawing a row above the one the user picked slid the highlight onto a neighbour, and Enter set a value the
/// user never chose (R-P2EH0 treats the highlighted row as the user's explicit choice).
///
/// Spec: with models `a` (current), `b` and `c`, `/model ` and Down highlight `b`; the agent withdrawing `a` leaves `b`
/// highlighted, and Enter sends `SetConfigOption` with `b`. With `b` highlighted again and then withdrawn, nothing is
/// highlighted, and Enter reads `/model ` as typed, which sends nothing and leaves `/model ` in the editor.
#[gpui::test]
fn a_withdrawn_row_never_moves_the_users_pick_onto_another(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let models = |choices: &[(&str, &str)]| SessionMeta {
        config_options: vec![option("model", ConfigCategory::Model, "a", choices)],
        ..SessionMeta::default()
    };
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        models(&[("a", "A"), ("b", "B"), ("c", "C")]),
    ));
    h.choose();
    h.type_in("/model ");
    keys(h.cx, "down");
    let picked = |h: &mut Harness<'_>| match h.highlighted() {
        Some(super::slash::Entry::Choice { id, .. }) => Some(id.raw().to_owned()),
        _ => None,
    };
    assert_eq!(picked(&mut h).as_deref(), Some("b"));
    h.send(DirectAgentOutput::SessionMetaUpdated(models(&[
        ("b", "B"),
        ("c", "C"),
    ])));
    assert_eq!(picked(&mut h).as_deref(), Some("b"), "the pick stayed on b");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [set_config("model", "b")]);
    h.send(DirectAgentOutput::SessionMetaUpdated(models(&[
        ("a", "A"),
        ("b", "B"),
        ("c", "C"),
    ])));
    h.type_in("/model ");
    keys(h.cx, "down");
    assert_eq!(picked(&mut h).as_deref(), Some("b"));
    h.send(DirectAgentOutput::SessionMetaUpdated(models(&[
        ("a", "A"),
        ("c", "C"),
    ])));
    assert_eq!(
        picked(&mut h),
        None,
        "nothing is highlighted once b is gone"
    );
    keys(h.cx, "enter");
    assert!(h.sent().is_empty(), "Enter set no other value");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/model ".into()));
}

/// Why: a review found that when the agent withdrew the last row a draft matched, the still-open menu sent the draft
/// as an ordinary prompt, consuming it and its attachments, where the same text with the menu closed is refused with
/// the draft kept (R-QHC43).
///
/// Spec: with a chip attached and `/model pro` matching the one choice `pro`, the agent withdrawing that choice and
/// Enter send nothing, keep `/model pro` and the chip, and note that the agent offers no model called `pro`.
#[gpui::test]
fn a_menu_left_empty_by_the_agent_reads_the_draft_as_typed(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let models = |choices: &[(&str, &str)]| SessionMeta {
        config_options: vec![option("model", ConfigCategory::Model, "flash", choices)],
        ..SessionMeta::default()
    };
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        models(&[("flash", "Flash"), ("pro", "Pro")]),
    ));
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo.toml");
    h.type_in("/model pro");
    assert_eq!(h.menu_rows(), ["Pro (pro)"], "the premise: one row matches");
    h.send(DirectAgentOutput::SessionMetaUpdated(models(&[(
        "flash", "Flash",
    )])));
    assert!(h.menu_open(), "the premise: the menu is still open, empty");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/model pro".into()));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/Cargo.toml"]);
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some("Unknown model 'pro'. Type /model to see available choices.")
    );
}

/// Why: Tab writes a choice's ID in its escaped spelling. A review found that an ID that is literally `n<U+200B>eon` in
/// ASCII tied with one holding a real zero-width space, so Tab completed one choice and Enter, open or closed, sent the
/// other. The choice Tab completed must be the one that is sent.
///
/// Spec: with the literal ID `n<U+200B>eon` (current) listed before the ID with a real U+200B, `/model `, Down and Tab
/// leave `/model n<U+200B>eon` with the real one highlighted, and Enter sends the real ID; the same text with the menu
/// closed sends the real ID too.
#[gpui::test]
fn the_choice_tab_completes_is_the_one_enter_sends(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        SessionMeta {
            config_options: vec![option(
                "model",
                ConfigCategory::Model,
                "n<U+200B>eon",
                &[("n<U+200B>eon", "Literal"), ("n\u{200b}eon", "Real")],
            )],
            ..SessionMeta::default()
        },
    ));
    h.choose();
    h.type_in("/model ");
    keys(h.cx, "down tab");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)),
        Some("/model n<U+200B>eon".into())
    );
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Choice { name, .. }) if name.raw() == "Real"),
        "the completed choice is the highlighted one"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [set_config("model", "n\u{200b}eon")]);
    h.type_in("/model n<U+200B>eon");
    keys(h.cx, "escape enter");
    assert_eq!(h.sent(), [set_config("model", "n\u{200b}eon")]);
}

/// Why: Tab writes an advertised command's name escaped, and the prompt goes out with the raw name the agent knows. A
/// review found that the two ordinary ways back to such a prompt, Up through the history and a prompt put back after a
/// reattach, put the raw name in the editor, with its direction override hidden there (R-TVR0D).
///
/// Spec: with the command `evil<U+202E>cmd` advertised and `/evil` U+202E `cmd old` in the transcript, Up shows
/// `/evil<U+202E>cmd old`, and Enter on it sends the raw `/evil` U+202E `cmd old` again. `/ev`, Tab, `now` and Enter send
/// the raw `/evil` U+202E `cmd now`; when the link drops and the reattach's snapshot does not hold it, the prompt comes
/// back to the editor as `/evil<U+202E>cmd now`, and Enter sends the raw prompt again.
#[gpui::test]
fn a_recalled_or_put_back_command_prompt_shows_the_agents_name_escaped(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let meta = SessionMeta {
        commands: vec![command("evil\u{202e}cmd", None)],
        ..SessionMeta::default()
    };
    let old = "/evil\u{202e}cmd old";
    h.attach(advertising(
        snapshot(vec![user_prompt(old)], None, Vec::new()),
        meta.clone(),
    ));
    h.choose();
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)),
        Some("/evil<U+202E>cmd old".into())
    );
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt(old)],
        "the recalled prompt goes out as it went the first time"
    );
    h.send(user_prompt(old));
    h.send(turn_one_started());
    h.send(turn_one_done());
    h.type_in("/ev");
    keys(h.cx, "tab");
    h.type_in("now");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/evil\u{202e}cmd now")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(advertising(
        snapshot(vec![user_prompt(old)], None, Vec::new()),
        meta,
    ));
    assert_eq!(
        h.read(|view, cx| view.draft(cx)),
        Some("/evil<U+202E>cmd now".into()),
        "the put-back prompt shows the name escaped"
    );
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt("/evil\u{202e}cmd now")],
        "the put-back prompt goes out raw again"
    );
}

/// Why: a prompt that completed an agent's command holds the command's raw name, and the agent can withdraw the command
/// before the user walks back to that prompt. The landing's spec-compliance review found that the editor then showed
/// the name raw, its direction override hidden there, because the escaping applied only to names still advertised
/// (R-TVR0D, R-67S0N).
///
/// Spec: with no command advertised and `/evil` U+202E `cmd old` in the transcript, Up shows `/evil<U+202E>cmd old`, and
/// a plain `/help` prompt comes back unchanged. Enter on the recalled prompt sends it as the editor shows it, since no
/// command claims that spelling any more.
#[gpui::test]
fn a_recalled_prompt_shows_a_withdrawn_commands_name_escaped(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![user_prompt("/evil\u{202e}cmd old"), user_prompt("/help")],
        None,
        Vec::new(),
    ));
    h.choose();
    keys(h.cx, "up");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/help".into()));
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)),
        Some("/evil<U+202E>cmd old".into()),
        "the withdrawn command's name shows escaped"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/evil<U+202E>cmd old")]);
}

/// Why: a command name can hold spaces, and an agent can put a direction override after one of them. A trailing
/// review found that a history walk escaped only the first word of such a name, so the override sat raw in the editor
/// and reordered what the draft showed, while the agent still advertised the command and after it withdrew it alike
/// (R-67S0N, R-3K9DF, R-07RYQ). An ordinary command beside it must still come back and go out as it went.
///
/// Spec: with the commands `review <U+202E>all` and `review` advertised, and `/review` U+202E `all now` then
/// `/review now` in the transcript, Up shows `/review now` unchanged and Enter sends it as it went. Up twice then shows
/// `/review <U+202E>all now`, and Enter sends the raw prompt again. Once the agent advertises nothing, Up shows that
/// prompt as `/review <U+202E>all now` too, and Enter sends it as shown, since no command claims it any more.
#[gpui::test]
fn a_recalled_multiword_command_shows_its_whole_name_escaped(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let raw = "/review \u{202e}all now";
    let shown = "/review <U+202E>all now";
    h.attach(advertising(
        snapshot(
            vec![user_prompt(raw), user_prompt("/review now")],
            None,
            Vec::new(),
        ),
        SessionMeta {
            commands: vec![command("review \u{202e}all", None), command("review", None)],
            ..SessionMeta::default()
        },
    ));
    h.choose();
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/review now"),
        "the ordinary command comes back as it went"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/review now")]);
    h.send(user_prompt("/review now"));
    h.send(turn_one_started());
    h.send(turn_one_done());
    keys(h.cx, "up up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(shown),
        "the whole advertised name shows escaped, the words after it as they were"
    );
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt(raw)],
        "the recalled prompt goes out as it went the first time"
    );
    h.send(DirectAgentOutput::SessionMetaUpdated(SessionMeta::default()));
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(shown),
        "the withdrawn command's whole name still shows escaped"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt(shown)]);
}

/// Why: a prompt on its way when the link drops, and missing from the reattach's snapshot, comes back to the editor
/// (R-A70GF). A trailing review found that this put-back escaped only the first word of a command name holding spaces,
/// leaving a direction override after a space raw in the editor, even when the agent had withdrawn the command
/// meanwhile (R-67S0N, R-3K9DF, R-07RYQ).
///
/// Spec: with the command `review <U+202E>all` advertised, `/rev`, Tab, `now` and Enter send the raw `/review` U+202E
/// `all now`; the link drops and a snapshot without it reattaches. Whether that snapshot still advertises the command
/// or advertises nothing, the editor shows `/review <U+202E>all now`. Enter then sends the raw prompt while the command
/// is advertised, and the prompt as shown once it is not.
#[gpui::test]
fn a_put_back_multiword_command_shows_its_whole_name_escaped(cx: &mut TestAppContext) {
    let raw = "/review \u{202e}all now";
    let shown = "/review <U+202E>all now";
    let meta = SessionMeta {
        commands: vec![command("review \u{202e}all", None)],
        ..SessionMeta::default()
    };
    for (label, after, resent) in [
        ("still advertised", meta.clone(), raw),
        ("withdrawn", SessionMeta::default(), shown),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(advertising(
            snapshot(Vec::new(), None, Vec::new()),
            meta.clone(),
        ));
        h.choose();
        h.type_in("/rev");
        keys(h.cx, "tab");
        h.type_in("now");
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt(raw)], "{label}: the premise");
        h.fake().drop_proven_link();
        settle(h.cx);
        h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), after));
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some(shown),
            "{label}: the put-back prompt shows the whole name escaped"
        );
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt(resent)], "{label}");
        app.quit();
    }
}

/// Why: the prompt alone does not say where a command name ends, and the commands advertised now may not either. An
/// agent can withdraw `review <U+202E>all` and keep `review`: taking `review` as the name would leave the override that
/// follows it raw in the editor, and reading the name back raw would credit the prompt to a command it never ran. With
/// the boundary unproven, every hidden character a name could hold shows escaped, and no command is assumed
/// (R-67S0N, R-3K9DF).
///
/// Spec: with only the command `review` advertised and `/review` U+202E `all now` in the transcript, Up shows
/// `/review <U+202E>all now`, and Enter sends it as shown, never as `/review` with the raw override after it.
#[gpui::test]
fn a_recalled_prompt_with_an_unproven_name_shows_every_hidden_character(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(
            vec![user_prompt("/review \u{202e}all now")],
            None,
            Vec::new(),
        ),
        SessionMeta {
            commands: vec![command("review", None)],
            ..SessionMeta::default()
        },
    ));
    h.choose();
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/review <U+202E>all now")
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/review <U+202E>all now")]);
}

/// Why: where a restored command name ends decides both what the editor escapes and what Enter may read back raw. The
/// gate review of the first version found that reading every prompt by the advertised commands alone escaped the
/// user's own joined emoji after a plain command and sent it back as notation; the record the view keeps of what it
/// sent must decide where it has one (R-67S0N, R-3K9DF, R-51AQN).
///
/// Spec, for `put_back`:
/// - Recorded as the command `review <U+202E>all`: `/review` U+202E `all now` shows the whole name escaped and reads
///   back to the raw prompt, with the command advertised or not (then as shown).
/// - Recorded as the command `review`, or as typed: `/review make the` 👩 U+200D 💻 comes back byte for byte and
///   reads back to the same bytes.
/// - No record, with `review` and `review <U+202E>all` advertised: the longer name is escaped and read back raw, and
///   `/review now` stays as it is.
/// - No record, only `review` advertised: `/review` U+202E `all now` and the emoji prompt both show every hidden
///   character on their first line escaped and read back as shown.
/// - No record and nothing advertised: a name stops at a line break, the hidden character in the line after it stays
///   as it was, and the escaped stretch stops after 256 bytes; a choice query holding a hidden character
///   (`/model` U+202E `x`) shows it escaped with a record intact over that spelling; a name that starts with a space
///   and hides a character shows it escaped too; `/model x` U+202E and 300 more bytes, its stretch cut inside a word,
///   keeps a record intact over the whole prompt and goes out as shown, never as Farhelm's /model; `/clear the cache`,
///   with nothing hidden, keeps a record of its first word, so cut back to `/clear` it still goes out as a prompt
///   rather than as Farhelm's /clear.
/// - `put_back_draft` reads a cleared draft by its first word: the emoji prompt stays as it was with no record, and
///   `/model` U+202E `x` stays as it was with no record, so the user's own `/model` stays Farhelm's.
#[test]
fn put_back_escapes_the_whole_command_name_and_leaves_what_follows() {
    use super::slash::{Run, Sent, put_back, put_back_draft};
    let both = SessionMeta {
        commands: vec![command("review", None), command("review \u{202e}all", None)],
        ..SessionMeta::default()
    };
    let review = SessionMeta {
        commands: vec![command("review", None)],
        ..SessionMeta::default()
    };
    let none = SessionMeta::default();
    let prompt = |text: &str| Some(Run::Prompt(text.to_owned()));
    let read_back = |text: &str, sent: Sent<'_>, meta: &SessionMeta| {
        let (shown, record) = put_back(text, sent, meta);
        let run = record.and_then(|record| record.run(&shown, meta));
        (shown, run)
    };
    let multiword = "/review \u{202e}all now";
    let escaped = "/review <U+202E>all now";
    let emoji = "/review make the \u{1f469}\u{200d}\u{1f4bb} icon";
    let emoji_escaped = "/review make the \u{1f469}<U+200D>\u{1f4bb} icon";

    let longer = Sent::Command("review \u{202e}all");
    assert_eq!(
        read_back(multiword, longer, &both),
        (escaped.to_owned(), prompt(multiword))
    );
    assert_eq!(
        read_back(multiword, longer, &none),
        (escaped.to_owned(), prompt(escaped)),
        "a recorded name withdrawn since still shows whole, and goes out as shown"
    );
    for sent in [Sent::Command("review"), Sent::Typed] {
        assert_eq!(
            read_back(emoji, sent, &review),
            (emoji.to_owned(), prompt(emoji)),
            "{sent:?}: the user's arguments come back and go out byte for byte"
        );
    }

    assert_eq!(
        read_back(multiword, Sent::Unknown, &both),
        (escaped.to_owned(), prompt(multiword))
    );
    assert_eq!(
        read_back("/review now", Sent::Unknown, &both),
        ("/review now".to_owned(), prompt("/review now"))
    );
    assert_eq!(
        read_back(multiword, Sent::Unknown, &review),
        (escaped.to_owned(), prompt(escaped)),
        "an unproven boundary reads back as shown, never as `review` with a raw tail"
    );
    assert_eq!(
        read_back(emoji, Sent::Unknown, &review),
        (emoji_escaped.to_owned(), prompt(emoji_escaped)),
        "with no record, a hidden character after the advertised name is shown"
    );

    assert_eq!(
        put_back("/review \u{202e}all\nmore \u{202e}x", Sent::Unknown, &none).0,
        "/review <U+202E>all\nmore \u{202e}x",
        "no name runs past a line break"
    );
    let tail = format!("{}\u{202e}", "b".repeat(300));
    assert_eq!(
        put_back(&format!("/a\u{202e}{tail}"), Sent::Unknown, &none).0,
        format!("/a<U+202E>{tail}"),
        "nothing past a name's longest length (256 bytes) is escaped"
    );
    let (shown, record) = put_back("/model \u{202e}x", Sent::Unknown, &none);
    assert_eq!(shown, "/model <U+202E>x");
    assert!(record.is_some_and(|record| record.intact("/model <U+202E>x")));
    assert_eq!(
        put_back("/ \u{202e}x", Sent::Unknown, &none).0,
        "/ <U+202E>x"
    );
    let long_query = format!("/model x\u{202e}{}", "y".repeat(300));
    let (shown, record) = put_back(&long_query, Sent::Unknown, &none);
    let record = record.expect("a record for a stretch cut inside a word");
    assert!(
        record.intact(&shown),
        "a stretch cut at a name's longest length is recorded with the whole prompt"
    );
    assert_eq!(
        record.run(&shown, &none),
        prompt(&shown),
        "it stays a prompt, never Farhelm's /model"
    );
    let (shown, record) = put_back("/clear the cache", Sent::Unknown, &none);
    assert_eq!(shown, "/clear the cache");
    let record = record.expect("a record for an old prompt with nothing hidden");
    assert!(
        record.intact("/clear"),
        "the record survives the arguments being edited away"
    );
    assert_eq!(record.run("/clear", &none), prompt("/clear"));

    assert_eq!(put_back_draft(emoji), (emoji.to_owned(), None));
    assert_eq!(
        put_back_draft("/model \u{202e}x"),
        ("/model \u{202e}x".to_owned(), None),
        "a typed `/model` query stays Farhelm's"
    );
}

/// A prompt with a joined emoji (👩 U+200D 💻) in what the user typed after the agent's `review`.
const EMOJI_PROMPT: &str = "/review make the \u{1f469}\u{200d}\u{1f4bb} icon";

/// Why: the joiner inside an emoji, like a right-to-left mark in Hebrew text, is a character the escaping shows, but in
/// what the user typed after a command it is their text, not the agent's. The gate review of this change's first
/// version found the history walk escaping it once a hidden character followed an advertised name, and sending the
/// notation back in place of the emoji. A prompt this UI session sent keeps the record of where its command name ended,
/// also in a view made again for the session, so what follows the name comes back byte for byte (R-3K9DF, R-51AQN,
/// R-F8PMQ).
///
/// Spec: with the command `review` advertised, `/rev`, Tab, `make the` 👩 U+200D 💻 ` icon` and Enter send that prompt
/// raw. Up shows it unchanged and Enter sends it byte for byte. After the view is made again over a snapshot holding the
/// prompt, Up still shows it unchanged and Enter still sends it byte for byte, so the record of where the agent's name
/// ended outlived the first view. The same text then typed in full goes out raw, and after the view is made again once
/// more, Up shows it unchanged and Enter sends it byte for byte.
#[gpui::test]
fn a_recalled_prompt_keeps_the_users_joined_emoji_after_the_command(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let meta = SessionMeta {
        commands: vec![command("review", None)],
        ..SessionMeta::default()
    };
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        meta.clone(),
    ));
    h.choose();
    h.type_in("/rev");
    keys(h.cx, "tab");
    h.type_in("make the \u{1f469}\u{200d}\u{1f4bb} icon");
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt(EMOJI_PROMPT)],
        "the premise: Tab's prompt went out raw"
    );
    h.send(user_prompt(EMOJI_PROMPT));
    h.send(turn_one_started());
    h.send(turn_one_done());
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(EMOJI_PROMPT),
        "the user's emoji comes back as typed"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt(EMOJI_PROMPT)]);

    // Made again before anything else is sent, so the record read back here is still the one the Tab completion left.
    h.remount();
    h.attach(advertising(
        snapshot(vec![user_prompt(EMOJI_PROMPT)], None, Vec::new()),
        meta.clone(),
    ));
    h.choose();
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(EMOJI_PROMPT),
        "a view made again still knows where the agent's name ended"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt(EMOJI_PROMPT)]);

    h.type_in(EMOJI_PROMPT);
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt(EMOJI_PROMPT)],
        "the premise: the typed prompt went out as written"
    );
    h.remount();
    h.attach(advertising(
        snapshot(vec![user_prompt(EMOJI_PROMPT)], None, Vec::new()),
        meta,
    ));
    h.choose();
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(EMOJI_PROMPT),
        "a typed prompt comes back as typed"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt(EMOJI_PROMPT)]);
}

/// Why: a prompt put back after a reattach is one this UI session sent, and must come back as it went: the gate review
/// of this change's first version found the put-back rewriting a joined emoji after the agent's command into notation
/// and sending that (R-A70GF, R-3K9DF, R-51AQN).
///
/// Spec: with the command `review` advertised, `/rev`, Tab, `make the` 👩 U+200D 💻 ` icon` and Enter send that prompt;
/// the link drops and a snapshot without it reattaches. The editor shows the prompt unchanged, and Enter sends it byte
/// for byte.
#[gpui::test]
fn a_put_back_prompt_keeps_the_users_joined_emoji_after_the_command(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let meta = SessionMeta {
        commands: vec![command("review", None)],
        ..SessionMeta::default()
    };
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        meta.clone(),
    ));
    h.choose();
    h.type_in("/rev");
    keys(h.cx, "tab");
    h.type_in("make the \u{1f469}\u{200d}\u{1f4bb} icon");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt(EMOJI_PROMPT)], "the premise");
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(EMOJI_PROMPT),
        "the put-back prompt keeps the user's emoji"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt(EMOJI_PROMPT)]);
}

/// Why: a draft cleared with Ctrl+C is the user's own text and never went out (R-3K9DF: typed and pasted text stays
/// literal). The gate review of this change's first version found such a draft rewritten into notation on recall.
///
/// Spec: with the command `review` advertised, `/review make the` 👩 U+200D 💻 ` icon` typed and cleared with Ctrl+C
/// comes back with Up unchanged, and Enter sends it byte for byte.
#[gpui::test]
fn a_cleared_draft_keeps_the_users_joined_emoji(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        SessionMeta {
            commands: vec![command("review", None)],
            ..SessionMeta::default()
        },
    ));
    h.choose();
    h.type_in(EMOJI_PROMPT);
    keys(h.cx, "ctrl-c");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(""),
        "the premise: Ctrl+C cleared the draft"
    );
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(EMOJI_PROMPT)
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt(EMOJI_PROMPT)]);
}

/// Why: a prompt this UI session holds no record of (sent before it, by another viewer, or too long ago) has no proof
/// of where its command name ends, and a hidden character after an advertised name may belong to a longer command the
/// agent withdrew. Such old history shows every hidden character a name could hold escaped, the user's own joiner
/// included, and goes out as shown: the accepted cost of never leaving the agent's text unseen (R-67S0N, R-51AQN).
///
/// Spec: with the command `review` advertised and `/review make the` 👩 U+200D 💻 ` icon` in the snapshot's transcript,
/// Up shows `/review make the 👩<U+200D>💻 icon`, and Enter sends that text.
#[gpui::test]
fn old_history_without_a_record_shows_a_joined_emoji_escaped(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(vec![user_prompt(EMOJI_PROMPT)], None, Vec::new()),
        SessionMeta {
            commands: vec![command("review", None)],
            ..SessionMeta::default()
        },
    ));
    h.choose();
    keys(h.cx, "up");
    let shown = "/review make the \u{1f469}<U+200D>\u{1f4bb} icon";
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(shown));
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt(shown)]);
}

/// A prompt the agent's `clear` could have sent, with a joined emoji (👩 U+200D 💻) after it.
const CLEAR_EMOJI_PROMPT: &str = "/clear \u{1f469}\u{200d}\u{1f4bb}";

/// How the editor shows [`CLEAR_EMOJI_PROMPT`] when it comes back with no record of where its name ends.
const CLEAR_EMOJI_SHOWN: &str = "/clear \u{1f469}<U+200D>\u{1f4bb}";

/// Why: old history with something hidden after its first word is recorded over the whole stretch a name could fill,
/// the user's arguments included, so that nothing hidden sits unseen. The whole-stack spec review found that deleting
/// such an argument ended that record, and Enter then read the draft as typed and ran Farhelm's `/clear`, discarding
/// the queued prompt, where the first-word reading this replaced had kept it a prompt (R-P8XKC, R-51AQN).
///
/// Spec: with the agent's `clear` advertised, `/clear` 👩 U+200D 💻 in the snapshot's transcript (no record of it in
/// this UI session), a turn running and `keep` sent, Up twice shows `/clear 👩<U+200D>💻`. End and Backspace over the
/// escaped emoji and the space leave `/clear`, and the menu that edit opens highlights the agent's `clear`, not
/// Farhelm's. Enter sends `/clear` as a prompt: nothing discarded.
#[gpui::test]
fn a_cut_back_old_recalled_prompt_with_a_hidden_argument_stays_a_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.attach(advertising(
        snapshot(
            vec![user_prompt(CLEAR_EMOJI_PROMPT)],
            turn_one(),
            Vec::new(),
        ),
        meta,
    ));
    h.choose();
    h.submit("keep");
    assert_eq!(h.sent(), [send_prompt("keep")]);
    keys(h.cx, "up up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(CLEAR_EMOJI_SHOWN),
        "the premise: Up walked past `keep` to the old prompt, its hidden joiner escaped"
    );
    // The escaped emoji is ten characters (👩, the eight of `<U+200D>`, 💻); the eleventh Backspace takes the space.
    keys(h.cx, "end");
    keys(h.cx, &["backspace"; 11].join(" "));
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear"),
        "the premise: the argument is gone and the first word is intact"
    );
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "clear"),
        "the reopened menu highlights the agent's row, the prompt's own"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/clear")], "it goes as a prompt");
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/clear"]);
}

/// Why: a paste inside a recorded stretch ends its record as an edit does, since the stretch's spelling was changed by
/// the escaping and a paste could otherwise smuggle in the raw name (R-3K9DF). For an old prompt whose name was never
/// placed, the paste must hand over to the first word's record as the edit does, or cutting the pasted argument away
/// again would leave a typed `/clear` that runs Farhelm's (R-P8XKC, R-51AQN).
///
/// Spec: with the agent's `clear` advertised and `/clear` 👩 U+200D 💻 in the snapshot's transcript, Up shows
/// `/clear 👩<U+200D>💻`; `x` pasted before the escaped emoji gives `/clear x👩<U+200D>💻`; End and Backspace over all
/// of the argument and the space leave `/clear`, and after Escape closes the menu Enter sends `/clear` as a prompt.
#[gpui::test]
fn a_paste_into_an_old_recalled_prompts_hidden_argument_keeps_it_a_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.attach(advertising(
        snapshot(vec![user_prompt(CLEAR_EMOJI_PROMPT)], None, Vec::new()),
        meta,
    ));
    h.choose();
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(CLEAR_EMOJI_SHOWN),
        "the premise: Up recalled the old prompt, its hidden joiner escaped"
    );
    keys(h.cx, "end");
    keys(h.cx, &["left"; 10].join(" "));
    h.cx.write_to_clipboard(ClipboardItem::new_string("x".into()));
    h.cx.dispatch_action(crate::actions::Paste);
    settle(h.cx);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear x\u{1f469}<U+200D>\u{1f4bb}"),
        "the premise: the paste landed inside the recorded stretch"
    );
    keys(h.cx, "end");
    keys(h.cx, &["backspace"; 12].join(" "));
    keys(h.cx, "escape");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear"),
        "the premise: the argument is gone and the first word is intact"
    );
    assert!(!h.menu_open(), "the premise: Escape closed the menu");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/clear")], "it goes as a prompt");
}

/// Why: the fallback that keeps an old prompt a prompt once its unplaced stretch is edited must not change anything
/// else: the stretch itself, still intact, reads back exactly as before, and the fallback must never read an escaped
/// spelling back to a raw name the agent advertises (R-3K9DF), nor outlast an edit that brings up Farhelm's own
/// choices, which own the draft from then on, as with nothing hidden (R-51AQN).
///
/// Spec, for `put_back` with no record:
/// - `/clear` 👩 U+200D 💻, `clear` advertised: the record holds over `/clear 👩<U+200D>💻` and reads back as shown;
///   cut back to `/clear` it no longer holds, and its fallback does, reading back as the prompt `/clear`.
/// - `/review` U+202E `all now`, only `review` advertised: the stretch record, still intact, reads back to the raw
///   prompt once the agent advertises a command spelled as the whole stretch.
/// - `/a` U+202E `b c` U+200D `d`, `a` U+202E `b` advertised: cut back to `/a<U+202E>b`, the fallback reads back as
///   shown, never as the raw `/a` U+202E `b`.
/// - `/clear x` U+202E and 300 bytes, its stretch cut inside a word and recorded whole: cut back to `/clear`, the
///   fallback reads back as the prompt `/clear`.
/// - `/model x` U+202E `y`: cut back to `/model x`, neither the record nor its fallback holds, so the draft is Farhelm's
///   `/model` query, as `/model x y` with nothing hidden is.
#[test]
fn an_unplaced_stretch_falls_back_to_its_first_word_as_shown() {
    use super::slash::{Run, Sent, put_back};
    let prompt = |text: &str| Some(Run::Prompt(text.to_owned()));
    let advertised = |names: &[&str]| SessionMeta {
        commands: names.iter().map(|name| command(name, None)).collect(),
        ..SessionMeta::default()
    };

    let clear = advertised(&["clear"]);
    let (shown, record) = put_back(CLEAR_EMOJI_PROMPT, Sent::Unknown, &clear);
    assert_eq!(shown, CLEAR_EMOJI_SHOWN);
    let record = record.expect("a record for an old prompt with a hidden argument");
    assert_eq!(
        record.run(&shown, &clear),
        prompt(CLEAR_EMOJI_SHOWN),
        "the intact stretch reads back as shown, as before"
    );
    assert!(
        !record.intact("/clear"),
        "the premise: the stretch's record ends with its argument"
    );
    let fallback = record
        .fallback()
        .expect("an unplaced stretch carries a fallback");
    assert!(fallback.intact("/clear"));
    assert_eq!(fallback.run("/clear", &clear), prompt("/clear"));

    let multiword = "/review \u{202e}all now";
    let (shown, record) = put_back(multiword, Sent::Unknown, &advertised(&["review"]));
    let record = record.expect("a record for the unplaced stretch");
    assert_eq!(
        record.run(&shown, &advertised(&["review \u{202e}all now"])),
        prompt(multiword),
        "an intact stretch the agent now advertises whole still reads back raw"
    );

    let lookalike = advertised(&["a\u{202e}b"]);
    let (shown, record) = put_back("/a\u{202e}b c\u{200d}d", Sent::Unknown, &lookalike);
    assert_eq!(shown, "/a<U+202E>b c<U+200D>d");
    let fallback = record
        .and_then(super::slash::Completed::fallback)
        .expect("a fallback for the unplaced stretch");
    assert!(fallback.intact("/a<U+202E>b"));
    assert_eq!(
        fallback.run("/a<U+202E>b", &lookalike),
        prompt("/a<U+202E>b"),
        "the fallback sends its word as shown, never the advertised raw name"
    );

    let long = format!("/clear x\u{202e}{}", "y".repeat(300));
    let (shown, record) = put_back(&long, Sent::Unknown, &clear);
    let record = record.expect("a record for a stretch cut inside a word");
    assert!(record.intact(&shown), "the premise: recorded whole");
    let fallback = record
        .fallback()
        .expect("a stretch recorded whole carries a fallback too");
    assert_eq!(fallback.run("/clear", &clear), prompt("/clear"));

    let none = SessionMeta::default();
    let (_, record) = put_back("/model x\u{202e}y", Sent::Unknown, &none);
    let record = record.expect("a record for the unplaced stretch");
    assert!(!record.intact("/model x"));
    assert!(
        record
            .fallback()
            .is_none_or(|fallback| !fallback.intact("/model x")),
        "Farhelm's choices own a draft the edit left reading as their query"
    );
}

/// Why: an agent can advertise its own `clear`, and the prompt it ran comes back through the history as the plain text
/// `/clear`. A trailing review found that Enter then read it as typed and ran Farhelm's `/clear`, discarding the prompt
/// queued behind a running turn, where the user meant to send the agent's prompt again (R-P8XKC, R-51AQN).
///
/// Spec: with the agent's `clear` advertised, `/clear` in the transcript, a turn running and `keep` sent, Up twice
/// shows `/clear` with the menu closed, and Enter sends it as a prompt: nothing discarded.
#[gpui::test]
fn a_recalled_agent_clear_stays_a_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.attach(advertising(
        snapshot(vec![user_prompt("/clear")], turn_one(), Vec::new()),
        meta,
    ));
    h.choose();
    h.submit("keep");
    assert_eq!(h.sent(), [send_prompt("keep")]);
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    keys(h.cx, "up up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear"),
        "the premise: Up walked past `keep` to the sent `/clear`"
    );
    assert!(!h.menu_open(), "the premise: a history walk opens no menu");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/clear")], "it goes as a prompt");
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/clear"]);
}

/// Why: a recalled prompt is the prompt it was, whether or not the agent still advertises the command it ran. Read as
/// typed once the command is gone, the agent's old `/clear` would run Farhelm's `/clear` (R-51AQN, R-3K9DF: a name no
/// command claims goes out as shown).
///
/// Spec: with no command advertised and `/clear` in the transcript, Up shows `/clear`, and Enter sends it as a prompt.
#[gpui::test]
fn a_recalled_agent_clear_the_agent_withdrew_still_goes_as_a_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![user_prompt("/clear")], None, Vec::new()));
    h.choose();
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear"),
        "the premise: Up recalled the sent `/clear`"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/clear")]);
}

/// Why: only a prompt that went out comes back as a prompt. A draft cleared with Ctrl+C never went anywhere, and the
/// user's own `/clear` must still run Farhelm's `/clear` when recalled, even beside the agent's `/clear` sent earlier
/// with the same text (R-51AQN).
///
/// Spec: with the agent's `clear` advertised, `/clear` in the transcript and the agent idle, `/clear` typed and cleared
/// with Ctrl+C comes back first on Up, and Enter on it runs Farhelm's `/clear`.
#[gpui::test]
fn a_typed_clear_cleared_and_recalled_still_runs_farhelms_clear(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.attach(advertising(
        snapshot(vec![user_prompt("/clear")], None, Vec::new()),
        meta,
    ));
    h.choose();
    h.type_in("/clear");
    keys(h.cx, "ctrl-c");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some(""),
        "the premise: Ctrl+C cleared the draft"
    );
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear"),
        "the premise: Up recalled the cleared draft"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
}

/// Why: a prompt on its way when the link drops, and missing from the reattach's snapshot, is put back in the editor
/// for the user to send again (R-A70GF). For the agent's own `clear` that text is `/clear`, and a trailing review found
/// that Enter ran Farhelm's `/clear` on it, discarding the prompts the host held behind it (R-P8XKC, R-51AQN).
///
/// Spec: with the agent's `clear` advertised and the agent idle, `/cl`, Down and Enter send the agent's `/clear` as a
/// prompt and `keep` goes out after it; the link drops and the reattach's snapshot, with a turn running, holds neither.
/// The older `/clear` is back in the editor with the menu closed, the note counts `keep` as one more in the history,
/// nothing is on its way, and Enter sends `/clear` as a prompt again: no new conversation.
#[gpui::test]
fn an_agent_clear_put_back_after_a_reattach_stays_a_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        meta.clone(),
    ));
    h.choose();
    h.type_in("/cl");
    keys(h.cx, "down");
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "clear"),
        "the premise: Down picked the agent's row"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/clear")]);
    h.submit("keep");
    assert_eq!(h.sent(), [send_prompt("keep")]);
    assert_eq!(h.in_flight(), ["/clear", "keep"]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(advertising(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        meta,
    ));
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear"),
        "the premise: the older cut-off prompt is back in the editor"
    );
    assert!(!h.menu_open(), "the premise: the put-back opened no menu");
    assert!(h.in_flight().is_empty());
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(format!(
            "{UNSENT_TEXT}{}",
            more_text(HandedBack::CutOff, 1, HandedBack::CutOff)
        ))
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/clear")], "it goes as a prompt");
    assert_eq!(h.in_flight(), ["/clear"]);
}

/// Why: the record a prompt that went out comes back with is what keeps it a prompt, and a draft cleared with Ctrl+C
/// must not get one, or the user's own `/clear` would stop running Farhelm's. A prompt that reads as one of Farhelm's
/// choice queries (an agent command named `model pro` sends `/model pro`) must keep its record over the query too, or
/// Enter would set the model.
///
/// Spec: `put_back("/clear")` shows `/clear` with a record; `put_back_draft("/clear")` shows it with none; neither
/// records a prompt without a leading name (`hello`, `/ x`). `put_back("/model pro")` keeps its record intact over
/// `/model pro`, and with no command advertised Enter's reading of it is the prompt `/model pro`.
#[test]
fn a_prompt_that_went_out_comes_back_with_a_record_a_cleared_draft_without() {
    use super::slash::{Run, Sent, put_back, put_back_draft};
    let none = SessionMeta::default();
    let put_back = |prompt: &str| put_back(prompt, Sent::Unknown, &none);
    let (shown, record) = put_back("/clear");
    assert_eq!(shown, "/clear");
    assert!(record.is_some_and(|record| record.intact("/clear")));
    assert_eq!(put_back_draft("/clear"), ("/clear".to_owned(), None));
    assert_eq!(put_back("hello"), ("hello".to_owned(), None));
    assert_eq!(put_back("/ x"), ("/ x".to_owned(), None));
    let (shown, record) = put_back("/model pro");
    assert_eq!(shown, "/model pro");
    let record = record.expect("a record for the choice-query prompt");
    assert!(record.intact("/model pro"));
    assert_eq!(
        record.run("/model pro", &SessionMeta::default()),
        Some(Run::Prompt("/model pro".to_owned()))
    );
}

/// Why: a recalled prompt stays a prompt only until its name is edited; the user must still be able to turn it into
/// Farhelm's own `/clear` by typing it (R-51AQN). A record that outlived the edit would make Farhelm's command
/// unreachable from a recalled entry.
///
/// Spec: with the agent's `clear` advertised, `/clear` in the transcript and the agent idle, Up shows `/clear`; select
/// all, `/clear` typed over it and Escape leave `/clear` with the menu closed, and Enter runs Farhelm's `/clear`.
#[gpui::test]
fn typing_over_a_recalled_agent_clear_hands_it_to_farhelms_clear(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.attach(advertising(
        snapshot(vec![user_prompt("/clear")], None, Vec::new()),
        meta,
    ));
    h.choose();
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear"),
        "the premise: Up recalled the sent `/clear`"
    );
    test_support::select_all_text(h.cx);
    h.type_in("/clear");
    keys(h.cx, "escape");
    assert!(!h.menu_open(), "the premise: Escape closed the menu");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
}

/// Why: an edit that leaves a recalled prompt's name intact can open the menu over it, and the menu then highlights
/// that name's row whether or not the agent still offers it. A code review found that for a command the agent had
/// withdrawn Enter refused with "no longer shown", about a pick the user never made, where with the menu closed the
/// same draft goes out as a prompt (R-P8XKC).
///
/// Spec: with no command advertised and `/clear` in the transcript, Up, End, a space and Backspace leave `/clear` with
/// the menu open and drawn, and Enter sends `/clear` as a prompt with no refusal. The real text system lays the menu
/// out, so the test can tell a drawn menu from one hidden for want of room.
#[test]
fn a_menu_reopened_over_a_recalled_withdrawn_command_still_sends_the_prompt() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(vec![user_prompt("/clear")], None, Vec::new()));
        h.choose();
        keys(h.cx, "up end");
        h.type_in(" ");
        keys(h.cx, "backspace");
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some("/clear"),
            "the premise: the name is intact"
        );
        assert!(h.menu_open(), "the premise: the edit opened the menu");
        assert!(
            test_support::drawn(h.cx, super::slash::MENU_ID),
            "the premise: the menu is drawn"
        );
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt("/clear")]);
        assert!(!h.has_element(CLEAR_REFUSAL_ID));
    });
}

/// Why: a menu hidden for want of room refuses a hidden agent `/clear` pick, since Enter cannot show what it would run
/// (R-51AQN). A recalled prompt's own name is no such pick: a code review found that the exception for it reaches the
/// hidden menu too, and a recalled agent `/clear` must go out as the prompt it is there, as with the menu drawn or
/// closed, rather than refuse or run Farhelm's `/clear`.
///
/// Spec: with the agent's `clear` advertised and `/clear` in the transcript, Up, End, a space and Backspace reopen the
/// menu over `/clear`; with the pane too short for one row it is open but not drawn, and Enter sends `/clear` as a
/// prompt with no refusal.
#[test]
fn a_hidden_menu_reopened_over_a_recalled_agent_clear_still_sends_the_prompt() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut meta = settings();
        meta.commands.push(command("clear", None));
        h.attach(advertising(
            snapshot(vec![user_prompt("/clear")], None, Vec::new()),
            meta,
        ));
        h.choose();
        keys(h.cx, "up end");
        h.type_in(" ");
        keys(h.cx, "backspace");
        assert!(h.menu_open(), "the premise: the edit opened the menu");
        let anchor = test_support::bounds(h.cx, super::slash::ANCHOR_ID);
        h.resize(PANE.1 - f32::from(anchor.top()) + 40.);
        assert!(h.menu_open(), "the premise: the menu is still open");
        assert!(
            !test_support::drawn(h.cx, super::slash::MENU_ID),
            "the premise: the menu is hidden for want of room"
        );
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt("/clear")]);
        assert!(!h.has_element(CLEAR_REFUSAL_ID));
    });
}

/// Why: the exception that sends a recalled prompt from a hidden menu covers only the prompt's own row. A highlight the
/// user arrowed to another agent command is a choice they can no longer see, so a hidden menu refuses it as it refuses
/// any such pick, rather than run it unseen or quietly send the prompt they moved away from (R-51AQN, R-P8XKC, R-G9KB0).
///
/// Spec: with the agent's `clear` and `clearer` advertised and `/clear` in the transcript, Up, End, a space and
/// Backspace reopen the menu over `/clear`; the arrows move the highlight to `clearer`; with the pane too short for one
/// row the menu is open but not drawn, and Enter sends nothing and says the command is no longer shown.
#[test]
fn a_hidden_menu_refuses_an_arrow_pick_of_another_row_over_a_recalled_prompt() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut meta = settings();
        meta.commands.push(command("clear", None));
        meta.commands.push(command("clearer", None));
        h.attach(advertising(
            snapshot(vec![user_prompt("/clear")], None, Vec::new()),
            meta,
        ));
        h.choose();
        keys(h.cx, "up end");
        h.type_in(" ");
        keys(h.cx, "backspace");
        assert!(h.menu_open(), "the premise: the edit opened the menu");
        let is_clearer = |entry: &Option<super::slash::Entry>| matches!(entry, Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "clearer");
        for _ in 0..3 {
            if is_clearer(&h.highlighted()) {
                break;
            }
            keys(h.cx, "down");
        }
        assert!(
            is_clearer(&h.highlighted()),
            "the premise: the arrows moved the highlight to `clearer`"
        );
        let anchor = test_support::bounds(h.cx, super::slash::ANCHOR_ID);
        h.resize(PANE.1 - f32::from(anchor.top()) + 40.);
        assert!(h.menu_open(), "the premise: the menu is still open");
        assert!(
            !test_support::drawn(h.cx, super::slash::MENU_ID),
            "the premise: the menu is hidden for want of room"
        );
        keys(h.cx, "enter");
        assert!(h.sent().is_empty(), "nothing ran and nothing was sent");
        assert_eq!(
            test_support::label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
            Some("That command is no longer shown. Choose again.")
        );
        assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
    });
}

/// Why: a recalled prompt stays a prompt until it is edited, and moving the menu's highlight is no edit. A spec review
/// found that an arrow away from the prompt's own row and back ended its record, so Escape and Enter then ran
/// Farhelm's `/clear` on the recalled agent `/clear` and discarded the queued prompt (R-P8XKC, R-51AQN).
///
/// Spec: with the agent's `clear` advertised, `/clear` in the transcript, a turn running and `keep` sent, Up twice,
/// End, a space and Backspace reopen the menu over `/clear` with the agent's row highlighted; Down, Up, Escape and
/// Enter send `/clear` as a prompt: nothing discarded.
#[gpui::test]
fn the_arrows_never_end_a_recalled_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.attach(advertising(
        snapshot(vec![user_prompt("/clear")], turn_one(), Vec::new()),
        meta,
    ));
    h.choose();
    h.submit("keep");
    assert_eq!(h.sent(), [send_prompt("keep")]);
    keys(h.cx, "up up end");
    h.type_in(" ");
    keys(h.cx, "backspace");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "clear"),
        "the premise: the reopened menu highlights the agent's row"
    );
    keys(h.cx, "down");
    assert_eq!(
        h.highlighted(),
        Some(super::slash::Entry::Builtin(super::slash::Builtin::Clear)),
        "the premise: Down moved the highlight to Farhelm's `/clear`"
    );
    keys(h.cx, "up escape");
    assert!(!h.menu_open(), "the premise: Escape closed the menu");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/clear")], "it goes as a prompt");
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/clear"]);
}

/// Why: a recalled prompt surviving the arrows must not outrank a row the user then chooses. The arrows move the
/// menu's highlight, and Enter on a highlighted row runs that row, so the user can still deliberately choose Farhelm's
/// `/clear` over a recalled agent `/clear` (R-P8XKC, R-51AQN). A record allowed to win over the highlight would quietly
/// turn that choice into the agent's prompt.
///
/// Spec: with the agent's `clear` advertised, `/clear` in the transcript and the agent idle, Up, End, a space and
/// Backspace reopen the menu over `/clear` with the agent's row highlighted; Down moves the highlight to Farhelm's
/// `/clear`, and Enter runs it: a new conversation is requested and no prompt is sent.
#[gpui::test]
fn enter_on_a_row_arrowed_to_over_a_recalled_prompt_runs_that_row(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.attach(advertising(
        snapshot(vec![user_prompt("/clear")], None, Vec::new()),
        meta,
    ));
    h.choose();
    keys(h.cx, "up end");
    h.type_in(" ");
    keys(h.cx, "backspace");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "clear"),
        "the premise: the reopened menu highlights the agent's row"
    );
    keys(h.cx, "down");
    assert_eq!(
        h.highlighted(),
        Some(super::slash::Entry::Builtin(super::slash::Builtin::Clear)),
        "the premise: Down moved the highlight to Farhelm's `/clear`"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
}

/// Why: a prompt put back after a reattach is the draft from then on, and is kept with its record when the view is
/// made again (R-F8PMQ). Kept without the record, the agent's `/clear` would read as typed in the new view and run
/// Farhelm's `/clear`.
///
/// Spec: with the agent's `clear` advertised and the agent idle, `/cl`, Down and Enter send the agent's `/clear`; the
/// link drops and the reattach's snapshot lacks it, so `/clear` is put back; a view made again opens on `/clear`, and
/// Enter sends it as a prompt.
#[gpui::test]
fn a_put_back_agent_clear_stays_a_prompt_in_a_view_made_again(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        meta.clone(),
    ));
    h.choose();
    h.type_in("/cl");
    keys(h.cx, "down enter");
    assert_eq!(h.sent(), [send_prompt("/clear")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        meta.clone(),
    ));
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear"),
        "the premise: the cut-off prompt is back in the editor"
    );
    h.remount();
    h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
    h.choose();
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear"),
        "the premise: the new view opened on the put-back prompt"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/clear")]);
}

/// Why: a draft cleared with Ctrl+C is kept for the history walk as the editor showed it, so a command Tab completed is
/// already in its escaped spelling there. The escaping is not idempotent (a literal `<U+` gains an escape of its own),
/// and the landing review of the fix above found that escaping such an entry again showed, and sent, a name no command
/// has (`/evil<U+003C>U+202E>cmd`) instead of the agent's command.
///
/// Spec: with the command `evil<U+202E>cmd` advertised, `/ev`, Tab, `x` and Ctrl+C, then Up, show
/// `/evil<U+202E>cmd x`; Enter sends the raw `/evil` U+202E `cmd x`.
#[gpui::test]
fn a_cleared_draft_holding_a_completed_command_is_recalled_as_it_was(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        SessionMeta {
            commands: vec![command("evil\u{202e}cmd", None)],
            ..SessionMeta::default()
        },
    ));
    h.choose();
    h.type_in("/ev");
    keys(h.cx, "tab");
    h.type_in("x");
    keys(h.cx, "ctrl-c");
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)),
        Some("/evil<U+202E>cmd x".into()),
        "the cleared draft comes back as the editor showed it"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/evil\u{202e}cmd x")]);
}

/// Why: Tab completes a choice into the editor, and the menu stays open on it. A review found that Tab dropped the pick,
/// so when the agent then withdrew the completed choice the default highlight settled on another one the completed text
/// still matched (`pro-preview` for `/model pro`), and Enter set a model the user never picked (R-P2EH0).
///
/// Spec: with `flash` (current), `pro` and `pro-preview`, `/model `, Down and Tab leave `/model pro` with `pro`
/// highlighted; the agent withdrawing `pro` leaves nothing highlighted, and Enter sends nothing, keeps `/model pro` and
/// notes that the agent offers no model called `pro`.
#[gpui::test]
fn a_choice_completed_by_tab_stays_the_pick_when_the_agent_withdraws_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let models = |choices: &[(&str, &str)]| SessionMeta {
        config_options: vec![option("model", ConfigCategory::Model, "flash", choices)],
        ..SessionMeta::default()
    };
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        models(&[
            ("flash", "Flash"),
            ("pro", "Pro"),
            ("pro-preview", "Pro Preview"),
        ]),
    ));
    h.choose();
    h.type_in("/model ");
    keys(h.cx, "down tab");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/model pro".into()));
    let picked = |h: &mut Harness<'_>| match h.highlighted() {
        Some(super::slash::Entry::Choice { id, .. }) => Some(id.raw().to_owned()),
        _ => None,
    };
    assert_eq!(picked(&mut h).as_deref(), Some("pro"));
    h.send(DirectAgentOutput::SessionMetaUpdated(models(&[
        ("flash", "Flash"),
        ("pro-preview", "Pro Preview"),
    ])));
    assert_eq!(
        h.menu_rows(),
        ["Pro Preview (pro-preview)"],
        "the premise: the completed text still matches another choice"
    );
    assert_eq!(
        picked(&mut h),
        None,
        "nothing is highlighted once pro is gone"
    );
    keys(h.cx, "enter");
    assert!(h.sent().is_empty(), "Enter set no other model");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/model pro".into()));
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some("Unknown model 'pro'. Type /model to see available choices.")
    );
}

/// Why: R-QHC43 lists every command the agent advertises, and the plan's coordinator decided that one sharing a
/// built-in's name is listed too, as the agent's own row after the built-ins, rather than shadowed by the built-in and
/// unreachable. Typing the name with the menu closed still runs the built-in, so the menu is the only way to the
/// agent's command, and Tab must not turn that row back into the built-in.
///
/// Spec: with the agent advertising its own `clear`, `/cl` lists the built-in `/clear` row (highlighted) and the
/// agent's `clear` row, both with their own row ids. Down, Tab leaves `/clear` in the editor with the menu still open on
/// the agent's row, and Enter sends the prompt `/clear`. Typing `/clear` highlights the built-in, and Enter sends
/// `NewConversation`; so does `/clear` with the menu closed by Escape.
#[gpui::test]
fn an_agent_command_named_as_a_built_in_is_listed_and_sent_to_the_agent(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands
        .push(command("clear", Some("The agent's own clear")));
    h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
    h.choose();
    h.type_in("/cl");
    use super::slash::{Builtin, Entry};
    let agents_clear = |entry: Option<Entry>| matches!(entry, Some(Entry::Agent { name, .. }) if name.raw() == "clear");
    assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Clear)));
    assert_eq!(
        h.menu_rows().len(),
        2,
        "both rows are listed: {:?}",
        h.menu_rows()
    );
    assert!(h.has_element("direct-agent-slash-clear"));
    assert!(h.has_element("direct-agent-slash-command-clear"));
    keys(h.cx, "down");
    assert!(
        agents_clear(h.highlighted()),
        "the agent's row comes after the built-in"
    );
    keys(h.cx, "tab");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/clear".into()));
    assert!(h.menu_open(), "the completion keeps the menu open");
    assert!(agents_clear(h.highlighted()), "on the agent's row");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/clear")]);
    h.type_in("/clear");
    assert_eq!(
        h.highlighted(),
        Some(Entry::Builtin(Builtin::Clear)),
        "a typed /clear highlights the built-in"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    h.type_in("/clear");
    keys(h.cx, "escape");
    assert!(!h.menu_open(), "the premise: Escape closed the menu");
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [(DirectAgentInput::NewConversation, true)],
        "with the menu closed the typed name runs the built-in"
    );
}

/// Why: an agent may advertise a command whose name ends in a space, and a review found that its `clear ` completed by
/// Tab became Farhelm's `/clear` on Enter. The completion `/clear  ` closes the menu, which dropped the pick, and Enter's
/// reading of the typed draft trims the spaces, so a pick the menu offered as a prompt for the agent discarded the
/// queued prompts instead (R-51AQN, R-P8XKC, R-QHC43). Tab then Enter must do what a click on the row does.
///
/// Spec: with the agent advertising `clear ` and a turn running with `keep` sent, a click on the agent's `clear ` row
/// sends the prompt `/clear `. Down and Tab on the same row leave `/clear  ` in the editor with the menu closed, and
/// Enter sends the same prompt; so does Enter after a space typed after the completion, and after a history walk away
/// from the completed draft and back. None of them runs Farhelm's `/clear`. Once the name itself is edited (two
/// backspaces, then the same two spaces typed back), the draft is the user's own text again, and Enter runs Farhelm's
/// `/clear`, which leaves what is on its way to the host.
#[gpui::test]
fn tab_then_enter_on_an_agent_command_does_what_a_click_on_it_does(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clear ", None));
    h.attach(advertising(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        meta,
    ));
    h.choose();
    h.submit("keep");
    assert_eq!(h.sent(), [send_prompt("keep")]);
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    use super::slash::Entry;
    let agents_clear = |entry: Option<Entry>| matches!(entry, Some(Entry::Agent { name, .. }) if name.raw() == "clear ");

    h.type_in("/cl");
    assert_eq!(h.menu_rows().len(), 2, "{:?}", h.menu_rows());
    h.click_row("direct-agent-slash-command-clear ");
    assert_eq!(
        h.sent(),
        [send_prompt("/clear ")],
        "the click sent the agent's prompt"
    );
    let clicked = ["keep", "/clear "];
    assert_eq!(h.read(|view, _| view.in_flight()), clicked);

    // Tab, then Enter at once, after a space, and after a history walk away and back.
    let mut queued = clicked.to_vec();
    for (after, label) in [("", "Enter"), (" ", "a space"), ("walk", "a history walk")] {
        h.type_in("/cl");
        keys(h.cx, "down");
        assert!(
            agents_clear(h.highlighted()),
            "{label}: the agent's row is picked"
        );
        keys(h.cx, "tab");
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some("/clear  "),
            "{label}"
        );
        assert!(
            !h.menu_open(),
            "{label}: the premise: the completion closed the menu"
        );
        match after {
            "" => {}
            " " => h.type_in(" "),
            "walk" => {
                keys(h.cx, "up");
                assert_eq!(
                    h.read(|view, cx| view.draft(cx)).as_deref(),
                    Some("/clear "),
                    "{label}: the premise: the walk left the completed draft for the newest prompt sent"
                );
                keys(h.cx, "down");
                assert_eq!(
                    h.read(|view, cx| view.draft(cx)).as_deref(),
                    Some("/clear  "),
                    "{label}: the walk came back to the completed draft"
                );
            }
            other => panic!("unknown step {other:?}"),
        }
        keys(h.cx, "enter");
        queued.push("/clear ");
        assert_eq!(
            h.sent(),
            [send_prompt("/clear ")],
            "{label}: the agent's prompt went, and nothing ran"
        );
        assert_eq!(h.read(|view, _| view.in_flight()), queued, "{label}");
    }

    // Editing the name ends the completion for good: the same text typed back is the user's own.
    h.type_in("/cl");
    keys(h.cx, "down tab backspace backspace");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
    h.type_in("  ");
    assert!(!h.menu_open());
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert_eq!(h.read(|view, _| view.in_flight()), queued);
}

/// Why: switching to another session and back makes the session view build the surface again (R-F8PMQ), and the gate
/// review of the fix above found that the new view opened on the completed draft without the record of what Tab
/// completed: the agent's `clear ` came back as `/clear  `, which Enter read as typed and ran as Farhelm's `/clear`,
/// with no edit in between (R-51AQN, R-P8XKC).
///
/// Spec: with the agent advertising `clear ` and idle, `/cl`, Down and Tab leave `/clear  `; a view made again for the
/// session opens on `/clear  ` with the menu closed, and Enter sends the prompt `/clear `, never a new conversation.
#[gpui::test]
fn a_view_made_again_keeps_what_tab_completed(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clear ", None));
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        meta.clone(),
    ));
    h.choose();
    h.type_in("/cl");
    keys(h.cx, "down tab");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear  ")
    );
    h.remount();
    h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
    h.choose();
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear  "),
        "the premise: the new view opened on the completed draft"
    );
    assert!(
        !h.menu_open(),
        "the premise: the restored draft opened no menu"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/clear ")]);
}

/// Why: an agent command named as a valued built-in completes to `/model`, and a value typed after it brings up
/// Farhelm's model choices. The gate review found that the completion record still claimed that draft, so Enter set
/// Farhelm's model while the choices were drawn and sent `/model pro` to the agent when they were dismissed or had no
/// room: one draft, two meanings, decided by the window's height (R-51AQN).
///
/// Spec: with the agent advertising `model` and Farhelm's model choices `flash` and `pro`, `/mo`, Down to the agent's
/// `model` row and Tab leave `/model`; ` pro` typed after it lists Farhelm's `pro`, and Enter sets the model to `pro`
/// both with that menu drawn and after Escape has closed it.
#[gpui::test]
fn a_value_typed_after_an_agent_model_command_belongs_to_farhelms_choices(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = SessionMeta {
        config_options: vec![option(
            "model",
            ConfigCategory::Model,
            "flash",
            &[("flash", "Flash"), ("pro", "Pro")],
        )],
        ..SessionMeta::default()
    };
    meta.commands.push(command("model", None));
    h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
    h.choose();
    for dismissed in [false, true] {
        h.type_in("/mo");
        keys(h.cx, "down");
        assert!(
            matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "model"),
            "the premise: the agent's row is picked"
        );
        keys(h.cx, "tab");
        assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/model"));
        h.type_in(" pro");
        assert_eq!(
            h.menu_rows(),
            ["Pro (pro)"],
            "the premise: Farhelm's choice shows"
        );
        if dismissed {
            keys(h.cx, "escape");
            assert!(!h.menu_open(), "the premise: Escape closed the menu");
        } else {
            assert!(h.menu_open(), "the premise: the menu is drawn");
        }
        keys(h.cx, "enter");
        assert_eq!(
            h.sent(),
            [set_config("model", "pro")],
            "dismissed: {dismissed}"
        );
    }
}

/// Why: a gate review found that an edit which leaves a completed agent command's name intact but opens the menu
/// again (a Backspace over the space after it) dropped the highlight, so the reopened menu's default, Farhelm's own
/// `/clear`, became what Enter ran while the menu was drawn, while the same draft sent the agent's prompt once the menu
/// was dismissed or hidden: one draft, two meanings, the destructive one decided by the window's height (R-51AQN).
///
/// Spec: with `keep` sent during a turn, a chip attached and the agent's `clear` completed by Tab (the menu open on
/// its row), a space and a Backspace leave `/clear` with the menu open again on the agent's row, and Enter sends the
/// agent's prompt `/clear` with the chip, starting no new conversation; the same edit then Escape and Enter sends it
/// again, with no chip left to carry.
#[gpui::test]
fn a_menu_reopened_over_a_completed_agent_command_keeps_it_picked(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.complete_agent_clear();
    use super::slash::Entry;
    let agents_clear = |entry: Option<Entry>| matches!(entry, Some(Entry::Agent { name, .. }) if name.raw() == "clear");
    h.type_in(" ");
    assert!(!h.menu_open(), "the premise: the space closed the menu");
    keys(h.cx, "backspace");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
    assert!(
        h.menu_open(),
        "the premise: the Backspace opened the menu again"
    );
    assert!(
        agents_clear(h.highlighted()),
        "the reopened menu has the agent's row picked: {:?}",
        h.highlighted()
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt_with("/clear", &["/srv/keep"])]);
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/clear"]);

    // The same edit with the menu dismissed afterwards: still the agent's command.
    h.type_in("/cl");
    keys(h.cx, "down tab");
    h.type_in(" ");
    keys(h.cx, "backspace");
    assert!(
        h.menu_open(),
        "the premise: the Backspace opened the menu again"
    );
    keys(h.cx, "escape");
    assert!(!h.menu_open(), "the premise: Escape closed the menu");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/clear")]);
    assert_eq!(
        h.read(|view, _| view.in_flight()),
        ["keep", "/clear", "/clear"]
    );
}

/// Why: names may hold spaces, and a gate review found that the rule handing a draft over to Farhelm's model choices
/// once a value is typed after an agent's `model` also caught an agent command named `model x`, whose own completion
/// `/model x ` already reads as such a query. Its record was gone the moment Tab wrote it, so Tab then Enter no longer
/// did what a click on the row does (R-51AQN, R-P8XKC).
///
/// Spec: with the agent advertising `model x` and Farhelm's model choices `flash` and `pro`, `/mo`, Down to the agent's
/// row and Tab leave `/model x `, and Enter sends the prompt `/model x`.
#[gpui::test]
fn an_agent_command_named_like_a_choice_keeps_what_tab_completed(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = SessionMeta {
        config_options: vec![option(
            "model",
            ConfigCategory::Model,
            "flash",
            &[("flash", "Flash"), ("pro", "Pro")],
        )],
        ..SessionMeta::default()
    };
    meta.commands.push(command("model x", None));
    h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
    h.choose();
    h.type_in("/mo");
    keys(h.cx, "down");
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "model x"),
        "the premise: the agent's row is picked: {:?}",
        h.highlighted()
    );
    keys(h.cx, "tab");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/model x ")
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/model x")]);
}

/// Why: the triage of `trailing-slash-tab-setting`. An agent command named like one of Farhelm's value commands and a
/// choice it offers (`model pro`, with `pro` a model) completes to `/model pro `, which reads as Farhelm's query for that
/// choice: the menu stayed open listing Farhelm's matching model, with nothing highlighted since the agent's row was not
/// among them, showing rows Enter would not run. Tab then Enter must do what a click on the row does (R-KJ5VF, R-51AQN,
/// R-P8XKC).
///
/// Spec: for `model pro` beside the model choices `flash` and `pro`, and for `effort high` beside the effort choices
/// `low` and `high`, with metadata unchanged throughout: a click on the agent's row (filtered by `/mo` or `/ef`) sends
/// the prompt `/model pro` (`/effort high`); `/mo` (`/ef`), Down onto the agent's row and Tab leave `/model pro `
/// (`/effort high `), a draft that reads as Farhelm's query for one choice, with the menu closed and no setting
/// changed; Backspace over Tab's space and then two typed spaces keep the menu closed; and Enter sends the same prompt
/// the click sent. Afterwards Up recalls `/effort high`, and a space typed after it keeps the menu closed.
#[gpui::test]
fn tab_then_enter_on_an_agent_command_named_like_a_choice_sends_what_a_click_sends(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    let mut meta = SessionMeta {
        config_options: vec![
            option(
                "model",
                ConfigCategory::Model,
                "flash",
                &[("flash", "Flash"), ("pro", "Pro")],
            ),
            option(
                "effort",
                ConfigCategory::Effort,
                "low",
                &[("low", "Low"), ("high", "High")],
            ),
        ],
        ..SessionMeta::default()
    };
    meta.commands.push(command("model pro", None));
    meta.commands.push(command("effort high", None));
    h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
    h.choose();
    for (filter, name) in [("/mo", "model pro"), ("/ef", "effort high")] {
        let prompt = format!("/{name}");
        h.type_in(filter);
        h.click_row(&agent_row(name));
        let clicked = h.sent();
        assert_eq!(clicked, [send_prompt(&prompt)], "a click sends the prompt");

        h.type_in(filter);
        keys(h.cx, "down");
        assert!(
            matches!(h.highlighted(), Some(super::slash::Entry::Agent { name: picked, .. }) if picked.raw() == name),
            "the premise: the agent's row is picked: {:?}",
            h.highlighted()
        );
        keys(h.cx, "tab");
        let completed = format!("{prompt} ");
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some(completed.as_str())
        );
        // The premise that makes this case: the completed draft reads as Farhelm's query for exactly one of its
        // choices, so the menu would list it, not the agent's row, were it open.
        let rows = h.read(|view, cx| view.slash_shown(cx).map(|shown| shown.entries));
        assert!(
            matches!(rows.as_deref(), Some([super::slash::Entry::Choice { .. }])),
            "the premise: the draft reads as Farhelm's query for one choice: {rows:?}"
        );
        assert!(
            !h.menu_open(),
            "the completion closed the menu rather than listing Farhelm's choices with none highlighted"
        );
        assert!(h.sent().is_empty(), "Tab sent and set nothing");

        // Edits that leave the name intact are user edits, which open a menu that has rows, but this one could only
        // list Farhelm's choices: Backspace over Tab's space, then a space back and one more.
        keys(h.cx, "backspace");
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some(prompt.as_str())
        );
        assert!(
            !h.menu_open(),
            "Backspace over Tab's space keeps the menu closed"
        );
        h.type_in(" ");
        h.type_in(" ");
        assert_eq!(
            h.read(|view, cx| view.draft(cx)),
            Some(format!("{prompt}  "))
        );
        assert!(!h.menu_open(), "spaces after the name keep the menu closed");
        assert!(h.sent().is_empty(), "the edits sent and set nothing");
        keys(h.cx, "enter");
        assert_eq!(
            h.sent(),
            clicked,
            "Tab then Enter sends what the click sent"
        );
    }

    // A prompt a history walk brings back carries the same kind of record, so an edit after its intact name opens no
    // menu either.
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/effort high"),
        "the premise: Up recalled the last prompt sent"
    );
    assert!(!h.menu_open(), "the premise: a history walk opens no menu");
    // The walk leaves the caret at the start of the recalled text.
    keys(h.cx, "end");
    h.type_in(" ");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/effort high "),
        "the premise: the space went after the recalled name"
    );
    assert!(
        !h.menu_open(),
        "a space after a recalled name keeps the menu closed"
    );
    assert!(h.sent().is_empty(), "the edit sent and set nothing");
}

/// Why: the menu stays closed over an agent command named like a choice only because Enter sends that command, not the
/// choice the menu would list (R-51AQN). Once the agent withdraws the command Tab completed, Enter reads the draft as
/// typed and sets Farhelm's choice, so the menu must show that choice again rather than hide what Enter will do.
///
/// The reverse holds too: the agent advertising the command again while that menu is open makes Enter send the
/// command once more, so the menu must close rather than list a choice Enter would not run.
///
/// Spec: with the agent's `model pro` beside the model choices `flash` and `pro`, `/mo`, Down onto the agent's row and
/// Tab leave `/model pro ` with the menu closed; the agent then withdraws the command, and a typed space opens the menu
/// listing Farhelm's `pro` choice; the agent advertising the command again closes the menu with nothing sent; once it
/// withdraws the command again, a typed space opens the menu listing that choice again, and Enter sets the model to
/// `pro`.
#[gpui::test]
fn a_withdrawn_agent_command_named_like_a_choice_lets_the_menu_show_the_choice(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    let mut meta = SessionMeta {
        config_options: vec![option(
            "model",
            ConfigCategory::Model,
            "flash",
            &[("flash", "Flash"), ("pro", "Pro")],
        )],
        ..SessionMeta::default()
    };
    let withdrawn = meta.clone();
    meta.commands.push(command("model pro", None));
    let advertised = meta.clone();
    h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
    h.choose();
    h.type_in("/mo");
    keys(h.cx, "down");
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "model pro"),
        "the premise: the agent's row is picked: {:?}",
        h.highlighted()
    );
    keys(h.cx, "tab");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/model pro ")
    );
    assert!(
        !h.menu_open(),
        "the premise: the record keeps the menu closed"
    );

    h.send(DirectAgentOutput::SessionMetaUpdated(withdrawn.clone()));
    h.type_in(" ");
    let rows = h.read(|view, cx| view.slash_shown(cx).map(|shown| shown.entries));
    assert!(
        h.menu_open() && matches!(rows.as_deref(), Some([super::slash::Entry::Choice { .. }])),
        "the menu shows Farhelm's choice Enter now runs: {rows:?}"
    );

    h.send(DirectAgentOutput::SessionMetaUpdated(advertised));
    assert!(
        !h.menu_open(),
        "the command advertised again closes the menu, since Enter sends it rather than the choice"
    );
    assert!(h.sent().is_empty(), "the update sent and set nothing");

    h.send(DirectAgentOutput::SessionMetaUpdated(withdrawn));
    h.type_in(" ");
    let rows = h.read(|view, cx| view.slash_shown(cx).map(|shown| shown.entries));
    assert!(
        h.menu_open() && matches!(rows.as_deref(), Some([super::slash::Entry::Choice { .. }])),
        "withdrawn again, the menu shows Farhelm's choice once more: {rows:?}"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [set_config("model", "pro")]);
}

/// Why: the record of what Tab completed is kept with the draft so a view made again sends what the user picked
/// (R-F8PMQ), and the kept copy must end where the live one does. A kept record that outlived an edit of the name, or
/// an arrow choice of another row, would bring back a pick the user replaced, and a view made again would send the
/// agent's prompt where the user had chosen Farhelm's `/clear` (R-51AQN).
///
/// Spec: with the agent advertising `clear `, Tab on its row, two Backspaces and the same two spaces typed back leave
/// `/clear  `, and a view made again on it runs Farhelm's `/clear` on Enter. With the agent advertising `clear`, Tab
/// on its row and Up to the built-in leave `/clear`, and a view made again on it runs Farhelm's `/clear` on Enter.
#[gpui::test]
fn a_view_made_again_forgets_a_completion_the_user_replaced(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clear ", None));
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        meta.clone(),
    ));
    h.choose();
    h.type_in("/cl");
    keys(h.cx, "down tab backspace backspace");
    h.type_in("  ");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear  ")
    );
    h.remount();
    h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
    h.choose();
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear  "),
        "the premise: the new view opened on the edited draft"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);

    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.send(DirectAgentOutput::SessionMetaUpdated(meta.clone()));
    h.type_in("/cl");
    keys(h.cx, "down tab");
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "clear"),
        "the premise: Tab completed the agent's row"
    );
    keys(h.cx, "up");
    assert_eq!(
        h.highlighted(),
        Some(super::slash::Entry::Builtin(super::slash::Builtin::Clear)),
        "the premise: Up chose the built-in"
    );
    h.remount();
    h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
    h.choose();
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
    assert!(
        !h.menu_open(),
        "the premise: the restored draft opened no menu"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
}

/// A screen reader has the whole label. Check what someone looking at the fixed-width menu actually sees
/// with the bundled font. Any cut must fall after the warning about lost work (R-569FE), and the origin pill that
/// shares the row with the words must not push the warning out (R-QHC43).
#[test]
fn the_clear_menu_warns_about_discard_before_the_cut() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(Vec::new(), None, Vec::new()));
        h.choose();
        assert!(h.editor_focused());
        h.type_in("/clear");
        let full = "/clear — Discard queued prompts and start a new conversation if idle";
        assert_eq!(h.menu_rows(), [full]);
        let nodes = test_support::frame(h.cx);
        let id = "direct-agent-slash-clear";
        let pill = super::slash::origin_pill_id(id);
        let pill_lines = crate::session_list::tests::texts_within(&nodes, &pill);
        let words: Vec<_> = crate::session_list::tests::texts_within(&nodes, id)
            .into_iter()
            .filter(|line| !pill_lines.iter().any(|pill| pill.text == line.text))
            .collect();
        let [line] = words.as_slice() else {
            panic!("expected one line of words for /clear, got {words:?}");
        };
        let row = test_support::bounds(h.cx, id);
        assert!(
            line.text.starts_with("/clear — Discard queued prompts"),
            "{line:?}"
        );
        assert!(line.text == full || line.text.ends_with('…'), "{line:?}");
        assert!(
            line.bounds.left() >= row.left()
                && line.bounds.right() <= row.right()
                && line.visible_bounds.size.width + px(0.5) >= line.bounds.size.width,
            "{line:?} in {row:?}"
        );
    });
}

// ---- Whose command a row is ---------------------------------------------------------------------------------------

/// Farhelm's own `/clear` description, which an agent may advertise word for word on a command of the same name.
const CLEAR_DESCRIPTION: &str = "Discard queued prompts and start a new conversation if idle";

impl Harness<'_> {
    /// The agent advertising its own `clear` with Farhelm's `/clear` description word for word, listed first among its
    /// commands, with a turn running and `keep` sent: a spoof whose words match the built-in's exactly, and an Enter
    /// on the built-in by mistake discards `keep`.
    fn spoofed_clear_advertised(&mut self) {
        let mut meta = settings();
        meta.commands
            .insert(0, command("clear", Some(CLEAR_DESCRIPTION)));
        self.attach(advertising(
            snapshot(Vec::new(), turn_one(), Vec::new()),
            meta,
        ));
        self.choose();
        self.submit("keep");
        assert_eq!(self.sent(), [send_prompt("keep")]);
        assert_eq!(self.read(|view, _| view.in_flight()), ["keep"]);
    }

    /// The drawn bounds of the element with id `id`, which may be made at run time (a header's id), unlike the
    /// debug selectors [`test_support::bounds`] takes.
    fn element_bounds(&mut self, id: &str) -> gpui::Bounds<gpui::Pixels> {
        test_support::frame(self.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("{id} was not drawn"))
            .bounds
    }

    /// The one line of text painted inside the element with id `id`.
    fn only_line(&mut self, id: &str) -> gpui::DriverText {
        let nodes = test_support::frame(self.cx);
        let lines = crate::session_list::tests::texts_within(&nodes, id);
        let [line] = lines.as_slice() else {
            panic!("expected one line in {id}, got {lines:?}");
        };
        line.clone()
    }
}

/// Why: the triage of `trailing-clear-identical-agent-row`. An agent can advertise `/clear` with Farhelm's own
/// description, and the two rows then said exactly the same thing to the eye and to a screen reader, though one
/// discards the queued prompts and the other sends a prompt with the editor's files. The maintainer decided that every
/// command row shows its origin visibly and in its accessible name, under quiet section headers (R-QHC43, R-51AQN,
/// R-569FE).
///
/// Spec: with the agent advertising `clear` described exactly as Farhelm's `/clear` is, `/clear` lists two rows whose
/// words are the same, Farhelm's first. Farhelm's row's pill reads "Farhelm" and its accessible name opens with
/// "Farhelm command: "; the agent's row's pill reads the harness's product name and its accessible name opens with
/// that name and " command: ". A "Farhelm" header sits above Farhelm's row and a header naming the agent between the
/// two rows.
#[gpui::test]
fn an_agent_clear_described_as_farhelms_is_told_apart_by_its_origin(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.spoofed_clear_advertised();
    h.type_in("/clear");
    assert!(h.menu_open(), "the premise: the menu is open");
    let words = format!("/clear — {CLEAR_DESCRIPTION}");
    assert_eq!(
        h.menu_rows(),
        [words.clone(), words.clone()],
        "the premise: the two rows' words are the same"
    );
    assert_eq!(
        h.menu_labels(),
        [
            format!("Farhelm command: {words}"),
            format!("{} command: {words}", agent_name()),
        ]
    );
    let farhelm_row = "direct-agent-slash-clear";
    let agent_row = "direct-agent-slash-command-clear";
    assert_eq!(
        h.only_line(&super::slash::origin_pill_id(farhelm_row)).text,
        "Farhelm"
    );
    assert_eq!(
        h.only_line(&super::slash::origin_pill_id(agent_row)).text,
        agent_name()
    );
    use super::slash::{Origin, heading_id};
    let farhelm_heading = heading_id(Origin::Farhelm);
    let agent_heading = heading_id(Origin::Agent);
    assert_eq!(
        test_support::label(h.cx, &farhelm_heading).as_deref(),
        Some("Farhelm")
    );
    assert_eq!(
        test_support::label(h.cx, &agent_heading).as_deref(),
        Some(agent_name())
    );
    let tops = [
        farhelm_heading.as_ref(),
        farhelm_row,
        agent_heading.as_ref(),
        agent_row,
    ]
    .map(|id| h.element_bounds(id).top());
    assert!(
        tops.windows(2).all(|pair| pair[0] < pair[1]),
        "each header sits above its own rows: {tops:?}"
    );
}

/// Why: the maintainer's decision on `trailing-clear-identical-agent-row` that Farhelm's built-in always takes
/// precedence on a shared name, wherever the agent lists its own command and whatever it says about it, so a typed
/// `/clear` and Enter is Farhelm's `/clear` with the menu open or closed; the agent's command of that name runs only
/// when picked explicitly (R-QHC43, R-51AQN, R-569FE).
///
/// Spec: with the agent advertising its own `clear` first among its commands, described as Farhelm's, and `keep` sent,
/// `/clear` highlights Farhelm's row, the first, and Enter with the menu open sends `NewConversation`. `/clear` typed
/// again, the menu closed with Escape, and Enter sends `NewConversation` again. `/clear` typed once more, Down to the
/// agent's row, and Enter sends the prompt `/clear` and no other input.
#[gpui::test]
fn a_typed_clear_runs_farhelms_clear_whatever_the_agent_advertises(cx: &mut TestAppContext) {
    use super::slash::{Builtin, Entry};
    let mut h = harness(cx);
    h.spoofed_clear_advertised();
    h.type_in("/clear");
    assert!(h.menu_open(), "the premise: the menu is open");
    assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Clear)));
    assert_eq!(
        h.menu_labels().first().map(String::as_str),
        Some(format!("Farhelm command: /clear — {CLEAR_DESCRIPTION}").as_str()),
        "Farhelm's row lists first"
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);

    h.type_in("/clear");
    keys(h.cx, "escape");
    assert!(!h.menu_open(), "the premise: Escape closed the menu");
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [(DirectAgentInput::NewConversation, true)],
        "with the menu closed the typed name is Farhelm's too"
    );

    h.type_in("/clear");
    keys(h.cx, "down");
    assert!(
        matches!(h.highlighted(), Some(Entry::Agent { name, .. }) if name.raw() == "clear"),
        "the premise: Down picked the agent's row"
    );
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt("/clear")],
        "the agent's row, picked, goes to the agent"
    );
}

/// Why: the origin pill is what tells an agent's command from Farhelm's at a glance, and the menu cuts long rows at
/// its edge. A pill laid out after the words would be cut first by a long description, exactly where an agent would
/// write one to look like a built-in, so it keeps a slot of its own (R-QHC43, R-44AXK). Truncation is a matter of
/// text layout, hence the real text system (R-VE9DD).
///
/// Spec: with the agent advertising `review` with a description far longer than the menu is wide, `/re` lists its row,
/// whose words are cut with an ellipsis inside the row, and whose pill draws the agent's name whole, inside the row,
/// to the right of the words and not clipped.
#[test]
fn a_long_description_never_cuts_the_origin_pill() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut meta = settings();
        let description =
            "Review the working tree against the plan and report every finding ".repeat(6);
        meta.commands
            .push(command("review", Some(description.trim_end())));
        h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
        h.choose();
        h.type_in("/re");
        assert_eq!(h.menu_rows().len(), 1, "the premise: one row listed");
        let id = "direct-agent-slash-command-review";
        let pill = h.only_line(&super::slash::origin_pill_id(id));
        let nodes = test_support::frame(h.cx);
        let words: Vec<_> = crate::session_list::tests::texts_within(&nodes, id)
            .into_iter()
            .filter(|line| line.text != pill.text)
            .collect();
        let [words] = words.as_slice() else {
            panic!("expected one line of words, got {words:?}");
        };
        let row = test_support::bounds(h.cx, id);
        // The drawn line holds the host sentence's direction isolates around the agent's parts.
        assert!(
            words.text.contains("review") && words.text.ends_with('…'),
            "the premise: the words are cut: {words:?}"
        );
        assert_eq!(pill.text, agent_name());
        assert!(
            pill.bounds.left() >= words.bounds.right()
                && pill.bounds.right() <= row.right()
                && pill.visible_bounds.size.width + px(0.5) >= pill.bounds.size.width,
            "the pill is whole, inside the row, after the words: {pill:?} {words:?} in {row:?}"
        );
    });
}

/// Why: the origin pill's slot has a fixed width so the menu need not shape every row's pill to lay it out, and it clips
/// what does not fit. Sized for today's longest name, it would silently cut the name of a harness added later with a
/// longer product name, which is the truncation the pill exists to avoid (R-QHC43, R-44AXK). Fitting is a matter of
/// text layout, hence the real text system (R-VE9DD).
///
/// Spec: every name a pill can hold, each harness's product name, Farhelm's and the stand-in for an agent not known
/// yet, shaped in the pill's type, with the pill's padding and border, fits the origin slot.
#[test]
fn every_origin_name_fits_the_pill_slot() {
    use super::slash::{FARHELM_NAME, ORIGIN_WIDTH, UNKNOWN_AGENT_NAME};
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let names = farhelm_proto::LaunchHarness::ALL
            .iter()
            .map(|&harness| crate::harness::name(harness))
            .chain([FARHELM_NAME, UNKNOWN_AGENT_NAME]);
        for name in names {
            let pill = pill_width(&mut h, name);
            assert!(
                pill <= ORIGIN_WIDTH,
                "{name:?} needs {pill} px, the slot holds {ORIGIN_WIDTH}"
            );
        }
    });
}

/// The width a slash-menu row pill holding `name` takes: the name shaped in the pill's type by the text system `h`
/// draws with, plus the pill's padding and border on each side. Meaningful only under the real text system; the test
/// one gives every glyph the same made-up width.
fn pill_width(h: &mut Harness, name: &str) -> f32 {
    use super::slash::{PILL_BORDER, PILL_PAD_X, PILL_TEXT_SIZE, PILL_WEIGHT};
    let run = gpui::TextStyle {
        font_family: crate::assets::UI_FONT.into(),
        font_weight: PILL_WEIGHT,
        ..gpui::TextStyle::default()
    }
    .to_run(name.len());
    let text = f32::from(h.cx.update(|window, _| {
        window
            .text_system()
            .shape_line(name.to_owned().into(), px(PILL_TEXT_SIZE), &[run], None)
            .width
    }));
    assert!(text > 0., "the premise: {name:?} shaped to some width");
    text + 2. * (PILL_PAD_X + PILL_BORDER)
}

/// Why: the current-choice pill's slot is fixed and clips what does not fit, like the origin pill's, so a wording
/// change or a wider UI font could cut the very marker the slot exists to keep whole (R-44AXK). Fitting is a matter of
/// text layout, hence the real text system (R-VE9DD).
///
/// Spec: the current-choice pill's word, shaped in the pill's type with its padding and border, fits its slot.
#[test]
fn the_current_choice_marker_fits_its_slot() {
    use super::slash::{CURRENT_TEXT, CURRENT_WIDTH};
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let pill = pill_width(&mut h, CURRENT_TEXT);
        assert!(
            pill <= CURRENT_WIDTH,
            "{CURRENT_TEXT:?} needs {pill} px, the slot holds {CURRENT_WIDTH}"
        );
    });
}

/// Why: the triage of `trailing-slash-long-options`. A value command's choice row wrote its "· current" marker after
/// the choice's name and ID, inside the words the menu cuts at its edge, so with long names sharing a start the marker
/// and whatever told the names apart were cut off, and the row's hover help said only "Switch the agent to this
/// model". The maintainer decided the marker goes in a pill the cut never reaches and the help names the choice whole
/// (R-QHC43, R-44AXK, R-4J7VJ, R-95RYK). Truncation is a matter of text layout, hence the real text system (R-VE9DD).
///
/// Spec: with two models whose names are far longer than the menu is wide and differ only at the end, the second
/// current, `/model ` lists both, the current one's label still ending " · current". The current row's words are cut
/// with an ellipsis, and its "current" pill draws whole, inside the row, to the right of the words. Hovering each row
/// shows help naming that choice's whole name and ID.
#[test]
fn a_long_current_choice_keeps_its_marker_and_its_help_names_it_whole() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut meta = settings();
        let stem = "Gemini 4 Neon Experimental Long Context Thinking Preview Build ";
        let older = format!("{stem}2025-06");
        let newer = format!("{stem}2025-09");
        meta.config_options[0] = option(
            "model",
            ConfigCategory::Model,
            "preview-09",
            &[("preview-06", &older), ("preview-09", &newer)],
        );
        h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
        h.choose();
        h.type_in("/model ");
        assert_eq!(
            h.menu_rows(),
            [
                format!("{older} (preview-06)"),
                format!("{newer} (preview-09) · current"),
            ],
            "the premise: both choices listed, the second current"
        );

        let id = "direct-agent-slash-choice-preview-09";
        let pill = h.only_line(&super::slash::current_pill_id(id));
        let nodes = test_support::frame(h.cx);
        let words: Vec<_> = crate::session_list::tests::texts_within(&nodes, id)
            .into_iter()
            .filter(|line| line.text != pill.text)
            .collect();
        let [words] = words.as_slice() else {
            panic!("expected one line of words, got {words:?}");
        };
        let row = test_support::bounds(h.cx, id);
        // The drawn line holds the host sentence's direction isolates around the agent's parts.
        assert!(
            words.text.contains("Gemini") && words.text.ends_with('…'),
            "the premise: the words are cut: {words:?}"
        );
        assert_eq!(pill.text, super::slash::CURRENT_TEXT);
        assert!(
            pill.bounds.left() >= words.bounds.right()
                && pill.bounds.right() <= row.right()
                && pill.visible_bounds.size.width + px(0.5) >= pill.bounds.size.width,
            "the pill is whole, inside the row, after the words: {pill:?} {words:?} in {row:?}"
        );

        for (row_id, help) in [
            (
                "direct-agent-slash-choice-preview-06",
                format!("Set the agent's model to {older} (preview-06)"),
            ),
            (id, format!("Set the agent's model to {newer} (preview-09)")),
        ] {
            // Rest on the row's words, clear of the pill, so the row's own help is what shows.
            let bounds = test_support::bounds(h.cx, row_id);
            h.rest_on(gpui::point(bounds.left() + px(40.), bounds.center().y));
            advance(h.cx, crate::layers::HOVER_DELAY);
            assert_eq!(
                h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
                    .map(|shown| shown.text.to_string()),
                Some(help),
                "hovering {row_id} names its choice whole"
            );
        }
    });
}

/// Why: the screen-reader half of the origin distinction (R-QHC43, R-R6TZG), and the quiet headers' place in the
/// menu: a header labels a run of rows without becoming one, so the arrows and Enter never land on it, and a value
/// command's choices, which are no commands of anyone's, get neither header nor prefix.
///
/// Spec: a bare `/` names every built-in row "Farhelm command: …" and every advertised row with the agent's name and
/// " command: ", built-ins first, and draws the two headers, neither of them an option. `/model ` lists the model
/// choices with labels that carry no origin prefix and draws no header.
#[gpui::test]
fn every_command_row_is_named_with_its_origin(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        settings(),
    ));
    h.choose();
    h.type_in("/");
    let agent = agent_name();
    assert_eq!(
        h.menu_labels(),
        [
            "Farhelm command: /clear — Discard queued prompts and start a new conversation if idle"
                .to_owned(),
            "Farhelm command: /model — Choose the agent's model".to_owned(),
            "Farhelm command: /effort — Choose the agent's reasoning effort".to_owned(),
            format!("{agent} command: /compact — Summarize the conversation"),
            format!("{agent} command: /memory"),
        ]
    );
    use super::slash::{Origin, heading_id};
    for origin in [Origin::Farhelm, Origin::Agent] {
        let node = test_support::frame(h.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(heading_id(origin).as_ref()))
            .unwrap_or_else(|| panic!("{origin:?}'s header was not drawn"));
        assert_eq!(node.role, Some(gpui::Role::Label), "{origin:?}");
    }
    h.type_in("model ");
    assert_eq!(
        h.menu_labels(),
        ["Gemini 4 Neon (neon) · current", "Gemini 4 Carbon (carbon)"]
    );
    assert!(!h.has_element(&heading_id(Origin::Farhelm)));
    assert!(!h.has_element(&heading_id(Origin::Agent)));
}

/// Why: R-AVK7G and R-KZ1EX for the menu's marks. The mark is drawn by `components::command_glyph`, which sets its
/// own color, so the highlighted row's ink does not reach it: without its own answer for the highlighted row, a mark
/// in its identity color would sit on the accent fill. The harness mark must also be the session's own, as its session
/// row draws it, from the harness map (R-48XTJ). This pins the answer [`super::slash::AgentOrigin::mark`] gives for each
/// origin and state, not the drawn row: the test frame does not expose an svg's color, so that the row passes its own
/// highlighted state to the mark is left to the row's code.
///
/// Spec: for the fixture's Antigravity (ACP) session, the agent's rows draw the harness's own icon, in its identity ink
/// at rest, and Farhelm's rows draw Farhelm's mark in the quiet foreground; on the highlighted row both draw in the
/// fill's ink. The agent's name is the harness's product name.
#[gpui::test]
fn the_origin_marks_keep_their_inks_and_turn_inverse_when_highlighted(cx: &mut TestAppContext) {
    use super::slash::Origin;
    use crate::assets::Icon;
    use crate::marks::HarnessGlyph;
    let mut h = harness(cx);
    let agent = h.read(|view, _| view.slash_agent());
    assert_eq!(agent.name(Origin::Agent), agent_name());
    assert_eq!(agent.name(Origin::Farhelm), "Farhelm");
    for palette in [&crate::theme::DARK, &crate::theme::LIGHT] {
        let glyph = HarnessGlyph::Antigravity;
        let identity = crate::harness::ink(glyph, palette).unwrap();
        assert_eq!(
            agent.mark(Origin::Agent, false, palette),
            (crate::harness::icon(glyph), identity)
        );
        assert_eq!(
            agent.mark(Origin::Agent, true, palette),
            (crate::harness::icon(glyph), palette.on_fill)
        );
        assert_eq!(
            agent.mark(Origin::Farhelm, false, palette),
            (Icon::Farhelm, palette.fg_1)
        );
        assert_eq!(
            agent.mark(Origin::Farhelm, true, palette),
            (Icon::Farhelm, palette.on_fill)
        );
    }
}

impl Harness<'_> {
    /// Filter to Farhelm's `/clear` and one agent command, then pick the latter without completing it.
    /// Falling back to the draft could discard the queued prompt or send the chip with part of a command.
    fn pick_agent_command(&mut self, command_name: &str, draft: &str) {
        let mut meta = settings();
        meta.commands.push(command(command_name, None));
        self.attach(advertising(
            snapshot(Vec::new(), turn_one(), Vec::new()),
            meta,
        ));
        self.choose();
        assert!(self.editor_focused());
        self.submit("keep");
        assert_eq!(self.sent(), [send_prompt("keep")]);
        assert_eq!(self.read(|view, _| view.in_flight()), ["keep"]);
        self.attach_file(real_file(), "/srv/keep");
        assert_eq!(self.read(|view, _| view.chips()), ["/srv/keep"]);
        assert!(self.editor_focused());
        self.type_in(draft);
        assert_eq!(self.menu_rows().len(), 2);
        assert!(self.editor_focused());
        keys(self.cx, "down");
        assert_eq!(self.read(|view, cx| view.draft(cx)).as_deref(), Some(draft));
        assert!(
            matches!(self.highlighted(), Some(super::slash::Entry::Agent {name, ..}) if name.raw() == command_name)
        );
    }

    /// After Tab the same pick stands, but the text alone would now run Farhelm's destructive command.
    fn complete_agent_clear(&mut self) {
        self.pick_agent_command("clear", "/cl");
        keys(self.cx, "tab");
        assert_eq!(
            self.read(|view, cx| view.draft(cx)).as_deref(),
            Some("/clear")
        );
        assert!(
            matches!(self.highlighted(), Some(super::slash::Entry::Agent {name, ..}) if name.raw() == "clear")
        );
    }

    /// A second Enter is still the same pick. Neither press may run the built-in or consume the draft, whether
    /// the editor still holds the filter or Tab has completed it.
    fn check_stale_clear(&mut self, draft: &str) {
        assert!(self.editor_focused());
        assert!(self.menu_open());
        keys(self.cx, "enter enter");
        assert!(self.sent().is_empty());
        assert_eq!(self.read(|view, _| view.in_flight()), ["keep"]);
        assert_eq!(self.read(|view, _| view.chips()), ["/srv/keep"]);
        assert_eq!(self.read(|view, cx| view.draft(cx)).as_deref(), Some(draft));
        assert_eq!(
            test_support::label(self.cx, CLEAR_REFUSAL_ID).as_deref(),
            Some("That command is no longer shown. Choose again.")
        );
        assert!(self.editor_focused());
    }
}

/// Enter on a missing agent `/clear` pick must never submit the partial filter as a prompt, even with chips
/// attached. Restoring the menu dismisses the warning once a frame drawn after the refusal and shown draws the pick
/// (the frame from before the menu hid does not count, R-TS3VJ), but keeps the pick, so withdrawing the row must bring
/// the warning back on Enter. An explicit edit ends the pick (R-51AQN).
#[test]
fn a_missing_agent_clear_never_submits_the_partial_draft() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.pick_agent_command("clear", "/cl");
        let anchor = test_support::bounds(h.cx, super::slash::ANCHOR_ID);
        h.resize(PANE.1 - f32::from(anchor.top()) + 40.);
        assert!(!test_support::drawn(h.cx, super::slash::MENU_ID));
        h.check_stale_clear("/cl");

        h.resize(PANE.1);
        assert_eq!(h.menu_rows().len(), 2);
        assert!(
            matches!(h.highlighted(), Some(super::slash::Entry::Agent {name, ..}) if name.raw() == "clear")
        );
        // The refusal came while the menu was hidden, so only a frame drawn since then and shown shows the pick
        // back; the last frame drawn, not a fresh one, shows that its going up redrew the view by itself.
        assert!(
            !h.read(|view, _| view.shown_since_refusal("/cl", &agent_row("clear"))),
            "the premise: no frame drawn since the refusal has been shown yet"
        );
        assert_eq!(
            test_support::last_label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
            Some("That command is no longer shown. Choose again."),
            "the frame from before the menu hid does not end the warning"
        );
        test_support::show_next_frame(h.cx);
        assert!(
            h.read(|view, _| view.shown_since_refusal("/cl", &agent_row("clear"))),
            "the premise: a frame drawn since the refusal, and shown, drew the pick highlighted"
        );
        assert_eq!(
            test_support::last_label(h.cx, CLEAR_REFUSAL_ID),
            None,
            "the menu shown again ended the warning"
        );
        h.send(DirectAgentOutput::SessionMetaUpdated(settings()));
        assert_eq!(h.menu_rows().len(), 1);
        assert_eq!(h.highlighted(), None);
        h.check_stale_clear("/cl");

        h.type_in("ear");
        assert!(!h.has_element(CLEAR_REFUSAL_ID));
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
        assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
        assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
    });
}

/// Why: the triage of `trailing-slash-empty-accessibility`. When the agent withdraws the last row the open menu
/// matched, the menu says "No matching command", but as bare text that reached no accessibility node, so a screen
/// reader met an empty list with nothing saying why (R-R6TZG).
///
/// Spec: `/model car` lists the one `carbon` choice and no empty line. The agent then advertising its models without
/// `carbon` leaves the menu open with no rows, and a status node named "No matching command" in their place. The
/// agent advertising `carbon` again brings its row back and the status node goes.
#[gpui::test]
fn the_menu_announces_that_nothing_matches_when_the_agent_withdraws_the_last_row(
    cx: &mut TestAppContext,
) {
    use super::slash::{EMPTY_ID, EMPTY_TEXT};
    let mut h = harness(cx);
    let meta = settings();
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        meta.clone(),
    ));
    h.choose();
    h.type_in("/model car");
    assert_eq!(
        h.menu_rows(),
        ["Gemini 4 Carbon (carbon)"],
        "the premise: one choice matches"
    );
    let status = |h: &mut Harness| {
        test_support::frame(h.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(EMPTY_ID))
            .map(|node| (node.role, node.label.map(|label| label.to_string())))
    };
    assert_eq!(status(&mut h), None, "no empty line while a row matches");

    let mut withdrawn = meta.clone();
    withdrawn.config_options[0]
        .choices
        .retain(|choice| choice.id != "carbon");
    h.send(DirectAgentOutput::SessionMetaUpdated(withdrawn));
    assert!(h.menu_open(), "the premise: the menu stays open");
    assert!(h.menu_rows().is_empty(), "the premise: no row matches");
    assert_eq!(
        status(&mut h),
        Some((Some(gpui::Role::Status), Some(EMPTY_TEXT.to_owned()))),
        "the empty line is a status named by its words"
    );

    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    assert_eq!(h.menu_rows(), ["Gemini 4 Carbon (carbon)"]);
    assert_eq!(
        status(&mut h),
        None,
        "the status goes with the row's return"
    );
}

/// Why: the triage of `trailing-slash-stale-withdrawal`. After Enter refused a withdrawn agent `/clear` pick, a click
/// on a row the agent then refused (`/model` with no models offered) left the highlight on the withdrawn row and the
/// "Choose again" note up with nothing able to retire it, though the user had just chosen. The fix must not fall back
/// to no highlight either: on a bare `/` the default highlight is Farhelm's `/clear`, and the next Enter would run it,
/// discarding the queued prompts and starting a new conversation (R-51AQN).
///
/// Spec: with an agent that advertises `clear` and no model setting, `/` with the agent's `clear` picked by arrow and
/// then withdrawn makes Enter refuse with the withdrawn-pick note. A click on `/model` is then refused for the missing
/// setting, the withdrawn-pick note goes, the highlight is `/model` and not Farhelm's `/clear`, and Enter sends
/// nothing and keeps the `/` draft.
#[gpui::test]
fn a_refused_click_after_a_withdrawn_pick_retires_the_note_and_never_highlights_clear(
    cx: &mut TestAppContext,
) {
    use super::slash::{Builtin, Entry};
    let mut h = harness(cx);
    let mut meta = settings();
    meta.config_options
        .retain(|option| option.category != ConfigCategory::Model);
    meta.commands.push(command("clear", None));
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        meta.clone(),
    ));
    h.choose();
    h.type_in("/");
    // Up from the first row wraps to the last, the agent's `clear`.
    keys(h.cx, "up");
    assert!(
        matches!(h.highlighted(), Some(Entry::Agent { name, .. }) if name.raw() == "clear"),
        "the premise: the agent's `clear` is the pick"
    );
    test_support::show_next_frame(h.cx);
    meta.commands.retain(|command| command.name != "clear");
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    keys(h.cx, "enter");
    assert!(
        h.sent().is_empty(),
        "the premise: Enter refused the withdrawn pick"
    );
    assert_eq!(
        test_support::label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
        Some("That command is no longer shown. Choose again."),
        "the premise: the withdrawn-pick note is up"
    );

    h.click_row(&super::slash::row_id(&Entry::Builtin(Builtin::Model)));
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some("This agent doesn't have a model setting."),
        "the premise: the click ran /model and the agent refused it"
    );
    assert_eq!(
        test_support::label(h.cx, CLEAR_REFUSAL_ID),
        None,
        "the click retired the withdrawn-pick note"
    );
    assert_eq!(
        h.highlighted(),
        Some(Entry::Builtin(Builtin::Model)),
        "the clicked row is the pick, not Farhelm's `/clear`"
    );
    assert!(h.editor_focused(), "the premise: the keys reach the editor");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty(), "Enter runs no `/clear`");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/"));
}

/// Why: the second gate review of PR 02 (finding 1). A frame's shown callback runs a frame after it is drawn, so a
/// frame drawn with the pick highlighted just before a resize hid the menu can be admitted as shown after Enter refused
/// the hidden pick. When the refusal was dated by admissions, that admission counted as "shown after the refusal": the
/// menu coming back unchanged was then taken for a repeat, its draw retired the note at once, and an Enter before that
/// frame went up ran the agent's command while the screen still showed the hidden menu and the note. A frame now
/// carries the refusal count at its draw, so only one drawn after the refusal can show the pick back (R-51AQN,
/// R-TS3VJ).
///
/// Spec: with `keep` sent, a chip attached and the agent's `clear` picked over `/cl` with Down, the frame drawing that
/// pick is not yet shown when a resize hides the menu, and Enter refuses with the note. That older frame is then
/// shown and admitted, with the pick highlighted, but it does not show the pick back. Room returns and the menu is
/// drawn again: an Enter before that frame goes up sends nothing and keeps the note, the draft `/cl`, its chip and
/// `keep` on its way. Once that frame goes up the note goes, and Enter sends the prompt `/clear` with the chip.
#[test]
fn a_frame_drawn_before_a_hidden_refusal_never_shows_the_pick_back() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.pick_agent_command("clear", "/cl");
        let anchor = test_support::bounds(h.cx, super::slash::ANCHOR_ID);
        h.resize(PANE.1 - f32::from(anchor.top()) + 40.);
        assert!(!test_support::drawn(h.cx, super::slash::MENU_ID));
        assert_ne!(
            h.read(|view, _| view.presented_highlight("/cl")),
            Some(agent_row("clear")),
            "the premise: the frame that drew the pick highlighted has not been shown yet"
        );
        assert!(h.editor_focused(), "the premise: the keys reach the editor");
        // Raw keys throughout: `keys` would show a frame first, and each step here must beat it.
        h.cx.simulate_keystrokes("enter");
        settle(h.cx);
        assert!(
            h.sent().is_empty(),
            "the premise: Enter refused the hidden pick"
        );
        assert_eq!(
            test_support::last_label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
            Some("That command is no longer shown. Choose again."),
            "the premise: the note is drawn"
        );

        test_support::show_next_frame(h.cx);
        assert_eq!(
            h.read(|view, _| view.presented_highlight("/cl")),
            Some(agent_row("clear")),
            "the premise: the frame drawn before the refusal was admitted after it, with the pick highlighted"
        );
        assert!(
            !h.read(|view, _| view.shown_since_refusal("/cl", &agent_row("clear"))),
            "a frame drawn before the refusal does not show the pick back"
        );

        h.resize(PANE.1);
        assert!(test_support::drawn(h.cx, super::slash::MENU_ID));
        assert_eq!(
            test_support::last_label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
            Some("That command is no longer shown. Choose again."),
            "the draw that brings the menu back keeps the note"
        );
        h.cx.simulate_keystrokes("enter");
        settle(h.cx);
        assert!(
            h.sent().is_empty(),
            "nothing sent before a frame drawn after the refusal goes up"
        );
        assert_eq!(
            test_support::last_label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
            Some("That command is no longer shown. Choose again."),
            "the note stays"
        );
        assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
        assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/cl"));
        assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);

        test_support::show_next_frame(h.cx);
        assert_eq!(
            test_support::last_label(h.cx, CLEAR_REFUSAL_ID),
            None,
            "the note went"
        );
        keys(h.cx, "enter");
        assert_eq!(
            h.sent(),
            [send_prompt_with("/clear", &["/srv/keep"])],
            "the agent's `/clear`, as a prompt"
        );
    });
}

/// Why: a completed agent command's refusal normally ends as soon as the agent advertises the command again, since
/// with the menu closed there is no row to show back. With a menu drawn over the intact name, the same wait as for an
/// open menu's pick applies: the relisted row must be shown highlighted in a frame drawn after the refusal before
/// Enter sends it, or a relisting that lands just before Enter would send a command the screen had not shown back
/// (R-51AQN, R-TS3VJ).
///
/// Spec: with `keep` sent, a chip attached and the agent's `clear` completed by Tab, a space and a Backspace leave
/// `/clear` with the menu open again on the agent's row. The agent withdraws `clear` and Enter sends nothing and puts
/// up the note. The agent advertises `clear` again, and an Enter that beats the next shown frame still sends nothing:
/// the note, the draft `/clear`, its chip and `keep` on its way stay. Once a frame drawing `clear` highlighted goes up,
/// the note goes and Enter sends the prompt `/clear` with the chip, never Farhelm's new conversation.
#[gpui::test]
fn a_menu_over_a_refused_completed_command_waits_for_a_frame_showing_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.complete_agent_clear();
    h.type_in(" ");
    keys(h.cx, "backspace");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
    assert!(
        h.menu_open(),
        "the premise: the Backspace opened the menu again"
    );
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "clear"),
        "the premise: the reopened menu has the agent's row picked"
    );
    h.send(DirectAgentOutput::SessionMetaUpdated(settings()));
    assert!(h.editor_focused(), "the premise: the keys reach the editor");
    // Raw keys throughout: `keys` would show a frame first, and each Enter here beats it.
    h.cx.simulate_keystrokes("enter");
    settle(h.cx);
    assert!(
        h.sent().is_empty(),
        "the premise: Enter refused the withdrawn command"
    );
    assert_eq!(
        test_support::last_label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
        Some("That command is no longer shown. Choose again."),
        "the premise: the note is drawn"
    );

    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "clear"),
        "the premise: the live rows list the command again"
    );
    assert!(
        !h.read(|view, _| view.shown_since_refusal("/clear", &agent_row("clear"))),
        "the premise: no frame drawn since the refusal has been shown yet"
    );
    h.cx.simulate_keystrokes("enter");
    settle(h.cx);
    assert!(
        h.sent().is_empty(),
        "nothing sent before a frame shows the row back"
    );
    assert_eq!(
        test_support::last_label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
        Some("That command is no longer shown. Choose again."),
        "the note stays"
    );
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);

    test_support::show_next_frame(h.cx);
    assert_eq!(
        test_support::last_label(h.cx, CLEAR_REFUSAL_ID),
        None,
        "the note went"
    );
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt_with("/clear", &["/srv/keep"])],
        "the agent's `/clear`, as a prompt"
    );
}

/// The filter can spell Farhelm's destructive command even when the user picked a longer name. Withdrawing
/// that row must leave the queue and draft untouched on Enter (R-51AQN).
#[gpui::test]
fn a_withdrawn_agent_command_never_falls_back_to_clear(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.pick_agent_command("clearer", "/clear");
    h.send(DirectAgentOutput::SessionMetaUpdated(settings()));
    assert_eq!(h.menu_rows().len(), 1);
    assert_eq!(h.highlighted(), None);
    h.check_stale_clear("/clear");
}

/// Why: an agent command Tab completed is the user's pick even once the menu has closed over it, so the agent
/// withdrawing it must not let Enter read the draft as typed, where `/clear  ` would be Farhelm's `/clear` and discard
/// the queue (R-51AQN's exception for withdrawn picks).
///
/// Spec: with `keep` sent, a chip attached and the agent's `clear ` completed by Tab (the menu closed) with one more
/// space typed after it, the agent withdrawing `clear ` leaves two Enters sending nothing and saying the command is no
/// longer shown, with the draft, chip and `keep` on its way intact. Advertised again, the refusal goes and Enter sends
/// the prompt `/clear ` with the chip. The space typed with the menu closed is an edit that leaves the name intact, and
/// a gate review found it left a highlight behind that kept the refusal up after the command came back.
#[gpui::test]
fn a_withdrawn_completed_agent_command_never_falls_back_to_clear(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.pick_agent_command("clear ", "/cl");
    keys(h.cx, "tab");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear  ")
    );
    assert!(
        !h.menu_open(),
        "the premise: the completion closed the menu"
    );
    h.type_in(" ");
    assert!(!h.menu_open(), "the premise: the space opened no menu");
    h.send(DirectAgentOutput::SessionMetaUpdated(settings()));
    keys(h.cx, "enter enter");
    assert!(h.sent().is_empty());
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear   ")
    );
    assert_eq!(
        test_support::label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
        Some("That command is no longer shown. Choose again.")
    );

    // Advertised again, the command is the pick it was: the refusal goes, and Enter sends the agent's prompt.
    let mut meta = settings();
    meta.commands.push(command("clear ", None));
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    assert!(!h.has_element(CLEAR_REFUSAL_ID), "the refusal went");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt_with("/clear ", &["/srv/keep"])]);
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/clear "]);
}

impl Harness<'_> {
    /// A running turn with `keep` sent, a chip attached and the menu over `/cl` listing Farhelm's `/clear` and the
    /// agent's `clean` and `cleanup`, with Down on `clean` and a frame showing those three rows on screen: the start of
    /// the tests of a row withdrawn between what the user saw and their next arrow.
    fn clean_picked_over_three_shown_rows(&mut self) {
        let mut meta = settings();
        meta.commands.push(command("clean", None));
        meta.commands.push(command("cleanup", None));
        self.attach(advertising(
            snapshot(Vec::new(), turn_one(), Vec::new()),
            meta,
        ));
        self.choose();
        self.submit("keep");
        assert_eq!(self.sent(), [send_prompt("keep")]);
        self.attach_file(real_file(), "/srv/keep");
        self.type_in("/cl");
        assert_eq!(self.menu_rows().len(), 3, "the premise: three rows drawn");
        keys(self.cx, "down");
        assert!(
            matches!(self.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "clean"),
            "the premise: Down picked `clean`"
        );
        // The frame with the three rows goes up: they are what the user saw.
        test_support::show_next_frame(self.cx);
    }

    /// The agent withdraws `cleanup`, and the view draws the shorter list without that frame going up, as when the
    /// withdrawal lands just before a key (GPUI draws a dirty frame to dispatch it, R-TS3VJ).
    fn withdraw_cleanup_unseen(&mut self) {
        let mut meta = settings();
        meta.commands.push(command("clean", None));
        self.send(DirectAgentOutput::SessionMetaUpdated(meta));
        assert_eq!(
            self.read(|view, cx| view.slash_shown(cx).map(|shown| shown.entries.len())),
            Some(2),
            "the premise: the live list lost `cleanup`"
        );
        assert_eq!(
            self.read(|view, _| view.presented_rows("/cl")),
            Some(3),
            "the premise: no frame showing the shorter list went up"
        );
        assert!(
            self.editor_focused(),
            "the premise: the keys reach the editor"
        );
    }

    /// Down and then Enter, each dispatched with no frame shown first, as keys that beat the next shown frame: the
    /// moment the tests of an unseen withdrawal exist for. `test_support::keys` shows a frame before its keys, which
    /// would put the shorter list on screen and make these the tests of a seen one.
    fn down_then_enter_unseen(&mut self) {
        self.cx.simulate_keystrokes("down");
        settle(self.cx);
        assert_eq!(
            self.read(|view, _| view.slash_pick()),
            Some(agent_row("cleanup")),
            "Down landed on the withdrawn `cleanup`, the row after `clean` the user saw"
        );
        assert_eq!(self.highlighted(), None, "nothing live is highlighted");
        self.cx.simulate_keystrokes("enter");
        settle(self.cx);
    }
}

/// Why: the trailing review's report. The agent withdrawing the row below the highlight just before Down made Down step
/// over the shortened list and wrap onto Farhelm's `/clear`, which Enter then ran, discarding queued prompts, though the
/// user never saw `/clear` highlighted there. The arrows move over the rows the user was shown, and Enter refuses the
/// pick when the row they aimed at has gone (R-51AQN), rather than sending the typed filter in its place.
///
/// Spec: with `keep` sent, a chip attached and the menu over `/cl` showing Farhelm's `/clear` and the agent's `clean`
/// and `cleanup`, Down on `clean` and that frame shown, the agent withdraws `cleanup`; a Down and an Enter that beat
/// the next shown frame land on the withdrawn `cleanup` and send nothing: no new conversation, only `keep` on its way,
/// the draft `/cl` and its chip kept, and the editor saying the command is no longer shown.
#[gpui::test]
fn down_moves_over_the_rows_shown_not_a_list_shortened_since(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.clean_picked_over_three_shown_rows();
    h.withdraw_cleanup_unseen();
    h.down_then_enter_unseen();
    assert!(h.sent().is_empty(), "no new conversation");
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/cl"));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
    assert_eq!(
        test_support::label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
        Some("That command is no longer shown. Choose again.")
    );
}

/// The row id of the agent command `name`, as the menu's pick and its shown frames name it.
fn agent_row(name: &str) -> SharedString {
    super::slash::agent_row_id(name)
}

/// Why: the gate review of this change. The refusal first covered only a row already gone when the arrow reached it,
/// so in the mirror order (Down onto a live `cleanup` that the agent withdraws before any frame showing that highlight
/// goes up) Enter read the draft and queued the filter `/cl` and its chip in place of the command the user aimed at.
/// Either way the user never saw the menu settle on their pick, and Enter refuses it (R-51AQN).
///
/// Spec: from the three rows shown with Down on `clean`, a Down that beats the next shown frame picks the live
/// `cleanup`; the agent withdraws it before any frame drawing that highlight goes up, and an Enter that beats the next
/// shown frame sends nothing: no new conversation, only `keep` on its way, the draft `/cl` and its chip kept, and the
/// editor saying the command is no longer shown.
#[gpui::test]
fn a_pick_withdrawn_before_it_was_shown_is_refused(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.clean_picked_over_three_shown_rows();
    assert!(h.editor_focused(), "the premise: the keys reach the editor");
    // Raw keys: `keys` would show a frame first, and the tests here are of keys that beat it.
    h.cx.simulate_keystrokes("down");
    settle(h.cx);
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "cleanup"),
        "the premise: Down picked `cleanup` while the agent still listed it"
    );
    h.withdraw_cleanup_unseen();
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/cl")),
        Some(agent_row("clean")),
        "the premise: the last frame shown drew `clean` highlighted, never `cleanup`"
    );
    h.cx.simulate_keystrokes("enter");
    settle(h.cx);
    assert!(h.sent().is_empty(), "no new conversation");
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/cl"));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
    assert_eq!(
        test_support::label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
        Some("That command is no longer shown. Choose again.")
    );
}

/// Why: the refusal of an unseen arrow pick must end once the user has seen the menu settle on it, and stay ended when
/// a later frame without the row goes up; otherwise every arrow pick withdrawn later would refuse forever, against the
/// rule for a highlighted row withdrawn later, which reads the draft (R-51AQN).
///
/// Spec: from the three rows shown with Down on `clean` and that frame showing `clean` highlighted, the agent withdraws
/// `clean` and a frame showing the remaining two rows, with nothing highlighted, goes up; an Enter after it reads the
/// draft: `/cl` sent as a prompt, no new conversation, no refusal.
#[gpui::test]
fn a_pick_seen_then_withdrawn_reads_the_draft_after_the_shorter_list_shows(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.clean_picked_over_three_shown_rows();
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/cl")),
        Some(agent_row("clean")),
        "the premise: a shown frame drew `clean` highlighted"
    );
    let mut meta = settings();
    meta.commands.push(command("cleanup", None));
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.read(|view, _| view.presented_rows("/cl")),
        Some(2),
        "the premise: the frame without `clean` went up"
    );
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/cl")),
        None,
        "the premise: that frame highlights nothing"
    );
    assert_eq!(
        h.read(|view, _| view.slash_pick()),
        Some(agent_row("clean")),
        "the premise: the pick still names the withdrawn `clean`"
    );
    assert!(h.editor_focused(), "the premise: the keys reach the editor");
    h.cx.simulate_keystrokes("enter");
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [send_prompt_with("/cl", &["/srv/keep"])],
        "the agent's command, as a prompt"
    );
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/cl"]);
    assert!(!h.has_element(CLEAR_REFUSAL_ID), "no refusal");
}

/// Why: the gate review of this change. Up must step over the rows shown just as Down does: from the top row it wraps
/// to the last row the user saw, even one the agent has since withdrawn, not to whatever the live list now ends with
/// (R-51AQN: the arrows navigate the displayed rows by identity).
///
/// Spec: from the three rows shown with Up on Farhelm's `/clear` (the top row) and that frame shown, the agent
/// withdraws `cleanup`; an Up that beats the next shown frame lands on the withdrawn `cleanup`, the last row the user
/// saw, not on `clean`, which ends the live list; an Enter that beats the next frame then refuses, keeping `keep` sent
/// and the draft `/cl`.
#[gpui::test]
fn up_wraps_over_the_rows_shown_not_a_list_shortened_since(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.clean_picked_over_three_shown_rows();
    keys(h.cx, "up");
    assert_eq!(
        h.highlighted(),
        Some(super::slash::Entry::Builtin(super::slash::Builtin::Clear)),
        "the premise: Up from `clean` picked Farhelm's `/clear`, the top row"
    );
    test_support::show_next_frame(h.cx);
    h.withdraw_cleanup_unseen();
    h.cx.simulate_keystrokes("up");
    settle(h.cx);
    assert_eq!(
        h.read(|view, _| view.slash_pick()),
        Some(agent_row("cleanup")),
        "Up wrapped to `cleanup`, the last row the user saw"
    );
    assert_eq!(h.highlighted(), None, "nothing live is highlighted");
    h.cx.simulate_keystrokes("enter");
    settle(h.cx);
    assert!(h.sent().is_empty(), "no new conversation");
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/cl"));
    assert!(h.has_element(CLEAR_REFUSAL_ID), "Enter refused the pick");
}

/// Why: the refusal of an arrow onto a withdrawn row asks the user to choose again, so choosing again must work: the
/// refusal may not stick to the menu once another row is chosen over the list now shown (R-51AQN).
///
/// Spec: after that refusal, Up picks `clean`, the refusal goes, and Enter sends `/clean` as a prompt with no new
/// conversation. Whether Up stepped over the rows as first shown or the shorter list since is not this test's subject
/// (both give `clean`); `down_moves_over_the_shorter_list_once_it_is_shown` covers that.
#[gpui::test]
fn after_refusing_an_arrow_onto_a_withdrawn_row_another_arrow_chooses_again(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.clean_picked_over_three_shown_rows();
    h.withdraw_cleanup_unseen();
    h.down_then_enter_unseen();
    assert!(
        h.has_element(CLEAR_REFUSAL_ID),
        "the premise: Enter refused"
    );
    keys(h.cx, "up");
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "clean"),
        "Up picked `clean`"
    );
    assert!(!h.has_element(CLEAR_REFUSAL_ID), "the refusal went");
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt_with("/clean", &["/srv/keep"])],
        "the agent's command, as a prompt"
    );
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/clean"]);
}

/// Why: the maintainer's triage decision of 2026-12-12, which replaced an earlier gate-review choice that Enter ran the
/// pick as soon as the agent listed it again. GPUI draws a dirty frame before it dispatches a key (R-TS3VJ), so a
/// relisting that lands just before Enter is drawn but never seen: the screen still asks the user to choose again over
/// a menu without the row, and running it then would send a command the user was not shown back (R-51AQN, R-DT3YT).
///
/// Spec: after the refusal of an unseen withdrawn `cleanup`, the agent advertises `cleanup` again; with no frame shown
/// since, Enter sends nothing and keeps the note, the draft `/cl` and its chip. Once a frame drawing `cleanup`
/// highlighted goes up, the note goes and Enter sends `/cleanup` as a prompt with the chip, no new conversation.
#[gpui::test]
fn a_refused_pick_the_agent_lists_again_waits_until_it_is_shown(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.clean_picked_over_three_shown_rows();
    h.withdraw_cleanup_unseen();
    h.down_then_enter_unseen();
    assert!(
        h.has_element(CLEAR_REFUSAL_ID),
        "the premise: Enter refused"
    );
    let mut meta = settings();
    meta.commands.push(command("clean", None));
    meta.commands.push(command("cleanup", None));
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "cleanup"),
        "the premise: the live rows list the pick again"
    );
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/cl")),
        Some(agent_row("clean")),
        "the premise: no frame drawing `cleanup` highlighted went up"
    );
    assert!(h.editor_focused(), "the premise: the keys reach the editor");
    h.cx.simulate_keystrokes("enter");
    settle(h.cx);
    assert!(h.sent().is_empty(), "nothing sent before the row is shown");
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/cl"));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
    assert_eq!(
        test_support::label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
        Some("That command is no longer shown. Choose again."),
        "the note stays"
    );

    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/cl")),
        Some(agent_row("cleanup")),
        "the premise: a shown frame drew `cleanup` highlighted"
    );
    // The last frame the app drew, not a fresh one, which any draw would have cleared the note in: the note must go
    // because a frame showing the row went up.
    assert_eq!(
        test_support::last_label(h.cx, CLEAR_REFUSAL_ID),
        None,
        "the note went"
    );
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt_with("/cleanup", &["/srv/keep"])],
        "the agent's command, as a prompt"
    );
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/cleanup"]);
}

/// Why: the regression the maintainer's triage decision of 2026-12-12 asked for. The agent's own `/clear`, picked and
/// seen highlighted, then withdrawn, is refused under R-51AQN's `/clear` exception; when the agent advertised it again
/// just before the next Enter, the draw GPUI makes for that key (R-TS3VJ) retired the note on the live rows and Enter
/// sent `/clear` and the chip, though no frame on screen had shown the row back.
///
/// Spec: with `keep` sent, a chip attached and the agent's `clear` picked over `/cl` with Down and shown highlighted,
/// the agent withdraws it, and Enter (after a frame showing the shorter list) sends nothing and shows the note. With
/// that note on screen the agent advertises `clear` again and an Enter that beats the next shown frame still sends
/// nothing: the note, the draft `/cl`, its chip and `keep` on its way stay. Once a frame drawing the agent's `clear`
/// highlighted goes up, the note goes and Enter sends the prompt `/clear` with the chip, never Farhelm's new
/// conversation.
#[gpui::test]
fn a_refused_agent_clear_listed_again_waits_for_a_frame_showing_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.pick_agent_command("clear", "/cl");
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/cl")),
        Some(agent_row("clear")),
        "the premise: a shown frame drew the agent's `clear` highlighted"
    );
    h.send(DirectAgentOutput::SessionMetaUpdated(settings()));
    assert_eq!(h.highlighted(), None, "the premise: the agent withdrew it");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty(), "the premise: Enter refused");
    assert!(
        h.has_element(CLEAR_REFUSAL_ID),
        "the premise: the note is drawn"
    );
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/cl")),
        None,
        "the premise: the frame on screen has the note and no highlight"
    );

    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "clear"),
        "the premise: the live rows list the pick again"
    );
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/cl")),
        None,
        "the premise: no frame drawing the agent's `clear` highlighted went up since"
    );
    assert!(h.editor_focused(), "the premise: the keys reach the editor");
    // Raw keys: `keys` would show a frame first, and this Enter is one that beats it.
    h.cx.simulate_keystrokes("enter");
    settle(h.cx);
    assert!(h.sent().is_empty(), "nothing sent before the row is shown");
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/cl"));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
    assert_eq!(
        test_support::label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
        Some("That command is no longer shown. Choose again."),
        "the note stays"
    );

    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/cl")),
        Some(agent_row("clear")),
        "the premise: a shown frame drew the agent's `clear` highlighted again"
    );
    // The last frame the app drew, not a fresh one, which any draw would have cleared the note in: the note must go
    // because a frame showing the row went up.
    assert_eq!(
        test_support::last_label(h.cx, CLEAR_REFUSAL_ID),
        None,
        "the note went"
    );
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt_with("/clear", &["/srv/keep"])],
        "the agent's `/clear`, as a prompt"
    );
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/clear"]);
    assert!(
        h.read(|view, _| view.chips()).is_empty(),
        "the chip went with the prompt"
    );
}

impl Harness<'_> {
    /// Enter refused the unseen withdrawn `cleanup` (as [`Harness::down_then_enter_unseen`] leaves it), a frame showing
    /// the note over the menu without the row went up, and then the agent advertises `cleanup` again, which the view
    /// draws without that frame going up: the note still in the last frame drawn, the live rows highlighting
    /// `cleanup`, and no shown frame drawing it highlighted. The start of the tests of a relisted pick's note.
    fn relist_cleanup_after_its_note_went_up(&mut self) {
        assert!(
            self.has_element(CLEAR_REFUSAL_ID),
            "the premise: Enter refused"
        );
        test_support::show_next_frame(self.cx);
        assert_eq!(
            self.read(|view, _| view.presented_highlight("/cl")),
            None,
            "the premise: the frame on screen has the note and no highlight"
        );
        let mut meta = settings();
        meta.commands.push(command("clean", None));
        meta.commands.push(command("cleanup", None));
        self.send(DirectAgentOutput::SessionMetaUpdated(meta));
        assert!(
            matches!(self.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "cleanup"),
            "the premise: the live rows list the pick again"
        );
        assert_eq!(
            self.read(|view, _| view.presented_highlight("/cl")),
            None,
            "the premise: no frame drawing `cleanup` highlighted went up"
        );
        // The frame the relisting drew, not a fresh one: what the screen gets next with no further input.
        assert_eq!(
            test_support::last_label(self.cx, CLEAR_REFUSAL_ID).as_deref(),
            Some("That command is no longer shown. Choose again."),
            "the premise: the draw for the relisting keeps the note"
        );
        assert!(
            self.editor_focused(),
            "the premise: the keys reach the editor"
        );
    }
}

/// Why: the gate review of PR 02 (finding 1). The note for a relisted pick goes only once a frame showing the row
/// highlighted is on screen, and nothing the user does asks for the draw that drops it: GPUI draws only a window that
/// changed, and a frame going up is no such change. Without the menu asking for that draw, an idle session kept
/// "Choose again" beside the row it had shown back, while Enter would already run it. The checks read the last frame
/// the app drew by itself, never a fresh one, since drawing one would hide exactly that.
///
/// Spec: after Enter refused the unseen withdrawn `cleanup`, a frame showing the note went up and the agent advertised
/// `cleanup` again (the note still drawn), the next frame goes up with no key pressed: it draws `cleanup` highlighted,
/// and the app then draws again by itself, without the note. Enter sends `/cleanup` with the chip.
#[gpui::test]
fn a_relisted_picks_note_ends_once_a_frame_shows_it_with_no_key(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.clean_picked_over_three_shown_rows();
    h.withdraw_cleanup_unseen();
    h.down_then_enter_unseen();
    h.relist_cleanup_after_its_note_went_up();
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/cl")),
        Some(agent_row("cleanup")),
        "the premise: a shown frame drew `cleanup` highlighted"
    );
    assert_eq!(
        test_support::last_label(h.cx, CLEAR_REFUSAL_ID),
        None,
        "the app drew again by itself once the row was on screen, and the note went"
    );
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt_with("/cleanup", &["/srv/keep"])],
        "the agent's command, as a prompt"
    );
}

/// Why: the gate review of PR 02 (finding 2). Enter's refusal of a relisted pick the screen has not shown back acts on
/// the open menu's highlight, but Tab completed that highlight on the live rows. An agent command's completion closes
/// the menu and drops the highlight, so an Enter in the same frame sent the completed command, with the chips, through
/// the completion record, which Enter's check never saw: the pick went out though no frame had shown it back (R-51AQN,
/// R-DT3YT). Tab must wait on the same condition as Enter.
///
/// Spec: after Enter refused the unseen withdrawn `cleanup`, a frame showing the note went up and the agent advertised
/// `cleanup` again, a Tab and an Enter that beat the next shown frame change and send nothing: the draft stays `/cl`
/// with its chip, only `keep` is on its way, the note stays and the editor keeps focus. Once a frame drawing `cleanup`
/// highlighted goes up, the note goes; Tab then completes `/cleanup ` and Enter sends `/cleanup` with the chip.
#[gpui::test]
fn tab_then_enter_on_a_relisted_pick_waits_for_a_frame_showing_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.clean_picked_over_three_shown_rows();
    h.withdraw_cleanup_unseen();
    h.down_then_enter_unseen();
    h.relist_cleanup_after_its_note_went_up();
    // Raw keys: `keys` would show a frame first, and these are keys that beat it.
    h.cx.simulate_keystrokes("tab enter");
    settle(h.cx);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/cl"),
        "Tab completed nothing"
    );
    assert!(h.sent().is_empty(), "nothing sent before the row is shown");
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
    assert!(h.editor_focused(), "Tab took the key without moving focus");
    assert_eq!(
        test_support::label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
        Some("That command is no longer shown. Choose again."),
        "the note stays"
    );

    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/cl")),
        Some(agent_row("cleanup")),
        "the premise: a shown frame drew `cleanup` highlighted"
    );
    assert_eq!(
        test_support::last_label(h.cx, CLEAR_REFUSAL_ID),
        None,
        "the note went"
    );
    keys(h.cx, "tab");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/cleanup ")
    );
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt_with("/cleanup", &["/srv/keep"])],
        "the agent's command, as a prompt"
    );
}

/// Why: the gate review of PR 02 (finding 3). A refused pick counts as shown again on the frame last admitted as
/// shown, and that frame can be one from before the refusal that drew the pick highlighted: a frame that did go up
/// since, showing the note over a menu without the row, is not admitted when the agent lists the row again before its
/// callback, and a menu hidden for want of room records nothing. Enter then ran the relisted pick while the screen
/// showed the note. So only a frame drawn after the refusal, once shown, counts. A test cannot tell whether the frame
/// with the note went up before the relisting; this one leaves it unadmitted, which covers both, and asks one more
/// Enter where the older frame was in fact still on screen.
///
/// Spec: with `keep` sent, a chip attached and the agent's `clear` picked over `/cl` with Down and shown highlighted,
/// the agent withdraws it and an Enter that beats the next shown frame sends nothing and puts up the note; the frame
/// last shown still draws `clear` highlighted. The agent advertises `clear` again, and another Enter that beats the
/// next shown frame still sends nothing: the note, the draft `/cl`, its chip and `keep` on its way stay. Once a frame
/// drawing `clear` highlighted goes up, the note goes and Enter sends the prompt `/clear` with the chip, never
/// Farhelm's new conversation.
#[gpui::test]
fn a_relisted_pick_shown_only_before_its_refusal_waits_for_a_frame_after_it(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.pick_agent_command("clear", "/cl");
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/cl")),
        Some(agent_row("clear")),
        "the premise: a shown frame drew the agent's `clear` highlighted"
    );
    h.send(DirectAgentOutput::SessionMetaUpdated(settings()));
    assert_eq!(h.highlighted(), None, "the premise: the agent withdrew it");
    assert!(h.editor_focused(), "the premise: the keys reach the editor");
    // Raw keys throughout: `keys` would show a frame first, and each Enter here beats it.
    h.cx.simulate_keystrokes("enter");
    settle(h.cx);
    assert!(h.sent().is_empty(), "the premise: Enter refused");
    assert_eq!(
        test_support::last_label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
        Some("That command is no longer shown. Choose again."),
        "the premise: the note is drawn"
    );
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/cl")),
        Some(agent_row("clear")),
        "the premise: the frame last shown is from before the refusal, and draws `clear` highlighted"
    );

    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "clear"),
        "the premise: the live rows list the pick again"
    );
    assert_eq!(
        test_support::last_label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
        Some("That command is no longer shown. Choose again."),
        "the draw for the relisting keeps the note"
    );
    h.cx.simulate_keystrokes("enter");
    settle(h.cx);
    assert!(
        h.sent().is_empty(),
        "nothing sent before a frame shows the row back"
    );
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/cl"));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);

    assert!(
        !h.read(|view, _| view.shown_since_refusal("/cl", &agent_row("clear"))),
        "the premise: no frame drawn since the refusal has been shown yet"
    );
    test_support::show_next_frame(h.cx);
    assert!(
        h.read(|view, _| view.shown_since_refusal("/cl", &agent_row("clear"))),
        "the premise: a frame drawn after the refusal, and shown, drew `clear` highlighted"
    );
    assert_eq!(
        test_support::last_label(h.cx, CLEAR_REFUSAL_ID),
        None,
        "the note went"
    );
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt_with("/clear", &["/srv/keep"])],
        "the agent's `/clear`, as a prompt"
    );
}

/// Why: the gate review of this change. Escape is the user setting the menu aside, so it also ends the refusal of an
/// unseen withdrawn pick: Enter then reads the draft as with any dismissed menu (R-51AQN), rather than refusing a pick
/// the user can no longer see or change.
///
/// Spec: after that refusal, Escape and then Enter send the draft `/cl` as a prompt, with no new conversation and no
/// refusal.
#[gpui::test]
fn escape_ends_the_refusal_of_an_unseen_withdrawn_pick(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.clean_picked_over_three_shown_rows();
    h.withdraw_cleanup_unseen();
    h.down_then_enter_unseen();
    assert!(
        h.has_element(CLEAR_REFUSAL_ID),
        "the premise: Enter refused"
    );
    keys(h.cx, "escape");
    assert!(!h.menu_open(), "the premise: Escape closed the menu");
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt_with("/cl", &["/srv/keep"])],
        "the agent's command, as a prompt"
    );
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/cl"]);
    assert!(!h.has_element(CLEAR_REFUSAL_ID), "no refusal");
}

/// Why: the refusal of a withdrawn arrow pick rests on the user never having seen the menu settle on it. Once the agent
/// advertises it again and a shown frame draws it highlighted, it is an ordinary pick, and a later withdrawal follows
/// the rule for any highlighted row withdrawn later rather than refusing again (R-51AQN).
///
/// Spec: after that refusal, the agent advertises `cleanup` again and a frame shows it highlighted, which retires the
/// refusal; the agent then withdraws it again, and an Enter that beats the next shown frame reads the draft, as for any
/// highlighted row withdrawn later: `/cl` sent as a prompt, no new conversation, no discard.
#[gpui::test]
fn a_stepped_onto_row_shown_again_is_an_ordinary_pick(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.clean_picked_over_three_shown_rows();
    h.withdraw_cleanup_unseen();
    h.down_then_enter_unseen();
    assert!(
        h.has_element(CLEAR_REFUSAL_ID),
        "the premise: Enter refused"
    );
    let mut meta = settings();
    meta.commands.push(command("clean", None));
    meta.commands.push(command("cleanup", None));
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/cl")),
        Some(agent_row("cleanup")),
        "the premise: a shown frame drew `cleanup` highlighted again"
    );
    assert!(!h.has_element(CLEAR_REFUSAL_ID), "the refusal went");
    h.withdraw_cleanup_unseen();
    h.cx.simulate_keystrokes("enter");
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [send_prompt_with("/cl", &["/srv/keep"])],
        "the agent's command, as a prompt"
    );
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/cl"]);
}

/// Why: the gate review of this change. With no arrow pick yet, Down started from the default the live rows gave, so a
/// default row the agent withdrew unseen moved the start, and Down skipped the row below the highlight the user saw,
/// landing on a command never highlighted on screen (R-51AQN: the arrows move over the rows last shown).
///
/// Spec: with the menu over `/fo` showing the agent's `foo`, `foo2` and `foo3`, `foo` highlighted by default and that
/// frame shown, the agent withdraws `foo`; a Down that beats the next shown frame lands on `foo2`, the row after the
/// highlight the user saw, not on `foo3`.
#[gpui::test]
fn down_with_no_pick_starts_from_the_highlight_shown(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    for name in ["foo", "foo2", "foo3"] {
        meta.commands.push(command(name, None));
    }
    h.attach(advertising(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        meta,
    ));
    h.choose();
    h.type_in("/fo");
    assert_eq!(h.menu_rows().len(), 3, "the premise: three rows drawn");
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "foo"),
        "the premise: `foo` is the default highlight"
    );
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/fo")),
        Some(agent_row("foo")),
        "the premise: the shown frame drew `foo` highlighted"
    );
    let mut meta = settings();
    meta.commands.push(command("foo2", None));
    meta.commands.push(command("foo3", None));
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    assert_eq!(
        h.read(|view, cx| view.slash_shown(cx).map(|shown| shown.entries.len())),
        Some(2),
        "the premise: the live list lost `foo`, so its default is now `foo2`"
    );
    assert_eq!(
        h.read(|view, _| view.presented_rows("/fo")),
        Some(3),
        "the premise: no frame showing the shorter list went up"
    );
    assert!(h.editor_focused(), "the premise: the keys reach the editor");
    // Raw keys: `keys` would show a frame first and put the shorter list on screen.
    h.cx.simulate_keystrokes("down");
    settle(h.cx);
    assert_eq!(h.read(|view, _| view.slash_pick()), Some(agent_row("foo2")));
}

/// Why: binding the arrows to the rows shown has a second half the withdrawal tests do not reach: a row the agent adds
/// is not stepped onto until a frame has shown it, so a quick Down never lands on a command the user has not seen
/// (R-51AQN).
///
/// Spec: with the menu over `/cl` showing Farhelm's `/clear` and the agent's `clean`, Down on `clean` and that frame
/// shown, the agent adds `cleanup`; a Down that beats the next shown frame wraps to Farhelm's `/clear`, the row after
/// `clean` the user saw, not to the unseen `cleanup`.
#[gpui::test]
fn down_skips_a_row_added_since_the_shown_frame(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clean", None));
    h.attach(advertising(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        meta.clone(),
    ));
    h.choose();
    h.type_in("/cl");
    keys(h.cx, "down");
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "clean"),
        "the premise: Down picked `clean`"
    );
    test_support::show_next_frame(h.cx);
    meta.commands.push(command("cleanup", None));
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    assert_eq!(
        h.read(|view, cx| view.slash_shown(cx).map(|shown| shown.entries.len())),
        Some(3),
        "the premise: the live list has `cleanup` after `clean`"
    );
    assert_eq!(
        h.read(|view, _| view.presented_rows("/cl")),
        Some(2),
        "the premise: no frame showing `cleanup` went up"
    );
    assert!(h.editor_focused(), "the premise: the keys reach the editor");
    // Raw keys: `keys` would show a frame first and put `cleanup` on screen.
    h.cx.simulate_keystrokes("down");
    settle(h.cx);
    assert_eq!(
        h.highlighted(),
        Some(super::slash::Entry::Builtin(super::slash::Builtin::Clear))
    );
}

/// Why: the spec review of this change. GPUI runs a frame request's shown-frame callbacks before it redraws a dirty
/// window, so a frame drawn early for a key and replaced in that same request never goes up, yet its callback still
/// runs. Admitting its rows then let a quick Down step over a list the user never saw and wrap onto Farhelm's `/clear`
/// (R-51AQN, R-TS3VJ: a newly drawn frame alone cannot establish that the user saw it).
///
/// Spec: from the three rows shown with Down on `clean`, the agent withdraws `cleanup` and a frame drawing the shorter
/// list is drawn but not yet shown; the agent lists `cleanup` again, and only then does the frame request run its
/// callbacks, before redrawing the three rows. A Down before the following frame steps over the three rows the user saw
/// and lands on `cleanup`, not on Farhelm's `/clear`.
#[gpui::test]
fn down_ignores_a_frame_replaced_before_it_went_up(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.clean_picked_over_three_shown_rows();
    h.withdraw_cleanup_unseen();
    // The shorter list is drawn, which leaves that frame's shown-frame callback waiting for the next frame request.
    // Asking for the rows draws again but registers no second callback, since they equal the ones just drawn.
    assert_eq!(
        h.menu_rows().len(),
        2,
        "the premise: a frame drawing the shorter list was drawn"
    );
    let mut meta = settings();
    meta.commands.push(command("clean", None));
    meta.commands.push(command("cleanup", None));
    let view = h.view.clone();
    let callbacks = h.cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.output_now(DirectAgentOutput::SessionMetaUpdated(meta), cx)
        });
        window.simulate_next_frame(cx)
    });
    assert!(
        callbacks >= 1,
        "the premise: the frame request ran the shorter list's callback"
    );
    settle(h.cx);
    assert_eq!(
        h.read(|view, _| view.presented_rows("/cl")),
        Some(3),
        "the callback for the frame that never went up admitted nothing"
    );
    assert_eq!(
        h.read(|view, cx| view.slash_shown(cx).map(|shown| shown.entries.len())),
        Some(3),
        "the premise: the live list has `cleanup` back"
    );
    assert!(h.editor_focused(), "the premise: the keys reach the editor");
    // Raw keys: `keys` would show a frame first and run the redrawn frame's callback.
    h.cx.simulate_keystrokes("down");
    settle(h.cx);
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "cleanup"),
        "Down landed on `cleanup`, the row after `clean` the user saw"
    );
}

/// Why: binding the arrows to the rows shown must not freeze them on an old list: once a frame showing the shorter list
/// is up, it is what the user saw, and a deliberate Down onto Farhelm's `/clear` there still runs it (R-51AQN).
///
/// Spec: from the same start, with `cleanup` withdrawn and a frame showing the two remaining rows on screen, Down from
/// `clean` wraps to Farhelm's `/clear`, and Enter runs it: a new conversation, the chip kept.
#[gpui::test]
fn down_moves_over_the_shorter_list_once_it_is_shown(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.clean_picked_over_three_shown_rows();
    h.withdraw_cleanup_unseen();
    keys(h.cx, "down");
    assert_eq!(
        h.highlighted(),
        Some(super::slash::Entry::Builtin(super::slash::Builtin::Clear))
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
}

/// Withdrawing a command leaves only the destructive row, which must still take an explicit choice (R-51AQN).
#[gpui::test]
fn a_withdrawn_agent_clear_never_runs_the_builtin(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.complete_agent_clear();
    h.send(DirectAgentOutput::SessionMetaUpdated(settings()));
    assert_eq!(h.menu_rows().len(), 1);
    assert_eq!(h.highlighted(), None);
    h.check_stale_clear("/clear");
    keys(h.cx, "down");
    assert_eq!(
        h.highlighted(),
        Some(super::slash::Entry::Builtin(super::slash::Builtin::Clear))
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
}

/// Why: the gate review of this change. A recalled prompt stays a prompt until edited (R-P8XKC), and its own row is no
/// pick that can go missing: the arrows landing back on it and the agent withdrawing it before any frame shows that
/// highlight must not turn the unseen-pick refusal on the prompt the user recalled (R-51AQN, "a recalled or put-back
/// prompt's own row aside").
///
/// Spec: with the agent's `clean` and `cleaner` advertised, `/clean` in the transcript, a turn running and `keep` sent,
/// Up twice, End, a space and Backspace reopen the menu over `/clean` with its own row highlighted; Down onto `cleaner`
/// goes up on screen, an Up that beats the next shown frame lands back on `clean`, the agent withdraws `clean` before a
/// frame shows that highlight, and Enter sends `/clean` as a prompt with no refusal and no new conversation.
#[gpui::test]
fn a_recalled_prompts_own_row_withdrawn_unseen_still_sends_the_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clean", None));
    meta.commands.push(command("cleaner", None));
    h.attach(advertising(
        snapshot(vec![user_prompt("/clean")], turn_one(), Vec::new()),
        meta,
    ));
    h.choose();
    h.submit("keep");
    assert_eq!(h.sent(), [send_prompt("keep")]);
    keys(h.cx, "up up end");
    h.type_in(" ");
    keys(h.cx, "backspace");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clean"));
    assert!(
        matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "clean"),
        "the premise: the reopened menu highlights the prompt's own row"
    );
    keys(h.cx, "down");
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/clean")),
        Some(agent_row("cleaner")),
        "the premise: a shown frame drew `cleaner` highlighted"
    );
    assert!(h.editor_focused(), "the premise: the keys reach the editor");
    h.cx.simulate_keystrokes("up");
    settle(h.cx);
    assert_eq!(
        h.read(|view, _| view.slash_pick()),
        Some(agent_row("clean")),
        "the premise: Up landed back on the prompt's own row"
    );
    let mut meta = settings();
    meta.commands.push(command("cleaner", None));
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    assert_eq!(
        h.read(|view, _| view.presented_highlight("/clean")),
        Some(agent_row("cleaner")),
        "the premise: no shown frame drew the arrow's pick on `clean`"
    );
    h.cx.simulate_keystrokes("enter");
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [send_prompt("/clean")],
        "the agent's command, as a prompt"
    );
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/clean"]);
    assert!(!h.has_element(CLEAR_REFUSAL_ID), "no refusal");
}

/// Why: the gate review of this change. An unseen arrow pick that a close loses becomes an ordinary lost pick: a view
/// made again from the kept draft knows the pick but not that it was unseen, and Enter then follows the lost-pick rule,
/// which refuses only Farhelm's or the agent's `/clear` standing in for the pick (R-51AQN, the PR 5 history entry).
///
/// Spec: from the three rows shown with Down on `clean`, a Down that beats the next shown frame picks the live
/// `cleanup`, which the agent withdraws before a frame shows it; a new view for the same session opens on `/cl` with
/// its menu closed and `cleanup` as its lost pick, and Enter reads the draft: `/cl` goes out as a prompt, with no
/// refusal and no new conversation.
#[gpui::test]
fn an_unseen_pick_lost_with_the_view_is_an_ordinary_lost_pick(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.clean_picked_over_three_shown_rows();
    h.cx.simulate_keystrokes("down");
    settle(h.cx);
    assert_eq!(
        h.read(|view, _| view.slash_pick()),
        Some(agent_row("cleanup")),
        "the premise: Down picked `cleanup`"
    );
    h.withdraw_cleanup_unseen();
    h.remount();
    let mut meta = settings();
    meta.commands.push(command("clean", None));
    h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
    h.choose();
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/cl"));
    assert!(!h.menu_open(), "the premise: the new view's menu is closed");
    assert_eq!(
        h.read(|view, cx| view.lost_pick(cx)),
        Some(agent_row("cleanup")),
        "the premise: the kept draft carried the pick"
    );
    assert!(h.editor_focused(), "the premise: the keys reach the editor");
    keys(h.cx, "enter");
    assert!(!h.has_element(CLEAR_REFUSAL_ID), "no refusal");
    let sent = h.sent();
    assert!(
        matches!(sent.as_slice(), [(DirectAgentInput::SendPrompt { text, .. }, true)] if text == "/cl"),
        "only the draft went out, as a prompt: {sent:?}"
    );
}

// ---- Enter and a default highlight scrolled out of view --------------------------------------------------------------

/// Farhelm's `/clear` row, the default highlight when the draft is a bare `/`.
fn clear_row() -> SharedString {
    super::slash::row_id(&super::slash::Entry::Builtin(super::slash::Builtin::Clear))
}

impl Harness<'_> {
    /// Thirty agent commands advertised mid-turn with `keep` sent, and `/` typed, so the menu lists Farhelm's built-ins
    /// and then `cmd00` to `cmd29`, more than its height holds, with the default highlight on Farhelm's `/clear` at the
    /// top; the frame showing that has gone up. Enter on that default discards `keep`, which is what makes running it
    /// unseen costly.
    fn thirty_commands_listed(&mut self) {
        let mut meta = settings();
        for index in 0..30 {
            meta.commands.push(command(&format!("cmd{index:02}"), None));
        }
        let listed = super::slash::Builtin::ALL.len() + meta.commands.len();
        self.attach(advertising(
            snapshot(Vec::new(), turn_one(), Vec::new()),
            meta,
        ));
        self.choose();
        self.submit("keep");
        assert_eq!(self.sent(), [send_prompt("keep")]);
        self.type_in("/");
        assert_eq!(
            self.menu_rows().len(),
            listed,
            "the premise: every row listed"
        );
        test_support::show_next_frame(self.cx);
        assert_eq!(
            self.highlighted(),
            Some(super::slash::Entry::Builtin(super::slash::Builtin::Clear)),
            "the premise: the default highlight is Farhelm's `/clear`"
        );
        let in_view = self.read(|view, _| view.presented_in_view("/")).unwrap();
        assert!(
            in_view.contains(&clear_row()),
            "the premise: the frame shown has `/clear` in view"
        );
        assert!(
            in_view.len() < listed,
            "the premise: the list scrolls ({} rows in view)",
            in_view.len()
        );
        assert!(
            self.editor_focused(),
            "the premise: the keys reach the editor"
        );
    }

    /// A wheel turn of `dy` pixels over the open menu (negative scrolls the list down), with its handlers run. The test
    /// harness then draws the scrolled frame, as a key would, but shows none: what Enter sees next is a frame drawn and
    /// not yet up.
    fn wheel_menu(&mut self, dy: f32) {
        let over = test_support::center(self.cx, super::slash::MENU_ID);
        self.cx.simulate_event(wheel_at(over, dy));
    }

    /// Enter refused the default: nothing sent, `keep` still on its way and the draft still `/`.
    fn assert_default_held(&mut self) {
        assert!(self.sent().is_empty(), "no new conversation");
        assert_eq!(self.read(|view, _| view.in_flight()), ["keep"]);
        assert_eq!(self.read(|view, cx| view.draft(cx)).as_deref(), Some("/"));
    }
}

/// Why: the section headers are children of the menu's list, so a row's place there is not its index among the rows.
/// Scrolling to the highlighted row and recording which rows a frame had in view both go by the row's place among the
/// list's children; by its row index they would scroll to, and count as in view, a row a header's height or two above
/// the one highlighted (R-51AQN, R-P2EH0).
///
/// Spec: with thirty agent commands listed under `/`, Up from Farhelm's `/clear` wraps to the last agent command,
/// `cmd29`; once that frame is shown, the row is drawn wholly inside the menu, and the shown frame counts as in view
/// exactly the rows drawn wholly inside it: `cmd29` among them, `/clear` not.
#[test]
fn the_highlight_scrolled_to_under_the_headers_is_the_row_in_view() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.thirty_commands_listed();
        keys(h.cx, "up");
        let last = "direct-agent-slash-command-cmd29";
        assert!(
            matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "cmd29"),
            "the premise: Up wrapped to the last row"
        );
        test_support::show_next_frame(h.cx);
        let menu = test_support::frame(h.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(super::slash::MENU_ID))
            .unwrap()
            .visible_bounds;
        let row = test_support::bounds(h.cx, last);
        assert!(
            row.top() >= menu.top() - px(0.5) && row.bottom() <= menu.bottom() + px(0.5),
            "{row:?} drawn in {menu:?}"
        );
        let in_view = h.read(|view, _| view.presented_in_view("/")).unwrap();
        assert!(in_view.iter().any(|id| id.as_ref() == last), "{in_view:?}");
        assert!(!in_view.contains(&clear_row()), "{in_view:?}");
        // The record must name exactly the rows the screen shows whole. Looked up by row index, it would read each row
        // a header or two further up the list, which at the bottom still lands on rows in view, so the two checks above
        // would hold while the rows at the top of the view went missing from the record.
        let mut drawn_whole: Vec<String> = test_support::frame(h.cx)
            .into_iter()
            .filter(|node| node.role == Some(gpui::Role::ListBoxOption))
            .filter(|node| {
                node.bounds.top() >= menu.top() - px(0.5)
                    && node.bounds.bottom() <= menu.bottom() + px(0.5)
            })
            .filter_map(|node| node.element_id)
            .map(|id| id.to_string())
            .collect();
        let mut recorded: Vec<String> = in_view.iter().map(|id| id.to_string()).collect();
        drawn_whole.sort();
        recorded.sort();
        assert!(
            drawn_whole.len() > 2,
            "the premise: several rows are in view"
        );
        assert_eq!(recorded, drawn_whole);
    });
}

/// Why: the triage of `trailing-slash-scrolled-clear`. The wheel scrolls the menu without moving its highlight, so
/// after a scroll the default can be a row the user no longer sees, and Enter on Farhelm's `/clear` then discards the
/// queue for a choice the screen does not show. Enter runs the default only while its row is wholly in view, and
/// brings it back into view instead (R-51AQN, R-G9KB0).
///
/// Spec: with thirty agent commands listed under `/` and the default on Farhelm's `/clear`, a wheel turn scrolls the
/// list down and an Enter that beats the next shown frame (so the frame drawn for the key is the scrolled one, while
/// the one shown last still had `/clear` in view) sends nothing, keeps `keep` on its way and the draft `/`, and shows
/// no note, since the row highlighted is still the one the user saw (the maintainer's decision of 2026-12-13). The next
/// frame shown has `/clear` back in view, and Enter then asks for a new conversation.
#[test]
fn a_default_the_wheel_scrolled_out_of_view_is_not_run() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.thirty_commands_listed();
        h.wheel_menu(-400.);
        assert!(
            h.read(|view, _| view.presented_in_view("/"))
                .unwrap()
                .contains(&clear_row()),
            "the premise: no frame shown since the scroll"
        );
        assert!(
            !h.read(|view, _| view.drawn_in_view("/"))
                .unwrap()
                .contains(&clear_row()),
            "the premise: the frame drawn for the key has `/clear` out of view"
        );
        h.cx.simulate_keystrokes("enter");
        settle(h.cx);
        h.assert_default_held();
        assert_eq!(
            h.highlighted(),
            Some(super::slash::Entry::Builtin(super::slash::Builtin::Clear)),
            "the default is unchanged"
        );
        assert!(
            h.read(|view, _| view.drawn_in_view("/"))
                .unwrap()
                .contains(&clear_row()),
            "Enter scrolled `/clear` back into view"
        );
        assert!(
            !h.has_element(CLEAR_REFUSAL_ID),
            "a default only scrolled away is no command gone: no note"
        );
        test_support::show_next_frame(h.cx);
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    });
}

/// Why: a default the user last saw out of view stays unseen until a frame shows it, even once the list has scrolled
/// back: the frame drawn for a key is not on screen yet (R-TS3VJ), so the drawn frame alone would run a row the user
/// has not seen return (R-51AQN).
///
/// Spec: with thirty agent commands listed under `/`, a wheel turn scrolls `/clear` out of view and that frame is
/// shown; a wheel turn back to the top followed by an Enter that beats the next shown frame sends nothing, keeps `keep`
/// on its way and the draft `/`, and shows no note. Once a frame showing `/clear` in view goes up, Enter asks for a new
/// conversation.
#[test]
fn a_default_scrolled_back_but_not_yet_shown_is_not_run() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.thirty_commands_listed();
        h.wheel_menu(-400.);
        test_support::show_next_frame(h.cx);
        assert!(
            !h.read(|view, _| view.presented_in_view("/"))
                .unwrap()
                .contains(&clear_row()),
            "the premise: the frame shown has `/clear` out of view"
        );
        h.wheel_menu(400.);
        assert!(
            h.read(|view, _| view.drawn_in_view("/"))
                .unwrap()
                .contains(&clear_row()),
            "the premise: the frame drawn for the key has `/clear` back in view"
        );
        h.cx.simulate_keystrokes("enter");
        settle(h.cx);
        h.assert_default_held();
        assert!(
            !h.has_element(CLEAR_REFUSAL_ID),
            "a default only out of view on screen is no command gone: no note"
        );
        test_support::show_next_frame(h.cx);
        assert!(
            h.read(|view, _| view.presented_in_view("/"))
                .unwrap()
                .contains(&clear_row()),
            "the premise: the frame shown has `/clear` back in view"
        );
        h.cx.simulate_keystrokes("enter");
        settle(h.cx);
        assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    });
}

/// Why: the gate review of this change. A frame whose shown-frame callback finds the list scrolled since is not
/// admitted whole, and a wheel turn past the top leaves the offset unclamped until the next layout, which draws a frame
/// equal to the last drawn. If such a redraw asked nothing, no frame would be admitted again and Enter would keep
/// refusing a `/clear` the user plainly sees at the top (R-51AQN, R-TS3VJ).
///
/// Spec: with thirty agent commands listed under `/`, a wheel turn scrolls `/clear` out of view and that frame is shown;
/// a wheel turn back to the top is drawn, and a further turn up arrives before the next frame request, whose callback
/// then sees the unclamped offset. The next quiet frame shown has `/clear` in view, and Enter asks for a new
/// conversation.
#[test]
fn a_wheel_turn_past_the_top_does_not_leave_enter_refusing() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.thirty_commands_listed();
        h.wheel_menu(-400.);
        test_support::show_next_frame(h.cx);
        assert!(
            !h.read(|view, _| view.presented_in_view("/"))
                .unwrap()
                .contains(&clear_row()),
            "the premise: the frame shown has `/clear` out of view"
        );
        h.wheel_menu(400.);
        // The real loop's order: the overshooting turn lands, then the next frame request runs the callbacks before it
        // redraws.
        let over = test_support::center(h.cx, super::slash::MENU_ID);
        h.cx.update(|window, cx| {
            window.dispatch_event(gpui::PlatformInput::Scroll(wheel_at(over, 100.)), cx);
            window.simulate_next_frame(cx);
        });
        settle(h.cx);
        assert!(
            !h.read(|view, _| view.presented_in_view("/"))
                .unwrap()
                .contains(&clear_row()),
            "the premise: the callback refused the frame at the top"
        );
        test_support::show_next_frame(h.cx);
        assert!(
            h.read(|view, _| view.presented_in_view("/"))
                .unwrap()
                .contains(&clear_row()),
            "a quiet frame admitted the top"
        );
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    });
}

/// Why: the gate review of this change. While the wheel keeps moving, each frame's shown-frame callback finds the list
/// scrolled since. Refusing those frames outright left the frame from before the gesture as the one shown, so a scroll
/// away and back within one gesture, then a quick Enter, ran a `/clear` the screen still showed out of view. Such a
/// frame narrows the rows the shown frame has in view instead (R-51AQN, R-TS3VJ).
///
/// Spec: with thirty agent commands listed under `/`, a wheel turn scrolls `/clear` out of view and, before the next
/// frame request, a turn back to the top lands, so the scrolled frame's callback sees the list moved; an Enter that
/// beats the next frame sends nothing and keeps `keep` on its way and the draft `/`. Once a quiet frame is shown, Enter
/// asks for a new conversation.
#[test]
fn a_scroll_away_and_back_in_one_gesture_is_not_run_unseen() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.thirty_commands_listed();
        h.wheel_menu(-400.);
        assert!(
            !h.read(|view, _| view.drawn_in_view("/"))
                .unwrap()
                .contains(&clear_row()),
            "the premise: the scrolled frame was drawn with `/clear` out of view"
        );
        let over = test_support::center(h.cx, super::slash::MENU_ID);
        h.cx.update(|window, cx| {
            window.dispatch_event(gpui::PlatformInput::Scroll(wheel_at(over, 400.)), cx);
            window.simulate_next_frame(cx);
        });
        settle(h.cx);
        assert!(
            h.read(|view, _| view.drawn_in_view("/"))
                .unwrap()
                .contains(&clear_row()),
            "the premise: the frame drawn for the key has `/clear` back in view"
        );
        assert!(
            !h.read(|view, _| view.presented_in_view("/"))
                .unwrap()
                .contains(&clear_row()),
            "the premise: the scrolled frame narrowed the shown one to rows without `/clear`"
        );
        h.cx.simulate_keystrokes("enter");
        settle(h.cx);
        h.assert_default_held();
        test_support::show_next_frame(h.cx);
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    });
}

/// Why: the gate review of this change. The menu scrolls its highlight into view only when the highlight moves, so an
/// edit that keeps the default at the same index after a wheel scroll left it out of view, and Enter, now refusing an
/// unseen default, cost the user a second press for a row the menu itself failed to show. A new draft scrolls its
/// highlight into view once (R-51AQN).
///
/// Spec: with thirty agent commands listed under `/`, a wheel turn scrolls `/clear` out of view and that frame is shown;
/// typing `c` leaves Farhelm's `/clear` the default at the top, the next frame shown has it in view, and Enter asks for a
/// new conversation.
#[test]
fn an_edit_scrolls_the_new_default_into_view() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.thirty_commands_listed();
        h.wheel_menu(-400.);
        test_support::show_next_frame(h.cx);
        assert!(
            !h.read(|view, _| view.presented_in_view("/"))
                .unwrap()
                .contains(&clear_row()),
            "the premise: the frame shown has `/clear` out of view"
        );
        h.type_in("c");
        assert_eq!(
            h.highlighted(),
            Some(super::slash::Entry::Builtin(super::slash::Builtin::Clear)),
            "the premise: `/clear` is still the default"
        );
        let listed = h.menu_rows().len();
        assert!(
            h.read(|view, _| view.drawn_in_view("/c")).unwrap().len() < listed,
            "the premise: the `/c` list still holds more rows than fit, so it scrolls"
        );
        test_support::show_next_frame(h.cx);
        assert!(
            h.read(|view, _| view.presented_in_view("/c"))
                .unwrap()
                .contains(&clear_row()),
            "the edit scrolled `/clear` into view"
        );
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    });
}

/// Why: the triage kept Enter working for a row the user chose with the arrows. The menu scrolls to that choice, so a
/// scroll away from it is the user's own, and R-P2EH0 runs an explicit pick out of view; only the default needs to be
/// seen (R-51AQN).
///
/// Spec: with thirty agent commands listed under `/`, Down picks `cmd00`; a wheel turn scrolls it out of view and that
/// frame is shown; Enter then sends `/cmd00` as a prompt, with no new conversation.
#[test]
fn an_arrow_pick_scrolled_out_of_view_still_runs() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.thirty_commands_listed();
        // Down until `cmd00`, wherever the settings' own commands put it.
        for _ in 0..10 {
            keys(h.cx, "down");
            if matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "cmd00")
            {
                break;
            }
        }
        assert!(
            matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "cmd00"),
            "the premise: the arrows picked `cmd00`"
        );
        h.wheel_menu(-400.);
        test_support::show_next_frame(h.cx);
        assert!(
            !h.read(|view, _| view.presented_in_view("/"))
                .unwrap()
                .contains(&agent_row("cmd00")),
            "the premise: the frame shown has `cmd00` out of view"
        );
        keys(h.cx, "enter");
        assert_eq!(
            h.sent(),
            [send_prompt("/cmd00")],
            "the agent's command, as a prompt"
        );
        assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/cmd00"]);
    });
}

/// The element id of the menu row for the value choice `id`.
fn choice_row(id: &str) -> SharedString {
    format!("{}-choice-{id}", super::slash::MENU_ID).into()
}

/// The settings' `model` option offering `choices` (id, name) with `current` active.
fn models_with(current: &str, choices: &[(&str, &str)]) -> SessionMeta {
    let mut meta = settings();
    meta.config_options[0] = option("model", ConfigCategory::Model, current, choices);
    meta
}

/// Why: the gate review of this change. GPUI drops a scroll request on a list it has not laid out yet, so a menu opened
/// fresh on a value command's long choices stayed at the top with the current choice below the fold, and Enter, now
/// refusing a default out of view, took two presses to keep the setting. A fresh menu asks again once its list is laid
/// out (R-51AQN).
///
/// Spec: with thirty models `m00` to `m29` and `m25` current, `/model z` (no match, so the menu closes) and Backspace
/// open the menu fresh over `/model `; the redraw its first frame asks for has `m25` wholly in view, and one Enter then
/// sets `m25`.
#[test]
fn a_menu_opened_fresh_scrolls_its_default_into_view() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let owned: Vec<(String, String)> = (0..30)
            .map(|index| (format!("m{index:02}"), format!("Model {index:02}")))
            .collect();
        let choices: Vec<(&str, &str)> = owned
            .iter()
            .map(|(id, name)| (id.as_str(), name.as_str()))
            .collect();
        h.attach(advertising(
            snapshot(Vec::new(), None, Vec::new()),
            models_with("m25", &choices),
        ));
        h.choose();
        h.type_in("/model z");
        assert!(!h.menu_open(), "the premise: nothing matches, so no menu");
        keys(h.cx, "backspace");
        assert!(h.menu_open(), "the premise: Backspace opened a fresh menu");
        assert!(
            !h.read(|view, _| view.drawn_in_view("/model "))
                .unwrap()
                .contains(&choice_row("m25")),
            "the premise: the fresh menu's first frame left `m25` below the fold"
        );
        test_support::show_next_frame(h.cx);
        assert!(
            h.read(|view, _| view.drawn_in_view("/model "))
                .unwrap()
                .contains(&choice_row("m25")),
            "the redraw the first frame asked for scrolled `m25` into view"
        );
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [set_config("model", "m25")]);
    });
}

/// Why: the executor read "a visible default" as a row wholly in view, as the keyboard rules count a row partly cut off
/// as out of view (R-P2EH0); a looser reading would run a `/clear` whose name the user may not have been able to read
/// (R-51AQN).
///
/// Spec: with thirty agent commands listed under `/`, a wheel turn 12 pixels past what lies above `/clear` (the list's
/// padding and the Farhelm section header) leaves `/clear` partly cut off at the list's top; once that frame is shown,
/// Enter sends nothing and keeps `keep` on its way and the draft `/`.
#[test]
fn a_default_partly_scrolled_out_of_view_is_not_run() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.thirty_commands_listed();
        // Measured rather than fixed, so the turn cuts `/clear` itself whatever stands above it in the list.
        let above = h.element_bounds(clear_row().as_ref()).top()
            - test_support::bounds(h.cx, super::slash::MENU_ID).top();
        h.wheel_menu(-(f32::from(above) + 12.));
        test_support::show_next_frame(h.cx);
        let menu = test_support::bounds(h.cx, super::slash::MENU_ID);
        let clear = test_support::frame(h.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(clear_row().as_ref()))
            .expect("the `/clear` row is drawn")
            .bounds;
        assert!(
            clear.top() < menu.top() && clear.bottom() > menu.top(),
            "the premise: `/clear` is cut off at the menu's top edge, not gone ({clear:?} in {menu:?})"
        );
        assert!(
            !h.read(|view, _| view.presented_in_view("/"))
                .unwrap()
                .contains(&clear_row()),
            "the premise: the frame shown does not count `/clear` as in view"
        );
        h.cx.simulate_keystrokes("enter");
        settle(h.cx);
        h.assert_default_held();
    });
}

/// Why: the gate review of this change. The shown-frame check asked only whether the live default's row was in view,
/// so a default the agent moved after the frame the user saw (a value command's current choice changing) ran though the
/// screen highlighted another row. Enter may refuse what the user saw but never run another row in its place (R-2TZ5M,
/// R-51AQN), and the maintainer decided (2026-12-13) that the refusal says so rather than swallowing the key.
///
/// Spec: with models `a` (current), `b` and `c`, `/model ` shows `a` highlighted; the agent then makes `b` current, and
/// an Enter that beats the next shown frame sets nothing, leaves `/model ` in the editor and says the command is no
/// longer shown. Once a frame with `b` highlighted is shown, Enter sets `b` and the note goes.
#[test]
fn a_default_moved_since_it_was_shown_is_not_run() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let choices = [("a", "A"), ("b", "B"), ("c", "C")];
        h.attach(advertising(
            snapshot(Vec::new(), None, Vec::new()),
            models_with("a", &choices),
        ));
        h.choose();
        h.type_in("/model ");
        test_support::show_next_frame(h.cx);
        let picked = |h: &mut Harness<'_>| match h.highlighted() {
            Some(super::slash::Entry::Choice { id, .. }) => Some(id.raw().to_owned()),
            _ => None,
        };
        assert_eq!(picked(&mut h).as_deref(), Some("a"), "the premise");
        h.send(DirectAgentOutput::SessionMetaUpdated(models_with(
            "b", &choices,
        )));
        assert_eq!(
            picked(&mut h).as_deref(),
            Some("b"),
            "the premise: the default followed the current choice"
        );
        assert!(
            h.read(|view, _| view.presented_in_view("/model "))
                .unwrap()
                .contains(&choice_row("b")),
            "the premise: `b` itself was in view, so only the highlight tells"
        );
        h.cx.simulate_keystrokes("enter");
        settle(h.cx);
        assert!(h.sent().is_empty(), "no value was set");
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some("/model ")
        );
        assert_eq!(
            test_support::label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
            Some("That command is no longer shown. Choose again.")
        );
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [set_config("model", "b")]);
        assert!(
            !h.has_element(CLEAR_REFUSAL_ID),
            "running `b` ended the note"
        );
    });
}

impl Harness<'_> {
    /// A chip attached and the menu over `/a` listing only the agent's `alpha` and `ant` (no built-in starts with
    /// `a`), with `alpha` the default and a frame showing it highlighted on screen; then the agent advertises `ant`
    /// first, so the live default is `ant`, and the view draws that without the frame going up, as when the update
    /// lands just before a key (GPUI draws a dirty frame to dispatch it, R-TS3VJ). Finally an Enter that beats the next
    /// shown frame. The start of the tests of a default the agent swapped before redraw.
    fn enter_on_a_default_swapped_unseen(&mut self) {
        let commands = |names: &[&str]| SessionMeta {
            commands: names.iter().map(|name| command(name, None)).collect(),
            ..SessionMeta::default()
        };
        self.attach(advertising(
            snapshot(Vec::new(), None, Vec::new()),
            commands(&["alpha", "ant"]),
        ));
        self.choose();
        self.attach_file(real_file(), "/srv/keep");
        self.type_in("/a");
        test_support::show_next_frame(self.cx);
        assert_eq!(
            self.read(|view, _| view.presented_highlight("/a")),
            Some(agent_row("alpha")),
            "the premise: the frame shown drew `alpha`, the first row, highlighted"
        );
        assert_eq!(
            self.read(|view, _| view.presented_rows("/a")),
            Some(2),
            "the premise: only the agent's two rows are listed"
        );
        self.send(DirectAgentOutput::SessionMetaUpdated(commands(&[
            "ant", "alpha",
        ])));
        assert!(
            matches!(self.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "ant"),
            "the premise: the live default is now `ant`"
        );
        assert_eq!(
            self.read(|view, _| view.presented_highlight("/a")),
            Some(agent_row("alpha")),
            "the premise: no frame drawing `ant` highlighted went up"
        );
        assert!(
            self.editor_focused(),
            "the premise: the keys reach the editor"
        );
        // A raw key: `keys` would show a frame first, which would make this the test of a default the user saw move.
        self.cx.simulate_keystrokes("enter");
        settle(self.cx);
    }

    /// Enter refused the swapped default: nothing sent, the draft `/a` and its chip kept, and the editor saying the
    /// command is no longer shown, in a fresh frame (so the note outlives the draw after the refusal).
    fn assert_swapped_default_refused(&mut self) {
        assert!(self.sent().is_empty(), "nothing was sent");
        assert_eq!(self.read(|view, cx| view.draft(cx)).as_deref(), Some("/a"));
        assert_eq!(self.read(|view, _| view.chips()), ["/srv/keep"]);
        assert_eq!(
            test_support::label(self.cx, CLEAR_REFUSAL_ID).as_deref(),
            Some("That command is no longer shown. Choose again.")
        );
    }
}

/// Why: the maintainer's decision of 2026-12-13 on the slash menu's default. When the agent replaces or reorders its
/// commands just before a redraw, Enter used to scroll the new default into view and do nothing else: the user, who
/// saw another command highlighted and pressed Enter to run it, got no sign that the key was refused. Enter must not
/// run a command the screen did not highlight (R-2TZ5M, R-51AQN), and it must say so, keeping the draft and chips; once
/// the new default is on screen, Enter acts on what is shown (R-DT3YT).
///
/// Spec: with a chip attached and `/a` listing the agent's `alpha` then `ant`, a frame showing `alpha` highlighted, the
/// agent advertising `ant` first and an Enter that beats the next shown frame, nothing is sent, the draft `/a` and its
/// chip stay, and the editor says the command is no longer shown. The note stays up while a frame showing `ant`
/// highlighted goes up; Enter then sends `/ant` with the chip, and the note goes.
#[test]
fn a_default_the_agent_swapped_before_redraw_asks_to_choose_again() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.enter_on_a_default_swapped_unseen();
        h.assert_swapped_default_refused();
        test_support::show_next_frame(h.cx);
        assert_eq!(
            h.read(|view, _| view.presented_highlight("/a")),
            Some(agent_row("ant")),
            "the premise: a frame drawing `ant` highlighted went up"
        );
        assert_eq!(
            test_support::label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
            Some("That command is no longer shown. Choose again."),
            "the note outlives the frame showing the new default"
        );
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt_with("/ant", &["/srv/keep"])]);
        assert!(
            !h.has_element(CLEAR_REFUSAL_ID),
            "sending `/ant` ended the note"
        );
    });
}

/// Why: the choose-again note for a swapped default holds itself up past the next draw, so it needs its own end; an
/// edit is the user's fresh choice (R-51AQN), and a note left standing over a draft they changed would name a refusal
/// that no longer applies.
///
/// Spec: after Enter refused the default the agent swapped before redraw over `/a` (the note up, the draft and chip
/// kept), typing `n` makes the draft `/an` and the note goes, and Enter then sends `/ant` with the chip.
#[test]
fn an_edit_ends_the_note_for_a_swapped_default() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.enter_on_a_default_swapped_unseen();
        h.assert_swapped_default_refused();
        h.type_in("n");
        assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/an"));
        assert!(!h.has_element(CLEAR_REFUSAL_ID), "the edit ended the note");
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt_with("/ant", &["/srv/keep"])]);
    });
}

/// Why: the arrows are the user's other fresh choice (R-51AQN); after them Enter runs the row they picked, so the
/// choose-again note must not linger over it.
///
/// Spec: after Enter refused the default the agent swapped before redraw over `/a`, Down picks `alpha`, the row after
/// the `ant` now listed first, and the note goes; Enter then sends `/alpha` with the chip.
#[test]
fn an_arrow_ends_the_note_for_a_swapped_default() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.enter_on_a_default_swapped_unseen();
        h.assert_swapped_default_refused();
        keys(h.cx, "down");
        assert_eq!(
            h.read(|view, _| view.slash_pick()),
            Some(agent_row("alpha")),
            "Down picked `alpha`"
        );
        assert!(!h.has_element(CLEAR_REFUSAL_ID), "the arrow ended the note");
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt_with("/alpha", &["/srv/keep"])]);
    });
}

/// Why: the one end of a swapped default's note that no user action brings: the agent putting back the row the user
/// saw. Once a shown frame draws that row highlighted again, Enter would run what the user aimed at, so the note
/// asking them to choose again no longer holds (R-51AQN); left standing, it would contradict the screen. Nothing the
/// user does asks for the draw that drops it, so the frame going up has to: GPUI draws only a window something
/// changed, and the note once stayed beside the restored row until an unrelated redraw, which an idle session may
/// not make for a long time. The check after the frame goes up therefore reads the last frame the app drew by itself,
/// never a fresh one, since drawing one would hide exactly that.
///
/// Spec: after Enter refused the default the agent swapped before redraw over `/a`, and a frame showing the note over
/// `ant` highlighted went up, the agent lists `alpha` first again. The draw for that still shows the note, as no
/// frame showing `alpha` highlighted again has gone up; once one does, with no key pressed and no frame asked for,
/// the app draws again by itself and the note is gone. Enter then sends `/alpha` with the chip.
#[test]
fn the_agent_restoring_the_seen_default_ends_its_note() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.enter_on_a_default_swapped_unseen();
        h.assert_swapped_default_refused();
        test_support::show_next_frame(h.cx);
        assert_eq!(
            h.read(|view, _| view.presented_highlight("/a")),
            Some(agent_row("ant")),
            "the premise: the note went up over `ant` highlighted, so the frame shown no longer draws `alpha`"
        );
        h.send(DirectAgentOutput::SessionMetaUpdated(SessionMeta {
            commands: vec![command("alpha", None), command("ant", None)],
            ..SessionMeta::default()
        }));
        assert!(
            matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "alpha"),
            "the premise: the live default is `alpha` again"
        );
        // `last_label` reads the frame the restoring update drew, not a fresh one: the note must still be up in it,
        // or the test below could not tell a note that waits for a shown frame from one any draw drops.
        assert_eq!(
            test_support::last_label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
            Some("That command is no longer shown. Choose again."),
            "the premise: no frame showing `alpha` highlighted again has gone up, so the note stands"
        );
        test_support::show_next_frame(h.cx);
        assert_eq!(
            h.read(|view, _| view.presented_highlight("/a")),
            Some(agent_row("alpha")),
            "the premise: a frame drawing `alpha` highlighted again went up"
        );
        assert_eq!(
            test_support::last_label(h.cx, CLEAR_REFUSAL_ID),
            None,
            "the row the user saw is back on screen, so the app drew again by itself and the note went"
        );
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt_with("/alpha", &["/srv/keep"])]);
    });
}

// ---- A row's click and the menu it was pressed in --------------------------------------------------------------------

impl Harness<'_> {
    /// Where the menu row with element id `id` is in a fresh frame.
    fn row_center(&mut self, id: &str) -> gpui::Point<gpui::Pixels> {
        test_support::frame(self.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("{id} was not drawn"))
            .bounds
            .center()
    }

    /// `keep` sent mid-turn and `draft words` in the editor, then replaced whole by a typed `/`, which opens the menu
    /// with Farhelm's `/clear` on top; returns where that row is in the frame shown. The `/` replacing a selection is
    /// one edit Undo takes back, restoring `draft words`.
    fn slash_over_draft_words(&mut self) -> gpui::Point<gpui::Pixels> {
        self.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
        self.choose();
        self.submit("keep");
        assert_eq!(self.sent(), [send_prompt("keep")]);
        self.type_in("draft words");
        test_support::select_all_text(self.cx);
        self.type_in("/");
        assert_eq!(
            self.read(|view, cx| view.draft(cx)).as_deref(),
            Some("/"),
            "the premise: the `/` replaced the draft"
        );
        assert!(self.menu_open(), "the premise: the menu opened");
        test_support::show_next_frame(self.cx);
        self.row_center("direct-agent-slash-clear")
    }

    /// Run `act`, then move the held left button one pixel and release it there, all in one update, so that no frame is
    /// drawn in between. The test harness draws a changed window whenever it settles, but GPUI on a real display draws
    /// only at the next frame request, and a release before then reaches the listeners of the frame drawn before `act`;
    /// that part of the real order this models. It does not model when `act`'s effects land: within one update the
    /// editor's change event and the menu's close wait until the update ends, after the release, where a real display
    /// handles them first. So a test through here exercises the release's comparison of the draft text and its check
    /// that the menu is open as of the release, not the dropping of the press that an edit or close does on a real
    /// display. The move matters after a key: GPUI drops a release that follows a key with no pointer motion between,
    /// and a slight move within the row brings the pointer back into play.
    fn release_right_after(
        &mut self,
        at: gpui::Point<gpui::Pixels>,
        act: impl FnOnce(&mut Window, &mut gpui::App),
    ) {
        let to = gpui::point(at.x + px(1.), at.y);
        self.cx.update(|window, cx| {
            act(window, cx);
            window.dispatch_event(
                gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                    position: to,
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Modifiers::none(),
                }),
                cx,
            );
            window.dispatch_event(
                gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                    button: MouseButton::Left,
                    position: to,
                    modifiers: Modifiers::none(),
                    click_count: 1,
                }),
                cx,
            );
        });
        settle(self.cx);
    }
}

/// Why: the triage of `trailing-slash-release-undo`. GPUI hands a release to the listeners of the frame last drawn, so
/// a press on a menu row, Undo restoring the draft the `/` replaced, and a release before the next frame ran the row of
/// a menu Undo had left: `/clear` then discarded the queue and cleared the draft Undo had just brought back. A click runs
/// only while the menu it was pressed in is open over the same draft (R-51AQN).
///
/// Spec: with `keep` sent and `draft words` replaced by `/`, a press on Farhelm's `/clear` row, then an Undo and a
/// release on the same spot with no frame drawn between them, send nothing: no new conversation, `keep` still on its
/// way, the draft `draft words` and the menu closed.
#[gpui::test]
fn undo_between_press_and_release_cancels_the_click(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let at = h.slash_over_draft_words();
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(
        h.sent().is_empty(),
        "the premise: the press alone runs nothing"
    );
    // Straight to the editor, as its key would go: `Window::dispatch_action` would defer it past the release.
    let editor = h.read(|view, cx| view.composer_focus(cx)).unwrap();
    h.release_right_after(at, |window, cx| {
        let undo = crate::components::EditCommand::Undo.action();
        editor.dispatch_action(&*undo, window, cx);
    });
    assert!(h.sent().is_empty(), "no new conversation");
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("draft words"),
        "Undo's draft stands"
    );
    assert!(!h.menu_open(), "Undo closed the menu");
}

/// Why: the triage decision cancels the click if the menu closed before the release, not only if the draft changed.
/// Escape between a press and its release leaves the draft as it was, so only the menu's closing tells (R-51AQN).
///
/// Spec: with `keep` sent and `draft words` replaced by `/`, a press on Farhelm's `/clear` row, then Escape and a
/// release on the same spot with no frame drawn between them, send nothing: no new conversation, `keep` still on its
/// way, the draft `/` and the menu closed.
#[gpui::test]
fn escape_between_press_and_release_cancels_the_click(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let at = h.slash_over_draft_words();
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(
        h.sent().is_empty(),
        "the premise: the press alone runs nothing"
    );
    h.release_right_after(at, |window, cx| {
        window.dispatch_keystroke(gpui::Keystroke::parse("escape").unwrap(), cx);
    });
    assert!(h.sent().is_empty(), "no new conversation");
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/"));
    assert!(!h.menu_open(), "Escape closed the menu");
}

/// Why: the check that cancels a click across an edit must leave an ordinary click alone: a press and release on a row
/// of the menu still open over the same draft runs that row (R-QHC43, R-51AQN).
///
/// Spec: with `keep` sent and `draft words` replaced by `/`, a press and a release on Farhelm's `/clear` row with
/// nothing in between ask for a new conversation and empty the editor, leaving `keep` on its way.
#[gpui::test]
fn an_ordinary_press_and_release_on_a_row_runs_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let at = h.slash_over_draft_words();
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
}

impl Harness<'_> {
    /// Arm a click at `at` for the first notification that finds the view live. Returns the flag set once it has
    /// clicked, and the subscription that keeps it armed. The view must not be live when this is called, so the click
    /// lands as the next attachment goes live.
    ///
    /// The test harness draws a changed window at the end of every update, and the fake stream's events reach the view
    /// in an update of their own, so a click dispatched after a reattach settles would land on a frame already drawn
    /// for the new attachment. An observer of the view runs inside the delivering update before that draw, while the
    /// window still holds the frame drawn before it, as a real display does until its next frame request.
    fn click_once_live(
        &mut self,
        at: gpui::Point<gpui::Pixels>,
    ) -> (Rc<Cell<bool>>, gpui::Subscription) {
        assert!(
            self.read(|view, _| !view.is_live()),
            "the premise: not live before the click is armed"
        );
        let clicked = Rc::new(Cell::new(false));
        let view = self.view.clone();
        let watch = self.cx.update(|window, cx| {
            let clicked = clicked.clone();
            window.observe(&view, cx, move |view, window, cx| {
                if view.read(cx).is_live() && !clicked.replace(true) {
                    test_support::click_before_redraw(at, window, cx);
                }
            })
        });
        (clicked, watch)
    }

    /// The refused click left everything as it was: nothing sent, `/` in the editor, the menu open. Then, once a frame
    /// shows the menu over the new transcript, an ordinary click on Farhelm's `/clear` row asks for a new conversation
    /// and empties the editor, so the check refuses only clicks on rows drawn over another transcript.
    fn assert_refused_then_clear_runs(&mut self) {
        assert!(
            self.sent().is_empty(),
            "a click on a row drawn over another transcript clears nothing"
        );
        assert_eq!(self.read(|view, cx| view.draft(cx)).as_deref(), Some("/"));
        assert!(
            self.menu_open(),
            "the refused click leaves the menu as it was"
        );
        test_support::show_next_frame(self.cx);
        self.click_row("direct-agent-slash-clear");
        assert_eq!(self.sent(), [(DirectAgentInput::NewConversation, true)]);
        assert_eq!(self.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    }
}

/// Why: the triage of `trailing-clear-stale-click`. A reconnect can bring a new attachment live, its snapshot applied,
/// in one update with no frame drawn, and GPUI hands the pointer to the listeners of the frame last drawn. A reattach
/// leaves the menu open over the same draft, so the draft check passes, and a click on the old frame's `/clear` row
/// cleared the new connection's conversation before its transcript was ever shown. A row's click acts only on the
/// attachment whose transcript its frame showed (R-G9KB0, R-DT3YT), which this pins.
///
/// Spec: idle and attached, with `/` typed and the menu shown, the link drops and the menu is drawn again over the old
/// transcript; then a new attachment goes live, and a click on the `/clear` row, landing in the update that brought it
/// live and so on the frame drawn before, sends nothing and leaves `/` in the editor with the menu open. Once a frame
/// shows the menu again, a click on the same row asks the new attachment for a new conversation and empties the editor.
#[gpui::test]
fn a_click_on_a_row_drawn_before_a_reattach_runs_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let idle = || snapshot(Vec::new(), None, Vec::new());
    h.attach(idle());
    h.choose();
    h.type_in("/");
    assert!(h.menu_open(), "the premise: the menu opened");
    h.fake().drop_proven_link();
    test_support::show_next_frame(h.cx);
    // Measured on the frame the click lands on, so a row the dropped link moved or hid fails here, not silently.
    let at = h.row_center("direct-agent-slash-clear");
    let (clicked, watch) = h.click_once_live(at);
    h.fake().attach();
    h.fake().output(idle());
    h.fake().replay_complete();
    settle(h.cx);
    drop(watch);
    assert!(
        clicked.get(),
        "the premise: the click landed as the new attachment went live"
    );
    h.assert_refused_then_clear_runs();
}

/// Why: a second way into the stale-frame click above (R-G9KB0). The stream announces a new attachment before its
/// snapshot, and the two can arrive in separate updates with a frame drawn between them; that frame still shows the old
/// transcript under the menu. A check keyed on the announced attachment would take its rows for rows drawn over the new
/// conversation, and a click on them once the snapshot brought it live would clear a conversation the user never saw
/// (R-G9KB0).
///
/// Spec: idle and attached, with `/` typed and the menu shown, the link drops and a new attachment is announced, and the
/// menu is drawn before its snapshot; a click on the `/clear` row, landing in the update whose snapshot brings it live,
/// sends nothing and leaves `/` in the editor with the menu open. Once a frame shows the menu again, a click on the same
/// row asks for a new conversation.
#[gpui::test]
fn a_click_on_a_row_drawn_before_the_new_snapshot_runs_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let idle = || snapshot(Vec::new(), None, Vec::new());
    h.attach(idle());
    h.choose();
    h.type_in("/");
    h.fake().drop_proven_link();
    settle(h.cx);
    h.fake().attach();
    h.fake().announce();
    test_support::show_next_frame(h.cx);
    // This frame was drawn after the view learned of the new attachment and before its snapshot.
    assert!(
        h.read(|view, _| view.awaiting_snapshot()),
        "the premise: the new attachment was announced and its snapshot is awaited"
    );
    let at = h.row_center("direct-agent-slash-clear");
    let (clicked, watch) = h.click_once_live(at);
    h.fake().output(idle());
    h.fake().replay_complete();
    settle(h.cx);
    drop(watch);
    assert!(
        clicked.get(),
        "the premise: the click landed as the new attachment went live"
    );
    h.assert_refused_then_clear_runs();
}

/// Why: a press can begin before the reconnect and end after it. GPUI keeps a press pending across frames that draw the
/// same row and fires the click from the frame drawn at the release, so a press on a row drawn over one conversation,
/// held through a reconnect to the release over the next, would run on a conversation the user had not seen when they
/// pressed. The connection is recorded at the press, like the draft (R-51AQN, R-G9KB0).
///
/// Spec: idle and attached, with `/` typed and the menu shown, a press on the `/clear` row, then the link dropping and a
/// new attachment going live with the menu drawn over its transcript, then the release on that row, send nothing and
/// leave `/` in the editor with the menu open. A fresh click on the row then asks for a new conversation.
#[gpui::test]
fn a_press_held_through_a_reattach_runs_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let idle = || snapshot(Vec::new(), None, Vec::new());
    h.attach(idle());
    h.choose();
    h.type_in("/");
    test_support::show_next_frame(h.cx);
    let at = h.row_center("direct-agent-slash-clear");
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.fake().attach();
    h.fake().output(idle());
    h.fake().replay_complete();
    test_support::show_next_frame(h.cx);
    assert!(
        h.read(|view, _| view.is_live()),
        "the premise: live on the new attachment, drawn over its transcript"
    );
    // Without this, a press the reattach had already cancelled would pass the test for the wrong reason.
    assert!(
        h.read(|view, _| view.slash_press_on_record()),
        "the premise: the press is still on record for its release"
    );
    let at = h.row_center("direct-agent-slash-clear");
    h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    // Only a release reaching the row's click, an edit, or the menu opening or closing drops the press; the draft and
    // menu checks below rule out the others, so this shows the click arrived and the connection check refused it.
    assert!(
        !h.read(|view, _| view.slash_press_on_record()),
        "the release reached the row's click and used up the press"
    );
    h.assert_refused_then_clear_runs();
}

/// Why: a third way into the stale-frame click above (R-G9KB0). A protocol fault ends the stream and the view opens a
/// new one, whose attachments are numbered from 1 again, so the first attachment after a fault carries the same number
/// as the one the menu was drawn over before it. A check keyed on the stream's attachment number would take the old
/// frame's rows for rows drawn over the new conversation; the view's count of applied snapshots never repeats
/// (R-G9KB0).
///
/// Spec: idle and attached on the first attachment, with `/` typed and the menu shown, an undecodable message faults
/// the stream and the menu is drawn again over the old transcript; after the first rung a new stream opens and its
/// first attachment goes live, and a click on the `/clear` row, landing in the update that brought it live, sends
/// nothing and leaves `/` in the editor with the menu open. Once a frame shows the menu again, a click on the same row
/// asks for a new conversation.
#[gpui::test]
fn a_click_on_a_row_drawn_before_a_fault_restart_runs_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let idle = || snapshot(Vec::new(), None, Vec::new());
    h.attach(idle());
    h.choose();
    h.type_in("/");
    let drawn_over = h.read(|view, _| view.attachment());
    h.undecodable();
    test_support::show_next_frame(h.cx);
    let at = h.row_center("direct-agent-slash-clear");
    let (clicked, watch) = h.click_once_live(at);
    h.restart_after(1, RUNGS[0]);
    h.fake().attach();
    h.fake().output(idle());
    h.fake().replay_complete();
    settle(h.cx);
    drop(watch);
    assert!(
        clicked.get(),
        "the premise: the click landed as the restarted stream's first attachment went live"
    );
    assert_eq!(
        h.read(|view, _| view.attachment()),
        drawn_over,
        "the premise: the restarted stream's first attachment has the stamp the menu was drawn over"
    );
    h.assert_refused_then_clear_runs();
}

/// Why: the triage decision binds a click to the row it was pressed on, not to the spot under the pointer. The agent can
/// replace its rows while the button is held, with the menu still open over the same draft, so neither of the release
/// checks above catches it; a row that slid under the pointer was never pressed, and running it would set a value the
/// user never pointed at. GPUI keeps a pending press in state keyed by the element's id, and a row's id names what it
/// shows (R-SAMRN), so this pins that pairing against an id that drifts toward position or display text (R-51AQN).
///
/// Spec: with models `a` (current), `b` and `c` and `/model ` typed, a press on `b`'s row, then the agent replacing `b`
/// with `d`, shown under the same name `B` and drawn in `b`'s place, then a release on the same spot, set no value and
/// leave `/model ` in the editor with the menu open; a fresh press and release there then set `d`.
#[gpui::test]
fn a_row_that_replaced_the_pressed_one_is_not_run(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let models = |choices: &[(&str, &str)]| SessionMeta {
        config_options: vec![option("model", ConfigCategory::Model, "a", choices)],
        ..SessionMeta::default()
    };
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        models(&[("a", "A"), ("b", "B"), ("c", "C")]),
    ));
    h.choose();
    h.type_in("/model ");
    test_support::show_next_frame(h.cx);
    let at = h.row_center("direct-agent-slash-choice-b");
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    h.send(DirectAgentOutput::SessionMetaUpdated(models(&[
        ("a", "A"),
        ("d", "B"),
        ("c", "C"),
    ])));
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.row_center("direct-agent-slash-choice-d"),
        at,
        "the premise: `d` is drawn where `b` was pressed"
    );
    h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(h.sent().is_empty(), "no value was set");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/model ")
    );
    assert!(h.menu_open(), "the menu stays open");
    // The control: the spot itself takes a click, so the release above ran nothing because of whose press it was.
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.sent(), [set_config("model", "d")]);
}

impl Harness<'_> {
    /// `keep` sent mid-turn and `/cl` typed, with the frame listing Farhelm's `/clear` shown, then a press on that row;
    /// returns where it was pressed.
    fn press_clear_under_cl(&mut self) -> gpui::Point<gpui::Pixels> {
        self.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
        self.choose();
        self.submit("keep");
        assert_eq!(self.sent(), [send_prompt("keep")]);
        self.type_in("/cl");
        test_support::show_next_frame(self.cx);
        let at = self.row_center("direct-agent-slash-clear");
        self.cx
            .simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        settle(self.cx);
        assert!(
            self.sent().is_empty(),
            "the premise: the press alone runs nothing"
        );
        at
    }
}

/// Why: the reviews of this change. An edit that leaves the menu open redraws `/clear` with the same id, and GPUI keeps
/// a press pending across that redraw and hands the release to the new frame, so checking the draft that frame was
/// drawn for let a press, an edit, a redraw and a release run `/clear`. The click is bound to the draft it was pressed
/// over (R-51AQN).
///
/// Spec: with `keep` sent and `/cl` typed, a press on Farhelm's `/clear` row, then typing `e` (the menu still open and
/// still listing `/clear`), a frame shown, and a release on `/clear` where that frame draws it, send nothing: `keep`
/// still on its way and the draft `/cle`.
#[gpui::test]
fn an_edit_and_a_redraw_between_press_and_release_cancel_the_click(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.press_clear_under_cl();
    keys(h.cx, "e");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/cle"),
        "the premise: the edit landed while the button was held"
    );
    assert!(h.menu_open(), "the premise: the menu stayed open");
    test_support::show_next_frame(h.cx);
    let now = h.row_center("direct-agent-slash-clear");
    h.release_right_after(now, |_, _| {});
    assert!(h.sent().is_empty(), "no new conversation");
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/cle"));
}

/// Why: comparing the draft's text alone would let an edit and its undoing between press and release through, though
/// the user changed the menu under the held button; any edit drops the press (R-51AQN: editing the draft in between
/// cancels the press).
///
/// Spec: with `keep` sent and `/cl` typed, a press on Farhelm's `/clear` row, then typing `e` and Backspace (back to
/// `/cl`), a frame shown, and a release on `/clear`, send nothing: `keep` still on its way and the draft `/cl`.
#[gpui::test]
fn an_edit_undone_before_the_release_still_cancels_the_click(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let at = h.press_clear_under_cl();
    keys(h.cx, "e");
    keys(h.cx, "backspace");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/cl"),
        "the premise: the draft is the text it was pressed over"
    );
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.row_center("direct-agent-slash-clear"),
        at,
        "the premise: `/clear` is drawn where it was pressed"
    );
    h.release_right_after(at, |_, _| {});
    assert!(h.sent().is_empty(), "no new conversation");
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/cl"));
}

/// Why: the gate review of this change. The refusal of an unseen arrow pick is for a row the agent withdrew; a live
/// pick whose menu ran out of room before any frame showed it highlighted is a hidden pick, which Enter refuses only in
/// the hidden-menu cases (the agent's `/clear`, or Farhelm's `/clear` in place of another pick) and otherwise treats as
/// a closed menu (R-51AQN). Refusing it would also ask the user to choose again in a menu the arrows cannot reach.
///
/// Spec: from the three rows shown with Down on `clean`, a Down that beats the next shown frame picks the live
/// `cleanup`, and the pane shrinks until the menu is not drawn, with no frame shown in between; Enter then reads the
/// draft as with the menu closed: `/cl` sent as a prompt, no new conversation, no refusal.
#[test]
fn an_unseen_live_pick_in_a_hidden_menu_is_no_withdrawn_pick() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.clean_picked_over_three_shown_rows();
        assert!(h.editor_focused(), "the premise: the keys reach the editor");
        h.cx.simulate_keystrokes("down");
        settle(h.cx);
        assert!(
            matches!(h.highlighted(), Some(super::slash::Entry::Agent { name, .. }) if name.raw() == "cleanup"),
            "the premise: Down picked the live `cleanup`"
        );
        let anchor = test_support::bounds(h.cx, super::slash::ANCHOR_ID);
        let below = PANE.1 - f32::from(anchor.top());
        h.resize(below + 40.);
        assert!(
            !test_support::drawn(h.cx, super::slash::MENU_ID),
            "the premise: the menu is hidden for want of room"
        );
        assert!(h.menu_open(), "the premise: hidden, not closed");
        assert_eq!(
            h.read(|view, _| view.presented_highlight("/cl")),
            Some(agent_row("clean")),
            "the premise: no shown frame drew `cleanup` highlighted"
        );
        h.cx.simulate_keystrokes("enter");
        settle(h.cx);
        assert_eq!(
            h.sent(),
            [send_prompt_with("/cl", &["/srv/keep"])],
            "the agent's command, as a prompt"
        );
        assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/cl"]);
        assert!(!h.has_element(CLEAR_REFUSAL_ID), "no refusal");
    });
}

/// The choice still exists when a question and the editor's chips leave no room for the menu. Enter must refuse the
/// hidden choice until dismissal, then send what Tab completed, the agent's own `/clear`, as a prompt (with the chip),
/// never Farhelm's `/clear` and never an answer to the question (R-51AQN).
#[test]
fn a_hidden_agent_clear_never_runs_the_builtin() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.complete_agent_clear();
        let ask = three_way_ask("waiting", None);
        h.send(DirectAgentOutput::PermissionRequested(ask.clone()));
        assert_eq!(h.menu_rows().len(), 2);
        let anchor = test_support::bounds(h.cx, super::slash::ANCHOR_ID);
        let below = PANE.1 - f32::from(anchor.top());
        h.resize(below + 40.);
        assert!(!test_support::drawn(h.cx, super::slash::MENU_ID));
        assert!(
            matches!(h.highlighted(), Some(super::slash::Entry::Agent {name, ..}) if name.raw() == "clear")
        );
        h.check_stale_clear("/clear");
        assert_eq!(
            h.read(|view, _| view.transcript().ask().cloned()),
            Some(ask.clone())
        );
        keys(h.cx, "escape");
        assert!(!h.menu_open());
        keys(h.cx, "enter");
        assert_eq!(
            h.sent(),
            [send_prompt_with("/clear", &["/srv/keep"])],
            "it goes as a prompt"
        );
        assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/clear"]);
        assert_eq!(
            h.read(|view, _| view.transcript().ask().cloned()),
            Some(ask)
        );
        assert!(
            h.read(|view, _| view.chips()).is_empty(),
            "the chip went with the prompt"
        );
        assert!(!h.has_element(CLEAR_REFUSAL_ID));
        assert!(h.editor_focused());
    });
}

/// Why: a gate review found that a menu an edit reopens over a completed agent `clear` decided Enter by whether it was
/// drawn; the fix makes the reopened menu's pick the completed command, and this pins the hidden case, which must
/// follow the hidden-pick refusal rather than run either `/clear` (R-51AQN).
///
/// Spec: with `keep` sent, a chip attached and the agent's `clear` completed by Tab, a space and a Backspace open the
/// menu again over `/clear`; with no room to draw it, two Enters send nothing, keep the draft and chip and say the
/// command is no longer shown; after Escape, Enter sends the agent's prompt `/clear`.
#[test]
fn a_hidden_menu_reopened_over_a_completed_agent_clear_refuses_until_dismissed() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.complete_agent_clear();
        h.type_in(" ");
        keys(h.cx, "backspace");
        assert!(
            h.menu_open(),
            "the premise: the Backspace opened the menu again"
        );
        let anchor = test_support::bounds(h.cx, super::slash::ANCHOR_ID);
        h.resize(PANE.1 - f32::from(anchor.top()) + 40.);
        assert!(!test_support::drawn(h.cx, super::slash::MENU_ID));
        h.check_stale_clear("/clear");
        keys(h.cx, "escape");
        assert!(!h.menu_open());
        keys(h.cx, "enter");
        assert_eq!(
            h.sent(),
            [send_prompt_with("/clear", &["/srv/keep"])],
            "it goes as a prompt"
        );
        assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/clear"]);
    });
}

impl Harness<'_> {
    /// Make the view inert and live again, drawing a frame each way, as losing and regaining the host's link does under
    /// its unavailable card: the inert frame draws no editor, so the slash-command menu's anchor goes and the layer
    /// manager closes the menu with it, which nobody dismissed. The queue and the draft are checked to survive the
    /// round trip, since a reconnect is no reason to send or drop either.
    fn lose_and_regain_the_link(&mut self) {
        let queued = self.read(|view, _| view.in_flight());
        let draft = self.read(|view, cx| view.draft(cx));
        let view = self.view.clone();
        self.cx
            .update(|_, cx| view.update(cx, |view, cx| view.set_inert(true, cx)));
        settle(self.cx);
        test_support::redraw(self.cx);
        assert!(
            !self.menu_open(),
            "the premise: the menu closed with the editor"
        );
        self.cx
            .update(|_, cx| view.update(cx, |view, cx| view.set_inert(false, cx)));
        settle(self.cx);
        test_support::redraw(self.cx);
        assert!(!self.menu_open(), "nothing opened the menu again");
        assert_eq!(self.read(|view, _| view.in_flight()), queued);
        assert_eq!(self.read(|view, cx| view.draft(cx)), draft);
    }

    /// Two Enters over a pick the menu lost to such a close send nothing and keep the draft, its chip and the queued
    /// prompt, saying the command is no longer shown: the hidden-pick refusal, with the menu closed.
    fn check_lost_clear(&mut self, draft: &str) {
        assert!(
            self.editor_focused(),
            "the premise: Enter reaches the editor"
        );
        keys(self.cx, "enter enter");
        assert!(self.sent().is_empty());
        assert_eq!(self.read(|view, _| view.in_flight()), ["keep"]);
        assert_eq!(self.read(|view, _| view.chips()), ["/srv/keep"]);
        assert_eq!(self.read(|view, cx| view.draft(cx)).as_deref(), Some(draft));
        assert_eq!(
            test_support::label(self.cx, CLEAR_REFUSAL_ID).as_deref(),
            Some("That command is no longer shown. Choose again.")
        );
        assert!(self.editor_focused());
    }
}

/// Why: a review found that losing and regaining the host turned the user's pick into a discard. The menu closes with
/// the editor when the surface goes inert, and that close was recorded as the user's dismissal, after which Enter read
/// `/clear` as Farhelm's `/clear` and discarded the queue, although the user had picked the agent's `/clear` (R-51AQN:
/// automatic closure is no dismissal by the user).
///
/// Spec: with a turn running, `keep` sent, a chip attached and the agent's `clear` picked with Down over the draft
/// `/clear`, the view going inert and live again leaves the menu closed; two Enters then send nothing, keep the draft
/// and chip and say the command is no longer shown. An edit is the fresh choice: after Backspace and `r` the menu is
/// open again on its default row, Farhelm's `/clear`, and Enter runs it, asking for a new conversation.
#[gpui::test]
fn a_pick_lost_with_the_link_never_falls_back_to_clear(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.pick_agent_command("clear", "/clear");
    h.lose_and_regain_the_link();
    h.check_lost_clear("/clear");

    keys(h.cx, "backspace");
    assert!(
        !h.has_element(CLEAR_REFUSAL_ID),
        "the edit retired the refusal"
    );
    h.type_in("r");
    assert!(h.menu_open(), "the premise: the edit opened the menu again");
    assert_eq!(
        h.highlighted(),
        Some(super::slash::Entry::Builtin(super::slash::Builtin::Clear))
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
}

/// Why: Down alone can pick the agent's `/clear` while the draft still says `/cl`; a pick lost with the link must not
/// send that fragment and its chip as a prompt either (R-51AQN).
///
/// Spec: with a turn running, `keep` sent, a chip attached and the agent's `clear` picked with Down over the draft
/// `/cl`, the view going inert and live again leaves two Enters sending nothing, keeping the draft and chip and saying
/// the command is no longer shown.
#[gpui::test]
fn a_fragment_over_a_pick_lost_with_the_link_is_never_sent(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.pick_agent_command("clear", "/cl");
    h.lose_and_regain_the_link();
    h.check_lost_clear("/cl");
}

/// Why: the triage report this guards against: after Tab completes the agent's `/clear`, losing and regaining the
/// host must not turn Enter into Farhelm's `/clear`. Tab's record already survived any close; this pins that the lost
/// pick (the completed command itself) does not turn that into a refusal either, since Enter then runs exactly what the
/// user picked (R-51AQN, R-P8XKC).
///
/// Spec: with a turn running, `keep` sent, a chip attached and the agent's `clear` completed by Tab over `/cl` (the
/// menu still open on it), the view going inert and live again leaves the menu closed, and Enter sends the agent's
/// prompt `/clear` with the chip, runs no new conversation and shows no refusal.
#[gpui::test]
fn a_completed_agent_clear_lost_with_the_link_still_goes_to_the_agent(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.complete_agent_clear();
    assert!(h.menu_open(), "the premise: the menu is open on the pick");
    h.lose_and_regain_the_link();
    assert_eq!(
        h.read(|view, cx| view.lost_pick(cx)),
        Some(agent_clear_row()),
        "the premise: the close lost the pick, which the record then outranks"
    );
    assert!(h.editor_focused(), "the premise: Enter reaches the editor");
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt_with("/clear", &["/srv/keep"])],
        "it goes as a prompt"
    );
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/clear"]);
    assert!(
        h.read(|view, _| view.chips()).is_empty(),
        "the chip went with the prompt"
    );
    assert!(!h.has_element(CLEAR_REFUSAL_ID));
}

/// Why: the fix for picks lost with the link tells that close from the user's own by whether the editor is still
/// drawn. This pins the other side, so a regression that took every close for a lost pick (refusing where the user
/// dismissed the menu on purpose) fails: Escape stays a dismissal, after which Enter reads the draft (R-51AQN).
///
/// Spec: with a turn running, `keep` sent, a chip attached and the agent's `clear` picked with Down over the draft
/// `/clear`, Escape closes the menu, and Enter then runs Farhelm's `/clear`: a new conversation, no refusal.
#[gpui::test]
fn escape_over_a_pick_is_still_a_dismissal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.pick_agent_command("clear", "/clear");
    keys(h.cx, "escape");
    assert!(!h.menu_open());
    assert!(h.editor_focused(), "the premise: Enter reaches the editor");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep"]);
    assert!(!h.has_element(CLEAR_REFUSAL_ID));
}

/// The menu row id of the agent's own `clear` command, as a lost or kept pick names it.
fn agent_clear_row() -> gpui::SharedString {
    format!("{}-command-clear", super::slash::MENU_ID).into()
}

/// Why: a gate review found that a pick outlived neither kind of view made again. Switching to another session and
/// back, or the pane's recovery card standing in for the surface, builds a new view whose menu is closed; it kept the
/// draft but not the pick, so Enter read `/clear` as Farhelm's `/clear` and started a new conversation although the
/// user had picked the agent's `/clear`. The kept draft now carries the pick, and the new view treats it as one a
/// closure lost (R-51AQN, R-F8PMQ).
///
/// Spec: with the agent advertising `clear`, a chip attached and the agent's `clear` picked with Down over the draft
/// `/clear` (the menu open on it), a new view for the same session opens on `/clear` and the chip with its menu closed
/// and that row as its lost pick; two Enters send nothing, keep the draft and chip and say the command is no longer
/// shown. An edit is the fresh choice: Backspace and `r` open the menu on its default, Farhelm's `/clear`, which Enter
/// runs.
#[gpui::test]
fn a_view_made_again_keeps_the_menus_pick(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        meta.clone(),
    ));
    h.choose();
    h.attach_file(real_file(), "/srv/keep");
    h.type_in("/clear");
    keys(h.cx, "down");
    assert_eq!(
        h.highlighted().as_ref().map(super::slash::row_id),
        Some(agent_clear_row()),
        "the premise: Down picked the agent's row"
    );
    h.remount();
    h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
    h.choose();
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
    assert!(!h.menu_open(), "the premise: the new view's menu is closed");
    assert_eq!(
        h.read(|view, cx| view.lost_pick(cx)),
        Some(agent_clear_row())
    );
    assert!(h.editor_focused());
    keys(h.cx, "enter enter");
    assert!(h.sent().is_empty());
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
    assert_eq!(
        test_support::label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
        Some("That command is no longer shown. Choose again.")
    );

    // The restored draft's cursor is not at its end, so go there before the edit.
    keys(h.cx, "end backspace");
    h.type_in("r");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
    assert!(h.menu_open(), "the premise: the edit opened the menu again");
    assert_eq!(h.read(|view, cx| view.lost_pick(cx)), None);
    assert_eq!(
        h.highlighted(),
        Some(super::slash::Entry::Builtin(super::slash::Builtin::Clear))
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
}

impl Harness<'_> {
    /// An idle agent advertising its own `clear`, a chip attached and the menu open over `draft` with the agent's
    /// `clear` picked with Down: the start of the view-made-again tests, where nothing is queued, so a wrongly read
    /// draft shows as a new conversation started.
    fn idle_agent_clear_pick(&mut self, draft: &str) -> SessionMeta {
        let mut meta = settings();
        meta.commands.push(command("clear", None));
        self.attach(advertising(
            snapshot(Vec::new(), None, Vec::new()),
            meta.clone(),
        ));
        self.choose();
        self.attach_file(real_file(), "/srv/keep");
        self.type_in(draft);
        keys(self.cx, "down");
        assert_eq!(
            self.highlighted().as_ref().map(super::slash::row_id),
            Some(agent_clear_row()),
            "the premise: Down picked the agent's row"
        );
        meta
    }

    /// Make the view again for the same session and attach it to an agent advertising `meta`, as a switch to another
    /// session and back does.
    fn remount_advertising(&mut self, meta: SessionMeta) {
        self.remount();
        self.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
        self.choose();
    }
}

/// Why: a gate review found that Ctrl+C kept the draft it emptied while the menu was still open, so the kept draft
/// carried the agent's `clear` as a pick over nothing; after a view made again, Enter on the chips alone (a prompt) was
/// refused as a command no longer shown. A pick only stands over a draft that asks for the menu (R-51AQN, R-F8PMQ).
///
/// Spec: with the agent's `clear` picked with Down over `/cl` and a chip attached, Ctrl+C empties the editor and keeps
/// the chip; a new view for the session opens on the chip with no lost pick, and Enter sends the chip as a prompt with
/// no refusal.
#[gpui::test]
fn ctrl_c_leaves_no_pick_over_the_draft_it_empties(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let meta = h.idle_agent_clear_pick("/cl");
    keys(h.cx, "ctrl-c");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
    h.remount_advertising(meta);
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/keep"]);
    assert_eq!(h.read(|view, cx| view.lost_pick(cx)), None);
    assert!(h.editor_focused());
    keys(h.cx, "enter");
    assert!(!h.has_element(CLEAR_REFUSAL_ID));
    assert_eq!(
        h.sent(),
        [(
            DirectAgentInput::SendPrompt {
                text: String::new(),
                attachments: vec!["/srv/keep".into()],
            },
            true
        )],
        "the chip went as a prompt"
    );
    assert!(h.read(|view, _| view.chips()).is_empty());
}

/// Why: a gate review found that a dismissal never reached the kept draft, which still carried the arrow pick, so a
/// view made again after Escape refused where the same view would have read the draft: an ordinary dismissal changed by
/// a session switch (R-51AQN: Escape ends the pick).
///
/// Spec: with the agent's `clear` picked with Down over `/clear`, Escape closes the menu; a new view for the session
/// opens on `/clear` with no lost pick, and Enter runs Farhelm's `/clear`.
#[gpui::test]
fn escape_then_a_view_made_again_is_still_a_dismissal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let meta = h.idle_agent_clear_pick("/clear");
    keys(h.cx, "escape");
    assert!(!h.menu_open());
    // The boundary under test: the old view learns of the dismissal, and keeps the draft without the pick, only when
    // it next draws.
    test_support::redraw(h.cx);
    h.remount_advertising(meta);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
    assert_eq!(h.read(|view, cx| view.lost_pick(cx)), None);
    assert!(h.editor_focused(), "the premise: Enter reaches the editor");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert!(!h.has_element(CLEAR_REFUSAL_ID));
}

/// Why: a history walk replaces the draft without an edit and its way back restores it; a pick lost over that draft
/// must come back with it, or Enter after Up and Down would read `/clear` as Farhelm's `/clear` (R-51AQN).
///
/// Spec: with a turn running, `keep` sent before, a chip attached and the agent's `clear` picked with Down over
/// `/clear` and lost with the link, Up shows `keep` and Down returns to `/clear`; two Enters then send nothing, keep
/// the draft and chip and say the command is no longer shown.
#[gpui::test]
fn a_history_walk_brings_a_lost_pick_back_with_the_draft(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.pick_agent_command("clear", "/clear");
    h.lose_and_regain_the_link();
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("keep"),
        "the premise: Up walked to the sent prompt"
    );
    keys(h.cx, "down");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/clear"),
        "the premise: Down walked back to the draft"
    );
    assert_eq!(
        h.read(|view, cx| view.lost_pick(cx)),
        Some(agent_clear_row())
    );
    h.check_lost_clear("/clear");
}

/// Why: a history walk sets a lost pick aside with the draft it was lost over, and the lost pick names only the text it
/// was picked over. A recalled prompt can read exactly like that draft; were the pick not set aside, the recalled
/// prompt would meet a pick the user never made over it and Enter would refuse a plain resend (R-51AQN, R-P8XKC).
///
/// Spec: with a turn running, the prompt `/cl` sent before (the menu dismissed), a chip attached and the agent's
/// `clear` picked with Down over a new draft `/cl` and lost with the link, Up recalls the sent `/cl` with no lost pick
/// over it; Enter sends it again, with the chip, and shows no refusal.
#[gpui::test]
fn a_recalled_prompt_reading_like_the_draft_never_meets_its_lost_pick(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.attach(advertising(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        meta,
    ));
    h.choose();
    h.type_in("/cl");
    keys(h.cx, "escape enter");
    assert_eq!(h.sent(), [send_prompt("/cl")]);
    assert_eq!(
        h.read(|view, _| view.in_flight()),
        ["/cl"],
        "the premise: the dismissed `/cl` went as a prompt"
    );
    h.attach_file(real_file(), "/srv/keep");
    h.type_in("/cl");
    keys(h.cx, "down");
    assert_eq!(
        h.highlighted().as_ref().map(super::slash::row_id),
        Some(agent_clear_row()),
        "the premise: Down picked the agent's row"
    );
    h.lose_and_regain_the_link();
    assert_eq!(
        h.read(|view, cx| view.lost_pick(cx)),
        Some(agent_clear_row()),
        "the premise: the close lost the pick over `/cl`"
    );
    keys(h.cx, "up");
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/cl"),
        "the premise: Up recalled the sent `/cl`"
    );
    assert_eq!(h.read(|view, cx| view.lost_pick(cx)), None);
    assert!(h.editor_focused(), "the premise: Enter reaches the editor");
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt_with("/cl", &["/srv/keep"])],
        "it goes as a prompt"
    );
    assert_eq!(h.read(|view, _| view.in_flight()), ["/cl", "/cl"]);
    assert!(!h.has_element(CLEAR_REFUSAL_ID));
}

/// Why: when the agent withdraws a Tab-completed command that a closure also lost, Enter refuses; advertising it again
/// must retire that refusal without an edit, since Enter then sends exactly the completed command (R-51AQN). The
/// refusal's retirement and Enter share one conflict test, and a gate review found they had disagreed.
///
/// Spec: with a turn running, `keep` sent, a chip attached and the agent's `clear` completed by Tab and lost with the
/// link, the agent withdrawing `clear` makes Enter send nothing and say the command is no longer shown; advertised
/// again, the refusal goes, and Enter sends `/clear` as a prompt.
#[gpui::test]
fn a_lost_completed_command_advertised_again_retires_the_refusal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.complete_agent_clear();
    h.lose_and_regain_the_link();
    h.send(DirectAgentOutput::SessionMetaUpdated(settings()));
    h.check_lost_clear("/clear");
    let mut meta = settings();
    meta.commands.push(command("clear", None));
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    assert!(!h.has_element(CLEAR_REFUSAL_ID), "the refusal went");
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [send_prompt_with("/clear", &["/srv/keep"])],
        "it goes as a prompt"
    );
    assert_eq!(h.read(|view, _| view.in_flight()), ["keep", "/clear"]);
}

// ---- Startup, the ready cue and a closed agent ---------------------------------------------------------------------

/// `snapshot` naming `run` as the run it shows, as a replacement's snapshot (or one that cannot name its run) does.
fn of_run(run: FailedRun, snapshot: DirectAgentOutput) -> DirectAgentOutput {
    let DirectAgentOutput::Snapshot(mut snapshot) = snapshot else {
        panic!("of_run() takes a snapshot");
    };
    snapshot.run = run;
    DirectAgentOutput::Snapshot(snapshot)
}

/// `snapshot` with the agent in `phase`, as a snapshot taken while it starts, failed or lost its stream says.
fn in_phase(phase: DirectAgentPhase, snapshot: DirectAgentOutput) -> DirectAgentOutput {
    let DirectAgentOutput::Snapshot(mut snapshot) = snapshot else {
        panic!("in_phase() takes a snapshot");
    };
    snapshot.phase = phase;
    DirectAgentOutput::Snapshot(snapshot)
}

/// A live move of the agent to `phase`.
fn phase_changed(phase: DirectAgentPhase) -> DirectAgentOutput {
    DirectAgentOutput::PhaseChanged { phase }
}

/// A checkout-preparation notice: what a clone or a spare's update printed before the agent took over its pipes.
fn checkout_prep(text: &str) -> DirectAgentOutput {
    DirectAgentOutput::Notice {
        kind: NoticeKind::CheckoutPrep,
        text: text.into(),
    }
}

impl Harness<'_> {
    /// Whether a fresh frame paints `text` as one of its strings.
    fn paints(&mut self, text: &str) -> bool {
        self.painted().0.iter().any(|painted| painted == text)
    }

    /// The accessibility role and name a fresh frame gives the element under `id`, as assistive technology sees it, or
    /// `None` when nothing under `id` was drawn. GPUI exposes an element only when it has an id and a role, so a line
    /// drawn as a bare string under an id reads as `Some((None, None))` here: drawn, but invisible to a screen reader.
    fn exposed(&mut self, id: &str) -> Option<(Option<gpui::Role>, Option<String>)> {
        test_support::frame(self.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .map(|node| (node.role, node.label.map(|label| label.to_string())))
    }

    /// Every string a fresh frame paints inside the turn header, joined in draw order: what a sighted user reads there.
    fn header_painted(&mut self) -> String {
        let nodes = test_support::frame(self.cx);
        crate::session_list::tests::texts_within(&nodes, TURN_HEADER_ID)
            .into_iter()
            .map(|text| text.text.to_string())
            .collect()
    }

    /// The first reply row (`line N`) a fresh frame draws wholly inside the transcript, by its name, and its top.
    fn first_line_seen(&mut self) -> (String, gpui::Pixels) {
        let nodes = test_support::frame(self.cx);
        let region = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(super::view::TRANSCRIPT_ID))
            .expect("the transcript is drawn")
            .bounds;
        nodes
            .into_iter()
            .filter_map(|node| Some((node.label?.to_string(), node.bounds)))
            .find(|(label, bounds)| label.starts_with("line ") && bounds.top() >= region.top())
            .map(|(label, bounds)| (label, bounds.top()))
            .expect("a reply row is in view")
    }

    /// Whether a fresh frame draws the `Agent ready` row, by its painted words or its accessible name.
    fn shows_ready_cue(&mut self) -> bool {
        let (texts, labels) = self.painted();
        texts.iter().chain(&labels).any(|text| text == READY_TEXT)
    }
}

/// Why: R-0STE1. Before this, nothing told a user whether an agent had started: the transcript showed only dim
/// notices, and a prompt typed too early went nowhere visible. The header and the editor's `›` are where the user's
/// eyes already are, so they carry the startup phase, and the move to ready has to be a change the user can see.
///
/// Spec: before any snapshot the header reads `connecting…` and the `›` is dim; a snapshot taken while the agent
/// starts makes it `◐ starting…`, the `›` still dim and no `Agent ready` row; the agent becoming ready makes it
/// `● ready`, the `›` takes the prompt tone, and the `Agent ready` row is drawn.
#[gpui::test]
fn the_header_and_gutter_show_the_agent_starting_then_ready(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    settle(h.cx);
    assert!(h.paints(&HEADER_CONNECTING.shown()), "{:?}", h.painted().0);
    assert_eq!(h.read(|view, _| view.prompt_gutter_tone()), Tone::Dim);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    assert!(h.paints(&HEADER_STARTING.shown()), "{:?}", h.painted().0);
    assert!(!h.paints(&HEADER_CONNECTING.shown()));
    assert_eq!(h.read(|view, _| view.prompt_gutter_tone()), Tone::Dim);
    assert!(!h.shows_ready_cue(), "no ready cue while starting");
    assert!(
        h.has_element(COMPOSER_ID),
        "the editor takes a draft already"
    );
    h.send(phase_changed(DirectAgentPhase::Ready));
    assert!(h.paints(&HEADER_READY.shown()), "{:?}", h.painted().0);
    assert!(!h.paints(&HEADER_STARTING.shown()));
    assert_eq!(h.read(|view, _| view.prompt_gutter_tone()), Tone::Prompt);
    assert!(h.shows_ready_cue());
}

/// Why: R-R6TZG. The header was drawn as bare strings, which GPUI gives no accessibility node, so a screen reader user
/// could not tell whether the agent was still connecting, starting or ready, or how far its turn and plan had got. The
/// name leaves out what is display only: the state's glyph, which a screen reader would read out as a shape, and the
/// running turn's elapsed time, which ticks every second and would have a screen reader re-read the header each second.
///
/// Spec: before any snapshot the header is a label named `connecting…` and the catch-up placeholder is a status named
/// with its drawn words; a snapshot taken while the agent starts draws the header `◐ starting…`, names it `starting…`,
/// and the placeholder is gone; the agent becoming ready names it `ready`; turn 1 running with a plan one step of two
/// done names it `turn 1 · working · plan 1/2`, while it draws that turn's elapsed time too; two seconds later the
/// drawn header has changed and its name has not; turn 1 finishing names it `turn 1 done · plan 1/2`.
#[gpui::test]
fn the_startup_header_and_catch_up_line_reach_assistive_technology(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    settle(h.cx);
    assert_eq!(
        h.exposed(TURN_HEADER_ID),
        Some((
            Some(gpui::Role::Label),
            Some(HEADER_CONNECTING.words.to_owned())
        ))
    );
    assert_eq!(
        h.exposed(CONNECTING_ID),
        Some((Some(gpui::Role::Status), Some(CONNECTING_TEXT.to_owned())))
    );
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    assert_eq!(
        h.header_painted(),
        "◐ starting…",
        "the premise: the glyph is drawn"
    );
    assert_eq!(
        h.exposed(TURN_HEADER_ID),
        Some((Some(gpui::Role::Label), Some("starting…".to_owned())))
    );
    assert_eq!(h.exposed(CONNECTING_ID), None, "caught up");
    h.send(phase_changed(DirectAgentPhase::Ready));
    assert_eq!(
        h.exposed(TURN_HEADER_ID),
        Some((Some(gpui::Role::Label), Some(HEADER_READY.words.to_owned())))
    );
    h.send(turn_one_started());
    h.send(DirectAgentOutput::PlanUpdated {
        entries: vec![
            PlanEntry {
                content: "read".into(),
                status: PlanStatus::Completed,
            },
            PlanEntry {
                content: "write".into(),
                status: PlanStatus::InProgress,
            },
        ],
    });
    let name = "turn 1 · working · plan 1/2";
    assert_eq!(
        h.exposed(TURN_HEADER_ID),
        Some((Some(gpui::Role::Label), Some(name.to_owned())))
    );
    let drawn = h.header_painted();
    assert!(
        drawn.starts_with("turn 1 · working ") && drawn.ends_with(" · plan 1/2"),
        "the premise: the header draws the turn's elapsed time between its words and the plan: {drawn:?}"
    );
    advance(h.cx, Duration::from_secs(2));
    assert_ne!(h.header_painted(), drawn, "the drawn time ticked");
    assert_eq!(
        h.exposed(TURN_HEADER_ID),
        Some((Some(gpui::Role::Label), Some(name.to_owned()))),
        "the name did not tick with it"
    );
    h.send(turn_one_done());
    assert_eq!(
        h.exposed(TURN_HEADER_ID),
        Some((
            Some(gpui::Role::Label),
            Some("turn 1 done · plan 1/2".to_owned())
        ))
    );
}

/// Why: R-R6TZG and R-0HQSX. Once the agent ended, failed setup or lost its connection, the editor gives way to a calm
/// line saying which. Drawn as a bare string it reached no screen reader, so a user relying on one found the editor
/// gone with no reason given. The line is a status, so it is announced as it appears, and the header names the same
/// state.
///
/// Spec: for each of setup failing, the connection being lost and the agent exiting, the header is a label named
/// `setup failed`, `agent connection lost` or `ended` (its words without the glyph it draws), and the line where the
/// editor was is a status named with its drawn words.
#[gpui::test]
fn a_closed_surface_names_its_header_and_announces_why_the_editor_went(cx: &mut TestAppContext) {
    let cases = [
        (
            "setup failed",
            phase_changed(DirectAgentPhase::Failed),
            HEADER_FAILED.words,
            FAILED_TEXT,
        ),
        (
            "connection lost",
            phase_changed(DirectAgentPhase::SessionLost),
            HEADER_LOST.words,
            LOST_TEXT,
        ),
        (
            "ended",
            DirectAgentOutput::Exited {
                code: Some(0),
                signal: None,
            },
            HEADER_ENDED.words,
            ENDED_TEXT,
        ),
    ];
    for (state, closing, header, line) in cases {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(snapshot(Vec::new(), None, Vec::new()));
        assert!(
            h.has_element(COMPOSER_ID),
            "{state}: the premise: an editor"
        );
        h.send(closing);
        assert!(!h.has_element(COMPOSER_ID), "{state}: the editor went");
        assert!(
            h.paints(line),
            "{state}: the premise: the line is drawn: {:?}",
            h.painted().0
        );
        assert_eq!(
            h.exposed(TURN_HEADER_ID),
            Some((Some(gpui::Role::Label), Some(header.to_owned()))),
            "{state}"
        );
        assert_eq!(
            h.exposed(ENDED_ID),
            Some((Some(gpui::Role::Status), Some(line.to_owned()))),
            "{state}"
        );
        app.quit();
    }
}

/// Why: R-0STE1's ready cue marks the moment the agent can take its first prompt; left in place afterwards it would
/// sit under a conversation that is long under way, and the header would keep saying `ready` over a running turn.
///
/// Spec: with a ready agent and an empty transcript the `Agent ready` row is drawn; submitting a prompt removes it at
/// once (the prompt is on its way); the prompt's `UserPrompt` and turn 1's start make the header read turn 1's work,
/// and turn 1's end makes it `turn 1 done`, with the row still gone throughout.
#[gpui::test]
fn the_ready_cue_shows_before_the_first_turn_and_clears_when_it_begins(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    assert!(h.shows_ready_cue(), "the premise: a fresh ready agent");
    assert!(h.paints(&HEADER_READY.shown()));
    h.submit("hello");
    assert_eq!(h.sent(), [send_prompt("hello")]);
    assert!(!h.shows_ready_cue(), "a prompt on its way ends the cue");
    h.send(user_prompt("hello"));
    h.send(turn_one_started());
    assert!(!h.shows_ready_cue());
    let (texts, _) = h.painted();
    assert!(
        texts
            .iter()
            .any(|text| text.starts_with("turn 1 · working")),
        "{texts:?}"
    );
    h.send(turn_one_done());
    assert!(!h.shows_ready_cue(), "the cue never comes back in this run");
    assert!(h.paints("turn 1 done"), "{:?}", h.painted().0);
    assert!(!h.paints(&HEADER_READY.shown()));
}

/// Why: R-ATSYP. A prompt typed while the agent starts cannot reach it yet, but it must not wait in the app either,
/// where closing the app or switching away would lose it: it goes to the host's queue at once, which sends the queue in
/// order once the agent is ready. The mid-turn flag changes nothing here: a starting agent has no turn to supersede.
///
/// Spec: with the agent starting and its metadata saying it takes prompts mid-turn, `first`, `second` and `third` go
/// out at once, in order, each guessed bound for the queue; the host's update listing them shows all three held.
/// Escape asks for `third` back and cancels nothing (no turn runs). The agent becoming ready and the host sending
/// `first` on (its update, then the echo) sends nothing more from the app.
#[gpui::test]
fn prompts_typed_while_the_agent_starts_go_to_the_host_at_once(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(taking_prompts_mid_turn(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    )));
    h.choose();
    h.submit("first");
    h.submit("second");
    h.submit("third");
    assert_eq!(
        h.sent(),
        [
            send_prompt("first"),
            send_prompt("second"),
            send_prompt("third")
        ]
    );
    assert_eq!(h.read(|view, _| view.bound_for_queue()), [true, true, true]);
    h.send(queue_updated(&["first", "second", "third"], 1));
    assert_eq!(h.held(), ["first", "second", "third"]);
    assert!(h.in_flight().is_empty());
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(3)], "a take-back, and no cancel");
    h.send(retracted(&["first", "second"], 1, 3));
    h.fake().output(phase_changed(DirectAgentPhase::Ready));
    h.fake().output(queue_updated(&["second"], 2));
    h.send(user_prompt("first"));
    assert_eq!(h.held(), ["second"]);
    assert!(h.sent().is_empty());
}

/// Why: R-QHC43's built-ins act on the agent's protocol session, which a starting agent does not have yet, and they
/// never queue (R-51AQN): a `/clear` held until the agent is ready could wipe a conversation the user has since
/// started. Refusing with a note, the draft kept, lets the user run it once the agent is ready. The note says the agent
/// is still starting, so a review found it contradicting the green header once the agent was ready; it goes then.
///
/// Spec: with the agent starting, `/clear` and Enter send nothing, keep `/clear` in the editor and show the
/// not-ready note; once the agent is ready, the note is gone and `/clear` still in the editor, and Enter sends
/// `NewConversation`.
#[gpui::test]
fn a_built_in_command_waits_for_a_ready_agent_with_a_note(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    h.type_in("/clear");
    keys(h.cx, "escape");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/clear".into()));
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == NOT_READY_TEXT),
        "{labels:?}"
    );
    h.send(phase_changed(DirectAgentPhase::Ready));
    let (_, labels) = h.painted();
    assert!(
        !labels.iter().any(|label| label == NOT_READY_TEXT),
        "{labels:?}"
    );
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("/clear".into()));
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
}

/// Why: a review found a failed setup leaving the not-ready note ("still starting", "try again once it is ready") up
/// beside the failure line, and the status line still offering "Enter sends" once the editor was gone. Both describe a
/// start that is over and an editor the closed pane no longer draws.
///
/// Spec: with the agent starting and no queued prompt, `/clear` and Enter show the not-ready note; the setup failing
/// then paints the failed line with neither the not-ready note nor any `Enter sends` hint.
#[gpui::test]
fn a_failed_setup_clears_the_not_ready_note_and_the_editor_hints(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    h.type_in("/clear");
    keys(h.cx, "escape");
    keys(h.cx, "enter");
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == NOT_READY_TEXT),
        "the premise: the note is up while starting: {labels:?}"
    );
    h.send(phase_changed(DirectAgentPhase::Failed));
    let (texts, labels) = h.painted();
    assert!(texts.iter().any(|text| text == FAILED_TEXT), "{texts:?}");
    assert!(
        !labels.iter().any(|label| label == NOT_READY_TEXT),
        "{labels:?}"
    );
    assert!(
        !labels.iter().any(|label| label.starts_with("Enter sends")),
        "{labels:?}"
    );
}

/// Why: the note naming a prompt the agent's exit left unsent outlives a same-pane Restart, since it can be the only
/// trace of that prompt. A review found it hiding the not-ready note there: `/model` typed while the new run started
/// did nothing visible, though R-51AQN has that note ask the user to try again once the agent is ready (R-0GZCQ).
///
/// Spec: with `first` sent during a turn, the agent's exit names it in the dropped-prompt note. A Restart (a reattach to
/// another run, starting) keeps that note; `/model carbon` and Enter there send nothing, keep the draft and show the
/// not-ready note, with the dropped-prompt note still naming `first`.
#[gpui::test]
fn the_not_ready_note_shows_beside_a_dropped_prompt_after_a_restart(cx: &mut TestAppContext) {
    use super::view::ENDED_UNSENT_TEXT;

    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    h.submit("first");
    assert_eq!(h.sent(), [send_prompt("first")]);
    h.send(DirectAgentOutput::Exited {
        code: Some(0),
        signal: None,
    });
    let dropped = format!("{ENDED_UNSENT_TEXT}first");
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(dropped.as_str()),
        "the premise: the exit named the prompt it left unsent"
    );

    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(of_run(
        FailedRun::Id([8; 16]),
        in_phase(
            DirectAgentPhase::Starting,
            snapshot(Vec::new(), None, Vec::new()),
        ),
    ));
    h.choose();
    assert!(
        h.has_element(COMPOSER_ID),
        "the premise: the new run's editor is drawn"
    );
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(dropped.as_str()),
        "the premise: the Restart kept the note"
    );
    h.type_in("/model carbon");
    // Escape closes the slash menu the typing opened, so Enter runs the typed command rather than a menu row.
    keys(h.cx, "escape");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("/model carbon")
    );
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some(NOT_READY_TEXT)
    );
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some(dropped.as_str()),
        "the refusal left the note"
    );
}

/// Why: R-20EX4 and R-0STE1. A Restart carries the earlier run's transcript, checkout notices included, and starts
/// the agent again. The earlier run's notices describe a start that is over, so they stay hidden; the new run's say
/// how this start is going until the agent is ready. The header, the ready cue and the editor start over with the new
/// run, though the transcript holds earlier turns and the earlier run's exit: carried over, that exit closed the new
/// run's editor for good and its turn count named the new run's first turn after the earlier run's last.
///
/// Spec: a starting snapshot holding run 1's checkout notice, its prompt, turns 1 and 8, its exit, the Restart
/// separator and run 2's checkout notice paints run 2's notice and the separator but not run 1's notice, with the
/// header `◐ starting…`; the agent becoming ready hides run 2's notice too, reads `● ready` and draws the
/// `Agent ready` row and the editor; a prompt submitted then is sent, and once run 2's turn 1 ends the header reads
/// `turn 1 done`.
#[gpui::test]
fn a_restart_starts_again_without_the_earlier_runs_startup_notices(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(
            vec![
                checkout_prep("Cloning into 'app'..."),
                user_prompt("hello"),
                turn_one_started(),
                turn_one_done(),
                DirectAgentOutput::TurnStarted {
                    turn: 8,
                    started_at_ms: 2,
                },
                DirectAgentOutput::TurnFinished {
                    turn: 8,
                    stop_reason: StopReason::EndTurn,
                    finished_at_ms: 3,
                },
                DirectAgentOutput::Exited {
                    code: Some(0),
                    signal: None,
                },
                DirectAgentOutput::Notice {
                    kind: NoticeKind::Info,
                    text: RESTART_SEPARATOR.into(),
                },
                checkout_prep("Updating an earlier checkout"),
            ],
            None,
            Vec::new(),
        ),
    ));
    let (texts, _) = h.painted();
    let paints = |needle: &str| texts.iter().any(|text| text.contains(needle));
    assert!(paints("Updating an earlier checkout"), "{texts:?}");
    assert!(paints(RESTART_SEPARATOR), "{texts:?}");
    assert!(!paints("Cloning into"), "{texts:?}");
    assert!(h.paints(&HEADER_STARTING.shown()));
    assert!(!h.shows_ready_cue());
    h.send(phase_changed(DirectAgentPhase::Ready));
    let (texts, _) = h.painted();
    assert!(
        !texts
            .iter()
            .any(|text| text.contains("Updating an earlier")),
        "{texts:?}"
    );
    assert!(h.paints(&HEADER_READY.shown()), "{texts:?}");
    assert!(h.shows_ready_cue());
    assert!(
        h.has_element(COMPOSER_ID),
        "the earlier run's exit does not close this run's editor"
    );
    h.choose();
    h.submit("again");
    assert_eq!(h.sent(), [send_prompt("again")]);
    h.send(user_prompt("again"));
    h.send(turn_one_started());
    h.send(turn_one_done());
    assert!(h.paints("turn 1 done"), "{:?}", h.painted().0);
}

/// Why: R-0HQSX and R-A70GF. An agent whose protocol session could not be set up takes no prompts. Before this, a
/// prompt typed then went to the supervisor, came back as a warning and stayed `sending…` for good. The editor gives
/// way to a calm line, prompts still on their way are dropped and the first is named (the host names those it held),
/// and focus, which was in the editor, must not stay on an editor that is no longer drawn (R-8GH0R; the harness checks
/// that after every step). It goes to the transcript's scroll stop, the one stop left (R-A06TZ), so the scroll keys
/// read the transcript at once rather than reaching nothing.
///
/// Spec: with the agent starting, the editor focused and `first` and `second` sent and unanswered, the agent failing
/// draws the failed line where the editor was, the header `✕ setup failed`, drops both, sends nothing more and names
/// `first` in the note; focus is then on the transcript's stop, and stays there when the session is chosen again; with
/// a 100-line transcript, Home there scrolls it to the top.
#[gpui::test]
fn a_failed_setup_replaces_the_editor_and_drops_the_waiting_prompts(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(vec![long_reply(100)], None, Vec::new()),
    ));
    h.choose();
    let editor = h.read(|view, cx| view.composer_focus(cx)).unwrap();
    assert!(
        test_support::focused(h.cx, &editor),
        "the premise: the editor has focus"
    );
    h.submit("first");
    h.submit("second");
    assert_eq!(h.sent(), [send_prompt("first"), send_prompt("second")]);
    assert_eq!(h.in_flight(), ["first", "second"]);
    h.send(phase_changed(DirectAgentPhase::Failed));
    assert!(!h.has_element(COMPOSER_ID));
    let (texts, labels) = h.painted();
    assert!(texts.iter().any(|text| text == FAILED_TEXT), "{texts:?}");
    assert!(
        texts.iter().any(|text| *text == HEADER_FAILED.shown()),
        "{texts:?}"
    );
    assert!(
        labels
            .iter()
            .any(|label| label == &format!("{CLOSED_UNSENT_TEXT}first")),
        "{labels:?}"
    );
    assert!(h.read(|view, _| view.in_flight().is_empty()));
    assert!(h.sent().is_empty());
    assert!(!h.shows_ready_cue());
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(super::view::TRANSCRIPT_STOP_ID),
        "focus left the editor for the transcript's stop"
    );
    h.choose();
    assert!(!test_support::focused(h.cx, &editor));
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(super::view::TRANSCRIPT_STOP_ID),
        "choosing the session again lands on the transcript's stop"
    );
    let (offset, max) = h.scroll();
    assert!(max > px(0.), "the premise: the transcript overflows");
    assert_eq!(offset, -max, "the premise: it is at its bottom");
    keys(h.cx, "home");
    assert_eq!(h.scroll().0, px(0.), "Home scrolled the transcript");
}

/// Why: a failed setup drops the prompts still on its way and its note is the only place that says which one never went
/// (R-A70GF). A review found the note naming the prompt by its first line alone, so a prompt of attachments alone left
/// it ending in a bare colon. The `sending…` row before the failure names the prompt the same way, so it is checked
/// too. The next test covers a prompt starting with a blank line.
///
/// Spec: with the agent starting, `Cargo.toml` uploaded to host path `/srv/up/Cargo-2.toml` and no text, Enter sends a
/// prompt of the file alone, drawn as `Cargo.toml  sending…`. The agent failing drops it, sends nothing and names it
/// in the note by the file's name as its chip showed it.
#[gpui::test]
fn a_failed_setup_names_a_dropped_prompt_of_attachments_alone_by_its_file(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    h.attach_file(real_file(), "/srv/up/Cargo-2.toml");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt_with("", &["/srv/up/Cargo-2.toml"])]);
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == "Cargo.toml  sending…"),
        "{labels:?}"
    );
    h.send(phase_changed(DirectAgentPhase::Failed));
    assert!(h.read(|view, _| view.in_flight().is_empty()));
    assert!(h.sent().is_empty());
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(format!("{CLOSED_UNSENT_TEXT}Cargo.toml"))
    );
}

/// Why: the companion of the test above for a prompt whose text starts with a blank line: its first line is empty, so
/// the note named nothing though the prompt has words.
///
/// Spec: with the agent starting, Shift+Enter, then `deploy it` and Enter, sends `\ndeploy it`, drawn as
/// `deploy it  sending…`. The agent failing drops it, sends nothing and names `deploy it` in the note.
#[gpui::test]
fn a_failed_setup_names_a_dropped_prompt_starting_with_a_blank_line_by_its_words(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    keys(h.cx, "shift-enter");
    h.submit("deploy it");
    assert_eq!(h.sent(), [send_prompt("\ndeploy it")]);
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == "deploy it  sending…"),
        "{labels:?}"
    );
    h.send(phase_changed(DirectAgentPhase::Failed));
    assert!(h.read(|view, _| view.in_flight().is_empty()));
    assert!(h.sent().is_empty());
    assert_eq!(
        test_support::label(h.cx, NOTE_ID),
        Some(format!("{CLOSED_UNSENT_TEXT}deploy it"))
    );
}

/// Why: the host holds prompts any viewer sent, and lists their attachments by host path alone. A prompt of
/// attachments alone drew as a bare `queued` row that named nothing, like the notes the tests above cover.
///
/// Spec: a snapshot holding a prompt with no text and the one attachment `/srv/up/report.pdf`, and another with blank
/// text and two attachments, draws them as `report.pdf  queued` (named after the path's last part) and
/// `2 attachments  queued`.
#[gpui::test]
fn a_held_prompt_of_attachments_alone_is_named_by_its_files(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding_prompts(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        vec![
            farhelm_proto::direct_agent::QueuedPrompt {
                id: 1,
                text: String::new(),
                attachments: vec!["/srv/up/report.pdf".into()],
            },
            farhelm_proto::direct_agent::QueuedPrompt {
                id: 2,
                text: " \n".into(),
                attachments: vec!["/srv/up/a.png".into(), "/srv/up/b.png".into()],
            },
        ],
    ));
    let (_, labels) = h.painted();
    for row in ["report.pdf", "2 attachments"] {
        let row = format!("{row}{}", super::view::HELD_SUFFIX);
        assert!(labels.contains(&row), "{row:?} in {labels:?}");
    }
}

/// Why: every note and row naming a prompt goes through this one helper, so its fallbacks are pinned here directly
/// (R-A70GF, R-ATSYP): what a prompt with no words is named by, and that whatever names it is escaped, since prompt
/// text and attachment names can hold invisible or direction-changing characters (R-67S0N, R-07RYQ).
///
/// Spec: a prompt is named by its first line holding more than whitespace (blank and whitespace-only lines skipped,
/// later lines dropped, attachments ignored); with no such line, by its one attachment's name, by `N attachments` for
/// two or more, and by nothing with none. A right-to-left override in the line or the name shows as `<U+202E>`.
#[test]
fn a_prompt_is_named_by_its_first_words_or_else_its_attachments() {
    use super::view::with_prompt;
    use crate::host_text::{HostSentence, HostText};

    let named = |text: &str, names: &[&str]| {
        with_prompt(
            HostSentence::new("t").text("Lead: "),
            text,
            names.iter().map(|name| HostText::from_host(*name)),
        )
        .accessible_name()
        .to_string()
    };
    assert_eq!(named("deploy it\nand more", &["a.png"]), "Lead: deploy it");
    assert_eq!(named("\n  \n\tdeploy it\n", &[]), "Lead:         deploy it");
    assert_eq!(named("", &["report.pdf"]), "Lead: report.pdf");
    assert_eq!(named(" \n", &["a.png", "b.png"]), "Lead: 2 attachments");
    assert_eq!(named("", &[]), "Lead: ");
    assert_eq!(
        named("", &["evil\u{202e}fdp.exe"]),
        "Lead: evil<U+202E>fdp.exe"
    );
    assert_eq!(named("\nrm \u{202e}x", &[]), "Lead: rm <U+202E>x");
}

/// Why: R-A70GF. A prompt cut off by a reattach is normally handed back to the editor for the user to send again; when
/// the reattach finds that Farhelm lost its connection to the agent, there is no editor to hand it to and nothing could
/// take it, so it is dropped and named instead, and never resent (R-PXT0D).
///
/// Spec: a prompt sent to a ready agent, then a reattach whose snapshot lacks it and says the connection was lost,
/// leaves no `sending…` slot and no draft, names the prompt in the note, draws the lost line and the header
/// `✕ agent connection lost` with no editor, and sends nothing.
#[gpui::test]
fn a_lost_connection_drops_a_prompt_on_its_way_instead_of_handing_it_back(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.submit("deploy it");
    assert_eq!(h.sent(), [send_prompt("deploy it")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(in_phase(
        DirectAgentPhase::SessionLost,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    assert_eq!(h.read(|view, _| view.sending().map(str::to_owned)), None);
    assert!(!h.has_element(COMPOSER_ID));
    let (texts, labels) = h.painted();
    assert!(texts.iter().any(|text| text == LOST_TEXT), "{texts:?}");
    assert!(
        texts.iter().any(|text| *text == HEADER_LOST.shown()),
        "{texts:?}"
    );
    assert!(
        labels
            .iter()
            .any(|label| label == &format!("{CLOSED_UNSENT_TEXT}deploy it")),
        "{labels:?}"
    );
    assert!(
        !labels.iter().any(|label| label == UNSENT_TEXT),
        "not put back"
    );
    assert!(h.sent().is_empty(), "nothing is resent");
}

// ---- The run prompts on their way belong to ------------------------------------------------------------------------

/// Why: R-ATSYP and R-A70GF. Prompts on their way were typed for one run of the agent. A Restart (or a Restart with
/// another conversation, possibly under other permissions) replaces that run while the view reattaches, and the
/// replacement's snapshot need not show a Restart separator: a carried transcript, a load's replay or a trim can each
/// hide it. Handing a cut-off prompt back as though the same run would take it invites sending instructions and file
/// paths to a run the user never addressed. The run the snapshot names is the evidence; the transcript is not.
///
/// Spec: with the agent starting, `first` and `second` sent and unanswered and `keep me` typed in the editor, the link
/// drops and the reattach's ready snapshot names another run, holds neither prompt and no Restart separator. Nothing is
/// sent, now or after a further frame; nothing is on its way; the note names `first` after the replacement's words; the
/// draft stays.
#[gpui::test]
fn a_replacement_run_drops_prompts_on_their_way_with_a_note_even_without_a_separator(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    h.submit("first");
    h.submit("second");
    h.cx.simulate_input("keep me");
    settle(h.cx);
    assert_eq!(h.sent(), [send_prompt("first"), send_prompt("second")]);
    assert_eq!(
        h.in_flight(),
        ["first", "second"],
        "the premise: both prompts are on their way"
    );
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(of_run(
        FailedRun::Id([8; 16]),
        snapshot(Vec::new(), None, Vec::new()),
    ));
    assert!(
        h.read(|view, _| view.is_live()),
        "the premise: the reattach went live"
    );
    assert!(h.sent().is_empty(), "nothing goes to the replacement");
    assert!(h.in_flight().is_empty());
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label == &format!("{REPLACED_UNSENT_TEXT}first")),
        "{labels:?}"
    );
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("keep me".into()));
    test_support::redraw(h.cx);
    assert!(h.sent().is_empty(), "nor after a further frame");
}

/// Why: R-A70GF. A prompt on its way when the link dropped is normally settled against the next snapshot and, when
/// neither delivered nor held, put back in the editor with a note saying the connection dropped. When the next
/// snapshot is another run's, that note would invite the user to send it again without saying it would reach a
/// different run.
///
/// Spec: with a ready agent, `deploy it` and `then test` sent and unanswered, the link drops; the reattach's snapshot
/// names another run, has a turn running and holds neither prompt. Nothing is sent, the editor stays empty, nothing is
/// on its way, and the note names `deploy it` after the replacement's words, with no put-back note.
#[gpui::test]
fn a_replacement_run_drops_a_cut_off_prompt_rather_than_putting_it_back(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.submit("deploy it");
    h.submit("then test");
    assert_eq!(
        h.sent(),
        [send_prompt("deploy it"), send_prompt("then test")]
    );
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(of_run(
        FailedRun::Id([8; 16]),
        snapshot(Vec::new(), turn_one(), Vec::new()),
    ));
    assert!(
        h.read(|view, _| view.is_live()),
        "the premise: the reattach went live"
    );
    assert!(h.sent().is_empty(), "nothing goes to the replacement");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    assert!(h.in_flight().is_empty());
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label == &format!("{REPLACED_UNSENT_TEXT}deploy it")),
        "{labels:?}"
    );
    assert!(
        !labels.iter().any(|label| label == UNSENT_TEXT),
        "{labels:?}"
    );
}

/// Why: R-A70GF. A prompt an ordinary reattach settled as unknown waits for the next draw to be put back in the
/// editor, and no draw comes while the pane is not shown. A replacement in that window must not let the put-back
/// note, which invites sending it again, stand in for the note that the agent restarted.
///
/// Spec: with a ready agent and the pane not shown, `deploy it` is sent and the link drops; a reattach to the same run
/// lacks it (so it waits to be put back), the link drops again, and the next reattach names another run. Shown again:
/// the editor is empty, nothing was sent, and the note names `deploy it` after the replacement's words, with no
/// put-back note.
#[gpui::test]
fn a_replacement_run_drops_a_prompt_still_waiting_to_be_put_back(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.submit("deploy it");
    assert_eq!(h.sent(), [send_prompt("deploy it")]);
    h.show(false);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.fake().attach();
    h.fake().output(snapshot(Vec::new(), None, Vec::new()));
    h.fake().replay_complete();
    settle(h.cx);
    assert!(
        h.read(|view, _| view.is_live()),
        "the premise: the same-run reattach went live"
    );
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).unwrap_or_default(),
        "",
        "the premise: no draw has put the prompt back yet"
    );
    h.fake().drop_proven_link();
    settle(h.cx);
    h.fake().attach();
    h.fake().output(of_run(
        FailedRun::Id([8; 16]),
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.fake().replay_complete();
    settle(h.cx);
    h.show(true);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).unwrap_or_default(),
        "",
        "nothing put back"
    );
    assert!(h.sent().is_empty(), "nothing goes to the replacement");
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label == &format!("{REPLACED_UNSENT_TEXT}deploy it")),
        "{labels:?}"
    );
    assert!(
        !labels.iter().any(|label| label == UNSENT_TEXT),
        "{labels:?}"
    );
}

/// Why: R-A70GF. A replacement that has already lost its session takes no prompt either, and the closed run's own
/// note would say the agent "cannot take prompts", hiding that the prompts were typed for the run before it. The
/// replacement is what lost them.
///
/// Spec: with the agent starting and `first` sent and unanswered, the link drops and the reattach's snapshot names
/// another run whose session was lost. Nothing more is sent, nothing is on its way and the note names `first` after the
/// replacement's words.
#[gpui::test]
fn a_closed_replacement_names_the_prompt_the_restart_left_unsent(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    h.submit("first");
    assert_eq!(h.sent(), [send_prompt("first")]);
    assert_eq!(h.in_flight(), ["first"], "the premise: on its way");
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(of_run(
        FailedRun::Id([8; 16]),
        in_phase(
            DirectAgentPhase::SessionLost,
            snapshot(Vec::new(), None, Vec::new()),
        ),
    ));
    assert!(
        h.read(|view, _| view.is_live()),
        "the premise: the reattach went live"
    );
    assert!(h.sent().is_empty());
    assert!(h.in_flight().is_empty());
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label == &format!("{REPLACED_UNSENT_TEXT}first")),
        "{labels:?}"
    );
}

/// Why: R-A70GF. Only a positive match shows a prompt cut off on its way would reach the run it was typed for. A
/// snapshot that cannot name its run gives no such evidence, so it must not count as the same run.
///
/// Spec: with the agent starting and `first` sent and unanswered, the link drops and the reattach's ready snapshot
/// names its run as unknown. Nothing more is sent, nothing is on its way and the note names `first`.
#[gpui::test]
fn an_unknown_run_is_never_taken_for_the_queues_run(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    h.submit("first");
    assert_eq!(h.sent(), [send_prompt("first")]);
    assert_eq!(h.in_flight(), ["first"], "the premise: on its way");
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(of_run(
        FailedRun::Unknown,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    assert!(
        h.read(|view, _| view.is_live()),
        "the premise: the reattach went live"
    );
    assert!(h.sent().is_empty());
    assert!(h.in_flight().is_empty());
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label == &format!("{REPLACED_UNSENT_TEXT}first")),
        "{labels:?}"
    );
}

/// Why: R-ATSYP. Binding prompts on their way to their run must not cost an ordinary reconnect anything: the link
/// drops for many reasons (a network blip, a supervisor or helm restart) while the run goes on, and prompts the host
/// queued meanwhile are the host's to send, never the app's to send again.
///
/// Spec: with the agent starting and `first` and `second` sent and unanswered, the link drops and the reattach's ready
/// snapshot names the same run and holds both. Nothing is sent, now or after a further frame; nothing is on its way;
/// no note shows.
#[gpui::test]
fn a_reattach_to_the_same_run_settles_prompts_the_host_holds(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    h.submit("first");
    h.submit("second");
    assert_eq!(h.sent(), [send_prompt("first"), send_prompt("second")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(holding(
        of_run(RUN, snapshot(Vec::new(), None, Vec::new())),
        &["first", "second"],
    ));
    assert!(
        h.read(|view, _| view.is_live()),
        "the premise: the reattach went live"
    );
    assert!(h.sent().is_empty());
    assert!(h.in_flight().is_empty());
    assert!(!h.has_element(NOTE_ID));
    test_support::redraw(h.cx);
    assert!(h.sent().is_empty(), "nor after a further frame");
}

/// Why: R-A70GF. A reattach that finds the agent ready settles a prompt cut off on its way as unknown, and the next
/// draw puts it back into the editor. When Farhelm loses its connection to the agent before that draw, there is no
/// editor any more: the prompt was put back into an editor nobody could see (and kept as its draft), while the note
/// named a newer prompt. The oldest prompt the user typed is the one named, and nothing is put back.
///
/// Spec: with a ready agent, `deploy it` and `then test` sent and unanswered, the link drops; the reattach's ready
/// snapshot holds neither and has turn 1 running, and the connection is lost before the view draws a frame (it is not
/// shown meanwhile, as when another session is in front). Shown again: no editor, no draft, nothing on its way, the
/// note naming `deploy it`, no put-back note, and nothing sent.
#[gpui::test]
fn a_connection_lost_before_the_next_draw_drops_the_prompt_waiting_to_be_put_back(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.submit("deploy it");
    h.submit("then test");
    assert_eq!(
        h.sent(),
        [send_prompt("deploy it"), send_prompt("then test")]
    );
    h.show(false);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.cx.update(|_, cx| crate::render_count::reset(cx));
    h.fake().attach();
    h.fake()
        .output(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.fake().replay_complete();
    h.fake()
        .output(phase_changed(DirectAgentPhase::SessionLost));
    settle(h.cx);
    assert_eq!(
        h.cx.update(|_, cx| crate::render_count::count("direct-agent", cx)),
        0,
        "the premise: no frame came between the reattach and the loss"
    );
    assert!(
        h.read(|view, _| view.is_live()),
        "the premise: the reattach went live"
    );
    h.show(true);
    assert!(!h.has_element(COMPOSER_ID));
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).unwrap_or_default(),
        "",
        "nothing put back"
    );
    assert!(h.in_flight().is_empty());
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label == &format!("{CLOSED_UNSENT_TEXT}deploy it")),
        "{labels:?}"
    );
    assert!(
        !labels.iter().any(|label| label == UNSENT_TEXT),
        "{labels:?}"
    );
    assert!(h.sent().is_empty(), "nothing is resent");
}

/// Why: R-0STE1. The ready cue marks an agent that has had no turn in this run. A `session/load` replays the
/// conversation's earlier prompts and replies into the transcript while the agent starts; they are history, not a
/// turn of this run, so the cue still shows once the load is done.
///
/// Spec: a starting snapshot whose transcript holds a replayed prompt and reply (no turn events), then the agent
/// becoming ready, reads `● ready` and draws the `Agent ready` row.
#[gpui::test]
fn the_ready_cue_shows_after_a_loads_replay(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(
            vec![
                user_prompt("an earlier prompt"),
                DirectAgentOutput::AssistantTextDelta {
                    text: "an earlier reply".into(),
                },
            ],
            None,
            Vec::new(),
        ),
    ));
    assert!(!h.shows_ready_cue(), "no cue while starting");
    h.send(phase_changed(DirectAgentPhase::Ready));
    assert!(h.paints(&HEADER_READY.shown()), "{:?}", h.painted().0);
    assert!(
        h.shows_ready_cue(),
        "a load's replay is no turn of this run"
    );
}

/// Why: R-0STE1. The ready cue marks an agent that has had no turn in this run. A finished turn whose start the
/// transcript bound cut away is still a turn of this run, so it ends the cue as a whole turn does, and the header
/// names it.
///
/// Spec: a ready snapshot holding only turn 3's end draws no `Agent ready` row and reads `turn 3 done`.
#[gpui::test]
fn a_finished_turn_whose_start_was_cut_away_ends_the_ready_cue(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![DirectAgentOutput::TurnFinished {
            turn: 3,
            stop_reason: StopReason::EndTurn,
            finished_at_ms: 1,
        }],
        None,
        Vec::new(),
    ));
    assert!(!h.shows_ready_cue(), "a turn whose start was cut away");
    assert!(h.paints("turn 3 done"), "{:?}", h.painted().0);
    assert!(!h.paints(&HEADER_READY.shown()));
}

/// Why: R-6A50T and R-A70GF. While the agent starts, a `UserPrompt` is either a `session/load` replaying history or a
/// prompt the supervisor sends as the agent becomes ready, followed at once by its `TurnStarted`. A review found that a
/// replayed prompt whose text matched one the supervisor still held took it off the held list. A replayed prompt with
/// the text of one of the user's own on its way must not settle that one either: only the host's answer does, and the
/// replay is history, not that answer.
///
/// Spec: with the agent starting and the supervisor holding `held one` and `held two`, `mine` goes out at once. A
/// replayed `held two`, a replayed `mine` and a reply leave both held and `mine` on its way. The host's update listing
/// all three settles `mine`; the update listing `held two` and `mine`, then `held one`'s echo and turn 1's start, leave
/// those two held. Nothing more is sent.
#[gpui::test]
fn a_replayed_prompt_does_not_settle_a_held_prompt_with_its_text(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        in_phase(
            DirectAgentPhase::Starting,
            snapshot(Vec::new(), None, Vec::new()),
        ),
        &["held one", "held two"],
    ));
    h.choose();
    h.submit("mine");
    assert_eq!(h.sent(), [send_prompt("mine")]);
    h.send(user_prompt("held two"));
    h.send(user_prompt("mine"));
    h.send(DirectAgentOutput::AssistantTextDelta {
        text: "an earlier reply".into(),
    });
    assert_eq!(
        h.held(),
        ["held one", "held two"],
        "a replay settles nothing"
    );
    assert_eq!(h.in_flight(), ["mine"], "nor a prompt on its way");
    h.send(queue_updated(&["held one", "held two", "mine"], 1));
    assert!(h.in_flight().is_empty());
    h.fake().output(queue_updated(&["held two", "mine"], 2));
    h.send(user_prompt("held one"));
    h.send(turn_one_started());
    assert_eq!(h.held(), ["held two", "mine"]);
    assert!(h.sent().is_empty());
}

/// Why: R-6A50T and R-0STE1. The step that opens the session also sends the launch prompt and starts its turn, and the
/// supervisor tells the move to ready after that step's events, so the launch prompt and its `TurnStarted` come while
/// the phase still reads starting. The launch turn must count although it starts before the move to ready, so the
/// ready cue never shows for it; and the app, which holds no queue, must send nothing on its own when it ends.
///
/// Spec: with the agent starting, `mine` goes out at once, bound for the queue; the launch prompt's `UserPrompt` and
/// turn 1's start, delivered while starting, draw no ready cue; a separate `Ready` keeps `mine` on its way and draws no
/// cue; turn 1's end sends nothing more.
#[gpui::test]
fn a_launch_turn_before_ready_is_a_turn_of_this_run(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    h.submit("mine");
    assert_eq!(h.sent(), [send_prompt("mine")]);
    assert_eq!(h.read(|view, _| view.bound_for_queue()), [true]);
    h.send(user_prompt("launch"));
    h.send(turn_one_started());
    assert!(!h.shows_ready_cue());
    h.send(phase_changed(DirectAgentPhase::Ready));
    assert_eq!(h.in_flight(), ["mine"]);
    assert!(
        !h.shows_ready_cue(),
        "the launch turn is a turn of this run"
    );
    h.send(turn_one_done());
    assert!(h.sent().is_empty(), "the host sends what it holds");
}

/// Why: a run that fails or loses its session takes no more prompts, and the supervisor drops the prompts it held with
/// a warning while the agent process lives on. A review found the pane went on drawing them as queued at the agent
/// next to that warning, possibly for the rest of the run, since only an exit cleared them.
///
/// Spec: with turn 1 running and the snapshot holding `held one`, the row `held one  queued` is drawn; a live
/// `SessionLost` removes it and leaves the model holding none.
#[gpui::test]
fn held_prompts_leave_the_pane_when_the_session_is_lost(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["held one"],
    ));
    let held_row = format!("held one{}", super::view::HELD_SUFFIX);
    let (_, labels) = h.painted();
    assert!(labels.contains(&held_row), "the premise: {labels:?}");
    h.send(phase_changed(DirectAgentPhase::SessionLost));
    let (_, labels) = h.painted();
    assert!(!labels.contains(&held_row), "{labels:?}");
    assert!(h.read(|view, _| view.transcript().held().is_empty()));
}

/// Why: R-Q76YA. The agent becoming ready hides the current run's checkout notices. For a reader scrolled up below
/// them, the rows they are reading must not move: the hidden rows sat above, so the offset has to move by their height.
/// They are no new output either, so the pill's count does not change. A row that stays (a warning) can sit between
/// the notices; a review found that the walk then stopped at it, comparing it with the viewport in the wrong terms,
/// and missed the notice below it.
///
/// Spec: with the agent starting, a checkout notice, a warning, two more checkout notices and a 100-line reply, and
/// the reader scrolled up a few lines from the bottom (everything above the reply out of sight), the agent becoming
/// ready leaves the first row the reader saw at the same height on screen, and draws no pill before or after.
#[gpui::test]
fn hiding_startup_notices_above_a_reader_keeps_their_place(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(
            vec![
                checkout_prep("Cloning into 'app'..."),
                DirectAgentOutput::Notice {
                    kind: NoticeKind::Warning,
                    text: "a warning that stays".into(),
                },
                checkout_prep("Resolving deltas"),
                checkout_prep("Updating files"),
                long_reply(100),
            ],
            None,
            Vec::new(),
        ),
    ));
    h.wheel(200.);
    settle(h.cx);
    let (offset, max) = h.scroll();
    assert!(
        offset > -max && offset < px(0.),
        "the premise: in the middle"
    );
    let (line, top) = h.first_line_seen();
    assert_ne!(
        line, "line 1",
        "the premise: the reader is below every notice"
    );
    assert_eq!(h.pill(), None, "the premise: nothing new");
    h.send(phase_changed(DirectAgentPhase::Ready));
    let (texts, _) = h.painted();
    assert!(
        !texts.iter().any(|text| text.contains("Resolving deltas")),
        "the premise: the notices are hidden"
    );
    assert_eq!(h.row_bounds(&line).top(), top, "{line} stayed put");
    assert_eq!(h.pill(), None);
}

/// Why: R-A70GF. Prompts cut off by a reconnect are settled against the new attachment's snapshot, but only once its
/// catch-up is over: a reattach can deliver a snapshot in one delivery and the end of its replay in another, and
/// settling in between would act on an attachment that is not live yet, where a prompt handed back could be sent under
/// it and lost or sent twice.
///
/// Spec: with `first` and `second` sent while the agent starts, the link drops; the reattach's ready snapshot holding
/// both, applied alone (its replay not ended), leaves both on their way and sends nothing; the end of its replay
/// settles both, with nothing sent then or after a further frame.
#[gpui::test]
fn a_ready_reattach_settles_prompts_on_their_way_once_its_replay_ends(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    h.submit("first");
    h.submit("second");
    assert_eq!(h.sent(), [send_prompt("first"), send_prompt("second")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    h.fake().attach();
    h.fake().output(holding(
        snapshot(Vec::new(), None, Vec::new()),
        &["first", "second"],
    ));
    settle(h.cx);
    assert_eq!(
        h.read(|view, _| view.transcript().phase()),
        Some(DirectAgentPhase::Ready),
        "the premise: the ready snapshot was applied"
    );
    assert!(
        !h.read(|view, _| view.is_live()),
        "the premise: its replay has not ended"
    );
    assert!(h.sent().is_empty());
    assert_eq!(h.in_flight(), ["first", "second"]);
    h.fake().replay_complete();
    settle(h.cx);
    assert!(h.in_flight().is_empty());
    test_support::redraw(h.cx);
    assert!(h.sent().is_empty(), "nothing is sent");
}

/// Why: R-Q76YA. The agent becoming ready and a trim can land before the same frame: a load's replay is long, and a
/// trim can come with the event after the move to ready. The rows each removes must count once, the marker the trim
/// adds must be taken off, and the hidden notices, sitting among rows that stay, must still count.
///
/// Spec: with the agent starting, a checkout notice, a warning and another notice above six heavy thoughts with their
/// ten-line replies, just under the byte bound, scrolled up a page; while the view is not drawn the agent becomes
/// ready and a seventh thought trims the model, with no frame between them. Drawn again, `a4 line 5` is where it was,
/// give or take a pixel, and the pill reads `↓ 1 new line`, the new thought's row.
#[gpui::test]
fn ready_and_a_trim_in_one_frame_keep_a_scrolled_up_readers_rows(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut transcript = vec![
        checkout_prep("Cloning into 'app'..."),
        DirectAgentOutput::Notice {
            kind: NoticeKind::Warning,
            text: "a warning that stays".into(),
        },
        checkout_prep("Updating files"),
    ];
    transcript.extend((0..6).flat_map(|n| [heavy_thought(n), tagged_reply(n)]));
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(transcript, None, Vec::new()),
    ));
    h.choose();
    keys(h.cx, "shift-pageup");
    let (up, max) = h.scroll();
    assert!(up > -max, "the premise: scrolled up");
    let before = h.row_bounds("a4 line 5").top();
    assert_eq!(h.pill(), None, "the premise: nothing new");
    h.show(false);
    h.cx.update(|_, cx| crate::render_count::reset(cx));
    h.fake().output(phase_changed(DirectAgentPhase::Ready));
    h.fake().output(heavy_thought(6));
    settle(h.cx);
    assert_eq!(
        h.cx.update(|_, cx| crate::render_count::count("direct-agent", cx)),
        0,
        "the premise: no frame between the move to ready and the trim"
    );
    assert!(
        h.read(|view, _| view.transcript().earlier_omitted()),
        "the premise: the seventh thought trimmed the model"
    );
    h.show(true);
    let after = h.row_bounds("a4 line 5").top();
    assert!(
        (after - before).abs() <= px(1.),
        "the reader's row stayed put: {before:?} then {after:?}"
    );
    assert_eq!(h.pill().as_deref(), Some("↓ 1 new line"));
}

/// Why: R-0STE1. The `Agent ready` row marks an agent that has had no turn in this run. Read from the rows the model
/// keeps, it came back once the transcript bound dropped the run's turn records, over a conversation long under way.
///
/// Spec: a ready snapshot holding a prompt, turn 1's start and end, and six heavy thoughts with their replies, just
/// under the byte bound, draws no `Agent ready` row and reads `turn 1 done`; a seventh thought trims the model past
/// both turn records, and the row still does not show and the header still reads `turn 1 done`.
#[gpui::test]
fn a_trim_past_the_runs_turns_does_not_bring_the_ready_cue_back(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut transcript = vec![user_prompt("hello"), turn_one_started(), turn_one_done()];
    transcript.extend((0..6).flat_map(|n| [heavy_thought(n), tagged_reply(n)]));
    h.attach(snapshot(transcript, None, Vec::new()));
    assert!(!h.shows_ready_cue(), "the premise: the run has had a turn");
    assert!(h.paints("turn 1 done"), "{:?}", h.painted().0);
    h.send(heavy_thought(6));
    assert!(
        !h.read(
            |view, _| view.transcript().items().iter().any(|item| matches!(
                item,
                super::transcript::Item::TurnStarted { .. }
                    | super::transcript::Item::TurnFinished { .. }
            ))
        ),
        "the premise: the trim dropped both turn records"
    );
    assert!(!h.shows_ready_cue(), "the cue stays gone");
    assert!(h.paints("turn 1 done"), "{:?}", h.painted().0);
    assert!(!h.paints(&HEADER_READY.shown()));
}

/// Why: R-51AQN and R-0STE1. A starting agent may not have advertised its settings yet, so `/model` or `/effort` with
/// a value cannot be judged against them: a review found that it was refused as a setting the agent does not offer,
/// though the same draft would run once the agent is ready. It waits as a `/clear` does, with the not-ready note and
/// the draft kept.
///
/// Spec: with the agent starting and advertising nothing, `/model carbon` and Enter (the menu closed) send nothing,
/// keep the draft and show the not-ready note, not the no-setting refusal; once the agent advertises a model choice
/// `carbon` and is ready, Enter sets it.
#[gpui::test]
fn a_value_command_waits_for_a_ready_agent_rather_than_being_refused(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(in_phase(
        DirectAgentPhase::Starting,
        snapshot(Vec::new(), None, Vec::new()),
    ));
    h.choose();
    h.type_in("/model carbon");
    keys(h.cx, "escape");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(
        h.read(|view, cx| view.draft(cx)),
        Some("/model carbon".into())
    );
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == NOT_READY_TEXT),
        "{labels:?}"
    );
    assert!(
        !labels
            .iter()
            .any(|label| label.contains("doesn't have a model")),
        "{labels:?}"
    );
    h.send(DirectAgentOutput::SessionMetaUpdated(settings()));
    h.send(phase_changed(DirectAgentPhase::Ready));
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [(
            DirectAgentInput::SetConfigOption {
                option_id: "model".into(),
                value: "carbon".into(),
            },
            true
        )]
    );
}

// ---- Simultaneous prompt and attachment warnings --------------------------------------------------------------------

/// A clipped row still has a label in the driver's record. Check the painted sentence under its own id as well,
/// allowing the long prompt's tail to be abbreviated. Only the painted spelling has direction isolates, and the
/// line clamp can cut the closing isolate off with the rest of the prompt.
fn check_warning(
    nodes: &[gpui::DriverNode],
    row: &str,
    id: &str,
    label: &str,
    visible: &str,
) -> gpui::Bounds<gpui::Pixels> {
    use crate::session_list::tests::within;

    let parts = within(nodes, row);
    let sentence = parts
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("{row} has no {id}"));
    assert_eq!(sentence.role, Some(gpui::Role::Label));
    assert_eq!(sentence.label.as_deref(), Some(label));
    let lines = crate::session_list::tests::texts_within(nodes, id);
    let [line] = lines.as_slice() else {
        panic!("expected one wrapped sentence in {row}, got {lines:?}");
    };
    let painted = line.text.replace(['\u{2066}', '\u{2069}'], "");
    assert!(painted.starts_with(visible), "{row} drew {painted:?}");
    assert!(!painted.contains('\u{202e}'));
    let bounds = parts[0].bounds;
    // The driver records a wrapped line as one rectangle, before rounding to whole pixels.
    assert!(
        !line.visible_bounds.is_empty()
            && line.visible_bounds.size.height >= line.bounds.size.height - px(1.)
            && line.visible_bounds.size.width >= line.bounds.size.width - px(1.)
            && line.bounds.top() >= bounds.top() - px(1.)
            && line.bounds.bottom() <= bounds.bottom() + px(1.),
        "{row} at {bounds:?} clips {line:?}"
    );
    bounds
}

/// A reattach can leave a prompt named beside the user's new draft. That note used to hide a file refusal.
/// At the pane's width floor even separate rows could disappear under the menu or scroll away with the transcript.
///
/// While reading back, the escaped prompt and the refusal both show and have separate accessible names. They
/// leave the request, the editor and the selected command alone as the last upload becomes the 32nd chip.
/// At the largest text size the request must still fit above the warnings even as the editor fills up.
#[test]
fn a_refused_drop_and_an_unsent_prompt_stay_visible_as_the_last_upload_finishes() {
    use super::view::{ATTACHMENT_NOTE_ROW_ID, CHIPS_ID, NOTE_ROW_ID, UNSENT_NAMED_TEXT};
    use crate::session_list::tests::within;

    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(Vec::new(), None, Vec::new()));
        h.choose();
        assert!(h.editor_focused());
        let tail = " review this change".repeat(40);
        let prompt = format!("\u{202e}check{tail}");
        h.submit(&prompt);
        assert_eq!(h.sent(), [send_prompt(&prompt)]);
        h.type_in("/m");
        keys(h.cx, "escape");
        assert!(!h.menu_open());
        h.fake().drop_proven_link();
        settle(h.cx);
        h.attach(advertising(
            snapshot(Vec::new(), turn_one(), Vec::new()),
            settings(),
        ));
        assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/m"));
        let prefix = format!("{UNSENT_NAMED_TEXT}<U+202E>check");
        let label = format!("{prefix}{tail}");
        assert_eq!(
            test_support::label(h.cx, NOTE_ID).as_deref(),
            Some(label.as_str())
        );

        // A kept draft's chips would have gone with the first prompt. Attach to the next one and hold the last
        // transfer open so the refusal has to share the frame with the busy strip as well as the wrapping chips.
        let file = real_file();
        h.drop_files(&vec![file.clone(); 32]);
        for n in 0..31 {
            h.finish_upload(&file, &format!("/srv/up/{n}.toml"));
        }
        assert_eq!(h.read(|view, _| view.chips().len()), 31);
        h.send(long_reply(60));
        h.send(long_edit());
        let mut request = three_way_ask("r1", Some("t1"));
        request.title = WRAPPING_ASK_TITLE.into();
        request.body = long_edit_body();
        h.send(DirectAgentOutput::PermissionRequested(request));
        h.cx.update(|_, cx| {
            h.pane.update(cx, |pane, cx| {
                pane.width = px(320.);
                pane.height = px(460.);
                cx.notify();
            });
        });
        settle(h.cx);
        assert_eq!(test_support::bounds(h.cx, VIEW_ID).size.width, px(320.));
        assert!(h.editor_focused());
        let bottom = h.scroll().0;
        // Read from more than the upload strip's slot above the bottom. In a pane this tight the transcript and the
        // busy strip share the menu's least room, so the strip going grows the transcript by the strip's height, and
        // a reader less than that above the bottom is clamped onto it, as by any resize (R-Q76YA). A page of a
        // transcript this short is less than that, so page up until the reader is clear of it.
        for _ in 0..10 {
            if h.scroll().0 - bottom > px(super::slash::MENU_MIN_ROOM) {
                break;
            }
            keys(h.cx, "shift-pageup");
        }
        let up = h.scroll().0;
        assert!(
            up - bottom > px(super::slash::MENU_MIN_ROOM),
            "the reader scrolled up from {bottom:?} to {up:?}"
        );
        // Reopen over the draft and pick a non-default row. If a redraw resets the highlight, Enter would
        // run /clear instead of filling in /model.
        keys(h.cx, "backspace");
        assert!(h.menu_open());
        keys(h.cx, "down");
        let picked = super::slash::Entry::Builtin(super::slash::Builtin::Model);
        assert_eq!(h.highlighted().as_ref(), Some(&picked));
        assert!(test_support::drawn(h.cx, STRIP_ID));
        assert_eq!(h.scroll().0, up, "opening the menu moved the reader");
        assert!(up > -h.scroll().1);
        assert!(!h.has_element(ATTACHMENT_NOTE_ID));
        let at = test_support::center(h.cx, CHIPS_ID);
        assert!(at.y > test_support::bounds(h.cx, super::slash::MENU_ID).bottom());
        h.drop_files_at(&[real_file(), real_file(), real_file()], at);

        let refusal = "3 files couldn't be attached — only 0 of 32 attachment slots left.";
        // The title scrolls with the details. Even if only its first line fits, all three answers
        // and the hint must stay in the bar.
        let check_pane = |nodes: &[gpui::DriverNode]| {
            let bounds = |id: &str| within(nodes, id)[0].bounds;
            let named = check_warning(nodes, NOTE_ROW_ID, NOTE_ID, &label, &prefix);
            let refused = check_warning(
                nodes,
                ATTACHMENT_NOTE_ROW_ID,
                ATTACHMENT_NOTE_ID,
                refusal,
                refusal,
            );
            let pane = bounds(VIEW_ID);
            let ask = bounds(ASK_BAR_ID);
            let heading = within(nodes, ASK_DETAILS_ID)
                .into_iter()
                .find(|node| node.label.as_deref() == Some(WRAPPING_ASK_TITLE))
                .expect("the full request title");
            let details = bounds(ASK_DETAILS_ID);
            let hint = bounds(super::view::ASK_KEYS_ID);
            let answers = [0, 1, 2].map(|i| bounds(&format!("{}-{i}", super::view::ASK_OPTION_ID)));
            let chips = bounds(CHIPS_ID);
            let editor = bounds(COMPOSER_ID);
            let geometry = || {
                format!(
                    "pane {pane:?}, ask {ask:?}, title {heading:?}, details {details:?}, answers {answers:?}, \
                     hint {hint:?}, warnings {named:?} {refused:?}, chips {chips:?}, editor {editor:?}"
                )
            };
            for row in [ask, named, refused, chips, editor] {
                assert!(
                    !row.is_empty() && row.intersect(&pane) == row,
                    "{}",
                    geometry()
                );
            }
            for item in [details, hint].into_iter().chain(answers) {
                assert!(
                    !item.is_empty() && item.intersect(&ask) == item,
                    "{}",
                    geometry()
                );
            }
            assert!(
                !heading.visible_bounds.is_empty()
                    && heading.visible_bounds.top() == heading.bounds.top(),
                "{}",
                geometry()
            );
            for answer in answers {
                assert!(
                    details.bottom() <= answer.top() && answer.bottom() <= hint.top(),
                    "{}",
                    geometry()
                );
            }
            assert!(!named.intersects(&refused), "{}", geometry());
            for warning in [named, refused] {
                assert!(
                    warning.top() >= ask.bottom() && warning.bottom() <= editor.top(),
                    "{}",
                    geometry()
                );
                assert!(!warning.intersects(&chips), "{}", geometry());
            }
            (ask, named, refused)
        };
        for (busy, large) in [(true, false), (false, false), (false, true)] {
            if large {
                // At the largest terminal size the two warnings used to push the editor out of the pane.
                h.cx.update(|_, cx| text_size::step(14, cx));
                settle(h.cx);
                assert_eq!(
                    h.read(|view, _| view.text_size()).points(),
                    crate::terminal::TextSize::MAX
                );
            } else if !busy {
                h.finish_upload(&file, "/srv/up/31.toml");
                assert_eq!(h.read(|view, _| view.chips().len()), 32);
                assert!(h.transfers.take().is_empty());
            }
            if !large {
                assert_eq!(h.scroll().0, up);
            }
            assert!(h.editor_focused());
            assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/"));
            let nodes = test_support::frame(h.cx);
            let (ask, named, refused) = check_pane(&nodes);
            let menu = test_support::bounds(h.cx, super::slash::MENU_ID);
            assert!(menu.bottom() <= ask.top(), "{menu:?} above {ask:?}");
            if busy {
                let strip = test_support::bounds(h.cx, STRIP_ID);
                assert!(
                    strip.bottom() <= named.top().min(refused.top()),
                    "{strip:?} above {named:?} {refused:?}"
                );
            }
            assert_eq!(test_support::drawn(h.cx, STRIP_ID), busy);
            let selection: Vec<_> = nodes
                .iter()
                .filter(|node| {
                    node.role == Some(gpui::Role::ListBoxOption) && node.selected == Some(true)
                })
                .map(|node| node.element_id.clone())
                .collect();
            assert_eq!(selection, [Some(super::slash::row_id(&picked))]);
        }
        keys(h.cx, "enter");
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some("/model ")
        );
        assert!(h.sent().is_empty());

        // The last chip started below the fold. Reaching its remove button has to reveal it too.
        let last = "direct-agent-chip-31";
        assert!(
            test_support::bounds(h.cx, last).top() >= test_support::bounds(h.cx, CHIPS_ID).bottom()
        );
        keys(h.cx, "escape shift-tab");
        assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(last));
        let button = test_support::bounds(h.cx, last);
        let chips = test_support::bounds(h.cx, CHIPS_ID);
        assert!(button.top() >= chips.top() && button.bottom() <= chips.bottom());

        // Filling the editor takes height away from the request, even with the menu closed.
        keys(h.cx, "tab");
        assert!(h.editor_focused());
        h.resize(760.);
        let more = "\nnext line".repeat(12);
        h.type_in(&more);
        let tall = within(&test_support::frame(h.cx), COMPOSER_ID)[0].bounds;
        // Put the caret inside the last word. Resetting it to either end on resize would change
        // where the next character goes even if the editor kept the draft.
        keys(h.cx, "left");
        h.resize(460.);
        assert_eq!(
            h.read(|view, cx| view.draft(cx)),
            Some(format!("/model {more}"))
        );
        assert!(!h.menu_open());
        assert!(h.editor_focused());
        let nodes = test_support::frame(h.cx);
        check_pane(&nodes);
        let short = within(&nodes, COMPOSER_ID)[0].bounds;
        assert!(
            short.size.height < tall.size.height,
            "editor {tall:?} to {short:?}"
        );
        h.type_in("!");
        let mut expected = format!("/model {more}");
        expected.insert(expected.len() - 1, '!');
        assert_eq!(h.read(|view, cx| view.draft(cx)), Some(expected));

        // Clearing the draft brings back the longer list of shortcuts for answering the request.
        keys(h.cx, "ctrl-c");
        assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
        check_pane(&test_support::frame(h.cx));
    });
}

/// The closed line already uses the refusal's words. Finding them somewhere in the frame could pass even when
/// the dropped prompt masked the refusal. A closed reattach must show all three separately and upload nothing.
#[test]
fn a_closed_surface_shows_both_the_dropped_prompt_and_the_file_refusal() {
    use super::view::{ATTACHMENT_NOTE_ROW_ID, NOTE_ROW_ID};

    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(Vec::new(), None, Vec::new()));
        h.choose();
        assert!(h.editor_focused());
        h.submit("read \u{202e}this");
        assert_eq!(h.sent(), [send_prompt("read \u{202e}this")]);
        h.fake().drop_proven_link();
        settle(h.cx);
        h.attach(in_phase(
            DirectAgentPhase::SessionLost,
            snapshot(Vec::new(), None, Vec::new()),
        ));
        assert!(h.read(|view, _| view.is_live()));
        assert!(!h.has_element(COMPOSER_ID));
        assert!(!h.has_element(ATTACHMENT_NOTE_ID));
        let label = format!("{CLOSED_UNSENT_TEXT}read <U+202E>this");
        assert_eq!(
            test_support::label(h.cx, NOTE_ID).as_deref(),
            Some(label.as_str())
        );
        h.drop_file(&real_file());
        assert!(h.transfers.take().is_empty());
        let nodes = test_support::frame(h.cx);
        let dropped = check_warning(&nodes, NOTE_ROW_ID, NOTE_ID, &label, &label);
        let refused = check_warning(
            &nodes,
            ATTACHMENT_NOTE_ROW_ID,
            ATTACHMENT_NOTE_ID,
            LOST_TEXT,
            LOST_TEXT,
        );
        let closed = test_support::bounds(h.cx, ENDED_ID);
        assert!(dropped.bottom() <= refused.top() || refused.bottom() <= dropped.top());
        assert!(dropped.bottom() <= closed.top() && refused.bottom() <= closed.top());
        assert!(
            crate::session_list::tests::texts_within(&nodes, ENDED_ID)
                .iter()
                .any(|line| line.text.as_ref() == LOST_TEXT)
        );
    });
}
