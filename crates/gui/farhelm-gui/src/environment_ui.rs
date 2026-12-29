//! The GUI's words for disposable-environment providers: one exhaustive answer per provider for each thing the GUI says
//! differently about a Tensorlake sandbox and a container.
//!
//! AGENTS.md ("Code rules") puts every provider's UI wording in one exhaustive UI module, so that adding a provider
//! fails to compile until it has chosen its own words, and no shared code compares providers. This is that module for
//! the GPUI app, ported from the old app's `environment_ui.rs` at the reference commit. It holds only what a GPUI
//! surface has needed so far, starting with an agent's environment-launch approval card; the launcher's and host
//! management's environment surfaces add their own methods here as they are ported, rather than starting a second
//! module. The Hosts panel's deletion of a sandbox or container and its details take theirs from here too
//! (`host_delete_label`, `delete_consequence`, `deleting_detail`, `locality_label`). The session list's and the session
//! view's environment session rows, controls and suspended card take theirs from the section on a session's own
//! environment below. The launcher's Runs on switch, its note and its refusals take their words from here (`segment`,
//! `launch_help`, `recipe_refusal`, [`target_label`]), and so do New sandbox's account prerequisites and the Host
//! menu's tag for them, its recipes' mark and size, the setup line's reminder and Settings button (`launch_offer_tag`,
//! `recipe_listing`, `setup_words`), the question it asks before creating a billed sandbox (`creation_question`), and
//! the only recipe refusal the template editor's copy of the switch makes (`base_refusal`). Where a new environment
//! starts isn't a matter of words and is the same rule for every provider, so it's in
//! `crate::launcher::destination_rows`. The launcher's wake of an existing sandbox or container before a launch takes
//! its pill's verb and every one of its failures from here (`wake_words`). Settings takes its provider lists from here
//! too ([`skip_session_confirmations_help`] and [`IDLE_AUTO_SUSPEND`]).

use std::collections::HashSet;

use farhelm_proto::environment::{CreationOwnership, CreationProposal, CreationScope};
use farhelm_proto::host_appearance::HostIcon;
use farhelm_proto::recipes::{DiskShortfall, RecipeBase, RecipeView};
use farhelm_proto::tensorlake::{Settings, SshKeyStatus};
use farhelm_proto::ui_channel::HostView;
use farhelm_proto::{LaunchTarget, LifecycleDirection, Place, ProviderKind, SuspendCause};

use gpui::{ElementId, SharedString};

use crate::assets::Icon;
use crate::components::HoverHelp;
use crate::host_text::{HostSentence, HostText, Line};
use crate::hosts::identity::display_name;
use crate::local_time::{self, Zone};
use crate::settings::{Link, Section};

/// What Settings says about a recipe whose disk is smaller than its snapshot needs, one text per place that says it
/// ([`ProviderUi::disk_shortfall_words`]).
pub(crate) struct DiskShortfallWords {
    /// The recipe row's warning beside its other out-of-date reasons.
    pub(crate) row: String,
    /// The row's preparation line, in place of any promise of readiness.
    pub(crate) not_ready: String,
    /// What follows a failed or stopped preparation, in place of the promise to try again. It starts with a space.
    pub(crate) after_failure: &'static str,
    /// The editor's note under Size, shown before the smaller disk is saved.
    pub(crate) before_save: String,
}

/// The launcher needs these facts even with no recipes. Keep provider settings behind
/// this boundary so adding another place doesn't make it depend on Tensorlake.
#[derive(Clone, Debug)]
pub struct LaunchAvailability {
    refusal: Option<Remedy>,
    skip_authorized: bool,
}

impl From<Settings> for LaunchAvailability {
    fn from(account: Settings) -> Self {
        Self {
            refusal: tensorlake_refusal(&account),
            skip_authorized: account.create_without_asking,
        }
    }
}

/// Use the same account read for the menu's tag, the recipes, the setup line and the opening skip decision.
/// Recipe pushes may withdraw a skip but cannot grant one to an already open launcher.
pub(crate) fn read_launch_availability(
    cx: &mut gpui::App,
    done: impl FnOnce(Result<LaunchAvailability, HostText>, &mut gpui::App) + 'static,
) {
    if let Ok(path) = farhelm_helm_client::ApiPath::api(&["tensorlake"]) {
        crate::operations::read::<Settings>(path, "GET /api/tensorlake", cx, move |answer, cx| {
            done(answer.map(Into::into), cx);
        });
    }
}

/// What the user must fix before an account or a recipe can be used: the app's words, then the helm's reason when it
/// gave one, and the setting that fixes it when there is one. The words and the reason are kept apart because the reason
/// is host text. Where it is drawn it needs its own direction isolate, while an accessible name takes the escaped words
/// alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remedy {
    words: SharedString,
    reason: Option<HostText>,
    /// Where to fix it, set by the code that chose the words (R-9BKQW). `None` when no setting would help.
    fix: Option<Link>,
}

impl Remedy {
    /// The app's own words, with nothing from the helm and no setting to open.
    pub(crate) const fn app(words: SharedString) -> Self {
        Self {
            words,
            reason: None,
            fix: None,
        }
    }

    /// The app's own words for something the user fixes at `fix`.
    fn fixed_at(words: impl Into<SharedString>, fix: Link) -> Self {
        Self {
            fix: Some(fix),
            ..Self::app(words.into())
        }
    }

    /// The helm's words alone, such as a failed read's.
    pub(crate) fn host(reason: HostText) -> Self {
        Self {
            reason: Some(reason),
            ..Self::app(SharedString::new_static(""))
        }
    }

    /// The setting that fixes it, if one does.
    pub(crate) fn fix(&self) -> Option<&Link> {
        self.fix.as_ref()
    }

    /// The sentence to draw, as the element `id`. One remedy can be on screen several times, so the caller names it.
    pub(crate) fn sentence(&self, id: impl Into<gpui::ElementId>) -> HostSentence {
        let sentence = HostSentence::new(id).text(self.words.clone());
        match &self.reason {
            Some(reason) => sentence.host(reason),
            None => sentence,
        }
    }

    /// The words alone, for a place that draws them inside something else: a recipe's option, or after "Not launched."
    pub(crate) fn line(&self) -> Line {
        match &self.reason {
            Some(_) => self.sentence("remedy").into(),
            None => self.words.clone().into(),
        }
    }
}

/// Whether the provider account has what a snapshot build needs before it can start. Settings and the launcher read the
/// account separately, so each makes its own, and both get the words a refused launch gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AccountCheck {
    /// No read has answered. Nothing may start, and nothing is known to be missing.
    Unread,
    /// Something is missing or unreadable.
    Refused(Remedy),
    /// Everything Farhelm can check is there. It cannot check that the SSH key is registered.
    Ready,
}

impl AccountCheck {
    /// The check for the account as the helm answered it.
    pub(crate) fn of(account: &Settings) -> Self {
        tensorlake_refusal(account).map_or(Self::Ready, Self::Refused)
    }
}

impl LaunchAvailability {
    /// The same check from the facts a launch kept.
    pub(crate) fn check(&self) -> AccountCheck {
        self.refusal
            .clone()
            .map_or(AccountCheck::Ready, AccountCheck::Refused)
    }

    /// These facts, read again while a launcher that opened with `opening` is still open. A later read can show a key
    /// the user has just saved, but only the opening one may allow a create without the question, so this never turns
    /// that on (R-H5QV0).
    pub(crate) fn read_again(self, opening: Option<&LaunchAvailability>) -> Self {
        Self {
            skip_authorized: self.skip_authorized
                && opening.is_some_and(|opening| opening.skip_authorized),
            ..self
        }
    }
}

/// The hover help of the snapshot actions on [`ProviderUi::SNAPSHOTS`], the one provider that has them. It is here with
/// the rest of the provider's words, though `crate::settings`' recipe builds decide which action a recipe offers. Build
/// and Retry say before the press that they bill.
pub(crate) const SNAPSHOT_BUILD_HELP: &str = "Build this recipe's snapshot in a temporary Tensorlake sandbox, which bills while it runs. Register Farhelm's SSH \
     key with Tensorlake first.";
/// Rebuild's help: that it bills too, and what happens to the old snapshot and to the sandboxes already made from it.
pub(crate) const SNAPSHOT_REBUILD_HELP: &str = "Build a fresh snapshot in a temporary Tensorlake sandbox, which bills while it runs. The old snapshot is deleted \
     once the new one is ready. Existing sandboxes keep running.";
/// Retry's help, after a failed first build or a failed rebuild.
pub(crate) const SNAPSHOT_RETRY_HELP: &str =
    "Start the snapshot build again in a temporary Tensorlake sandbox, which bills while it runs";

/// The first prerequisite missing from the account. It disables each recipe and tags the menu entry, which stays
/// available so the user can find it before any setup (R-W2PMD).
fn tensorlake_refusal(account: &Settings) -> Option<Remedy> {
    if !account.api_key_set {
        return Some(Remedy::fixed_at(
            "Save a Tensorlake API key in Settings → Tensorlake",
            Link::TensorlakeKey,
        ));
    }
    match &account.ssh_key {
        SshKeyStatus::NotCreated => Some(Remedy::fixed_at(
            "Create Farhelm's SSH key in Settings → Tensorlake",
            Link::TensorlakeSshKey,
        )),
        // The key exists and the helm cannot read it. No setting changes that, so there is no link.
        SshKeyStatus::Unavailable { reason } => Some(Remedy {
            words: "Farhelm's local SSH key is unavailable: ".into(),
            reason: Some(HostText::from_host(reason.as_str())),
            fix: None,
        }),
        SshKeyStatus::Ready { .. } => None,
    }
}

// Add host. The kind picker describes all its choices together. The form
// and setup answers below describe only the provider the user chose.
pub(crate) const ADD_HOST_HELP: &str = "Add host: connect a machine or create a Tensorlake sandbox";
pub(crate) const HOST_KIND_HELP: &str =
    "Host kind: a machine you reach over SSH, or a new Tensorlake sandbox";

/// The providers Add host can offer. A session-only provider has no form
/// to open and no creation plan to offer on a setup rerun.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StandaloneUi {
    Tensorlake,
}

impl StandaloneUi {
    /// The same provider choice governs the kind picker and setup recovery.
    pub(crate) fn for_provider(provider: ProviderKind) -> Option<Self> {
        match provider {
            ProviderKind::Tensorlake => Some(Self::Tensorlake),
            ProviderKind::Podman => None,
        }
    }

    pub(crate) fn provider(self) -> ProviderKind {
        match self {
            Self::Tensorlake => ProviderKind::Tensorlake,
        }
    }

    /// Add uses this mark until a host exists. A rerun keeps the icon
    /// the user chose for the registered host.
    pub(crate) fn icon(self) -> HostIcon {
        match self {
            Self::Tensorlake => HostIcon::Cloud,
        }
    }

    pub(crate) fn kind(self) -> &'static str {
        match self {
            Self::Tensorlake => "Tensorlake sandbox",
        }
    }

    pub(crate) fn kind_help(self) -> &'static str {
        match self {
            Self::Tensorlake => "Create a Tensorlake sandbox from a saved recipe",
        }
    }

    pub(crate) fn subtitle(self) -> &'static str {
        match self {
            Self::Tensorlake => "A Tensorlake sandbox created from a recipe",
        }
    }

    /// Both Continue and Re-run setup can generate the key before there
    /// is a plan to confirm, even when the account skips confirmation.
    pub(crate) fn probe_note(self) -> &'static str {
        match self {
            Self::Tensorlake => {
                "Farhelm may create its Tensorlake SSH key if missing, even if you cancel later. \
                 You still need to register a new key with Tensorlake."
            }
        }
    }

    /// Prefix the separately escaped host name.
    pub(crate) fn create_title(self) -> &'static str {
        match self {
            Self::Tensorlake => "Create Tensorlake sandbox · ",
        }
    }

    pub(crate) fn create_label(self) -> &'static str {
        match self {
            Self::Tensorlake => "Create sandbox",
        }
    }

    pub(crate) fn create_help(self) -> &'static str {
        match self {
            Self::Tensorlake => "Create this sandbox using the plan above",
        }
    }

    pub(crate) fn cancel_help(self) -> &'static str {
        match self {
            Self::Tensorlake => "Close without creating a sandbox",
        }
    }

    pub(crate) fn back_help(self) -> &'static str {
        match self {
            Self::Tensorlake => "Go back to the host's name and recipe without creating a sandbox",
        }
    }
}

/// Tensorlake's Add form can create a missing key, so its account
/// remedies differ from the launcher's even for the same recipe.
pub(crate) mod tensorlake_add {
    use super::{HostSentence, HostText};

    pub(crate) const ACCOUNT_NOT_SENT: &str =
        "Not connected to the helm — couldn't load Tensorlake settings.";
    pub(crate) const NAME_HELP: &str = "Shown in the navigation rail and session list. In Tensorlake, the sandbox is named farhelm-host-…";
    pub(crate) const NAME_TOOLTIP: &str =
        "How this sandbox is labeled in the navigation rail and session list";
    pub(crate) const RECIPE_HELP: &str =
        "What the sandbox runs. New recipe… opens the editor here.";
    pub(crate) const RECIPE_TOOLTIP: &str = "Software and machine size for the sandbox";
    pub(crate) const NEED_API_KEY: &str =
        "Save a Tensorlake API key in Settings → Tensorlake before adding a sandbox.";
    pub(crate) const OPEN_SETTINGS: &str = "Open Settings → Tensorlake";
    pub(crate) const SETTINGS_HELP: &str = "Open Tensorlake settings to add your API key";
    pub(crate) const EXPECTED_PLAN: &str = "The helm did not return a Tensorlake creation plan";
    pub(crate) const UNEXPECTED_PLAN: &str = "The helm returned a Tensorlake plan for an SSH host";
    pub(crate) const LOADING_SETTINGS: &str = "Loading Tensorlake settings…";
    pub(crate) const RETRY_SETTINGS: &str = "Try loading Tensorlake settings again";
    pub(crate) const CONTINUE_HELP: &str =
        "Review the plan or, if confirmation is off, create the sandbox now";
    pub(crate) const MOVED_ON: &str = "Press Continue again to see the sandbox's size and billing.";

