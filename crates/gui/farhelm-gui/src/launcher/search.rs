//! The launcher's composer search, without its view: what a query means, which result rows it offers in which order,
//! which row is preselected, and what the results area says when there are none. Plain functions of the draft's
//! values, tested without a window; the rows' words are [`HostSentence`]s only so host values stay escaped.
//!
//! `CONTRACT/launcher-composer.md` (the launch-composer search) and R-R5P4D (the `gh:` label). Ported
//! from the old app's `launch_composer.rs` (`scoped_query`, `search_results`, `name_host_search_results`,
//! `finish_search_results`, `empty_search_message`, `default_search_index`, `grouped_search_results`) at reference
//! commit `24bc0580`. Here's the TLDR:
//!
//! - **One choice at a time.** A query offers rows, and accepting one makes one change
//!   and clears the box, so a whole setup is built word, Enter, word, Enter. A spaced phrase (`smart approve`) is
//!   matched whole, except under `recent:` where separate words can describe different parts of one setup.
//! - **Labels.** Only the first colon can end a label, and only the known labels count, case-insensitively: `name:`,
//!   `host:`, `harness:`, `model:`, `effort:`, `perms:`, `folder:`, `recent:`, `gh:` and `tl:`. Anything else before
//!   the first colon leaves the whole query unlabelled, so `vendor:model:v2` still finds that model.
//! - **A chosen harness scopes.** Models and efforts follow the draft's agent type; before one is chosen only YOLO and
//!   Guarded are offered as permissions, and only on the Agent tab. Effort and permission words with no harness say
//!   "Choose an agent first" rather than becoming a session name. An agent type Farhelm no longer offers counts as
//!   none for every word, because nobody can launch it (R-5N5HH, R-6HS4Y), except that YOLO and Guarded are held back
//!   while its saved Custom flags are shown (R-P2C21). A shell counts as none for agent and model words only: it takes
//!   no permission or effort (R-8TXJ4), so those words must not put one on its draft.
//! - **The name fallback.** Unlabelled text that matched nothing else offers "Set session name", so typing a name and
//!   pressing Enter names the session. An effort word is held back from it while the chosen agent's efforts are not
//!   known yet (R-PZ31S): the user means the effort, and the results say why it is not there.
//!
//! - **Templates** are offered only under `tl:` (`tl:` alone lists them all), from the templates' own rows
//!   (`crate::templates::rows`, which the quick switcher and the Cmd+J list share), matched by their rule.
//!
//! Every row is a draft choice the view applies through the draft's own edit methods, the same ones a hand edit uses
//! (a template row through the templates' application path); this module only builds rows. The group order is the old
//! one, with the one exception that [`Group`] names.
//! - **From the launch history** (`super::view::history`'s reads of the chosen host's and of the helm's new
//!   environments): saved folders, the host's alone, offered after a typed path's "Use this path"; whole recent setups,
//!   in history order without the strip's availability sort, limit or draft filter (R-Z9J65), each naming where
//!   it ran; and models from past launches outside the current catalog suggestions, each with the agent type it ran
//!   with. Older known models get their own group.
//!
//! - **Repositories** are offered only under `gh:`: the choices the managed-checkout destination gives the query
//!   (`super::view::checkout`'s `repository_choices`, handed in by the view), so a valid typed `owner/repo` is always
//!   the first row. Matching repositories from the helm-wide launch history follow, in recency order. Taking one
//!   makes the destination a managed checkout of that repository, as the repository field's pick does.

use farhelm_helm_client::Collections;
use farhelm_proto::launcher::{
    EFFORT_ORDER, LaunchCatalogModel, compatible_efforts, is_catalog_family_word,
};
use farhelm_proto::session_requests::{LaunchHistoryEntry, LaunchHistoryReply};
use farhelm_proto::ui_channel::HostView;
use farhelm_proto::{GithubRepo, LaunchEffort, LaunchHarness, LaunchPermission, ProviderKind};
use gpui::{ElementId, SharedString};

use super::draft::{Tab, harness_label, joined, repo_identifier};
use super::model::OLDER_MODELS;
use super::recents::{
    RecentFilter, destination_label, placement, ranked, retired_setup, selection_summary,
};
use super::view::{HostLabel, host_name_with_phase};
use super::words::{
    EXPERIMENTAL_BADGE, EXPERIMENTAL_HINT, HARNESS_SEARCH_ORDER, guarded_permission_help,
};
use crate::environment_ui::ProviderUi;
use crate::host_text::{HostSentence, HostText};
use crate::permission::words::{
    DEFAULT_EFFORT_HELP, DEFAULT_EFFORT_WORD, effort_label, effort_word, launch_effort_label,
    permission_tooltip,
};
use crate::session_list::abbreviate_home;
use crate::templates::rows::{self as template_rows, Row as TemplateRow};

// ---------------------------------------------------------------------------------------------------------------------
// The query
// ---------------------------------------------------------------------------------------------------------------------

/// Which kind of row a query asks for: every kind, or one label's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    All,
    Name,
    Host,
    Harness,
    Model,
    Effort,
    Perms,
    Folder,
    Recent,
    Github,
    Templates,
}

/// The query's scope and the value to match: the text after a known label, trimmed, or the whole trimmed query.
pub fn scoped(query: &str) -> (Scope, &str) {
    let query = query.trim();
    let Some((label, value)) = query.split_once(':') else {
        return (Scope::All, query);
    };
    let scope = [
        ("name", Scope::Name),
        ("host", Scope::Host),
        ("harness", Scope::Harness),
        ("model", Scope::Model),
        ("effort", Scope::Effort),
        ("perms", Scope::Perms),
        ("folder", Scope::Folder),
        ("recent", Scope::Recent),
        ("gh", Scope::Github),
        ("tl", Scope::Templates),
    ]
    .into_iter()
    .find(|(word, _)| label.eq_ignore_ascii_case(word))
    .map(|(_, scope)| scope);
    match scope {
        Some(scope) => (scope, value.trim()),
        None => (Scope::All, query),
    }
}

/// Whether `value` is an effort's whole word, in any case. "Default" is not among them: it names no effort of the list.
fn is_effort_word(value: &str) -> bool {
    EFFORT_ORDER
        .iter()
        .any(|effort| value.eq_ignore_ascii_case(&effort_word(Some(*effort))))
}

