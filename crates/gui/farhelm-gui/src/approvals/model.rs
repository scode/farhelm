//! What an approval card shows and offers, given a pending request and the current host and custom agent registries.
//!
//! CONTRACT/agent-cli-approvals.md says what every card kind names; this module turns the helm's [`PendingApproval`]
//! into that content: the heading, the From line's parts, the labelled facts in the old app's order, the explanatory
//! notes, and the answer buttons with their wording and hover help. The drawing only lays these out, so the tests here
//! pin what a card says for every kind without a window. Ported from the old app's `approvals.rs` at the reference
//! commit (`selected_request`, `action_kind`, `action_summary`, `action_rows`, `launch_rows`, `template_rows`,
//! `session_rows`, `optional_value`, the answer-set rules and the Always-allow help).
//!
//! Almost every value on a card was written by the agent that asks: session titles, folders, command lines, template
//! names. A card that read those into a sentence would let an agent write its own approval prompt, so every such value
//! is host text ([`HostText`]) under its own label, and the only prose is this module's own labels, notes and buttons.
//! Host and custom agent names are host text too. Session, conversation and registration IDs, a link's site and a
//! template's host install use [`HostText::identity`] so spaces and literal escape notation look distinct. Copy
//! takes the raw session reference.
//!
//! A fact's label is kept as a stable key (`"folder"`, `"session id"`), because the key also
//! decides how the value is laid out ([`Fact::shape`]); [`Fact::label`] gives the words the card shows. Nothing here
//! decides whether a request waits, may be answered, or what an answer does: the helm decides all of that, and refuses
//! an answer a card should not have offered.

use farhelm_helm_client::Collections;
use farhelm_proto::approvals::{
    ApprovalAction, ApprovalAnswer, ApprovalLaunchKind, ApprovalSession, LaunchVerb,
    PendingApproval, QuickLaunchCard, StopFacts, StopStatus, TemplateKeyCard,
};
use farhelm_proto::custom_agents::CustomAgent;
use farhelm_proto::launcher::{TemplateDestination, TemplateFields, TemplateNameKind};
use farhelm_proto::ui_channel::HostView;
use farhelm_proto::{DeleteGuard, LaunchPermission, SessionLaunch};
use gpui::{ElementId, SharedString};

use crate::environment_ui::{AgentLaunchPlace, CreationSummary, ProviderUi};
use crate::host_text::{HostSentence, HostText};
use crate::hosts::identity;
use crate::permission::words;
use crate::permission::{self, Shield};
use crate::session_list;

// ---- The waiting list -----------------------------------------------------------------------------------------------

/// The request whose card is expanded: the one the user chose, while it still waits, otherwise the oldest.
///
/// The helm lists requests oldest first. A choice is kept by identity, never by position, so an answer or an expiry
/// elsewhere in the list cannot put another request under the user's eyes in its place; once the chosen request has
/// gone, the oldest remaining one opens (R-8H1WV).
pub fn selected<'a>(
    waiting: &'a [PendingApproval],
    chosen: Option<&str>,
) -> Option<&'a PendingApproval> {
    waiting
        .iter()
        .find(|approval| Some(approval.id.as_str()) == chosen)
        .or_else(|| waiting.first())
}

/// The expanded card's count of the whole fleet's waiting requests, the collapsed ones included.
pub fn count(waiting: usize) -> String {
    format!("1 of {waiting} waiting")
}

// ---- One card -------------------------------------------------------------------------------------------------------

/// Everything one expanded card shows and offers. A custom agent's name can change while the request waits
/// (R-PQBQ7). Its registration ID and the commands being approved come from the request.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    /// The request's approval id: what every answer names, never either session's reference.
    pub id: String,
    /// The request's kind in the wire spelling (`"launch"`, `"host_edit"`), for element ids and tests.
    pub kind: &'static str,
    /// The action the card asks about, in the app's words ([`summary`]); the waiting list's headers use it too.
    pub heading: String,
    /// The compact From line: who asked.
    pub from: Requester,
    /// The aligned list of labelled facts. Holds no [`Fact::Box`]: those are in `boxes`.
    pub facts: Vec<Fact>,
    /// The long texts (commands, prompts, wrapper words), each in a bounded box of its own after the fact list, so the
    /// layout can shrink them toward two lines before the fact list needs to scroll (R-ZGZWJ).
    pub boxes: Vec<Fact>,
    /// A link's remote loopback warning or local-network permission explanation, above the other notes.
    pub lead_note: Option<LeadNote>,
    /// The fixed notes before the individual grant explanations and any refusal.
    pub notes: Vec<&'static str>,
    /// The consequence specific to this action, shared by all the lasting permissions on offer.
    grant_warning: &'static str,
    /// Repeat the live tab check beside the answers. The user can scroll past the count to read a grant.
    pub stop_tab_summary: Option<StopTabSummary>,
    /// The answer buttons in the order the answer bar draws them; Deny (or Dismiss) is always last, drawn apart.
    pub answers: Vec<Answer>,
}

/// What allowing this Stop does to terminal tabs (R-1K60C). Only a displayed zero gets the
/// no-open-tabs guard in `answers::send`, even when that zero is the last known count.
#[derive(Clone, Debug, PartialEq)]
pub struct StopTabSummary {
    /// The count and consequence together, also the label a screen reader reads before Allow.
    pub text: String,
    /// Warn whenever Stop can close tabs, including when the helm supplied no reading.
    pub closes_tabs: bool,
}

impl StopTabSummary {
    /// A missing reading on a Stop card still needs a warning. Other requests have no tab check.
    fn for_action(action: &ApprovalAction) -> Option<Self> {
        let ApprovalAction::Stop { facts, .. } = action else {
            return None;
        };
        let tabs = facts.as_ref().and_then(|facts| facts.open_tabs);
        let reading = match tabs {
            Some(count) => {
                let noun = if count == 1 { "tab" } else { "tabs" };
                let age = if facts.as_ref().is_some_and(|facts| facts.stale) {
                    " (last known)"
                } else {
                    ""
                };
                format!("{count} open terminal {noun}{age}")
            }
            None => "Open terminal tabs unavailable".into(),
        };
        let closes_tabs = tabs != Some(0);
        let effect = if closes_tabs {
            "Stop will close all open tabs."
        } else {
            "Stop will refuse if any tab is open."
        };
        Some(Self {
            text: format!("{reading} — {effect}"),
            closes_tabs,
        })
    }
}

/// The From line's parts, each kept apart so a session title cannot pose as the host or the ID.
#[derive(Clone, Debug, PartialEq)]
pub struct Requester {
    /// The host whose connection carried the request.
    pub host: HostSentence,
    /// The asking session's title, when the helm knows it; drawn quoted and ellipsized, its full text on hover.
    pub title: Option<HostText>,
    /// The complete entry-prefixed reference, raw. The line shows its bare ID shortened (host text's abbreviated
    /// identity spelling, which drops the entry prefix and keeps an escape whole at either end); the hover, the
    /// accessible name and Copy ID use the whole reference.
    pub id: String,
}

/// The From line's words before the full ID in its accessible name.
pub const FROM_ID_LABEL: &str = "From session ID";
/// The From line's Copy ID's accessible name: "from" keeps it apart from a target's "Copy session ID".
pub const FROM_COPY_NAME: &str = "Copy from session ID";
/// The From line's Copy button label.
pub const COPY_ID: &str = "Copy ID";
/// A target's or source's Copy button label.
pub const COPY: &str = "Copy";
/// Every session-reference Copy button's help: Copy takes the raw reference, never the escaped spelling shown.
pub const COPY_HELP: &str = "Copy the full session ID, including any escaped characters";

/// The note a link card draws first.
#[derive(Clone, Debug, PartialEq)]
pub enum LeadNote {
    /// Opening a remote loopback link directly reaches the viewer's computer on either platform.
    RemoteLoopback {
        port: u16,
        host: HostSentence,
        tunnel: TunnelOffer,
    },
    /// Other local-network links need their own host permission.
    LocalNetwork,
}

impl LeadNote {
    /// Keep the host name separate for HostSentence. The Linux warning also needs to explain
    /// why the card can appear even after the user has allowed public links.
    pub fn loopback_words(port: u16, tunnel: TunnelOffer) -> (String, &'static str) {
        let after = match tunnel {
            TunnelOffer::Offered => ". Opening it directly would reach this Mac instead.",
            TunnelOffer::NotOffered => {
                ". Opening this link would reach this computer instead. \
                Allowing public links doesn't cover local-network links."
            }
        };
        (format!("This is port {port} on "), after)
    }

    /// The local-network note's words.
    pub const LOCAL_NETWORK: &'static str = "This link points to your own machine or local network. It needs \
                                             separate permission even when public links are allowed.";
}

/// Whether this app can offer Tunnel and open on an eligible link card.
///
/// R-34JY5 offers it "in the Mac app", and the answer needs the terminal's tunnel consent, so the caller decides from
/// the platform it runs on ([`crate::actions::THIS_PLATFORM`]) and whether the consent entry point exists; taking it as
/// a value rather than a `cfg` lets Linux tests cover both answer sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TunnelOffer {
    Offered,
    NotOffered,
}

