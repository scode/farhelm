//! The launcher's draft: everything the session launcher holds while it is open, and every edit to it.
//!
//! `CONTRACT/launcher-composer.md` and `CONTRACT/sessions-lifecycle.md`. Framework-free on purpose (no GPUI type in
//! here, tested without a window): the launcher's view draws a [`LaunchDraft`] and turns each control's input into one
//! of its edit methods. The old app's equivalent was `create_form/draft.rs` with `launch_composer.rs` at reference
//! commit `24bc0580`; the rules shared with the helm (reconciling an agent switch, efforts per model, which permissions
//! an agent offers) are `farhelm_proto`'s and are called, never copied.
//!
//! Here's the TLDR of the shape:
//!
//! - Two tabs, each with its own fields ([`AgentChoices`], [`CommandChoices`]); switching tabs never copies one into
//!   the other, so each keeps its draft (R-RCSSY: "switching keeps each tab's draft"). The initial prompt and the
//!   conversation selector are one-time inputs beside them.
//! - A destination: host, folder and session name. The folder and the name are [`Draft`]s, because their touched mark
//!   decides whether something else may overwrite them: a host change re-seeds only a folder the user has not typed or
//!   picked (R-QNDMB). Instead of the folder, the destination can be a managed checkout
//!   ([`Checkout`]): a new clone of a GitHub repository the helm makes for the session (`CONTRACT/checkouts.md`).
//!   The folder is kept, unused, while a checkout is chosen, so choosing Folder again brings it back.
//! - A [`Mode`]: New, Clone, Replace with or Restart with. Clone, Replace with and Restart with are seeded from the
//!   source session's stored launch, verbatim, never parsed back from a command line (R-YXP5M). Seeding is a
//!   separate path from editing: it marks nothing touched and raises no banner. [`LaunchDraft::holds`] answers which
//!   fields a mode holds fixed.
//! - Every hand edit is one method (`choose_*`, `edit_*`) that applies the edit with all its side effects:
//!   reconciliation on an agent switch, the remembered wrapper prefix for the new agent, clearing what no longer fits,
//!   and the permission-escalation detection the red banner shows. These methods are the launcher's seam for anything
//!   that edits the draft the way a hand edit does. Composer search results and launch templates use them
//!   (R-DSP39). Templates take the combined YOLO answer from the fold (R-GGHZ4).
//!
//! The draft is a snapshot of the source taken when the launcher opens, as the old app's was: a session that changes
//! underneath an open Clone does not reseed it. The helm validates every launch again; nothing here turns a model id
//! into argv.
//!
//! - A placement ([`LaunchDraft::target`]): an existing host, or a new disposable environment made from a recipe at a
//!   place (R-W2PMD). Its three hand edits are [`LaunchDraft::choose_runs_on`],
//!   [`LaunchDraft::choose_recipe`] and [`LaunchDraft::choose_container_host`], a recent setup restores its whole
//!   placement through [`LaunchDraft::choose_placement`], and Clone and New opened beside an environment session seed
//!   the source's recipe and place through [`LaunchDraft::seed_target`]. The last two share the first edit's effects for
//!   as long as the environment is chosen; a seed differs in what Existing host then gives back.
//!   While a recipe is chosen a folder destination is the new environment's home, `~`, and nothing edits it: no folder
//!   default waits for a host's history, and no installation binds it. The folder the draft held for its host is set
//!   aside meanwhile and comes back with Existing host ([`LaunchDraft::folder_aside`]). A managed checkout works as on
//!   a host, its repository cloned inside the new environment (R-GMYWK, R-G5A4N), and it survives entering and leaving.
//!
//! Not here: the composer search's parsing, recent setups and the host's default-folder precedence (the view passes
//! the folder a host change should seed), a managed checkout's suggestions and preview (the view reads them from the
//! helm; the draft holds only what the user chose), which recipes and places can be chosen (the view offers those from
//! the store), and the launch's validation and request bodies.

use farhelm_proto::github_checkout::CheckoutNameSequence;
use farhelm_proto::launcher::{
    LaunchCatalogModel, TemplateNameKind, compatible_efforts, reconcile_harness_selection,
};
use farhelm_proto::{
    CommandLaunch, GithubRepo, LaunchEffort, LaunchEffortValue, LaunchHarness, LaunchPermission,
    LaunchSelection, LaunchTarget, SessionInfo, SessionLaunch, parse_github_repo,
    ui_channel::HostView,
};

use super::custom_registration::CustomRegistration;
use crate::drafts::Draft;
use crate::host_text::HostText;

/// The release's model catalog as the launcher read it: `None` until `GET /api/launch-catalog` answers (or when it
/// failed), which is not the same as an empty catalog. A missing catalog never makes a choice incompatible; the old
/// app refused catalog-dependent choices only against a catalog it had actually read (`launch_composer.rs`,
/// `reconcile_harness_for_catalog_read` at the reference commit).
pub type Catalog<'a> = Option<&'a [LaunchCatalogModel]>;

/// The launcher's two launch kinds, shown as the Agent and Command tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Agent,
    Command,
}

/// What the launcher was opened for, which decides what it was seeded from, what it holds fixed and what launching
/// does (create; create then delete the source; restart the source).
#[derive(Clone, Debug, PartialEq)]
pub enum Mode {
    New,
    /// Clone: a create prefilled from `source`, which it leaves alone. The source is kept only so that a form waiting
    /// for the user comes back to a Clone of the same session (R-G2CDR); nothing it sends names it.
    Clone {
        source: String,
    },
    /// Replace with: a create on the source's own host and in its own folder or checkout, then the source's delete. It
    /// changes only what runs there (agent or command, model, effort, permissions, wrapper, prompt, title); Clone is
    /// how a session moves to another folder, repository or host (R-8885F).
    ReplaceWith {
        source: String,
    },
    /// Restart with: the source relaunched with edited settings, resuming its own or a named conversation. Boxed
    /// because it carries two launches and the other modes almost nothing.
    RestartWith(Box<Restart>),
}

/// What Restart with keeps about its source.
#[derive(Clone, Debug, PartialEq)]
pub struct Restart {
    pub source: String,
    pub baseline: RestartBaseline,
    /// An agent launch whose session's offer is not `resume`, so this restart must name a conversation (R-0B625: "its
    /// conversation field is then required and explains why"). Only the offer determines this requirement for an agent
    /// launch (R-AVXBQ). With a stored resume command it means nothing resumable was captured. For a direct agent it can
    /// also mean the session keeps a capture its current run cannot continue (the supervisor's `direct_agent`
    /// R-A6JEC). Either way, naming the conversation is how the user restarts on it.
    pub conversation_required: bool,
    /// The source's whole stored launch when the launcher opened, which a restart is refused against if the session's
    /// launch changed meanwhile (the old app compared the whole launch, not only its editable part).
    pub opened: SessionLaunch,
}

/// The source's launch as Restart with opened it, which an edit is compared against: the main action stays inactive
/// until a setting differs from it (R-RXD4A).
#[derive(Clone, Debug, PartialEq)]
pub enum RestartBaseline {
    /// The agent's choices, with the permission the stored command was actually built with
    /// ([`LaunchHarness::stored_permission`]) rather than today's default for an omission.
    Agent(LaunchSelection),
    Command(CommandLaunch),
}

impl RestartBaseline {
    /// The baseline Restart with edits for `launch`, or `None` when Restart with is not offered for it. R-0B625 and
    /// R-GAJC1; old `RestartEdit::baseline` (`api.rs` at the reference commit).
    ///
    /// Offered: an agent launch that can resume a conversation at all ([`SessionLaunch::has_resume`]), which is one
    /// with a stored resume command or a directly integrated agent's, which resumes over its protocol and so never
    /// stores one (R-CWSC0), and a command launch that declared an agent type and opted into Resume. A retired
    /// selection or declaration rules out Restart with even if the launch has a resume command. Also excluded are an
    /// agent launch with neither (Cursor, OpenCode, an old Muse launch), any other command launch, and a launch from
    /// before launch kinds. Asking `has_resume` rather than looking at `resume` keeps the directly integrated case on
    /// proto's one answer (`AgentKind::stream_kind`), so no harness is named here.
    pub fn of(launch: &SessionLaunch) -> Option<RestartBaseline> {
        if launch.agent_type().is_some_and(LaunchHarness::is_retired) {
            return None;
        }
        match launch {
            SessionLaunch::Agent { selection, .. } if launch.has_resume() => {
                let mut selection = selection.clone();
                selection.permissions = selection.harness.stored_permission(selection.permissions);
                selection.workspace_trust = None;
                Some(RestartBaseline::Agent(selection))
            }
            SessionLaunch::Command(command)
                if command.agent.is_some() && command.resume.is_some() =>
            {
                Some(RestartBaseline::Command(command.clone()))
            }
            SessionLaunch::Agent { .. }
            | SessionLaunch::Command(_)
            | SessionLaunch::Legacy { .. } => None,
        }
    }
}

/// The fields a mode can hold fixed: their controls are hidden, and anything that would set one (a search result, a
/// recent setup, a template) is refused even when it names the current value (R-THAT6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    LaunchKind,
    AgentType,
    Host,
    Destination,
    Name,
    InitialPrompt,
}

/// Which kind of destination the launcher's Where row shows chosen: an existing folder on the host, or a managed
/// checkout the helm clones for the session (R-XAFRE: "one segmented destination control: folder ... or managed
/// checkout").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DestinationKind {
    Folder,
    Checkout,
}

/// A managed-checkout destination: what the repository field holds, and the repository the user chose.
///
/// Only a chosen repository can launch. Typed text is never one, even a valid `owner/repo` pair: R-9T3AG, "Empty,
/// invalid or unselected repository input cannot launch", and selecting a repository is what "explicitly requests a new
/// checkout" (R-R5P4D). So typing drops the choice, and choosing from the suggestions (or `gh:` in the composer search,
/// or a Clone of a checkout session) sets it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Checkout {
    /// The repository field's text while no repository is chosen.
    pub query: String,
    /// The chosen repository, canonical lowercase.
    pub repo: Option<GithubRepo>,
    /// Where a numbered default name stands: Clone's `<title>-clone`, or a launch template's base name, moves on to
    /// `-2` and up to `-50` each time the helm previews its candidate as taken ([`LaunchDraft::advance_checkout_name`]).
    /// It starts over for another repository or host, since what is taken there says nothing about here (R-YVWZJ:
    /// "Changing hosts or repositories restarts the suffix search"). A new base or a return to numbering after an
    /// exact name starts over too ([`LaunchDraft::edit_name`]).
    pub naming: CheckoutNameSequence,
}

impl Checkout {
    /// The repository field's text: the chosen repository's `owner/repo`, or the text typed since.
    pub fn field_text(&self) -> String {
        match &self.repo {
            Some(repo) => repo_identifier(repo),
            None => self.query.clone(),
        }
    }
}

/// A repository's `owner/repo` pair, as the field shows it and as the preview and the create send it.
pub fn repo_identifier(repo: &GithubRepo) -> String {
    format!("{}/{}", repo.owner, repo.name)
}

/// Name a managed checkout by repository in summaries and recent setups. The `gh:` prefix uses the launcher's
/// search spelling so the same text identifies the checkout in either surface.
pub(super) fn checkout_label(repo: &GithubRepo) -> String {
    format!("gh:{}", repo_identifier(repo))
}

/// The repository a Clone of `session` starts a new managed checkout of: the checkout the session is in now, else the
/// one its launch made (R-KEN4X: "preferring current association over launch provenance"). `None`
/// when the session is in no checkout, and `Some(None)` when it is but its repository cannot be carried.
///
/// Only a repository the shared parser reads back as itself is carried. The helm and the supervisor accept nothing else,
/// so anything else did not come from them; this also keeps a repository identity holding characters that would need
/// escaping (the old launcher's "Clear repository" case) out of the editable field entirely.
fn clone_repository(session: &SessionInfo) -> Option<Option<GithubRepo>> {
    let repo = session
        .working_copy
        .as_ref()
        .map(|copy| &copy.repo)
        .or(session.github_repo.as_ref())?;
    Some(
        parse_github_repo(&repo_identifier(repo))
            .ok()
            .filter(|parsed| parsed == repo),
    )
}