/// Whether the query asks for an effort that only the model list could offer, and the list is not there: the Agent
/// tab's `harness` is a built-in agent type with efforts, and `value` is an effort word or stands under `effort:`.
/// Which efforts the agent offers is not guessed; the results say that they are loading, or that the read failed
/// (R-PZ31S). A custom agent's efforts do not come from the list.
fn effort_waits_for_catalog(
    scope: Scope,
    value: &str,
    harness: Option<LaunchHarness>,
    inputs: &Inputs<'_>,
) -> bool {
    inputs.catalog.is_none()
        && harness.is_some_and(|harness| harness.offers_effort() && !harness.uses_custom_catalog())
        && match scope {
            Scope::Effort => true,
            Scope::All => is_effort_word(value),
            _ => false,
        }
}

/// Whether `value` is a word that only makes sense once an agent type is chosen, asked on the Agent tab with none
/// chosen, or with one Farhelm no longer offers, which counts as none (R-6HS4Y): an effort or permission label, or one
/// of their bare words (whole words only, so a name like "highway" stays a name). A shell does not count as none here.
/// The words are the rows' own search words, so an effort added to the shared list is covered too.
fn needs_harness(scope: Scope, value: &str, agent_without_harness: bool) -> bool {
    if !agent_without_harness {
        return false;
    }
    match scope {
        Scope::Effort | Scope::Perms => true,
        Scope::All => {
            value.eq_ignore_ascii_case(DEFAULT_EFFORT_WORD)
                || is_effort_word(value)
                || SearchPermission::ALL
                    .iter()
                    .any(|permission| value.eq_ignore_ascii_case(permission.word()))
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Rows
// ---------------------------------------------------------------------------------------------------------------------

/// A launch permission ordered and named for search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchPermission {
    Yolo,
    Guarded,
    Custom,
    Approve,
    SmartApprove,
    Chat,
}

impl SearchPermission {
    /// In the old search's candidate order.
    const ALL: [SearchPermission; 6] = [
        SearchPermission::Yolo,
        SearchPermission::Guarded,
        SearchPermission::Custom,
        SearchPermission::Approve,
        SearchPermission::SmartApprove,
        SearchPermission::Chat,
    ];

    /// The permission that choosing the result writes to the draft.
    pub const fn permission(self) -> LaunchPermission {
        match self {
            SearchPermission::Yolo => LaunchPermission::Yolo,
            SearchPermission::Guarded => LaunchPermission::Guarded,
            SearchPermission::Custom => LaunchPermission::Custom,
            SearchPermission::Approve => LaunchPermission::Approve,
            SearchPermission::SmartApprove => LaunchPermission::SmartApprove,
            SearchPermission::Chat => LaunchPermission::Chat,
        }
    }

    /// The word a query matches it by.
    const fn word(self) -> &'static str {
        match self {
            SearchPermission::Yolo => "yolo",
            SearchPermission::Guarded => "guarded",
            SearchPermission::Custom => "custom",
            SearchPermission::Approve => "approve",
            SearchPermission::SmartApprove => "smart approve",
            SearchPermission::Chat => "chat",
        }
    }

    /// The row's visible words after "Permissions: ".
    const fn label(self) -> &'static str {
        match self {
            SearchPermission::Yolo => "YOLO",
            SearchPermission::Guarded => "Guarded",
            SearchPermission::Custom => "Custom",
            SearchPermission::Approve => "Approve",
            SearchPermission::SmartApprove => "Smart approve",
            SearchPermission::Chat => "Chat",
        }
    }

    /// Whether `harness` offers this choice; with no harness, only YOLO and Guarded, the two a draft can hold before an
    /// agent type is chosen. [`search`] passes `None` for an agent type no longer offered.
    fn offered_by(self, harness: Option<LaunchHarness>) -> bool {
        match harness {
            None => matches!(self, SearchPermission::Yolo | SearchPermission::Guarded),
            Some(harness) => harness.offers_permission(self.permission()),
        }
    }
}

/// One result row: a single draft choice.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    /// Set the session name to this text.
    Name(String),
    /// Run on this host (registry id). `label` is the name the host list shows (with its phase while not connected);
    /// `name` is the helm's name for it, which an exact query preselects it by.
    Host {
        id: i64,
        name: String,
        label: HostLabel,
    },
    /// A provider, resolved to a live target only when the user picks it.
    NewEnvironment(ProviderKind),
    Harness(LaunchHarness),
    /// A registration's ID selects it even after the display name changes.
    CustomAgent {
        id: String,
        label: HostText,
    },
    /// Apply the template of this name (as stored: host text).
    Template(String),
    /// A catalog model, with the agent type that owns it: choosing it chooses that agent type too.
    Model {
        id: String,
        harness: LaunchHarness,
        latest: bool,
    },
    /// A model from a past launch outside the current suggestions. Keep the spelling and agent it ran with.
    HistoryModel {
        id: String,
        harness: LaunchHarness,
    },
    /// An effort, or the agent's default (`None`).
    Effort(Option<LaunchEffort>),
    Permission(SearchPermission),
    /// Use the typed path as the folder.
    UsePath(String),
    /// Use the typed path as the folder and list the folders under it on the host (`super::view::browse`).
    BrowsePath(String),
    /// A folder an earlier launch on this host started in, as the user typed it then.
    Folder(String),
    /// A whole earlier setup, from the chosen host's history or the helm's of new environments, with where it ran as
    /// the row names it (`super::recents::placement`).
    Recent {
        entry: Box<LaunchHistoryEntry>,
        placement: HostLabel,
    },
    /// Start in a managed checkout of this repository (only under `gh:`).
    Github(GithubRepo),
}

/// Whether the stored template named `name` runs an experimental integration: it sets a built-in agent type that
/// `LaunchHarness::is_experimental` marks, and no registered agent, whose name its summary shows instead
/// (`crate::templates::summary::parts`). A name the store no longer holds is not marked.
pub(super) fn experimental_template(name: &str, collections: &Collections) -> bool {
    collections
        .get::<farhelm_proto::launcher::LaunchTemplate>(name)
        .is_some_and(|template| {
            !matches!(template.fields.custom_agent, Some(Some(_)))
                && template
                    .fields
                    .agent
                    .is_some_and(LaunchHarness::is_experimental)
        })
}

/// The usual display order, omitting empty groups. Agents found only in parentheses yield to editable folders
/// and to recent setups with a usable match beyond the agent suffix (R-EYQVX).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Names,
    Hosts,
    Harnesses,
    CustomAgents,
    Shells,
    Templates,
    Models,
    OlderModels,
    Efforts,
    Permissions,
    Folders,
    Repositories,
    RecentSetups,
}

