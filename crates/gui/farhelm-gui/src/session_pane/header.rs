//! The open session's top row and its lifecycle actions: Stop, Restart ▾, Replace ▾, Clone and Delete, at the right of
//! the row, with their questions anchored under their buttons and the split buttons' menus under their carets.
//!
//! `CONTRACT/session-view.md` (the session view's one top row, and the 650-pixel rule),
//! `CONTRACT/sessions-lifecycle.md` and `CONTRACT/keyboard-focus.md`. Ported from the old app's `.session-topbar` and
//! `.titlebar-actions` (`session_view.rs` and `app.css` at the reference commit). Here's the TLDR of the rules:
//!
//! - **The row.** A plain flex row, at least 30 pixels high, on `--bg-1`: a flexible left region that may shrink to
//!   nothing ([`TABS_SLOT`], where the terminal area's tab strip and open-tunnels pill go; the pill is the terminal's
//!   to draw, [`AttachedTerminal::tunnel_pill`](crate::terminal::attached::AttachedTerminal::tunnel_pill)), then the
//!   actions, which never shrink. The row never wraps; a pane too narrow for it clips it. R-57121's floor is a
//!   650-pixel pane, where every action stays fully visible and keyboard reachable.
//! - **Ordinary and condensed actions.** The ordinary look uses the same 26-pixel buttons as the marked sessions
//!   bar. When the actions, tab strip and any tunnel pill need more room than the pane has, the actions take the
//!   condensed look. Lifecycle buttons use 11-pixel labels on a 15-pixel line with no side padding. An environment
//!   session's Suspend or Resume keeps its former condensed padding and label size. The choice uses widths measured
//!   in the current frame ([`fit`]). The tab strip scrolls as needed and the tunnel pill keeps its floor.
//! - **The tab strip's floor beside a pill.** While a pill shows, the strip is at least 112 pixels wide, the old
//!   `min-width: 112px` ([`crate::terminal::set::STRIP_FLOOR_BESIDE_PILL`]), but only as far as the row has room: when
//!   the width the pill needs to stay whole and the chosen actions leave less, the strip gets what is left, down to
//!   nothing, and scrolls. The fit decides the floor as the row is laid out, and its module docs give the rule and why
//!   ([`fit`]); without a pill there is none.
//! - **The actions, in the old order.** Stop, Restart, Replace, Clone, Delete. Delete is in the danger tier, the
//!   rest neutral. Beside the longer Stop & suspend label the condensed split buttons keep their words and carets
//!   and give up their leading icons. The terminal area adds the text size group at the start of the actions.
//! - **Restart and Replace are split buttons** ([`Split`]): the main part performs the plain action, question included,
//!   and the caret beside it opens a menu of that action and its "with…" variant, which opens the launcher
//!   (`launcher::entry::open_restart_with`, `open_replace_with`). The menu ([`CaretMenu`]) is a popover below its
//!   caret that names the caret, so Escape or Tab closing it (as R-TB8SP asks of these menus alone) returns focus to
//!   where it was before the menu opened: the caret only if it held focus then (R-DK175). A choice that cannot run
//!   stays in the menu, greyed but focusable, with its reason as its description and help. When both choices are
//!   unavailable the muted caret still opens for those reasons unless the session is busy or the environment won't
//!   allow launch preparation. A custom agent that lost resumption adds an entry to Restart's menu that opens the
//!   setting (R-3TSBX). Clone opens the launcher too (`launcher::entry::open_clone`). Clone and the "with…"
//!   choices wait for a pending launch or host change. A session that couldn't restart even after the wait keeps
//!   its more specific Restart explanation. Clone, Restart and Replace stay focusable during a launcher wait.
//!   The launcher returns focus to what held it when it opened: Clone where the click focused it,
//!   or wherever closing the menu put focus back, since a chosen menu item closes the menu first (the caret only if it
//!   held focus before the menu opened). A caret menu's anchor is named for its session, so the menu closes when
//!   another session opens (a Delete from elsewhere, say).
//! - **Into the launcher from Hosts.** Clone, Restart with… and Replace with… are New handoffs: once the launcher has
//!   opened, the sidebar shows Sessions in place of the Hosts panel (`session_list::show_sessions`), so the session
//!   the launch makes appears where the user can see it, as the old app did (R-84SW3: "All or a host avatar returns to
//!   Sessions, as does an accepted quick-switcher pick or New handoff"; the GPUI migration's orchestrator counted these
//!   three as New handoffs on 2026-11-16; the interrupted card's Replace with…, which took the same path in the old
//!   app, is one too, applied by the sidebar-and-session-view area on 2026-11-17, `super::card`). A refused one leaves
//!   the panel as it was.
//! - **The row's code does the work.** The toolbar and each open caret menu capture their own
//!   [`SessionAvailability`]. A press has to pass both the shown-frame check and the live check for that command. Each
//!   action reads the open session's row as the session list reads it and calls the same `begin` and `confirm` the
//!   row's menu calls (`session_list::stop`, `replace`, `delete`), which hold each action's ask-or-send rule: the same
//!   questions, the same frozen preconditions, the same commands, the same pending lines and refusal words. Restart,
//!   which the old row menu never had, is `session_list::restart`. What is the header's own: where each question is
//!   anchored, and two decisions that differ from the row's because R-PWN9D and R-46TP5 say so: Delete asks even for a
//!   session with nothing alive (`delete::Asks::UnlessSkipped`), and Restart's button is greyed but focusable, its
//!   hover help saying why, when the session cannot resume ([`crate::components::Button::busy`]).
//! - **The Delete shortcut** is this Delete (R-X3S14): the main view hands it to [`SessionPane::header_action`]. On a
//!   Mac it goes through [`SessionPane::close_tab_or_delete`], which closes a shown shell tab instead, and right after
//!   one went asks even with questions skipped (`delete::Asks::Always`).
//! - **Exclusion.** While the session has any request in flight, or the YOLO question its Replace met or the
//!   interrupted card's Replace question is open, every action is unavailable, carets and Clone included, as the row's
//!   menu items are (`session_list::menu::refused`), and Restart and Replace also wait for a host change
//!   (`session_list::menu::launch_wait`). A pending Stop shows its spinner and "Stopping…" on the Stop button, and a
//!   pending Delete shows its progress in place of the actions until it settles (they come back with a refusal).
//!   While a question an action asked is open, its button reads as pressed and a click on it does nothing; a press
//!   anywhere else closes the question unanswered. The spending question after a goal inspection opens as a
//!   separate dialog. It can also come from the recovery card and starts on Cancel.
//! - **The open session by key.** Each action reads the session's row from the store by key, and the helm keeps the
//!   open session there even while a filter or the list's cap leaves it out of the list (`session_list::filters`,
//!   "The query names the open session"), so the actions work on a session the list does not show exactly as on a
//!   listed one. With no row at all (the moment before the helm answers the query that names a newly opened session,
//!   or a selected key that names no session), the row draws no actions, since there is nothing they could ask from.
//! - **Focus.** Each question returns focus home (the terminal) on Escape and to where it was on any other close, which
//!   is R-M8STH's "Escape cancels the header's Stop, Restart, Replace or Delete question and returns focus to the
//!   terminal" ([`crate::prompt::Question::returns_home_on_escape`]).
//! - **A retired containerized session** supports Delete only (`session_list::retired`), so its row draws Delete
//!   alone, with the ordinary question, and none of Stop, Restart, Replace, Clone or the terminal's text size controls
//!   (it has no terminal: `super::retired`); a press or shortcut that reaches another action for it does nothing.
//! - **A refused Delete** from the header or shortcut can ask once more through [`SessionPane::ask_delete_again`]
//!   when the helm offers an override. Skip session confirmations never skips that warning (R-HTBMC).
//! - **An environment session** (`session_list::environment`) gets its own control immediately left of Stop: Suspend,
//!   or Resume as the filled primary control while its environment is suspended or stopped, asking under itself when
//!   the host's activity says so, and while that is under way turning a spinner in its glyph's slot, named
//!   "Suspending…" or "Resuming…", at the same width, so the row still fits the 650-pixel floor. It is no [`Action`]
//!   ([`Control`] says why). While suspended or stopped, Stop, Restart and Replace are unavailable, and Clone and
//!   Delete stay (both wait while a Suspend or Resume runs). While it offers Resume, the Restart and Replace carets'
//!   "with…" choices stay available, because the launcher resumes the host before it sends the request. The provider
//!   decides whether the Stop slot reads Stop and suspend (Stop & suspend when narrow). Where plain Stop is available
//!   its question also offers Stop and suspend (`session_list::stop`). Both forms of Stop need a reachable
//!   host. While the environment is being deleted every action is unavailable and its help says why. Its Delete,
//!   the shortcut's included, is the environment's own (`session_list::environment_delete`): always asked, whatever
//!   Skip session confirmations says, with Delete's help naming the lane a click asks in; and when the helm answers
//!   that it could not ask the environment's own Farhelm, the warned whole-environment question opens here again while
//!   this pane still shows the session (`SessionPane::ask_delete_again`). That second question is centered, since
//!   the Delete button it would hang under is not drawn while its Delete runs.
//! - **The YOLO question.** A Replace from the header that the source's host refuses for YOLO asks the launcher's
//!   question below the top row, among the header's lines, rather than at the source's row
//!   ([`crate::session_list::replace_yolo`]). It is drawn only while the source is the open session. A question asked on
//!   the open session's row shows here too while the sidebar does not draw that row.
//!
//! The row is drawn by the pane on every frame, uncached, and reads everything it shows from the store, the operation
//! store and the shared clocks while it draws. [`Header`] keeps the action frame, where each button and caret was
//! drawn and which question or caret menu it opened. Whether its actions are condensed is not kept: each frame
//! measures it again.
//!
//! NOTE: Not ported from the old caret: `aria-haspopup`, which GPUI cannot report, and placing the menu at its caret's
//! right edge (the layer manager places a popover below its anchor). The text size group is the terminal area's
//! (`terminal/text_size.rs`); the row tells it which look it is drawn in, and it is as tall as the lifecycle buttons in
//! each (the maintainer's decision of 2026-11-16, where the old group was shorter).
//!
//! NOTE: The row's height is its minimum (30 pixels, or the title band's height), no longer the tallest thing in it:
//! its content is laid out by [`fit`] inside a box that asks for no height of its own. The ordinary 26-pixel buttons
//! fit inside it.