impl Card {
    /// Read the same catalog as [`custom_agent_name`] so the answer pause follows the name on screen (R-4VRJV).
    pub fn of(approval: &PendingApproval, tunnel: TunnelOffer, collections: &Collections) -> Self {
        let action = &approval.action;
        // The helm checked the requesting connection and URL. The URL alone cannot distinguish
        // a local session from a remote one. Only the extra tunnel button depends on the platform.
        let remote_port = match action {
            ApprovalAction::OpenUrl {
                url,
                tunnel_available: true,
                preapproved: false,
                ..
            } => url::Url::parse(url)
                .ok()
                .and_then(|parsed| parsed.port_or_known_default())
                .filter(|port| *port != 0),
            _ => None,
        };
        let (boxes, facts) = facts(action, collections)
            .into_iter()
            .partition(|fact| matches!(fact, Fact::Box(..)));
        let from = Requester::of(
            approval.host_id,
            &approval.host_name,
            &approval.session,
            collections,
        );
        let lead_note = match (remote_port, action) {
            (Some(port), _) => Some(LeadNote::RemoteLoopback {
                port,
                tunnel,
                host: from.host.clone(),
            }),
            (
                None,
                ApprovalAction::OpenUrl {
                    local_network: true,
                    preapproved: false,
                    ..
                },
            ) => Some(LeadNote::LocalNetwork),
            _ => None,
        };
        Card {
            id: approval.id.clone(),
            kind: kind(action),
            heading: summary(action),
            answers: answers(approval, remote_port.map(|_| tunnel), &from.host),
            from,
            facts,
            boxes,
            lead_note,
            notes: notes(action),
            grant_warning: match action {
                // The count can change while the user decides. Explain the condition even
                // when the dialog doesn't show zero (R-1K60C).
                ApprovalAction::Stop { .. } => {
                    " If this dialog shows zero tabs when you answer, Farhelm checks for open tabs only for this request. \
                     Once saved, this permission stays on even if Farhelm refuses this Stop. \
                     Later Stop requests it covers can close tabs without asking. \
                     Requests already waiting still need an answer."
                }
                _ => "",
            },
            stop_tab_summary: StopTabSummary::for_action(action),
        }
    }

    /// Follow the actual offers. A Stop on another host can have only the broader grant.
    pub fn grant_notes(&self) -> impl Iterator<Item = (&'static str, String)> {
        self.answers
            .iter()
            .filter_map(|answer| answer.grant_note(self.grant_warning))
    }
}

/// The request pins the exact name. Only the environment description comes from the live registry.
/// Target facts have no such lookup since a target session carries no host ID.
pub(super) fn requesting_host(
    id: impl Into<ElementId>,
    host_id: i64,
    host_name: &str,
    collections: &Collections,
) -> HostSentence {
    let id = id.into();
    let exact = HostText::from_host(host_name);
    collections
        .get::<HostView>(&HostView::key(host_id))
        .and_then(|host| identity::environment_with_exact(id.clone(), host, &exact))
        .unwrap_or_else(|| HostSentence::new(id).host(&exact))
}

impl Requester {
    /// The From line and the waiting header share the same reading of the asking session.
    pub(super) fn of(
        host_id: i64,
        host_name: &str,
        session: &ApprovalSession,
        collections: &Collections,
    ) -> Self {
        let id = SharedString::from(format!("approval-requester-{}", session.id));
        Self::with_host(
            requesting_host(id, host_id, host_name, collections),
            session,
        )
    }

    /// Only ordinary hosts can reach the Add host dialog (R-DFYFM).
    pub(super) fn plain(host_name: &str, session: &ApprovalSession) -> Self {
        Self::with_host(
            HostSentence::new("add-host-origin").host(&HostText::from_host(host_name)),
            session,
        )
    }

    /// Keep the raw reference for Copy even when the session has a title.
    fn with_host(host: HostSentence, session: &ApprovalSession) -> Self {
        Requester {
            host,
            title: session.title.as_deref().map(HostText::from_host),
            id: session.id.clone(),
        }
    }
}

// ---- Kinds and headings ---------------------------------------------------------------------------------------------

/// The action's kind, in the wire spelling.
pub fn kind(action: &ApprovalAction) -> &'static str {
    match action {
        ApprovalAction::OpenUrl { .. } => "open_url",
        ApprovalAction::Launch { .. } => "launch",
        ApprovalAction::LaunchWithPrompt { .. } => "launch_with_prompt",
        ApprovalAction::LaunchWithAgentWrapper { .. } => "launch_with_agent_wrapper",
        ApprovalAction::LaunchWithConversation { .. } => "launch_with_conversation",
        ApprovalAction::LaunchWithGoal { .. } => "launch_with_goal",
        ApprovalAction::LaunchEnvironment { .. } => "launch_environment_v2",
        ApprovalAction::Rename { .. } => "rename",
        ApprovalAction::Stop { .. } => "stop",
        ApprovalAction::Prompt { .. } => "prompt",
        ApprovalAction::Delete { .. } => "delete",
        ApprovalAction::Replace { .. } => "replace",
        ApprovalAction::Restart { .. } => "restart",
        ApprovalAction::RestartWithGoal { .. } => "restart_with_goal",
        ApprovalAction::TemplateWrite { .. } => "template_write",
        ApprovalAction::TemplateWriteWithShortcuts { .. } => "template_write_with_shortcuts",
        ApprovalAction::TemplateDelete { .. } => "template_delete",
        ApprovalAction::HostAdd { .. } => "host_add",
        ApprovalAction::HostEdit { .. } => "host_edit",
        ApprovalAction::HostRemove { .. } => "host_remove",
    }
}

/// The action in the app's words, shared by the expanded card's heading and the waiting list's headers. Never quotes a
/// value: what the action acts on is in the facts.
///
/// A launch that carries a first message says so here (R-2Q33Z). The message has a box of its own, but the last one on
/// the card, where a short window leaves it below the fold, and allowing a session is not the same as allowing what it
/// will be told to do. An empty message says nothing to the agent, so the heading leaves it out. Its empty box still
/// shows that the launch carries one.
///
/// The words are not "send it a first message": most headings end in another noun ("the requesting session"), and "it"
/// would seem to mean that one.
pub fn summary(action: &ApprovalAction) -> String {
    let words = action_words(action);
    match first_message(action) {
        Some(message) if !message.is_empty() => format!("{words} and send a first message"),
        Some(_) | None => words.to_owned(),
    }
}

/// The first message a launch sends the agent it starts, if any. It can be empty: the command line and the helm let
/// one through, and the supervisor passes it on.
///
/// The heading and the message's box both ask here, so a kind of launch can't have one without the other. The match has
/// no wildcard, so that a new kind of request does not compile until someone says whether it sends one. A template's
/// message is not one: saving a template sends nothing. Neither is the prompt of [`ApprovalAction::Prompt`], which goes
/// to an agent that is already running and is what that request is about.
fn first_message(action: &ApprovalAction) -> Option<&str> {
    match action {
        ApprovalAction::LaunchWithPrompt { prompt, .. } => Some(prompt.as_str()),
        ApprovalAction::LaunchWithAgentWrapper { prompt, .. }
        | ApprovalAction::LaunchWithConversation { prompt, .. }
        | ApprovalAction::LaunchWithGoal { prompt, .. }
        | ApprovalAction::Replace { prompt, .. }
        | ApprovalAction::LaunchEnvironment { prompt, .. } => prompt.as_deref(),
        ApprovalAction::Launch { .. }
        | ApprovalAction::OpenUrl { .. }
        | ApprovalAction::Rename { .. }
        | ApprovalAction::Stop { .. }
        | ApprovalAction::Prompt { .. }
        | ApprovalAction::Delete { .. }
        | ApprovalAction::Restart { .. }
        | ApprovalAction::RestartWithGoal { .. }
        | ApprovalAction::TemplateWrite { .. }
        | ApprovalAction::TemplateWriteWithShortcuts { .. }
        | ApprovalAction::TemplateDelete { .. }
        | ApprovalAction::HostAdd { .. }
        | ApprovalAction::HostEdit { .. }
        | ApprovalAction::HostRemove { .. } => None,
    }
}

/// What the action does, apart from a first message ([`summary`]).
fn action_words(action: &ApprovalAction) -> &'static str {
    use LaunchVerb::{Clone, Create, Spawn, SpawnInherited};
    match action {
        ApprovalAction::OpenUrl { .. } => "Open a link in your browser",
        // Only create and ordinary spawn accept a conversation ID (R-HQ0R3). Both start a new session.
        ApprovalAction::LaunchWithConversation { .. } | ApprovalAction::LaunchWithGoal { .. } => {
            "Start a new session in an existing conversation"
        }
        ApprovalAction::Launch { verb, .. }
        | ApprovalAction::LaunchWithPrompt { verb, .. }
        | ApprovalAction::LaunchWithAgentWrapper { verb, .. } => match verb {
            Spawn | Create => "Start a new session",
            SpawnInherited => "Start a new session with the same setup as the requesting session",
            Clone => "Start a copy of a session",
        },
        ApprovalAction::LaunchEnvironment { verb, .. } => match verb {
            Clone => "Copy a session into a new sandbox or container",
            Spawn | SpawnInherited | Create => "Start a session in a new sandbox or container",
        },
        ApprovalAction::Rename { .. } => "Rename a session",
        ApprovalAction::Stop { target, .. } => match target.launch_kind {
            Some(ApprovalLaunchKind::Shell) => "Stop a session's shell and close its terminal tabs",
            Some(ApprovalLaunchKind::Agent) => "Stop a session's agent and close its terminal tabs",
            _ => "Stop a session's main program and close its terminal tabs",
        },
        ApprovalAction::Prompt { .. } => "Send a prompt to a session's agent",
        ApprovalAction::Delete { .. } => "Delete a session and its saved history",
        ApprovalAction::Replace { .. } => "Replace a session",
        ApprovalAction::Restart { launch, .. } | ApprovalAction::RestartWithGoal { launch, .. } => {
            match launch {
                None => "Restart a session",
                Some(launch) if restart_can_start_fresh(launch) => {
                    "Restart a session, resuming if a conversation was saved"
                }
                Some(_) => "Restart a session, resuming its conversation",
            }
        }
        ApprovalAction::TemplateWrite {
            replaces_existing: false,
            ..
        } => "Create a launch template",
        ApprovalAction::TemplateWriteWithShortcuts {
            replaces_existing: false,
            ..
        } => "Create a launch template and assign its shortcuts",
        ApprovalAction::TemplateWrite {
            replaces_existing: true,
            ..
        } => "Change a launch template",
        ApprovalAction::TemplateWriteWithShortcuts {
            replaces_existing: true,
            ..
        } => "Change a launch template and its shortcuts",
        ApprovalAction::TemplateDelete { .. } => "Delete a launch template",
        ApprovalAction::HostAdd { .. } => "Add a host",
        ApprovalAction::HostEdit { .. } => "Change a host's alias, icon or color",
        ApprovalAction::HostRemove { .. } => "Remove a host",
    }
}

