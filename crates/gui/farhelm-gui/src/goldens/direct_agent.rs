//! Two conversations rendered by the real direct-agent view. The short one stresses long folded titles and the
//! repetition of an audio path. The other follows the quota example in docs/design/direct-agent-turn, using only events
//! the surface supports. In particular a completed command still has an unknown exit status. A third turn runs several
//! long commands that don't say how they exited and one that failed (R-F20D9). A fourth is answered with a table, which
//! fits the wide pane by wrapping and needs its scrollbar and its pinned heading in the narrow one (R-PW8TS, R-ZXHK1).
//!
//! The `Work` scenes pause the compact work group design's own example at the moments its interactive reference links
//! to, on the same clock, so a scene can be held beside the paused reference. Its `Submit` and `Thinking` frames are
//! the ordinary [`Frame::Sending`] and [`Frame::Thinking`]. Its `Subagents` frame has no scene, since Antigravity
//! reports no children to show. [`Frame::WorkSplit`] isn't in the reference: it is what a message and an approval do to
//! the same turn. The events come from [`Trace`], which says where Antigravity differs from the reference.
//!
//! The `Question` scenes stand for the frames of the approved question form reference linked in
//! `efforts/direct-agent-experience.md`, with its words where the forms Antigravity sends allow them (R-YC4WY). They
//! differ from it on purpose. A text field stands beside a choice instead of a last "Something else" option, and no
//! option is tagged as recommended, since a form says neither. The batch is six fields, as Antigravity sends three
//! questions. [`Frame::QuestionLarge`] is the largest text size.
//!
//! The `Prompt` scenes stand for the Opening, Multiline and Finished frames of the approved prompt reference, linked in
//! the same brief, with its words and its settings (R-P2FZ3, R-QHC43). They are the only ones whose agent reports
//! settings and whose editor has focus, so they are what shows the strip's settings and the block caret.
//! Two more frames use the same draft with Codex, where the strip can show a different model than
//! the one the agent last reported.
//!
//! The [`Frame::Pickup`] scenes are moments of another approved mock ([`super::pickup`]).

use super::{SceneState, once_ui_session};
use crate::direct_agent::question::tests::chose;
use crate::direct_agent::tests::questions::{
    Staged, answered_with, drink, export_batch, export_format, settled, stage_form,
};
use crate::direct_agent::tests::strip::reported;
use crate::direct_agent::tests::work::Trace;
use crate::direct_agent::view::ASK_GUARD;
use crate::direct_agent::{DirectAgentTarget, DirectAgentView, tests::*};
use crate::terminal::{CellMetrics, TextSize, text_size};
use crate::voice::{self, controller};
use crate::{focus, session, ticker};
use farhelm_helm_client::fake::{FakeHelm, transfers::FakeTransfers};
use farhelm_helm_client::terminal::AttachmentLease;
use farhelm_proto::direct_agent::{
    DirectAgentOutput as Event, MidTurnBehavior, PermissionOutcome, PlanEntry, PlanStatus,
    PromptRecording, QuestionOutcome, QuestionValue, QueuedPrompt, SelectionPhase, StopReason,
    ToolBody, ToolKind, ToolOutcome, UnverifiedSelection,
};
use farhelm_proto::voice::DEFAULT_VOICE_PREAMBLE;
use gpui::{
    AnyElement, App, AppContext as _, Entity, IntoElement, ParentElement, Styled, Window, div,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, UNIX_EPOCH};

/// A 1020×700 pane plus the harness's 12 px on each side.
pub(super) const NORMAL: (f32, f32) = (1044., 724.);
/// Match the view tests at the main pane’s 320 px minimum width, with 12 px of padding on each side.
pub(super) const COMPACT: (f32, f32) = (344., 444.);

/// Each frame is a fresh attachment. The comparison across widths and appearances should vary only the layout.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Frame {
    Idle,
    Listening,
    Upload,
    Typed,
    Voice,
    VoiceExpanded,
    VoiceClosed,
    VoiceOpen,
    VoiceMixed,
    VoiceEdited,
    VoiceQueued,
    VoiceReconnected,
    /// Just after Enter, before the host has answered.
    Sending,
    Prompt,
    Thinking,
    Parallel,
    Reads,
    Approval,
    VoiceApproval,
    /// The approved command is still running, long enough for the activity line to show its time beside the turn's.
    Running,
    Failure,
    Edit,
    Reply,
    Reconnected,
    Aged,
    Commands,
    Plans,
    /// Eight seconds into the work: the fourth of nine reads is running.
    WorkLive,
    /// One command has failed and its retry is running.
    WorkRetry,
    /// The answer is in and the turn is over.
    WorkDone,
    /// The finished turn with its work opened. The heading stays where it was clicked, so the narrow pane shows the
    /// start of the work and not the answer.
    WorkOpen,
    /// A message and an answered permission request divide the work.
    WorkSplit,
    /// The turn failed during the retry.
    WorkFailure,
    /// The same answer without a failure.
    WorkClean,
    /// An answer that took no work.
    WorkChat,
    /// A form of one choice and a text, just opened.
    Question,
    /// Claude uses a required multi-choice field and accepts only a submitted answer.
    ClaudeQuestion,
    /// The same shape in Antigravity's own words, with both filled in.
    QuestionBoth,
    /// A form that arrived while the user was writing a prompt.
    QuestionDraft,
    /// The third of six fields, with two of its options picked.
    QuestionBatch,
    /// All six before they go out.
    QuestionReview,
    /// The row the batch left, and the agent's answer after it.
    QuestionAnswered,
    /// The same row opened.
    QuestionOpened,
    /// The question went away before it was answered.
    QuestionWithdrawn,
    /// [`Self::QuestionBatch`] at the largest text size.
    QuestionLarge,
    /// Nothing said yet, and the caret in the empty editor of an idle agent.
    PromptOpening,
    /// A follow-up of two lines being written while the agent works.
    PromptWorking,
    /// A steer would still go to the running turn. The strip shows the next turn's model.
    PromptSwitch,
    /// The real setting previews at the two baseline pane widths.
    ModelPreview,
    /// The same offer in two controls. A startup bypass must remain
    /// visible even when the native mode itself is restrictive.
    PermissionPreview,
    PermissionStaged,
    PermissionUnavailable,
    PermissionNoMatch,
    PermissionBypass,
    PermissionAgyAfter,
    PermissionSlash,
    PermissionAgySlash,
    /// After a native change the launch bypass still applies. Clear
    /// must disclose the restoration before accepting a fresh Enter.
    PermissionAgyClear,
    /// A restricted turn can hide the broader launch policy a clear restores.
    PermissionCodexClear,
    /// Focus on a different row must leave the reported check in place.
    ModelKeyboard,
    /// An agent can report a model without advertising any choices.
    ModelUnavailable,
    /// Only the changed half of a confirmed pair gets a timing note.
    ModelDuringWork,
    EffortPreview,
    CodexEffort,
    AntigravityModel,
    /// A real wheel movement in a list longer than the available room.
    ScrolledModels,
    /// The same selection after the host failed to verify it.
    PromptUnconfirmed,
    /// The turn is over and its answer is longer than the pane. The follow-up is still there.
    PromptFinished,
    /// A message the agent hasn't taken, or one a hook blocked, at a moment of its own mock.
    Pickup(super::pickup::Moment),
}