use std::collections::HashMap;
use std::rc::Rc;

use farhelm_helm_client::Collections;
use farhelm_proto::ui_channel::SessionRow;
use gpui::{
    AnyElement, App, AppContext as _, Context, FocusHandle, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement, Render, Role, SharedString, StatefulInteractiveElement as _,
    Styled, WeakEntity, Window, div, px,
};

use super::SessionPane;
use crate::actions::DELETE_SESSION_SHORTCUT_NAME;
use crate::actions::{FocusNext, FocusPrevious};
use crate::assets::Icon;
use crate::components::{
    BUTTON_JOIN_GAP, Button, Condensed, HoverHelp, IconButton, MenuHeader, MenuItem, MenuStart,
    SplitPart, TOOLBAR_ACTION_GAP, Tier, home_end_keys, spinner_icon, toggle_arrow_keys,
};
use crate::desktop::title_band::{self, Row};
use crate::environment_ui::ProviderUi;
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, Line};
use crate::launcher::entry;
use crate::layers::{self, Anchor, LayerId, Popover, Subject};
use crate::operations::Work;
use crate::prompt::{self, ActionFrame, Question, ShownAction};
use crate::session;
use crate::session_list::availability::{
    Availability, Blocker, SessionAction, SessionAvailability,
};
use crate::session_list::environment::StopDisposition;
use crate::session_list::replace_yolo::{self, Surface};
use crate::session_list::{
    self, delete, environment, environment_delete, menu, outcome, replace, restart, retired, stop,
};
use crate::settings::Link;
use crate::theme::{self, metrics};

mod fit;

/// The id of the top row's left region, where the terminal area's tab strip and open-tunnels pill go. The pill shows
/// while the session has tunnels open; the strip always, its Agent tab at least. The row's layout (a region that takes
/// the width the actions leave, and shrinks to nothing first) is already the one they need.
pub(crate) const TABS_SLOT: &str = "session-header-tabs";

/// `.session-topbar`'s `min-height`.
pub(crate) const ROW_MIN_HEIGHT: f32 = 30.;
/// `.session-topbar`'s horizontal padding.
const ROW_PAD_X: f32 = 10.;
/// `.session-topbar`'s gap between the left region and the actions, and inside the left region between the strip and
/// the pill.
const ROW_GAP: f32 = 10.;
/// That gap while a tunnel pill shows (`.session-topbar:has(> .session-tunnel-pill) { gap: 6px }`).
const PILL_ROW_GAP: f32 = 6.;
/// That gap while the actions are condensed (`.actions-compact`'s `gap: 2px`).
const CONDENSED_ACTIONS_GAP: f32 = 2.;

/// One of the header's actions, in the old order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Action {
    Stop,
    Restart,
    Replace,
    Clone,
    Delete,
}

impl Action {
    /// Every action, in the order the row draws them.
    pub(crate) const ALL: [Action; 5] = [
        Action::Stop,
        Action::Restart,
        Action::Replace,
        Action::Clone,
        Action::Delete,
    ];

    /// Stop is one slot in the toolbar. Its command depends on the provider the user saw.
    fn session_action(self, stop: StopDisposition<environment::Shown>) -> SessionAction {
        match self {
            Action::Stop => match stop {
                StopDisposition::StopAndSuspend(_) => SessionAction::StopAndSuspend,
                StopDisposition::Plain | StopDisposition::Unresolved(_) => SessionAction::Stop,
            },
            Action::Restart => SessionAction::Restart,
            Action::Replace => SessionAction::Replace,
            Action::Clone => SessionAction::Clone,
            Action::Delete => SessionAction::Delete,
        }
    }

    /// The button's id, by which tests and the bridge find it.
    pub(crate) fn id(self) -> &'static str {
        match self {
            Action::Stop => "session-header-stop",
            Action::Restart => "session-header-restart",
            Action::Replace => "session-header-replace",
            Action::Clone => "session-header-clone",
            Action::Delete => "session-header-delete",
        }
    }

    /// The visible label.
    fn label(self) -> &'static str {
        match self {
            Action::Stop => "Stop",
            Action::Restart => "Restart",
            Action::Replace => "Replace",
            Action::Clone => "Clone",
            Action::Delete => "Delete",
        }
    }

    /// The old icon.
    fn icon(self) -> Icon {
        match self {
            Action::Stop => Icon::Stop,
            Action::Restart => Icon::Restart,
            Action::Replace => Icon::Replace,
            Action::Clone => Icon::Clone,
            Action::Delete => Icon::Trash,
        }
    }

    /// The split button and its plain menu item can both end the conversation.
    /// A later host activity or goal check might still ask, but the user can't count
    /// on that when focus returns. Only Delete and Replace lose the prompt as well.
    fn discards_work(
        self,
        key: &str,
        row: &SessionRow,
        skipped: bool,
        environment: bool,
        cx: &App,
    ) -> bool {
        match self {
            Action::Stop => !stop::asks(row, skipped) && crate::drafts::has_unsent_answers(key, cx),
            Action::Restart => {
                !restart::asks(row, skipped) && crate::drafts::has_unsent_answers(key, cx)
            }
            Action::Replace => replace::discards_work(key, row, skipped, cx),
            Action::Delete => {
                !delete::asks_row(row, environment, skipped, delete::Asks::UnlessSkipped)
                    && crate::drafts::unfinished_session(key, cx)
            }
            Action::Clone => false,
        }
    }

    /// Delete is the one destructive action, so it alone is in the danger tier; the rest are neutral.
    fn tier(self) -> Tier {
        match self {
            Action::Delete => Tier::Danger,
            Action::Stop | Action::Restart | Action::Replace | Action::Clone => Tier::Neutral,
        }
    }
}

/// An unavailable Restart needs room for the verification requirements and feedback invitation.
/// An available one needs room for the warning even when the menu shows just the offer.
fn restart_help(sentence: HostSentence, unavailable: bool) -> HoverHelp {
    if unavailable {
        HoverHelp::paragraphs([sentence])
    } else {
        restart::with_job_warning(sentence)
    }
}

/// The hover help of `action` on `row`, as listed and drawn now, with Skip session confirmations as `skipped`. Delete
/// names the platform's Delete shortcut, and drops "asks to confirm" only when the question is skipped: some sessions'
/// Deletes ask even then ([`delete::always_asks`], R-CR7XB). Restart explains why it cannot resume the conversation
/// ([`restart::hover_help`]) or warns which jobs it can stop when it does ([`restart::with_job_warning`]).
fn hover_help(
    action: Action,
    row: &SessionRow,
    skipped: bool,
    availability: &SessionAvailability,
) -> HoverHelp {
    let words = match action {
        Action::Stop => {
            return stop::stop_warnings(format!(
                "Stop the {} and close its terminal tabs",
                crate::session_list::stop::program_word(row)
            ));
        }
        Action::Restart => {
            return restart_help(
                restart::hover_help(
                    row,
                    availability.get(SessionAction::RestartWith),
                    "header-restart-help",
                ),
                !availability.get(SessionAction::Restart).is_available(),
            );
        }
        Action::Replace => replace::menu_help(row).to_owned(),
        Action::Clone => menu::CLONE_HELP.to_owned(),
        Action::Delete if skipped && !delete::always_asks(row) => {
            format!("Delete this session ({DELETE_SESSION_SHORTCUT_NAME})")
        }
        Action::Delete => {
            format!("Delete this session (asks to confirm) ({DELETE_SESSION_SHORTCUT_NAME})")
        }
    };
    match action {
        Action::Replace | Action::Delete => stop::cleanup_help(words),
        Action::Stop | Action::Clone | Action::Restart => HoverHelp::tooltip(words),
    }
}