impl Group {
    /// The group's heading and accessible name, the old app's.
    pub const fn label(self) -> &'static str {
        match self {
            Group::Names => "Session name",
            Group::Hosts => "Hosts",
            Group::Harnesses => "Agents",
            Group::CustomAgents => "Custom agents",
            Group::Shells => "Shells",
            Group::Templates => "Templates",
            Group::Models => "Models",
            Group::OlderModels => OLDER_MODELS,
            Group::Efforts => "Efforts",
            Group::Permissions => "Permissions",
            Group::Folders => "Folders",
            Group::Repositories => "GitHub repositories",
            Group::RecentSetups => "Recent setups",
        }
    }
}

impl Row {
    /// Which group the row is listed under.
    pub const fn group(&self) -> Group {
        match self {
            Row::Name(_) => Group::Names,
            Row::Host { .. } | Row::NewEnvironment(_) => Group::Hosts,
            Row::Harness(harness) if harness.is_shell() => Group::Shells,
            Row::Harness(_) => Group::Harnesses,
            Row::CustomAgent { .. } => Group::CustomAgents,
            Row::Template(_) => Group::Templates,
            Row::Model { latest: false, .. } => Group::OlderModels,
            Row::Model { latest: true, .. } | Row::HistoryModel { .. } => Group::Models,
            Row::Effort(_) => Group::Efforts,
            Row::Permission(_) => Group::Permissions,
            Row::UsePath(_) | Row::BrowsePath(_) | Row::Folder(_) => Group::Folders,
            Row::Recent { .. } => Group::RecentSetups,
            Row::Github(_) => Group::Repositories,
        }
    }

    /// The row's visible words, which are also its accessible name: "Set session name: " and the name, "Host: " and
    /// the host as the host list names it, "Model: " and the id, then " · " and its agent type. A model known only from
    /// a past launch also ends with " · past launch", so it is distinct from the same model in the catalog. The agent's
    /// name never goes in parentheses, because some agents' names end with one ("Antigravity (Farhelm)"). Host-supplied
    /// values are parts of the sentence, so they are drawn and named escaped.
    pub fn words(&self, id: impl Into<ElementId>, collections: &Collections) -> HostSentence {
        let sentence = HostSentence::new(id);
        match self {
            Row::Name(name) => sentence
                .text("Set session name: ")
                .host(&HostText::from_host(name.as_str())),
            Row::NewEnvironment(provider) => sentence.text(ProviderUi(*provider).segment()),
            Row::Host { label, .. } => label.append_to(sentence.text("Host: ")),
            Row::Harness(harness) => {
                let label = if harness.is_shell() { "Shell" } else { "Agent" };
                sentence.text(format!("{label}: {}", harness_label(*harness)))
            }
            Row::CustomAgent { id, label } => sentence
                .host(label)
                .text(" · ")
                .mono(&HostText::from_host(id.as_str())),
            Row::Template(name) => sentence
                .text("Template: ")
                .host(&HostText::from_host(name.as_str())),
            Row::Model { id, harness, .. } | Row::HistoryModel { id, harness } => {
                let suffix = if matches!(self, Row::HistoryModel { .. }) {
                    " · past launch"
                } else {
                    ""
                };
                sentence
                    .text("Model: ")
                    .host(&HostText::from_host(id.as_str()))
                    .text(format!(" · {}{suffix}", harness_label(*harness)))
            }
            Row::Effort(effort) => sentence.text(format!("Effort: {}", effort_label(*effort))),
            Row::Permission(permission) => {
                sentence.text(format!("Permissions: {}", permission.label()))
            }
            // A saved folder reads as a typed path does, as in the old launcher.
            Row::UsePath(path) | Row::Folder(path) => sentence
                .text("Use this path: ")
                .mono(&HostText::from_host(path.as_str())),
            Row::BrowsePath(path) => sentence
                .text("Browse this path: ")
                .mono(&HostText::from_host(path.as_str())),
            // The whole setup, as the old row's accessible name said it; the view draws it on two lines. Each
            // choice the user or host supplied (a custom model id, say) is a host part of its own (R-V21EK).
            Row::Recent { entry, placement } => selection_summary(
                placement
                    .append_to(
                        sentence
                            .text("Recent setup: ")
                            .host(&HostText::from_host(destination_label(entry)))
                            .text(" · "),
                    )
                    .text(" · "),
                &entry.selection,
                collections,
            ),
            Row::Github(repo) => sentence
                .text("Managed checkout: ")
                .host(&HostText::from_host(repo_identifier(repo))),
        }
    }

    /// Whether the row stands for an experimental integration, which its view marks with the amber badge after its
    /// words (R-X7A0R): an agent type row, a model row or a template row (choosing either chooses its agent type), or
    /// a recent setup that ran one. A recent setup or template of a registered agent never is: only built-in agent
    /// types are marked, by `LaunchHarness::is_experimental` alone (R-48XTJ). A template row is looked up by name in
    /// `collections`, as its view looks up its mark.
    pub fn experimental(&self, collections: &Collections) -> bool {
        match self {
            Row::Harness(harness)
            | Row::Model { harness, .. }
            | Row::HistoryModel { harness, .. } => harness.is_experimental(),
            Row::Recent { entry, .. } => super::recents::experimental_setup(&entry.selection),
            Row::Template(name) => experimental_template(name, collections),
            _ => false,
        }
    }

    /// The row's accessible name: its [`words`](Self::words), then " · Experimental" for a row whose view draws the
    /// badge, so a screen reader hears what the badge shows. A recent setup's words already say it, through the agent
    /// word of its summary (`super::recents::summary_without_wrapper`), so they are left as they are.
    pub fn label(&self, words: &HostSentence, collections: &Collections) -> SharedString {
        if self.experimental(collections) && !matches!(self, Row::Recent { .. }) {
            words
                .clone()
                .text(format!(" · {EXPERIMENTAL_BADGE}"))
                .accessible_name()
        } else {
            words.accessible_name()
        }
    }

