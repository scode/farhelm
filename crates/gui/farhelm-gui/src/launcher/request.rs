//! From a draft to a launch: whether it can launch, why not, and the request body it sends.
//!
//! R-ZVB57: "an incomplete attempt says why beside Launch, as does a refused Launch press, and the
//! greyed-out button's hover names what is missing". [`LaunchDraft::launch_refusal`] is that one reason, the first that
//! applies in the old app's order (`LaunchPrerequisites::refusal` and the submit-time checks in `create_form.rs` at
//! reference commit `24bc0580`). The launcher shows it as Launch's hover text while the draft cannot
//! launch, and beside Launch after a press. The helm validates the request again; what is checked here is what the
//! user can fix before sending.
//!
//! Where a shared rule's own error is more precise than the reason (a wrapper prefix or custom flags that do not
//! parse), the launcher's view shows that error beside the field itself, as the old app did; the reason here only says
//! which field to fix. A folder spelling the launcher can reject gets the same remedy here and under Folder,
//! after any wait for the default and before the tab's own checks. A command the shared command-launch rule
//! refuses is refused here for New, Clone and Replace with too (the old app left it to the helm, which refuses the same
//! way), and Restart with's "launch settings changed" check is a reason like the others rather than a check made only
//! at the press. A resumable host can accept the press, unless its setup never finished (R-6J06Y). Its actual request
//! body still needs the fresh connection that the launcher's wake obtains (R-MQ2SJ).
//!
//! The bodies are `farhelm_proto::session_requests`' types, built only from a draft that passes
//! [`LaunchDraft::launch_refusal`]. What the old app's bodies carried for its retry keys is gone: the GUI sends none
//! (R-2DHS2).
//!
//! A new environment has no host yet. Check its destination first, using the pushed recipe catalog, provider
//! availability at opening and any container host's pushed Podman check. These checks can explain why a draft
//! cannot launch, but passing them never authorizes billed work. [`LaunchDraft::environment_body`] always starts
//! unconfirmed. For billed work the launcher checks the provider's session proposal at submission. An eligible
//! launch spends a skip or asks the user. Only the answer supplies a confirmed scope and size.
//!
//! A managed checkout there needs only a chosen repository and no named conversation.
//! The environment has no installation to verify and no folder to preview yet,
//! and the helm takes the repository and naming intent until the new Farhelm connects (R-K1GXQ: "A recipe-target
//! launch's recipe, place, repository and naming are accepted up front"). It sends its own body to its own route
//! ([`LaunchDraft::environment_body`]), never the ordinary create, which would run it on an existing machine.
//!
//! A managed checkout launches only with a current preview of its folder in hand (R-2FHV4: "Before Launch is available,
//! the composer shows the exact host and path"), which the view reads from the helm and passes in as [`Preview`]; the
//! create then sends that preview back unchanged, so the helm can refuse it if the host's checkout folder changed
//! since. Since the GUI sends no request keys, the old app's retained attempts for an ambiguous fresh-checkout create
//! ("Retry reconciles the original request at this path") have no counterpart here.

use super::custom_registration::{CustomRegistration, deleted_refusal};
use farhelm_helm_client::Collections;
use farhelm_proto::conversation::validate_launch_conversation;
use farhelm_proto::launcher::{
    FolderPathIssue, TemplateNameKind, check_folder_path, compatible_efforts,
};
use farhelm_proto::recipes::RecipeView;
use farhelm_proto::session_requests::{
    CreateSessionBody, EnvironmentCreateBody, ReplaceSessionBody, RestartSessionBody,
};
use farhelm_proto::ui_channel::{Availability, Collection, HostStateView, HostView};
use farhelm_proto::{
    AcceptedGithubPreview, CommandLaunch, DeleteGuard, GithubCheckoutRequest, LaunchEffort,
    LaunchHarness, LaunchPermission, LaunchSelection, LaunchTarget, RETIRED_CONTAINER_REASON,
    SessionLaunch, check_permission_flags, join_permission_flags, split_permission_flags,
    split_wrapper_prefix,
};

use gpui::SharedString;

use super::draft::{
    Catalog, ENVIRONMENT_HOME, FOLDER_INSTALLATION_MOVED, Field, LaunchDraft, Mode, Restart,
    RestartBaseline, Tab, harness_label, joined, repo_identifier,
};
use super::model::owned_elsewhere_message;
use crate::environment_ui::{LaunchAvailability, ProviderUi, Remedy};
use crate::host_text::{HostSentence, HostText, Line, duplicate_identity_sentence};
use crate::hosts::offers::{HostKind, resumable, setup_unfinished};
use crate::permission::words::{effort_label, permission_display};
use crate::settings::Link;

/// The facts used to check a draft. A creation proposal belongs to the individual
/// submission, so a later catalog refresh cannot rewrite an outstanding answer.
#[derive(Clone, Copy, Debug)]
pub struct Target<'a> {
    pub hosts: &'a [HostView],
    pub catalog: Catalog<'a>,
    /// The preview of the chosen managed checkout's folder, as current for the draft as it is now. Ignored for a
    /// folder destination.
    pub preview: Preview<'a>,
    /// The recipe catalog as the store holds it, which a new environment's recipe is checked against. Ignored on an
    /// existing host, for which the view copies none ([`Recipes::for_draft`]).
    pub recipes: &'a Recipes,
    /// Availability as last read. A provider that needs no account can launch while
    /// this read is still outstanding ([`ProviderUi::recipe_refusal`]).
    pub account: &'a Account,
}

/// Provider availability as last read, at opening or after Settings closed over the launcher, independent of the recipe
/// catalog. The setup line reads it even when no recipe can be chosen (R-DHHS2).
#[derive(Clone, Debug)]
pub enum Account {
    /// The read is out.
    Reading,
    /// The read failed or could not be sent, in the helm's words. Made by [`Account::unreadable`].
    Unreadable(Remedy),
    /// The launch facts the provider extracted from the account read.
    Read(LaunchAvailability),
}

impl Account {
    /// The account whose read failed with `reason`.
    pub fn unreadable(reason: HostText) -> Self {
        Account::Unreadable(Remedy::host(reason))
    }

    /// Keep a pending read distinct from a failed one so the launcher can explain either to the user.
    pub fn settings(&self) -> Result<&LaunchAvailability, &Remedy> {
        /// A `static` because [`Account::Reading`] has nothing to lend.
        static LOADING: Remedy = Remedy::app(SharedString::new_static(LOADING_ACCOUNT));
        match self {
            Account::Reading => Err(&LOADING),
            Account::Unreadable(reason) => Err(reason),
            Account::Read(settings) => Ok(settings),
        }
    }
}