/// The id of an environment session's own control, Suspend or Resume, immediately left of Stop ([`environment_button`]).
pub(crate) const ENVIRONMENT_ID: &str = "session-header-environment";

/// A control of the top row that can ask a question and has a button for it to hang under: one of the [`Action`]s, or
/// an environment session's Suspend ([`environment_button`]). The environment control is no [`Action`] because it is
/// drawn only for an environment session, with its label, glyph, tier and help from the environment's phase and
/// provider, so none of the actions' fixed answers apply to it; it shares only their anchoring and pressed look.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Action(Action),
    Environment,
}

// ---- The split buttons' carets and their menus ----------------------------------------------------------------------

/// One of the two split buttons: Restart and Replace, whose caret opens a menu of the plain action and its "with…"
/// variant (the old `action_menu::ActionKind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Split {
    Restart,
    Replace,
}

impl Split {
    /// The split button whose main part is `action`, if it is one.
    fn of(action: Action) -> Option<Split> {
        match action {
            Action::Restart => Some(Split::Restart),
            Action::Replace => Some(Split::Replace),
            Action::Stop | Action::Clone | Action::Delete => None,
        }
    }

    /// The plain action, the main part's.
    pub(crate) fn action(self) -> Action {
        match self {
            Split::Restart => Action::Restart,
            Split::Replace => Action::Replace,
        }
    }

    /// The caret's id, by which tests and the bridge find it; its menu is `<id>-menu`, and the menu's items are
    /// `<id>-plain` and `<id>-with`.
    pub(crate) fn caret_id(self) -> &'static str {
        match self {
            Split::Restart => "session-header-restart-options",
            Split::Replace => "session-header-replace-options",
        }
    }

    /// The action's name, the menu's title and the plain item's label.
    fn label(self) -> &'static str {
        self.action().label()
    }

    /// The variant's label: "Restart with…" or "Replace with…".
    fn with_label(self) -> &'static str {
        match self {
            Split::Restart => "Restart with…",
            Split::Replace => "Replace with…",
        }
    }

    /// Open the variant's launcher on `session` (the launcher's entry points), returning whether it opened. An opened
    /// launcher is a New handoff, so Sessions then shows in place of the Hosts panel (the module docs' "Into the
    /// launcher from Hosts"). Call it outside any update of the main view or the session list, which
    /// [`session_list::show_sessions`] reads and updates.
    fn open_with(self, session: &str, window: &mut Window, cx: &mut App) -> bool {
        let opened = match self {
            Split::Restart => entry::open_restart_with(session, window, cx),
            Split::Replace => entry::open_replace_with(session, window, cx),
        };
        if opened {
            session_list::show_sessions(window, cx);
        }
        opened
    }

    /// The launcher choice can still work when the main button can't, e.g. on a suspended host.
    fn with_action(self) -> SessionAction {
        match self {
            Split::Restart => SessionAction::RestartWith,
            Split::Replace => SessionAction::ReplaceWith,
        }
    }

    /// The caret and the menu header both summarize the plain and edited choices, in that order.
    fn choices(self, availability: &SessionAvailability) -> (Availability, Availability) {
        (
            availability.get(self.action().session_action(availability.stop)),
            availability.get(self.with_action()),
        )
    }

    /// The setting that would bring back the "with…" variant of session `key`, whose availability is `edited`. There is
    /// none for a session that is retired or whose environment is being deleted: those grey the variant for good,
    /// whatever its agent supports.
    fn setting(self, key: &str, edited: Availability, cx: &App) -> Option<Link> {
        match (self, edited.blocker()) {
            (Split::Restart, Some(Blocker::RestartWithUnavailable)) => {
                entry::restart_with_setting(key, cx)
            }
            _ => None,
        }
    }
}

// ---- What the header keeps -------------------------------------------------------------------------------------------

/// The pane keeps the action frame and each button's anchor so a question can hang under the right button.
/// Check the layer manager before treating a question or caret menu as open. It can close without telling the pane.
#[derive(Default)]
pub(super) struct Header {
    /// The header and card share the pane's snapshot. The Delete shortcut has no button handler to carry it.
    action: ActionFrame<menu::Actionable, SessionAvailability>,
    anchors: HashMap<Control, Anchor>,
    asked: Option<(Control, LayerId)>,
    /// Each caret as last drawn: the anchor its menu opens below, and its focus handle, which the menu names as where
    /// closing returns focus. Both are element state, made while the caret draws, so its handlers read them from here.
    carets: HashMap<Split, (Anchor, FocusHandle)>,
    /// The caret menu open now, if any, while its caret reads as open.
    menu: Option<(Split, LayerId)>,
}

impl Header {
    /// The snapshot this frame gave its session controls, also shared with the interrupted card and Delete shortcut.
    pub(super) fn action(&self) -> Option<ShownAction<menu::Actionable>> {
        self.action.current()
    }

    /// An empty pane has no action for the Delete shortcut to activate.
    pub(super) fn clear_action(&mut self) {
        self.action.clear();
    }

    /// The split button whose caret menu is open now, if any.
    pub(super) fn open_menu(&mut self, window: &Window, cx: &App) -> Option<Split> {
        let (split, layer) = self.menu?;
        if layers::is_open(layer, window, cx) {
            Some(split)
        } else {
            self.menu = None;
            None
        }
    }

    /// The control whose question is open now, if any.
    pub(super) fn open_question(&mut self, window: &Window, cx: &App) -> Option<Control> {
        let (control, layer) = self.asked?;
        if layers::is_open(layer, window, cx) {
            Some(control)
        } else {
            self.asked = None;
            None
        }
    }
}

// ---- Drawing ---------------------------------------------------------------------------------------------------------

/// What the top row draws for the open session, read from the store and the operation store now.
struct Shown<'a> {
    key: &'a str,
    /// The session's row as the store holds it, listed or carried outside the list.
    row: &'a SessionRow,
    action: ShownAction<menu::Actionable>,
    skipped: bool,
    /// The spinner's step, from the pane's spinner.
    step: u8,
    availability: SessionAvailability,
    stopping: bool,
    /// An environment session's own control, `None` for any other session.
    environment: Option<EnvironmentShown>,
}

/// The provider's labels and progress for this frame. The shared availability decides what can run.
#[derive(Clone, Copy)]
struct EnvironmentShown {
    ui: ProviderUi,
    /// The control reads Resume, in the primary tier, rather than Suspend.
    resume: bool,
    /// Stopped, so Resume's help says it starts the environment again rather than continuing its processes.
    stopped: bool,
    pending: Option<environment::Pending>,
    /// What Delete's question will offer, in the lane a click would ask in now (`environment_delete::help`): how
    /// Delete's help begins while the environment is not being deleted.
    delete_help: &'static str,
}

impl EnvironmentShown {
    /// `row`'s, filed under `key`, from `collections`; `None` for a session that is not an environment session.
    fn of(key: &str, row: &SessionRow, collections: &Collections, cx: &App) -> Option<Self> {
        let shown = environment::Environment::of(row, collections)?;
        Some(EnvironmentShown {
            ui: shown.ui,
            resume: shown.resumable(),
            stopped: shown.stopped(),
            pending: environment::pending(key, shown, cx),
            delete_help: environment_delete::help(shown, collections),
        })
    }
}