impl Frame {
    /// The example a `Work` scene pauses, and where on its clock, in milliseconds. `None` for every other scene.
    fn work(self, now: u64) -> Option<(Trace, u64)> {
        // The end of the example, four seconds after the turn's, as in the reference.
        const OVER: u64 = 55_000;
        let failing = |origin| Trace::answer(origin, false);
        let (at, trace): (u64, fn(u64) -> Trace) = match self {
            Self::WorkLive => (11_000, failing),
            Self::WorkRetry => (23_000, failing),
            Self::WorkFailure => (24_000, Trace::failure),
            Self::WorkDone | Self::WorkOpen => (OVER, failing),
            Self::WorkSplit => (OVER, Trace::split),
            Self::WorkClean => (OVER, |origin| Trace::answer(origin, true)),
            Self::WorkChat => (OVER, Trace::chat),
            _ => return None,
        };
        Some((trace(now - at), at))
    }

    /// Both kinds of answer have to be presented before the pause starts ([`present_request`]).
    fn asks(self) -> bool {
        matches!(
            self,
            Self::Approval | Self::VoiceApproval | Self::VoiceQueued
        ) || self.form().is_some()
    }

    /// The draft of a `Prompt` scene. `None` for every scene whose editor isn't focused.
    fn draft(self) -> Option<&'static str> {
        match self {
            Self::PromptOpening | Self::Pickup(_) => Some(""),
            Self::PermissionNoMatch
            | Self::PermissionCodexClear
            | Self::PermissionSlash
            | Self::PermissionAgySlash
            | Self::PermissionAgyClear => Some(""),
            Self::PermissionPreview
            | Self::PermissionStaged
            | Self::PermissionUnavailable
            | Self::PermissionBypass
            | Self::PermissionAgyAfter
            | Self::ModelPreview
            | Self::ModelKeyboard
            | Self::ModelUnavailable
            | Self::ModelDuringWork
            | Self::EffortPreview
            | Self::CodexEffort
            | Self::AntigravityModel
            | Self::ScrolledModels => Some("Check the tests too."),
            Self::PromptWorking
            | Self::PromptSwitch
            | Self::PromptUnconfirmed
            | Self::PromptFinished => Some(
                "Rerun the export check with a smaller sample.\nKeep the refunded order in the fixture.",
            ),
            _ => None,
        }
    }

    /// Where a `Question` scene has the user in the form. `None` for every scene without an open form.
    fn form(self) -> Option<Staged> {
        match self {
            Self::Question | Self::ClaudeQuestion => Some(Staged::Opened),
            Self::QuestionBoth => Some(Staged::Both("With oat milk")),
            Self::QuestionBatch | Self::QuestionLarge => Some(Staged::Several),
            Self::QuestionReview => Some(Staged::Review),
            _ => None,
        }
    }
}

/// Keep the stream and the view alive together. Only the view slot has to be shared with the connection observer.
struct Fixture {
    frame: Frame,
    opened: Opened,
    view: Rc<RefCell<Option<Entity<DirectAgentView>>>>,
    staged: Cell<bool>,
    /// Whether the request or form has been shown and its guard waited out ([`present_request`]).
    presented: Cell<bool>,
    /// Advance past the entrance before inspecting or scrolling its rows.
    settled: Cell<bool>,
    scrolled: Cell<bool>,
}

/// Open against the same fake helm as the input tests. The fake transfer service leaves the recording in flight
/// until the screenshot has been taken.
pub(super) fn setup(state: &SceneState, frame: Frame, cx: &mut App) {
    let (mut helm, handle, events) = FakeHelm::new();
    let connection = session::start(handle, events, None, cx);
    let (transfers, served) = FakeTransfers::new();
    connection.update(cx, |connection, _| connection.serve_transfers(served));
    let sessions = match frame {
        Frame::Pickup(moment) => direct_sessions_for(moment.harness()),
        Frame::ClaudeQuestion => direct_sessions_for(farhelm_proto::LaunchHarness::ClaudeDirect),
        Frame::PermissionPreview
        | Frame::PermissionStaged
        | Frame::PermissionUnavailable
        | Frame::PermissionNoMatch
        | Frame::PermissionCodexClear
        | Frame::PermissionSlash
        | Frame::ModelPreview
        | Frame::ModelKeyboard
        | Frame::ModelUnavailable
        | Frame::ModelDuringWork
        | Frame::CodexEffort => direct_sessions_for(farhelm_proto::LaunchHarness::CodexDirect),
        Frame::PermissionBypass
        | Frame::PermissionAgyAfter
        | Frame::PermissionAgySlash
        | Frame::PermissionAgyClear
        | Frame::EffortPreview
        | Frame::AntigravityModel
        | Frame::ScrolledModels => {
            direct_sessions_for(farhelm_proto::LaunchHarness::AntigravityAcp)
        }
        Frame::PromptSwitch | Frame::PromptUnconfirmed => {
            direct_sessions_for(farhelm_proto::LaunchHarness::CodexDirect)
        }
        _ => direct_sessions(),
    };
    helm.connect(vec![sessions, empty_preferences()]);
    let opened = Opened::default();
    let view = Rc::new(RefCell::new(None));
    state.keep.borrow_mut().push(Box::new(Fixture {
        frame,
        opened: opened.clone(),
        view: view.clone(),
        staged: Cell::new(false),
        presented: Cell::new(false),
        settled: Cell::new(false),
        scrolled: Cell::new(false),
    }));
    let source = connection.clone();
    once_ui_session(state, (helm, transfers), connection, cx, move |cx| {
        let session = source.read(cx).session().unwrap().clone();
        let target = DirectAgentTarget {
            session: "s1".into(),
            lease: AttachmentLease::new(),
        };
        let size = if frame == Frame::QuestionLarge {
            TextSize::new(TextSize::MAX)
        } else {
            text_size::current(cx)
        };
        let metrics = CellMetrics::measure(size, cx).unwrap();
        let agent = cx
            .new(|cx| DirectAgentView::new(&session, target, metrics, opener(opened.clone()), cx));
        let mut slot = opened.fake.borrow_mut();
        let fake = slot.as_mut().unwrap();
        fake.attach();
        deliver(fake, conversation(frame, cx));
        fake.replay_complete();
        *view.borrow_mut() = Some(agent);
    });
}

/// Before setup and while the fake helm is connecting, the first frame has no view yet.
pub(super) fn draw(state: &SceneState, _: &mut Window, _: &mut App) -> AnyElement {
    let view = state.keep.borrow().iter().find_map(|item| {
        item.downcast_ref::<Fixture>()
            .and_then(|fixture| fixture.view.borrow().clone())
    });
    div()
        .relative()
        .size_full()
        .children(view)
        .into_any_element()
}