    /// Only enabled options can promise to create from the named recipe.
    pub(crate) fn recipe_choice_help(recipe: &str) -> HostSentence {
        HostSentence::new("add-recipe-choice")
            .text("Create the sandbox from the recipe ")
            .host(&HostText::from_host(recipe))
    }
}

/// Add host and New sandbox explain the same scope in the same words.
/// The launcher owns its inline answers and setup owns the numbered plan
/// and Copy plan. Neither consults the live catalog to word a question.
/// An agent's approval card takes only the size and the work from here: its
/// shorter consequence is [`ProviderUi::agent_launch_consequence`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CreationSummary {
    /// Raw name from the offer. Render it as host text in either question.
    pub(crate) recipe: String,
    /// Allocation frozen with the offer, including the disk limit.
    pub(crate) size: String,
    /// All permitted billed work, even if a fresh snapshot makes it unlikely.
    pub(crate) work: String,
    /// Running and suspended costs, both idle timers and who deletes the sandbox.
    pub(crate) consequence: String,
    /// Visible name of the provider's pricing page.
    pub(crate) link_label: &'static str,
    /// Fixed provider URL, independent of recipe and host input.
    pub(crate) link_url: &'static str,
    /// Where the link opens, for keyboard and pointer users.
    pub(crate) link_help: &'static str,
}

impl CreationSummary {
    /// Only billed sandboxes have a creation question. A setup rerun can
    /// belong to either lifetime, so the frozen ownership decides both the
    /// disconnected timeout and what happens after the last session goes.
    /// Keep these terms in sync with Copy plan in the helm's
    /// environment::tensorlake_creation::setup_disclosure.
    pub(crate) fn new(scope: &CreationScope) -> Option<Self> {
        match scope.place.provider() {
            ProviderKind::Podman => None,
            ProviderKind::Tensorlake => {
                let size = scope.size?;
                let minutes = farhelm_proto::DEFAULT_IDLE_AUTO_SUSPEND_MINUTES;
                let (timeout, deletion) = match scope.ownership {
                    // A setup retry can recover a session-owned host whose
                    // launch failed before the first session was created.
                    CreationOwnership::Session => (
                        "Tensorlake suspends the idle sandbox after 30 minutes without a Farhelm connection.",
                        "Deleting its last session irreversibly removes the sandbox, every process, its files and snapshots, \
                         except any snapshot that a recipe on this helm \
                         uses as its base. If the sandbox has no sessions, delete it in Hosts.",
                    ),
                    CreationOwnership::Standalone => (
                        "On Usage Credits, Tensorlake suspends the idle sandbox after 24 hours without a Farhelm connection.",
                        "This sandbox stays until you delete it in Hosts.",
                    ),
                };
                Some(Self {
                    recipe: scope.recipe.clone(),
                    size: format!(
                        "{} · {} GB memory · {} GB disk",
                        cpu_count(size.cpus),
                        size.memory_gb,
                        size.disk_gb
                    ),
                    work: tensorlake_work(scope, size),
                    consequence: format!(
                        "The sandbox bills while running. Suspend preserves its processes and files, and only snapshot \
                         storage bills while suspended. While Farhelm is connected, it suspends idle sandboxes after \
                         {minutes} minutes by default (you can change the delay or turn auto-suspend off in Settings → Hosts). \
                         {timeout} Farhelm never resumes a sandbox on its own. {deletion}"
                    ),
                    link_label: "Tensorlake pricing",
                    link_url: "https://www.tensorlake.ai/pricing",
                    link_help: "Open Tensorlake's pricing page in your browser",
                })
            }
        }
    }
}

/// A fresh snapshot can make the current plan shorter without changing the
/// work the provider may have to do by the time the user accepts.
fn tensorlake_work(scope: &CreationScope, size: farhelm_proto::recipes::RecipeSize) -> String {
    let limits = |prefix: &str| {
        format!(
            "{prefix} {}, {} GB memory and up to {} GB disk",
            cpu_count(size.cpus),
            size.memory_gb,
            size.disk_gb
        )
    };
    match (scope.allow_build, scope.allow_prepare) {
        (true, true) => format!(
            "Farhelm may use billed temporary sandboxes to build a missing snapshot \
             and to prepare a snapshot if needed{}.",
            limits(". Each temporary sandbox can use")
        ),
        (true, false) => format!(
            "Farhelm may use a billed temporary sandbox to build a missing snapshot{}.",
            limits(". It can use")
        ),
        (false, true) => format!(
            "If Farhelm needs to prepare a snapshot, Tensorlake bills for a temporary sandbox{}. \
             Farhelm won't build a missing snapshot.",
            limits(" using")
        ),
        // The probe can offer recovery before it knows whether a pending
        // create succeeded. Promise only what the plan rules out.
        (false, false) => "Setup will not build or prepare a snapshot.".to_owned(),
    }
}

/// Until the registry identifies the provider, even a tabless Stop might leave a billed machine running.
pub(crate) const STOP_UNRESOLVED: &str = "Farhelm can't tell whether this session runs in a billed sandbox. Check Hosts before stopping the session.";

/// [`STOP_UNRESOLVED`] for a Stop question that is still open after Confirm sent nothing: it says that the session wasn't
/// stopped, and that the dialog has to be closed to reach Hosts.
pub(crate) const STOP_UNRESOLVED_IN_QUESTION: &str = "This session wasn't stopped, because Farhelm can't tell whether it runs in a billed sandbox. Close this dialog and check Hosts.";

/// One provider, seen through the GUI's vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ProviderUi(pub(crate) ProviderKind);

/// Both marked controls describe the effect on sessions outside the selection.
pub(crate) const BULK_STOP_AND_SUSPEND_HELP: &str = "Stop marked sessions and suspend their sandboxes or containers. Other sessions freeze until Resume.";
/// The user chooses sessions, but Suspend affects the entire host.
pub(crate) const BULK_SUSPEND_HELP: &str =
    "Freeze all sessions in the same sandboxes or containers as the marked sessions.";
/// Use only when every eligible environment is frozen.
pub(crate) const BULK_RESUME_HELP: &str = "Resume the sandboxes or containers for marked sessions, including any other sessions frozen there.";
/// Starting a stopped container cannot restore the processes it lost.
pub(crate) const BULK_START_HELP: &str = "Resume or start the sandboxes or containers for marked sessions. Sessions in stopped containers come back exited or interrupted.";

/// Disabled bulk Stop must explain why even an ordinary host is ineligible while the registry is unavailable.
pub(crate) const BULK_STOP_UNRESOLVED: &str = "Farhelm can't tell which marked sessions run in billed sandboxes. Check Hosts before stopping them.";

/// No single remedy covers all marked sessions. A disabled button can't leave advice on each row.
pub(crate) const MIXED_STOP_EXCLUSIONS: &str = "Each marked session is retired, needs Stop and suspend, runs on a host Farhelm can't verify, or is in a sandbox or container that's being deleted or couldn't be deleted.";

/// Keep the button help conditional when every Delete targets an individual session (R-FMMJV).
pub(crate) const BULK_DELETE_HELP: &str = "Delete the listed sessions. Any sandbox or container whose last session is deleted will be removed too.";

/// Several listed sessions can go with one host. Count that host once wherever the question or a
/// disabled control names what goes, even if the sessions are far apart in sidebar order.
#[derive(Default)]
struct ProviderCounts {
    sandboxes: HashSet<i64>,
    containers: HashSet<i64>,
}

impl ProviderCounts {
    /// The fixed warning and both sets of controls must agree on which provider a host represents.
    fn include(&mut self, host: i64, ui: ProviderUi) {
        match ui.0 {
            ProviderKind::Tensorlake => self.sandboxes.insert(host),
            ProviderKind::Podman => self.containers.insert(host),
        };
    }

    /// The warning, list punctuation and disabled controls all need the same provider groups.
    /// Destructure every field here and in `names` so adding a provider requires revisiting both.
    fn presence(&self) -> (bool, bool) {
        let Self {
            sandboxes,
            containers,
        } = self;
        (!sandboxes.is_empty(), !containers.is_empty())
    }

    /// Choose each noun's number independently. The batch might take one sandbox and two containers.
    /// Use the same counts for the question ("2 whole sandboxes"), its answer ("2 sandboxes")
    /// and the help. Without a count the help can refer to "the sandboxes" instead.
    fn names(&self, conjunction: &str, after_count: Option<&str>) -> String {
        let Self {
            sandboxes,
            containers,
        } = self;
        let mut names = String::new();
        for (count, singular, plural) in [
            (sandboxes.len(), "sandbox", "sandboxes"),
            (containers.len(), "container", "containers"),
        ] {
            if count == 0 {
                continue;
            }
            if !names.is_empty() {
                names.push_str(conjunction);
            }
            if let Some(suffix) = after_count {
                names.push_str(&count.to_string());
                names.push_str(suffix);
                names.push(' ');
            }
            names.push_str(if count == 1 { singular } else { plural });
        }
        names
    }
}

/// A whole-host Delete broadens the scope of consent. Rebuild all three together on a reword.
pub(crate) struct BulkDeleteWords {
    pub(crate) title: String,
    pub(crate) answer: String,
    pub(crate) help: String,
}

/// Only count hosts the helm will delete outright. Even a complete listing cannot tell us
/// whether a connected host will lose its last session (R-FMMJV).
pub(crate) fn bulk_whole_delete_words(
    session_count: usize,
    whole_hosts: impl Iterator<Item = (i64, ProviderUi)>,
) -> BulkDeleteWords {
    let mut hosts = ProviderCounts::default();
    for (host, ui) in whole_hosts {
        hosts.include(host, ui);
    }
    let sessions = if session_count == 1 {
        "session"
    } else {
        "sessions"
    };
    let names = hosts.names(" and ", None);
    // With both kinds, the sessions are the first item of a three-part list. Repeat
    // "whole" so it clearly applies to both kinds, even when one is singular.
    let whole = hosts.names(", and ", Some(" whole"));
    let (title, answer) = if hosts.presence() == (true, true) {
        (
            format!("Delete {session_count} {sessions}, {whole}?"),
            format!("Delete {sessions}, {}", hosts.names(", and ", Some(""))),
        )
    } else {
        (
            format!("Delete {session_count} {sessions} and {whole}?"),
            format!("Delete {sessions} and {names}"),
        )
    };
    BulkDeleteWords {
        title,
        answer,
        help: format!(
            "Delete the listed {sessions} and everything in the {names} marked for full deletion."
        ),
    }
}

/// Deletion disables the same controls after a failure as while it runs. Keep the groups separate
/// so the user knows which deletions need a retry, including a failure beside a running deletion.
pub(crate) fn bulk_deleting_unavailable(
    session_count: usize,
    deleting_hosts: impl Iterator<Item = (i64, ProviderUi, bool)>,
) -> String {
    let mut running = ProviderCounts::default();
    let mut failed = ProviderCounts::default();
    for (host, ui, failure) in deleting_hosts {
        if failure {
            failed.include(host, ui);
        } else {
            running.include(host, ui);
        }
    }
    // Stop leaves retired sessions out. A single target can be one of several marks.
    let owner = if session_count == 1 {
        "a marked session's"
    } else {
        "the marked sessions'"
    };
    if failed.presence() == (false, false) {
        format!(
            "Farhelm is deleting {owner} {}.",
            running.names(" and ", None)
        )
    } else if running.presence() == (false, false) {
        format!(
            "Deleting {owner} {} failed. Open Hosts to retry.",
            failed.names(" and ", None)
        )
    } else {
        // A provider can appear on both sides. Counts make it clear these are distinct hosts.
        format!(
            "Farhelm is deleting {}. Deletion failed for {}. Open Hosts to retry.",
            running.names(" and ", Some("")),
            failed.names(" and ", Some(""))
        )
    }
}

/// One fixed warning per nonempty Delete lane, regardless of how many rows carry it. In a batch that deletes a whole
/// sandbox and one session in a container, each warning has to name just the environment it applies to.
/// The rows spell out when a shared checkout or a recipe's base snapshot survives.
pub(crate) fn bulk_delete_warning(
    providers: impl Iterator<Item = (i64, ProviderUi)>,
    whole: bool,
) -> Option<String> {
    let mut hosts = ProviderCounts::default();
    for (host, ui) in providers {
        hosts.include(host, ui);
    }
    let (plural, singular) = match hosts.presence() {
        (false, false) => return None,
        (true, false) => ("sandboxes", "sandbox"),
        (false, true) => ("containers", "container"),
        (true, true) => ("sandboxes and containers", "sandbox or container"),
    };
    Some(if whole {
        format!(
            "Farhelm will permanently delete each {singular} listed for removal, including all its files and \
             sessions. Its checkouts skip Trash."
        )
    } else {
        format!(
            "Checkouts in {plural} skip Trash. Deleting the last session permanently removes the entire {singular} and \
             all its files."
        )
    })
}

/// A sibling's Stop failed. This line belongs to a session that stopped successfully,
/// so don't offer to retry Suspend while another selected session may still be running.
pub(crate) const STOP_FAILED: &str =
    "Farhelm didn't suspend this sandbox or container because another session failed to stop.";
/// All selected sessions stopped, but at least one reported unfinished cleanup.
pub(crate) const CLEANUP_INCOMPLETE: &str =
    "Farhelm didn't suspend this sandbox or container because cleanup was incomplete.";
/// The provider refused suspension after every selected session stopped cleanly.
pub(crate) const SUSPEND_FAILED: &str =
    "This session stopped, but Farhelm couldn't suspend its sandbox or container.";

/// A changed Stop set can invalidate consent even when the host itself is unchanged.
pub(crate) const SELECTION_CHANGED: &str =
    "The selection changed. Check the sessions and try again.";
