//! Save as template's model: what the launcher offers to keep, and what is checked when the panel opens.
//!
//! R-MRGZF, R-VB8K5 and R-0ZDVS (the Save as template rules): an inline checklist offers the current tab's choices, the
//! host or new environment, the destination and the session name, some of them checked, and the saved template holds
//! the checked ones and the active launch kind. R-PQZPJ and R-GESSP: the panel "shares the snapshot reader used for
//! application" ([`super::apply::snapshot`]), and what the user chose is told apart from what the launcher filled in by
//! itself. This module is that mapping, with no GPUI types; the panel drawing it is [`super::save_panel`].
//!
//! Ported from the old app's `Candidate` and `choice_text` (`list/save_template.rs` at reference commit `24bc0580`).
//! Where the old launcher kept its own flags for what the user chose by hand, this reads the draft's own record of it:
//! the folder's and the name's touched marks, and the draft's `host_chosen`, `environment_chosen`,
//! `permissions_chosen` and `wrapper_explicit`, all set by its hand-edit methods, which template application goes
//! through too, and the last two also by restoring a stored agent launch.
//!
//! A new environment takes the Host row's place ([`Field::Host`]), as it does in the Templates editor. It is saved as
//! its recipe and place, which make a new environment each time, never as the host an environment runs on. The old app
//! offered no Save as template there.
//!
//! The destination offered is the snapshot's: the folder, or a managed checkout's chosen repository, which is always
//! checked (R-VB8K5: "A GitHub repository is always checked"). While a checkout is chosen the set-aside folder is not
//! offered, and a repository field holding only typed text offers no destination. Neither is a new environment's
//! folder, which is always its home.

use farhelm_proto::LaunchTarget;
use farhelm_proto::launcher::{
    LauncherKind, TemplateDestination, TemplateFields, TemplateNameKind,
};
use farhelm_proto::ui_channel::HostView;

use super::fields::Field;
use super::summary::permission_label;
use crate::environment_ui::ProviderUi;
use crate::launcher::draft::{LaunchDraft, harness_label};
use crate::permission::words::launch_effort_label;

/// The values the panel offers and which of them start checked, fixed when the panel opens: the old panel's snapshot
/// "stays fixed while this inline panel is open, even if the surrounding launcher changes".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    /// Every value offered, as the template would store it. A field the launcher has no value for is absent, and so not
    /// offered.
    pub fields: TemplateFields,
    /// The offered fields checked when the panel opens, in the editor's field order.
    pub checked: Vec<Field>,
    /// Why the Host row is missing, for the panel to say in its place: the host cannot be identified, or the new
    /// environment has no recipe to make it from (R-0ZDVS). `None` when the row is offered.
    pub host_omitted: Option<String>,
    /// The offered host and folder belonged to different installations when the panel opened. Either is still
    /// useful on its own, so this constrains which fields can be saved together, not which ones are offered.
    pub folder_host_mismatch: bool,
}

/// Why an ordinary host is not offered: a template names one by its install identity, and this one has no usable one.
const HOST_UNIDENTIFIED: &str =
    "This host isn't set up or verified yet, so it can't be saved in a template.";

/// Why a new environment is not offered: a place without a recipe says nothing a later launch could start from. The
/// provider supplies the noun, so the line says "sandbox" or "container" (R-C2J4H). The template editor refuses such a
/// template in the same words ([`Draft::refusal`](super::fields::Draft::refusal)).
pub(super) fn without_recipe(target: &LaunchTarget) -> String {
    let noun = ProviderUi(target.provider()).noun();
    format!("Choose a recipe to save the new {noun} in the template.")
}

