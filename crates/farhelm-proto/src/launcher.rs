//! The launcher's rules that both the desktop app and the helm apply: the model
//! catalog's row type, how picking an agent type reconciles the choices made
//! for another one, and launch templates (`CONTRACT/templates.md`).
//!
//! These live in the wire crate rather than in either side because they must
//! agree exactly. The desktop app replays the edits in its launcher and
//! takes the combined YOLO answer from here (R-4WMR6). The helm uses the
//! same result for `farhelm agent create --template` and spawn.
//!
//! Nothing here validates a launch as a whole; that is the
//! helm's compiler for an agent launch and [`crate::CommandLaunch::validate`]
//! for a command launch. Quick-launch eligibility checks for a retired choice
//! and whether the active kind has its required agent or command. Applying a template checks whether
//! each of its fields APPLIES to the launcher it is applied to.

use serde::{Deserialize, Serialize};

use crate::{LaunchEffort, LaunchEffortValue, LaunchHarness, LaunchPermission, LaunchSelection};

// ---------------------------------------------------------------------------
// The model catalog and agent-type reconciliation
// ---------------------------------------------------------------------------

/// One model the helm's release catalog recognizes, with the efforts it accepts.
///
/// What `GET /api/launch-catalog` answers with, one row per model. Custom
/// model ids are not rows: they are whatever a user types, owned by the
/// agent type they were entered for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchCatalogModel {
    pub id: String,
    /// The versionless family name is also the launcher's shorthand for its current model.
    /// Defaults to empty for catalog JSON written before model families.
    #[serde(default)]
    pub family: String,
    /// The current model for this family on this harness. Defaults to true for the same JSON, which listed only
    /// current models.
    #[serde(default = "catalog_default_latest")]
    pub latest: bool,
    pub harness: LaunchHarness,
    pub efforts: Vec<LaunchEffort>,
}

impl LaunchCatalogModel {
    /// Whether agent type `harness` offers this row: its own rows, or those of the type whose catalog it borrows
    /// ([`LaunchHarness::model_catalog`], Antigravity (Farhelm) offering Antigravity's). The row's `harness` stays its
    /// one owner either way (R-CYK8Y), so this is the question to ask wherever a chosen agent type meets a catalog row;
    /// comparing `harness` directly would leave a borrowing type with no models.
    pub fn offered_by(&self, harness: LaunchHarness) -> bool {
        self.harness == harness.model_catalog()
    }

    /// A family word selects only the current catalog row, even when the same family has older selectable IDs.
    pub fn matches_family_word(&self, query: &str) -> bool {
        !self.harness.is_retired()
            && self.latest
            && !self.family.is_empty()
            && self.family.eq_ignore_ascii_case(query)
    }
}

/// Shorthand words the launcher waits for before it has the release catalog.
/// The helm tests that this list exactly matches the families it serves.
pub const CATALOG_FAMILIES: &[&str] = &[
    "astra",
    "carbon",
    "ember",
    "fable",
    "glm",
    "glm-flash",
    "grok",
    "hydrogen",
    "luna",
    "neon",
    "opus",
    "sol",
    "sonnet",
    "spark",
    "wonder",
];

/// Recognize reserved family words even before the catalog has arrived. Ownership still comes from its rows.
pub fn is_catalog_family_word(query: &str) -> bool {
    CATALOG_FAMILIES
        .iter()
        .any(|word| word.eq_ignore_ascii_case(query))
}

/// Read a catalog row without `latest` (JSON written before model families) as a current suggestion.
const fn catalog_default_latest() -> bool {
    true
}

/// Every effort in the order the launcher lists them.
pub const EFFORT_ORDER: &[LaunchEffort] = &[
    LaunchEffort::Off,
    LaunchEffort::Minimal,
    LaunchEffort::Low,
    LaunchEffort::Medium,
    LaunchEffort::High,
    LaunchEffort::Xhigh,
    LaunchEffort::Max,
    LaunchEffort::Ultra,
];

/// The efforts an agent type offers for `model`: that model's own list when
/// the catalog knows it, otherwise every effort some catalog model of that
/// agent type offers. An agent type that borrows another's catalog rows
/// ([`LaunchHarness::model_catalog`]) reads that type's rows.
pub fn compatible_efforts(
    harness: LaunchHarness,
    model: Option<&str>,
    catalog: &[LaunchCatalogModel],
) -> Vec<LaunchEffort> {
    let rows = harness.model_catalog();
    if let Some(model) = model.map(|model| harness.catalog_model_id(model))
        && let Some(entry) = catalog
            .iter()
            .find(|entry| entry.harness == rows && entry.id == model)
    {
        return entry.efforts.clone();
    }

    EFFORT_ORDER
        .iter()
        .copied()
        .filter(|effort| {
            catalog
                .iter()
                .any(|entry| entry.harness == rows && entry.efforts.contains(effort))
        })
        .collect()
}

/// Spell the effort choices exactly as an agent can pass them on its next CLI attempt.
fn effort_words(efforts: &[LaunchEffort]) -> String {
    efforts
        .iter()
        .map(|effort| effort.as_cli_arg())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Move an agent launch's choices to another agent type without keeping
/// values the new type cannot use (R-8RFZD: "Switching agents in a launcher
/// draft clears incompatible choices and a permission equal to the previous
/// agent's default"). The Templates editor and `agent template edit` do not
/// come through here: they keep saved fields as the rule describes.
///
/// A model is owned either by the release catalog or, for a custom id, by the
/// agent type on which it was entered; the caller passes that ownership so a
/// click, a search result and a template make exactly the same
/// reconciliation. Effort is independent when the new type still offers it;
/// only an effort the new model or type cannot accept is cleared.
/// Unsupported permissions fall back to the destination's default, and a
/// source's default YOLO never becomes an explicit preference for another
/// type. Callers must keep the source agent type in `selection`.
///
/// Returns the reconciled selection and who owns its model now.
pub fn reconcile_harness_selection(
    mut selection: LaunchSelection,
    model_owner: Option<LaunchHarness>,
    harness: LaunchHarness,
    catalog: &[LaunchCatalogModel],
) -> (LaunchSelection, Option<LaunchHarness>) {
    let source = selection.harness;
    if source != harness {
        // Even when both agents offer Guarded, the reviewer belongs to the original agent alone.
        selection.guarded_reviewer = None;
    }
    if source != harness && selection.permissions == Some(LaunchPermission::Custom) {
        // Permission words belong to the source agent's CLI, even when the
        // destination also offers custom. Never carry them across agents.
        selection.permissions = None;
        selection.permission_flags = None;
    }
    // A choice equal to the source's default does not pin another harness
    // to it. The destination supplies its own default; other supported
    // choices survive. Guarded is the default wherever it is offered.
    if selection.harness != harness
        && selection.permissions == selection.harness.omitted_permission()
    {
        selection.permissions = None;
    }
    selection.harness = harness;
    if harness.uses_custom_catalog() {
        if source != harness {
            selection.model = None;
            selection.effort = None;
        }
        selection.permissions = harness.request_permission(selection.permissions);
        selection.workspace_trust = None;
        return (selection, Some(harness));
    }
    selection.custom_agent = None;
    if !harness.offers_model() {
        // Grok exposes no model, effort or workspace-trust choice. Clear retained values at the harness
        // boundary so a recent setup or prior selection cannot manufacture a
        // launch shape that the helm must reject later.
        selection.model = None;
        selection.effort = None;
        selection.workspace_trust = None;
        selection.permissions = harness.request_permission(selection.permissions);
        return (selection, None);
    }
    // Ownership is read in both harnesses' catalog spellings
    // (`LaunchHarness::catalog_model_id`). The destination's spelling keeps
    // a bare `gpt-6-luna` moved to OpenCode as OpenCode's model; the
    // source's spelling still recognizes a model the source harness owns,
    // so Claude's `claude-fable-5` moved to OpenCode (where it reads as an
    // unknown `opencode/claude-fable-5`) is cleared rather than kept as a
    // custom OpenCode id. A foreign older entry alone does not reserve a
    // spelling the chosen harness could already use as a custom ID. A caller
    // bringing a custom model from history names its new owner explicitly,
    // so the previous selection cannot claim the incoming spelling.
    //
    // Catalog rows name the agent type that owns them; an agent type that
    // borrows another's rows (`LaunchHarness::model_catalog`, Antigravity
    // (Farhelm) reading Antigravity's) is matched through that owner, so moving
    // between the two keeps the model. The same holds for a custom model id:
    // one typed on either of the pair is a model of the same CLI, so it moves
    // with the switch and the destination becomes its owner (R-TZYXB).
    let rows = harness.model_catalog();
    let source_rows = source.model_catalog();
    let known_owners = selection.model.as_ref().map(|model| {
        let in_destination = harness.catalog_model_id(model);
        let in_source = source.catalog_model_id(model);
        catalog
            .iter()
            .filter(|candidate| !candidate.harness.is_retired())
            .filter(|candidate| {
                (candidate.id == in_destination && (candidate.latest || candidate.harness == rows))
                    || (model_owner != Some(harness)
                        && candidate.harness == source_rows
                        && candidate.id == in_source)
            })
            .map(|candidate| candidate.harness)
            .collect::<Vec<_>>()
    });
    let known_is_owned = known_owners
        .as_ref()
        .is_some_and(|owners| owners.contains(&rows));
    let owner = known_is_owned.then_some(harness).or(model_owner);
    let retained_owner = known_is_owned
        .then_some(harness)
        .or((model_owner.map(LaunchHarness::model_catalog) == Some(rows)).then_some(harness));
    if (known_owners
        .as_ref()
        .is_some_and(|owners| !owners.is_empty())
        && !known_is_owned)
        || (known_owners.as_ref().is_none_or(|owners| owners.is_empty())
            && owner.is_some()
            && retained_owner.is_none())
    {
        selection.model = None;
    }
    if selection.effort.as_ref().is_some_and(|effort| {
        effort.known().is_none_or(|known| {
            !compatible_efforts(harness, selection.model.as_deref(), catalog).contains(&known)
        })
    }) {
        selection.effort = None;
    }
    selection.permissions = harness.request_permission(selection.permissions);
    if !harness.offers_workspace_trust() {
        selection.workspace_trust = None;
    }
    (selection, retained_owner)
}

// ---------------------------------------------------------------------------
// Launch templates
// ---------------------------------------------------------------------------

/// The launcher's two launch kinds, as a template names them.
///
/// Separate from [`crate::LaunchKind`], which also names the legacy kind a
/// launcher can never produce.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LauncherKind {
    Agent,
    Command,
}

/// Where a launch runs: an existing folder, or a fresh checkout of a GitHub
/// repository (`owner/name`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum TemplateDestination {
    Folder(String),
    Github(String),
}

/// Whether a template supplies a reusable checkout-name base or an exact name.
/// Absence in stored fields means Base, so existing templates need no rewrite.
/// Only managed-checkout allocation numbers a base; ordinary folders may keep
/// duplicate session titles, and an explicit name typed by a caller stays exact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TemplateNameKind {
    Base,
    Fixed,
}

/// Deserialize a field where absent and `null` mean different things:
/// absent leaves the launcher's value alone, `null` resets it to the agent
/// type's default. Used with `#[serde(default)]`, which supplies the
/// absent case.
fn present<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

/// What a template sets: every launcher field, each optional (R-RP52A: "A
/// template may set any launcher field").
///
/// A field left out keeps whatever the launcher already holds, which is what
/// lets templates stack. The agent-launch choices that have a default
/// (model, effort, permissions) and the resume command
/// distinguish absent from `null`: `null` explicitly resets the choice, the
/// way choosing "harness default" by hand does. The host is named by its
/// recorded install identity, never by registry id, so a row retargeted to
/// another install makes the field inapplicable rather than aiming it at the
/// successor. Unknown fields are refused, so a misspelled field is an error
/// rather than a silently ignored edit.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TemplateFields {
    /// Sent once by each create using these edits, never saved in the
    /// resulting session's reusable launch. Absence keeps the current draft.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<LauncherKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<LaunchHarness>,
    /// The catalog ID accompanies the active draft's custom harness. Null clears it explicitly.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub custom_agent: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub model: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub effort: Option<Option<LaunchEffortValue>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub permissions: Option<Option<LaunchPermission>>,
    /// Literal custom words travel with the template's Custom choice, never
    /// independently of it. Later permission edits clear the older words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission_flags: Option<Vec<String>>,
    /// Absent leaves the current agent's prefix alone; null explicitly runs
    /// the composed agent command without one.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub wrapper_prefix: Option<Option<Vec<String>>>,
    /// Decode-only retired container choice. A stored object refuses application;
    /// explicit null may remove it, while omission leaves the current draft alone.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub container: Option<Option<crate::ContainerConfig>>,
    /// Retained to decode stored templates and older clients. This field
    /// neither applies a choice nor implies an agent launch; new saves drop it.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub workspace_trust: Option<Option<bool>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yolo: Option<bool>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub resume_command: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Compatibility input for stored recipe-only sandbox templates. New GUI
    /// choices carry a complete target; old names keep their account placement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipe: Option<String>,
    /// Canonical fresh-machine placement. Legacy recipe-only fields remain
    /// readable, but new GUI definitions store this complete recipe/place pair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<crate::LaunchTarget>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination: Option<TemplateDestination>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Travels with `name` when templates stack. Writers omit Base in storage;
    /// an explicit Base remains decodable so agent edit can replace Fixed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_kind: Option<TemplateNameKind>,
}

/// Whether one saved template can carry the direct quick-launch mark.
///
/// The editor and agent template writes use the same active-kind check as a
/// sequence containing just this template. A key may still name a partial
/// template; the mark requires enough choices to attempt direct launch, whose
/// full validation still belongs to the launcher and helm.
pub fn quick_launch_eligible(fields: &TemplateFields) -> bool {
    stacked_quick_launch_eligible(std::iter::once(fields))
}

/// Estimate whether ordered template edits supply the active launch kind.
///
/// Like a fresh New draft, the fold starts on Agent with no selected agent.
/// Each supplied kind or command replaces its previous value; an agent choice
/// updates the agent draft only while Agent is active. A custom agent choice
/// needs a registration ID on that tab. Dormant choices survive tab switches,
/// and a command's declared registration cannot complete the agent draft.
/// This knows no catalog or hosts: applying every template and validating the
/// resulting launch remain the launcher's and helm's responsibility.
pub fn stacked_quick_launch_eligible<'t>(
    templates: impl IntoIterator<Item = &'t TemplateFields>,
) -> bool {
    let mut kind = LauncherKind::Agent;
    let mut agent = None;
    let mut has_custom_agent = false;
    let mut command = None;
    for fields in templates {
        // A retired choice fails application at this step, even if a later template
        // would overwrite it or switch tabs. An existing mark can still be cleared
        // (R-W7W3F).
        if fields.agent.is_some_and(LaunchHarness::is_retired) {
            return false;
        }
        if let Some(next) = fields.kind {
            kind = next;
        }
        if kind == LauncherKind::Agent {
            if let Some(next) = fields.agent {
                agent = Some(next);
                has_custom_agent &= next.uses_custom_catalog();
            }
            if agent.is_some_and(LaunchHarness::uses_custom_catalog)
                && let Some(id) = &fields.custom_agent
            {
                has_custom_agent = id.is_some();
            }
        }
        if let Some(next) = &fields.command {
            command = Some(next);
        }
    }
    match kind {
        LauncherKind::Agent => {
            agent.is_some_and(|agent| !agent.uses_custom_catalog() || has_custom_agent)
        }
        LauncherKind::Command => command.is_some_and(|command| !command.trim().is_empty()),
    }
}

impl TemplateFields {
    /// Normalize only an actual model ID. Omitting the field and resetting it
    /// to Default have distinct effects when templates stack.
    pub fn trim_model(&mut self) {
        if let Some(Some(model)) = &mut self.model {
            *model = model.trim().to_owned();
        }
    }

    /// A named registration or the generic declaration both identify a custom agent.
    pub fn declares_custom_agent(&self) -> bool {
        self.agent.is_some_and(LaunchHarness::uses_custom_catalog)
            || matches!(self.custom_agent, Some(Some(_)))
    }

    /// Whether the template sets a command-launch choice, including a false
    /// YOLO assertion or an explicit null reset of the resume command.
    ///
    /// The agent type is shared by both launch kinds: beside these fields it
    /// declares the command's agent, rather than requiring an agent launch.
    pub fn sets_command_fields(&self) -> bool {
        self.command.is_some() || self.yolo.is_some() || self.resume_command.is_some()
    }

    /// Whether the template sets a choice available only to agent launches.
    /// Explicit null resets still count as choices, except for retired
    /// workspace trust, whose old wire value is accepted and ignored.
    ///
    /// This deliberately excludes the agent type, which a command launch may
    /// declare too. Including it would reject valid agent-plus-command templates
    /// when the helm checks for mixed launch kinds.
    pub fn sets_agent_only_fields(&self) -> bool {
        self.model.is_some()
            || self.effort.is_some()
            || self.permissions.is_some()
            || self.permission_flags.is_some()
            || self.wrapper_prefix.is_some()
            || self.container.is_some()
            || self.prompt.is_some()
    }

    /// Infer the launcher tab from choices alone, without consulting `kind`.
    ///
    /// Command choices take precedence because an accompanying agent type
    /// declares the command's agent. Otherwise an agent type or agent-only
    /// choice implies an agent launch; placement alone implies neither. Callers
    /// keep explicit kinds and decide whether mixed choices should be refused.
    pub fn implied_kind(&self) -> Option<LauncherKind> {
        if self.sets_command_fields() {
            Some(LauncherKind::Command)
        } else if self.agent.is_some() || self.sets_agent_only_fields() {
            Some(LauncherKind::Agent)
        } else {
            None
        }
    }
}

/// A problem with one field of a proposed save. The editor can put it on
/// the row and the CLI can name the flag that repairs it (R-A2R2Q).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateSaveIssue {
    ModelNotOffered,
    BlankModel,
    ModelWhitespace,
    /// Name an owner only when the catalog identifies exactly one.
    OtherAgentsModel(Option<LaunchHarness>),
    InvalidCustomModel(&'static str),
    EffortNotOffered,
    UnsupportedEffort,
    InvalidCustomEffort(&'static str),
    PermissionsNotOffered,
    UnsupportedPermissions,
    PromptNotOffered,
    EmptyFolder,
    NamedHome,
    RelativeFolder,
}

/// A current listing elsewhere is evidence against a model only when the
/// chosen agent has no listing at all. Compare in its catalog's spelling,
/// including borrowed rows and bare OpenCode names (R-XB084).
fn other_agents_model(
    harness: LaunchHarness,
    model: &str,
    catalog: &[LaunchCatalogModel],
) -> Option<TemplateSaveIssue> {
    let spelled = harness.catalog_model_id(model);
    let mut known = catalog
        .iter()
        .filter(|entry| !entry.harness.is_retired() && entry.id == spelled);
    if known.clone().any(|entry| entry.offered_by(harness)) {
        return None;
    }
    let first = known.clone().find(|entry| entry.latest)?.harness;
    Some(TemplateSaveIssue::OtherAgentsModel(
        known.all(|entry| entry.harness == first).then_some(first),
    ))
}

/// A folder spelling we can refuse before contacting the host. A named
/// home (`~user`) needs different advice from an ordinary relative path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderPathIssue {
    Empty,
    NamedHome,
    Relative,
}