pub(crate) const CHECKING: &str = "Wait for the current activity check to finish.";
/// Why a bulk Suspend leaves out a sandbox or container that an earlier activity check was still reading. The line
/// outlasts that check, so it says what happened instead of asking for a wait.
pub(crate) const EARLIER_CHECK: &str =
    "An earlier activity check here was still running. Try again.";
pub(crate) const UNCERTAIN_ACTIVITY: &str = "Farhelm couldn't verify all activity here. Suspending may interrupt work or freeze sessions missing from this list.";
pub(crate) const ACTIVE_WORK: &str = "Suspending may interrupt work in progress.";

/// The host groups below the title identify which sessions stop, which freeze and which are skipped.
/// Use the same verb in the title and on the confirming button even when only one host remains.
pub(crate) fn bulk_question(stop: bool) -> (&'static str, &'static str, &'static str) {
    if stop {
        (
            "Stop and suspend?",
            "Stop and suspend",
            "Stop the listed sessions and suspend each sandbox or container where every Stop finishes cleanly",
        )
    } else {
        (
            "Suspend sandboxes or containers?",
            "Suspend",
            "Freeze all processes in the listed sandboxes or containers until you resume them",
        )
    }
}

impl ProviderUi {
    /// The cost of keeping processes frozen belongs beside each host in a mixed selection.
    pub(crate) fn bulk_suspend_caveat(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "Only snapshot storage bills while the sandbox is suspended."
            }
            ProviderKind::Podman => {
                "Suspending frees CPU. The container still uses memory on the container host."
            }
        }
    }
}

/// What Stop and suspend closes before freezing the environment, as shown by the session row. Every wording built from
/// it names only what the row shows: a terminal tab is mentioned only when the row lists one, as plain Stop's question
/// does (R-T55JR), while the request's own guard refuses if a tab opens after the click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StopTarget {
    /// The main program has ended and there are no open tabs. Stop can still clean up its remaining processes.
    EndedWithoutTabs,
    /// The session's main program has already ended. Name the number of tabs the user saw.
    Tabs(usize),
    /// The main program, named by the word, is running and the session has no open terminal tabs. Stop ends the
    /// program alone.
    ProgramWithoutTabs(&'static str),
    /// The main program, named by the word, is running and the session has open terminal tabs. Stop ends the program
    /// and closes the tabs.
    ProgramWithTabs(&'static str, usize),
}

impl StopTarget {
    /// Both ways to choose Stop and suspend explain what Resume cannot bring back.
    /// The leading space belongs to the extra sentence so an empty note adds nothing.
    pub(super) fn resume_note(self) -> String {
        match self {
            Self::ProgramWithoutTabs(program) => {
                format!(" The stopped {program} does not continue.")
            }
            Self::ProgramWithTabs(program, count) => {
                let tabs = if count == 1 { "tab" } else { "tabs" };
                format!(" The stopped {program} and closed {tabs} do not continue.")
            }
            Self::Tabs(1) => " The closed tab stays closed.".into(),
            Self::Tabs(_) => " The closed tabs stay closed.".into(),
            Self::EndedWithoutTabs => String::new(),
        }
    }

    /// The primary Stop and the two ways to choose Stop and suspend all end the same program
    /// and tabs. Share their button help so none of them claims it closes tabs the user didn't see.
    pub(crate) fn action(self) -> String {
        match self {
            Self::ProgramWithoutTabs(program) => format!("Stop this session's {program}"),
            Self::ProgramWithTabs(program, 1) => {
                format!("Stop this session's {program} and close its terminal tab")
            }
            Self::ProgramWithTabs(program, _) => {
                format!("Stop this session's {program} and close its terminal tabs")
            }
            Self::Tabs(1) => "Close this session's terminal tab".into(),
            Self::Tabs(_) => "Close this session's terminal tabs".into(),
            Self::EndedWithoutTabs => "Finish stopping this session".into(),
        }
    }
}

/// The place row of an agent's environment-launch card, as [`ProviderUi::agent_launch_place`] words it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AgentLaunchPlace {
    /// A labelled row whose value is the name of the host the place is on, which the card supplies as host text.
    NamedHost(&'static str),
    /// A label and this app's own words, for a place with no host of the user's to name.
    Note(&'static str, &'static str),
}

/// The session launcher's words for one wake of an existing environment host, as [`ProviderUi::wake_words`] chooses
/// them for its provider and for whether the host started out Stopped. The wake holds one of these for its whole life,
/// so its pill, its refusals and its deadlines all speak of the same action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WakeWords {
    /// The preparation pill's verb, ahead of the host's name: "Resuming " or "Starting ".
    pub(crate) status: &'static str,
    /// The lead ahead of the helm's own reason when the wake's Resume is refused in its reply, or fails later and the
    /// helm publishes that failure under the wake's request tag: "Resuming the host failed: " or, for a stopped
    /// container, "Starting the host failed: ".
    pub(crate) failed_lead: &'static str,
    /// A new provider diagnosis on the pushed host ([`ProviderUi::wake_failed`]).
    pub(crate) diagnosed: &'static str,
    /// The host left the registry while the launch waited.
    pub(crate) removed: &'static str,
    /// The launcher could not even send its Resume again after a busy reply.
    pub(crate) unasked: &'static str,
    /// The host went back to sleep (a new suspension, or a container stopped again) while the launch waited.
    pub(crate) suspended_again: &'static str,
    /// The provider work finished but no fresh connection arrived within the launcher's minute.
    pub(crate) unconnected: &'static str,
    /// The same expiry for a managed checkout, which also says that nothing was launched, the checkout flow's
    /// established refusal.
    pub(crate) checkout_unconnected: &'static str,
}

#[warn(clippy::wildcard_enum_match_arm)]
impl ProviderUi {
    /// The environment has already gone, so name its destination from
    /// the saved launch even if the container host has since been renamed.
    pub(crate) fn agent_launch_failed(
        self,
        line: HostSentence,
        recipe: &HostText,
        place: Option<&HostText>,
    ) -> HostSentence {
        let line = line
            .text("An agent couldn't launch a session from recipe ")
            .host(recipe);
        match self.0 {
            ProviderKind::Tensorlake => line.text(" on Tensorlake. Farhelm removed the sandbox."),
            ProviderKind::Podman => {
                let line = match place {
                    Some(host) => line.text(" on ").host(host),
                    None => line.text(" on an unknown host"),
                };
                line.text(". Farhelm removed the container.")
            }
        }
    }

    /// Add the machine the environment runs on to Hosts details. An
    /// account-backed environment has no separate place host to identify.
    pub(crate) fn place_detail(self, line: HostSentence, place: &HostText) -> HostSentence {
        match self.0 {
            ProviderKind::Tensorlake => line,
            ProviderKind::Podman => line.text(" · Container host: ").host(place),
        }
    }

