//! The prompt: the one way to ask the user a question.
//!
//! R-2JEE1 and R-CYFE7. The old GUI's largest bug class was an action that ran on state the user was
//! not shown: a confirmation drawn from one row, answered after the list had moved, acting on another. A [`Question`]
//! is built from the state at the moment it opens and is frozen there: its title, its lines (targets, consequences,
//! preconditions) and the value its confirming answer acts on ([`Question::frozen`]) never change while it is open,
//! except through a reword or a live warning drawn by an inline owner. The answer buttons act on that frozen value,
//! so feature code never wires an answer itself. Commands name targets by stable id, and the helm refuses a
//! target that is gone; the existing per-route refusals of a target that changed since its prompt stay as they are. No
//! generic precondition protocol is added here.
//!
//! A centered question asked through [`ask_rewordable`] can be reworded while it is open ([`Open::reword`]): R-G7ACS's
//! bulk Stop and Delete question rewords itself when a target it lists changes, and closing it to ask the replacement
//! moved focus off the answer the user was on and could take focus out of an approval card beside it. A reword swaps
//! the words and the frozen value together, so what is drawn and what the answers act on still match, and it keeps
//! everything else: the same layer, the same answers with their focus handles, focus where it is, the body's scroll
//! position. A single Delete can also reword in place, anchored or centered, when
//! its sandbox reconnects ([`Question::refresh_on_change`]). The exit warning uses the same check when a launch
//! finishes, even when its reply changes nothing in the store.
//!
//! Every answer but Cancel waits until a frame showing what the question now asks is on screen (R-45WFZ), in every
//! presentation and with no way to opt out: a press that arrives earlier was aimed at whatever was on screen before.
//! The same count of wordings covers a question that just opened, one that was reworded, one that shows a refusal, and
//! one whose owner has just put something beside it that has to be seen first ([`Inline::wait_for_frame`]).
//! Shown, not drawn: GPUI draws a dirty window before it handles a key, and shows that frame only at the next frame,
//! so a key queued behind the change is handled with the new words drawn but not yet on screen. A click also has to
//! begin after that frame. It runs when the button comes up, and the words can change while it is held down.
//!
//! That wait is one frame long, so it does not stop a double-click: its second click comes when the question the first
//! one raised is already on screen, often with an answer right under the pointer. The later clicks of a double-click
//! therefore press no answer, Cancel included (R-45WFZ).
//!
//! The first answer wins: once one answer has run, the others do nothing, and an answer's action runs at most once (a
//! confirmation that could send a second delete after the first succeeded is a bug the prototype shipped). R-MJERP
//! lets other input delivered before a redraw run as delivered, but R-45WFZ is stricter for these answers; whichever
//! answer runs acts on the frozen value.
//!
//! A question may carry more answers ([`Question::alternative`]), drawn in the order added between Cancel and Confirm:
//! the template editor's "Keep editing, Discard, or Save" (R-W310D: in that reading order, and focus starts on
//! Save), the old host setup confirmation's "Set up, don't ask again" between Cancel and Set up, and R-V6G9Y's YOLO
//! confirmation, "Cancel, the guarded option when offered, the outlined permanent YOLO answer, then the filled one-time
//! YOLO answer". They follow the same rules: each acts on the frozen value, they are among the answers the first one
//! wins among, and focus never starts on one. Cancel and Confirm keep their places at the ends, as every question
//! has them (R-QBE86).
//!
//! Every answer closes the question before its action runs, with one exception: an answer whose action can fail, an
//! extra one ([`Question::fallible_alternative`]) or the confirming one ([`ask_fallible`] or [`ask_inline_fallible`]).
//! The YOLO question has an extra one (R-W3WBW): its "stop asking" answer first changes the host's setting, and if
//! changing that setting fails, nothing is started and the confirmation stays up with the reason. The host remove
//! confirmation's Remove is a confirming one, as the old dialog stayed up through its request and showed the helm's
//! refusal inside it. Such an answer keeps the question open while its action is in flight, with every answer frozen
//! (drawn busy, doing nothing, Escape and any other dismissal included), so the first answer still wins. A spinner
//! and "Working…" above the answers show that the action is running, even when the helm takes the full 20 seconds
//! to answer a host removal. A screen reader announces the words once per attempt (R-GYPW2). The action
//! settles through the [`Attempt`] it is handed: success closes the question as any answer does, and failure shows the
//! reason inside the question and arms the answers again, so the user can pick again. Focus stays on the answer the
//! user pressed while the attempt runs, since a busy button keeps it, and the question never closes and reopens. After
//! a failure an inline question leaves focus there. A centered one moves it to Cancel (every question has one), as the
//! old host remove dialog did after a refusal: Enter or Escape then dismisses the question instead of Enter sending the
//! refused action again, and a retry is a press on the answer again. It moves focus only while the user has not moved
//! on since pressing the answer (R-HJR7J, R-8E0C9's test): any key press or click inside Farhelm after that press
//! counts, presses on the busy question itself included (R-53Q3V), so a user who did anything meanwhile keeps focus
//! where it is, even on the re-armed answer. Because a consequential answer can hold focus as the refusal arrives, the
//! re-armed answers other than Cancel wait until the refusal is on screen, by the same check a reword uses (R-VMEW7).
//! An extra answer that can fail may sit on an inline question or on a centered one built with
//! [`Question::keeps_focus_on_empty_click`]. Both presentations can also have a fallible confirmation, through
//! [`ask_inline_fallible`] or [`ask_fallible`]. [`Question::fallible_alternative`] describes what keeps each
//! presentation open during the attempt.
//!
//! A centered question that needs more than lines of text (the host setup confirmation's numbered plan with its Copy
//! plan button, the host remove confirmation's explanation) carries a body the feature draws ([`Question::body`]), and
//! the host dialogs' header tile, footer note and width ([`Question::tile`], [`Question::note`], [`Question::width`]).
//! The body is a view built once, as the question is asked or reworded, from the frozen value; its own controls are
//! not answers.
//! The anchored and inline questions do not take them (below). Approved by the GPUI migration's orchestrator on
//! 2026-11-14.
//!
//! A title is usually the app's own words, but may name a host value, as the host setup confirmation's "Set up host ·
//! <name>" does: then it is a [`HostSentence`](crate::host_text::HostSentence) ([`Question::new`]). The centered and
//! inline questions draw it through the host-text element, and in every presentation the question's accessible name is
//! the sentence's accessible name, with the host value escaped as the screen shows it. Approved by the GPUI migration's
//! orchestrator on 2026-11-14.
//!
//! Where focus starts follows R-YNKQ8 and R-DJG9G: on the confirming button for a question the user just
//! asked for, on Cancel when that button is disabled, when the action is risky and cannot be undone, or when the
//! question arrived later. Escape and Cancel close it and return focus to where it was (Escape sends it home instead
//! for a question built with [`Question::returns_home_on_escape`], and every close sends it to a named control for one
//! built with [`Question::returns_to`]); Enter on the dialog itself presses the enabled confirming answer.
//!
//! A centered question whose text can outgrow the dialog (the bulk question's row per session) can give it a keyboard
//! scroll stop ([`Question::scroll_stop`]), the dialog frame's own, since R-FSJA7 keeps Tab within a modal's "visible,
//! enabled controls and keyboard scroll regions" and otherwise the keyboard could not bring the lines below the fold
//! into view before answering for them. [`Question::top_band`] keeps the consequences that matter across the whole
//! list above that scroll region. The warnings change with the frozen value on a reword.
//!
//! A question shows in one of three ways, with every rule above the same in all. [`ask`] centers it over a veil in the
//! dialog frame. [`ask_anchored`] draws it beside the control it is about, as the old app did for the questions a row
//! or the session header asked: the row's Delete, Stop and Replace questions took the place of the row's menu, and the
//! header's sat under their buttons (`list/row.rs` and the `.header-confirm` rule at reference commit `24bc0580`). An
//! anchored question has no title line or veil: its lines in amber (`--warn-bright`), then the answers, on the floating
//! surface menus use. Its title is not drawn but stays its accessible name. A press outside it closes it, which is
//! Cancel, and it closes when its anchor is no longer drawn (the row went away), besides when its subject is gone.
//!
//! NOTE: The old anchored questions kept the quoted title on one line and cut it with an ellipsis. Here lines wrap, as
//! they do in the centered form: two sessions whose titles share a long start would otherwise get questions that look
//! the same, which is the confusion escaping host text exists to prevent. That is a recorded deviation from the old
//! look. An anchored question sits where its anchor asks: below it (or above, without room), or beside it for an
//! anchor made with [`crate::layers::Anchor::beside`], which is where the old row questions sat.
//!
//! Wrapping has a cost the old cut did not: a session title can run to tens of thousands of characters, and quoted in
//! full it wrapped into hundreds of lines and pushed Cancel and Confirm off the window, where a pointer user could not
//! answer at all. So an anchored question's text, its summary and lines, stops at about twelve lines
//! ([`ANCHORED_TEXT_MAX_HEIGHT`]), with the answers below it always in view. Only the lines that name a host value give
//! up height to the cap, each scrolling with the wheel inside what is left; the app's own lines are always drawn
//! whole, wherever they sit, since they carry the consequences (the Delete question's managed-checkout line follows the
//! quoted title). This is the old app's own case, terminal.spec's multi-KB unbroken title, whose Delete question "keeps
//! the consequence text intact and clips only the title". The cap is the prompt's, not the layer manager's: the shared
//! clamp keeps a popover's corner inside the window's content area but does not bound its height, so a card taller
//! than the area still ran past its bottom. A fixed cap is enough because the capped card is far shorter than the
//! shortest content area. The keyboard reaches what the cap hides too, as R-W4PPP
//! asks, without a stop of its own: Page Up, Page Down, Home and End from a focused answer scroll the first host-value
//! line ([`scroll_from_controls`], as a dialog's notices region scrolls around its answers), while the arrows, Enter,
//! Escape and Tab stay the answers'. Decided by the migration's orchestrator on 2026-11-16.
//!
//! [`ask_inline`] hands the question to its owner, which draws it inside its own surface, as the old app drew the
//! launcher's YOLO question in the launcher's body. It is not a layer: no veil, no header Close, no subject (it goes
//! when its owner stops drawing it), and Tab passes through it as through the rest of the owner's dialog. Where it is
//! drawn is the owner's; how it looks and answers are the prompt's. Focus moves into it when it opens, onto its
//! starting answer, unless the user has moved on since `mark` (then it shows and waits), and an answer pressed while
//! focus is inside it, or clicked, returns focus to what held it when it opened, inside the owner's dialog (or to the
//! control its owner named instead, [`ask_inline_returning_to`]). A click counts wherever focus is when the answer
//! runs: on macOS a click focuses no button, so its press falls through to the owning dialog's empty-space rule, and in
//! a dialog whose empty space takes focus (Templates, Trash) focus is on the dialog itself by then. Inside a dialog
//! both moves go through the focus coordinator's [`focus::focus_in_layer`], which waits for the frame that first draws
//! the starting answer and scrolls it into view as Tab would, so the owner scrolls nothing itself; on the page they go
//! through [`focus::focus_control`]. Escape while focus is in it means Cancel and is taken there, so the owning dialog
//! stays open; Escape anywhere else in the dialog is the dialog's. Enter presses the focused answer; the question holds
//! no focus of its own, so a press on its empty space does what the owning dialog's empty-space rule says. It draws in
//! one of two looks: plain text and answers (`.templates-departure` in the old app), on whatever band its owner puts it
//! in, or loud ([`Question::loud`]), the old YOLO confirmation's red-edged, red-washed block with its title as a red
//! heading (`.yolo-confirmation`). Decided by the migration's orchestrator on 2026-11-14.
//!
//! A question may carry one link ([`Question::link`]), drawn after its lines and before its answers in every
//! presentation: R-1FQYB's sandbox question, asked inline in the launcher, links Tensorlake pricing there. It opens in
//! the browser and is not an answer. Approved by the GPUI migration's orchestrator on 2026-11-16.
//!
//! Some options belong to some presentations only: the body, top band, tile, note, width and scroll stop to the centered
//! question, the loud look to the inline one, and refresh, the empty-click rule, Escape-home and named returns
//! to the two layers. A debug build asserts, as the question opens, that none is set on a question asked a way that
//! ignores it; a release build ignores it. Otherwise a question moved from centered to anchored, or a helper that
//! builds one question for both, would lose its body or its tile with no test failing. The answer that can fail is
//! stricter: a question asked a way that may not carry one refuses to open, in every build.
//!
//! NOTE: Two recorded deviations from the old YOLO question's look. The old one drew its last line (the host "asks
//! before every YOLO launch") in the dimmer `--fg-dim`; here every line is drawn alike, since a question's lines carry
//! no emphasis of their own. And a line naming a host mid-sentence can wrap with a word left alone before the host
//! value ("… stops its actions" / "on" / "Local (this machine) without asking you."), where the old one flowed as one
//! paragraph: a [`HostSentence`](crate::host_text::HostSentence) draws each part as a whole block of its own. The fix
//! belongs in `host_text` (one styled text with runs), not here.
//!
//! NOTE: A recorded deviation from the old host remove dialog's look. Its refusal sat below the explanation in the
//! body's ink, and its summary turned into a red "Farhelm refused this action" once there was one. A question's
//! summary is frozen, so the centered question draws a failed attempt's reason in the inline question's amber instead,
//! pinned above the answers ([`DialogFrame::notices`]). At the end of the scrolling body it could arrive below the
//! fold, while the answers that wait for it to be on screen (R-45WFZ) armed anyway.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, AnyView, AnyWindowHandle, App, AppContext as _, Context, ElementId, Entity,
    FocusHandle, FontWeight, InteractiveElement as _, IntoElement, ParentElement, Pixels, Render,
    ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled, WeakEntity,
    WeakFocusHandle, Window, accesskit::Live, canvas, div, prelude::FluentBuilder as _, px,
};