/// Why a new sandbox cannot launch while the account read is out, in Add host's words for the same wait.
pub const LOADING_ACCOUNT: &str = "Loading Tensorlake settings…";

/// The pushed recipe catalog as a launch into a new environment sees it, taken once per draw or press.
#[derive(Clone, Debug)]
pub enum Recipes {
    /// The store has not installed the catalog yet.
    Loading,
    /// The helm could not read it, in its words.
    Unreadable(String),
    /// The catalog, in the helm's order.
    Listed(Vec<RecipeView>),
}

impl Recipes {
    /// A provider may support a recipe whose snapshot or account isn't ready.
    /// Only base compatibility matters when deciding whether to suggest creating one.
    pub(super) fn needs_recipe(&self, target: &LaunchTarget) -> bool {
        let Self::Listed(recipes) = self else {
            return false;
        };
        recipes
            .iter()
            .all(|recipe| ProviderUi(target.provider()).base_refusal(recipe).is_some())
    }

    /// Callers that offer defaults can only use a successful listing.
    pub(super) fn listed(&self) -> &[RecipeView] {
        match self {
            Self::Listed(recipes) => recipes,
            Self::Loading | Self::Unreadable(_) => &[],
        }
    }

    /// What `draft`'s launch check needs of the catalog in `collections`: the catalog, for a new environment, and an
    /// empty listing for an existing host, which ignores it, so a draw or press on Existing host copies no catalog.
    pub fn for_draft(draft: &LaunchDraft, collections: &Collections) -> Recipes {
        match draft.target {
            Some(_) => Recipes::of(collections),
            None => Recipes::Listed(Vec::new()),
        }
    }

    /// The catalog as `collections` (the store's) holds it now.
    pub fn of(collections: &Collections) -> Recipes {
        match collections
            .meta(Collection::Recipes)
            .map(|meta| &meta.availability)
        {
            None => Recipes::Loading,
            Some(Availability::Unavailable { error }) => Recipes::Unreadable(error.clone()),
            Some(Availability::Available) => Recipes::Listed(
                collections
                    .ordered::<RecipeView>()
                    .into_iter()
                    .cloned()
                    .collect(),
            ),
        }
    }
}

/// Why a new environment cannot launch while the recipe catalog has not arrived, the old launcher's words.
pub const LOADING_RECIPES: &str = "Loading recipes…";
/// Why a new environment cannot launch before a recipe is chosen.
pub const CHOOSE_RECIPE: &str = "Choose a recipe before launching";

/// Both the empty picker and the launch refusal point to the catalog.
pub(super) const CREATE_RECIPE: &str = "Create a recipe in Settings → Recipes";
/// Why a new container cannot launch on a container host the registry no longer lists as one, the old launcher's
/// words.
pub const CONTAINER_HOST_UNAVAILABLE: &str = "The container host is unavailable";
/// The helm's own words for a container host whose Podman has not been checked yet (its places read says the same).
const NEEDS_PODMAN_CHECK: &str = "This host needs a Podman check";
/// The helm's places read's words for a host it cannot route a check to, whose entry then carries no check at all.
const CANNOT_RUN_CONTAINERS: &str = "This host cannot run containers";

/// Why `host`, a host that can hold containers ([`is_container_host`]), cannot hold a new container now, from its
/// pushed Podman check, or `None` when it can. Until the first result arrives, a host without an ID conflict
/// needs a Podman check. An entry with no check is one the helm cannot route a check to, and says
/// what the helm's places read says of it. Settings → Containers draws a host's state from the same pushed check
/// (`settings/containers.rs`).
///
/// A failed check's reason can quote the host's own command output, so it stays host text for whoever draws it.
/// A duplicate ID comes from the host connection and can already rule out a launch before the first Podman
/// check finishes. Use its raw fields even then, since the plain reason has already escaped the ID.
pub fn container_reason(host: &HostView) -> Option<Line> {
    let Some(check) = host.container_check.as_ref() else {
        return Some(CANNOT_RUN_CONTAINERS.into());
    };
    if let Some(duplicate) = &check.duplicate_identity {
        return Some(duplicate_identity_sentence("container-host-reason", duplicate).into());
    }
    match check.checked_at {
        Some(_) if check.usable => None,
        Some(_) => Some(check.reason.as_deref().map_or_else(
            || NEEDS_PODMAN_CHECK.into(),
            |reason| host_words("container-host-reason", reason),
        )),
        None => Some(NEEDS_PODMAN_CHECK.into()),
    }
}

/// The helm's `words` as a line of host text, under `id`.
fn host_words(id: &'static str, words: &str) -> Line {
    HostSentence::new(id)
        .host(&HostText::from_host(words))
        .into()
}

/// Whether `host` can hold containers at all: the helm's own machine or an SSH host, never an environment's own host
/// (R-KKFCJ: "an environment host cannot itself host containers"). The host kind's own answer, which Settings →
/// Containers lists its hosts by too ([`HostKind::holds_containers`]).
pub fn is_container_host(host: &HostView) -> bool {
    HostKind::of(host).holds_containers()
}

/// Where a managed checkout's preview stands for the draft as it is now: the view asks the helm again whenever what a
/// preview answers for changes (the host and its installation, the repository, the name, the agent choices), and an
/// answer for anything earlier is not one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Preview<'a> {
    /// No current answer yet: asked, about to be asked, or not askable.
    Waiting,
    /// The helm's answer: the exact folder, which the create sends back unchanged.
    Ready(&'a AcceptedGithubPreview),
    /// The helm refused to preview it, in its words, which the view shows beside the preview.
    Failed,
}

/// Why a managed checkout without a chosen repository cannot launch, the old launcher's words.
pub const SELECT_REPOSITORY: &str = "Select a GitHub repository before launching";
/// Why a named conversation cannot start in a managed checkout: a new clone has no conversation to resume. The old
/// launcher's words, which it said at the press.
pub const CONVERSATION_IN_CHECKOUT: &str =
    "You can't resume a conversation in a new managed checkout. Choose an existing folder instead.";
const CONVERSATION_WITH_PROMPT: &str =
    "This agent can't take an initial prompt when resuming a conversation.";
/// Why a managed checkout waits for its preview, the old launcher's words.
pub const WAIT_FOR_PREVIEW: &str = "Wait for the checkout folder path to load before launching";
/// Why a managed checkout whose preview failed cannot launch. The failure is kept until something the preview answers
/// for changes, so waiting alone does not help. This names two changes the user can always make: another name, or
/// choosing the repository again, the same one included. The host's own words show by Folder.
pub const PREVIEW_FAILED: &str = "The checkout folder isn't ready. See the error by Folder. Change the name or choose the repository again to retry.";
/// Why New waits for the chosen host's launch history before launching into its untouched default folder, the old
/// launcher's words: the history decides which folder that default is (`LaunchDraft::folder_default`).
pub const FOLDER_DEFAULT_WAITING: &str =
    "Wait for this host's default folder to load before launching";