    /// The row's hover help, the old app's (`search_result_tooltip`). A Guarded row explains the chosen agent's guarded
    /// mode, or says to choose an agent first; a name row repeats the name, escaped like the row itself.
    pub fn help(
        &self,
        harness: Option<LaunchHarness>,
        id: impl Into<ElementId>,
        collections: &Collections,
    ) -> HostSentence {
        let sentence = HostSentence::new(id);
        let words = match self {
            Row::Name(name) => {
                return sentence
                    .text("Use \"")
                    .host(&HostText::from_host(name.as_str()))
                    .text("\" as the session's name");
            }
            Row::NewEnvironment(provider) => ProviderUi(*provider).segment_help().to_owned(),
            Row::Host { .. } => "Run the session on this host".to_owned(),
            Row::Harness(harness) if harness.is_shell() => {
                format!("Start a {} shell", harness_label(*harness))
            }
            // An experimental integration's row explains its badge, as its chip does (R-4J7VJ).
            Row::Harness(harness) if harness.is_experimental() => {
                format!("Use this agent for the session. {EXPERIMENTAL_HINT}")
            }
            Row::Harness(_) => "Use this agent for the session".to_owned(),
            Row::CustomAgent { .. } => "Use this registered agent for the session".to_owned(),
            // A template or model of an experimental integration explains the badge its row carries, as the agent
            // type's row does.
            Row::Template(_) if self.experimental(collections) => {
                format!("Apply this template's settings. {EXPERIMENTAL_HINT}")
            }
            Row::Template(_) => "Apply this template's settings".to_owned(),
            Row::Model { .. } | Row::HistoryModel { .. } if self.experimental(collections) => {
                format!("Use this model for the session. {EXPERIMENTAL_HINT}")
            }
            Row::Model { .. } | Row::HistoryModel { .. } => {
                "Use this model for the session".to_owned()
            }
            Row::Effort(Some(_)) => "Use this reasoning effort for the session".to_owned(),
            Row::Effort(None) => DEFAULT_EFFORT_HELP.to_owned(),
            Row::Permission(permission) => match permission.permission() {
                LaunchPermission::Guarded => guarded_permission_help(harness),
                permission => permission_tooltip(permission).to_owned(),
            },
            Row::UsePath(_) | Row::Folder(_) => {
                "Use this folder: the session will start here".to_owned()
            }
            Row::BrowsePath(_) => "List the folders under this path".to_owned(),
            Row::Github(_) => "Start in a managed checkout of this repository".to_owned(),
            // The setup without its "Recent setup:" lead, as the old row's tooltip said it.
            Row::Recent { entry, placement } => {
                return selection_summary(
                    placement
                        .append_to(
                            sentence
                                .host(&HostText::from_host(destination_label(entry)))
                                .text(" · "),
                        )
                        .text(" · "),
                    &entry.selection,
                    collections,
                );
            }
        };
        sentence.text(words)
    }

    /// The primary word of this choice. Only after checking all groups for exact
    /// words does the search consider a product name or shell alias.
    fn exact_word(&self) -> Option<String> {
        match self {
            Row::Harness(harness) => Some(harness_word(*harness)),
            Row::CustomAgent { id, .. } => Some(id.clone()),
            // Unicode lowercasing, as template names are matched (`crate::templates::rows::matches`).
            Row::Template(name) => Some(name.to_lowercase()),
            Row::Model { id, .. } | Row::HistoryModel { id, .. } => Some(id.to_ascii_lowercase()),
            Row::Effort(effort) => Some(effort_word(*effort)),
            Row::Permission(permission) => Some(permission.word().to_owned()),
            Row::Host { name, .. } => Some(name.to_ascii_lowercase()),
            Row::Name(_)
            | Row::NewEnvironment(_)
            | Row::UsePath(_)
            | Row::BrowsePath(_)
            | Row::Folder(_)
            | Row::Recent { .. }
            | Row::Github(_) => None,
        }
    }
}

/// A harness's search word: its label, lowercased (`opencode`, not the protocol's `open_code`).
fn harness_word(harness: LaunchHarness) -> String {
    harness_label(harness).to_ascii_lowercase()
}

/// Only a whole alias should compete with a folder like farhelm or an effort like Minimal.
fn matches_alias(harness: LaunchHarness, lower: &str) -> bool {
    harness.display_name().eq_ignore_ascii_case(lower)
        || (harness.is_shell() && matches!(lower, "shell" | "terminal"))
}

/// Whether a lowercased query finds the agent's search word only in the parentheses at the end
/// (`farhelm` in "Antigravity (Farhelm)"). A setup matching only there tells us just as little
/// about the intended project as the agent itself.
///
/// Read from the name's shape, so that no agent has to be named here. A query that spans both parts, such as
/// `gravity (`, matches the name as well.
fn matches_only_in_parentheses(word: &str, lower: &str) -> bool {
    word.ends_with(')')
        && word
            .rfind('(')
            .map(|at| word.split_at(at))
            .is_some_and(|(name, suffix)| suffix.contains(lower) && !name.contains(lower))
}

/// A scoped query can describe one setup in any order. Use the raw fields behind the
/// summary, including the effective permission a launch would use if none was saved.
fn recent_matches(
    entry: &LaunchHistoryEntry,
    placement: &HostLabel,
    destination: &str,
    inputs: &Inputs<'_>,
    query: &str,
) -> bool {
    let selection = &entry.selection;
    let harness = selection.harness;
    let mut fields = vec![
        destination.to_owned(),
        abbreviate_home(destination),
        placement.search_text(),
        harness_label(harness).to_owned(),
        harness.display_name().to_owned(),
        joined(selection.wrapper_prefix.as_deref()),
    ];
    if let Some(id) = &selection.custom_agent {
        fields.push(id.clone());
        if let Some(agent) = inputs.custom_agents.iter().find(|agent| agent.id == *id) {
            fields.push(agent.display_name.clone());
        }
    }
    if selection.container.is_some() {
        fields.push("container".to_owned());
    }
    if harness.is_shell() {
        fields.push("shell".to_owned());
    } else {
        fields.push(selection.model.as_deref().unwrap_or("Default").to_owned());
        fields.push(launch_effort_label(selection.effort.as_ref()).to_owned());
        fields.push(super::recents::permission_value(selection).to_owned());
    }
    let text = fields.join(" ").to_lowercase();
    query.split_whitespace().all(|word| text.contains(word))
}

/// Whether `value` looks like a path, which offers "Use this path": it starts with `/`, `~` or `.`, or holds a `/`.
fn path_shaped(value: &str) -> bool {
    value.starts_with(['/', '~', '.']) || value.contains('/')
}

// ---------------------------------------------------------------------------------------------------------------------
// The search
// ---------------------------------------------------------------------------------------------------------------------