use crate::actions::Dismiss;
use crate::components::{
    self, Button, DialogFrame, HoverHelp, Role, Spinner, Tier, scroll_from_controls, spinner_icon,
    unavailable_name,
};
use crate::focus::{self, Mark, ReturnTo};
use crate::host_text::{HostSentence, Line};
use crate::layers::{self, Anchor, AnchoredDialog, Dialog, Dismissal, LayerId, Subject};
use crate::theme::{self, metrics};
use crate::ticker;

/// How wide an anchored question may grow before its lines wrap: the old row menu panel's `max-width: 288px`.
const ANCHORED_MAX_WIDTH: f32 = 288.;

/// How tall an anchored question's text (its summary and lines) may grow before its host-value lines scroll, by the
/// wheel and by Page Up, Page Down, Home and End from an answer: about twelve lines of its 12-pixel text at GPUI's
/// default line height (the golden ratio, 19.4 pixels a line). The card around it then stays well inside the shortest
/// content area the app's minimum window leaves ([`crate::bootstrap::MIN_WINDOW_SIZE`]), answers wrapped or not, so
/// the layer manager's clamp can always put the whole card, answers included, inside the window. See the module docs
/// for why the cap exists.
const ANCHORED_TEXT_MAX_HEIGHT: f32 = 233.;

/// The plain inline question's line height: the old `.templates-departure p`, 13-pixel text at `line-height: 1.5`.
const INLINE_LINE_HEIGHT: f32 = 19.5;

/// The loud inline question's line height: the old `.yolo-confirmation` paragraphs' `line-height: normal` at the
/// launcher's 16-pixel text, 20 pixels from line to line in the reference pictures. GPUI's default would space them
/// about 26 pixels apart.
const LOUD_LINE_HEIGHT: f32 = 20.;

/// The loud inline question's text size: the old launcher's 16-pixel body text (the web view's default), set here
/// so the question looks the same wherever its owner draws it.
const LOUD_TEXT_SIZE: f32 = 16.;

/// Where a question shown as a layer shows: centered over a veil, or beside the element it is about. An inline
/// question is not a layer, and is asked through [`ask_inline`] instead.
#[derive(Clone)]
pub(crate) enum Presentation {
    /// In the dialog frame, centered over the window ([`ask`]).
    Centered,
    /// Against `Anchor`'s element, where the anchor asks (below unless it was made [`Anchor::beside`]), following it
    /// ([`ask_anchored`]).
    Anchored(Anchor),
}

/// One of a question's answers, as its button shows it.
#[derive(Clone)]
pub struct Answer {
    /// The button's label and accessible name.
    pub label: SharedString,
    /// The button's hover help.
    pub help: HoverHelp,
    /// The button's tier: [`Tier::Danger`] for a destructive confirmation, [`Tier::Primary`] for an ordinary one,
    /// [`Tier::DangerOutline`] for a permanent answer beside a one-off danger answer.
    pub tier: Tier,
    /// Carry the effect of [`Self::discard`] through to the button regardless of its tier.
    discards: bool,
    disabled_reason: Option<Rc<DisabledReason>>,
}

/// A live condition that can hold an answer as long as the reason applies.
type DisabledReason = dyn Fn(&App) -> Option<&'static str>;

/// The link a question carries ([`Question::link`]): app wording and an app URL, never a host's value.
struct Link {
    label: SharedString,
    url: SharedString,
    help: HoverHelp,
}

impl Answer {
    /// An answer button labelled `label`, with `help` as its hover help and `tier` as its look: the one way to build
    /// an answer, since every question builds two or more. The help stays a [`HoverHelp`]
    /// rather than a string, so the label and the help cannot be swapped without a type error, and help in any of its
    /// forms (a host sentence included) still goes in:
    ///
    /// ```ignore
    /// let delete = Answer::new("Delete", HoverHelp::tooltip("Delete it for good"), Tier::Danger);
    /// ```
    pub fn new(label: impl Into<SharedString>, help: HoverHelp, tier: Tier) -> Self {
        Answer {
            label: label.into(),
            help,
            tier,
            discards: false,
            disabled_reason: None,
        }
    }

    /// Mark an answer that drops unsaved edits. This affects only where focus can return
    /// from an approval card. The question's tiers still decide Mac Tab traversal (R-HHRNV).
    pub(crate) fn discard(mut self) -> Self {
        self.discards = true;
        self
    }

    /// Recheck this answer's availability while the question is open. Other answers keep their own availability
    /// because the condition can hold just one part of the operation, such as Suspend following Stop. While `reason`
    /// gives one, a sentence in the app's words, it is the button's hover help and, for a screen reader, which hover
    /// help never reaches, part of its name.
    pub(crate) fn disabled_while(
        mut self,
        reason: impl Fn(&App) -> Option<&'static str> + 'static,
    ) -> Self {
        self.disabled_reason = Some(Rc::new(reason));
        self
    }

    /// The reason to disable this button in the current frame and to reject a stale click when it is handled.
    fn disabled_reason(&self, cx: &App) -> Option<&'static str> {
        self.disabled_reason.as_ref().and_then(|reason| reason(cx))
    }
}

/// A question to ask, frozen at the moment it opens. `T` is what the confirming answer acts on: the targets by stable
/// id and whatever else the action needs, as the user was shown them.
pub struct Question<T: 'static> {
    /// The title, and the question's accessible name in every presentation ([`Question::new`]).
    title: Line,
    summary: Option<Line>,
    lines: Vec<Line>,
    confirm: Answer,
    cancel: Answer,
    /// The extra answers between Cancel and Confirm, in reading order ([`Question::alternative`]).
    alternatives: Vec<Answer>,
    /// What each extra answer does, handed to the open prompt when the question opens.
    on_alternatives: Vec<Action<T>>,
    confirm_enabled: bool,
    starts_on_cancel: bool,
    keeps_focus_on_empty_click: bool,
    returns_to: ReturnTo,
    /// Drawn inline in the loud look ([`Question::loud`]).
    loud: bool,
    /// The link between the lines and the answers ([`Question::link`]).
    link: Option<Link>,
    /// Builds the feature's body from the frozen value when the question opens ([`Question::body`]).
    body: Option<BuildBody<T>>,
    /// Warnings that stay above the body as the user scrolls it ([`Question::top_band`]).
    top_band: Vec<Line>,
    /// Draws the header's icon tile ([`Question::tile`]).
    tile: Option<DrawTile>,
    /// The footer note beside the answers ([`Question::note`]).
    note: Option<SharedString>,
    /// The dialog frame's width in place of the ordinary one ([`Question::width`]).
    width: Option<Pixels>,
    /// The accessible name of the text's keyboard scroll stop, when it has one ([`Question::scroll_stop`]).
    scroll_stop: Option<SharedString>,
    refresh: Option<Refresh<T>>,
    watch_refresh: Option<WatchRefresh<T>>,
    frozen: T,
}

/// A store change can invalidate the offer even when its subject still exists. The owner
/// supplies a replacement under the same restrictions as [`Open::reword`].
type Refresh<T> = Box<dyn Fn(&T, &App) -> Option<Question<T>>>;

/// Only the caller knows the type of the extra entity. Install its observer once the question has a window.
type WatchRefresh<T> = Box<dyn FnOnce(&mut Window, &mut Context<Prompt<T>>) -> gpui::Subscription>;

/// What [`Question::body`] is handed: called once when the question opens, and once more for each reword
/// ([`Open::reword`]), with the frozen value.
type BuildBody<T> = Box<dyn FnOnce(&T, &mut Window, &mut App) -> AnyView>;

/// What [`Question::tile`] is handed: called on every draw, since an element lasts one frame.
type DrawTile = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