/// Distinguish a missing editor from a stalled initial connection or replay when the frame budget runs out.
pub(super) fn staging_status(state: &SceneState, cx: &App) -> Option<String> {
    let keep = state.keep.borrow();
    let fixture = keep
        .iter()
        .find_map(|item| item.downcast_ref::<Fixture>())?;
    let slot = fixture.view.borrow();
    let Some(view) = slot.as_ref() else {
        return Some("still connecting to the fake helm".into());
    };
    let agent = view.read(cx);
    Some(format!(
        "live={}, editor={}, staged={}",
        agent.is_live(),
        agent.composer_state().is_some(),
        fixture.staged.get()
    ))
}

/// Show the waiting request to the user and wait out its guard, so that the scene has the answerable look (R-N40W8).
/// Until then the bar or form is dimmed, and headless draws alone would leave it so: they never deliver the next-frame callback
/// that starts the guard. The window must already have been drawn active, or there is no such callback yet.
fn present_request(state: &SceneState, window: &mut Window, cx: &mut App) {
    window.simulate_next_frame(cx);
    state.advance_clock.set(Some(ASK_GUARD));
}

/// A live view's first draw creates the editor. Stage the draft, recording or second attachment once at that
/// boundary, then let the golden harness settle the resulting frames before it compares pixels.
pub(super) fn advance(state: &SceneState, window: &mut Window, cx: &mut App) -> bool {
    let keep = state.keep.borrow();
    let Some(fixture) = keep.iter().find_map(|item| item.downcast_ref::<Fixture>()) else {
        return false;
    };
    let Some(view) = fixture.view.borrow().clone() else {
        return true;
    };
    // Once the user is in a form there is no editor to wait for. Present the staged frame before looking for it.
    let frame = fixture.frame;
    if fixture.staged.get() && frame.asks() && !fixture.presented.replace(true) {
        present_request(state, window, cx);
        return true;
    }
    if fixture.staged.get() && frame.form().is_some() {
        return false;
    }
    let Some(editor) = view
        .read(cx)
        .composer_state()
        .filter(|_| view.read(cx).is_live())
    else {
        return true;
    };
    if fixture.staged.replace(true) {
        if matches!(
            frame,
            Frame::PermissionNoMatch
                | Frame::PermissionCodexClear
                | Frame::PermissionSlash
                | Frame::PermissionAgySlash
                | Frame::PermissionAgyClear
        ) {
            window.simulate_next_frame(cx);
            // Restoring a draft deliberately leaves the menu closed.
            // Send a user edit after the focused editor has registered.
            if !fixture.presented.replace(true) {
                assert!(window.driver_insert_text(
                    if frame == Frame::PermissionNoMatch {
                        "/permission nowhere"
                    } else if matches!(
                        frame,
                        Frame::PermissionAgyClear | Frame::PermissionCodexClear
                    ) {
                        "/clear"
                    } else {
                        "/permission "
                    },
                    cx
                ));
                return true;
            }
            if !fixture.settled.replace(true) {
                state.advance_clock.set(Some(Duration::from_millis(500)));
                return true;
            }
            assert!(
                window
                    .driver_nodes()
                    .iter()
                    .any(|n| n.element_id.as_deref() == Some("direct-agent-slash"))
            );
            return false;
        }
        if matches!(
            frame,
            Frame::PermissionPreview
                | Frame::PermissionStaged
                | Frame::PermissionUnavailable
                | Frame::PermissionBypass
                | Frame::PermissionAgyAfter
                | Frame::ModelPreview
                | Frame::ModelKeyboard
                | Frame::ModelUnavailable
                | Frame::ModelDuringWork
                | Frame::EffortPreview
                | Frame::CodexEffort
                | Frame::AntigravityModel
                | Frame::ScrolledModels
        ) {
            // Headless draws alone never announce presentation. Give the
            // conversation one visible frame before moving the pointer.
            if !fixture.presented.replace(true) {
                window.simulate_next_frame(cx);
                let id = if matches!(
                    frame,
                    Frame::PermissionPreview
                        | Frame::PermissionStaged
                        | Frame::PermissionUnavailable
                        | Frame::PermissionBypass
                        | Frame::PermissionAgyAfter
                ) {
                    "direct-agent-setting-Permissions"
                } else if matches!(
                    frame,
                    Frame::ModelPreview
                        | Frame::ModelKeyboard
                        | Frame::ModelUnavailable
                        | Frame::ModelDuringWork
                        | Frame::AntigravityModel
                        | Frame::ScrolledModels
                ) {
                    "direct-agent-setting-Model"
                } else {
                    "direct-agent-setting-Effort"
                };
                let at = window
                    .driver_nodes()
                    .iter()
                    .find(|n| n.element_id.as_deref() == Some(id))
                    .expect("setting visible")
                    .visible_bounds
                    .center();
                window.dispatch_event(
                    gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                        position: at,
                        pressed_button: None,
                        modifiers: gpui::Modifiers::default(),
                    }),
                    cx,
                );
                if matches!(frame, Frame::ModelKeyboard | Frame::PermissionStaged) {
                    for event in crate::test_support::click_at(at) {
                        window.dispatch_event(event, cx);
                    }
                } else {
                    state.advance_clock.set(Some(Duration::from_millis(300)));
                }
                return true;
            }
            if window
                .driver_nodes()
                .iter()
                .any(|n| n.element_id.as_deref() == Some("prompt-setting-menu"))
            {
                // Capture settled pixels, not the first transparent frame.
                if !fixture.settled.replace(true) {
                    state.advance_clock.set(Some(Duration::from_millis(100)));
                    return true;
                }
                if matches!(frame, Frame::ModelKeyboard | Frame::PermissionStaged)
                    && !fixture.scrolled.replace(true)
                {
                    window.simulate_next_frame(cx);
                    window.dispatch_event(
                        gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                            native_key: None,
                            keystroke: gpui::Keystroke::parse("down").expect("valid key"),
                            is_held: false,
                            prefer_character_input: false,
                        }),
                        cx,
                    );
                    return true;
                }
                if frame == Frame::ScrolledModels && !fixture.scrolled.replace(true) {
                    let position = window
                        .driver_nodes()
                        .iter()
                        .find(|n| n.element_id.as_deref() == Some("prompt-setting-menu"))
                        .unwrap()
                        .visible_bounds;
                    // The pane is inset twelve pixels on every side. A
                    // window-relative cap would cover its top margin.
                    assert!(position.top() >= gpui::px(12.), "{position:?}");
                    let position = position.center();
                    window.dispatch_event(
                        gpui::PlatformInput::Scroll(gpui::ScrollEvent {
                            position,
                            delta: gpui::ScrollDelta::Pixels(gpui::point(
                                gpui::px(0.),
                                gpui::px(-500.),
                            )),
                            ..Default::default()
                        }),
                        cx,
                    );
                    return true;
                }
                return false;
            }
            return true;
        }
        if frame == Frame::Upload {
            // The bar under the transcript says it, not the strip.
            assert!(view.read(cx).attachment_lines(cx).is_empty());
            assert!(voice::recordings::kept("s1", cx).is_some());
            assert_eq!(view.read(cx).attachments().read(cx).outstanding(), 1);
        }
        return false;
    }
    if matches!(frame, Frame::Approval | Frame::VoiceApproval) {
        assert!(view.read(cx).rendered_request().is_some());
        editor.set_text_at_end("Keep the missing quota case.", window, cx);
    }
    if frame.asks() {
        // A request in a window nobody is using takes no answer. The next step presents it (`present_request`).
        window.activate_window();
    }
    match frame {
        Frame::Listening | Frame::VoiceApproval => {
            // An inactive window deliberately leaves the level meter at rest.
            window.activate_window();
            controller::show_listening(view.entity_id(), frame == Frame::Listening, false, cx);
            let controller::Phase::Listening { level, .. } = controller::status(cx).unwrap().phase
            else {
                unreachable!()
            };
            level.publish(&[4096, -4096]);
            // The drawn times count from here. With a request waiting, its guard takes up the last of the three seconds.
            let mut rest = Duration::from_secs(3);
            if frame == Frame::VoiceApproval {
                rest -= ASK_GUARD;
            }
            state.advance_clock.set(Some(rest));
        }
        Frame::Upload => {
            let (id, _) = voice::recordings::six_seconds("s1", DEFAULT_VOICE_PREAMBLE, cx);
            view.update(cx, |agent, cx| agent.voice_attach(id, None, cx));
        }
        // These are about what is inside the work, so they open it as a user who looks for that would.
        Frame::Commands => open_work(&view, "profile", cx),
        Frame::Reads => open_work(&view, "upload", cx),
        Frame::Failure => open_work(&view, "run", cx),
        Frame::Edit => {
            open_work(&view, "fix", cx);
            open_tool(&view, "fix", cx);
        }
        Frame::VoiceExpanded => {
            open_work(&view, "wav", cx);
            open_tool(&view, "wav", cx);
            open_line(&view, &recording_line(), cx);
        }
        Frame::VoiceOpen => open_recording(&view, WAV, cx),
        Frame::WorkOpen => open_work(&view, "cat", cx),
        Frame::QuestionDraft => {
            editor.set_text_at_end("Also include a checksum for each file.", window, cx);
        }
        Frame::QuestionOpened => open_question(&view, cx),
        Frame::Sending => {
            editor.set_text_at_end(QUESTION, window, cx);
            view.update(cx, |agent, cx| agent.submit(window, cx));
        }
        Frame::Reconnected | Frame::VoiceReconnected => {
            if frame == Frame::Reconnected {
                editor.set_text_at_end("What about negative quotas?", window, cx);
            } else {
                // Open it on the first attachment. The second must keep that choice on its own.
                open_recording(&view, WAV, cx);
            }
            let mut slot = fixture.opened.fake.borrow_mut();
            let fake = slot.as_mut().unwrap();
            fake.drop_proven_link();
            fake.attach();
            deliver(fake, conversation(frame, cx));
            fake.replay_complete();
        }
        _ => {}
    }
    if let Some(at) = frame.form() {
        stage_form(&view, at, window, cx);
    }
    if let Some(draft) = frame.draft() {
        editor.set_text_at_end(draft, window, cx);
        // There is a caret only in the focused editor of a window in use.
        window.activate_window();
        let handle = view.read(cx).focus_handle().clone();
        let chosen = focus::Mark::take(cx);
        focus::choose_terminal(&handle, &chosen, window, cx);
    }
    true
}