    /// What an agent's environment-launch card says will happen on Allow. That card is the creation confirmation
    /// (R-VC2HW), so it carries the consequence the launcher's own footer does, billing
    /// included, in this app's words rather than the helm's.
    pub(crate) fn agent_launch_consequence(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "Allow creates a new Tensorlake sandbox for this session. It bills while running; Suspend stops CPU \
                 and memory billing, and deleting its last session removes the sandbox and its files."
            }
            ProviderKind::Podman => {
                "Allow creates a new container for this session on the container host. Deleting its last session \
                 removes the container and its files."
            }
        }
    }

    /// How an agent's environment-launch card names where the new environment goes. Decided here rather than from
    /// whether the card's place carries a host, so that a new provider has to choose its own words: a container lands
    /// on a container host the card names, while a Tensorlake sandbox has no host of the user's to name.
    pub(crate) fn agent_launch_place(self) -> AgentLaunchPlace {
        match self.0 {
            ProviderKind::Tensorlake => {
                AgentLaunchPlace::Note("creates", "a new Tensorlake sandbox")
            }
            ProviderKind::Podman => AgentLaunchPlace::NamedHost("new container on host"),
        }
    }

    /// The line a recipe's row in Settings → Recipes shows when the recipe's base cannot run on this provider, in place
    /// of the provider's build action. Tensorlake's is the old row's (`snapshot_status` in `tensorlake/recipes.rs` at
    /// the reference commit). Podman's follows the helm's own refusal of a container rebuild for such a base ("this
    /// recipe's base cannot run in a container"), since the old app drew no such line for a container place: its
    /// per-place rows listed only the places a base supports. A historical container place can still show its build
    /// status after a base change. Its disabled Rebuild uses these words to explain why it cannot run again there.
    pub(crate) fn recipe_base_unsupported(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => "This recipe's base cannot run on Tensorlake",
            ProviderKind::Podman => "This recipe's base cannot run in a container",
        }
    }

    /// Snapshot support is needed even when the account is absent from the
    /// pushed places. A shared base can lack a key and a container-only base
    /// needs its own explanation for the missing action.
    pub(crate) const SNAPSHOTS: Self = Self(ProviderKind::Tensorlake);

    /// Settings keeps the account's snapshot actions separate from each
    /// host's image Rebuild. A new detail type must choose its own presentation.
    pub(crate) fn recipe_place(details: &farhelm_proto::RecipePlaceDetails) -> RecipePlaceUi<'_> {
        match details {
            farhelm_proto::RecipePlaceDetails::Tensorlake(details) => {
                RecipePlaceUi::Snapshots(details)
            }
            farhelm_proto::RecipePlaceDetails::Podman { .. } => {
                RecipePlaceUi::Image(RecipePlaceWords {
                    building: "Preparing…",
                    ready: "Ready",
                    not_built: "Not built; builds on first launch",
                    cleanup_pending: "Cleanup from an earlier build is unfinished",
                    rebuild_help: "Build a new image on this host with updated Claude Code, Codex and recipe packages. Existing containers keep their files.",
                })
            }
        }
    }

    /// The version strings name the agents themselves. Treat each as
    /// host text, even if it looks like a plain version number. The
    /// account shows its versions on the snapshot line instead.
    pub(crate) fn image_versions(
        details: &farhelm_proto::RecipePlaceDetails,
    ) -> impl Iterator<Item = HostText> {
        let versions = match details {
            farhelm_proto::RecipePlaceDetails::Tensorlake(_) => [None, None],
            farhelm_proto::RecipePlaceDetails::Podman {
                claude_version,
                codex_version,
                ..
            } => [claude_version.as_deref(), codex_version.as_deref()],
        };
        versions.into_iter().flatten().map(HostText::from_host)
    }

    /// What a host's line and the launcher say when the recipe was edited after the host's image was built, or `None`
    /// when it was not. Launches keep using that image, so without this an edit looks applied when it is not.
    ///
    /// `can_rebuild` is whether the user could press Rebuild now. Where the place is unavailable or already working on
    /// the recipe, the words state the fact and leave out the advice. A snapshot's own lines name the base and the
    /// packages separately, so the account has nothing to say here.
    pub(crate) fn recipe_change(
        details: &farhelm_proto::RecipePlaceDetails,
        can_rebuild: bool,
    ) -> Option<&'static str> {
        match details {
            farhelm_proto::RecipePlaceDetails::Tensorlake(_) => None,
            farhelm_proto::RecipePlaceDetails::Podman {
                changed_since_built,
                ..
            } => changed_since_built.then_some(if can_rebuild {
                "Changed since this image was built; rebuild to apply"
            } else {
                "Changed since this image was built"
            }),
        }
    }

    /// The hover help of a sandbox's or container's own mark in its Hosts row, which names the machine itself, not a
    /// session in it ([`ProviderUi::mark_help`] is the session row's). True for every way such a host comes to be
    /// listed: a sandbox added from Add host or made for a session is reached over SSH like any remote host, and a
    /// container Farhelm made for a session runs on one of the user's container hosts, this machine included.
    pub(crate) fn host_mark_help(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => "Tensorlake sandbox, reached over SSH",
            ProviderKind::Podman => "Container on one of your container hosts",
        }
    }

    /// What a recipe's row in Settings → Recipes calls this provider's place when the place is the provider's account
    /// rather than a host: the name ahead of the row's built-snapshot and prepared-snapshot lines, which report that
    /// place, as a container place's line starts with its host's name ("Local (this machine) · Not built"). Without
    /// it, "No snapshot yet" and Build snapshot read as the whole recipe's state on a recipe used only for containers,
    /// as a real container run found. `None` for a provider whose places are all hosts, which their lines name.
    pub(crate) fn account_place(self) -> Option<&'static str> {
        match self.0 {
            ProviderKind::Tensorlake => Some("Tensorlake"),
            ProviderKind::Podman => None,
        }
    }

    /// The Hosts panel's command that removes a host of this provider, which deletes its machine: the host menu's item
    /// and the label and answer of its question (`hosts::remove`). The old app's `host_delete_label`.
    pub(crate) fn host_delete_label(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => "Delete sandbox",
            ProviderKind::Podman => "Delete container",
        }
    }

    /// The stale row and the card heading name what the provider confirmed missing (R-08DR0).
    pub(crate) fn missing_cause(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => "Sandbox no longer exists",
            ProviderKind::Podman => "Container no longer exists",
        }
    }

    /// Stop and Stop and suspend have the same obstacle, including on a standalone host.
    pub(crate) fn missing_stop_help(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => "This sandbox no longer exists",
            ProviderKind::Podman => "This container no longer exists",
        }
    }

    /// Point to the host's own confirmed Delete. A session's Delete can have a different scope.
    pub(crate) fn missing_advice(self) -> String {
        format!(
            "In Hosts, open this host’s menu and choose {}.",
            self.host_delete_label()
        )
    }

    /// The Hosts row already names the destination. Only the session card needs directions to Hosts.
    pub(crate) fn missing_message(self) -> String {
        format!(
            "{}. Open this host’s menu and choose {}.",
            self.missing_cause(),
            self.host_delete_label()
        )
    }

    /// The bell names what Delete targeted. Only the detail can say
    /// whether a sandbox might actually be gone despite the error.
    pub(crate) fn delete_failure_title(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => "Couldn't finish deleting the sandbox · ",
            ProviderKind::Podman => "Couldn't finish deleting the container · ",
        }
    }

    /// What that command removes, as its menu item's description and its answer's hover help (the old
    /// `host_delete_help`).
    pub(crate) fn host_delete_help(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "Terminate this Tensorlake sandbox and delete its snapshots"
            }
            ProviderKind::Podman => {
                "Delete this container, all its sessions, running processes and files"
            }
        }
    }

    /// Host Delete can destroy work missing from the helm's session list. Only the helm knows at removal time
    /// whether it has a record to identify a Tensorlake sandbox, so the question always covers both outcomes.
    pub(crate) fn delete_consequence(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "Delete the whole sandbox? Every session, running process, file, checkout, unpushed change and \
                 snapshot in it will be permanently removed, except any snapshot that a recipe on this helm \
                 uses as its base. This cannot be undone.\n\n\
                 If Farhelm has neither a sandbox ID nor a pending creation request, it removes only this host entry. \
                 Check Tensorlake for leftover sandboxes in case a crash or an older version lost the record."
            }
            ProviderKind::Podman => {
                "Delete the whole container? Every session, running process, file, checkout and unpushed change in \
                 it will be permanently removed. This cannot be undone."
            }
        }
    }

    /// The hover help of the Suspend answer of the Hosts panel's Suspend question, the old question's words for this
    /// provider's machine.
    pub(crate) fn host_suspend_help(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => "Pause this sandbox until you resume it",
            ProviderKind::Podman => "Pause this container until you resume it",
        }
    }

    /// Whom Farhelm asked to suspend or resume this provider's machine, as a changing host's details name it ("Asked
    /// Tensorlake to resume at …; waiting for confirmation"): the old `lifecycle_request_detail`'s `asked`.
    pub(crate) fn lifecycle_asked(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => "Tensorlake",
            ProviderKind::Podman => "the container host",
        }
    }

    /// Waking a host can't finish its setup. Give the remedy for the selected provider (R-6J06Y, R-45WQF, R-ESEV3).
    pub(crate) fn unfinished_wake_refusal(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "This sandbox's setup hasn't finished. Open Hosts to resume it and run setup again."
            }
            ProviderKind::Podman => {
                "This container's setup hasn't finished. Open Hosts to delete it, then start a new one."
            }
        }
    }

    /// The provider diagnosed a new failure while a launch waited for its existing host to wake. Match the remedy
    /// for the initiating phase so starting a stopped container never says it failed to resume frozen processes.
    pub(crate) fn wake_failed(self, stopped: bool) -> &'static str {
        match (self.0, stopped) {
            (ProviderKind::Tensorlake, _) => {
                "Tensorlake could not resume this host; check its details"
            }
            (ProviderKind::Podman, true) => {
                "The container host could not start this container; check its details"
            }
            (ProviderKind::Podman, false) => {
                "The container host could not resume this container; check its details"
            }
        }
    }

    /// Everything the session launcher says about one wake of an existing host of this provider, from its preparation
    /// pill to each way the wake can fail. `stopped` is whether the host was Stopped when the launch was pressed, the
    /// same fact [`ProviderUi::wake_failed`] takes: a stopped container is started from scratch, not resumed, so its
    /// wake says Starting, start and stopped where a sandbox's and a paused container's say Resuming, resume and
    /// suspended (R-0H0EZ: "Stopped is a container state of its own and is never labelled Suspended").
    ///
    /// The launcher calls the host "the host" whatever its provider, so only the verbs change between the arms. A
    /// Tensorlake sandbox and a paused container keep the words the launcher used before containers had words of their
    /// own, and a Tensorlake host says them even when Stopped (the pill aside, which already said Starting for any
    /// stopped host).
    pub(crate) fn wake_words(self, stopped: bool) -> WakeWords {
        let diagnosed = self.wake_failed(stopped);
        match (self.0, stopped) {
            (ProviderKind::Tensorlake, stopped) => WakeWords {
                status: if stopped { "Starting " } else { "Resuming " },
                failed_lead: "Resuming the host failed: ",
                diagnosed,
                removed: "The host was removed while resuming",
                unasked: "Farhelm couldn't send the resume request for this host",
                suspended_again: "The host was suspended again while it was waking; resume it and launch again",
                unconnected: "The host resumed but did not connect within 60 seconds; try again when it connects",
                checkout_unconnected: "The host resumed, but didn't connect within 60 seconds. \
                                       The session wasn't started — try again.",
            },
            (ProviderKind::Podman, false) => WakeWords {
                status: "Resuming ",
                failed_lead: "Resuming the host failed: ",
                diagnosed,
                removed: "The host was removed while resuming",
                unasked: "Farhelm couldn't send the resume request for this host",
                suspended_again: "The host was suspended again while it was waking; resume it and launch again",
                unconnected: "The host resumed but did not connect within 60 seconds; try again when it connects",
                checkout_unconnected: "The host resumed, but didn't connect within 60 seconds. \
                                       The session wasn't started — try again.",
            },
            (ProviderKind::Podman, true) => WakeWords {
                status: "Starting ",
                failed_lead: "Starting the host failed: ",
                diagnosed,
                removed: "The host was removed while starting",
                unasked: "Farhelm couldn't send the start request for this host",
                suspended_again: "The host was stopped again while it was starting; start it and launch again",
                unconnected: "The host started but did not connect within 60 seconds; try again when it connects",
                checkout_unconnected: "The host started, but didn't connect within 60 seconds. \
                                       The session wasn't started — try again.",
            },
        }
    }

    /// What a host whose machine is being deleted says about it under its row; with `failed`, that the deletion failed
    /// and Retry finishes it (the old `deleting_detail`).
    pub(crate) fn deleting_detail(self, failed: bool) -> &'static str {
        match (self.0, failed) {
            (ProviderKind::Tensorlake, false) => {
                "Farhelm is deleting this sandbox, its files and its snapshots"
            }
            (ProviderKind::Podman, false) => "Farhelm is deleting this container and its files",
            (ProviderKind::Tensorlake, true) => {
                "Couldn't finish deleting this sandbox and its snapshots — some may still exist and keep billing. \
                 Click Retry to try again"
            }
            (ProviderKind::Podman, true) => {
                "Couldn't finish deleting this container — it may still exist. Click Retry to try again"
            }
        }
    }

    /// Name the resource the launcher will create. The host menu and Templates' Runs on use the same words.
    pub(crate) fn segment(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => "New sandbox",
            ProviderKind::Podman => "New container",
        }
    }

    /// The segment's hover help, the old segment buttons' tooltips.
    pub(crate) fn segment_help(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "Start this session in a new Tensorlake sandbox from a recipe"
            }
            ProviderKind::Podman => {
                "Start this session in a new container on one of your Linux hosts"
            }
        }
    }

    /// A short qualification beside the launcher menu's action to start a new environment. New sandbox is listed before
    /// its account is set up, so its tag says so before the user picks it (R-W2PMD).
    ///
    /// `account` is what the launcher read, `None` while that read is out or after it failed. Neither says that
    /// anything is missing, so neither gives a tag.
    pub(crate) fn launch_offer_tag(
        self,
        account: Option<&LaunchAvailability>,
    ) -> Option<&'static str> {
        match self.0 {
            ProviderKind::Podman => Some("experimental"),
            ProviderKind::Tensorlake => account?.refusal.as_ref().map(|_| "needs setup"),
        }
    }

    /// The words of the launcher's note on how the chosen recipe stands at the chosen place, for a provider whose
    /// places each build the recipe themselves (the old `PlacementPicker`'s status line); `None` for one whose built
    /// recipe the account holds, which the recipe's own refusal covers ("No snapshot yet").
    pub(crate) fn launch_place_note(self) -> Option<LaunchPlaceNote> {
        match self.0 {
            ProviderKind::Tensorlake => None,
            ProviderKind::Podman => Some(LaunchPlaceNote {
                building: "Preparing…",
                ready_on: "Ready on",
                first_launch: "Builds on first launch here (a few minutes)",
                checking: "Checking build status…",
                checking_host: "Checking container host…",
                not_offered_on: "This recipe isn't available on",
            }),
        }
    }

    /// Detail for the chosen environment in the Host picker's help. The billing and deletion facts that must be
    /// visible before launch also appear in [`Self::launch_notice`].
    pub(crate) fn launch_help(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "Creates a new Tensorlake sandbox for this session. It bills while running (suspending stops CPU and \
                 memory billing, though snapshot storage still bills). While Farhelm is connected, it suspends idle \
                 sandboxes after 30 minutes by default (you can change the delay or turn auto-suspend off in \
                 Settings → Hosts). Tensorlake suspends the idle sandbox after 30 minutes without a Farhelm connection. \
                 Deleting the last session removes the sandbox and its files."
            }
            ProviderKind::Podman => {
                "Creates a new container for this session on the chosen host, with your checkout and files inside it. \
                 Suspending freezes processes while keeping memory in use. Deleting the last session removes the \
                 container and its files."
            }
        }
    }

    /// Billing and deletion information the launcher shows even when the user skips the creation confirmation.
    pub(crate) fn launch_notice(self) -> Option<&'static str> {
        match self.0 {
            ProviderKind::Tensorlake => Some(
                "This session's sandbox bills while running. Suspend stops CPU and memory billing. Deleting its last session removes the sandbox and its files.",
            ),
            ProviderKind::Podman => {
                Some("Deleting the last session removes this container and its files.")
            }
        }
    }

    /// What the launcher says when `proposal` expects this launch to prepare something first: another billed wait, after
    /// a build that may have just finished. The reasons are the ones the preparation step gives while it runs (the
    /// helm's `PREPARATION_EXPLANATION`), so the pill repeats what was said before the press.
    ///
    /// It says "may" because the proposal is an estimate (R-623VR): another launch can prepare the snapshot first. A
    /// recipe that cannot be launched yet, because it needs a build or the helm gives another reason, has nothing to say
    /// here. A container's first launch is announced by [`ProviderUi::launch_place_note`].
    pub(crate) fn preparation_notice(self, proposal: &CreationProposal) -> Option<&'static str> {
        match self.0 {
            ProviderKind::Tensorlake => (proposal.needs_prepare
                && !proposal.needs_build
                && proposal.unavailable_reason.is_none())
            .then_some(
                "Farhelm may first prepare this recipe's snapshot, which takes about a minute and uses a billed temporary \
                 sandbox. It does this on first use, after a rebuild or Farhelm update, or when the prepared snapshot is \
                 more than 24 hours old.",
            ),
            ProviderKind::Podman => None,
        }
    }

    /// Why the launcher cannot create this provider's environment from `recipe`, or `None` when it can, in the old
    /// app's order (`ProviderUi::recipe_refusal` and `sandbox_sessions::recipe_refusal` at the reference commit, worded
    /// as they were): a base the provider cannot run or a missing required size, then what the account lacks, then what the
    /// recipe itself lacks. A Tensorlake sandbox needs an API key, Farhelm's local SSH key and a built snapshot ("No
    /// snapshot yet") that fits the recipe's disk ([`ProviderUi::disk_refusal`]); a container place builds a missing
    /// image on first launch, so Podman needs nothing more.
    ///
    /// `account` is the Tensorlake account as the launcher read it, or why it has none yet (its read is still out, or the
    /// read's own failure), which a provider that needs it gives as its reason. That and the key's unavailable reason can
    /// hold the helm's words, so the refusal is a [`Remedy`], which keeps them as host text until it is drawn or
    /// announced, and which carries the setting that fixes it.
    /// Whether the user has registered the key with the account cannot be read from here, so it never refuses. The
    /// launcher's setup line reminds the user instead (R-DHHS2, [`ProviderUi::setup_words`]).
    pub(crate) fn recipe_refusal(
        self,
        recipe: &RecipeView,
        account: Result<&LaunchAvailability, &Remedy>,
    ) -> Option<Remedy> {
        self.creation_refusal(recipe)
            .or_else(|| self.account_refusal(account))
            .or_else(|| self.artifact_refusal(recipe))
    }

    /// Whether entering this provider's Runs on segment may choose `recipe`: what [`ProviderUi::recipe_refusal`] says
    /// of the recipe itself, its account left out. The old switch entered New sandbox on the first recipe with a built
    /// snapshot even while Farhelm's SSH key was missing, so the chosen recipe's refusal then names the key to create
    /// rather than leaving no recipe chosen (kept by the launcher area on 2026-11-16).
    pub(crate) fn recipe_pickable(self, recipe: &RecipeView) -> bool {
        self.creation_refusal(recipe).is_none() && self.artifact_refusal(recipe).is_none()
    }

    /// Both Add host and a session launch need a complete definition before they can ask for
    /// consent. Templates only name a base-compatible recipe for later. A base the provider cannot run gets no link: the
    /// way out is another recipe.
    pub(crate) fn creation_refusal(self, recipe: &RecipeView) -> Option<Remedy> {
        self.base_refusal(recipe)
            .map(|words| Remedy::app(words.into()))
            .or_else(|| match self.0 {
                ProviderKind::Tensorlake => recipe.applicable_size().is_none().then(|| {
                    Remedy::fixed_at(
                        "Set a valid sandbox size in Settings → Recipes",
                        Link::Recipe(recipe.name.clone()),
                    )
                }),
                ProviderKind::Podman => None,
            })
    }

    /// What this provider's account must hold before the launcher creates anything there. A sandbox needs the
    /// account's API key and Farhelm's own SSH key, in that order. A container needs no account, so it never waits for
    /// the account's read.
    fn account_refusal(self, account: Result<&LaunchAvailability, &Remedy>) -> Option<Remedy> {
        match self.0 {
            ProviderKind::Tensorlake => match account {
                Ok(account) => account.refusal.clone(),
                Err(reason) => Some(reason.clone()),
            },
            ProviderKind::Podman => None,
        }
    }

    /// What `recipe` must have built before this provider can start from it: a sandbox starts from the recipe's
    /// snapshot, which the account holds and which must fit the recipe's disk; a container's place builds its own image
    /// on first launch. A missing snapshot gets no link, because the launcher offers its own Build snapshot.
    fn artifact_refusal(self, recipe: &RecipeView) -> Option<Remedy> {
        if self.needs_first_snapshot(recipe) {
            Some(Remedy::app("No snapshot yet".into()))
        } else {
            self.disk_refusal(recipe)
        }
    }

    /// Whether this provider starts from a snapshot that `recipe` does not have.
    fn needs_first_snapshot(self, recipe: &RecipeView) -> bool {
        match self.0 {
            ProviderKind::Tensorlake => recipe.snapshot.is_none(),
            ProviderKind::Podman => false,
        }
    }

    /// Why nothing new can start from the snapshot `recipe` already has: its disk was made smaller than the snapshot
    /// needs, however fresh the snapshot is. It names both ways out, the billed rebuild and a larger disk, because choosing
    /// the recipe again never helps.
    fn disk_refusal(self, recipe: &RecipeView) -> Option<Remedy> {
        match self.0 {
            ProviderKind::Tensorlake => {
                let short = recipe.disk_shortfall(recipe.snapshot.as_ref()?)?;
                Some(Remedy::fixed_at(
                    format!(
                        "Snapshot needs {} GB of disk. In Settings → Recipes, choose Rebuild snapshot or increase the disk size.",
                        short.snapshot_gb
                    ),
                    Link::Recipe(recipe.name.clone()),
                ))
            }
            ProviderKind::Podman => None,
        }
    }

    /// What Settings says while a recipe's disk is `short` of what its snapshot needs, `None` for a provider that starts
    /// from no snapshot. The refusal where something new would start is [`ProviderUi::disk_refusal`].
    pub(crate) fn disk_shortfall_words(self, short: DiskShortfall) -> Option<DiskShortfallWords> {
        let DiskShortfall {
            chosen_gb: chosen,
            snapshot_gb: snapshot,
        } = short;
        match self.0 {
            ProviderKind::Tensorlake => Some(DiskShortfallWords {
                row: format!(
                    "Disk size is now {chosen} GB, smaller than this snapshot's {snapshot} GB. Rebuild before starting \
                     new sandboxes."
                ),
                not_ready: format!(
                    "Not ready for new hosts and sessions: the {chosen} GB disk is too small for the {snapshot} GB \
                     snapshot. Rebuild the snapshot or increase the disk size."
                ),
                after_failure: " New sandboxes need a rebuilt snapshot or a larger disk first.",
                before_save: format!(
                    "This recipe's snapshot needs {snapshot} GB of disk, but the size here is {chosen} GB. Saving \
                     doesn't rebuild the snapshot. Until you choose Rebuild snapshot in Settings → Recipes or set the \
                     disk to at least {snapshot} GB, new sandboxes can't start from this recipe. Existing sandboxes \
                     keep their disks."
                ),
            }),
            ProviderKind::Podman => None,
        }
    }

    /// Why Add host cannot create this provider's environment from `recipe`. Add host builds a missing snapshot itself,
    /// so unlike the launcher it never refuses for one, but it never replaces a snapshot that is too large either. Words
    /// only: Add host shows them on a recipe's disabled option, which cannot hold a button.
    pub(crate) fn add_refusal(self, recipe: &RecipeView) -> Option<String> {
        self.creation_refusal(recipe)
            .or_else(|| self.disk_refusal(recipe))
            .map(|remedy| remedy.line().accessible_text().to_string())
    }

    /// Whether `recipe` could launch here once a snapshot is built: the launcher offers its Build snapshot then
    /// ([`ProviderUi::build_notice`]). A recipe the provider cannot create from gets no build, since paying for one
    /// would not help. Neither does one whose snapshot is too large for its disk: replacing a snapshot is Settings' to
    /// offer, and the refusal points there.
    pub(crate) fn needs_snapshot(self, recipe: &RecipeView) -> bool {
        self.creation_refusal(recipe).is_none() && self.needs_first_snapshot(recipe)
    }

    /// What the launcher says by its snapshot builds, before any press. `None` for a provider with nothing to build
    /// ahead of a launch.
    pub(crate) fn build_notice(self) -> Option<&'static str> {
        match self.0 {
            ProviderKind::Tensorlake => Some(
                "Building a snapshot uses a temporary Tensorlake sandbox, which bills while it runs. It doesn't start a \
                 session.",
            ),
            ProviderKind::Podman => None,
        }
    }

    /// Why `recipe` cannot make this provider's environment at all, whatever the account or place: its base is one
    /// the provider cannot run. The first of [`ProviderUi::recipe_refusal`]'s reasons, and the only one the template
    /// editor's Recipe select disables an option for, as the old `PlacementPicker` did in its authoring mode: a
    /// template stores a recipe's name for later launches, which check the rest when they are made.
    pub(crate) fn base_refusal(self, recipe: &RecipeView) -> Option<String> {
        (!recipe.base.supports(self.0))
            .then(|| format!("This recipe's base cannot run as a {}", self.noun()))
    }

    /// New sandbox keeps the cube on disabled rows too, but a dormant size would suggest a
    /// container image could run there. New container's rows have no mark or size.
    pub(crate) fn recipe_listing(self, recipe: &RecipeView) -> Option<RecipeListing> {
        match self.0 {
            ProviderKind::Tensorlake => Some(RecipeListing {
                mark: self.mark(),
                size: recipe
                    .applicable_size()
                    .map(|size| format!("{} · {} GB memory", cpu_count(size.cpus), size.memory_gb)),
            }),
            ProviderKind::Podman => None,
        }
    }

    /// The words of the launcher's setup line that the account itself does not supply (R-DHHS2): the reminder of the
    /// step Farhelm cannot check, and the button that leads to the setup. What the account lacks is worded by its own
    /// check ([`LaunchAvailability::check`]), as beside each recipe, and why it could not be read by the failed read.
    /// `None` for a container, which has no account to set up.
    pub(crate) fn setup_words(self) -> Option<SetupWords> {
        match self.0 {
            ProviderKind::Tensorlake => Some(SetupWords {
                reminder: "Register Farhelm's SSH key with Tensorlake if you haven't yet. The command is in Settings, \
                           and Farhelm can't check whether the key is registered.",
                section: Section::Tensorlake,
                open_label: "Open Settings → Tensorlake",
                open_help: "Set up the API key and SSH key for Tensorlake sandboxes. Your draft stays here.",
            }),
            ProviderKind::Podman => None,
        }
    }

    /// What the launcher asks for a recipe that passed the creation checks. An unusable size
    /// cannot yield a question or a confirmed request. The question discloses size, billing and
    /// deletion (R-1FQYB) and distinguishes the two idle timers (R-NV79D).
    ///
    /// Only a skip authorized at opening and in the current proposal can bypass the question.
    /// The caller withholds the opening decision after the first billed submission.
    /// Either read can be stale at admission (R-H5QV0). Containers never ask.
    pub(crate) fn creation_question(
        self,
        proposal: &CreationProposal,
        account: Option<&LaunchAvailability>,
    ) -> Option<CreationQuestion> {
        match self.0 {
            ProviderKind::Tensorlake => {
                if proposal.skip_authorized
                    && account.is_some_and(|account| account.skip_authorized)
                {
                    return None;
                }
                Some(CreationQuestion {
                    title: "Create a sandbox for this session?",
                    scope: proposal.scope.clone(),
                    summary: CreationSummary::new(&proposal.scope)?,
                    cancel_help: "Don't create a sandbox and stay in the launcher",
                    confirm_label: "Create and launch",
                    confirm_help: "Create a billed Tensorlake sandbox from this recipe and launch the session in it",
                })
            }
            ProviderKind::Podman => None,
        }
    }

    /// What a build on a base only this provider runs leaves behind, said under the recipe editor's packages. Snapshot
    /// language must not imply cloud billing for a container image. The old app's words (`ProviderUi::recipe_build_help`
    /// in `environment_ui.rs` at the reference commit).
    fn recipe_build_help(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "Farhelm then adds Claude Code and Codex with their official installers and takes a snapshot."
            }
            ProviderKind::Podman => {
                "Farhelm then adds Claude Code and Codex with their official installers and saves an image on the \
                 container host for launches there."
            }
        }
    }
}