/// Why a managed checkout cannot launch on a host without an installation identity. Even a resumable host needs
/// this identity to bind the preview to the installation the user chose.
pub const UNVERIFIED_HOST: &str =
    "This host hasn't been verified yet, so Farhelm can't create a managed checkout on it.";

/// Both the launch check and its folder status require the same recorded installation.
pub(super) fn has_checkout_identity(host: &HostView) -> bool {
    host.identity.as_deref().is_some_and(|id| !id.is_empty())
}

/// Why a launch cannot start, shared by its button's help and inline refusal. Most reasons are the app's own words, but
/// a new environment can quote a host and Restart with can name a session's custom agent ID. Keep those values
/// separate from the app's words until drawn.
///
/// It also carries the setting that fixes it, when one does, for the button beside it (R-9BKQW). Whoever decides the
/// reason sets the link, and nothing works it out from the words. Anything that converts to a [`Line`] is a reason
/// without a link.
#[derive(Clone, Debug, PartialEq)]
pub struct Refusal {
    words: Line,
    fix: Option<Link>,
}

impl Refusal {
    /// The same reason, fixed at `link` when there is one.
    pub(super) fn fixed_at(self, link: impl Into<Option<Link>>) -> Self {
        Self {
            fix: link.into(),
            ..self
        }
    }

    /// The reason alone, with no lead.
    pub(super) fn words(&self) -> &Line {
        &self.words
    }

    /// The setting that fixes it, if one does.
    pub(super) fn fix(&self) -> Option<&Link> {
        self.fix.as_ref()
    }

    /// The reason after `lead` ("Not launched. "). One that already is a sentence keeps its own element id.
    pub(super) fn after(&self, lead: String) -> HostSentence {
        match &self.words {
            Line::App(words) => HostSentence::new("launcher-refusal-words")
                .text(lead)
                .text(words.clone()),
            Line::Sentence(sentence) => sentence.clone().prepend_text(lead),
        }
    }
}

impl<Reason: Into<Line>> From<Reason> for Refusal {
    fn from(reason: Reason) -> Self {
        Self {
            words: reason.into(),
            fix: None,
        }
    }
}

impl From<Remedy> for Refusal {
    fn from(remedy: Remedy) -> Self {
        Self {
            words: remedy.line(),
            fix: remedy.fix().cloned(),
        }
    }
}

/// The field and the Launch refusal give the same remedy. A fixed example also works for input like `..`
/// and keeps any host-supplied folder out of the app's words.
pub(super) fn folder_path_message(issue: FolderPathIssue) -> &'static str {
    match issue {
        FolderPathIssue::Empty => "Choose a folder",
        FolderPathIssue::Relative => "Start the folder with / or ~/, for example ~/projects/app",
        FolderPathIssue::NamedHome => {
            "~user isn't supported. Use ~, or start the folder with / or ~/"
        }
    }
}

impl LaunchDraft {
    /// Judge the folder exactly as the launch would send it, even without a connection. A checkout or new
    /// environment supplies its own path. New's placeholder can still change until its default settles (R-XH3G1).
    pub(super) fn folder_path_issue(&self) -> Option<FolderPathIssue> {
        if self.checkout.is_some() || self.target.is_some() || self.folder_default_waiting() {
            return None;
        }
        check_folder_path(self.folder.value()).err()
    }

    /// Why the draft's place cannot take a launch now: a new environment's reasons, which take the host's place since it
    /// has no host yet, or else the chosen host's. The first of [`Self::launch_refusal`]'s reasons, and the one the launcher
    /// puts before its own waits (a `gh:` query not yet picked).
    pub(super) fn place_refusal(&self, target: Target<'_>) -> Option<Refusal> {
        match &self.target {
            Some(environment) => environment_refusal(environment, target),
            None => self.host_refusal(target.hosts),
        }
    }

    /// Why this draft cannot launch now, or `None` when it can. The first reason in the old app's order wins, so the
    /// user fixes one thing at a time.
    ///
    /// `live` is the source session's stored launch as the store holds it now, for Restart with: a launch that changed
    /// since the launcher opened is refused rather than restarted with edits made against what it was (the old app's
    /// "This session's launch settings changed" check).
    pub(super) fn launch_refusal(
        &self,
        target: Target<'_>,
        live: Option<&SessionLaunch>,
    ) -> Option<Refusal> {
        self.place_refusal(target)
            .or_else(|| self.draft_refusal(target, live))
    }

    /// The draft's own reasons, after the place has been found usable.
    fn draft_refusal(&self, target: Target<'_>, live: Option<&SessionLaunch>) -> Option<Refusal> {
        // The old order: the destination's reasons come right after the host's, before the launch kind's.
        if let Some(reason) = self.checkout_refusal(target) {
            return Some(reason.into());
        }
        // The old order: the remembered folder's installation, then the folder default's wait.
        if self.folder_installation_moved(target.hosts) {
            return Some(FOLDER_INSTALLATION_MOVED.into());
        }
        // A default for an installation the host row no longer names is about to be decided again (while drawing), so
        // it waits as a pending one does, even in the frame before that.
        if self.default_moved(target.hosts)
            || (self.folder_default_waiting()
                && !target.hosts.iter().any(|host| self.can_wake(host)))
        {
            return Some(FOLDER_DEFAULT_WAITING.into());
        }
        if let Some(issue) = self.folder_path_issue() {
            return Some(folder_path_message(issue).into());
        }
        // Clone and Replace with seed both kinds of saved launch. Switching tabs leaves the other draft intact,
        // so only the choice that would actually be sent can prevent this launch.
        let agent = match self.tab {
            Tab::Agent => self.agent.harness,
            Tab::Command => self.command.agent,
        };
        if let Some(agent) = agent
            && let Err(reason) = agent.require_offered()
        {
            return Some(reason.into());
        }
        match self.tab {
            Tab::Agent => {
                if let Some(reason) = self.agent_refusal(target.catalog) {
                    return Some(reason.into());
                }
            }
            Tab::Command => {
                if let Some(id) = &self.command.custom_agent {
                    let registration = &self.command.custom_registration;
                    // A restart holds the agent type, so only registering the agent again helps. Elsewhere the form
                    // itself has a way on, and nothing in Settings is needed.
                    if self.holds(Field::AgentType) && *registration == CustomRegistration::Deleted
                    {
                        let reason = deleted_refusal(id, "launcher-refusal-words", self.tab);
                        return Some(Refusal::from(reason).fixed_at(registration.restart_fix(id)));
                    }
                    if let Some(reason) = registration.refusal(
                        "This custom agent was deleted. Choose Custom to keep running this command."
                    ) {
                        return Some(reason.into());
                    }
                }
                if self.command.command.trim().is_empty() {
                    return Some("Enter an agent command before launching".into());
                }
                if self.command.effective_yolo().is_none() {
                    return Some(
                        "Choose whether this command runs in YOLO mode before launching".into(),
                    );
                }
            }
        }
        if let Mode::RestartWith(restart) = &self.mode {
            return self.restart_refusal(restart, live).map(Refusal::from);
        }
        if self.tab == Tab::Command
            && let Some(Err(error)) = self.command_launch().map(|command| command.validate())
        {
            return Some(capitalized(&error).into());
        }
        None
    }