impl<T: Clone + 'static> Question<T> {
    /// A question titled `title` whose confirming answer is `confirm` and acts on `frozen`. Cancel is the other answer.
    ///
    /// The title is the question's accessible name wherever it shows, drawn or not (the anchored question draws none).
    /// Usually it is the app's own words, passed as a string. A title that names a host value, as the host setup
    /// confirmation's "Set up host · <name>" does (the old app's, ported; titles such as R-D008V's "Suspend <host>?"
    /// too), is a [`HostSentence`](crate::host_text::HostSentence): it is drawn through the host-text element, and the
    /// accessible name is the sentence's
    /// [`HostSentence::accessible_name`](crate::host_text::HostSentence::accessible_name), so the host value is escaped
    /// both where the user reads it and where a screen reader does. Never format the host's raw value into a string
    /// title: that would reach the screen and the accessible name unescaped.
    pub fn new(title: impl Into<Line>, confirm: Answer, frozen: T) -> Self {
        Question {
            title: title.into(),
            summary: None,
            lines: Vec::new(),
            confirm,
            cancel: Answer::new(
                "Cancel",
                HoverHelp::tooltip("Close this without doing anything"),
                Tier::Neutral,
            ),
            alternatives: Vec::new(),
            on_alternatives: Vec::new(),
            confirm_enabled: true,
            starts_on_cancel: false,
            keeps_focus_on_empty_click: false,
            returns_to: ReturnTo::Opener,
            loud: false,
            link: None,
            body: None,
            top_band: Vec::new(),
            tile: None,
            note: None,
            width: None,
            scroll_stop: None,
            refresh: None,
            watch_refresh: None,
            frozen,
        }
    }

    /// Recheck an anchored or centered offer on store changes and before accepting it. The question keeps its
    /// layer and waits for the replacement to be shown. Only an open layer can trigger this refresh. A debug
    /// build rejects the option on inline questions and a release build ignores it.
    pub(crate) fn refresh_on_change(
        mut self,
        refresh: impl Fn(&T, &App) -> Option<Self> + 'static,
    ) -> Self {
        self.refresh = Some(Box::new(refresh));
        self
    }

    /// Run [`Self::refresh_on_change`]'s check on notifications from one other entity too. The question
    /// that opens the layer chooses the source for its lifetime. Rewording changes the check alone.
    pub(crate) fn refresh_also_on<V: 'static>(mut self, source: Entity<V>) -> Self {
        debug_assert!(self.refresh.is_some(), "set refresh_on_change first");
        self.watch_refresh = Some(Box::new(move |window, cx| {
            Prompt::observe_refresh(&source, window, cx)
        }));
        self
    }

    /// A one-line summary under the title, usually naming the target. A target a host named (a session's title, a
    /// host's name) goes in as a [`HostSentence`](crate::host_text::HostSentence), never as a string made from its raw
    /// value, as it does in the title ([`Question::new`]).
    pub fn summary(mut self, summary: impl Into<Line>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    /// One line of the body: a consequence or a precondition, as the user should see it. Like the summary, a line that
    /// names a host value is a [`HostSentence`](crate::host_text::HostSentence); each sentence needs an id of its own.
    pub fn line(mut self, line: impl Into<Line>) -> Self {
        self.lines.push(line.into());
        self
    }

    /// Whether the confirming answer is available. A disabled one is drawn but does nothing, and focus starts on
    /// Cancel instead.
    pub fn confirm_enabled(mut self, enabled: bool) -> Self {
        self.confirm_enabled = enabled;
        self
    }

    /// Focus starts on Cancel, the harmless answer, for the prompts and confirmations R-4PAGG names; R-DJG9G asks it
    /// of a question that arrived after something the user started earlier finished, rather than in direct answer to
    /// what they just did. A few Settings deletions no rule names start here too, as their own choice for an action
    /// that cannot be undone.
    pub fn starts_on_cancel(mut self) -> Self {
        self.starts_on_cancel = true;
        self
    }

    /// A click on the question's empty space (or its text, which counts as empty space since labels are not
    /// selectable, as the GPUI migration's orchestrator decided on 2026-11-13) keeps focus on the answer in use,
    /// instead of moving it to the question itself. R-K8WN2 gives this rule to the session row
    /// and header Stop, Restart, Replace and Delete questions, which must call this when they are ported: without it a
    /// click on their empty space focuses the question, and a following Enter presses Confirm. Rename, tab close, the
    /// interrupted card's Replace question and the host update confirmation do not have the rule yet; those leave it
    /// off. Not for an inline question, whose empty space is its owner's ([`ask_inline`]; a debug build asserts it).
    pub fn keeps_focus_on_empty_click(mut self) -> Self {
        self.keeps_focus_on_empty_click = true;
        self
    }

    /// Cancel's button shown as `answer` instead of the default "Cancel" with generic help: the template editor's leave
    /// question says "Keep editing", and the old Stop, Replace and Restart questions said in Cancel's help what it
    /// keeps ("Cancel: keep the agent and terminal tabs running"). It still does what Cancel does, closing the question
    /// and running nothing, and Escape still means it. If that close drops writing, mark the answer with
    /// `Answer::discard` so a return from an approval card leaves the question unanswered on Enter.
    pub fn cancel_answer(mut self, answer: Answer) -> Self {
        self.cancel = answer;
        self
    }

    /// One more answer, `answer`, drawn between Cancel and Confirm after any added before it: `on_choose` runs at most
    /// once, with the frozen value, if the user picks it, and like Confirm it closes the question first.
    pub fn alternative(
        mut self,
        answer: Answer,
        on_choose: impl FnOnce(T, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.alternatives.push(answer);
        self.on_alternatives.push(Action::Once(Box::new(on_choose)));
        self
    }

    /// One more answer, as [`Question::alternative`], whose action can fail: R-W3WBW's YOLO "stop asking" answer, which
    /// changes the host's setting before it starts anything. Picking it does not close the question. `on_choose` runs
    /// with the frozen value and an [`Attempt`], and the question stays open with every answer frozen until the action
    /// settles that attempt: [`Attempt::succeeded`] closes the question as any answer does, and [`Attempt::failed`]
    /// shows the reason inside the question and arms the answers again (centered, it also moves focus to Cancel unless
    /// the user has moved on since pressing the answer; see the module docs). A retry runs `on_choose` again, with a new
    /// attempt, which is why it is `Fn`.
    ///
    /// While an inline question's attempt is unsettled ([`Inline::in_flight`]), its owner must not go away under it:
    /// the owner's dismissal hook answers [`Dismissal::Stay`](crate::layers::Dismissal::Stay), as an editor whose save
    /// is in flight does. Otherwise Tab out of the question, then Escape or the header Close, would close the launcher,
    /// and the action would run on and start a session the user dismissed.
    ///
    /// Only an inline question and a centered one built with [`Question::keeps_focus_on_empty_click`] may carry one.
    /// The same presentations can have a fallible confirmation through [`ask_inline_fallible`] or [`ask_fallible`].
    /// An inline question's owner decides its own dismissal and can refuse it while the action runs.
    /// A centered question's veil takes a press without dismissing it, and every dismissal
    /// (Escape, a control routed through [`layers::dismiss`]) asks the dialog's hook, which the prompt answers with
    /// [`Dismissal::Stay`](crate::layers::Dismissal::Stay) while an attempt is in flight. The empty-click rule keeps
    /// focus on the busy answer the user pressed when they click the question's empty space, which otherwise would
    /// move focus to the question itself. An anchored question closes on a press outside it and when its anchor goes,
    /// which nothing can veto. The rule was widened from inline-only by the GPUI migration's orchestrator on
    /// 2026-11-14, for the host remove confirmation.
    ///
    /// A centered question still closes mid-attempt when its subject goes or the connection resets, and the attempt's
    /// settling then does nothing. For the host remove confirmation that close is the success: the registry stops
    /// listing the host.
    pub fn fallible_alternative(
        mut self,
        answer: Answer,
        on_choose: impl Fn(T, Attempt, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.alternatives.push(answer);
        self.on_alternatives
            .push(Action::Fallible(Rc::new(on_choose)));
        self
    }

    /// Drawn inline in the loud look: a red edge and wash, with the title as a red heading and the summary in bold.
    /// R-1QBY8 asks for a "prominent confirmation" before a YOLO launch, and the old app made it loud on purpose: a
    /// question that looks like the lines around it gets clicked through. Only the inline question takes it: a debug
    /// build asserts it is not set on a question asked another way, and a release build ignores it there.
    pub fn loud(mut self) -> Self {
        self.loud = true;
        self
    }

    /// A link labelled `label`, with `help` as its hover help, that opens `url` in the browser through `cx.open_url`,
    /// the opener the announcements, the Help menu and host setup's pricing link use. R-1FQYB's sandbox question,
    /// asked inline in the launcher, is the case it exists for: it "links Tensorlake pricing".
    ///
    /// It is drawn as a link button after the question's lines and before its answers, in every presentation (on the
    /// centered question, above any [`Question::body`]), and sits in Tab's order between the text and the answers. It
    /// is not an answer. A click on it, or Enter or Space while it has focus, opens `url` and leaves the question open
    /// and unanswered, and it never counts towards the first answer winning. Everything else about the question stays
    /// as it would be without it: focus never starts on it, Escape with focus on it is Cancel, the held-Enter guard is
    /// the button's own, and an inline question returns focus from it as it does from an answer. A reword keeps it.
    ///
    /// The label is app wording and `url` an app constant; neither may carry a host's value, since neither goes
    /// through [`crate::host_text`]. A question carries one link, and a debug build asserts this is called once.
    pub fn link(
        mut self,
        label: impl Into<SharedString>,
        url: impl Into<SharedString>,
        help: HoverHelp,
    ) -> Self {
        debug_assert!(self.link.is_none(), "Question::link called twice");
        self.link = Some(Link {
            label: label.into(),
            url: url.into(),
            help,
        });
        self
    }

    /// A body the feature draws, below the lines and above the answers, for a question that needs more than lines of
    /// text: the host setup confirmation's numbered plan with its Copy plan button, say. `build` runs once, when the
    /// question is asked, with the frozen value, and returns the view the prompt then draws for as long as it is open
    /// or until it is reworded ([`Open::reword`], which builds the new question's body from its own frozen value).
    /// It runs even when the question then does not open (the user moved on since the mark), and its view is dropped
    /// unseen, so it should only build the view:
    ///
    /// ```ignore
    /// Question::new("Set up host", set_up, offer.clone())
    ///     .body(|offer: &SetupOffer, _, cx| cx.new(|cx| PlanBody::new(offer, cx)))
    /// ```
    ///
    /// A view built once rather than a function drawn every frame, for two reasons. What it shows is fixed at the
    /// moment the question opens or is reworded, as the lines are, so the plan the user reads is the plan the answers
    /// act on. And
    /// the body's own controls need state that outlives a frame: a Copy button's focus handle, which must stay the
    /// same handle for focus to stay on it. The prompt cannot check the first: a view that reads live state when it
    /// draws (an entity, the store) would show something else, so it holds copies, as the frozen value does.
    ///
    /// The body may hold controls that are not answers (Copy plan). They sit in Tab's order between the question's
    /// text and its answers, since the body is drawn between them; focus still starts where the prompt's rules put it,
    /// never in the body. Such a control is the feature's own: pressing it never closes the question, and it is not
    /// one of the answers the first one wins among.
    ///
    /// A host value in the body goes through [`crate::host_text`]'s elements
    /// ([`HostSentence`](crate::host_text::HostSentence), [`element`](crate::host_text::element)), as everywhere else;
    /// the prompt draws the body as given and cannot check that it did.
    ///
    /// Only the centered question draws a body: a debug build asserts that an anchored or inline question has none, as
    /// it does for the other centered-only options. No question asked those ways needs one, and each would need more
    /// than drawing it: the anchored question's amber 12-pixel prose would restyle it, and an inline question returns
    /// focus itself only from its answers, so Escape with focus on a body control would let focus fall elsewhere in the
    /// owner's dialog.
    pub fn body<V: Into<AnyView>>(
        mut self,
        build: impl FnOnce(&T, &mut Window, &mut App) -> V + 'static,
    ) -> Self {
        self.body = Some(Box::new(move |frozen, window, cx| {
            build(frozen, window, cx).into()
        }));
        self
    }

    /// Keep short warnings above a centered question's scrolling body. A consequence in the last row of a long
    /// list might otherwise never be seen. In a very short window the whole frame still scrolls (R-GN61V).
    ///
    /// Give each warning once, in the app's own words. Keep host values in the rows, where they can be escaped.
    /// An empty list leaves out the band. [`Open::reword`] replaces it with the rest of the question's words.
    pub fn top_band(mut self, warnings: Vec<String>) -> Self {
        self.top_band = warnings.into_iter().map(Line::from).collect();
        self
    }

    /// An icon tile left of the title ([`DialogFrame::tile`]): the old host dialogs' host mark. `draw` runs on every
    /// draw, since a drawn element lasts one frame; it should draw what it captured when the question was built, not
    /// read live state. The tile is decoration, and only the centered question has one; a debug build asserts the
    /// others are not given one.
    pub fn tile<E: IntoElement>(
        mut self,
        draw: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.tile = Some(Rc::new(move |window, cx| {
            draw(window, cx).into_any_element()
        }));
        self
    }

    /// A note at the footer's left, beside the answers ([`DialogFrame::note`]): the host confirmations' "Undo "don't
    /// ask again" with the gear at the foot of the navigation rail". App wording only. Only the centered question has
    /// a footer; a debug build asserts the others are not given a note.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// The dialog's width in place of the ordinary one ([`DialogFrame::width`]): the old host setup confirmation was
    /// 560 pixels wide, against the ordinary dialog's 480, so its plan's paths wrap where they did. Only the centered
    /// question takes it; a debug build asserts the others are not given one.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    /// Give the question's text (its lines and the body) a keyboard scroll stop named `label`, for a question whose
    /// text can run past the dialog: the bulk Stop and Delete question lists a row per session ("Sessions affected",
    /// the old dialog's name for that region). The answers authorize what the text lists, so a keyboard user must be
    /// able to scroll it into view before answering, and R-FSJA7 keeps Tab within a modal's "visible, enabled controls
    /// and keyboard scroll regions".
    ///
    /// It is the dialog frame's stop ([`DialogFrame::scroll_stop`]), under the frame's rule (R-KNSJK). It comes first in
    /// Tab's order, before the answers, since it is drawn above them; focus still starts on the answer the rules pick.
    /// Without this the text is drawn exactly as before. Only the centered question has a scrolling body; a debug build
    /// asserts the others are not given one.
    pub fn scroll_stop(mut self, label: impl Into<SharedString>) -> Self {
        self.scroll_stop = Some(label.into());
        self
    }

    /// Escape on the question sends focus home (the selected session's terminal) rather than back to the control that
    /// opened it; every other way it closes (an answer, a press outside it) still returns focus to the opener. R-M8STH,
    /// for the session header's Stop, Restart, Replace and Delete questions: "Escape cancels the session
    /// header's … question and returns focus to the terminal". A row's questions return to their opener on Escape too.
    /// While there is no home, or another layer is still open, Escape returns focus to the opener all the same. Not for
    /// an inline question, whose Escape keeps focus in its owner's dialog ([`ask_inline`]; a debug build asserts it).
    ///
    /// A question has one return rule: this and [`Question::returns_to`] exclude each other, and a debug build asserts
    /// that only one was called, since whichever came last would otherwise win unseen.
    pub fn returns_home_on_escape(mut self) -> Self {
        debug_assert!(
            self.returns_to == ReturnTo::Opener,
            "Question::returns_home_on_escape on a question that already returns focus elsewhere"
        );
        self.returns_to = ReturnTo::HomeOnEscape;
        self
    }

    /// Every close of the question (Cancel, Escape, any other dismissal, an answer, its subject going) returns focus to
    /// `control` rather than to what held focus when it opened: the layer manager's [`ReturnTo::Always`], with its
    /// fallback when `control` is not drawn as the question closes (then focus goes back to what held it when the
    /// question opened). For a question about a control other than the one that asked it, so not the
    /// [`ReturnTo::Control`] a dialog names its opening button with, which returns there only if the button held focus
    /// (R-DK175): the Templates editor's leave question, asked by a press that took focus out of the editor, returns
    /// focus to the editor's name field (R-W310D's exception to R-DK175), and asked by a macOS click whose press left
    /// focus on the dialog itself, to the editor control that held focus as the press began (R-1AB5B). Naming the
    /// control costs no focus move before the question opens, where focusing the control first is one more visible move
    /// (scrolling the editor, there), and one the focus coordinator refuses once the user has moved on.
    ///
    /// An answer's own action may still move focus after the question has closed (the leave question's Discard opens
    /// where the user was heading). Not for an inline question, which returns focus to what held it inside its owner's
    /// dialog, or to the control its owner passed to [`ask_inline_returning_to`] ([`ask_inline`]; a debug build asserts
    /// it), and not together with [`Question::returns_home_on_escape`].
    pub fn returns_to(mut self, control: FocusHandle) -> Self {
        debug_assert!(
            self.returns_to == ReturnTo::Opener,
            "Question::returns_to on a question that already returns focus elsewhere"
        );
        self.returns_to = ReturnTo::Always(control);
        self
    }

    /// The value the confirming answer acts on.
    pub fn frozen(&self) -> &T {
        &self.frozen
    }

    /// Whether focus starts on Cancel: asked for, or the confirming answer is disabled.
    fn starts_focus_on_cancel(&self) -> bool {
        self.starts_on_cancel || !self.confirm_enabled
    }

    /// Whether this question may carry an answer whose action can fail when shown as `shown`: inline always, centered
    /// only with the empty-click rule, anchored never. [`Question::fallible_alternative`] says why; [`ask_inner`]
    /// refuses to open a layer this answers `false` for.
    fn may_fail_when(&self, shown: Shown) -> bool {
        match shown {
            Shown::Inline => true,
            Shown::Centered => self.keeps_focus_on_empty_click,
            Shown::Anchored => false,
        }
    }

    /// The options set on this question that a question shown as `shown` ignores, by builder name, in the order the
    /// builders are declared. Only a centered question takes a body, top band, tile, note, width or scroll stop.
    /// Only the inline one takes the loud look. It ignores the layers' refresh, empty-click and focus return options.
    /// This is the one list of what each presentation ignores, which [`build`] asserts empty in a debug build (see the
    /// module docs). An answer that can fail is not here: a question that may not carry one refuses to open, in every
    /// build ([`Question::may_fail_when`]).
    fn ignored_by(&self, shown: Shown) -> Vec<&'static str> {
        let (centered, inline) = (shown == Shown::Centered, shown == Shown::Inline);
        [
            (
                "Question::refresh_on_change",
                inline && self.refresh.is_some(),
            ),
            (
                "Question::keeps_focus_on_empty_click",
                inline && self.keeps_focus_on_empty_click,
            ),
            ("Question::loud", !inline && self.loud),
            ("Question::body", !centered && self.body.is_some()),
            ("Question::top_band", !centered && !self.top_band.is_empty()),
            ("Question::tile", !centered && self.tile.is_some()),
            ("Question::note", !centered && self.note.is_some()),
            ("Question::width", !centered && self.width.is_some()),
            (
                "Question::scroll_stop",
                !centered && self.scroll_stop.is_some(),
            ),
            (
                "Question::returns_home_on_escape",
                inline && self.returns_to == ReturnTo::HomeOnEscape,
            ),
            (
                "Question::returns_to",
                inline && matches!(self.returns_to, ReturnTo::Always(_)),
            ),
        ]
        .into_iter()
        .filter_map(|(option, ignored)| ignored.then_some(option))
        .collect()
    }
}

/// What a confirming answer does with the frozen value.
type OnConfirm<T> = Box<dyn FnOnce(T, &mut Window, &mut App)>;

/// What the confirming answer or an extra answer does.
enum Action<T> {
    /// Runs once, after the question closed ([`Question::alternative`], [`ask`]).
    Once(OnConfirm<T>),
    /// Runs with the question still open, and again on each retry, until an attempt succeeds
    /// ([`Question::fallible_alternative`], [`ask_fallible`]).
    Fallible(OnAttempt<T>),
}

/// What an answer whose action can fail does with the frozen value and the attempt it settles.
type OnAttempt<T> = Rc<dyn Fn(T, Attempt, &mut Window, &mut App)>;

/// Settles an [`Attempt`]: `None` for success, the reason for a failure.
type Settle = Box<dyn FnOnce(Option<Line>, &mut App)>;

/// One run of an answer whose action can fail ([`Question::fallible_alternative`], [`ask_fallible`]), which the action
/// settles exactly once, whenever its work is done. Until then the question stays open with every answer frozen.
///
/// Settling takes effect once the update it is called from has returned, so an action may settle at once, from inside
/// its own call. An attempt settled after the question went (its owner stopped drawing it, or its layer closed with
/// its subject) does nothing. An attempt dropped without settling leaves the question frozen until its owner takes it
/// away (a centered question: until its subject goes or the connection resets): an owner whose work can be cancelled
/// settles the attempt as failed when it is. While it is unsettled, an inline question's owner keeps itself open
/// through its dismissal hook ([`Question::fallible_alternative`]); a centered question holds its own dismissals.
#[must_use = "an unsettled attempt leaves its question frozen"]
pub struct Attempt {
    prompt: gpui::EntityId,
    settle: Settle,
}

impl Attempt {
    /// The attempt for `prompt`, drawn in `window`.
    fn new<T: Clone + 'static>(prompt: WeakEntity<Prompt<T>>, window: AnyWindowHandle) -> Self {
        Attempt {
            prompt: prompt.entity_id(),
            settle: Box::new(move |reason, cx| {
                // Deferred: the action may settle from inside the prompt's own update, which cannot be re-entered.
                cx.defer(move |cx| {
                    let _ = window.update(cx, |_, window, cx| {
                        prompt.update(cx, |prompt, cx| prompt.settle(reason, window, cx))
                    });
                });
            }),
        }
    }

    /// Whether this answer came from the question the owner still shows. A delayed action can still settle its
    /// own attempt after the owner replaces the question, but it cannot use the replacement's consent.
    pub(crate) fn belongs_to<T: 'static>(&self, inline: &Inline<T>) -> bool {
        self.prompt == inline.prompt.entity_id()
    }

    /// The action did what the answer asked: the question closes as any answer does, returning focus where it was.
    pub fn succeeded(self, cx: &mut App) {
        (self.settle)(None, cx);
    }

    /// The action failed: the question stays up showing `reason` and arms its answers again, with focus moved to Cancel
    /// on a centered question unless the user has moved on since pressing the answer (see the module docs). Cancel can
    /// answer at once, the others only once `reason` is on screen (R-VMEW7). `reason` may quote a host (the helm's
    /// refusal): pass it as a [`HostSentence`](crate::host_text::HostSentence), never as a string made from the raw
    /// value.
    pub fn failed(self, reason: impl Into<Line>, cx: &mut App) {
        (self.settle)(Some(reason.into()), cx);
    }
}