impl SessionPane {
    /// The top row for the open session filed under `key`, its spinner at `step`, recording where each button is drawn.
    /// With actions to draw, it builds them in both looks and leaves the choice to [`fit`], which makes it as the row is
    /// laid out; without (no store, no row, or a Delete in flight) the left region fills the row alone, beside the
    /// Delete's progress if there is one.
    pub(super) fn header_row(
        &mut self,
        key: &str,
        step: u8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let palette = theme::palette(cx);
        // In the macOS window the row is the session's half of the window's title band: as tall as the sidebar's app
        // bar, and a press on its empty background drags the window (`desktop::title_band`).
        let min_height = if title_band::ON {
            title_band::HEIGHT
        } else {
            px(ROW_MIN_HEIGHT)
        };
        // The terminal area's part of the left region: the strip of the session's terminals, then the open-tunnels pill
        // while the session has tunnels open (the agent terminal's: R-C5RDQ's tunnels belong to the session). Buttons,
        // so they keep their presses inside the title band. Only the fit gives them their floors beside a pill (`fit`'s
        // module docs); a left region built without a fit has none.
        let set = self
            .mounted
            .current(cx)
            .as_ref()
            .and_then(|mounted| mounted.set.clone());
        let strip = set
            .as_ref()
            .and_then(|set| crate::terminal::set::TerminalSet::strip(set, window, cx));
        let main = set.map(|set| set.read(cx).main().clone());
        let pill_of = |window: &mut Window, cx: &mut Context<Self>| {
            main.as_ref().and_then(|main| main.tunnel_pill(window, cx))
        };
        let pill = pill_of(window, cx).map(|pill| pill.element);
        let shows_pill = pill.is_some();
        // `.session-topbar:has(> .session-tunnel-pill) { gap: 6px }`: a pill tightens the row's gaps.
        let gap = px(if shows_pill { PILL_ROW_GAP } else { ROW_GAP });
        let row = div()
            .id("session-header")
            .debug_selector(|| "session-header".into())
            .flex()
            .flex_row()
            .flex_none()
            .items_center()
            .gap(gap)
            .min_h(min_height)
            .px(px(ROW_PAD_X))
            .overflow_hidden()
            .bg(theme::color(palette.bg_1))
            .text_size(metrics::TEXT_MD);
        let left = fit::Left { strip, pill, gap };
        let row = title_band::row(row, Row::SessionTop);
        let Some(store) = session::current_store(cx) else {
            self.header.clear_action();
            return row.child(left.build(None)).into_any_element();
        };
        let collections = store.read(cx).collections();
        let row_now = collections.get::<SessionRow>(key).cloned();
        let skipped = menu::skips_questions(collections);
        let environment = row_now
            .as_ref()
            .filter(|row| !retired::is(row))
            .and_then(|row| EnvironmentShown::of(key, row, collections, cx));
        if let Some(label) = delete::in_flight(key, cx) {
            self.header.clear_action();
            self.header.anchors.clear();
            self.header.carets.clear();
            return row
                .child(left.build(None))
                // Text in the title band keeps its presses: it must not move the window (`desktop::title_band`).
                .child(title_band::claims_presses(
                    div().child(delete_progress(key, label, step, cx)),
                ))
                .into_any_element();
        }
        // No row, no actions (the module docs' "The open session by key").
        let Some(row_now) = row_now else {
            self.header.clear_action();
            self.header.anchors.clear();
            self.header.carets.clear();
            return row.child(left.build(None)).into_any_element();
        };
        let Some(target) = menu::Actionable::drawn(key, row_now.clone(), cx) else {
            self.header.clear_action();
            return row.child(left.build(None)).into_any_element();
        };
        let launcher_wait = menu::launcher_wait(cx);
        let availability = SessionAvailability::of(
            key,
            &row_now,
            store.read(cx).collections(),
            launcher_wait,
            cx,
        );
        let open = self.header.open_question(window, cx);
        // Closing another button's question on mouse-down leaves this button's offer intact.
        // Including the question here would lose that click if the dismissal drew before release.
        let shown = Shown {
            key,
            availability,
            stopping: stop::in_flight(key, cx)
                || environment
                    .is_some_and(|env| env.pending == Some(environment::Pending::Stopping)),
            environment,
            row: &row_now,
            action: self.header.action.capture_with(
                target,
                availability,
                menu::Actionable::same_presented,
                window,
            ),
            skipped,
            step,
        };
        // A retired session's row draws Delete alone (the module docs).
        let retired = retired::is(&row_now);
        let actions: &[Action] = if retired {
            &[Action::Delete]
        } else {
            &Action::ALL
        };
        // Questions and caret menus belong to the session that opened them. A new session's controls must not
        // provide an anchor for a layer that still targets the previous session.
        let mut anchors = HashMap::new();
        let mut carets = HashMap::new();
        for &action in actions {
            // An environment session's Suspend or Resume, immediately left of Stop (R-WK9P2).
            if action == Action::Stop && shown.environment.is_some() {
                let anchor = Anchor::for_element(
                    SharedString::from(format!("{ENVIRONMENT_ID}-anchor-{key}")),
                    window,
                    cx,
                );
                anchors.insert(Control::Environment, anchor);
            }
            let anchor = Anchor::for_element(
                SharedString::from(format!("{}-anchor-{key}", action.id())),
                window,
                cx,
            );
            anchors.insert(Control::Action(action), anchor);
            if let Some(split) = Split::of(action) {
                // The session's key is in the anchor's id, so a caret menu closes with its session: the next session's
                // caret is another anchor, and an anchor that is no longer drawn closes its popover.
                let anchor = Anchor::for_element(
                    SharedString::from(format!("{}-anchor-{key}", split.caret_id())),
                    window,
                    cx,
                );
                let focus = focus::control_handle(
                    SharedString::from(format!("{}-focus-handle", split.caret_id())),
                    window,
                    cx,
                );
                carets.insert(split, (anchor, focus));
            }
        }
        let drawn = Drawn {
            shown: &shown,
            slots: actions,
            anchors: &anchors,
            carets: &carets,
            open,
            menu_open: self.header.open_menu(window, cx),
            pane: cx.weak_entity(),
            retired,
        };
        // The ordinary toolbar can use all the room even without a pill. Keep a condensed layout available for the
        // fit to give the tab strip room in either case.
        let ordinary = drawn.actions(false, cx);
        let condensed = drawn.actions(true, cx);
        self.header.anchors = anchors;
        self.header.carets = carets;
        row.child(fit::Fit {
            left,
            pill: shows_pill.then(|| pill_of(window, cx)).flatten(),
            ordinary,
            condensed,
        })
        .into_any_element()
    }

    /// The lines between the top row and the terminal for `key`: a queued or slow Restart or Replace
    /// ([`outcome::wait_line`]), then the session's refusal or notice, then the YOLO
    /// question a Replace met, if its place is this pane ([`replace_yolo::shown`]; `row_listed` says whether the sidebar
    /// draws the session's row). The wait sits below the row, never in it, so a long host name cannot push an action out
    /// of the 650-pixel floor; the question sits there for the same reason. None while the recovery card is drawn
    /// (`card`), which draws all three itself, so nothing shows twice. A card that applies while a shell tab is shown in
    /// its stead draws nothing, so the lines show here then.
    pub(super) fn header_lines(
        &self,
        key: &str,
        step: u8,
        card: bool,
        row_listed: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let mut lines = Vec::new();
        if card {
            return lines;
        }
        let ink = theme::color(theme::palette(cx).fg_0);
        let row = session::current_store(cx)
            .and_then(|store| store.read(cx).collections().get::<SessionRow>(key).cloned());
        if let Some(row) = &row {
            for work in [Work::Restart, Work::Replace] {
                if let Some(line) =
                    outcome::wait_line("session-header", work, true, key, row, step, ink, cx)
                {
                    lines.push(line.py(px(4.)).px(px(12.)).into_any_element());
                }
            }
        }
        // A refused Resume from the unavailable card shows on the card, where it was pressed.
        if !super::unavailable::shows_resume_refusal(key, cx) {
            let recovery = outcome::recovery(key, "session-header", window, cx);
            if let Some(line) = outcome::pane_line(key, "session-header", recovery, cx) {
                lines.push(line.into_any_element());
            }
        }
        lines.extend(replace_yolo::header_question(key, row_listed, cx));
        lines
    }

    /// The Delete shortcut uses the header's current render, subject to the same presentation check as its button.
    pub(crate) fn header_action(
        &mut self,
        action: Action,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(target) = self.header.action().as_ref().and_then(ShownAction::shown) {
            self.act_from_header(action, target, mark, window, cx);
        }
    }

    /// The header's Delete, asking whatever **Skip session confirmations** says, for the Mac's Cmd+W right after a
    /// shown terminal tab went ([`SessionPane::close_tab_or_delete`]). Otherwise as [`Self::header_action`]'s Delete.
    pub(super) fn delete_always_asking(
        &mut self,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(target) = self.header.action().as_ref().and_then(ShownAction::shown) {
            self.act(
                Action::Delete,
                target,
                delete::Asks::Always,
                mark,
                window,
                cx,
            );
        }
    }

