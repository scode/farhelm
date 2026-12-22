//! The Agent tab's model field: a text field with a list floating under it, ported from the old launcher's model
//! combobox (`launch_controls.rs`, `LaunchControls`, and its handlers in `list/create_form.rs`, at reference commit
//! `24bc0580`).
//!
//! How it behaves, as the old one did:
//!
//! - **Closed**, the field shows the chosen model, or "Harness default", with a label note saying how many catalog
//!   models the agent type has. The field grows within the model and permissions row, and the list matches its width.
//! - **Focusing it** empties it for typing and opens the list under it: the default, the agent type's catalog models
//!   (or every type's, after the "Show every harness's models" row), filtered by what is typed. The list is the layer
//!   manager's non-focusing popover, so focus and every key stay in the field; Up and Down move the highlighted row
//!   (the field hands them over instead of moving its caret), which the list scrolls into view, at most 260 pixels
//!   tall; a click on a row picks it.
//! - **Enter** applies the highlighted row, or else what was typed ([`super::super::model::model_enter_target`]), and
//!   closes the list; a typed id another agent type owns, or one with no agent type to own it, is said under the field
//!   instead, until the next completed choice. In every mode, Restart with included, Enter only chooses, with the
//!   list open or closed: a typed model is never launched by the key that entered it, and Launch (or Restart) is a
//!   separate press (the old launcher's "choosing a model must not submit the launcher"; R-YPHS5 gives the model field
//!   its own Enter rule). A held Enter (an auto-repeat) applies nothing, as the old field's did. Restart with holds the
//!   agent type, so its list offers no other agent's models.
//! - **Leaving the field**, Escape or a press outside closes the list and puts the chosen model back in the field.
//!
//! The rows are drawn from the launcher's own state by the launcher's shared floating-list view (`field_list`); the
//! launcher keeps the highlighted row and the show-all switch, which no other surface shares, and what is typed is the
//! field's own text.

use farhelm_proto::{LaunchHarness, launcher::is_catalog_family_word};
use gpui::{
    AnyElement, App, Context, Div, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, div,
    px,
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
use crate::launcher::draft::{Field, LaunchDraft, harness_label};
use crate::launcher::model::{
    ModelEnterTarget, ModelOption, NEEDS_HARNESS, OLDER_MODELS, family_target, model_enter_target,
    model_options, owned_elsewhere_message,
};
use crate::launcher::words::{EXPERIMENTAL_BADGE, EXPERIMENTAL_HINT};
use crate::theme;

/// What the model field and its first row say for the agent type's own configured model.
pub(super) const HARNESS_DEFAULT: &str = "Harness default";
/// The list's element id, which tests find it by.
const MODEL_LIST: &str = "launcher-model-list";

/// What the model field holds besides the draft: the open list and what the user is doing in it. None of it is shared
/// with any other surface. Focusing the field starts the highlight and the error over; the show-all switch stays as
/// the user left it while the launcher is open.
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
    /// Why the last Enter changed nothing ([`NEEDS_HARNESS`], [`owned_elsewhere_message`], or the search field's
    /// stale-choice message when the highlighted row has left the list, R-0S9JG); cleared by the next
    /// completed choice, by typing, by Escape, and by focusing the field again, and kept when focus leaves it (by Tab,
    /// or a press outside), so the user can follow it to the agent it names.
    error: Option<String>,
}

/// What the closed field shows: the chosen model, spelled out while it holds an invisible character (`shown_text`; the old
/// field showed a seeded model escaped too), or the agent type's default. The field empties itself when focused for
/// typing, so the escaped spelling never becomes a typed model.
pub(super) fn model_display(draft: &LaunchDraft) -> String {
    match &draft.agent.model {
        Some(model) => super::shown_text::display(model),
        None => HARNESS_DEFAULT.to_owned(),
    }
}

impl Launcher {
    /// Whether the model list is open: opened by the field and not since closed by the layer manager.
    pub(super) fn model_list_open(&self, window: &Window, cx: &App) -> bool {
        self.model_field.list.is_open(window, cx)
    }

    /// The list's rows for what is typed now. Restart with holds the agent type, so there the list never offers other
    /// agents' models, and has no show-all row (the old launcher's fixed-harness list).
    fn model_rows(&self, cx: &App) -> Vec<ModelOption> {
        let mut rows = model_options(
            self.catalog.as_deref().unwrap_or_default(),
            self.draft.agent.harness,
            &self.model_input.text(cx),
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
            &self.model_input.text(cx),
        );
        match target {
            Some(ModelEnterTarget::Option(option)) => rows.iter().position(|row| *row == option),
            _ => None,
        }
    }

    /// Whether the field holds a model not yet applied: typed into its open list, or said under it as not applicable.
    pub(super) fn model_pending(&self, cx: &App) -> bool {
        self.model_field.error.is_some()
            || self.model_field.list.opened() && !self.model_input.text(cx).is_empty()
    }

    /// The field took focus: empty it for typing and open the list.
    pub(super) fn model_focused(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model_field.error = None;
        self.model_field.highlighted = None;
        self.model_input.set_text("", window, cx);
        self.open_model_list(window, cx);
        cx.notify();
    }

    /// The field lost focus: close the list and show the chosen model again. An error from the last Enter stays.
    pub(super) fn model_blurred(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_model_list(window, cx);
        cx.notify();
    }

