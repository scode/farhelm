//! Recent setups, without GPUI: which of the chosen host's earlier launches the launcher offers again, in what order, and
//! the words a row says about one.
//!
//! R-5QZ93 ("The helm remembers bounded lists of successful agent-launch combinations and used folders per
//! target-install identity"), R-Q6GC6 ("A recent row fills every saved choice and destination") and R-CHJ9S (the Recent
//! group appears only with matches for the current filter). Ported from the old launcher's `ranked_recents`,
//! `matching_recents`, `destination_recents`, `canonical_destination`, `launch_destination`, `recent_destination_label`
//! and the `selection_summary` family (`launch_composer.rs` at reference commit `24bc0580`), with their tests. Here's the
//! TLDR:
//!
//! - **One row per setup.** Earlier launches group by their choices (permissions normalized the way the helm reads
//!   them, so an omitted permission and the agent's explicit default are one setup) and their destination (a folder by
//!   its canonical path, so two spellings of one folder group; a managed checkout by its repository). The newest launch
//!   of a group is the row.
//! - **Frequency, then recency.** Groups sort by how many launches they hold, ties going to the newer.
//! - **What "the current filter" is.** Not the search box: the draft's own agent type, model and effort, and its
//!   permission only when the user chose it (a remembered permission New starts with must not hide recents), each
//!   narrowing only once set; and its destination, a folder (matched through the history's canonical paths) or a chosen
//!   repository. The strip shows at most three.
//! - **Launches into a new environment** come from the helm's own history of them, which outlives the disposable host
//!   they ran on, merged into the chosen host's ([`merged`]). Such a setup carries its recipe and place, which group it
//!   like its choices and which its row names in place of a host ([`placement`]). It is offered for any folder, since
//!   its folder is the environment's home, but under a chosen repository only with that repository (the old
//!   `ranked_recents`). It never becomes a host's remembered folder ([`remembered_folder`]).

use std::cmp::Reverse;

use gpui::SharedString;

use farhelm_helm_client::Collections;
use farhelm_proto::session_requests::{LaunchHistoryEntry, LaunchHistoryReply};
use farhelm_proto::ui_channel::HostView;
use farhelm_proto::{
    GithubRepo, LaunchEffortValue, LaunchHarness, LaunchPermission, LaunchSelection, LaunchTarget,
    join_permission_flags,
};

use super::draft::{checkout_label, harness_label, joined};
use super::words::EXPERIMENTAL_BADGE;
use crate::host_text::{HostSentence, HostText};
use crate::permission::words::{launch_effort_label, permission_display};

/// The strip's row count (`matching_recents`' `take(3)`).
pub const STRIP_ROWS: usize = 3;

/// The old "all defaults" words for a row whose choices are the agent's defaults throughout.
pub const ALL_DEFAULTS: &str = "Defaults";

/// The draft's choices that narrow the recent setups: each narrows only once set. `permissions` is the draft's only
/// when the user chose it (see the module docs).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentFilter {
    pub harness: Option<LaunchHarness>,
    /// The harness groups every registration. An explicit ID narrows the history to that registration.
    pub custom_agent: Option<String>,
    pub model: Option<String>,
    pub effort: Option<LaunchEffortValue>,
    pub permissions: Option<LaunchPermission>,
}