// ---- What no saved Tensorlake key can confirm ------------------------------------------------------------------------

/// The words of the three questions about Tensorlake entries a key can't see: the Hosts question that offers to forget
/// a sandbox (`hosts::remove`), a recipe Delete's own offer (`settings::recipes`), and the question before a new key is
/// saved (`settings::tensorlake_key`).
///
/// They share how an entry is named. The user has to find it in the Tensorlake account, so a sandbox goes by its exact
/// name there and a snapshot by its ID (R-3YMM2, R-C9QCN).
pub(crate) mod tensorlake_unconfirmed {
    use farhelm_proto::tensorlake::{
        MachineRecord, MachineRole, RecordedEntry, UnconfirmedCleanup,
    };

    use crate::host_text::{self, HostSentence, HostText};

    /// The Hosts question's title, ahead of the host's name, and its answer.
    pub(crate) const FORGET: &str = "Forget sandbox";
    pub(crate) const FORGET_HELP: &str = "Try deleting the sandbox once more, then remove this host from Farhelm even if deletion can't be confirmed";
    pub(crate) const KEEP_HOST_HELP: &str = "Keep this host in Farhelm";
    /// The recipe question's answer.
    pub(crate) const FORGET_RECIPE: &str = "Delete anyway";
    pub(crate) const FORGET_RECIPE_HELP: &str =
        "Try the deletion once more, then delete the recipe even if deletion can't be confirmed";
    /// The key question's answers.
    pub(crate) const SAVE_KEY: &str = "Save anyway";
    pub(crate) const SAVE_KEY_HELP: &str =
        "Save this key even though Farhelm couldn't confirm it can see everything above";
    pub(crate) const KEEP_KEY_HELP: &str = "Keep editing without saving this key";
    /// What the form says while the check is out, which can take 20 seconds.
    pub(crate) const CHECKING: &str =
        "Checking which of Farhelm's sandboxes and snapshots this key can see…";
    /// Why the buttons of the form that did not ask wait. They name the page where the key was typed. The first two are
    /// for the check, which has nothing to press yet, and the others for its question, whose answers they name.
    pub(crate) const CHECKING_IN_CREDENTIALS: &str =
        "Checking a new key in Settings → Credentials…";
    pub(crate) const CHECKING_IN_TENSORLAKE: &str = "Checking a new key in Settings → Tensorlake…";
    pub(crate) const ASKING_IN_CREDENTIALS: &str = "A new key in Settings → Credentials is waiting for your answer. Choose Save anyway or Cancel there.";
    pub(crate) const ASKING_IN_TENSORLAKE: &str = "A new key in Settings → Tensorlake is waiting for your answer. Choose Save anyway or Cancel there.";

    /// The Hosts question's body: `reason` is the helm's, and says what stood in the way (no saved key, a rejected
    /// one, or one that can't see the sandbox).
    pub(crate) fn forget_host(
        id: &'static str,
        sandbox: &HostText,
        reason: &HostText,
    ) -> HostSentence {
        HostSentence::new(id)
            .text("Forget ")
            .host(sandbox)
            .text("? ")
            .host(reason)
            .text(host_text::sentence_gap(reason))
            .text(
                "Farhelm can't confirm that this sandbox and its snapshots were deleted. If you save a key that can \
                 see it, Farhelm can delete it. Forget sandbox tries the deletion once more with the currently saved \
                 key. If that still can't be confirmed, Farhelm forgets this host and its sessions, and the sandbox \
                 and its snapshots may still exist and cost money. Check your Tensorlake account.",
            )
    }

    /// The recipe question, for everything `cleanup` lists. One question covers them all, and its answer covers
    /// nothing else (R-MSEN9).
    pub(crate) fn forget_with_recipe(
        id: &'static str,
        recipe: &str,
        cleanup: &UnconfirmedCleanup,
    ) -> HostSentence {
        let reason = HostText::from_host(cleanup.reason.as_str());
        let sentence = HostSentence::new(id)
            .text("Delete recipe ")
            .host(&HostText::from_host(recipe))
            .text(" anyway? ")
            .host(&reason)
            .text(host_text::sentence_gap(&reason));
        if let [entry] = cleanup.entries.as_slice() {
            return name_entry(sentence.text("Farhelm can't confirm that "), entry).text(
                " was deleted. If you save a key that can see it, Farhelm can delete it. Delete anyway tries the \
                 deletion once more with the currently saved key. If deletion still can't be confirmed, Farhelm \
                 forgets it with the recipe, and it may still exist and cost money. Check your Tensorlake account.",
            );
        }
        name_entries(
            sentence.text("Farhelm can't confirm that these were deleted: "),
            &cleanup.entries,
        )
        .text(
            ". If you save a key that can see them, Farhelm can delete them. Delete anyway tries the deletion once \
             more with the currently saved key. Anything that still can't be confirmed is forgotten with the recipe, \
             and may still exist and cost money. Check your Tensorlake account.",
        )
    }

    /// The recipe row's words for a refusal that came after the editor closed, when nothing is left to ask in. The
    /// recipe's Delete checks again and can then ask, so they send the user there.
    pub(crate) fn recipe_kept_on_row(recipe: &str, cleanup: Option<&UnconfirmedCleanup>) -> String {
        let reason = cleanup.map_or_else(String::new, |cleanup| {
            let reason = HostText::from_host(cleanup.reason.as_str());
            format!("{}{}", cleanup.reason, host_text::sentence_gap(&reason))
        });
        let left = match cleanup.map_or(&[][..], |cleanup| &cleanup.entries) {
            [] => ALL_DELETED.to_owned(),
            [entry] => format!("{} was deleted", entry_words(entry)),
            entries => {
                let named: Vec<String> = entries.iter().map(entry_words).collect();
                format!("these were deleted: {}", named.join(", "))
            }
        };
        format!(
            "Recipe {recipe} was not deleted. {reason}Farhelm can't confirm that {left}. To try again, use Edit, then \
             Delete."
        )
    }