    /// The user typed in the field.
    pub(super) fn model_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model_field.error = None;
        self.model_field.highlighted = None;
        if !self.model_list_open(window, cx) {
            self.open_model_list(window, cx);
        }
        cx.notify();
    }

    /// Up or Down in the field: move the highlighted row, wrapping, while the list is open and has rows.
    pub(super) fn model_arrow(
        &mut self,
        arrow: Vertical,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.model_list_open(window, cx) {
            let rows = self.model_rows(cx);
            if let Some(next) = step(self.model_highlight(&rows, cx), arrow, rows.len()) {
                self.model_field.highlighted = rows.get(next).cloned();
                cx.notify();
            }
        }
    }

    /// Enter in the field: apply what the open list's highlighted row or the typed text means. It never presses the
    /// main action, in any mode (the module docs).
    pub(super) fn model_enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model_list_open(window, cx) {
            let typed = self.model_input.text(cx);
            // A family shortcut still needs the release catalog. Keep the text and wait for a subsequent Enter
            // so a pending answer can neither store the shortcut as an ID nor pick a model by itself.
            if self.catalog.is_none()
                && self.model_field.highlighted.is_none()
                && is_catalog_family_word(&typed)
            {
                return;
            }
            let rows = self.model_rows(cx);
            let explicit = self.explicit_model_index(&rows);
            // The row the user moved to has left the list (the agent changed under the open list, say). Applying the
            // typed text instead would act on something the user did not choose, so this Enter drops the stale
            // highlight and says why it changed nothing, in the search field's words for a vanished choice (R-0S9JG,
            // R-QH32R, R-WHFSN).
            if self.model_field.highlighted.is_some() && explicit.is_none() {
                self.model_field.highlighted = None;
                self.model_field.error = Some(super::search::STALE_ROW.to_owned());
                cx.notify();
                return;
            }
            let target = model_enter_target(
                &rows,
                explicit,
                &typed,
                self.catalog.as_deref().unwrap_or_default(),
                self.draft.agent.harness,
            );
            match target {
                ModelEnterTarget::Nothing => self.close_model_list(window, cx),
                ModelEnterTarget::Option(option) => self.pick_model(option, window, cx),
                ModelEnterTarget::Custom { id, .. } => {
                    let edit = self.draft.choose_custom_model(&id, self.catalog.as_deref());
                    self.model_field.error = None;
                    self.close_model_list(window, cx);
                    self.chose(edit, window, cx);
                }
                ModelEnterTarget::NeedsHarness(_) => {
                    self.model_field.error = Some(NEEDS_HARNESS.to_owned());
                }
                ModelEnterTarget::NeedsHarnessForFamily => {
                    self.model_field.error =
                        Some("Choose a harness for this model family".to_owned());
                }
                ModelEnterTarget::OwnedElsewhere { id, chosen, owners } => {
                    self.model_field.error = Some(owned_elsewhere_message(&id, chosen, &owners));
                }
            }
        }
        cx.notify();
    }

    /// A row picked by a click or by Enter. Show-all only switches the list; every other row is a completed choice,
    /// which closes it and clears the last error.
    fn pick_model(&mut self, option: ModelOption, window: &mut Window, cx: &mut Context<Self>) {
        match option {
            ModelOption::ShowAll => {
                self.model_field.show_all = !self.model_field.show_all;
                self.model_field.highlighted = None;
            }
            ModelOption::HarnessDefault => {
                self.draft.choose_default_model();
                self.notice = None;
                self.model_field.error = None;
                self.close_model_list(window, cx);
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
                self.model_field.error = None;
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
            .list
            .open(MODEL_LIST, draw_model_rows, window, cx);
    }

    /// Close the list if it is open, drop the highlight, and show the chosen model in the field.
    fn close_model_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model_field.list.close(window, cx);
        self.model_field.highlighted = None;
        let shown = model_display(&self.draft);
        self.model_input.set_text(shown, window, cx);
    }

    /// The model row: the field, its hint, and why the last Enter changed nothing. Not drawn for an agent type that
    /// offers no model choice (R-DGSFQ: no model picker for such an agent type).
    ///
    /// It also notices a list the layer manager closed on its own (Escape, a press outside), which tells the field
    /// nothing ([`FieldList::follow`]): the field then shows the chosen model again, and drops the last error if it
    /// still has focus (Escape, as the old Escape did; a press outside moves focus away, which keeps the error).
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
        if self.model_field.list.follow(window, cx) {
            if self.model_input.focus_handle(cx).is_focused(window) {
                self.model_field.error = None;
            }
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
                && is_catalog_family_word(&self.model_input.text(cx)) =>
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
            None => "Choose a harness".to_owned(),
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
        let control = div().relative().min_w_0().child(field).child(tracker);
        let note = div()
            .id("launcher-model-hint")
            .role(Role::Label)
            .aria_label(SharedString::from(hint.clone()))
            .child(hint);
        let mut rows = vec![
            row(
                "launcher-model-row",
                label_with_note("Model", note, palette),
                control,
                palette,
            )
            .into_any_element(),
        ];
        rows.extend(self.changed_marker(Changed::Model, palette));
        if let Some(error) = &self.model_field.error {
            rows.push(
                status_line("launcher-model-error", error.clone(), palette).into_any_element(),
            );
        }
        Some(rows)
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
                words.text(format!(" ({})", harness_label(*harness)))
            } else {
                words
            }
        }
        ModelOption::ShowAll if show_all => words.text("Show only this agent's models"),
        ModelOption::ShowAll => words.text("Show models from all agents"),
    }
}