/// An open question's view: the frozen question, its answer buttons' focus handles, and the actions not yet run.
pub struct Prompt<T: 'static> {
    question: Question<T>,
    /// A source may stay quiet across many cancelled questions. Drop each observer with its question.
    refresh_subscriptions: Vec<gpui::Subscription>,
    /// The confirming answer's action, until it runs (a fallible one stays).
    on_confirm: Option<Action<T>>,
    /// The extra answers' actions, taken out of the question when it opens, each until it runs (a fallible one stays).
    on_alternatives: Vec<Option<Action<T>>>,
    layer: Option<LayerId>,
    /// How it is drawn.
    shown: Shown,
    /// The feature's body, built from the frozen value when the question opened ([`Question::body`]).
    body: Option<AnyView>,
    /// An answer has run (or an attempt succeeded): the question is closed, and every answer does nothing.
    answered: bool,
    /// A fallible answer's attempt is in flight: every answer is frozen until it settles.
    in_flight: bool,
    /// The attempt whose progress reached a live label. Replace can move the same open
    /// question between the sidebar and the session, giving that label a new ancestor.
    announced_progress: Rc<Cell<Option<usize>>>,
    /// Why the last attempt failed and the first wording revision carrying that refusal.
    /// A later change to the live answer must not make an already shown refusal unseen again.
    reason: Option<(Line, u32)>,
    /// The number of failed attempts gives each refusal and each retry's progress a fresh element id.
    failures: usize,
    /// What held focus when an inline question opened, where an answer returns it. Layers keep their own.
    opener: Option<WeakFocusHandle>,
    /// The user's input as of the click that ran the last answer (or started the attempt in flight), or `None` when a
    /// key or the test handle ran it. An inline question returns focus after a click it has not moved on from, as
    /// after an answer that holds focus: on macOS the click leaves focus off the answer ([`Prompt::close`]).
    clicked: Option<Mark>,
    /// The user's input as of the press that started the attempt in flight: a centered question's refusal moves focus
    /// to Cancel only while the user has not moved on since (R-HJR7J, [`Prompt::settle`]). Any key press or click
    /// inside Farhelm after it counts, including the presses the busy question itself takes (its veil, its empty
    /// space, an Escape or Close it holds) and a macOS click that focuses nothing (R-53Q3V), so where focus happens to
    /// be when the refusal arrives decides nothing. `None` while no attempt runs.
    attempt_mark: Option<Mark>,
    /// The current wording's revision and the revision of the last wording shown on screen. A question opens at
    /// revision 1 with nothing shown yet. A reword increments the revision, and so do a change to an inline question's
    /// live value ([`Inline::refresh_value`]), something its owner puts beside it to be seen first
    /// ([`Inline::wait_for_frame`]) and a refusal, whose reason is part of what the question says
    /// ([`Prompt::settle`]). Only Cancel answers while the revisions differ, since the user has yet to see the words
    /// the other answers would act on (R-45WFZ).
    wording: u32,
    drawn_wording: u32,
    /// The user's input as of the frame that showed `drawn_wording`. A click whose button went down before that frame
    /// was aimed at the earlier words (R-45WFZ, [`focus::press_began_after`]). `None` until the question is first
    /// shown.
    words_shown: Option<Mark>,
    confirm_focus: FocusHandle,
    cancel_focus: FocusHandle,
    /// When closing the question drops writing, neither Cancel nor the layer container (Enter confirms)
    /// can take focus back from a card. Inline questions use their owner's return control instead.
    neutral_return: Option<FocusHandle>,
    alternative_focus: Vec<FocusHandle>,
    /// The link's, made whether or not there is one, so an inline question can tell focus is on it ([`Prompt::close`]).
    link_focus: FocusHandle,
    /// Each answer but Cancel, with whether its owner's page showed the whole of it, as an inline question was last
    /// drawn ([`Prompt::note_in_view`]). A key gives an answer only once a `true` has been on screen (R-930QX). One
    /// snapshot per answer, so that one answer scrolling into view never makes another wait for a frame.
    in_view: Vec<(FocusHandle, ActionFrame<bool>)>,
    /// The anchored question's first host-value line's scroll state, which Page Up, Page Down, Home and End move from
    /// a focused answer. Kept here because the line is rebuilt on every draw.
    text_scroll: ScrollHandle,
}

/// How an open question is drawn, which decides its look and, inline, that it returns focus itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
    /// In the dialog frame over a veil ([`ask`]).
    Centered,
    /// On the floating surface beside its anchor ([`ask_anchored`]).
    Anchored,
    /// Inside its owner's surface, which draws it ([`ask_inline`], [`ask_inline_returning_to`] and
    /// [`ask_inline_fallible`]).
    /// The prompt itself returns focus because it is part of its owner's surface.
    Inline,
}

impl Shown {
    /// The call that asks a question this way, which is how a feature author knows the presentation: for messages.
    fn asked_through(self) -> &'static str {
        match self {
            Shown::Centered => "prompt::ask, prompt::ask_rewordable or prompt::ask_fallible",
            Shown::Anchored => "prompt::ask_anchored",
            Shown::Inline => "prompt::ask_inline or prompt::ask_inline_fallible",
        }
    }
}

/// Which answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Which {
    Confirm,
    Cancel,
    /// The extra answer at this index ([`Question::alternative`]).
    Alternative(usize),
}