/// Check the literal path, including any spaces at either end (R-JH3ZF).
/// Only the target supervisor can expand `~` (R-A9P49) or say whether
/// the resulting folder exists.
pub fn check_folder_path(folder: &str) -> Result<(), FolderPathIssue> {
    if folder.is_empty() {
        Err(FolderPathIssue::Empty)
    } else if folder == "~" || folder.starts_with("~/") || folder.starts_with('/') {
        Ok(())
    } else if folder.starts_with('~') {
        Err(FolderPathIssue::NamedHome)
    } else {
        Err(FolderPathIssue::Relative)
    }
}

/// Template saves and resolved agent launches use the same field issues.
/// Keep the check off stored templates so callers can override or repair
/// an older template's folder (R-A2R2Q).
pub fn check_folder_spelling(folder: &str) -> Option<TemplateSaveIssue> {
    check_folder_path(folder).err().map(|issue| match issue {
        FolderPathIssue::Empty => TemplateSaveIssue::EmptyFolder,
        FolderPathIssue::NamedHome => TemplateSaveIssue::NamedHome,
        FolderPathIssue::Relative => TemplateSaveIssue::RelativeFolder,
    })
}

/// Judge the resulting template, including choices an edit left alone.
/// Report at most one issue per field. A missing catalog defers only the
/// checks that need it. Callers still have to trim the model before writing.
///
/// Keep this separate from the checks used to restore older templates
/// (R-A2R2Q). A retired agent has its own refusal before these checks.
pub fn check_template_save_values(
    fields: &TemplateFields,
    catalog: Option<&[LaunchCatalogModel]>,
) -> Vec<TemplateSaveIssue> {
    use TemplateSaveIssue::*;
    let mut issues = Vec::new();
    let agent = fields.agent.filter(|agent| {
        !agent.is_retired()
            && fields.kind.or_else(|| fields.implied_kind()) == Some(LauncherKind::Agent)
    });
    let catalog = catalog.filter(|rows| !rows.is_empty());
    let model = fields
        .model
        .as_ref()
        .and_then(Option::as_deref)
        .map(str::trim);
    if fields.model.is_some() && agent.is_some_and(|a| !a.offers_model()) {
        issues.push(ModelNotOffered);
    } else if let Some(id) = model {
        if id.is_empty() {
            issues.push(BlankModel);
        } else if id.contains(char::is_whitespace) {
            issues.push(ModelWhitespace);
        } else if fields.declares_custom_agent() {
            if let Err(reason) = crate::custom_agents::validate_model_or_effort(id) {
                issues.push(InvalidCustomModel(reason));
            }
        } else if let (Some(agent), Some(rows)) = (agent, catalog) {
            issues.extend(other_agents_model(agent, id, rows));
        }
    }

    // A partial template can supply a custom effort before it knows which
    // agent will use it. Only a built-in choice closes the vocabulary.
    if fields.effort.is_some() && agent.is_some_and(|a| !a.offers_effort()) {
        issues.push(EffortNotOffered);
    } else if let Some(Some(value)) = &fields.effort {
        if fields.agent.is_none() || fields.declares_custom_agent() {
            if let Err(reason) = crate::custom_agents::validate_model_or_effort(value.as_cli_arg())
            {
                issues.push(InvalidCustomEffort(reason));
            }
        } else if let Some(agent) = agent
            && !value.known().is_some_and(|effort| {
                catalog.is_none_or(|rows| compatible_efforts(agent, model, rows).contains(&effort))
            })
        {
            issues.push(UnsupportedEffort);
        }
    }
    if let Some(agent) = agent {
        if let Some(choice) = fields.permissions {
            if agent.is_shell() || agent.offers_only_yolo() {
                issues.push(PermissionsNotOffered);
            } else if choice.is_some_and(|mode| !agent.offers_permission(mode)) {
                issues.push(UnsupportedPermissions);
            }
        }
        if fields.prompt.is_some() && !agent.supports_initial_prompt(false) {
            issues.push(PromptNotOffered);
        }
    }

    if let Some(TemplateDestination::Folder(folder)) = &fields.destination {
        issues.extend(check_folder_spelling(folder));
    }
    issues
}

/// The longest template name the helm stores, in bytes.
pub const TEMPLATE_NAME_CAP: usize = 128;

/// The most a template's fields may hold, as JSON, matching the 64 KiB a
/// create's fields are held to (R-34SJ0): a template is applied
/// into exactly those fields.
pub const TEMPLATE_FIELDS_CAP: usize = 64 * 1024;

/// Why [`check_initial_prompt`] refuses a prompt of more than [`TEMPLATE_FIELDS_CAP`] bytes. Shared because a reader of
/// a prompt file has to refuse one before it can decode it: the read stops at the cap, perhaps inside a character.
pub const INITIAL_PROMPT_TOO_LONG: &str =
    "an initial prompt must fit within the 64 KiB launch budget";

/// Validate literal first-message text without treating it as shell syntax.
/// Newlines and tabs are useful in a message; other controls can manipulate
/// terminal output and are refused. The complete launch has the same byte
/// budget, checked again with the other create fields at admission.
pub fn check_initial_prompt(prompt: &str) -> Result<(), String> {
    if prompt.len() > TEMPLATE_FIELDS_CAP {
        return Err(INITIAL_PROMPT_TOO_LONG.into());
    }
    if prompt
        .chars()
        .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\t'))
    {
        return Err(
            "an initial prompt cannot contain control characters other than newline and tab".into(),
        );
    }
    Ok(())
}

/// Require actual message text before submitting to a running agent.
/// Initial prompts retain their existing empty-text rule. A running-agent
/// prompt also sends a submit key, so blank text could submit the user's
/// existing composer draft. Trimming only decides admission; accepted text
/// keeps its original bytes, including surrounding whitespace.
pub fn check_agent_prompt(prompt: &str) -> Result<(), String> {
    check_initial_prompt(prompt)?;
    if prompt.trim().is_empty() {
        return Err("a prompt for a running agent must contain non-whitespace text".into());
    }
    Ok(())
}

/// A named, partial set of launcher edits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaunchTemplate {
    pub name: String,
    pub fields: TemplateFields,
}

/// The editor's whole draft for `POST /api/template-rename` (R-HQ281).
/// Both names travel in the body so even an old name containing a path
/// separator can pass through the UI channel (R-B39R9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenameTemplateRequest {
    pub from: String,
    pub to: String,
    pub fields: TemplateFields,
}

/// Keep new template names usable as one word in a quick-launch sequence and
/// as one path segment of the template routes, where the UI channel refuses
/// an encoded `/` or `\` (R-B39R9). Call this only when creating or renaming:
/// historical names holding any of these must still save unchanged, apply and
/// survive delete undo (R-G1759). Shape validation deliberately remains
/// separate so those operations retain their old contract.
pub fn check_new_template_name(name: &str) -> Result<(), String> {
    if name.chars().any(char::is_whitespace) {
        return Err("a new template name cannot contain whitespace".into());
    }
    if name.contains(['/', '\\']) {
        return Err("a new template name cannot contain / or \\".into());
    }
    Ok(())
}

/// Check what every stored template must satisfy, whichever stable release saved it.
///
/// A configuration bundle's templates are held to this, while a live save also runs the rest of
/// [`check_template_shape`]. A rule belongs here only if every stable release whose templates
/// could hold the field already enforced it: a stored template that this refuses makes a
/// configuration impossible to export or import. The rules added later stay save-only, so what
/// they grandfather keeps loading: retired agent types (R-WQSFF, R-SN1KA), an agent type no
/// command may declare and misplaced command placeholders (R-MDN9D), text with control or
/// invisible formatting characters (R-GAE06), an explicit YOLO No for a custom agent (R-ZKT83)
/// and the custom agent model grammar (R-HBESS, R-JGKYE). The wrapper size limits are the
/// deliberate exception: a prefix over them has to be shortened before the configuration moves.
pub fn check_stored_template_fields(fields: &TemplateFields) -> Result<(), String> {
    if (fields.host.is_some() && fields.launch_target().is_some())
        || (fields.recipe.is_some() && fields.target.is_some())
    {
        return Err(
            "choose one launch placement: an installed host or one recipe and place".into(),
        );
    }
    if fields.name_kind.is_some() && fields.name.is_none() {
        return Err("a session name kind needs a session name".into());
    }
    if let Some(prompt) = &fields.prompt {
        check_initial_prompt(prompt)?;
    }
    if let Some(Some(id)) = &fields.custom_agent {
        // Shape only: the template names the custom type separately, so the ID cannot be read as a built-in,
        // and a template saved before a release reserved its ID must still load (`custom_agents::validate_id`).
        crate::custom_agents::validate_id_shape(id).map_err(str::to_owned)?;
        if fields
            .agent
            .is_some_and(|agent| !agent.uses_custom_catalog())
        {
            return Err("a custom agent ID needs the custom agent type".into());
        }
    }
    if let Some(Some(LaunchEffortValue::Custom(effort))) = &fields.effort {
        // A modifier with no agent can acquire its harness from an earlier template. An
        // explicit built-in agent still uses the closed effort vocabulary when saved.
        if let Some(agent) = fields.agent
            && !agent.uses_custom_catalog()
        {
            let label = harness_word(agent);
            if !agent.offers_effort() {
                return Err(format!("{label} does not accept --effort"));
            }
            return Err(format!(
                "unknown built-in effort {effort:?}. The choices are {}",
                effort_words(&LaunchEffort::ALL)
            ));
        }
        crate::custom_agents::validate_model_or_effort(effort).map_err(str::to_owned)?;
    }
    crate::check_permission_flags(
        fields.permissions.flatten(),
        fields.permission_flags.as_deref(),
    )?;
    if let Some(Some(prefix)) = &fields.wrapper_prefix {
        crate::check_wrapper_prefix(Some(prefix))?;
    }
    if let Some(Some(container)) = &fields.container {
        container.validate()?;
    }
    let bytes = serde_json::to_string(fields).map_or(usize::MAX, |json| json.len());
    if bytes > TEMPLATE_FIELDS_CAP {
        return Err(format!(
            "a template's fields are {bytes} bytes, exceeding the {TEMPLATE_FIELDS_CAP}-byte limit"
        ));
    }
    Ok(())
}

/// Check a template before saving it. A stored template may still name a retired
/// agent type so the user can see and correct the field.
/// A command template (an explicit Command switch or any command field) cannot
/// declare an agent type that no command launch may declare, a shell or a
/// directly integrated agent ([`command_agent_refusal`]): application would
/// refuse it on every use, so saving it would only store a broken template.
/// What any stored template must satisfy too is in [`check_stored_template_fields`].
/// Session names and commands cannot contain controls or invisible formatting
/// characters (R-MHSFN). Every save path shares
/// this check; applying an already stored template does not run it, so legacy
/// values remain usable until the user edits the template (R-GAE06).
/// Initial prompts have their own multiline contract: newline and tab remain
/// literal message data, while other controls are refused.
/// `.` and `..` are refused as names because they navigate instead of naming a
/// template when used as a URL segment, even percent-encoded. A name holding
/// `/` or `\` passes: only a new name is refused for that
/// ([`check_new_template_name`]), so a stored one can still be saved (R-Y9CTY).
/// A command placeholder's placement can be checked without knowing the rest
/// of the launch. Requirements that depend on the assembled launch, such as
/// which placeholders the command may use, are checked when it is launched.
pub fn check_template_shape(template: &LaunchTemplate) -> Result<(), String> {
    if let Some(agent) = template.fields.agent {
        agent
            .require_offered()
            .map_err(|reason| format!("agent type {reason}"))?;
        // A command template's agent type is the one its command declares, and
        // application refuses a type no command may declare. Saving that shape
        // would only store a template that every use refuses (R-MDN9D). Any
        // command field counts, not only an explicit Command switch, matching
        // what `sets_command_fields` treats as the command side.
        if (template.fields.kind == Some(LauncherKind::Command)
            || template.fields.sets_command_fields())
            && let Some(reason) = command_agent_refusal(agent)
        {
            return Err(format!("agent type: {reason}"));
        }
    }
    check_stored_template_fields(&template.fields)?;
    if template.fields.declares_custom_agent() && template.fields.yolo == Some(false) {
        return Err(CUSTOM_COMMAND_YOLO_REQUIRED.into());
    }
    // A registration ID can apply only to the custom harness, even if an earlier template chose it.
    // Without either choice, the model can still belong to a built-in harness.
    if let Some(Some(model)) = &template.fields.model
        && template.fields.declares_custom_agent()
    {
        crate::custom_agents::validate_model_or_effort(model).map_err(str::to_owned)?;
    }
    let name = &template.name;
    if name.is_empty() {
        return Err("a template needs a name".to_string());
    }
    // Template names travel as the last URL segment, except stored ones holding
    // a separator, which travel in the query (R-HQ281). As a segment, `.` and
    // `..` navigate even when percent-encoded, so neither can identify one.
    if name == "." || name == ".." {
        return Err("a template name cannot be . or ..".to_string());
    }
    if name.len() > TEMPLATE_NAME_CAP {
        return Err(format!(
            "a template name is at most {TEMPLATE_NAME_CAP} bytes"
        ));
    }
    if name.trim() != name {
        return Err("a template name cannot start or end with spaces".to_string());
    }
    if name.chars().any(char::is_control) {
        return Err("a template name cannot contain control characters".to_string());
    }
    let command = template.fields.command.as_deref();
    let resume = template
        .fields
        .resume_command
        .as_ref()
        .and_then(|value| value.as_deref());
    for (field, text) in [
        ("session name", template.fields.name.as_deref()),
        ("launch command", command),
        ("resume command", resume),
    ] {
        if text.is_some_and(|text| text.chars().any(crate::text::is_presentation_unsafe)) {
            return Err(format!(
                "a template's {field} cannot contain control or invisible formatting characters"
            ));
        }
    }
    // The commands are bounded by the stored check above. A partial template can leave the agent or
    // opt-in to Resume to another template or the launcher's draft.
    for (field, command) in [("launch command", command), ("resume command", resume)] {
        if let Some(command) = command {
            crate::command_shell::validate_command_placeholders(field, command)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod custom_effort_tests {
    use super::*;

    /// A saved built-in template keeps its closed effort vocabulary. A modifier may defer its harness
    /// until application, and a custom template carries the literal value to its wrapper.
    #[farhelm_testtrace::test]
    fn free_text_effort_needs_a_compatible_agent() {
        for (agent, effort, accepted) in [
            (Some(LaunchHarness::Codex), "high", true),
            (Some(LaunchHarness::Codex), "long_run", false),
            (Some(LaunchHarness::Custom), "long_run", true),
            (None, "long_run", true),
            (None, "two words", false),
        ] {
            let value = serde_json::json!({"agent": agent, "effort": effort});
            let fields: TemplateFields = serde_json::from_value(value).unwrap();
            assert_eq!(serde_json::to_value(&fields).unwrap()["effort"], effort);
            let template = LaunchTemplate {
                name: "effort".into(),
                fields,
            };
            assert_eq!(
                check_template_shape(&template).is_ok(),
                accepted,
                "{agent:?} {effort}"
            );
        }
    }
}

/// Everything the launcher holds, as templates read and edit it.
///
/// The agent type is the one field the two launch kinds share (R-QH23V,
/// R-A5AER): `harness` is the agent launch's, `command_agent` the command
/// launch's declared type, and a template's `agent` field sets whichever the
/// active kind uses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LauncherState {
    /// The draft's one-time prompt. Templates can fill it, and another launch type can leave it dormant.
    pub prompt: Option<String>,
    pub kind: Option<LauncherKind>,
    pub harness: Option<LaunchHarness>,
    /// Catalog ID for the structured agent draft. The Command draft stores its own declaration.
    pub custom_agent: Option<String>,
    pub model: Option<String>,
    /// Which agent type `model` was entered for when it is a custom id (the
    /// launcher's own record of the same fact), so a later change of agent
    /// type clears it exactly as it does by hand
    /// ([`reconcile_harness_selection`]).
    pub model_owner: Option<LaunchHarness>,
    pub effort: Option<LaunchEffortValue>,
    pub permissions: Option<LaunchPermission>,
    /// Words stay paired with Custom through template application. Replacing
    /// the permission or changing agents must clear this source-agent intent.
    pub permission_flags: Option<Vec<String>>,
    /// The current agent launch's optional command prefix. Templates edit
    /// this value without changing the command launch's separate draft.
    pub wrapper_prefix: Option<Vec<String>>,
    /// The active agent draft's isolation choice, independent of the command draft.
    pub container: Option<crate::ContainerConfig>,
    /// Compatibility state for callers carrying old stored selections. New
    /// GUI/CLI drafts leave this unset, and templates cannot modify it.
    pub workspace_trust: Option<bool>,
    pub command: String,
    /// The explicit answer carried by edits. A custom declaration has its own effective answer for launch.
    pub yolo: Option<bool>,
    pub command_agent: Option<LaunchHarness>,
    /// A Command draft can declare a catalog agent or use the unregistered custom integration.
    pub command_custom_agent: Option<String>,
    pub resume_command: Option<String>,
    pub host: Option<String>,
    /// Placement selects either an installed host or a fresh recipe sandbox.
    /// Applying either choice clears the other; an absent choice preserves it.
    pub recipe: Option<String>,
    pub target: Option<crate::LaunchTarget>,
    pub destination: Option<TemplateDestination>,
    pub name: Option<String>,
    /// The source template's name policy, retained beside its unnumbered base.
    /// A manually entered name has no template policy; callers choose its exact
    /// launch behavior and the save-as-template default independently.
    pub name_kind: Option<TemplateNameKind>,
}

/// A custom command has the fixed YOLO classification while the declaration is active.
/// Keep the caller's explicit answer for any later built-in or undeclared command.
pub fn effective_command_yolo(agent: Option<LaunchHarness>, answer: Option<bool>) -> Option<bool> {
    if agent.is_some_and(LaunchHarness::uses_custom_catalog) {
        Some(true)
    } else {
        answer
    }
}

/// Shared clause for refusing an explicit No on a custom command. The
/// template fold capitalizes it when presenting it as a sentence.
pub const CUSTOM_COMMAND_YOLO_REQUIRED: &str = "custom agents always run in YOLO mode";

/// Why `agent` cannot be the agent type a command launch declares, or `None`
/// when it can. Shells are session types of their own (R-8TXJ4), and a directly
/// integrated agent such as Antigravity (Farhelm) runs only as an agent launch
/// (R-YHNGN). The returned words point to the Agent tab in both cases.
///
/// One check for every place that judges a command template's agent: the
/// store's shape check ([`check_template_shape`]), application
/// ([`apply_template`]) and the desktop template editor's field refusal. They
/// used to disagree, which let a template that application always refuses be
/// saved. Application keeps just the agent so each caller can give a
/// remedy that works where the template was applied. The caller
/// decides whether the template is a command template in the first place.
pub fn command_agent_refusal(agent: LaunchHarness) -> Option<String> {
    if agent.is_shell() {
        Some("Bash and Zsh are shell session types. Choose one on the Agent tab.".into())
    } else if !agent.declarable_by_command() {
        Some(format!(
            "{} runs only as an agent launch. Choose it on the Agent tab.",
            agent.display_name()
        ))
    } else {
        None
    }
}

/// What a template is applied against besides the launcher itself.
#[derive(Debug, Clone, Copy)]
pub struct TemplateContext<'a> {
    /// The release catalog, for which models and efforts an agent type
    /// offers. An empty catalog (not read yet) checks only what the agent
    /// type itself declares.
    pub catalog: &'a [LaunchCatalogModel],
    /// The install identities of the hosts the launcher can target.
    pub known_hosts: &'a [String],
    /// Saved recipe names supplied by the GUI and non-spawn agent creates.
    /// An ordinary create can still apply a recipe template earlier in its stack.
    pub known_recipes: &'a [String],
    /// Every place that exists ([`crate::Place::all`]), ready or not: a
    /// template names a place, and what a launch still needs there is the
    /// launch's own refusal. An account place is a place like any other, so
    /// one left out is refused. Every caller but `farhelm spawn`, which keeps
    /// its own host, owes the whole list (R-Q9RWS): even a create that ends on
    /// an installed host can apply a recipe template earlier in its stack.
    pub known_places: &'a [crate::Place],
    /// Refuse any remaining host assignment when the caller holds it fixed.
    /// UI dialogs remove equal held assignments before calling this function;
    /// callers such as `farhelm spawn` retain the strict presence-based rule.
    pub host_fixed: bool,
}

/// The first field that prevented the whole template from applying (R-94924).
/// Keep the field key stable. The helm uses it to identify the flag or
/// placement at fault. Display is for the command line. The app supplies its
/// own labels and keeps user text separate from its explanations (R-AZKKN).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateRefusal {
    pub template: String,
    pub field: &'static str,
    pub reason: TemplateRefusalReason,
}