/// Synthetic reports exercise both timing policies without contacting
/// a provider. The three immediate choices omit an unadvertised Auto.
fn permission_fixture(
    codex: bool,
    bypass: bool,
) -> farhelm_proto::direct_agent::permissions::PermissionOffer {
    use farhelm_proto::direct_agent::permissions::*;
    let rows = if codex {
        [
            (
                "Read-only",
                "Read files without requesting more access.",
                PermissionRisk::Restricted,
            ),
            (
                "Workspace write",
                "Write in the workspace. Review requests outside it automatically.",
                PermissionRisk::Restricted,
            ),
            (
                "Full access",
                "Can change or delete files outside the workspace without asking.",
                PermissionRisk::Unrestricted,
            ),
        ]
    } else {
        [
            (
                "Default",
                if bypass {
                    "Use the default mode."
                } else {
                    "Your permission rules still apply."
                },
                PermissionRisk::Restricted,
            ),
            (
                "Accept edits",
                "Allow workspace edits without asking.",
                PermissionRisk::Unknown,
            ),
            (
                "Plan",
                "Access limits are unconfirmed.",
                PermissionRisk::Unknown,
            ),
        ]
    };
    PermissionOffer {
        binding: Some(PermissionBinding {
            viewer: [1; 16],
            run: [2; 16],
            conversation: 1,
            revision: 1,
        }),
        scope: if codex {
            PermissionScope::NextTurn
        } else {
            PermissionScope::Immediately
        },
        choices: rows
            .into_iter()
            .map(|(name, reason, risk)| PermissionChoice {
                id: name.into(),
                name: name.into(),
                explanation: Some(reason.into()),
                risk,
            })
            .collect(),
        current: Some(rows[usize::from(codex)].0.into()),
        pending: None,
        summary: PermissionSummary {
            launch_bypass: bypass,
            source: PermissionEvidence::Reported,
            risk: PermissionRisk::Restricted,
            ..Default::default()
        },

        restore_on_clear: None,
        clear_unavailable: None,
        unavailable: None,
    }
}

const WAV: &str = "/workspace/.local/share/farhelm/supervisor/sessions/63e7bce0-32a6-47ee-9543-a81718f25d2a/attachments/recordings/voice-1.wav";

/// The expanded scene needs the same source line for its fold key, including the Markdown markers.
fn recording_line() -> String {
    format!("I heard this in [voice-1.wav](file://{WAV}):")
}