impl<T: Clone + 'static> Prompt<T> {
    /// Both copies of Cancel belong to this question. Only their placement,
    /// help and focus differ between the original row and a second surface.
    fn cancel_button(&self, id: &'static str, help: HoverHelp) -> Button {
        let cancel = &self.question.cancel;
        Button::new(id, cancel.label.clone(), help, Role::Button)
            .tier(cancel.tier)
            .discards(cancel.discards)
            .busy(self.in_flight)
    }

    /// Classify the question for both Cancel surfaces (R-HHRNV).
    fn destructive(&self) -> bool {
        self.question.confirm.tier.is_destructive()
            || self
                .question
                .alternatives
                .iter()
                .any(|answer| answer.tier.is_destructive())
    }

    /// Where `which`'s action is kept: `None` for Cancel, which has none, and for an index past the extra answers.
    fn action_of(&mut self, which: Which) -> Option<&mut Option<Action<T>>> {
        match which {
            Which::Confirm => Some(&mut self.on_confirm),
            Which::Alternative(index) => self.on_alternatives.get_mut(index),
            Which::Cancel => None,
        }
    }

    /// Run `which`, if no answer has run yet and no attempt is in flight: close the question (returning focus to its
    /// opener), then, for Confirm or an extra answer, hand the frozen value to its action. A fallible answer instead
    /// starts an attempt and leaves the question open, frozen, until the attempt settles. Every answer but Cancel does
    /// nothing until the current wording, the first one and a refusal's reason included, has been shown (R-45WFZ), and
    /// a click must also have begun after that frame, since it runs on its release and may have been held through a
    /// change of the words. A key needs no such check: it acts as it goes down.
    /// `clicked` is the mark of the click that pressed the answer, `None` for a key.
    fn answer(
        &mut self,
        which: Which,
        clicked: Option<Mark>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A confirmation can beat the observer. A reword here leaves this press
        // behind the presentation guard even if the new button has the same label.
        if which == Which::Confirm {
            self.refresh_offer(window, cx);
        }
        let unseen = self.wording != self.drawn_wording
            || clicked.is_some()
                && self
                    .words_shown
                    .is_some_and(|shown| !focus::press_began_after(&shown, cx));
        let blocked = match which {
            Which::Confirm => {
                !self.question.confirm_enabled
                    || self.question.confirm.disabled_reason(cx).is_some()
            }
            Which::Alternative(index) => self
                .question
                .alternatives
                .get(index)
                .is_some_and(|answer| answer.disabled_reason(cx).is_some()),
            Which::Cancel => false,
        };
        if self.answered || self.in_flight || blocked || (which != Which::Cancel && unseen) {
            return;
        }
        self.clicked = clicked;
        if let Some(Some(Action::Fallible(action))) = self.action_of(which) {
            let action = action.clone();
            self.in_flight = true;
            self.reason = None;
            // Taken here, inside the press's own handling: the press itself is already counted (a key before any
            // binding, a click at its mouse-down), so only input after it reads as moving on.
            self.attempt_mark = Some(Mark::take(cx));
            cx.notify();
            let attempt = Attempt::new(cx.weak_entity(), window.window_handle());
            action(self.question.frozen.clone(), attempt, window, cx);
            return;
        }
        self.answered = true;
        self.close(window, cx);
        let action = match self.action_of(which).and_then(Option::take) {
            Some(Action::Once(action)) => Some(action),
            // A fallible answer started its attempt above; Cancel and an index past the end have no action.
            Some(Action::Fallible(_)) | None => None,
        };
        if let Some(action) = action {
            action(self.question.frozen.clone(), window, cx);
        }
    }

    /// The in-flight attempt settled: closed on success (`reason` is `None`), or open again with the reason shown, and,
    /// centered, focus on Cancel unless the user has moved on since the press that started the attempt.
    fn settle(&mut self, reason: Option<Line>, window: &mut Window, cx: &mut Context<Self>) {
        // Only an attempt settles, and only while it is the one in flight: each settles once, and the next can start
        // only after the last has settled.
        self.in_flight = false;
        let attempt_mark = self.attempt_mark.take();
        match reason {
            Some(reason) => {
                self.failures += 1;
                // Until a frame shows the reason, the user still sees a busy question, and a key they press then may
                // reach a re-armed answer that kept focus. Counting the reason as new wording keeps every answer but
                // Cancel waiting for that frame (R-VMEW7).
                self.wording += 1;
                self.reason = Some((reason, self.wording));
                // The old host remove dialog sent focus to its Cancel after a refusal (`focus_remove_refusal` at
                // reference commit `24bc0580`), "so the refusal can be dismissed with Enter or Escape" rather than
                // Enter sending the refused action again; the same for either of its answers. Only for a user who has
                // not moved on since the press that started the attempt (R-HJR7J, R-53Q3V): the refusal is a result
                // that arrives later, and R-8E0C9's test applies to it as to any other. A press on the question itself
                // (its veil, its empty space, an Escape it held) counts too, although it leaves focus on the re-armed
                // answer, where Enter would resend: the maintainer chose the general rule over that special case
                // (2026-12-08). The focus coordinator judges the mark and keeps the move inside the question's layer,
                // so a question whose layer focus has left moves nothing either. An inline refusal leaves focus where
                // the user put it.
                if self.shown == Shown::Centered
                    && let Some(mark) = attempt_mark
                {
                    let cancel = self.cancel_focus.clone();
                    focus::focus_in_layer(&cancel, &mark, window, cx);
                }
            }
            None => {
                self.answered = true;
                self.close(window, cx);
            }
        }
        cx.notify();
    }

    /// Keep the announcement on the same element across spinner frames. Only a refusal allows a retry,
    /// so the failure count already names the attempt (R-GYPW2).
    fn progress(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<gpui::Stateful<gpui::Div>> {
        self.in_flight.then(|| {
            // A Replace question can outlive the row drawing it. Keep the turn only across
            // consecutive frames that show progress in an active window, even if the row
            // scrolls away and the prompt itself never gets another render.
            let step = if ticker::is_active(window, cx) {
                window
                    .use_keyed_state(("prompt-spinner", cx.entity_id()), cx, |window, cx| {
                        Spinner::start(window, cx)
                    })
                    .read(cx)
                    .step(cx)
            } else {
                0
            };
            let ink = theme::color(theme::palette(cx).fg_1);
            // The sidebar can measure a hidden row, keeping keyed state alive even
            // when the label leaves the accessibility tree. Only paint spends the
            // announcement. Later frames keep the words readable wherever the
            // question moves (R-1QBY8).
            let attempt = self.failures;
            let live = window.is_a11y_active() && self.announced_progress.get() != Some(attempt);
            let text = HostSentence::new(("prompt-progress-text", attempt)).text("Working…");
            let mark = live.then(|| {
                let announced = self.announced_progress.clone();
                canvas(
                    |_, _, _| (),
                    move |_, (), _, _| announced.set(Some(attempt)),
                )
                .absolute()
                .size_0()
            });
            div()
                .id("prompt-progress")
                .debug_selector(|| "prompt-progress".into())
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(metrics::TEXT_SM)
                .text_color(ink)
                .child(spinner_icon(step, px(12.), ink).debug_selector(|| "prompt-spinner".into()))
                .child(if live {
                    text.announced(Live::Polite)
                } else {
                    text
                })
                .children(mark)
        })
    }

    /// Why the last attempt failed, as the inline question draws it below its text and the centered one pinned above
    /// its answers: amber 12-pixel text, the old launcher's `.yolo-confirmation-error` (the centered question's look is
    /// a recorded deviation; see the module docs).
    ///
    /// A screen reader is told of it each time an answer fails (R-AMCX3). The same words on the same element are not
    /// read out again, and an answer refused inside its own press sets them again before a frame without them is drawn.
    /// So every failure has an element of its own.
    fn reason(&self, cx: &App) -> Option<gpui::Stateful<gpui::Div>> {
        let palette = theme::palette(cx);
        self.reason.clone().map(|(reason, _)| {
            div()
                .id(("prompt-refusal", self.failures))
                .debug_selector(|| "prompt-refusal".into())
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.warn_bright))
                .child(reason.sentence("prompt-reason").announced(Live::Polite))
        })
    }

    /// The question's link ([`Question::link`]), as every presentation draws it after the lines. It is in a row of its
    /// own so that it sits at the start of its line, as the announcements' link does, rather than stretched across the
    /// question's column with its words centered. Never busy: it is no answer, so an attempt in flight does not
    /// freeze it.
    fn link(&self) -> Option<gpui::Div> {
        self.question.link.as_ref().map(|link| {
            let url = link.url.clone();
            div().flex().child(
                Button::new(
                    "prompt-link",
                    link.label.clone(),
                    link.help.clone(),
                    Role::Link,
                )
                .tier(Tier::Link)
                .focus(&self.link_focus)
                .on_click(move |_, _, cx| cx.open_url(&url)),
            )
        })
    }

    /// Take the question down: close its layer, or, inline, stop drawing it and return focus to what held it when it
    /// opened, if focus is on one of its answers or its link, or a click ran the answer and the user has not moved on
    /// since.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(layer) = self.layer.take() {
            layers::close(layer, window, cx);
        }
        if self.shown == Shown::Inline {
            // Focus goes back only from an answer or the link that holds it (Escape on the link is Cancel), so it stays
            // wherever the user took it otherwise. The answer's own press or key is the action, so its mark is taken
            // now.
            let holds = std::iter::once(&self.cancel_focus)
                .chain(&self.alternative_focus)
                .chain([&self.confirm_focus, &self.link_focus])
                .any(|answer| answer.is_focused(window));
            // A click on an answer is an answer from inside the question wherever it left focus. The macOS click rule
            // focuses no button, and the press goes on to the owner's empty-space rule, which in a dialog that takes
            // focus there has put focus on the dialog: reading only `holds`, Keep editing on a Mac left focus on the
            // Templates dialog rather than in the name field. The click's own mark goes to the focus coordinator, which
            // refuses the move once the user has moved on since the click (a press elsewhere while the answer's
            // attempt ran), as it refuses any move for an action the user has left behind.
            let clicked = self.clicked.take();
            let mark = if holds { Some(Mark::take(cx)) } else { clicked };
            if let Some(mark) = mark
                && let Some(opener) = self.opener.as_ref().and_then(WeakFocusHandle::upgrade)
            {
                move_for_question(&opener, &mark, window, cx);
            }
            cx.notify();
        }
    }

    /// Take down, for each answer but Cancel, whether the frame being prepared shows the whole of it. Call it once the
    /// answers are prepainted: that is when the focus coordinator knows where this frame puts them.
    fn note_in_view(&mut self, window: &Window, cx: &App) {
        for (answer, frame) in &mut self.in_view {
            frame.capture(focus::wholly_in_view(answer, window, cx), (), window);
        }
    }

    /// Whether Enter or Space on this inline question's control `focused` must do nothing but scroll it into view
    /// (R-930QX). Cancel and the link give nothing away and must never wait for a frame, so for them only the last
    /// drawing counts, and any part of them in view is enough.
    fn holds_back(&self, focused: &FocusHandle, window: &Window, cx: &App) -> bool {
        match self.in_view.iter().find(|(answer, _)| answer == focused) {
            Some((_, frame)) => {
                let latest = frame.current();
                latest.as_ref().and_then(ShownAction::shown) != Some(&true)
            }
            None => focus::fully_clipped(focused, window, cx),
        }
    }

    /// The store and any feature-specific source invalidate the same offer the confirm press checks.
    fn observe_refresh<V: 'static>(
        source: &Entity<V>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Subscription {
        cx.observe_in(source, window, |prompt, _, window, cx| {
            prompt.refresh_offer(window, cx)
        })
    }

    /// A dismissed prompt can outlive its layer until the end of dispatch.
    fn refresh_offer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(refresh) = &self.question.refresh
            && !self.answered
            && !self.in_flight
            && self
                .layer
                .is_some_and(|layer| layers::is_open(layer, window, cx))
            && let Some(next) = refresh(&self.question.frozen, cx)
        {
            self.reword(next, window, cx);
        }
    }

    /// Show `question`'s words and act on its frozen value from now on ([`Open::reword`] has the contract): `false`,
    /// changing nothing, while an attempt is in flight. A closed question never gets here ([`Open::reword`]).
    fn reword(
        &mut self,
        mut question: Question<T>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // An attempt in flight was handed the old value; rewording under it would show one thing while that action
        // settles another, and its failure would arm answers the user never saw beside the reason.
        if self.in_flight {
            return false;
        }
        let open = &mut self.question;
        // The layer was opened with these (Enter's main action exists only for an enabled Confirm, and each extra
        // answer has its button and action), so a new question that differs in them would be drawn one way and
        // answered another.
        debug_assert_eq!(
            question.alternatives.len(),
            open.alternatives.len(),
            "a reword must keep the question's extra answers"
        );
        debug_assert_eq!(
            question.confirm_enabled, open.confirm_enabled,
            "a reword must keep whether Confirm is enabled"
        );
        self.body = question
            .body
            .take()
            .map(|build| build(&question.frozen, window, cx));
        open.title = question.title;
        open.summary = question.summary;
        open.top_band = question.top_band;
        open.lines = question.lines;
        open.confirm.label = question.confirm.label;
        open.confirm.help = question.confirm.help;
        // Live vetoes belong to the targets the button currently authorizes.
        open.confirm.disabled_reason = question.confirm.disabled_reason;
        open.refresh = question.refresh;
        open.frozen = question.frozen;
        self.wording += 1;
        cx.notify();
        true
    }

    /// Ring the question itself on return when Cancel discards writing. The question can have no body,
    /// and the anchored presentation has no visible title either. Keep the stop outside the scrolling
    /// content so the full ring stays visible even in a short window.
    fn with_return_stop(
        &self,
        content: impl IntoElement,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Some(target) = &self.neutral_return else {
            return content.into_any_element();
        };
        components::return_stop(
            div().id("prompt-return").flex().flex_col().child(content),
            "prompt-return",
            target,
            Role::Group,
            self.question.title.accessible_text(),
            components::Ring {
                radius: metrics::RADIUS_MD,
                ..Default::default()
            },
            window,
            cx,
        )
        .into_any_element()
    }
}

/// What a screen reader calls the scroll stop of a centered question's refusal.
const REASON_STOP: &str = "Error details";

impl<T: Clone + 'static> Render for Prompt<T> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let progress = self.progress(window, cx);
        let palette = theme::palette(cx);
        if self.shown == Shown::Inline && self.answered {
            return div().into_any_element();
        }
        // The words count as seen once the frame drawing them is on screen, not once they render: GPUI draws a dirty
        // window before it handles a key and shows that frame only at the next frame, so a key queued behind a reword
        // would otherwise confirm words never shown. Next-frame callbacks run right before a frame is shown, with no
        // input between, and a pending one asks for a frame, so the guard never outlives the next frame. Each clears
        // only the wording its own frame drew, since a later reword may have come since.
        if self.drawn_wording != self.wording {
            let (drawn, prompt) = (self.wording, cx.weak_entity());
            when_shown(window, move |_, cx| {
                let _ = prompt.update(cx, |prompt, cx| {
                    if prompt.drawn_wording < drawn {
                        // An inline owner can keep its form still until this refusal appears.
                        // Wake it on the first frame that releases the form, even if settling
                        // the attempt and drawing the error took place in separate updates.
                        if prompt.shown == Shown::Inline
                            && prompt.reason.as_ref().is_some_and(|(_, first)| {
                                prompt.drawn_wording < *first && *first <= drawn
                            })
                        {
                            cx.notify();
                        }
                        prompt.drawn_wording = drawn;
                        prompt.words_shown = Some(Mark::take(cx));
                    }
                });
            });
        }
        let busy = self.in_flight;
        let question = &self.question;
        let answer = |which: Which, cx: &mut Context<Self>| {
            let prompt: WeakEntity<Self> = cx.weak_entity();
            move |event: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                // A button hands Enter and Space here too, as GPUI's default click, which is a keyboard one; anything
                // else is the pointer's.
                let clicked = (!event.is_keyboard()).then(|| Mark::take(cx));
                // The prompt may already be gone (answered and closed); then there is nothing to answer.
                let _ = prompt.update(cx, |prompt, cx| prompt.answer(which, clicked, window, cx));
            }
        };
        let cancel = self
            .cancel_button("prompt-cancel", question.cancel.help.clone())
            .focus(&self.cancel_focus)
            .on_click(answer(Which::Cancel, cx));
        // A greyed answer says why in its name too ([`unavailable_name`] has the reason).
        let named =
            |button: Button, label: &SharedString, reason: Option<&'static str>| match reason {
                Some(reason) => button.accessible_name(unavailable_name(label, reason)),
                None => button,
            };
        let confirm_reason = question.confirm.disabled_reason(cx);
        let confirm = Button::new(
            "prompt-confirm",
            question.confirm.label.clone(),
            confirm_reason.map_or_else(|| question.confirm.help.clone(), HoverHelp::tooltip),
            Role::Button,
        )
        .tier(question.confirm.tier)
        .discards(question.confirm.discards)
        .disabled(!question.confirm_enabled || confirm_reason.is_some())
        .busy(busy)
        .focus(&self.confirm_focus)
        .on_click(answer(Which::Confirm, cx));
        let confirm = named(confirm, &question.confirm.label, confirm_reason);
        // The extra answers sit between Cancel and Confirm, in the order added, in reading order and in Tab's order.
        let alternatives = question
            .alternatives
            .iter()
            .zip(&self.alternative_focus)
            .enumerate()
            .map(|(index, (alternative, focus))| {
                let reason = alternative.disabled_reason(cx);
                let button = Button::new(
                    SharedString::from(format!("prompt-alternative-{index}")),
                    alternative.label.clone(),
                    reason.map_or_else(|| alternative.help.clone(), HoverHelp::tooltip),
                    Role::Button,
                )
                .tier(alternative.tier)
                .discards(alternative.discards)
                .disabled(reason.is_some())
                .busy(busy)
                .focus(focus)
                .on_click(answer(Which::Alternative(index), cx));
                named(button, &alternative.label, reason)
            });
        // Give Cancel and the alternatives the same Tab reach as the dangerous answer.
        // Otherwise Tab can leave Delete selected when the user meant to back out.
        let destructive = self.destructive();
        let answers: Vec<Button> = std::iter::once(cancel)
            .chain(alternatives)
            .chain(std::iter::once(confirm))
            // The second click of a double-click was aimed at whatever the first one hit, which may be the control that
            // raised this question or the answer to the one before it. Cancel ignores it too, so that the question
            // stays up to be read (R-45WFZ).
            .map(|answer| {
                answer
                    .destructive_question(destructive)
                    .first_click_only(true)
            })
            .collect();
        if self.shown == Shown::Inline {
            let answers = answers.into_iter().map(Button::help_below).collect();
            return inline(self, answers, progress, cx);
        }
        if self.shown == Shown::Anchored {
            // `.session-row-menu-panel.menu-prompt` and `.confirm-consequence`: 8 pixels of padding, 6 between
            // lines, 12-pixel amber prose, and the answers right-aligned 8 pixels apart (`.dialog-actions`).
            let lines: Vec<Line> = question
                .summary
                .iter()
                .chain(&question.lines)
                .cloned()
                .collect();
            let keyed = lines
                .iter()
                .position(|line| matches!(line, Line::Sentence(_)));
            // Capped at `ANCHORED_TEXT_MAX_HEIGHT`: only lines naming a host value give up height, and scroll.
            let text = div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .max_h(px(ANCHORED_TEXT_MAX_HEIGHT))
                .children(lines.into_iter().enumerate().map(|(index, line)| {
                    match line {
                        Line::App(_) => div().flex_none().child(own_line(line)).into_any_element(),
                        Line::Sentence(_) => div()
                            .id(("prompt-line", index))
                            .min_h_0()
                            .overflow_y_scroll()
                            .when(keyed == Some(index), |line| {
                                line.track_scroll(&self.text_scroll)
                            })
                            .child(line)
                            .into_any_element(),
                    }
                }));
            let card = layers::surface(cx)
                .id("prompt")
                .debug_selector(|| "prompt".into())
                .role(Role::Dialog)
                .aria_label(question.title.accessible_text())
                .flex()
                .flex_col()
                .gap(px(6.))
                .p(px(8.))
                .max_w(px(ANCHORED_MAX_WIDTH))
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.warn_bright))
                .child(text)
                .children(self.link())
                .child(
                    div()
                        .debug_selector(|| "prompt-answers".into())
                        .flex()
                        .flex_wrap()
                        .justify_end()
                        .gap(px(8.))
                        .children(answers.into_iter().map(Button::help_below)),
                );
            return self.with_return_stop(
                scroll_from_controls(card, &self.text_scroll),
                window,
                cx,
            );
        }
        let body = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .text_color(theme::color(palette.fg_0))
            .children(body_lines(&question.lines))
            .children(self.link())
            .children(self.body.clone());
        let mut frame = DialogFrame::new("prompt", question.title.clone(), body, answers);
        if let Some(progress) = progress {
            // Pin the short line above the answers without adding the notices' scroll stop (R-73S9R).
            frame = frame.footer_band(progress, false);
        }
        if let Some(reason) = self.reason(cx) {
            // A long reason (a helm's own words) scrolls in its region, from the keyboard too, and leaves the answers
            // in view.
            frame = frame.notices(reason).notices_stop(REASON_STOP);
        }
        if let Some(summary) = &question.summary {
            frame = frame.summary(summary.clone());
        }
        if !question.top_band.is_empty() {
            // As in the body, each line is readable on its own. A reword can happen on every listing update,
            // so making the band a live region would interrupt someone reading the rows (R-AMCX3).
            frame = frame.top_band(
                div()
                    .id("prompt-top-band")
                    .debug_selector(|| "prompt-top-band".into())
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .px(metrics::DIALOG_PAD.1)
                    .py(px(8.))
                    .border_b_1()
                    .border_color(theme::color(palette.warn_border))
                    .bg(theme::color(palette.warn_bg))
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.warn_bright))
                    .children(body_lines(&question.top_band)),
            );
        }
        if let Some(tile) = &question.tile {
            frame = frame.tile(tile(window, cx));
        }
        if let Some(note) = &question.note {
            frame = frame.note(note.clone());
        }
        if let Some(width) = question.width {
            frame = frame.width(width);
        }
        if let Some(label) = &question.scroll_stop {
            frame = frame.scroll_stop(label.clone());
        }
        self.with_return_stop(frame, window, cx)
    }
}

