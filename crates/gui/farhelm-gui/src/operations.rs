//! The operation store: work that finishes later, owned above the views that start it.
//!
//! R-1ASHS: the operation stores outlive the views that start work. A Rename or a Delete is started from a row's menu
//! or a dialog, but its reply can arrive after that menu closed, after the user opened another session, or after the
//! row scrolled away; a template's or the preferences' save outlives its editor the same way. In GPUI, dropping a
//! `Task` cancels it, so work held by a view dies with the view, and the old app's answer (spawning into a scope that
//! outlived the view) is a detached task, which the GUI lints ban. Here the task is held by the [`Operations`] of the
//! current UI session, under the [`OpKey`] of what it acts on, until it settles or a reset retires the store.
//!
//! What work acts on is named by an [`OpKey`]: a session or a session group, a host, a template, the preferences, a
//! launch or a host being added (numbered, since neither has its id yet), and work that must not make a session or a
//! host busy under its own key (a session's tunnels, one terminal tab, a host's trash, a container host's lingering).
//! Approvals, feedback, credentials, custom agents and recipes have keys of their own too. Keys of different kinds never
//! collide, so a host and a session with the same id string are independent.
//!
//! Here's the TLDR of the rules:
//!
//! - One request per key at a time. While a session's Rename is in flight, a Delete of it is refused at
//!   [`Operations::start`], and a view draws the session's controls as busy from [`Operations::in_flight`]. This is
//!   the request half of R-DEXZZ, under which an open lifecycle confirmation or a pending request refuses another
//!   lifecycle action (the old app's row exclusion for requests, `admit_row_op`
//!   and `row_pending` in `list/view.rs` at reference commit `24bc0580`). The confirmation half is not here: an open
//!   Delete question belongs to the session list, which keeps the row's menu button inert while its question is open,
//!   and the Rename editor to its own feature. Work on different keys is independent: each keeps its own completion
//!   handling until it settles. Where an area says that a start was refused because its key already has work in
//!   flight, it gives the shared reason ([`NotStarted::BUSY_REASON`]) after a lead-in of its own ("Not saved:",
//!   "Not started:") rather than a reason of its own, unless the line ports the old app's words, which it keeps.
//! - A key can be held before its request is sent. A bulk Stop, Delete, Restart or Replace row
//!   ([`Operations::hold_queued`])
//!   queued behind the other rows of its host reads as that work in flight, so it is drawn pending and refuses every
//!   other start, with nothing on the wire until its holder releases it and starts the request
//!   ([`Operations::release`]). A reset drops holds with everything else.
//! - "Latest wins" is not built. It applies only to work that is explicitly supersedable for the same resource (a
//!   search being retyped), and none of the work here is. The first supersedable work adds it here, as a property of
//!   its [`Work`] variant, so that no other work can be superseded by accident.
//! - Dropping a waiter never cancels the helm's work. The command is on the channel
//!   once [`Operations::start`] returns, and nothing here ever sends a cancel: a retired store drops only its own
//!   waiting (R-S6GA7).
//! - Settings imports configuration through the helm client's transfers ([`Operations::run`]). A reset drops
//!   the transfer. An upload not yet sent whole is never applied (R-BX66A) and one sent whole runs to its end on
//!   the helm (R-TV26A). Saves into Downloads have their own cancellation rules and store ([`crate::store::downloads`]).
//! - A completion asks the focus coordinator. [`Settled::user_moved_on`] says whether the user has moved on
//!   since the work started (the [`Mark`] is taken at the start). When they have, the completion moves no
//!   focus, opens no dialog and switches no session (R-V4P1S). Closing its own subject is not on that list: a
//!   successful Rename can close its editor either way, subject to the draft check in R-XRY0V.
//! - A refusal is reported where its subject is shown. [`Operations::failure`] keeps the helm's reason or the
//!   completion's more specific explanation until the next operation on that key starts or the user dismisses
//!   the session's line. A waiting line can also
//!   go when a pushed row or notice settles the action (R-FYHV7, R-0AM7N).
//!   A partial result goes in the same place ([`Operations::note`]). Nothing here retries. A feature that showed a
//!   refusal somewhere else, such as a dialog, forgets the record ([`Operations::forget`]).
//!   A lingering identity refusal moves to a display key because a retry may finish without checking the host again
//!   (`Operations::note_lingering_mismatch`).
//! - A refusal is more than words. Its completion gets a [`Refusal`]: the words, the reply's status and the helm-only
//!   markers the reply carried ([`HelmMarker`]), so a feature tells a refusal it answers (a YOLO launch to confirm, a
//!   host busy with another operation, a timeout whose work goes on) from one it only shows, without reading the
//!   words, which can quote a supervisor. The store recognizes the helm's own reply bound (R-4NHYT) and keeps the
//!   command ID and the baselines it sampled before sending. It also keeps the raw fields of a duplicate Farhelm ID
//!   refusal so the GUI can isolate each name, and any other typed metadata attached, such
//!   as a Stop and suspend's host ([`Tone`]) or the hosts that refused a recipe Delete ([`Failure::recipe_users`]), but
//!   not the status or the markers (R-4NHYT).
//!
//! A reset retires the store with its UI session ([`crate::session`]): every task, and with it every completion
//! callback, is dropped, as are the recorded failures. A completion that was already on its way reaches nobody, and
//! the generic connection-lost notice is the window's only report. The helm can still post a late problem (R-2N7QS).
//!
//! Extension points (`docs/gpui/foundation-ownership.md`): a [`Work`] variant for a new kind of work, which also
//! decides its channel lane, whether it creates a session, and whether it changes the host registry
//! ([`Work::lane`], [`Work::creates_a_session`], [`Work::changes_host_registry`]).
//! The commands themselves are built where their feature lives, with
//! [`Command::new`], keeping today's API semantics for their route (the session list builds its Rename and Delete):
//! this module holds the store, not a catalog of routes. A new kind of key ([`OpKey`]) is a change here.
//!
//! Not everything sent to the helm is an operation. A read (a GET) changes nothing on the helm, and some writes (a
//! remembered preference, the automatic seen mark, the host rail's session query) need nothing the store keeps for an
//! operation: nothing draws them busy and no refusal of theirs is recorded on a key. [`send`] sends such a command
//! through the live UI session and words its refusal exactly as the store words an operation's, so a write, a read and
//! a save that fail on the same helm say so in the same way; [`read`] is a [`send`] of a GET plus a decode. The
//! caller decides what, if anything, to show from the result.

use std::collections::HashMap;
use std::time::Instant;

use farhelm_helm_client::{
    ApiPath, ChannelHandle, Collections, CommandError, Lane, Method, PathError,
};
use farhelm_proto::DeleteGuard;
use farhelm_proto::notices::{LateAction, Notice};
use farhelm_proto::recipes::RecipeHost;
/// Re-exported so a feature that branches on a refusal names its markers from the module that hands them over.
pub use farhelm_proto::ui_channel::HelmMarker;
use farhelm_proto::ui_channel::{
    DuplicateIdentityRefusal, HostView, RemovalAction, RemovalOutcome, Reply, SessionRow,
};
use gpui::{App, Context, Task};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};

