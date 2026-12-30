//! The question dock: a form an agent is waiting on, pinned where the prompt editor is.
//!
//! The form itself, with everything the user has entered, is a pure model ([`Form`]). This module owns what that model
//! can't know: whether the dock is open, which keys are its own, what the user has had time to read, and what is on
//! its way to the supervisor.
//!
//! ## One form at a time
//!
//! The dock shows the oldest blocking question, then the oldest optional one. A permission takes priority on the
//! activity line, which counts both waits, but leaves an open form in place (R-N40W8).
//! A closed form waits without an Answer button until the request clears. Only then can it decide whether to open.
//!
//! ## Opening by itself, and giving way
//!
//! A form that arrives while the user is typing must not take the keys from under their fingers, and one that arrives
//! while they wait should be ready to answer. The dock decides once, at the first frame that shows the form in the
//! open: only a blocking question opens if focus is in the prompt editor and the editor is empty and left alone for
//! [`IDLE_AFTER`]. In every other case it stays a strip with an `Answer →` button. It doesn't decide again while the
//! user stays in the session, so clearing a draft later opens nothing. Coming back from another session does decide
//! again, whether that builds a new view or finds this one kept ([`DirectAgentView::left_for_another_session`]).
//!
//! Opening by itself doesn't move focus. The editor keeps it, drawn at no height, until the user does something that
//! can only be meant for the form ([`Dock::engaged`]). An arrow, Tab into the form or a click takes it up immediately.
//! Enter, Space and digits wait for the guard. Until then anything typed, pasted or dropped goes to the editor and
//! shrinks the form to its strip. So a prompt whose first letters cross the form's arrival is still that prompt,
//! whole, and none of its digits picks an answer.
//!
//! ## What the guard protects
//!
//! Submit, Decline and Cancel question can't be taken back, so they work only from a fresh press once the form has been
//! in view, uncovered, for [`ASK_GUARD`], as a permission's answers do (R-K1HWE). Choosing an option, moving between
//! steps and minimizing send nothing and need no wait. The guard starts over when the review comes up, since the button
//! under the pointer means something else then. When an answer can grant access, even a single field gets a
//! review showing the whole request, and pressing Enter in the review body does nothing.
//!
//! ## Sending
//!
//! An answer locks the form until the supervisor settles it. The form is not gone until the supervisor says so: a
//! refusal unlocks it with the reason, and a reconnect that still shows it waiting unlocks it with a note, since the
//! answer never arrived. Both are kept with the answers ([`Said`]). Once the answer settles, the user can lose the
//! view before returning to see the result, for example by visiting enough other conversations (R-CZFGC).

use farhelm_proto::direct_agent::{QuestionAction, QuestionFieldKind, QuestionRequest};

use super::*;
use crate::components::MoreBelow;
use crate::direct_agent::question::{Form, Label, Problem, Said, Stage};
use crate::drafts::QuestionDraft;

pub(crate) const DOCK_ID: &str = "direct-agent-question";
pub(crate) const DOCK_BODY_ID: &str = "direct-agent-question-body";
pub(crate) const DOCK_INPUT_ID: &str = "direct-agent-question-input";
pub(crate) const DOCK_ROW_ID: &str = "direct-agent-question-row";
pub(crate) const DOCK_TABS_ID: &str = "direct-agent-question-steps";
pub(crate) const DOCK_ACT_ID: &str = "direct-agent-question-act";
pub(crate) const DOCK_GO_ID: &str = "direct-agent-question-go";
pub(crate) const DOCK_NOTE_ID: &str = "direct-agent-question-note";
pub(crate) const DOCK_PROBLEM_ID: &str = "direct-agent-question-problem";
pub(crate) const DOCK_BOTH_ID: &str = "direct-agent-question-both";
pub(crate) const DOCK_KEYS_ID: &str = "direct-agent-question-keys";
pub(crate) const DOCK_HINT_ID: &str = "direct-agent-question-hint-text";
pub(crate) const DOCK_MORE_ID: &str = "direct-agent-question-more";
pub(crate) const DOCK_BLOCKED_ID: &str = "direct-agent-question-blocked";
pub(crate) const STOP_TURN_ID: &str = "direct-agent-stop-turn";
pub(crate) const DOCK_CONTROLS_ID: &str = "direct-agent-question-controls";

/// How long the editor has to have been left alone before a form may open in its place. Someone between two words is
/// still typing.
pub(crate) const IDLE_AFTER: Duration = Duration::from_millis(400);

/// The share an open form may take after allowing for the prompt strip. In short panes
/// the transcript's own minimum also applies, even with warnings below the form.
const DOCK_SHARE: f32 = 0.84;

/// The room the footer keeps for its key hint and remaining lines, in pixels. The hint changes when the text box
/// gains or loses focus, which a press on a button can do, and the buttons must not wrap differently under that press.
const KEYS_WIDTH: f32 = 300.;

/// Farhelm's own words in the form, drawn dimmed and exposed to assistive technology (R-R6TZG): GPUI gives plain text
/// without an id no accessible node.
fn aside(id: impl Into<ElementId>, words: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .role(Role::Label)
        .aria_label(words)
        .text_color(tone_color(Tone::Dim))
        .child(words)
}

/// Enter tried to send a prompt while the agent needs an answer to a blocking question.
pub(crate) const QUESTION_FIRST_TEXT: &str =
    "Answer the agent's question first. Your draft is kept here.";
const BOTH_TEXT: &str = "Both answers will be sent";
const SECRET_TEXT: &str = "Don't enter passwords or secrets.";
/// Said above the buttons while an answer is spelled out above its text box, which can't show all of it. The footer never
/// scrolls, so the words are in view wherever the box and the copy are.
const HIDDEN_TEXT: &str = "This answer has hidden characters, spelled out above.";
const SENDING_TEXT: &str = "Sending…";
const UNCERTAIN_TEXT: &str =
    "The connection dropped while sending. Your response may not have arrived.";
const NOT_TAKEN_TEXT: &str =
    "Your response didn't arrive before the connection dropped. The question is still waiting.";

/// What ends the wait for an answer. Each goes to the agent and can't be taken back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Act {
    Submit,
    Decline,
    Cancel,
}

impl Act {
    fn id(self) -> &'static str {
        match self {
            Act::Submit => "submit",
            Act::Decline => "decline",
            Act::Cancel => "cancel",
        }
    }
}

/// What a control does inside the form. None of these sends anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Go {
    /// On from the step on screen, which its own rules may refuse. Never the last step out: that is [`Act::Submit`].
    Next,
    Back,
    Skip,
    Review,
    Step(usize),
    Edit(usize),
    Pick(usize),
    Clear(usize),
}

/// Where the form's keys act. In particular Space on a button activates that button even if
/// the options are still on screen. The editor can lend its keys to an untouched form.
enum DockFocus {
    Options,
    Field,
    Control,
    Outside,
}

/// A waiting form as this view shows it.
pub(super) struct Dock {
    form: Form,
    /// Which of this view's forms it is ([`DirectAgentView::docks`]). It is above every control in the element tree, so
    /// a press or focus on a control of one form never carries over to the same control of the next.
    number: u64,
    /// Drawn in the editor's place. Otherwise the activity line alone says that it waits.
    open: bool,
    /// The user has acted on the form, so it has the keys and the editor is out of the way. Only ever set while open,
    /// and whatever sets it keeps the answers too: a form with nothing kept counts as one nobody took up
    /// ([`DirectAgentView::left_for_another_session`]).
    engaged: bool,
    /// Whether to open by itself has been decided (see the module docs).
    decided: bool,
    /// Changes whenever a press begun on one of the buttons may no longer count. It is part of their ids.
    drawing: u64,
    /// Only actions that end the wait need this pause. Editing and navigation stay available.
    guard: AnswerGuard,
    /// The press under way on an [`Act`]'s button, which began while that button could be used.
    pressed: Option<(Act, Point<Pixels>)>,
    /// The text box on screen and the field it is for.
    input: Option<FieldInput>,
    /// A text field can share its step with choices. Remember which had focus before visiting the permission
    /// answers. The field itself stays mounted, so returning never writes back a stale copy of the answer.
    return_to_text: bool,
    /// Focus can reach a new field before it has bounds. Its first draw gets one chance to reveal it.
    input_unseen: bool,
    /// Tracks focus anywhere in the form. A neutral return from a card or Sessions, outside the Tab order.
    frame: FocusHandle,
    /// The activity line's buttons and their neutral return target. Escape here does what it does
    /// in the editor ([`DirectAgentView::controls_escape`]), even when the form is minimized.
    controls: FocusHandle,
    /// The scrolling body, which is also where the arrows, Space and the digits act on the options.
    body: FocusHandle,
    /// The review's Submit button, where focus goes when the review comes up.
    submit: FocusHandle,
    /// Decline and Cancel question. Their buttons get a new id with every guard, and a handle of the button's own would
    /// go with it, leaving someone who had tabbed there somewhere else.
    decline: FocusHandle,
    cancel: FocusHandle,
    scroll: ScrollHandle,
    /// The steps' own scrolling, sideways, for a pane too narrow for all of them.
    tabs: ScrollHandle,
    /// The body's child the first option is, to scroll to the highlighted one.
    first_row: usize,
    /// Only the opening layout of a step may scroll to an existing answer (see [`Self::measured`]).
    /// The answer guard also starts over on uncover, when the user's scroll position must survive.
    reveal_choice: bool,
    /// What the next answer goes out as, or the one under way did. The supervisor's refusal names it.
    submission: String,
    sending: bool,
    /// The answer can't go out as it stands and the user tried, so the footer says why.
    refused: bool,
    said: Option<Said>,
}

/// A form's text box. It lives as long as its step is on screen; what it holds is in the [`Form`].
struct FieldInput {
    field: usize,
    state: TextInputState,
    _events: Subscription,
}