impl Candidate {
    /// What the launcher's `draft` offers, read through the one launcher snapshot, with `hosts` naming the draft's host
    /// by its install identity. A host without a usable one is not offered, and neither is a new environment with no
    /// recipe chosen; [`Self::host_omitted`] then says why.
    ///
    /// Only the active tab's values are read: the other tab's draft is kept for a later switch, never saved. Agent
    /// type, model, effort, the initial prompt, the command, its YOLO answer and an opted-in resume command start
    /// checked whenever they are set, Clone's launch choices included. Permissions and the wrapper prefix start checked
    /// only after an explicit choice, the host only after a hand pick, a new environment only once it is the user's
    /// choice and not only what Clone or New filled in ([`LaunchDraft::environment_chosen`]), the folder only after
    /// typing or picking it, and the session name only after typing it or applying a template that sets it; until then
    /// they are offered unchecked. A permission or prompt the chosen agent type cannot take is not offered at all, even
    /// when a Clone's or a recent setup's choice marks it explicit. Save still checks the selected values.
    pub fn from_draft(draft: &LaunchDraft, hosts: &[HostView]) -> Candidate {
        let state = super::apply::snapshot(draft, hosts);
        // A base name comes through the snapshot as its original text, without the number a taken folder moved it to,
        // be it a template's or the `<title>-clone` a Clone starts with. A name without a template's kind is offered as
        // a base name, whose kind is the field's absence.
        let name = state.name.clone().filter(|name| !name.is_empty());
        let name_kind = name.as_ref().and(
            state
                .name_kind
                .filter(|kind| *kind == TemplateNameKind::Fixed),
        );
        let environment = state.target.is_some();
        let mut fields = TemplateFields {
            kind: state.kind,
            host: state.host.clone(),
            target: state
                .target
                .clone()
                .filter(|target| !target.recipe().is_empty()),
            // A new environment's folder is always its home, never the user's choice, so it is not offered (R-VB8K5),
            // although the snapshot reports it.
            destination: state.destination.clone().filter(|destination| {
                !environment || matches!(destination, TemplateDestination::Github(_))
            }),
            name,
            name_kind,
            ..TemplateFields::default()
        };
        let chosen_permissions = draft.agent.permissions_chosen;
        match state.kind {
            Some(LauncherKind::Agent) => {
                fields.prompt = state.prompt.clone();
                fields.agent = state.harness;
                fields.custom_agent = state.custom_agent.clone().map(Some);
                fields.model = state.model.clone().map(Some);
                fields.effort = state.effort.map(Some);
                // An explicit choice of the agent's default is saved as a reset (present, null); a passive one is not
                // offered.
                fields.permissions = (state.permissions.is_some() || chosen_permissions)
                    .then_some(state.permissions);
                fields.permission_flags = state.permission_flags.clone();
                // Offered even when empty ("None"), so an explicitly cleared prefix saves as a reset.
                fields.wrapper_prefix = Some(state.wrapper_prefix.clone());
                for field in [Field::Permissions, Field::Prompt] {
                    if !field.offered(&fields) {
                        field.remove(&mut fields);
                    }
                }
            }
            Some(LauncherKind::Command) => {
                fields.agent = state.command_agent;
                fields.custom_agent = state
                    .command_agent
                    .filter(|agent| agent.uses_custom_catalog())
                    .map(|_| state.command_custom_agent.clone());
                fields.command = (!state.command.is_empty()).then(|| state.command.clone());
                // A custom declaration supplies its answer. An earlier built-in's No still belongs to that draft.
                fields.yolo = state
                    .yolo
                    .filter(|answer| *answer || !fields.declares_custom_agent());
                fields.resume_command = state.resume_command.clone().map(Some);
            }
            None => {}
        }
        let checked = Field::ALL
            .into_iter()
            .filter(|field| {
                field.is_set(&fields)
                    && match field {
                        Field::Permissions => chosen_permissions,
                        Field::Wrapper => draft.agent.wrapper_explicit,
                        Field::Host if environment => draft.environment_chosen,
                        Field::Host => draft.host_chosen,
                        Field::Destination => {
                            draft.folder.is_touched()
                                || matches!(
                                    fields.destination,
                                    Some(TemplateDestination::Github(_))
                                )
                        }
                        Field::Name => draft.name.is_touched(),
                        _ => true,
                    }
            })
            .collect();
        let host_omitted = (!Field::Host.is_set(&fields)).then(|| match &state.target {
            Some(target) => without_recipe(target),
            None => HOST_UNIDENTIFIED.to_owned(),
        });
        Candidate {
            folder_host_mismatch: fields.host.is_some()
                && matches!(fields.destination, Some(TemplateDestination::Folder(_)))
                && draft.folder_installation_mismatched(hosts),
            fields,
            checked,
            host_omitted,
        }
    }

    /// The fields to save with `checked` checked and the session name as `name_kind` (`None` is a base name): the active
    /// launch kind always, and every unchecked field removed. Unchecking the name drops its kind too, even when Fixed was
    /// chosen before.
    pub fn selected(
        &self,
        checked: &[Field],
        name_kind: Option<TemplateNameKind>,
    ) -> TemplateFields {
        let mut fields = self.fields.clone();
        for field in Field::ALL {
            if !checked.contains(&field) {
                field.remove(&mut fields);
            }
        }
        fields.name_kind = fields.name.as_ref().and(name_kind);
        fields
    }
}

/// How the checklist shows `field`'s offered value, as raw text for the host-text element to draw escaped (template
/// text may hold characters an agent or the command line wrote). The old panel's `choice_text`: an initial prompt by its
/// first line, with an ellipsis when more lines follow; approvals and effort in the launcher's words; an empty wrapper
/// prefix as "None"; an unset value as "Default". A host or a new environment is shown by the launcher's own label for
/// it, which the panel is given, so it is `None` here.
pub fn choice_text(field: Field, fields: &TemplateFields) -> Option<String> {
    let value = match field {
        Field::Prompt => fields
            .prompt
            .as_ref()
            .map(|prompt| match prompt.split_once('\n') {
                Some((first, _)) => format!("{first}…"),
                None => prompt.clone(),
            }),
        Field::Agent => fields
            .custom_agent
            .clone()
            .flatten()
            .or_else(|| fields.agent.map(|agent| harness_label(agent).to_owned())),
        Field::Model => fields.model.clone().flatten(),
        Field::Effort => fields
            .effort
            .as_ref()
            .and_then(Option::as_ref)
            .map(|effort| launch_effort_label(Some(effort)).to_owned()),
        Field::Permissions => Some(format!(
            "{}{}",
            permission_label(fields.agent, fields.permissions.flatten()),
            fields
                .permission_flags
                .as_deref()
                .map(|words| format!(" · {}", farhelm_proto::join_permission_flags(words)))
                .unwrap_or_default(),
        )),
        Field::Wrapper => Some(
            fields
                .wrapper_prefix
                .clone()
                .flatten()
                .map(|words| words.join(" "))
                .unwrap_or_else(|| "None".to_owned()),
        ),
        Field::Command => fields.command.clone(),
        Field::Yolo => fields
            .yolo
            .map(|yolo| if yolo { "YOLO" } else { "Keeps safety checks" }.to_owned()),
        Field::Resume => fields.resume_command.clone().flatten(),
        Field::Destination => fields
            .destination
            .as_ref()
            .map(|destination| match destination {
                TemplateDestination::Folder(text) => text.clone(),
                TemplateDestination::Github(text) => format!("gh:{text}"),
            }),
        Field::Name => fields.name.clone(),
        Field::Host | Field::Container => return None,
    };
    Some(value.unwrap_or_else(|| "Default".to_owned()))
}