    /// The request tests inspect the same wording assistive technology reads.
    #[cfg(test)]
    pub(super) fn refusal(
        &self,
        target: Target<'_>,
        live: Option<&SessionLaunch>,
    ) -> Option<String> {
        self.launch_refusal(target, live)
            .map(|reason| reason.words().accessible_text().to_string())
    }

    /// Check the Agent tab's launch choices, including models supplied without a trip through the model field.
    fn agent_refusal(&self, catalog: Catalog<'_>) -> Option<String> {
        let Some(selection) = self.agent_selection() else {
            return Some("Choose an agent or shell before launching".to_owned());
        };
        if self.agent.permissions == Some(LaunchPermission::Custom)
            && split_permission_flags(&self.agent.permission_flags).is_err()
        {
            return Some("Enter valid custom permission flags before launching".to_owned());
        }
        if selection.harness.uses_custom_catalog() {
            if selection.custom_agent.is_none() {
                return Some("Choose a custom agent before launching".into());
            }
            if let Some(reason) = self
                .agent
                .custom_registration
                .refusal(super::custom_registration::DELETED_AGENT_HELP)
            {
                return Some(reason.to_owned());
            }
            for (field, value) in [
                ("model", selection.model.as_deref()),
                (
                    "effort",
                    selection.effort.as_ref().map(|value| value.as_cli_arg()),
                ),
            ] {
                if let Some(reason) = value.and_then(|value| {
                    farhelm_proto::custom_agents::validate_model_or_effort(value).err()
                }) {
                    return Some(format!("Custom agent {field}: {reason}"));
                }
            }
        } else if let Some(reason) = builtin_model_error(&selection) {
            return Some(reason);
        } else if let Some(issue) = selection_incompatibility(&selection, catalog) {
            return Some(issue.message(
                self,
                selection.harness,
                (self.agent.effort, self.agent.model.is_some()),
            ));
        }
        if self.wrapper_error().is_some() {
            return Some("Correct the wrapper prefix before launching".to_owned());
        }
        if self.agent.container.is_some() {
            return Some(RETIRED_CONTAINER_REASON.to_owned());
        }
        if let Some(prompt) = self.active_prompt()
            && let Err(error) = farhelm_proto::launcher::check_initial_prompt(prompt)
        {
            return Some(capitalized(&error));
        }
        self.named_start_error()
    }

    /// The field to mark even when an earlier prerequisite (e.g. the host) blocks Launch. Custom agents
    /// have their own literal fields. Bad flag syntax and an invalid model spelling have their own errors.
    pub(super) fn catalog_incompatibility(
        &self,
        catalog: Catalog<'_>,
    ) -> Option<CatalogIncompatibility> {
        let selection = self.agent_selection()?;
        if selection.harness.uses_custom_catalog()
            || builtin_model_error(&selection).is_some()
            || (selection.permissions == Some(LaunchPermission::Custom)
                && selection.permission_flags.is_none())
        {
            return None;
        }
        selection_incompatibility(&selection, catalog)
    }

    /// An unchanged launch needs an edit or a conversation (R-RXD4A). Once edited, both command lines get the
    /// same checks and refusal wording as New.
    fn restart_refusal(&self, restart: &Restart, live: Option<&SessionLaunch>) -> Option<String> {
        let baseline = &restart.baseline;
        if self.requires_conversation() && self.active_conversation().is_none() {
            return Some(format!("Enter a {} to restart", self.conversation_name()));
        }
        if self.restart_edit().as_ref() == Some(baseline) && self.active_conversation().is_none() {
            return Some("Change a setting before restarting".to_owned());
        }
        if let (RestartBaseline::Command(_), Some(Err(error))) = (
            baseline,
            self.command_launch().map(|command| command.validate()),
        ) {
            return Some(capitalized(&error));
        }
        if live != Some(&restart.opened) {
            return Some(
                "This session's settings changed. Close this dialog and open Restart with… again."
                    .to_owned(),
            );
        }
        None
    }