    /// Run the activated header action or the plain choice from its caret menu, with Delete asking as the header's
    /// does.
    pub(super) fn act_from_header(
        &mut self,
        action: Action,
        target: &menu::Actionable,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.act(
            action,
            target,
            delete::Asks::UnlessSkipped,
            mark,
            window,
            cx,
        );
    }

    /// Run a header action. Hang a question under the main button only while the pane still owns that target. Live
    /// state may block a pending, stale or retired action. `delete_asks` says how readily a Delete asks; the other
    /// actions don't read it.
    fn act(
        &mut self,
        action: Action,
        target: &menu::Actionable,
        delete_asks: delete::Asks,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &target.key;
        if self.open_key(cx).as_ref() != Some(key)
            || self.header.open_question(window, cx).is_some()
        {
            return;
        }
        let command = action.session_action(target.stop);
        if command == SessionAction::StopAndSuspend {
            // begin_shown rechecks this command along with the other environment actions.
            self.environment_action(target, Control::Action(action), mark, window, cx);
            return;
        }
        if !target.allows_action(command, cx) {
            return;
        }
        let (row, skipped) = (&target.row, target.skips_questions);
        let asking = Asking {
            control: Control::Action(action),
            key,
            mark,
        };
        // Each action's own `begin` decides whether it asks or goes ahead, the same decision the row's menu makes, so
        // the two cannot drift apart; the header adds only where its questions hang.
        match action {
            Action::Stop => {
                if let Some(ask) = stop::begin(target, cx) {
                    self.ask_or(
                        asking,
                        ask,
                        stop::confirm,
                        Some(stop::confirm_centered),
                        window,
                        cx,
                    );
                }
            }
            Action::Restart => {
                if let Some(ask) = restart::begin(key, row, skipped, window, cx) {
                    self.ask(asking, ask, restart::confirm, window, cx);
                }
            }
            Action::Replace => {
                if let Some(ask) = replace::begin(
                    key,
                    row,
                    skipped,
                    Surface::Header,
                    window.window_handle(),
                    cx,
                ) {
                    self.ask(asking, ask, replace::confirm, window, cx);
                }
            }
            Action::Clone => {
                // The launcher refuses while New is unavailable, as the button is drawn then; a press that beats
                // that frame opens nothing. An opened one is a New handoff, which shows Sessions in place of the
                // Hosts panel (the module docs' "Into the launcher from Hosts").
                if entry::open_clone(key, window, cx) {
                    session_list::show_sessions(window, cx);
                } else {
                    tracing::debug!("the launcher refused to open Clone from the header");
                }
            }
            Action::Delete => {
                // R-PWN9D: the header's Delete "asks first in the same anchored way, even for a session that has
                // ended", where a tabless row can proceed directly after ordinary completion.
                let again = self.ask_delete_again(window, cx);
                if let Some(ask) = delete::begin(target, delete_asks, &again, cx) {
                    self.ask(asking, ask, delete::confirming(again), window, cx);
                }
            }
        }
    }

    /// Keep the question anchored under the button the user pressed. Both Suspend and Stop and suspend read host
    /// activity first, but only the latter captures Stop consent. Resume goes at once.
    fn environment_action(
        &mut self,
        target: &menu::Actionable,
        control: Control,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.open_key(cx).as_ref() != Some(&target.key)
            || self.header.open_question(window, cx).is_some()
        {
            return;
        }
        let (pane, mark) = (cx.weak_entity(), *mark);
        environment::begin_shown(
            target,
            control == Control::Action(Action::Stop),
            window.window_handle(),
            cx,
            move |asked, ui, window, cx| {
                let key = asked.key.clone();
                let asking = Asking {
                    control,
                    key: &key,
                    mark: &mark,
                };
                pane.update(cx, |pane, cx| {
                    pane.ask_or(
                        asking,
                        |_| environment::question(&asked, ui),
                        environment::confirm,
                        Some(environment::confirm_centered),
                        window,
                        cx,
                    )
                })
                .unwrap_or(false)
            },
        );
    }

    /// A Delete from this header or its shortcut can offer an override or a whole-environment Delete
    /// only while this pane still shows that session, no other header question is open and the session accepts
    /// commands. Otherwise the helm's words stay on the row. The question hangs under the Delete button when
    /// it was drawn in the last frame. Usually the button was hidden while Delete ran, so the question opens
    /// in the center.
    fn ask_delete_again(&self, window: &Window, cx: &Context<Self>) -> delete::AskAgain {
        let (pane, handle) = (cx.weak_entity(), window.window_handle());
        Rc::new(move |frozen: delete::Frozen, mark: Mark, cx: &mut App| {
            let pane = pane.clone();
            handle
                .update(cx, move |_, window, cx| {
                    pane.update(cx, |pane, cx| {
                        let key = frozen.key.clone();
                        if pane.open_key(cx).as_deref() != Some(key.as_str())
                            || pane.header.open_question(window, cx).is_some()
                        {
                            return false;
                        }
                        let Some(target) = menu::actionable(&key, cx) else {
                            return false;
                        };
                        let asking = Asking {
                            control: Control::Action(Action::Delete),
                            key: &key,
                            mark: &mark,
                        };
                        // A reconnect can narrow the question before the user answers,
                        // and that session Delete can itself get an "unasked" reply.
                        let again = pane.ask_delete_again(window, cx);
                        pane.ask(
                            asking,
                            || delete::question(&target.row, frozen.clone()),
                            delete::confirming(again),
                            window,
                            cx,
                        )
                    })
                    .unwrap_or(false)
                })
                .unwrap_or(false)
        })
    }

    /// Ask the question `question` builds for `asking`'s control about its session, hung under the action's button as
    /// last drawn (centered if it was not drawn), returning focus home on Escape. Nothing opens after the selection
    /// changes or the user moves on from the gesture. The question closes when its session goes away. Returns whether
    /// it opened.
    fn ask<T: Clone + 'static>(
        &mut self,
        asking: Asking,
        question: impl Fn() -> Question<T>,
        on_confirm: impl FnOnce(T, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.ask_or(asking, |_| question(), on_confirm, None, window, cx)
    }

    /// When the button is absent, Stop and Suspend can keep the dialog open on a local
    /// refusal. Pick the presentation before building the question because an extra
    /// answer, too, must be one-shot beside a button and retryable in that dialog.
    fn ask_or<T: Clone + 'static>(
        &mut self,
        asking: Asking,
        question: impl FnOnce(&prompt::Presentation) -> Question<T>,
        on_confirm: impl FnOnce(T, &mut Window, &mut App) + 'static,
        centered: Option<fn(T, prompt::Attempt, &mut Window, &mut App)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Asking { control, key, mark } = asking;
        // Suspend can wait for an activity read. Its answer must still belong to the session shown in the pane.
        if self.open_key(cx).as_deref() != Some(key) {
            return false;
        }
        let presentation = self.header.anchors.get(&control).cloned().map_or(
            prompt::Presentation::Centered,
            prompt::Presentation::Anchored,
        );
        let question = question(&presentation).returns_home_on_escape();
        let subject = Subject::session(key, cx);
        let asked = match (presentation, centered) {
            (prompt::Presentation::Anchored(anchor), _) => {
                prompt::ask_anchored(question, anchor, subject, mark, on_confirm, window, cx)
            }
            (prompt::Presentation::Centered, Some(confirm)) => {
                prompt::ask_fallible(question, subject, mark, confirm, window, cx)
            }
            (prompt::Presentation::Centered, None) => {
                prompt::ask(question, subject, mark, on_confirm, window, cx)
            }
        };
        let Some(layer) = asked else {
            return false;
        };
        self.header.asked = Some((control, layer));
        cx.notify();
        true
    }
}

/// Which control asks a question, about which session, for which of the user's gestures: what [`SessionPane::ask`]
/// needs besides the question itself.
#[derive(Clone, Copy)]
struct Asking<'a> {
    control: Control,
    key: &'a str,
    mark: &'a Mark,
}

/// What both looks of the actions are drawn from in one frame: what the row shows, each action in order,
/// each control's anchor and each caret's anchor and focus handle (made once, so the two looks share them),
/// the question and caret menu open now, and whether the session is retired (Delete alone, no text size).
struct Drawn<'a> {
    shown: &'a Shown<'a>,
    slots: &'a [Action],
    anchors: &'a HashMap<Control, Anchor>,
    carets: &'a HashMap<Split, (Anchor, FocusHandle)>,
    open: Option<Control>,
    menu_open: Option<Split>,
    pane: WeakEntity<SessionPane>,
    retired: bool,
}