/// The kinds of work that can be in flight on a key. Exhaustive on purpose: each new kind decides here whether it is
/// supersedable, so shared code never has to guess.
///
/// A [`Command`] names its own work, and [`Operations::start`] takes the work from the command it sends, so what
/// [`Operations::in_flight`] reports always describes the request on the wire, or the work a hold reserved the key for
/// before its request is sent ([`Operations::hold`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    /// A title change, from the Rename editor.
    Rename,
    /// The session's Delete, after its confirmation, with the precondition that confirmation covered. The guard is
    /// what lets the row say what is happening while the Delete runs (R-GDF5Z). [`DeleteGuard::Unconditional`],
    /// [`DeleteGuard::NoTabs`] and [`DeleteGuard::FailedRun`] can stop the main program. [`DeleteGuard::AgentEnded`]
    /// can stop only terminal tabs, and [`DeleteGuard::NothingAlive`] has only state to remove ("deleting"). Read the
    /// guard back for this label because the row's status can change while the request is in flight.
    Delete(DeleteGuard),
    /// An editor's explicit save of its drafts ([`crate::drafts::save`]): a template, the preferences, a host's
    /// settings. One kind for every editor, because the store treats them alike: none is supersedable, and each is
    /// busy only on its own key.
    Save,
    /// A confirmed recipe Delete. It shares the recipe's key with saves and builds, but only an unanswered
    /// Delete on that key keeps a configuration import from going ahead after Settings closes (R-818J3).
    DeleteRecipe,
    /// The session's Stop, with the preconditions of the row it was asked from (`session_list::stop`). Not
    /// supersedable: a second Stop of the same session waits for the first to settle.
    Stop,
    /// The session's plain Replace, which creates its replacement and then deletes it, with the guard of the row it
    /// was asked from (`session_list::replace`). Not supersedable, and not a Delete for the selection rules: only an
    /// admitted Delete holds the automatic choice back.
    Replace,
    /// The session's manual Mark read or Mark unread, from its row's menu or its status dot (`session_list::seen`).
    /// Not supersedable. It takes the session's key like any request, so while it is in flight the session's other
    /// actions are unavailable, as R-DEXZZ has every pending request refuse the session's competing ones. The
    /// automatic seen mark is not work here: it is a best-effort write nobody waits for.
    Seen { read: bool },
    /// The session's plain Restart from the open session's header, which resumes its own conversation, with the consent
    /// to stop a working agent that its question (or a skipped one) gave (`session_list::restart`). Not supersedable:
    /// Restart makes no promise that a second press is harmless (R-2TAFE).
    Restart,
    /// A host probe (`POST /api/hosts/probe`): Add host's check of a new destination, which registers a supervisor that
    /// answers and otherwise returns the helm's setup plan or why setup is manual. Not supersedable: a second Add while
    /// one probe is out waits for it, so the helm never holds two competing one-use plans for one dialog.
    Probe,
    /// A new host's setup (`POST /api/hosts/provision`), confirming the plan a probe returned, under the probe's
    /// host-add key. Accepted (202) once the helm has registered the host and started the run, whose progress the helm
    /// pushes. Not supersedable: the plan is one-use.
    Setup,
    /// Opening a remote session's loopback link through a tunnel (`POST /api/sessions/{id}/tunnels/open`), on the
    /// session's tunnel key ([`OpKey::tunnels`]); the helm opens the browser itself. Not supersedable: the old app
    /// allowed one tunnel action at a time, and a second waits for the first.
    TunnelOpen,
    /// Closing one of a session's tunnels (`DELETE /api/sessions/{id}/tunnels/{tunnel}`), on the same key, so Close
    /// all closes them one after another. Not supersedable.
    TunnelClose,
    /// The session launcher's New or Clone (`POST /api/sessions`), under a fresh launch key ([`OpKey::new_launch`])
    /// for each submit (`launcher::launch`). Not supersedable: R-VQ08N has one intended create yield one session or a
    /// clear error, so nothing replaces a create on the wire. Restart with and Replace with act on their source session
    /// and run as its [`Work::Restart`] and [`Work::Replace`] instead.
    Launch,
    /// A host's removal from the registry (`DELETE /api/hosts/{id}`), under the host's key: the helm forgets the entry
    /// and leaves the host's supervisor and sessions running (`hosts::remove`). Not supersedable: a second Remove of the
    /// same host waits for the first to settle.
    RemoveHost,
    /// The user's answer to an agent's approval request (`POST /api/approvals/{id}`), under the request's own key
    /// ([`OpKey::approval`]). Not supersedable: the first answer pressed wins, and a second waits for it to settle.
    /// That is the operation store's own choice for every answer; R-3YG60 states it only for the Add host dialog's
    /// answers sharing the card's key.
    Answer,
    /// A host's Update (`POST /api/hosts/{id}/update`), under the host's key: first the plan request without a body,
    /// which answers 200 with a one-use plan, then the confirming request naming that plan, which the helm accepts
    /// (202) once it has started the run whose progress it pushes (`hosts::update`). Not supersedable: the plan is
    /// one-use, and a second Update of the same host waits for the first to settle.
    UpdateHost,
    /// A feedback submission (`POST /api/feedback`), from the Send feedback dialog, on the feedback key
    /// ([`OpKey::feedback`]). Not supersedable: the dialog sends once per press and keeps itself open until the send
    /// settles, so no second send can be waiting behind it.
    SendFeedback,
    /// A permanent cleanup of archived checkouts on one host (`POST /api/checkout-trash/delete`), under the host's trash
    /// key ([`OpKey::trash`]): the Trash dialog's own Delete or Retry of one checkout (`crate::trash`). Not supersedable:
    /// the trash control prevents overlapping deletes of its own (R-1BFZ9).
    TrashDelete,
    /// Turning lingering on for a container host's account (`POST /api/hosts/{id}/enable-lingering`), under the host's
    /// lingering key ([`OpKey::lingering`]): the button beside the warning that sessions there may end at logout
    /// (`settings/containers/lingering.rs`). Not supersedable: both places that draw the button share the one request.
    /// It waits on the host, so it is unordered: an ordered one would hold up every later command, other hosts'
    /// included (R-AHFM9).
    EnableLingering,
    /// Dismiss the setup or Update warning the user saw. Its own key
    /// leaves the host menu, launches and registry changes available.
    DismissHostWarning,
    /// Removing Farhelm from a remote host (`POST /api/hosts/{id}/uninstall`), under the host's key: first the plan
    /// request without a body, which answers 200 with the one-use plan the user confirms, then the confirming request
    /// naming that plan, which the helm accepts (202) once it has started the run whose progress it pushes
    /// (`hosts::uninstall`). Not supersedable: the plan is one-use. It changes the host registry, since the run's last
    /// step forgets the host.
    UninstallHost,
    /// Opening a terminal tab in a session (`POST /api/sessions/{id}/tabs`), on the session's own key, so an open
    /// lifecycle request refuses it and it holds the session's lifecycle actions while it runs (R-DEXZZ: a pending
    /// request refuses "another lifecycle action, New terminal or Clone on that session"). Not supersedable: each press
    /// opens one shell.
    TabOpen,
    /// Closing one terminal tab (`DELETE /api/sessions/{id}/tabs/{tab}`), on that tab's own key ([`OpKey::tab`]), so
    /// sibling tabs close side by side and a close holds none of the session's lifecycle actions. Not supersedable.
    TabClose,
    /// The host menu's Retry (`POST /api/hosts/{id}/retry`), under the host's key: the helm drops the host's
    /// connection and tries it again now, or starts a fresh connection actor for a retired entry (`hosts::remedies`).
    /// Answered at once, with the outcome in the pushed host list. Not supersedable. It changes no registry entry.
    RetryHost,
    /// The host menu's Adopt (`POST /api/hosts/{id}/adopt`), under the host's key, naming the identity the menu
    /// showed: the helm records that identity for the entry, resets the host's five permissions to asking, clears an
    /// ordinary SSH host's own credential choices, and connects again (`hosts::remedies`). Not supersedable. It
    /// changes the registry's entry for the host.
    AdoptHost,
    /// Confirm management of a host. Add host registers the discovered
    /// entry. A frozen row only asks its existing connection to retry.
    TakeOverHost { registers: bool },
    /// The session's Pin to top or Unpin (`PUT /api/sessions/{id}/pin`), from its row's menu (`session_list::pins`),
    /// on the session's own key like Mark read, so its other actions are unavailable while it runs. Not supersedable.
    Pin,
    /// Write the session's shared mute, or end it and mark its current work seen.
    Mute,
    /// The session's Move up or Move down among the pins (`PUT /api/sessions/{id}/pin-order`), from its row's menu, on
    /// the session's own key. Apart from [`Work::Pin`] because the old app named the two refusals differently ("Pin:"
    /// and "Move pin:"). Not supersedable: each press names the neighbor it was drawn with.
    MovePin,
    /// Write membership or a group's attributes and order. Membership uses
    /// the session key. A header write uses its own group key.
    SessionGroup,
    /// The Suspend of an environment session's host (`POST /api/hosts/{id}/suspend`). A session's Suspend, from its
    /// row menu or header, runs on the session's own key, so its other lifecycle actions wait for it as the old app's
    /// session claim made them wait (`session_list::environment`); the Hosts panel's Suspend runs on the host's key
    /// (`OpKey::host`). The two surfaces hold separate requests, as in the old app, and the helm's provisioning lock
    /// answers an overlap as busy. Not supersedable. It changes no registry entry: R-0762X says Suspend and Resume are
    /// not changes to the host registry, so host changes and launches elsewhere go on beside it.
    /// A bulk Suspend runs on the first marked session's key and holds the other targets on that host.
    Suspend,
    /// The Resume of an environment session's host, or of an ordinary host a session's card offers to resume
    /// (`POST /api/hosts/{id}/resume`). A session's runs on the session's own key and the Hosts panel's on the host's
    /// key. Bulk Resume holds the same keys as bulk Suspend. Not supersedable.
    Resume,
    /// Stop and suspend runs the selected Stops and at most one Suspend as one helm operation. The single-session
    /// route uses that session's key. The grouped host route runs on the first session's key and holds the others
    /// until the reply. Neither creates a session or changes a registry entry. Not supersedable.
    StopAndSuspend,
    /// The user's Delete of a session in a disposable environment (`DELETE /api/sessions/{id}` with
    /// `delete_environment_session` or `delete_sandbox`, `session_list::environment_delete`), on the session's own
    /// key, so its other actions wait for it as they wait for an ordinary Delete. Not supersedable: each answer of its
    /// question sends one. Both warnings cover every tab. For a directly integrated agent showing Error, only the
    /// session Delete request carries the displayed run (R-5939G, R-P529B). The whole-environment lane destroys
    /// the environment through host removal's path, but it creates no session and adds or replaces no registry entry,
    /// and the old app put neither lane through the launch and registry exclusion.
    EnvironmentDelete,
    /// Settings → Export & import's confirmed configuration import (`POST /api/config/import`), in flight on the one
    /// import key ([`OpKey::config_import`]) for as long as the request is out. The request travels through the
    /// helm client's file transfer, not as a helm command, so it goes through [`Operations::run`], whose task the
    /// store owns: the key is freed when the transfer settles, whether or not Settings is still open. Not
    /// supersedable: the answer authorizes one inspected file, and while one import is out the page offers no second
    /// and the store refuses another on the key.
    ///
    /// It changes the host registry: the import replaces every remote SSH host, so while it is out the launcher
    /// refuses a launch, and it in turn is refused while a launch is out (R-0762X). It creates no session.
    ImportConfig,
    /// The confirmed **Forget this host** (`POST /api/hosts/{id}/forget`), under the host's key: the helm drops a
    /// container host whose machine cannot be cleaned up, with every container and recipe image recorded there
    /// (`hosts::forget`). Not supersedable: the answer covers one list. It changes the host registry as a removal does.
    /// It is unordered, unlike [`Work::RemoveHost`], because the helm first asks the machine once more, which can take
    /// seconds, and commands for other hosts must not wait for that (R-AHFM9).
    ForgetHost,
}

/// The two halves of R-0762X, "Launches and host-registry changes exclude each other". Each side refuses
/// its own action, with a reason, while the other side's work is in flight anywhere in the store (one of these methods
/// passed to [`Operations::any_in_flight`]); there is no shared lock (decided by the migration's orchestrator,
/// 2026-11-14).
///
/// Both sets live here, rather than as a match in each area that refuses, because they are one cross-area fact: two
/// hand-kept copies drift apart when a new kind of work arrives. Areas ask these methods whether work creates a session
/// or changes the host registry, rather than keeping their own match over kinds of work for either. Other questions
/// about work are not these sets and keep their own matches (the session list's check for a Delete in flight, a row's
/// wording per kind of work).
///
/// Both matches are exhaustive, so a new [`Work`] variant decides both in the same change that adds it. They keep one
/// arm per line so that a new variant's arms are pure additions, which the file's `append-only` extension rule admits
/// (`docs/gpui/foundation-ownership.md`); grouped arms (`A | B => false`) would turn each addition into a changed line,
/// which that rule does not admit. A PR that adds a variant pins its two answers in its own area's tests:
/// `operations_tests.rs` is not an extension point, and its table covers only the kinds of work that existed when
/// these methods were added.
impl Work {
    /// Which operations advance the session's ending count for R-8E0C9. A plain Suspend and a Restart don't count.
    fn ends_session(self) -> bool {
        match self {
            Self::Stop
            | Self::StopAndSuspend
            | Self::Delete(_)
            | Self::EnvironmentDelete
            | Self::Replace => true,
            Self::Restart
            | Self::Rename
            | Self::TabOpen
            | Self::TabClose
            | Self::Save
            | Self::DeleteRecipe
            | Self::Seen { .. }
            | Self::Probe
            | Self::Setup
            | Self::TunnelOpen
            | Self::TunnelClose
            | Self::Launch
            | Self::RemoveHost
            | Self::Answer
            | Self::UpdateHost
            | Self::SendFeedback
            | Self::TrashDelete
            | Self::EnableLingering
            | Self::DismissHostWarning
            | Self::UninstallHost
            | Self::RetryHost
            | Self::AdoptHost
            | Self::TakeOverHost { .. }
            | Self::Pin
            | Self::Mute
            | Self::MovePin
            | Self::SessionGroup
            | Self::Suspend
            | Self::Resume
            | Self::ImportConfig
            | Self::ForgetHost => false,
        }
    }

    /// Which actions can leave a waiting line on an existing session (R-0AM7N).
    /// A launch has no row yet. The launcher handles its timeout on the form.
    fn late_action(self) -> Option<LateAction> {
        match self {
            Self::Stop => Some(LateAction::Stop),
            Self::Restart => Some(LateAction::Restart),
            Self::Rename => Some(LateAction::Rename),
            Self::Delete(_) => Some(LateAction::Delete),
            Self::Replace => Some(LateAction::Replace),
            Self::TabOpen => Some(LateAction::OpenTab),
            Self::TabClose => Some(LateAction::CloseTab),
            Self::Save
            | Self::DeleteRecipe
            | Self::Seen { .. }
            | Self::Probe
            | Self::Setup
            | Self::TunnelOpen
            | Self::TunnelClose
            | Self::Launch
            | Self::RemoveHost
            | Self::Answer
            | Self::UpdateHost
            | Self::SendFeedback
            | Self::TrashDelete
            | Self::EnableLingering
            | Self::DismissHostWarning
            | Self::UninstallHost
            | Self::RetryHost
            | Self::AdoptHost
            | Self::TakeOverHost { .. }
            | Self::Pin
            | Self::Mute
            | Self::MovePin
            | Self::SessionGroup
            | Self::Suspend
            | Self::Resume
            | Self::StopAndSuspend
            | Self::EnvironmentDelete
            | Self::ImportConfig
            | Self::ForgetHost => None,
        }
    }

    /// Use the unordered lane only when this command can run before earlier unanswered commands and after
    /// later commands. Any effects that need to precede another command, or are needed from an earlier command,
    /// must be fenced by this operation's own key.
    fn lane(self) -> Lane {
        match self {
            Work::Rename => Lane::Ordered,
            Work::Delete(_) => Lane::Unordered,
            Work::Save => Lane::Ordered,
            Work::DeleteRecipe => Lane::Ordered,
            Work::Stop => Lane::Unordered,
            Work::Replace => Lane::Ordered,
            Work::Seen { .. } => Lane::Ordered,
            Work::Restart => Lane::Ordered,
            Work::Probe => Lane::Unordered,
            Work::Setup => Lane::Ordered,
            Work::TunnelOpen => Lane::Ordered,
            Work::TunnelClose => Lane::Ordered,
            Work::Launch => Lane::Ordered,
            Work::RemoveHost => Lane::Ordered,
            Work::Answer => Lane::Ordered,
            Work::UpdateHost => Lane::Unordered,
            Work::SendFeedback => Lane::Ordered,
            Work::TrashDelete => Lane::Unordered,
            Work::EnableLingering | Work::DismissHostWarning => Lane::Unordered,
            Work::UninstallHost => Lane::Unordered,
            Work::TabOpen => Lane::Ordered,
            Work::TabClose => Lane::Ordered,
            Work::RetryHost => Lane::Unordered,
            Work::AdoptHost => Lane::Ordered,
            Work::TakeOverHost { .. } => Lane::Ordered,
            Work::Pin => Lane::Ordered,
            Work::Mute => Lane::Ordered,
            Work::MovePin => Lane::Ordered,
            Work::SessionGroup => Lane::Ordered,
            Work::Suspend => Lane::Unordered,
            Work::Resume => Lane::Unordered,
            Work::StopAndSuspend => Lane::Unordered,
            Work::EnvironmentDelete => Lane::Unordered,
            Work::ImportConfig => Lane::Ordered,
            Work::ForgetHost => Lane::Unordered,
        }
    }