/// What the search reads besides the query: the draft's tab, agent type, permission and model, the model catalog, and
/// the registry's hosts and the Host menu's offers.
pub struct Inputs<'a> {
    pub query: &'a str,
    pub tab: Tab,
    pub harness: Option<LaunchHarness>,
    /// The draft's permission. It matters only for an agent type no longer offered: while its saved Custom flags are
    /// shown, a permission row would remove them, so none is offered (R-P2C21, R-6HS4Y).
    pub permissions: Option<LaunchPermission>,
    pub model: Option<&'a str>,
    /// The catalog's models, or `None` while there are none to offer: its read is out, or it failed.
    pub catalog: Option<&'a [LaunchCatalogModel]>,
    pub custom_agents: &'a [&'a farhelm_proto::custom_agents::CustomAgent],
    /// Whether the catalog's read is still out, which a query for a model or an effort with no rows says ("Loading
    /// models…", "Loading efforts…") instead of warning that nothing matched. A failed read is not pending: there is
    /// nothing to wait for, so it warns (R-PZ31S).
    pub catalog_pending: bool,
    /// Every host the registry lists; the search leaves out session-owned ones itself, as the old one did.
    pub hosts: &'a [HostView],
    /// In Host picker order, empty until there are hosts.
    pub offered_environments: &'a [ProviderKind],
    /// Every template as the templates' rows give it (`crate::templates::rows::rows` with an empty filter: the store's
    /// templates in the helm's order), or why the templates cannot be listed, which a `tl:` query shows in place of rows.
    pub templates: Result<&'a [TemplateRow], &'a HostSentence>,
    /// The recent setups' history (`super::recents::merged`): the chosen host's while it is read and current, with the
    /// helm's launches into new environments; `None` with neither, which offers no saved folders, recent setups or
    /// past models.
    pub history: Option<&'a LaunchHistoryReply>,
    /// A held destination or a new environment's fixed home rules out even a typed path.
    pub folder_fixed: bool,
    /// A held destination or pending Browse keeps setups behind agents matched only in parentheses.
    /// During Browse, a plain folder pick can still cancel the read and set Folder.
    pub recents_held: bool,
    /// Catalog and host pushes can make a saved target unavailable without deleting its history.
    pub missing_setup: &'a dyn Fn(&LaunchHistoryEntry) -> bool,
    /// How much of the chosen host's history `history` holds, which a `folder:` or `recent:` query with no rows says
    /// instead of "no match" while it was not read (R-PZ31S).
    pub host_history: HistoryState,
    /// The same for the helm's launches into new environments, which only `recent:` searches.
    pub environment_history: HistoryState,
    /// The chosen host as the rows of its own history name it; a new environment's setup names its own placement
    /// instead (`super::recents::placement`).
    pub host: Option<&'a HostLabel>,
    /// A `gh:` query's repository choices, filtered from the launcher's helm-wide history.
    pub repositories: &'a [GithubRepo],
    /// The history read's state gives a `gh:` query the right explanation when there are no choices.
    pub repository_history: &'a RepositoryHistory,
}

/// How much of a launch history the search can answer from. The order is what a search over several histories reports:
/// the larger of their states. A read still out comes last, because its answer may yet hold the match.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HistoryState {
    /// It was read, or there is none to read: with no rows, nothing matches.
    Read,
    /// The chosen host is not connected, and its history is read only over a connection.
    NotConnected,
    /// The last read failed. Nothing retries it by itself; choosing another host and back, a reconnect or reopening the
    /// launcher does.
    Failed,
    /// The read is out.
    Loading,
}

/// The launcher's single repository history read. A failure has no suggestions but has its own visible status.
pub enum RepositoryHistory {
    /// The UI connection has not yet accepted the read. Drawing can try to send it again.
    NotAsked,
    /// The read is out; an empty list means "not yet", not "no matches".
    Loading,
    /// The helm's repositories from past launches, possibly none.
    Loaded(Vec<GithubRepo>),
    /// The read failed. It is not retried while this launcher is open (one read per opening), and the helm's own
    /// words are not shown: the user only needs to know that typing owner/repo still works.
    Failed,
}

/// A line the results area shows when there are no rows, and whether it is a warning (drawn in the warning color) or a
/// hint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Message {
    pub text: &'static str,
    pub warning: bool,
}

/// What a query offers: its rows in group order (grouped as listed), the row preselected, and the line shown instead
/// when there are none.
#[derive(Clone, Debug, PartialEq)]
pub struct Results {
    pub rows: Vec<Row>,
    /// The preselected index, or `rows.len()` when no match is usable, even if the list is nonempty.
    /// Exact words and families have priority. A promoted recent group
    /// defaults to the setup that earned it that spot, which can be below the first row.
    pub default: usize,
    pub message: Option<Message>,
    /// Why a `tl:` query has no rows when the helm reports its templates unavailable: the old launcher's "Couldn't
    /// load templates:" with the helm's words, shown in the results area in place of [`Results::message`].
    pub reason: Option<HostSentence>,
}

impl Results {
    /// The rows grouped under their headings, in order, for drawing.
    pub fn groups(&self) -> Vec<(Group, Vec<(usize, &Row)>)> {
        let mut groups: Vec<(Group, Vec<(usize, &Row)>)> = Vec::new();
        for (index, row) in self.rows.iter().enumerate() {
            match groups.last_mut() {
                Some((group, rows)) if *group == row.group() => rows.push((index, row)),
                _ => groups.push((row.group(), vec![(index, row)])),
            }
        }
        groups
    }
}