/// The draft's destination, as recent setups are matched to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftDestination<'a> {
    /// A folder, as the field holds it.
    Folder(&'a str),
    /// A managed checkout of a chosen repository.
    Repository(&'a GithubRepo),
    /// A managed checkout whose repository is still being typed: nothing matches it.
    RepositoryInput,
}

/// Where an earlier launch started, as it groups: a folder by its canonical path, or a repository.
#[derive(Clone, Debug, PartialEq, Eq)]
enum LaunchDestination {
    Folder(String),
    Repository(String, String),
}

/// `entry`'s destination: its repository for a managed checkout, else its folder's canonical path (its spelling for an
/// older entry the helm kept no canonical path for).
fn launch_destination(entry: &LaunchHistoryEntry) -> LaunchDestination {
    match &entry.github_repo {
        Some(repo) => LaunchDestination::Repository(repo.owner.clone(), repo.name.clone()),
        None => LaunchDestination::Folder(
            entry
                .canonical_cwd
                .clone()
                .unwrap_or_else(|| entry.cwd.clone()),
        ),
    }
}

/// The canonical path the history knows for the folder spelled `cwd`, or that spelling when it knows none.
///
/// A saved folder keeps one spelling, the newest one used, so a folder reached both through a link and by its real path
/// is not found by the older of the two. An older launch whose path the helm never resolved can also have left a saved
/// folder that only names itself, which says nothing about where its spelling leads. Each launch keeps the spelling it
/// was started with, so in both cases the newest launch that used `cwd` and has a resolved path says where it led.
/// Launches into a repository or a new environment don't count: the first chose a repository rather than a folder, and
/// the second's path is inside a machine of its own, which says nothing about this host's folder of that name.
fn canonical_destination(history: &LaunchHistoryReply, cwd: &str) -> String {
    let saved = history
        .folders
        .iter()
        .find(|folder| folder.display_cwd == cwd && folder.canonical_cwd != cwd)
        .map(|folder| &folder.canonical_cwd);
    let launched = || {
        history
            .launches
            .iter()
            .filter(|entry| entry.cwd == cwd && started_in_a_folder(entry))
            .find_map(|entry| entry.canonical_cwd.as_ref())
    };
    saved
        .or_else(launched)
        .map_or_else(|| cwd.to_owned(), Clone::clone)
}

/// Whether `entry` started in a folder the user named on the host itself: neither in a repository's checkout nor in a
/// new environment's home.
fn started_in_a_folder(entry: &LaunchHistoryEntry) -> bool {
    entry.github_repo.is_none() && entry.target.is_none()
}

/// What makes launches one setup: their choices as the helm reads them, their destination, and the new environment's
/// recipe and place for a launch that made one, so the same choices in a container and on a host are two setups. The
/// strip keys a row's keyboard focus by it, so focus follows the setup when the rows change under it (a fill re-filters
/// them), and Enter never launches a setup the user did not move to.
#[derive(Clone, Debug, PartialEq)]
pub struct SetupKey {
    choices: LaunchSelection,
    destination: LaunchDestination,
    target: Option<LaunchTarget>,
}

/// `entry`'s setup.
pub fn setup_key(entry: &LaunchHistoryEntry) -> SetupKey {
    SetupKey {
        choices: normalized(&entry.selection),
        destination: launch_destination(entry),
        target: entry.target.clone(),
    }
}

/// `selection` as the helm reads it: the permission it would launch with, and no workspace trust (a recent setup's
/// historical trust is ignored: R-QGM1Z, "its historical trust value is ignored").
fn normalized(selection: &LaunchSelection) -> LaunchSelection {
    LaunchSelection {
        permissions: selection.harness.request_permission(selection.permissions),
        workspace_trust: None,
        ..selection.clone()
    }
}

/// Whether `selection` passes `filter`: every set filter dimension must equal it; an unset one excludes nothing.
fn matches_filter(selection: &LaunchSelection, filter: &RecentFilter) -> bool {
    filter
        .harness
        .is_none_or(|harness| harness == selection.harness)
        && filter
            .custom_agent
            .as_ref()
            .is_none_or(|id| selection.custom_agent.as_ref() == Some(id))
        && filter
            .model
            .as_ref()
            .is_none_or(|model| selection.model.as_ref() == Some(model))
        && filter
            .effort
            .as_ref()
            .is_none_or(|effort| selection.effort.as_ref() == Some(effort))
        && filter.permissions.is_none_or(|permissions| {
            selection.harness.request_permission(selection.permissions) == Some(permissions)
        })
}

/// The recent setups `history` offers for `filter` and `destination`, best first and uncapped: one per setup, the
/// newest launch of each, sorted by how many launches it holds, then by how recent its newest is. With no
/// `destination`, every destination counts.
pub fn ranked<'a>(
    history: &'a LaunchHistoryReply,
    filter: &RecentFilter,
    destination: Option<DraftDestination<'_>>,
) -> Vec<&'a LaunchHistoryEntry> {
    // Search (including past models) and the strip share these rows. Keep the history itself intact, since
    // the last folder and the repository and recipe pickers still need launches made with a retired agent.
    let offered = history
        .launches
        .iter()
        .filter(|entry| !entry.selection.harness.is_retired());
    let has_repositories = offered.clone().any(|entry| entry.github_repo.is_some());
    let folder = match destination {
        Some(DraftDestination::Folder(cwd)) => Some(LaunchDestination::Folder(
            canonical_destination(history, cwd),
        )),
        Some(DraftDestination::Repository(_) | DraftDestination::RepositoryInput) | None => None,
    };
    let wanted = |entry: &LaunchHistoryEntry| -> bool {
        match destination {
            None => true,
            Some(DraftDestination::RepositoryInput) => false,
            Some(DraftDestination::Repository(repo)) => entry.github_repo.as_ref() == Some(repo),
            // With repository launches in the history, a folder destination still offers them (the old
            // `destination_recents`), so a setup that launched into a checkout stays one press away. A new
            // environment's setup started in its own home, which says nothing about the folder the draft holds.
            Some(DraftDestination::Folder(cwd)) => {
                entry.target.is_some()
                    || (has_repositories && entry.github_repo.is_some())
                    || folder.as_ref() == Some(&launch_destination(entry))
                    // An older launch the helm kept no canonical path for is known by its spelling alone. It stays
                    // offered for that spelling when a newer launch shows where the spelling leads, but it keeps a
                    // group of its own, since nothing proves the two are one folder (R-WJ053).
                    || (started_in_a_folder(entry)
                        && entry.canonical_cwd.is_none()
                        && entry.cwd == cwd)
            }
        }
    };
    // Grouped by setup; the first (newest) occurrence is the row, and its index breaks ties. The helm keeps the history
    // short, so a scan per entry is cheap.
    let mut groups: Vec<(&LaunchHistoryEntry, SetupKey, usize)> = Vec::new();
    for entry in offered {
        if !wanted(entry) || !matches_filter(&entry.selection, filter) {
            continue;
        }
        let key = setup_key(entry);
        match groups.iter_mut().find(|(_, seen, _)| *seen == key) {
            Some(group) => group.2 += 1,
            None => groups.push((entry, key, 1)),
        }
    }
    let mut order: Vec<usize> = (0..groups.len()).collect();
    order.sort_by_key(|&group| (Reverse(groups[group].2), group));
    order.into_iter().map(|group| groups[group].0).collect()
}