    /// The open editor's words when it cannot ask, because the helm's list can't be read. The editor has a Delete of
    /// its own and no Edit, unlike the row.
    pub(crate) fn recipe_kept_in_editor(recipe: &str) -> String {
        format!(
            "Recipe {recipe} was not deleted. Farhelm can't confirm that {ALL_DELETED}. Try Delete again."
        )
    }

    /// What a refusal without a list could not confirm.
    const ALL_DELETED: &str = "all of its Tensorlake sandboxes and snapshots were deleted";

    /// The question before a key is saved that was not confirmed to see `entries`.
    pub(crate) fn save_key(id: &'static str, entries: &[RecordedEntry]) -> HostSentence {
        let sentence = HostSentence::new(id);
        if let [entry] = entries {
            return name_entry(
                sentence.text("Farhelm couldn't confirm that this key can see "),
                entry,
            )
            .text(
                ". If you save this key, Farhelm keeps it on record, but may not be able to manage or delete it, and \
                 it may keep costing money.",
            );
        }
        name_entries(
            sentence.text("Farhelm couldn't confirm that this key can see: "),
            entries,
        )
        .text(
            ". If you save this key, Farhelm keeps them on record, but may not be able to manage or delete them. They \
             may keep costing money.",
        )
    }

    /// `sentence` with every entry named, separated by commas.
    fn name_entries(mut sentence: HostSentence, entries: &[RecordedEntry]) -> HostSentence {
        for (index, entry) in entries.iter().enumerate() {
            if index > 0 {
                sentence = sentence.text(", ");
            }
            sentence = name_entry(sentence, entry);
        }
        sentence
    }

    /// `sentence` with `entry` named.
    fn name_entry(sentence: HostSentence, entry: &RecordedEntry) -> HostSentence {
        parts(entry)
            .into_iter()
            .fold(sentence, |sentence, part| match part {
                Part::Ours(words) => sentence.text(words),
                Part::Named(name) => sentence.host(&HostText::from_host(name)),
            })
    }

    /// One entry as plain words, for a place that takes a string and escapes it whole.
    fn entry_words(entry: &RecordedEntry) -> String {
        parts(entry)
            .into_iter()
            .map(|part| match part {
                Part::Ours(words) => words,
                Part::Named(name) => name,
            })
            .collect()
    }

    /// The app's own words, or a stored name, which is drawn escaped.
    enum Part<'a> {
        Ours(&'static str),
        Named(&'a str),
    }

    /// How an entry reads: "sandbox NAME", "build sandbox NAME (ID) for recipe RECIPE", "snapshot ID for recipe
    /// RECIPE". A recipe's machines reuse one name, so two of them can differ only in their ID; one whose create got no
    /// answer has none, which is worth saying since it may not exist at all.
    fn parts(entry: &RecordedEntry) -> Vec<Part<'_>> {
        use Part::{Named, Ours};
        match entry {
            RecordedEntry::HostSandbox { name } => vec![Ours("sandbox "), Named(name)],
            RecordedEntry::Machine {
                recipe,
                role,
                name,
                record,
            } => {
                let role = match role {
                    MachineRole::Build => "build sandbox ",
                    MachineRole::Preparation => "preparation sandbox ",
                };
                let mut parts = vec![Ours(role), Named(name)];
                match record {
                    MachineRecord::Id { id } => {
                        parts.extend([Ours(" ("), Named(id), Ours(")")]);
                    }
                    MachineRecord::Create { .. } => {
                        parts.push(Ours(" (may not have been created)"))
                    }
                }
                parts.extend([Ours(" for recipe "), Named(recipe)]);
                parts
            }
            RecordedEntry::Snapshot { recipe, id } => {
                vec![
                    Ours("snapshot "),
                    Named(id),
                    Ours(" for recipe "),
                    Named(recipe),
                ]
            }
        }
    }
}

// ---- A session's own environment: its marks, its lifecycle words and its suspended card -------------------------------
//
// The session list's and the session view's words for a session that runs in a disposable environment of its own
// (`session_list::environment`), including why its actions are unavailable while that environment is being deleted,
// and the two Deletes of such a session with the band's "stays" result (`session_list::environment_delete`): the old
// app's `ProviderUi` methods of the same names at the reference commit, nearly word for word (the sandbox Deletes also
// say that a recipe's base snapshot stays, R-ZSN74). The wordings that only name the environment (`suspend_question` and
// the rest) are the same sentence for every provider around its noun, as the old ones were, so they format
// [`ProviderUi::noun`] rather than matching.