/// The rows `inputs` offer (see the module docs).
pub fn search(inputs: &Inputs<'_>) -> Results {
    let (scope, value) = scoped(inputs.query);
    let agent_tab = inputs.tab == Tab::Agent;
    // Models and efforts follow the agent type only on the Agent tab; the Command tab searches every agent type's
    // models. An agent type nobody can launch, and a shell, which has no models, count as none: otherwise their words
    // would search an empty scope, and the agent the user names to switch to would never be offered (R-5N5HH).
    let retired = agent_tab && inputs.harness.is_some_and(LaunchHarness::is_retired);
    let harness = inputs
        .harness
        .filter(|harness| agent_tab && !harness.is_retired() && !harness.is_shell());
    // Not for a shell: it takes no permission or effort, so it must not be offered one (R-8TXJ4).
    let agent_without_harness = agent_tab && (inputs.harness.is_none() || retired);
    let saved_custom_flags = retired && inputs.permissions == Some(LaunchPermission::Custom);
    let family_word = is_catalog_family_word(value);
    // A word such as `grok` has two meanings. Match the first word so a versioned label like "Grok Build 2.x"
    // still gets priority before an agent is set. With an agent that can be launched set, use model scope so a missing
    // model cannot switch agents or become a session name.
    let bare_family = scope == Scope::All && family_word;
    let colliding_harness = bare_family
        .then(|| {
            HARNESS_SEARCH_ORDER.into_iter().find(|kind| {
                harness_label(*kind)
                    .split_ascii_whitespace()
                    .next()
                    .is_some_and(|word| word.eq_ignore_ascii_case(value))
            })
        })
        .flatten();
    // A registration's exact word is its stable ID. The ordinary group order already prefers that
    // row over models, but we need to know about it even before the catalog arrives (R-5N5HH).
    let names_agent = colliding_harness.is_some()
        || (bare_family
            && inputs
                .custom_agents
                .iter()
                .any(|agent| agent.id.eq_ignore_ascii_case(value)));
    let (scope, preferred_harness) = if names_agent && harness.is_some() {
        (Scope::Model, None)
    } else {
        (scope, colliding_harness)
    };
    // Template names compare by Unicode lowercase. Recent queries and custom display
    // names do their own Unicode matching below. The ordinary shortcuts use ASCII.
    let lower = match scope {
        Scope::Templates => value.to_lowercase(),
        _ => value.to_ascii_lowercase(),
    };
    let mut rows = Vec::new();
    let any = |wanted: Scope| scope == wanted || scope == Scope::All;
    let matches = |word: &str| lower.is_empty() || word.contains(&lower);
    let blank_all = scope == Scope::All && value.is_empty();
    let choosing_agent = names_agent && harness.is_none();
    if any(Scope::Model) && inputs.catalog.is_none() && !choosing_agent && family_word {
        // An exact family word waits for the release catalog. A history or name row could consume it first.
        return Results {
            rows,
            default: 0,
            message: empty_message(Scope::Model, value, false, inputs),
            reason: None,
        };
    }

    if scope == Scope::Name && !value.is_empty() {
        rows.push(Row::Name(value.to_owned()));
    }
    if scope == Scope::Host {
        for host in inputs.hosts.iter().filter(|host| !host.is_session_owned) {
            let label = host_name_with_phase(host);
            let offered = if value.eq_ignore_ascii_case("local") {
                host.is_local()
            } else {
                matches(&host.name.to_ascii_lowercase()) || label.matches_query(&lower)
            };
            if offered {
                rows.push(Row::Host {
                    id: host.id,
                    name: host.name.clone(),
                    label,
                });
            }
        }
        for &provider in inputs.offered_environments {
            if matches(&ProviderUi(provider).segment().to_ascii_lowercase()) {
                rows.push(Row::NewEnvironment(provider));
            }
        }
    }
    if any(Scope::Harness) && !blank_all {
        rows.extend(
            HARNESS_SEARCH_ORDER
                .iter()
                .filter(|&&harness| {
                    matches(&harness_word(harness)) || matches_alias(harness, &lower)
                })
                .map(|harness| Row::Harness(*harness)),
        );
        let unicode = value.to_lowercase();
        rows.extend(
            inputs
                .custom_agents
                .iter()
                .filter(|agent| {
                    matches(&agent.id) || agent.display_name.to_lowercase().contains(&unicode)
                })
                .map(|agent| Row::CustomAgent {
                    id: agent.id.clone(),
                    label: HostText::from_host(agent.display_name.as_str()),
                }),
        );
    }
    // Templates only under `tl:`: an unlabelled query is about the launch being built, and template names there would
    // crowd out its agent types and models (the old search's rule).
    let mut reason = None;
    if scope == Scope::Templates {
        match inputs.templates {
            Ok(templates) => rows.extend(
                templates
                    .iter()
                    .filter(|template| template_rows::matches(value, &template.name))
                    .map(|template| Row::Template(template.name.clone())),
            ),
            Err(unavailable) => reason = Some(unavailable.clone()),
        }
    }
    if any(Scope::Model) && !blank_all {
        rows.extend(
            inputs
                .catalog
                .unwrap_or_default()
                .iter()
                .filter(|model| harness.is_none_or(|chosen| model.offered_by(chosen)))
                .filter(|model| {
                    matches(&model.id.to_ascii_lowercase()) || model.matches_family_word(value)
                })
                // A row is for the agent type taking it selects: the chosen one, which may borrow the row's owner's
                // catalog (`LaunchHarness::model_catalog`), or else the owner.
                .map(|model| Row::Model {
                    id: model.id.clone(),
                    harness: harness.unwrap_or(model.harness),
                    latest: model.latest,
                }),
        );
        // Retain past-launch matches for models outside the current suggestions, including recognized older IDs.
        // A current suggestion already covers its own history match (including an alternate spelling).
        if let Some(history) = inputs.history {
            let catalog = inputs.catalog.unwrap_or_default();
            for entry in ranked(history, &RecentFilter::default(), None) {
                let Some(id) = &entry.selection.model else {
                    continue;
                };
                let owner = entry.selection.harness;
                // A custom model belongs to its registration. The complete recent setup keeps that ID.
                if owner.uses_custom_catalog() {
                    continue;
                }
                let suggested = catalog.iter().any(|model| {
                    model.latest
                        && model.offered_by(owner)
                        && model.id == owner.catalog_model_id(id)
                });
                let row = Row::HistoryModel {
                    id: id.clone(),
                    harness: owner,
                };
                if harness.is_none_or(|chosen| chosen == owner)
                    && matches(&id.to_ascii_lowercase())
                    && !suggested
                    && !rows.contains(&row)
                {
                    rows.push(row);
                }
            }
        }
    }
    if any(Scope::Effort)
        && !blank_all
        && let Some(harness) = harness
    {
        if scope == Scope::Effort && harness.offers_effort() && matches(DEFAULT_EFFORT_WORD) {
            rows.push(Row::Effort(None));
        }
        let efforts = compatible_efforts(harness, inputs.model, inputs.catalog.unwrap_or_default());
        rows.extend(
            efforts
                .into_iter()
                .filter(|effort| matches(&effort_word(Some(*effort))))
                .map(|effort| Row::Effort(Some(effort))),
        );
    }
    // Guarded or YOLO would drop a retired agent's saved Custom flags, which stay readable until the user switches
    // agents (R-P2C21), so while they are shown its words ask for a harness instead.
    if any(Scope::Perms)
        && !blank_all
        && (harness.is_some() || agent_without_harness)
        && !saved_custom_flags
    {
        rows.extend(
            SearchPermission::ALL
                .into_iter()
                .filter(|permission| permission.offered_by(harness))
                .filter(|permission| match scope {
                    // A labelled query matches by the word's start; an unlabelled one offers only YOLO and Guarded,
                    // anywhere in the word.
                    Scope::Perms => permission.word().starts_with(&lower),
                    _ => {
                        matches!(
                            permission,
                            SearchPermission::Yolo | SearchPermission::Guarded
                        ) && permission.word().contains(&lower)
                    }
                })
                .map(Row::Permission),
        );
    }
    // A typed path offers to be used as it is, and to be browsed; typing itself never reaches the host.
    if any(Scope::Folder) && !blank_all && path_shaped(value) {
        rows.push(Row::UsePath(value.to_owned()));
        rows.push(Row::BrowsePath(value.to_owned()));
    }
    // The stable sort moves whole groups. An offset within Recent setups survives it without adding
    // query-dependent information to a row's identity.
    let mut preferred_setup = None;
    if let Some(history) = inputs.history {
        // Saved folders, matched on the folder as typed (so a visible `<U+…>` never stands for the character it
        // escapes), uncapped, after a typed path's own row.
        // The helm keys its folders by the resolved path (R-4G3AJ, R-MBK41), so two can share a spelling (a
        // symlink, or a home that moved). Such rows would be one choice twice, and a row's element id names its
        // choice, so keep the first.
        if any(Scope::Folder) && !blank_all {
            for folder in &history.folders {
                let row = Row::Folder(folder.display_cwd.clone());
                if (matches(&folder.display_cwd.to_ascii_lowercase())
                    || matches(&abbreviate_home(&folder.display_cwd).to_ascii_lowercase()))
                    && !rows.contains(&row)
                {
                    rows.push(row);
                }
            }
        }
        // Only recent: can combine words from unrelated fields. Keep the bare query
        // whole so that agent, effort and permission shortcuts remain usable.
        // Both searches keep the registration ID searchable after a rename or deletion.
        if any(Scope::Recent) && !blank_all {
            let unicode = value.to_lowercase();
            let start = rows.len();
            for entry in ranked(history, &RecentFilter::default(), None) {
                let destination = destination_label(entry);
                let Some(placement) = placement(entry, inputs.host, inputs.hosts) else {
                    continue;
                };
                if scope == Scope::Recent {
                    if recent_matches(entry, &placement, &destination, inputs, &unicode) {
                        rows.push(Row::Recent {
                            placement,
                            entry: Box::new(entry.clone()),
                        });
                    }
                    continue;
                }
                let selection = &entry.selection;
                let custom = selection.custom_agent.as_deref().is_some_and(|id| {
                    matches(id)
                        || inputs.custom_agents.iter().any(|agent| {
                            agent.id == id && agent.display_name.to_lowercase().contains(&unicode)
                        })
                });
                let abbreviated = matches(&abbreviate_home(&destination).to_ascii_lowercase());
                let destination = destination.to_ascii_lowercase();
                let agent = harness_word(selection.harness);
                let model = selection
                    .model
                    .as_deref()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                // Keep phrases spanning fields searchable. A suffix hit counts as weak only when
                // the same word doesn't also name the destination, model or registration.
                if !custom && !abbreviated && !matches(&format!("{destination} {agent} {model}")) {
                    continue;
                }
                if preferred_setup.is_none()
                    && !inputs.recents_held
                    && !retired_setup(selection)
                    && !(inputs.missing_setup)(entry)
                    && (custom
                        || abbreviated
                        || matches(&destination)
                        || matches(&model)
                        || !matches_only_in_parentheses(&agent, &lower))
                {
                    preferred_setup = Some(rows.len() - start);
                }
                rows.push(Row::Recent {
                    placement,
                    entry: Box::new(entry.clone()),
                });
            }
        }
    }

    if scope == Scope::Github {
        rows.extend(inputs.repositories.iter().cloned().map(Row::Github));
    }

    // The name fallback: unlabelled text that offered nothing else names the session, unless it is a word that needs an
    // agent type first, or an effort word whose rows only the unread model list could give.
    let needs_harness = needs_harness(scope, value, agent_without_harness);
    let effort_waits = effort_waits_for_catalog(scope, value, harness, inputs);
    if rows.is_empty()
        && scope == Scope::All
        && !value.is_empty()
        && !needs_harness
        && !effort_waits
    {
        rows.push(Row::Name(value.to_owned()));
    }
    // The rows above are already built in group order. The sort is a guard: whatever order a later kind of row is
    // added in, the rows still come out in group order, and the stable sort keeps each group's rows as built.
    //
    // Only move whole groups, or their headings would repeat. Without an agent match even a fixed folder
    // keeps its usual place relative to setups (R-EYQVX).
    let parenthetical = scope == Scope::All
        && rows.iter().any(|row| row.group() == Group::Harnesses)
        && rows.iter().all(|row| match row {
            Row::Harness(harness) if row.group() == Group::Harnesses => {
                matches_only_in_parentheses(&harness_word(*harness), &lower)
            }
            _ => true,
        });
    rows.sort_by_key(|row| {
        let group = row.group();
        let rank = match group {
            Group::Harnesses if parenthetical => 1,
            Group::Folders if parenthetical && inputs.folder_fixed => 2,
            Group::RecentSetups if parenthetical && preferred_setup.is_none() => 2,
            _ => 0,
        };
        (rank, group as u8)
    });
    let family = inputs.catalog.unwrap_or_default().iter().find(|model| {
        harness.is_none_or(|chosen| model.offered_by(chosen)) && model.matches_family_word(value)
    });
    // Recent setups have no exact word. If they win, default_index points at their first row.
    let mut default = default_index(scope, &lower, &rows, family, preferred_harness);
    if parenthetical
        && matches!(rows.get(default), Some(Row::Recent { .. }))
        && let Some(offset) = preferred_setup
    {
        default += offset;
    }
    // Leave unavailable rows in place for inspection, but never choose one for Enter.
    if let Some(Row::Recent { entry, .. }) = rows.get(default)
        && (retired_setup(&entry.selection) || (inputs.missing_setup)(entry))
    {
        default = rows
            .iter()
            .position(|row| match row {
                Row::Recent { entry, .. } => {
                    !retired_setup(&entry.selection) && !(inputs.missing_setup)(entry)
                }
                _ => true,
            })
            .unwrap_or(rows.len());
    }
    let message = if rows.is_empty() && reason.is_none() {
        if effort_waits {
            Some(efforts_unread_message(inputs.catalog_pending))
        } else {
            empty_message(scope, value, needs_harness, inputs)
        }
    } else {
        None
    };
    Results {
        rows,
        default,
        message,
        reason,
    }
}