/// The strip's rows: [`ranked`], at most [`STRIP_ROWS`].
pub fn strip<'a>(
    history: &'a LaunchHistoryReply,
    filter: &RecentFilter,
    destination: DraftDestination<'_>,
    missing: impl Fn(&LaunchHistoryEntry) -> bool,
) -> Vec<&'a LaunchHistoryEntry> {
    let mut rows = ranked(history, filter, Some(destination));
    // Partition before truncating. Within each group the stable sort preserves
    // the same frequency and recency ordering as search.
    rows.sort_by_cached_key(|entry| retired_setup(&entry.selection) || missing(entry));
    rows.truncate(STRIP_ROWS);
    rows
}

/// The history recent setups are drawn from: the chosen host's (`ordinary`, while it is read and current) with the
/// helm's launches into new environments (`environment`) merged in, or `None` while there is neither. Only the
/// launches change: the saved folders and the checkout configuration's revision stay the host's, and with no host's
/// history there are none, so an environment's home never reads as a host's folder.
///
/// Each source keeps its own order, which is its own sequence and may disagree with its timestamps after a clock jump;
/// the timestamps only pick between the two sources' next launches, a tie going to the host's. This is the old
/// `merge_recent_launches`; the two clocks may be skewed, which the old launcher accepted too.
pub fn merged(
    ordinary: Option<&LaunchHistoryReply>,
    environment: &[LaunchHistoryEntry],
) -> Option<LaunchHistoryReply> {
    if ordinary.is_none() && environment.is_empty() {
        return None;
    }
    let mut reply = ordinary.cloned().unwrap_or(LaunchHistoryReply {
        launches: Vec::new(),
        folders: Vec::new(),
        checkout_config_revision: 0,
        needs_checkout_root: false,
    });
    let mut ordinary = std::mem::take(&mut reply.launches).into_iter().peekable();
    let mut environment = environment.iter().peekable();
    loop {
        let from_environment = match (ordinary.peek(), environment.peek()) {
            (Some(host), Some(new)) => new.created_at > host.created_at,
            (None, Some(_)) => true,
            (_, None) => false,
        };
        let next = if from_environment {
            environment.next().cloned()
        } else {
            ordinary.next()
        };
        let Some(entry) = next else {
            return Some(reply);
        };
        reply.launches.push(entry);
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// A row's words
// ---------------------------------------------------------------------------------------------------------------------

/// Where `entry` started, as its row names it: `gh:owner/name` for a managed checkout, else its folder as typed.
pub fn destination_label(entry: &LaunchHistoryEntry) -> String {
    match &entry.github_repo {
        Some(repo) => checkout_label(repo),
        None => entry.cwd.clone(),
    }
}

/// Where `entry` ran, as its row names it (the old `recent_placement_label`): a new environment by its recipe and place
/// as the footer names the one a draft would make, less its "new" ([`crate::environment_ui::launch_target_label`],
/// over the registry's `hosts`: "web container on host1"), so the row needs no host of the draft's; any other launch
/// by the chosen host's name, `host`, since only that host's history holds it. `None` for such a launch with no host
/// to name.
pub fn placement(
    entry: &LaunchHistoryEntry,
    host: Option<&super::view::HostLabel>,
    hosts: &[HostView],
) -> Option<super::view::HostLabel> {
    match &entry.target {
        Some(target) => Some(crate::environment_ui::launch_target_label(target, hosts).into()),
        None => host.cloned(),
    }
}

/// The folder `history` makes its host's default for New: where the newest launch into a plain folder started, else
/// `~` (R-FB2G4). A launch into a fresh managed checkout does not count, nor does one into a
/// disposable environment, whose folder belongs to that environment. The helm lists launches newest first.
pub fn remembered_folder(history: &LaunchHistoryReply) -> String {
    history
        .launches
        .iter()
        .find(|entry| started_in_a_folder(entry))
        .map_or_else(|| "~".to_owned(), |entry| entry.cwd.clone())
}

/// The effective permission when composing a fresh launch from this setup.
pub fn permission_value(selection: &LaunchSelection) -> &'static str {
    permission_presentation(selection).word
}

/// How a recent-setup row presents its effective permission across both layouts: the bare permission word
/// (`"Guarded"`, `"YOLO"`, `"Custom"`, …), whether it carries high-risk red emphasis, and the wrapping red chip label
/// for the wide side column when the mode must stand out ahead of truncated details.
///
/// Custom uses `"Permissions: Custom"` rather than bare `"Custom"` in the side column so it cannot be misread as a
/// custom agent label beside the agent name, matching the red footer label beside Launch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PermissionPresentation {
    pub(super) word: &'static str,
    pub(super) high_risk: bool,
    pub(super) badge: Option<&'static str>,
}

