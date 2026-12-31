//! The Agent tab's model field: a text field with a list floating under it, ported from the old launcher's model
//! combobox (`launch_controls.rs`, `LaunchControls`, and its handlers in `list/create_form.rs`, at reference commit
//! `24bc0580`).
//!
//! The field has the following behaviors.
//!
//! - **Closed**, the field shows the chosen model, or "Agent default", with a label note saying how many catalog
//!   models the agent type has. The field grows within the model and permissions row, and the list matches its width.
//! - **Focusing it**, or a click, Up or Down in the focused field while its list is closed, opens the list (R-CE2QH).
//!   An applied custom id stays selected for copying or editing. Unapplied text stays as a filter. Otherwise the
//!   field opens empty with the current choice as its placeholder. Typing opens it too. The list
//!   has the default, the agent type's catalog models (or every type's, after the "Show models from all agents"
//!   row), filtered by what is typed. The list is the layer manager's non-focusing popover, so focus and every key stay
//!   in the field; Up and Down move the highlighted row (the field hands them over instead of moving its caret), which
//!   the list scrolls into view, at most 260 pixels tall; a click on a row picks it.
//! - **Enter** applies the highlighted row, or else what was typed ([`super::super::model::model_enter_target`]), and
//!   closes the list on success. A refused id stays in the field with the reason under it.
//!   In every mode, Restart with included, Enter only chooses, with the list open or closed: a
//!   typed model is never launched by the key that entered it, and Launch (or Restart) is a separate press (the old
//!   launcher's "choosing a model must not submit the launcher"; R-YPHS5 gives the model field its own Enter rule). A
//!   held Enter (an auto-repeat) applies nothing, as the old field's did. Restart with holds the agent type, so its
//!   list offers no other agent's models.
//! - **Leaving the field** by Tab or a press elsewhere closes the list and applies what was typed, as Enter would
//!   (R-BFTM7). Launch then sends the model the user last saw in the field. With nothing typed it chooses nothing: the
//!   arrows alone are browsing. Picking a template resolves typed text the same way first, since the text is the older
//!   choice. A press elsewhere counts whether or not it moves focus ([`Launcher::model_pressed_outside`]): on macOS a
//!   click focuses no button, and nowhere does a click on the launcher's empty space.
//! - **Text that can't be applied stays**, with its reason, and Launch is refused until it is settled
//!   ([`Launcher::model_pending`]). It is tried again by itself when an agent type is chosen or the catalog answers
//!   ([`Launcher::retry_typed_model`]), except that the catalog changes no text the user has focus in. A row that left
//!   the list is different: its text is not tried by itself, and goes once another agent type is chosen.
//! - **Switching to another app** is not leaving the field, though GPUI reports it with the same focus events. The text,
//!   its reason, the highlighted row and the open or closed list stay as they were (R-BFTM7,
//!   [`Launcher::watch_list`]).
//! - **Escape** closes the list and puts the chosen model back in the field, discarding what was typed.
//! - **The chosen model shown to a user still in the field** is selected, so the next key replaces it.
//!   Moving the caret first edits the id in place. Words that are no id ("Agent default", or an id's spelled-out
//!   form) are only the focused field's placeholder, so no key can make them part of a typed id
//!   ([`Launcher::shown_model`]).
//!
//! The rows are drawn from the launcher's own state by the launcher's shared floating-list view (`field_list`); the
//! launcher keeps the highlighted row and the show-all switch, which no other surface shares, and what is typed is the
//! field's own text.

use farhelm_proto::{LaunchHarness, launcher::is_catalog_family_word};
use gpui::{
    AnyElement, App, Context, DispatchPhase, Div, InteractiveElement as _, IntoElement,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, canvas, div, px,
};

use super::changed::Changed;
use super::field_list::{Drawn, FieldList, step};
use super::{
    Launcher,
    choices::{MODEL_ROW_CONTROL_HEIGHT, status_line},
    label_with_note, row,
};
use crate::components::{HoverHelp, OptionRow, Role, Vertical, option_heading};
use crate::host_text::{HostSentence, HostText};
use crate::launcher::draft::{Field, LaunchDraft, Mode, RestartBaseline, Tab, harness_label};
use crate::launcher::model::{
    ModelEnterTarget, ModelOption, NEEDS_HARNESS, OLDER_MODELS, family_target, model_enter_target,
    model_options, owned_elsewhere_message,
};
use crate::launcher::request::CatalogIncompatibility;
use crate::launcher::words::{EXPERIMENTAL_BADGE, EXPERIMENTAL_HINT};
use crate::theme;

/// What the model field and its first row say for the agent type's own configured model.
pub(super) const HARNESS_DEFAULT: &str = "Agent default";
/// The list's element id, which tests find it by.
const MODEL_LIST: &str = "launcher-model-list";

/// Why text typed in the model field has not become the draft's model.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Unapplied {
    /// A family word typed before the catalog was read. Only the catalog can turn it into a model.
    Loading,
    /// The same, after the catalog read failed.
    ListUnread,
    /// The catalog answered while the user was in the field. Its arrival changes no text they are in (R-RBT5F), so the
    /// text waits for them to press Enter or leave.
    ListArrived,
    /// The row the user had moved to left the list. Unlike the others this is never tried again on its own: the text
    /// was a filter for a row the user chose, so applying it as an ID would launch something they didn't choose
    /// (R-0S9JG, R-WHFSN).
    StaleRow,
    /// The model needs an agent, belongs to another agent, or has an invalid ID or provider.
    Refused(String),
}

impl Unapplied {
    /// The line under the field.
    fn words(&self) -> SharedString {
        match self {
            Unapplied::Loading => "Models are still loading.".into(),
            Unapplied::ListUnread => {
                "Couldn't look up this model because the model list didn't load. Retry, or enter a full model ID."
                    .into()
            }
            Unapplied::ListArrived => {
                "Model list loaded. Press Enter to apply what you typed.".into()
            }
            Unapplied::StaleRow => super::search::STALE_ROW.into(),
            Unapplied::Refused(words) => words.clone().into(),
        }
    }
}