impl TemplateRefusal {
    /// A caller checking held fields ahead of the fold can report the
    /// same refusal as the fold would for a fixed host.
    pub fn held_host(template: &LaunchTemplate) -> Self {
        Self {
            template: template.name.clone(),
            field: "host",
            reason: TemplateRefusalReason::Text("This session's host cannot change.".into()),
        }
    }
}

/// Keep the inputs to the explanation wherever the app and CLI need
/// different labels or remedies. Neither should have to parse the other's
/// wording or repeat a catalog lookup to find out why the fold stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateRefusalReason {
    /// A complete, shared sentence containing no user-supplied text.
    Text(String),
    AgentFieldOnCommand,
    CommandFieldOnAgent,
    CommandAgent(LaunchHarness),
    Model {
        harness: LaunchHarness,
        /// None when the agent takes no model at all.
        value: Option<String>,
    },
    Effort {
        harness: LaunchHarness,
        value: String,
        /// None when the agent takes no effort. An empty list can mean the
        /// catalog couldn't be read or that the model offers no choices.
        choices: Option<Vec<LaunchEffort>>,
    },
    Permission {
        harness: LaunchHarness,
        permission: LaunchPermission,
    },
    UnknownHost,
    MissingRecipe(String),
    MissingPlace(crate::Place),
}

impl std::fmt::Display for TemplateRefusalReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Text(sentence) => f.write_str(sentence),
            Self::AgentFieldOnCommand => f.write_str("This field requires an agent launch."),
            Self::CommandFieldOnAgent => f.write_str("This field requires a command launch."),
            Self::CommandAgent(agent) => {
                write!(
                    f,
                    "A command launch cannot declare {}.",
                    harness_word(*agent)
                )
            }
            Self::Model { harness, value } => {
                let agent = harness_word(*harness);
                match value {
                    Some(model) => write!(f, "The {agent} session type does not offer {model:?}."),
                    None => write!(f, "The {agent} session type does not take a model."),
                }
            }
            Self::Effort {
                harness,
                value,
                choices,
            } => {
                let agent = harness_word(*harness);
                match choices.as_deref() {
                    None => write!(
                        f,
                        "The {agent} session type does not take an effort setting."
                    ),
                    Some([]) => {
                        write!(
                            f,
                            "The {agent} session type does not accept {value:?} here."
                        )
                    }
                    Some(choices) => write!(
                        f,
                        "The {agent} session type does not offer {value:?} for this model. The choices are {}.",
                        effort_words(choices)
                    ),
                }
            }
            Self::Permission {
                harness,
                permission,
            } => write!(
                f,
                "The {} session type does not offer the {} permission mode.",
                harness_word(*harness),
                permission.wire_word()
            ),
            Self::UnknownHost => f.write_str(
                "This template points to a host that is unavailable here. \
                 It may have been removed or reinstalled.",
            ),
            Self::MissingRecipe(name) => write!(f, "Recipe {name:?} is unavailable."),
            Self::MissingPlace(_) => {
                f.write_str("The selected Tensorlake account or container host is unavailable.")
            }
        }
    }
}

/// Both the field label and its explanation start with a capital here.
/// Keep the stable field keys and shared checks' lowercase clauses intact.
fn capitalize(mut text: String) -> String {
    if let Some(first) = text.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    text
}

impl std::fmt::Display for TemplateRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let field = capitalize(self.field.to_owned());
        write!(
            f,
            "Template {:?} was not applied. {field}: {}",
            self.template, self.reason
        )
    }
}

/// An agent type's protocol word (`claude`, `open_code`). Session labels
/// and template refusals use the same spelling as templates and `--agent`.
pub fn harness_word(harness: LaunchHarness) -> String {
    match serde_json::to_value(harness) {
        Ok(serde_json::Value::String(word)) => word,
        _ => format!("{harness:?}"),
    }
}

/// Apply one template to the launcher, all or nothing, in R-DSP39's fixed
/// order. The returned YOLO answer accounts for both command lines, even
/// when the template only touched one (R-4WMR6).
///
/// Choosing an agent type on the agent launch kind reconciles the choices
/// made for another type exactly as picking it by hand does
/// ([`reconcile_harness_selection`]). Agent-launch fields and
/// command-launch fields apply to the launch kind active once the template's
/// own kind, if any, is set; one that does not apply is refused, as is a
/// model, effort or permission choice the agent type does not offer,
/// a host the dialog holds fixed, and a host no known install has. The
/// result is a launcher state, not a launch: a field the launch needs and no
/// template set is still the user's (or the CLI flags') to fill. Historical
/// workspace-trust values decode but have no effect: trust comes from Settings.
/// A session name carries its template kind into the result; resolving a base
/// against occupied checkout folders belongs to the caller's preview path.
pub fn apply_template(
    state: &LauncherState,
    template: &LaunchTemplate,
    context: &TemplateContext<'_>,
) -> Result<LauncherState, TemplateRefusal> {
    use TemplateRefusalReason as Reason;
    let fields = &template.fields;
    let refuse = |field: &'static str, reason| TemplateRefusal {
        template: template.name.clone(),
        field,
        reason,
    };
    // The lower-level checks used here return unpunctuated clauses.
    let clause = |field, reason| refuse(field, Reason::Text(format!("{}.", capitalize(reason))));
    if fields.container.as_ref().is_some_and(Option::is_some) {
        return Err(refuse(
            "container",
            Reason::Text(crate::RETIRED_CONTAINER_REASON.into()),
        ));
    }
    let mut next = state.clone();
    if fields.name_kind.is_some() && fields.name.is_none() {
        return Err(refuse(
            "session name kind",
            Reason::Text("Set a session name first.".into()),
        ));
    }
    crate::check_permission_flags(
        fields.permissions.flatten(),
        fields.permission_flags.as_deref(),
    )
    .map_err(|reason| clause("permission flags", reason))?;
    if let Some(Some(prefix)) = &fields.wrapper_prefix {
        // The check's refusals name the field themselves, and so does the
        // template's; say it once.
        crate::check_wrapper_prefix(Some(prefix)).map_err(|reason| {
            let reason = reason.strip_prefix("wrapper prefix ").unwrap_or(&reason);
            clause("wrapper prefix", format!("It {reason}"))
        })?;
    }

    // 1. The launch kind.
    if let Some(kind) = fields.kind {
        next.kind = Some(kind);
    }
    let kind = next.kind.unwrap_or(LauncherKind::Agent);

    // 2. The agent type, which each kind keeps in its own field.
    if let Some(agent) = fields.agent {
        agent
            .require_offered()
            .map_err(|reason| refuse("agent type", Reason::Text(reason)))?;
        match kind {
            LauncherKind::Agent => {
                let selection = LaunchSelection {
                    guarded_reviewer: None,
                    permission_flags: next.permission_flags.clone(),
                    wrapper_prefix: next.wrapper_prefix.clone(),
                    container: next.container.clone(),
                    harness: next.harness.unwrap_or(agent),
                    custom_agent: next.custom_agent.clone(),
                    model: next.model.clone(),
                    effort: next.effort.clone(),
                    permissions: next.permissions,
                    workspace_trust: next.workspace_trust,
                };
                let (selection, owner) = reconcile_harness_selection(
                    selection,
                    next.model_owner,
                    agent,
                    context.catalog,
                );
                next.model_owner = owner;
                next.harness = Some(selection.harness);
                next.custom_agent = selection.custom_agent;
                next.model = selection.model;
                next.effort = selection.effort;
                next.permissions = selection.permissions;
                next.permission_flags = selection.permission_flags;
                next.wrapper_prefix = selection.wrapper_prefix;
                next.container = selection.container;
                next.workspace_trust = selection.workspace_trust;
            }
            // The same refusal `CommandLaunch::validate` makes at create,
            // made here so a template cannot leave the Command tab declaring
            // an agent type no command launch may declare. The save check
            // refuses a command template of that shape, but a template with no
            // switch and no command field, or one saved before that check,
            // still reaches here when the launcher is on the Command tab.
            LauncherKind::Command => {
                if command_agent_refusal(agent).is_some() {
                    return Err(refuse("agent type", Reason::CommandAgent(agent)));
                }
                next.command_agent = Some(agent);
                if !agent.uses_custom_catalog() {
                    next.command_custom_agent = None;
                }
            }
        }
    }
    if let Some(id) = &fields.custom_agent {
        let (harness, selected_id) = match kind {
            LauncherKind::Agent => (next.harness, &mut next.custom_agent),
            LauncherKind::Command => (next.command_agent, &mut next.command_custom_agent),
        };
        if let Some(id) = id {
            if !harness.is_some_and(LaunchHarness::uses_custom_catalog) {
                return Err(refuse(
                    "custom agent",
                    Reason::Text("Select the custom agent type first.".into()),
                ));
            }
            // Shape only, as in `check_template_shape`: the harness is already the custom type.
            crate::custom_agents::validate_id_shape(id)
                .map_err(|reason| clause("custom agent", reason.into()))?;
        }
        // Each registration defines its own model and effort strings, even though they share one harness.
        if kind == LauncherKind::Agent && *selected_id != *id {
            next.model = None;
            next.model_owner = None;
            next.effort = None;
        }
        *selected_id = id.clone();
    }

    // A prompt-only template needs no selected harness yet. The final create
    // still validates the chosen harness, while command tabs refuse the field.
    if let Some(prompt) = &fields.prompt {
        check_initial_prompt(prompt).map_err(|reason| clause("initial prompt", reason))?;
        if kind == LauncherKind::Command {
            return Err(refuse("initial prompt", Reason::AgentFieldOnCommand));
        }
        // A retired agent still "supports" a prompt as a harness, but the
        // launcher shows a retired selection as a read-only summary (R-P2C21)
        // with no Initial prompt box (R-EJHF8). A prompt installed here would
        // stay invisible, escaped warning included (R-C4JRZ), and Enter on a
        // replacement agent chooses it and launches in one key press
        // (R-YPHS5), so the prompt would reach the new agent unseen.
        // Judging the selection after the agent fields above lets a
        // template that switches to an offered agent still set a prompt.
        if let Some(reason) = next.harness.and_then(LaunchHarness::unoffered_reason) {
            return Err(refuse(
                "initial prompt",
                Reason::Text(format!("{reason}. Choose another agent type first.")),
            ));
        }
        if next
            .harness
            .is_some_and(|harness| !harness.supports_initial_prompt(false))
        {
            return Err(refuse(
                "initial prompt",
                Reason::Text("This session type does not accept an initial prompt.".into()),
            ));
        }
        next.prompt = Some(prompt.clone());
    }

    // 3. The agent launch's choices.
    let agent_fields: [(&'static str, bool); 6] = [
        ("model", fields.model.is_some()),
        ("effort", fields.effort.is_some()),
        ("permissions", fields.permissions.is_some()),
        ("permission flags", fields.permission_flags.is_some()),
        ("wrapper prefix", fields.wrapper_prefix.is_some()),
        ("container", fields.container.is_some()),
    ];
    if let Some((field, _)) = agent_fields.iter().find(|(_, set)| *set) {
        if kind == LauncherKind::Command {
            return Err(refuse(field, Reason::AgentFieldOnCommand));
        }
        // With no agent type chosen, match the catalog spelling exactly, as
        // typing the model by hand does (R-98DHP: "a bare `gpt-6-luna` picks
        // Codex"). OpenCode's bare-name shorthand applies only after choosing
        // OpenCode; counting it here would make that Codex model ambiguous.
        if next.harness.is_none()
            && let Some(Some(model)) = &fields.model
        {
            let owners: Vec<LaunchHarness> = context
                .catalog
                .iter()
                .filter(|entry| !entry.harness.is_retired() && entry.id == model.as_str())
                .map(|entry| entry.harness)
                .collect();
            next.harness = match owners.as_slice() {
                [owner] => Some(*owner),
                _ => None,
            };
        }
        let Some(harness) = next.harness else {
            return Err(refuse(
                field,
                Reason::Text("This setting requires an agent type.".into()),
            ));
        };
        if let Some(model) = &fields.model {
            match model {
                Some(model) => {
                    if !harness.offers_model() {
                        return Err(refuse(
                            "model",
                            Reason::Model {
                                harness,
                                value: None,
                            },
                        ));
                    }
                    if harness.uses_custom_catalog() {
                        crate::custom_agents::validate_model_or_effort(model)
                            .map_err(|reason| clause("model", reason.into()))?;
                    } else if other_agents_model(harness, model, context.catalog).is_some() {
                        return Err(refuse(
                            "model",
                            Reason::Model {
                                harness,
                                value: Some(model.clone()),
                            },
                        ));
                    }
                    // The same reconciliation choosing the model by hand
                    // runs: an effort the new model does not offer goes.
                    let (selection, owner) = reconcile_harness_selection(
                        LaunchSelection {
                            guarded_reviewer: None,
                            permission_flags: next.permission_flags.clone(),
                            wrapper_prefix: next.wrapper_prefix.clone(),
                            container: next.container.clone(),
                            harness,
                            custom_agent: next.custom_agent.clone(),
                            model: Some(model.clone()),
                            effort: next.effort.clone(),
                            permissions: next.permissions,
                            workspace_trust: next.workspace_trust,
                        },
                        Some(harness),
                        harness,
                        context.catalog,
                    );
                    next.model = selection.model;
                    next.model_owner = owner;
                    next.effort = selection.effort;
                    next.permissions = selection.permissions;
                    next.workspace_trust = selection.workspace_trust;
                }
                None => {
                    next.model = None;
                    next.model_owner = None;
                }
            }
        }
        if let Some(effort) = &fields.effort {
            if let Some(effort) = effort {
                if harness.uses_custom_catalog() {
                    crate::custom_agents::validate_model_or_effort(effort.as_cli_arg())
                        .map_err(|reason| clause("effort", reason.into()))?;
                } else {
                    let unsupported = |choices| {
                        refuse(
                            "effort",
                            Reason::Effort {
                                harness,
                                value: effort.as_cli_arg().to_owned(),
                                choices,
                            },
                        )
                    };
                    if !harness.offers_effort() {
                        return Err(unsupported(None));
                    }
                    let choices =
                        compatible_efforts(harness, next.model.as_deref(), context.catalog);
                    // A caller without a catalog can still use a known effort on a harness
                    // that accepts efforts. A loaded catalog narrows that choice to the model.
                    if effort.known().is_none_or(|known| {
                        !context.catalog.is_empty() && !choices.contains(&known)
                    }) {
                        return Err(unsupported(Some(choices)));
                    }
                }
            }
            next.effort = effort.clone();
        }
        if let Some(permissions) = fields.permissions {
            if let Some(permission) = permissions
                && !harness.offers_permission(permission)
            {
                return Err(refuse(
                    "permissions",
                    Reason::Permission {
                        harness,
                        permission,
                    },
                ));
            }
            next.permissions = permissions;
            next.permission_flags = fields.permission_flags.clone();
        }
        if let Some(prefix) = &fields.wrapper_prefix {
            next.wrapper_prefix = prefix.clone();
        }
        if let Some(container) = &fields.container {
            next.container = container.clone();
        }
    }

    // 4. The command launch's fields.
    let command_fields: [(&'static str, bool); 3] = [
        ("command", fields.command.is_some()),
        ("YOLO answer", fields.yolo.is_some()),
        ("resume command", fields.resume_command.is_some()),
    ];
    if let Some((field, _)) = command_fields.iter().find(|(_, set)| *set) {
        if kind == LauncherKind::Agent {
            return Err(refuse(field, Reason::CommandFieldOnAgent));
        }
        if let Some(command) = &fields.command {
            next.command = command.clone();
        }
        // Judge the old lines before replacements and explicit resets.
        // An answer belongs to the launch as a whole (R-GGHZ4).
        let nonblank = |line: &str| !line.trim().is_empty();
        let command_stays = (fields.command.is_none() && nonblank(&state.command))
            || (fields.resume_command.is_none()
                && state.resume_command.as_deref().is_some_and(nonblank));
        let adds_command = fields.command.as_deref().is_some_and(nonblank)
            || fields
                .resume_command
                .as_ref()
                .and_then(Option::as_deref)
                .is_some_and(nonblank);
        next.yolo = match fields.yolo {
            // This template cannot vouch for a line it left alone.
            Some(false) if command_stays => state.yolo,
            Some(answer) => Some(answer),
            // An old warning survives, but nobody vouched for the new line.
            None if adds_command && state.yolo == Some(false) => None,
            None => state.yolo,
        };
        if let Some(resume) = &fields.resume_command {
            next.resume_command = resume.clone();
        }
    }
    if kind == LauncherKind::Command
        && next
            .command_agent
            .is_some_and(LaunchHarness::uses_custom_catalog)
        && fields.yolo == Some(false)
    {
        return Err(clause("YOLO answer", CUSTOM_COMMAND_YOLO_REQUIRED.into()));
    }

    // 5. The destination and the session's name.
    if (fields.host.is_some() && (fields.recipe.is_some() || fields.target.is_some()))
        || (fields.recipe.is_some() && fields.target.is_some())
    {
        return Err(refuse(
            "host",
            Reason::Text("Choose only one host, sandbox, or container.".into()),
        ));
    }
    if let Some(host) = &fields.host {
        if context.host_fixed {
            return Err(TemplateRefusal::held_host(template));
        }
        if !context.known_hosts.contains(host) {
            return Err(refuse("host", Reason::UnknownHost));
        }
        next.host = Some(host.clone());
        next.recipe = None;
        next.target = None;
    }
    let target = fields.target.clone().or_else(|| {
        fields
            .recipe
            .as_ref()
            .map(|recipe| crate::LaunchTarget::Environment {
                recipe: recipe.clone(),
                place: crate::Place::TensorlakeAccount,
            })
    });
    if let Some(target) = target {
        let recipe = target.recipe();
        if context.host_fixed {
            return Err(TemplateRefusal::held_host(template));
        }
        if !context.known_recipes.iter().any(|name| name == recipe) {
            return Err(refuse("host", Reason::MissingRecipe(recipe.to_owned())));
        }
        if !context.known_places.contains(&target.place()) {
            return Err(refuse("host", Reason::MissingPlace(target.place())));
        }
        next.recipe = Some(recipe.to_string());
        next.target = Some(target);
        next.host = None;
        if !matches!(next.destination, Some(TemplateDestination::Github(_))) {
            next.destination = Some(TemplateDestination::Folder("~".into()));
        }
    }
    if let Some(destination) = &fields.destination {
        next.destination = Some(destination.clone());
    }
    if (next.recipe.is_some() || next.target.is_some())
        && let Some(TemplateDestination::Folder(path)) = &next.destination
        && path != "~"
        && !path.is_empty()
    {
        return Err(refuse(
            "folder",
            // "Literal" because a shell turns an unquoted `~` into a full path, which would be refused again.
            Reason::Text(
                "Use the literal '~' for the home folder in a new sandbox or container.".into(),
            ),
        ));
    }
    if let Some(name) = &fields.name {
        next.name = Some(name.clone());
        next.name_kind = Some(fields.name_kind.unwrap_or(TemplateNameKind::Base));
    }
    Ok(next)
}

/// Each template sees the previous one's result, including the combined
/// YOLO answer (R-GGHZ4). The first refusal leaves the original state intact.
pub fn apply_templates<'t>(
    state: &LauncherState,
    templates: impl IntoIterator<Item = &'t LaunchTemplate>,
    context: &TemplateContext<'_>,
) -> Result<LauncherState, TemplateRefusal> {
    let mut next = state.clone();
    for template in templates {
        next = apply_template(&next, template, context)?;
    }
    Ok(next)
}