impl Drawn<'_> {
    /// The actions, in their ordinary look or `condensed` (`fit` decides which is drawn): the terminal area's text size
    /// group, then each control in its anchor, each split's two parts side by side.
    fn actions(&self, condensed: bool, cx: &App) -> AnyElement {
        let mut buttons: Vec<AnyElement> = Vec::new();
        for &action in self.slots {
            // An environment session's Suspend or Resume, immediately left of Stop (R-WK9P2).
            if action == Action::Stop
                && let Some(environment) = self.shown.environment
            {
                let asking = self.open == Some(Control::Environment);
                let button =
                    environment_button(environment, self.shown, asking, condensed, &self.pane);
                buttons.push(
                    div()
                        .relative()
                        .flex_none()
                        .child(button)
                        .children(self.anchors.get(&Control::Environment).map(Anchor::track))
                        .into_any_element(),
                );
            }
            let asking = self.open == Some(Control::Action(action));
            let button = action_button(action, self.shown, asking, condensed, &self.pane, cx);
            // Each action is its own anchor, exactly as wide as its button, as the old `.restart-offer` wrappers were,
            // so its question hangs under it.
            let main = div().relative().flex_none().child(button).children(
                self.anchors
                    .get(&Control::Action(action))
                    .map(Anchor::track),
            );
            let Some((split, (anchor, focus))) =
                Split::of(action).and_then(|split| Some((split, self.carets.get(&split)?)))
            else {
                buttons.push(main.into_any_element());
                continue;
            };
            let caret = self.caret_button(split, self.menu_open == Some(split), condensed, focus);
            // The gap separates the two click targets. Stretch gives the caret the main part's height so the pair
            // still reads as one control. The caret is its menu's anchor.
            buttons.push(
                div()
                    .flex()
                    .flex_row()
                    .gap(BUTTON_JOIN_GAP)
                    .flex_none()
                    .child(main)
                    .child(div().relative().flex().child(caret).child(anchor.track()))
                    .into_any_element(),
            );
        }
        div()
            .id("session-header-actions")
            .debug_selector(|| "session-header-actions".into())
            .flex()
            .flex_row()
            .flex_none()
            .items_center()
            .gap(if condensed {
                px(CONDENSED_ACTIONS_GAP)
            } else {
                TOOLBAR_ACTION_GAP
            })
            // The terminal area's text size group starts the right-hand group (R-81NFE's top row), for a session that
            // has a terminal to size, drawn in the same look as the buttons so it stays exactly as tall as they are.
            .children((!self.retired).then(|| crate::terminal::text_size::controls(condensed, cx)))
            .children(buttons)
            .into_any_element()
    }
}

/// Without a click listener the button would pass Enter and Space to its ancestors.
/// Keep swallowing activation while its question is open, just as the live veto did.
fn keep_activation_on_anchor(event: &gpui::KeyDownEvent, _: &mut Window, cx: &mut App) {
    if crate::components::activates_a_button(event) {
        cx.stop_propagation();
    }
}

/// `action`'s button as `shown` says, pressed while its question is open (`asking`), activating through `pane`, in the
/// actions' ordinary look or `condensed`.
fn action_button(
    action: Action,
    shown: &Shown,
    asking: bool,
    condensed: bool,
    pane: &WeakEntity<SessionPane>,
    cx: &App,
) -> Button {
    let pane = pane.clone();
    let captured = shown.action.clone();
    let row = shown.row;
    let stop = shown.availability.stop;
    let command = action.session_action(stop);
    let availability = shown.availability.get(command);
    // Restart's permanent explanation can include a host error. Keep its escaped parts intact.
    let help = match (availability.blocker(), command, shown.environment) {
        (Some(blocker), _, _) if blocker != Blocker::RestartUnavailable => {
            HoverHelp::tooltip(blocker.reason())
        }
        (_, SessionAction::StopAndSuspend, Some(environment)) => stop::stop_warnings(
            environment
                .ui
                .stop_and_suspend_help(environment::stop_target(row)),
        ),
        (_, SessionAction::Stop, Some(environment)) => {
            stop::stop_warnings(environment.ui.stop_help())
        }
        // An environment Delete always asks. Its help names the lane the question will offer.
        (_, SessionAction::Delete, Some(environment)) => stop::cleanup_help(format!(
            "{}, after you confirm ({DELETE_SESSION_SHORTCUT_NAME})",
            environment.delete_help
        )),
        _ => hover_help(action, row, shown.skipped, &shown.availability),
    };
    let stopping = action == Action::Stop && shown.stopping;
    let combined = matches!(stop, StopDisposition::StopAndSuspend(_));
    let resting_label = if action == Action::Stop && combined {
        if condensed {
            "Stop & suspend"
        } else {
            "Stop and suspend"
        }
    } else {
        action.label()
    };
    let label = if stopping {
        stop::PROGRESS_LABEL
    } else {
        resting_label
    };
    let withdraws = availability.is_available()
        && action.discards_work(
            shown.key,
            row,
            shown.skipped,
            shown.environment.is_some(),
            cx,
        );
    let mut button = Button::new(action.id(), label, help.below(), Role::Button)
        .discards(withdraws)
        .tier(action.tier())
        .toolbar()
        .condensed(condensed.then_some(Condensed::Words))
        .expanded(asking);
    // Omit the listener on the anchor itself (R-GQ2XD, R-665XY). Otherwise a press begun
    // while inert could reopen the question if Escape dismissed it before release.
    if asking {
        button = button.on_key_down(keep_activation_on_anchor);
    } else {
        button = button.on_click(move |_, window, cx| {
            if let Some(target) = captured.shown_before_press(cx) {
                let mark = Mark::take(cx);
                let _ = pane.update(cx, |pane, cx| {
                    pane.act_from_header(action, target, &mark, window, cx)
                });
            }
        });
    }
    // At 650 pixels the combined label and the tunnel pill compete for the last few pixels even
    // with the strip collapsed. Give the strip room for a focused tab by dropping the two split
    // buttons' leading icons. Keep both labels, both carets and the Suspend or Resume glyph.
    let split = Split::of(action).is_some();
    if !(combined && condensed && split) {
        button = button.icon(action.icon());
    }
    // "Stop and suspend" is wider than the progress label, plain "Stop" narrower. Reserve the alternate
    // where the label would otherwise change the button's width.
    if stopping {
        button = button.spinner(shown.step);
        if combined {
            button = button.reserve_label(resting_label);
        }
    } else if action == Action::Stop && !combined && !shown.availability.frozen {
        // A frozen environment cannot start a Stop. Its disabled button can give that room to the tabs.
        button = button.reserve_label(stop::PROGRESS_LABEL);
    }
    if split {
        button = button.split(SplitPart::Main);
    }
    // A busy button keeps its explanation reachable by keyboard.
    let wait = availability.is_focusable_wait();
    button
        .busy(wait)
        .disabled(!availability.is_available() && !wait)
}

/// An environment session's own control, immediately left of Stop, activating through `pane`: Suspend with the pause
/// glyph, or while the environment is suspended or stopped Resume with the play glyph as the filled primary control
/// (R-HE14H), each with its provider's help. While a request or the change it asked for is under
/// way it is unavailable, the spinner turns in the glyph's slot, and its label names the direction ("Resume" while
/// resuming, else "Suspend"), so the control keeps its width and the actions stay whole at the 650-pixel floor; its
/// accessible name and hover help say what is under way ("Resuming…"). Unavailable too while the environment changes
/// and while the session's commands are refused. `condensed` takes only the old rule for every header button, 2 pixels
/// of padding all round: the rule that also shrinks the text named the lifecycle buttons alone.
fn environment_button(
    environment: EnvironmentShown,
    shown: &Shown,
    asking: bool,
    condensed: bool,
    pane: &WeakEntity<SessionPane>,
) -> Button {
    // Stop and suspend has its own spinner on Stop. Keep this control's label and glyph stable meanwhile.
    let pending = environment
        .pending
        .filter(|pending| *pending != environment::Pending::Stopping);
    let resume = match pending {
        Some(pending) => pending == environment::Pending::Resuming,
        None => environment.resume,
    };
    let (label, icon, tier) = if resume {
        ("Resume", Icon::Play, Tier::Primary)
    } else {
        ("Suspend", Icon::Pause, Tier::Neutral)
    };
    let availability = shown.availability.get(if environment.resume {
        SessionAction::Resume
    } else {
        SessionAction::Suspend
    });
    let help = match (availability.blocker(), pending) {
        (Some(blocker @ Blocker::Deleting(_)), _) => blocker.reason(),
        (_, Some(pending)) => pending.label(),
        (Some(blocker), None) => blocker.reason(),
        (None, None) if environment.resume => environment.ui.resume_help(environment.stopped),
        (None, None) => environment.ui.suspend_help(),
    };
    let pane = pane.clone();
    let captured = shown.action.clone();
    let mut button = Button::new(
        ENVIRONMENT_ID,
        label,
        HoverHelp::tooltip(help).below(),
        Role::Button,
    )
    .tier(tier)
    .toolbar()
    .condensed(condensed.then_some(Condensed::Padding))
    .expanded(asking)
    .disabled(!availability.is_available());
    // Suspend owns its question just like the main actions above.
    if asking {
        button = button.on_key_down(keep_activation_on_anchor);
    } else {
        button = button.on_click(move |_, window, cx| {
            if let Some(target) = captured.shown_before_press(cx) {
                let mark = Mark::take(cx);
                let _ = pane.update(cx, |pane, cx| {
                    pane.environment_action(target, Control::Environment, &mark, window, cx)
                });
            }
        });
    }
    match pending {
        Some(pending) => button.accessible_name(pending.label()).spinner(shown.step),
        None => button.icon(icon),
    }
}