/// Run `shown` at the next frame GPUI shows: by then the frame drawn now is on screen, or, when it was drawn early to
/// handle a key, it goes up right after the callback, with no input dispatched in between, unless the window changed
/// since that draw: GPUI runs these callbacks before it redraws a dirty window, and the redraw goes up in its place. A
/// caller that must know the very frame went up checks what it drew against what a draw now would give. A pending
/// callback asks for that frame. This is the presentation signal for questions, menu focus changes, action snapshots
/// and link displays.
///
/// `shown` gets the window because some of what a frame shows is known only once all of it is drawn: a link display
/// cannot tell while it paints whether a layer above will cover it (`terminal::disclosure::witnessed`).
#[allow(
    clippy::disallowed_methods,
    reason = "a one-shot visibility check for user input, with no redraws scheduled over time"
)]
pub(crate) fn when_shown(window: &Window, shown: impl FnOnce(&mut Window, &mut App) + 'static) {
    window.on_next_frame(shown);
}

/// A control's action data for one render. GPUI can draw a dirty window just to dispatch a key, so a handler may
/// already be installed before anyone sees what it authorizes. Keep the snapshot with the handler and use it only
/// once the window has had a chance to present it.
pub(crate) struct ShownAction<T>(Rc<ActionData<T>>);

struct ActionData<T> {
    value: T,
    /// The user's input as of the frame that first showed the value, `None` until then.
    shown: Cell<Option<Mark>>,
}

impl<T> Clone for ShownAction<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> ShownAction<T> {
    /// The action data after presentation. A rejected press is never replayed when the frame appears.
    pub(crate) fn shown(&self) -> Option<&T> {
        self.0.shown.get().map(|_| &self.0.value)
    }

    /// The action data, if the press being handled also began after presentation ([`focus::press_began_after`]). For a
    /// control whose action can change under a held mouse button: a click runs when the button comes up, by which time
    /// the frame with the new action may be on screen. Call it from the control's own handler.
    pub(crate) fn shown_before_press(&self, cx: &App) -> Option<&T> {
        let shown = self.0.shown.get()?;
        focus::press_began_after(&shown, cx).then_some(&self.0.value)
    }
}

/// Keep a single action snapshot per drawing site. Using the same data across unrelated redraws avoids an extra
/// frame request and keeps a key pressed during such a redraw eligible to act. An inline question keeps one per answer
/// for whether that answer is wholly in view ([`Prompt::note_in_view`]).
pub(crate) struct ActionFrame<T, Offer = ()>(Option<(ShownAction<T>, Offer)>);

impl<T, Offer> Default for ActionFrame<T, Offer> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T: PartialEq + 'static, Offer: PartialEq> ActionFrame<T, Offer> {
    /// Supply the snapshot to this frame's handlers. The site's commands must also have the same offer before an
    /// already shown snapshot can be reused. A command that was unavailable may become ready on a keyboard redraw.
    pub(crate) fn capture(&mut self, data: T, offer: Offer, window: &Window) -> ShownAction<T> {
        self.capture_with(data, offer, PartialEq::eq, window)
    }
}

impl<T: 'static, Offer: PartialEq> ActionFrame<T, Offer> {
    /// Reuse the earlier snapshot when the offer and everything the press depends on still match.
    /// A match keeps the *old payload*, including fields `same` ignores. A handler must never use
    /// those fields to decide what the user agreed to or what to send.
    pub(crate) fn capture_with(
        &mut self,
        data: T,
        offer: Offer,
        same: impl FnOnce(&T, &T) -> bool,
        window: &Window,
    ) -> ShownAction<T> {
        if let Some((last, offered)) = &self.0
            && *offered == offer
            && same(&last.0.value, &data)
        {
            return last.clone();
        }
        let action = ShownAction(Rc::new(ActionData {
            value: data,
            shown: Cell::new(None),
        }));
        let drawn = action.clone();
        when_shown(window, move |_, cx| drawn.0.shown.set(Some(Mark::take(cx))));
        self.0 = Some((action.clone(), offer));
        action
    }

    /// A shortcut with no element of its own can use the current control's snapshot if it has been presented.
    pub(crate) fn current(&self) -> Option<ShownAction<T>> {
        self.0.as_ref().map(|(action, _)| action.clone())
    }

    /// The site draws no actions. Clear the snapshot so a shortcut has nothing to activate.
    pub(crate) fn clear(&mut self) {
        self.0 = None;
    }
}

/// One of a question's lines, drawn so that a screen reader gets it too (R-R6TZG): it is often the warning about what
/// the answer destroys. The id of a line in the app's own words is made of the words, never of the line's place
/// (R-SAMRN), so one question must not say the same line twice.
fn own_line(line: Line) -> HostSentence {
    let id = (ElementId::from("prompt-line"), line.accessible_text());
    line.sentence(id)
}

/// The lines of a centered or an inline question. An anchored one draws its own, since there some of them scroll.
fn body_lines(lines: &[Line]) -> Vec<AnyElement> {
    lines
        .iter()
        .cloned()
        .map(|line| div().child(own_line(line)).into_any_element())
        .collect()
}

/// An inline question, as [`ask_inline`] draws it: the title, the summary and the lines, its link if it has one
/// ([`Question::link`]), the running attempt's progress or the reason it failed (amber, as the old launcher's
/// `.yolo-confirmation-error` was), then the answers right-aligned 8 pixels apart, in the plain or loud look (see the
/// module docs). Escape inside it, the link included, is Cancel, and is taken even while an attempt is in flight (then
/// it does nothing), so it never reaches the owning dialog.
///
/// Its owner's page may scroll and leave focus on an answer that is partly or wholly out of view. R-930QX says which
/// presses of Enter and Space then only bring it back. It works for every question inside a [`focus::scroll_region`]
/// without its owner's doing: an element drawn after the answers notes on every draw, scrolling alone included, which of
/// them are wholly in view ([`Prompt::note_in_view`]), and a key is stopped here before the answer's button sees it.
/// The session list scrolls its rows itself (R-7XZJY), so the coordinator knows of no region around a question on a row,
/// and the list has a check of its own ([`crate::session_list::replace_yolo`]).
fn inline<T: Clone + 'static>(
    prompt: &Prompt<T>,
    answers: Vec<Button>,
    progress: Option<gpui::Stateful<gpui::Div>>,
    cx: &mut Context<Prompt<T>>,
) -> gpui::AnyElement {
    let palette = theme::palette(cx);
    let question = &prompt.question;
    let loud = question.loud;
    let reason = prompt.reason(cx);
    let drawn = cx.weak_entity();
    let note_in_view = canvas(
        move |_, window, cx| {
            let _ = drawn.update(cx, |prompt, cx| prompt.note_in_view(window, cx));
        },
        |_, _, _, _| {},
    );
    let element = div()
        .id("prompt")
        .debug_selector(|| "prompt".into())
        // The old blocks' roles: `alertdialog` for the YOLO question, `status` for the leave question.
        .role(if loud {
            Role::AlertDialog
        } else {
            Role::Status
        })
        .aria_label(question.title.accessible_text())
        // Capture, to get there before the focused button's own Enter and Space.
        .capture_key_down(cx.listener(|prompt, event, window, cx| {
            if components::activates_a_button(event)
                && let Some(focused) = window.focused(cx)
                && prompt.holds_back(&focused, window, cx)
            {
                cx.stop_propagation();
                focus::reveal_control(&focused, window, cx);
            }
        }))
        .on_action(cx.listener(|prompt, _: &Dismiss, window, cx| {
            prompt.answer(Which::Cancel, None, window, cx)
        }))
        .flex()
        .flex_col()
        .text_color(theme::color(palette.fg_0))
        .child(div().child(question.title.clone()).when(loud, |heading| {
            heading
                .text_color(theme::color(palette.danger))
                .font_weight(FontWeight::BOLD)
        }))
        .children(question.summary.clone().map(|summary| {
            div()
                .when(loud, |summary| summary.font_weight(FontWeight::SEMIBOLD))
                .child(summary.sentence("prompt-summary"))
        }))
        .children(body_lines(&question.lines))
        .children(prompt.link())
        .children(progress)
        .children(reason)
        .child(
            div()
                .debug_selector(|| "prompt-answers".into())
                .flex()
                .flex_wrap()
                .justify_end()
                .gap(px(8.))
                .children(answers),
        )
        // After the answers, whose places it reads. It takes no room and paints nothing.
        .child(note_in_view.absolute().size_0());
    if loud {
        // `.yolo-confirmation`: a 2-pixel red edge on a 14% red wash, 10 by 12 pixels of padding, 6 between lines.
        element
            .gap(px(6.))
            .py(px(10.))
            .px(px(12.))
            .text_size(px(LOUD_TEXT_SIZE))
            .line_height(px(LOUD_LINE_HEIGHT))
            .bg(theme::color(palette.danger_wash))
            .border_2()
            .border_color(theme::color(palette.danger))
            .rounded(metrics::RADIUS_MD)
            .into_any_element()
    } else {
        // `.templates-departure`: 10 pixels between the question and its answers, 13-pixel text at 1.5.
        element
            .gap(px(10.))
            .text_size(metrics::TEXT_MD)
            .line_height(px(INLINE_LINE_HEIGHT))
            .into_any_element()
    }
}

/// An open question, for tests to answer it the way its buttons do.
#[cfg(test)]
pub(crate) struct Asked<T: 'static> {
    pub layer: LayerId,
    prompt: gpui::Entity<Prompt<T>>,
}

#[cfg(test)]
impl<T: Clone + 'static> Asked<T> {
    /// Press Confirm, as its button does for a key ([`press`]).
    pub fn confirm(&self, window: &mut Window, cx: &mut App) {
        press(&self.prompt, Which::Confirm, window, cx);
    }

    /// Press Cancel, as its button does for a key ([`press`]).
    pub fn cancel(&self, window: &mut Window, cx: &mut App) {
        press(&self.prompt, Which::Cancel, window, cx);
    }

    /// Press the extra answer at `index`, as its button does for a key ([`press`]).
    pub fn alternative(&self, index: usize, window: &mut Window, cx: &mut App) {
        press(&self.prompt, Which::Alternative(index), window, cx);
    }
}

/// Press an answer as its button does for a key. An inline question then
/// returns focus only if focus is on one of its answers ([`Prompt::close`]).
#[cfg(test)]
fn press<T: Clone + 'static>(
    prompt: &Entity<Prompt<T>>,
    which: Which,
    window: &mut Window,
    cx: &mut App,
) {
    prompt.update(cx, |prompt, cx| prompt.answer(which, None, window, cx));
}