impl Dock {
    fn new(
        request: QuestionRequest,
        number: u64,
        kept: Option<QuestionDraft>,
        cx: &mut App,
    ) -> Self {
        let (open, said) = kept
            .as_ref()
            .map_or((false, None), |kept| (kept.open, kept.said.clone()));
        let stop = |cx: &mut App| cx.focus_handle().tab_stop(true);
        Self {
            number,
            decided: kept.is_some(),
            open,
            // The user had it open and in use, so it opens as they left it.
            engaged: open,
            form: kept.map_or_else(|| Form::new(request), |kept| kept.form),
            drawing: 0,
            guard: AnswerGuard::default(),
            pressed: None,
            input: None,
            return_to_text: false,
            input_unseen: false,
            frame: cx.focus_handle(),
            controls: cx.focus_handle(),
            body: stop(cx),
            submit: stop(cx),
            decline: stop(cx),
            cancel: stop(cx),
            scroll: ScrollHandle::new(),
            tabs: ScrollHandle::new(),
            first_row: 0,
            reveal_choice: true,
            submission: submission_id(),
            sending: false,
            refused: false,
            said,
        }
    }

    /// The form went out of view or its buttons changed meaning: what the user saw of it before no longer counts.
    fn disarm(&mut self) {
        let armed = self.guard.disarm();
        if self.pressed.take().is_some() || armed {
            self.drawing += 1;
        }
    }

    /// An answer that was on its way isn't any more, and the form can be answered again.
    fn unlock(&mut self, said: Said) {
        self.sending = false;
        // A late refusal of the earlier one must not unlock the next.
        self.submission = submission_id();
        self.said = Some(said);
        self.disarm();
    }

    /// Back to the strip. What was entered stays; what the user saw of the form no longer counts.
    fn shrink(&mut self) {
        self.open = false;
        self.engaged = false;
        self.reveal_choice = true;
        self.disarm();
    }

    /// Match the control between the options and any text box in the Tab order.
    fn shows_clear(&self, field: usize) -> bool {
        self.form.single_screen() && !self.form.field(field).required && self.form.answered(field)
    }

    /// Finish the opening reveal once the pane, settings and padding agree on the space
    /// left for the question. A pending draw must never undo a manual scroll.
    pub(super) fn measured(&mut self, layout_pending: bool) {
        if self.open && !layout_pending {
            self.reveal_choice = false;
        }
    }

    /// Escape also minimizes from the buttons beside the activity line, outside the frame.
    fn focus(&self, window: &Window, cx: &App) -> DockFocus {
        if self
            .input
            .as_ref()
            .is_some_and(|input| input.state.focus_handle(cx).is_focused(window))
        {
            DockFocus::Field
        } else if self.engaged && self.body.is_focused(window) {
            DockFocus::Options
        } else if self.frame.contains_focused(window, cx)
            || self.controls.contains_focused(window, cx)
        {
            DockFocus::Control
        } else {
            DockFocus::Outside
        }
    }

    /// The line under the answers: what became of the last try, or why this one can't go out for a reason that isn't
    /// about a field on screen. Those have lines of their own ([`Self::problems`]).
    fn note(&self, live: bool) -> Option<Note> {
        if self.sending {
            return Some(if live {
                Note::App(SENDING_TEXT, Tone::Dim)
            } else {
                Note::App(UNCERTAIN_TEXT, Tone::Warning)
            });
        }
        match &self.said {
            Some(Said::Refused(text)) => return Some(Note::Host(text.clone())),
            Some(Said::NotTaken) => return Some(Note::App(NOT_TAKEN_TEXT, Tone::Warning)),
            None => {}
        }
        if self.refused
            && self.problems().is_empty()
            && let Err(Problem(words)) = self.form.content(&self.submission)
        {
            return Some(Note::Problem(words));
        }
        None
    }

    /// What is wrong with the fields on screen, each with its field.
    fn problems(&self) -> Vec<(usize, Problem)> {
        if self.form.stage() == Stage::Review {
            return Vec::new();
        }
        self.form
            .on_screen()
            .filter_map(|field| Some((field, self.form.problem(field)?)))
            .collect()
    }
}

/// The words under the answers, by whose they are, since only the supervisor's are drawn escaped (R-TVR0D).
enum Note {
    App(&'static str, Tone),
    /// Why the answers can't go out, in Farhelm's words.
    Problem(String),
    Host(String),
}

/// A name for one try at answering, so a refusal that comes late can be told from one of the try under way.
fn submission_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// An optional form may never get an answer. It can't stand between the user and the agent's next blocking
/// question. Preserve arrival order within each group, both live and when restoring a snapshot.
fn first_question(waiting: &[QuestionRequest]) -> Option<&QuestionRequest> {
    waiting
        .iter()
        .find(|q| q.blocking)
        .or_else(|| waiting.first())
}

impl DirectAgentView {
    /// Take the form up and fill it in with `fill`, for a screenshot of a state that many keys lead to.
    #[cfg(test)]
    pub(in crate::direct_agent) fn stage_form(
        &mut self,
        fill: impl FnOnce(&mut Form),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.engage(window, cx);
        if let Some(dock) = &mut self.dock {
            fill(&mut dock.form);
            // Made again from what the form now holds.
            dock.input = None;
        }
        self.answer_changed(cx);
        self.sync_field(window, cx);
        self.focus_dock(window, cx);
    }

    // ---- What the rest of the view asks ----------------------------------------------------------------------------

    /// Whether a form waits for the user, open or not. An agent that takes no more input has none, whatever the last
    /// event left.
    pub(super) fn question_waits(&self) -> bool {
        self.closed().is_none() && !self.transcript.questions().is_empty()
    }

    /// Optional questions need an Answer button, but leave the prompt, its shortcuts and dictation alone.
    pub(super) fn blocking_question(&self) -> bool {
        self.question_waits() && self.transcript.questions().iter().any(|q| q.blocking)
    }

    /// Whether the form has the keys, so that no editor is drawn.
    pub(super) fn dock_engaged(&self) -> bool {
        self.dock.as_ref().is_some_and(|dock| dock.engaged)
    }

    /// Whether the form is drawn in the editor's place. The editor can still have focus then.
    pub(super) fn dock_open(&self) -> bool {
        self.dock.as_ref().is_some_and(|dock| dock.open)
    }

    /// Keep the current choice or typing line visible when the bar first takes room from the question.
    pub(super) fn reveal_question(&self, window: &mut Window, cx: &mut App) {
        if let Some(dock) = &self.dock
            && dock.body.is_focused(window)
            && dock.form.choice_on_screen().is_some()
        {
            dock.scroll
                .scroll_to_item(dock.first_row + dock.form.cursor());
        } else if let Some(input) = self.question_input_state() {
            input.reveal_after_layout(window, cx);
        }
    }

    /// Tab reaches the request from each step's main focus target. The other controls keep their normal tab order.
    pub(super) fn form_can_tab_to_answer(&self, window: &mut Window, cx: &mut App) -> bool {
        self.dock.as_ref().is_some_and(|dock| {
            dock.open
                && (match dock.form.stage() {
                    Stage::Review if !dock.form.request().consequential => {
                        dock.submit.is_focused(window)
                    }
                    Stage::Review => dock.body.is_focused(window),
                    Stage::Fill => {
                        dock.form.choice_on_screen().is_some() && dock.body.is_focused(window)
                    }
                } || dock.input.as_ref().is_some_and(|input| {
                    input.state.focus_handle(cx).is_focused(window)
                        && !input.state.is_composing(window, cx)
                }))
        })
    }

    /// Whether an answer is on its way, which only this view can see settled (R-CZFGC).
    pub(super) fn answer_on_its_way(&self) -> bool {
        self.dock.as_ref().is_some_and(|dock| dock.sending)
    }

    /// The text box of the form on screen, for what a key means while it has focus: an input method composing in it
    /// keeps the session shortcuts back (R-VDCN9), and its selection is what the copy keys mean (R-NZ6AQ).
    pub(crate) fn question_input_state(&self) -> Option<TextInputState> {
        if self.inert || !self.dock_engaged() {
            return None;
        }
        Some(self.dock.as_ref()?.input.as_ref()?.state.clone())
    }

    /// What the activity line calls the wait for this form.
    pub(super) fn question_status(&self) -> ActivityStatus {
        match &self.dock {
            Some(dock) if dock.open => match dock.form.stage() {
                Stage::Review => ActivityStatus::Review,
                Stage::Fill if dock.form.single_screen() => ActivityStatus::Question,
                Stage::Fill => ActivityStatus::Questions,
            },
            _ => ActivityStatus::Waiting,
        }
    }

    // ---- Following the stream and the frame ------------------------------------------------------------------------

    /// After each output: drop the form once the supervisor has settled it, and unlock one a reconnect found still
    /// waiting. Here rather than at the next draw, since a view the user switched away from isn't drawn and its answer
    /// still has to settle (R-CZFGC).
    pub(super) fn follow_questions(&mut self, snapshot: bool, cx: &mut Context<Self>) {
        // An agent that is over takes no answer, so one on its way to it is settled too: nothing will ever come back.
        let waiting = if self.closed().is_none() {
            self.transcript.questions()
        } else {
            &[]
        };
        drafts::retain_questions(&self.target.session, waiting, cx);
        let front = first_question(waiting);
        if let Some(dock) = &mut self.dock {
            let pending = waiting.iter().any(|q| dock.form.is_for(q));
            let unlocked = snapshot && pending && dock.sending;
            if unlocked {
                dock.unlock(Said::NotTaken);
            } else if snapshot {
                // A new connection always needs its own presentation (R-N40W8).
                dock.disarm();
            }
            // Keep the sending dock until we can settle the answer. Otherwise an intervening blocking
            // question could make us forget the submission ID and lose the host's refusal.
            let replaced =
                !pending || (!dock.sending && !front.is_some_and(|q| dock.form.is_for(q)));
            if replaced && pending {
                // Coming back to an optional question mustn't take the editor away again.
                dock.shrink();
                self.keep_answers(cx);
            } else if unlocked {
                self.keep_answers(cx);
            }
            if replaced {
                self.left_dock = self.dock.take().map(|dock| dock.frame);
            }
        }
        if !self.blocking_question()
            && self.refusal == Some(ViewRefusal::Static(QUESTION_FIRST_TEXT))
        {
            self.refusal = None;
        }
    }