// ---- Facts ----------------------------------------------------------------------------------------------------------

/// One labelled fact on a card. Its key names the fact and decides its layout. [`Fact::label`] is what the card shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Fact {
    /// A host value. Technical destinations stay on one line and scroll sideways; a URL and permission flags wrap in
    /// full, because their tails are part of the decision ([`Fact::shape`]).
    Value(&'static str, HostText),
    /// A host value that may span lines (a command, a prompt, wrapper words), kept whole in a bounded,
    /// keyboard-scrollable box.
    Box(&'static str, HostText),
    /// The app's own words (yes, none, the agent's default), never host text.
    Words(&'static str, &'static str),
    /// The app's own words around typed data (a machine size or a Stop reading), never host text. Anything an agent can
    /// write goes in [`Fact::Value`] or [`Fact::Box`] instead, which escape it (R-07RYQ).
    Composed(&'static str, String),
    /// A link's site, a template's host install or a custom agent's registration ID, in strict identity spelling.
    /// Waiting headers also use this for an untitled target, with the abbreviated drawing and no Copy.
    Identity(&'static str, String),
    /// A full session reference: drawn in the strict identity spelling, in full, with a Copy button that copies the
    /// raw reference.
    CopyIdentity(&'static str, String),
    /// The Permissions row: the session list's shield with the card's chip words.
    Permission(Chips),
}

/// How a fact's value is laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// On one line in the monospace face, scrolling sideways within itself: paths, repositories, SSH destinations.
    OneLine,
    /// Wrapped in full in the monospace face: a URL and permission flags, whose tails must stay visible, and a box of
    /// what a shell reads (a command, a resume command, wrapper words).
    WrappedMono,
    /// Drawn as a chip: a template's stored permission label and its YOLO assertion.
    Chip,
    /// Wrapped in the interface face: names, titles, the app's own words, and a prompt's box.
    Wrapped,
}

impl Fact {
    /// Each row on a card needs a distinct key. A one-line field's focus and scroll offset follow that key even
    /// when a neighboring field appears or its display label changes (R-SAMRN), and it forms the element ids of the
    /// labels a screen reader reads, those of rows in the app's own words included.
    pub(super) fn key(&self) -> &'static str {
        match self {
            Fact::Box(key, _)
            | Fact::Value(key, _)
            | Fact::Words(key, _)
            | Fact::Composed(key, _)
            | Fact::Identity(key, _)
            | Fact::CopyIdentity(key, _) => key,
            Fact::Permission(_) => "permissions",
        }
    }

    /// The label the card shows: the key in sentence case, with the requester's and the new session's redundant
    /// context dropped; a box's label keeps every word.
    pub fn label(&self) -> String {
        let key = self.key();
        sentence_case(if matches!(self, Fact::Box(..)) {
            key
        } else {
            compact(key)
        })
    }

    /// A copy button's accessible name and label words: "Copy " and the fact's compact label, its nouns kept lowercase
    /// ("Copy from session ID"). `None` for a fact without Copy.
    pub fn copy_name(&self) -> Option<String> {
        match self {
            Fact::CopyIdentity(key, _) => Some(format!("Copy {}", compact(key))),
            Fact::Value(..)
            | Fact::Box(..)
            | Fact::Words(..)
            | Fact::Composed(..)
            | Fact::Identity(..)
            | Fact::Permission(_) => None,
        }
    }

    /// How the value is laid out.
    pub fn shape(&self) -> Shape {
        match self {
            Fact::Value(key, _) => match *key {
                "folder"
                | "managed checkout of"
                | "ssh destination"
                | "destination"
                | "conversation" => Shape::OneLine,
                "URL" | "permission flags" => Shape::WrappedMono,
                "permissions" => Shape::Chip,
                _ => Shape::Wrapped,
            },
            Fact::Words("claimed YOLO", _) => Shape::Chip,
            Fact::Identity(..) | Fact::CopyIdentity(..) => Shape::OneLine,
            // A prompt is prose and keeps the interface face (the old `.approval-card-prompt`); every other box holds
            // what a shell reads (a command, a resume command, wrapper words) in the monospace face (the old `pre`).
            Fact::Box("initial prompt" | "prompt", _) => Shape::Wrapped,
            Fact::Box(..) => Shape::WrappedMono,
            Fact::Words(..) | Fact::Composed(..) | Fact::Permission(_) => Shape::Wrapped,
        }
    }
}

/// A key's compact words: the new session's and the resume command's redundant context dropped, acronyms kept in
/// their spelling.
fn compact(key: &'static str) -> &'static str {
    match key {
        "copied session id" => "copied session ID",
        "session id" => "session ID",
        "ssh destination" => "SSH destination",
        "new session on host" => "on host",
        "resume command" => "resume",
        _ => key,
    }
}

/// The app's fixed words with their first letter capitalized, as the card shows its labels and its own fact words
/// ("Generated", "None"); a leading ⚡ stays in front, and words that already start with an acronym (URL) are
/// unchanged.
pub fn sentence_case(words: &str) -> String {
    let mut shown = words.to_owned();
    if let Some((index, letter)) = words
        .char_indices()
        .find(|(_, letter)| letter.is_ascii_alphabetic())
    {
        shown.replace_range(index..index + 1, &letter.to_ascii_uppercase().to_string());
    }
    shown
}

/// Choose one labelled fact to distinguish otherwise similar requests before opening a card.
/// A session ID here has no Copy button. The expanded card still offers the whole reference.
pub fn waiting_target(action: &ApprovalAction) -> Option<Fact> {
    use ApprovalAction::*;
    Some(match action {
        OpenUrl { url, .. } => return site(url),
        Rename { target, .. }
        | Stop { target, .. }
        | Prompt { target, .. }
        | Delete { target, .. }
        | Replace { target, .. }
        | Restart { target, .. }
        | RestartWithGoal { target, .. } => match &target.title {
            Some(title) if !title.is_empty() => value("session", title),
            _ => Fact::Identity("session ID", target.id.clone()),
        },
        Launch {
            title, repo, cwd, ..
        }
        | LaunchWithPrompt {
            title, repo, cwd, ..
        }
        | LaunchWithAgentWrapper {
            title, repo, cwd, ..
        }
        | LaunchWithConversation {
            title, repo, cwd, ..
        }
        | LaunchWithGoal {
            title, repo, cwd, ..
        } => match (title, repo) {
            (Some(title), _) if !title.is_empty() => value("title", title),
            (_, Some(repo)) if !repo.is_empty() => value("checkout", repo),
            _ => value("folder", cwd),
        },
        LaunchEnvironment { scope, .. } => value("recipe", &scope.recipe),
        TemplateWrite { name, .. }
        | TemplateWriteWithShortcuts { name, .. }
        | TemplateDelete { name, .. } => value("template", name),
        HostAdd {
            alias, destination, ..
        } => value(
            "host",
            alias
                .as_deref()
                .filter(|name| !name.is_empty())
                .unwrap_or(destination),
        ),
        HostEdit { host_name, .. } | HostRemove { host_name, .. } => value("host", host_name),
    })
}

/// Both the header and the card need the browser's ASCII host. Credentials before an @,
/// a backslash or a look-alike Unicode host can make the URL read as a different site.
fn site(url: &str) -> Option<Fact> {
    let parsed = url::Url::parse(url).ok()?;
    Some(Fact::Identity("site", parsed.host_str()?.to_owned()))
}

/// A named launch always identifies the conversation separately, including when the same card needs approval
/// for a wrapper or shows an initial prompt. A command card explains the goal check before it runs. Only
/// the separate goal card can ask to resume with an active or unknown goal.
pub fn facts(action: &ApprovalAction, collections: &Collections) -> Vec<Fact> {
    let mut facts = Vec::new();
    // Long commands and first messages can push a closing note below the
    // fold. Put the warning first, in rows that screen readers get too.
    if let ApprovalAction::LaunchWithGoal { goal, .. }
    | ApprovalAction::RestartWithGoal { goal, .. } = action
    {
        let state = match goal {
            farhelm_proto::ResumeGoal::Active(_) => "active",
            farhelm_proto::ResumeGoal::Unknown => "couldn't check whether a goal is active",
            farhelm_proto::ResumeGoal::Inactive => "inactive",
        };
        facts.push(Fact::Words("goal", state));
        facts.push(Fact::Words(
            "risk",
            crate::session_list::restart::GOAL_WARNING,
        ));
    } else if let ApprovalAction::LaunchWithConversation { launch, .. }
    | ApprovalAction::Restart {
        launch: Some(launch),
        ..
    } = action
        && launch.agent_kind().requires_goal_inspection()
    {
        // The check itself runs the wrapper, even if the user later denies
        // the resume. Explain that on the command card, before it can run.
        facts.push(Fact::Words(
            "goal check",
            "Farhelm runs the command below, including any wrapper, to check the conversation's goal. \
             If no goal is active, this approval lets Farhelm resume the conversation. If the goal is active \
             or its status is unknown, Farhelm asks again before resuming.",
        ));
    } else if let ApprovalAction::Restart {
        launch: Some(launch),
        ..
    } = action
        && launch
            .agent_type()
            .is_some_and(farhelm_proto::LaunchHarness::requires_claude_consent)
    {
        facts.push(Fact::Words("risk", session_list::restart::CLAUDE_WARNING));
    }
    match action {
        ApprovalAction::OpenUrl { url, .. } => {
            facts.extend(site(url));
            facts.push(value("URL", url));
        }
        ApprovalAction::Launch {
            host_name,
            cwd,
            repo,
            title,
            launch,
            source,
            ..
        }
        | ApprovalAction::LaunchWithPrompt {
            host_name,
            cwd,
            repo,
            title,
            launch,
            source,
            ..
        }
        | ApprovalAction::LaunchWithConversation {
            host_name,
            cwd,
            repo,
            title,
            launch,
            source,
            ..
        }
        | ApprovalAction::LaunchWithGoal {
            host_name,
            cwd,
            repo,
            title,
            launch,
            source,
            ..
        }
        | ApprovalAction::LaunchWithAgentWrapper {
            host_name,
            cwd,
            repo,
            title,
            launch,
            source,
            ..
        } => {
            if let Some(source) = source {
                session_facts(Role::Source, source, &mut facts);
            }
            facts.push(value("new session on host", host_name));
            if let Some(repo) = repo {
                facts.push(value("managed checkout of", &format!("GitHub: {repo}")));
            }
            new_session_facts(
                action,
                cwd,
                title.as_deref(),
                launch,
                collections,
                &mut facts,
            );
        }
        ApprovalAction::Replace {
            target,
            guard,
            managed_checkout,
            resumable,
            host_name,
            cwd,
            title,
            launch,
            ..
        } => {
            deletion_facts(target, *guard, &mut facts);
            facts.push(Fact::Words(
                "what changes",
                "Farhelm starts a fresh session, then deletes the old session and its saved output.",
            ));
            if *resumable {
                facts.push(Fact::Words(
                    "conversation",
                    "Restart could resume the old conversation. Once the session is deleted, you lose that option.",
                ));
            }
            match managed_checkout {
                Some(true) => facts.push(Fact::Words(
                    "managed checkout",
                    "The new session keeps working in the same checkout with your changes.",
                )),
                Some(false) => {}
                None => facts.push(Fact::Words(
                    "managed checkout",
                    "Farhelm can't verify whether the new session will use the same checkout.",
                )),
            }
            facts.push(value("new session on host", host_name));
            new_session_facts(
                action,
                cwd,
                title.as_deref(),
                launch,
                collections,
                &mut facts,
            );
        }
        ApprovalAction::LaunchEnvironment {
            scope,
            place_name,
            cwd,
            repo,
            title,
            launch,
            source,
            ..
        } => {
            if let Some(source) = source {
                session_facts(Role::Source, source, &mut facts);
            }
            let provider = ProviderUi(scope.place.provider());
            facts.push(value("recipe", &scope.recipe));
            facts.push(match provider.agent_launch_place() {
                // The host's name is the helm's registry name, shown as data like every other host name on a card.
                AgentLaunchPlace::NamedHost(key) => {
                    value(key, place_name.as_deref().unwrap_or_default())
                }
                AgentLaunchPlace::Note(key, words) => Fact::Words(key, words),
            });
            facts.push(Fact::Words(
                "what this does",
                provider.agent_launch_consequence(),
            ));
            // Allow is the only creation confirmation (R-VC2HW), so the card names the size and the billed work it
            // covers in the launcher question's words. The labels stay provider-neutral (R-48XTJ), and a provider without a
            // creation question has neither fact (R-GHTWC).
            if let Some(summary) = CreationSummary::new(scope) {
                facts.push(Fact::Composed("machine size", summary.size));
                facts.push(Fact::Composed("preparation", summary.work));
            }
            facts.push(match repo {
                // A managed checkout's folder does not exist until the environment does; the repository is the fact.
                Some(repo) => value("managed checkout of", &format!("GitHub: {repo}")),
                None => value("folder", cwd),
            });
            facts.push(
                title
                    .as_ref()
                    .map_or(Fact::Words("title", "generated"), |title| {
                        value("title", title)
                    }),
            );
            launch_facts(launch, Runs::Start, collections, &mut facts);
            facts.extend(first_message(action).map(|message| boxed("initial prompt", message)));
        }
        ApprovalAction::Rename { target, title } => {
            session_facts(Role::Target, target, &mut facts);
            facts.push(value("new title", title));
        }
        ApprovalAction::Stop {
            target,
            facts: stop,
        } => {
            session_facts(Role::Target, target, &mut facts);
            stop_facts(target.launch_kind, stop.as_ref(), &mut facts);
        }
        ApprovalAction::Prompt {
            target,
            launch,
            screen_yolo,
            permission_summary,
            attached,
            prompt,
        } => {
            session_facts(Role::Target, target, &mut facts);
            // The target's shield as the session list draws it, observed bypass included; display evidence only, never
            // a launch this request would run.
            facts.extend(
                Chips::of(launch, *screen_yolo, Detail::Prompt(*permission_summary))
                    .map(Fact::Permission),
            );
            // The card "says when the target session is open in the window"
            // (spec-lore/crates/farhelm-helm/src/agent_requests/HISTORY.md), the one client a helm accepts (R-JF0J0).
            if *attached {
                facts.push(Fact::Words("status", "currently open in this window"));
            }
            facts.push(Fact::Words(
                "delivery",
                "may mix with what you're typing or append to text already in the input",
            ));
            facts.push(boxed("prompt", prompt));
        }
        ApprovalAction::Delete {
            target,
            guard,
            managed_checkout,
        } => {
            deletion_facts(target, *guard, &mut facts);
            // The app's own Delete question says this in the same words (R-WEFWM). A fact rather than a note, because
            // the notes don't reach a screen reader yet (R-R42A3) and this is part of what the user agrees to.
            let checkout = match managed_checkout {
                Some(true) => Some(session_list::delete::MANAGED_CHECKOUT),
                Some(false) => None,
                None => Some("this helm doesn't say whether the session uses one"),
            };
            facts.extend(checkout.map(|words| Fact::Words("managed checkout", words)));
        }
        ApprovalAction::Restart {
            target,
            stop_if_running,
            launch,
            ..
        }
        | ApprovalAction::RestartWithGoal {
            target,
            stop_if_running,
            launch,
            ..
        } => {
            session_facts(Role::Target, target, &mut facts);
            if let ApprovalAction::Restart {
                folder: Some(folder),
                ..
            } = action
            {
                facts.push(value("folder", folder));
            }
            if let ApprovalAction::RestartWithGoal { conversation, .. } = action {
                facts.push(Fact::Value(
                    "conversation",
                    HostText::identity(conversation.as_str()),
                ));
            }
            facts.push(Fact::Words(
                "if busy",
                if *stop_if_running {
                    "stop it first"
                } else {
                    "cancel"
                },
            ));
            match launch {
                Some(launch) => launch_facts(launch, Runs::Restart, collections, &mut facts),
                None => facts.push(Fact::Words("resume command", "unknown")),
            }
        }
        ApprovalAction::TemplateWrite {
            name,
            fields,
            host_name,
            ..
        }
        | ApprovalAction::TemplateDelete {
            name,
            fields,
            host_name,
        } => {
            facts.push(value("template", name));
            template_facts(fields, host_name.as_deref(), collections, &mut facts);
        }
        ApprovalAction::TemplateWriteWithShortcuts {
            name,
            fields,
            host_name,
            shortcuts,
            ..
        } => {
            facts.push(value("template", name));
            template_facts(fields, host_name.as_deref(), collections, &mut facts);
            match &shortcuts.quick_launch {
                Some(QuickLaunchCard::Set { moved_from }) => {
                    facts.push(Fact::Words("⚡ quick launch", "set as quick launch"));
                    if let Some(previous) = moved_from {
                        facts.push(value("⚡ moves from", previous));
                    }
                }
                Some(QuickLaunchCard::Clear) => {
                    facts.push(Fact::Words("⚡ quick launch", "remove quick launch"))
                }
                None => {}
            }
            match &shortcuts.key {
                Some(TemplateKeyCard::Set {
                    key,
                    replaced_key,
                    moved_from,
                }) => {
                    if let Some(previous) = replaced_key {
                        facts.push(value("number key removed", previous));
                    }
                    facts.push(value("number key assigned", key));
                    if let Some(previous) = moved_from {
                        facts.push(value("number key moves from", previous));
                    }
                }
                Some(TemplateKeyCard::Clear { key }) => {
                    facts.push(value("number key removed", key))
                }
                None => {}
            }
        }
        // An agent's Tailscale request shows only when made, as an alias does; the add dialog then shows the choice
        // either way, since that is where the user settles it.
        ApprovalAction::HostAdd {
            destination,
            alias,
            tailscale,
        } => {
            facts.push(value("ssh destination", destination));
            if let Some(alias) = alias {
                facts.push(value("alias", alias));
            }
            if *tailscale {
                facts.push(Fact::Words("tailscale host", "yes"));
            }
        }
        // Each changed field shows its value now and the value approval writes; a field the request leaves alone is
        // absent. Icon and color words are the app's own fixed vocabulary; the alias and the host's names are host
        // text.
        ApprovalAction::HostEdit {
            host_name,
            destination,
            alias,
            icon,
            color,
        } => {
            facts.push(value("host", host_name));
            facts.push(
                destination
                    .as_ref()
                    .map_or(Fact::Words("destination", "this machine"), |destination| {
                        value("destination", destination)
                    }),
            );
            if let Some(alias) = alias {
                for (key, alias) in [("alias now", &alias.old), ("new alias", &alias.new)] {
                    facts.push(
                        alias
                            .as_ref()
                            .map_or(Fact::Words(key, "none"), |alias| value(key, alias)),
                    );
                }
            }
            if let Some(icon) = icon {
                facts.push(Fact::Words("icon now", icon.old.as_str()));
                facts.push(Fact::Words("new icon", icon.new.as_str()));
            }
            if let Some(color) = color {
                facts.push(Fact::Words("color now", color.old.as_str()));
                facts.push(Fact::Words("new color", color.new.as_str()));
            }
        }
        ApprovalAction::HostRemove {
            host_name,
            destination,
        } => {
            facts.push(value("host", host_name));
            facts.push(value("destination", destination));
        }
    }
    facts
}

/// Both Delete and Replace spend the guard shown here. Their checkout consequences differ.
fn deletion_facts(target: &ApprovalSession, guard: DeleteGuard, facts: &mut Vec<Fact>) {
    session_facts(Role::Target, target, facts);
    facts.push(Fact::Words(
        "what deletion stops",
        deletion_scope(guard, target.launch_kind),
    ));
}

/// Starting a replacement needs all the same disclosures as starting a standalone session.
/// The caller has already identified the destination host and any checkout.
fn new_session_facts(
    action: &ApprovalAction,
    cwd: &str,
    title: Option<&str>,
    launch: &SessionLaunch,
    collections: &Collections,
    facts: &mut Vec<Fact>,
) {
    facts.push(value("folder", cwd));
    facts.push(title.map_or(Fact::Words("title", "generated"), |title| {
        value("title", title)
    }));
    // The command may omit the ID or include it with shell quoting. Either way the card needs a
    // separate, labelled conversation ID (R-PQBQ7).
    if let ApprovalAction::LaunchWithConversation { conversation, .. }
    | ApprovalAction::LaunchWithGoal { conversation, .. } = action
    {
        facts.push(Fact::Value(
            "conversation",
            HostText::identity(conversation.as_str()),
        ));
    }
    if has_agent_wrapper(action)
        && let Some(words) = launch
            .agent_selection()
            .and_then(|selection| selection.wrapper_prefix.as_ref())
    {
        facts.push(boxed("agent-supplied wrapper", &words.join(" ")));
    }
    launch_facts(launch, Runs::Start, collections, facts);
    facts.extend(first_message(action).map(|message| boxed("initial prompt", message)));
}

/// A host value under `key`.
fn value(key: &'static str, raw: &str) -> Fact {
    Fact::Value(key, HostText::from_host(raw))
}

/// A long host value under `key`, in a box of its own.
fn boxed(key: &'static str, raw: &str) -> Fact {
    Fact::Box(key, HostText::from_host(raw))
}

/// Which session a card names besides the one that asked: the session a clone copies, or the session a lifecycle
/// action acts on. Each gets its own labels, so a clone card's source and a target never read alike.
#[derive(Clone, Copy)]
enum Role {
    Source,
    Target,
}

/// Name the processes this approval can stop and the liveness change that would invalidate its guard. The words
/// come from the helm's program category so an older or newer peer with an unknown kind gets neutral wording.
fn deletion_scope(guard: DeleteGuard, kind: Option<ApprovalLaunchKind>) -> &'static str {
    use ApprovalLaunchKind::{Agent, Shell};
    use DeleteGuard::{AgentEnded, NoTabs, NothingAlive, Unconditional};

    match (guard, kind) {
        (NothingAlive, Some(Agent)) => {
            "any background jobs left running (cancels if the agent or any terminal tab is still running)"
        }
        (NothingAlive, Some(Shell)) => {
            "any background jobs left running (cancels if the shell or any terminal tab is still running)"
        }
        (NothingAlive, _) => {
            "any background jobs left running (cancels if the main program or any terminal tab is still running)"
        }
        (AgentEnded, Some(Agent)) => {
            "terminal tabs and any background jobs left running (cancels if the agent is running again)"
        }
        (AgentEnded, Some(Shell)) => {
            "terminal tabs and any background jobs left running (cancels if the shell is running again)"
        }
        (AgentEnded, _) => {
            "terminal tabs and any background jobs left running (cancels if the main program is running again)"
        }
        (NoTabs, Some(Agent)) => "the agent (cancels if any terminal tab is open)",
        (NoTabs, Some(Shell)) => "the shell (cancels if any terminal tab is open)",
        (NoTabs, _) => "the main program (cancels if any terminal tab is open)",
        // Agent Delete cards don't show Error. Only session controls currently use this guard.
        (DeleteGuard::FailedRun { .. }, _) => {
            if guard.refuse_if_tabs_open() {
                "the failed agent (cancels if the run changed or any terminal tab is open)"
            } else {
                "the failed agent and all terminal tabs (cancels if the run changed)"
            }
        }
        (Unconditional, Some(Agent)) => "the agent and all terminal tabs",
        (Unconditional, Some(Shell)) => "the shell and all terminal tabs",
        (Unconditional, _) => "the main program and all terminal tabs",
    }
}

/// Only the helm's projection describes the target (R-1K60C, R-12H9H). The sidebar can omit it entirely.
/// Qualify each known value separately so a stale count stays distinguishable from a missing one even
/// when the status has scrolled out of view.
fn stop_facts(kind: Option<ApprovalLaunchKind>, stop: Option<&StopFacts>, facts: &mut Vec<Fact>) {
    use session_list::status::{Ended, Live, exit_words};
    let reading = |value: String| {
        if stop.is_some_and(|stop| stop.stale) {
            format!("{value} — last known")
        } else {
            value
        }
    };
    let status = stop.and_then(|stop| stop.status.as_ref());
    let words = match status {
        Some(StopStatus::Running) => reading(Live::Running.word().into()),
        Some(StopStatus::Waiting) => reading(Live::Waiting.word().into()),
        Some(StopStatus::Idle) => reading(Live::Idle.word().into()),
        Some(StopStatus::Interrupted) => reading(Ended::Interrupted.word().into()),
        Some(StopStatus::Error) => reading(Ended::Error.word().into()),
        Some(StopStatus::Exited { exit_code, .. }) => reading(exit_words(*exit_code, true)),
        None => "Unavailable".into(),
    };
    facts.push(Fact::Composed("status", words));
    let tabs = stop.and_then(|stop| stop.open_tabs);
    facts.push(Fact::Composed(
        "open terminal tabs",
        tabs.map_or_else(|| "Unavailable".into(), |count| reading(count.to_string())),
    ));
    if let Some(StopStatus::Exited {
        annotation: Some(annotation),
        ..
    }) = status
    {
        facts.push(value("exit note", annotation));
    }
    let program = match kind {
        Some(ApprovalLaunchKind::Agent) => "agent",
        Some(ApprovalLaunchKind::Shell) => "shell",
        _ => "main program",
    };
    let scope = if tabs == Some(0) {
        format!("Stops the session's {program}, even if it starts again while you decide.")
    } else {
        format!(
            "Stops the session's {program}, even if it starts again while you decide, and closes all open terminal tabs."
        )
    };
    facts.push(Fact::Composed("what Stop does", scope));
    if tabs == Some(0) {
        facts.push(Fact::Words(
            "tab check",
            "For this request, Farhelm won't stop anything in this session unless it can verify that no terminal tabs are open.",
        ));
    }
}

/// A session as separate facts: its title (when the helm knows it), its full reference with Copy, and its host. Kept
/// apart rather than joined into one value, because a title is agent text and could otherwise imitate the reference or
/// the host and make the card name a different session or machine than the one it acts on.
fn session_facts(role: Role, session: &ApprovalSession, facts: &mut Vec<Fact>) {
    let (key, id_key, host_key) = match role {
        Role::Source => (
            "copying session",
            "copied session id",
            "copied session's host",
        ),
        Role::Target => ("session", "session id", "session's host"),
    };
    facts.push(match &session.title {
        Some(title) => value(key, title),
        None => Fact::Words(key, "title unknown"),
    });
    facts.push(Fact::CopyIdentity(id_key, session.id.clone()));
    facts.push(match &session.host_name {
        Some(host) => value(host_key, host),
        None => Fact::Words(host_key, "unknown"),
    });
}

/// Which operation the user is approving. A direct agent runs its start command for both, and another agent's Restart
/// may fall back to it ([`farhelm_proto::AgentKind::restart_can_start_fresh`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Runs {
    /// A new session. Show what runs now and what a later Restart can run.
    Start,
    /// A plain Restart. Show the command it runs, and the start command too where it may run that one instead (R-6CE4M).
    Restart,
}

/// The heading qualifies the promise to resume whenever the card shows a fallback start command (R-6CE4M).
/// The supervisor chooses between the commands only after the agent stops, so even a session that would resume
/// right now gets the qualification. Command and legacy launches count too, by their stored agent kind.
fn restart_can_start_fresh(launch: &SessionLaunch) -> bool {
    launch.display_resume().is_some() && launch.agent_kind().restart_can_start_fresh()
}

/// Only a name the expanded card shows can restart the answer pause (R-4VRJV). In particular, a Prompt carries
/// a launch for its permission chip, but never names the agent. A new request kind has to decide this too.
pub(super) fn custom_agent_name(
    action: &ApprovalAction,
    collections: &Collections,
) -> Option<String> {
    let id = match action {
        ApprovalAction::Launch { launch, .. }
        | ApprovalAction::LaunchWithPrompt { launch, .. }
        | ApprovalAction::LaunchWithAgentWrapper { launch, .. }
        | ApprovalAction::LaunchWithConversation { launch, .. }
        | ApprovalAction::LaunchWithGoal { launch, .. }
        | ApprovalAction::Replace { launch, .. }
        | ApprovalAction::LaunchEnvironment { launch, .. } => launch.custom_agent(),
        ApprovalAction::Restart { launch, .. } | ApprovalAction::RestartWithGoal { launch, .. } => {
            launch.as_ref()?.custom_agent()
        }
        ApprovalAction::TemplateWrite { fields, .. }
        | ApprovalAction::TemplateWriteWithShortcuts { fields, .. }
        | ApprovalAction::TemplateDelete { fields, .. } => fields.custom_agent.as_ref()?.as_deref(),
        ApprovalAction::OpenUrl { .. }
        | ApprovalAction::Rename { .. }
        | ApprovalAction::Stop { .. }
        | ApprovalAction::Prompt { .. }
        | ApprovalAction::Delete { .. }
        | ApprovalAction::HostAdd { .. }
        | ApprovalAction::HostEdit { .. }
        | ApprovalAction::HostRemove { .. } => None,
    }?;
    Some(collections.get::<CustomAgent>(id)?.display_name.clone())
}

/// Two registrations can share a display name. Keep the ID visible even when the name is known (R-PQBQ7).
fn custom_agent_facts(id: &str, collections: &Collections, facts: &mut Vec<Fact>) {
    if let Some(agent) = collections.get::<CustomAgent>(id) {
        facts.push(value("custom agent", &agent.display_name));
    }
    facts.push(Fact::Identity("custom agent ID", id.to_owned()));
}

/// The Permissions row, launch choices and commands come from the launch the helm resolved for this card.
/// A later plain Restart skips the agent YOLO check, so the launch card also shows what Restart runs. For
/// a direct agent that's the same command, with the conversation supplied over the protocol. The one-time
/// conversation choice belongs to the request (see [`facts`]).
fn launch_facts(
    launch: &SessionLaunch,
    runs: Runs,
    collections: &Collections,
    facts: &mut Vec<Fact>,
) {
    facts.extend(Chips::of(launch, false, Detail::Launch(runs)).map(Fact::Permission));
    match launch {
        SessionLaunch::Agent { selection, .. } if selection.harness.is_shell() => {
            facts.push(value("shell", crate::harness::name(selection.harness)));
            if runs == Runs::Start {
                facts.push(boxed("command", &launch.display_command()));
            }
        }
        SessionLaunch::Agent { selection, .. } => {
            facts.push(Fact::Words(
                "agent",
                crate::harness::name(selection.harness),
            ));
            if let Some(id) = selection.custom_agent.as_deref() {
                custom_agent_facts(id, collections, facts);
            }
            facts.push(optional("model", selection.model.clone()));
            facts.push(optional("effort", selection.effort.as_ref().map(word)));
            if let Some(words) = &selection.permission_flags {
                facts.push(value(
                    "permission flags",
                    &farhelm_proto::join_permission_flags(words),
                ));
            }
            let protocol_resume = launch.resumable_without_cli_template();
            if runs == Runs::Start || protocol_resume {
                facts.push(boxed("command", &launch.display_command()));
            }
            facts.push(if protocol_resume {
                Fact::Words("restart", "runs this command and resumes the conversation")
            } else {
                resume(launch)
            });
        }
        SessionLaunch::Command(command) => {
            if runs == Runs::Start {
                facts.push(boxed("command", &command.command));
            }
            facts.push(resume(launch));
            if let Some(agent) = command.agent {
                facts.push(Fact::Words("declared agent", crate::harness::name(agent)));
                if let Some(id) = command.custom_agent.as_deref() {
                    custom_agent_facts(id, collections, facts);
                }
            }
        }
        SessionLaunch::Legacy { invocation, .. } => {
            if runs == Runs::Start {
                facts.push(boxed("command", invocation));
            }
            facts.push(resume(launch));
        }
    }
    if runs == Runs::Restart && restart_can_start_fresh(launch) {
        facts.push(boxed(
            "start command (runs only if no saved conversation is found)",
            &launch.display_command(),
        ));
    }
}

/// Only for launches that need a separate command to resume. For those, no command means no resume.
fn resume(launch: &SessionLaunch) -> Fact {
    launch
        .display_resume()
        .map_or(Fact::Words("resume command", "none"), |resume| {
            boxed("resume command", &resume)
        })
}

/// Every choice a template write or delete covers, including what the agent templates listing withholds (command
/// text). A field the template does not set is absent; an explicit removal shows as "none", so a card never presents
/// a cleared field as untouched or the other way round.
fn template_facts(
    fields: &TemplateFields,
    host_name: Option<&str>,
    collections: &Collections,
    facts: &mut Vec<Fact>,
) {
    if let Some(prompt) = &fields.prompt {
        facts.push(boxed("initial prompt", prompt));
    }
    if let Some(kind) = &fields.kind {
        facts.push(value("launch kind", &word(kind)));
    }
    if let Some(agent) = fields.agent {
        facts.push(Fact::Words("agent", crate::harness::name(agent)));
    }
    // Clearing the field is different from naming a registration that has since been deleted.
    if let Some(custom_agent) = &fields.custom_agent {
        match custom_agent {
            Some(id) => custom_agent_facts(id, collections, facts),
            None => facts.push(Fact::Words("custom agent", "none")),
        }
    }
    if let Some(model) = &fields.model {
        facts.push(optional("model", model.clone()));
    }
    if let Some(effort) = &fields.effort {
        facts.push(optional("effort", effort.as_ref().map(word)));
    }
    if let Some(permissions) = &fields.permissions {
        // The template's stored label, worded as the templates summary words it; never classified as a launch, since
        // A template's omitted choice uses the default for the new launch.
        facts.push(value(
            "permissions",
            &crate::templates::summary::permission_label(fields.agent, *permissions),
        ));
    }
    // The words themselves, as a launch card shows them: an agent can write a custom template's flags, which can make
    // the agent's command line run arbitrary commands, and approving a card that said only "custom" would approve
    // flags the user never saw.
    if let Some(words) = &fields.permission_flags {
        facts.push(value(
            "permission flags",
            &farhelm_proto::join_permission_flags(words),
        ));
    }
    if let Some(wrapper) = &fields.wrapper_prefix {
        facts.push(
            wrapper
                .as_ref()
                .map_or(Fact::Words("wrapper prefix", "none"), |words| {
                    boxed("wrapper prefix", &words.join(" "))
                }),
        );
    }
    // Old template records stay decodable, but their container settings no longer describe a runnable choice; a card
    // must not present them as launch options.
    if let Some(container) = &fields.container {
        facts.push(Fact::Words(
            "old container setting",
            if container.is_some() {
                farhelm_proto::RETIRED_CONTAINER_REASON
            } else {
                "remove old setting"
            },
        ));
    }
    if let Some(command) = &fields.command {
        facts.push(boxed("command", command));
    }
    if let Some(resume) = &fields.resume_command {
        facts.push(
            resume
                .as_ref()
                .map_or(Fact::Words("resume command", "none"), |resume| {
                    boxed("resume command", resume)
                }),
        );
    }
    if let Some(yolo) = fields.yolo {
        facts.push(Fact::Words("claimed YOLO", if yolo { "yes" } else { "no" }));
    }
    if let Some(identity) = &fields.host {
        facts.push(match host_name {
            Some(name) => value("host", name),
            // The install identity itself, when no registered host carries it now: the template still names it, and
            // the card must not guess why there is no name for it.
            None => Fact::Identity("host ID", identity.clone()),
        });
    }
    match &fields.destination {
        Some(TemplateDestination::Folder(folder)) => facts.push(value("folder", folder)),
        Some(TemplateDestination::Github(repo)) => {
            facts.push(value("managed checkout of", &format!("GitHub: {repo}")))
        }
        None => {}
    }
    if let Some(name) = &fields.name {
        facts.push(value("session title", name));
        facts.push(Fact::Words(
            "session title mode",
            match fields.name_kind {
                Some(TemplateNameKind::Fixed) => "fixed name",
                None | Some(TemplateNameKind::Base) => "base name",
            },
        ));
    }
}

/// A launch choice that may be left to the agent's default.
fn optional(key: &'static str, chosen: Option<String>) -> Fact {
    chosen.map_or(Fact::Words(key, "agent's default"), |chosen| {
        value(key, &chosen)
    })
}

/// Keep the wire spelling for launch kind and effort. Agent types have product names (R-PQBQ7).
fn word<T: serde::Serialize>(chosen: &T) -> String {
    serde_json::to_value(chosen)
        .ok()
        .and_then(|chosen| chosen.as_str().map(str::to_owned))
        .unwrap_or_default()
}

// ---- Permission chips -----------------------------------------------------------------------------------------------

/// A Permissions row: the shield the session list would draw for the launch, the chip's words, and, on a launch or
/// restart card, the guarded mode's own name and the stored workspace trust (R-BT402, R-HMFAM).
#[derive(Clone, Debug, PartialEq)]
pub struct Chips {
    /// The session list's classification ([`permission::permission`]), which decides the chip's drawing and whether it
    /// warns, so the card can never look safer than the session's row. Private because the shield type is
    /// crate-internal ([`crate::permission`]); [`Chips::icon`] and [`Chips::ink`] draw it.
    shield: Shield,
    /// Which of the shield's meanings the chip names.
    pub kind: ChipKind,
    /// The wording for a YOLO chip on an approval that resumes or sends input to an existing agent.
    action_description: Option<&'static str>,
    /// The agent's own name for its guarded mode ("Guarded · Claude auto mode"), on a launch or restart card whose
    /// stored permission is Guarded.
    pub guarded: Option<&'static str>,
    /// The trust chip describes what the launch allows. An omitted override may still let Codex save trust.
    pub trust: Option<&'static str>,
    /// Explain both an explicit grant and the consequence of letting Codex decide.
    trust_description: Option<&'static str>,
}

/// What the chip names. Several share a shield; the words tell them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipKind {
    Yolo,
    Guarded,
    Unknown,
    Approve,
    SmartApprove,
    Chat,
    /// A command launch asserted YOLO: the launching user's or agent's unchecked claim.
    AssertedYolo,
    /// A command launch asserted not YOLO: an unchecked claim too.
    AssertedNotYolo,
}