/// A question its owner draws inside its own surface ([`ask_inline`]). The owner keeps it and draws it as a child where
/// its rule puts it (`.child(question.clone())`) for as long as it wants the question shown; once answered it draws
/// nothing, so an owner may drop it lazily. Dropping it, or no longer drawing it, takes it away unanswered.
pub struct Inline<T: 'static> {
    prompt: Entity<Prompt<T>>,
}

impl<T: 'static> Clone for Inline<T> {
    fn clone(&self) -> Self {
        Inline {
            prompt: self.prompt.clone(),
        }
    }
}

impl<T: Clone + 'static> Inline<T> {
    /// Keep an answer's value in step with a live warning drawn by the owner in this same frame. The existing
    /// presentation check admits the new value. An accepted answer holds its own copy, and Cancel can still run.
    /// Fields used by the prompt's own text or body stay fixed.
    pub(crate) fn refresh_value(&self, value: T, cx: &mut App)
    where
        T: PartialEq,
    {
        self.prompt.update(cx, |prompt, _| {
            if !prompt.answered && !prompt.in_flight && prompt.question.frozen != value {
                prompt.question.frozen = value;
                prompt.wording += 1;
            }
        });
    }

    /// Hold every answer but Cancel until the next frame is on screen, as a change of the question's words does
    /// (R-45WFZ). For an owner that has just put something beside the question which the user has to see before an answer
    /// counts: an answer pressed too early then leaves the question up, where running its action would have closed it.
    /// An answer already in flight has its own copy of what was shown, and is not held.
    pub(crate) fn wait_for_frame(&self, cx: &mut App) {
        self.prompt.update(cx, |prompt, cx| {
            if !prompt.answered && !prompt.in_flight {
                prompt.wording += 1;
                cx.notify();
            }
        });
    }

    /// Whether it is still open: no answer has run (Cancel included), and no fallible answer has succeeded. An owner
    /// reads it to stop drawing the question's place once it closes, to prune finished questions, and to refuse what
    /// R-DEXZZ refuses while a question is open (an open lifecycle confirmation refuses another lifecycle action).
    ///
    /// An owner may read it while drawing. Closing notifies the question's own entity, and GPUI redraws every view
    /// drawn above a view that notifies, cached or not, so an owner that draws the question sees it close in its next
    /// frame. A view that reads it without drawing the question (a menu that turns Delete off) sees it close only
    /// because every uncached view redraws with the window, and no view is cached in production (`cache.rs`); a cached
    /// one would have to observe the question's entity. Dropping the question, or no longer drawing it, takes it away
    /// unanswered without closing it, so it stays `true` for any clone the owner still holds.
    pub fn is_open(&self, cx: &App) -> bool {
        !self.prompt.read(cx).answered
    }

    /// Keep controls outside the question in sync with a fallible answer.
    /// Waiting for closure alone misses the busy state and a failed attempt.
    pub(crate) fn observe<O: 'static>(
        &self,
        cx: &mut Context<O>,
        changed: impl Fn(&mut O, &mut Context<O>) + 'static,
    ) -> gpui::Subscription {
        // Spinner ticks redraw this prompt. They must not also refresh the chat editor's
        // lock and voice notices. Count failures to catch a refusal within the same update.
        let state = |p: &Prompt<T>| (p.answered, p.in_flight, p.failures);
        let mut previous = state(self.prompt.read(cx));
        cx.observe(&self.prompt, move |owner, prompt, cx| {
            let current = state(prompt.read(cx));
            if previous != current {
                previous = current;
                changed(owner, cx);
            }
        })
    }

    /// Run `then` once, when the question closes by an answer (Cancel included). It runs after the question has given
    /// focus back and before the next frame, so an owner whose control is gone by then can name where focus goes
    /// instead (R-RW94D). A question that is dropped unanswered never runs it.
    pub(crate) fn on_answered<O: 'static>(
        &self,
        cx: &mut Context<O>,
        then: impl FnOnce(&mut O, &mut Context<O>) + 'static,
    ) {
        let mut then = Some(then);
        cx.observe(&self.prompt, move |owner, prompt, cx| {
            if prompt.read(cx).answered
                && let Some(then) = then.take()
            {
                then(owner, cx);
            }
        })
        .detach();
    }

    /// Whether an answer whose action can fail has an attempt in flight ([`Question::fallible_alternative`]): while it
    /// does, the owner's dismissal hook answers [`Dismissal::Stay`](crate::layers::Dismissal::Stay), so the owner does
    /// not close under the running action.
    pub fn in_flight(&self, cx: &App) -> bool {
        self.prompt.read(cx).in_flight
    }

    /// A failed attempt has settled, but the user still sees the busy question. The owner
    /// can keep edits on hold for that interval. Cancel already works and ends the hold.
    pub(crate) fn refusal_unseen(&self, cx: &App) -> bool {
        let prompt = self.prompt.read(cx);
        !prompt.answered
            && prompt
                .reason
                .as_ref()
                .is_some_and(|(_, first)| prompt.drawn_wording < *first)
    }

    /// Whether `handle` is one of this question's own controls: an answer (Cancel, Confirm or an extra one) or its
    /// link, the same set whose focus an answer returns from ([`Prompt::close`]). An owner asking a new question in
    /// place of an open one reads it to tell focus inside the question being replaced, which is about to go, from a
    /// control of its own, so it can carry the replaced question's return target forward instead.
    pub(crate) fn owns(&self, handle: &FocusHandle, cx: &App) -> bool {
        let prompt = self.prompt.read(cx);
        std::iter::once(&prompt.cancel_focus)
            .chain(&prompt.alternative_focus)
            .chain([&prompt.confirm_focus, &prompt.link_focus])
            .any(|own| own == handle)
    }

    /// Cancel's focus handle, for an owner that has to scroll its page to the question ([`focus::reveal_control`]).
    pub(crate) fn cancel_handle(&self, cx: &App) -> FocusHandle {
        self.prompt.read(cx).cancel_focus.clone()
    }

    /// Press Confirm, as its button does for a key ([`press`]).
    #[cfg(test)]
    pub(crate) fn confirm(&self, window: &mut Window, cx: &mut App) {
        press(&self.prompt, Which::Confirm, window, cx);
    }

    /// A second surface can offer Cancel without drawing the question twice.
    /// Bind the press to this prompt, even if its owner later asks another
    /// question for the same session. The surface restores its own focus
    /// only when this press closed the question (R-CYFE7).
    pub(crate) fn cancel_button(
        &self,
        id: &'static str,
        help: HoverHelp,
        focus: &FocusHandle,
        available: impl Fn(&App) -> bool + 'static,
        cancelled: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> gpui::Div {
        let target = self.prompt.downgrade();
        let prompt = self.prompt.read(cx);
        let cancel = Rc::new(move |window: &mut Window, cx: &mut App| {
            if available(cx)
                && target
                    .update(cx, |prompt, cx| {
                        if prompt.answered {
                            return false;
                        }
                        prompt.answer(Which::Cancel, None, window, cx);
                        prompt.answered
                    })
                    .unwrap_or(false)
            {
                cancelled(window, cx);
            }
        });
        let click = cancel.clone();
        let button = prompt
            .cancel_button(id, help)
            .destructive_question(prompt.destructive())
            .first_click_only(true)
            .on_dark(true)
            .compact()
            .focus(focus)
            .on_click(move |_, window, cx| click(window, cx));
        // The second stop is outside the inline question's Dismiss handler.
        // Keep Escape local to this button, including during a host write (R-KB8RG).
        div()
            .flex_none()
            .on_action(move |_: &Dismiss, window, cx| {
                // A busy answer keeps focus. Put its help away here because
                // this press never reaches the window's handler (R-MJM9P).
                if layers::top_layer(window, cx).is_none() {
                    layers::dismiss_top(window, cx);
                }
                cancel(window, cx);
            })
            .child(button)
    }

    /// Press Cancel without drawing, as a keyboard activation would.
    #[cfg(test)]
    pub(crate) fn cancel(&self, window: &mut Window, cx: &mut App) {
        press(&self.prompt, Which::Cancel, window, cx);
    }

    /// Press the extra answer at `index`, as its button does for a key ([`press`]).
    #[cfg(test)]
    pub(crate) fn alternative(&self, index: usize, window: &mut Window, cx: &mut App) {
        press(&self.prompt, Which::Alternative(index), window, cx);
    }
}

impl<T: Clone + 'static> IntoElement for Inline<T> {
    type Element = <Entity<Prompt<T>> as IntoElement>::Element;

    fn into_element(self) -> Self::Element {
        self.prompt.into_element()
    }
}

/// Ask `question` as a dialog, unless the user has moved on since `mark` (then nothing opens). `on_confirm` runs at
/// most once, with the frozen value, if the user confirms. `subject`, if given, closes the question when it is gone.
pub fn ask<T: Clone + 'static>(
    question: Question<T>,
    subject: Option<Subject>,
    mark: &Mark,
    on_confirm: impl FnOnce(T, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    ask_rewordable(question, subject, mark, on_confirm, window, cx).map(|open| open.layer())
}

/// Ask `question` as a dialog, exactly as [`ask`] does, and hand back the open question so its asker can reword it in
/// place while it is open ([`Open::reword`]). For a question whose subject can change under it in a way R-G7ACS says
/// rewords the question rather than closing it: the bulk Stop and Delete question, whose targets' titles, hosts and
/// consequences the listing can change while the user reads it.
pub fn ask_rewordable<T: Clone + 'static>(
    question: Question<T>,
    subject: Option<Subject>,
    mark: &Mark,
    on_confirm: impl FnOnce(T, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Option<Open<T>> {
    ask_inner(
        question,
        Presentation::Centered,
        subject,
        mark,
        Action::Once(Box::new(on_confirm)),
        window,
        cx,
    )
    .map(|(layer, prompt)| Open {
        layer,
        prompt: prompt.downgrade(),
    })
}

/// A centered question opened by [`ask_rewordable`] or [`ask_fallible_rewordable`], which its asker keeps to reword it. Holding it keeps nothing open:
/// the question closes as any other does (an answer, Escape, its subject going), and the handle then rewords nothing.
pub struct Open<T: 'static> {
    layer: LayerId,
    prompt: WeakEntity<Prompt<T>>,
}

impl<T: Clone + 'static> Open<T> {
    /// The question's layer, to ask [`layers::is_open`] or to close it with [`layers::close`].
    pub fn layer(&self) -> LayerId {
        self.layer
    }

    /// Replace the open question's words and the value its answers act on with `question`'s, in place: its title, its
    /// summary, top band and lines, its body (built afresh from the new frozen value, as at asking), and the
    /// Confirm answer's label, help and live veto. The refresh check changes too, but it keeps observing the
    /// sources chosen at opening. From the next frame on the question shows the new words, and every answer acts on
    /// `question`'s frozen value: the confirming action passed when it was asked runs with it, and so do the extra
    /// answers' actions. Returns whether it did.
    ///
    /// Everything else stays as the question opened, and the rest of `question` is not read: the layer, Cancel, the
    /// extra answers and their actions, the link, Confirm's tier, whether Confirm is enabled, the empty-click rule,
    /// where closing returns focus, the tile, note, width and scroll stop, and a failed attempt's reason, which still
    /// says what the last press did. A debug build asserts that `question` has as many extra answers and the same
    /// Confirm enabled, since a question differing there would be drawn one way and answered another. Where focus
    /// starts is not read either: the question has started.
    ///
    /// Focus stays where it is. The answers keep their focus handles and the text's scroll stop its own, so an answer
    /// or the stop that held focus still holds it, and nothing closes, opens, moves or animates. A control inside the
    /// old body is gone with it, so focus on one goes to the closest control left, as for any control that goes away
    /// inside a dialog; no question asked this way has one. The answers other than Cancel wait again until the new words
    /// are on screen (R-45WFZ), and a mouse press that began before that frame gives none of them when it is released,
    /// since it was aimed at the old words. A Confirm tooltip already waiting or showing keeps its old help until it goes,
    /// as every tooltip keeps the words it began with.
    ///
    /// Nothing changes, and `false` comes back, once the question has closed (answered, cancelled, dismissed, its
    /// subject gone, or the connection reset; also from inside its own answer's action, which runs once it closed),
    /// and while one of its answers that can fail has an attempt in flight
    /// ([`Question::fallible_alternative`]): that attempt was handed the old value, and a reword under it would show
    /// one thing while the action settles another. [`layers::is_open`] tells the two apart. A closed question is never
    /// reopened here; an asker that still has something to ask asks it afresh. An answer that can fail must not reword
    /// its own question from inside its action: the question is open and being updated there, so the reword panics
    /// rather than returning `false`. No caller does this.
    pub fn reword(&self, question: Question<T>, window: &mut Window, cx: &mut App) -> bool {
        let Some(prompt) = self.prompt.upgrade() else {
            return false;
        };
        // The entity outlives its layer while its own answer's action runs (that action runs inside the prompt's
        // update, after the close), and updating it again from there would panic.
        if !layers::is_open(self.layer, window, cx) {
            return false;
        }
        prompt.update(cx, |prompt, cx| prompt.reword(question, window, cx))
    }
}

/// Ask `question` as a dialog, as [`ask`] does, with a confirming answer whose action can fail: the host remove
/// confirmation's Remove, which stays up through the helm's answer and shows its refusal. Pressing Confirm leaves the
/// question open with every answer frozen, and `on_confirm` runs with the frozen value and an [`Attempt`] it settles,
/// under the rules [`Question::fallible_alternative`] gives an extra answer, which a question asked this way may also
/// carry. A retry runs `on_confirm` again, with a new attempt.
///
/// `question` must be built with [`Question::keeps_focus_on_empty_click`]; without it nothing opens (its
/// [`Question::fallible_alternative`] says why). Escape and any other dismissal do nothing while an attempt is in
/// flight; `subject` going still closes the question, and the attempt's settling then does nothing.
pub fn ask_fallible<T: Clone + 'static>(
    question: Question<T>,
    subject: Option<Subject>,
    mark: &Mark,
    on_confirm: impl Fn(T, Attempt, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    ask_fallible_rewordable(question, subject, mark, on_confirm, window, cx)
        .map(|open| open.layer())
}