/// Give both recent-setup surfaces the label and high-risk emphasis from the same effective permission. Each surface
/// decides how to draw the words and whether to omit a default.
///
/// An agent Farhelm no longer offers launches nothing, so there is no effective permission to give. Its words name the
/// permission the selection holds, such as Guarded picked in search over an old Cursor, and the agent's own default only
/// while it holds none. R-8RFZD says what a switch keeps of it.
pub(super) fn permission_presentation(selection: &LaunchSelection) -> PermissionPresentation {
    let harness = selection.harness;
    let permission = match selection.permissions {
        Some(held) if harness.is_retired() => Some(held),
        permissions => harness.request_permission(permissions),
    };
    let word = permission_display(permission);
    let badge = match permission {
        Some(LaunchPermission::Yolo) => Some(word),
        Some(LaunchPermission::Custom) => Some("Permissions: Custom"),
        Some(
            LaunchPermission::Guarded
            | LaunchPermission::Approve
            | LaunchPermission::SmartApprove
            | LaunchPermission::Chat,
        )
        | None => None,
    };
    PermissionPresentation {
        word,
        high_risk: badge.is_some(),
        badge,
    }
}

/// Whether `selection` launches with the agent's default Guarded mode, which a row leaves unsaid.
pub fn uses_guarded_default(selection: &LaunchSelection) -> bool {
    selection.harness.omitted_permission() == Some(LaunchPermission::Guarded)
        && selection.harness.request_permission(selection.permissions)
            == Some(LaunchPermission::Guarded)
}