    /// A managed checkout needs a repository, a verified existing installation and no named conversation. A
    /// connected host needs its current preview. A resumable host can take the press before there is a connection on
    /// which to ask for that preview.
    fn checkout_refusal(&self, target: Target<'_>) -> Option<&'static str> {
        let checkout = self.checkout.as_ref()?;
        if checkout.repo.is_none() {
            return Some(SELECT_REPOSITORY);
        }
        if self.conversation_in_checkout() {
            return Some(CONVERSATION_IN_CHECKOUT);
        }
        // A new environment has no installation to verify and no folder to preview yet (the module docs).
        if self.target.is_some() {
            return None;
        }
        let host = self
            .host
            .and_then(|id| target.hosts.iter().find(|host| host.id == id))
            .filter(|host| has_checkout_identity(host));
        let Some(host) = host else {
            return Some(UNVERIFIED_HOST);
        };
        if self.can_wake(host) {
            return None;
        }
        match target.preview {
            Preview::Ready(_) => None,
            Preview::Waiting => Some(WAIT_FOR_PREVIEW),
            Preview::Failed => Some(PREVIEW_FAILED),
        }
    }

    /// A Resume can wake the existing environment in this phase. An ordinary disconnected host still needs its own
    /// recovery first, and a new environment launch has no existing destination to resume. Whether a press may send that
    /// Resume is [`Self::host_refusal`]'s, which also refuses a host whose setup never finished.
    pub(super) fn can_wake(&self, host: &HostView) -> bool {
        self.wake_provider(host).is_some()
    }

    /// The same eligibility check governs Folder's preview and the launcher's choice of recovery advice.
    /// An unfinished host offers that advice only in a state where a launch would otherwise wake it.
    fn wake_provider(&self, host: &HostView) -> Option<ProviderUi> {
        self.target
            .is_none()
            .then(|| self.existing_wake_provider(host))
            .flatten()
    }

    /// A retained repository supplies Existing host itself, even if the form currently offers
    /// a new environment. Its row and the resulting draft must agree on wake eligibility.
    pub(super) fn existing_wake_provider(&self, host: &HostView) -> Option<ProviderUi> {
        if self.host == Some(host.id) && resumable(&host.state) {
            HostKind::of(host).provider().map(ProviderUi)
        } else {
            None
        }
    }

    /// The target host's refusal, if it is neither connected nor available to wake. Restart with holds its source's
    /// host, so its remedy cannot ask the user to select another.
    ///
    /// Every wake asks here first. Waking an unfinished sandbox would start charges without getting a connection
    /// (R-6J06Y). Hosts can recover that sandbox, but an unfinished container needs replacing (R-ESEV3).
    pub(super) fn host_refusal(&self, hosts: &[HostView]) -> Option<Refusal> {
        let view = self
            .host
            .and_then(|id| hosts.iter().find(|host| host.id == id));
        let wake = view.and_then(|host| self.wake_provider(host));
        let words = match (&self.mode, view) {
            (_, Some(host))
                if matches!(host.state, HostStateView::Connected { .. })
                    || (wake.is_some() && !setup_unfinished(host)) =>
            {
                None
            }
            (Mode::RestartWith(_), None) => Some(
                "Couldn't confirm this session's host. Close this dialog and open Restart with… again.",
            ),
            (Mode::RestartWith(_), Some(_)) => Some(
                "This session's host is unavailable. Wait for it to reconnect before restarting.",
            ),
            (Mode::New | Mode::Clone { .. } | Mode::ReplaceWith { .. }, _) => Some(wake.map_or(
                "Choose a connected host before launching",
                ProviderUi::unfinished_wake_refusal,
            )),
        };
        words.map(Refusal::from)
    }

    /// Request builders require an actual connection even when the press is allowed to wake the host.
    fn connected_host<'a>(&self, hosts: &'a [HostView]) -> Option<&'a HostView> {
        hosts.iter().find(|host| {
            self.host == Some(host.id) && matches!(host.state, HostStateView::Connected { .. })
        })
    }

    /// The Agent tab as the launch it would send: `None` without an agent type. The flags and the wrapper are taken
    /// only when they parse ([`Self::launch_refusal`] has already refused text that does not), and a permission the agent
    /// does not offer becomes its default, except in Restart with, which keeps the stored permission as it was built.
    pub fn agent_selection(&self) -> Option<LaunchSelection> {
        let agent = &self.agent;
        let harness = agent.harness?;
        let permissions = if matches!(self.mode, Mode::RestartWith(_)) {
            agent.permissions
        } else {
            harness.request_permission(agent.permissions)
        };
        let permission_flags = (permissions == Some(LaunchPermission::Custom))
            .then(|| split_permission_flags(&agent.permission_flags).ok())
            .flatten();
        let wrapper_prefix = (!agent.wrapper.is_empty())
            .then(|| split_wrapper_prefix(&agent.wrapper).ok())
            .flatten();
        Some(LaunchSelection {
            custom_agent: agent.custom_agent.clone(),
            harness,
            model: agent.model.clone(),
            effort: agent.effort_value(),
            permissions,
            permission_flags,
            guarded_reviewer: None,
            workspace_trust: None,
            wrapper_prefix,
            container: agent.container.clone(),
        })
    }

    /// Whether Restart with marks the wrapper prefix as edited away from the `stored` launch's (R-RXD4A). It compares
    /// what the restart would send, so extra spaces are no edit, as they are none to the main button. Text that does not
    /// parse is refused at the press, but [`Self::agent_selection`] reads it as no wrapper. Beside a stored launch
    /// without one it would look untouched, so it counts as an edit by itself.
    ///
    /// The text the editor opened with is never an edit, whether or not it parses: a session can keep a stored prefix
    /// that is over today's limits or holds an unmatched quote (R-NQHRB), and nobody has touched it.
    pub(super) fn wrapper_edited(&self, stored: &LaunchSelection) -> bool {
        self.agent.wrapper != joined(stored.wrapper_prefix.as_deref())
            && (self.wrapper_error().is_some()
                || self
                    .agent_selection()
                    .is_none_or(|edited| edited.wrapper_prefix != stored.wrapper_prefix))
    }

    /// [`Self::wrapper_edited`] for the Custom permission flags, while Custom is chosen. Here too the text the editor
    /// opened with is never an edit. For a launch stored without Custom that text is empty, which does not parse as
    /// flags, and choosing Custom has a mark of its own.
    pub(super) fn flags_edited(&self, stored: &LaunchSelection) -> bool {
        let opened_with = stored
            .permission_flags
            .as_deref()
            .map(join_permission_flags)
            .unwrap_or_default();
        self.agent.permission_flags != opened_with
            && (split_permission_flags(&self.agent.permission_flags).is_err()
                || self
                    .agent_selection()
                    .is_none_or(|edited| edited.permission_flags != stored.permission_flags))
    }

    /// The Command tab as the launch it would send: `None` until the YOLO question is answered. The resume command
    /// counts only while Resume is on and an agent type is declared.
    pub fn command_launch(&self) -> Option<CommandLaunch> {
        let command = &self.command;
        Some(CommandLaunch {
            custom_agent: command.custom_agent.clone(),
            command: command.command.clone(),
            yolo: command.effective_yolo()?,
            agent: command.agent,
            resume: (command.resume_on && command.agent.is_some()).then(|| command.resume.clone()),
        })
    }

    /// The initial prompt this launch sends: only on the Agent tab, only when the agent type can take one (or none is
    /// chosen yet), and only when it is not empty. Text kept while that does not hold stays in the draft unsent.
    pub fn active_prompt(&self) -> Option<&str> {
        let supported = self
            .agent
            .harness
            .is_none_or(|harness| !harness.is_retired() && harness.supports_initial_prompt(false));
        (self.tab == Tab::Agent && supported && !self.prompt.is_empty())
            .then_some(self.prompt.as_str())
    }

    /// The conversation selector this launch sends: only on the Agent tab, for an agent that offers one, when filled
    /// in.
    pub(super) fn active_conversation(&self) -> Option<&str> {
        (self.tab == Tab::Agent && self.offers_conversation() && !self.conversation.is_empty())
            .then_some(self.conversation.as_str())
    }

    /// What a sentence calls the conversation field for the chosen agent. With no agent chosen
    /// there is no field to match, and the word most agents use stands in.
    pub(super) fn conversation_name(&self) -> &'static str {
        self.agent
            .harness
            .map_or("conversation ID", LaunchHarness::conversation_field_name)
    }

    /// A name needs a resume command to launch. A required selector in Restart with stays editable while its
    /// registration is unread, so the user can keep or enter the name while the launch waits.
    pub(super) fn offers_conversation(&self) -> bool {
        self.agent.harness.is_some_and(|harness| {
            !harness.is_retired()
                && harness.offers_named_conversation()
                && (!harness.uses_custom_catalog()
                    || matches!(
                        self.agent.custom_registration,
                        CustomRegistration::Present {
                            supports_resumption: true,
                            ..
                        }
                    )
                    || (self.requires_conversation() && self.agent.custom_registration.is_unread()))
        })
    }

    /// The restart could not acquire a captured conversation. Supplying a valid selector makes it actionable,
    /// but the setting remains required for this restart and must stay visible.
    pub(super) fn requires_conversation(&self) -> bool {
        matches!(&self.mode, Mode::RestartWith(restart) if restart.conversation_required)
    }

    /// A saved or typed wrapper uses the same parser for the field warning and the launch prerequisite.
    pub(super) fn wrapper_error(&self) -> Option<String> {
        if self.agent.wrapper.is_empty() {
            return None;
        }
        split_wrapper_prefix(&self.agent.wrapper).err()
    }

    /// The field warning uses the checkout prerequisite even while an earlier refusal takes precedence.
    pub(super) fn conversation_error(&self) -> Option<String> {
        if self.conversation_in_checkout() {
            return Some(CONVERSATION_IN_CHECKOUT.to_owned());
        }
        self.named_start_error()
    }

    /// A selected checkout destination conflicts with a named start even before a repository has been picked.
    fn conversation_in_checkout(&self) -> bool {
        self.checkout.is_some() && self.active_conversation().is_some()
    }

    /// Apply the helm's literal selector boundary before submission. A valid selector can still conflict with a
    /// prompt on an agent that only accepts prompts for fresh starts.
    fn named_start_error(&self) -> Option<String> {
        if self.tab == Tab::Agent
            && self
                .agent
                .harness
                .is_some_and(LaunchHarness::uses_custom_catalog)
            && !self.conversation.is_empty()
            && matches!(
                self.agent.custom_registration,
                CustomRegistration::Present {
                    supports_resumption: false,
                    ..
                }
            )
        {
            return Some(if self.requires_conversation() {
                "This custom agent no longer supports resumption."
            } else {
                "This custom agent cannot resume now. Clear the conversation ID to start a new conversation."
            }.into());
        }
        let conversation = self.active_conversation()?;
        let harness = self.agent.harness?;
        // There can't be a captured root on a host that doesn't exist yet. Refuse before provisioning it.
        if self.target.is_some() && harness.requires_goal_inspection() {
            return Some(
                "To resume this conversation, choose the host where Farhelm saved it.".into(),
            );
        }
        if let Err(error) = validate_launch_conversation(harness, conversation) {
            return Some(capitalized(&error));
        }
        (self.active_prompt().is_some() && !harness.supports_initial_prompt(true))
            .then(|| CONVERSATION_WITH_PROMPT.to_owned())
    }

    /// Offer “Restart guarded instead” only when the guarded launch would still differ from the stored one.
    /// Otherwise the restart has no edit to send (R-F8ZQN). Every other mode starts a new session.
    pub fn guarded_still_changes(&self) -> bool {
        let Mode::RestartWith(restart) = &self.mode else {
            return true;
        };
        // A named conversation is a change of its own, which a guarded restart keeps (the old rule counted it too).
        if self.active_conversation().is_some() {
            return true;
        }
        let mut guarded = self.clone();
        guarded.choose_permissions(Some(LaunchPermission::Guarded));
        guarded.restart_edit().as_ref() != Some(&restart.baseline)
    }

    /// Restart with's edit, in the baseline's own shape, for comparing with the baseline and for the request.
    fn restart_edit(&self) -> Option<RestartBaseline> {
        let Mode::RestartWith(restart) = &self.mode else {
            return None;
        };
        match restart.baseline {
            RestartBaseline::Agent(_) => self.agent_selection().map(RestartBaseline::Agent),
            RestartBaseline::Command(_) => self.command_launch().map(RestartBaseline::Command),
        }
    }

    // -----------------------------------------------------------------------------------------------------------------
    // Request bodies
    // -----------------------------------------------------------------------------------------------------------------

    /// The create this draft sends (`POST /api/sessions`), for New and Clone; `None` while [`Self::launch_refusal`] names a
    /// reason. The YOLO confirmation is the caller's to set, after the user answers the host's question. Replace with
    /// sends this create inside [`Self::replace_body`]; sending it alone would create without deleting the source.
    pub fn create_body(&self, target: Target<'_>) -> Option<CreateSessionBody> {
        // A new environment's launch goes to its own route ([`Self::environment_body`]), never the ordinary create.
        if self.target.is_some() || self.launch_refusal(target, None).is_some() {
            return None;
        }
        let host = self.connected_host(target.hosts)?;
        let (cwd, name, expected_incarnation, github_checkout) = match self.checkout_launch(target)
        {
            // A managed checkout starts in the previewed folder, on the connection the preview was taken on, with the
            // name its folder is named after (empty for an unnamed one, which the helm names `<repo>-N`).
            Some((repo, preview)) => {
                let title = self.checkout_title();
                (
                    preview.binding.cwd.clone(),
                    title.clone(),
                    Some(preview.incarnation),
                    Some(GithubCheckoutRequest {
                        repo,
                        title: Some(title),
                        preview: Some(preview.clone()),
                    }),
                )
            }
            None => (
                self.folder.value().clone(),
                self.name.value().clone(),
                Some(host.incarnation),
                None,
            ),
        };
        let mut body = self.create_request(cwd, name);
        body.host = Some(host.id);
        body.expected_incarnation = expected_incarnation;
        body.github_checkout = github_checkout;
        Some(body)
    }

    /// The create's launch, prompt, conversation and name as this draft holds them, starting in `cwd` with the name
    /// `name`, and naming no host, connection or checkout: the part the ordinary create and a new environment's share.
    fn create_request(&self, cwd: String, name: String) -> CreateSessionBody {
        let (launch, command) = match self.tab {
            Tab::Agent => (self.agent_selection(), None),
            Tab::Command => (None, self.command_launch()),
        };
        CreateSessionBody {
            expected_cwd: None,
            goal_consent: None,
            host: None,
            expected_incarnation: None,
            cwd,
            // Spaces alone ask for a generated name. Keep whitespace the field spells out, though. Otherwise a
            // tab entered as `<U+0009>` would disappear before the title check could refuse it (R-EGXWB).
            title: (!name.trim().is_empty() || crate::components::needs_escaping(&name, false))
                .then_some(name),
            launch,
            command,
            prompt: self.active_prompt().map(str::to_owned),
            conversation: self.active_conversation().map(str::to_owned),
            confirm_yolo: false,
            github_checkout: None,
        }
    }

    /// The create in a new environment this draft sends (`POST /api/environment-sessions`), for New and Clone with a
    /// recipe chosen; `None` without one, or while [`Self::launch_refusal`] names a reason. The recipe and place go beside
    /// the create, which names no host or connection (the environment does not exist yet) and starts in the
    /// environment's home. `confirmed`, the answer to "Create a sandbox for this session?", is the caller's to set.
    pub fn environment_body(&self, target: Target<'_>) -> Option<EnvironmentCreateBody> {
        let LaunchTarget::Environment { recipe, place } = self.target.clone()?;
        if self.launch_refusal(target, None).is_some() {
            return None;
        }
        let repo = self
            .checkout
            .as_ref()
            .and_then(|checkout| checkout.repo.as_ref());
        let request = match repo {
            // A managed checkout goes with no folder and no preview: the helm previews it once the new environment's
            // Farhelm connects, under the name the checkout gets (the old launcher's body, `cwd` empty).
            Some(repo) => {
                let title = self.checkout_title();
                let mut request = self.create_request(String::new(), title.clone());
                request.github_checkout = Some(GithubCheckoutRequest {
                    repo: repo_identifier(repo),
                    title: Some(title),
                    preview: None,
                });
                request
            }
            None => self.create_request(ENVIRONMENT_HOME.to_owned(), self.name.value().clone()),
        };
        // A numbered default name (a template's base, or Clone's `<title>-clone`) is the helm's to number once it can
        // see what is taken there.
        let name_kind = match repo.and_then(|_| self.numbered_base()) {
            Some(_) => Some(TemplateNameKind::Base),
            None => self.name_kind,
        };
        Some(EnvironmentCreateBody {
            recipe,
            place,
            confirmed: false,
            confirmed_size: None,
            confirmed_scope: None,
            name_kind,
            request,
        })
    }

    /// A managed checkout's repository and current preview, for the create: `None` for a folder destination.
    /// [`Self::launch_refusal`] has already refused a checkout without both.
    fn checkout_launch<'a>(
        &self,
        target: Target<'a>,
    ) -> Option<(String, &'a AcceptedGithubPreview)> {
        let repo = self.checkout.as_ref()?.repo.as_ref()?;
        match target.preview {
            Preview::Ready(preview) => Some((repo_identifier(repo), preview)),
            Preview::Waiting | Preview::Failed => None,
        }
    }

    /// Replace with's request (`POST /api/sessions/{id}/replace`): this draft's create, then the source's delete
    /// under the precondition matching what the launcher showed about the source at the press (R-2PHC8: "Replace with's
    /// launch button confirms the delete").
    pub fn replace_body(
        &self,
        target: Target<'_>,
        guard: DeleteGuard,
    ) -> Option<ReplaceSessionBody> {
        let with = self.create_body(target)?;
        Some(ReplaceSessionBody {
            expected_agent_instance: self.source_agent.clone(),
            bulk: false,
            confirm_yolo: false,
            with: Some(with),
            // The user reviewed these settings here, so they shape the next defaults (R-0S4WZ).
            settings_from_source: false,
            only_if_nothing_alive: guard.only_if_nothing_alive(),
            only_if_agent_ended: guard.only_if_agent_ended(),
            refuse_if_tabs_open: guard.refuse_if_tabs_open(),
            failed_run: guard.failed_run(),
            // The user approves the launch in the form, not the source's.
            expected_launch: None,
        })
    }

    /// Restart with's request (`POST /api/sessions/{id}/restart`): the edited launch in the baseline's shape, and the
    /// conversation the user named, if any. `stop_if_running` says the user confirmed stopping a working agent ("Stop
    /// and restart").
    /// Pin the routed connection at dispatch, as a create does. A verified YOLO answer can first follow a reconnect
    /// to the same installation, then the retry pins that newly observed connection.
    pub fn restart_body(
        &self,
        target: Target<'_>,
        live: Option<&SessionLaunch>,
        stop_if_running: bool,
    ) -> Option<RestartSessionBody> {
        if self.launch_refusal(target, live).is_some() {
            return None;
        }
        let host = self.connected_host(target.hosts)?;
        let (with, with_command) = match self.restart_edit()? {
            RestartBaseline::Agent(selection) => (Some(selection), None),
            RestartBaseline::Command(command) => (None, Some(command)),
        };
        Some(RestartSessionBody {
            expected_agent_instance: self.source_agent.clone(),
            goal_consent: None,
            bulk: false,
            expected_incarnation: Some(host.incarnation),
            conversation: self.active_conversation().map(str::to_owned),
            stop_if_running,
            with,
            with_command,
            confirm_yolo: false,
        })
    }
}