/// What asked for the typed text to be resolved ([`Launcher::resolve_typed_model`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Resolving {
    /// Enter in the field, which also works the list: it can switch the rows and pick a row with nothing typed.
    Enter,
    /// The user went on to something else (left the field, picked a template), or what blocked the text has gone.
    Leaving,
}

/// Why text that could not be applied is tried again ([`Launcher::retry_typed_model`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum RetryAfter {
    /// The user did something that may have settled it: chose an agent type, came back to the Agent tab, pressed
    /// Retry. The text is tried even with focus still in the field, where a click on macOS leaves it.
    UserAction,
    /// The model catalog answered, which the user did not cause. It changes no text they are in (R-RBT5F).
    CatalogAnswer,
}

/// What the model field holds besides the draft: the open list and what the user is doing in it. None of it is shared
/// with any other surface. Focusing the field starts the highlight over, and the error too unless it explains text
/// that is still in the field; the show-all switch stays as the user left it while the launcher is open.
#[derive(Default)]
pub(super) struct ModelField {
    /// The list under the field. Its own index highlight goes unused here: see `highlighted`.
    list: FieldList,
    /// The row the user moved to with the arrows, by what it stands for rather than where it sits. The rows change
    /// under a still highlight (the catalog read answering inserts models ahead of Show all), and an index would then
    /// name whatever row moved into its place, so Enter would apply a model the user never moved to (R-0S9JG,
    /// R-ZQ9X6). Cleared whenever the list closes, the field is focused again, the user types, or Show all switches the
    /// rows.
    highlighted: Option<ModelOption>,
    /// Whether the list shows every agent type's models.
    show_all: bool,
    /// Whether the field's text is something the user typed and the draft doesn't have yet, rather than the chosen
    /// model. It outlives the open list, because text that could not be applied stays in the closed field. Whoever
    /// resyncs the fields has to leave such text alone ([`Launcher::sync_fields`]).
    typed: bool,
    /// The draft's model when the list opened or a template last changed the choice. A catalog reply can turn a
    /// custom id into a known one without changing this value. Leave the user's text and caret alone then (R-RBT5F).
    list_model: Option<String>,
    /// Whether the open field still holds that id for editing. Enter can delete a selection before we see the key
    /// ([`Launcher::keep_chosen_model`]). An intentional deletion, on the other hand, must leave the field empty.
    kept_id: bool,
    /// Why the text (or the row Enter was pressed on) was not applied. It goes with what it is about: with the text
    /// (typing, Escape, Enter in the emptied field, a later choice of the model by any control), and with nothing typed
    /// also when the user leaves the field. With text still in the field it stays when focus leaves, so the user can
    /// follow it to the agent it names. Typed text in a drawn field without focus always has one.
    error: Option<Unapplied>,
    /// Settling Model on mouse-down can add or remove several lines at once. Hold them
    /// and the footer height until release so the click still lands on the same control.
    shown_at_press: Option<PressLines>,
}

/// Only the layout waits. The clicked control needs the settled draft immediately.
/// Restart's marker text comes from the immutable baseline, but an effort warning
/// names the effort the new model may just have cleared.
struct PressLines {
    /// The width of the Effort segments determines how much space Model can take.
    efforts: Vec<farhelm_proto::LaunchEffort>,
    error: Option<Unapplied>,
    model_changed: bool,
    effort_changed: bool,
    notice: Option<String>,
    incompatibility: Option<CatalogIncompatibility>,
    effort: (Option<farhelm_proto::LaunchEffort>, bool),
}

impl ModelField {
    /// A switch can retry an ID or hand it to a custom agent. A stale row's filter
    /// belongs to the old agent, and a shell has nowhere to put even a valid ID.
    pub(super) fn switch_drops_model_input(&self, target: LaunchHarness) -> bool {
        self.typed && (self.error == Some(Unapplied::StaleRow) || !target.offers_model())
    }

    /// Whether a mouse press outside the field is still held, so that nothing the press takes away may move a control.
    pub(super) fn press_held(&self) -> bool {
        self.shown_at_press.is_some()
    }

    /// End the hold as a launch goes out. A key can ask for one while the button is down, and what the launch has to say
    /// must show at once.
    pub(super) fn forget_press(&mut self) {
        self.shown_at_press = None;
    }
}

/// The chosen model in words: its id, spelled out while it holds an invisible character (`shown_text`; the old field
/// showed a seeded model escaped too), or the agent type's default. It is the closed field's text while the user is
/// elsewhere, and always its placeholder. For the text a focused field may hold, see [`Launcher::shown_model`].
pub(super) fn model_display(draft: &LaunchDraft) -> String {
    match &draft.agent.model {
        Some(model) => super::shown_text::display(model),
        None => HARNESS_DEFAULT.to_owned(),
    }
}

/// Why the draft can't take what Enter would choose, in the words shown under the field, or `None` when it can.
fn refusal(target: &ModelEnterTarget) -> Option<String> {
    match target {
        ModelEnterTarget::Nothing
        | ModelEnterTarget::Option(_)
        | ModelEnterTarget::Custom { .. } => None,
        ModelEnterTarget::InvalidModel(reason) => Some(reason.clone()),
        ModelEnterTarget::NeedsHarness(_) => Some(NEEDS_HARNESS.to_owned()),
        ModelEnterTarget::NeedsHarnessForFamily => {
            Some("Choose an agent for this model family".to_owned())
        }
        ModelEnterTarget::OwnedElsewhere { id, chosen, owners } => {
            Some(owned_elsewhere_message(id, *chosen, owners))
        }
    }
}