/// The action the user is approving. Start and Restart add stored permission and trust details. Prompt shows only
/// the target's chip. The same YOLO shield can accompany any of the three actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Detail {
    Launch(Runs),
    Prompt(Option<farhelm_proto::direct_agent::permissions::PermissionSummary>),
}

/// Both cards need this explanation because the saved chip alone
/// can't describe today's check (R-HMFAM).
const CLAUDE_CURRENT_TRUST: &str = "Requires folder trust in Settings → Agents → Claude Code, even on Restart. Project hooks, commands and servers can run without asking.";
/// The chip explains what the recorded trust choice allows. Directory scope depends on the harness.
pub const TRUSTED_WORKSPACE: &str = "Enabled in Settings, or automatically for sandbox and container sessions. Repository hooks, settings, and commands can run without asking.";
/// The direct agent has its own Settings page but the switch lives on terminal Codex's page.
pub(super) const CODEX_TRUSTED_WORKSPACE: &str = "Enabled in Settings → Agents → Codex, or automatically in the \
    session's own sandbox or container. Repository hooks, settings, and commands can run without asking.";
const STORED_TRUSTED_WORKSPACE: &str = "Saved when this session was started. Repository hooks, settings, and commands can run without asking.";
/// Grok saves the folder, or the git repository around it, when it starts with trust on, so Allow reaches past this
/// session (R-NGR7Y).
pub(super) const REMEMBERED_TRUSTED_WORKSPACE: &str = "Enabled in Settings → Agents → Grok Build 2.x, or automatically \
    in the session's own sandbox or container. Repository hooks, settings, and commands can run without asking. Grok \
    keeps trusting the folder, or its whole git repository, after the session ends and outside Farhelm.";