/// One choice a recent setup's words name ("Model: gpt-6", "Effort: High", "container"): the app's own words, then the
/// host or user value they introduce, if any, kept apart so that drawing it through [`Choice::append_to`] gives the
/// value its own direction isolate (R-V21EK) instead of folding it into the app's words (R-N9C6S). A model ID, a custom
/// effort and a wrapper prefix are whatever the user typed or the host reported, so a right-to-left one would
/// otherwise reorder the labels around it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    words: SharedString,
    value: Option<HostText>,
}

impl Choice {
    /// App words alone ("container", "Effort: High"), with no host value to isolate.
    fn words(words: impl Into<SharedString>) -> Self {
        Choice {
            words: words.into(),
            value: None,
        }
    }

    /// A label of the app's ("Model: ") followed by the host or user value it names.
    fn labelled(label: &str, value: &str) -> Self {
        Choice {
            words: SharedString::new(label),
            value: Some(HostText::from_host(value)),
        }
    }

    /// The effective permission ("Permissions: Guarded"), for a row that names it among the other choices. The label
    /// is always one of the app's own permission names, so it has no host part.
    pub(crate) fn permission(label: &str) -> Self {
        Choice::words(format!("Permissions: {label}"))
    }

    /// `sentence` with this choice appended: the app's words as words, the value as a host part.
    pub fn append_to(&self, sentence: HostSentence) -> HostSentence {
        let sentence = sentence.text(self.words.clone());
        match &self.value {
            Some(value) => sentence.host(value),
            None => sentence,
        }
    }
}

/// Appends `choices` to `sentence`, each through [`Choice::append_to`] and separated by " · ", the way every recent
/// setup's words list its choices.
pub fn append_choices<'a>(
    sentence: HostSentence,
    choices: impl IntoIterator<Item = &'a Choice>,
) -> HostSentence {
    choices
        .into_iter()
        .enumerate()
        .fold(sentence, |sentence, (index, choice)| {
            let sentence = if index == 0 {
                sentence
            } else {
                sentence.text(" · ")
            };
            choice.append_to(sentence)
        })
}

/// The model choice: the saved model ID as host text, or the app's "Default" when the setup left it to the agent.
fn model_choice(model: Option<&str>) -> Choice {
    model.map_or_else(
        || Choice::words("Model: Default"),
        |model| Choice::labelled("Model: ", model),
    )
}

/// The effort choice: a known effort or the default in the app's words, a custom effort as the user's own text.
fn effort_choice(effort: Option<&LaunchEffortValue>) -> Choice {
    match effort {
        Some(LaunchEffortValue::Custom(value)) => Choice::labelled("Effort: ", value),
        effort => Choice::words(format!("Effort: {}", launch_effort_label(effort))),
    }
}

/// The choices `selection` sets explicitly before its permission, for the strip's selection cell and the session
/// card's agent line: its model, its effort, a retired container; empty when all are the defaults.
pub fn explicit_before_permissions(selection: &LaunchSelection) -> Vec<Choice> {
    let mut choices = Vec::new();
    if let Some(model) = &selection.model {
        choices.push(model_choice(Some(model)));
    }
    if let Some(effort) = &selection.effort {
        choices.push(effort_choice(Some(effort)));
    }
    if selection.container.is_some() {
        choices.push(Choice::words("container"));
    }
    choices
}