/// The Agent tab's choices, as the user made them. Text fields keep their raw text even while it does not parse, so a
/// half-typed flag list is never lost; parsing happens when the launch is checked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentChoices {
    /// The agent type; New starts with none.
    pub harness: Option<LaunchHarness>,
    /// A stable registration ID, independent of the label and of the host the launch will use.
    pub custom_agent: Option<String>,
    /// Text for the free-form effort control; built-in efforts still come from their closed vocabulary.
    pub custom_effort: String,
    /// The state of the saved ID in the launcher catalog. Plain Restart uses the stored resume command directly.
    pub(super) custom_registration: CustomRegistration,
    /// The accepted model id; `None` is the agent type's configured default.
    pub model: Option<String>,
    /// Which agent type a custom (non-catalog) model id was entered for, so a later agent switch clears it exactly as
    /// [`reconcile_harness_selection`] expects.
    pub model_owner: Option<LaunchHarness>,
    /// Built-in effort only. `None` is the default and is also the only value while using the custom catalog.
    pub effort: Option<LaunchEffort>,
    /// The permission as chosen. An agent switch replaces a permission the new agent does not offer with its default
    /// (the shared reconciliation), so switching back does not restore it, as in the old app.
    pub permissions: Option<LaunchPermission>,
    /// Whether `permissions` was chosen deliberately, rather than being the remembered value New starts with. Only a
    /// deliberate choice made before any agent can be "escalated" by choosing the first agent (R-5RZZ4: "a displayed
    /// default or a remembered permission alone does not"). A Clone of a command session sets it too, so that its empty
    /// Agent tab holds nothing passive; whether the user chose the permission is [`Self::permissions_chosen`].
    pub permissions_explicit: bool,
    /// Whether `permissions` is the user's own choice, so that Save as template starts with it checked (R-VB8K5):
    /// changed or cleared by hand, set by a launch template, or recorded by the agent launch that Clone, Restart with or
    /// a recent setup restored. A launch that recorded no permission its agent offers chose none, whatever default is
    /// filled in for it. Neither did a command launch. An agent switch keeps the mark for a level that stays selected,
    /// including a shared safe default, except when leaving an agent on its built-in YOLO default.
    ///
    /// The template notice uses this mark too. An automatic fallback can leave
    /// [`Self::permissions_explicit`] set even after the user's choice was lost.
    pub permissions_chosen: bool,
    /// The Custom flags editor's raw text.
    pub permission_flags: String,
    /// The wrapper prefix editor's raw text, loaded from the new agent's remembered prefix on a switch of agent type or
    /// of custom agent registration.
    pub wrapper: String,
    /// Whether `wrapper` is the user's own choice: typed or cleared by hand, set by a launch template, or restored with
    /// the launch of a Clone, a Restart with or a recent setup. A remembered prefix an agent switch loaded is not, so
    /// Save as template offers it unchecked (R-VB8K5: it is checked "only after an explicit choice", because "a passive
    /// remembered value must not become a template edit").
    pub wrapper_explicit: bool,
    /// A retired container choice carried by a session from before containerized sessions were retired. It is kept
    /// only so that launching from it is refused: such a session supports Delete only (R-6BR2C), and dropping the
    /// choice would quietly relaunch it as an ordinary session.
    pub container: Option<farhelm_proto::ContainerConfig>,
}

impl AgentChoices {
    /// Both saved templates and live requests use the same effort value.
    pub(crate) fn effort_value(&self) -> Option<LaunchEffortValue> {
        if self.harness.is_some_and(LaunchHarness::uses_custom_catalog) {
            (!self.custom_effort.is_empty()).then(|| self.custom_effort.clone().into())
        } else {
            self.effort.map(Into::into)
        }
    }

    /// Store the effective effort in the chosen agent's field. A custom word such as `high` can share a built-in
    /// spelling, but restoring it must leave only the custom text so editing it cannot uncover a second choice.
    pub(crate) fn set_effort(&mut self, effort: Option<&LaunchEffortValue>) {
        if self.harness.is_some_and(LaunchHarness::uses_custom_catalog) {
            self.effort = None;
            self.custom_effort = effort.map_or("", LaunchEffortValue::as_cli_arg).to_owned();
        } else {
            self.effort = effort.and_then(LaunchEffortValue::known);
            self.custom_effort.clear();
        }
    }
}

/// The Command tab's fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandChoices {
    pub command: String,
    /// The explicit answer. A custom declaration supplies its effective answer without replacing this one.
    pub yolo: Option<bool>,
    /// Resume was off when a template supplied No. The fold couldn't see the retained line,
    /// so that answer is good for the start command only.
    no_excludes_resume: bool,
    /// The optional declared agent type.
    pub agent: Option<LaunchHarness>,
    pub custom_agent: Option<String>,
    /// The saved declaration remains visible while its catalog entry is missing.
    pub(super) custom_registration: CustomRegistration,
    /// Whether the user opted into Resume; it counts only while an agent type is declared.
    pub resume_on: bool,
    /// The resume command's raw text, kept while Resume is off or hidden.
    pub resume: String,
}

impl CommandChoices {
    /// Use the same classification as a command assembled by the CLI's template fold.
    pub fn effective_yolo(&self) -> Option<bool> {
        farhelm_proto::launcher::effective_command_yolo(self.agent, self.yolo)
    }
}

/// What an agent-choice edit did besides changing the draft, for the view to show.
///
/// How the view uses it, as the old app did: the notice replaces whatever notice the agent controls showed (none
/// clears it, and so do [`LaunchDraft::choose_default_model`] and [`LaunchDraft::reset_choices`], which return no
/// `Edit`); when `switched_agent` is set, a banner already showing goes away (its Undo would restore a draft from
/// before an earlier switch) and `escalation`, if any, is the new one; an edit that did not switch agents leaves a
/// showing banner alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Edit {
    /// A deliberate choice the edit cleared or replaced, or why the edit was refused, said beside the agent controls
    /// ("Cleared effort because that model doesn't support it.").
    pub notice: Option<String>,
    /// The edit changed the agent type.
    pub switched_agent: bool,
    /// The pick raised permissions above what was visible. Even a first pick
    /// with no Undo banner must reach the screen before a launch (R-YPHS5).
    pub raised_permissions: bool,
    /// The edit made the shown permission more dangerous by switching agents: the red banner's content.
    pub escalation: Option<Escalation>,
}

/// Restart with's refusal of an edit that would change the agent type or the launch kind it holds (the old app's
/// words).
const AGENT_TYPE_HELD: &str = "Restart keeps the session's current agent.";

/// The cause of a permission change can't be inferred from the final agent alone. A reset can
/// replace even a permission that agent offers (R-2456G).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EscalationReason {
    Unsupported,
    TemplateSequence,
    TemplateReset,
}

/// Everything the red banner needs, including the draft before the entire action (R-2456G).
#[derive(Clone, Debug, PartialEq)]
pub struct Escalation {
    pub before: Option<LaunchPermission>,
    pub after: Option<LaunchPermission>,
    pub harness: LaunchHarness,
    pub reason: EscalationReason,
    pub undo: Box<LaunchDraft>,
}

impl Escalation {
    /// The banner names both modes and what changed them (R-2456G). The reason follows a hyphen
    /// rather than sitting in parentheses, since the agent's own name can end with one ("Antigravity (Farhelm)"). The
    /// maintainer chose a plain hyphen here over an em dash.
    pub fn message(&self) -> String {
        let before = permission_name(self.before);
        let after = permission_name(self.after);
        let agent = harness_label(self.harness);
        let reason = match self.reason {
            EscalationReason::Unsupported => format!("{agent} doesn't support {before}"),
            EscalationReason::TemplateSequence => {
                "an earlier template switched agents or changed permissions".to_owned()
            }
            EscalationReason::TemplateReset => {
                format!("a template reset permissions to {agent}'s default")
            }
        };
        format!("Permissions changed: {before} → {after} - {reason}.")
    }

    /// Even Unsupported can come from a whole batch. Undo restores settings that
    /// earlier templates changed before the switch, whichever reason the banner gives.
    pub fn undo_help(&self) -> &'static str {
        "Revert to your settings from before this change"
    }
}

/// Whether an input still owns the draft text (R-YQCPT). Undo back to the loaded value restores its literal
/// codes, but Redo still belongs to this input. Loading the same bytes again discards that history.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum TextOrigin {
    #[default]
    Loaded,
    Edited,
    Undone,
}

/// Kept on the draft so permission Undo restores the locks along with the text (R-VBMRS). These marks say
/// nothing about Save as template. A template can make an explicit choice while loading untouched text.
/// Draft setters assume a replacement, even on matching bytes. The input event handler then marks the one
/// field whose edit history it owns. An unrelated edit must leave the other marks alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct TextOrigins {
    pub folder: TextOrigin,
    pub name: TextOrigin,
    pub conversation: TextOrigin,
    pub wrapper: TextOrigin,
    pub prompt: TextOrigin,
    pub flags: TextOrigin,
    pub command: TextOrigin,
    pub resume: TextOrigin,
}

/// Everything the launcher holds. See the module docs.
///
/// The fields are public for the view to read; every change goes through the edit methods, which carry each edit's
/// side effects.
#[derive(Clone, Debug, PartialEq)]
pub struct LaunchDraft {
    pub(crate) origins: TextOrigins,
    pub mode: Mode,
    /// Replace with and Restart with can outlive their source's row. Keep its opening title for that case
    /// (R-H800G), separate from the editable replacement name and from the mode used to match waiting forms.
    pub source_title: Option<HostText>,
    /// Replace with and Restart with must still address the displayed agent if a filter hides the row.
    pub(crate) source_agent: Option<String>,
    pub tab: Tab,
    pub agent: AgentChoices,
    pub command: CommandChoices,
    /// The initial prompt's text; kept while the active tab or agent type cannot send it, and sent only where it can.
    pub prompt: String,
    /// The one-time conversation selector, passed literally; empty is a fresh start.
    pub conversation: String,
    /// The target host's registry id; `None` only while the helm has reported no host at all.
    pub host: Option<i64>,
    pub folder: Draft<String>,
    /// The managed checkout chosen instead of the folder, or `None` for a folder destination. See [`Checkout`].
    pub checkout: Option<Checkout>,
    /// Repository picks, name edits and moves between hosts or environments start a fresh preview. Keep the
    /// generation here because a template batch can drop the checkout and choose the same repository again before
    /// the next draw. Automatic suffix advances stay in the same generation so a hidden launch can follow them.
    pub preview_generation: u64,
    /// The repository of the managed checkout a Clone's source was in, if it was in one: the Clone starts on a new
    /// checkout of it, named after the source while that repository stays chosen ([`Self::checkout_title`]). `None` for
    /// every other draft.
    pub clone_source: Option<GithubRepo>,
    pub name: Draft<String>,
    /// Whether the host is a hand pick ([`Self::choose_host`], which a launch template's host goes through too), rather
    /// than New's prefill or the source session's host a Clone inherited. Save as template checks an ordinary host only
    /// after one (R-VB8K5). The folder's and the name's equivalents are their drafts' touched marks, and a new
    /// environment's is [`Self::environment_chosen`].
    pub host_chosen: bool,
    /// Whether the new environment in [`Self::target`] is the user's own choice: picked, or set by a recent setup or a
    /// launch template they took. An environment that opening Clone or New filled in ([`Self::seed_target`]) is not
    /// one until the user picks it, or its recipe or container host, even if that changes nothing on screen. Save as
    /// template checks the environment only after such a choice (R-VB8K5).
    ///
    /// Means nothing while no environment is chosen, and is not cleared then: only opening a draft seeds one, so every
    /// later way into an environment is a choice. It is apart from [`Self::host_chosen`] because a recent setup on an
    /// ordinary host leaves the environment without picking a host. With one mark for both, that would check a
    /// prefilled host nobody picked, or clearing it would forget a host the user picked before.
    pub environment_chosen: bool,
    /// How a launch template set the session name: a base name a managed checkout numbers when taken, or a fixed one
    /// that keeps its spelling (R-YT3JS). `None` for a name the user typed, or no name at all. Only
    /// template application sets it ([`Self::set_name`]), and [`Self::edit_name`] clears it, because
    /// typing a name makes it the user's exact name. It is the draft's own record of where the name came from, so
    /// Save as template and the managed-checkout name pill read it here rather than in a parallel record.
    pub name_kind: Option<TemplateNameKind>,
    /// Whether New's folder still waits for the chosen host's launch history to say which folder it starts in
    /// ([`FolderDefault`]). Kept in the draft, so a permission Undo, which puts back the whole draft, puts it back too.
    pub folder_default: FolderDefault,
    /// The installation the folder came from, when it came from one: the user took it from that installation's
    /// history (a recent setup, a saved folder), a launch template that also names the host set it, or it is New's
    /// default decided for that installation (its last folder, or the open session's there). `None` for a folder the
    /// user typed or chose otherwise, one from a template that names no host, and a source's own folder. R-EJQPF keeps
    /// each folder with a recorded installation bound to it, so a path that exists on two installations, possibly
    /// holding different work, never quietly launches on the other. Once the host row names another installation, a
    /// folder the user took, or a template set, is refused ([`Self::folder_installation_moved`]), and one that is still
    /// the untouched default is decided again ([`Self::redecide_moved_default`]): the user's edit mark tells the two
    /// apart. Save as template needs the binding even while the replacement default is pending, since it offers
    /// the folder still on screen.
    pub folder_install: Option<Install>,
    /// Where the launch runs when it is not an existing host: a new disposable environment made from a recipe at a
    /// place, which the helm creates for this launch alone (`CONTRACT/environments-sandbox-sessions.md` and
    /// `CONTRACT/environments-containers.md`). `None` is Existing host, the Host row's choice. Set only through the
    /// Runs on edits ([`Self::choose_runs_on`], [`Self::choose_recipe`], [`Self::choose_container_host`]), a recent
    /// setup's ([`Self::choose_placement`]) and the seed a source's environment gives Clone and New
    /// ([`Self::seed_target`]); [`Self::host`] is kept while it is set, so leaving the environment gives the Host row
    /// back as it was, and the host's folder is kept in [`Self::folder_aside`].
    pub target: Option<LaunchTarget>,
    /// The existing host's folder, with its edit mark, and the installation it is bound to ([`Self::folder_install`]),
    /// set aside while a new environment is chosen: held exactly while [`Self::target`] is set, since
    /// [`Self::folder`] is the environment's home then. Leaving the environment puts both back (R-QNDMB), so a folder
    /// the user typed is not lost to a look at New container. A draft that opened on an environment never had a host's
    /// folder; it holds an untouched `~` here, whose default is decided when it comes back ([`Self::seed_target`]).
    ///
    /// Part of the draft, so a permission Undo puts it back with the placement it belongs to.
    pub folder_aside: Option<(Draft<String>, Option<Install>)>,
}

