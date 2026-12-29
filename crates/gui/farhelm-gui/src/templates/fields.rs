//! The template editor's model: which fields a template sets, how each is added and removed, which ones fit the
//! template's switch and agent type, and why a draft cannot be saved. No GPUI types.
//!
//! R-TPMHP, R-867CZ and R-BKGDB: "The template editor shows only the fields the template sets, with labeled controls
//! and explicit add and remove actions"; its "switches launcher to" choice decides which fields are offered;
//! "Incompatible template fields stay visible and prevent saving until corrected or removed"; "Fields need not form a
//! complete launch, because another stacked template can supply what they omit" (R-72V1B). Ported from the old app's
//! `Field`, `Draft`, `permission_options`, `effort_options`, `save_name_refusal` and `duplicate_name`
//! (`list/templates.rs` at reference commit `24bc0580`).
//!
//! Here's the TLDR of the shape:
//!
//! - The draft holds the wire fields directly ([`TemplateFields`]), so a field's presence, an explicit `null` reset
//!   and a false YOLO answer survive editing without a second translation model. A field is "set" when it is present,
//!   whatever its value: an empty text is a present field the user has not filled in yet, which refuses saving.
//! - [`Field`] lists the editable fields in the old editor's order, each with its label, what adding it puts in the
//!   draft, what removing it takes out (a session name takes its kind; Approvals takes the custom words), whether the
//!   template's switch and agent type offer it, and why a set one does not fit.
//! - [`Draft`] is one editor's template: its name, its fields, and the wrapper prefix's raw text while it does not
//!   parse (kept so a half-typed quote is never lost). [`Draft::refusal`] is the one reason saving is refused, in the
//!   old order.
//!
//! [`check_template_save_values`] judges agent choices, model IDs and folder paths. The editor also checks its
//! switch, the recipe and home folder for a new environment, and the spelling of a GitHub destination (R-6BFEX).
//! Both sets of checks stay outside the store's shape check (R-MDN9D) so a template saved before them can still
//! move with the configuration (R-GTD84) and Delete still offers Undo (R-NNAQK). Whether a partial template fits
//! a particular launcher is left to `farhelm_proto::launcher::apply_template`.

use farhelm_proto::launcher::{
    LaunchCatalogModel, LaunchTemplate, LauncherKind, TEMPLATE_NAME_CAP, TemplateDestination,
    TemplateFields, TemplateSaveIssue, check_template_save_values, command_agent_refusal,
    compatible_efforts,
};
use farhelm_proto::{LaunchEffort, LaunchHarness, LaunchPermission};

use super::apply::template_repository;
use super::dispatch::sentence;
use super::save::without_recipe;
use super::summary::permission_label;
use crate::components::{capitalize_validation, needs_escaping};
use crate::environment_ui::ProviderUi;
use crate::host_text::{HostSentence, HostText};
use crate::launcher::draft::{ENVIRONMENT_HOME, harness_label};
use crate::permission::words::effort_label;

/// A field the editor can show. The order is the old editor's, which is the order the "Sets" list and the add menu
/// use: the command launch's fields first when present, then the agent launch's, then placement and name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    Command,
    /// The command's YOLO assertion. Labelled "Approvals" like [`Field::Permissions`]: the two are one idea for the
    /// user, but separate stored fields, so switching kind can never reinterpret one as the other.
    Yolo,
    Agent,
    Model,
    Effort,
    Permissions,
    Wrapper,
    /// A retired containerized-session choice from an older template: shown so it can be removed, never offered.
    Container,
    Resume,
    Prompt,
    Host,
    Destination,
    Name,
}

impl Field {
    /// Every field, in the editor's order.
    pub const ALL: [Field; 13] = [
        Field::Command,
        Field::Yolo,
        Field::Agent,
        Field::Model,
        Field::Effort,
        Field::Permissions,
        Field::Wrapper,
        Field::Container,
        Field::Resume,
        Field::Prompt,
        Field::Host,
        Field::Destination,
        Field::Name,
    ];