/// `selection`'s model and effort as a search row's second line starts them, appended to `sentence`:
/// "Model: … · Effort: …", defaults named.
pub fn summary_before_permissions(
    sentence: HostSentence,
    selection: &LaunchSelection,
) -> HostSentence {
    let mut choices = vec![
        model_choice(selection.model.as_deref()),
        effort_choice(selection.effort.as_ref()),
    ];
    if selection.container.is_some() {
        choices.push(Choice::words("container"));
    }
    append_choices(sentence, &choices)
}

/// The wrapper as it appears in the editor, named in recents because it can distinguish otherwise identical
/// setups. The session card's agent summary has its own, narrower list of choices.
pub(super) fn wrapper_summary(selection: &LaunchSelection) -> Option<Choice> {
    let prefix = joined(selection.wrapper_prefix.as_deref());
    (!prefix.is_empty()).then(|| Choice::labelled("Wrapper: ", &prefix))
}

/// A recent setup's complete choices for speech and hover help, appended to `sentence`. Use the same current agent
/// name as the visible row and keep the saved ID when it can distinguish registrations with the same display name.
pub fn selection_summary(
    sentence: HostSentence,
    selection: &LaunchSelection,
    collections: &Collections,
) -> HostSentence {
    let sentence = summary_without_wrapper(sentence, selection, collections);
    match wrapper_summary(selection) {
        Some(wrapper) => wrapper.append_to(sentence.text(" · ")),
        None => sentence,
    }
}

/// Retired container choices remain in history, but search must never prefer one as usable when the pick
/// itself would refuse it (R-TWC9W).
pub(super) fn retired_setup(selection: &LaunchSelection) -> bool {
    selection.container.is_some()
}

/// Whether a recent setup ran an experimental integration, which its row marks with the amber badge (R-X7A0R). A
/// registered agent's setup never is: only a built-in agent type carries the mark, and only through
/// `LaunchHarness::is_experimental` (R-48XTJ).
pub(super) fn experimental_setup(selection: &LaunchSelection) -> bool {
    selection.custom_agent.is_none() && selection.harness.is_experimental()
}

/// The choices before the wrapper, or for a shell just the harness and a retired container, appended to `sentence`. The
/// search row draws the wrapper in its own space.
///
/// An experimental integration's name is followed by " · Experimental" here. These words are a recent setup's
/// accessible name and hover help in both the start column and the search results, and no row draws them, so this is
/// how a screen reader and the tooltip say what the row's amber badge shows (R-X7A0R, R-4J7VJ).
///
/// A registered agent's name and ID, the model, a custom effort and Custom's flags are each a host part of their own,
/// so each gets its own direction isolate (R-V21EK). Clone and Replace with also show a saved retired agent's choices
/// through this, where a right-to-left model ID could otherwise reorder the words of a line the user reads before
/// choosing another agent.
pub(super) fn summary_without_wrapper(
    sentence: HostSentence,
    selection: &LaunchSelection,
    collections: &Collections,
) -> HostSentence {
    if selection.harness.is_shell() {
        let sentence = sentence.text(format!("{} shell", harness_label(selection.harness)));
        return if selection.container.is_some() {
            sentence.text(" · container")
        } else {
            sentence
        };
    }
    let sentence = match selection.custom_agent.as_deref() {
        Some(id) => {
            let name = crate::harness::custom_name(id, collections);
            if name.raw() == id {
                sentence.host(&HostText::from_host(id))
            } else {
                sentence
                    .host(&name)
                    .text(" (")
                    .host(&HostText::from_host(id))
                    .text(")")
            }
        }
        None if experimental_setup(selection) => sentence.text(format!(
            "{} · {EXPERIMENTAL_BADGE}",
            harness_label(selection.harness)
        )),
        None => sentence.text(harness_label(selection.harness)),
    };
    let sentence = Choice::permission(permission_value(selection))
        .append_to(summary_before_permissions(sentence.text(" · "), selection).text(" · "));
    match &selection.permission_flags {
        Some(flags) => sentence
            .text(" · ")
            .host(&HostText::from_host(join_permission_flags(flags))),
        None => sentence,
    }
}