const STORED_REMEMBERED_TRUSTED_WORKSPACE: &str = "Saved when this session was started. Repository hooks, settings, \
    and commands can run without asking. Grok keeps trusting the folder, or its whole git repository, after the session \
    ends and outside Farhelm.";
/// For a session saved with Grok's `--cwd` before Farhelm refused it. Grok trusts that folder, and the card shows no
/// folder that it could mean instead. Farhelm doesn't work out where a relative one leads.
const STORED_OWN_FOLDER_TRUSTED_WORKSPACE: &str = "Saved when this session was started. Repository hooks, settings, \
    and commands can run without asking. Grok trusts the folder given by --cwd in the flags shown, or its whole git \
    repository, which may not be the session's folder. It keeps trusting it after the session ends and outside Farhelm.";
/// The same effect when the user wrote the option and Farhelm added none. It names that source, because the switch in
/// Settings is off and turning it off again changes nothing. It fits Start and Restart, which both carry the flags.
pub(super) const OWN_FLAG_TRUSTED_WORKSPACE: &str = "Set by a trust flag in this launch's Custom permission flags, not \
    Settings. Repository hooks, settings, and commands can run without asking. Grok keeps trusting the folder, or its \
    whole git repository, after the session ends and outside Farhelm.";
/// [`STORED_OWN_FOLDER_TRUSTED_WORKSPACE`] when the trust is the user's own flag too.
const OWN_FLAG_OWN_FOLDER_TRUSTED_WORKSPACE: &str = "Set by a trust flag in this launch's Custom permission flags, not \
    Settings. Repository hooks, settings, and commands can run without asking. Grok trusts the folder given by --cwd in \
    the flags shown, or its whole git repository, which may not be the session's folder. It keeps trusting it after the \
    session ends and outside Farhelm.";