#[cfg(test)]
mod tests {
    /// Recipe and installed-host choices are one placement field. Applying
    /// either clears the other, preserves repository intent, and never carries
    /// an old machine's folder into a new disposable sandbox.
    #[test]
    fn recipe_template_placement_is_exclusive_and_never_reuses_an_old_folder() {
        let context = TemplateContext {
            catalog: &[],
            known_hosts: &["ordinary-install".into()],
            known_recipes: &["dev".into()],
            known_places: &crate::Place::all(&[]),
            host_fixed: false,
        };
        let original = LauncherState {
            host: Some("ordinary-install".into()),
            destination: Some(TemplateDestination::Folder("/existing/work".into())),
            ..Default::default()
        };
        let recipe = template(
            "sandbox",
            TemplateFields {
                recipe: Some("dev".into()),
                ..Default::default()
            },
        );
        let fresh = apply_template(&original, &recipe, &context).unwrap();
        assert_eq!(fresh.host, None);
        assert_eq!(fresh.recipe.as_deref(), Some("dev"));
        assert_eq!(
            fresh.destination,
            Some(TemplateDestination::Folder("~".into()))
        );
        let ordinary = template(
            "ordinary",
            TemplateFields {
                host: Some("ordinary-install".into()),
                ..Default::default()
            },
        );
        let returned = apply_template(&fresh, &ordinary, &context).unwrap();
        assert_eq!(returned.host.as_deref(), Some("ordinary-install"));
        assert_eq!(returned.recipe, None);
        let repository = LauncherState {
            destination: Some(TemplateDestination::Github("example/project".into())),
            ..original.clone()
        };
        assert_eq!(
            apply_template(&repository, &recipe, &context)
                .unwrap()
                .destination,
            repository.destination
        );
        for bad in [
            TemplateFields {
                host: Some("ordinary-install".into()),
                ..recipe.fields.clone()
            },
            TemplateFields {
                recipe: Some("missing".into()),
                ..Default::default()
            },
            TemplateFields {
                destination: Some(TemplateDestination::Folder("/old".into())),
                ..recipe.fields.clone()
            },
        ] {
            assert!(apply_template(&original, &template("bad", bad), &context).is_err());
        }
        assert_eq!(original.host.as_deref(), Some("ordinary-install"));
        assert!(
            apply_template(
                &original,
                &recipe,
                &TemplateContext {
                    host_fixed: true,
                    ..context
                }
            )
            .is_err()
        );
    }

    /// A shortcut must have the choice required by its active tab. A command's
    /// declared agent cannot substitute for its missing command, and kindless
    /// stored templates retain New's Agent default rather than inferring a tab.
    #[test]
    fn quick_launch_requires_the_active_kinds_choice() {
        let agent = TemplateFields {
            agent: Some(LaunchHarness::Claude),
            ..Default::default()
        };
        let command = TemplateFields {
            kind: Some(LauncherKind::Command),
            command: Some("run-task".into()),
            ..Default::default()
        };
        assert!(!quick_launch_eligible(&TemplateFields::default()));
        assert!(!quick_launch_eligible(&TemplateFields {
            kind: Some(LauncherKind::Agent),
            ..Default::default()
        }));
        assert!(quick_launch_eligible(&agent));
        assert!(quick_launch_eligible(&command));
        assert!(!quick_launch_eligible(&TemplateFields {
            kind: Some(LauncherKind::Command),
            ..agent.clone()
        }));
        assert!(!quick_launch_eligible(&TemplateFields {
            agent: agent.agent,
            command: Some(" \t".into()),
            ..command.clone()
        }));
        assert!(!quick_launch_eligible(&TemplateFields {
            kind: None,
            ..command.clone()
        }));
        assert!(!quick_launch_eligible(&TemplateFields {
            kind: Some(LauncherKind::Agent),
            ..command
        }));
    }

    /// Composition judges the final active tab and retains dormant choices.
    /// Omissions keep earlier values, while an explicit blank command replaces
    /// a runnable one. Command-only agent declarations never fill Agent's draft.
    #[test]
    fn stacked_quick_launch_tracks_order_and_dormant_choices() {
        let agent = TemplateFields {
            agent: Some(LaunchHarness::Codex),
            ..Default::default()
        };
        let modifier = TemplateFields {
            model: Some(Some("custom".into())),
            ..Default::default()
        };
        let command_tab = TemplateFields {
            kind: Some(LauncherKind::Command),
            agent: Some(LaunchHarness::Claude),
            ..Default::default()
        };
        let command = TemplateFields {
            command: Some("run-task".into()),
            ..Default::default()
        };
        let blank_command = TemplateFields {
            command: Some(" \t".into()),
            ..Default::default()
        };
        let agent_tab = TemplateFields {
            kind: Some(LauncherKind::Agent),
            ..Default::default()
        };
        assert!(!stacked_quick_launch_eligible([]));
        assert!(!stacked_quick_launch_eligible([&modifier]));
        assert!(stacked_quick_launch_eligible([&agent, &modifier]));
        assert!(!stacked_quick_launch_eligible([&command_tab]));
        assert!(!stacked_quick_launch_eligible([&agent, &command_tab]));
        assert!(stacked_quick_launch_eligible([&command_tab, &command]));
        assert!(!stacked_quick_launch_eligible([
            &command_tab,
            &command,
            &blank_command,
        ]));
        assert!(!stacked_quick_launch_eligible([&command_tab, &agent_tab]));
        assert!(stacked_quick_launch_eligible([
            &agent,
            &command_tab,
            &agent_tab,
        ]));
        assert!(stacked_quick_launch_eligible([
            &command_tab,
            &command,
            &agent_tab,
            &command_tab,
        ]));

        // The Agent tab needs its own registration. Omission preserves it and an explicit null clears it.
        let custom = |custom_agent| TemplateFields {
            agent: Some(LaunchHarness::Custom),
            custom_agent,
            ..Default::default()
        };
        let bare = custom(None);
        let registered = custom(Some(Some("acme-code".into())));
        let cleared = custom(Some(None));
        assert!(!quick_launch_eligible(&bare));
        assert!(quick_launch_eligible(&registered));
        assert!(stacked_quick_launch_eligible([&registered, &bare]));
        assert!(!stacked_quick_launch_eligible([&registered, &cleared]));
        assert!(!stacked_quick_launch_eligible([&registered, &agent, &bare]));
        let command_registration = TemplateFields {
            kind: command_tab.kind,
            ..registered.clone()
        };
        assert!(!stacked_quick_launch_eligible([
            &bare,
            &command_registration,
            &agent_tab
        ]));
    }

