//! The last checks after stopping and the new agent's share of publication.
//!
//! Restart continues the session's agent. An in-place Replace keeps only
//! session state and, between chats, undelivered messages. The same rule
//! applies when a start was inconclusive or the store couldn't undo it.
//! In particular the old agent's host is never a source of history then.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use farhelm_proto::{LaunchOrder, SessionInfo, SessionLaunch, SessionStatus};

use super::direct_agents::runs_direct;
use super::relaunch::{OldAgent, ReplaceFailure, ReplaceOpening};
use super::replace::{Prepared, ReplaceRequest};
use super::{
    ActivitySample, KeyedGuard, RunCells, SessionEntry, Supervisor, initial_permission_summary,
    launch_scope_unit,
};
use crate::agent_kind::IntegrationSnapshot;
use crate::direct_agent::DirectAgentHandle;
use crate::direct_agent::runtime::Recovery;
use crate::hosts::HostTerminal;
use crate::store::{LastOutcome, RelaunchClaim, Replacement, TerminalKind};

/// The old host still owns its history until the new one is published.
/// Only the projected undelivered list can cross that boundary. The last
/// conversation is for the notice alone, never for the new launch or undo.
pub(super) struct Stopped<O> {
    pub(super) old: O,
    pub(super) highest: Option<i64>,
    pub(super) kept_later: bool,
    pub(super) conversation: Option<String>,
    pub(super) carry: Recovery,
}

impl Supervisor {
    /// Choose whether to install a runtime under the lock that fences
    /// publication against orderly stop. The old terminal's held row
    /// protects its socket until cleanup. Only its tabs change hands here.
    pub(super) async fn publish_fresh(
        &self,
        build: impl FnOnce() -> SessionEntry,
    ) -> Arc<SessionEntry> {
        let mut sessions = self.sessions.lock().await;
        let entry = Arc::new(build());
        sessions.insert(entry.info.id.clone(), Arc::clone(&entry));
        self.release_relaunch_tabs(&entry.info.id);
        self.fence_republished_tabs(&entry.session.host_tabs);
        entry
    }

    /// Choose the stop by the current agent. The caller still holds
    /// admission, the session locks and any claim on a named conversation.
    pub(super) async fn stop_and_replace(
        self: &Arc<Self>,
        entry: &Arc<SessionEntry>,
        request: &ReplaceRequest,
        prepared: Prepared,
        lifecycle: &KeyedGuard,
    ) -> Result<SessionInfo, ReplaceFailure> {
        if runs_direct(entry.snapshot.kind) {
            let stopped = self
                .stop_chat_for_replace(entry, request, &prepared, lifecycle)
                .await?;
            self.start_replacement(entry, request, prepared, stopped)
                .await
        } else {
            let stopped = self
                .stop_terminal_for_replace(entry, request, &prepared, lifecycle)
                .await?;
            self.start_replacement(entry, request, prepared, stopped)
                .await
        }
    }

    /// A report or a goal can change right up to the stop. A refusal here
    /// leaves the old agent stopped, but a chat can still reopen its history.
    /// Once the claim is attempted, relaunch owns that recovery as well.
    async fn start_replacement<O: OldAgent>(
        &self,
        entry: &Arc<SessionEntry>,
        request: &ReplaceRequest,
        prepared: Prepared,
        stopped: Stopped<O>,
    ) -> Result<SessionInfo, ReplaceFailure> {
        if let Some(on_stop) = self.seams.faults.restart_stopped() {
            on_stop();
        }
        self.capture_pass(true).await;
        let checked: anyhow::Result<_> = async {
            self.recheck_replace_goal(request, &prepared).await?;
            let scoped = self.scope_selected(&entry.info.id).await?;
            // A late hook can still commit after the drain. Keep the
            // capture stable until the claim fences the old generation.
            let capture = self.capture_locks.claim(&entry.info.id).await;
            let conversation = match stopped.conversation.as_ref() {
                Some(id) => Some(id.clone()),
                // If the row is gone, let the claim handle deletion
                // rather than reopening a chat that no longer exists.
                None => self
                    .store
                    .session(&entry.info.id)
                    .await?
                    .and_then(|row| row.captured_conversation),
            };
            Ok((scoped, conversation, capture))
        }
        .await;
        let (scoped, conversation, capture) = match checked {
            Ok(values) => values,
            Err(error) => {
                stopped.old.refused(self).await;
                return Err(ReplaceFailure::Stopped(error.context(
                    "The old agent was stopped. Farhelm couldn't start its replacement",
                )));
            }
        };
        let kind = if runs_direct(prepared.launch.agent_kind()) {
            TerminalKind::AgentHost
        } else {
            TerminalKind::Host
        };
        let opening = ReplaceOpening {
            capture,
            scoped,
            highest: stopped.highest,
            kept_later: stopped.kept_later,
            replacement: Replacement {
                expected_generation: request.expected_generation,
                expected_agent_instance: request.expected_agent_instance.clone(),
                title: request.title.clone(),
                canonical_cwd: prepared.launch_cwd.clone(),
                launch: prepared.launch.clone(),
                kind,
                setup_persistent_hooks_on_create: request.setup_persistent_hooks,
                notification: crate::service::notifications::replacement_notice(
                    &entry.info.launch,
                    conversation.as_deref(),
                ),
            },
        };
        // The new host depends only on the checked launch. In particular
        // a terminal never takes a chat's fallback into its session entry.
        match kind {
            TerminalKind::AgentHost => {
                super::direct_agents::replace(
                    self,
                    entry,
                    request,
                    prepared,
                    opening,
                    stopped.old,
                    stopped.carry,
                )
                .await
            }
            TerminalKind::Host => {
                super::host_restart::replace(self, entry, request, prepared, opening, stopped.old)
                    .await
            }
        }
    }
}