    /// The user opened another session and this view stayed attached (R-CZFGC). Coming back has to decide again whether
    /// the form opens, as a new view would, unless the user had taken it up or put it away (R-YC4WY). Those are
    /// exactly the forms whose answers are kept.
    ///
    /// Not for a switch to a shell tab: that isn't leaving the session, so nothing opens on the way back.
    pub(crate) fn left_for_another_session(&mut self, cx: &App) {
        if let Some(dock) = &mut self.dock {
            dock.decided =
                drafts::question(&self.target.session, dock.form.request(), cx).is_some();
        }
    }

    /// Something covered the form: it has to be seen again before it can be answered.
    pub(super) fn disarm_dock(&mut self) {
        if let Some(dock) = &mut self.dock {
            dock.disarm();
        }
    }

    /// The supervisor did not take the answer sent as `submission`. Keep the reason with the answers so the user
    /// sees it even if settling the answer lets the pane drop this view before they return.
    pub(super) fn question_refused(
        &mut self,
        request: &str,
        submission: &str,
        text: &str,
        cx: &mut App,
    ) {
        if let Some(dock) = &mut self.dock
            && dock.sending
            && dock.form.request().request_id == request
            && dock.submission == submission
        {
            dock.unlock(Said::Refused(text.to_owned()));
            self.keep_answers(cx);
        }
    }

    /// Before each draw: show the first eligible form, decide whether it opens, and
    /// start its guard.
    pub(super) fn follow_dock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let was_answering = self
            .left_dock
            .take()
            .is_some_and(|frame| frame.contains_focused(window, cx));
        if !self.question_waits() {
            self.dock = None;
            return;
        }
        let Some(front) = first_question(self.transcript.questions()) else {
            return;
        };
        if self
            .dock
            .as_ref()
            .is_none_or(|dock| !dock.sending && !dock.form.is_for(front))
        {
            let kept = drafts::question(&self.target.session, front, cx);
            self.docks += 1;
            self.dock = Some(Dock::new(front.clone(), self.docks, kept, cx));
        }
        // Text an input method still holds reports no change, and whatever puts the form away next takes the text box
        // with it.
        if self.read_field(cx) {
            self.answer_changed(cx);
        }
        let asked = self.transcript.ask().is_some();
        let uncovered = self.ask_uncovered(window, cx);
        let in_editor = self.editor_has_focus(window, cx) || was_answering;
        // A blocking form arriving during Replace waits on the activity line. Don't reopen it
        // automatically on unlock, or displace a form the user already took up (R-YC4WY).
        let replacing = self.replace_locked(cx);
        let busy = self.editor_busy(window, cx);
        let rested = self.last_editor_activity.is_none_or(|at| {
            cx.background_executor().now().saturating_duration_since(at) >= IDLE_AFTER
        });
        if asked {
            self.remember_answer_field(window, cx);
        }
        let Some(dock) = &mut self.dock else {
            return;
        };
        let mut keep = false;
        if !dock.decided && uncovered && !asked {
            dock.decided = true;
            dock.open = dock.form.request().blocking && in_editor && !busy && !replacing && rested;
            // A retained form can return to the strip without going through minimize. Its next
            // opening can be automatic or via Answer. Leave the scroll alone if it stayed open.
            if !dock.open {
                dock.reveal_choice = true;
            }
        }
        if dock.open && !dock.engaged {
            if dock.frame.contains_focused(window, cx) {
                // Shift+Tab, a screen reader or a click moved focus in. Kept like any other way of taking it up, so that
                // coming back to the session finds it so (R-YC4WY).
                dock.engaged = true;
                keep = true;
            } else if busy {
                // Whatever filled the editor, the user has to see it.
                dock.shrink();
            }
        }
        if !uncovered {
            // Even a frame still waiting for presentation must lose its callback on cover.
            dock.disarm();
        } else if dock.open {
            // A form can come back on a later step. Navigation works even before presentation, so reveal the
            // current tab then. Capturing the step here could undo a scroll to the user's next choice.
            dock.guard.arm_with(window, cx, |view, window| {
                if let Some(dock) = &view.dock
                    && dock.form.step() > 0
                {
                    dock.tabs.scroll_to_item(dock.form.step());
                    window.refresh();
                }
            });
        }
        if keep {
            self.keep_answers(cx);
        }
        self.sync_field(window, cx);
        self.reveal_field(window, cx);
    }

    /// Whether focus is where typing goes: the editor, or the view's own handle on its way there.
    pub(super) fn editor_has_focus(&self, window: &Window, cx: &App) -> bool {
        self.focus.is_focused(window)
            || self
                .composer
                .as_ref()
                .is_some_and(|composer| composer.state.focus_handle(cx).is_focused(window))
    }

    /// Whether the user has anything under way in the editor: text or files, a file on its way, a recording, a paste
    /// not in yet, an input method's marked text, a walk through the prompt history, the slash menu, or half of a
    /// two-key shortcut.
    fn editor_busy(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let state = self
            .composer
            .as_ref()
            .map(|composer| composer.state.clone());
        self.has_draft(cx)
            // A returned prompt can fill the editor on this same frame. Leave it the keys.
            || self.outbox.borrow().entries.iter().any(|entry| entry.returned().is_some() && entry.payload.place.is_none())
            || self.history.is_some()
            || self.attachments.read(cx).draft_uploads() > 0
            || self.paste.as_ref().is_some_and(|paste| !paste.is_ready())
            || crate::voice::overlay::for_surface(cx.entity_id(), cx).is_some_and(|status| {
                use crate::voice::controller::Phase;
                matches!(status.phase, Phase::Opening | Phase::Listening { .. })
            })
            || actions::key_capture_armed(cx)
            || self.slash.is_open(window, cx)
            || state.is_some_and(|state| state.holds_marked_text(cx))
    }

    /// Note that the user is using the editor, which holds a form that arrives next back for a moment.
    pub(super) fn editor_used(&mut self, cx: &App) {
        self.last_editor_activity = Some(cx.background_executor().now());
    }

    // ---- The text box ----------------------------------------------------------------------------------------------