    /// The field's label, the old editor's words.
    pub const fn label(self) -> &'static str {
        match self {
            Field::Prompt => "Initial prompt",
            Field::Agent => "Agent type",
            Field::Model => "Model",
            Field::Effort => "Effort",
            Field::Permissions | Field::Yolo => "Approvals",
            Field::Wrapper => "Wrapper prefix",
            Field::Container => "Containerized",
            Field::Command => "Command",
            Field::Resume => "Resume command",
            Field::Host => "Host",
            Field::Destination => "Destination",
            Field::Name => "Session name",
        }
    }

    /// A stable key for element ids, which tells the two "Approvals" fields apart.
    pub const fn key(self) -> &'static str {
        match self {
            Field::Prompt => "prompt",
            Field::Agent => "agent",
            Field::Model => "model",
            Field::Effort => "effort",
            Field::Permissions => "permissions",
            Field::Wrapper => "wrapper",
            Field::Container => "container",
            Field::Yolo => "yolo",
            Field::Command => "command",
            Field::Resume => "resume",
            Field::Host => "host",
            Field::Destination => "destination",
            Field::Name => "name",
        }
    }

    /// Whether `fields` sets this field. Presence decides, never the value: a reset, an empty text and a false YOLO
    /// answer are all set.
    pub fn is_set(self, fields: &TemplateFields) -> bool {
        match self {
            Field::Prompt => fields.prompt.is_some(),
            Field::Agent => fields.agent.is_some() || fields.custom_agent.is_some(),
            Field::Model => fields.model.is_some(),
            Field::Effort => fields.effort.is_some(),
            Field::Permissions => fields.permissions.is_some(),
            Field::Wrapper => fields.wrapper_prefix.is_some(),
            Field::Container => fields.container.is_some(),
            Field::Command => fields.command.is_some(),
            Field::Yolo => fields.yolo.is_some(),
            Field::Resume => fields.resume_command.is_some(),
            Field::Host => fields.host.is_some() || fields.launch_target().is_some(),
            Field::Destination => fields.destination.is_some(),
            Field::Name => fields.name.is_some(),
        }
    }

    /// Add the field with a starting value, choosing nothing else on the user's behalf (a model or an effort does not
    /// add an agent type). A text starts empty, which refuses saving until it is filled in; a session name starts as a
    /// base name, by having no kind (R-2FT2A: adding the name "starts on base").
    pub fn add(self, fields: &mut TemplateFields) {
        match self {
            Field::Prompt => fields.prompt = Some(String::new()),
            // ALL also includes retired identities, which can be read from a saved template.
            Field::Agent => fields.agent = Some(LaunchHarness::BUILT_INS[0]),
            Field::Model => fields.model = Some(None),
            Field::Effort => fields.effort = Some(None),
            Field::Permissions => fields.permissions = Some(None),
            Field::Wrapper => fields.wrapper_prefix = Some(None),
            Field::Container => fields.container = Some(None),
            Field::Command => fields.command = Some(String::new()),
            Field::Yolo => fields.yolo = Some(fields.declares_custom_agent()),
            Field::Resume => fields.resume_command = Some(None),
            Field::Host => fields.host = Some(String::new()),
            Field::Destination => {
                fields.destination = Some(TemplateDestination::Folder(String::new()));
            }
            Field::Name => {
                fields.name = Some(String::new());
                fields.name_kind = None;
            }
        }
    }

    /// Remove the field: the template then leaves the launcher's value alone, which is not the same as resetting it. A
    /// removed name takes its kind with it (R-2FT2A: "Removing the name field removes its kind"), and removed Approvals
    /// take the custom words that belong to them.
    pub fn remove(self, fields: &mut TemplateFields) {
        match self {
            Field::Prompt => fields.prompt = None,
            Field::Agent => {
                fields.agent = None;
                fields.custom_agent = None;
            }
            Field::Model => fields.model = None,
            Field::Effort => fields.effort = None,
            Field::Permissions => {
                fields.permissions = None;
                fields.permission_flags = None;
            }
            Field::Wrapper => fields.wrapper_prefix = None,
            Field::Container => fields.container = None,
            Field::Command => fields.command = None,
            Field::Yolo => fields.yolo = None,
            Field::Resume => fields.resume_command = None,
            Field::Host => {
                fields.host = None;
                fields.recipe = None;
                fields.target = None;
            }
            Field::Destination => fields.destination = None,
            Field::Name => {
                fields.name = None;
                fields.name_kind = None;
            }
        }
    }

    /// The editor has an explicit "Don't switch" choice. Unlike a missing kind in storage, it never infers
    /// a launch mode from the fields the previous switch left behind.
    fn fits_switch(self, kind: Option<LauncherKind>) -> bool {
        match self {
            Field::Host | Field::Destination | Field::Name => true,
            Field::Agent => kind.is_some(),
            Field::Command | Field::Yolo | Field::Resume => kind == Some(LauncherKind::Command),
            Field::Prompt | Field::Model | Field::Effort | Field::Permissions | Field::Wrapper => {
                kind == Some(LauncherKind::Agent)
            }
            Field::Container => false,
        }
    }

    /// Whether the template's switch and agent type offer the field, for the add menu. "Don't switch" (no kind) offers
    /// only host, destination and session name (R-867CZ); the agent's own capabilities narrow the rest, and with no
    /// agent type every agent-launch choice is offered, since another template may supply the agent. A retired
    /// container field is never offered.
    pub fn offered(self, fields: &TemplateFields) -> bool {
        if !self.fits_switch(fields.kind) {
            return false;
        }
        let active = !fields.agent.is_some_and(LaunchHarness::is_retired);
        match self {
            Field::Host
            | Field::Destination
            | Field::Name
            | Field::Agent
            | Field::Command
            | Field::Yolo
            | Field::Resume => true,
            Field::Prompt => {
                active
                    && fields
                        .agent
                        .is_none_or(|agent| agent.supports_initial_prompt(false))
            }
            Field::Model => active && fields.agent.is_none_or(LaunchHarness::offers_model),
            Field::Effort => active && fields.agent.is_none_or(LaunchHarness::offers_effort),
            Field::Permissions => {
                active
                    && fields
                        .agent
                        .is_none_or(|agent| !agent.is_shell() && !agent.offers_only_yolo())
            }
            Field::Wrapper => active,
            Field::Container => false,
        }
    }

    /// Why a set field blocks Save, using the value issues for this draft. The field stays visible for repair
    /// (R-BKGDB). An environment's own folder rule takes precedence because even an absolute path won't fix it.
    pub fn refusal(self, fields: &TemplateFields, issues: &[TemplateSaveIssue]) -> Option<String> {
        if self == Field::Container {
            return Some(farhelm_proto::RETIRED_CONTAINER_REASON.to_owned());
        }
        if self == Field::Agent
            && let Some(agent) = fields.agent
            && let Err(reason) = agent.require_offered()
        {
            return Some(reason);
        }
        // The Command switch's agent menu leaves out shells and directly integrated agents, but switching an Agent
        // template to Command keeps its agent, so the row says why it no longer fits. A
        // template with no switch never offers the agent row, so the "does not fit" refusal below covers it.
        if self == Field::Agent
            && fields.kind == Some(LauncherKind::Command)
            && let Some(reason) = fields.agent.and_then(command_agent_refusal)
        {
            return Some(reason);
        }
        let custom = fields.agent.is_some_and(LaunchHarness::uses_custom_catalog);
        if self == Field::Yolo && fields.declares_custom_agent() && fields.yolo == Some(false) {
            return Some(farhelm_proto::launcher::CUSTOM_COMMAND_YOLO_REQUIRED.into());
        }
        // Switching tabs keeps the selected agent visible. Generic Custom only describes a Command launch.
        if self == Field::Agent
            && custom
            && fields.kind == Some(LauncherKind::Agent)
            && fields.custom_agent.as_ref().is_none_or(Option::is_none)
        {
            return Some(
                "Plain \"Custom\" is only for Command templates. Choose a built-in or registered custom agent.".into(),
            );
        }
        const UNAVAILABLE: &str = "doesn't apply to this launch mode or agent. Remove it to save.";
        if !self.fits_switch(fields.kind) {
            return Some(UNAVAILABLE.into());
        }
        // Read through `launch_target`, so an older template that stores only a recipe name meets it too.
        if self == Field::Destination
            && let Some(target) = fields.launch_target()
            && let Some(TemplateDestination::Folder(folder)) = &fields.destination
            && !folder.is_empty()
            && folder != ENVIRONMENT_HOME
        {
            let noun = ProviderUi(target.provider()).noun();
            return Some(format!(
                "a new {noun} always starts in its own home folder. Remove this field, enter ~, or choose a managed \
                 checkout."
            ));
        }
        // These explanations go straight into the row as app text. Never echo a model ID or folder here (R-07RYQ).
        issues.iter().find_map(|issue| {
            use TemplateSaveIssue::*;
            let (field, reason) = match *issue {
                ModelNotOffered => (Field::Model, UNAVAILABLE),
                EffortNotOffered => (Field::Effort, UNAVAILABLE),
                PermissionsNotOffered => (Field::Permissions, UNAVAILABLE),
                PromptNotOffered => (Field::Prompt, UNAVAILABLE),
                BlankModel => (
                    Field::Model,
                    "enter a model ID, or leave it blank to use the default.",
                ),
                ModelWhitespace => (
                    Field::Model,
                    "enter a model ID without spaces or other whitespace.",
                ),
                OtherAgentsModel(Some(owner)) => return (self == Field::Model).then(|| {
                    format!(
                        "this agent doesn't offer this model. Switch to {} or change the model.",
                        harness_label(owner)
                    )
                }),
                OtherAgentsModel(None) => (
                    Field::Model,
                    "this agent doesn't offer this model. Change the model or agent type.",
                ),
                InvalidCustomModel(reason) => (Field::Model, reason),
                InvalidCustomEffort(reason) => (Field::Effort, reason),
                UnsupportedPermissions => (
                    Field::Permissions,
                    "this agent doesn't support this approval mode. Change or remove it.",
                ),
                UnsupportedEffort => (
                    Field::Effort,
                    "this agent or model doesn't support this effort level. Change or remove it.",
                ),
                NamedHome => (
                    Field::Destination,
                    "~user isn't supported. Use ~, or start the folder path with / or ~/.",
                ),
                RelativeFolder => (
                    Field::Destination,
                    "start the folder path with / or ~/, or use ~ for home.",
                ),
                // A newly added destination starts empty. Only Save asks the user to fill it in.
                EmptyFolder => return None,
            };
            (self == field).then(|| reason.to_owned())
        })
    }

    /// Whether the field's value holds characters that change how text reads, so that the editor shows it escaped and
    /// read-only while the user has not edited it there (R-FFS9P). Whether they have is the editor's to know
    /// ([`super::editor::Editor`]); this judges a loaded value. Its raw value is kept through unrelated saves, except
    /// where Save trims or refuses it (R-FFS9P). An initial prompt keeps newline and tab editable.
    /// Anything else that is shown escaped makes it read-only too.
    ///
    /// The answer comes from what the field shows ([`farhelm_proto::text::shown_chars`]), so a selector outside an
    /// emoji makes a field read-only and an ordinary "❤️" does not. A save refuses fewer characters (R-MHSFN): a field
    /// that is read-only here can still be one the helm accepts.
    ///
    /// Approvals count through their Custom flags box: the box is the field's text, so a stored flag word holding such
    /// a character makes the whole field read-only, and removing Approvals and adding them back is what replaces the
    /// words (choosing another approval drops them too, as it always drops Custom words). Flags kept beside another
    /// choice (a stored template that fails today's save rules) have no box to escape and leave it editable.
    ///
    /// A custom agent's effort is never read-only here: its box refuses such characters at save ([`Field::refusal`]),
    /// since a custom effort is one word of lowercase letters, digits, hyphens and underscores (R-MNKMN). A custom
    /// agent's model follows the same grammar after trimming outer whitespace.
    pub fn read_only(self, fields: &TemplateFields) -> bool {
        match self {
            Field::Name => fields
                .name
                .as_deref()
                .is_some_and(|text| needs_escaping(text, false)),
            Field::Prompt => fields
                .prompt
                .as_deref()
                .is_some_and(|text| needs_escaping(text, true)),
            Field::Command => fields
                .command
                .as_deref()
                .is_some_and(|text| needs_escaping(text, false)),
            Field::Resume => fields
                .resume_command
                .as_ref()
                .and_then(Option::as_deref)
                .is_some_and(|text| needs_escaping(text, false)),
            Field::Model => fields
                .model
                .as_ref()
                .and_then(Option::as_deref)
                .is_some_and(|text| needs_escaping(text, false)),
            Field::Wrapper => fields
                .wrapper_prefix
                .as_ref()
                .and_then(Option::as_ref)
                .is_some_and(|words| needs_escaping(&words.join(" "), false)),
            Field::Destination => match &fields.destination {
                Some(TemplateDestination::Folder(text) | TemplateDestination::Github(text)) => {
                    needs_escaping(text, false)
                }
                None => false,
            },
            Field::Permissions => {
                fields.permissions == Some(Some(LaunchPermission::Custom))
                    && fields
                        .permission_flags
                        .as_ref()
                        .is_some_and(|words| words.iter().any(|word| needs_escaping(word, false)))
            }
            Field::Agent | Field::Effort | Field::Container | Field::Yolo | Field::Host => false,
        }
    }
}