/// The approval covers a particular launch. The switch in Settings may have changed since the request.
const CODEX_START_TRUST_WARNING: &str = "Farhelm leaves folder trust to Codex for this session. If the project \
    has no saved trust choice, Codex (Farhelm) can save trust automatically before your first message when it has \
    write access. Later Codex sessions can then load the project's settings.";
/// Restart keeps the original launch's choice even if the user has since turned on automatic trust.
const CODEX_RESTART_TRUST_WARNING: &str = "Farhelm left folder trust to Codex when this session started. If the project \
    has no saved trust choice, Codex (Farhelm) can save trust automatically before your first message when it has \
    write access. Later Codex sessions can then load the project's settings.";

impl Chips {
    /// The card has a Permissions row only for launches with a shield.
    fn of(launch: &SessionLaunch, screen_yolo: bool, detail: Detail) -> Option<Self> {
        let shield = match detail {
            Detail::Launch(_) => permission::permission(launch, screen_yolo),
            Detail::Prompt(summary) => {
                permission::session_shield(launch, screen_yolo, summary, false)
            }
        }?;
        let kind = ChipKind::of(shield, launch);
        let selection = launch
            .agent_selection()
            .filter(|_| matches!(detail, Detail::Launch(_)));
        let (trust, trust_description) = match (selection, detail) {
            (Some(selection), Detail::Launch(runs)) => match selection.workspace_trust {
                Some(true) => (
                    Some("Trusted workspace"),
                    Some(match runs {
                        Runs::Start | Runs::Restart
                            if selection.harness.requires_claude_consent() =>
                        {
                            CLAUDE_CURRENT_TRUST
                        }
                        Runs::Start if crate::harness::codex_can_save_trust(selection.harness) => {
                            CODEX_TRUSTED_WORKSPACE
                        }
                        Runs::Start if !selection.harness.lasting_trust_options().is_empty() => {
                            REMEMBERED_TRUSTED_WORKSPACE
                        }
                        Runs::Restart if selection.names_its_own_folder() => {
                            STORED_OWN_FOLDER_TRUSTED_WORKSPACE
                        }
                        Runs::Restart if !selection.harness.lasting_trust_options().is_empty() => {
                            STORED_REMEMBERED_TRUSTED_WORKSPACE
                        }
                        Runs::Start => TRUSTED_WORKSPACE,
                        Runs::Restart => STORED_TRUSTED_WORKSPACE,
                    }),
                ),
                // Farhelm chose no trust, but the user's own flag grants it just the same.
                Some(false) | None if selection.brings_lasting_trust() => (
                    Some("Trusted workspace"),
                    Some(if selection.names_its_own_folder() {
                        OWN_FLAG_OWN_FOLDER_TRUSTED_WORKSPACE
                    } else {
                        OWN_FLAG_TRUSTED_WORKSPACE
                    }),
                ),
                // Neither value forces an untrusted folder in Codex (Farhelm).
                Some(false) | None if crate::harness::codex_can_save_trust(selection.harness) => (
                    Some("Codex decides"),
                    Some(match runs {
                        Runs::Start => CODEX_START_TRUST_WARNING,
                        Runs::Restart => CODEX_RESTART_TRUST_WARNING,
                    }),
                ),
                Some(false) => (Some("Not trusted"), None),
                None => (None, None),
            },
            _ => (None, None),
        };
        let action_description = match (kind, detail) {
            (ChipKind::Yolo, Detail::Launch(Runs::Restart)) => {
                Some("Restarting doesn't check the host's YOLO setting")
            }
            (ChipKind::Yolo, Detail::Prompt(_)) => {
                Some("Sends a prompt to the existing session without starting an agent")
            }
            _ => None,
        };
        Some(Chips {
            shield,
            kind,
            action_description,
            guarded: selection
                .filter(|_| kind == ChipKind::Guarded)
                .and_then(|selection| words::guarded_mode_name(selection.harness)),
            trust,
            trust_description,
        })
    }