#[warn(clippy::wildcard_enum_match_arm)]
impl ProviderUi {
    /// Explain why an open confirmation can no longer send its request.
    /// The prompt takes static help, including when the host kind is unknown.
    pub(crate) fn changing_help(
        provider: Option<ProviderKind>,
        direction: LifecycleDirection,
        starting: bool,
    ) -> &'static str {
        use LifecycleDirection::{Resuming, Suspending};
        match (provider, direction, starting) {
            (Some(ProviderKind::Tensorlake), Suspending, _) => {
                "This sandbox is already suspending. Check its status in Hosts."
            }
            (Some(ProviderKind::Tensorlake), Resuming, _) => {
                "This sandbox is already resuming. Check its status in Hosts."
            }
            (Some(ProviderKind::Podman), Suspending, _) => {
                "This container is already suspending. Check its status in Hosts."
            }
            (Some(ProviderKind::Podman), Resuming, true) => {
                "This container is already starting. Check its status in Hosts."
            }
            (Some(ProviderKind::Podman), Resuming, false) => {
                "This container is already resuming. Check its status in Hosts."
            }
            (None, Suspending, _) => "This host is already suspending. Check its status in Hosts.",
            (None, Resuming, true) => "This host is already starting. Check its status in Hosts.",
            (None, Resuming, false) => "This host is already resuming. Check its status in Hosts.",
        }
    }

    /// What the environment is called inside a sentence: the old `noun`.
    pub(crate) fn noun(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => "sandbox",
            ProviderKind::Podman => "container",
        }
    }

    /// The word assistive technology reads for a session row's environment mark, in place of the host mark's `Local`
    /// or `Remote`: the old visually hidden `locality_label`. A sandbox's or container's details line in the Hosts
    /// panel starts with it too ("Sandbox: <name> · Recipe: …"), as the old details line did, and so does the line of a
    /// Delete question that names the environment ([`ProviderUi::resource_label`]).
    pub(crate) fn locality_label(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => "Sandbox",
            ProviderKind::Podman => "Container",
        }
    }

    /// The mark a session in this provider's environment draws where its host mark would be: the cube for a sandbox,
    /// the shipping box for a container (R-G5AX6: "a container mark distinct from the sandbox cube").
    pub(crate) fn mark(self) -> Icon {
        match self.0 {
            ProviderKind::Tensorlake => Icon::EnvironmentSandbox,
            ProviderKind::Podman => Icon::EnvironmentContainer,
        }
    }

    /// The environment mark's hover help, the old marks' `data-tooltip`.
    pub(crate) fn mark_help(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => "Runs in its own Tensorlake sandbox",
            ProviderKind::Podman => "Runs in its own container on one of your Linux hosts",
        }
    }

    /// What plain Stop leaves running, where the provider offers it.
    pub(crate) fn stop_help(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "Stop leaves the sandbox running. CPU and memory billing continues until the sandbox is suspended or deleted."
            }
            ProviderKind::Podman => {
                "The container keeps running until you suspend or delete it. Suspending freezes its processes; its \
                 memory stays in use on its host."
            }
        }
    }

    /// Where to stop an individual session when its provider requires suspension too.
    /// The Stop policy decides whether to show this advice. Containers allow plain Stop today.
    pub(crate) fn bulk_stop_exclusion(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "Choose Stop and suspend for marked sandbox sessions so the sandbox doesn't keep billing."
            }
            ProviderKind::Podman => "Choose Stop and suspend for marked container sessions.",
        }
    }

    /// The skipped row names only its own remedy. Other marked rows may have stopped successfully.
    pub(crate) fn bulk_stop_skipped(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "skipped — choose Stop and suspend for marked sandbox sessions so the sandbox doesn't keep billing."
            }
            ProviderKind::Podman => {
                "skipped — choose Stop and suspend for marked container sessions."
            }
        }
    }

    /// Why every action of a session whose environment is being deleted is unavailable: the being-deleted badge's hover
    /// help, the reason the row menu's Clone and Delete and the header's Stop, Clone and Delete give, and the
    /// explanation on the open session's unavailable card. `failed` is a deletion that failed and waits for Retry in
    /// Hosts. The old `session_deleting_help`, word for word.
    pub(crate) fn session_deleting_help(self, failed: bool) -> &'static str {
        match (self.0, failed) {
            (ProviderKind::Tensorlake, false) => {
                "This session's sandbox is being deleted, so its actions are unavailable"
            }
            (ProviderKind::Podman, false) => {
                "This session's container is being deleted, so its actions are unavailable"
            }
            (ProviderKind::Tensorlake, true) => {
                "Deleting this session's sandbox failed, so its actions are unavailable. Open Hosts to retry \
                 deleting it."
            }
            (ProviderKind::Podman, true) => {
                "Deleting this session's container failed, so its actions are unavailable. Open Hosts to retry \
                 deleting it."
            }
        }
    }

    /// The consequence of a Delete that asks the environment's own Farhelm (`session_list::environment_delete`'s
    /// session lane). Nothing on this side knows whether the session is the environment's last, so it states both
    /// outcomes, and it is never skipped, since one of them destroys the environment. Both outcomes stop any
    /// processes and close any terminals in the selected session, even when another session keeps the environment.
    ///
    /// It says that the checkout skips Trash because an ordinary session's Delete moves it there (R-CGF1W): someone who
    /// knows that one would expect to get uncommitted work back from Trash here too.
    pub(crate) fn session_delete_consequence(self) -> String {
        format!(
            "Delete this session and its checkout? {}",
            self.session_delete_warning()
        )
    }

    /// The bulk dialog asks once for all rows. Each session still needs both possible outcomes.
    pub(crate) fn bulk_session_delete_consequence(self) -> String {
        format!(
            "Deleting removes this session and its checkout. {}",
            self.session_delete_warning()
        )
    }

    /// Only the environment's Farhelm knows whether any other session will remain at deletion time.
    fn session_delete_warning(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "The checkout is deleted permanently (not moved to Trash) \
                 unless another session uses it. Running processes will stop and terminal tabs will close. If this is \
                 the last session in the sandbox, the entire sandbox, its files, and its snapshots will be \
                 permanently deleted, except any snapshot that a recipe on this helm uses as its base."
            }
            ProviderKind::Podman => {
                "The checkout is deleted permanently (not moved to Trash) \
                 unless another session uses it. Running processes will stop and terminal tabs will close. If this is \
                 the last session in the container, the entire container and its files will be permanently deleted."
            }
        }
    }

    /// The session lane's answer. It names only the session, because only the environment's Farhelm decides whether
    /// the environment goes too, and the consequence says when it does. The same for every provider today, but decided
    /// per provider, as the old `session_delete_label` was.
    pub(crate) fn session_delete_label(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake | ProviderKind::Podman => "Delete session",
        }
    }

    /// The session lane's answer's hover help, and the row menu's and the header's Delete help while a click would ask
    /// in that lane: the old `session_delete_help`.
    pub(crate) fn session_delete_help(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "Delete this session and its checkout; the sandbox goes too if this is its last session"
            }
            ProviderKind::Podman => {
                "Delete this session and its checkout; the container goes too if this is its last session"
            }
        }
    }

    /// The warning of the whole-environment Delete of one session, offered when Farhelm cannot ask the environment's
    /// own Farhelm. Its consent must cover sessions no list here shows, so it names them, and it says how to get the
    /// narrower Delete instead. The old `whole_delete_warning`, plus the sandbox's exception for a recipe's base.
    pub(crate) fn whole_delete_warning(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "Farhelm can't reach this sandbox to delete just this session, so deleting now will permanently \
                 remove the entire sandbox — all sessions (including any started while disconnected), processes, \
                 files, unpushed changes, and snapshots, except any snapshot that a recipe on this helm \
                 uses as its base. Resume \
                 or update the sandbox first if you only want to delete this session."
            }
            ProviderKind::Podman => {
                "Farhelm can't reach this container to delete just this session, so deleting now will permanently \
                 remove the entire container — all sessions (including any started while disconnected), processes, \
                 files, and unpushed changes. Resume or update the container first if you only want to delete this \
                 session."
            }
        }
    }

    /// What a bulk Delete's question says on the row of a session that goes with its whole environment, when an earlier
    /// row already carries [`Self::whole_delete_warning`] for it. It has to make sense without that row, since a screen
    /// reader can start anywhere.
    pub(crate) fn also_deleted_whole(self) -> String {
        format!(
            "This session will be permanently deleted along with the entire {} and everything in it.",
            self.noun()
        )
    }

    /// The whole-environment Delete's answer, which names the resource it destroys with the session.
    pub(crate) fn whole_delete_label(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => "Delete session and sandbox",
            ProviderKind::Podman => "Delete session and container",
        }
    }

    /// The whole-environment Delete's answer's hover help, and the row menu's and the header's Delete help while a
    /// click would ask in that lane: the old `whole_delete_help`.
    pub(crate) fn whole_delete_help(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "Delete this session together with its whole sandbox and everything in it"
            }
            ProviderKind::Podman => {
                "Delete this session together with its whole container and everything in it"
            }
        }
    }

    /// What the Delete notice band says when the environment stayed: `remaining` is the count the environment's own
    /// Farhelm reported, never one of this window's, since the list can miss sessions. The old `delete_kept`.
    pub(crate) fn delete_kept(self, remaining: u32) -> String {
        let noun = self.noun();
        match remaining {
            0 => format!("The {noun} stays: no other sessions are in it"),
            1 => format!("The {noun} stays: 1 other session is in it"),
            more => format!("The {noun} stays: {more} other sessions are in it"),
        }
    }

    /// `line` begun with the environment's own name, "Sandbox <name>, session " or "Container <name>, session ", for
    /// the caller to follow with the session's quoted title: the one line of a Delete question that names host values
    /// (`session_list::delete`'s `question` says why they share it). The name is the helm's, so it goes in as host text.
    pub(crate) fn resource_label(self, line: HostSentence, name: &str) -> HostSentence {
        line.text(format!("{} ", self.locality_label()))
            .host(&HostText::from_host(name))
            .text(", session ")
    }

    /// The menu shows this line before the user hovers. Keep the reboot exception visible there too.
    pub(crate) fn suspend_description(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => "Freeze every process; everything continues on Resume",
            ProviderKind::Podman => {
                "Pause processes until Resume. A container host reboot stops them."
            }
        }
    }

    /// The menu reads this instead of its shorter line. It also completes the Suspend question.
    pub(crate) fn suspend_help(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "Freeze the sandbox; its processes continue on Resume. Only snapshot storage bills while suspended."
            }
            ProviderKind::Podman => {
                "Pausing frees CPU but keeps memory in use. Paused processes continue on Resume. \
                 If the container host reboots, they stop, but saved files survive."
            }
        }
    }

    /// Plain session operations need the supervisor now. A launch that can wake the environment has its own path.
    pub(crate) fn session_suspended_help(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => "This sandbox is suspended. Resume it first.",
            ProviderKind::Podman => "This container is suspended. Resume it first.",
        }
    }

    /// The suspended card's explanation: the state, not the Suspend button's instruction again, with the provider's
    /// own cost caveat.
    pub(crate) fn suspended_explanation(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "This session's sandbox is suspended. Its processes are preserved and continue when you resume it. \
                 Only snapshot storage bills while suspended."
            }
            ProviderKind::Podman => {
                "This container is suspended and still uses memory. Its processes continue when you resume it. \
                 If the container host reboots, they stop, but saved files survive."
            }
        }
    }

    /// Hosts and the suspended card show the failed Resume first, then the recorded completion (Unix ms).
    /// Older records have a time but no cause. Without even a completion time we can only say when Farhelm
    /// noticed the suspension. Tensorlake's disconnected timeout is context, never evidence of what happened.
    pub(crate) fn suspended_detail(
        self,
        line: HostSentence,
        observed: i64,
        completion: Option<(i64, SuspendCause)>,
        is_session_owned: bool,
        failed: Option<&str>,
        zone: Zone,
    ) -> HostSentence {
        let line = match failed {
            Some(reason) => line
                .text(match self.0 {
                    ProviderKind::Tensorlake => "Tensorlake could not resume the sandbox: ",
                    ProviderKind::Podman => "Resume failed: ",
                })
                .host(&HostText::from_host(reason))
                .text(". "),
            None => line,
        };
        if let Some((completed, cause)) = completion {
            let at = local_time::stamp(completed / 1000, zone);
            return line.text(match cause {
                SuspendCause::User => format!("You suspended it at {at}."),
                SuspendCause::StopAndSuspend => {
                    format!("You suspended it with Stop and suspend at {at}.")
                }
                SuspendCause::Idle => {
                    format!("Farhelm suspended it automatically at {at} because it was idle.")
                }
                SuspendCause::Unknown => {
                    format!("Suspended at {at}. Farhelm has no record of the reason.")
                }
            });
        }
        let at = local_time::stamp(observed / 1000, zone);
        let line = line.text(format!("Farhelm noticed the suspension at {at}."));
        match self.0 {
            ProviderKind::Tensorlake if is_session_owned => line.text(
                " Tensorlake suspends this sandbox after 30 minutes without a Farhelm connection.",
            ),
            ProviderKind::Tensorlake => line.text(
                " On Usage Credits, Tensorlake suspends this sandbox after 24 hours without a Farhelm connection.",
            ),
            ProviderKind::Podman => line,
        }
    }

    /// What Hosts and the unavailable card say about a stopped environment. Resume is always the way out (R-JXX48): the
    /// Stopped answer came from the provider that starts it.
    pub(crate) fn stopped_evidence(self) -> &'static str {
        match self.0 {
            ProviderKind::Podman => {
                "Container is stopped. Resume to start it again — your files are kept."
            }
            ProviderKind::Tensorlake => "Sandbox is stopped. Resume to start it again.",
        }
    }

    /// The card shown during startup cannot promise that the old processes survived.
    ///
    /// A container's words follow R-XNR62, which has two cases the card cannot tell apart: "A host reboot interrupts
    /// sessions last known live", and "A container stopped and started on the same host boot returns ended sessions
    /// through ordinary exit classification", with Restart for a captured conversation either way (R-7SH56). Sessions
    /// that had already exited keep their outcome, so only the running ones are promised a change. The old app said its
    /// sessions "return as interrupted, with Restart available", true only after a reboot; the GPUI migration's
    /// orchestrator decided on 2026-11-16 to word it to R-XNR62 instead.
    pub(crate) fn starting_help(self) -> &'static str {
        match self.0 {
            ProviderKind::Tensorlake => {
                "Starting the sandbox. This session will reconnect when it's ready."
            }
            ProviderKind::Podman => {
                "Starting the container again. Running sessions will come back exited (or interrupted if the host \
                 rebooted), and you can use Restart to resume their conversations."
            }
        }
    }

    /// Resume's help describes the action before it starts. Keep the container's two possible outcomes
    /// in sync with [`Self::starting_help`] (R-XNR62).
    pub(crate) fn resume_help(self, stopped: bool) -> &'static str {
        if stopped {
            match self.0 {
                ProviderKind::Tensorlake => {
                    "Start this sandbox again so its sessions can reconnect."
                }
                ProviderKind::Podman => {
                    "Start this container again. Previously running sessions will show as exited \
                    (or interrupted if the host rebooted). Use Restart where available to resume a conversation."
                }
            }
        } else {
            match self.0 {
                ProviderKind::Tensorlake => {
                    "Resume this sandbox and continue its running processes"
                }
                ProviderKind::Podman => "Resume this container and continue its running processes",
            }
        }
    }

    /// The Suspend question's consequence before [`ProviderUi::suspend_help`]. Stop and suspend distinguishes the
    /// session's program (if still running) and closed tabs (if the row lists any) from the processes that Resume can
    /// continue.
    pub(crate) fn suspend_question(self, stops: Option<StopTarget>) -> String {
        let noun = self.noun();
        let note = stops.map(StopTarget::resume_note).unwrap_or_default();
        let tabs = |count| {
            if count == 1 {
                "1 terminal tab".to_owned()
            } else {
                format!("{count} terminal tabs")
            }
        };
        match stops {
            Some(StopTarget::ProgramWithoutTabs(program)) => format!(
                "Stop this session's {program}, then suspend the whole {noun}? Every other process freezes and \
                 continues on Resume.{note} "
            ),
            Some(StopTarget::ProgramWithTabs(program, count)) => format!(
                "Stop this session's {program} and close {}, then suspend the whole {noun}? Every other \
                 process freezes and continues on Resume.{note} ",
                tabs(count)
            ),
            Some(StopTarget::Tabs(count)) => format!(
                "Close {}, then suspend the whole {noun}? The remaining processes freeze and \
                 continue on Resume.{note} ",
                tabs(count)
            ),
            Some(StopTarget::EndedWithoutTabs) => format!(
                "Finish stopping this session, then suspend the whole {noun}? The remaining processes freeze and \
                 continue on Resume. "
            ),
            None => format!(
                "Suspend the whole {noun}? Every process in it freezes, including any other sessions, and continues \
                 on Resume. "
            ),
        }
    }

    /// The Suspend question's title, its accessible name: "Suspend sandbox?" or "Stop and suspend sandbox?".
    pub(crate) fn suspend_title(self, stop: bool) -> String {
        format!(
            "{} {}?",
            if stop { "Stop and suspend" } else { "Suspend" },
            self.noun()
        )
    }

    /// The Suspend question's Cancel help: what Cancel keeps running.
    pub(crate) fn suspend_cancel(self, stops: Option<StopTarget>) -> String {
        match stops {
            Some(StopTarget::ProgramWithoutTabs(program)) => {
                format!("Keep the {program} and {} running", self.noun())
            }
            Some(StopTarget::ProgramWithTabs(program, 1)) => format!(
                "Keep the {program}, its terminal tab, and {} running",
                self.noun()
            ),
            Some(StopTarget::ProgramWithTabs(program, _)) => format!(
                "Keep the {program}, its terminal tabs, and {} running",
                self.noun()
            ),
            Some(StopTarget::Tabs(1)) => format!(
                "Leave the terminal tab open and keep the {} running",
                self.noun()
            ),
            Some(StopTarget::Tabs(_)) => format!(
                "Leave the terminal tabs open and keep the {} running",
                self.noun()
            ),
            Some(StopTarget::EndedWithoutTabs) | None => {
                format!("Keep the {} running", self.noun())
            }
        }
    }

    /// On a quiet host there may be no question. The control itself has to disclose the effect on other sessions.
    pub(crate) fn stop_and_suspend_help(self, stops: StopTarget) -> String {
        format!(
            "{}. Other sessions freeze until Resume.",
            self.suspend_action(Some(stops))
        )
    }

    /// The Suspend question's answer help, and Stop and suspend's: the scope includes every other session in the
    /// environment, listed or not.
    pub(crate) fn suspend_action(self, stops: Option<StopTarget>) -> String {
        match stops {
            Some(target) => format!(
                "{}, then suspend the whole {}",
                target.action(),
                self.noun()
            ),
            None => format!(
                "Suspend the whole {}, freezing every process in it until Resume",
                self.noun()
            ),
        }
    }
}

/// How a session's own environment is named where its host's name would be (R-9V9W1: "<recipe> sandbox", and R-G5AX6:
/// "<recipe> container on <host>"): the old `target_label`. `place_name` is the helm's name for a container's place
/// host, and a place the helm could not name reads "an unavailable host". Raw host text (the recipe and the name are the
/// helm's), for the caller to escape. Decided here, over the place, so shared code names no provider.
///
/// A target with no recipe chosen (an empty name, which the launcher's Runs on switch enters when the catalog offers
/// the provider none) names the bare environment, "sandbox" or "container on <host>", so the footer reads "new
/// sandbox". The old label had no such case and read "new  sandbox" there.
pub(crate) fn target_label(target: &LaunchTarget, place_name: Option<&str>) -> String {
    let noun = ProviderUi(target.provider()).noun();
    let named = match target.recipe() {
        "" => noun.to_owned(),
        recipe => format!("{recipe} {noun}"),
    };
    match target.place() {
        Place::TensorlakeAccount => named,
        Place::PodmanHost(_) => {
            format!("{named} on {}", place_name.unwrap_or("an unavailable host"))
        }
    }
}

/// The recipe and the machine name each need their own direction isolate.
/// A missing machine contributes only app words, even for a template whose
/// stored place is the placeholder for a host the user must choose again.
pub(crate) enum TargetRun {
    Words(&'static str),
    Host(String),
}

/// Keep the same boundaries in the Templates list and in sentences that
/// have more text after the target, such as a host's resource suffix.
fn target_runs(target: &LaunchTarget, place_name: Option<&str>) -> Vec<TargetRun> {
    use TargetRun::{Host, Words};
    let mut runs = Vec::new();
    if !target.recipe().is_empty() {
        runs.extend([Host(target.recipe().to_owned()), Words(" ")]);
    }
    runs.push(Words(ProviderUi(target.provider()).noun()));
    match target.place() {
        Place::TensorlakeAccount => {}
        Place::PodmanHost(_) => match place_name {
            Some(place) => runs.extend([Words(" on "), Host(place.to_owned())]),
            None => runs.push(Words(" on an unavailable host")),
        },
    }
    runs
}

/// The wording of [`target_label`] in a sentence. The recipe and the
/// machine name are independent host values. Keeping them separate stops
/// a right-to-left name from reordering the provider's words or the
/// resource suffix that follows them in Hosts.
pub(crate) fn target_sentence(
    line: HostSentence,
    target: &LaunchTarget,
    place_name: Option<&str>,
) -> HostSentence {
    target_runs(target, place_name)
        .into_iter()
        .fold(line, |line, run| match run {
            TargetRun::Words(words) => line.text(words),
            TargetRun::Host(value) => line.host(&HostText::from_host(value)),
        })
}

/// Settings and Search name the providers covered by the same idle timer. The picker also needs short help
/// specific to the action under the pointer, particularly when the user is about to turn the timer off.
pub(crate) struct IdleSuspendWords {
    pub(crate) label: &'static str,
    pub(crate) help: &'static str,
    pub(crate) tooltip: &'static str,
}

/// Revisit the list when adding a provider, even if it opts out like Podman.
/// Keep the extra-tab warning in the visible help. A command can freeze even when Farhelm has read
/// the agent's status correctly (R-0AT2H).
pub(crate) const IDLE_AUTO_SUSPEND: IdleSuspendWords = match ProviderKind::Tensorlake {
    ProviderKind::Tensorlake | ProviderKind::Podman => IdleSuspendWords {
        label: "Auto-suspend idle Tensorlake sandboxes",
        help: "Your choice saves immediately. While Farhelm is connected, it suspends an idle Tensorlake sandbox \
               after this delay. Waiting agents count as idle. Typing in any terminal on the sandbox resets the timer. \
               Commands in extra shell tabs don't keep the sandbox awake. Even a quiet foreground command \
               pauses until you resume the sandbox. \
               Snapshot storage still bills while suspended.",
        tooltip: "Choose how long a Tensorlake sandbox can stay idle before Farhelm suspends it",
    },
};

/// A custom duration retained from the API gets the same explanation as a timed preset.
pub(crate) fn idle_option_help(minutes: u32, label: &str) -> String {
    if minutes == 0 {
        "Don't automatically suspend idle sandboxes while connected".into()
    } else {
        format!("Suspend an idle sandbox after {label}")
    }
}

/// Settings' help under Skip session confirmations: what the switch skips, and the confirmations that still ask
/// (R-0CP42, from R-CR7XB's list). Name the goal risk without naming the agent. Settings indexes this help
/// before the Agents pages, so naming Codex would send a search for Codex here first.
///
/// The deletion exception names every provider's sessions. Keep it here so adding a provider forces a
/// review of that list when the exhaustive match stops compiling (AGENTS.md, "Code rules").
pub(crate) fn skip_session_confirmations_help() -> &'static str {
    // The scrutinee only gives the match a value; what matters is the arm's pattern, which must name every provider.
    match ProviderKind::Tensorlake {
        ProviderKind::Tensorlake | ProviderKind::Podman => {
            "Stop, delete, replace, restart, and close terminal tabs on the first click. \
             Restart still asks if a goal is active or Farhelm can't tell whether it is. Deleting or replacing a \
             session with open terminal tabs or a session whose last known status is no longer reliable still asks to \
             confirm. So does deleting any sandbox or container session. Replace still asks if you'd lose \
             draft text or the text of a failed or unconfirmed message shown in the session. \
             Messages only in prompt history don't count. \
             Farhelm still warns before deleting a stuck session when it can't \
             verify what's running or read a saved launch record. \
             On a Mac, ⌘W still asks before deleting the session right after a tab closes. \
             When a shell exits on its own and reveals another shell tab, Farhelm asks once before closing it \
             if your next input is ⌘W on a Mac or Ctrl+Shift+W on Linux. You can still close several tabs in a row \
             with the shortcut or close button without being asked. \
             Stop and suspend skips warnings about busy agents, live shells, and tabs. \
             It still asks if work may be active or sessions will be skipped. \
             Other prompts (YOLO mode, hosts, trash, and config imports) aren't affected."
        }
    }
}