impl Launcher {
    /// Capture the lines before blur or the outside press applies a typed model.
    fn press_lines(&self) -> PressLines {
        let stored = match &self.draft.mode {
            Mode::RestartWith(restart) => match &restart.baseline {
                RestartBaseline::Agent(agent) => Some(agent),
                RestartBaseline::Command(_) => None,
            },
            _ => None,
        };
        let agent = &self.draft.agent;
        PressLines {
            efforts: agent
                .harness
                .map(|h| self.displayed_efforts(h))
                .unwrap_or_default(),
            error: self.model_field.error.clone(),
            model_changed: stored.is_some_and(|old| old.model != agent.model),
            effort_changed: stored.is_some_and(|old| old.effort != agent.effort_value()),
            notice: self.notice.clone(),
            incompatibility: self.draft.catalog_incompatibility(self.catalog.as_deref()),
            effort: (agent.effort, agent.model.is_some()),
        }
    }

    /// Keep a segment under the pointer even if settling Model removes a neighbor.
    pub(super) fn held_efforts(&self) -> Option<&[farhelm_proto::LaunchEffort]> {
        self.model_field
            .shown_at_press
            .as_ref()
            .map(|lines| lines.efforts.as_slice())
    }

    /// Only the two markers a model edit can change need to wait for release.
    pub(super) fn held_marker(&self, field: Changed) -> Option<bool> {
        let lines = self.model_field.shown_at_press.as_ref()?;
        match field {
            Changed::Model => Some(lines.model_changed),
            Changed::Effort => Some(lines.effort_changed),
            _ => None,
        }
    }

    /// A missing notice at mouse-down must stay missing too.
    pub(super) fn shown_notice(&self) -> Option<&String> {
        match &self.model_field.shown_at_press {
            Some(lines) => lines.notice.as_ref(),
            None => self.notice.as_ref(),
        }
    }

    /// Both rows must draw the same diagnostic even when it changes fields.
    pub(super) fn shown_incompatibility(&self) -> Option<CatalogIncompatibility> {
        match &self.model_field.shown_at_press {
            Some(lines) => lines.incompatibility.clone(),
            None => self.draft.catalog_incompatibility(self.catalog.as_deref()),
        }
    }

    /// The effort and presence of a model that the visible warning describes.
    pub(super) fn shown_effort(&self) -> (Option<farhelm_proto::LaunchEffort>, bool) {
        match &self.model_field.shown_at_press {
            Some(lines) => lines.effort,
            None => (self.draft.agent.effort, self.draft.agent.model.is_some()),
        }
    }

    /// Whether the model list is open: opened by the field and not since closed by the layer manager.
    pub(super) fn model_list_open(&self, window: &Window, cx: &App) -> bool {
        self.model_field.list.is_open(window, cx)
    }

    /// Only an edit filters the list or asks Enter to resolve a model. A kept id can itself be a family word, which
    /// would otherwise wait for the catalog or select a different model. Trim only the query so a refusal keeps
    /// the user's original text.
    fn model_query(&self, cx: &App) -> String {
        if self.model_field.typed {
            self.model_input.text(cx).trim().to_owned()
        } else {
            String::new()
        }
    }

    /// The list's rows for what is typed now. Restart with holds the agent type, so there the list never offers other
    /// agents' models, and has no show-all row (the old launcher's fixed-harness list).
    fn model_rows(&self, cx: &App) -> Vec<ModelOption> {
        let mut rows = model_options(
            self.catalog.as_deref().unwrap_or_default(),
            self.draft.agent.harness,
            &self.model_query(cx),
            self.model_field.show_all,
        );
        if self.draft.holds(Field::AgentType) {
            rows.retain(|row| *row != ModelOption::ShowAll);
        }
        rows
    }

    /// Where the row the user moved to sits in `rows` now, if it is still among them.
    fn explicit_model_index(&self, rows: &[ModelOption]) -> Option<usize> {
        let highlighted = self.model_field.highlighted.as_ref()?;
        rows.iter().position(|row| row == highlighted)
    }

    /// The highlighted row's index in `rows`: the row the user moved to, or else the one a typed family word supplies
    /// until the user moves. Both are resolved against the current rows, so a catalog read that settles while the
    /// field is open moves the highlight with its row rather than leaving it on the row that took its place.
    ///
    /// A row the user moved to that has left the list leaves nothing highlighted rather than the family word's row, so
    /// the list never draws as selected a row that Enter would not act on ([`Launcher::model_enter`]).
    fn model_highlight(&self, rows: &[ModelOption], cx: &App) -> Option<usize> {
        if self.model_field.highlighted.is_some() {
            return self.explicit_model_index(rows);
        }
        let target = family_target(
            self.catalog.as_deref().unwrap_or_default(),
            self.draft.agent.harness,
            &self.model_query(cx),
        );
        match target {
            Some(ModelEnterTarget::Option(option)) => rows.iter().position(|row| *row == option),
            _ => None,
        }
    }

    /// Whether the draft's agent type takes its model from this field. One with no model choice has none, and a custom
    /// agent has a plain field of its own.
    fn takes_catalog_model(&self) -> bool {
        self.draft
            .agent
            .harness
            .is_none_or(|harness| harness.offers_model() && !harness.uses_custom_catalog())
    }

    /// Whether the field holds a model not yet applied, which no launch may leave out. Only where the field is shown:
    /// elsewhere the refusal would name something the user can't see or correct.
    pub(super) fn model_pending(&self) -> bool {
        self.draft.tab == Tab::Agent && self.takes_catalog_model() && self.has_model_input()
    }

    /// Switching to Command hides unapplied text but keeps it for a return to Agent.
    pub(super) fn has_model_input(&self) -> bool {
        self.model_field.typed || self.model_field.error.is_some()
    }