    /// Whether this work creates a session on a host: what "a launch in flight" means to the host registry's side
    /// (`hosts::launch_in_flight`), which refuses Add host, a new host's setup, a host's Re-run, removal, Update and
    /// Uninstall, and a host's destination save while one is out. The launcher's New and Clone create one, and so do
    /// a session's Restart and Replace, which run as their source session's work rather than as [`Work::Launch`]. An
    /// answer to an agent's approval card does not, even when it allows a launch: the helm runs what was approved
    /// (decided by the migration's orchestrator, 2026-11-14).
    pub fn creates_a_session(self) -> bool {
        match self {
            Work::Rename => false,
            Work::Delete(_) => false,
            Work::Save => false,
            Work::DeleteRecipe => false,
            Work::Stop => false,
            Work::Replace => true,
            Work::Seen { .. } => false,
            Work::Restart => true,
            Work::Probe => false,
            Work::Setup => false,
            Work::TunnelOpen => false,
            Work::TunnelClose => false,
            Work::Launch => true,
            Work::RemoveHost => false,
            Work::Answer => false,
            Work::UpdateHost => false,
            Work::SendFeedback => false,
            Work::TrashDelete => false,
            Work::EnableLingering | Work::DismissHostWarning => false,
            Work::UninstallHost => false,
            Work::TabOpen => false,
            Work::TabClose => false,
            Work::RetryHost => false,
            Work::AdoptHost => false,
            Work::TakeOverHost { .. } => false,
            Work::Pin => false,
            Work::Mute => false,
            Work::MovePin => false,
            Work::SessionGroup => false,
            Work::Suspend => false,
            Work::Resume => false,
            Work::StopAndSuspend => false,
            Work::EnvironmentDelete => false,
            Work::ImportConfig => false,
            Work::ForgetHost => false,
        }
    }

    /// Whether this work changes the host registry: what "host registry work in flight" means to the launcher, which
    /// refuses a launch while one is out. A probe registers a supervisor that answers, a setup
    /// registers its new host, and a Remove forgets one. A host's destination save is not on the list: launches do not
    /// refuse during it, though it refuses during a launch (decided by the migration's orchestrator, 2026-11-14). It is
    /// [`Work::Save`] anyway, one kind for every editor's save.
    /// A host's Update counts too: it replaces the host's installation, and the orchestrator's set names it.
    pub fn changes_host_registry(self) -> bool {
        match self {
            Work::Rename => false,
            Work::Delete(_) => false,
            Work::Save => false,
            Work::DeleteRecipe => false,
            Work::Stop => false,
            Work::Replace => false,
            Work::Seen { .. } => false,
            Work::Restart => false,
            Work::Probe => true,
            Work::Setup => true,
            Work::TunnelOpen => false,
            Work::TunnelClose => false,
            Work::Launch => false,
            Work::RemoveHost => true,
            Work::Answer => false,
            Work::UpdateHost => true,
            Work::SendFeedback => false,
            Work::TrashDelete => false,
            Work::EnableLingering | Work::DismissHostWarning => false,
            Work::UninstallHost => true,
            Work::TabOpen => false,
            Work::TabClose => false,
            Work::RetryHost => false,
            Work::AdoptHost => true,
            Work::TakeOverHost { registers } => registers,
            Work::Pin => false,
            Work::Mute => false,
            Work::MovePin => false,
            Work::SessionGroup => false,
            Work::Suspend => false,
            Work::Resume => false,
            Work::StopAndSuspend => false,
            Work::EnvironmentDelete => false,
            Work::ImportConfig => true,
            Work::ForgetHost => true,
        }
    }
}

/// What a piece of work acts on: the key the store files it under, one request at a time per key. Opaque, and built
/// only by its constructors, so two kinds of thing can never share a key by accident (a host and a session whose ids
/// happen to be equal stay independent), and code that holds one cannot read an id back out of it to act on.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OpKey(Key);

/// The kinds of thing work acts on. Private: [`OpKey`]'s constructors are the only way to make one.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Key {
    Session(String),
    SessionGroup(i64),
    NewSessionGroup,
    Host(String),
    Template(String),
    Preferences,
    /// Numbered by [`next_number`], so no two launches share a key.
    Launch(u64),
    /// Numbered the same way.
    HostAdd(u64),
    /// A session's tunnels, by the session's id: apart from the session's own key, so opening or closing a tunnel never
    /// makes the session's lifecycle actions busy.
    Tunnels(String),
    /// An agent's approval request, by the id the helm gave it.
    Approval(String),
    /// The Send feedback dialog's one submission at a time ([`OpKey::feedback`]).
    Feedback,
    /// A host's trash, by the host's registry id: apart from the host's own key, so a trash delete never blocks the
    /// host's other operations (R-1BFZ9: "Trash deletes do not block other actions").
    Trash(String),
    /// A container host's lingering, by the host's registry id: apart from the host's own key, so turning it on never
    /// makes anything else about the host busy (R-RY5HT).
    Lingering(String),
    /// Display only. No work runs on this key.
    LingeringMismatch(String),
    DismissHostWarning(String),
    /// A named credential of the helm's catalog, by its name, which the helm never changes after creation.
    Credential(String),
    /// Serializes register, edit and delete on the same custom-agent ID.
    CustomAgent(String),
    /// One terminal tab of a session, by the session's id and the tab's: apart from the session's own key and from its
    /// sibling tabs', so a tab closes beside the others and never makes the session's lifecycle actions busy.
    Tab(String, String),
    /// A recipe of the helm's shared catalog, by its name, which the helm never changes after creation.
    Recipe(String),
    /// Settings → Export & import's one configuration import at a time ([`OpKey::config_import`]).
    ConfigImport,
}

impl OpKey {
    /// A session, by the id the helm serves it under.
    pub fn session(id: &str) -> OpKey {
        OpKey(Key::Session(id.to_owned()))
    }

    /// Serialize writes to one shared group without blocking another group.
    pub(crate) fn session_group(id: i64) -> OpKey {
        OpKey(Key::SessionGroup(id))
    }

    /// The New group dialog shares one key because only one can be open.
    pub(crate) fn new_session_group() -> OpKey {
        OpKey(Key::NewSessionGroup)
    }

    /// A host, by its registry id.
    pub fn host(id: &str) -> OpKey {
        OpKey(Key::Host(id.to_owned()))
    }

    /// A template, by its name.
    pub fn template(name: &str) -> OpKey {
        OpKey(Key::Template(name.to_owned()))
    }

    /// The preferences, which the helm keeps as one entry.
    pub fn preferences() -> OpKey {
        OpKey(Key::Preferences)
    }

    /// A fresh key for a launch, sent before any session exists for it. Every call gives a key no other call in this
    /// run of the app gives, so a launch never shares its key with an earlier one the helm may still be working on,
    /// or with a stale key a view held across a reset. Keep the key for as long as the launch's busy state or refusal is
    /// shown.
    pub fn new_launch() -> OpKey {
        OpKey(Key::Launch(next_number()))
    }

    /// A fresh key for adding a host, sent before the host has a registry id: it gets one when the helm registers it,
    /// which is when it accepts the setup (202), or straight away when the probe finds the host already set up (200).
    /// Fresh in the same way as [`OpKey::new_launch`]'s.
    pub fn new_host_add() -> OpKey {
        OpKey(Key::HostAdd(next_number()))
    }

    /// The tunnels of a session, by the id the helm serves the session under: one key for all of them, so one tunnel
    /// action runs at a time per session ([`Work::TunnelOpen`], [`Work::TunnelClose`]). Distinct from
    /// [`OpKey::session`], whose busy state is the session's lifecycle actions'.
    pub fn tunnels(session: &str) -> OpKey {
        OpKey(Key::Tunnels(session.to_owned()))
    }

    /// An agent's approval request, by the id the helm gave it: one answer at a time per request, and its refusal kept
    /// for the request's card to show.
    pub fn approval(id: &str) -> OpKey {
        OpKey(Key::Approval(id.to_owned()))
    }

    /// The one feedback send: the Send feedback dialog's submission (`crate::feedback`). One key for every send,
    /// because the dialog is modal and stays open while its send is out, so there is never a second one to keep apart.
    pub fn feedback() -> OpKey {
        OpKey(Key::Feedback)
    }
    /// The trash of a host, by its registry id: one key per host, so one trash delete runs at a time per host
    /// ([`Work::TrashDelete`]). Distinct from [`OpKey::host`], whose busy state is the host's registry operations'.
    pub fn trash(host: &str) -> OpKey {
        OpKey(Key::Trash(host.to_owned()))
    }

    /// One request key per container host, by its registry id, so the buttons in
    /// Settings and the launcher share one request and its result ([`Work::EnableLingering`]).
    /// Distinct from [`OpKey::host`], whose busy state is the host's registry operations'.
    pub(crate) fn lingering(host: &str) -> OpKey {
        OpKey(Key::Lingering(host.to_owned()))
    }

    /// Both surfaces keep the last identity refusal here until another check finishes (R-8A4M7).
    pub(crate) fn lingering_mismatch(host: &str) -> OpKey {
        OpKey(Key::LingeringMismatch(host.to_owned()))
    }

    /// A dismissal may fail independently of another action on this host.
    pub(crate) fn dismiss_host_warning(host: &str) -> OpKey {
        OpKey(Key::DismissHostWarning(host.to_owned()))
    }

    /// A named credential of the helm's catalog, by its name: the key names the resource a save acts on (its creation,
    /// the replacement of its secret, its deletion), one at a time, as a host's or a template's key does. A credential
    /// not created yet takes the key of the name it is being created under, which the helm keeps unique across kinds.
    pub fn credential(name: &str) -> OpKey {
        OpKey(Key::Credential(name.to_owned()))
    }

    pub(crate) fn custom_agent(id: &str) -> OpKey {
        OpKey(Key::CustomAgent(id.to_owned()))
    }

    /// One terminal tab of a session, by the id the helm serves the session under and the tab's id
    /// ([`Work::TabClose`]).
    pub fn tab(session: &str, tab: &str) -> OpKey {
        OpKey(Key::Tab(session.to_owned(), tab.to_owned()))
    }

    /// A recipe of the helm's shared catalog, by its name: the key names the recipe the work acts on (a snapshot build
    /// asked from its row; later its editor's saves and Delete), one request at a time, as a credential's key does, and
    /// nothing on it is supersedable. A recipe not created yet takes the key of the name it is being created under,
    /// which the helm keeps unique.
    ///
    /// The key is shared, and so is its one refusal record. The snapshot build uses it from both places that offer one,
    /// Settings → Recipes and the launcher's New sandbox (`settings/recipes/build.rs`), and each draws any refusal
    /// recorded on it as the last build's, under the recipe. The editor's saves and Delete share it too. So the
    /// editor must forget each refusal it shows itself ([`Operations::forget`]), or a refused save would show under the
    /// row as a build refusal once the editor closes.
    ///
    /// Forgetting does not cover every refusal. One that lands after the user left the editor opens nothing, so by
    /// [`Operations::forget`]'s rule it stays on the key, and the row draws it under the build button; the first push
    /// of the catalog that shows the recipe building then drops whatever refusal the key holds
    /// (`settings/recipes/build.rs`, `settle_refusals`). The editor decides knowingly whether that is right for its refusals, or tells them apart by
    /// [`Failure::work`] after giving builds a kind of work of their own.
    ///
    /// The rule above, made precise: each Rebuild at one of the recipe's container places shares the key and its
    /// refusal record with the snapshot build, so the row draws a refused Rebuild in the same place, and a refusal is
    /// dropped by the first push that shows one of the recipe's sources start building, its snapshot or one of its
    /// container places, not by every push that shows it building: a refusal that lands while a source already builds
    /// stays while that source goes on. An import that may have replaced the configuration clears settled refusals
    /// independently of build activity because the same name may now refer to a different recipe.
    pub fn recipe(name: &str) -> OpKey {
        OpKey(Key::Recipe(name.to_owned()))
    }