/// A missing recipe has the same explanation at selection and at submission.
fn listed_recipe<'a>(
    recipes: impl IntoIterator<Item = &'a RecipeView>,
    name: &str,
) -> Result<&'a RecipeView, String> {
    recipes
        .into_iter()
        .find(|recipe| recipe.name == name)
        .ok_or_else(|| format!("Recipe \"{name}\" is unavailable"))
}

/// An existing host that can no longer hold containers counts as removed.
fn container_host<'a>(
    hosts: impl IntoIterator<Item = &'a HostView>,
    id: i64,
) -> Option<&'a HostView> {
    hosts
        .into_iter()
        .find(|host| host.id == id && is_container_host(host))
}

/// Only an authoritative listing proves a saved choice has gone away.
/// Temporary launch problems still allow filling the form to change other choices.
pub(super) fn missing_target(
    environment: &LaunchTarget,
    collections: &Collections,
) -> Option<String> {
    if collections
        .meta(Collection::Recipes)
        .is_some_and(|meta| meta.availability == Availability::Available)
        && let Err(reason) =
            listed_recipe(collections.ordered::<RecipeView>(), environment.recipe())
    {
        return Some(reason);
    }
    let id = environment.place().container_host()?;
    if collections.meta(Collection::Hosts)?.availability != Availability::Available {
        return None;
    }
    container_host(collections.ordered::<HostView>(), id)
        .is_none()
        .then(|| CONTAINER_HOST_UNAVAILABLE.to_owned())
}