    /// Existing named templates become bases without rewriting their JSON.
    /// Stacking must keep name and policy together: a template that leaves the
    /// name alone cannot turn a fixed name into a base or pin a base to Fixed.
    #[test]
    fn template_name_policy_defaults_and_stacks_with_the_name() {
        let old: TemplateFields = serde_json::from_str(r#"{"name":"review"}"#).unwrap();
        assert_eq!(old.name_kind, None);
        assert_eq!(
            serde_json::to_value(&old).unwrap(),
            serde_json::json!({"name":"review"})
        );
        let context = TemplateContext {
            catalog: &[],
            known_hosts: &[],
            known_recipes: &[],
            known_places: &[],
            host_fixed: false,
        };
        let base =
            apply_template(&LauncherState::default(), &template("old", old), &context).unwrap();
        assert_eq!(base.name.as_deref(), Some("review"));
        assert_eq!(base.name_kind, Some(TemplateNameKind::Base));
        let fixed = apply_template(
            &base,
            &template(
                "exact",
                TemplateFields {
                    name: Some("exact".into()),
                    name_kind: Some(TemplateNameKind::Fixed),
                    ..Default::default()
                },
            ),
            &context,
        )
        .unwrap();
        assert_eq!(fixed.name.as_deref(), Some("exact"));
        assert_eq!(fixed.name_kind, Some(TemplateNameKind::Fixed));
        assert_eq!(
            apply_template(
                &fixed,
                &template("nothing", TemplateFields::default()),
                &context
            )
            .unwrap(),
            fixed
        );
        let renamed = apply_template(
            &fixed,
            &template(
                "new-base",
                TemplateFields {
                    name: Some("another".into()),
                    ..Default::default()
                },
            ),
            &context,
        )
        .unwrap();
        assert_eq!(renamed.name.as_deref(), Some("another"));
        assert_eq!(renamed.name_kind, Some(TemplateNameKind::Base));
        for kind in [TemplateNameKind::Base, TemplateNameKind::Fixed] {
            let orphan = template(
                "orphan",
                TemplateFields {
                    name_kind: Some(kind),
                    ..Default::default()
                },
            );
            assert!(
                check_template_shape(&orphan)
                    .unwrap_err()
                    .contains("needs a session name")
            );
            assert_eq!(
                apply_template(&base, &orphan, &context).unwrap_err().field,
                "session name kind"
            );
        }
    }

    /// Old templates must decode without a message; a prompt-only template
    /// can fill an unfinished agent draft, but must never become command text.
    #[test]
    fn initial_prompt_templates_roundtrip_and_preserve_application_rules() {
        let old: super::TemplateFields = serde_json::from_str("{}").unwrap();
        assert_eq!(old.prompt, None);
        assert_eq!(serde_json::to_string(&old).unwrap(), "{}");
        let fields = super::TemplateFields {
            prompt: Some("first\n\tsecond".into()),
            ..Default::default()
        };
        let saved = super::LaunchTemplate {
            name: "message".into(),
            fields,
        };
        super::check_template_shape(&saved).unwrap();
        let copy: super::LaunchTemplate =
            serde_json::from_str(&serde_json::to_string(&saved).unwrap()).unwrap();
        assert_eq!(copy, saved);
        let context = super::TemplateContext {
            catalog: &[],
            known_hosts: &[],
            known_recipes: &[],
            known_places: &[],
            host_fixed: false,
        };
        let applied =
            super::apply_template(&super::LauncherState::default(), &saved, &context).unwrap();
        assert_eq!(applied.prompt.as_deref(), Some("first\n\tsecond"));
        let command = super::LauncherState {
            kind: Some(super::LauncherKind::Command),
            ..Default::default()
        };
        assert_eq!(
            super::apply_template(&command, &saved, &context)
                .unwrap_err()
                .field,
            "initial prompt"
        );
        for bad in ["line\rreturn", "bell\u{7}", "nul\0", "escape\u{1b}"] {
            assert!(super::check_initial_prompt(bad).is_err(), "{bad:?}");
        }
        assert!(super::check_initial_prompt(&"x".repeat(super::TEMPLATE_FIELDS_CAP + 1)).is_err());
    }

    /// Blank follow-ups would submit an existing composer draft, but an empty
    /// initial prompt must remain valid. Whitespace is only an admission check:
    /// useful messages retain newline, tab and surrounding spaces as data.
    #[test]
    fn agent_prompt_requires_text_without_changing_initial_prompts() {
        for blank in ["", " \t\n ", "\u{a0}\u{2003}"] {
            assert!(super::check_initial_prompt(blank).is_ok(), "{blank:?}");
            assert_eq!(
                super::check_agent_prompt(blank).unwrap_err(),
                "a prompt for a running agent must contain non-whitespace text",
                "{blank:?}"
            );
        }
        for text in [" \tmessage\n ", &"é".repeat(super::TEMPLATE_FIELDS_CAP / 2)] {
            assert!(super::check_agent_prompt(text).is_ok(), "{text:?}");
        }
        for text in [
            "bad\r",
            "bad\x1b[201~",
            "bad\0",
            &"x".repeat(super::TEMPLATE_FIELDS_CAP + 1),
        ] {
            assert!(super::check_agent_prompt(text).is_err(), "{text:?}");
        }
    }

    /// Custom CLI words stay with their agent, survive template serialization,
    /// and disappear on a later permission edit. Stacking cannot smuggle words
    /// into a non-custom choice, nor mutate the original on a refusal.
    #[test]
    fn custom_templates_and_harness_switches_preserve_the_permission_contract() {
        let words = vec!["--mode".into(), "ask me".into()];
        let template = super::LaunchTemplate {
            name: "custom".into(),
            fields: super::TemplateFields {
                agent: Some(crate::LaunchHarness::Claude),
                permissions: Some(Some(crate::LaunchPermission::Custom)),
                permission_flags: Some(words.clone()),
                ..Default::default()
            },
        };
        super::check_template_shape(&template).unwrap();
        let roundtrip: super::LaunchTemplate =
            serde_json::from_str(&serde_json::to_string(&template).unwrap()).unwrap();
        assert_eq!(roundtrip, template);
        let context = super::TemplateContext {
            catalog: &[],
            known_hosts: &[],
            known_recipes: &[],
            known_places: &[],
            host_fixed: false,
        };
        let custom =
            super::apply_template(&super::LauncherState::default(), &template, &context).unwrap();
        assert_eq!(custom.permission_flags, Some(words.clone()));
        let mut later = template.clone();
        later.fields.permissions = Some(Some(crate::LaunchPermission::Guarded));
        assert!(super::apply_template(&custom, &later, &context).is_err());
        later.fields.permission_flags = None;
        assert!(
            super::apply_template(&custom, &later, &context)
                .unwrap()
                .permission_flags
                .is_none()
        );
        let selection = crate::LaunchSelection {
            custom_agent: None,
            harness: crate::LaunchHarness::Claude,
            model: None,
            effort: None,
            permissions: Some(crate::LaunchPermission::Custom),
            guarded_reviewer: None,
            permission_flags: Some(words),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        for destination in [
            crate::LaunchHarness::Codex,
            crate::LaunchHarness::Goose,
            crate::LaunchHarness::GrokBuild,
        ] {
            let (changed, _) =
                super::reconcile_harness_selection(selection.clone(), None, destination, &[]);
            assert!(changed.permission_flags.is_none());
            assert_ne!(changed.permissions, Some(crate::LaunchPermission::Custom));
        }
        assert_eq!(
            super::reconcile_harness_selection(selection.clone(), None, selection.harness, &[]).0,
            selection
        );
    }
    use super::*;

    /// Picking YOLO for one agent does not survive a detour through an agent
    /// that runs YOLO by default: coming back selects the first agent's own
    /// default.
    ///
    /// Why: at the agent in the middle, a chosen YOLO and the default one
    /// look the same, so carrying it back would run the first agent without
    /// approvals on a choice nobody can be shown to have made for it
    /// (R-05AM3). Spec: from Codex with explicit YOLO, a switch to Goose, Pi
    /// or OpenCode shows YOLO there, and the switch back to Codex gives
    /// Guarded.
    #[test]
    fn explicit_yolo_does_not_survive_a_switch_through_a_default_yolo_harness() {
        for through in [
            crate::LaunchHarness::Goose,
            crate::LaunchHarness::Pi,
            crate::LaunchHarness::OpenCode,
        ] {
            let chosen = crate::LaunchSelection {
                custom_agent: None,
                harness: crate::LaunchHarness::Codex,
                model: None,
                effort: None,
                permissions: Some(crate::LaunchPermission::Yolo),
                guarded_reviewer: None,
                permission_flags: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            };
            let (there, owner) = reconcile_harness_selection(chosen, None, through, &[]);
            assert_eq!(
                there.permissions,
                Some(crate::LaunchPermission::Yolo),
                "premise: {through:?} runs YOLO"
            );
            let (back, _) =
                reconcile_harness_selection(there, owner, crate::LaunchHarness::Codex, &[]);
            assert_eq!(
                back.permissions,
                Some(crate::LaunchPermission::Guarded),
                "back from {through:?}"
            );
        }
    }

    /// Switching from an explicitly guarded agent to OMP must not enable
    /// approval-free execution. The source-default reset still applies; OMP's
    /// destination default now preserves the same effective Guarded choice.
    #[test]
    fn switching_a_guarded_agent_to_omp_keeps_guarded() {
        for harness in [
            crate::LaunchHarness::Claude,
            crate::LaunchHarness::Codex,
            crate::LaunchHarness::GrokBuild,
            crate::LaunchHarness::Muse,
        ] {
            let before = crate::LaunchSelection {
                custom_agent: None,
                harness,
                model: None,
                effort: None,
                permissions: Some(crate::LaunchPermission::Guarded),
                guarded_reviewer: None,
                permission_flags: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            };
            let (after, _) =
                reconcile_harness_selection(before, None, crate::LaunchHarness::Omp, &[]);
            assert_eq!(after.permissions, Some(crate::LaunchPermission::Guarded));
        }
    }

    /// Every launch-specific field determines a legacy template's tab, while
    /// placement fields do not. False assertions and null resets are choices,
    /// and a declared command agent must never turn a command into an agent
    /// launch. Pinning the wire inputs keeps the helm and editor's shared rule
    /// from losing fields or conflating absence with a reset.
    #[test]
    fn template_fields_imply_kind_by_field() {
        use serde_json::json;

        for (fields, expected) in [
            (json!({}), None),
            (
                json!({"command": "echo hello"}),
                Some(LauncherKind::Command),
            ),
            (json!({"yolo": true}), Some(LauncherKind::Command)),
            (json!({"yolo": false}), Some(LauncherKind::Command)),
            (
                json!({"resume_command": "resume"}),
                Some(LauncherKind::Command),
            ),
            (json!({"resume_command": null}), Some(LauncherKind::Command)),
            (json!({"agent": "claude"}), Some(LauncherKind::Agent)),
            (json!({"model": "custom"}), Some(LauncherKind::Agent)),
            (json!({"model": null}), Some(LauncherKind::Agent)),
            (json!({"effort": "high"}), Some(LauncherKind::Agent)),
            (json!({"effort": null}), Some(LauncherKind::Agent)),
            (
                json!({"permissions": "smart_approve"}),
                Some(LauncherKind::Agent),
            ),
            (json!({"permissions": null}), Some(LauncherKind::Agent)),
            (json!({"workspace_trust": true}), None),
            (json!({"workspace_trust": false}), None),
            (json!({"workspace_trust": null}), None),
            (json!({"host": "installation"}), None),
            (json!({"destination": {"folder": "project"}}), None),
            (json!({"destination": {"github": "owner/repo"}}), None),
            (json!({"name": "review"}), None),
            (json!({"kind": "command"}), None),
            (
                json!({"kind": "command", "agent": "claude"}),
                Some(LauncherKind::Agent),
            ),
            (
                json!({"kind": "agent", "yolo": false}),
                Some(LauncherKind::Command),
            ),
        ] {
            let parsed: TemplateFields = serde_json::from_value(fields.clone()).unwrap();
            assert_eq!(parsed.implied_kind(), expected, "fields: {fields}");
        }

        for fields in [
            json!({"agent": "claude", "command": "claude {farhelm_args}"}),
            json!({"agent": "claude", "yolo": false}),
            json!({"agent": "claude", "resume_command": "resume"}),
            json!({"agent": "claude", "resume_command": null}),
        ] {
            let parsed: TemplateFields = serde_json::from_value(fields.clone()).unwrap();
            assert_eq!(
                parsed.implied_kind(),
                Some(LauncherKind::Command),
                "fields: {fields}"
            );
            assert!(
                !parsed.sets_agent_only_fields(),
                "a declared command agent is not agent-only: {fields}"
            );
        }
    }

    fn catalog() -> Vec<LaunchCatalogModel> {
        vec![
            LaunchCatalogModel {
                id: "claude-fable-5".into(),
                family: "fable".into(),
                latest: true,
                harness: LaunchHarness::Claude,
                efforts: vec![LaunchEffort::High],
            },
            LaunchCatalogModel {
                id: "gpt-6-luna".into(),
                family: "luna".into(),
                latest: true,
                harness: LaunchHarness::Codex,
                efforts: vec![LaunchEffort::Low, LaunchEffort::High],
            },
        ]
    }

    /// A legacy template can omit the switch. Check all of its agent choices
    /// together, including resets that would have no meaning for a shell.
    #[test]
    fn template_save_checks_agent_choices() {
        use TemplateSaveIssue::*;
        let mut fields = TemplateFields {
            agent: Some(LaunchHarness::Bash),
            model: Some(None),
            effort: Some(None),
            permissions: Some(None),
            prompt: Some("hello".into()),
            ..Default::default()
        };
        let check = |fields: &TemplateFields| check_template_save_values(fields, Some(&catalog()));
        assert_eq!(
            check(&fields),
            [
                ModelNotOffered,
                EffortNotOffered,
                PermissionsNotOffered,
                PromptNotOffered
            ]
        );
        assert!(check_stored_template_fields(&fields).is_ok());
        assert!(check_template_shape(&template("shell", fields.clone())).is_ok());
        fields.agent = Some(LaunchHarness::Cursor);
        assert!(check(&fields).is_empty());
        fields.agent = Some(LaunchHarness::Pi);
        assert_eq!(check(&fields), [PermissionsNotOffered, PromptNotOffered]);
        fields.agent = Some(LaunchHarness::Claude);
        fields.permissions = Some(Some(LaunchPermission::Chat));
        fields.effort = Some(Some(LaunchEffortValue::Known(LaunchEffort::Low)));
        assert_eq!(check(&fields), [UnsupportedEffort, UnsupportedPermissions]);
        fields.permissions = None;
        assert!(check_template_save_values(&fields, None).is_empty());
        fields.effort = Some(Some(LaunchEffortValue::Custom("long_run".into())));
        assert_eq!(
            check_template_save_values(&fields, None),
            [UnsupportedEffort]
        );
        fields.agent = None;
        assert!(check(&fields).is_empty());
        fields.effort = Some(Some(LaunchEffortValue::Custom("BAD".into())));
        assert!(matches!(
            check(&fields).as_slice(),
            [InvalidCustomEffort(_)]
        ));
        fields.agent = Some(LaunchHarness::Custom);
        fields.model = Some(Some("gpt-6.2-sol".into()));
        assert!(matches!(
            check(&fields).as_slice(),
            [
                InvalidCustomModel(_),
                InvalidCustomEffort(_),
                PromptNotOffered
            ]
        ));
    }

    /// A catalog is evidence of ownership, never a complete list of what
    /// a host might have installed. A borrowed row counts as an offer too.
    #[test]
    fn template_save_checks_model_ownership() {
        let mut rows = catalog();
        let fields = TemplateFields {
            agent: Some(LaunchHarness::Claude),
            model: Some(Some("gpt-6-luna".into())),
            ..Default::default()
        };
        assert!(check_stored_template_fields(&fields).is_ok());
        assert!(check_template_shape(&template("old", fields.clone())).is_ok());
        assert!(check_template_save_values(&fields, None).is_empty());
        let check = |rows: &[LaunchCatalogModel]| check_template_save_values(&fields, Some(rows));
        assert_eq!(
            check(&rows),
            [TemplateSaveIssue::OtherAgentsModel(Some(
                LaunchHarness::Codex
            ))]
        );
        rows[1].latest = false;
        assert!(check(&rows).is_empty());
        rows[1].latest = true;
        rows[1].harness = LaunchHarness::Antigravity;
        let mut borrowed = fields.clone();
        borrowed.agent = Some(LaunchHarness::AntigravityAcp);
        assert!(check_template_save_values(&borrowed, Some(&rows)).is_empty());
        rows.push(LaunchCatalogModel {
            harness: LaunchHarness::Codex,
            ..rows[1].clone()
        });
        assert_eq!(check(&rows), [TemplateSaveIssue::OtherAgentsModel(None)]);
        borrowed.agent = None;
        assert!(check_template_save_values(&borrowed, Some(&rows)).is_empty());
        borrowed.model = Some(Some("local_model".into()));
        borrowed.agent = Some(LaunchHarness::Custom);
        assert!(check_template_save_values(&borrowed, Some(&rows)).is_empty());
    }

    /// The launcher and template saves must agree on the literal folder.
    /// Trimming could make a relative path absolute or change a file name.
    #[test]
    fn folder_paths_are_checked_as_typed() {
        use FolderPathIssue::*;
        for (folder, expected) in [
            ("", Err(Empty)),
            (" ", Err(Relative)),
            (".", Err(Relative)),
            ("../src", Err(Relative)),
            (" /src", Err(Relative)),
            ("~user", Err(NamedHome)),
            ("~user/src", Err(NamedHome)),
            ("~ ", Err(NamedHome)),
            ("~", Ok(())),
            ("~/", Ok(())),
            ("~/my project", Ok(())),
            ("/", Ok(())),
            ("/src ", Ok(())),
        ] {
            assert_eq!(check_folder_path(folder), expected, "{folder:?}");
        }
    }

    /// Import and Undo must still be able to restore the exact bad values
    /// that the user needs the editor to repair.
    #[test]
    fn template_save_checks_text_without_tightening_storage() {
        use TemplateSaveIssue::*;
        for (id, folder, expected) in [
            ("  ", "", vec![BlankModel, EmptyFolder]),
            ("a b", ".", vec![ModelWhitespace, RelativeFolder]),
            ("a\u{2028}b", "~user/src", vec![ModelWhitespace, NamedHome]),
            (" local ", "~/src", vec![]),
            ("local", "~", vec![]),
            ("local", "/src", vec![]),
        ] {
            let mut fields = TemplateFields {
                model: Some(Some(id.into())),
                destination: Some(TemplateDestination::Folder(folder.into())),
                ..Default::default()
            };
            assert_eq!(check_template_save_values(&fields, None), expected);
            assert!(check_stored_template_fields(&fields).is_ok());
            assert!(check_template_shape(&template("old", fields.clone())).is_ok());
            fields.trim_model();
            assert_eq!(fields.model, Some(Some(id.trim().into())));
        }
    }

    fn template(name: &str, fields: TemplateFields) -> LaunchTemplate {
        LaunchTemplate {
            name: name.into(),
            fields,
        }
    }

    fn context<'a>(
        catalog: &'a [LaunchCatalogModel],
        hosts: &'a [String],
        host_fixed: bool,
    ) -> TemplateContext<'a> {
        TemplateContext {
            catalog,
            known_hosts: hosts,
            known_recipes: &[],
            known_places: &[],
            host_fixed,
        }
    }

    /// One answer covers two lines. Exercise both orders so neither adding a
    /// resume command nor keeping one can silently lose a warning (R-GGHZ4).
    #[test]
    fn template_yolo_answers_cover_both_command_lines() {
        let context = context(&[], &[], false);
        for prior in [None, Some(false), Some(true)] {
            for replace_start in [false, true] {
                let state = LauncherState {
                    kind: Some(LauncherKind::Command),
                    command: "start".into(),
                    resume_command: Some("resume".into()),
                    yolo: prior,
                    ..Default::default()
                };
                let apply = |start: bool, resume: Option<Option<&str>>, answer| {
                    let fields = TemplateFields {
                        command: start.then(|| "new".into()),
                        resume_command: resume.map(|line| line.map(str::to_owned)),
                        yolo: answer,
                        ..Default::default()
                    };
                    apply_template(&state, &template("second", fields), &context)
                        .unwrap()
                        .yolo
                };
                let resume = (!replace_start).then_some(Some("again"));
                assert_eq!(apply(replace_start, resume, Some(false)), prior);
                assert_eq!(apply(replace_start, resume, Some(true)), Some(true));
                assert_eq!(
                    apply(replace_start, resume, None),
                    prior.filter(|answer| *answer)
                );
                assert_eq!(apply(false, None, Some(false)), prior);
                assert_eq!(apply(false, Some(None), None), prior);
                assert_eq!(apply(false, Some(Some(" ")), None), prior);
                for answer in [false, true] {
                    assert_eq!(apply(true, Some(None), Some(answer)), Some(answer));
                }
                assert_eq!(
                    apply(true, Some(Some("again")), None),
                    prior.filter(|answer| *answer)
                );
            }
        }

        // The form can have Resume enabled with no command entered.
        // Replacing Start then replaces the only actual command.
        let empty_resume = LauncherState {
            kind: Some(LauncherKind::Command),
            command: "start".into(),
            resume_command: Some(" ".into()),
            yolo: Some(true),
            ..Default::default()
        };
        let replacement = template(
            "replacement",
            TemplateFields {
                command: Some("new".into()),
                yolo: Some(false),
                ..Default::default()
            },
        );
        assert_eq!(
            apply_template(&empty_resume, &replacement, &context)
                .unwrap()
                .yolo,
            Some(false)
        );
    }

    /// A custom declaration supplies its own effective answer, but switching
    /// back must not resurrect an answer about a command that was replaced.
    #[test]
    fn template_custom_declaration_only_drops_an_answer_with_a_new_line() {
        let context = context(&[], &[], false);
        for replace in [false, true] {
            let first = template(
                "first",
                TemplateFields {
                    kind: Some(LauncherKind::Command),
                    command: Some("original".into()),
                    yolo: Some(false),
                    ..Default::default()
                },
            );
            let custom = template(
                "custom",
                TemplateFields {
                    agent: Some(LaunchHarness::Custom),
                    command: replace.then(|| "replacement".into()),
                    ..Default::default()
                },
            );
            let builtin = template(
                "builtin",
                TemplateFields {
                    agent: Some(LaunchHarness::Claude),
                    ..Default::default()
                },
            );
            let state =
                apply_templates(&LauncherState::default(), [&first, &custom], &context).unwrap();
            assert_eq!(
                effective_command_yolo(state.command_agent, state.yolo),
                Some(true)
            );
            let result = apply_template(&state, &builtin, &context).unwrap();
            assert_eq!(result.command_agent, Some(LaunchHarness::Claude));
            assert_eq!(result.yolo, (!replace).then_some(false));
        }
    }

    /// A saved Cursor field stays readable for repair on either tab. Even a later
    /// template changing the agent cannot make the original edit applicable.
    #[test]
    fn a_cursor_template_requires_repair_before_save_or_application() {
        check_retired_template("cursor", LaunchHarness::Cursor, LaunchHarness::Claude);
    }

    /// Switching the installed Grok CLI cannot change what a saved template asks
    /// for. Both tabs require an explicit repair, even in a quick-launch stack.
    #[test]
    fn an_old_grok_template_requires_repair_before_save_or_application() {
        check_retired_template("grok", LaunchHarness::Grok, LaunchHarness::GrokBuild);
    }

    /// Decode the original stored words, then try the same change as a later
    /// edit in the stack and as a repair of the saved template. Only the latter
    /// may launch, with any user-authored command intact.
    fn check_retired_template(word: &str, retired: LaunchHarness, offered: LaunchHarness) {
        let context = context(&[], &[], false);
        for json in [
            serde_json::json!({"agent": word, "permissions": null}),
            serde_json::json!({
                "kind": "command", "agent": word, "command": "run {farhelm_args}", "yolo": false
            }),
        ] {
            let mut saved = template("saved", serde_json::from_value(json).unwrap());
            assert_eq!(saved.fields.agent, Some(retired));
            let error = check_template_shape(&saved).unwrap_err();
            assert!(
                error.contains("agent type") && error.contains(retired.display_name()),
                "{error}"
            );
            assert!(!quick_launch_eligible(&saved.fields));

            let replacement = template(
                "other",
                TemplateFields {
                    kind: saved.fields.kind,
                    agent: Some(offered),
                    ..Default::default()
                },
            );
            assert!(!stacked_quick_launch_eligible([
                &saved.fields,
                &replacement.fields
            ]));
            let refusal =
                apply_templates(&LauncherState::default(), [&saved, &replacement], &context)
                    .unwrap_err();
            assert_eq!(refusal.template, "saved");
            assert_eq!(refusal.field, "agent type");
            assert!(
                refusal.to_string().contains("Change or remove"),
                "{refusal}"
            );

            saved.fields.agent = replacement.fields.agent;
            check_template_shape(&saved).unwrap();
            assert!(quick_launch_eligible(&saved.fields));
            let repaired = apply_template(&LauncherState::default(), &saved, &context).unwrap();
            if let Some(command) = saved.fields.command {
                assert_eq!(repaired.command, command);
                assert_eq!(repaired.command_agent, Some(offered));
            } else {
                assert_eq!(repaired.harness, Some(offered));
            }
        }
    }

    /// A Clone or Replace with of a Cursor or old Grok session leaves the
    /// retired agent selected, and the launcher shows that selection as a
    /// read-only summary with no Initial prompt box. A template prompt accepted
    /// there would sit unseen until Enter on a replacement agent sent it, so a
    /// prompt-only template is refused whole, naming the initial prompt. A
    /// template that also picks an offered agent leaves the retired one behind
    /// and keeps its prompt.
    #[test]
    fn a_template_prompt_is_refused_while_a_retired_agent_is_selected() {
        let context = context(&[], &[], false);
        for (retired, offered) in [
            (LaunchHarness::Cursor, LaunchHarness::Claude),
            (LaunchHarness::Grok, LaunchHarness::GrokBuild),
        ] {
            let clone = LauncherState {
                kind: Some(LauncherKind::Agent),
                harness: Some(retired),
                ..Default::default()
            };
            let prompt_only = template(
                "prompt",
                TemplateFields {
                    prompt: Some("review this".into()),
                    ..Default::default()
                },
            );
            let refusal = apply_template(&clone, &prompt_only, &context).unwrap_err();
            assert_eq!(refusal.template, "prompt");
            assert_eq!(refusal.field, "initial prompt");
            let text = refusal.to_string();
            assert!(
                text.contains(retired.display_name()) && text.contains("Choose another agent type"),
                "{refusal}"
            );

            let switching = template(
                "switch",
                TemplateFields {
                    agent: Some(offered),
                    prompt: Some("review this".into()),
                    ..Default::default()
                },
            );
            let applied = apply_template(&clone, &switching, &context).unwrap();
            assert_eq!(applied.harness, Some(offered));
            assert_eq!(applied.prompt.as_deref(), Some("review this"));
        }
    }