    /// The one configuration import: Settings → Export & import's confirmed import ([`Work::ImportConfig`]). One key
    /// for every import, because the helm runs one import at a time anyway and the Settings section that starts it is
    /// the only place an import comes from. The key exists so the import shows as host-registry work to the launcher
    /// and the Hosts panel (R-0762X); nothing draws a refusal from it, since the import's question shows its own.
    pub(crate) fn config_import() -> OpKey {
        OpKey(Key::ConfigImport)
    }
}

/// The next number for a fresh key. One counter for the whole app rather than one per UI session's store: a view can
/// hold a key across a reset, and a number restarted with the new store would hand that view's key to someone else's
/// work. Relaxed ordering is enough, since all that matters is that no two calls get the same number.
fn next_number() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// One command to the helm, with the work it does and how a refusal without words names it. Built where its feature
/// lives, keeping today's API semantics for its route; nothing here knows any route.
#[derive(Clone, PartialEq)]
pub struct Command {
    work: Work,
    method: Method,
    path: ApiPath,
    body: Option<Value>,
    /// The command as a refusal without words names it: the method and route with any internal id hidden, as the old
    /// app's `api::diagnostic_url` hid a session's. Such an id (a host's uuid, a session's own id) is long and
    /// meaningless to the user.
    shown: String,
}

impl std::fmt::Debug for Command {
    /// Keep routing and operation context available for diagnostics. The same command can carry a credential body.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Command")
            .field("work", &self.work)
            .field("method", &self.method)
            .field("path", &self.path)
            .field("shown", &self.shown)
            .finish_non_exhaustive()
    }
}

impl Command {
    /// A command doing `work`: `method` on `path` with `body`, and `shown` as a refusal without words names it (the
    /// method and route, with any internal id hidden, as `POST /api/sessions/[session]/rename`).
    ///
    /// A route that answers 202 (accepted long work, such as host setup or a confirmed Update) settles as
    /// [`Outcome::Accepted`], never as done: its result arrives later in the helm's pushed state. A setup sign-in that
    /// waits for the user answers 202 as well; see there.
    pub fn new(
        work: Work,
        method: Method,
        path: ApiPath,
        body: Option<Value>,
        shown: impl Into<String>,
    ) -> Command {
        Command {
            work,
            method,
            path,
            body,
            shown: shown.into(),
        }
    }

    /// The work this command does, as [`Operations::in_flight`] reports it while the command runs.
    pub fn work(&self) -> Work {
        self.work
    }

    /// The route the command goes to, query included: what a feature's tests check its own commands by.
    pub fn path(&self) -> &ApiPath {
        &self.path
    }
}

#[cfg(test)]
mod command_tests {
    use super::*;

    /// A GUI command can carry secrets before it reaches the channel. Debug output keeps the operation and route
    /// useful for diagnosing a failed save without disclosing any request body fields.
    #[test]
    fn command_debug_omits_the_request_body() {
        let command = Command::new(
            Work::Save,
            Method::Post,
            ApiPath::api(&["credentials"]).unwrap(),
            Some(serde_json::json!({ "token": "sample-private-token" })),
            "POST /api/credentials",
        );
        let debug = format!("{command:?}");
        assert!(debug.contains("work: Save") && debug.contains("/api/credentials"));
        assert!(!debug.contains("sample-private-token") && !debug.contains("body:"));
    }
}

/// How the helm answered an operation's command.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// The helm did it, and the store already shows the effects (the channel orders a reply after the changes it
    /// caused). The body is the route's own reply (the renamed session, a Delete's outcome with its notice). Every 2xx
    /// but 202.
    Done(Option<Value>),
    /// The helm accepted long work it carries on with (202): the key is no longer busy and nothing failed, but success
    /// is not implied, and no per-operation result is kept here. For host setup, a confirmed Update and a confirmed
    /// Uninstall, the progress and result arrive in the hosts' pushed progress, which is where a feature shows them;
    /// a route whose result is not pushed (a recipe build) needs its own way to learn it. The body is the route's own
    /// reply (`{host_id, run_id}` for the host routes).
    ///
    /// A pending setup sign-in is the exception (R-JXQ38). It answers 202 too, but the helm has planned and saved
    /// nothing: the feature repeats the request once the sign-in succeeded, and cancels the sign-in when the user gives
    /// up.
    Accepted(Option<Value>),
    /// The helm refused: every reply that is not a 2xx. A host timeout is a refusal too (504), though the work goes on
    /// behind it, which a feature tells from the status ([`Refusal`]).
    Refused(Refusal),
}

/// A refusal as its completion receives it: the words to show, and what a feature branches on beside them.
///
/// The words alone used to be all a refusal carried, which left a feature that must answer a refusal (ask the YOLO
/// question, wait for a busy host, keep a launch's draft after a timeout) matching prose that the helm writes for
/// people and that can quote a supervisor verbatim. The status and markers reach the completion unchanged,
/// even when the store uses them to recognize a waiting line (R-4NHYT).
#[derive(Clone, Debug, PartialEq)]
pub struct Refusal {
    /// The helm's words can quote a supervisor. For an ID conflict this is
    /// fixed fallback text without host values, so no name can be mistaken
    /// for a folder error when the launcher checks the words.
    pub words: HostText,
    /// Use these raw fields in place of `words`. The plain HTTP body already spells out
    /// the ID, so treating it as host output would escape the spelling a second time.
    pub(crate) duplicate_identity: Option<DuplicateIdentityRefusal>,
    /// The reply's HTTP status: never a 2xx.
    pub status: u16,
    /// The helm-only markers the reply carried, in [`HelmMarker::ALL`]'s order: facts only the helm's own code
    /// states, never a host's text. Usually empty.
    pub markers: Vec<HelmMarker>,
}

impl Refusal {
    /// Only the helm's own deadline leaves an answer outstanding. A supervisor timeout is final (R-JEEEJ).
    pub(crate) fn waiting_for_host(&self) -> bool {
        self.status == 504 && self.has(HelmMarker::HostReplyBound)
    }

    /// Whether the reply carried `marker`.
    pub fn has(&self, marker: HelmMarker) -> bool {
        self.markers.contains(&marker)
    }
}

impl Outcome {
    /// Classify a reply to the command shown as `shown`. A refusal with no words says which command got which status,
    /// as the old app's `api::refusal_text` did. Those words are the app's own and name no host value, but they still
    /// travel as host text: a refusal is one type wherever its words came from, and escaping the app's words changes
    /// nothing.
    fn from_reply(reply: Reply, shown: &str) -> Outcome {
        match reply.status {
            202 => Outcome::Accepted(reply.body),
            200..=299 => Outcome::Done(reply.body),
            status => Outcome::Refused(Refusal {
                words: if reply.duplicate_identity.is_some() {
                    HostText::from_host(
                        "Farhelm ID conflict. Check the Hosts panel in the main window.",
                    )
                } else {
                    refusal_words(reply.body, status, shown)
                },
                duplicate_identity: reply.duplicate_identity,
                status,
                markers: reply.markers,
            }),
        }
    }
}

/// Trim only ASCII padding. A trailing Unicode line separator still needs escaping (R-07RYQ),
/// but a reply made entirely of ordinary spaces would leave the user with a blank error.
/// Use the helm's own words (a plain string or the JSON it sent), or, when it sent none, which
/// command got which status, as the old app's `api::refusal_text` did. One wording for operations and for commands
/// without a key ([`send`], [`read`]) alike.
fn refusal_words(body: Option<Value>, status: u16, shown: &str) -> HostText {
    let words = match body {
        Some(Value::String(text)) => text.trim_ascii().to_owned(),
        Some(other) => other.to_string(),
        None => String::new(),
    };
    if farhelm_proto::text::blank_placeholder(&words).is_some() {
        HostText::from_host(format!("{shown}: {status}"))
    } else {
        HostText::from_host(words)
    }
}

// ---- Commands without a key: writes nobody shows, and reads ----------------------------------------------------------

/// Send `method` on `path` with `body` through the live UI session, as no operation, and hand `then` the body of the
/// helm's answer, or why there is none, worded for the user. Returns whether it was sent: `false` while there is no UI
/// session (before the first connect, or between a reset and the next), and then `then` never runs.
///
/// For a command that is not work on a key: nothing draws it busy, nothing competing is refused while it runs, and
/// the store records no refusal for it (a remembered preference, the automatic seen mark, the host rail's session
/// query). The caller decides what, if anything, to show from `then`: one write only logs a failure, the rail shows
/// its refusal, the sidebar's width write ends the hold that keeps its width on screen. Work that needs a busy state
/// or a refusal kept on its subject until the next try is an operation on a key instead ([`Operations::start`]), and
/// a read of what the helm does not push is [`read`].
///
/// `shown` names the command in a refusal without words, as [`Command::new`]'s does (`PUT /api/preferences`, with any
/// internal id hidden). A refusal is worded exactly as an operation's ([`Outcome::Refused`]). Every 2xx counts as an
/// answer, a 202 included, since nothing here waits for long work's result, and the answer is the reply's body as sent
/// (`None` for a reply without one). A command the channel lost says so, though that cannot arrive in practice: the
/// reset that follows drops the wait first.
///
/// `then` runs on its own, after the UI session's update that received the reply has returned, so it may read the
/// store, start an operation or send again; called inside that update, any of those would update or read the UI
/// session again and panic. It is told nothing about whether the user moved on: a caller that may move focus or open
/// something takes its own [`Mark`] when it sends and asks [`focus::has_moved_on`] when the answer comes.
///
/// The wait belongs to the UI session: a reset retires it and drops the wait, so `then` never runs for a command sent
/// before a reset. Nothing holds the caller: `then` should hold its view weakly, so that a reply after the view closed
/// reaches nobody.
pub fn send(
    method: Method,
    path: ApiPath,
    body: Option<Value>,
    shown: impl Into<String>,
    cx: &mut App,
    then: impl FnOnce(Result<Option<Value>, HostText>, &mut App) + 'static,
) -> bool {
    send_in_lane(Lane::Ordered, method, path, body, shown, cx, then)
}

/// [`send`] for a caller that must tell a refusal from an unknown outcome.
pub(crate) fn send_judged(
    method: Method,
    path: ApiPath,
    body: Option<Value>,
    shown: impl Into<String>,
    cx: &mut App,
    then: impl FnOnce(Result<Option<Value>, SendFailure>, &mut App) + 'static,
) -> bool {
    send_judged_in_lane(Lane::Ordered, method, path, body, shown, cx, then)
}

/// Why a keyless command didn't succeed. A lost command has no reply, so it has no status either. What a status says
/// about the outcome depends on the route, so the caller decides that.
#[derive(Clone, Debug)]
pub(crate) struct SendFailure {
    pub(crate) words: HostText,
    /// A keyless caller draws the same raw values as a keyed operation ([`Refusal::duplicate_identity`]). Boxed
    /// because this rare case would otherwise make every [`Result`] that can fail this way larger.
    pub(crate) duplicate_identity: Option<Box<DuplicateIdentityRefusal>>,
    pub(crate) status: Option<u16>,
}

impl From<HostText> for SendFailure {
    /// A local error has neither a refusal status nor a helm-supplied identity.
    fn from(words: HostText) -> Self {
        Self {
            words,
            status: None,
            duplicate_identity: None,
        }
    }
}

