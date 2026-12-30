//! The template editor's rows: the name, the "Switches launcher to" choice, and one row per field the template sets,
//! each with its labelled control, its hint, its refusal and its ✕.
//!
//! Ported from the old app's `FieldEditor`, `Choice` and `NameKindControl` (`list/templates.rs` at reference commit
//! `24bc0580`). Here's the TLDR of the shapes:
//!
//! - **A field row** (`.templates-set-field`) is the field's controls beside its ✕. A field that does not fit the
//!   template's switch or agent type keeps its controls and says why under them, with the warning edge at its left
//!   (`.templates-incompatible`); a field whose stored text the editor shows escaped says how to replace it.
//! - **A choice** (the old `Choice`) is a segmented group for two to five options and a select for more, counted after
//!   a stored value no option offers is added as "<value> (not supported)", so such a value is shown rather than lost.
//!   A stored built-in agent is marked "<agent> · not supported" instead, since its name can end in a parenthesis.
//! - **The host** uses the shared [`build_placement_controls`] in authoring mode. Existing host shows the editor's Host
//!   select. It lists ordinary hosts, explains which ones the template can't name and keeps a missing installation
//!   visible as "Previously saved host (unavailable)". New sandbox shows Recipe. New container shows Recipe and
//!   Container host. [`PlacementMode::Authoring`] decides which recipes and container hosts the user can choose.
//!   The launcher's note on the recipe's build at the chosen place is not drawn here (recorded in the parity file).
//!
//! Every edit goes through the editor ([`super::Editor`]), which refuses it while a write is in flight; these rows
//! only draw and hand the user's input on.

use farhelm_proto::launcher::{
    LaunchCatalogModel, LauncherKind, TemplateDestination, TemplateNameKind, TemplateSaveIssue,
};
use farhelm_proto::ui_channel::{HostStateView, HostView};
use farhelm_proto::{
    LaunchEffort, LaunchEffortValue, LaunchHarness, LaunchPermission, LaunchTarget,
};
use gpui::{
    AnyElement, Context, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    Role, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use serde::Serialize;

use super::{DrawnEditor, Editor, FIELD_GAP, SMALL_LINE_HEIGHT, Text, with_editor};
use crate::components::{
    Button, CustomFlags, HoverHelp, RadioGroup, RadioOption, Select, SelectOption, TextInput, Tier,
    capitalize_validation, option_heading,
};
use crate::host_text::{self, HostSentence, HostText};
use crate::hosts::identity::{display_name, phase};
use crate::launcher::destination_rows::{
    PlacementEdit, PlacementMode, build_placement_controls, destination_choice,
};
use crate::launcher::draft::{DestinationKind, harness_label};
use crate::launcher::model::{ModelOption, OLDER_MODELS, model_options};
use crate::launcher::request::Recipes;
use crate::templates::apply::install_identity;
use crate::templates::dialog::TemplatesDialog;
use crate::templates::fields::{Field, effort_options, permission_options};
use crate::templates::{NAME_KIND_HELP, name_kind_control};
use crate::theme::{self, Palette, metrics};

/// `.templates-set-field`: the gap between a field's controls and its ✕.
const ROW_GAP: f32 = 8.;
/// `.templates-remove`'s `margin-top`: the ✕'s 34-pixel box sits beside the field's control, below its label (the
/// label's line and the gap under it).
const REMOVE_OFFSET: f32 = LABEL_LINE_HEIGHT + FIELD_GAP;
/// A field label's line: the browser's normal line for the old 13-pixel Inter, about 16 pixels.
const LABEL_LINE_HEIGHT: f32 = 16.;
/// `.templates-incompatible`: the room between the warning edge and the field's controls.
const INCOMPATIBLE_PAD: f32 = 10.;
/// `.templates-model-suggestions`: the gap between suggestions.
const SUGGESTION_GAP: f32 = 4.;
/// The old `Choice`: up to this many options are segments, more a select.
const MAX_SEGMENTS: usize = 5;

/// Everything a row needs to draw: the editor, the dialog its handlers reach it through, and what the store holds.
pub(super) struct Rows<'a> {
    pub(super) editor: &'a Editor,
    /// The catalog can invalidate the name while the user is still typing in that same input.
    pub(super) name_invalid: bool,
    /// Changing modes or picking a suggestion can erase the same text as removing a row.
    pub(super) edited_flags: bool,
    pub(super) edited_model: bool,
    /// The drawn editor, which every row control's handler acts on only while it is still the open one.
    pub(super) drawn: &'a DrawnEditor,
    pub(super) palette: &'a Palette,
    pub(super) hosts: &'a [HostView],
    /// Registered agents join the Agent type chooser by stable ID.
    pub(super) custom_agents: &'a [&'a farhelm_proto::custom_agents::CustomAgent],
    /// Preserve the read state so an unavailable catalog never suggests creating a first recipe.
    pub(super) recipes: &'a Recipes,
    /// What the Custom words' input holds now, for the words the block under it shows (empty without the input).
    pub(super) flags: &'a str,
    /// Without a catalog the editor has no model suggestions and offers every known effort level.
    pub(super) catalog: Option<&'a [LaunchCatalogModel]>,
    pub(super) catalog_error: Option<&'a HostText>,
    pub(super) catalog_loading: bool,
    /// Check the draft against the catalog once per draw, since all rows show the same draft.
    pub(super) issues: Vec<TemplateSaveIssue>,
}