impl Drawn<'_> {
    /// Even when neither choice can run the user can open a muted caret for the reasons (R-CTR2H).
    /// A disabled caret has to give its own explanation since its menu won't open.
    fn caret_button(
        &self,
        split: Split,
        open: bool,
        condensed: bool,
        focus: &FocusHandle,
    ) -> IconButton {
        let (plain, edited) = split.choices(&self.shown.availability);
        let muted = !plain.is_available() && !edited.is_available();
        let refusal = self.shown.availability.caret_reason();
        let help = if let Some(reason) = refusal {
            reason.to_owned()
        } else if muted {
            "Neither option is available — open the menu to see why.".to_owned()
        } else {
            format!(
                "{} options: use the current settings or edit them first",
                split.label()
            )
        };
        let (clicked, keyed) = (self.pane.clone(), self.pane.clone());
        let (click_target, key_target) = (self.shown.action.clone(), self.shown.action.clone());
        IconButton::new(
            split.caret_id(),
            Icon::ChevronDown,
            format!("{} options", split.label()),
            HoverHelp::tooltip(help).below(),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .toolbar()
        .condensed(condensed.then_some(Condensed::Words))
        .split(SplitPart::Caret { muted })
        .expanded(open)
        .disabled(refusal.is_some())
        .focus(focus)
        .on_key_down(toggle_arrow_keys(move |start, window, cx| {
            if let Some(target) = key_target.shown() {
                let _ = keyed.update(cx, |pane, cx| {
                    pane.open_caret_menu(target, split, start, window, cx)
                });
            }
        }))
        .on_click(move |_, window, cx| {
            if let Some(target) = click_target.shown_before_press(cx) {
                let _ = clicked.update(cx, |pane, cx| {
                    pane.toggle_caret_menu(target, split, window, cx)
                });
            }
        })
    }
}

impl SessionPane {
    /// `split`'s caret was activated (a click, Enter or Space): open its menu on the first choice, or close it if it is
    /// open.
    fn toggle_caret_menu(
        &mut self,
        target: &menu::Actionable,
        split: Split,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.header.open_menu(window, cx) == Some(split) {
            self.close_caret_menu(window, cx);
        } else {
            self.open_caret_menu(target, split, MenuStart::First, window, cx);
        }
    }

    /// Open `split`'s menu below its caret with focus on the choice `start` names, unless a caret menu is open
    /// already, the caret was not drawn, or the open session's commands are refused. The menu keeps Tab, as every menu
    /// does, and names the caret as where closing returns focus; its own Tab closes it ([`CaretMenu`]).
    fn open_caret_menu(
        &mut self,
        target: &menu::Actionable,
        split: Split,
        start: MenuStart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.header.open_menu(window, cx).is_some() {
            return;
        }
        if self.open_key(cx).as_ref() != Some(&target.key) || !target.allows_caret(cx) {
            return;
        }
        let Some((anchor, caret)) = self.header.carets.get(&split).cloned() else {
            return;
        };
        let mark = Mark::take(cx);
        let pane = cx.weak_entity();
        let view = cx.new(|cx| CaretMenu::new(pane, target.key.clone(), split, cx));
        let start = match start {
            MenuStart::First => view.read(cx).items[PLAIN].clone(),
            MenuStart::Last => {
                // Drawn from what the store says now, as the menu's first frame will be.
                let setting = CaretMenu::offered(&target.key, cx)
                    .and_then(|(_, now)| split.setting(&target.key, split.choices(&now).1, cx));
                view.read(cx).last(setting.as_ref()).clone()
            }
        };
        let opened = layers::open_popover(
            Popover::menu(view, cx.focus_handle(), anchor, start)
                // Named as the menu's opening caret: closing returns focus to it only if it held focus as the menu
                // opened (R-TB8SP, R-DK175), and otherwise to what did, as after a macOS click.
                .returns_to(focus::ReturnTo::Control(caret)),
            &mark,
            window,
            cx,
        );
        self.header.menu = opened.map(|layer| (split, layer));
        cx.notify();
    }

    /// Close the caret menu if one is open, which returns focus where it was before the menu opened (R-TB8SP).
    fn close_caret_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((_, layer)) = self.header.menu.take() {
            layers::close(layer, window, cx);
            cx.notify();
        }
    }

    /// A choice of `split`'s menu for `target` was activated at `mark`: close the menu, which returns focus where it
    /// was before the menu opened (the caret, if it held focus then), then go on as the plain action's button goes on
    /// ([`SessionPane::act_from_header`], so the same question hangs under the main part), or open the variant's
    /// launcher, which returns focus to where the menu's close left it when it closes (R-TB8SP: "cancelling Restart
    /// with returns focus the same way"). Nothing happens when the open session has changed.
    fn caret_choice(
        &mut self,
        split: Split,
        target: &menu::Actionable,
        with: bool,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_caret_menu(window, cx);
        if self.open_key(cx).as_ref() != Some(&target.key) {
            return;
        }
        if !with {
            self.act_from_header(split.action(), target, mark, window, cx);
        } else if target.allows_action(split.with_action(), cx)
            && !split.open_with(&target.key, window, cx)
        {
            tracing::debug!(
                ?split,
                "the launcher refused to open from the header's menu"
            );
        }
    }
}

impl SessionPane {
    /// The entry of `split`'s menu that leads to a setting was activated at `mark` for `target`: close the menu, then
    /// open Settings at `link`. The caret is named as the opener, so closing Settings returns focus to it when it held
    /// focus before the menu opened, and otherwise to what did (R-DK175). Nothing opens when the open session has
    /// changed.
    fn open_menu_setting(
        &mut self,
        split: Split,
        target: &menu::Actionable,
        link: &Link,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let caret = self
            .header
            .carets
            .get(&split)
            .map(|(_, caret)| caret.clone());
        self.close_caret_menu(window, cx);
        if self.open_key(cx).as_ref() == Some(&target.key)
            && let Some(caret) = caret
        {
            let _ = link.open(&caret, mark, window, cx);
        }
    }
}

/// Where each entry's focus handle is in [`CaretMenu::items`]: the plain action, its "with…" variant, and the setting
/// that brings a greyed variant back, which only Restart's menu has and only sometimes ([`Split::setting`]).
const PLAIN: usize = 0;
const WITH: usize = 1;
const SETTING: usize = 2;

/// A split button's open menu (the old `ActionMenu`'s flyout): a header naming the action, then the plain choice and
/// its "with…" variant, each with an icon, a label and a line saying what it does or why it cannot. When a setting would
/// bring the variant back, an entry under it opens that setting (R-3TSBX). Drawn from the store while it is open, so
/// availability, reasons and that entry follow the session.
///
/// An unavailable choice stays focusable, so its reason is reachable by keyboard, and does nothing when activated
/// ([`MenuItem::disabled`]). Up and Down walk the entries (the layer manager's menu context), Home and End go to
/// the first and the last ([`home_end_keys`]), and Escape closes the menu with focus back where it was before the menu
/// opened (the caret, if it held focus then; R-DK175). Tab closes it the same way, which R-TB8SP asks of these menus
/// alone ("Escape or Tab closes the menu and returns focus to where it was before the menu opened"): the menu takes
/// Tab's action itself, before the focus coordinator's trap would keep it inside, so it needs nothing from the layer
/// manager.
pub(crate) struct CaretMenu {
    pane: WeakEntity<SessionPane>,
    key: String,
    split: Split,
    /// The entries' focus handles, in menu order ([`PLAIN`], [`WITH`], [`SETTING`]). The last is unused while no such
    /// entry is drawn. The menu starts on the first or the last drawn one, and Home and End move there.
    items: [FocusHandle; 3],
    action: ActionFrame<menu::Actionable, SessionAvailability>,
}