    /// A new CLI word reserves future IDs. A template that already names a
    /// custom registration separately must keep launching that registration.
    #[test]
    fn a_reserved_custom_id_in_a_template_still_selects_the_registration() {
        for id in ["grok-build", "codex-direct"] {
            let saved = template(
                "saved",
                serde_json::from_value(serde_json::json!({"agent":"custom","custom_agent":id}))
                    .unwrap(),
            );
            check_template_shape(&saved).unwrap();
            assert!(quick_launch_eligible(&saved.fields));
            let applied =
                apply_template(&LauncherState::default(), &saved, &context(&[], &[], false))
                    .unwrap();
            assert_eq!(applied.harness, Some(LaunchHarness::Custom));
            assert_eq!(applied.custom_agent.as_deref(), Some(id));
        }
    }

    /// Even an old catalog must neither infer Cursor nor reserve its model IDs against
    /// literal use by another harness. The model on its own is still a valid partial template.
    #[test]
    fn cursor_model_ids_need_an_explicit_agent() {
        for (id, family) in [("auto", "auto"), ("composer-2.5", "composer")] {
            assert!(!is_catalog_family_word(family));
            for latest in [true, false] {
                let catalog = [LaunchCatalogModel {
                    id: id.into(),
                    family: family.into(),
                    latest,
                    harness: LaunchHarness::Cursor,
                    efforts: vec![],
                }];
                assert!(!catalog[0].matches_family_word(family));
                let context = context(&catalog, &[], false);
                let saved = template(
                    "model",
                    TemplateFields {
                        model: Some(Some(id.into())),
                        ..Default::default()
                    },
                );
                check_template_shape(&saved).unwrap();
                let refusal =
                    apply_template(&LauncherState::default(), &saved, &context).unwrap_err();
                assert_eq!(refusal.field, "model");
                let state = LauncherState {
                    harness: Some(LaunchHarness::Claude),
                    ..Default::default()
                };
                let applied = apply_template(&state, &saved, &context).unwrap();
                assert_eq!(applied.model_owner, state.harness);
                assert_eq!(applied.model.as_deref(), Some(id));
            }
        }
    }

    /// A saved command cannot promise safety checks when its declaration always counts as YOLO.
    #[test]
    fn a_custom_command_template_cannot_save_explicit_no() {
        for (agent, custom_agent) in [
            (Some(LaunchHarness::Custom), None),
            (None, Some(Some("acme-code".to_owned()))),
        ] {
            let mut candidate = template(
                "custom-command",
                TemplateFields {
                    kind: Some(LauncherKind::Command),
                    agent,
                    custom_agent,
                    yolo: Some(false),
                    ..TemplateFields::default()
                },
            );
            assert_eq!(
                check_template_shape(&candidate),
                Err(CUSTOM_COMMAND_YOLO_REQUIRED.into())
            );
            candidate.fields.yolo = None;
            assert_eq!(check_template_shape(&candidate), Ok(()));
        }
    }

    /// Why: a template saved before wrappers had size limits is refused when it is applied, and the
    /// user has to be able to read which part of it to shorten.
    /// Specifies: the refusal names the template, the wrapper prefix once, and the limit.
    #[test]
    fn applying_a_template_with_an_overlong_wrapper_names_the_limit() {
        let old = template(
            "old",
            TemplateFields {
                wrapper_prefix: Some(Some(vec!["w".into(); 257])),
                ..Default::default()
            },
        );
        let refusal =
            apply_template(&LauncherState::default(), &old, &context(&[], &[], false)).unwrap_err();
        assert_eq!(
            refusal.to_string(),
            "Template \"old\" was not applied. Wrapper prefix: It has more than 256 words."
        );
    }

    /// Why: a configuration bundle is checked with the stored rules. One that is too strict makes an
    /// old configuration impossible to move, and one that is too loose lets a crafted bundle store
    /// what no release ever saved.
    /// Specifies: each shape an older release could save, which a save now refuses, passes the stored
    /// check, and each shape every release refused fails both.
    #[test]
    fn the_stored_check_keeps_only_the_rules_every_release_enforced() {
        let grandfathered = [
            // Retired agent types (R-WQSFF, R-SN1KA).
            r#"{"agent":"cursor"}"#,
            r#"{"agent":"grok"}"#,
            // An agent type no command may declare, and a quoted placeholder (R-MDN9D).
            r#"{"kind":"command","agent":"bash","command":"make"}"#,
            r#"{"command":"run '{cwd}'"}"#,
            // Control characters the editor now refuses (R-GAE06).
            r#"{"name":"a\u0001b","command":"make\u0007","resume_command":"make\u0001"}"#,
            // An explicit YOLO No for a custom agent (R-ZKT83).
            r#"{"kind":"command","agent":"custom","command":"acme","yolo":false}"#,
            // A model outside the custom agent grammar (R-HBESS, R-JGKYE).
            r#"{"agent":"custom","custom_agent":"acme-code","model":"BAD MODEL"}"#,
        ];
        for json in grandfathered {
            let fields: TemplateFields = serde_json::from_str(json).unwrap();
            assert_eq!(check_stored_template_fields(&fields), Ok(()), "{json}");
            assert!(
                check_template_shape(&template("old", fields)).is_err(),
                "premise: a save refuses {json}"
            );
        }
        let never_saved = [
            r#"{"host":"h","recipe":"web"}"#,
            r#"{"name_kind":"fixed"}"#,
            r#"{"prompt":"\u001b[31m"}"#,
            r#"{"custom_agent":"Not An ID"}"#,
            r#"{"agent":"codex","custom_agent":"acme-code"}"#,
            r#"{"agent":"codex","effort":"long_run"}"#,
            r#"{"effort":"two words"}"#,
            r#"{"permissions":"custom"}"#,
            r#"{"wrapper_prefix":[]}"#,
        ];
        for json in never_saved {
            let fields: TemplateFields = serde_json::from_str(json).unwrap();
            assert!(check_stored_template_fields(&fields).is_err(), "{json}");
            assert!(
                check_template_shape(&template("new", fields)).is_err(),
                "{json}"
            );
        }
    }

    /// Save rejects invalid models when a template chooses the custom harness or pins its registration.
    /// A modifier that leaves both choices open can still combine with a built-in model.
    #[test]
    fn a_custom_agent_template_checks_its_model_at_save_time() {
        let fields = |agent, id: Option<&str>, model: Option<&str>| TemplateFields {
            agent,
            custom_agent: id.map(|id| Some(id.to_owned())),
            model: model.map(|value| Some(value.to_owned())),
            ..Default::default()
        };
        let custom = Some(LaunchHarness::Custom);
        for model in ["", "BAD MODEL", "gpt-6.2-sol", "line\nbreak"] {
            for fields in [
                fields(custom, None, Some(model)),
                fields(None, Some("acme-code"), Some(model)),
            ] {
                let candidate = template("custom", fields);
                assert_eq!(
                    check_template_shape(&candidate),
                    Err("use 1 to 256 lowercase letters, digits, hyphens, or underscores".into()),
                    "{candidate:?}"
                );
            }
        }
        assert!(
            check_template_shape(&template("custom", fields(custom, None, Some("deep_work"))))
                .is_ok()
        );
        assert!(
            check_template_shape(&template(
                "modifier",
                fields(None, None, Some("gpt-6.2-sol"))
            ))
            .is_ok()
        );
    }

    /// Template writes can list the built-in effort vocabulary without a model catalog. A harness
    /// with no such setting instead tells the caller to remove the flag.
    #[test]
    fn template_effort_typos_list_global_choices_only_for_agents_with_effort() {
        let fields = |agent| TemplateFields {
            agent: Some(agent),
            effort: Some(Some(LaunchEffortValue::Custom("hgh".into()))),
            ..Default::default()
        };
        assert_eq!(
            check_template_shape(&template("typo", fields(LaunchHarness::Codex))),
            Err("unknown built-in effort \"hgh\". The choices are off, minimal, low, medium, high, xhigh, max, ultra".into())
        );
        assert_eq!(
            check_template_shape(&template("typo", fields(LaunchHarness::GrokBuild))),
            Err("grok-build does not accept --effort".into())
        );
    }

    /// The effort refusal during launch should offer choices usable with the resolved model. An
    /// agent that offers effort on other models may still offer none for this particular model.
    #[test]
    fn applied_effort_refusals_offer_only_the_resolved_models_choices() {
        let mut catalog = catalog();
        catalog.push(LaunchCatalogModel {
            id: "gpt-6-fixed".into(),
            family: "fixed".into(),
            latest: true,
            harness: LaunchHarness::Codex,
            efforts: vec![],
        });
        for (harness, model, reason) in [
            (
                LaunchHarness::Codex,
                Some("gpt-6-luna"),
                "The codex session type does not offer \"hgh\" for this model. The choices are low, high.",
            ),
            (
                LaunchHarness::Codex,
                Some("gpt-6-fixed"),
                "The codex session type does not accept \"hgh\" here.",
            ),
            (
                LaunchHarness::GrokBuild,
                None,
                "The grok-build session type does not take an effort setting.",
            ),
        ] {
            let edit = template(
                "typo",
                TemplateFields {
                    agent: Some(harness),
                    model: model.map(|model| Some(model.to_owned())),
                    effort: Some(Some(LaunchEffortValue::Custom("hgh".into()))),
                    ..Default::default()
                },
            );
            let refusal = apply_template(
                &LauncherState::default(),
                &edit,
                &context(&catalog, &[], false),
            )
            .unwrap_err();
            assert_eq!(refusal.field, "effort");
            assert!(matches!(&refusal.reason,
                TemplateRefusalReason::Effort { harness: selected, value, .. }
                    if *selected == harness && value == "hgh"
            ));
            assert_eq!(
                refusal.to_string(),
                format!("Template \"typo\" was not applied. Effort: {reason}")
            );
        }
    }

    /// Historical fields keep their three wire states, but an object is now
    /// decode-only and refuses application. Omission preserves stored state;
    /// explicit null can remove it. Command templates still refuse null edits.
    #[test]
    fn container_template_preserves_clears_and_refuses_retired_edits() {
        let config = crate::ContainerConfig {
            engine: crate::ContainerEngine::Podman,
            image: "localhost/agent:latest".into(),
            api_proxy_port: 42000,
            github_token_file: None,
        };
        let state = LauncherState {
            kind: Some(LauncherKind::Agent),
            harness: Some(LaunchHarness::Codex),
            container: Some(config.clone()),
            ..Default::default()
        };
        for (edit, expected) in [
            (None, Some(config.clone())),
            (Some(None), None),
            (Some(Some(config.clone())), Some(config)),
        ] {
            let fields = TemplateFields {
                container: edit.clone(),
                ..Default::default()
            };
            let encoded = serde_json::to_value(&fields).unwrap();
            let decoded: TemplateFields = serde_json::from_value(encoded).unwrap();
            assert_eq!(decoded.container, edit);
            let template = template("isolation", fields);
            if edit.as_ref().is_some_and(Option::is_some) {
                let error =
                    apply_template(&state, &template, &context(&[], &[], false)).unwrap_err();
                assert!(error.to_string().contains("Delete only"));
            } else {
                let applied = apply_template(&state, &template, &context(&[], &[], false)).unwrap();
                assert_eq!(applied.container, expected);
            }
            let command = LauncherState {
                kind: Some(LauncherKind::Command),
                ..state.clone()
            };
            if edit.is_some() {
                assert!(apply_template(&command, &template, &context(&[], &[], false)).is_err());
            }
        }
    }

    /// Archive-era settings must still decode without a list-wide failure,
    /// then refuse use rather than silently launching without the old isolation.
    #[test]
    fn container_archive_template_decodes_and_refuses_application() {
        let fields: TemplateFields = serde_json::from_value(serde_json::json!({
            "container": {"engine": "podman", "image_file": "/images/old.oci", "api_proxy_port": 42000}
        })).unwrap();
        let state = LauncherState {
            kind: Some(LauncherKind::Agent),
            harness: Some(LaunchHarness::Codex),
            ..Default::default()
        };
        let container = fields.container.as_ref().unwrap().as_ref().unwrap();
        assert!(container.image.is_empty());
        assert_eq!(container.api_proxy_port, 42000);
        let error = apply_template(&state, &template("old", fields), &context(&[], &[], false))
            .unwrap_err();
        assert!(error.to_string().contains("Delete only"));
    }

    /// A missing wrapper edit must preserve New's remembered prefix, while a
    /// present null must remove it. Quick launch and agent template writes use
    /// this same application rule, so all three wire states matter.
    #[test]
    fn wrapper_template_distinguishes_unset_prefix_and_explicit_none() {
        let seed = LauncherState {
            kind: Some(LauncherKind::Agent),
            harness: Some(LaunchHarness::Codex),
            wrapper_prefix: Some(vec!["old-wrapper".into(), "--".into()]),
            container: None,
            ..Default::default()
        };
        let context = context(&[], &[], false);
        for (edit, expected) in [
            (None, Some(vec!["old-wrapper".into(), "--".into()])),
            (Some(None), None),
            (
                Some(Some(vec!["new-wrapper".into(), "--".into()])),
                Some(vec!["new-wrapper".into(), "--".into()]),
            ),
        ] {
            let fields = TemplateFields {
                wrapper_prefix: edit.clone(),
                container: None,
                ..Default::default()
            };
            let encoded = serde_json::to_value(&fields).unwrap();
            assert_eq!(
                encoded.get("wrapper_prefix"),
                edit.as_ref()
                    .map(|value| match value {
                        Some(words) => serde_json::json!(words),
                        None => serde_json::Value::Null,
                    })
                    .as_ref()
            );
            let decoded: TemplateFields = serde_json::from_value(encoded).unwrap();
            assert_eq!(decoded.wrapper_prefix, edit);
            let applied = apply_template(&seed, &template("wrapper", decoded), &context).unwrap();
            assert_eq!(applied.wrapper_prefix, expected);
        }
    }

    /// Spec: a template applies in R-DSP39's fixed order (launch kind, then
    /// agent type, then the rest), and choosing an agent type on the agent
    /// kind clears the choices the new type cannot use, exactly as picking
    /// it by hand does; on the command kind the agent type is the declared
    /// one.
    ///
    /// Why: the order is what makes a template that sets both a kind and an
    /// agent type mean the same thing however its fields are listed, and
    /// agent choices must reconcile as they do by hand (R-VBXRE).
    #[test]
    fn a_template_applies_kind_then_agent_type_then_the_rest() {
        let catalog = catalog();
        let state = LauncherState {
            harness: Some(LaunchHarness::Claude),
            model: Some("claude-fable-5".into()),
            effort: Some(LaunchEffort::High.into()),
            ..LauncherState::default()
        };
        let codex = template(
            "codex",
            TemplateFields {
                agent: Some(LaunchHarness::Codex),
                effort: Some(Some(LaunchEffort::Low.into())),
                ..TemplateFields::default()
            },
        );
        let applied = apply_template(&state, &codex, &context(&catalog, &[], false)).unwrap();
        assert_eq!(applied.harness, Some(LaunchHarness::Codex));
        assert_eq!(applied.model, None, "Claude's model does not move to Codex");
        assert_eq!(applied.effort, Some(LaunchEffort::Low.into()));

        let command = template(
            "as-command",
            TemplateFields {
                kind: Some(LauncherKind::Command),
                agent: Some(LaunchHarness::Codex),
                command: Some("codex {farhelm_args}".into()),
                ..TemplateFields::default()
            },
        );
        let applied = apply_template(&state, &command, &context(&catalog, &[], false)).unwrap();
        assert_eq!(applied.kind, Some(LauncherKind::Command));
        assert_eq!(applied.command_agent, Some(LaunchHarness::Codex));
        assert_eq!(
            applied.harness,
            Some(LaunchHarness::Claude),
            "the agent tab's draft is untouched"
        );
        assert_eq!(applied.command, "codex {farhelm_args}");
    }

    /// Shell templates can start an ordinary launch or quick launch. The
    /// same shell choice cannot become a declared agent on the Command tab.
    #[test]
    fn a_shell_template_is_eligible_and_only_applies_on_the_agent_tab() {
        let catalog = catalog();
        let context = context(&catalog, &[], false);
        for shell in [LaunchHarness::Bash, LaunchHarness::Zsh] {
            let launch = template(
                "shell",
                TemplateFields {
                    agent: Some(shell),
                    ..TemplateFields::default()
                },
            );
            assert!(quick_launch_eligible(&launch.fields));
            let before = LauncherState {
                harness: Some(LaunchHarness::Codex),
                model: Some("gpt-6-luna".into()),
                permissions: Some(LaunchPermission::Guarded),
                ..LauncherState::default()
            };
            let applied = apply_template(&before, &launch, &context).unwrap();
            assert_eq!(applied.harness, Some(shell));
            assert_eq!(applied.model, None);
            assert_eq!(applied.permissions, None);
            let command = LauncherState {
                kind: Some(LauncherKind::Command),
                ..before
            };
            assert_eq!(
                apply_template(&command, &launch, &context)
                    .unwrap_err()
                    .field,
                "agent type"
            );
        }
    }

    /// Spec: later model choices replace earlier ones, and a
    /// field a template leaves out keeps the launcher's value, while `null`
    /// resets a choice to the agent type's default.
    ///
    /// Why: stacking (`my-codex` then `myproject-webbuilder`) is the use
    /// R-GGHZ4 names, and absent versus `null` is the only way a template
    /// can either leave a model alone or reset it.
    #[test]
    fn templates_stack_and_null_resets_a_choice() {
        let catalog = catalog();
        let base = template(
            "my-codex",
            TemplateFields {
                agent: Some(LaunchHarness::Codex),
                model: Some(Some("gpt-6-luna".into())),
                effort: Some(Some(LaunchEffort::High.into())),
                ..TemplateFields::default()
            },
        );
        let project = template(
            "myproject",
            TemplateFields {
                effort: Some(Some(LaunchEffort::Low.into())),
                name: Some("webbuilder".into()),
                ..TemplateFields::default()
            },
        );
        let stacked = apply_templates(
            &LauncherState::default(),
            [&base, &project],
            &context(&catalog, &[], false),
        )
        .unwrap();
        assert_eq!(stacked.model.as_deref(), Some("gpt-6-luna"));
        assert_eq!(stacked.effort, Some(LaunchEffort::Low.into()));
        assert_eq!(stacked.name.as_deref(), Some("webbuilder"));

        let reset = template(
            "reset-model",
            TemplateFields {
                model: Some(None),
                ..TemplateFields::default()
            },
        );
        let applied = apply_template(&stacked, &reset, &context(&catalog, &[], false)).unwrap();
        assert_eq!(applied.model, None);
        assert_eq!(
            applied.effort,
            Some(LaunchEffort::Low.into()),
            "left out, kept"
        );
    }