impl Rows<'_> {
    /// Whether a write is in flight, which every control below draws busy (or ignores) until it settles.
    fn busy(&self) -> bool {
        self.editor.writing.is_some()
    }

    /// A field's label above its control (`.templates-field`: 13-pixel words on the browser's normal line, 6 pixels
    /// above the control), so the ✕ beside the control lines up with it ([`REMOVE_OFFSET`]).
    fn labelled(&self, label: impl Into<SharedString>, control: impl IntoElement) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(FIELD_GAP))
            .min_w_0()
            .child(
                div()
                    .text_size(metrics::TEXT_MD)
                    .line_height(px(LABEL_LINE_HEIGHT))
                    .text_color(theme::color(self.palette.fg_0))
                    .child(label.into()),
            )
            .child(control)
    }

    /// The input of `which`, drawn with its [`TextSpec`](super::TextSpec): its id, label, hover help and face.
    /// Nothing when the input is missing, which the editor never lets happen for a field it draws.
    fn input(&self, which: Text) -> Option<AnyElement> {
        let input = self.editor.inputs.get(&which)?;
        let spec = super::spec(which, &self.editor.draft.fields);
        let field = TextInput::new(
            spec.id,
            &input.state,
            spec.label,
            HoverHelp::tooltip(spec.help),
        )
        .invalid(which == Text::TemplateName && self.name_invalid);
        let field = if spec.monospace {
            field.monospace()
        } else {
            field
        };
        // Tests find a field by its id; this records nothing outside test builds.
        Some(
            div()
                .debug_selector(move || spec.id.to_owned())
                .child(field)
                .into_any_element(),
        )
    }

    /// The input of `which` under its label, as `.templates-field` drew a labelled input.
    fn labelled_input(&self, which: Text) -> AnyElement {
        let label = super::spec(which, &self.editor.draft.fields).label;
        self.labelled(label, div().children(self.input(which)))
            .into_any_element()
    }

    /// The start and resume commands can appear together. Give their identical agent advice distinct label IDs
    /// so each input keeps its own help in the accessibility tree.
    fn command_row(&self, field: Field, placeholders: &'static str) -> Vec<AnyElement> {
        let mut row = self.text_row(field, placeholders);
        let agent = self.editor.draft.fields.agent;
        if let Some(text) = agent.and_then(crate::harness::command_hint) {
            let id = format!("templates-{}-agent-hint", field.key());
            row.push(hint(id, text, self.palette).into_any_element());
        }
        row
    }

    /// A field that is one labelled input and its hint (Wrapper prefix, Initial prompt, Command, Resume command).
    fn text_row(&self, field: Field, hint_text: &'static str) -> Vec<AnyElement> {
        vec![
            self.labelled_input(Text::Field(field)),
            hint(
                format!("templates-{}-hint", field.key()),
                hint_text,
                self.palette,
            )
            .into_any_element(),
        ]
    }

    /// The template's name (`.templates-name`), shown escaped and read-only when it holds invisible formatting and the
    /// user has not edited it.
    pub(super) fn name_field(&self) -> AnyElement {
        self.labelled_input(Text::TemplateName)
    }

    /// "Switches launcher to": Agent, Command or Don't switch, the launch kind the template stores.
    pub(super) fn switch(&self) -> AnyElement {
        let drawn = self.drawn.clone();
        let group = [
            (Some(LauncherKind::Agent), "Agent"),
            (Some(LauncherKind::Command), "Command"),
            (None, "Don't switch"),
        ]
        .into_iter()
        .fold(
            RadioGroup::new(
                "templates-switch",
                "Switches launcher to",
                HoverHelp::tooltip(
                    "Choose whether this template switches the session launcher to Agent or Command, or leaves it \
                     unchanged.",
                ),
                Role::Group,
            ),
            |group, (kind, label)| {
                group.option(RadioOption::new(
                    label,
                    HoverHelp::tooltip(format!("Switches launcher to: {label}")),
                    kind,
                ))
            },
        )
        .chosen(Some(self.editor.draft.fields.kind))
        .on_change(move |kind, window, cx| {
            let kind = *kind;
            with_editor(&drawn, window, cx, |editor, window, cx| {
                editor.choose_kind(kind, window, cx)
            });
        });
        self.labelled("Switches launcher to", group)
            .into_any_element()
    }

    /// One field the template sets (the old `FieldEditor`): its controls, the read-only hint, its refusal, and its ✕.
    pub(super) fn field(&self, field: Field, discards: bool) -> AnyElement {
        let fields = &self.editor.draft.fields;
        let refusal = field
            .refusal(fields, &self.issues)
            .map(capitalize_validation);
        let mut controls = self.controls(field);
        if self.editor.field_read_only(field) {
            controls.push(
                hint(
                    format!("templates-{}-escaped", field.key()),
                    "This field contains characters the editor can't display directly, shown as escape codes. Remove \
                     it with ✕ and add it again to enter a new value.",
                    self.palette,
                )
                .into_any_element(),
            );
        }
        if let Some(reason) = refusal.clone() {
            controls.push(
                div()
                    .id(ElementId::Name(
                        format!("templates-{}-refusal", field.key()).into(),
                    ))
                    .debug_selector(move || format!("templates-{}-refusal", field.key()))
                    .role(Role::Alert)
                    .aria_label(reason.clone())
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(self.palette.warn))
                    .child(reason)
                    .into_any_element(),
            );
        }
        let mut column = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(FIELD_GAP))
            .children(controls);
        if refusal.is_some() {
            column = column
                .border_l_2()
                .border_color(theme::color(self.palette.warn))
                .pl(px(INCOMPATIBLE_PAD));
        }
        let noun = field.label().to_ascii_lowercase();
        let remove = Button::new(
            format!("templates-remove-{}", field.key()),
            format!("Remove {noun}"),
            HoverHelp::tooltip(format!("Remove {noun}: this template will leave it as is")),
            Role::Button,
        )
        .content("✕")
        .tier(Tier::FieldRemove)
        .discards(discards)
        .busy(self.busy())
        .on_click(super::on_editor(self.drawn, move |editor, window, cx| {
            editor.remove(field, window, cx)
        }));
        div()
            .id(ElementId::Name(
                format!("templates-field-{}", field.key()).into(),
            ))
            .debug_selector(move || format!("templates-field-{}", field.key()))
            .flex()
            .items_start()
            .gap(px(ROW_GAP))
            .child(column)
            .child(div().flex_none().mt(px(REMOVE_OFFSET)).child(remove))
            .into_any_element()
    }

    /// The controls of one field, with their hints, in the old editor's words.
    fn controls(&self, field: Field) -> Vec<AnyElement> {
        let fields = &self.editor.draft.fields;
        let palette = self.palette;
        match field {
            Field::Container => vec![
                hint(
                    "templates-container-retired",
                    "This older container setting is no longer supported. Remove this field to save the template.",
                    palette,
                )
                .into_any_element(),
            ],
            Field::Wrapper => self.text_row(
                field,
                "Leave blank to clear the wrapper. Runs in Bash before the launch command.",
            ),
            Field::Prompt => self.text_row(
                field,
                "Sent as the agent's first message when starting from this template. You can still edit it in the \
                 session launcher before starting.",
            ),
            Field::Agent => {
                let mut options = LaunchHarness::BUILT_INS
                    .iter()
                    // A command template offers only the types a command may declare (R-GFBK1); a stored one
                    // that is not shows as the "not supported" entry below, its row refuses saving, and applying the
                    // template refuses it.
                    .filter(|agent| fields.kind != Some(LauncherKind::Command) || agent.declarable_by_command())
                    .map(|&agent| ((agent, None), harness_label(agent).to_owned()))
                    .collect::<Vec<_>>();
                if fields.kind == Some(LauncherKind::Command) {
                    options.push(((LaunchHarness::Custom, None), "Custom".into()));
                }
                options.extend(self.custom_agents.iter()
                        .map(|agent| {
                            (
                                (LaunchHarness::Custom, Some(agent.id.clone())),
                                format!("{} · {}", farhelm_proto::text::escaped(&agent.display_name), agent.id),
                            )
                        }));
                let chosen = (fields.agent.unwrap_or(LaunchHarness::BUILT_INS[0]), fields.custom_agent.clone().flatten());
                if !options.iter().any(|(key, _)| key == &chosen) {
                    let label = match &chosen.1 {
                        Some(id) => format!("{id} (not registered)"),
                        None => format!("{} · not supported", harness_label(chosen.0)),
                    };
                    options.push((chosen.clone(), label));
                }
                vec![self.agent_choice(options, chosen)]
            }
            Field::Model => self.model(),
            Field::Effort if fields.agent.is_some_and(LaunchHarness::uses_custom_catalog) => {
                self.text_row(field, "Leave blank to use this custom agent's default. Use lowercase letters, digits, hyphens and underscores.")
            }
            Field::Effort => {
                let effort = fields.effort.as_ref().and_then(Option::as_ref);
                let literal = match effort {
                    Some(LaunchEffortValue::Custom(value)) => Some(value),
                    _ => None,
                };
                let mut controls = vec![self.choice(
                    field,
                    &self.editor.effort_focus,
                    effort_options(fields, self.catalog),
                    literal.is_none().then_some(effort.and_then(LaunchEffortValue::known)),
                    |editor, effort: Option<LaunchEffort>, window, cx| {
                        editor.edit(window, cx, |editor| {
                            editor.draft.fields.effort = Some(effort.map(Into::into))
                        })
                    },
                )];
                // A stored literal is not a preset. Keep its full accessible spelling separate from the picker.
                if let Some(value) = literal {
                    let name = HostSentence::new("templates-retained-effort").mono(&HostText::from_host(value.as_str()));
                    controls.push(div().flex().min_w_0().gap(px(4.)).text_size(metrics::TEXT_SM)
                        .child(div().min_w_0().truncate().child(name))
                        .children(fields.agent.is_some().then(|| div().flex_none().child("(not supported)")))
                        .into_any_element());
                }
                // Model owns the shared error whenever both fields are present.
                if !Field::Model.is_set(fields) && field.offered(fields) {
                    controls.extend(self.catalog_error_line());
                }
                controls
            }
            Field::Permissions => self.permissions(),
            Field::Yolo if fields.declares_custom_agent() => {
                let words = if fields.yolo == Some(false) {
                    "Custom agents always run in YOLO mode, so \"Keeps safety checks\" isn't supported. Remove this \
                     field to save the template."
                } else {
                    "Custom agents always run in YOLO mode."
                };
                vec![self.labelled(field.label(), hint("templates-fixed-yolo", words, palette)).into_any_element()]
            }
            Field::Yolo => vec![
                self.choice(
                    field,
                    &self.editor.yolo_focus,
                    vec![
                        (false, "Keeps safety checks".to_owned()),
                        (true, "YOLO".to_owned()),
                    ],
                    Some(fields.yolo.unwrap_or(false)),
                    |editor, yolo, window, cx| {
                        editor.edit(window, cx, |editor| editor.draft.fields.yolo = Some(yolo))
                    },
                ),
                hint(
                    "templates-yolo-hint",
                    "Tells Farhelm whether this command skips safety checks. Farhelm trusts your answer.",
                    palette,
                )
                .into_any_element(),
            ],
            Field::Command => self.command_row(
                field,
                "Placeholders: {cwd} for the working folder and {farhelm_args} for Farhelm's flags. Each must be its \
                 own argument.",
            ),
            Field::Resume => self.command_row(
                field,
                "Leave blank to use the default. Placeholders: {cwd}, {farhelm_args}, {conversation}. Each must be \
                 its own argument.",
            ),
            Field::Host => self.host(),
            Field::Destination => self.destination(),
            Field::Name => self.session_name(),
        }
    }

    /// Keep the selector's value tied to the registration through a catalog push. Names can change or collide.
    fn agent_choice(
        &self,
        options: Vec<((LaunchHarness, Option<String>), String)>,
        chosen: (LaunchHarness, Option<String>),
    ) -> AnyElement {
        let key = |(agent, id): &(LaunchHarness, Option<String>)| {
            id.as_ref().map_or_else(
                || harness_label(*agent).to_owned(),
                |id| format!("custom:{id}"),
            )
        };
        let label = Field::Agent.label();
        let help = HoverHelp::tooltip(format!("Choose the {label} for this template"));
        let chosen = key(&chosen);
        let entries = options
            .iter()
            .map(|(value, text)| {
                let option = SelectOption::new(key(value), text.clone(), help.clone());
                if let Err(reason) = value.0.require_offered() {
                    option.unavailable(reason)
                } else if value.0.uses_custom_catalog() {
                    option.mark(crate::assets::Icon::HarnessCustom)
                } else {
                    option
                }
            })
            .collect::<Vec<_>>();
        let drawn = self.drawn.clone();
        let control = Select::new("templates-agent", label, help, Role::ComboBox)
            .focus(&self.editor.agent_focus)
            .options(entries)
            .chosen(chosen)
            .on_choose(move |selected, window, cx| {
                let Some(((agent, id), _)) = options
                    .iter()
                    .find(|(value, _)| key(value) == selected.as_ref())
                else {
                    return;
                };
                let (agent, id) = (*agent, id.clone());
                with_editor(&drawn, window, cx, |editor, window, cx| {
                    editor.edit(window, cx, |editor| {
                        let fields = &mut editor.draft.fields;
                        fields.agent = Some(agent);
                        fields.custom_agent = agent.uses_custom_catalog().then_some(id);
                    });
                });
            });
        self.labelled(label, control.into_any_element())
            .into_any_element()
    }

    /// A choice among `options` for `field` (the old `Choice`): segments for two to five options, a select for more,
    /// with a stored value no option offers kept as "<value> (not supported)". An absent choice opens a replacement
    /// selector when a field displays its stored value separately. `set` makes the user's choice. Both presentations
    /// take the same entry handle so Add can focus the field without predicting how many options it will have.
    fn choice<V: Clone + PartialEq + Serialize + 'static>(
        &self,
        field: Field,
        focus: &gpui::FocusHandle,
        mut options: Vec<(V, String)>,
        chosen: Option<V>,
        set: fn(&mut Editor, V, &mut Window, &mut Context<TemplatesDialog>),
    ) -> AnyElement {
        if let Some(chosen) = &chosen
            && !options.iter().any(|(value, _)| value == chosen)
        {
            options.push((chosen.clone(), format!("{} (not supported)", word(chosen))));
        }
        let label = field.label();
        let help = HoverHelp::tooltip(format!("Choose the {label} for this template"));
        let id = format!("templates-{}", field.key());
        let drawn = self.drawn.clone();
        // The available agent determines whether approvals fit in segments.
        // The same non-Custom choices clear the flags in either presentation.
        let drops_flags = |value: &V| {
            field == Field::Permissions && self.edited_flags && Some(value) != chosen.as_ref()
        };
        let control = if chosen.is_some() && (2..=MAX_SEGMENTS).contains(&options.len()) {
            options
                .into_iter()
                .fold(
                    RadioGroup::new(id, label, help.clone(), Role::Group).focus(focus),
                    |group, (value, text)| {
                        let discards = drops_flags(&value);
                        group.option(RadioOption::new(text, help.clone(), value).discards(discards))
                    },
                )
                .chosen(chosen)
                .on_change(move |value, window, cx| {
                    let value = value.clone();
                    with_editor(&drawn, window, cx, |editor, window, cx| {
                        set(editor, value, window, cx)
                    });
                })
                .into_any_element()
        } else {
            let chosen_key = options
                .iter()
                .position(|(value, _)| Some(value) == chosen.as_ref());
            let entries: Vec<SelectOption> = options
                .iter()
                .enumerate()
                .map(|(index, (value, text))| {
                    SelectOption::new(index.to_string(), text.clone(), help.clone())
                        .discards(drops_flags(value))
                })
                .collect();
            let values: Vec<V> = options.into_iter().map(|(value, _)| value).collect();
            Select::new(id, label, help, Role::ComboBox)
                .focus(focus)
                .options(entries)
                .placeholder("Choose a replacement")
                .when_some(chosen_key, |select, index| select.chosen(index.to_string()))
                .on_choose(move |key, window, cx| {
                    let Some(value) = key
                        .parse::<usize>()
                        .ok()
                        .and_then(|index| values.get(index))
                        .cloned()
                    else {
                        return;
                    };
                    with_editor(&drawn, window, cx, |editor, window, cx| {
                        set(editor, value, window, cx)
                    });
                })
                .into_any_element()
        };
        self.labelled(label, control).into_any_element()
    }

    /// The model: any text, with the catalog's models for the template's agent type as suggestions under it, each of
    /// which sets the model when clicked, replacing an escaped read-only value too. The suggestions are the agent's
    /// whole list, with earlier members of each family under Older models. Typing in the field does not filter it.
    fn model(&self) -> Vec<AnyElement> {
        let fields = &self.editor.draft.fields;
        let mut controls = vec![self.labelled_input(Text::Field(Field::Model))];
        let (current, older) = model_suggestions(fields.agent, self.catalog);
        for (group_id, label, heading, suggestions) in [
            (
                "templates-model-suggestions",
                "Model suggestions",
                None,
                current,
            ),
            (
                "templates-older-model-suggestions",
                OLDER_MODELS,
                Some("templates-older-models"),
                older,
            ),
        ] {
            if suggestions.is_empty() {
                continue;
            }
            if let Some(heading) = heading {
                controls.push(option_heading(heading, label, self.palette));
            }
            controls.push(
                div()
                    .id(group_id)
                    .role(Role::Group)
                    .aria_label(label)
                    .flex()
                    .flex_wrap()
                    .gap(px(SUGGESTION_GAP))
                    .children(suggestions.into_iter().map(|id| {
                        let shown = HostText::from_host(id.clone());
                        let name = HostSentence::new(format!("templates-suggestion-{id}-name"))
                            .host(&shown)
                            .accessible_name();
                        Button::new(
                            format!("templates-suggestion-{id}"),
                            name,
                            HoverHelp::sentence(
                                HostSentence::new(format!("templates-suggestion-{id}-help"))
                                    .text("Set model to ")
                                    .host(&shown),
                            ),
                            Role::Button,
                        )
                        .tier(Tier::Neutral)
                        .discards(
                            self.edited_model
                                && self
                                    .editor
                                    .draft
                                    .fields
                                    .model
                                    .as_ref()
                                    .and_then(Option::as_ref)
                                    != Some(&id),
                        )
                        .content(host_text::element(&shown))
                        .busy(self.busy())
                        .on_click(super::on_editor(self.drawn, move |editor, window, cx| {
                            let id = id.clone();
                            editor.edit(window, cx, |editor| {
                                editor.draft.fields.model = Some(Some(id));
                                // The catalog owns this value even when it exactly matches what was typed.
                                // Reuse the input so the pick doesn't disturb its focus handle.
                                if let Some(input) =
                                    editor.inputs.get_mut(&Text::Field(Field::Model))
                                {
                                    input.loaded = None;
                                }
                            })
                        }))
                        .into_any_element()
                    }))
                    .into_any_element(),
            );
        }
        // Not under a model that does not fit: Save refuses both things the hint offers there (R-72V1B).
        if Field::Model.offered(fields) {
            // A custom agent reference can put Agent type on screen without setting fields.agent.
            if fields.agent.is_none() {
                controls.push(
                    hint(
                        "templates-model-no-agent",
                        "Choose an agent type to see model suggestions.",
                        self.palette,
                    )
                    .into_any_element(),
                );
            } else {
                controls.extend(self.catalog_error_line());
            }
            controls.push(
                hint(
                    "templates-model-hint",
                    "Leave blank to use the agent's default model, or enter a model ID without spaces.",
                    self.palette,
                )
                .into_any_element(),
            );
        }
        controls
    }

    /// Only a built-in agent's choices depend on this read. Retrying it leaves typed model text alone,
    /// including IDs the release catalog has never listed.
    fn catalog_error_line(&self) -> Option<AnyElement> {
        let error = self.catalog_error?;
        if self.editor.draft.fields.agent?.uses_custom_catalog() {
            return None;
        }
        let (prefix, retry) = if Field::Model.is_set(&self.editor.draft.fields) {
            (
                "Couldn't load model suggestions: ",
                "Try loading model suggestions again",
            )
        } else {
            (
                "Couldn't load effort options: ",
                "Try loading effort options again",
            )
        };
        let message = HostSentence::new("templates-model-catalog-message")
            .text(prefix)
            .host(error);
        let drawn = self.drawn.clone();
        Some(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(ROW_GAP))
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(self.palette.warn))
                .child(
                    div()
                        .id("templates-model-catalog-error")
                        .role(Role::Status)
                        .aria_label(message.accessible_name())
                        .min_w_0()
                        .child(message.named_by_parent()),
                )
                .child(
                    Button::new(
                        "templates-model-catalog-retry",
                        "Retry",
                        HoverHelp::tooltip(retry),
                        Role::Button,
                    )
                    .tier(Tier::Neutral)
                    .busy(self.catalog_loading)
                    .on_click(move |_, _, cx| {
                        drawn.with_dialog(cx, TemplatesDialog::retry_catalog);
                    }),
                )
                .into_any_element(),
        )
    }

    /// Approvals: the reset and the permissions the agent type offers, and under Custom the words passed in
    /// Farhelm's flags' place, in the Custom flags block the launcher draws too ([`CustomFlags`], the old shared
    /// `CustomPermissionFlags`).
    fn permissions(&self) -> Vec<AnyElement> {
        let fields = &self.editor.draft.fields;
        let options = permission_options(fields.agent);
        if options.is_empty() {
            // Keep the stored mode and its words visible while the picker has no choices. For a retired
            // agent a reset will follow the replacement agent's default, so distinguish it from explicit YOLO.
            let mut mode = crate::templates::summary::permission_label(
                fields.agent,
                fields.permissions.flatten(),
            );
            if fields.permissions == Some(None)
                && fields.agent.is_some_and(LaunchHarness::is_retired)
            {
                mode.push_str(" (reset to default)");
            }
            let stored = div()
                .id("templates-incompatible-permission-mode")
                .role(Role::Label)
                .aria_label(mode.clone())
                .child(mode);
            let mut controls = vec![
                self.labelled(Field::Permissions.label(), stored)
                    .into_any_element(),
            ];
            if let Some(words) = &fields.permission_flags {
                let text = HostText::from_host(farhelm_proto::join_permission_flags(words));
                controls.push(
                    HostSentence::new("templates-incompatible-permission-flags")
                        .mono(&text)
                        .into_any_element(),
                );
            }
            return controls;
        }
        let mut controls = vec![self.choice(
            Field::Permissions,
            &self.editor.permissions_focus,
            options,
            Some(fields.permissions.flatten()),
            |editor, permission: Option<LaunchPermission>, window, cx| {
                editor.choose_permissions(permission, window, cx)
            },
        )];
        if fields.permissions.flatten() != Some(LaunchPermission::Custom) {
            return controls;
        }
        let agent = fields.agent.map_or("the agent", harness_label);
        controls.push(
            CustomFlags::new(
                "templates",
                self.labelled_input(Text::Flags),
                self.flags.to_owned(),
                agent,
            )
            .into_any_element(),
        );
        controls
    }

    /// Draw the shared placement controls with the template's authoring rules. The ordinary Host select stays here
    /// because templates store an install identity rather than the launcher's live host choice.
    fn host(&self) -> Vec<AnyElement> {
        let target = self.editor.draft.fields.launch_target();
        let drawn = self.drawn.clone();
        let controls = build_placement_controls(
            PlacementMode::Authoring,
            target.as_ref(),
            self.recipes,
            self.hosts,
            None,
            move |edit, window, cx| {
                with_editor(&drawn, window, cx, |editor, window, cx| match edit {
                    PlacementEdit::RunsOn(target) => editor.choose_runs_on(target, window, cx),
                    PlacementEdit::Recipe(recipe) => {
                        editor.edit_target(window, cx, |target| LaunchTarget::Environment {
                            recipe,
                            place: target.place(),
                        })
                    }
                    PlacementEdit::ContainerHost(host) => {
                        editor.edit_target(window, cx, |target| LaunchTarget::Environment {
                            recipe: target.recipe().to_owned(),
                            place: target
                                .place()
                                .on_container_host(host)
                                .unwrap_or(target.place()),
                        })
                    }
                });
            },
        );
        let mut rows = Vec::new();
        rows.extend(controls.runs_on.map(|control| {
            self.labelled(
                "Runs on",
                control.focus(&self.editor.runs_on_focus).into_any_element(),
            )
            .into_any_element()
        }));
        rows.extend(controls.recipe.map(|control| {
            self.labelled("Recipe", control.into_any_element())
                .into_any_element()
        }));
        rows.extend(controls.container_host.map(|control| {
            self.labelled("Container host", control.into_any_element())
                .into_any_element()
        }));
        if target.is_none() {
            rows.push(self.host_select());
        }
        rows
    }

    /// A mismatch can still explain a saved choice. Keep the recorded identity as its key so the
    /// closed select shows that host and the reason, but only offer usable identities for new picks
    /// (R-N5PTQ). Only a host missing from the list needs the generic retained label.
    fn host_select(&self) -> AnyElement {
        let fields = &self.editor.draft.fields;
        let help = HoverHelp::tooltip("Host where sessions from this template will run");
        let mut chosen_help = help.clone();
        // Install identities are opaque (R-GC02T). Even a generated placeholder for a host we
        // haven't reached yet can be another host's real identity, or a deleted host's saved one.
        let recorded = |identity: &str| format!("install-{identity}");
        let options: Vec<SelectOption> = self
            .hosts
            .iter()
            .filter(|host| !host.is_session_owned)
            .map(|host| {
                let name = HostSentence::new("templates-host-option").host(&display_name(host));
                if let Some(identity) = install_identity(host) {
                    return SelectOption::sentence(recorded(identity), name, help.clone());
                }
                let reason = match host.state {
                    HostStateView::Connected { .. } => {
                        "Doesn't report a host ID, so it can't be saved in a template".to_owned()
                    }
                    _ => format!("{} — see Hosts", phase::host_words(host)),
                };
                let key = host
                    .identity
                    .as_deref()
                    .map(recorded)
                    .unwrap_or_else(|| format!("unavailable-host-{}", host.id));
                let explanation =
                    HoverHelp::paragraphs([name.clone().text(" · ").text(reason.clone())]);
                if fields.host.is_some() && fields.host == host.identity {
                    chosen_help = explanation.clone();
                }
                SelectOption::sentence(key, name, explanation).unavailable(reason)
            })
            .collect();
        let drawn = self.drawn.clone();
        let mut select = Select::new("templates-host", "Host", chosen_help, Role::ComboBox)
            .options(options)
            .placeholder("Choose a host")
            .retained("Previously saved host (unavailable)", help)
            .on_choose(move |identity, window, cx| {
                let Some(identity) = identity.strip_prefix("install-") else {
                    return;
                };
                with_editor(&drawn, window, cx, |editor, window, cx| {
                    // Drawn only on Existing host, where the template names no environment to clear.
                    editor.edit(window, cx, |editor| {
                        editor.draft.fields.host = Some(identity.to_owned())
                    })
                });
            });
        if let Some(host) = fields.host.as_deref().filter(|host| !host.is_empty()) {
            select = select.chosen(recorded(host));
        }
        self.labelled("Host", select).into_any_element()
    }

    /// The destination: Folder or Managed checkout (the launcher's destination choice, `destination_choice`),
    /// switching between them keeping the text, and the folder path or repository under it.
    fn destination(&self) -> Vec<AnyElement> {
        let github = matches!(
            self.editor.draft.fields.destination,
            Some(TemplateDestination::Github(_))
        );
        let drawn = self.drawn.clone();
        let chosen = if github {
            DestinationKind::Checkout
        } else {
            DestinationKind::Folder
        };
        let help =
            HoverHelp::tooltip("Destination type: an existing folder, or a managed checkout");
        let kind = destination_choice(
            "templates-destination-type",
            chosen,
            false,
            help,
            move |kind, window, cx| {
                let github = kind == DestinationKind::Checkout;
                with_editor(&drawn, window, cx, |editor, window, cx| {
                    editor.edit(window, cx, |editor| {
                        let fields = &mut editor.draft.fields;
                        let text = match fields.destination.take() {
                            Some(
                                TemplateDestination::Folder(text)
                                | TemplateDestination::Github(text),
                            ) => text,
                            None => String::new(),
                        };
                        fields.destination = Some(if github {
                            TemplateDestination::Github(text)
                        } else {
                            TemplateDestination::Folder(text)
                        });
                    })
                });
            },
        );
        let mut controls = vec![
            self.labelled("Destination", kind).into_any_element(),
            // Labelled "Repository" or "Folder path" by its kind (its [`TextSpec`](super::TextSpec)).
            self.labelled_input(Text::Field(Field::Destination)),
        ];
        if github {
            controls.push(
                hint(
                    "templates-checkout-hint",
                    "Each session from this template gets its own managed checkout. Farhelm clones the repository \
                     into a new folder named after the session, under the host's checkout folder. When the last \
                     session using it is deleted, the folder moves to the trash.",
                    self.palette,
                )
                .into_any_element(),
            );
        }
        controls
    }

    /// The session name: its label row with the Base name | Fixed name choice (the old `NameKindControl`; base is the
    /// kind's absence, as stored), the name, and the help explaining numbering and clashes.
    fn session_name(&self) -> Vec<AnyElement> {
        let fixed = self.editor.draft.fields.name_kind == Some(TemplateNameKind::Fixed);
        let drawn = self.drawn.clone();
        let kind = name_kind_control(
            "templates-name-kind",
            fixed.then_some(TemplateNameKind::Fixed),
        )
        .on_change(move |kind, window, cx| {
            let kind = *kind;
            with_editor(&drawn, window, cx, |editor, window, cx| {
                editor.edit(window, cx, |editor| editor.draft.fields.name_kind = kind)
            });
        });
        let label_row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(12.))
            .gap_y(px(6.))
            .child(
                div()
                    .text_size(metrics::TEXT_MD)
                    .text_color(theme::color(self.palette.fg_0))
                    .child("Session name"),
            )
            .child(div().flex_none().child(kind));
        vec![
            div()
                .flex()
                .flex_col()
                .gap(px(FIELD_GAP))
                .min_w_0()
                .child(label_row)
                .children(self.input(Text::Field(Field::Name)))
                .into_any_element(),
            hint("templates-name-kind-hint", NAME_KIND_HELP, self.palette).into_any_element(),
        ]
    }
}