    /// Give the step on screen its text box, made from what the form holds, and take it away again with the step.
    fn sync_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let live = self.is_live();
        let Some(dock) = &mut self.dock else {
            return;
        };
        let wanted = (dock.open && dock.form.stage() == Stage::Fill)
            .then(|| dock.form.text_on_screen())
            .flatten();
        if dock.input.as_ref().map(|input| input.field) != wanted {
            dock.return_to_text = false;
            dock.input_unseen = wanted.is_some();
            dock.input = wanted.map(|field| {
                let state = if dock.form.takes_lines(field) {
                    TextInputState::new_composer(1, window, cx)
                } else {
                    TextInputState::new(window, cx)
                };
                // Continue after the answer, including a suggestion. Loading it as an edit
                // would let Undo erase the whole answer before the user typed anything.
                let typed = dock.form.typed(field);
                state.replace_prompt(typed.to_owned(), end_caret(typed), window, cx);
                state.set_placeholder(
                    if dock.form.write_in(field) {
                        "Or type another answer"
                    } else if dock.form.field(field).required {
                        "Your answer"
                    } else {
                        "Your answer (optional)"
                    },
                    window,
                    cx,
                );
                let events =
                    state.subscribe(window, cx, move |view: &mut Self, event, window, cx| {
                        match event {
                            TextInputEvent::Changed => view.field_changed(field, cx),
                            TextInputEvent::Submitted { held: false } => view.advance(window, cx),
                            _ => {}
                        }
                    });
                FieldInput {
                    field,
                    state,
                    _events: events,
                }
            });
        }
        if let Some(input) = &dock.input {
            input.state.set_read_only(!live || dock.sending, cx);
        }
    }

    /// Reveal a field focused before its first draw once the coordinator has its bounds. After that, leave edits to
    /// [`TextInput`]. Revealing the whole box on each edit could scroll a tall answer back to its first line.
    fn reveal_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dock) = self.dock.as_mut().filter(|dock| dock.input_unseen) else {
            return;
        };
        dock.input_unseen = false;
        let Some(focus) = dock
            .input
            .as_ref()
            .map(|input| input.state.focus_handle(cx))
        else {
            return;
        };
        window.defer(cx, move |window, cx| {
            if focus.is_focused(window) {
                focus::reveal_control(&focus, window, cx);
            }
        });
    }

    /// A change reported after a step switch mustn't clear the new step's errors. A report for the current field
    /// counts even if a draw already picked up the same text during composition.
    fn field_changed(&mut self, field: usize, cx: &mut Context<Self>) {
        if self
            .dock
            .as_ref()
            .and_then(|dock| dock.input.as_ref())
            .is_some_and(|input| input.field == field)
        {
            self.read_field(cx);
            self.answer_changed(cx);
        }
    }

    /// Keep the answer in sync with the box and report whether it changed. Read it again before sending or leaving
    /// the step because an input method can have marked text the change event hasn't reported yet.
    fn read_field(&mut self, cx: &App) -> bool {
        let Some(dock) = &mut self.dock else {
            return false;
        };
        let Some(input) = &dock.input else {
            return false;
        };
        let text = input.state.text(cx).to_string();
        let before = dock.form.typed(input.field);
        let changed = before != text;
        if changed {
            // Minimize also reads the field once after closing. Keep the reveal armed for reopening.
            if dock.open {
                dock.reveal_choice = false;
            }
            // An input method can change the escaped copy without a change event, even on cancellation when
            // there's no marked text left to check for. A difference here is an edit. The dock only calls
            // replace_prompt to seed a new field from this very answer. Growing fields and ordinary edits
            // share this request. A single-line field still needs it when only its escaped copy wraps.
            if needs_disclosure(before) || needs_disclosure(&text) {
                input.state.request_edit_reveal();
            }
            dock.form.set_typed(input.field, text);
        }
        changed
    }

    /// The user changed the answers or where they are among them. What was wrong with the last try no longer is what
    /// they are looking at.
    fn answer_changed(&mut self, cx: &mut Context<Self>) {
        if let Some(dock) = &mut self.dock {
            dock.refused = false;
            dock.said = None;
        }
        self.keep_answers(cx);
        cx.notify();
    }

    /// Keep the unsent answers for the UI session, as a prompt draft is kept (R-F8PMQ).
    fn keep_answers(&self, cx: &mut App) {
        if let Some(dock) = &self.dock {
            let kept = QuestionDraft {
                form: dock.form.clone(),
                open: dock.open,
                said: dock.said.clone(),
            };
            drafts::keep_question(&self.target.session, kept, cx);
        }
    }

    // ---- Opening, minimizing and focus -----------------------------------------------------------------------------

    /// The user took up the form: it has the keys from here on.
    fn engage(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.inert || (self.transcript.ask().is_some() && !self.dock_open()) {
            return;
        }
        let Some(dock) = &mut self.dock else {
            return;
        };
        if dock.engaged {
            return;
        }
        dock.decided = true;
        dock.open = true;
        dock.engaged = true;
        self.keep_answers(cx);
        self.sync_field(window, cx);
        self.focus_dock(window, cx);
        cx.notify();
    }

    /// Back to the strip, with everything in the form kept, and to the editor if the form had focus.
    pub(super) fn minimize(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dock) = &mut self.dock else {
            return;
        };
        let had_focus = dock.frame.contains_focused(window, cx);
        dock.shrink();
        self.read_field(cx);
        self.keep_answers(cx);
        if had_focus {
            self.forward_focus(window, cx);
        }
        cx.notify();
    }

    /// A pointer can leave the field before the click reaches the permission button. Remember the
    /// field on draw too, and check again on Tab in case focus moved since that draw.
    pub(super) fn remember_answer_field(&mut self, window: &Window, cx: &mut App) {
        let Some(dock) = &mut self.dock else {
            return;
        };
        if dock.body.is_focused(window) {
            dock.return_to_text = false;
        } else if dock
            .input
            .as_ref()
            .is_some_and(|input| input.state.focus_handle(cx).is_focused(window))
        {
            dock.return_to_text = true;
        }
    }

    /// The permission answers remember a visit from the optional text box. Choosing the session
    /// itself still puts the user on the choices of a mixed step (R-40VYY).
    pub(super) fn return_from_answers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(dock) = &self.dock
            && dock.return_to_text
            && let Some(input) = self.question_input_state()
        {
            focus::focus_control(&input.focus_handle(cx), &focus::Mark::take(cx), window, cx);
        } else {
            self.forward_focus(window, cx);
        }
    }

    /// The Sessions shortcut can return to the same text box for as long as its step stays
    /// mounted. Otherwise use the frame. Home can land on Submit, and even the scrolling
    /// body accepts Enter. Leave a form the user hasn't taken up to normal home forwarding.
    pub(crate) fn sessions_return_target(
        &self,
        previous: Option<&FocusHandle>,
        cx: &App,
    ) -> Option<FocusHandle> {
        let dock = self
            .dock
            .as_ref()
            .filter(|dock| !self.inert && dock.engaged)?;
        Some(
            dock.input
                .as_ref()
                .map(|input| input.state.focus_handle(cx))
                .filter(|field| previous == Some(field))
                .unwrap_or_else(|| dock.frame.clone()),
        )
    }

    /// A review that can grant access lands on the question itself. Another Enter mustn't grant anything.
    /// Ordinary reviews still land on Submit.
    pub(super) fn dock_focus_target(&self, cx: &App) -> Option<FocusHandle> {
        let dock = self.dock.as_ref()?;
        Some(
            match (dock.form.stage(), dock.form.choice_on_screen(), &dock.input) {
                (Stage::Review, ..) if dock.form.request().consequential => dock.body.clone(),
                (Stage::Review, ..) => dock.submit.clone(),
                (Stage::Fill, None, Some(input)) => input.state.focus_handle(cx),
                (Stage::Fill, ..) => dock.body.clone(),
            },
        )
    }

    /// Opening a form or changing steps puts the keyboard where returning home would.
    fn focus_dock(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(target) = self.dock_focus_target(cx) {
            focus::focus_control(&target, &focus::Mark::take(cx), window, cx);
        }
    }

    // ---- Keys ------------------------------------------------------------------------------------------------------

    /// Whether the editor's keys may be the form's: it opened by itself and nothing has been typed since. Judged at
    /// the key rather than at the last frame, since a second letter can come before the frame that shows the first.
    fn dock_offers_keys(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.dock
            .as_ref()
            .is_some_and(|dock| dock.open && !dock.engaged)
            && !self.editor_busy(window, cx)
    }

    /// An arrow in the editor while the form is open over it. `true` takes it.
    pub(super) fn dock_arrow(
        &mut self,
        vertical: Vertical,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.dock_offers_keys(window, cx) {
            return false;
        }
        // One held since before the form came up was never meant for it.
        if !crate::focus::key_held(cx) {
            self.engage(window, cx);
            self.highlight(vertical == Vertical::Down, cx);
        }
        true
    }

    /// Enter in the editor while the form is open over it. `true` takes it.
    pub(super) fn dock_enter(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.dock_offers_keys(window, cx) {
            return false;
        }
        if !self.dock_ready(window, cx) {
            return true;
        }
        // Without options there is nothing on screen that Enter would obviously agree to, so it only moves in.
        let settles = self
            .dock
            .as_ref()
            .is_some_and(|dock| dock.form.choice_on_screen().is_some());
        self.engage(window, cx);
        if settles {
            self.advance(window, cx);
        }
        true
    }

    /// Tab in the editor while the form is open over it. `true` takes it.
    pub(super) fn dock_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let taken = self.editor_has_focus(window, cx) && self.dock_offers_keys(window, cx);
        if taken {
            self.engage(window, cx);
        }
        taken
    }

    /// Escape with focus in the form: out of the text box first, then to the strip. `true` takes it. Holding the key
    /// takes one of those steps, and its repeats go nowhere.
    pub(super) fn dock_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(dock) = self.dock.as_ref().filter(|dock| dock.engaged) else {
            return false;
        };
        if !dock.frame.contains_focused(window, cx) {
            return false;
        }
        if focus::key_held(cx) {
            return true;
        }
        let input = dock.input.as_ref().map(|input| input.state.clone());
        let body = dock.body.clone();
        match input {
            // The input method's key, not one for the form. Taken all the same: passed on, it would end the composition
            // in the field and then come round again as the window's Escape, which leaves the field.
            Some(state) if state.is_composing(window, cx) => {}
            Some(state) if state.focus_handle(cx).is_focused(window) => {
                focus::focus_control(&body, &focus::Mark::take(cx), window, cx);
                cx.notify();
            }
            _ => self.minimize(window, cx),
        }
        true
    }

    /// Escape in the control group beside the form's line, where it does the same as in the editor
    /// (R-ATSYP). `true` takes it. Focus goes to the editor with the form.
    pub(super) fn controls_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self
            .dock
            .as_ref()
            .is_some_and(|dock| dock.controls.contains_focused(window, cx))
        {
            return false;
        }
        let open = self.dock_open();
        let taken = self.escape(window, cx);
        if open && !self.dock_open() {
            self.forward_focus(window, cx);
        }
        taken
    }

    /// A key on its way down through the view. `true` takes it.
    ///
    /// Space and the digits pick only from a fresh press of a real key. A repeat, or a character an input method
    /// commits, types where focus is, as it does for a permission's answer keys ([`Self::key_down`]). The arrows may
    /// repeat, since they pick nothing.
    pub(super) fn dock_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let keystroke = &event.keystroke;
        let Some(dock) = self.dock.as_ref().filter(|dock| dock.open) else {
            return false;
        };
        if keystroke.modifiers.modified() {
            return false;
        }
        let on_body = dock.engaged && dock.body.is_focused(window);
        let choice = dock.form.choice_on_screen();
        let cursor = dock.form.cursor();
        let rows = choice.map_or(0, |field| dock.form.rows(field).len());
        let filling = dock.form.stage() == Stage::Fill && rows > 0;
        let key = keystroke.key.as_str();
        if on_body && filling && matches!(key, "up" | "down") {
            self.highlight(key == "down", cx);
            return true;
        }
        if on_body && filling && event.is_held && key == "space" {
            // Space on the options picks. Passed on, its repeats would page the options away from under the pick.
            return true;
        }
        if event.is_held || event.native_key.is_none() {
            return false;
        }
        if on_body && key == "enter" {
            self.advance(window, cx);
            return true;
        }
        // Kit reports no Enter from a read-only field. While Replace holds the editor, take the key here so it still
        // takes up a form that was already open (R-YC4WY).
        if key == "enter" && self.replace_locked(cx) && self.editor_has_focus(window, cx) {
            return self.dock_enter(window, cx);
        }
        let row = match key {
            "space" => Some(cursor),
            _ => key
                .parse::<usize>()
                .ok()
                .filter(|digit| (1..=9).contains(digit))
                .map(|digit| digit - 1),
        }
        .filter(|&row| filling && row < rows);
        let Some(row) = row else {
            return false;
        };
        // From the editor these are ordinary typing until the user has had time to see the form.
        let from_editor = self.editor_has_focus(window, cx)
            && self.dock_offers_keys(window, cx)
            && self.dock_ready(window, cx);
        if !on_body && !from_editor {
            return false;
        }
        self.engage(window, cx);
        self.go(Go::Pick(row), window, cx);
        true
    }

    /// Move the highlight and keep it in view.
    fn highlight(&mut self, down: bool, cx: &mut Context<Self>) {
        if let Some(dock) = &mut self.dock
            && dock.form.move_cursor(down)
        {
            dock.reveal_choice = false;
            dock.scroll
                .scroll_to_item(dock.first_row + dock.form.cursor());
            cx.notify();
        }
    }

    // ---- Acting on it ----------------------------------------------------------------------------------------------

    /// Observe cancellation without keeping the callback alive. Once the cell is gone the old frame can neither
    /// reveal its tab nor schedule a redraw, even if another drawing has since armed a guard.
    #[cfg(test)]
    pub(crate) fn pending_form_cancelled(&self) -> Option<impl Fn() -> bool + use<>> {
        let cell = self.dock.as_ref()?.guard.cell.as_ref()?;
        assert!(cell.get().is_none(), "the form has already been presented");
        let pending = Rc::downgrade(cell);
        Some(move || pending.upgrade().is_none())
    }

    /// Whether an answer may go out now: the form on screen is the one that waits, uncovered for as long as the guard
    /// asks (R-K1HWE), with nothing ahead of it and none already on its way. A new connection starts the guard over
    /// ([`Self::follow_questions`]).
    fn dock_ready(&self, window: &Window, cx: &App) -> bool {
        let Some(dock) = &self.dock else {
            return false;
        };
        dock.guard.elapsed(cx)
            && dock.open
            && !dock.sending
            && first_question(self.transcript.questions())
                .is_some_and(|front| dock.form.is_for(front))
            && self.ask_uncovered(window, cx)
    }

    /// Enter in the body or text box advances to review. A consequential answer can only leave through the
    /// Submit button itself, activated explicitly by click or with focus on it.
    fn advance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dock) = &self.dock else {
            return;
        };
        if dock.form.submits() {
            if !dock.form.request().consequential && self.dock_ready(window, cx) {
                self.respond(Act::Submit, cx);
            }
        } else {
            self.go(Go::Next, window, cx);
        }
    }

    /// Do what a control inside the form asks. Focus follows to where the next key acts, and what is kept of the form is
    /// brought up to date. Nothing while an answer is on its way or the connection is down.
    fn go(&mut self, go: Go, window: &mut Window, cx: &mut Context<Self>) {
        self.read_field(cx);
        let live = self.is_live();
        let Some(dock) = self.dock.as_mut().filter(|dock| live && !dock.sending) else {
            return;
        };
        let stage = dock.form.stage();
        let mut moved = true;
        match go {
            Go::Next => moved = dock.form.next(),
            Go::Skip => moved = dock.form.skip(),
            Go::Review => moved = dock.form.review(),
            Go::Back => moved = dock.form.back(),
            Go::Step(index) => dock.form.go_to(index),
            Go::Edit(index) => dock.form.edit(index),
            Go::Pick(row) => {
                dock.return_to_text = false;
                if dock.form.pick(row)
                    && dock
                        .input
                        .as_ref()
                        .is_some_and(|input| dock.form.write_in(input.field))
                {
                    // Recreate the box from the selection. Otherwise the next read_field would put the
                    // old text straight back and silently undo the user's pick.
                    dock.input = None;
                }
                dock.scroll.scroll_to_item(dock.first_row + row);
                moved = false;
            }
            Go::Clear(field) => {
                dock.return_to_text = false;
                dock.form.clear(field);
                if dock.form.write_in(field) {
                    dock.input = None;
                }
                moved = false;
            }
        }
        if dock.form.stage() != stage {
            dock.disarm();
        }
        dock.reveal_choice = moved;
        if moved {
            dock.scroll.set_offset(point(px(0.), px(0.)));
            dock.tabs.scroll_to_item(dock.form.step());
        }
        let engaged = dock.engaged;
        self.answer_changed(cx);
        self.sync_field(window, cx);
        if !engaged {
            self.engage(window, cx);
        } else if moved || matches!(go, Go::Pick(_) | Go::Clear(_)) {
            self.focus_dock(window, cx);
        }
    }

    /// Send the user's answer, or that there will be none. The caller has checked [`Self::dock_ready`].
    fn respond(&mut self, act: Act, cx: &mut Context<Self>) {
        self.read_field(cx);
        let (Some(handle), Some(attachment), Some(dock)) =
            (&self.handle, self.attachment, &mut self.dock)
        else {
            return;
        };
        if dock.form.request().submit_only && act != Act::Submit {
            return;
        }
        let (action, content) = match act {
            Act::Submit => {
                let Some(content) = dock.form.submit(&dock.submission) else {
                    dock.refused = true;
                    dock.said = None;
                    cx.notify();
                    return;
                };
                (QuestionAction::Submit, content)
            }
            Act::Decline => (QuestionAction::Decline, Vec::new()),
            Act::Cancel => (QuestionAction::Cancel, Vec::new()),
        };
        handle.input(
            attachment,
            vec![DirectAgentInput::RespondQuestion {
                request_id: dock.form.request().request_id.clone(),
                submission_id: dock.submission.clone(),
                action,
                content,
            }],
        );
        dock.sending = true;
        dock.refused = false;
        dock.said = None;
        dock.pressed = None;
        self.keep_answers(cx);
        cx.notify();
    }

    /// The start of a press on an [`Act`]'s button, which counts only if the button could be used then: holding it
    /// through the guard answers nothing, and the second or later click of a double-click never answers. Checking
    /// `click_count` here mirrors [`Button::first_click_only`], because this capture listener runs before the button's
    /// bubble listener.
    fn act_pressed(
        &mut self,
        act: Act,
        drawing: u64,
        event: &MouseDownEvent,
        window: &Window,
        cx: &App,
    ) {
        let ready = self.dock_ready(window, cx);
        if let Some(dock) = &mut self.dock {
            dock.pressed = (ready
                && dock.drawing == drawing
                && event.button == MouseButton::Left
                && event.click_count <= 1)
                .then_some((act, event.position));
        }
    }

    /// As [`Self::option_clicked`] pairs a permission option's press and release.
    fn act_clicked(
        &mut self,
        act: Act,
        drawing: u64,
        event: &gpui::ClickEvent,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some(dock) = self.dock.as_mut().filter(|dock| dock.drawing == drawing) else {
            return;
        };
        let eligible = match event {
            gpui::ClickEvent::Keyboard(_) => true,
            gpui::ClickEvent::Mouse(click) => {
                dock.pressed.take() == Some((act, click.down.position))
                    && click.down.button == MouseButton::Left
                    && click.up.button == MouseButton::Left
            }
            gpui::ClickEvent::Touch(_) => false,
        };
        if eligible && self.dock_ready(window, cx) {
            // A click opens it to its keys even where clicks don't move focus, so a refused answer can be corrected.
            if let Some(dock) = &mut self.dock {
                dock.engaged = true;
            }
            // An answer that isn't ready goes nowhere, and the form was still taken up (R-YC4WY).
            self.keep_answers(cx);
            self.respond(act, cx);
        }
    }

    // ---- Drawing ---------------------------------------------------------------------------------------------------

    /// The controls at the end of the activity line while a form waits: Stop turn, which needs no presses to put the
    /// form away and take waiting prompts back first, as Escape does (R-ATSYP), and the way into the form or out of it.
    /// A request keeps a closed form on its strip. An open one can still be minimized.
    /// An optional question may outlive that turn. Then only Answer or Minimize remains.
    pub(super) fn dock_controls(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.inert {
            return None;
        }
        let dock = self.dock.as_ref()?;
        let asked = self.transcript.ask().is_some();
        let button = |id: &'static str, label: &'static str, help: HoverHelp| {
            Button::new(id, label, help, Role::Button)
                .on_dark(true)
                .compact()
                .tier(Tier::Neutral)
        };
        let view = cx.weak_entity();
        let withdraws_answers = drafts::has_unsent_answers(&self.target.session, cx);
        let stop = button(
            STOP_TURN_ID,
            "Stop turn",
            HoverHelp::paragraphs([
                HostSentence::new("stop-turn-action")
                    .text("Stop the agent's turn and withdraw its questions."),
                HostSentence::new("stop-turn-commands").text(
                    "Stopping a turn, including with Esc, can also end commands started in earlier turns.",
                ),
            ]),
        )
        .discards(withdraws_answers)
        .busy(!self.is_live())
        .on_click(move |_, _, cx| {
            let _ = view.update(cx, |view, cx| view.stop_turn_shown(cx));
        });
        let view = cx.weak_entity();
        let toggle = if dock.open {
            button(
                "direct-agent-question-minimize",
                "Minimize",
                HoverHelp::tooltip("Go back to the prompt and keep what you entered"),
            )
            .on_click(move |_, window, cx| {
                let _ = view.update(cx, |view, cx| view.minimize(window, cx));
            })
        } else {
            button(
                "direct-agent-question-answer",
                "Answer →",
                HoverHelp::tooltip("Open the agent's question"),
            )
            .accessible_name("Answer")
            .tier(Tier::Primary)
            .on_click(move |_, window, cx| {
                let _ = view.update(cx, |view, cx| view.engage(window, cx));
            })
        };
        let controls = div()
            .id(DOCK_CONTROLS_ID)
            .flex_none()
            .flex()
            .gap(px(6.))
            .ml_auto()
            .children(
                (self.transcript.turn().is_some() || dock.form.request().blocking).then_some(stop),
            )
            .children((!asked || dock.open).then_some(toggle));
        // Stop is outside the form frame and stays on the activity line even when that
        // frame is gone. Its own group keeps Enter harmless in either presentation.
        let controls = if withdraws_answers || dock.controls.is_focused(window) {
            crate::components::return_stop(
                controls,
                DOCK_CONTROLS_ID,
                &dock.controls,
                Role::Group,
                "Question controls".into(),
                Ring {
                    ink: Some(theme::DARK.accent),
                    ..Ring::default()
                },
                window,
                cx,
            )
        } else {
            focus::track(controls, &dock.controls, focus::OnPress::Keep)
        };
        Some(controls.into_any_element())
    }

    /// Host text over as many lines as it has, each escaped (R-TVR0D).
    fn dock_prose(&self, part: &str, text: &str, color: Hsla) -> Vec<AnyElement> {
        layout_lines(text)
            .into_iter()
            .enumerate()
            .map(|(index, line)| {
                div()
                    .text_color(color)
                    .child(
                        HostSentence::new(format!("{DOCK_ID}-{part}-{index}"))
                            .host(&HostText::from_host(line)),
                    )
                    .into_any_element()
            })
            .collect()
    }

    /// The open form, in the editor's place.
    pub(super) fn question_dock(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.inert || !self.dock_open() {
            return None;
        }
        let (body, first_row) = self.dock_body(window, cx)?;
        let dock = self.dock.as_mut()?;
        dock.first_row = first_row;
        if dock.reveal_choice {
            if let Some(row) = dock.form.first_chosen_row() {
                dock.scroll.scroll_to_item(first_row + row);
            } else {
                dock.reveal_choice = false;
            }
        }
        let dock = self.dock.as_ref()?;
        let review = dock.form.stage() == Stage::Review;
        // A kept recording and both warnings can leave less than a terminal
        // line above the footer when Back makes the buttons wrap. Leave one
        // controls line to scroll, with no padding eating into that space.
        let padded = self.use_padding();
        let line = if padded {
            self.metrics.line_height()
        } else {
            px(17.)
        };
        let scroller = div()
            .id("direct-agent-question-scroller")
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&dock.scroll)
            .flex()
            .flex_col()
            .px(px(PANE_PADDING))
            .when(padded, |body| body.py(px(6.)))
            .gap(px(2.))
            .children(body);
        let region = div()
            .id(DOCK_BODY_ID)
            .debug_selector(|| DOCK_BODY_ID.into())
            .flex()
            .flex_col()
            .min_h(line)
            .child(focus::scroll_region(scroller, &dock.scroll));
        let region = scroll_stop_on(
            region,
            &DOCK_BODY_ID.into(),
            &dock.body,
            &dock.scroll,
            Role::Region,
            if review { "Review answers" } else { "Question" }.into(),
            Ring {
                ink: Some(theme::DARK.accent),
                ..Ring::default()
            },
            window,
            cx,
        );
        let height = self.pane_height - self.strip_fit.height(self.pad_strip());
        // Cancel question and Decline lose every step's answers. They keep their handles
        // while a card blocks submission and become live again when the guard expires.
        let has_input = dock.form.has_input();
        if dock.engaged {
            focus::card_home(&self.focus, &dock.frame, window, cx);
        }
        let frame = div()
            .id(DOCK_ID)
            .debug_selector(|| DOCK_ID.into())
            // Hand scrolling over to the user even if the pane measurement still needs a draw.
            .when(dock.reveal_choice, |frame| {
                frame
                    .on_scroll(cx.listener(|view, _, _, _| {
                        if let Some(dock) = &mut view.dock {
                            dock.reveal_choice = false;
                        }
                    }))
                    .capture_key_down(cx.listener(|view, event: &KeyDownEvent, _, _| {
                        if matches!(
                            event.keystroke.key.as_str(),
                            "pageup" | "pagedown" | "home" | "end"
                        ) && let Some(dock) = &mut view.dock
                        {
                            dock.reveal_choice = false;
                        }
                    }))
            })
            .children(
                self.context_clearance
                    .as_ref()
                    .and_then(|area| area.track()),
            )
            .flex()
            .flex_col()
            .min_h_0()
            .when(height > px(0.), |dock| dock.max_h(height * DOCK_SHARE))
            .border_t_1()
            .border_b_1()
            .border_color(tone_color(Tone::Warning).opacity(0.6))
            .capture_action(
                cx.listener(|view, _: &gpui_component::input::Escape, window, cx| {
                    if view.dock_escape(window, cx) {
                        cx.stop_propagation();
                    }
                }),
            )
            .children(self.dock_steps(cx))
            .child(region)
            .child(self.dock_footer(has_input, window, cx)?);
        // Include the steps and buttons. An ordinary review opens with focus on Submit.
        let frame = scroll_from_controls(frame, &dock.scroll);
        // Home forwards to the body or field, where Enter can advance or submit. The frame itself
        // has no Enter action, even after the answer guard expires. Keep its ring until focus leaves.
        let frame = if has_input || dock.frame.is_focused(window) {
            crate::components::return_stop(
                frame,
                DOCK_ID,
                &dock.frame,
                Role::Group,
                "Agent question".into(),
                Ring {
                    ink: Some(theme::DARK.accent),
                    ..Ring::default()
                },
                window,
                cx,
            )
        } else {
            let frame = frame.role(Role::Group).aria_label("Agent question");
            focus::track(frame, &dock.frame, focus::OnPress::Keep)
        };
        Some(
            div()
                .id(ElementId::NamedInteger(
                    "direct-agent-question-form".into(),
                    dock.number,
                ))
                .flex()
                .flex_col()
                .min_h_0()
                .child(frame)
                .into_any_element(),
        )
    }

    /// The steps of a form with several, as named buttons with the place among them. Not on a form that is one screen,
    /// nor in the review, which lists them all.
    fn dock_steps(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let dock = self.dock.as_ref()?;
        if dock.form.len() == 1 || dock.form.single_screen() || dock.form.stage() == Stage::Review {
            return None;
        }
        let busy = dock.sending || !self.is_live();
        let tabs = (0..dock.form.len()).map(|index| {
            let title = HostSentence::new(format!("{DOCK_TABS_ID}-label-{index}"))
                .host(&HostText::from_host(dock.form.field(index).title.as_str()));
            let done = dock.form.answered(index) && dock.form.valid(index);
            let view = cx.weak_entity();
            let name = HostSentence::new(format!("{DOCK_TABS_ID}-name-{index}"))
                .text(format!("Question {}: ", index + 1))
                .host(&HostText::from_host(dock.form.field(index).title.as_str()))
                .text(if done { ", answered" } else { "" })
                .accessible_name();
            div().flex_none().child(
                Button::new(
                    format!("{DOCK_TABS_ID}-{index}"),
                    name,
                    HoverHelp::tooltip("Go to this question"),
                    Role::Button,
                )
                .on_dark(true)
                .compact()
                .tier(Tier::Neutral)
                .pressed(index == dock.form.step())
                .busy(busy)
                .content(
                    div()
                        .flex()
                        .gap(px(4.))
                        .children(done.then_some("✓"))
                        .child(
                            div()
                                .max_w(px(160.))
                                .truncate()
                                .child(title.named_by_parent()),
                        ),
                )
                .on_click(move |_, window, cx| {
                    let _ = view.update(cx, |view, cx| view.go(Go::Step(index), window, cx));
                }),
            )
        });
        let list = div()
            .id(DOCK_TABS_ID)
            .debug_selector(|| DOCK_TABS_ID.into())
            .flex_1()
            .min_w_0()
            .overflow_x_scroll()
            .track_scroll(&dock.tabs)
            .flex()
            .gap(px(4.))
            .children(tabs);
        let place = format!("{} of {}", dock.form.step() + 1, dock.form.len());
        Some(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(PANE_PADDING))
                // The step count uses the controls' type. Inheriting the
                // terminal's line height here would also enlarge this row
                // as the user zooms, pushing the last button out of the dock.
                .line_height(px(17.))
                .when(self.use_padding(), |steps| steps.pt(px(6.)))
                .child(focus::scroll_region(list, &dock.tabs))
                .child(
                    div()
                        .id("direct-agent-question-place")
                        .role(Role::Label)
                        .aria_label(format!("Question {place}"))
                        .flex_none()
                        .text_size(theme::metrics::TEXT_MD)
                        .text_color(tone_color(Tone::Dim))
                        .child(place),
                )
                .into_any_element(),
        )
    }

    /// What scrolls in the open form and where the options start, so the arrows can reveal the highlighted one.
    fn dock_body(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<(Vec<AnyElement>, usize)> {
        let dock = self.dock.as_ref()?;
        let request = dock.form.request();
        let dim = tone_color(Tone::Dim);
        let plain = tone_color(Tone::Plain);
        let mut body = Vec::new();
        body.extend(
            request
                .title
                .iter()
                .flat_map(|title| self.dock_prose("title", title, plain)),
        );
        // A form of one field often asks the same thing twice, once as its message and once as the field's title. The
        // same words twice in a row would read as two questions.
        let repeats = dock.form.len() == 1 && request.message == dock.form.field(0).title;
        if !repeats {
            body.extend(self.dock_prose("message", &request.message, plain));
        }
        body.extend(
            request
                .description
                .iter()
                .flat_map(|text| self.dock_prose("description", text, dim)),
        );
        let mut first_row = 0;
        if dock.form.stage() == Stage::Review {
            body.extend((0..dock.form.len()).map(|field| self.review_row(field, cx)));
            return Some((body, first_row));
        }
        for field in dock.form.on_screen() {
            let asked = dock.form.field(field);
            let required = asked.required;
            let wrong = dock.form.problem(field).is_some();
            let title = if wrong {
                tone_color(Tone::Warning)
            } else {
                plain
            };
            body.push(
                div()
                    .when(!body.is_empty(), |title| title.pt(px(6.)))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .children(self.dock_prose(&format!("field-{field}"), &asked.title, title))
                    .into_any_element(),
            );
            body.extend(
                asked
                    .description
                    .iter()
                    .flat_map(|text| self.dock_prose(&format!("about-{field}"), text, dim)),
            );
            let hint = match (dock.form.takes_many(field), required) {
                (true, true) => Some("Select all that apply"),
                (true, false) => Some("Select all that apply (optional)"),
                (false, true) => None,
                (false, false) => Some("Optional"),
            };
            // An optional text box says so in its placeholder.
            if let Some(hint) = hint.filter(|_| dock.form.has_rows(field)) {
                let id = ElementId::named_usize("direct-agent-question-hint", field);
                body.push(aside(id, hint).into_any_element());
            }
            if dock.form.has_rows(field) {
                first_row = body.len();
                body.extend(self.option_rows(field, window, cx));
                if dock.shows_clear(field) {
                    let view = cx.weak_entity();
                    body.push(
                        div()
                            .flex()
                            .child(
                                Button::new(
                                    format!("{DOCK_GO_ID}-clear-{field}"),
                                    "Clear selection",
                                    HoverHelp::tooltip("Leave this without an answer"),
                                    Role::Button,
                                )
                                // Clear leaves a separate text box on the same screen alone.
                                .discards(dock.form.has_input_at(field))
                                .on_dark(true)
                                .compact()
                                .tier(Tier::Neutral)
                                .busy(dock.sending || !self.is_live())
                                .on_click(move |_, window, cx| {
                                    let _ = view.update(cx, |view, cx| {
                                        view.go(Go::Clear(field), window, cx)
                                    });
                                }),
                            )
                            .into_any_element(),
                    );
                }
            }
            if let Some(input) = dock.input.as_ref().filter(|input| input.field == field) {
                if dock.form.write_in(field) {
                    body.push(
                        aside(
                            "direct-agent-write-in",
                            "Typing here replaces your selection.",
                        )
                        .into_any_element(),
                    );
                }
                let label = HostSentence::new(format!("{DOCK_INPUT_ID}-label"))
                    .text(if dock.form.write_in(field) {
                        "Other answer for "
                    } else {
                        ""
                    })
                    .host(&HostText::from_host(asked.title.as_str()))
                    .accessible_name();
                // The box edits the raw answer, so a character that draws as nothing is invisible in it. The agent can
                // have put one in its suggestion, and a form of one screen has no review before it is sent (R-YC4WY).
                // So the answer is drawn escaped as well, for as long as the box holds such a character. The copy stands
                // above the box, where a short one comes into view with it. The footer says that it is there, since a
                // long one doesn't fit in view with the box.
                let typed = dock.form.typed(field);
                if needs_disclosure(typed) {
                    body.extend(self.dock_prose(&format!("shown-{field}"), typed, plain));
                }
                body.push(
                    div()
                        .my(px(2.))
                        .px(px(8.))
                        .py(px(4.))
                        .rounded(theme::metrics::RADIUS_SM)
                        .bg(theme::color(theme::DARK.well))
                        .border_1()
                        .border_color(if wrong {
                            tone_color(Tone::Warning)
                        } else {
                            dim.opacity(0.4)
                        })
                        .child(
                            TextInput::new(
                                DOCK_INPUT_ID,
                                &input.state,
                                label,
                                HoverHelp::tooltip(if dock.form.takes_lines(field) {
                                    "Your answer to this question. Press Shift+Enter for a new line."
                                } else {
                                    "Your answer to this question"
                                }),
                            )
                            .monospace()
                            .ink(tone_color(Tone::Plain))
                            .embedded()
                            .line_text_size(self.metrics.font_size()),
                        )
                        .into_any_element(),
                );
            }
        }
        Some((body, first_row))
    }

    /// The options of field `field`, one per row: the mark, the number its key is, and the agent's label with its
    /// description under it.
    fn option_rows(
        &self,
        field: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some(dock) = &self.dock else {
            return Vec::new();
        };
        let many = dock.form.takes_many(field);
        let locked = dock.sending || !self.is_live();
        // The highlight means "here is what Space picks", so it shows only while Space would.
        let keys = !dock.engaged || dock.body.is_focused(window);
        let accent = tone_color(Tone::Prompt);
        let help = HoverHelp::tooltip(if many {
            "Select or clear this answer"
        } else {
            "Choose this answer"
        });
        dock.form
            .rows(field)
            .into_iter()
            .enumerate()
            .map(|(row, choice)| {
                let mark = match (many, choice.chosen) {
                    (false, true) => "●",
                    (false, false) => "○",
                    (true, true) => "■",
                    (true, false) => "□",
                };
                let id = format!("{DOCK_ROW_ID}-{field}-{row}");
                let label = HostSentence::new(format!("{id}-label"));
                let label = match choice.label {
                    Label::Agent(words) => label.host(&HostText::from_host(words)),
                    Label::App(words) => label.text(words),
                };
                let name = HostSentence::new(format!("{id}-name"));
                let name = match choice.label {
                    Label::Agent(words) => name.host(&HostText::from_host(words)),
                    Label::App(words) => name.text(words),
                };
                let name = match choice.description {
                    Some(text) => name.text(". ").host(&HostText::from_host(text)),
                    None => name,
                }
                .accessible_name();
                let highlighted = keys && row == dock.form.cursor();
                let view = cx.weak_entity();
                let element = div()
                    .id(ElementId::Name(id.clone().into()))
                    .debug_selector(|| id.clone())
                    .role(if many {
                        Role::CheckBox
                    } else {
                        Role::RadioButton
                    })
                    .aria_label(name)
                    .aria_toggled(if choice.chosen {
                        gpui::Toggled::True
                    } else {
                        gpui::Toggled::False
                    })
                    .aria_disabled(locked)
                    .flex_none()
                    .flex()
                    .gap(px(8.))
                    .pl(px(6.))
                    .pr(px(8.))
                    .py(px(2.))
                    .border_l_2()
                    .border_color(if highlighted {
                        accent
                    } else {
                        theme::color(theme::TRANSPARENT)
                    })
                    .when(highlighted, |row| {
                        row.bg(theme::color(theme::DARK.button_rest))
                    })
                    .when(choice.chosen, |row| row.bg(accent.opacity(0.18)))
                    .when(!locked, |row| {
                        row.cursor_pointer()
                            .hover(|row| row.bg(theme::color(theme::DARK.button_hover)))
                    })
                    .child(
                        div()
                            .flex_none()
                            .text_color(if choice.chosen {
                                accent
                            } else {
                                tone_color(Tone::Dim)
                            })
                            .child(mark),
                    )
                    // Past the ninth no key picks it, so its number would promise one.
                    .children((row < 9).then(|| {
                        div()
                            .flex_none()
                            .text_color(tone_color(Tone::Dim))
                            .child(format!("{}.", row + 1))
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(label.named_by_parent())
                            .children(choice.description.into_iter().flat_map(|text| {
                                self.dock_prose(
                                    &format!("option-{field}-{row}"),
                                    text,
                                    tone_color(Tone::Dim),
                                )
                            })),
                    );
                // No handle: the options are reached through the form's stop and never hold focus themselves.
                let element = with_hover_help(element, &id.into(), &help, true, None, window, cx);
                // A press held through a disconnect must end even if the form is live again at release.
                element
                    .when(!locked, |element| {
                        activate_on_click(
                            element,
                            Some(Rc::new(move |_, window, cx| {
                                let _ =
                                    view.update(cx, |view, cx| view.go(Go::Pick(row), window, cx));
                            })),
                        )
                    })
                    .into_any_element()
            })
            .collect()
    }

    /// One field in the review: what it asks, exactly what will be sent for it, and the way back to it.
    fn review_row(&self, field: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(dock) = &self.dock else {
            return div().into_any_element();
        };
        let question = dock.form.field(field);
        let title = &question.title;
        // An option like “Allow” may describe what it grants only in the small print, or only by comparison
        // with another option. Keep the whole request readable beside the answer at the point of consent.
        let mut scope = Vec::new();
        if dock.form.request().consequential {
            let dim = tone_color(Tone::Dim);
            // Field IDs can recur in another request, and option IDs in another field. Encode each
            // part separately so a colon in a host ID can't change where the next part starts.
            let encode =
                |id: &str| url::form_urlencoded::byte_serialize(id.as_bytes()).collect::<String>();
            let field_id = format!(
                "{}:{}",
                encode(&dock.form.request().request_id),
                encode(&question.id)
            );
            if let Some(description) = &question.description {
                scope.extend(self.dock_prose(&format!("scope:{field_id}"), description, dim));
            }
            if let QuestionFieldKind::Choice { options, .. }
            | QuestionFieldKind::MultiChoice { options, .. } = &question.kind
            {
                for choice in options {
                    let option_id = format!("{field_id}:{}", encode(&choice.id));
                    scope.extend(self.dock_prose(
                        &format!("scope-label:{option_id}"),
                        &choice.label,
                        dim,
                    ));
                    if let Some(description) = &choice.description {
                        scope.extend(self.dock_prose(
                            &format!("scope-detail:{option_id}"),
                            description,
                            dim,
                        ));
                    }
                }
            }
            scope.push(
                aside(
                    SharedString::from(format!("direct-agent-answer-heading:{field_id}")),
                    "Your answer",
                )
                .into_any_element(),
            );
        }
        let answer = match dock.form.answer_text(field) {
            Some(answer) => {
                self.dock_prose(&format!("answer-{field}"), &answer, tone_color(Tone::Plain))
            }
            None => {
                let id = ElementId::named_usize("direct-agent-question-skipped", field);
                vec![aside(id, "Skipped").into_any_element()]
            }
        };
        let view = cx.weak_entity();
        div()
            .flex_none()
            .flex()
            .gap(px(8.))
            .py(px(4.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(self.secondary_size())
                            .children(self.dock_prose(
                                &format!("review-{field}"),
                                title,
                                tone_color(Tone::Dim),
                            )),
                    )
                    .children(scope)
                    .children(answer),
            )
            .child(
                div().flex_none().child(
                    Button::new(
                        format!("{DOCK_GO_ID}-edit-{field}"),
                        HostSentence::new(format!("{DOCK_GO_ID}-edit-name-{field}"))
                            .text("Edit ")
                            .host(&HostText::from_host(title.as_str()))
                            .accessible_name(),
                        HoverHelp::tooltip("Change this answer"),
                        Role::Button,
                    )
                    .content("Edit")
                    .on_dark(true)
                    .compact()
                    .tier(Tier::Neutral)
                    .busy(dock.sending || !self.is_live())
                    .on_click(move |_, window, cx| {
                        let _ = view.update(cx, |view, cx| view.go(Go::Edit(field), window, cx));
                    }),
                ),
            )
            .into_any_element()
    }

    /// Under the scrolling part, so it is never out of reach: what is wrong or on its way, the keys, and the buttons.
    /// What is wrong with a field is said here too. Beside the field it could be out of view, and a refused Enter would
    /// look like a dead key. The field itself is marked.
    fn dock_footer(
        &self,
        has_input: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let dock = self.dock.as_ref()?;
        let live = self.is_live();
        let busy = dock.sending || !live;
        let review = dock.form.stage() == Stage::Review;
        let ready = self.dock_ready(window, cx);
        let card_waits = !busy && approval_card_open(cx);
        let batch = !dock.form.single_screen();
        let note = dock.note(live).map(|note| {
            let (sentence, tone) = match note {
                Note::App(words, tone) => (HostSentence::new(DOCK_NOTE_ID).text(words), tone),
                Note::Problem(words) => {
                    (HostSentence::new(DOCK_NOTE_ID).text(words), Tone::Warning)
                }
                Note::Host(words) => (
                    HostSentence::new(DOCK_NOTE_ID).host(&HostText::from_host(words)),
                    Tone::Warning,
                ),
            };
            div()
                .id("direct-agent-question-status")
                .role(Role::Status)
                .aria_label(sentence.accessible_name())
                .text_color(tone_color(tone))
                .child(sentence.named_by_parent())
        });
        let problems = dock.problems().into_iter().map(|(field, Problem(words))| {
            div()
                .id(ElementId::named_usize(DOCK_PROBLEM_ID, field))
                .role(Role::Alert)
                .aria_label(words.clone())
                .text_color(tone_color(Tone::Warning))
                .child(words)
        });
        // Said for as long as both would go, also over the note of an earlier try: the next one sends both again.
        let both = !dock.sending && !review && dock.form.sends_both();
        let both = both.then(|| {
            div()
                .id(DOCK_BOTH_ID)
                .role(Role::Status)
                .aria_label(BOTH_TEXT)
                .text_color(tone_color(Tone::Dim))
                .child(BOTH_TEXT)
        });
        let hidden = dock
            .input
            .as_ref()
            .filter(|input| needs_disclosure(dock.form.typed(input.field)))
            .map(|input| {
                let id = ElementId::named_usize("direct-agent-question-hidden", input.field);
                aside(id, HIDDEN_TEXT)
            });
        let keys = ready.then(|| self.dock_keys(dock, window, cx)).flatten();
        let entity = cx.weak_entity();
        let go = |go: Go, id: &'static str, label: &'static str, help: &'static str| {
            let view = entity.clone();
            Button::new(
                format!("{DOCK_GO_ID}-{id}"),
                label,
                HoverHelp::tooltip(help),
                Role::Button,
            )
            .on_dark(true)
            .compact()
            .tier(Tier::Neutral)
            .busy(busy)
            .on_click(move |_, window, cx| {
                let _ = view.update(cx, |view, cx| view.go(go, window, cx));
            })
        };
        let mut buttons: Vec<AnyElement> = Vec::new();
        if !dock.form.request().submit_only {
            for act in [Act::Cancel, Act::Decline] {
                buttons.push(self.act_button_with(act, ready, card_waits, has_input, cx));
            }
        }
        if batch && (review || dock.form.step() > 0) {
            buttons.push(
                go(Go::Back, "back", "Back", "Go to the previous question").into_any_element(),
            );
        }
        if batch && !review {
            if !dock.form.field(dock.form.step()).required {
                buttons.push(
                    go(Go::Skip, "skip", "Skip", "Leave this one without an answer")
                        .discards(dock.form.has_input_at(dock.form.step()))
                        .into_any_element(),
                );
            }
            let last = dock.form.step() + 1 == dock.form.len();
            let to_review = last || dock.form.editing();
            if !to_review && dock.form.reviewable() {
                buttons.push(
                    go(
                        Go::Review,
                        "review",
                        "Review now",
                        "Review your answers before sending",
                    )
                    .into_any_element(),
                );
            }
            let (label, content, help) = if to_review {
                ("Review", "Review ↵", "Review your answers before sending")
            } else {
                ("Next", "Next ↵", "Go to the next question")
            };
            buttons.push(
                go(Go::Next, "next", label, help)
                    .content(content)
                    .tier(Tier::Primary)
                    .into_any_element(),
            );
        } else {
            buttons.push(self.act_button_with(Act::Submit, ready, card_waits, false, cx));
        }
        Some(
            div()
                .flex_none()
                .flex()
                .flex_col()
                // A text step can wrap the buttons beneath both a validation error
                // and the reminder about secrets. In a short pane give the space
                // between them to the last row of buttons.
                .gap(px(1.))
                .px(px(PANE_PADDING))
                .when(self.use_padding(), |footer| {
                    footer.gap(px(4.)).pb(px(6.)).pt(px(4.))
                })
                // The controls' own type, as under a permission request, so a large terminal font leaves the room to
                // the question.
                .text_size(theme::metrics::TEXT_MD)
                .line_height(px(17.))
                .children(problems)
                .children(note)
                .children(both)
                .children(hidden)
                .children(
                    dock.input
                        .is_some()
                        .then(|| aside("direct-agent-question-secrets", SECRET_TEXT)),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(6.))
                        .when(!self.use_padding(), |row| row.gap(px(2.)))
                        .child(
                            div()
                                .id(DOCK_KEYS_ID)
                                .debug_selector(|| DOCK_KEYS_ID.into())
                                .text_color(tone_color(Tone::Dim))
                                .flex_1()
                                .flex_basis(px(KEYS_WIDTH))
                                .min_w_0()
                                .h(px(17.))
                                .flex()
                                .gap(px(4.))
                                // The longest field hint fits the 300 px slot in the small UI face.
                                // With a count beside it, the trailing Escape hint can give way.
                                .font_family(crate::assets::UI_FONT)
                                .text_size(px(11.))
                                // The count keeps its width even while the guard hides the hint.
                                // Neither it nor the approval explanation can move the buttons.
                                .child(
                                    div()
                                        .id(DOCK_HINT_ID)
                                        .flex_1()
                                        .min_w_0()
                                        .relative()
                                        .truncate()
                                        .when_some(keys, |hint, words| {
                                            hint.role(Role::Label).aria_label(words).child(words)
                                        })
                                        .when(card_waits, |slot| {
                                            slot.child(
                                                div()
                                                    .id(DOCK_BLOCKED_ID)
                                                    .debug_selector(|| DOCK_BLOCKED_ID.into())
                                                    .absolute()
                                                    .inset_0()
                                                    .text_size(theme::metrics::TEXT_SM)
                                                    .truncate()
                                                    .role(Role::Status)
                                                    .aria_label(ASK_BLOCKED_TEXT)
                                                    .child(ASK_BLOCKED_TEXT),
                                            )
                                        }),
                                )
                                .child(MoreBelow {
                                    id: DOCK_MORE_ID.into(),
                                    of: if review { "Review answers" } else { "Question" },
                                    scroll: dock.scroll.clone(),
                                    trailing: px(if self.use_padding() { 6. } else { 0. }),
                                    row: self.metrics.line_height(),
                                    ink: theme::DARK.fg_dim,
                                }),
                        )
                        .children(buttons),
                )
                .into_any_element(),
        )
    }

    /// Name only keys that work from here. The first Tab from the editor takes up the form,
    /// and a permission request gets Tab before either the form or its text box.
    fn dock_keys(&self, dock: &Dock, window: &Window, cx: &App) -> Option<&'static str> {
        let form = &dock.form;
        let options_focused = match dock.focus(window, cx) {
            DockFocus::Outside if !dock.engaged && self.editor_has_focus(window, cx) => false,
            DockFocus::Outside => return None,
            DockFocus::Control => return Some("Esc Minimize"),
            DockFocus::Field => {
                let field = dock.input.as_ref()?.field;
                return Some(match (form.takes_lines(field), form.submits()) {
                    (true, true) => "Enter Submit · Shift+Enter New line · Esc Leave field",
                    (true, false) => "Enter Continue · Shift+Enter New line · Esc Leave field",
                    (false, true) => "Enter Submit · Esc Leave field",
                    (false, false) => "Enter Continue · Esc Leave field",
                });
            }
            DockFocus::Options => true,
        };
        if form.stage() == Stage::Review {
            return Some("Esc Minimize");
        }
        let no_request = self.transcript.ask().is_none();
        let Some(choice) = form.choice_on_screen() else {
            return Some(if no_request {
                "Tab Answer · Esc Minimize"
            } else {
                "Esc Minimize"
            });
        };
        let tab = form
            .text_on_screen()
            .filter(|_| options_focused && no_request && !dock.shows_clear(choice));
        Some(match (form.takes_many(choice), tab) {
            (true, Some(_)) => "↑↓ Move · Space Toggle · Tab Answer · Esc Minimize",
            (true, None) => "↑↓ Move · Space Toggle · Esc Minimize",
            (false, Some(field)) if form.write_in(field) => {
                "↑↓ Move · Space Select · Tab Other · Esc Minimize"
            }
            (false, Some(_)) => "↑↓ Move · Space Select · Tab Answer · Esc Minimize",
            (false, None) => "↑↓ Move · Space Select · Esc Minimize",
        })
    }

    /// A button for what can't be taken back. Its id holds the drawing it belongs to, so a click can't pair a press on
    /// one meaning of the button with a release on another.
    fn act_button_with(
        &self,
        act: Act,
        ready: bool,
        card_waits: bool,
        discards: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(dock) = &self.dock else {
            return div().into_any_element();
        };
        let (label, content, help) = match act {
            Act::Cancel => (
                "Cancel question",
                None,
                "Dismiss this question without an answer",
            ),
            Act::Decline => ("Decline", None, "Tell the agent you won't answer"),
            Act::Submit if dock.form.request().consequential => (
                "Submit answers",
                None,
                "Send the answers shown here to the agent",
            ),
            Act::Submit if dock.form.stage() == Stage::Review => (
                "Submit answers",
                Some("Submit answers ↵"),
                "Send your answers to the agent",
            ),
            Act::Submit => ("Submit", Some("Submit ↵"), "Send your answer to the agent"),
        };
        let drawing = dock.drawing;
        let view = cx.weak_entity();
        let button = Button::new(
            format!("{DOCK_ACT_ID}-{}-{drawing}", act.id()),
            label,
            HoverHelp::tooltip(if card_waits { ASK_BLOCKED_TEXT } else { help }),
            Role::Button,
        )
        .on_dark(true)
        .compact()
        .tier(if act == Act::Submit {
            Tier::Primary
        } else {
            Tier::Neutral
        })
        .discards(discards)
        .busy(!ready)
        .when_some(
            card_waits.then(|| format!("{label}: {ASK_BLOCKED_TEXT}")),
            Button::accessible_name,
        )
        // Only Submit, Decline, and Cancel go through here; form navigation (`Go`) stays fast.
        .first_click_only(true)
        .on_click(move |event, window, cx| {
            let _ = view.update(cx, |view, cx| {
                view.act_clicked(act, drawing, event, window, cx)
            });
        });
        let button = match content {
            Some(content) => button.content(content),
            None => button,
        };
        let button = button.focus(match act {
            Act::Submit => &dock.submit,
            Act::Decline => &dock.decline,
            Act::Cancel => &dock.cancel,
        });
        div()
            .flex_none()
            .capture_any_mouse_down(cx.listener(move |view, event, window, cx| {
                view.act_pressed(act, drawing, event, window, cx)
            }))
            .child(button)
            .into_any_element()
    }
}