    /// Historical trust values remain decodable without becoming edits or
    /// agent-kind constraints. In particular, an old trust-only template
    /// must apply on the command tab and before an agent has been chosen.
    #[test]
    fn historical_template_trust_is_ignored_on_application() {
        let catalog = catalog();
        let ctx = context(&catalog, &[], false);
        let states = [
            LauncherState::default(),
            LauncherState {
                kind: Some(LauncherKind::Command),
                command: "echo existing".into(),
                ..Default::default()
            },
            LauncherState {
                harness: Some(LaunchHarness::Claude),
                ..Default::default()
            },
            LauncherState {
                harness: Some(LaunchHarness::Codex),
                workspace_trust: Some(true),
                ..Default::default()
            },
        ];
        for trust in [
            serde_json::json!(true),
            serde_json::json!(false),
            serde_json::Value::Null,
        ] {
            let fields: TemplateFields = serde_json::from_value(
                serde_json::json!({"workspace_trust":trust,"name":"review"}),
            )
            .unwrap();
            assert_eq!(
                fields.workspace_trust,
                Some(trust.as_bool()),
                "premise: legacy true, false and null stay distinct on decode"
            );
            assert_eq!(
                serde_json::to_value(&fields).unwrap()["workspace_trust"],
                trust
            );
            assert!(!fields.sets_agent_only_fields());
            assert_eq!(fields.implied_kind(), None);
            let old = template("old", fields);
            let current = template(
                "current",
                TemplateFields {
                    name: Some("review".into()),
                    ..Default::default()
                },
            );
            for state in &states {
                let expected = apply_template(state, &current, &ctx).unwrap();
                assert_eq!(
                    apply_template(state, &old, &ctx).unwrap(),
                    expected,
                    "old trust has exactly the effect of an absent field"
                );
            }
        }
    }

    /// Stacking a Grok choice after a trusted harness must clear unsupported
    /// trust, model and effort choices. The shared launcher also serves CLI
    /// templates, whose retained trust used to make the resulting launch fail.
    #[test]
    fn a_grok_template_clears_retained_workspace_trust() {
        let catalog = catalog();
        for trust in [false, true] {
            let trusted = template(
                "trusted",
                TemplateFields {
                    agent: Some(LaunchHarness::Codex),
                    model: Some(Some("gpt-6-luna".into())),
                    effort: Some(Some(LaunchEffort::High.into())),
                    workspace_trust: Some(Some(trust)),
                    ..TemplateFields::default()
                },
            );
            let grok = template(
                "grok",
                TemplateFields {
                    agent: Some(LaunchHarness::GrokBuild),
                    ..TemplateFields::default()
                },
            );
            let mut seeded = apply_template(
                &LauncherState::default(),
                &trusted,
                &context(&catalog, &[], false),
            )
            .unwrap();
            assert_eq!(
                seeded.workspace_trust, None,
                "old template trust is ignored"
            );
            // A retained historical launch selection can still carry trust;
            // choosing an unsupported harness must reconcile that state too.
            seeded.workspace_trust = Some(trust);
            let applied = apply_template(&seeded, &grok, &context(&catalog, &[], false)).unwrap();
            assert_eq!(applied.harness, Some(LaunchHarness::GrokBuild));
            assert_eq!(applied.workspace_trust, None);
            assert_eq!(applied.model, None);
            assert_eq!(applied.effort, None);
        }
    }

    /// Spec: a field that does not apply refuses the whole template, naming
    /// the field: a command field on the agent kind, an agent choice on the
    /// command kind or with no agent type, a model another agent type owns,
    /// an effort or permission the type does not offer, a host the dialog
    /// holds fixed, and a host no known install has.
    ///
    /// Why: R-94924 makes application all or nothing, so the caller keeps
    /// its launcher exactly as it was on any refusal; and naming the field is
    /// how the user knows which part of the template to fix.
    #[test]
    fn a_field_that_does_not_apply_refuses_the_template_naming_it() {
        let catalog = catalog();
        let hosts = vec!["install-a".to_string()];
        let codex = LauncherState {
            kind: Some(LauncherKind::Agent),
            harness: Some(LaunchHarness::Codex),
            ..LauncherState::default()
        };
        let cases: [(LauncherState, TemplateFields, bool, &str); 8] = [
            (
                codex.clone(),
                TemplateFields {
                    command: Some("sh".into()),
                    ..TemplateFields::default()
                },
                false,
                "command",
            ),
            (
                LauncherState {
                    kind: Some(LauncherKind::Command),
                    ..LauncherState::default()
                },
                TemplateFields {
                    model: Some(Some("gpt-6-luna".into())),
                    ..TemplateFields::default()
                },
                false,
                "model",
            ),
            (
                LauncherState::default(),
                TemplateFields {
                    effort: Some(Some(LaunchEffort::High.into())),
                    ..TemplateFields::default()
                },
                false,
                "effort",
            ),
            (
                codex.clone(),
                TemplateFields {
                    model: Some(Some("claude-fable-5".into())),
                    ..TemplateFields::default()
                },
                false,
                "model",
            ),
            (
                codex.clone(),
                TemplateFields {
                    effort: Some(Some(LaunchEffort::Ultra.into())),
                    ..TemplateFields::default()
                },
                false,
                "effort",
            ),
            (
                codex.clone(),
                TemplateFields {
                    permissions: Some(Some(LaunchPermission::SmartApprove)),
                    ..TemplateFields::default()
                },
                false,
                "permissions",
            ),
            (
                codex.clone(),
                TemplateFields {
                    host: Some("install-a".into()),
                    ..TemplateFields::default()
                },
                true,
                "host",
            ),
            (
                codex.clone(),
                TemplateFields {
                    host: Some("install-b".into()),
                    ..TemplateFields::default()
                },
                false,
                "host",
            ),
        ];
        for (state, fields, host_fixed, field) in cases {
            let refusal = apply_template(
                &state,
                &template("t", fields.clone()),
                &context(&catalog, &hosts, host_fixed),
            )
            .expect_err(&format!("{fields:?} must be refused"));
            assert_eq!(refusal.field, field, "{fields:?}");
            assert!(refusal.to_string().contains("\"t\""), "{refusal}");
        }
        let applied = apply_template(
            &codex,
            &template(
                "t",
                TemplateFields {
                    host: Some("install-a".into()),
                    ..TemplateFields::default()
                },
            ),
            &context(&catalog, &hosts, false),
        )
        .unwrap();
        assert_eq!(applied.host.as_deref(), Some("install-a"));
    }

    /// Spec: setting a model reconciles like choosing it by hand: an effort
    /// the new model does not offer is cleared; a custom model stays owned
    /// by the agent type it was set on, so a later template changing the
    /// agent type clears it; a bare name OpenCode reads in its own spelling
    /// is OpenCode's even when another type lists that name; and with no
    /// agent type chosen, the exact catalog spelling picks its owner even
    /// when another type accepts that spelling as a shorthand.
    ///
    /// Why: the helm applies templates with this function for the agent CLI,
    /// and R-VBXRE covers model edits, so every reconciliation the launcher runs on those
    /// edits must run here too, or the CLI would build a launch the GUI never
    /// could.
    #[test]
    fn setting_a_model_reconciles_as_choosing_it_by_hand() {
        let mut catalog = catalog();
        catalog.push(LaunchCatalogModel {
            id: "gpt-6-astra".into(),
            family: "astra".into(),
            latest: true,
            harness: LaunchHarness::Codex,
            efforts: vec![LaunchEffort::High],
        });
        // Keep the overlapping name: inferring an agent type must use the
        // catalog spelling, while an already chosen OpenCode accepts the bare
        // name too. A Codex-only fixture cannot distinguish those contracts.
        catalog.push(LaunchCatalogModel {
            id: "opencode/gpt-6-luna".into(),
            family: "luna".into(),
            latest: true,
            harness: LaunchHarness::OpenCode,
            efforts: vec![],
        });
        let ctx = context(&catalog, &[], false);
        let codex_low = LauncherState {
            harness: Some(LaunchHarness::Codex),
            effort: Some(LaunchEffort::Low.into()),
            ..LauncherState::default()
        };
        let astra = template(
            "astra",
            TemplateFields {
                model: Some(Some("gpt-6-astra".into())),
                ..TemplateFields::default()
            },
        );
        let applied = apply_template(&codex_low, &astra, &ctx).unwrap();
        assert_eq!(applied.model.as_deref(), Some("gpt-6-astra"));
        assert_eq!(applied.effort, None, "astra offers no low effort");

        let custom = template(
            "custom",
            TemplateFields {
                agent: Some(LaunchHarness::Claude),
                model: Some(Some("my-custom".into())),
                ..TemplateFields::default()
            },
        );
        let to_codex = template(
            "to-codex",
            TemplateFields {
                agent: Some(LaunchHarness::Codex),
                ..TemplateFields::default()
            },
        );
        let applied =
            apply_templates(&LauncherState::default(), [&custom, &to_codex], &ctx).unwrap();
        assert_eq!(applied.harness, Some(LaunchHarness::Codex));
        assert_eq!(
            applied.model, None,
            "a custom Claude model does not follow to Codex"
        );

        let opencode = template(
            "zen",
            TemplateFields {
                agent: Some(LaunchHarness::OpenCode),
                model: Some(Some("claude-fable-5".into())),
                ..TemplateFields::default()
            },
        );
        let applied = apply_template(&LauncherState::default(), &opencode, &ctx).unwrap();
        assert_eq!(applied.harness, Some(LaunchHarness::OpenCode));
        assert_eq!(applied.model.as_deref(), Some("claude-fable-5"));

        let bare = template(
            "bare",
            TemplateFields {
                model: Some(Some("gpt-6-luna".into())),
                ..TemplateFields::default()
            },
        );
        let applied = apply_template(&LauncherState::default(), &bare, &ctx).unwrap();
        assert_eq!(
            applied.harness,
            Some(LaunchHarness::Codex),
            "the exact catalog spelling belongs to Codex"
        );
        assert_eq!(applied.model.as_deref(), Some("gpt-6-luna"));

        let qualified = template(
            "qualified",
            TemplateFields {
                model: Some(Some("opencode/gpt-6-luna".into())),
                ..TemplateFields::default()
            },
        );
        let applied = apply_template(&LauncherState::default(), &qualified, &ctx).unwrap();
        assert_eq!(applied.harness, Some(LaunchHarness::OpenCode));
        assert_eq!(applied.model.as_deref(), Some("opencode/gpt-6-luna"));

        let chosen_opencode = LauncherState {
            harness: Some(LaunchHarness::OpenCode),
            ..LauncherState::default()
        };
        let applied = apply_template(&chosen_opencode, &bare, &ctx).unwrap();
        assert_eq!(applied.harness, Some(LaunchHarness::OpenCode));
        assert_eq!(applied.model.as_deref(), Some("gpt-6-luna"));
    }

    /// Both a saved model-only template and a direct flag edit use the full
    /// catalog. Moving an ID out of the current suggestions must preserve
    /// inference and its previously accepted effort.
    #[test]
    fn older_catalog_models_pick_their_agent_for_templates_and_flags() {
        let catalog = [
            LaunchCatalogModel {
                id: "gpt-6-astra".into(),
                family: "astra".into(),
                latest: false,
                harness: LaunchHarness::Codex,
                efforts: vec![LaunchEffort::Low],
            },
            LaunchCatalogModel {
                id: "opencode/gpt-6-astra".into(),
                family: "astra".into(),
                latest: false,
                harness: LaunchHarness::OpenCode,
                efforts: vec![],
            },
        ];
        let ctx = context(&catalog, &[], false);
        let state = LauncherState::default();
        for model in &catalog {
            let effort = model.efforts.first().copied();
            let fields = TemplateFields {
                model: Some(Some(model.id.clone())),
                effort: effort.map(|value| Some(value.into())),
                ..TemplateFields::default()
            };
            for name in ["saved", ""] {
                let applied =
                    apply_template(&state, &template(name, fields.clone()), &ctx).unwrap();
                assert_eq!(applied.harness, Some(model.harness), "{}", model.id);
                assert_eq!(applied.model.as_deref(), Some(model.id.as_str()));
                assert_eq!(applied.effort, effort.map(LaunchEffortValue::from));
            }
            let without_catalog = context(&[], &[], false);
            let refusal =
                apply_template(&state, &template("saved", fields), &without_catalog).unwrap_err();
            assert_eq!(
                refusal.field, "model",
                "{} must come from the catalog",
                model.id
            );
        }
    }

    /// Catalog recognition of an older ID must preserve an existing explicit
    /// custom-model template on another harness, including its original spelling.
    #[test]
    fn a_saved_template_keeps_an_older_id_as_an_explicit_custom_model() {
        let catalog = [LaunchCatalogModel {
            id: "gpt-6-astra".into(),
            family: "astra".into(),
            latest: false,
            harness: LaunchHarness::Codex,
            efforts: vec![LaunchEffort::Low],
        }];
        let fields = TemplateFields {
            agent: Some(LaunchHarness::Claude),
            model: Some(Some("gpt-6-astra".into())),
            ..TemplateFields::default()
        };
        let applied = apply_template(
            &LauncherState::default(),
            &template("saved", fields),
            &context(&catalog, &[], false),
        )
        .unwrap();
        assert_eq!(applied.harness, Some(LaunchHarness::Claude));
        assert_eq!(applied.model.as_deref(), Some("gpt-6-astra"));
        assert_eq!(applied.model_owner, Some(LaunchHarness::Claude));
    }

    /// A rename must carry the same edits as a save (R-TQZ9Q). Losing an
    /// explicit reset would silently change how the template applies.
    #[test]
    fn template_rename_is_strict_and_preserves_all_three_field_states() {
        use serde_json::json;

        for fields in [json!({}), json!({"model":null}), json!({"model":"custom"})] {
            let mut body = json!({"from":"old","to":"new","fields":fields});
            let request: RenameTemplateRequest = serde_json::from_value(body.clone()).unwrap();
            assert_eq!(serde_json::to_value(request).unwrap(), body);
            body["unexpected"] = json!(true);
            assert!(serde_json::from_value::<RenameTemplateRequest>(body).is_err());
        }
    }