    /// Explain when the saved trust chip alone can't describe Restart (R-HMFAM).
    pub(crate) fn trust_description(&self) -> Option<&'static str> {
        self.trust_description
    }

    /// The session list's shield for the launch.
    pub(crate) fn shield(&self) -> Shield {
        self.shield
    }

    /// The shield's drawing, as the session list draws it.
    pub fn icon(&self) -> crate::assets::Icon {
        self.shield().icon()
    }

    /// The shield's ink, as an unselected session row inks it.
    pub fn ink(&self, palette: &crate::theme::Palette) -> crate::theme::Token {
        self.shield().ink(palette)
    }

    /// Warn for any launch represented by the YOLO shield, including an
    /// agent launch without a recorded permission mode.
    pub fn warning(&self) -> bool {
        self.shield() == Shield::Yolo
    }

    /// The words beside the chip. Describe what the approval does when a YOLO session is restarted or receives a
    /// prompt, since the usual YOLO explanation is about starting a session.
    pub fn description(&self) -> &str {
        self.action_description
            .or(self.guarded)
            .unwrap_or(self.kind.description())
    }
}

impl ChipKind {
    /// The chip's meaning, from the session list's shield and the launch. The shield decides; the launch only names
    /// which of the shield's meanings it is, so this can never name a meaning safer than the shield.
    fn of(shield: Shield, launch: &SessionLaunch) -> Self {
        match (shield, launch) {
            (Shield::Yolo, SessionLaunch::Command(command)) if command.yolo => {
                ChipKind::AssertedYolo
            }
            (Shield::Yolo, _) => ChipKind::Yolo,
            (Shield::Shielded, SessionLaunch::Agent { selection, .. }) => {
                match selection.harness.stored_permission(selection.permissions) {
                    Some(LaunchPermission::Guarded) => ChipKind::Guarded,
                    Some(LaunchPermission::Approve) => ChipKind::Approve,
                    Some(LaunchPermission::SmartApprove) => ChipKind::SmartApprove,
                    Some(LaunchPermission::Chat) => ChipKind::Chat,
                    // The shield never calls these shielded; were that rule to change, say nothing reassuring.
                    Some(LaunchPermission::Yolo | LaunchPermission::Custom) | None => {
                        ChipKind::Unknown
                    }
                }
            }
            (Shield::Shielded, SessionLaunch::Command(_)) => ChipKind::AssertedNotYolo,
            (Shield::Shielded, SessionLaunch::Legacy { .. }) | (Shield::Unknown, _) => {
                ChipKind::Unknown
            }
        }
    }