/// Send a keyless command that can run independently of other requests. The Checkout Trash read uses its
/// own serial to discard an answer overtaken by a later read. Reset and refusal handling are the same as [`send`].
pub(crate) fn send_unordered(
    method: Method,
    path: ApiPath,
    body: Option<Value>,
    shown: impl Into<String>,
    cx: &mut App,
    then: impl FnOnce(Result<Option<Value>, HostText>, &mut App) + 'static,
) -> bool {
    send_in_lane(Lane::Unordered, method, path, body, shown, cx, then)
}

/// [`send_judged_in_lane`] for a caller that only needs a failure's words.
fn send_in_lane(
    lane: Lane,
    method: Method,
    path: ApiPath,
    body: Option<Value>,
    shown: impl Into<String>,
    cx: &mut App,
    then: impl FnOnce(Result<Option<Value>, HostText>, &mut App) + 'static,
) -> bool {
    send_judged_in_lane(lane, method, path, body, shown, cx, |result, cx| {
        then(result.map_err(|failure| failure.words), cx)
    })
}

/// Keep both lanes' keyless callbacks within the current UI session and out of its reply update.
/// Use this for independent requests whose caller also needs the status or structured reason.
pub(crate) fn send_judged_in_lane(
    lane: Lane,
    method: Method,
    path: ApiPath,
    body: Option<Value>,
    shown: impl Into<String>,
    cx: &mut App,
    then: impl FnOnce(Result<Option<Value>, SendFailure>, &mut App) + 'static,
) -> bool {
    let Some(current) = crate::session::connection(cx).and_then(|c| c.read(cx).session().cloned())
    else {
        return false;
    };
    let shown = shown.into();
    current.update(cx, |current, cx| {
        current.command(lane, method, path, body, cx, move |_, result, cx| {
            let answered = answer(result, &shown);
            cx.defer(move |cx| then(answered, cx));
        });
    });
    true
}

/// What the reply to the command shown as `shown` says, as [`send_judged`] hands it on: the body of any 2xx, or the
/// refusal in the store's words. Share the operation's reply classification and keep command errors here because they
/// arrive without a reply.
///
/// A [`SendFailure`] carries less than an operation's [`Refusal`]: what fails here is not always a reply (a lost
/// command, and for [`read`] a body that does not decode, have no status), and the refusals a feature answers rather
/// than shows (such as a YOLO launch to confirm, a busy host, an environment Delete nobody could ask, an uninstall plan
/// to replace with removal, a stale connection, a create that never started) are refusals of work on a key, which
/// settles through [`Operations::start`]. A keyless command whose caller must branch on a marker is a change here.
pub(crate) fn answer(
    result: Result<Reply, CommandError>,
    shown: &str,
) -> Result<Option<Value>, SendFailure> {
    let reply = result.map_err(|error| HostText::from_host(error.to_string()))?;
    match Outcome::from_reply(reply, shown) {
        Outcome::Done(body) | Outcome::Accepted(body) => Ok(body),
        Outcome::Refused(refusal) => Err(SendFailure {
            words: refusal.words,
            duplicate_identity: refusal.duplicate_identity.map(Box::new),
            status: Some(refusal.status),
        }),
    }
}

/// Read `path` with a plain GET through the live UI session, and hand `on_read` the reply decoded as `T`, or why there
/// is none, worded for the user. A [`send`] of the GET plus a decode, so everything [`send`] says about when it sends,
/// when its callback runs, a reset and a refusal's words holds here too. Returns whether it was sent.
///
/// Only for what the helm does not push. Pushed state (sessions, hosts, templates, the preferences) is read from the
/// store while drawing, never fetched: a fetched copy would go stale the moment the next push lands.
///
/// `shown` names the read in a refusal without words (`GET /api/sessions`, with any internal id hidden). A reply that
/// does not decode as `T`, or has no body, says so, naming `shown`.
pub fn read<T: DeserializeOwned + 'static>(
    path: ApiPath,
    shown: impl Into<String>,
    cx: &mut App,
    on_read: impl FnOnce(Result<T, HostText>, &mut App) + 'static,
) -> bool {
    read_in_lane(Lane::Ordered, path, shown, cx, on_read)
}

/// Read independently of ordered requests when the result needs no earlier
/// mutation to have finished, as with the host activity check for Suspend.
pub(crate) fn read_unordered<T: DeserializeOwned + 'static>(
    path: ApiPath,
    shown: impl Into<String>,
    cx: &mut App,
    on_read: impl FnOnce(Result<T, HostText>, &mut App) + 'static,
) -> bool {
    read_in_lane(Lane::Unordered, path, shown, cx, on_read)
}

/// Both lanes decode the same reply and keep the same reset and refusal behavior.
fn read_in_lane<T: DeserializeOwned + 'static>(
    lane: Lane,
    path: ApiPath,
    shown: impl Into<String>,
    cx: &mut App,
    on_read: impl FnOnce(Result<T, HostText>, &mut App) + 'static,
) -> bool {
    let shown = shown.into();
    let named = shown.clone();
    send_in_lane(
        lane,
        Method::Get,
        path,
        None,
        shown,
        cx,
        move |answer, cx| on_read(decode(answer, &named), cx),
    )
}

/// Decode a successful keyless reply without losing the raw ID or status of a refusal.
pub(crate) fn decode_judged<T: DeserializeOwned>(
    answer: Result<Option<Value>, SendFailure>,
    shown: &str,
) -> Result<T, SendFailure> {
    decode(Ok(answer?), shown).map_err(Into::into)
}

/// What [`send`]'s answer to the read shown as `shown` says, decoded as `T`: a refusal passes through as it is, and a
/// missing or misshapen body says so. Split from [`read`] so the wording is tested without a channel.
pub(crate) fn decode<T: DeserializeOwned>(
    answer: Result<Option<Value>, HostText>,
    shown: &str,
) -> Result<T, HostText> {
    match answer?.map(serde_json::from_value::<T>) {
        Some(Ok(value)) => Ok(value),
        Some(Err(error)) => Err(HostText::from_host(format!(
            "Couldn't read the helm's response to {shown}: {error}"
        ))),
        None => Err(HostText::from_host(format!(
            "The helm returned an empty response to {shown}"
        ))),
    }
}

/// What a completion is handed when its operation settles.
#[derive(Clone, Debug, PartialEq)]
pub struct Settled {
    pub outcome: Outcome,
    /// Whether the user has moved on since the operation started ([`focus::has_moved_on`]). When true, the completion
    /// moves no focus, opens no dialog and switches no session; its result shows where it belongs instead
    /// (R-V4P1S).
    ///
    /// A completion that closes its own subject still closes it. The Rename editor's rule, decided for the GPUI port:
    /// a successful save closes the editor whether or not the user moved on. A late success leaves a draft edited
    /// since submission open (R-XRY0V). Focus goes back to the editor's opener only if focus is still inside it.
    /// Otherwise it stays where the user put it (an agent approval card, say). The old app did the same (`on_rename_submit` at
    /// reference commit `24bc0580` returned focus only while the dialog owned it).
    pub user_moved_on: bool,
}

/// What the views of a subject show after its operation settles. The next operation on that key replaces this record.
#[derive(Clone, Debug, PartialEq)]
pub struct Failure {
    pub work: Work,
    pub message: HostText,
    /// Preserve the refusal's own ID and names across redraws, even if the Hosts list changes.
    pub(crate) duplicate_identity: Option<DuplicateIdentityRefusal>,
    /// A grouped Stop can leave both a host-wide explanation and this session's own cleanup notice. Keep the
    /// notice (or provider error) separate so the view can isolate its text from the explanation. Restart with
    /// uses the same isolation for the ID of a missing registration. Uninstall keeps its Remove
    /// advice here when SSH sign-in fails before the helm can supply a plan.
    pub(crate) detail: Option<HostText>,
    pub tone: Tone,
    /// The source chat's editor still needs the Replace wait after Dismiss (R-DEXZZ).
    /// Keep its settlement evidence in the same slot until a push or new work retires it.
    pub(crate) dismissed_wait: bool,
    /// A skip starts nothing. Keep its explanation beside a waiting line or host outcome
    /// so it goes away with the outcome and never changes its tone or remedy.
    pub(crate) bulk_skip: Option<String>,
    /// The hosts a refused recipe Delete listed, when no editor was left to list them. They stay a list, not words in
    /// [`Failure::message`], so the view can isolate each name and use the one Hosts shows. Empty for all other work.
    pub(crate) recipe_users: Vec<RecipeHost>,
    /// The name from the question whose permanent YOLO answer saved the host setting before Replace
    /// was refused or failed. The line then says so at its end, since the setting holds although nothing was replaced
    /// (R-Y0FQK). `None` for all other work.
    pub(crate) yolo_allowed_on: Option<HostSentence>,
    /// A lingering mismatch can outlive the warning itself. The next
    /// finished check after this one retires the mismatch on both surfaces.
    pub(crate) lingering_mismatch_at: Option<u64>,
    /// The undismissed warnings on the host when Dismiss failed. If the
    /// warning had already gone, Hosts shows the refusal for one visit.
    pub(crate) dismissal_warnings: Option<Vec<String>>,
}

/// The line's presentation and what a push must show to retire it. Environment outcomes follow the original
/// host even when a filter hides the session (R-QNYE5, R-CCZG5, R-1CJK0). Other waits follow the action (R-0AM7N).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Danger,
    ReplyBound(ReplyBound),
    /// A late cleanup warning or a skip naming the combined action. Neither is a
    /// failed Stop, so the usual Stop prefix would misidentify what happened.
    UnprefixedDanger,
    /// Stop succeeded but cleanup or suspension failed. The remedy acts on the host alone.
    RecoverSuspend {
        host: i64,
    },
    Notice {
        host: i64,
    },
}

impl Tone {
    /// A queued action may never start. These lines still follow host pushes while the key is held.
    fn host(self) -> Option<i64> {
        match self {
            Self::Notice { host } | Self::RecoverSuspend { host } => Some(host),
            Self::Danger | Self::UnprefixedDanger | Self::ReplyBound(_) => None,
        }
    }

    /// These outcomes can still change while a queued action waits its turn or is skipped.
    fn follows_pushes(self) -> bool {
        self.host().is_some() || matches!(self, Self::ReplyBound(_))
    }
}

/// The shared line uses the evidence sampled at dispatch (R-0AM7N). The Rename editor
/// also needs the channel command ID from the reply to distinguish repeated Saves (R-XRY0V).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplyBound {
    pub(crate) request: u64,
    pub(crate) action: LateAction,
    pub(crate) seen: Option<u64>,
    pub(crate) newest_notice: i64,
}

/// Only the baseline is known before dispatch. A late result can reach the store before the 504 does.
struct Baseline {
    action: LateAction,
    seen: Option<u64>,
    newest_notice: i64,
}

impl Baseline {
    /// Sample at send time, even for a request held since bulk confirmation. The filter may have changed since.
    fn capture(key: &OpKey, work: Work, cx: &App) -> Option<Self> {
        let (Key::Session(id) | Key::Tab(id, _)) = &key.0 else {
            return None;
        };
        let action = work.late_action()?;
        let store = crate::session::current_store(cx)?;
        let collections = store.read(cx).collections();
        Some(Self {
            action,
            seen: ReplyBound::success(collections, id, action),
            newest_notice: collections
                .ordered::<Notice>()
                .into_iter()
                .map(|notice| notice.id)
                .max()
                .unwrap_or_default(),
        })
    }
}

impl ReplyBound {
    /// An omitted number on a present row means zero. Without the row even that is unknown (R-CN3XF).
    pub(crate) fn success(collections: &Collections, id: &str, action: LateAction) -> Option<u64> {
        let row = collections.get::<SessionRow>(id)?;
        Some(row.late_successes.get(&action).copied().unwrap_or_default())
    }
}