/// The Approvals choices for `agent`: the reset first, labelled with what it means for this agent ("Guarded · Claude
/// auto mode (reset)"), then every permission the agent offers, or all of them with no agent type, since another
/// template may supply the agent. An explicit choice equal to the agent's default stays its own choice: hiding it would
/// make otherwise valid stored templates unsaveable.
pub fn permission_options(agent: Option<LaunchHarness>) -> Vec<(Option<LaunchPermission>, String)> {
    if agent.is_some_and(|agent| agent.is_shell() || agent.is_retired()) {
        return Vec::new();
    }
    let mut options = vec![(
        None,
        format!("{} (reset to default)", permission_label(agent, None)),
    )];
    options.extend(
        LaunchPermission::ALL
            .iter()
            .copied()
            .filter(|permission| agent.is_none_or(|agent| agent.offers_permission(*permission)))
            .map(|permission| (Some(permission), permission_label(agent, Some(permission)))),
    );
    options
}

/// The Effort choices: "Default" (the reset) first, then the efforts the agent type and model offer in a catalog that
/// was read, or every effort when the agent type or the catalog is unknown (no catalog-based refusal is justified
/// before one is read).
pub fn effort_options(
    fields: &TemplateFields,
    catalog: Option<&[LaunchCatalogModel]>,
) -> Vec<(Option<LaunchEffort>, String)> {
    let efforts = match (fields.agent, catalog.filter(|rows| !rows.is_empty())) {
        (Some(agent), Some(catalog)) => compatible_efforts(
            agent,
            fields
                .model
                .as_ref()
                .and_then(|model| model.as_deref())
                .map(str::trim),
            catalog,
        ),
        _ => farhelm_proto::launcher::EFFORT_ORDER.to_vec(),
    };
    let mut options = vec![(None, "Default".to_owned())];
    options.extend(
        efforts
            .into_iter()
            .map(|effort| (Some(effort), effort_label(Some(effort)).to_owned())),
    );
    options
}

