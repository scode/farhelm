//! The launcher's inline Save as template panel: a template name, the checklist of what the launcher offers to keep,
//! and Save and Cancel.
//!
//! R-MRGZF and R-THAAP govern where the panel is offered and what a save does. Ported from the old app's
//! `SaveTemplatePanel` (`list/save_template.rs` at reference commit `24bc0580`) and its `.save-template-*` rules
//! in `assets/app.css`.
//!
//! Here's the TLDR of its rules:
//!
//! - **What it shows.** The [`Candidate`] fixed when the panel opened: each offered field as a checkbox with its value,
//!   which is host-supplied text and so drawn through the host-text element; the session name's Base name | Fixed name
//!   choice with its help; and a line saying why, when the launcher's host or new environment can't be saved
//!   ([`Candidate::host_omitted`]) and so is not offered.
//! - **Saving.** The panel warns about a host and folder from different installations as soon as both are checked.
//!   Save makes the new-name check first, then refuses such a pair, then checks the fields by the editor's rules, then
//!   the shape. Finally the name is checked against the store (R-6XCCZ), which already holds every template this window
//!   saved (the helm pushes a command's changes before its reply). A refusal stays below the launcher's footer until
//!   the next edit. The save is `PUT /api/templates/{name}`, work under the template's key like the editor's save. While it
//!   is in flight the panel holds still (its name field read-only, its controls busy), and so do the launcher's Cancel,
//!   Close and Escape. On refusal the draft stays and nothing is retried.
//! - **What the owner does.** The launcher draws the panel at the end of its scrolling body and hears two things: the
//!   panel is done without saving (Cancel), and a template was saved (closing itself and opening Templates on it). The
//!   launcher's dismissal hook gives open command results the first Escape or Close, then closes the panel.

use std::cell::Cell;
use std::rc::Rc;

use farhelm_proto::launcher::{
    LaunchCatalogModel, LaunchTemplate, TemplateDestination, TemplateNameKind,
    check_new_template_name, check_template_shape,
};
use gpui::{
    AnyElement, AnyWindowHandle, App, Context, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _,
    Subscription, Window, div, px,
};

use super::editor::save_command;
use super::fields::{self, Field, taken_refusal};
use super::save::{Candidate, choice_text};
use super::{NAME_KIND_HELP, available_names, name_kind_control};
use crate::components::{
    Button, Checkbox, HoverHelp, Role, TextInput, TextInputEvent, TextInputState, Tier,
    capitalize_validation,
};
use crate::environment_ui::ProviderUi;
use crate::host_text::{HostSentence, HostText};
use crate::operations::{NotStarted, OpKey, Outcome};
use crate::session;
use crate::theme::{self, metrics};

/// `.save-template-panel`: 8 pixels between its blocks and 12 around them.
const GAP: f32 = 8.;
const PAD: f32 = 12.;
/// `.templates-hint` and the panel's small lines: 12-pixel text at a 1.5 line height.
const SMALL_LINE_HEIGHT: f32 = 18.;

/// Only the agent row stores a mode. The command row also says “Approvals” but describes the command itself.
const APPROVALS_HELP: &str = "Check to save this mode. If unchecked, the template doesn't set an approval mode \
    (such as Guarded or YOLO). Applying it in the session launcher keeps the mode shown unless switching agents \
    resets it. Launching this template alone by name or shortcut uses the agent's default (Guarded if available, \
    otherwise YOLO).";

/// What the panel calls when the user is done with it without saving (its Cancel).
pub(crate) type OnCancel = Rc<dyn Fn(&mut Window, &mut App)>;

/// What the panel calls once the helm stored the template named by the string, with whether the user moved on while it
/// was saved (the operation store's [`crate::operations::Settled::user_moved_on`]).
pub(crate) type OnSaved = Rc<dyn Fn(String, bool, &mut Window, &mut App)>;