    /// Spec: a template's stored JSON distinguishes a field left out from a
    /// field set to `null`, and an unknown field is refused.
    ///
    /// Why: the helm stores templates as this JSON, so the distinction must
    /// survive storage; and a misspelled field silently ignored would apply a
    /// template that does less than its author wrote.
    #[test]
    fn template_json_keeps_absent_and_null_apart_and_refuses_unknown_fields() {
        let left_out: TemplateFields = serde_json::from_str("{}").unwrap();
        assert_eq!(left_out.model, None);
        let reset: TemplateFields = serde_json::from_str(r#"{"model":null}"#).unwrap();
        assert_eq!(reset.model, Some(None));
        assert_eq!(serde_json::to_string(&reset).unwrap(), r#"{"model":null}"#);
        let set: TemplateFields = serde_json::from_str(
            r#"{"kind":"command","command":"sh","destination":{"github":"o/r"}}"#,
        )
        .unwrap();
        assert_eq!(set.kind, Some(LauncherKind::Command));
        assert_eq!(
            set.destination,
            Some(TemplateDestination::Github("o/r".into()))
        );
        assert!(serde_json::from_str::<TemplateFields>(r#"{"modle":"x"}"#).is_err());
    }

    /// Spec: the helm stores a template only with a usable name (non-empty,
    /// bounded, no surrounding spaces or control characters) and bounded
    /// fields.
    ///
    /// Why: names are what `tl:name` and `--template` match exactly, so one
    /// with an invisible difference could never be typed; and the fields are
    /// applied into a create, which is held to 64 KiB.
    #[test]
    fn a_template_needs_a_usable_name_and_bounded_fields() {
        let named = |name: &str| template(name, TemplateFields::default());
        assert!(check_template_shape(&named("my-codex")).is_ok());
        for bad in [
            "",
            " padded",
            "line\nbreak",
            &"x".repeat(TEMPLATE_NAME_CAP + 1),
        ] {
            assert!(check_template_shape(&named(bad)).is_err(), "{bad:?}");
        }
        let huge = template(
            "huge",
            TemplateFields {
                command: Some("x".repeat(TEMPLATE_FIELDS_CAP)),
                ..TemplateFields::default()
            },
        );
        assert!(check_template_shape(&huge).is_err());
    }

    /// New names form individual quick-launch words, so Unicode spaces are
    /// refused too, and single path segments, so `/` and `\` are. The refusal
    /// must talk about the name: the UI channel's own refusal of an encoded
    /// separator only mentions a command path. The stored-shape rule must
    /// remain separate: old names holding any of these still need to save
    /// unchanged and be recreated by delete undo (R-G1759).
    #[test]
    fn new_template_names_are_words_without_rejecting_stored_names() {
        for name in [
            "my project",
            "my\u{a0}project",
            "my\u{2003}project",
            "tab\tname",
        ] {
            assert!(super::check_new_template_name(name).is_err(), "{name:?}");
        }
        for name in ["web/api", "web\\api", "/", "\\"] {
            assert_eq!(
                super::check_new_template_name(name),
                Err("a new template name cannot contain / or \\".into()),
                "{name:?}"
            );
        }
        assert!(super::check_new_template_name("my-project").is_ok());
        for stored in ["my project", "web/api", "web\\api"] {
            assert!(
                check_template_shape(&template(stored, TemplateFields::default())).is_ok(),
                "{stored:?}"
            );
        }
    }

    /// Dot path segments cannot survive template request URL normalization.
    /// Refuse those exact names at save validation; three dots is an ordinary
    /// name and must not be rejected by an overbroad dot-only rule.
    #[test]
    fn template_names_refuse_url_navigation_segments() {
        for name in [".", ".."] {
            assert_eq!(
                check_template_shape(&template(name, TemplateFields::default())),
                Err("a template name cannot be . or ..".into())
            );
        }
        for name in ["...", "a.b", ".hidden"] {
            assert!(check_template_shape(&template(name, TemplateFields::default())).is_ok());
        }
    }

    /// Single-line editors cannot preserve hidden command characters. Every
    /// save uses this refusal, naming the affected field; absent and reset
    /// commands, ordinary Unicode and quoted shell arguments remain valid.
    #[test]
    fn template_commands_refuse_controls_and_invisible_formatting() {
        for bad in [
            "echo a\nb",
            "echo\targument",
            "echo \u{200B}hidden",
            "echo \u{202E}reverse",
        ] {
            for (field, fields) in [
                (
                    "launch command",
                    TemplateFields {
                        command: Some(bad.into()),
                        ..Default::default()
                    },
                ),
                (
                    "resume command",
                    TemplateFields {
                        resume_command: Some(Some(bad.into())),
                        ..Default::default()
                    },
                ),
            ] {
                let refusal = check_template_shape(&template("unsafe", fields)).unwrap_err();
                assert!(refusal.contains(field), "{refusal}");
                assert!(
                    refusal.contains("control or invisible formatting"),
                    "{refusal}"
                );
            }
        }
        for fields in [
            TemplateFields::default(),
            TemplateFields {
                resume_command: Some(None),
                ..Default::default()
            },
            TemplateFields {
                command: Some("echo '世界 ❤️'".into()),
                resume_command: Some(Some("tool --resume {conversation}".into())),
                ..Default::default()
            },
        ] {
            check_template_shape(&template("ordinary", fields)).unwrap();
        }
    }

    /// The editor spells out more characters than a save refuses (R-MHSFN, R-99X1Y): a selector outside an emoji is
    /// shown escaped but allowed. If this check followed what is shown, a template saved with one could no longer be
    /// saved after an unrelated edit.
    ///
    /// Specified: a template whose name, session name, launch command and resume command each hold a selector that
    /// belongs to no emoji passes the check.
    #[test]
    fn a_selector_outside_an_emoji_is_no_reason_to_refuse_a_template() {
        for selector in ['\u{fe0f}', '\u{fe0e}', '\u{180b}'] {
            let text = format!("a{selector}b");
            assert!(crate::text::needs_spelling_out(&text), "premise: {text:?}");
            let fields = TemplateFields {
                name: Some(text.clone()),
                command: Some(format!("tool {text}")),
                resume_command: Some(Some(format!("tool {text} --resume {{conversation}}"))),
                ..Default::default()
            };
            assert_eq!(
                check_template_shape(&template(&text, fields)),
                Ok(()),
                "{text:?}"
            );
        }
    }

    /// Every template writer shares this check. A placeholder's quoting and
    /// joining can be judged on either command alone, even for a partial template.
    #[test]
    fn template_save_checks_placeholder_placement_in_both_commands() {
        for (word, valid) in [("{cwd}", true), ("'{cwd}'", false), ("--dir={cwd}", false)] {
            for (field, fields) in [
                (
                    "launch command",
                    TemplateFields {
                        command: Some(format!("tool {word}")),
                        ..Default::default()
                    },
                ),
                (
                    "resume command",
                    TemplateFields {
                        resume_command: Some(Some(format!("tool {word}"))),
                        ..Default::default()
                    },
                ),
            ] {
                let result = check_template_shape(&template("partial", fields));
                if valid {
                    assert_eq!(result, Ok(()), "{field}: {word}");
                } else {
                    let refusal = result.unwrap_err();
                    assert!(
                        refusal.starts_with(field) && refusal.contains("{cwd}"),
                        "{refusal}"
                    );
                }
            }
        }
        // These rules depend on where the completed launch uses the command.
        check_template_shape(&template(
            "partial",
            TemplateFields {
                command: Some("tool {farhelm_args} {conversation}".into()),
                resume_command: Some(Some("tool {cwd}".into())),
                ..Default::default()
            },
        ))
        .unwrap();
    }

    /// A saved session name is relayed into a single-line launcher field.
    /// Save refuses characters that the field cannot show faithfully,
    /// including a joiner inside emoji; existing templates still apply with
    /// their original bytes until the user repairs the name and saves again.
    #[test]
    fn template_session_names_refuse_hidden_characters_only_when_saved() {
        for name in [
            "line\nbreak",
            "hidden\u{200B}name",
            "reverse\u{202E}",
            "👩\u{200D}👩\u{200D}👧",
        ] {
            let legacy = template(
                "name",
                TemplateFields {
                    name: Some(name.into()),
                    ..Default::default()
                },
            );
            assert_eq!(check_template_shape(&legacy), Err("a template's session name cannot contain control or invisible formatting characters".into()));
            let applied = apply_template(
                &LauncherState::default(),
                &legacy,
                &context(&[], &[], false),
            )
            .unwrap();
            assert_eq!(applied.name.as_deref(), Some(name));
        }
        for name in [None, Some(""), Some("世界 ❤️"), Some("literal \\u{200B}")] {
            check_template_shape(&template(
                "name",
                TemplateFields {
                    name: name.map(str::to_owned),
                    ..Default::default()
                },
            ))
            .unwrap();
        }
    }

    /// The new save rule must not retroactively disable stored templates.
    /// Applying a legacy multiline command preserves its bytes; attempting
    /// to save any edit still refuses until that command is repaired.
    #[test]
    fn legacy_template_commands_still_apply_but_cannot_be_saved() {
        let legacy = template(
            "legacy",
            TemplateFields {
                kind: Some(LauncherKind::Command),
                command: Some("echo 'first\nsecond'".into()),
                ..Default::default()
            },
        );
        assert!(check_template_shape(&legacy).is_err());
        let applied = apply_template(
            &LauncherState::default(),
            &legacy,
            &context(&[], &[], false),
        )
        .unwrap();
        assert_eq!(applied.command, "echo 'first\nsecond'");
    }

    /// A direct integration borrows the terminal agent's catalog (R-TZYXB, R-CYK8Y).
    /// Switching to it keeps the model and effort. A saved template with just
    /// that model must still launch the terminal agent without ambiguity.
    #[test]
    fn a_direct_variant_shares_its_drivers_models_without_owning_them() {
        for (terminal, direct, model, family) in [
            (
                LaunchHarness::Claude,
                LaunchHarness::ClaudeDirect,
                "claude-opus-5-6",
                "opus",
            ),
            (
                LaunchHarness::Antigravity,
                LaunchHarness::AntigravityAcp,
                "gemini-4-neon",
                "neon",
            ),
            (
                LaunchHarness::Codex,
                LaunchHarness::CodexDirect,
                "gpt-6-luna",
                "luna",
            ),
        ] {
            let catalog = vec![LaunchCatalogModel {
                id: model.into(),
                family: family.into(),
                latest: true,
                harness: terminal,
                efforts: vec![LaunchEffort::Low, LaunchEffort::High],
            }];
            assert_eq!(
                compatible_efforts(direct, Some(model), &catalog),
                vec![LaunchEffort::Low, LaunchEffort::High]
            );
            let tui = LaunchSelection {
                harness: terminal,
                model: Some(model.into()),
                effort: Some(LaunchEffort::High.into()),
                permissions: None,
                guarded_reviewer: None,
                permission_flags: None,
                wrapper_prefix: None,
                container: None,
                custom_agent: None,
                workspace_trust: None,
            };
            let (selected, owner) =
                reconcile_harness_selection(tui, Some(terminal), direct, &catalog);
            assert_eq!(selected.harness, direct);
            assert_eq!(selected.model.as_deref(), Some(model));
            assert_eq!(selected.effort, Some(LaunchEffort::High.into()));
            assert_eq!(owner, Some(direct));

            let ctx = context(&catalog, &[], false);
            let saved = template(
                family,
                TemplateFields {
                    model: Some(Some(model.into())),
                    ..TemplateFields::default()
                },
            );
            let applied = apply_template(&LauncherState::default(), &saved, &ctx).unwrap();
            assert_eq!(applied.harness, Some(terminal));
        }
    }

    /// Why: R-TZYXB says a model survives a switch between an agent type that borrows a catalog and its lender
    /// (Antigravity's two agent types), and a custom model id is as much the CLI's model as a catalog one; clearing it
    /// on the switch would silently drop a model the user typed. Specified: a custom id typed on Antigravity (TUI)
    /// survives the switch to Antigravity (Farhelm) and back, owned by whichever type holds it, while the same id typed
    /// on an unrelated agent type is still cleared when moving to Antigravity (Farhelm).
    #[test]
    fn a_custom_model_survives_switching_between_a_direct_variant_and_its_driver() {
        let catalog = vec![LaunchCatalogModel {
            id: "gemini-4-neon".into(),
            family: "neon".into(),
            latest: true,
            harness: LaunchHarness::Antigravity,
            efforts: vec![LaunchEffort::Low, LaunchEffort::High],
        }];
        let selection = |harness| LaunchSelection {
            harness,
            model: Some("gemini-preview-x".into()),
            effort: None,
            permissions: None,
            guarded_reviewer: None,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            custom_agent: None,
            workspace_trust: None,
        };
        assert!(
            !catalog.iter().any(|row| row.id == "gemini-preview-x"),
            "the premise: the model is a custom id"
        );
        let (acp, owner) = reconcile_harness_selection(
            selection(LaunchHarness::Antigravity),
            Some(LaunchHarness::Antigravity),
            LaunchHarness::AntigravityAcp,
            &catalog,
        );
        assert_eq!(acp.model.as_deref(), Some("gemini-preview-x"));
        assert_eq!(owner, Some(LaunchHarness::AntigravityAcp));
        let (tui, owner) =
            reconcile_harness_selection(acp, owner, LaunchHarness::Antigravity, &catalog);
        assert_eq!(tui.harness, LaunchHarness::Antigravity);
        assert_eq!(tui.model.as_deref(), Some("gemini-preview-x"));
        assert_eq!(owner, Some(LaunchHarness::Antigravity));

        let (foreign, owner) = reconcile_harness_selection(
            selection(LaunchHarness::Codex),
            Some(LaunchHarness::Codex),
            LaunchHarness::AntigravityAcp,
            &catalog,
        );
        assert_eq!(foreign.model, None);
        assert_eq!(owner, None);
    }

    /// Why: a command launch cannot declare a directly integrated agent (Farhelm would have to speak the agent's
    /// protocol to whatever the user's command starts), and a template must not leave the Command tab in a state the
    /// create would then refuse (R-Q9RWS). Specified: a Command-kind template declaring Antigravity (Farhelm) is
    /// refused on the agent type field. The CLI gets the value it accepts, with no desktop navigation advice.
    #[test]
    fn a_command_template_cannot_declare_a_direct_agent() {
        let catalog = catalog();
        let ctx = context(&catalog, &[], false);
        let declared = template(
            "acp-command",
            TemplateFields {
                kind: Some(LauncherKind::Command),
                agent: Some(LaunchHarness::AntigravityAcp),
                ..TemplateFields::default()
            },
        );
        let refusal = apply_template(&LauncherState::default(), &declared, &ctx).unwrap_err();
        assert_eq!(refusal.field, "agent type");
        assert_eq!(
            refusal.to_string(),
            "Template \"acp-command\" was not applied. Agent type: A command launch cannot declare antigravity-acp."
        );
    }

    /// Why: the save check used to accept a command template declaring a shell or a directly integrated agent, so the
    /// GUI, `PUT /api/templates` and `farhelm agent template` all stored templates that application refuses on every
    /// use (R-MDN9D). Specified: with an explicit Command switch, or with no switch but a command field set, declaring
    /// Bash, Zsh or Antigravity (Farhelm) fails the save and application checks on the agent type.
    /// The same agent on the Agent switch, or with no switch and no command field, still saves, and so does a command
    /// template declaring an agent a command may declare.
    #[test]
    fn the_save_check_refuses_what_a_command_template_cannot_declare() {
        let catalog = catalog();
        let ctx = context(&catalog, &[], false);
        let command_side = [
            TemplateFields {
                kind: Some(LauncherKind::Command),
                ..TemplateFields::default()
            },
            TemplateFields {
                command: Some("agy {farhelm_args}".into()),
                ..TemplateFields::default()
            },
            TemplateFields {
                yolo: Some(true),
                ..TemplateFields::default()
            },
            TemplateFields {
                resume_command: Some(None),
                ..TemplateFields::default()
            },
        ];
        for agent in [
            LaunchHarness::Bash,
            LaunchHarness::Zsh,
            LaunchHarness::AntigravityAcp,
        ] {
            for fields in &command_side {
                let fields = TemplateFields {
                    agent: Some(agent),
                    ..fields.clone()
                };
                let saved = template("undeclarable", fields.clone());
                let reason = command_agent_refusal(agent).unwrap();
                assert_eq!(
                    check_template_shape(&saved),
                    Err(format!("agent type: {reason}")),
                    "{fields:?}"
                );
                // Application leaves the wording to the caller.
                let command_tab = LauncherState {
                    kind: Some(LauncherKind::Command),
                    ..LauncherState::default()
                };
                let refusal = apply_template(&command_tab, &saved, &ctx).unwrap_err();
                assert_eq!(
                    (refusal.field, refusal.reason),
                    ("agent type", TemplateRefusalReason::CommandAgent(agent))
                );
            }
            for kind in [Some(LauncherKind::Agent), None] {
                let fields = TemplateFields {
                    kind,
                    agent: Some(agent),
                    ..TemplateFields::default()
                };
                assert_eq!(
                    check_template_shape(&template("agent-side", fields)),
                    Ok(())
                );
            }
        }
        // An agent a command may declare keeps saving on a command template.
        for agent in [LaunchHarness::Codex, LaunchHarness::Antigravity] {
            assert_eq!(command_agent_refusal(agent), None);
            let fields = TemplateFields {
                kind: Some(LauncherKind::Command),
                agent: Some(agent),
                command: Some("agent {farhelm_args}".into()),
                ..TemplateFields::default()
            };
            assert_eq!(check_template_shape(&template("declared", fields)), Ok(()));
        }
    }
}

impl TemplateFields {
    /// Normalize old recipe-only templates without rewriting stored definitions
    /// during a read. Applicability rejects conflicting placement fields first.
    pub fn launch_target(&self) -> Option<crate::LaunchTarget> {
        self.target.clone().or_else(|| {
            self.recipe
                .as_ref()
                .map(|recipe| crate::LaunchTarget::Environment {
                    recipe: recipe.clone(),
                    place: crate::Place::TensorlakeAccount,
                })
        })
    }
}

#[cfg(test)]
mod environment_target_tests {
    use super::*;
    use crate::{LaunchTarget, Place};

    /// An unavailable recipe and a removed host both fail on the host
    /// field. Report the recipe first and keep its name separate so the
    /// app can explain an unreadable catalog at this same point.
    #[test]
    fn missing_recipe_precedes_missing_place_and_keeps_its_name() {
        let template = LaunchTemplate {
            name: "work".into(),
            fields: TemplateFields {
                target: Some(LaunchTarget::Environment {
                    recipe: "dev".into(),
                    place: Place::PodmanHost(7),
                }),
                ..Default::default()
            },
        };
        let context = TemplateContext {
            catalog: &[],
            known_hosts: &[],
            known_recipes: &[],
            known_places: &[],
            host_fixed: false,
        };
        let refusal = apply_template(&LauncherState::default(), &template, &context).unwrap_err();
        assert_eq!(refusal.field, "host");
        assert_eq!(
            refusal.reason,
            TemplateRefusalReason::MissingRecipe("dev".into())
        );
        assert_eq!(
            refusal.to_string(),
            "Template \"work\" was not applied. Host: Recipe \"dev\" is unavailable."
        );
    }

    /// Templates must retain the full place and refuse removed places atomically;
    /// otherwise quick launch could create a machine on an unintended host.
    #[test]
    fn environment_templates_keep_place_and_reject_missing_place() {
        let recipes = vec!["dev".to_string()];
        let places = vec![Place::PodmanHost(7)];
        let context = TemplateContext {
            catalog: &[],
            known_hosts: &[],
            known_recipes: &recipes,
            known_places: &places,
            host_fixed: false,
        };
        let target = LaunchTarget::Environment {
            recipe: "dev".into(),
            place: Place::PodmanHost(7),
        };
        let template = LaunchTemplate {
            name: "container".into(),
            fields: TemplateFields {
                target: Some(target.clone()),
                ..Default::default()
            },
        };
        let original = LauncherState::default();
        let applied = apply_template(&original, &template, &context).unwrap();
        assert_eq!(applied.target, Some(target));
        assert_eq!(
            applied.destination,
            Some(TemplateDestination::Folder("~".into()))
        );
        assert!(
            apply_template(
                &original,
                &template,
                &TemplateContext {
                    known_places: &[],
                    ..context
                }
            )
            .is_err()
        );
        assert_eq!(original.target, None);
    }

    /// An account place counts only when the caller lists it, exactly like a
    /// host's (R-Q9RWS). It used to pass unlisted, which let a caller's list
    /// be incomplete without anyone noticing. Specified: a template for the
    /// Tensorlake account, spelled as a target or as an old recipe alone, is
    /// refused at its host field while only a container host is listed, and
    /// applied once the account is.
    #[test]
    fn a_template_for_the_account_needs_it_listed() {
        let recipes = vec!["dev".to_string()];
        let target = LaunchTarget::Environment {
            recipe: "dev".into(),
            place: Place::TensorlakeAccount,
        };
        for fields in [
            TemplateFields {
                target: Some(target.clone()),
                ..Default::default()
            },
            TemplateFields {
                recipe: Some("dev".into()),
                ..Default::default()
            },
        ] {
            let template = LaunchTemplate {
                name: "sandbox".into(),
                fields,
            };
            let apply = |known_places: &[Place]| {
                apply_template(
                    &LauncherState::default(),
                    &template,
                    &TemplateContext {
                        catalog: &[],
                        known_hosts: &[],
                        known_recipes: &recipes,
                        known_places,
                        host_fixed: false,
                    },
                )
            };
            let refusal = apply(&[Place::PodmanHost(7)]).unwrap_err();
            assert_eq!(
                (refusal.field, refusal.reason),
                (
                    "host",
                    TemplateRefusalReason::MissingPlace(Place::TensorlakeAccount)
                )
            );
            assert_eq!(
                apply(&Place::all(&[7])).unwrap().target,
                Some(target.clone())
            );
        }
    }

    /// Old stored definitions keep their cloud meaning; adding a container place
    /// cannot reinterpret a recipe-only template as a container launch.
    #[test]
    fn legacy_recipe_is_tensorlake_and_conflicting_targets_refuse() {
        let fields: TemplateFields =
            serde_json::from_value(serde_json::json!({"recipe":"dev"})).unwrap();
        assert_eq!(
            fields.launch_target(),
            Some(LaunchTarget::Environment {
                recipe: "dev".into(),
                place: Place::TensorlakeAccount
            })
        );
        let recipes = vec!["dev".to_string()];
        let context = TemplateContext {
            catalog: &[],
            known_hosts: &[],
            known_recipes: &recipes,
            // Listed, so that only the conflicting host can refuse it.
            known_places: &Place::all(&[]),
            host_fixed: false,
        };
        let template = LaunchTemplate {
            name: "conflict".into(),
            fields: TemplateFields {
                host: Some("old-install".into()),
                ..fields
            },
        };
        assert!(apply_template(&LauncherState::default(), &template, &context).is_err());
    }
}