/// A recipe as a choice names it: its name, then its display label in parentheses if it has one. The name comes first
/// because it is what identifies the recipe, and two recipes may share a label. A choice too long for its control is cut
/// from its end: whatever the caller puts after these words (a size, a reason) goes first, then the label, and the name
/// last, which is why the choice's help repeats all of it ([`recipe_choice_help`]) in the open list and, in the launcher
/// and the template editor, on the closed control. The label is free text, so it is a host part of its own.
pub(crate) fn recipe_words(id: impl Into<SharedString>, recipe: &RecipeView) -> HostSentence {
    let words = HostSentence::new(ElementId::Name(id.into()))
        .host(&HostText::from_host(recipe.name.as_str()));
    match recipe.label.as_deref() {
        Some(label) => words.text(" (").host(&HostText::from_host(label)).text(")"),
        None => words,
    }
}

/// Hover help for a recipe choice: `help`, after everything the choice says when the recipe has a label or cannot be
/// chosen. A long label can push the end of the choice out of view, and a reason that names its remedy is often too long
/// for the list by itself. `shown` is the choice's own sentence, its size included, and `refusal` the reason drawn after
/// it when it cannot be chosen.
pub(crate) fn recipe_choice_help(
    id: &str,
    recipe: &RecipeView,
    shown: &HostSentence,
    refusal: Option<&Line>,
    help: impl Into<Line>,
) -> HoverHelp {
    let help = help.into();
    if recipe.label.is_none() && refusal.is_none() {
        return HoverHelp::line(help);
    }
    let shown = shown.clone().with_id(ElementId::Name(
        format!("{id}-help-recipe-{}", recipe.name).into(),
    ));
    HoverHelp::paragraphs([
        match refusal {
            Some(reason) => shown.text(" · ").line(reason),
            None => shown,
        },
        HostSentence::new(ElementId::Name(
            format!("{id}-help-words-{}", recipe.name).into(),
        ))
        .line(&help),
    ])
}

/// A recipe can support a provider even when there are no eligible hosts.
/// Conversely, a host can still have images from a previous base.
pub(crate) fn recipe_providers(base: &RecipeBase) -> &'static str {
    match base.sole_provider() {
        Some(ProviderKind::Tensorlake) => "Tensorlake only",
        Some(ProviderKind::Podman) => "Podman only",
        None => "Tensorlake and Podman",
    }
}

/// The recipe editor's help under its packages for a recipe on `base`: what Farhelm adds and what the build leaves at
/// each place that can run the base. Managed Ubuntu runs everywhere, so its words name both artifacts; a base only one
/// provider runs takes that provider's words ([`ProviderUi::recipe_build_help`]). Decided here, with the provider
/// wording, so the editor names no provider (AGENTS.md, "Code rules"). The old editor's match, at the reference commit.
pub(crate) fn recipe_build_help(base: &RecipeBase) -> &'static str {
    match base {
        RecipeBase::ManagedUbuntu => {
            "Farhelm then adds Claude Code and Codex with their official installers. On Tensorlake it takes a \
             snapshot; on a container host it saves an image for launches there."
        }
        RecipeBase::TensorlakeImage { .. } | RecipeBase::TensorlakeSnapshot { .. } => {
            ProviderUi(ProviderKind::Tensorlake).recipe_build_help()
        }
        RecipeBase::ContainerImage { .. } => ProviderUi(ProviderKind::Podman).recipe_build_help(),
    }
}

/// A base change doesn't retire hosts made from the previous base. Keep the reconnection
/// guidance for both kinds of hosts even when the editor no longer offers Size.
pub(crate) fn recipe_edit_help(base: &RecipeBase) -> String {
    let size = if base.requires_size() {
        "Size changes apply to new Tensorlake sandboxes. "
    } else {
        ""
    };
    format!(
        "{size}Base and package changes take effect on the next build. Tunnel, endpoint, and credential changes \
         apply to existing sandboxes and containers the next time they connect."
    )
}

/// Resolve the place through the current registry so a renamed host reads
/// the same way in a saved template as it does in the launcher.
fn place_name<'a>(
    target: &LaunchTarget,
    mut hosts: impl Iterator<Item = &'a HostView>,
) -> Option<HostText> {
    target
        .place()
        .container_host()
        .and_then(|id| hosts.find(|host| host.id == id))
        .map(display_name)
}

/// A template holds only the place ID. Resolve it at draw time and keep
/// the names apart from the words the summary supplies.
pub(crate) fn launch_target_runs(target: &LaunchTarget, hosts: &[&HostView]) -> Vec<TargetRun> {
    let name = place_name(target, hosts.iter().copied());
    target_runs(target, name.as_ref().map(HostText::raw))
}

/// A failed catalog read tells us nothing about whether this recipe still exists (R-YAEY1).
/// Keep both the name and the helm's own explanation separate from the app's words.
pub(crate) fn unavailable_recipe(name: String, error: Option<&str>) -> Vec<TargetRun> {
    use TargetRun::{Host, Words};
    match error {
        Some(error) => vec![
            Words("Can't check recipe \""),
            Host(name),
            Words("\". "),
            Host(error.to_owned()),
        ],
        None => vec![
            Words("Recipe \""),
            Host(name),
            Words("\" is unavailable. Choose another recipe in Templates."),
        ],
    }
}

/// A place can stop accepting containers while its host is still listed. A parked
/// template (host 0) has lost its binding altogether, so there's no name to show.
pub(crate) fn unavailable_place(place: Place, hosts: &[HostView]) -> Vec<TargetRun> {
    use TargetRun::{Host, Words};
    match place {
        Place::TensorlakeAccount => vec![Words("The Tensorlake account is unavailable.")],
        Place::PodmanHost(id) => {
            let mut runs = vec![Words("The container host")];
            if id != 0
                && let Some(host) = hosts
                    .iter()
                    .find(|host| host.id == id && !host.is_session_owned)
            {
                runs.extend([
                    Words(" \""),
                    Host(display_name(host).raw().to_owned()),
                    Words("\""),
                ]);
            }
            runs.push(Words(
                " is unavailable. Choose a container host in Templates.",
            ));
            runs
        }
    }
}

/// The launcher's footer and progress pill use a single host-text label.
/// A container host the registry no longer lists reads "an unavailable host".
pub(crate) fn launch_target_label(target: &LaunchTarget, hosts: &[HostView]) -> HostText {
    let name = place_name(target, hosts.iter());
    HostText::from_host(target_label(target, name.as_ref().map(HostText::raw)))
}

/// The Runs on switch's environment segments, in the old switch's order (after Existing host).
pub(crate) const RUNS_ON: [ProviderKind; 2] = [ProviderKind::Podman, ProviderKind::Tensorlake];

// `RUNS_ON` is a list, which the compiler does not hold to every provider, and a provider missing from it never gets a
// segment. This match has no `_` arm, so a new provider stops the build here until someone places it in `RUNS_ON` (or
// decides it gets no segment) and adds it to this match (AGENTS.md, "Code rules").
const _: () = match ProviderKind::Podman {
    ProviderKind::Podman | ProviderKind::Tensorlake => (),
};

/// The words of the warning on a container host whose account does not linger ([`LINGERING`]).
pub(crate) struct LingeringWords {
    /// A past check found lingering off, but the latest one couldn't read it.
    pub(crate) unverified: &'static str,
    /// What may happen to sessions there.
    pub(crate) warning: &'static str,
    /// The button that turns lingering on.
    pub(crate) enable: &'static str,
    /// The button's hover help, which names the setting for someone who knows it or wants to look it up.
    pub(crate) enable_help: &'static str,
    /// Beside the button: how far a press reaches. The press is the only question asked, so this has to be visible
    /// before it.
    pub(crate) scope: &'static str,
    /// Before the administrator's command.
    pub(crate) remedy: &'static str,
}

/// The one text of that warning for Settings and the launcher (R-8A4M7). Only a container host carries it, so there is
/// no provider to choose by: the pushed check says whether it shows. Its wording follows host setup's
/// (`linger_degraded_message` in the helm), which warns of the same thing.
pub(crate) const LINGERING: LingeringWords = LingeringWords {
    unverified: "Farhelm couldn't check whether the setting changed.",
    warning: "Sessions on this host may end when this account's last login closes (for example, when Farhelm disconnects).",
    enable: "Keep sessions running",
    enable_help: "Turn on lingering for this account so the host keeps its processes running after logout",
    scope: "Applies to everything this account runs on the host.",
    remedy: "If the host refuses, an administrator can run: ",
};

/// A provider's words for the launcher's note on the chosen recipe at the chosen place, as
/// [`ProviderUi::launch_place_note`] chooses them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LaunchPlaceNote {
    /// While the place builds or prepares the recipe.
    pub(crate) building: &'static str,
    /// Before the place's name, once it has the recipe ready ("Ready on <name>").
    pub(crate) ready_on: &'static str,
    /// Before anything is built there.
    pub(crate) first_launch: &'static str,
    /// Until the helm first pushes how recipes stand at their places.
    pub(crate) checking: &'static str,
    /// A host recheck can still be running with the last usable result on screen.
    pub(crate) checking_host: &'static str,
    /// Before the place's name, when the helm's list has no entry for the recipe there.
    pub(crate) not_offered_on: &'static str,
}

/// A machine's CPU count in words, "1 CPU" or "2 CPUs", for every place that writes a size out. Settings' recipe rows
/// use a shorter form of their own.
pub(crate) fn cpu_count(cpus: u32) -> String {
    match cpus {
        1 => "1 CPU".to_owned(),
        _ => format!("{cpus} CPUs"),
    }
}

/// How the launcher's Recipe select lists one recipe, as [`ProviderUi::recipe_listing`] chooses it: the mark drawn
/// before the option and the size words after its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RecipeListing {
    pub(crate) mark: Icon,
    /// "2 CPUs · 4 GB memory" when this base has a usable size.
    pub(crate) size: Option<String>,
}

/// The launcher's setup line for a provider whose account the user sets up in Settings, as
/// [`ProviderUi::setup_words`] words it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SetupWords {
    /// Said while every prerequisite Farhelm can check is there and nothing shows that the one it can't check is.
    pub(crate) reminder: &'static str,
    /// Where the button leads, with its label and hover help.
    pub(crate) section: Section,
    pub(crate) open_label: &'static str,
    pub(crate) open_help: &'static str,
}

/// The question the launcher asks before creating a billed environment, as [`ProviderUi::creation_question`] words it
/// for one recipe. The launcher renders the recipe name separately as host text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CreationQuestion {
    /// Exactly the work and allocation the answer authorizes, even after another catalog push.
    pub(crate) scope: CreationScope,
    /// The question's title and accessible name.
    pub(crate) title: &'static str,
    /// The same offer a setup rerun would explain for this ownership.
    pub(crate) summary: CreationSummary,
    /// Cancel's hover help, saying what Cancel keeps.
    pub(crate) cancel_help: &'static str,
    /// The confirming answer's label and hover help.
    pub(crate) confirm_label: &'static str,
    pub(crate) confirm_help: &'static str,
}

/// The two layouts in Settings share the recipe's operation key. Only
/// image rows need a host to supply the place name.
pub(crate) enum RecipePlaceUi<'a> {
    Snapshots(&'a farhelm_proto::TensorlakeRecipeDetails),
    Image(RecipePlaceWords),
}

/// A provider's words for a recipe's per-place line, as [`ProviderUi::recipe_place`] chooses them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RecipePlaceWords {
    /// While the place builds or prepares the recipe's artifact.
    pub(crate) building: &'static str,
    /// Once the place has an artifact ready for launches.
    pub(crate) ready: &'static str,
    /// Before anything is built at the place.
    pub(crate) not_built: &'static str,
    /// While an artifact the place replaced still awaits deletion.
    pub(crate) cleanup_pending: &'static str,
    /// The place's Rebuild button's hover help.
    pub(crate) rebuild_help: &'static str,
}