    /// Whether the pending text only waits for the model catalog, so the user has nothing to correct.
    pub(super) fn model_waits_for_catalog(&self, cx: &App) -> bool {
        self.model_field.typed
            && self.model_field.highlighted.is_none()
            && self.catalog.is_none()
            && self.catalog_error.is_none()
            && is_catalog_family_word(&self.model_query(cx))
    }

    /// Opening the list starts over at the chosen model. Unapplied text keeps its reason and filtered rows so the
    /// user can correct it.
    pub(super) fn model_focused(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Escape in an open list discards unapplied text. Focusing the read-only
        // field during a save must not arm that edit.
        if self.hook_save_holds_form(cx) {
            return;
        }
        self.model_field.highlighted = None;
        if !self.model_field.typed {
            self.model_field.error = None;
            self.show_open_choice(window, cx);
        }
        self.open_model_list(window, cx);
        cx.notify();
    }

    /// Keep a custom id editable since the user can't pick it from the list. Until the catalog answers, any id
    /// might be custom. Only ever select the literal id, never a display spelling of invisible characters (R-3K9DF).
    fn show_open_choice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shown = model_display(&self.draft);
        self.model_field.kept_id = self.draft.agent.model.as_deref() == Some(shown.as_str())
            && !self.draft.agent.harness.is_some_and(|harness| {
                let id = harness.catalog_model_id(&shown);
                self.catalog
                    .as_deref()
                    .unwrap_or_default()
                    .iter()
                    .any(|entry| entry.offered_by(harness) && entry.id == id)
            });
        if self.model_field.kept_id {
            self.show_chosen_model(window, cx);
        } else {
            self.model_input.set_text("", window, cx);
        }
    }

    /// The field lost focus: apply what was typed, or show the chosen model again if nothing was.
    pub(super) fn model_blurred(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model_field.typed {
            self.settle_typed_model(window, cx);
        } else {
            self.close_model_list(window, cx);
        }
        cx.notify();
    }

    /// A press landed outside the field. That is the user leaving it even where the press moves no focus (the module
    /// docs), so typed text is settled now, before the click it belongs to is finished: Launch must send that model.
    ///
    /// Call it once the press has been dispatched. The layer manager has then closed the list, unless the press was on
    /// the list itself, which is still the field's.
    fn model_pressed_outside(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model_field.typed && !self.model_list_open(window, cx) {
            self.settle_typed_model(window, cx);
            cx.notify();
        }
    }

    /// The window-wide listeners for the end of a press outside the field, drawn with every form. The field can't listen
    /// itself: it may be gone by then, when a template that waited for the model list chooses a custom agent under the
    /// held button. A release can also go unheard altogether, as when the compositor takes over a press on the window's
    /// edge to resize it. The pointer coming back with no button down says so.
    pub(super) fn model_release_watch(cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let weak = cx.weak_entity();
        canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                let released = weak.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                        let _ =
                            released.update(cx, |launcher, cx| launcher.model_press_released(cx));
                    }
                });
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture
                        && event.pressed_button != Some(MouseButton::Left)
                    {
                        let _ = weak.update(cx, |launcher, cx| launcher.model_press_released(cx));
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }

    /// Once the press ends the lines can catch up with the draft.
    fn model_press_released(&mut self, cx: &mut Context<Self>) {
        if self.model_field.shown_at_press.take().is_some() {
            cx.notify();
        }
    }

    /// Apply text the user has moved on from: they left the field, or picked a template, which is the later choice.
    /// Afterwards the field shows the chosen model, or keeps the text with its reason. Does nothing with nothing typed,
    /// or on the Command tab, where applying a model would choose an agent and so switch the tab under the user.
    pub(super) fn settle_typed_model(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.model_field.typed || self.draft.tab != Tab::Agent {
            return;
        }
        if self.model_field.error != Some(Unapplied::StaleRow) {
            self.resolve_typed_model(Resolving::Leaving, window, cx);
        }
        // Refused text keeps its list open only for a user who is still in the field.
        if self.model_field.typed && !self.model_input.focus_handle(cx).is_focused(window) {
            self.hide_model_list(window, cx);
        }
    }

    /// Try text that could not be applied again, since `after` may have removed what was in its way. Without this the
    /// first press after fixing the cause would be refused.
    ///
    /// When the catalog answers while the field has focus, nothing typed there changes (R-RBT5F), even with the list
    /// closed by a press elsewhere that left focus here. Only the reason follows the news: a loaded list says how to
    /// apply the text, and a failed read says that a family word could not be looked up. Enter, leaving the field or the
    /// next press elsewhere resolves the text. Text is never tried on the Command tab
    /// ([`Launcher::settle_typed_model`]); coming back to the Agent tab tries it.
    pub(super) fn retry_typed_model(
        &mut self,
        after: RetryAfter,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.model_field.typed
            || self.draft.tab != Tab::Agent
            || self.model_field.error == Some(Unapplied::StaleRow)
        {
            return;
        }
        // A model choice can switch agents and retire the question. Keep the reason
        // current, but wait to apply the text until the question releases the draft.
        if after == RetryAfter::CatalogAnswer
            && (self.hook_save_holds_form(cx)
                || self.model_input.focus_handle(cx).is_focused(window))
        {
            // Say that Enter applies the text only where it does. Text that also wants an agent goes on asking for one,
            // and with a row highlighted Enter picks that row, so nothing said about the text would be true.
            let refusal = self.typed_model_refusal(cx);
            let on_a_row = self.model_field.highlighted.is_some();
            self.model_field.error = match self.model_field.error.take() {
                Some(_) if self.catalog.is_some() && on_a_row => None,
                Some(_) if self.catalog.is_some() => {
                    Some(refusal.map_or(Unapplied::ListArrived, Unapplied::Refused))
                }
                Some(Unapplied::Loading) => Some(Unapplied::ListUnread),
                other => other,
            };
        } else {
            // The retry follows another edit, whose notice the user has not read yet.
            let notice = self.notice.clone();
            self.settle_typed_model(window, cx);
            self.notice = self.notice.take().or(notice);
        }
        cx.notify();
    }

    /// Restore the focused editor or retry pending text before drawing the unlocked
    /// form. The reply belongs to an earlier edit, so applying it cannot dismiss the
    /// save acknowledgment or authorize a launch that was unavailable at the press.
    pub(super) fn resume_model_retry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model_input.focus_handle(cx).is_focused(window) {
            // Focus gained during the save left the display label in the editor.
            // Keep pending input intact, but never let typing extend “Agent default”.
            self.keep_chosen_model(window, cx);
        } else {
            let saved = self.hook_setup_saved;
            self.retry_typed_model(RetryAfter::CatalogAnswer, window, cx);
            self.hook_setup_saved = saved;
        }
    }

    /// The user chose an agent type, by hand or with a template; `before` is the one the draft had. Text that could not be
    /// applied is tried under the new one ([`Launcher::retry_typed_model`]). Text whose highlighted row had left the list
    /// is not, because it was a filter for a row of the earlier agent's list. Kept, it would sit there unapplied and
    /// refuse Launch over a row the user has moved on from, so a real change of agent drops it with its message.
    pub(super) fn follow_agent_choice(
        &mut self,
        before: Option<LaunchHarness>,
        after: RetryAfter,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.model_field.error == Some(Unapplied::StaleRow) && self.draft.agent.harness != before
        {
            self.drop_typed_model(window, cx);
        } else {
            self.retry_typed_model(after, window, cx);
        }
    }

    /// Give up typed text because something later chose the model. Call it once the draft holds that choice, which the
    /// field then shows. Does nothing with nothing typed, so a list the user is only browsing stays open.
    pub(super) fn drop_typed_model(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model_field.typed || self.model_field.error.is_some() {
            self.close_model_list(window, cx);
        }
    }

    /// Drop typed text once the draft's agent type no longer takes its model from this field.
    pub(super) fn drop_hidden_model(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.takes_catalog_model() {
            self.drop_typed_model(window, cx);
        }
    }

    /// Hand the trimmed text to a custom agent's own model field. That field has its own validation rules.
    pub(super) fn typed_model_for_custom_agent(&self, cx: &App) -> Option<String> {
        (self.model_field.typed && self.model_field.error != Some(Unapplied::StaleRow))
            .then(|| self.model_query(cx))
    }

    /// Only nonblank text leaves a choice pending. Whitespace alone behaves like clearing the filter, so an arrow
    /// highlight followed by Tab still counts as browsing.
    ///
    /// An edit that ends at the chosen model already on show in a closed field typed nothing
    /// ([`Launcher::keep_chosen_model`]). Read the editor directly here since this edit starts the query.
    ///
    /// Typing here is an edit like any other for a template still waiting for the model list, though the draft changes
    /// only once the text is applied: applied over it, the template could replace the newer model.
    pub(super) fn model_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.model_field.typed
            && !self.model_list_open(window, cx)
            && self.model_input.text(cx).as_ref() == self.shown_model(window, cx)
        {
            return;
        }
        self.drop_waiting_templates(cx);
        self.model_field.kept_id = false;
        self.model_field.typed = !self.model_input.text(cx).trim().is_empty();
        self.model_field.error = None;
        self.model_field.highlighted = None;
        if !self.model_list_open(window, cx) {
            self.open_model_list(window, cx);
        }
        cx.notify();
    }

    /// Up or Down in the field: move the highlighted row, wrapping. On a closed list it first opens it, as focusing the
    /// field does; otherwise a user without a pointer would have to leave the field and come back to see its models.
    pub(super) fn model_arrow(
        &mut self,
        arrow: Vertical,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.hook_save_holds_form(cx) {
            return;
        }
        if !self.model_list_open(window, cx) {
            self.model_focused(window, cx);
        }
        let rows = self.model_rows(cx);
        if let Some(next) = step(self.model_highlight(&rows, cx), arrow, rows.len()) {
            self.model_field.highlighted = rows.get(next).cloned();
            // The user has answered the vanished row by moving on to another. And from here Enter picks this row, so
            // the line saying that it applies the text would be wrong.
            if matches!(
                self.model_field.error,
                Some(Unapplied::StaleRow | Unapplied::ListArrived)
            ) {
                self.model_field.error = None;
            }
            cx.notify();
        }
    }

    /// Enter in the field: apply what the open list's highlighted row or the typed text means. Text kept in the field
    /// counts even with the list closed, as a press outside that left focus here leaves it. It never presses the main
    /// action, in any mode (the module docs).
    pub(super) fn model_enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.keep_chosen_model(window, cx);
        if self.model_field.typed || self.model_list_open(window, cx) {
            self.resolve_typed_model(Resolving::Enter, window, cx);
        }
        cx.notify();
    }

    /// Put the chosen model back if Enter took it away. In an open list this matters when Enter leaves the list
    /// open (a vanished row or Show all). Leave an intact selection or caret there alone.
    ///
    /// The text is selected for the user still in the field, and where a platform hands Enter on as a typed line feed
    /// the field drops the line feed but also the selection it replaced
    /// ([`crate::components::TextInputEvent::Changed`]). Without this the field could go blank or its list reopen.
    /// Held repeats of Enter come here too. Both reach the field before the edit's own event.
    pub(super) fn keep_chosen_model(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let lost_selection = self.model_field.kept_id
            && self.model_field.list_model.as_deref() != Some(self.model_input.text(cx).as_ref());
        if !self.model_field.typed && (!self.model_list_open(window, cx) || lost_selection) {
            self.show_chosen_model(window, cx);
        }
    }

    /// The text the closed field holds while nothing typed waits in it: the chosen model in words, or nothing when those
    /// words are no id and the user is in the field. "Agent default" and the spelled-out form of an id with invisible
    /// characters would otherwise become part of what is typed next, or be saved as an id (R-3K9DF); the placeholder
    /// shows them there instead.
    fn shown_model(&self, window: &Window, cx: &App) -> String {
        let shown = model_display(&self.draft);
        let is_the_id = self.draft.agent.model.as_deref() == Some(shown.as_str());
        if is_the_id || !self.model_input.focus_handle(cx).is_focused(window) {
            shown
        } else {
            String::new()
        }
    }

    /// Bring the field in step with a draft that something else changed ([`Launcher::sync_fields`]). The placeholder
    /// always names the model the draft holds now. While browsing, follow a new choice from a template shortcut
    /// but leave the selection alone when only the catalog or folder history arrived (R-RBT5F).
    pub(super) fn sync_model_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model_input
            .set_placeholder(model_display(&self.draft), window, cx);
        if self.model_field.typed {
            return;
        }
        if self.model_list_open(window, cx) {
            if self.model_field.list_model != self.draft.agent.model {
                self.model_field
                    .list_model
                    .clone_from(&self.draft.agent.model);
                self.show_open_choice(window, cx);
            }
        } else if self.model_input.text(cx).as_ref() != self.shown_model(window, cx) {
            self.show_chosen_model(window, cx);
        }
    }

    /// Show the chosen model ([`Launcher::shown_model`]). For a user still in the field it is
    /// selected, so what they type next replaces it instead of joining it.
    fn show_chosen_model(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.shown_model(window, cx);
        if self.model_input.text(cx).as_ref() != shown {
            self.model_input.set_text(shown, window, cx);
        }
        if self.model_input.focus_handle(cx).is_focused(window) {
            self.model_input.select_all(window, cx);
        }
    }

    /// Turn the highlighted row or the typed text into the draft's model, or say why it can't be. This is the one
    /// meaning typed text has, whether Enter or leaving the field asks (R-BFTM7). A choice closes the list. A refusal
    /// changes nothing but [`ModelField::error`].
    fn resolve_typed_model(&mut self, by: Resolving, window: &mut Window, cx: &mut Context<Self>) {
        // Blur can run after the answer that caused it, including a press outside the field.
        if self.hook_save_holds_form(cx) {
            return;
        }
        // The row that switches the list's contents names no model, so leaving on it resolves the text.
        if by == Resolving::Leaving && self.model_field.highlighted == Some(ModelOption::ShowAll) {
            self.model_field.highlighted = None;
        }
        let typed = self.model_query(cx);
        // A family shortcut still needs the release catalog. Keep the text and wait, so a pending answer can't store
        // the shortcut as an ID.
        if self.catalog.is_none()
            && self.model_field.highlighted.is_none()
            && is_catalog_family_word(&typed)
        {
            if self.catalog_error.is_some() {
                self.model_field.error = Some(Unapplied::ListUnread);
            } else if by == Resolving::Leaving {
                // Enter leaves this to the field's "Loading models…" note, which is beside the user's caret.
                self.model_field.error = Some(Unapplied::Loading);
            }
            return;
        }
        let rows = self.model_rows(cx);
        let explicit = self.explicit_model_index(&rows);
        // The row the user moved to has left the list (the agent changed under the open list, say). Applying the
        // typed text instead would act on something the user did not choose, so drop the stale highlight and say why
        // nothing changed, in the search field's words for a vanished choice (R-0S9JG, R-QH32R, R-WHFSN).
        if self.model_field.highlighted.is_some() && explicit.is_none() {
            self.model_field.highlighted = None;
            self.model_field.error = Some(Unapplied::StaleRow);
            return;
        }
        let target = self.model_target(&rows, explicit, &typed);
        match target {
            ModelEnterTarget::Nothing => self.close_model_list(window, cx),
            ModelEnterTarget::Option(option) => self.pick_model(option, window, cx),
            ModelEnterTarget::Custom { id, .. } => {
                let edit = self.draft.choose_custom_model(&id, self.catalog.as_deref());
                self.close_model_list(window, cx);
                self.chose(edit, window, cx);
            }
            ModelEnterTarget::InvalidModel(_)
            | ModelEnterTarget::NeedsHarness(_)
            | ModelEnterTarget::NeedsHarnessForFamily
            | ModelEnterTarget::OwnedElsewhere { .. } => {
                self.model_field.error = refusal(&target).map(Unapplied::Refused);
            }
        }
    }

    /// What Enter would do with `typed` while the list shows `rows` and the user has moved to row `explicit`.
    fn model_target(
        &self,
        rows: &[ModelOption],
        explicit: Option<usize>,
        typed: &str,
    ) -> ModelEnterTarget {
        model_enter_target(
            rows,
            explicit,
            typed,
            self.catalog.as_deref().unwrap_or_default(),
            self.draft.agent.harness,
        )
    }

    /// Why the draft can't take the field's text as it stands, or `None` when Enter would apply it. Changes nothing.
    fn typed_model_refusal(&self, cx: &App) -> Option<String> {
        let rows = self.model_rows(cx);
        let explicit = self.explicit_model_index(&rows);
        refusal(&self.model_target(&rows, explicit, &self.model_query(cx)))
    }

    /// A row picked by a click or by Enter. Show-all only switches the list; every other row is a completed choice,
    /// which closes it and clears the last error.
    fn pick_model(&mut self, option: ModelOption, window: &mut Window, cx: &mut Context<Self>) {
        if self.hook_save_holds_form(cx) {
            return;
        }
        match option {
            ModelOption::ShowAll => {
                self.model_field.show_all = !self.model_field.show_all;
                self.model_field.highlighted = None;
            }
            ModelOption::HarnessDefault => {
                self.draft.choose_default_model();
                self.notice = None;
                self.close_model_list(window, cx);
                self.sync_model_field(window, cx);
                self.changed(cx);
            }
            ModelOption::Model { id, harness, .. } => {
                let wrapper = self.remembered_wrapper(harness, None, cx);
                let edit = self.draft.choose_catalog_model(
                    harness,
                    &id,
                    self.catalog.as_deref(),
                    wrapper.as_deref(),
                );
                let picked_agent = edit.switched_agent;
                self.close_model_list(window, cx);
                self.chose(edit, window, cx);
                if picked_agent {
                    self.check_hook_question(window, cx);
                }
            }
        }
        cx.notify();
    }

    /// Open the list under the field, as a popover that never takes focus.
    fn open_model_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model_field
            .list_model
            .clone_from(&self.draft.agent.model);
        self.model_field
            .list
            .open(MODEL_LIST, draw_model_rows, window, cx);
    }

    /// Close the list if it is open and drop the highlight, leaving typed text in the field.
    pub(super) fn hide_model_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model_field.list.close(window, cx);
        self.model_field.highlighted = None;
        self.model_field.kept_id = false;
        self.model_field.list_model = None;
    }

    /// The user is done with what the field holds: [`Launcher::hide_model_list`], and show the chosen model in place of
    /// what was typed. A reason still under the field goes too, since what it was about is gone. Left behind, it would
    /// refuse every launch ([`Launcher::model_pending`]) with nothing in the field to correct.
    fn close_model_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.hide_model_list(window, cx);
        self.model_field.typed = false;
        self.model_field.error = None;
        self.show_chosen_model(window, cx);
    }

    /// The model row: the field, its hint, and why typed text was not applied. Not drawn for an agent type that
    /// offers no model choice (R-DGSFQ: no model picker for such an agent type).
    ///
    /// It also notices a list the layer manager closed on its own, which tells the field nothing
    /// ([`FieldList::follow`]). Escape discards the text and its reason. A press outside applies the text instead
    /// ([`Launcher::model_pressed_outside`]), so here it only has nothing typed to put away.
    pub(super) fn model_row(
        &mut self,
        palette: &theme::Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Vec<AnyElement>> {
        let harness = self.draft.agent.harness;
        if harness.is_some_and(|harness| !harness.offers_model()) {
            return None;
        }
        if self.model_field.list.follow(window, cx)
            && (self.model_field.list.escaped() || !self.model_field.typed)
        {
            self.close_model_list(window, cx);
        }
        let tracker = self
            .model_field
            .list
            .track_anchor("launcher-model-anchor", window, cx);
        let hint = match harness {
            _ if self.catalog.is_none()
                && self.catalog_error.is_none()
                && self.model_field.list.opened()
                && is_catalog_family_word(&self.model_query(cx)) =>
            {
                "Loading models…".to_owned()
            }
            Some(harness) => {
                let count = self
                    .catalog
                    .as_deref()
                    .unwrap_or_default()
                    .iter()
                    .filter(|model| model.offered_by(harness))
                    .count();
                format!("{count} for {}", harness_label(harness))
            }
            None => "Choose an agent".to_owned(),
        };
        let weak = cx.weak_entity();
        let field = self
            .launcher_input(
                "launcher-model",
                &self.model_input,
                "Model",
                HoverHelp::tooltip(
                    "Type to filter models, use a short family name, or enter a custom model ID.",
                ),
            )
            .height(MODEL_ROW_CONTROL_HEIGHT)
            .monospace()
            .on_vertical(move |arrow, window, cx| {
                let _ = weak.update(cx, |launcher, cx| launcher.model_arrow(arrow, window, cx));
            });
        let control = div()
            .relative()
            .min_w_0()
            // Reads the press before anything has acted on it and acts once everything has: by then the layer manager
            // has closed the list for a press outside it.
            .on_mouse_down_out(cx.listener(|launcher, event: &MouseDownEvent, window, cx| {
                launcher.model_field.shown_at_press =
                    (event.button == MouseButton::Left).then(|| launcher.press_lines());
                cx.defer_in(window, |launcher, window, cx| {
                    launcher.model_pressed_outside(window, cx);
                });
            }))
            // When the field kept focus, reopening the list still has to select a custom id. A click in the
            // already open field lets the user position the caret instead.
            .capture_any_mouse_down(cx.listener(|launcher, _, window, cx| {
                if launcher.model_input.focus_handle(cx).is_focused(window) {
                    cx.defer_in(window, |launcher, window, cx| {
                        if !launcher.model_list_open(window, cx) {
                            launcher.model_focused(window, cx);
                        }
                    });
                }
            }))
            .child(field);
        let note = div()
            .id("launcher-model-hint")
            .role(Role::Label)
            .aria_label(SharedString::from(hint.clone()))
            .child(hint);
        // Enter can leave the list open with a refusal. Anchor it below the last line of the
        // remedy, even when it wraps. Only a press on the input should reopen the list.
        let mut column = div().relative().flex().flex_col().min_w_0().child(control);
        let marker = self.changed_marker(Changed::Model, palette);
        let shown = match &self.model_field.shown_at_press {
            Some(at_press) => &at_press.error,
            None => &self.model_field.error,
        };
        let status = shown.as_ref().map(|error| {
            let line = status_line("launcher-model-error", error.words(), palette);
            // Waiting for the list, or for the user once it is there, is no refusal, so it isn't drawn as one
            // (R-QXVGM).
            if matches!(error, Unapplied::Loading | Unapplied::ListArrived) {
                line.text_color(theme::color(palette.fg_1))
            } else {
                line
            }
        });
        // The user's unapplied text has first claim on this line. Until it settles, a saved
        // model's ownership says nothing about why the text still in the field was refused.
        let status = status.or_else(|| {
            let error @ CatalogIncompatibility::ModelOwnedElsewhere { .. } =
                self.shown_incompatibility()?
            else {
                return None;
            };
            Some(status_line(
                "launcher-model-error",
                error.message(&self.draft, harness?, self.shown_effort()),
                palette,
            ))
        });
        if marker.is_some() || status.is_some() {
            // The layer treats the entire anchor as inside. A press here, including in the
            // gap above the message, is outside Model (R-BFTM7). Close on the actual hit
            // so a list covering this area still receives its own presses.
            column = column.child(
                div()
                    .flex()
                    .flex_col()
                    .pt(px(super::LABEL_GAP))
                    .gap(px(super::LABEL_GAP))
                    .children(marker)
                    .children(status)
                    .capture_any_mouse_down(cx.listener(|launcher, _, window, cx| {
                        if launcher.model_list_open(window, cx) {
                            if launcher.model_field.typed {
                                // The input's deferred outside handler needs the highlighted
                                // model to settle this edit, just as for a click on bare space.
                                launcher.model_field.list.close(window, cx);
                            } else {
                                launcher.close_model_list(window, cx);
                            }
                            cx.notify();
                        }
                    })),
            );
        }
        Some(vec![
            row(
                "launcher-model-row",
                label_with_note("Model", note, palette),
                column.child(tracker),
                palette,
            )
            .into_any_element(),
        ])
    }
}