/// The Runs on switch's segments (R-W2PMD: Existing host, New container and New sandbox): an existing
/// host, or a new environment of one provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunsOn {
    ExistingHost,
    New(farhelm_proto::ProviderKind),
}

impl RunsOn {
    /// The segment `target` stands for.
    pub fn of(target: Option<&LaunchTarget>) -> RunsOn {
        target.map_or(RunsOn::ExistingHost, |target| {
            RunsOn::New(target.provider())
        })
    }
}

/// A host's installation as the launcher saw it: its registry row, and the installation identity the registry records
/// for that row. A row retargeted onto another installation keeps its id and changes its identity. The recorded
/// identity alone tells installations apart, as R-8X97J compares them (by "the registry's recorded install identity");
/// a reconnect to the same installation changes neither.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Install {
    pub host: i64,
    pub identity: Option<String>,
}

impl Install {
    /// `host`'s installation as the registry records it now.
    pub fn of(host: &HostView) -> Install {
        Install {
            host: host.id,
            identity: host.identity.clone(),
        }
    }
}

/// Why a folder the user took, or a template set, on one installation cannot launch once its host row names another, the
/// old launcher's words.
pub const FOLDER_INSTALLATION_MOVED: &str = "This host now connects to a different machine or Farhelm setup than the one that folder came from. Choose the host or folder again before launching.";

/// Where New's folder default stands for the chosen host (R-FB2G4: ordinary New prefills the open session's directory
/// when that session is on the target host's installation, else the directory of the newest recent setup on that
/// installation that launched into a plain folder (a fresh managed checkout does not count), else `~`). The launcher
/// decides it once per opening and once per host change, from the first history answer available while the form shows
/// that host's folder (`super::view::history`): not a new environment's home or a managed checkout. A later re-read
/// never moves a folder the user is looking at.
///
/// New opens pending unless it seeded the open session's folder (`entry::new_draft`). Clone, Replace with and Restart
/// with start settled, since their folder is the source's, except that a Clone seeded on a new environment has no
/// folder for a host yet and is pending ([`LaunchDraft::seed_target`]). A Clone re-arms on a host the user chooses, as
/// New does; Replace with and Restart with never do (Restart with "never uses or updates the per-host folder default").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FolderDefault {
    /// Decided, or not this draft's to decide.
    #[default]
    Settled,
    /// Waiting for the chosen host's history; Launch waits too while the folder is the untouched default
    /// ([`LaunchDraft::folder_default_waiting`]).
    Pending,
    /// Settled on `~` because the history could not be read, so the host's last folder is unknown. A visible launcher
    /// launches into it as any `~`; a quick launch prepared out of sight shows New instead, to let the user check it.
    Unread,
}

// ---------------------------------------------------------------------------------------------------------------------
// Seeding
// ---------------------------------------------------------------------------------------------------------------------

impl LaunchDraft {
    /// Whether both drafts hold the same choices, whoever put the text there. Choosing a typed folder or name again
    /// marks its text as loaded, which is no edit to a waiting template or launch (R-4VP47, R-QHP63, R-P8CTX).
    pub(super) fn same_choices(&self, other: &Self) -> bool {
        let mut other = other.clone();
        other.origins = self.origins.clone();
        *self == other
    }

    /// The selected tab's saved registration. A bare Custom command has no ID and needs no catalog entry.
    pub(super) fn selected_custom_registration(&self) -> Option<&CustomRegistration> {
        match self.tab {
            Tab::Agent => self
                .agent
                .custom_agent
                .as_ref()
                .map(|_| &self.agent.custom_registration),
            Tab::Command => self
                .command
                .custom_agent
                .as_ref()
                .map(|_| &self.command.custom_registration),
        }
    }

    /// New: no agent type, the Agent tab, and the remembered permission as a passive default (R-RMC2Y: "The permission
    /// mode of the last successful agent launch is remembered"). The caller supplies New's host and folder (R-8X97J and
    /// R-FB2G4).
    pub fn new(
        host: Option<i64>,
        folder: String,
        remembered: Option<LaunchPermission>,
    ) -> LaunchDraft {
        LaunchDraft {
            origins: TextOrigins::default(),
            mode: Mode::New,
            source_title: None,
            source_agent: None,
            tab: Tab::Agent,
            agent: AgentChoices {
                permissions: remembered,
                ..AgentChoices::default()
            },
            command: CommandChoices::default(),
            prompt: String::new(),
            conversation: String::new(),
            host,
            folder: Draft::load(folder),
            checkout: None,
            preview_generation: 0,
            clone_source: None,
            name: Draft::load(String::new()),
            host_chosen: false,
            environment_chosen: false,
            name_kind: None,
            // Settled: the caller's folder is the one it means. New's own opening, which seeds `~` until the host's
            // history says otherwise, marks it pending (`entry::new_draft`).
            folder_default: FolderDefault::Settled,
            folder_install: None,
            target: None,
            folder_aside: None,
        }
    }

    /// Clone of `session` on `host` (the caller resolves which host row still names the session's install): its
    /// folder, title and stored launch, with the initial prompt cleared and the conversation selector empty, so the
    /// clone starts fresh (R-EFS5P).
    ///
    /// A session in a managed checkout is cloned onto a new managed checkout of its repository, named `<title>-clone`
    /// (R-KEN4X: "Clone of a managed-checkout session starts on a new checkout of that repository, preferring current
    /// association over launch provenance"). The source's folder and title are seeded as for any Clone, so choosing
    /// Folder brings them back. Seeded, not chosen: nothing is touched.
    pub fn clone_of(session: &SessionInfo, host: Option<i64>) -> LaunchDraft {
        let mut draft = LaunchDraft::seeded(
            Mode::Clone {
                source: session.id.clone(),
            },
            session,
            host,
        );
        draft.seed_launch(&session.launch);
        match clone_repository(session) {
            Some(Some(repo)) => {
                draft.preview_generation += 1;
                draft.checkout = Some(Checkout {
                    query: repo_identifier(&repo),
                    repo: Some(repo.clone()),
                    naming: CheckoutNameSequence::default(),
                });
                draft.clone_source = Some(repo);
            }
            // A checkout whose repository cannot be carried: still a managed checkout, with nothing chosen, so one press
            // of Launch cannot start the clone inside the source's own checkout folder.
            Some(None) => draft.checkout = Some(Checkout::default()),
            None => {}
        }
        draft
    }

    /// Replace with `source`: as Clone, but on the source's own host and folder, which the mode holds (R-8885F). It
    /// never starts a managed checkout: a source in one keeps working in that checkout's folder.
    pub fn replace_with(source: &str, session: &SessionInfo, host: Option<i64>) -> LaunchDraft {
        let mut draft = LaunchDraft::seeded(
            Mode::ReplaceWith {
                source: source.to_owned(),
            },
            session,
            host,
        );
        draft.seed_launch(&session.launch);
        draft
    }

    /// Restart with `source`, or `None` when its launch offers no Restart with ([`RestartBaseline::of`]). The agent
    /// tab shows the baseline's choices with the permission the stored command was built with; the command tab shows
    /// the stored command and resume command. An agent launch needs a named conversation unless the session's offer is
    /// `resume` ([`Restart::conversation_required`]). Without capture, an integration that won't accept
    /// a named conversation has no way to complete the form.
    pub fn restart_with(
        source: &str,
        session: &SessionInfo,
        host: Option<i64>,
    ) -> Option<LaunchDraft> {
        let baseline = RestartBaseline::of(&session.launch)?;
        let conversation_required = matches!(baseline, RestartBaseline::Agent(_))
            && session.restart_offer != farhelm_proto::RestartOffer::Resume;
        if conversation_required
            && matches!(&baseline, RestartBaseline::Agent(selection) if !selection.harness.offers_named_conversation())
        {
            return None;
        }
        let mut draft = LaunchDraft::seeded(
            Mode::RestartWith(Box::new(Restart {
                source: source.to_owned(),
                baseline: baseline.clone(),
                conversation_required,
                opened: session.launch.clone(),
            })),
            session,
            host,
        );
        match &baseline {
            RestartBaseline::Agent(selection) => draft.restore_baseline(selection, &session.launch),
            RestartBaseline::Command(command) => draft.seed_command(command),
        }
        Some(draft)
    }

    /// The parts every source seeding shares: the source's folder and title, untouched, and its command line on the
    /// Command tab, so an agent session's Clone can be turned into a command launch of the same command (the old app
    /// seeded `invocation` there too). A command launch's own fields replace it.
    fn seeded(mode: Mode, session: &SessionInfo, host: Option<i64>) -> LaunchDraft {
        LaunchDraft {
            origins: TextOrigins::default(),
            source_agent: session.agent_instance.clone(),
            source_title: (matches!(mode, Mode::ReplaceWith { .. } | Mode::RestartWith(_))
                && !session.title.is_empty())
            .then(|| HostText::from_host(session.title.as_str())),
            mode,
            tab: Tab::Agent,
            agent: AgentChoices::default(),
            command: CommandChoices {
                command: session.invocation.clone(),
                ..CommandChoices::default()
            },
            prompt: String::new(),
            conversation: String::new(),
            host,
            folder: Draft::load(session.cwd.clone()),
            checkout: None,
            preview_generation: 0,
            clone_source: None,
            name: Draft::load(session.title.clone()),
            host_chosen: false,
            environment_chosen: false,
            name_kind: None,
            folder_default: FolderDefault::Settled,
            folder_install: None,
            target: None,
            folder_aside: None,
        }
    }

    /// Seed the tabs from a stored launch: an agent launch's choices on the Agent tab, or a command launch's fields
    /// on the Command tab. A launch from before launch kinds has no structured choices; its stored command is the
    /// only thing that carries over, with the YOLO question left for the user to answer.
    fn seed_launch(&mut self, launch: &SessionLaunch) {
        match launch {
            SessionLaunch::Agent { selection, .. } => self.restore_selection(selection),
            SessionLaunch::Command(command) => self.seed_command(command),
            SessionLaunch::Legacy { invocation, .. } => {
                self.command.command = invocation.clone();
                self.tab = Tab::Command;
                self.agent.permissions_explicit = true;
            }
        }
    }