/// A new environment's reason, if it has one, in the old launcher's order: the catalog has arrived and can be read, it
/// lists the recipe, the provider can run it with the account as read ([`ProviderUi::recipe_refusal`]: a sandbox's API
/// key, SSH key and snapshot), and a container's host can hold it.
fn environment_refusal(environment: &LaunchTarget, target: Target<'_>) -> Option<Refusal> {
    let recipes = match target.recipes {
        Recipes::Loading => return Some(LOADING_RECIPES.into()),
        // The read's own words, as the old launcher showed them.
        Recipes::Unreadable(error) => {
            return Some(host_words("recipe-catalog-error", error).into());
        }
        Recipes::Listed(recipes) => recipes,
    };
    let name = environment.recipe();
    // Entering a segment while the catalog lists no recipe the provider can run leaves the recipe unchosen.
    if name.is_empty() {
        return Some(if target.recipes.needs_recipe(environment) {
            Refusal::from(CREATE_RECIPE).fixed_at(Link::Recipes)
        } else {
            CHOOSE_RECIPE.into()
        });
    }
    let recipe = match listed_recipe(recipes, name) {
        Ok(recipe) => recipe,
        Err(reason) => return Some(reason.into()),
    };
    if let Some(remedy) =
        ProviderUi(environment.provider()).recipe_refusal(recipe, target.account.settings())
    {
        return Some(remedy.into());
    }
    // A place on a container host needs that host; another place has no host of the user's to check.
    let id = environment.place().container_host()?;
    match container_host(target.hosts, id) {
        None => Some(CONTAINER_HOST_UNAVAILABLE.into()),
        Some(host) => container_reason(host).map(Refusal::from),
    }
}