    /// The chip's words.
    pub const fn label(self) -> &'static str {
        match self {
            ChipKind::Yolo => "YOLO",
            ChipKind::Guarded => "Guarded",
            ChipKind::Unknown => "Unknown",
            ChipKind::Approve => "Approve",
            ChipKind::SmartApprove => "Smart approve",
            ChipKind::Chat => "Chat",
            ChipKind::AssertedYolo => "Claimed YOLO",
            ChipKind::AssertedNotYolo => "Claimed not YOLO",
        }
    }

    /// What the meaning is, beside the chip.
    pub const fn description(self) -> &'static str {
        match self {
            ChipKind::Yolo => "Subject to the host's YOLO setting",
            ChipKind::Guarded => "Guarded permission mode",
            ChipKind::Unknown => "Older session command — permissions weren't recorded",
            ChipKind::AssertedYolo => "Marked as YOLO when launched — not verified by Farhelm",
            ChipKind::AssertedNotYolo => {
                "Marked as non-YOLO when launched — not verified by Farhelm"
            }
            ChipKind::Approve => "Approve permission mode",
            ChipKind::SmartApprove => "Smart approve permission mode",
            ChipKind::Chat => "Chat permission mode",
        }
    }
}

// ---- Notes ----------------------------------------------------------------------------------------------------------

/// Keep the wrapper's label and warning together. A named launch can also carry a template's prefix, which
/// appears in the command but doesn't require the separate approval for an agent's choice (R-H87KX).
fn has_agent_wrapper(action: &ApprovalAction) -> bool {
    matches!(
        action,
        ApprovalAction::LaunchWithAgentWrapper { .. }
            | ApprovalAction::Replace {
                agent_wrapper: true,
                ..
            }
            | ApprovalAction::LaunchWithConversation {
                agent_wrapper: true,
                ..
            }
            | ApprovalAction::LaunchWithGoal {
                agent_wrapper: true,
                ..
            }
    )
}

/// The notes that close the card's own text, in order ([`Card::notes`]).
fn notes(action: &ApprovalAction) -> Vec<&'static str> {
    let mut notes = Vec::new();
    if has_agent_wrapper(action) {
        notes.push(
            "The agent supplied this wrapper. Farhelm can't inspect what it runs, so you need to \
             allow it explicitly.",
        );
    }
    if let ApprovalAction::HostRemove { .. } = action {
        notes.push(crate::hosts::remove::EXPLANATION);
    }
    if let ApprovalAction::HostAdd { .. }
    | ApprovalAction::HostEdit { .. }
    | ApprovalAction::HostRemove { .. } = action
    {
        notes.push(
            "Each host change needs your approval, even when the requesting host can run Farhelm commands without \
             asking.",
        );
    }
    notes
}

// ---- Answers --------------------------------------------------------------------------------------------------------

/// One answer button.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    /// What the button answers.
    pub answer: ApprovalAnswer,
    /// Its words.
    pub label: AnswerLabel,
    /// Its hover help.
    pub help: AnswerHelp,
    /// Whether it is the card's main action, drawn in the primary fill.
    pub primary: bool,
}

/// An answer button's words: the app's own, or a sentence that names the requesting host as host text.
#[derive(Clone, Debug, PartialEq)]
pub enum AnswerLabel {
    Words(&'static str),
    /// "Always allow on <host> only" ([`ON_HOST_ONLY`] around the host).
    OnHostOnly(HostSentence),
    /// "Always allow from <host>" ([`FROM_HOST`] before the host).
    FromHost(HostSentence),
}

/// The narrow grant's label around the requesting host's name.
pub const ON_HOST_ONLY: (&str, &str) = ("Always allow on ", " only");
/// The fleet-wide grant's label before the requesting host's name.
pub const FROM_HOST: &str = "Always allow from ";
/// The narrow grant's help around the requesting host's name, which appears twice: between the first and second
/// pieces and between the second and third.
pub const OWN_HOST_HELP: [&str; 3] = [
    "Let agents on ",
    " start, stop, restart, rename, replace, and delete sessions on ",
    " without asking. This doesn't cover other hosts or launch templates. Some session actions still need approval.",
];

/// An answer button's hover help.
#[derive(Clone, Debug, PartialEq)]
pub enum AnswerHelp {
    Words(&'static str),
    /// The narrow grant's help, which names the requesting host twice ([`OWN_HOST_HELP`] around it), so a reader
    /// learns that it covers session actions on that host alone.
    OwnHost(HostSentence),
}

/// Help for the answers that send Allow immediately. Adding a host first opens the Add host dialog.
pub const ALLOW_HELP: &str = "Allow this request once";
/// Deny's help, also on Dismiss.
pub const DENY_HELP: &str = "Decline this request and tell the agent";
/// Tunnel and open's help. The old app's button carried none; the component layer requires one, so this states what
/// R-Q7TQ3 says the answer does.
pub const TUNNEL_HELP: &str = "Open this remote port in your browser through a tunnel";

/// Build the buttons in display order (R-KWAT6). Put an eligible host-only grant
/// before the fleet-wide one. A host add's Allow opens the add dialog.
/// A remote loopback request offers one-time answers even without a tunnel (R-HEH9R).
fn answers(
    approval: &PendingApproval,
    loopback: Option<TunnelOffer>,
    host: &HostSentence,
) -> Vec<Answer> {
    let tunnel_offered = loopback == Some(TunnelOffer::Offered);
    let action = &approval.action;
    let preapproved = matches!(
        action,
        ApprovalAction::OpenUrl {
            preapproved: true,
            ..
        }
    );
    let mut answers = Vec::new();
    if tunnel_offered {
        answers.push(Answer {
            answer: ApprovalAnswer::TunnelAndOpen,
            label: AnswerLabel::Words("Tunnel and open"),
            help: AnswerHelp::Words(TUNNEL_HELP),
            primary: true,
        });
    }
    answers.push(Answer {
        answer: ApprovalAnswer::Allow,
        label: AnswerLabel::Words(match action {
            ApprovalAction::HostAdd { .. } => "Review host…",
            _ if loopback.is_some() || preapproved => "Open",
            _ => "Allow",
        }),
        help: AnswerHelp::Words(match action {
            ApprovalAction::HostAdd { .. } => "Review the host details before adding it",
            _ => ALLOW_HELP,
        }),
        primary: !tunnel_offered,
    });
    if !preapproved && loopback.is_none() && !action.requires_direct_allow() {
        if approval.own_host_session_action {
            answers.push(Answer {
                answer: ApprovalAnswer::AlwaysAllowOwnHost,
                label: AnswerLabel::OnHostOnly(host.clone()),
                help: AnswerHelp::OwnHost(host.clone()),
                primary: false,
            });
        }
        answers.push(Answer {
            answer: ApprovalAnswer::AlwaysAllow,
            label: AnswerLabel::FromHost(host.clone()),
            help: AnswerHelp::Words(always_allow_help(action)),
            primary: false,
        });
    }
    answers.push(Answer {
        answer: ApprovalAnswer::Deny,
        label: AnswerLabel::Words(if preapproved { "Dismiss" } else { "Deny" }),
        help: AnswerHelp::Words(DENY_HELP),
        primary: false,
    });
    answers
}

impl Answer {
    /// Keep the explanation tied to the actual offer. A one-time answer never changes a host setting.
    fn grant_note(&self, warning: &str) -> Option<(&'static str, String)> {
        match (&self.answer, &self.help) {
            (ApprovalAnswer::AlwaysAllowOwnHost, _) => Some((
                "local-grant",
                format!(
                    "“Always allow on … only” — Agents can manage sessions on the requesting host. \
                     This doesn't cover other hosts or launch templates. Some actions still need approval. \
                     To undo this, turn off “Manage sessions on this host without asking” \
                     under Permissions in that host's settings.{warning}"
                ),
            )),
            (ApprovalAnswer::AlwaysAllow, AnswerHelp::Words(help)) => {
                Some(("grant", format!("“Always allow from …” — {help}{warning}")))
            }
            _ => None,
        }
    }
}

/// What Always allow leaves on and where to turn it off. Link permissions cover only their own category.
/// The request names the host but doesn't give its kind. The same-host offer can't tell us either (R-P5Y0N),
/// so describe confinement conditionally.
fn always_allow_help(action: &ApprovalAction) -> &'static str {
    match action {
        ApprovalAction::OpenUrl {
            local_network: true,
            ..
        } => {
            "Agents on the requesting host can open local-network links in your browser without asking. This covers only local-network links. \
             To undo this, turn off “Open local-network links without asking” under Permissions in that host's settings."
        }
        ApprovalAction::OpenUrl {
            local_network: false,
            ..
        } => {
            "Agents on the requesting host can open public links in your browser without asking. This covers only public links. \
             To undo this, turn off “Open links without asking” under Permissions in that host's settings."
        }
        _ => {
            "Agents on the requesting host can manage sessions on any host and change or delete launch templates without asking. \
              Agents in a session's own sandbox or container can only manage sessions there. Some actions still need approval. \
              To undo this, turn off “Run farhelm commands without asking” under Permissions \
              in the requesting host's settings."
        }
    }
}