/// Use host times relative to the renderer's frozen clock so the running counts and the reply ages are reproducible.
fn conversation(frame: Frame, cx: &App) -> Event {
    let now = u64::try_from(
        ticker::wall_now(cx)
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap();
    if let Some((trace, at)) = frame.work(now) {
        return trace.snapshot(at);
    }
    match frame {
        Frame::Pickup(moment) => moment.snapshot(now),
        Frame::PermissionPreview
        | Frame::PermissionStaged
        | Frame::PermissionUnavailable
        | Frame::PermissionBypass
        | Frame::PermissionAgyAfter
        | Frame::PermissionNoMatch
        | Frame::PermissionCodexClear
        | Frame::PermissionSlash
        | Frame::PermissionAgySlash
        | Frame::PermissionAgyClear
        | Frame::ModelPreview
        | Frame::ModelKeyboard
        | Frame::ModelUnavailable
        | Frame::ModelDuringWork
        | Frame::EffortPreview
        | Frame::CodexEffort
        | Frame::AntigravityModel
        | Frame::ScrolledModels => {
            let codex = matches!(
                frame,
                Frame::PermissionPreview
                    | Frame::PermissionStaged
                    | Frame::PermissionUnavailable
                    | Frame::PermissionNoMatch
                    | Frame::PermissionCodexClear
                    | Frame::PermissionSlash
                    | Frame::ModelPreview
                    | Frame::ModelKeyboard
                    | Frame::ModelUnavailable
                    | Frame::ModelDuringWork
                    | Frame::CodexEffort
            );
            let mut meta = reported(
                if codex {
                    ["GPT-6.3-Astra", "medium", "Workspace write"]
                } else {
                    ["Gemini Carbon", "High", "Default"]
                }
                .map(Some),
            );
            if codex {
                meta.mid_turn_behavior = MidTurnBehavior::Steer
            }
            // The reference visits Effort after selecting the second model.
            // Codex still reports the old pair while Antigravity has applied it.
            let catalogs = if codex {
                [
                    (0, vec!["GPT-6.3-Astra", "GPT-6.2-Sol", "GPT-6.1-Sol"]),
                    (1, vec!["low", "medium", "high", "xhigh"]),
                ]
            } else {
                [
                    (
                        usize::from(frame == Frame::EffortPreview),
                        vec!["Gemini Neon", "Gemini Carbon"],
                    ),
                    (2, vec!["Low", "Medium", "High"]),
                ]
            };
            for (option, (current, names)) in meta.config_options.iter_mut().zip(catalogs) {
                option.current = names[current].to_owned();
                option.choices = names
                    .into_iter()
                    .map(|name| farhelm_proto::direct_agent::ConfigChoice {
                        id: name.into(),
                        name: name.into(),
                    })
                    .collect();
            }
            if matches!(
                frame,
                Frame::PermissionPreview
                    | Frame::PermissionStaged
                    | Frame::PermissionUnavailable
                    | Frame::PermissionBypass
                    | Frame::PermissionAgyAfter
                    | Frame::PermissionNoMatch
                    | Frame::PermissionCodexClear
                    | Frame::PermissionSlash
                    | Frame::PermissionAgySlash
                    | Frame::PermissionAgyClear
            ) {
                use farhelm_proto::direct_agent::permissions::PendingPermissionChange;
                let mut offer = permission_fixture(
                    codex,
                    matches!(
                        frame,
                        Frame::PermissionBypass
                            | Frame::PermissionAgyAfter
                            | Frame::PermissionAgyClear
                    ),
                );
                // Keep a wire-only ID out of the evidence line.
                offer.choices[usize::from(codex)].id = "native-current".into();
                offer.current = Some("native-current".into());
                if matches!(frame, Frame::PermissionAgyClear | Frame::PermissionAgyAfter) {
                    use farhelm_proto::direct_agent::permissions::{
                        PermissionChoice, PermissionRisk,
                    };
                    offer.current = Some("Plan".into());
                    offer.summary.risk = PermissionRisk::Unknown;
                    offer.restore_on_clear = Some(PermissionChoice {
                        id: "native-current".into(),
                        name: "Default".into(),
                        risk: PermissionRisk::Restricted,
                        explanation: None,
                    });
                } else if frame == Frame::PermissionCodexClear {
                    offer.current = Some(offer.choices[0].id.clone());
                    offer.summary.observed_unrestricted = true;
                    offer.restore_on_clear = Some(offer.choices[2].clone());
                } else if frame == Frame::PermissionStaged {
                    offer.pending = Some(PendingPermissionChange {
                        request: [3; 16],
                        choice: "Full access".into(),
                        dispatched: false,
                    });
                    offer.summary.pending_elevation = true;
                } else if frame == Frame::PermissionUnavailable {
                    offer.summary = Default::default();
                    offer.current = None;
                    offer.binding = None;
                    offer.unavailable = Some("Wait for the current turn to finish.".into());
                }
                meta.permissions = Some(Box::new(offer));
            }
            if frame == Frame::ModelUnavailable {
                // With no other setting this highlight must also fit the
                // pointed end of the ribbon.
                meta.config_options.truncate(1);
                meta.config_options[0].choices.clear();
                meta.modes.clear();
                meta.current_mode = None;
            }
            if matches!(frame, Frame::CodexEffort | Frame::ModelDuringWork) {
                meta.config_options[0].pending = Some("GPT-6.2-Sol".into());
                meta.config_options[1].pending = Some("medium".into());
                meta.config_options[1].choices.pop();
                meta.selection_phase = Some(SelectionPhase::NextStart);
            }
            if frame == Frame::ScrolledModels {
                meta.config_options[0].choices.extend((0..25).map(|i| {
                    farhelm_proto::direct_agent::ConfigChoice {
                        id: format!("fixture-{i}"),
                        name: format!("Fixture {i}"),
                    }
                }));
            }
            let base = if frame == Frame::ModelDuringWork {
                checks(Frame::PromptWorking, now)
            } else {
                snapshot(previous_exchange(), None, vec![])
            };
            let Event::Snapshot(mut snap) = base else {
                unreachable!()
            };
            snap.meta = meta;
            Event::Snapshot(snap)
        }
        Frame::Idle => snapshot(vec![], None, vec![]),
        Frame::Listening | Frame::Upload | Frame::Sending => {
            snapshot(previous_exchange(), None, vec![])
        }
        Frame::Typed
        | Frame::Voice
        | Frame::VoiceExpanded
        | Frame::VoiceClosed
        | Frame::VoiceOpen
        | Frame::VoiceMixed
        | Frame::VoiceEdited
        | Frame::VoiceReconnected => testing(frame, now),
        Frame::Commands => commands(now),
        Frame::Plans => plans(now),
        Frame::ClaudeQuestion
        | Frame::Question
        | Frame::QuestionBoth
        | Frame::QuestionDraft
        | Frame::QuestionBatch
        | Frame::QuestionReview
        | Frame::QuestionAnswered
        | Frame::QuestionOpened
        | Frame::QuestionWithdrawn
        | Frame::QuestionLarge => asked(frame, now),
        Frame::PromptOpening
        | Frame::PromptWorking
        | Frame::PromptSwitch
        | Frame::PromptUnconfirmed
        | Frame::PromptFinished => checks(frame, now),
        _ => quota(frame, now),
    }
}

/// The prompt that starts the turn in the quota scenes.
const QUESTION: &str = "Zero still allows uploads. Fix it and add a regression test.";

fn prompt(text: &str) -> Event {
    Event::UserPrompt {
        synthetic: false,
        text: text.into(),
        attachments: vec![],
        recordings: vec![],
        prompt_id: None,
    }
}

pub(super) fn reply(text: &str, at: u64) -> Event {
    Event::AssistantTextDelta {
        // The closing checklist continues the answer at the same instant.
        item_id: format!("reply-{at}"),
        revision: crate::direct_agent::tests::next_revision(),
        replace: false,
        text: text.into(),
        observed_at_ms: Some(at),
    }
}

pub(super) fn done(turn: u64, at: u64) -> Event {
    Event::TurnFinished {
        turn,
        stop_reason: StopReason::EndTurn,
        finished_at_ms: Some(at),
    }
}

pub(super) fn start(id: &str, kind: ToolKind, title: &str, at: u64, body: Vec<ToolBody>) -> Event {
    Event::ToolCallStarted {
        diff_totals: None,
        omitted_parts: 0,
        id: id.into(),
        kind,
        title: title.into(),
        started_at_ms: Some(at),
        locations: vec![],
        body,
    }
}

/// Keep the original body unless the command reported its output on completion.
pub(super) fn finish(id: &str, at: u64, outcome: ToolOutcome, output: Option<&str>) -> Event {
    Event::ToolCallFinished {
        exit_code: None,
        diff_totals: None,
        omitted_parts: 0,
        id: id.into(),
        outcome,
        finished_at_ms: Some(at),
        body: output.map(|text| vec![ToolBody::Text { text: text.into() }]),
    }
}

/// Stage the same six seconds as the upload. Editing the instruction leaves the recording attached
/// and all the text visible. A line typed before dictating leaves the instruction intact.
fn dictated(frame: Frame) -> QueuedPrompt {
    let prefix = if frame == Frame::VoiceMixed {
        "Check the sound quality too.\n"
    } else {
        ""
    };
    let mut text = format!("{prefix}{DEFAULT_VOICE_PREAMBLE}");
    let instruction = if frame == Frame::VoiceEdited {
        text = text.replace("my next prompt", "a microphone test");
        assert_ne!(text, DEFAULT_VOICE_PREAMBLE);
        None
    } else {
        Some(prefix.len()..text.len())
    };
    let attachments = vec![WAV.into()];
    let recordings = vec![PromptRecording {
        attachment: 0,
        duration_ms: 6_000,
        instruction,
    }];
    QueuedPrompt {
        wait: None,
        checkpoint_bytes: farhelm_proto::direct_agent::queued_prompt_bytes(
            &text,
            &attachments,
            &recordings,
            Some("voice"),
        ),
        synthetic: false,
        text,
        attachments,
        recordings,
        prompt_id: "voice".into(),
    }
}

/// Keep the read title and reply in the two complete exchanges. Stop the prompt comparisons before
/// the read so the reply doesn't push the expanded instruction and path out of the narrow pane.
fn testing(frame: Frame, now: u64) -> Event {
    let first = if frame == Frame::Typed {
        now
    } else {
        now - 24_000
    };
    let mut events = vec![
        prompt("Testing, testing."),
        Event::TurnStarted { turn: 1, started_at_ms: first - 8_000 },
        Event::ThoughtDelta {
            item_id: format!("item-{}", crate::direct_agent::tests::next_revision()),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            text: "The user is checking that the session can receive a prompt and return an answer. I’ll check the project instructions before replying.\nThere’s no change to make.".into(),
        },
        start("guide", ToolKind::Read, "AGENTS.md", first - 6_000, vec![]),
        finish("guide", first - 4_000, ToolOutcome::Completed, None),
        start("readme", ToolKind::Read, "README.md", first - 3_000, vec![]),
        finish("readme", first - 1_000, ToolOutcome::Completed, None),
        reply("I got your message.", first),
        done(1, first),
    ];
    if frame != Frame::Typed {
        let QueuedPrompt {
            text,
            attachments,
            recordings,
            ..
        } = dictated(frame);
        events.extend([
            Event::UserPrompt {
                synthetic: false,
                text,
                attachments,
                recordings,
                prompt_id: None,
            },
            Event::TurnStarted {
                turn: 2,
                started_at_ms: now - 8_000,
            },
        ]);
        if !matches!(frame, Frame::Voice | Frame::VoiceExpanded) {
            let mut turn = turn_one().unwrap();
            turn.turn = 2;
            turn.started_at_ms = now - 8_000;
            return snapshot(events, Some(turn), vec![]);
        }
        events.extend([
            start(
                "wav",
                ToolKind::Read,
                WAV,
                now - 6_000,
                vec![ToolBody::Text {
                    text: "WAV · mono · 16 kHz · 6 seconds".into(),
                }],
            ),
            finish("wav", now - 2_000, ToolOutcome::Completed, None),
            reply(
                &format!(
                    "{}\n\n> Can you hear me now?\n\nYes, *loud and clear*.\nRecording: {WAV}",
                    recording_line()
                ),
                now,
            ),
            done(2, now),
        ]);
    }
    snapshot(events, None, vec![])
}

/// The recording and approval scenes share the same history so we can see how much room the controls take.
fn previous_exchange() -> Vec<Event> {
    vec![
        prompt("What does a missing quota mean?"),
        Event::AssistantTextDelta {
            item_id: format!("item-{}", crate::direct_agent::tests::next_revision()),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            text: "It means unlimited. A quota of zero should block all uploads.".into(),
            observed_at_ms: None,
        },
    ]
}

/// A question whose answer is a table, with what makes tables hard to lay out: dates and counts that mustn't wrap, a
/// long list of links beside single ones, code, emphasis, an empty cell and a summary that has to give way.
fn plans(now: u64) -> Event {
    let at = |s: u64| now - (90 - s) * 1000;
    let rows = [
        (
            "12-21 23:46",
            "readable-replies",
            &[421, 422][..],
            "Draw links and quotes in replies and shorten long paths.",
        ),
        (
            "12-21 23:45",
            "voice-prompts",
            &[419, 420],
            "Show each recording on one expandable line.",
        ),
        (
            "12-21 23:43",
            "sandbox-create-flows",
            &[418],
            "Choose a host while creating a sandbox.",
        ),
        (
            "12-21 19:52",
            "agent-turn-layout",
            &[410, 412, 414, 416],
            "Keep the current action visible above the editor, *also while it waits*.",
        ),
        (
            "12-21 19:09",
            "environment-consent",
            &[409],
            "Confirm billable work before starting a machine.",
        ),
        (
            "12-21 17:48",
            "model-picker",
            &[407],
            "Group model choices by family in the launcher.",
        ),
        (
            "12-21 16:00",
            "recipe-readiness",
            &[],
            "Show which recipes are ready at each destination.",
        ),
    ];
    let mut text = String::from(
        "**7 plans** landed on main. Here is the list, newest first.\n\n\
         | Landed | Plan | PRs | Files | Summary |\n|---|---|---|--:|---|\n",
    );
    for (row, (landed, plan, prs, summary)) in rows.into_iter().enumerate() {
        let links: Vec<String> = prs
            .iter()
            .map(|pr| format!("[#{pr}](https://github.com/example/app/pull/{pr})"))
            .collect();
        text += &format!(
            "| {landed} | `{plan}` | {} | {} | {summary} |\n",
            links.join(", "),
            row * 7 + 4
        );
    }
    text += "\n`agent-turn-layout` was the largest of them.";
    snapshot(
        vec![
            prompt("Which plans landed in the last 24 hours?"),
            Event::TurnStarted {
                turn: 1,
                started_at_ms: at(0),
            },
            reply(&text, at(30)),
            done(1, at(31)),
        ],
        None,
        vec![],
    )
}

/// A short question answered after several long commands. The harness reports that each one completed
/// without saying how it exited, so only the reported failure deserves the reader's attention.
fn commands(now: u64) -> Event {
    let at = |s: u64| now - (90 - s) * 1000;
    let output = |line: &str, count: usize| {
        (1..=count)
            .map(|n| format!("{line} {n}"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let mut events = vec![
        prompt("Are the upload tests still slow?"),
        Event::TurnStarted {
            turn: 1,
            started_at_ms: at(0),
        },
    ];
    for (id, title, from, to, outcome, text) in [
        (
            "list",
            "rg --files --glob '*.test.ts' src/upload src/quota",
            2,
            3,
            ToolOutcome::Completed,
            output("src/upload/case.test.ts", 40),
        ),
        (
            "time",
            "npm test -- --reporter=verbose --testTimeout=60000 src/upload src/quota",
            4,
            46,
            ToolOutcome::Completed,
            output("ok upload case", 212),
        ),
        (
            "log",
            "git log --oneline --since='2 weeks ago' -- src/upload",
            47,
            48,
            ToolOutcome::Completed,
            output("a41c9e2 upload change", 18),
        ),
        (
            "profile",
            "npm test -- --cpu-prof",
            49,
            52,
            ToolOutcome::Failed,
            "Error: ENOSPC: no space left".into(),
        ),
        (
            "clean",
            "rm -rf coverage",
            53,
            54,
            ToolOutcome::Completed,
            String::new(),
        ),
    ] {
        events.push(start(id, ToolKind::Execute, title, at(from), vec![]));
        events.push(finish(
            id,
            at(to),
            outcome,
            (!text.is_empty()).then_some(text.as_str()),
        ));
    }
    events.extend([
        reply(
            "Yes. They took 42 seconds, almost all of it in one retry test that waits on a real clock.",
            at(60),
        ),
        done(1, at(60)),
    ]);
    snapshot(events, None, vec![])
}

/// The question form reference's conversation: an earlier exchange, a turn that looks around and says what it found, and
/// the form. Keep the conversation fixed when comparing the two agents' question controls.
fn asked(frame: Frame, now: u64) -> Event {
    let batch = matches!(
        frame,
        Frame::QuestionBatch
            | Frame::QuestionReview
            | Frame::QuestionAnswered
            | Frame::QuestionOpened
            | Frame::QuestionLarge
    );
    let mut form = match frame {
        Frame::ClaudeQuestion => {
            use farhelm_proto::direct_agent::{QuestionField, QuestionFieldKind, QuestionOption};
            // AskUserQuestion gives the header and the actual question separately. Both need to fit.
            let options = [
                ("CSV", "Open the report in a spreadsheet."),
                ("JSON", "Keep types and nested fields."),
                ("TSV", "Avoid quoting commas in addresses."),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (label, detail))| QuestionOption {
                id: format!("option-{i}"),
                label: label.into(),
                description: Some(detail.into()),
            })
            .collect();
            let field = QuestionField {
                id: "field-0".into(),
                title: "Formats".into(),
                description: Some("Which export formats should the report offer?".into()),
                required: true,
                kind: QuestionFieldKind::MultiChoice {
                    options,
                    min_items: Some(1),
                    max_items: None,
                    default: None,
                },
            };
            let mut request = crate::direct_agent::question::tests::request("form", vec![field]);
            request.submit_only = true;
            request.message = "Claude is asking for input.".into();
            request
        }
        _ if batch => export_batch("form"),
        Frame::QuestionBoth => drink("form"),
        _ => export_format("form"),
    };
    form.tool_call = Some("ask".into());
    let started = now - if batch { 65_000 } else { 12_000 };
    let mut events = vec![
        prompt("What does the report include?"),
        Event::TurnStarted {
            turn: 1,
            started_at_ms: now - 425_000,
        },
        reply(
            "Orders, totals and the date of each purchase.",
            now - 420_000,
        ),
        done(1, now - 420_000),
        prompt(if batch {
            "Plan the export settings. Ask me about the defaults first."
        } else {
            "Add an export button to the reports page."
        }),
        Event::TurnStarted {
            turn: 2,
            started_at_ms: started,
        },
    ];
    for (id, kind, title) in [
        ("reports", ToolKind::Read, "reports.ts"),
        ("test", ToolKind::Read, "export.test.ts"),
        ("handlers", ToolKind::Search, "download handlers"),
        ("settings", ToolKind::Read, "settings.ts"),
    ] {
        events.push(start(id, kind, title, started + 1_000, vec![]));
        events.push(finish(id, started + 5_000, ToolOutcome::Completed, None));
    }
    events.push(reply(
        "The report already has a download action. I can reuse it.",
        started + 6_000,
    ));
    events.push(start(
        "ask",
        ToolKind::Other,
        if frame == Frame::ClaudeQuestion {
            "AskUserQuestion"
        } else {
            "ask_question"
        },
        started + 7_000,
        vec![],
    ));
    let mut turn = turn_one();
    if let Some(turn) = &mut turn {
        turn.turn = 2;
        turn.started_at_ms = started;
    }
    let outcome = match frame {
        Frame::QuestionAnswered | Frame::QuestionOpened => Some(answered_with(
            &form,
            vec![
                Some(chose(0)),
                None,
                Some(QuestionValue::MultiChoice {
                    options: vec!["opt-0".into(), "opt-1".into()],
                }),
                None,
                Some(chose(0)),
                None,
            ],
        )),
        Frame::QuestionWithdrawn => Some(settled(&form, QuestionOutcome::Withdrawn)),
        _ => None,
    };
    let Some(mut outcome) = outcome else {
        let Event::Snapshot(mut snapshot) = snapshot(events, turn, vec![]) else {
            unreachable!()
        };
        snapshot.pending_questions.push(form);
        return Event::Snapshot(snapshot);
    };
    let Event::QuestionResolved { resolved_at_ms, .. } = &mut outcome else {
        unreachable!()
    };
    *resolved_at_ms = Some(now - 3_000);
    events.push(finish("ask", now - 3_000, ToolOutcome::Completed, None));
    events.push(outcome);
    if frame == Frame::QuestionWithdrawn {
        return snapshot(events, turn, vec![]);
    }
    events.push(reply(
        "I’ll use Downloads, offer CSV and JSON, and write dates as ISO 8601.",
        now,
    ));
    events.push(done(2, now));
    snapshot(events, None, vec![])
}

/// The prompt reference's conversation at 14 and 30 seconds of its clock, and before its first prompt. The turn's and
/// the command's times are the ones the reference shows, which it reaches by a jump of its clock.
fn checks(frame: Frame, now: u64) -> Event {
    let mut events = Vec::new();
    let mut turn = None;
    if frame != Frame::PromptOpening {
        let began = now - 107_000;
        events.extend([
            prompt("Which release checks are still open?"),
            Event::TurnStarted {
                turn: 1,
                started_at_ms: began,
            },
        ]);
        for (id, kind, title) in [
            ("release", ToolKind::Read, "release.md"),
            ("fixtures", ToolKind::Read, "fixtures.csv"),
        ] {
            events.push(start(id, kind, title, began + 3_000, vec![]));
            events.push(finish(id, began + 4_000, ToolOutcome::Completed, None));
        }
        const COMMAND: &str = "check-release --summary";
        events.push(start(
            "check",
            ToolKind::Execute,
            COMMAND,
            now - 90_000,
            vec![],
        ));
        let finished = frame == Frame::PromptFinished;
        if finished {
            events.push(finish("check", now - 20_000, ToolOutcome::Completed, None));
        }
        events.push(reply(
            "Checking the release queue and the latest test results…\n\nTwo checks are still open. The export test \
             needs a sample file. The installer is running on a clean machine.",
            now,
        ));
        if !finished {
            turn = turn_one();
            turn.as_mut().unwrap().started_at_ms = began;
        } else {
            events.push(reply(
                "\n\n**Passed**\n\n- Build desktop app\n- Validate package metadata\n- Open a clean workspace\n\
                 - Load example orders\n- Compare column names\n- Check refund sign\n- Verify the final total\n\
                 - Reopen the saved report\n- Launch the installed app\n- Import existing settings\n\
                 - Restart with saved settings\n- Verify the settings survived\n- Remove the test installation\n\
                 - Check for leftover files\n- Collect the results\n- Attach the build log\n\
                 - Verify the release archive\n\n**Pending**\n\n- Export sample orders\n\
                 - Install on a clean machine\n\nI can rerun the export check as soon as we have the fixture.",
                now,
            ));
            events.push(done(1, now));
        }
    }
    let Event::Snapshot(mut snapshot) = snapshot(events, turn, vec![]) else {
        unreachable!()
    };
    snapshot.meta = match frame {
        Frame::PromptSwitch | Frame::PromptUnconfirmed => {
            let mut meta = reported(["GPT-5", "Low", "Guarded"].map(Some));
            meta.mid_turn_behavior = MidTurnBehavior::Steer;
            let model = "GPT-5.2".to_owned();
            let effort = Some("High".to_owned());
            if frame == Frame::PromptSwitch {
                meta.selection_phase = Some(SelectionPhase::NextStart);
                meta.config_options[0].pending = Some(model);
                meta.config_options[1].pending = effort;
            } else {
                for option in &mut meta.config_options {
                    option.current = "Unknown".into();
                }
                meta.unverified = Some(UnverifiedSelection { model, effort });
            }
            meta
        }
        _ => reported([Some("Gemini Neon"), Some("High"), Some("Default")]),
    };
    Event::Snapshot(snapshot)
}

/// Seconds on the mock's clock. A replayed exchange precedes this run's first turn. The snapshot carries the
/// plan and any pending question separately from the transcript, just as it would on reattachment.
fn quota(frame: Frame, now: u64) -> Event {
    let second = match frame {
        Frame::Prompt => 4,
        Frame::Thinking => 8,
        Frame::Parallel => 19,
        Frame::Reads => 24,
        Frame::Approval | Frame::VoiceApproval | Frame::VoiceQueued => 29,
        Frame::Running => 41,
        Frame::Failure => 49,
        Frame::Edit => 58,
        Frame::Reply => 80,
        Frame::Reconnected => 95,
        Frame::Aged => 260,
        _ => unreachable!(),
    };
    let at = |s: u64| now - (second - s) * 1000;
    let mut events = previous_exchange();
    events.extend([
        prompt(QUESTION),
        Event::TurnStarted {
            turn: 1,
            started_at_ms: at(4),
        },
    ]);
    let mut turn = turn_one();
    turn.as_mut().unwrap().started_at_ms = at(4);
    let mut pending = vec![];
    if second >= 8 {
        events.push(Event::ThoughtDelta {
            item_id: format!("item-{}", crate::direct_agent::tests::next_revision()),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            text: "I’ll check how the upload limit is applied.\nZero and a missing value might be treated alike.".into(),
        });
    }
    if second >= 19 {
        events.extend([
            reply("I’ll trace the quota check and reproduce the bug.", at(14)),
            start("search", ToolKind::Search, "canUpload", at(15), vec![]),
            start("upload", ToolKind::Read, "src/upload.ts", at(18), vec![]),
        ]);
    }
    if second >= 24 {
        events.extend([
            finish("search", at(20), ToolOutcome::Completed, None),
            finish("upload", at(21), ToolOutcome::Completed, None),
            start("quota", ToolKind::Read, "src/quota.ts", at(21), vec![]),
            finish("quota", at(23), ToolOutcome::Completed, None),
            reply(
                "The check uses `!quota`. Both zero and undefined take the unlimited path.",
                at(24),
            ),
        ]);
    }
    const COMMAND: &str = "npm test -- quota";
    if second >= 26 {
        let mut ask = three_way_ask("test", Some("run"));
        ask.title = COMMAND.into();
        ask.requested_at_ms = Some(at(26));
        events.push(start("run", ToolKind::Execute, COMMAND, at(26), vec![]));
        events.push(Event::PermissionRequested(ask.clone()));
        if second < 35 {
            pending.push(ask);
        } else {
            events.push(Event::PermissionResolved {
                request_id: ask.request_id,
                outcome: PermissionOutcome::Selected {
                    option_id: ask.options[0].id.clone(),
                },
                resolved_at_ms: Some(at(35)),
            });
        }
    }
    if second >= 45 {
        events.push(finish(
            "run",
            at(45),
            ToolOutcome::Failed,
            Some("FAIL  quota.test.ts:16  zero blocks uploads\nExpected: false\nReceived: true"),
        ));
    }
    if second >= 54 {
        events.push(reply("Reproduced. I’ll check for a missing value explicitly and keep the positive quota check.", at(53)));
        events.push(start(
            "fix",
            ToolKind::Edit,
            "src/quota.ts",
            at(54),
            vec![ToolBody::Diff {
                truncated: false,
                path: "src/quota.ts".into(),
                old_text: Some("  return !quota || quota > 0".into()),
                new_text: "  return quota === undefined || quota > 0".into(),
            }],
        ));
    }
    if second >= 80 {
        events.extend([
            finish("fix", at(60), ToolOutcome::Completed, None),
            start("again", ToolKind::Execute, COMMAND, at(61), vec![]),
            finish("again", at(72), ToolOutcome::Completed, Some("RUN   quota.test.ts\n6 passed")),
            reply("**Zero now blocks uploads.** A missing quota still allows them. I added a regression test and all six quota tests pass.", at(80)),
            done(1, at(80)),
        ]);
        turn = None;
    }
    let mut output = snapshot(events, turn, pending);
    if second >= 14 {
        let Event::Snapshot(snapshot) = &mut output else {
            unreachable!()
        };
        // A pending question holds the recording even for an agent that accepts mid-turn prompts.
        if frame == Frame::VoiceQueued {
            snapshot.queued_prompts.push(dictated(frame));
        }
        snapshot.plan = [("Reproduce", 45), ("Fix", 60), ("Verify", 72)]
            .into_iter()
            .map(|(name, end)| PlanEntry {
                content: name.into(),
                status: if second >= end {
                    PlanStatus::Completed
                } else {
                    PlanStatus::Pending
                },
            })
            .collect();
    }
    output
}