/// One editor's template: its name and its fields as they will be saved, plus the wrapper prefix's raw text while it
/// does not parse. See the module docs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub name: String,
    pub fields: TemplateFields,
    /// The wrapper editor's text while it does not split into words (an open quote): kept visible and refusing saving,
    /// without replacing the last valid word list in `fields`.
    pub wrapper_input: Option<String>,
}

impl Default for Draft {
    /// A new template: no name, the Agent switch, no fields (the old editor's new draft).
    fn default() -> Draft {
        Draft {
            name: String::new(),
            fields: TemplateFields {
                kind: Some(LauncherKind::Agent),
                ..TemplateFields::default()
            },
            wrapper_input: None,
        }
    }
}

impl Draft {
    /// A stored template as the editor opens it. A template from before the switch existed gets the switch its fields
    /// imply (R-867CZ: "opening one infers its switch in the draft only, marked unsaved against its original baseline,
    /// and saving stores that switch"), and a workspace-trust field from an older template is dropped, since Settings
    /// owns trust now and every save drops it. Compared with the stored template, either makes the draft unsaved;
    /// opening never rewrites the stored template itself.
    pub fn from_template(template: &LaunchTemplate) -> Draft {
        let mut fields = template.fields.clone();
        fields.workspace_trust = None;
        fields.kind = fields.kind.or(fields.implied_kind());
        Draft {
            name: template.name.clone(),
            fields,
            wrapper_input: None,
        }
    }