/// The open model list's rows (`field_list`): default, current models, older models under a heading, then Show all.
/// The heading is a list child so the scroll handle can still reveal the selected option.
fn draw_model_rows(
    launcher: &Launcher,
    list: Stateful<Div>,
    weak: &WeakEntity<Launcher>,
    _: &Window,
    cx: &App,
) -> Drawn {
    let palette = theme::palette(cx);
    let list = list.role(Role::ListBox).aria_label("Model");
    let options = launcher.model_rows(cx);
    let setup_held = launcher.hook_save_holds_form(cx);
    let active = launcher.model_highlight(&options, cx);
    let chosen = launcher.draft.agent.harness;
    let show_all = launcher.model_field.show_all;
    let mut children: Vec<AnyElement> = Vec::with_capacity(options.len() + 2);
    // The heading and separator shift the drawn index without adding keyboard stops.
    let mut active_child = None;
    let mut older_heading_drawn = false;
    for (index, option) in options.into_iter().enumerate() {
        if !older_heading_drawn && option.is_older() {
            children.push(option_heading(
                "launcher-model-older",
                OLDER_MODELS,
                palette,
            ));
            older_heading_drawn = true;
        }
        if option == ModelOption::ShowAll {
            // The rule between the models and the switch (`.launch-composer-listbox` draws one above it).
            children.push(
                div()
                    .h(px(1.))
                    .flex_none()
                    .bg(theme::color(palette.border_row))
                    .into_any_element(),
            );
        }
        if active == Some(index) {
            active_child = Some(children.len());
        }
        let id = match &option {
            ModelOption::HarnessDefault => "launcher-model-default".to_owned(),
            ModelOption::Model { id, harness, .. } => {
                format!("launcher-model-option-{}-{id}", harness_label(*harness))
            }
            ModelOption::ShowAll => "launcher-model-show-all".to_owned(),
        };
        let words = row_words(&id, &option, show_all, chosen);
        // A row that names an experimental integration as its agent carries the amber badge after that name, says so
        // in its accessible name and explains it on hover, as a search result for the same model does (R-X7A0R,
        // R-4J7VJ). A row without the name (only the chosen agent's models listed) has nothing to mark.
        let experimental = matches!(&option, ModelOption::Model { harness, .. } if harness.is_experimental())
            && names_harness(show_all, chosen);
        let label = if experimental {
            words
                .clone()
                .text(format!(" · {EXPERIMENTAL_BADGE}"))
                .accessible_name()
        } else {
            words.accessible_name()
        };
        let help = match option {
            ModelOption::ShowAll => "Switch which agents' models the list shows".to_owned(),
            ModelOption::Model { .. } if experimental => {
                format!("Use this model for the session. {EXPERIMENTAL_HINT}")
            }
            ModelOption::HarnessDefault | ModelOption::Model { .. } => {
                "Use this model for the session".to_owned()
            }
        };
        let selected = active == Some(index);
        let weak = weak.clone();
        children.push(
            OptionRow::new(id, label, HoverHelp::tooltip(help), Role::ListBoxOption)
                .in_popover()
                .disabled(setup_held)
                .selected(selected)
                .child(super::search::badged(
                    words,
                    experimental,
                    selected,
                    palette,
                ))
                .on_click(move |_, window, cx| {
                    let option = option.clone();
                    let _ = weak.update(cx, |launcher, cx| launcher.pick_model(option, window, cx));
                })
                .into_any_element(),
        );
    }
    Drawn {
        list,
        children,
        highlighted: active_child,
        footer: None,
    }
}

/// Whether the model rows name each model's agent: when the list shows every agent's models, or no agent is chosen yet.
fn names_harness(show_all: bool, chosen: Option<LaunchHarness>) -> bool {
    show_all || chosen.is_none()
}

/// Row `row`'s words, drawn and named the same way: the default, a model id (host text, escaped) with its agent's name
/// when the list shows more than one agent's models, or the show-all switch saying what it would do. The option takes
/// its name from them, so they are drawn without a label of their own.
fn row_words(
    row: &str,
    option: &ModelOption,
    show_all: bool,
    chosen: Option<LaunchHarness>,
) -> HostSentence {
    let words = HostSentence::new(SharedString::from(format!("{row}-words"))).named_by_parent();
    match option {
        ModelOption::HarnessDefault => words.text(HARNESS_DEFAULT),
        ModelOption::Model { id, harness, .. } => {
            let words = words.host(&HostText::from_host(id.as_str()));
            if names_harness(show_all, chosen) {
                words.text(format!(" · {}", harness_label(*harness)))
            } else {
                words
            }
        }
        ModelOption::ShowAll if show_all => words.text("Show only this agent's models"),
        ModelOption::ShowAll => words.text("Show models from all agents"),
    }
}