impl CaretMenu {
    fn new(pane: WeakEntity<SessionPane>, key: String, split: Split, cx: &mut App) -> Self {
        Self {
            pane,
            key,
            split,
            items: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
            action: ActionFrame::default(),
        }
    }

    /// Session `key` as the store has it now, with what can be done with it, or `None` once it is no longer listed.
    fn offered(key: &str, cx: &mut App) -> Option<(SessionRow, SessionAvailability)> {
        let launcher_wait = menu::launcher_wait(cx);
        let store = session::current_store(cx)?;
        let collections = store.read(cx).collections();
        let row = collections.get::<SessionRow>(key)?.clone();
        let availability = SessionAvailability::of(key, &row, collections, launcher_wait, cx);
        Some((row, availability))
    }

    /// The last entry of a menu that draws `setting`, or none.
    fn last(&self, setting: Option<&Link>) -> &FocusHandle {
        &self.items[if setting.is_some() { SETTING } else { WITH }]
    }

    /// Draw the real Restart menu for a pushed session without a toolbar or a live activation target.
    #[cfg(test)]
    pub(crate) fn restart_for_golden(key: &str, cx: &mut App) -> Self {
        Self::new(
            WeakEntity::new_invalid(),
            key.to_owned(),
            Split::Restart,
            cx,
        )
    }
}

/// The old `.header-action-menu`'s width.
const CARET_MENU_WIDTH: f32 = 260.;

impl Render for CaretMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id = self.split.caret_id();
        let panel = layers::panel(cx)
            .id(SharedString::from(format!("{id}-menu")))
            .debug_selector(move || format!("{id}-menu"))
            .w(px(CARET_MENU_WIDTH));
        let Some((row, availability)) = Self::offered(&self.key, cx) else {
            self.action.clear();
            return panel;
        };
        let shell = row.info.launch.is_shell();
        let (plain, edited) = self.split.choices(&availability);
        let setting = self.split.setting(&self.key, edited, cx);
        let plain_description = match (plain.blocker(), self.split) {
            (None | Some(Blocker::RestartUnavailable), Split::Restart) => {
                Line::from(restart::menu_description(&row, edited))
            }
            (Some(blocker), _) => blocker.reason().into(),
            (None, Split::Replace) if shell => "Start a fresh shell with the same settings".into(),
            (None, Split::Replace) => {
                "Swap this session for a fresh conversation with the same settings".into()
            }
        };
        // The launcher owns the explanation for a registration or command that can't resume.
        // Only build the host sentence when the shared decision picked that reason.
        let with_description = match edited.blocker() {
            Some(blocker @ Blocker::RestartWithUnavailable) => {
                entry::restart_with_unavailable(&self.key, cx)
                    .map(Line::from)
                    .unwrap_or_else(|| blocker.reason().into())
            }
            Some(blocker) => blocker.reason().into(),
            None => match self.split {
                Split::Restart => "Resume this conversation with different settings".into(),
                Split::Replace => "Edit the settings, then swap this session for a new one".into(),
            },
        };
        let Some(target) = menu::Actionable::drawn(&self.key, row, cx) else {
            self.action.clear();
            return panel;
        };
        let discards = plain.is_available()
            && self.split.action().discards_work(
                &target.key,
                &target.row,
                target.skips_questions,
                target.environment_delete.is_some(),
                cx,
            );
        let captured = self.action.capture_with(
            target,
            availability,
            menu::Actionable::same_presented,
            window,
        );
        let summary = if !plain.is_available() && !edited.is_available() {
            "Unavailable for this session"
        } else {
            match self.split {
                Split::Restart => "Resume a conversation in this session",
                Split::Replace if shell => "Start a fresh shell",
                Split::Replace => "Start a fresh conversation",
            }
        };
        let item = |with: bool| {
            let (label, icon, description, unavailable) = if with {
                (
                    self.split.with_label(),
                    Icon::Adjust,
                    with_description.clone(),
                    !edited.is_available(),
                )
            } else {
                (
                    self.split.label(),
                    self.split.action().icon(),
                    plain_description.clone(),
                    !plain.is_available(),
                )
            };
            let (pane, captured, split) = (self.pane.clone(), captured.clone(), self.split);
            let item_id = format!("{id}-{}", if with { "with" } else { "plain" });
            let help = match &description {
                Line::App(words) if split == Split::Restart && !unavailable => {
                    restart::with_job_warning(
                        HostSentence::new(format!("{item_id}-help")).text(words.clone()),
                    )
                }
                Line::App(words) if !unavailable && matches!(split, Split::Replace) => {
                    stop::cleanup_help(words.clone())
                }
                Line::App(words) => HoverHelp::tooltip(words.clone()),
                Line::Sentence(sentence) => restart_help(
                    sentence.clone().with_id(format!("{item_id}-help")),
                    unavailable,
                ),
            };
            let item = MenuItem::new(item_id, icon, label, help, Role::MenuItem);
            let item = match description {
                Line::App(words) => item.description(words),
                Line::Sentence(sentence) => item.description_sentence(sentence),
            };
            item.disabled(unavailable)
                .discards(!with && discards)
                .focus(&self.items[if with { WITH } else { PLAIN }])
                .on_click(move |_, window, cx| {
                    if let Some(target) = captured.shown_before_press(cx) {
                        let mark = Mark::take(cx);
                        let _ = pane.update(cx, |pane, cx| {
                            pane.caret_choice(split, target, with, &mark, window, cx)
                        });
                    }
                })
        };
        let (first, last) = (
            self.items[PLAIN].clone(),
            self.last(setting.as_ref()).clone(),
        );
        let setting = setting.map(|link| {
            const WORDS: &str = "Turn on session resumption for this agent";
            let (pane, captured, split) = (self.pane.clone(), captured.clone(), self.split);
            MenuItem::new(
                format!("{id}-settings"),
                Icon::Settings,
                link.label(),
                HoverHelp::tooltip(WORDS),
                Role::MenuItem,
            )
            .description(WORDS)
            .focus(&self.items[SETTING])
            .on_click(move |_, window, cx| {
                if let Some(target) = captured.shown_before_press(cx) {
                    let mark = Mark::take(cx);
                    let _ = pane.update(cx, |pane, cx| {
                        pane.open_menu_setting(split, target, &link, &mark, window, cx)
                    });
                }
            })
        });
        let (tabbed, shift_tabbed) = (self.pane.clone(), self.pane.clone());
        panel
            // Home and End, the old menu's: the layer manager's menu context binds only Up and Down.
            .on_key_down(home_end_keys(first, last))
            // Tab and Shift+Tab close the menu with focus back where it was before it opened (see the type's docs).
            // Handled before the root's handler, which would walk the menu's choices.
            .on_action(move |_: &FocusNext, window, cx| tab_out(&tabbed, window, cx))
            .on_action(move |_: &FocusPrevious, window, cx| tab_out(&shift_tabbed, window, cx))
            .child(MenuHeader::app(self.split.label(), summary))
            .child(
                div()
                    .id(SharedString::from(format!("{id}-items")))
                    .role(Role::Menu)
                    .aria_label(self.split.label())
                    .flex()
                    .flex_col()
                    .child(item(false))
                    .child(item(true))
                    .children(setting),
            )
    }
}

/// Tab or Shift+Tab in `pane`'s open caret menu: close it, which returns focus where it was before the menu opened
/// (R-TB8SP), through the layer manager's Tab close ([`layers::close_on_tab`]), which swallows only the key's held
/// repeats. Since the focus coordinator now swallows fresh presses only for Escape, a plain close or a dismissal would
/// behave the same; the Tab close is kept so a second Tab still goes on from where focus went back to, as R-TB8SP's
/// caret rule means.
fn tab_out(pane: &WeakEntity<SessionPane>, window: &mut Window, cx: &mut App) {
    let open = pane
        .upgrade()
        .and_then(|pane| pane.read(cx).header.menu.map(|(_, layer)| layer));
    if let Some(layer) = open {
        layers::close_on_tab(layer, window, cx);
    }
}

/// While Delete is pending, the spinner and the same label the row draws ([`delete::in_flight`]) replace the
/// header actions.
fn delete_progress(key: &str, label: &'static str, step: u8, cx: &App) -> impl IntoElement {
    let ink = theme::color(theme::palette(cx).accent);
    div()
        .id(SharedString::from(format!(
            "session-header-delete-progress-{key}"
        )))
        .debug_selector(|| "session-header-delete-progress".into())
        .role(Role::Status)
        .aria_label(label)
        .flex()
        .flex_row()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .whitespace_nowrap()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ink)
        .child(spinner_icon(step, px(12.), ink))
        .child(label)
}