    /// An agent launch's stored choices, verbatim, as deliberate ones (a restored launch is the user's explicit
    /// selection, so its permission is never treated as a passive default). A permission the launch did not record is
    /// filled in and counts as no choice of the user's ([`AgentChoices::permissions_chosen`]). A recent setup can change
    /// the harness, so an entered conversation selector belongs only to the harness it was entered for.
    fn restore_selection(&mut self, selection: &LaunchSelection) {
        if self.agent.harness != Some(selection.harness)
            || self.agent.custom_agent != selection.custom_agent
        {
            self.edit_conversation(String::new());
        }
        self.tab = Tab::Agent;
        self.origins.wrapper = TextOrigin::Loaded;
        self.origins.flags = TextOrigin::Loaded;
        self.agent = AgentChoices {
            harness: Some(selection.harness),
            custom_agent: selection.custom_agent.clone(),
            custom_effort: String::new(),
            custom_registration: CustomRegistration::Loading,
            model: selection.model.clone(),
            model_owner: selection.model.as_ref().map(|_| selection.harness),
            effort: None,
            permissions: selection.harness.request_permission(selection.permissions),
            permissions_explicit: true,
            permissions_chosen: records_permission(selection),
            // Flags are literal words, so their editor text quotes them back; a wrapper's words keep the quotes and
            // escapes they were typed with, so they are only joined (R-QTED7, R-EK891).
            permission_flags: selection
                .permission_flags
                .as_deref()
                .map(farhelm_proto::join_permission_flags)
                .unwrap_or_default(),
            wrapper: joined(selection.wrapper_prefix.as_deref()),
            wrapper_explicit: true,
            container: selection.container.clone(),
        };
        self.agent.set_effort(selection.effort.as_ref());
    }

    /// Put back the agent launch Restart with opened on: its choices, with the permission the stored command was built
    /// with (`baseline`). Whether that permission was chosen is read from `opened`, the launch as stored, since the
    /// baseline has already filled in a missing one ([`RestartBaseline::Agent`]).
    fn restore_baseline(&mut self, baseline: &LaunchSelection, opened: &SessionLaunch) {
        self.restore_selection(baseline);
        self.agent.permissions = baseline.permissions;
        self.agent.permissions_chosen = matches!(
            opened,
            SessionLaunch::Agent { selection, .. } if records_permission(selection)
        );
    }

    /// Take a recent setup's choices (R-Q6GC6: "A recent row fills every saved choice"): the Agent tab,
    /// its agent type, model, effort, permission (as the helm would read it), Custom flags and wrapper prefix, all as
    /// deliberate choices, as a Clone's restored launch is. Its destination is the caller's to set through
    /// [`Self::edit_folder`] or [`Self::choose_repository`], which keep what the mode holds.
    ///
    /// A model the catalog offers for that agent is the catalog's; any other is a custom model owned by the agent, as a
    /// typed custom model is, so a later agent switch clears it (with no catalog yet, every model counts as custom, as
    /// in the old launcher). Refused, changing nothing, where the mode holds the agent type (Restart with), whose
    /// launcher offers no recent setups anyway.
    pub fn restore_recent(&mut self, selection: &LaunchSelection, catalog: Catalog<'_>) {
        if self.holds(Field::AgentType) {
            return;
        }
        self.restore_selection(selection);
        let in_catalog = selection.model.as_deref().is_some_and(|model| {
            let id = selection.harness.catalog_model_id(model);
            catalog
                .unwrap_or_default()
                .iter()
                .any(|entry| entry.offered_by(selection.harness) && entry.id == id)
        });
        self.agent.model_owner = selection
            .model
            .as_ref()
            .filter(|_| !in_catalog)
            .map(|_| selection.harness);
    }

    /// Seed a stored command launch. A saved Custom command records its classification, so it carries no independent
    /// answer for a later agent choice. The declaration still supplies YOLO while selected.
    fn seed_command(&mut self, command: &CommandLaunch) {
        self.tab = Tab::Command;
        self.agent.permissions_explicit = true;
        self.command = CommandChoices {
            command: command.command.clone(),
            yolo: (!command
                .agent
                .is_some_and(LaunchHarness::uses_custom_catalog))
            .then_some(command.yolo),
            no_excludes_resume: false,
            agent: command.agent,
            custom_agent: command.custom_agent.clone(),
            custom_registration: CustomRegistration::Loading,
            resume_on: command.resume.is_some(),
            resume: command.resume.clone().unwrap_or_default(),
        };
    }

    /// Whether this mode holds `field` fixed. A presence check, not an equality one: Restart with refuses an attempt
    /// to set a held field even when it names the current value (R-THAT6).
    pub fn holds(&self, field: Field) -> bool {
        match &self.mode {
            Mode::New | Mode::Clone { .. } => false,
            Mode::ReplaceWith { .. } => matches!(field, Field::Host | Field::Destination),
            Mode::RestartWith(_) => true,
        }
    }
}

/// Whether `selection` recorded a permission its agent offers. A launch without one runs on a default that launch
/// restoring fills in, which nobody chose ([`AgentChoices::permissions_chosen`]).
fn records_permission(selection: &LaunchSelection) -> bool {
    selection
        .permissions
        .is_some_and(|permission| selection.harness.offers_permission(permission))
}

// ---------------------------------------------------------------------------------------------------------------------
// Agent tab edits
// ---------------------------------------------------------------------------------------------------------------------

impl LaunchDraft {
    /// Switch to the Agent or Command tab, keeping both tabs' drafts. Restart with holds the launch kind, so there it
    /// changes nothing (its tabs are hidden; this guards a search result or template that would set the tab).
    pub fn choose_tab(&mut self, tab: Tab) {
        if !self.holds(Field::LaunchKind) {
            self.tab = tab;
        }
    }

    /// Choose `harness` as the agent type: the choices made for another type are reconciled (incompatible ones
    /// cleared, with a notice for any the user had chosen deliberately), the new type's remembered wrapper prefix
    /// loads, the old conversation selector and Custom flags are cleared, and the tab becomes Agent.
    /// `remembered_wrapper` is the prefix the helm remembers for `harness` (`Preferences::remembered_wrapper`), as
    /// shell words; for the custom catalog it is none, since a custom agent's prefix belongs to its registration and
    /// [`Self::choose_custom_agent`] loads it. In Restart with, which holds the agent type and the launch kind,
    /// anything but the same agent on the Agent tab is refused.
    pub fn choose_harness(
        &mut self,
        harness: LaunchHarness,
        catalog: Catalog<'_>,
        remembered_wrapper: Option<&[String]>,
    ) -> Edit {
        let selection = self.choices_for(harness);
        let owner = self.agent.model_owner;
        self.switch_agent(selection, owner, harness, catalog, remembered_wrapper)
    }

    /// The custom catalog groups many registrations under the same harness. Switching within that group
    /// clears values typed for the old integration, including its one-time conversation ID, and loads the new
    /// registration's remembered wrapper prefix in place of whatever the old one had, chosen by hand or not, exactly as
    /// a switch between agent types does. `remembered_wrapper` is the prefix the helm remembers for `agent`'s
    /// registration (`Preferences::remembered_wrapper`), never one shared by every custom agent.
    pub fn choose_custom_agent(
        &mut self,
        agent: &farhelm_proto::custom_agents::CustomAgent,
        catalog: Catalog<'_>,
        remembered_wrapper: Option<&[String]>,
    ) -> Edit {
        if self.holds(Field::AgentType) {
            return Edit {
                notice: Some(AGENT_TYPE_HELD.to_owned()),
                ..Edit::default()
            };
        }
        // The registration branch below loads this agent's prefix: a switch from another agent type always reaches
        // it, because that switch clears the chosen registration.
        let mut edit = self.choose_harness(LaunchHarness::Custom, catalog, None);
        if self.agent.custom_agent.as_deref() != Some(agent.id.as_str()) {
            self.agent.custom_agent = Some(agent.id.clone());
            self.agent.model = None;
            self.agent.model_owner = None;
            self.agent.custom_effort.clear();
            self.edit_conversation(String::new());
            self.load_remembered_wrapper(remembered_wrapper);
            edit.switched_agent = true;
        }
        self.agent.custom_registration = CustomRegistration::of(agent);
        edit
    }

    /// Choose the catalog model `id` and show the Agent tab unless the launch kind is held.
    /// Within the current agent type this also clears an effort the
    /// model does not offer; a model of another type (picked from the full model list) switches the agent type on
    /// purpose, with everything [`Self::choose_harness`] does (R-98DHP: "choosing another harness's model from the full
    /// model list switches the harness on purpose").
    ///
    /// `owner` is the agent type the pick is for, which for a borrowed catalog is the borrower, not the row's owner:
    /// the list builds its rows that way ([`super::model::ModelOption::for_chosen`]), so a Gemini model picked while
    /// Antigravity (Farhelm) is chosen arrives here as Antigravity (Farhelm)'s and switches nothing.
    pub fn choose_catalog_model(
        &mut self,
        owner: LaunchHarness,
        id: &str,
        catalog: Catalog<'_>,
        remembered_wrapper: Option<&[String]>,
    ) -> Edit {
        if self.agent.harness != Some(owner) {
            // The picked model goes into the reconciliation, so it is the one kept and nothing reports the old one
            // as cleared (the old app's `choose_catalog_model`).
            let mut selection = self.choices_for(owner);
            selection.model = Some(id.to_owned());
            // A catalog model has no custom owner. Passed in rather than written to the draft, so a refused switch, and
            // the Undo snapshot taken before it, keep the draft exactly as it was.
            return self.switch_agent(selection, None, owner, catalog, remembered_wrapper);
        }
        let raised_permissions = self.reveal_model_owner();
        self.agent.model = Some(id.to_owned());
        self.agent.model_owner = None;
        Edit {
            raised_permissions,
            notice: self
                .clear_incompatible_effort(owner, catalog)
                .then(|| EFFORT_CLEARED.to_owned()),
            ..Edit::default()
        }
    }

    /// Compare against the visible mode, even if Command hides a different
    /// Agent draft. A shell has no segments and before the first pick only
    /// YOLO can raise the baseline above Guarded (R-YPHS5).
    fn displayed_danger(&self) -> u8 {
        use LaunchPermission::{Guarded, Yolo};
        if self.tab == Tab::Command {
            return danger(Some(if self.command.effective_yolo() == Some(true) {
                Yolo
            } else {
                Guarded
            }));
        }
        danger(match self.agent.harness {
            None if self.agent.permissions != Some(Yolo) => Some(Guarded),
            None => Some(Yolo),
            Some(harness) if harness.is_shell() => Some(Guarded),
            Some(harness) => self.agent.permissions.or(harness.omitted_permission()),
        })
    }

    /// Search can pick a model for an agent hidden behind Command. Capture
    /// the old risk before exposing that same agent's permissions again.
    fn reveal_model_owner(&mut self) -> bool {
        let before = self.displayed_danger();
        self.choose_tab(Tab::Agent);
        self.displayed_danger() > before
    }

    /// Move the agent choices in `selection` to `harness`, with every effect of a hand switch: reconciliation and its
    /// notice, the new type's remembered wrapper prefix, Custom flags dropped, the Agent tab, and the escalation check.
    /// `model_owner` is which agent `selection`'s model was typed for, if it is a custom id.
    fn switch_agent(
        &mut self,
        selection: LaunchSelection,
        model_owner: Option<LaunchHarness>,
        harness: LaunchHarness,
        catalog: Catalog<'_>,
        remembered_wrapper: Option<&[String]>,
    ) -> Edit {
        if self.holds(Field::AgentType)
            && (self.agent.harness != Some(harness) || self.tab != Tab::Agent)
        {
            return Edit {
                notice: Some(AGENT_TYPE_HELD.to_owned()),
                ..Edit::default()
            };
        }
        let before = self.clone();
        let notice = self.reconcile(selection, model_owner, harness, catalog);
        let switched_agent = before.agent.harness != Some(harness);
        if switched_agent {
            self.edit_conversation(String::new());
            self.load_remembered_wrapper(remembered_wrapper);
            self.origins.flags = TextOrigin::Loaded;
            self.agent.permission_flags = String::new();
            self.agent.custom_agent = None;
            self.agent.custom_registration = CustomRegistration::Loading;
        }
        self.tab = Tab::Agent;
        Edit {
            notice,
            switched_agent,
            raised_permissions: (switched_agent || before.tab != Tab::Agent)
                && !harness.is_shell()
                && danger(harness.request_permission(self.agent.permissions))
                    > before.displayed_danger(),
            escalation: switched_agent
                .then(|| self.escalation_since(&before))
                .flatten(),
        }
    }