/// Check the stored spelling as it would be sent. A template can bypass the model field, and OpenCode's
/// provider advice takes precedence even when another agent owns that model (R-DZD9X).
fn builtin_model_error(selection: &LaunchSelection) -> Option<String> {
    if !selection.harness.offers_model() {
        return None;
    }
    selection
        .harness
        .validate_builtin_model_id(selection.model.as_deref()?)
        .err()
}

/// The first incompatible choice in the request, shared by the launch refusal and the marker under the field.
/// Only the release catalog's spelling of a model may go into the message. The saved id can be host text.
#[derive(Clone, Debug)]
pub(super) enum CatalogIncompatibility {
    ModelOwnedElsewhere {
        catalog_id: String,
        owners: Vec<LaunchHarness>,
    },
    UnsupportedModelForAgent,
    EffortNotOffered,
    PermissionNotOffered,
    Other,
}

impl CatalogIncompatibility {
    /// The warning and Launch give the same advice. A press outside Model can clear the effort and change
    /// whether a model is set, so the marker supplies the values shown when the press began.
    pub(super) fn message(
        &self,
        draft: &LaunchDraft,
        harness: LaunchHarness,
        (effort, has_model): (Option<LaunchEffort>, bool),
    ) -> String {
        let agent = harness_label(harness);
        // Restart with holds the agent and Reset choices restores the very value being refused.
        let hidden_remedy = if draft.holds(Field::AgentType) {
            "Use Replace with… to start a fresh session instead."
        } else {
            "Choose another agent or press Reset choices before launching."
        };
        match self {
            Self::ModelOwnedElsewhere { catalog_id, owners } => {
                let mut reason = owned_elsewhere_message(catalog_id, harness, owners);
                if draft.holds(Field::AgentType) {
                    reason.push_str(" Use Replace with… to switch, or choose another model here.");
                }
                reason
            }
            Self::UnsupportedModelForAgent => {
                format!("{agent} doesn't take a model or effort. {hidden_remedy}")
            }
            Self::EffortNotOffered => {
                let effort = effort_label(effort);
                if harness.offers_effort() {
                    let model = if has_model { " for this model" } else { "" };
                    format!(
                        "{agent} doesn't offer {effort} effort{model}. Choose another effort before launching."
                    )
                } else {
                    format!("{agent} doesn't offer {effort} effort. {hidden_remedy}")
                }
            }
            Self::PermissionNotOffered if harness.is_shell() => {
                format!("{agent} doesn't take a permission mode. {hidden_remedy}")
            }
            Self::PermissionNotOffered => {
                let permission = permission_display(draft.agent.permissions);
                format!(
                    "{agent} doesn't offer {permission} permissions. Choose another permission mode before launching."
                )
            }
            Self::Other => format!(
                "The saved permission settings aren't valid for {agent}. Choose a permission mode before launching."
            ),
        }
    }
}

/// Check what the launcher would send. Without a catalog read, only agent-wide restrictions apply.
/// A failed or pending read says nothing about which models an agent owns or which efforts a model takes.
fn selection_incompatibility(
    selection: &LaunchSelection,
    catalog: Catalog<'_>,
) -> Option<CatalogIncompatibility> {
    let harness = selection.harness;
    if check_permission_flags(selection.permissions, selection.permission_flags.as_deref()).is_err()
    {
        return Some(CatalogIncompatibility::Other);
    }
    if !harness.offers_model() && (selection.model.is_some() || selection.effort.is_some()) {
        return Some(CatalogIncompatibility::UnsupportedModelForAgent);
    }
    if let (Some(catalog), Some(model)) = (catalog, &selection.model) {
        // An older spelling can still be a custom id elsewhere. A borrower can use its lender's
        // rows, but only actual catalog rows count when naming the owners (R-0WA5C).
        let id = harness.catalog_model_id(model);
        let known = catalog.iter().filter(|candidate| candidate.id == id);
        if !known.clone().any(|row| row.offered_by(harness)) {
            let mut latest = known.filter(|row| row.latest).peekable();
            if let Some(row) = latest.peek() {
                return Some(CatalogIncompatibility::ModelOwnedElsewhere {
                    catalog_id: row.id.clone(),
                    owners: latest.map(|model| model.harness).collect(),
                });
            }
        }
    }
    if let Some(value) = &selection.effort {
        let fits = match catalog {
            None => harness.offers_effort(),
            Some(catalog) => value.known().is_some_and(|effort| {
                compatible_efforts(harness, selection.model.as_deref(), catalog).contains(&effort)
            }),
        };
        if !fits {
            return Some(CatalogIncompatibility::EffortNotOffered);
        }
    }
    selection
        .permissions
        .filter(|permission| !harness.offers_permission(*permission))
        .map(|_| CatalogIncompatibility::PermissionNotOffered)
}

/// A shared rule's error as the launcher shows it: the same words with a capital first letter.
pub(super) fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}