/// Why [`Operations::start`] sent nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotStarted {
    /// The key already has this work in flight. Nothing is queued: the user acts again once it settles. A view that
    /// says so gives [`NotStarted::BUSY_REASON`] after its own lead-in.
    Busy(Work),
    /// A reset retired this store, or the window is inert and there is none.
    Retired,
    /// An id in the command's route cannot be a path segment (an empty session id, say). The helm never serves one,
    /// so this is a bug report, not a user-facing state.
    Path(PathError),
}

impl NotStarted {
    /// Why a press refused with [`NotStarted::Busy`] did nothing, wherever its key's subject is shown: the store's one
    /// wording for "another request on this key was still out", as [`Refusal::words`] is its one wording for the helm's
    /// refusals. An area shows it after a lead-in of its own that names what did not happen, such as "Not saved:" for a
    /// save or "Not started:" for a start ("Not started: another operation was in progress. Try again."), rather than
    /// wording its own reason. The store cannot supply the lead-in: [`NotStarted::Busy`] carries the work holding the
    /// key, not the one refused, and only the feature knows what the press was for.
    ///
    /// The shared reason is for a busy line that has no old-app wording to port. A line that ports the old app's words
    /// verbatim keeps them, since the migration ports the old app rather than rewording it: the terminal's "Another
    /// tunnel action is still waiting", for one, stays as the old app had it. The migration's orchestrator decided this
    /// on 2026-11-14.
    ///
    /// Ported from the old app's session row, whose exclusion is the closest to the store's rule (one request per key):
    /// "Stop: not started, another operation is in progress; try again" (`list/lifecycle.rs` at reference commit
    /// `24bc0580`), which also led with what the press was for. The reason is in the past tense because the line stays
    /// shown after the key frees (until something in the view clears or replaces it), where "is in progress" would go
    /// stale; the GPUI Settings line chose the same tense for the same reason. The split into an area's lead-in and
    /// this shared reason was decided by the migration's orchestrator on 2026-11-14, so that a refused save never reads
    /// as a start that did not happen.
    ///
    /// A plain string, not [`HostText`]: the words are the app's own and quote nothing a host wrote.
    pub const BUSY_REASON: &str = "another operation was in progress. Try again.";
}

/// One operation in flight: what it is, and the task that waits for its reply. Dropping the entry drops the task, and
/// with it the completion, but never the helm's work.
struct InFlight {
    work: Work,
    /// Only carried into the line if the helm replies that it is still waiting.
    baseline: Option<Baseline>,
    /// The task waiting for the request's reply, or `None` for a hold ([`Operations::hold`]): a key held for work
    /// that is not sent yet, with nothing to wait for. Read through [`InFlight::is_held`].
    _task: Option<Task<()>>,
    /// The detached setup check keeps its hold while Remove is on the wire. A refusal can leave the check asking.
    setup_sign_in: Option<Work>,
    /// A goal check holds the same key for the same work as a queued Restart. Only the batch is waiting its turn.
    bulk_queued: bool,
}

/// Holds share admission and release. Their owners differ in what the UI can offer or show while the key is busy.
enum Hold {
    Ordinary,
    Bulk,
    SetupSignIn,
}

impl InFlight {
    /// Whether this entry is a hold rather than a request on the wire: only a hold may be released
    /// ([`Operations::release`]), so a release can never drop a live request's entry.
    fn is_held(&self) -> bool {
        self._task.is_none()
    }
}

/// Who can still change the host's result line. Before any local command, a fresh UI session can
/// pick up a removal the helm is already reporting. Once we send Remove or Forget only its own
/// continuing reply can authorize a push to replace that work's result.
enum RemovalLine {
    Superseded,
    Following {
        request: String,
        /// An absent outcome can only withdraw a report we've already seen in the collection.
        observed: bool,
        /// A settings save withdraws the window notice but may leave
        /// its own failure beside this result. Neither replaces the other.
        advertised: bool,
        line: Box<Failure>,
    },
}

impl RemovalLine {
    /// A failure can beat the reply, or be the first thing a new UI
    /// session learns about an attempt. Show it without flashing progress.
    fn following(
        host: i64,
        request: String,
        work: Work,
        progress: HostText,
        reason: Option<&str>,
        observed: bool,
    ) -> Self {
        let (message, tone) = match reason {
            Some(reason) => (HostText::from_host(reason), Tone::Danger),
            None => (progress, Tone::Notice { host }),
        };
        Self::Following {
            request,
            observed,
            advertised: true,
            line: Box::new(Failure::line(work, message, None, tone)),
        }
    }
}

impl Failure {
    /// What Dismiss acts on. A pushed listing can supply a missing success baseline without
    /// redrawing the line. That doesn't change the request the user saw. A bulk skip or a
    /// change to the host's YOLO setting does change what the user would put away.
    /// Duplicate IDs have the same fallback text, so compare the fields the user saw too.
    pub(crate) fn same_line(&self, other: &Self) -> bool {
        self.work == other.work
            && self.message == other.message
            && self.duplicate_identity == other.duplicate_identity
            && self.detail == other.detail
            && self.dismissed_wait == other.dismissed_wait
            && self.bulk_skip == other.bulk_skip
            && self.yolo_allowed_on == other.yolo_allowed_on
            && match (self.tone, other.tone) {
                (Tone::ReplyBound(a), Tone::ReplyBound(b)) => {
                    a.request == b.request && a.action == b.action
                }
                (a, b) => a == b,
            }
    }

    /// An ordinary result has no command-specific remedy. Features can
    /// attach one after recording the line.
    fn line(work: Work, message: HostText, detail: Option<HostText>, tone: Tone) -> Self {
        Self {
            work,
            message,
            detail,
            tone,
            dismissed_wait: false,
            duplicate_identity: None,
            bulk_skip: None,
            recipe_users: Vec::new(),
            yolo_allowed_on: None,
            lingering_mismatch_at: None,
            dismissal_warnings: None,
        }
    }
}

/// Some actions can end a session but start before taking its key. Count them as soon as the user
/// commits to them, even if a later check or edit keeps the command from going out.
pub(crate) fn starting_session_end(session: &str, cx: &mut App) {
    if let Some(operations) = crate::session::current_operations(cx) {
        operations.update(cx, |operations, cx| {
            operations.record_ending(session);
            cx.notify();
        });
    }
}

/// The operation store of one UI session: the work in flight on each key, and the last refusal or partial result of
/// each.
///
/// Views read it while drawing, through [`crate::session::current_operations`], and keep no handle across draws, as
/// with the store. Every change notifies, so a row drawn busy redraws when its operation settles.
pub struct Operations {
    handle: ChannelHandle,
    in_flight: HashMap<OpKey, InFlight>,
    failures: HashMap<OpKey, Failure>,
    removals: HashMap<OpKey, RemovalLine>,
    recent_tab_closes: HashMap<OpKey, Instant>,
    ending_counts: HashMap<String, u64>,
    retired: bool,
}

impl Operations {
    /// An empty store sending through `handle`, made with its UI session.
    pub(crate) fn new(handle: ChannelHandle) -> Operations {
        Operations {
            handle,
            in_flight: HashMap::new(),
            failures: HashMap::new(),
            removals: HashMap::new(),
            recent_tab_closes: HashMap::new(),
            ending_counts: HashMap::new(),
            retired: false,
        }
    }

    /// A new tab compares this with the count at the press. GPUI can combine the notifications
    /// for a Stop and its refusal, so checking what's still in flight would miss the Stop.
    /// Only a change matters. A reservation and the command it lets through can both count.
    pub(crate) fn ending_count(&self, session: &str) -> u64 {
        self.ending_counts.get(session).copied().unwrap_or_default()
    }

    /// Count only admitted work. A locally refused press cannot affect a waiting tab.
    fn record_session_work(&mut self, key: &OpKey, work: Work) {
        if let Key::Session(session) = &key.0
            && work.ends_session()
        {
            self.record_ending(session);
        }
    }

    fn record_ending(&mut self, session: &str) {
        *self.ending_counts.entry(session.to_owned()).or_default() += 1;
    }

    /// The pane that sees a tab disappear may have opened after the close
    /// finished. Keep the deadline with the UI session so that pane can
    /// recognize our close even after the refusal became a window notice.
    /// Nothing needs redrawing at expiry, so prune on the next close.
    pub(crate) fn remember_tab_close(
        &mut self,
        key: OpKey,
        until: Option<Instant>,
        cx: &mut Context<Self>,
    ) {
        let now = cx.background_executor().now();
        self.recent_tab_closes.retain(|_, end| *end > now);
        if let Some(end) = until {
            self.recent_tab_closes.insert(key, end);
        } else {
            self.recent_tab_closes.remove(&key);
        }
        cx.notify();
    }

    /// Check at the instant the roster changes, even if no other close has pruned the entry.
    pub(crate) fn recently_closed_tab(&self, key: &OpKey, cx: &App) -> bool {
        self.recent_tab_closes
            .get(key)
            .is_some_and(|end| *end > cx.background_executor().now())
    }

    /// The work in flight on `key`.
    pub fn in_flight(&self, key: &OpKey) -> Option<Work> {
        self.in_flight.get(key).map(|running| running.work)
    }

    /// The bulk Restart or Replace still waiting its turn (R-E517W). Other bulk actions have their own
    /// pending indicators, and an individual Restart can already be checking a goal while it holds the key.
    pub fn queued(&self, key: &OpKey) -> Option<Work> {
        let entry = self.in_flight.get(key)?;
        (entry.bulk_queued && matches!(entry.work, Work::Restart | Work::Replace))
            .then_some(entry.work)
    }

    /// A Remove on the host's key can pass its detached SSH sign-in hold, and so can the Forget that follows a refused
    /// one: a host that never answers may be the very one whose sign-in is waiting. A command on the wire still owns
    /// the key.
    pub(crate) fn can_remove_during_setup_sign_in(&self, key: &OpKey) -> bool {
        matches!(key.0, Key::Host(_))
            && self
                .in_flight
                .get(key)
                .is_some_and(|entry| entry.is_held() && entry.setup_sign_in.is_some())
    }

    /// Whether any key has work in flight that `matches`: the session list asks it about Deletes, whose settling
    /// its automatic selection waits for (R-Y9ZAR: "Automatic selection after Delete waits for every admitted Delete
    /// to settle"), wherever they were started.
    pub fn any_in_flight(&self, matches: impl Fn(Work) -> bool) -> bool {
        self.in_flight.values().any(|running| matches(running.work))
    }

    /// The refusal, partial result or notice still visible on `key`. A user can dismiss it before
    /// another operation starts, a push settles it (R-0AM7N) or the window resets.
    pub fn failure(&self, key: &OpKey) -> Option<&Failure> {
        self.failures
            .get(key)
            .filter(|line| !line.dismissed_wait || line.bulk_skip.is_some())
    }

    /// Dismissing the line says nothing about whether the source of a Replace will survive.
    /// The chat editor follows the request even when there's nothing left to draw on the row.
    pub(crate) fn waiting_for_replace(&self, key: &OpKey) -> bool {
        matches!(self.failures.get(key).map(|line| line.tone),
            Some(Tone::ReplyBound(wait)) if wait.action == LateAction::Replace)
    }

    /// Dismiss only the session outcome the user saw. The one wait that still holds the
    /// editor read-only must keep following pushes through the ordinary settlement path.
    pub(crate) fn dismiss_session_line(
        &mut self,
        key: &OpKey,
        shown: &Failure,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.failure(key).is_some_and(|line| line.same_line(shown)) {
            return false;
        }
        if self.waiting_for_replace(key)
            && let Some(line) = self.failures.get_mut(key)
        {
            line.dismissed_wait = true;
            line.bulk_skip = None;
            cx.notify();
        } else {
            self.forget(key, cx);
        }
        true
    }