/// The open panel. See the module docs.
pub(crate) struct SavePanel {
    candidate: Candidate,
    /// The launcher's label for its host or new environment when the panel opened, shown as the Host field's value: the
    /// template stores the install identity, or the recipe and place, but the label is what the user recognizes.
    /// Keep the whole sentence so the phase stays outside the host name's direction isolate.
    host_label: Option<HostSentence>,
    /// The latest catalog the launcher has read, for checking the selected model and effort at Save.
    catalog: Option<Vec<LaunchCatalogModel>>,
    /// The template name field.
    name: TextInputState,
    /// Enter in the name field saves, so return from a card to the checklist heading instead.
    card_return: gpui::FocusHandle,
    /// The offered fields the user keeps checked, starting as the candidate's.
    checked: Vec<Field>,
    /// The session name's kind as chosen here: `None` is a base name.
    name_kind: Option<TemplateNameKind>,
    /// Why the last Save failed. An edit invalidates that answer. The warning about a mismatched folder, on the
    /// other hand, applies for as long as both fields are checked.
    error: Option<HostSentence>,
    /// Whether the save is in flight.
    saving: bool,
    /// The launcher consumes this on the first draw of each message. Comparing the words would miss
    /// a second press refused for the same reason after the user scrolled through older messages.
    reveal_feedback: Cell<bool>,
    /// Enter starts a save in the name field. A mouse click on Save can leave that same field
    /// focused, but scrolling back to it would pull the button out from under the pointer.
    reveal_name: bool,
    /// The window the panel is drawn in, for the save's completion, which runs outside any window's update.
    window: AnyWindowHandle,
    on_cancel: OnCancel,
    on_saved: OnSaved,
    _name_events: Subscription,
}