    /// Put the newly chosen agent's remembered wrapper prefix in the wrapper field, replacing the previous agent's,
    /// and mark it as not chosen by hand: a prefix typed for one agent says nothing about another.
    pub fn load_remembered_wrapper(&mut self, remembered_wrapper: Option<&[String]>) {
        self.origins.wrapper = TextOrigin::Loaded;
        self.agent.wrapper = joined(remembered_wrapper);
        self.agent.wrapper_explicit = false;
    }

    /// A custom model id typed into the model field for the chosen agent type, which never changes the type (R-58YZZ:
    /// "Typing a model never changes a selected harness"). The caller has already resolved Enter to a custom id; with
    /// no agent type chosen there is nothing to own it, so nothing changes.
    pub fn choose_custom_model(&mut self, id: &str, catalog: Catalog<'_>) -> Edit {
        let Some(harness) = self.agent.harness else {
            return Edit::default();
        };
        self.agent.model = Some(id.to_owned());
        self.agent.model_owner = Some(harness);
        Edit {
            notice: self
                .clear_incompatible_effort(harness, catalog)
                .then(|| CUSTOM_EFFORT_CLEARED.to_owned()),
            ..Edit::default()
        }
    }

    /// Show the Agent tab (unless held) with a past launch's model spelling and agent.
    /// Recognized older models use the same catalog edit as current models.
    /// An unrecognized spelling stays a custom ID owned by the agent it ran with.
    pub fn choose_history_model(
        &mut self,
        owner: LaunchHarness,
        id: &str,
        catalog: Catalog<'_>,
        remembered_wrapper: Option<&[String]>,
    ) -> Edit {
        let catalog_id = owner.catalog_model_id(id);
        if catalog
            .unwrap_or_default()
            .iter()
            .any(|model| model.offered_by(owner) && model.id == catalog_id)
        {
            return self.choose_catalog_model(owner, id, catalog, remembered_wrapper);
        }
        if self.agent.harness != Some(owner) {
            let mut selection = self.choices_for(owner);
            selection.model = Some(id.to_owned());
            return self.switch_agent(selection, Some(owner), owner, catalog, remembered_wrapper);
        }
        let raised_permissions = self.reveal_model_owner();
        Edit {
            raised_permissions,
            ..self.choose_custom_model(id, catalog)
        }
    }

    /// The agent type's configured default model; the effort stays.
    pub fn choose_default_model(&mut self) {
        self.agent.model = None;
        self.agent.model_owner = None;
    }

    /// Choosing Default clears the active effort, including text entered for a registered agent.
    pub fn choose_effort(&mut self, effort: Option<LaunchEffort>) {
        self.agent
            .set_effort(effort.map(LaunchEffortValue::from).as_ref());
    }

    /// A permission chosen directly. It never raises the escalation banner (R-5RZZ4: "choosing a permission directly
    /// never does"), and leaving Custom drops its flags, which belong to that choice alone.
    pub fn choose_permissions(&mut self, permissions: Option<LaunchPermission>) {
        if permissions != Some(LaunchPermission::Custom) {
            self.origins.flags = TextOrigin::Loaded;
            self.agent.permission_flags.clear();
        }
        self.agent.permissions = permissions;
        self.agent.permissions_explicit = true;
        self.agent.permissions_chosen = true;
    }

    /// The Custom flags editor's text, kept as typed even while it does not parse.
    pub fn edit_permission_flags(&mut self, text: String) {
        self.origins.flags = TextOrigin::Loaded;
        self.agent.permission_flags = text;
        self.agent.permissions_explicit = true;
        self.agent.permissions_chosen = true;
    }

    /// The wrapper prefix's text, typed or cleared by hand (or set by a launch template): the user's own choice from
    /// then on ([`AgentChoices::wrapper_explicit`]).
    pub fn edit_wrapper(&mut self, text: String) {
        self.origins.wrapper = TextOrigin::Loaded;
        self.agent.wrapper = text;
        self.agent.wrapper_explicit = true;
    }

    /// An agent switch replaces the old selector even if the user had already erased it by hand.
    pub fn edit_conversation(&mut self, text: String) {
        self.origins.conversation = TextOrigin::Loaded;
        self.conversation = text;
    }

    /// Replacing the prompt, even with identical bytes, ends the previous hand edit (R-C4JRZ).
    pub fn edit_prompt(&mut self, text: String) {
        self.origins.prompt = TextOrigin::Loaded;
        self.prompt = text;
    }

    /// Reset choices: New's agent choices again, with permissions back to the remembered value; in Restart with, the
    /// source's own launch. The command tab, the one-time inputs and the destination stay (old `reset_choices` at the
    /// reference commit; R-QGM1Z: "Reset choices returns permissions and the wrapper prefix to their remembered
    /// values").
    pub fn reset_choices(&mut self, remembered: Option<LaunchPermission>) {
        if let Mode::RestartWith(restart) = &self.mode
            && let RestartBaseline::Agent(selection) = &restart.baseline
        {
            let (selection, opened) = (selection.clone(), restart.opened.clone());
            self.restore_baseline(&selection, &opened);
            self.edit_conversation(String::new());
            return;
        }
        self.origins.wrapper = TextOrigin::Loaded;
        self.origins.flags = TextOrigin::Loaded;
        self.agent = AgentChoices {
            permissions: remembered,
            ..AgentChoices::default()
        };
    }

    /// The agent tab's choices as a selection on `harness`, which [`reconcile_harness_selection`] takes. The flags
    /// are parsed leniently (text that does not parse is no choice to carry across); the wrapper is left out, because a
    /// switch replaces it with the new type's remembered prefix rather than reconciling it.
    fn choices_for(&self, harness: LaunchHarness) -> LaunchSelection {
        let agent = &self.agent;
        LaunchSelection {
            custom_agent: None,
            harness: agent.harness.unwrap_or(harness),
            model: agent.model.clone(),
            effort: agent.effort_value(),
            permissions: agent.permissions,
            permission_flags: farhelm_proto::split_permission_flags(&agent.permission_flags).ok(),
            guarded_reviewer: None,
            workspace_trust: None,
            wrapper_prefix: None,
            container: None,
        }
    }

    /// Agents can share a model catalog. Ask the same reconciliation as a real
    /// switch whether the ID would survive, even when its owner would change.
    pub(super) fn switch_drops_model(&self, target: LaunchHarness, catalog: Catalog<'_>) -> bool {
        let (after, _) = reconciled_selection(
            &self.choices_for(target),
            self.agent.model_owner,
            target,
            catalog,
        );
        after.model != self.agent.model
    }

    /// Move the agent choices to `harness` through the shared reconciliation, and say which deliberate choice it
    /// cleared. A passive remembered permission is never reported as cleared.
    fn reconcile(
        &mut self,
        selection: LaunchSelection,
        model_owner: Option<LaunchHarness>,
        harness: LaunchHarness,
        catalog: Catalog<'_>,
    ) -> Option<String> {
        let (after, owner) = reconciled_selection(&selection, model_owner, harness, catalog);
        let mut deliberate = selection;
        if !self.agent.permissions_explicit {
            deliberate.permissions = None;
        }
        let notice = reconciliation_notice(&deliberate, &after);
        // Reconciliation drops the old default (R-8RFZD), but the user may have chosen that very level and still
        // see it selected. A template reset leaves no stored level. Use the displayed default then, and otherwise
        // the held level verbatim (even Guarded picked through search on a retired agent, R-6HS4Y).
        let previous = self.agent.harness;
        if previous != Some(harness) {
            let held = self.agent.permissions;
            let shown = held.or(previous.and_then(LaunchHarness::omitted_permission));
            self.agent.permissions_chosen &= after.permissions == shown
                && previous.is_none_or(|agent| {
                    shown.is_some()
                        && (shown != agent.omitted_permission()
                            || danger(shown) < danger(Some(LaunchPermission::Yolo)))
                });
        }
        self.agent.harness = Some(after.harness);
        self.agent.model = after.model;
        self.agent.model_owner = owner;
        self.agent.set_effort(after.effort.as_ref());
        self.agent.permissions = after.permissions;
        notice
    }

    /// Clear an effort the current model of `harness` does not offer, against a catalog that was read. Returns whether
    /// it cleared one.
    fn clear_incompatible_effort(&mut self, harness: LaunchHarness, catalog: Catalog<'_>) -> bool {
        let (Some(effort), Some(catalog)) = (self.agent.effort, catalog) else {
            return false;
        };
        if compatible_efforts(harness, self.agent.model.as_deref(), catalog).contains(&effort) {
            return false;
        }
        self.agent.effort = None;
        true
    }

    /// Compare the Agent choices for a hand switch or an ordinary template switch or reset
    /// (R-5RZZ4). Direct sequences supply their own comparison points to [`Self::escalation_from`].
    /// Search and templates can both switch agents from Command. Compare the permission
    /// the Agent tab kept, preserving the original tab for Undo. An agent Farhelm no longer offers
    /// counts with what its form shows: the permission the draft holds, or its own default while the draft holds none.
    /// Search can choose Guarded over an old Cursor, which never ran it, and reading that as Cursor's own YOLO would let
    /// the next agent start with YOLO unannounced. Only the batch knows if a template named
    /// the final mode or reset it, so it filters direct choices and supplies its own reason.
    pub fn escalation_since(&self, before: &LaunchDraft) -> Option<Escalation> {
        let from = match before.agent.harness {
            Some(previous) if previous.is_shell() => return None,
            Some(previous) if previous.is_retired() => {
                before.agent.permissions.or(previous.omitted_permission())
            }
            Some(previous) => previous.request_permission(before.agent.permissions),
            None if before.agent.permissions_explicit => before.agent.permissions,
            None => None,
        };
        self.escalation_from(from, before)
    }