/// A fallible action can wait for evidence while Cancel remains available.
/// Keep the same layer and answer handlers when replacing the initial wording.
/// As with [`ask_fallible`], the question must opt into [`Question::keeps_focus_on_empty_click`] to open.
pub(crate) fn ask_fallible_rewordable<T: Clone + 'static>(
    question: Question<T>,
    subject: Option<Subject>,
    mark: &Mark,
    on_confirm: impl Fn(T, Attempt, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Option<Open<T>> {
    ask_inner(
        question,
        Presentation::Centered,
        subject,
        mark,
        Action::Fallible(Rc::new(on_confirm)),
        window,
        cx,
    )
    .map(|(layer, prompt)| Open {
        layer,
        prompt: prompt.downgrade(),
    })
}

/// Ask `question` beside the element `anchor` belongs to (a row's menu button, a header button), with the same rules
/// as [`ask`]. Nothing opens when the user has moved on since `mark` or the anchor is no longer drawn. It also closes
/// when the anchor goes, or on a press outside it, without answering.
pub fn ask_anchored<T: Clone + 'static>(
    question: Question<T>,
    anchor: Anchor,
    subject: Option<Subject>,
    mark: &Mark,
    on_confirm: impl FnOnce(T, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    ask_inner(
        question,
        Presentation::Anchored(anchor),
        subject,
        mark,
        Action::Once(Box::new(on_confirm)),
        window,
        cx,
    )
    .map(|(layer, _)| layer)
}

/// Ask `question` inside its owner's surface: the owner draws what this returns where its rule puts the question (the
/// launcher's body for the YOLO question, R-V6G9Y), from the next frame on.
/// Inside a dialog, focus moves to its starting answer once a frame has drawn it there, and the answer is scrolled into
/// view; on the page it moves at once, so a question the owner does not draw in the next frame loses focus to home. It
/// opens even when the user has moved on since `mark`, since it shows where it belongs; then it does not take focus,
/// and waits to be reached. `on_confirm` runs at most once, with the frozen value, if the user confirms. See the module
/// docs for focus, Escape and the looks.
///
/// [`Question::keeps_focus_on_empty_click`] and [`Question::returns_home_on_escape`] do not apply here, and a debug build
/// asserts neither is set (nor any of the centered-only options): an inline question's empty space
/// belongs to its owner's dialog, which has its own rule, and Escape on it keeps focus in that dialog, returning it as
/// any answer does. On the page, with no dialog open (a plain Replace's YOLO question), the same holds against the
/// page: Escape cancels and returns focus to what held it when the question opened, and a press on the question's empty
/// space is a press on the page's empty space, which sends focus home.
pub fn ask_inline<T: Clone + 'static>(
    question: Question<T>,
    mark: &Mark,
    on_confirm: impl FnOnce(T, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Inline<T> {
    let opener = window.focused(cx);
    ask_inline_inner(
        question,
        opener,
        mark,
        Action::Once(Box::new(on_confirm)),
        window,
        cx,
    )
}

/// Ask inline exactly as [`ask_inline`] does, except that an answer returns focus to `opener` rather than to whatever
/// is focused now (R-4F46F). For an owner whose idea of "where focus was before the question opened" (R-DK175) is not
/// the control focused at the call: a pre-press focus handle in a dialog whose empty space takes focus, which on macOS
/// is where a click on a button leaves it ([`focus::focus_as_the_press_began`]), or a carried-forward handle when
/// replacing an open inline question (Checkout Trash passes both). `None` stores no return target at all; it does not
/// fall back to the focused control.
///
/// This is not [`Question::returns_to`], which names a control to return to from a layer and stays refused on inline
/// questions (R-DQ0GN): the inline question keeps its own rule of returning focus only from an answer that holds it,
/// or after a click on one the user has not moved on from ([`Prompt::close`]).
pub fn ask_inline_returning_to<T: Clone + 'static>(
    question: Question<T>,
    opener: Option<FocusHandle>,
    mark: &Mark,
    on_confirm: impl FnOnce(T, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Inline<T> {
    ask_inline_inner(
        question,
        opener,
        mark,
        Action::Once(Box::new(on_confirm)),
        window,
        cx,
    )
}

/// Ask inline when the primary answer must finish a write before the question can close.
/// Confirm hands its action an [`Attempt`]. The answers stay frozen until it settles. A refusal appears inside the
/// question and leaves the current focus alone so the user can retry or choose another. The owner must defer its
/// own dismissal while [`Inline::in_flight`] is true, as it does for fallible alternatives.
/// Focus and presentation options follow [`ask_inline`].
pub fn ask_inline_fallible<T: Clone + 'static>(
    question: Question<T>,
    mark: &Mark,
    on_confirm: impl Fn(T, Attempt, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Inline<T> {
    let opener = window.focused(cx);
    ask_inline_inner(
        question,
        opener,
        mark,
        Action::Fallible(Rc::new(on_confirm)),
        window,
        cx,
    )
}

/// Every inline variant: remember `opener`, where an answer returns focus, before moving focus into the question.
/// [`ask_inline`] and [`ask_inline_fallible`] pass the control focused at the call; [`ask_inline_returning_to`] passes
/// its caller's. Building the prompt moves no focus, so reading the focused control before it is the same as after.
fn ask_inline_inner<T: Clone + 'static>(
    question: Question<T>,
    opener: Option<FocusHandle>,
    mark: &Mark,
    on_confirm: Action<T>,
    window: &mut Window,
    cx: &mut App,
) -> Inline<T> {
    let (prompt, start) = build(question, Shown::Inline, on_confirm, window, cx);
    layers::register_inline_question(&prompt.read(cx).cancel_focus.clone(), window, cx);
    prompt.update(cx, |prompt, _| {
        prompt.opener = opener.as_ref().map(FocusHandle::downgrade)
    });
    move_for_question(&start, mark, window, cx);
    Inline { prompt }
}

/// Move focus into or out of an inline question for the user's action at `mark`: inside the owner's dialog through
/// [`focus::focus_in_layer`], which waits for a starting answer not drawn yet and scrolls it into view, and on the
/// page, with no layer that holds focus open, through the page's own move. Both do nothing once the user has moved
/// on.
fn move_for_question(target: &FocusHandle, mark: &Mark, window: &mut Window, cx: &mut App) {
    if layers::focus_layer_open(window, cx) {
        focus::focus_in_layer(target, mark, window, cx);
    } else {
        focus::focus_control(target, mark, window, cx);
    }
}

/// [`ask_rewordable`] (and through it [`ask`]), [`ask_fallible`] or [`ask_anchored`], also handing back the prompt's
/// entity (for [`ask_rewordable`]'s handle and for tests). Refuses, opening nothing, a question with an answer that can
/// fail that its presentation may not carry ([`Question::may_fail_when`]).
fn ask_inner<T: Clone + 'static>(
    question: Question<T>,
    presentation: Presentation,
    subject: Option<Subject>,
    mark: &Mark,
    on_confirm: Action<T>,
    window: &mut Window,
    cx: &mut App,
) -> Option<(LayerId, gpui::Entity<Prompt<T>>)> {
    let shown = match presentation {
        Presentation::Centered => Shown::Centered,
        Presentation::Anchored(_) => Shown::Anchored,
    };
    let can_fail = std::iter::once(&on_confirm)
        .chain(&question.on_alternatives)
        .any(|action| matches!(action, Action::Fallible(_)));
    if can_fail && !question.may_fail_when(shown) {
        tracing::error!(
            "a question with an answer that can fail was asked through {}; only an inline question or a centered one \
             built with Question::keeps_focus_on_empty_click may carry one",
            shown.asked_through(),
        );
        return None;
    }
    let enabled = question.confirm_enabled;
    let keeps_focus_on_empty_click = question.keeps_focus_on_empty_click;
    let returns_to = question.returns_to.clone();
    let (prompt, start) = build(question, shown, on_confirm, window, cx);
    let weak = prompt.downgrade();
    let main_action: Option<layers::MainAction> = enabled.then(|| {
        let weak = weak.clone();
        Rc::new(move |window: &mut Window, cx: &mut App| {
            let _ = weak.update(cx, |prompt, cx| {
                prompt.answer(Which::Confirm, None, window, cx)
            });
        }) as layers::MainAction
    });
    // Every dismissal (Escape, a control routed through `layers::dismiss`) waits while an attempt is in flight, as the
    // answers do. Only a question that can fail gets the hook: no other is ever in flight, and its dismissals then
    // read nothing of the prompt.
    let on_dismiss: layers::DismissHook = Rc::new(move |_, cx| {
        if weak
            .upgrade()
            .is_some_and(|prompt| prompt.read(cx).in_flight)
        {
            Dismissal::Stay
        } else {
            Dismissal::Close
        }
    });
    let view = prompt.clone().into();
    let container = cx.focus_handle();
    let layer = match presentation {
        Presentation::Centered => layers::open_dialog(
            Dialog {
                view,
                container,
                start,
                subject,
                main_action,
                keeps_focus_on_empty_click,
                returns_to,
                on_dismiss: can_fail.then_some(on_dismiss),
                placement: layers::DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            mark,
            window,
            cx,
        ),
        Presentation::Anchored(anchor) => layers::open_anchored(
            AnchoredDialog {
                view,
                container,
                start,
                anchor,
                subject,
                main_action,
                keeps_focus_on_empty_click,
                returns_to,
            },
            mark,
            window,
            cx,
        ),
    }?;
    prompt.update(cx, |prompt, cx| {
        // Even a question that starts on Cancel may need a different destination on return (R-BTVHC).
        let target = prompt
            .neutral_return
            .as_ref()
            .unwrap_or(&prompt.cancel_focus);
        layers::set_safe_return(layer, target, window, cx);
        prompt.layer = Some(layer);
        // A stale menu click or a delayed refusal can open the question after
        // the push. Check once here as well as on subsequent notifications.
        prompt.refresh_offer(window, cx);
        if prompt.question.refresh.is_some() {
            if let Some(store) = crate::session::current_store(cx) {
                prompt
                    .refresh_subscriptions
                    .push(Prompt::observe_refresh(&store, window, cx));
            }
            if let Some(watch) = prompt.question.watch_refresh.take() {
                prompt.refresh_subscriptions.push(watch(window, cx));
            }
        }
    });
    Some((layer, prompt))
}

/// The open prompt for `question`, drawn as `shown`, with its answers' focus handles and its body built from the
/// frozen value, and the handle focus starts on.
fn build<T: Clone + 'static>(
    mut question: Question<T>,
    shown: Shown,
    on_confirm: Action<T>,
    window: &mut Window,
    cx: &mut App,
) -> (Entity<Prompt<T>>, FocusHandle) {
    // Every presentation passes here, so this is the one check: a question moved from one presentation to another, or
    // built by a helper shared between two, fails a debug build instead of silently losing its body or its tile.
    debug_assert!(
        question.ignored_by(shown).is_empty(),
        "a question was asked through {} with {}, which it ignores",
        shown.asked_through(),
        question.ignored_by(shown).join(", "),
    );
    let confirm_focus = cx.focus_handle().tab_stop(true);
    let cancel_focus = cx.focus_handle().tab_stop(true);
    let neutral_return =
        (shown != Shown::Inline && question.cancel.discards).then(|| cx.focus_handle());
    let link_focus = cx.focus_handle().tab_stop(true);
    let alternative_focus: Vec<FocusHandle> = question
        .alternatives
        .iter()
        .map(|_| cx.focus_handle().tab_stop(true))
        .collect();
    let in_view = alternative_focus
        .iter()
        .chain([&confirm_focus])
        .map(|answer| (answer.clone(), ActionFrame::default()))
        .collect();
    let on_alternatives = std::mem::take(&mut question.on_alternatives)
        .into_iter()
        .map(Some)
        .collect();
    // Built here, once, from the value the answers act on: what the body shows is fixed from the moment it opens (or,
    // later, is reworded).
    let body = question
        .body
        .take()
        .map(|build| build(&question.frozen, window, cx));
    let start = if question.starts_focus_on_cancel() {
        cancel_focus.clone()
    } else {
        confirm_focus.clone()
    };
    let prompt = cx.new(|_| Prompt {
        question,
        refresh_subscriptions: Vec::new(),
        on_confirm: Some(on_confirm),
        on_alternatives,
        layer: None,
        shown,
        body,
        answered: false,
        in_flight: false,
        announced_progress: Rc::default(),
        reason: None,
        failures: 0,
        opener: None,
        clicked: None,
        attempt_mark: None,
        wording: 1,
        drawn_wording: 0,
        words_shown: None,
        confirm_focus,
        cancel_focus,
        neutral_return,
        alternative_focus,
        link_focus,
        in_view,
        text_scroll: ScrollHandle::new(),
    });
    (prompt, start)
}

/// [`ask`] or [`ask_anchored`] for tests, shown as `presentation`: also returns the open question so a test can answer
/// it without drawing in between.
#[cfg(test)]
pub(crate) fn ask_for_test<T: Clone + 'static>(
    presentation: Presentation,
    question: Question<T>,
    subject: Option<Subject>,
    mark: &Mark,
    on_confirm: impl FnOnce(T, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Option<Asked<T>> {
    ask_inner(
        question,
        presentation,
        subject,
        mark,
        Action::Once(Box::new(on_confirm)),
        window,
        cx,
    )
    .map(|(layer, prompt)| Asked { layer, prompt })
}