    /// Trim the model only in the copy Save checks and writes. A failed save keeps the text as typed.
    pub fn template(&self) -> LaunchTemplate {
        let mut fields = self.fields.clone();
        fields.trim_model();
        LaunchTemplate {
            name: self.name.clone(),
            fields,
        }
    }

    /// Save as template and the editor share the whole check. The last check
    /// quotes the rejected repository, so both need its own host-text part.
    pub fn refusal(&self, catalog: Option<&[LaunchCatalogModel]>) -> Option<HostSentence> {
        let id = "template-field-refusal";
        if let Some(reason) = self.field_refusal(catalog) {
            return Some(HostSentence::new(id).text(reason));
        }
        let Some(TemplateDestination::Github(text)) = &self.fields.destination else {
            return None;
        };
        let reason = template_repository(text).err()?;
        Some(sentence(id, &reason).prepend_text(format!("{}: ", Field::Destination.label())))
    }

    /// A retired agent takes precedence even over fields that don't fit the current switch (R-V8RAK).
    /// Otherwise give the first reason in the old editor's order, with the recipe added. Check for a wrapper
    /// prefix that does not parse, custom words that do not fit their choice, a field that does not fit, a new
    /// environment with no recipe and a present text left empty. The repository is judged only on Save
    /// ([`Self::refusal`], R-6BFEX) and not on its row, because half-typed text
    /// never parses and the row would show an error during every normal entry. Fields need not form a complete launch,
    /// but another template cannot supply the recipe alone, since a recipe and its place travel together. Whether a
    /// chosen recipe is ready is not checked (R-JWW47). The helm's shape check and the name rules come after this, at
    /// the save.
    fn field_refusal(&self, catalog: Option<&[LaunchCatalogModel]>) -> Option<String> {
        if let Some(agent) = self.fields.agent
            && let Err(reason) = agent.require_offered()
        {
            return Some(format!("{}: {reason}", Field::Agent.label()));
        }
        if let Some(text) = &self.wrapper_input {
            return Some(match farhelm_proto::split_wrapper_prefix(text) {
                Err(reason) => capitalize_validation(reason),
                // The text parses now but has not reached the fields yet; the editor writes it there on every edit,
                // so this is a race the user can resolve by looking again.
                Ok(_) => "Wrapper prefix changed while saving. Review it and try again.".to_owned(),
            });
        }
        if let Err(reason) = farhelm_proto::check_permission_flags(
            self.fields.permissions.flatten(),
            self.fields.permission_flags.as_deref(),
        ) {
            return Some(capitalize_validation(reason));
        }
        let issues = check_template_save_values(&self.fields, catalog);
        for field in Field::ALL
            .into_iter()
            .filter(|field| field.is_set(&self.fields))
        {
            if let Some(reason) = field.refusal(&self.fields, &issues) {
                return Some(format!("{}: {reason}", field.label()));
            }
        }
        let fields = &self.fields;
        if let Some(target) = fields.launch_target()
            && target.recipe().is_empty()
        {
            return Some(without_recipe(&target));
        }
        let destination = fields
            .destination
            .as_ref()
            .map(|destination| match destination {
                TemplateDestination::Folder(text) | TemplateDestination::Github(text) => {
                    text.as_str()
                }
            });
        for (label, value) in [
            ("command", fields.command.as_deref()),
            (
                "resume command",
                fields
                    .resume_command
                    .as_ref()
                    .and_then(|resume| resume.as_deref()),
            ),
            ("host", fields.host.as_deref()),
            ("session name", fields.name.as_deref()),
            ("destination", destination),
        ] {
            if value == Some("") {
                let verb = if label == "host" { "Choose" } else { "Enter" };
                return Some(format!("{verb} a {label}, or remove this field"));
            }
        }
        None
    }
}