/// What a new agent owns independently of its runtime. Keep a fallback for
/// a chat that never answers, even though the same messages are also in the
/// new host's initial checkpoint. Adoption makes the host authoritative.
pub(super) struct FreshAgent {
    title: String,
    canonical_cwd: String,
    pub(super) prompts: Option<Arc<Recovery>>,
}

impl FreshAgent {
    /// The title stays unless explicitly changed. An older session can
    /// gain its first canonical path in the same claim.
    pub(super) fn new(
        entry: &SessionEntry,
        opening: &ReplaceOpening,
        prompts: Option<Arc<Recovery>>,
    ) -> Self {
        Self {
            title: opening
                .replacement
                .title
                .clone()
                .unwrap_or_else(|| entry.info.title.clone()),
            canonical_cwd: opening.replacement.canonical_cwd.clone(),
            prompts,
        }
    }

    /// Build from the new launch, including when nothing answered for it.
    /// A later report to the previous entry must never set this one's offer.
    /// Keep the activity cells and any pending work timestamp across the swap.
    pub(super) fn entry(
        &self,
        previous: &SessionEntry,
        launch: &SessionLaunch,
        claim: &RelaunchClaim,
        terminal: Option<HostTerminal>,
        direct: Option<DirectAgentHandle>,
        outcome: LastOutcome,
    ) -> SessionEntry {
        let generation = claim.generation;
        let snapshot = IntegrationSnapshot::of(launch);
        let session = previous.session.clone();
        let id = &previous.info.id;
        let info = SessionInfo {
            id: id.clone(),
            title: self.title.clone(),
            cwd: previous.info.cwd.clone(),
            canonical_cwd: Some(self.canonical_cwd.clone()),
            creation_seq: previous.info.creation_seq,
            created_at: previous.info.created_at,
            last_activity_at: session.last_activity_at.load(Ordering::Relaxed),
            last_work_started_at: session.last_work_started_at.load(Ordering::Relaxed),
            invocation: launch.display_command(),
            agent_kind: snapshot.kind,
            launch: launch.clone(),
            launch_order: LaunchOrder::Known(generation),
            permission_summary: initial_permission_summary(snapshot.kind, generation),
            restart_offer: snapshot.restart_offer(None, 0),
            tracking_skip: None,
            persistent_hook_setup: Default::default(),
            terminal_missing: direct.as_ref().map_or_else(
                || crate::service::status::agent_terminal_missing(terminal.as_ref()),
                |runtime| runtime.status().host_missing(),
            ),
            screen_yolo: false,
            claude_trust_prompt: false,
            unknown_authoritative: false,
            workspace_trust_prompt: false,
            unsaved_conversation: None,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
            status: SessionStatus::Unknown,
            annotation: None,
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        let mut run = RunCells::new_agent(
            direct.as_ref(),
            outcome,
            ActivitySample::replacement(&previous.run.activity),
            false,
            None,
        );
        // While connected, the runtime owns recovery through adoption.
        if direct.is_none() {
            run.previous_prompts = self.prompts.clone();
        }
        SessionEntry {
            info,
            terminal,
            direct,
            session,
            snapshot,
            canonical_cwd: Some(self.canonical_cwd.clone()),
            generation,
            agent_instance: claim.agent_instance.clone(),
            scope: launch_scope_unit(id, generation, claim.scoped),
            run,
        }
    }
}