    /// Name the most recent safer mode (R-5RZZ4). Pass candidates newest first. For a direct
    /// sequence the mode that explains the warning can come from any earlier template, whereas
    /// Undo always goes back to the draft before the whole sequence.
    pub(crate) fn escalation_from(
        &self,
        modes: impl IntoIterator<Item = LaunchPermission>,
        undo: &LaunchDraft,
    ) -> Option<Escalation> {
        let harness = self.agent.harness?;
        if self.tab != Tab::Agent || harness.is_shell() {
            return None;
        }
        let to = harness.request_permission(self.agent.permissions);
        let from = modes
            .into_iter()
            .find(|mode| danger(to) > danger(Some(*mode)))?;
        Some(Escalation {
            before: Some(from),
            after: to,
            harness,
            reason: EscalationReason::Unsupported,
            undo: Box::new(undo.clone()),
        })
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Command tab and destination edits
// ---------------------------------------------------------------------------------------------------------------------

impl LaunchDraft {
    pub fn edit_command(&mut self, text: String) {
        self.origins.command = TextOrigin::Loaded;
        self.command.command = text;
    }

    /// A hand answer covers both commands. Template replay uses the fold's answer instead, since a template
    /// can add a command without answering for it or leave a command it knows nothing about.
    pub fn choose_command_yolo(&mut self, yolo: bool) {
        self.command.yolo = Some(yolo);
        self.command.no_excludes_resume = false;
    }

    /// Keep the fold's answer for the lines it saw. Only a hidden line needs extra bookkeeping.
    /// A No that already covered both still covers the retained line, even across repeated picks.
    /// A template that replaces or clears Resume leaves no hidden line to account for.
    pub(crate) fn apply_command_yolo(&mut self, answer: Option<bool>, replaces_resume: bool) {
        let command = &mut self.command;
        command.no_excludes_resume = !replaces_resume
            && !command.resume_on
            && !command.resume.trim().is_empty()
            && answer == Some(false)
            && (command.yolo != Some(false) || command.no_excludes_resume);
        command.yolo = answer;
    }

    /// The declared agent type; clearing it hides Resume but keeps the resume command's text.
    pub fn choose_command_agent(&mut self, agent: Option<LaunchHarness>) {
        self.command.agent = agent;
        self.command.custom_agent = None;
        self.command.custom_registration = CustomRegistration::Loading;
    }

    /// Reopen the question before the retained command becomes part of the launch again.
    /// Custom's implicit Yes can mask the explicit answer until the user switches agents.
    pub fn choose_command_resume(&mut self, on: bool) {
        if on && self.command.no_excludes_resume {
            self.command.yolo = None;
            self.command.no_excludes_resume = false;
        }
        self.command.resume_on = on;
    }

    pub fn edit_command_resume(&mut self, text: String) {
        self.origins.resume = TextOrigin::Loaded;
        self.command.resume = text;
    }

    /// A host pick in the launcher or a template confirms the installation the registry names now (R-EJQPF).
    /// While a checkout or new environment hides the folder, a retarget leaves its default settled. The
    /// pick itself must then release the old binding and leave Launch waiting for the new default.
    pub fn choose_registered_host(
        &mut self,
        host: i64,
        default_folder: String,
        hosts: &[HostView],
    ) {
        self.choose_host(host, default_folder);
        // Only a settled, untouched default on the same host can still have a binding. Check after choose_host
        // has brought back the folder from a new environment, even if a checkout still hides it.
        if self.folder_moved(hosts) {
            self.folder_install = None;
            self.folder_default = FolderDefault::Pending;
        }
    }

    /// Apply the pick without checking the registry. Use [`Self::choose_registered_host`] outside fixtures.
    /// `default_folder` is the folder New would seed for it, which replaces the folder
    /// only while the user has not typed or picked one in this draft (R-QNDMB: "Changing the host re-seeds a folder the
    /// user has not typed or picked in that draft"). Choosing the host already chosen re-seeds nothing, so it cannot
    /// re-seed a Clone's folder. It marks [`Self::host_chosen`] and releases a picked folder or a pending default
    /// from its old installation, so Save as template can include it with this host (R-EJQPF).
    ///
    /// A host is Existing host's choice, so picking one, from the Host menu, the search or a template, leaves a new
    /// environment first, which brings back the folder held before it ([`Self::folder_aside`]). The rules above then
    /// apply to that folder: the host the draft held keeps it, and another host re-seeds it only while untouched.
    pub fn choose_host(&mut self, host: i64, default_folder: String) {
        // Replace with and Restart with never hold a target, so what the mode holds needs no check here.
        if self.target.is_some() {
            self.place_on(None);
        }
        // Keep a settled default's binding on a same-host pick so a later retarget still decides it again.
        self.host_chosen = true;
        if self.host != Some(host)
            || self.folder.is_touched()
            || self.folder_default == FolderDefault::Pending
        {
            self.folder_install = None;
        }
        if self.host == Some(host) {
            return;
        }
        self.host = Some(host);
        self.seed_folder(default_folder);
        // The new host's own default is decided again, from its history (a Clone's too: the host is the user's now).
        // Replace with holds its host and Restart with its destination, so neither re-arms, whatever the caller checked.
        if !self.holds(Field::Host) && !self.holds(Field::Destination) {
            self.folder_default = FolderDefault::Pending;
        }
        // What was taken on the old host says nothing about this one.
        self.reset_checkout_numbering();
    }

    /// The folder New seeds for the chosen host, which replaces the folder only while the user has not typed or
    /// picked one. Apart from [`Self::choose_host`] so a default that arrives later (the host's recent folders read
    /// after the host was chosen) seeds it the same way.
    pub fn seed_folder(&mut self, default_folder: String) {
        let _ = self.folder.follow(default_folder);
    }

    /// Settle a pending folder default on `folder`, the host's own default as the launcher decided it, or on `~` when
    /// the history could not be read (`None`). It seeds the folder only while that is the untouched default of a folder
    /// destination; either way the default is spent, so a later answer cannot move the folder. Does nothing unless
    /// pending.
    ///
    /// The launcher settles only a default that shows (`Launcher::settle_folder_default`), so one that is pending
    /// behind a managed checkout or a new environment waits until the host's folder shows again (R-6F4V1).
    ///
    /// `install` is the installation the default was decided for; a seeded folder remembers it
    /// ([`Self::folder_install`]).
    pub fn settle_folder_default(&mut self, folder: Option<String>, install: Install) {
        if self.folder_default != FolderDefault::Pending {
            return;
        }
        self.folder_default = if folder.is_some() {
            FolderDefault::Settled
        } else {
            FolderDefault::Unread
        };
        if self.folder_is_the_default() {
            self.seed_folder(folder.unwrap_or_else(|| "~".to_owned()));
            self.folder_install = Some(install);
        }
    }

    /// A folder the user took from `install`'s history (a recent setup, a saved folder), or one a launch template names
    /// together with that installation's host: the folder, as any pick is, and bound to that installation
    /// ([`Self::folder_install`]).
    pub fn take_history_folder(&mut self, folder: String, install: Install) {
        if self.holds(Field::Destination) || self.target.is_some() {
            return;
        }
        self.edit_folder(folder);
        self.folder_install = Some(install);
    }

    /// Whether the folder is bound to an installation the chosen host's row no longer names (`hosts` is the registry
    /// as it stands; a row that is gone names none).
    fn folder_moved(&self, hosts: &[HostView]) -> bool {
        let Some(bound) = &self.folder_install else {
            return false;
        };
        let current = self
            .host
            .and_then(|id| hosts.iter().find(|host| host.id == id))
            .map(Install::of);
        current.as_ref() != Some(bound)
    }

    /// Whether Launch is refused because the folder the user took, or a template set, on one installation would launch on
    /// another ([`FOLDER_INSTALLATION_MOVED`]). Only for a folder destination this draft may change: a managed checkout
    /// puts the folder aside, and Replace with and Restart with keep their own.
    pub fn folder_installation_moved(&self, hosts: &[HostView]) -> bool {
        self.folder.is_touched() && self.folder_installation_mismatched(hosts)
    }

    /// Save as template captures the folder as shown, even an untouched default that Launch would wait to replace.
    /// Both checks ignore a folder set aside for a checkout and a destination the launcher holds fixed.
    pub fn folder_installation_mismatched(&self, hosts: &[HostView]) -> bool {
        self.checkout.is_none() && !self.holds(Field::Destination) && self.folder_moved(hosts)
    }

    /// Whether the folder is still New's untouched default for an installation the host row no longer names, which
    /// Launch waits on as on a pending default: it is decided again for the new installation
    /// ([`Self::redecide_moved_default`]).
    pub fn default_moved(&self, hosts: &[HostView]) -> bool {
        self.folder_default != FolderDefault::Pending
            && self.folder_is_the_default()
            && self.folder_moved(hosts)
    }

    /// Decide New's default again when the host row it was decided for (the history's last folder, or the open
    /// session's) now names another installation and the folder is still that untouched default: it waits for the
    /// new installation's history, as after a host change. Returns true only when starting the wait. Keep the old
    /// installation with the old folder until [`Self::settle_folder_default`] replaces both or the user picks again.
    pub fn redecide_moved_default(&mut self, hosts: &[HostView]) -> bool {
        if !self.default_moved(hosts) {
            return false;
        }
        self.folder_default = FolderDefault::Pending;
        true
    }

    /// Whether Launch waits for the folder default: it is pending, and the folder is still the untouched default of a
    /// folder destination this draft may change. A folder the user typed or picked, or a managed checkout, does not
    /// wait.
    pub fn folder_default_waiting(&self) -> bool {
        self.folder_default == FolderDefault::Pending && self.folder_is_the_default()
    }

    /// Whether the folder is the `~` a failed history read left in place of the host's default: unread, and still the
    /// untouched default of a folder destination. A quick launch then shows New rather than launching into it.
    pub fn folder_default_unread(&self) -> bool {
        self.folder_default == FolderDefault::Unread && self.folder_is_the_default()
    }

    /// Whether the folder is still the default New seeded: untouched, on a folder destination this draft may change. A
    /// new environment's fixed home is no host's default, so nothing waits for a host's history to decide it, and a
    /// history answer seeds nothing into it.
    pub(super) fn folder_is_the_default(&self) -> bool {
        !self.folder.is_touched()
            && self.checkout.is_none()
            && !self.holds(Field::Destination)
            && self.target.is_none()
    }

    /// The folder field's text, as typed, or a folder picked from the dropdown, Browse or search: either is the
    /// user's own choice, so a later host change keeps it. It also makes the destination that folder again if a managed
    /// checkout was chosen (R-CPPQK: "Selecting a folder or editing the ordinary directory returns to an
    /// existing-directory launch without changing the agent choice"); the field itself is read-only then, so this is a
    /// folder picked elsewhere, as by the composer search.
    pub fn edit_folder(&mut self, text: String) {
        // A new environment's folder is its home, fixed while its recipe is chosen (R-G5A4N, R-GMYWK: Folder is fixed
        // to the home, without Browse or recent folders).
        if self.holds(Field::Destination) || self.target.is_some() {
            return;
        }
        // `Draft::edit` refuses only while a save of the draft is in flight; the launcher never saves its drafts (a
        // launch is not a save), so every edit lands.
        let _ = self.folder.edit(text);
        self.origins.folder = TextOrigin::Loaded;
        self.checkout = None;
        // Typed, or chosen without the history: the user's own, bound to nothing.
        self.folder_install = None;
    }

    /// The Where row's choice: a folder, or a managed checkout. Choosing Folder brings back the folder the draft held
    /// before, untouched by the checkout and still bound to the installation it came from (R-EJQPF: "Switching to a
    /// managed checkout and back does not end that"); choosing Managed checkout starts with an empty repository field.
    /// Choosing the kind already chosen changes nothing, so it never drops a chosen repository. Replace with and Restart
    /// with hold their destination, so there it changes nothing.
    pub fn choose_destination(&mut self, kind: DestinationKind) {
        if self.holds(Field::Destination) || kind == self.destination_kind() {
            return;
        }
        // The folder keeps the installation it came from while it is put aside behind a managed checkout
        // ([`Self::folder_install`]): coming back to it is not choosing it again, so a retarget meanwhile still refuses
        // a folder the user took and decides an untouched default again.
        self.checkout = match kind {
            DestinationKind::Folder => None,
            DestinationKind::Checkout => Some(Checkout::default()),
        };
    }

    /// The kind of destination chosen now.
    pub fn destination_kind(&self) -> DestinationKind {
        match self.checkout {
            Some(_) => DestinationKind::Checkout,
            None => DestinationKind::Folder,
        }
    }

    /// The repository field's text, as typed. It drops a chosen repository (typed text is never a choice; see
    /// [`Checkout`]), and makes the destination a managed checkout if it was not.
    pub fn edit_repository_query(&mut self, text: String) {
        if self.holds(Field::Destination) {
            return;
        }
        self.checkout = Some(Checkout {
            query: text,
            repo: None,
            naming: CheckoutNameSequence::default(),
        });
    }

    /// Choose `repo` for a managed checkout: from the repository field's suggestions, or from wherever else names a
    /// repository the way a hand choice does (the composer search's `gh:owner/repo`). The destination becomes a managed
    /// checkout of it, and the helm is asked for a new preview even when it is the repository already chosen. Refused,
    /// changing nothing, where the mode holds the destination (Replace with and Restart with).
    pub fn choose_repository(&mut self, repo: GithubRepo) {
        if self.holds(Field::Destination) {
            return;
        }
        let previous = self.checkout.take();
        self.preview_generation += 1;
        // Choosing the repository already chosen keeps its name search where it was; another starts it over.
        let naming = previous
            .filter(|checkout| checkout.repo.as_ref() == Some(&repo))
            .map(|checkout| checkout.naming)
            .unwrap_or_default();
        self.checkout = Some(Checkout {
            query: repo_identifier(&repo),
            repo: Some(repo),
            naming,
        });
    }

    /// The name a managed checkout is previewed and launched with: its folder is named after it, and empty means an
    /// unnamed checkout, which gets the lowest free `<repo>-N` as both folder and title.
    ///
    /// In order (`CONTRACT/checkouts.md`):
    /// - A launch template's base name ([`TemplateNameKind::Base`]) is numbered when taken: the base, then `-2` up to
    ///   `-50`. A fixed name, or one the user typed, is exact and stays a conflict when taken.
    /// - Clone into its source's own repository, with the copied title untouched and not empty, defaults to
    ///   `<title>-clone`, numbered the same way.
    /// - Otherwise a copied title the user has not edited is ignored ("Clone into a different repository, and Clone of
    ///   a source with no repository, ignore an untouched copied title: the session is unnamed"). Replace with never
    ///   reaches here: it holds its folder, so it never has a checkout.
    ///
    /// The name field shows this value while a checkout is chosen, and the copied title again when Folder is chosen
    /// back; the preview and the create use it alike.
    pub fn checkout_title(&self) -> String {
        // `numbered_base` is only `Some` with a checkout chosen.
        if let (Some(base), Some(checkout)) = (self.numbered_base(), &self.checkout) {
            return checkout.naming.name(&base);
        }
        // Callers ask only while a checkout is chosen, which only New and Clone can have (Replace with and Restart with
        // hold their destination), so Clone is the one mode whose copied title is ignored here.
        if matches!(self.mode, Mode::Clone { .. }) && !self.name.is_touched() {
            return String::new();
        }
        self.name.value().clone()
    }

    /// The base a managed checkout's name is numbered from, when it has one: a template's base name, or Clone's
    /// `<title>-clone` while the source's repository is the one chosen and the user has not named the session.
    pub(crate) fn numbered_base(&self) -> Option<String> {
        let repo = self.checkout.as_ref()?.repo.as_ref()?;
        let name = self.name.value();
        if self.name_kind == Some(TemplateNameKind::Base) && !name.trim().is_empty() {
            return Some(name.clone());
        }
        // Only Clone seeds `clone_source`, so this is Clone's default.
        let clone_default = !self.name.is_touched()
            && !name.trim().is_empty()
            && self.clone_source.as_ref() == Some(repo);
        clone_default.then(|| format!("{name}-clone"))
    }

    /// The helm previewed `title`'s folder as taken. A numbered default name ([`Self::numbered_base`]) moves on to its
    /// next candidate, which the view then previews; an exact name stays as it is, a conflict the user resolves. Returns
    /// whether the name moved. Only an answer about the name the draft holds now counts (a late one about an earlier
    /// candidate moves nothing), and at `-50` the series stops, leaving the conflict visible (R-M7QSN: "past the cap
    /// the conflict shows").
    pub fn advance_checkout_name(&mut self, title: &str) -> bool {
        if self.numbered_base().is_none() || self.checkout_title() != title {
            return false;
        }
        self.checkout
            .as_mut()
            .is_some_and(|checkout| checkout.naming.advance(false))
    }

    /// The session name the name field shows: the name as held, or, while a managed checkout is chosen, the name the
    /// checkout gets ([`Self::checkout_title`]).
    pub fn shown_name(&self) -> String {
        match self.checkout {
            Some(_) => self.checkout_title(),
            None => self.name.value().clone(),
        }
    }

    /// The session name, typed or accepted from `name:`. It becomes the user's exact name: a template's name kind no
    /// longer applies (R-DAS1X: "Typing in Name or accepting `name:` makes it the user's exact name and removes the
    /// pill").
    pub fn edit_name(&mut self, text: String) {
        self.set_name(text, None);
    }

    /// Apply the text and its kind together so repeating a template base never passes through an exact name.
    /// A real intervening edit ends the search even when another template in the same batch restores the original
    /// base before the launcher draws (R-M7QSN). The next preview must be distinct from the one still in flight.
    pub(crate) fn set_name(&mut self, text: String, kind: Option<TemplateNameKind>) {
        let old_base = self.numbered_base();
        let first_clone_edit = old_base.is_some() && !self.name.is_touched();
        let exact_title_changed = self.checkout.as_ref().is_some_and(|c| c.repo.is_some())
            && old_base.is_none()
            && self.checkout_title() != text;
        if !self.name.edit(text) {
            return;
        }
        self.origins.name = TextOrigin::Loaded;
        self.name_kind = kind;

        // Clone's untouched default has its own sequence even if a template literally names `<title>-clone`.
        if first_clone_edit || exact_title_changed || old_base != self.numbered_base() {
            self.reset_checkout_numbering();
        }
    }

    /// Retire the preview even at candidate one. A template batch can switch hosts or
    /// environments and come back before redraw, leaving every field of the old request
    /// unchanged. Only the generation distinguishes the new search (R-ZN25R).
    fn reset_checkout_numbering(&mut self) {
        if let Some(checkout) = &mut self.checkout {
            checkout.naming = CheckoutNameSequence::default();
            self.preview_generation += 1;
        }
    }

    /// Let fixtures reuse the draft's text as a template name. Real templates supply both parts to [`Self::set_name`].
    #[cfg(test)]
    pub fn set_template_name_kind(&mut self, kind: TemplateNameKind) {
        self.set_name(self.name.value().clone(), Some(kind));
    }

    /// Drop a retired container choice, as a template's explicit `container: null` asks. No hand edit removes one (the
    /// launcher has no container control any more), so template application calls this directly.
    pub fn clear_retired_container(&mut self) {
        self.agent.container = None;
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Runs on: an existing host or a new environment
// ---------------------------------------------------------------------------------------------------------------------

/// The folder a new environment's launch starts in: its home.
pub const ENVIRONMENT_HOME: &str = "~";

impl LaunchDraft {
    /// The Runs on switch's segment `segment`, with `entering` the target the view chose for it from what the store
    /// offers: the first recipe the provider can run, at the last container host used, or the first usable one. The
    /// segment already chosen keeps the recipe and place it has, and only makes a seeded environment the user's own
    /// choice ([`Self::environment_chosen`]). A provider `entering` is not for, or none to enter with, changes nothing.
    ///
    /// Entering an environment sets the folder to the environment's home ([`ENVIRONMENT_HOME`]), untouched, and the
    /// host's folder default and installation stop applying. A managed checkout stays chosen, and so does its
    /// repository on the way back, as the old launcher kept "repository intent" across placement changes. Its numbered
    /// default name starts over either way, as on a host change ([`Checkout::naming`]). Leaving for Existing host gives
    /// the Host row back on the host the draft still holds, with the folder it held there, typed or not, and that
    /// folder's installation ([`Self::folder_aside`]). Refused, changing nothing, where the mode holds the host (Restart
    /// with and Replace with keep the existing environment).
    pub fn choose_runs_on(&mut self, segment: RunsOn, entering: Option<LaunchTarget>) {
        if self.holds(Field::Host) {
            return;
        }
        let target = match segment {
            RunsOn::ExistingHost => None,
            RunsOn::New(provider) => {
                let Some(target) = entering.filter(|target| target.provider() == provider) else {
                    return;
                };
                self.environment_chosen = true;
                Some(target)
            }
        };
        if segment != RunsOn::of(self.target.as_ref()) {
            self.place_on(target);
        }
    }

    /// Open the draft on a new environment made from `target`, the recipe and place of the environment a source
    /// session ran in: Clone of such a session, and New opened beside one, start there (R-QFTN1: Clone "targets the
    /// recipe for a fresh sandbox", and R-WF938: New "preselects its recipe and place for a new environment with that
    /// environment's home Folder default").
    ///
    /// A seed, as the rest of a source's seeding is: it marks nothing chosen, and while the environment is chosen its
    /// effects are those of entering the segment by hand ([`Self::choose_runs_on`]), so the folder becomes the
    /// environment's home and the host the draft holds is what Existing host gives back. What it sets aside differs:
    /// the draft never had a folder for that host, only the one a Clone copied, a path inside the source's own
    /// environment that would name another place on the host. So Existing host gives `~` and the host's default is
    /// decided then, as when New opens (R-QNDMB). The target is taken as it is, even with a recipe the
    /// catalog no longer lists or a place whose host is gone: the view keeps such a choice as unavailable with its
    /// reason, and Launch refuses it, rather than silently choosing another (R-9Y3T0: "a missing recipe stays
    /// unavailable rather than silently choosing another host"). Refused, changing nothing, where the mode holds the
    /// host (Restart with and Replace with keep the existing environment).
    pub fn seed_target(&mut self, target: LaunchTarget) {
        if self.holds(Field::Host) {
            return;
        }
        self.place_on(Some(target));
        self.folder_aside = Some((Draft::load("~".to_owned()), None));
        self.folder_default = FolderDefault::Pending;
    }

    /// Choose the whole placement `target` at once (`None` is Existing host), as taking a recent setup does: it
    /// restores the recipe and place the setup ran with together (R-RHA5A), even inside the segment already chosen,
    /// with the effects entering or leaving the segment by hand has ([`Self::choose_runs_on`]). The placement already
    /// chosen keeps everything else as it is, as with the hand edit, so a managed checkout's numbered name keeps its
    /// place in the series (an ordinary setup taken on Existing host would otherwise start Clone's `-clone-2` over).
    /// Refused, changing nothing, where the mode holds the host (Restart with and Replace with keep the existing
    /// environment).
    pub fn choose_placement(&mut self, target: Option<LaunchTarget>) {
        if self.holds(Field::Host) {
            return;
        }
        if target.is_some() {
            self.environment_chosen = true;
        }
        if self.target != target {
            self.place_on(target);
        }
    }

    /// Move the launch onto `target` (`None` is Existing host) with every effect a change of placement carries: the one
    /// path the hand edits ([`Self::choose_runs_on`], [`Self::choose_placement`]) and the seed ([`Self::seed_target`])
    /// take, so they cannot drift apart. Callers check what the mode holds.
    ///
    /// It alone moves the host's folder in and out of [`Self::folder_aside`]. Going from one environment to another
    /// leaves the folder set aside as it is: what Existing host gives back is the host's folder, never an environment's
    /// home.
    fn place_on(&mut self, target: Option<LaunchTarget>) {
        if target.is_none() {
            if let Some((folder, install)) = self.folder_aside.take() {
                self.folder = folder;
                self.folder_install = install;
            }
        } else if self.folder_aside.is_none() {
            let home = Draft::load(ENVIRONMENT_HOME.to_owned());
            let folder = std::mem::replace(&mut self.folder, home);
            self.folder_aside = Some((folder, self.folder_install.take()));
        }
        self.target = target;
        // A suffix the existing host's previews moved the name to says nothing about the new environment, where the
        // helm numbers the base itself once it can see what is taken; carrying it in would name a fresh container
        // `review-2` where `review` is free. Coming back, the search starts over from the base, as after a host change.
        self.reset_checkout_numbering();
    }

    /// Choose recipe `recipe` for the new environment, at the place already chosen. Only while an environment is
    /// chosen; otherwise, and where the mode holds the host, nothing changes.
    pub fn choose_recipe(&mut self, recipe: String) {
        if self.holds(Field::Host) {
            return;
        }
        if let Some(LaunchTarget::Environment { place, .. }) = &self.target {
            let place = *place;
            self.target = Some(LaunchTarget::Environment { recipe, place });
            self.environment_chosen = true;
        }
    }

    /// Choose `host` as the container host of a new container, keeping its recipe. Only while the place chosen is on
    /// a container host ([`farhelm_proto::Place::on_container_host`], the place's own answer); otherwise, and where
    /// the mode holds the host, nothing changes.
    pub fn choose_container_host(&mut self, host: i64) {
        if self.holds(Field::Host) {
            return;
        }
        if let Some(LaunchTarget::Environment { recipe, place }) = &self.target
            && let Some(place) = place.on_container_host(host)
        {
            let recipe = recipe.clone();
            self.target = Some(LaunchTarget::Environment { recipe, place });
            self.environment_chosen = true;
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Wording shared with the launcher's view
// ---------------------------------------------------------------------------------------------------------------------

/// The permission New starts with, from the helm's remembered word (`Preferences::remembered_permissions`). Custom is
/// never remembered (R-P2C21: "Custom never becomes the remembered default permission"), and a word this build does
/// not know, written by a newer helm, starts with none rather than guessing (old `initial_structured_permissions`).
pub fn remembered_permission(word: Option<&str>) -> Option<LaunchPermission> {
    match word {
        Some("yolo") => Some(LaunchPermission::Yolo),
        Some("guarded") => Some(LaunchPermission::Guarded),
        Some("approve") => Some(LaunchPermission::Approve),
        Some("smart_approve") => Some(LaunchPermission::SmartApprove),
        Some("chat") => Some(LaunchPermission::Chat),
        _ => None,
    }
}

/// The notice for an effort a model choice cleared.
const EFFORT_CLEARED: &str = "Cleared effort because that model doesn't support it.";
const CUSTOM_EFFORT_CLEARED: &str =
    "Cleared effort because that model or agent doesn't support it.";

/// The agent type's name as the launcher shows it.
#[warn(clippy::wildcard_enum_match_arm)]
pub const fn harness_label(harness: LaunchHarness) -> &'static str {
    match harness {
        LaunchHarness::Codex => "Codex",
        LaunchHarness::Claude => "Claude",
        LaunchHarness::Antigravity => "Antigravity",
        LaunchHarness::ClaudeDirect
        | LaunchHarness::CodexDirect
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::Grok
        | LaunchHarness::GrokBuild => harness.display_name(),
        LaunchHarness::Muse => "Muse",
        LaunchHarness::Cursor => "Cursor",
        LaunchHarness::Goose => "Goose",
        LaunchHarness::Pi => "Pi",
        LaunchHarness::Omp => "OMP",
        LaunchHarness::OpenCode => "OpenCode",
        LaunchHarness::Bash => "Bash",
        LaunchHarness::Zsh => "Zsh",
        LaunchHarness::Custom => "Custom",
    }
}

/// A permission's name in the escalation banner.
pub const fn permission_name(permission: Option<LaunchPermission>) -> &'static str {
    match permission {
        Some(LaunchPermission::Guarded) => "Guarded",
        Some(LaunchPermission::Yolo) => "YOLO",
        Some(LaunchPermission::Custom) => "Custom flags",
        Some(LaunchPermission::Approve) => "Approve",
        Some(LaunchPermission::SmartApprove) => "Smart approve",
        Some(LaunchPermission::Chat) => "Chat",
        None => "Default",
    }
}

/// The banner and the presentation guard use the same risk order. Only the banner needs an earlier choice.
pub(super) const fn danger(permission: Option<LaunchPermission>) -> u8 {
    match permission {
        Some(LaunchPermission::Chat | LaunchPermission::Approve) => 0,
        Some(LaunchPermission::SmartApprove | LaunchPermission::Guarded) => 1,
        Some(LaunchPermission::Yolo | LaunchPermission::Custom) | None => 2,
    }
}

/// The same reconciliation drives a real switch and the notice's comparison with a direct switch.
/// While the catalog is unread a hand pick can keep a known effort optimistically.
fn reconciled_selection(
    selection: &LaunchSelection,
    model_owner: Option<LaunchHarness>,
    harness: LaunchHarness,
    catalog: Catalog<'_>,
) -> (LaunchSelection, Option<LaunchHarness>) {
    let (mut after, owner) = reconcile_harness_selection(
        selection.clone(),
        model_owner,
        harness,
        catalog.unwrap_or_default(),
    );
    if catalog.is_none() && harness.offers_effort() && !harness.uses_custom_catalog() {
        after.effort = selection
            .effort
            .clone()
            .filter(|value| value.known().is_some());
    }
    (after, owner)
}

impl LaunchDraft {
    /// The template fold requires catalog evidence to carry a custom effort to a built-in agent.
    /// Replay and the notice must agree on this exception to the hand pick's optimistic rule.
    pub(crate) fn template_catalog<'a>(
        &self,
        harness: LaunchHarness,
        catalog: Catalog<'a>,
    ) -> Catalog<'a> {
        if self
            .agent
            .harness
            .is_some_and(LaunchHarness::uses_custom_catalog)
            && !harness.uses_custom_catalog()
            && !self.agent.custom_effort.is_empty()
        {
            Some(catalog.unwrap_or_default())
        } else {
            catalog
        }
    }
}

/// Facts the two ends of a template batch don't tell us. These last only for replay (R-N3XR3).
#[derive(Default)]
pub(crate) struct TemplateEdits<'a> {
    /// Compare against each field's last assignment in a direct sequence. A single snapshot
    /// won't do because a template can set one choice after another has already been lost.
    pub direct_sequence: bool,
    /// An assignment to null deliberately clears the choice, including in an open launcher.
    pub model: Option<&'a Option<String>>,
    pub effort: Option<&'a Option<LaunchEffortValue>>,
    /// The last template assignment, including a reset (`Some(None)`). A later switch
    /// may drop a named mode, but a reset still means to use the agent's default.
    pub permission: Option<Option<LaunchPermission>>,
}

/// Explain the losses that survive a batch, even when it ends on the Command tab. In an open
/// launcher, comparing against a switch straight from the initial agent to the final one tells
/// us which losses required an intervening edit. A direct sequence starts without an agent,
/// so compare with its last deliberate choice for each field instead.
pub(crate) fn template_batch_notice(
    before: &LaunchDraft,
    after: &LaunchDraft,
    edits: &TemplateEdits<'_>,
    warned_from: Option<LaunchPermission>,
    catalog: Catalog<'_>,
) -> Option<String> {
    let agent = &after.agent;
    let harness = agent.harness?;
    let selection = before.choices_for(harness);
    let (direct, _) = reconciled_selection(
        &selection,
        before.agent.model_owner,
        harness,
        before.template_catalog(harness, catalog),
    );
    let mut deliberate = selection;
    let shown = agent.permissions.or(harness.omitted_permission());
    if edits.direct_sequence {
        deliberate.model = edits.model.cloned().flatten();
        deliberate.effort = edits.effort.cloned().flatten();
        deliberate.permissions = edits.permission.flatten();
    } else {
        let intentional = edits
            .permission
            .is_some_and(|mode| mode.is_none() || mode == shown);
        if !before.agent.permissions_chosen || intentional {
            deliberate.permissions = None;
        }
        if edits.model.is_some_and(Option::is_none) {
            deliberate.model = None;
        }
        if edits.effort.is_some_and(Option::is_none) {
            deliberate.effort = None;
        }
    }
    // A direct sequence can warn about a more recent default than
    // the choice it dropped. In that case the user needs both names.
    if warned_from.is_some() && (!edits.direct_sequence || warned_from == deliberate.permissions) {
        deliberate.permissions = None;
    }
    if harness.is_shell() {
        return shell_notice(&deliberate, harness);
    }

    let changed_registration =
        harness.uses_custom_catalog() && before.agent.custom_agent != agent.custom_agent;
    let lost_model = deliberate.model.is_some() && agent.model.is_none();
    let lost_effort = deliberate.effort.is_some() && agent.effort_value().is_none();
    // Reconciliation (R-TZYXB) can drop a typed ID even if the new agent accepts that spelling.
    // A direct sequence starts empty. Comparing it to the final agent would blame
    // every loss on that switch, even an effort lost on an earlier model change.
    let changed_agent =
        !edits.direct_sequence && (before.agent.harness != Some(harness) || changed_registration);
    let switch_model =
        lost_model && changed_agent && (direct.model.is_none() || changed_registration);
    let switch_effort =
        lost_effort && changed_agent && (direct.effort.is_none() || changed_registration);
    let mut notices = Vec::new();
    if let Some(what) = cleared_choices(switch_model, switch_effort) {
        notices.push(format!("Cleared {what} when the agent changed."));
    }
    let rejects_effort = |model: Option<&str>| {
        let effort = deliberate
            .effort
            .as_ref()
            .and_then(LaunchEffortValue::known);
        effort.zip(catalog).is_some_and(|(effort, catalog)| {
            !compatible_efforts(harness, model, catalog).contains(&effort)
        })
    };
    let model_rejected_effort = lost_effort
        && !switch_effort
        && (!edits.direct_sequence || agent.model.is_some())
        // An agent with no effort setting rejects it whatever the model is.
        && harness.offers_effort()
        && !harness.uses_custom_catalog()
        && rejects_effort(agent.model.as_deref());
    if model_rejected_effort {
        notices.push(
            // Blaming a listed model suggests that another one would help. That's
            // false when none of this agent's models takes the effort.
            if agent.model_owner.is_some() || rejects_effort(None) {
                CUSTOM_EFFORT_CLEARED
            } else {
                EFFORT_CLEARED
            }
            .to_owned(),
        );
    }

    // A model change can drop the effort before the only agent switch. Comparing
    // the ends tells us that an intervening edit caused the loss, not which edit.
    let cause = if edits.direct_sequence {
        "a later template changed the setup"
    } else {
        "an earlier template changed your settings"
    };
    if let Some(what) = cleared_choices(
        lost_model && !switch_model,
        lost_effort && !switch_effort && !model_rejected_effort,
    ) {
        notices.push(format!("Cleared {what} because {cause}."));
    }

    if let Some(permission) = deliberate.permissions
        && Some(permission) != shown
    {
        if warned_from.is_some() {
            notices.push(format!(
                "Also dropped the earlier permission choice ({}).",
                permission_name(Some(permission))
            ));
        } else if !harness.offers_permission(permission) {
            notices.push(unavailable_permission(shown).to_owned());
        } else if shown != direct.permissions {
            notices.push(format!(
                "Permissions switched to {} (this agent's default) because {cause}.",
                permission_name(shown)
            ));
        } else {
            notices.push(format!(
                "Permissions switched to {} because {} didn't carry over when the agent changed.",
                permission_name(shown),
                permission_name(Some(permission))
            ));
        }
    }
    (!notices.is_empty()).then(|| notices.join(" "))
}

/// Group the choices a single explanation covers.
fn cleared_choices(model: bool, effort: bool) -> Option<&'static str> {
    match (model, effort) {
        (true, true) => Some("model and effort"),
        (true, false) => Some("model"),
        (false, true) => Some("effort"),
        (false, false) => None,
    }
}

/// What an agent switch cleared of the user's deliberate choices, or `None` when it cleared nothing
/// (old `reconciliation_reset_reason` in `launch_composer.rs` at the reference commit).
fn reconciliation_notice(before: &LaunchSelection, after: &LaunchSelection) -> Option<String> {
    if after.harness.is_shell() {
        return shell_notice(before, after.harness);
    }
    let model_cleared = before.model.is_some() && after.model.is_none();
    let effort_cleared = before.effort.is_some() && after.effort.is_none();
    let mut notices = Vec::new();
    unsupported_choices(&mut notices, model_cleared, effort_cleared);
    if let Some(permission) = before.permissions
        && !after.harness.offers_permission(permission)
    {
        notices.push(unavailable_permission(after.permissions).to_owned());
    }
    (!notices.is_empty()).then(|| notices.join(" "))
}

/// No individual agent setting applies to a shell. Name the shell once (R-6PA0Z).
fn shell_notice(before: &LaunchSelection, harness: LaunchHarness) -> Option<String> {
    (before.model.is_some() || before.effort.is_some() || before.permissions.is_some())
            .then(|| {
                format!(
                    "Cleared agent choices. {} starts a shell without model, effort or permission settings.",
                    harness_label(harness)
                )
            })
}

/// Combine losses only when the same incompatibility explains both.
fn unsupported_choices(notices: &mut Vec<String>, model_cleared: bool, effort_cleared: bool) {
    match (model_cleared, effort_cleared) {
        (true, true) => {
            notices.push(
                "Cleared model and effort because this agent doesn't support them.".to_owned(),
            );
        }
        (true, false) => {
            notices.push("Cleared model because this agent doesn't support it.".to_owned());
        }
        (false, true) => {
            notices.push("Cleared effort because this agent doesn't support it.".to_owned());
        }
        (false, false) => {}
    }
}

/// Explain the fallback when the new agent cannot run the previous permission.
fn unavailable_permission(permission: Option<LaunchPermission>) -> &'static str {
    match permission {
        Some(LaunchPermission::Yolo) => {
            "Permissions switched to YOLO (this agent's default) because the previous mode isn't available."
        }
        Some(LaunchPermission::Guarded) => {
            "Permissions switched to Guarded (this agent's default) because the previous mode isn't available."
        }
        Some(
            LaunchPermission::Approve
            | LaunchPermission::SmartApprove
            | LaunchPermission::Chat
            | LaunchPermission::Custom,
        ) => {
            "Permissions switched to this agent's supported mode because the previous mode isn't available."
        }
        None => "Cleared permissions because the previous mode isn't available for this agent.",
    }
}

/// A wrapper prefix's raw words as its editor shows them: joined with spaces, quotes and escapes kept as stored.
pub(super) fn joined(words: Option<&[String]>) -> String {
    words.map(|words| words.join(" ")).unwrap_or_default()
}