    /// Send `command` on `key`, as the work it names ([`Command::work`]), and call `on_settled` once the helm
    /// answers, unless a reset retires the store first. Call it from the handler of the user's action: that is when the
    /// moved-on mark is taken.
    ///
    /// Starting supersedes the key's previous command result, including any notice that survived a
    /// queued row's hold ([`Operations::hold_queued`]). A removal that the helm is still reporting
    /// has its own row message. Only another removal can supersede that attempt.
    ///
    /// Sample the row and notices before sending so a result pushed ahead of the timeout reply still counts.
    ///
    /// `on_settled` runs after the store has recorded the outcome and notified, outside the store's update, so it may
    /// read the store. It is never called for a command the reset lost.
    pub fn start(
        &mut self,
        key: &OpKey,
        command: Command,
        cx: &mut Context<Operations>,
        on_settled: impl FnOnce(&Settled, &mut App) + 'static,
    ) -> Result<(), NotStarted> {
        let setup_sign_in = if matches!(command.work, Work::RemoveHost | Work::ForgetHost)
            && self.can_remove_during_setup_sign_in(key)
        {
            self.in_flight
                .get(key)
                .and_then(|entry| entry.setup_sign_in)
        } else {
            self.check_admission(key)?;
            None
        };
        self.failures.remove(key);
        if matches!(command.work, Work::RemoveHost | Work::ForgetHost) {
            self.removals.insert(key.clone(), RemovalLine::Superseded);
        } else if let Some(RemovalLine::Following { advertised, .. }) = self.removals.get_mut(key) {
            *advertised = false;
        }
        let mark = Mark::take(cx);
        let Command {
            work,
            method,
            path,
            body,
            shown,
        } = command;
        let baseline = Baseline::capture(key, work, cx);
        let reply = self.handle.command_in_lane(work.lane(), method, path, body);
        self.record_session_work(key, work);
        // Every way to ask for Restart comes through here. A queued hold or a local
        // refusal isn't a request, and a replacement observed later may be someone else's.
        if let (Work::Restart, Key::Session(session)) = (work, &key.0) {
            crate::drafts::restarting(session, cx);
        }
        let settling = key.clone();
        let task = cx.spawn(async move |operations, cx| {
            let result = reply.await;
            cx.update(|cx| {
                let settled = operations.update(cx, |operations, cx| {
                    operations.settle(&settling, result, &shown, &mark, cx)
                });
                if let Ok(Some(settled)) = settled {
                    on_settled(&settled, cx);
                }
            });
        });
        self.in_flight.insert(
            key.clone(),
            InFlight {
                work,
                baseline,
                _task: Some(task),
                setup_sign_in,
                bulk_queued: false,
            },
        );
        cx.notify();
        Ok(())
    }

    /// Starts and holds compete for the same key. A hold preserves an existing notice.
    fn check_admission(&self, key: &OpKey) -> Result<(), NotStarted> {
        if self.retired {
            return Err(NotStarted::Retired);
        }
        if let Some(running) = self.in_flight.get(key) {
            return Err(NotStarted::Busy(running.work));
        }
        Ok(())
    }

    /// Record how `key`'s operation ended. Returns what its completion is handed, or `None` for a command the
    /// reset lost. That case cannot arrive in practice: the channel announces a break before it fails the commands
    /// it lost, the announcement retires this store, and retiring drops the task that would have run this.
    fn settle(
        &mut self,
        key: &OpKey,
        result: Result<Reply, CommandError>,
        shown: &str,
        mark: &Mark,
        cx: &mut Context<Operations>,
    ) -> Option<Settled> {
        // This drops the handle of the very task that is running this code. That is safe, and the completion after it
        // still runs: dropping a running task's handle cancels only its next poll, and this poll is its last. Moving
        // the removal after the completion would let the completion see its own key as still busy.
        let InFlight {
            work,
            baseline,
            setup_sign_in,
            ..
        } = self.in_flight.remove(key)?;
        if let Some(work) = setup_sign_in {
            self.in_flight.insert(
                key.clone(),
                InFlight {
                    work,
                    baseline: None,
                    _task: None,
                    setup_sign_in: Some(work),
                    bulk_queued: false,
                },
            );
        }
        cx.notify();
        let reply = result.ok()?;
        let request = reply.id;
        let outcome = Outcome::from_reply(reply, shown);
        if let Outcome::Refused(refusal) = &outcome {
            let tone =
                baseline
                    .filter(|_| refusal.waiting_for_host())
                    .map_or(Tone::Danger, |baseline| {
                        Tone::ReplyBound(ReplyBound {
                            request,
                            action: baseline.action,
                            seen: baseline.seen,
                            newest_notice: baseline.newest_notice,
                        })
                    });
            let mut failure = Failure::line(work, refusal.words.clone(), None, tone);
            failure.duplicate_identity = refusal.duplicate_identity.clone();
            self.failures.insert(key.clone(), failure);
        }
        Some(Settled {
            outcome,
            user_moved_on: focus::has_moved_on(mark, cx),
        })
    }

    /// A refusal can ask the user to review a changed warning. Tie its
    /// lifetime to the list they can review when the reply arrives.
    pub(crate) fn note_dismissal_warnings(&mut self, key: &OpKey, warnings: &[String]) {
        if let Some(failure) = self.failures.get_mut(key) {
            failure.dismissal_warnings = Some(warnings.to_vec());
        }
    }

    /// Let Hosts retire a refused Dismiss even while the panel is closed
    /// or the host has disappeared from the registry.
    pub(crate) fn dismissal_failures(
        &self,
    ) -> impl Iterator<Item = (&OpKey, &str, Option<&[String]>)> {
        self.failures.iter().filter_map(|(key, line)| {
            let Key::DismissHostWarning(host) = &key.0 else {
                return None;
            };
            Some((key, host.as_str(), line.dismissal_warnings.as_deref()))
        })
    }

    /// Pair the refusal with the check already pushed when the reply arrived.
    /// The new account may also have lingering off. Its own press can fail
    /// without a fresh check, so both answers have to fit at once.
    pub(crate) fn note_lingering_mismatch(
        &mut self,
        host: &str,
        check_id: u64,
        cx: &mut Context<Operations>,
    ) {
        if let Some(mut failure) = self.failures.remove(&OpKey::lingering(host)) {
            failure.lingering_mismatch_at = Some(check_id);
            self.failures
                .insert(OpKey::lingering_mismatch(host), failure);
            cx.notify();
        }
    }

    /// Record a partial result of `work` on `key` in the place a refusal goes ([`Operations::failure`]), with the same
    /// lifetime: the key's next [`Operations::start`], a [`Operations::forget`] or a reset clears it. For work the helm
    /// accepted that still left something for the user to read: a Stop whose host could not close a tab, a Replace
    /// whose removal of its source reported something. It replaces whatever the key held. A retired store records
    /// nothing.
    ///
    /// Call it from the completion of the work it reports: a note recorded while newer work runs on the key would
    /// outlive that work, since a successful finish does not clear the slot.
    pub fn note(
        &mut self,
        key: &OpKey,
        work: Work,
        message: HostText,
        cx: &mut Context<Operations>,
    ) {
        self.record_line(key, work, message, None, Tone::Danger, cx);
    }

    /// Both a preliminary read and a grouped operation can leave a refusal
    /// on a session other than the original operation key. Preserve the ID
    /// when copying the reason so every affected row explains the conflict.
    pub(crate) fn note_duplicate(
        &mut self,
        key: &OpKey,
        work: Work,
        words: HostText,
        dup: Option<DuplicateIdentityRefusal>,
        cx: &mut Context<Self>,
    ) {
        self.note(key, work, words, cx);
        if let Some(failure) = self.failures.get_mut(key) {
            failure.duplicate_identity = dup;
        }
    }

    /// Keep the host's sign-in diagnosis separate from the app's
    /// alternative. The Hosts row isolates them when it draws the note.
    pub(crate) fn note_uninstall_sign_in(
        &mut self,
        key: &OpKey,
        reason: HostText,
        advice: &'static str,
        cx: &mut Context<Operations>,
    ) {
        self.record_line(
            key,
            Work::UninstallHost,
            reason,
            Some(HostText::from_host(advice)),
            Tone::Danger,
            cx,
        );
    }

    /// Replace the helm's generic Restart refusal on the source session with the launcher's explanation.
    /// Keep the submitted ID separate so the row and header each isolate it in their own host sentence.
    pub(crate) fn note_missing_registration(
        &mut self,
        key: &OpKey,
        message: &'static str,
        id: HostText,
        cx: &mut Context<Operations>,
    ) {
        self.record_line(
            key,
            Work::Restart,
            HostText::from_host(message),
            Some(id),
            Tone::Danger,
            cx,
        );
    }

    /// [`Operations::note`] for a recipe Delete refused over `users`. The recipe's row names those hosts in a sentence of
    /// its own, so `message` shows only where nothing reads [`Failure::recipe_users`].
    pub(crate) fn note_recipe_users(
        &mut self,
        key: &OpKey,
        message: HostText,
        users: Vec<RecipeHost>,
        cx: &mut Context<Operations>,
    ) {
        self.note(key, Work::DeleteRecipe, message, cx);
        if let Some(failure) = self.failures.get_mut(key) {
            failure.recipe_users = users;
        }
    }

    /// Add to `key`'s line that `host` now starts YOLO sessions without asking ([`Failure::yolo_allowed_on`]). A key
    /// without a line stays silent: a Replace that worked, or whose refusal a new question shows, has nothing to add
    /// to.
    pub(crate) fn note_yolo_allowed(
        &mut self,
        key: &OpKey,
        host: HostSentence,
        cx: &mut Context<Operations>,
    ) {
        if let Some(line) = self.failures.get_mut(key) {
            line.yolo_allowed_on = Some(host);
            cx.notify();
        }
    }

    /// An excluded session has started no new work. Retain its waiting line, host notice or Suspend remedy and
    /// replace just the explanation of the skip. Other rows get the usual stand-alone refusal.
    pub(crate) fn skipped(
        &mut self,
        key: &OpKey,
        work: Work,
        message: HostText,
        beside_outcome: String,
        cx: &mut Context<Operations>,
    ) {
        if self.retired {
            return;
        }
        if let Some(line) = self.failures.get_mut(key)
            && line.tone.follows_pushes()
        {
            line.bulk_skip = Some(beside_outcome);
            cx.notify();
        } else if work == Work::StopAndSuspend {
            self.record_line(
                key,
                work,
                HostText::from_host(beside_outcome),
                None,
                Tone::UnprefixedDanger,
                cx,
            );
        } else {
            self.note(key, work, message, cx);
        }
    }

    /// A deadline can leave a Delete or Stop and suspend still running. Replace the default
    /// refusal with a neutral line, keeping the work and host for [`Self::host_notices`].
    pub(crate) fn notice(
        &mut self,
        key: &OpKey,
        work: Work,
        host: i64,
        message: HostText,
        cx: &mut Context<Operations>,
    ) {
        self.record_line(key, work, message, None, Tone::Notice { host }, cx);
    }

    /// The marked reply frees the key. A failure may already be in the pushed host entry, so
    /// publish just the final line in that case. Never flash progress or announce it first.
    pub(crate) fn removal_continues(
        &mut self,
        host: &HostView,
        request: String,
        work: Work,
        words: HostText,
        cx: &mut Context<Self>,
    ) {
        let key = OpKey::host(&HostView::key(host.id));
        let current = host
            .removal_outcome
            .as_ref()
            .filter(|outcome| outcome.request == request);
        self.failures.remove(&key);
        let reason = current.and_then(|outcome| outcome.reason.as_deref());
        self.removals.insert(
            key,
            RemovalLine::following(host.id, request, work, words, reason, current.is_some()),
        );
        cx.notify();
    }

    /// The row can carry a removal and a newer command's refusal at once.
    pub(crate) fn removal_line(&self, key: &OpKey) -> Option<&Failure> {
        match self.removals.get(key)? {
            RemovalLine::Following { line, .. } => Some(line),
            RemovalLine::Superseded => None,
        }
    }

    /// Starting another host command withdraws the old banner, even
    /// though the removal still has a place on the row.
    pub(crate) fn removal_advertised(&self, key: &OpKey) -> bool {
        matches!(
            self.removals.get(key),
            Some(RemovalLine::Following {
                advertised: true,
                ..
            })
        )
    }