/// A quiet line of help (`.templates-hint`: 12 pixels at a 1.5 line height in `--fg-1`). It is a labelled node named
/// by its words, since plain text is not in the accessibility tree and a screen reader would otherwise never hear it.
pub(super) fn hint(
    id: impl Into<SharedString>,
    text: impl Into<SharedString>,
    palette: &Palette,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    let text: SharedString = text.into();
    div()
        .id(ElementId::Name(id.clone()))
        .debug_selector(move || id.to_string())
        .role(Role::Label)
        .aria_label(text.clone())
        .text_size(metrics::TEXT_SM)
        .line_height(px(SMALL_LINE_HEIGHT))
        .text_color(theme::color(palette.fg_1))
        .child(text)
}

/// The selected agent's current and older model suggestions, in the same order as the launcher.
/// Default and Show all belong to the launcher field, so neither becomes a template suggestion button.
fn model_suggestions(
    agent: Option<LaunchHarness>,
    catalog: Option<&[LaunchCatalogModel]>,
) -> (Vec<String>, Vec<String>) {
    let (Some(agent), Some(catalog)) = (agent, catalog) else {
        return (Vec::new(), Vec::new());
    };
    let mut current = Vec::new();
    let mut older = Vec::new();
    for option in model_options(catalog, Some(agent), "", false) {
        match option {
            ModelOption::Model {
                id, latest: true, ..
            } => current.push(id),
            ModelOption::Model {
                id, latest: false, ..
            } => older.push(id),
            ModelOption::HarnessDefault | ModelOption::ShowAll => {}
        }
    }
    (current, older)
}

/// A stored choice's own word ("xhigh", "smart_approve"), for the "(not supported)" entry that keeps it visible, as the
/// old editor wrote the stored value there.
fn word<V: Serialize>(value: &V) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(word)) => word,
        Ok(serde_json::Value::Null) => "default".to_owned(),
        Ok(other) => other.to_string(),
        Err(_) => String::new(),
    }
}