/// Why saving under `name` is refused because of the name alone, or `None`. `previous` is the stored template the
/// editor opened (`None` for a new template or a copy), `names` the templates the store holds, or `None` while the
/// helm reports it could not read them (or before its first snapshot arrived).
///
/// Saving under the template's own name replaces it, which is the point of editing (last write wins, R-RDBA3), and is
/// never checked: a stored name the new-name rule would refuse keeps saving under itself. Any other save, a new
/// template or a rename, must use a name that passes that rule (R-G1759, `check_new_template_name`) and that no
/// template has ([`taken_refusal`]).
pub fn name_refusal(
    previous: Option<&str>,
    name: &str,
    names: Option<&[&str]>,
) -> Option<HostSentence> {
    if previous == Some(name) {
        return None;
    }
    if let Err(reason) = farhelm_proto::launcher::check_new_template_name(name) {
        return Some(
            HostSentence::new("template-name-refusal").text(capitalize_validation(reason)),
        );
    }
    taken_refusal(name, names)
}

/// Why writing a template under `name` would replace another template, or `None` when the list shows the name is free.
/// A list the helm could not read proves nothing, so it refuses too (R-THAAP: Save as template "refuses a taken name
/// without overwriting").
///
/// This is the whole name check for a delete's Undo, which restores the dialog's loaded copy under its old name: a
/// stored name that predates part of the new-name rule keeps its Undo (R-G1759), so Undo must not run
/// [`name_refusal`]'s new-name rule. The sentence names the conflicting template as its own host value so the name
/// cannot reorder the words around it. Undo supplies its own wording.
pub fn taken_refusal(name: &str, names: Option<&[&str]>) -> Option<HostSentence> {
    let sentence = HostSentence::new("template-name-refusal");
    match names {
        None => Some(sentence.text(
            "Couldn't load the template list to check if this name is already taken. Try saving again once templates \
             are available.",
        )),
        Some(names) => names.contains(&name).then(|| {
            sentence
                .text("A template named \"")
                .host(&HostText::from_host(name))
                .text("\" already exists. Edit that one or choose another name.")
        }),
    }
}

/// The name Duplicate suggests for a copy of `name`: every character a new name cannot hold (whitespace, `/` and `\`)
/// replaced by `-`, so that the suggestion passes its own Save, then `-copy`, `-copy-2` and so on until a name no
/// template in `names` has, cut at a character boundary to fit the helm's name limit (R-F39RC, R-5ETNV).
pub fn duplicate_name(name: &str, names: &[&str]) -> String {
    let name: String = name
        .chars()
        .map(|ch| {
            if ch.is_whitespace() || matches!(ch, '/' | '\\') {
                '-'
            } else {
                ch
            }
        })
        .collect();
    let mut number = 1usize;
    loop {
        let suffix = if number == 1 {
            "-copy".to_owned()
        } else {
            format!("-copy-{number}")
        };
        let mut end = name
            .len()
            .min(TEMPLATE_NAME_CAP.saturating_sub(suffix.len()));
        while !name.is_char_boundary(end) {
            end -= 1;
        }
        let candidate = format!("{}{suffix}", &name[..end]);
        if !names.contains(&candidate.as_str()) {
            return candidate;
        }
        number += 1;
    }
}