impl SavePanel {
    /// A panel offering `candidate`, as the launcher's draft was when Save as template was pressed.
    pub(crate) fn new(
        candidate: Candidate,
        host_label: Option<HostSentence>,
        catalog: Option<Vec<LaunchCatalogModel>>,
        on_cancel: OnCancel,
        on_saved: OnSaved,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> SavePanel {
        let name = TextInputState::new(window, cx);
        // Enter in the name field saves, and never reaches the launcher's Launch (R-THAAP: "Enter in the name field
        // saves without launching"). Only a fresh press, as for Launch: Enter held a little too long would send a
        // refused save again with every repeat.
        let name_events =
            name.subscribe(
                window,
                cx,
                |panel: &mut Self, event, window, cx| match event {
                    TextInputEvent::Submitted { held: false, .. } => {
                        if !panel.saving {
                            panel.reveal_name = true;
                            panel.save(window, cx);
                        }
                    }
                    TextInputEvent::Submitted { held: true, .. } => {}
                    TextInputEvent::Changed => {
                        // Cancel and the launcher's Close change meaning as the name empties.
                        panel.error = None;
                        cx.notify();
                    }
                },
            );
        SavePanel {
            checked: candidate.checked.clone(),
            name_kind: candidate.fields.name_kind,
            candidate,
            host_label,
            catalog,
            name,
            card_return: cx.focus_handle(),
            error: None,
            saving: false,
            reveal_feedback: Cell::new(false),
            reveal_name: false,
            window: window.window_handle(),
            on_cancel,
            on_saved,
            _name_events: name_events,
        }
    }

    /// The catalog may arrive after the panel opens (R-V8RAK). Only the check at Save needs it.
    /// Recapturing the draft would lose the user's selection or pick up later edits in the launcher.
    pub(crate) fn set_catalog(&mut self, catalog: &[LaunchCatalogModel]) {
        self.catalog = Some(catalog.to_vec());
    }

    /// The name field's focus handle, where focus goes when the panel opens.
    pub(crate) fn name_focus(&self, cx: &App) -> gpui::FocusHandle {
        self.name.focus_handle(cx)
    }

    /// Even an invalid or whitespace-only name is writing the launcher would lose.
    pub(crate) fn has_name(&self, cx: &App) -> bool {
        !self.name.text(cx).is_empty()
    }

    /// A scrolled-out name need not paint any text. Read what a Save would see.
    #[cfg(test)]
    pub(super) fn typed_name(&self, cx: &App) -> SharedString {
        self.name.text(cx)
    }

    /// Whether the save is in flight, when the launcher holds still.
    pub(crate) fn saving(&self) -> bool {
        self.saving
    }

    /// The launcher draws the refusal outside the scrolling checklist, next to its other messages.
    pub(crate) fn error(&self) -> Option<&HostSentence> {
        self.error.as_ref()
    }

    /// A save attempt and a refused reply each get one reset of the launcher's message scroll position.
    pub(crate) fn take_feedback_reveal(&self) -> bool {
        self.reveal_feedback.take()
    }

    /// Trim the checked model before even the shape check, which applies the custom agent's grammar.
    fn template(&self, cx: &App) -> LaunchTemplate {
        let mut fields = self.candidate.selected(&self.checked, self.name_kind);
        fields.trim_model();
        LaunchTemplate {
            name: self.name.text(cx).to_string(),
            fields,
        }
    }

    /// The candidate records a mismatch only for an offered host and folder. The warning and refusal both
    /// last exactly as long as the user asks to save that pair.
    fn folder_conflict(&self) -> bool {
        self.candidate.folder_host_mismatch
            && self.checked.contains(&Field::Host)
            && self.checked.contains(&Field::Destination)
    }

    /// Check the selected fields before the shape check so a custom model's whitespace gets the same explanation
    /// here as on its editor row. Every save here creates a new name (R-Y9CTY). Only the name collision check needs
    /// fresh data. A host change after opening cannot retarget this save (R-E3M68).
    fn refusal(&self, template: &LaunchTemplate, cx: &App) -> Option<HostSentence> {
        let plain = |reason: String| HostSentence::new("save-template-error-text").text(reason);
        if let Err(reason) = check_new_template_name(&template.name) {
            return Some(plain(capitalize_validation(reason)));
        }
        if self.folder_conflict() {
            return Some(plain("Can't save this host and folder together.".into()));
        }
        let draft = fields::Draft {
            name: template.name.clone(),
            fields: template.fields.clone(),
            wrapper_input: None,
        };
        if let Some(reason) = draft.refusal(self.catalog.as_deref()) {
            return Some(reason.with_id("save-template-error-text"));
        }
        if let Err(reason) = check_template_shape(template) {
            return Some(plain(capitalize_validation(reason)));
        }
        let names = available_names(cx);
        let names: Option<Vec<&str>> = names
            .as_ref()
            .map(|names| names.iter().map(String::as_str).collect());
        taken_refusal(&template.name, names.as_deref())
    }

    /// Save: check the template and write it as work under its key. Nothing while a save is in flight.
    fn save(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if self.saving {
            return;
        }
        self.reveal_feedback.set(true);
        let template = self.template(cx);
        let command = match self.refusal(&template, cx) {
            Some(reason) => Err(reason),
            None => save_command(&template).ok_or_else(|| {
                HostSentence::new("save-template-error-text")
                    .text("This template can't be saved as written.")
            }),
        };
        let command = match command {
            Ok(command) => command,
            Err(reason) => {
                self.error = Some(reason);
                cx.notify();
                return;
            }
        };
        let Some(operations) = session::current_operations(cx) else {
            return;
        };
        let panel = cx.weak_entity();
        let window = self.window;
        let name = template.name.clone();
        let started = operations.update(cx, |operations, cx| {
            operations.start(
                &OpKey::template(&template.name),
                command,
                cx,
                move |settled, cx| {
                    let outcome = settled.outcome.clone();
                    let moved_on = settled.user_moved_on;
                    // A completion runs from the store's own task, outside any window's update. The owner hears of the
                    // save only after the panel's own update has ended, since it drops the panel with the launcher.
                    let _ = window.update(cx, |_, window, cx| {
                        let saved = panel
                            .update(cx, |panel, cx| panel.settled(outcome, cx))
                            .ok()
                            .flatten();
                        if let Some(on_saved) = saved {
                            on_saved(name, moved_on, window, cx);
                        }
                    });
                },
            )
        });
        match started {
            Ok(()) => {
                self.saving = true;
                self.error = None;
                self.name.set_read_only(true, cx);
            }
            // The template's key already has a write in flight (an editor's save of the same name, say): the store's
            // shared reason after this panel's lead-in, and nothing is queued.
            Err(NotStarted::Busy(_)) => {
                self.error = Some(
                    HostSentence::new("save-template-error-text")
                        .text(format!("Not saved: {}", NotStarted::BUSY_REASON)),
                );
            }
            // A retired store has closed the launcher with it, and a template name that cannot be a path segment was
            // refused by the shape check above.
            Err(not_started) => tracing::debug!(?not_started, "template save not started"),
        }
        cx.notify();
    }

    /// The save settled: the owner's success handler to call, or the helm's words below the footer, the launcher's draft
    /// kept and nothing retried (R-ZAXXN, R-9VCZC).
    fn settled(&mut self, outcome: Outcome, cx: &mut Context<Self>) -> Option<OnSaved> {
        self.saving = false;
        self.name.set_read_only(false, cx);
        cx.notify();
        match outcome {
            // The template route answers at once and never accepts a write as long work; both mean done.
            Outcome::Done(_) | Outcome::Accepted(_) => Some(self.on_saved.clone()),
            Outcome::Refused(refusal) => {
                self.reveal_feedback.set(true);
                self.error =
                    Some(HostSentence::new("save-template-error-text").host(&refusal.words));
                None
            }
        }
    }

    /// A changed checklist makes any refusal about the previous selection stale.
    fn toggle(&mut self, field: Field, on: bool, cx: &mut Context<Self>) {
        self.error = None;
        self.checked.retain(|checked| *checked != field);
        if on {
            self.checked.push(field);
        }
        cx.notify();
    }

    /// One offered field (`.save-template-choice`): its checkbox, labelled with the field's name, beside its value; the
    /// session name adds its kind choice. The value is host-supplied text, drawn escaped, in the monospace face for a
    /// wrapper prefix, a command line, a resume command and a folder, as the old panel drew them.
    fn choice(&self, field: Field, cx: &mut Context<Self>) -> AnyElement {
        let palette = theme::palette(cx);
        let label = field.label();
        let weak = cx.weak_entity();
        // The Host row stands for a new environment too, and what is kept then is its recipe and place, never a host
        // (R-0ZDVS). A container's row names a host, so "this host" would promise the wrong thing. "New" because each
        // launch from the template makes one: nothing keeps an existing sandbox or container.
        let kept = match &self.candidate.fields.target {
            Some(target) if field == Field::Host => {
                format!("new {}", ProviderUi(target.provider()).noun())
            }
            _ => label.to_ascii_lowercase(),
        };
        let checkbox = Checkbox::new(
            SharedString::from(format!("save-template-field-{}", field.key())),
            format!("{label}:"),
            if field == Field::Permissions {
                HoverHelp::tooltip(APPROVALS_HELP)
            } else {
                HoverHelp::tooltip(format!("Keep this {kept} in the template"))
            },
            Role::CheckBox,
        )
        .checked(self.checked.contains(&field))
        .disabled(self.saving)
        .on_toggle(move |on, _, cx| {
            let _ = weak.update(cx, |panel, cx| panel.toggle(field, on, cx));
        });
        let shown = match field {
            Field::Host => self.host_label.clone(),
            _ => choice_text(field, &self.candidate.fields).map(|text| {
                HostSentence::new(SharedString::from(format!(
                    "save-template-value-{}",
                    field.key()
                )))
                .host(&HostText::from_host(text))
            }),
        };
        let monospace = matches!(field, Field::Wrapper | Field::Command | Field::Resume)
            || (field == Field::Destination
                && matches!(
                    self.candidate.fields.destination,
                    Some(TemplateDestination::Folder(_))
                ));
        let value = shown.map(|text| {
            let value = div()
                .min_w_0()
                .text_color(theme::color(palette.fg_0))
                .child(text);
            if monospace {
                value.font_family(crate::assets::TERMINAL_FONT)
            } else {
                value
            }
        });
        let kind = (field == Field::Name).then(|| {
            let weak = cx.weak_entity();
            name_kind_control("save-template-name-kind", self.name_kind)
                // The kind belongs to the name: it is chosen only while the name is kept.
                .disabled(self.saving || !self.checked.contains(&Field::Name))
                .on_change(move |kind, _, cx| {
                    let kind = *kind;
                    let _ = weak.update(cx, |panel, cx| {
                        panel.name_kind = kind;
                        panel.error = None;
                        cx.notify();
                    });
                })
        });
        div()
            .debug_selector(move || format!("save-template-choice-{}", field.key()))
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(12.))
            .gap_y(px(6.))
            .min_w_0()
            .text_size(metrics::TEXT_MD)
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .min_w_0()
                    .child(checkbox)
                    .children(value),
            )
            .children(kind.map(|kind| div().flex_none().child(kind)))
            // Keep the hint beside the value so it doesn't push Save below the fold. The checkbox
            // explains both launch paths on hover and to screen readers.
            .children((field == Field::Permissions).then(|| {
                small_line(
                    "save-template-approvals-hint",
                    "Unchecked leaves the mode unspecified.".into(),
                    palette.fg_1,
                    Role::Label,
                )
            }))
            .into_any_element()
    }
}