/// Under a label, prefer an exact match in that label's group. An unlabelled exact agent word can choose that agent
/// before a model of the same name when no agent is set. Otherwise, retain the ordinary per-group precedence.
/// A past launch can match an ID, while a family word only selects a current catalog row.
fn default_index(
    scope: Scope,
    lower: &str,
    rows: &[Row],
    family: Option<&LaunchCatalogModel>,
    preferred_harness: Option<LaunchHarness>,
) -> usize {
    if lower.is_empty() {
        return 0;
    }
    if let Some(harness) = preferred_harness
        && let Some(index) = rows.iter().position(|row| *row == Row::Harness(harness))
    {
        return index;
    }
    let priority: &[Group] = match scope {
        Scope::All => &[
            // The documented bare shell words must stay shortcuts even if
            // the launch history has a custom model with the same name.
            Group::Shells,
            Group::CustomAgents,
            Group::Efforts,
            Group::Permissions,
            Group::Models,
            Group::OlderModels,
            Group::Harnesses,
        ],
        Scope::Host => &[Group::Hosts],
        Scope::Harness => &[Group::Harnesses, Group::CustomAgents, Group::Shells],
        Scope::Model => &[Group::Models, Group::OlderModels],
        Scope::Effort => &[Group::Efforts],
        Scope::Perms => &[Group::Permissions],
        Scope::Templates => &[Group::Templates],
        Scope::Name | Scope::Folder | Scope::Recent | Scope::Github => &[],
    };
    priority
        .iter()
        .find_map(|group| {
            rows.iter().position(|row| {
                row.group() == *group
                    && (row.exact_word().is_some_and(|word| word == lower)
                        || matches!(row, Row::Model { id, harness, latest: true } if
                            family.is_some_and(|model| model.offered_by(*harness) && model.id == *id)))
            })
        })
        // A registration or model can own the exact word "terminal".
        .or_else(|| rows.iter().position(|row| matches!(row, Row::Harness(harness) if matches_alias(*harness, lower))))
        .unwrap_or(0)
}