    /// Only a fresh report or the transition from progress to failure
    /// warrants an announcement. Never resurrect a dismissed banner on redraw.
    pub(crate) fn follow_removal(
        &mut self,
        host: i64,
        outcome: Option<&RemovalOutcome>,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = OpKey::host(&HostView::key(host));
        match self.removals.get_mut(&key) {
            Some(RemovalLine::Superseded) => return false,
            Some(RemovalLine::Following {
                request,
                observed,
                advertised,
                line,
            }) => {
                let Some(outcome) = outcome else {
                    if *observed {
                        self.removals.insert(key, RemovalLine::Superseded);
                        cx.notify();
                    }
                    return false;
                };
                if *request != outcome.request {
                    return false;
                }
                *observed = true;
                let Some(reason) = outcome.reason.as_deref() else {
                    return false;
                };
                if !matches!(line.tone, Tone::Notice { .. }) {
                    return false;
                }
                line.message = HostText::from_host(reason);
                line.tone = Tone::Danger;
                *advertised = true;
            }
            None => {
                let Some(outcome) = outcome else {
                    return false;
                };
                let work = match outcome.action {
                    RemovalAction::Remove => Work::RemoveHost,
                    RemovalAction::Forget => Work::ForgetHost,
                };
                self.removals.insert(
                    key,
                    RemovalLine::following(
                        host,
                        outcome.request.clone(),
                        work,
                        HostText::from_host(outcome.action.progress()),
                        outcome.reason.as_deref(),
                        true,
                    ),
                );
            }
        }
        cx.notify();
        true
    }

    /// Host ids disappear only on a successful registry read. Drop their reports so they
    /// cannot survive a removal, even for a machine added back at the same address.
    pub(crate) fn retain_removals(
        &mut self,
        listed: impl Fn(&str) -> bool,
        cx: &mut Context<Self>,
    ) {
        self.removals.retain(|key, report| {
            let Key::Host(id) = &key.0 else {
                return false;
            };
            if listed(id) {
                return true;
            }
            if matches!(report, RemovalLine::Following { .. }) {
                cx.notify();
            }
            false
        });
    }

    /// A post-Stop failure shares the notice's lifetime, but stays a failure and offers Suspend.
    pub(crate) fn recover_suspend(
        &mut self,
        key: &OpKey,
        host: i64,
        message: HostText,
        cx: &mut Context<Operations>,
    ) {
        self.record_line(
            key,
            Work::StopAndSuspend,
            message,
            None,
            Tone::RecoverSuspend { host },
            cx,
        );
    }

    /// A successful Stop can carry a session-specific cleanup notice alongside the host outcome.
    /// Keep them together so the second message can't replace the first in the row's one slot.
    pub(crate) fn grouped_stop_line(
        &mut self,
        key: &OpKey,
        message: HostText,
        detail: Option<HostText>,
        tone: Tone,
        cx: &mut Context<Operations>,
    ) {
        self.record_line(key, Work::StopAndSuspend, message, detail, tone, cx);
    }

    /// All completions replace the same slot and are discarded with the UI session.
    fn record_line(
        &mut self,
        key: &OpKey,
        work: Work,
        message: HostText,
        detail: Option<HostText>,
        tone: Tone,
        cx: &mut Context<Operations>,
    ) {
        if self.retired {
            return;
        }
        self.failures
            .insert(key.clone(), Failure::line(work, message, detail, tone));
        cx.notify();
    }

    /// An import can restore a name that's absent from the catalog or give it to a different recipe.
    /// Retire the old messages at their shared source so Settings and New sandbox agree even if neither
    /// is open. Pending requests keep their keys and can still report a later refusal.
    pub(crate) fn forget_recipe_results(&mut self, cx: &mut Context<Self>) {
        let before = self.failures.len();
        self.failures
            .retain(|key, _| !matches!(key.0, Key::Recipe(_)));
        if self.failures.len() != before {
            cx.notify();
        }
    }

    /// Let the list compare waiting lines against one snapshot of the pushed state. Learning an unknown baseline
    /// changes no text, but removing a settled line must redraw every surface that shows it.
    /// Pass the tab ID from the key so a close can settle independently of its siblings and the session.
    pub(crate) fn forget_settled(
        &mut self,
        mut settled: impl FnMut(&mut ReplyBound, &str, Option<&str>, &Collections) -> bool,
        cx: &mut Context<Self>,
    ) {
        let Some(store) = crate::session::current_store(cx) else {
            return;
        };
        let collections = store.read(cx).collections();
        let count = self.failures.len();
        self.failures
            .retain(|key, line| match (&key.0, &mut line.tone) {
                (Key::Session(id), Tone::ReplyBound(wait)) => !settled(wait, id, None, collections),
                (Key::Tab(id, tab), Tone::ReplyBound(wait)) => {
                    !settled(wait, id, Some(tab), collections)
                }
                _ => true,
            });
        if self.failures.len() != count {
            cx.notify();
        }
    }

    /// Session, work and original host for each line a host push can retire.
    /// A filter can hide the row, so the listing alone can't supply the host.
    pub(crate) fn host_notices(&self) -> impl Iterator<Item = (&str, Work, i64)> {
        self.failures.iter().filter_map(|(key, line)| {
            let Key::Session(id) = &key.0 else {
                return None;
            };
            Some((id.as_str(), line.work, line.tone.host()?))
        })
    }

    /// Drop the recorded outcome on `key`. A dialog that showed a refusal (including Rename)
    /// can keep the row from reporting it twice.
    /// Notifies only when there was a record to drop: forgetting a key that has none,
    /// which includes every key of a retired store, changes nothing and redraws nothing.
    ///
    /// A warning that goes away takes its retry button with it. Hosts and the lingering controls can then retire
    /// the refusal by checking the current record against the pushed state. For a user's Dismiss,
    /// go through [`Self::dismiss_session_line`] to check the drawn line and preserve the editor lock.
    /// A dialog should forget only a refusal it showed. One that arrived after the user moved on
    /// ([`Settled::user_moved_on`]) opened no dialog, so the record is the one place it is shown and must stay. Call it
    /// from the completion that showed the refusal, while the record is still that refusal's: called later, it could
    /// drop the refusal of newer work on the key, which nothing else would show.
    ///
    /// Nothing in flight changes: work out on `key` keeps its busy state and its completion, and a refusal it settles
    /// with is recorded as usual.
    pub fn forget(&mut self, key: &OpKey, cx: &mut Context<Operations>) {
        if self.failures.remove(key).is_some() {
            cx.notify();
        }
    }

    /// Reserve `key` before sending `work`, for instance while checking whether a Restart needs consent.
    /// For rows waiting their turn in a batch use [`Operations::hold_queued`].
    /// While held, the key reads as `work` in flight ([`Operations::in_flight`], [`Operations::any_in_flight`]), so
    /// every view draws it pending and every other start on it is refused, but nothing is sent and nothing settles.
    /// Holding clears ordinary failures. Leave waiting lines, host notices and recovery offers in place so a push
    /// during the hold can retire them, even if the host changes back before the queue advances.
    /// A skipped row keeps the surviving line. A grouped command must clear it on each sibling
    /// when the owner starts, since the siblings won't get a start of their own.
    ///
    /// Refused while the key already has work in flight or held, or the store is retired.
    /// The holder ends the hold with
    /// [`Operations::release`] right before starting that key's request. A grouped command sent on a sibling's key
    /// holds this one through the reply instead. A reset drops every hold along with the store.
    pub fn hold(
        &mut self,
        key: &OpKey,
        work: Work,
        cx: &mut Context<Operations>,
    ) -> Result<(), NotStarted> {
        self.hold_work(key, work, Hold::Ordinary, cx)
    }

    /// Reserve a row at batch acceptance (R-7VQSH). Releasing the hold at dispatch ends its queued
    /// indication even if the same work immediately takes over the key.
    pub(crate) fn hold_queued(
        &mut self,
        key: &OpKey,
        work: Work,
        cx: &mut Context<Operations>,
    ) -> Result<(), NotStarted> {
        self.hold_work(key, work, Hold::Bulk, cx)
    }

    /// Keep a setup continuation busy after the pending reply, with Remove's exception for the host's own hold.
    pub(crate) fn hold_setup_sign_in(
        &mut self,
        key: &OpKey,
        work: Work,
        cx: &mut Context<Operations>,
    ) -> Result<(), NotStarted> {
        self.hold_work(key, work, Hold::SetupSignIn, cx)
    }

    /// A reservation may end in a skip. Keep outcomes that follow pushes visible to the session list
    /// for the whole reservation so a release never needs to reconstruct an earlier outcome.
    fn hold_work(
        &mut self,
        key: &OpKey,
        work: Work,
        hold: Hold,
        cx: &mut Context<Operations>,
    ) -> Result<(), NotStarted> {
        self.check_admission(key)?;
        self.record_session_work(key, work);
        if self
            .failures
            .get(key)
            .is_some_and(|line| !line.tone.follows_pushes())
        {
            self.failures.remove(key);
        }
        self.in_flight.insert(
            key.clone(),
            InFlight {
                work,
                baseline: None,
                _task: None,
                setup_sign_in: matches!(hold, Hold::SetupSignIn).then_some(work),
                bulk_queued: matches!(hold, Hold::Bulk),
            },
        );
        cx.notify();
        Ok(())
    }

    /// End the hold [`Operations::hold`] or `Operations::hold_queued` put on `key`. Only a hold is ever released: a
    /// request started on `key` (once the hold has given way to it, or any other) stays in flight with its completion,
    /// so a late or repeated release cannot drop live work. When Remove is on the wire, release can end the SSH sign-in
    /// hold it is carrying while the Remove task remains responsible for its own reply.
    pub fn release(&mut self, key: &OpKey, cx: &mut Context<Operations>) {
        let Some(entry) = self.in_flight.get_mut(key) else {
            return;
        };
        if entry.is_held() {
            self.in_flight.remove(key);
            cx.notify();
        } else if entry.setup_sign_in.take().is_some() {
            cx.notify();
        }
    }

    /// Send a request that does not travel as a helm command (Settings' configuration import goes through the helm
    /// client's file transfers) as `work` on `key`, and wait for it here, as [`Operations::start`] waits for a command.
    ///
    /// Admitted like a start, so `request` is called, and sends, only once `key` is free; while it is out the key
    /// reads as `work` in flight, and when it answers the key is free again before `on_settled` gets the answer. The
    /// store owns the waiting task, not the view that asked, so the key is freed when the request ends even if that
    /// view is gone by then (a hold the view released itself would stay held until a reset). A reset drops the task
    /// with every other, and `on_settled` then never runs.
    pub(crate) fn run<F: std::future::Future + 'static>(
        &mut self,
        key: &OpKey,
        work: Work,
        request: impl FnOnce() -> F,
        cx: &mut Context<Operations>,
        on_settled: impl FnOnce(F::Output, &mut App) + 'static,
    ) -> Result<(), NotStarted> {
        self.check_admission(key)?;
        self.failures.remove(key);
        let reply = request();
        let settling = key.clone();
        let task = cx.spawn(async move |operations, cx| {
            let result = reply.await;
            cx.update(|cx| {
                // As in `settle`: removing the entry drops this running task's own handle, which cancels only a next
                // poll, and the completion must see the key free.
                let _ = operations.update(cx, |operations, cx| {
                    operations.in_flight.remove(&settling);
                    cx.notify();
                });
                on_settled(result, cx);
            });
        });
        self.in_flight.insert(
            key.clone(),
            InFlight {
                work,
                baseline: None,
                _task: Some(task),
                setup_sign_in: None,
                bulk_queued: false,
            },
        );
        cx.notify();
        Ok(())
    }

    /// The reset retired this store's UI session: drop every waiting task and recorded failure, and start nothing
    /// more. The helm's work goes on and only the waiting ends (R-1ZM6T).
    pub(crate) fn retire(&mut self, cx: &mut Context<Operations>) {
        self.retired = true;
        self.in_flight.clear();
        self.failures.clear();
        self.removals.clear();
        self.recent_tab_closes.clear();
        self.ending_counts.clear();
        cx.notify();
    }
}