/// The hints and omission reason stay fixed while the panel is open, so a label suffices.
/// The folder warning can appear on a tick and needs a status announcement.
fn small_line(
    id: &'static str,
    text: SharedString,
    ink: theme::Token,
    role: Role,
) -> impl IntoElement + gpui::Styled {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .role(role)
        .aria_label(text.clone())
        .text_size(metrics::TEXT_SM)
        .line_height(px(SMALL_LINE_HEIGHT))
        .text_color(theme::color(ink))
        .child(text)
}

/// Show the conflict before Save. A new pick in the launcher only takes effect in a newly opened panel.
pub(super) fn folder_warning(palette: &theme::Palette) -> impl IntoElement + gpui::Styled {
    small_line(
        "save-template-folder-warning",
        "This folder came from a different machine or Farhelm setup. Uncheck Host or Destination. \
         To save both, cancel, choose the host or folder again, and reopen Save as template."
            .into(),
        palette.warn,
        Role::Status,
    )
}

impl Render for SavePanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The pinned line takes height from the form. Wait for the smaller viewport.
        if std::mem::take(&mut self.reveal_name) {
            self.name.reveal_after_layout(window, cx);
        }
        let palette = theme::palette(cx);
        let offered: Vec<Field> = Field::ALL
            .into_iter()
            .filter(|field| field.is_set(&self.candidate.fields))
            .collect();
        let choices: Vec<AnyElement> = offered
            .iter()
            .flat_map(|&field| {
                let mut elements = vec![self.choice(field, cx)];
                if field == Field::Name {
                    elements.push(
                        small_line(
                            "save-template-name-kind-hint",
                            NAME_KIND_HELP.into(),
                            palette.fg_1,
                            Role::Label,
                        )
                        .into_any_element(),
                    );
                }
                elements
            })
            .collect();
        let (save, cancel) = (cx.weak_entity(), cx.weak_entity());
        let heading = div().id("save-template-choices-heading");
        let label = "Choose what to include in this template";
        let heading = if self.has_name(cx) || self.card_return.is_focused(window) {
            crate::components::return_stop(
                heading,
                "save-template-choices-heading",
                &self.card_return,
                Role::Label,
                label.into(),
                crate::components::Ring {
                    ink: None,
                    inset_x: px(-2.),
                    inset_y: px(-2.),
                    radius: metrics::RADIUS_SM,
                },
                window,
                cx,
            )
        } else {
            heading.role(Role::Label).aria_label(label)
        };
        div()
            .id("save-template-panel")
            .debug_selector(|| "save-template-panel".into())
            .role(Role::Region)
            .aria_label("Save as template")
            .flex()
            .flex_col()
            .gap(px(GAP))
            .p(px(PAD))
            .min_w_0()
            .border_1()
            .border_color(theme::color(palette.border))
            .child(
                // The name field and the heading under it, the panel's top. Opening the panel focuses the name field,
                // which the focus coordinator scrolls into view as far as the field itself; the old WebKit `focus()`
                // centered it, showing part of the checklist too (recorded in the parity file).
                div()
                    .flex()
                    .flex_col()
                    .gap(px(GAP))
                    .child(
                        // `label` with its input: the caption over the field, 6 pixels apart.
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(metrics::TEXT_SM)
                                    .text_color(theme::color(palette.fg_1))
                                    .child("Template name"),
                            )
                            .child(
                                // Named for tests, which click the field by where it is drawn.
                                div().debug_selector(|| "save-template-name".into()).child(
                                    TextInput::new(
                                        "save-template-name",
                                        &self.name,
                                        "Template name",
                                        HoverHelp::tooltip("Name for the new template"),
                                    ),
                                ),
                            ),
                    )
                    .child(
                        heading
                            .text_size(metrics::TEXT_MD)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::color(palette.fg_0))
                            .child(label),
                    ),
            )
            .children(choices)
            .children(self.candidate.host_omitted.clone().map(|reason| {
                small_line(
                    "save-template-host-omitted",
                    reason.into(),
                    palette.fg_1,
                    Role::Label,
                )
            }))
            .children(self.folder_conflict().then(|| folder_warning(palette)))
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(
                        Button::new(
                            "save-template-save",
                            if self.saving { "Saving…" } else { "Save" },
                            HoverHelp::tooltip("Save the checked fields and open the new template"),
                            Role::Button,
                        )
                        .tier(Tier::Primary)
                        .busy(self.saving)
                        .on_click(move |_, window, cx| {
                            let _ = save.update(cx, |panel, cx| panel.save(window, cx));
                        }),
                    )
                    .child(
                        Button::new(
                            "save-template-cancel",
                            "Cancel",
                            HoverHelp::tooltip("Return to the session launcher without saving"),
                            Role::Button,
                        )
                        .tier(Tier::Neutral)
                        .discards(!self.saving && self.has_name(cx))
                        .busy(self.saving)
                        .on_click(move |_, window, cx| {
                            let on_cancel = cancel
                                .update(cx, |panel, _| {
                                    (!panel.saving).then(|| panel.on_cancel.clone())
                                })
                                .ok()
                                .flatten();
                            if let Some(on_cancel) = on_cancel {
                                on_cancel(window, cx);
                            }
                        }),
                    ),
            )
    }
}