/// Why an effort query has no rows before the model list, which names each model's efforts, is read. After a failed read
/// it points to the Retry the form shows with the error (`super::view`'s `catalog_error_line`).
fn efforts_unread_message(catalog_pending: bool) -> Message {
    if catalog_pending {
        Message {
            text: "Loading efforts…",
            warning: false,
        }
    } else {
        Message {
            text: "Couldn't load efforts. Use Retry next to the model list error, then try again.",
            warning: true,
        }
    }
}

/// Whether the form shows a Model field: on the Agent tab, with no agent type yet or an offered one that takes a model.
/// This asks the draft's own agent type. The one [`search`] scopes by reads a shell as none, though its form has no such
/// field.
fn model_field(inputs: &Inputs<'_>) -> bool {
    inputs.tab == Tab::Agent
        && inputs
            .harness
            .is_none_or(|harness| !harness.is_retired() && harness.offers_model())
}

/// The line shown when `value` under `scope` offers no rows (the old `empty_search_message`); `None` for an empty box.
/// A model miss names the Model field only where the form shows one. An empty template catalog is informational
/// because changing the query cannot turn up any templates (R-PZ31S).
fn empty_message(
    scope: Scope,
    value: &str,
    needs_harness: bool,
    inputs: &Inputs<'_>,
) -> Option<Message> {
    if inputs.query.is_empty() {
        return None;
    }
    // Use the actual choice here. Search treats shells as unchosen for model words
    // because picking a model can switch the draft to its agent.
    let chosen = inputs
        .harness
        .filter(|h| inputs.tab == Tab::Agent && !h.is_retired());
    let (text, warning) = if needs_harness {
        ("Choose an agent first", true)
    } else {
        match scope {
            Scope::All => ("Type to filter options, or clear this box to launch", false),
            Scope::Name => ("Type a session name after name:", false),
            Scope::Host => ("No host matches", true),
            Scope::Harness => ("No agent or shell matches", true),
            Scope::Model if chosen.is_some_and(|h| !h.is_shell() && !h.offers_model()) => {
                ("This agent has no model choice", true)
            }
            Scope::Model if inputs.catalog_pending => ("Loading models…", false),
            Scope::Model if model_field(inputs) => (
                "No model matches. Enter a custom model ID in the Model field instead.",
                true,
            ),
            Scope::Model => ("No model matches", true),
            Scope::Effort if inputs.tab == Tab::Command => {
                ("Commands have no effort setting", true)
            }
            Scope::Effort if chosen.is_some_and(LaunchHarness::is_shell) => {
                ("Shells have no effort setting", true)
            }
            Scope::Effort if chosen.is_some_and(|h| !h.offers_effort()) => {
                ("This agent has no effort setting", true)
            }
            Scope::Effort => ("No effort matches", true),
            Scope::Perms if inputs.tab == Tab::Command => {
                ("Use “Runs in YOLO mode” for a command", true)
            }
            Scope::Perms if chosen.is_some_and(LaunchHarness::is_shell) => {
                ("Shells have no permission setting", true)
            }
            Scope::Perms => ("No permissions match", true),
            Scope::Folder => match inputs.host_history {
                HistoryState::Read => ("No folder matches", true),
                HistoryState::NotConnected if inputs.folder_fixed => (
                    "This host isn't connected, so its recent folders can't be searched.",
                    true,
                ),
                HistoryState::Failed if inputs.folder_fixed => {
                    ("Couldn't load recent folders.", true)
                }
                HistoryState::NotConnected => (
                    "This host isn't connected, so its recent folders can't be searched. Type a path instead.",
                    true,
                ),
                HistoryState::Failed => {
                    ("Couldn't load recent folders. Type a path instead.", true)
                }
                HistoryState::Loading => ("Loading recent folders…", false),
            },
            // Both histories hold recent setups, so "no match" is true only once both were read.
            Scope::Recent => match inputs.host_history.max(inputs.environment_history) {
                HistoryState::Read => ("No recent setup matches", true),
                HistoryState::NotConnected => (
                    "This host isn't connected, so its recent setups can't be searched.",
                    true,
                ),
                HistoryState::Failed => (
                    "Couldn't load all recent setups. Close this dialog and reopen it to try again.",
                    true,
                ),
                HistoryState::Loading => ("Loading recent setups…", false),
            },
            Scope::Github => {
                return Some(repository_empty_message(value, inputs.repository_history));
            }
            Scope::Templates if matches!(inputs.templates, Ok([])) => ("No templates yet", false),
            Scope::Templates => ("No template matches", true),
        }
    };
    Some(Message { text, warning })
}

/// A failed read is visible on either repository surface. The pairs the user can type remain separate from history.
pub(super) fn repository_empty_message(query: &str, history: &RepositoryHistory) -> Message {
    use RepositoryHistory::*;
    let (text, warning) = match (query.trim().is_empty(), history) {
        (_, Failed) => (
            "Couldn't load recent repositories. Type owner/repo directly.",
            true,
        ),
        (true, _) | (_, NotAsked) => ("Type owner/repo to choose a repository", false),
        (false, Loading) => ("Loading repositories…", false),
        (false, Loaded(_)) => ("No repository matches. Type owner/repo directly.", true),
    };
    Message { text, warning }
}
