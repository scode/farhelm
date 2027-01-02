//! The last checks after stopping and the new agent's share of publication.
//!
//! Restart continues the session's agent. An in-place Replace keeps only
//! session state and, between chats, undelivered messages. The same rule
//! applies when a start was inconclusive or the store couldn't undo it.
//! In particular the old agent's host is never a source of history then.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use anyhow::Context;
use farhelm_proto::{LaunchOrder, SessionInfo, SessionLaunch, SessionStatus};

use super::direct_agents::runs_direct;
use super::relaunch::{OldAgent, ReplaceFailure, ReplaceOpening};
use super::replace::{NeedsCleanup, NeedsUnknownConsent, Prepared, ReplaceRequest, Source};
use super::{
    ActivitySample, KeyedGuard, RunCells, SessionEntry, Supervisor, initial_permission_summary,
    launch_scope_unit,
};
use crate::agent_kind::IntegrationSnapshot;
use crate::direct_agent::DirectAgentHandle;
use crate::direct_agent::runtime::Recovery;
use crate::hosts::HostTerminal;
use crate::service::session_hosts::LaunchFiles;
use crate::service::status::{TerminalEvidence, entry_evidence};
use crate::store::{LastOutcome, RelaunchClaim, Replacement, TerminalKind};

/// A readable old host still owns its history until the new one is published.
/// Only the projected undelivered list can cross that boundary. The last
/// conversation is for the notice alone, never for the new launch or undo.
pub(super) struct Stopped<O> {
    pub(super) old: O,
    pub(super) highest: Option<i64>,
    pub(super) kept_later: bool,
    pub(super) conversation: Option<String>,
    pub(super) carry: Recovery,
}

/// An unreadable host, or one belonging to another agent, has already
/// ended before the claim. Undo can restore only the record. In
/// particular, don't reconnect a socket that could change hands.
struct Lost<'a>(&'a Arc<SessionEntry>);

impl OldAgent for Lost<'_> {
    fn gone(&self) -> anyhow::Error {
        anyhow::anyhow!("The session was deleted while its agent was being replaced.")
    }

    /// A restored exit can describe the wrong agent. Keep the listing
    /// unknown until the next supervisor judges the record afresh. A
    /// known socket needs a non-retrying placeholder so readoption won't
    /// turn its absence into a newly confirmed exit.
    async fn restore(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        error: anyhow::Error,
        undo: anyhow::Result<Option<i64>>,
    ) -> anyhow::Error {
        if let Ok(Some(generation)) = undo {
            let entry = super::relaunch::restored_entry(self.0, claim);
            let terminal = entry
                .terminal
                .as_ref()
                .filter(|host| host.socket().file_name().is_some())
                .map(|host| super::host_handover::other_agent_placeholder(host.socket(), None));
            let mut restored = super::relaunched_entry_with(
                &entry,
                entry.info.clone(),
                terminal,
                None,
                generation,
                launch_scope_unit(&entry.info.id, generation, claim.prior.scoped),
                claim.prior.outcome.clone(),
                claim.prior.launch_boot_ended,
            );
            let run = &mut Arc::get_mut(&mut restored)
                .expect("new unpublished entry")
                .run;
            run.recovery = super::LaunchRecovery::Unreadable;
            run.tracking_skip = entry.run.tracking_skip;
            let mut sessions = sup.sessions.lock().await;
            sessions.insert(entry.info.id.clone(), restored);
            sup.fence_republished_tabs(&entry.session.host_tabs);
            drop(sessions);
            sup.hint_sessions_changed();
        }
        error
    }

    async fn end_old(&self, _sup: &Supervisor, _interrupted: bool) {}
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
        files: LaunchFiles,
    ) -> Result<SessionInfo, ReplaceFailure> {
        // A chat without a runtime may have a readable checkpoint. Give
        // it the ordinary chance to recover undelivered messages before
        // deciding that its history is lost. A mixed launch can't use
        // either host's reading to speak for both.
        let chat = runs_direct(entry.snapshot.kind);
        let ordinary = if chat {
            entry.terminal.is_none()
                && entry.run.recovery != super::LaunchRecovery::Mixed
                && entry
                    .direct
                    .as_ref()
                    .is_none_or(|old| old.status().agent_running().is_some())
        } else {
            // A failed confirmation write leaves even a readable terminal
            // marked Launching. Admission still requires separate
            // consent, but keep that terminal for undo if the start fails.
            match entry_evidence(entry) {
                TerminalEvidence::Owned(_) => true,
                TerminalEvidence::Unattributed => false,
                TerminalEvidence::Absent => {
                    *entry.run.outcome.lock().expect("outcome mutex poisoned")
                        != LastOutcome::Launching
                }
            }
        };
        if ordinary {
            let refusal = if chat {
                match self
                    .stop_chat_for_replace(entry, request, &prepared, lifecycle, &files)
                    .await
                {
                    Ok(stopped) => {
                        return self
                            .start_replacement(entry, request, prepared, stopped)
                            .await;
                    }
                    Err(error) => error,
                }
            } else {
                match self
                    .stop_terminal_for_replace(entry, request, &prepared, lifecycle, &files)
                    .await
                {
                    Ok(stopped) => {
                        return self
                            .start_replacement(entry, request, prepared, stopped)
                            .await;
                    }
                    Err(error) => error,
                }
            };
            // Only a pre-stop observation can change the stop method.
            // Reuse the admission listing. The same lifecycle claim
            // protects it throughout both attempts.
            let ReplaceFailure::Refused(error) = &refusal else {
                return Err(refusal);
            };
            match error.downcast_ref::<NeedsCleanup>() {
                None => return Err(refusal),
                Some(NeedsCleanup::OtherAgent) if request.source == Source::Agent => {
                    return Err(refusal);
                }
                Some(NeedsCleanup::LostRuntime) => (),
                Some(_) if !request.allow_unknown => {
                    return Err(ReplaceFailure::Refused(NeedsUnknownConsent.into()));
                }
                Some(_) => (),
            }
        }
        let stopped = self
            .stop_lost_agent(entry, request, &prepared, lifecycle, files)
            .await?;
        self.start_replacement(entry, request, prepared, stopped)
            .await
    }

    /// A restored backup can lack records for entire launches. Look
    /// for all launch scopes and leave the tabs' separate scopes alone.
    pub(super) async fn lost_agent_scopes(&self, id: &str) -> anyhow::Result<Vec<String>> {
        let Some(pattern) = crate::scope::launch_unit_glob(id) else {
            return Ok(Vec::new());
        };
        self.seams
            .scopes
            .units_matching(&pattern)
            .await
            .context("Farhelm couldn't check this session's agent processes. Try again.")
    }

    /// Use Delete's authority over the agent only. No stop before every
    /// host has passed preflight. No claim before every host has ended.
    async fn stop_lost_agent<'a>(
        &self,
        entry: &'a Arc<SessionEntry>,
        request: &ReplaceRequest,
        prepared: &Prepared,
        lifecycle: &KeyedGuard,
        files: LaunchFiles,
    ) -> Result<Stopped<Lost<'a>>, ReplaceFailure> {
        // This path ends the chat without reading its host. A batch
        // can't authorize that loss even if the row shows an exit.
        if request.source == Source::Bulk && runs_direct(entry.snapshot.kind) {
            return Err(ReplaceFailure::Refused(
                super::RequestError::bulk_unverified().into(),
            ));
        }
        let id = &entry.info.id;
        let mut hosts = self
            .replacement_hosts(entry, files, request.source != Source::Agent)
            .await?;
        if !hosts.check_consent(request.allow_unknown) {
            return Err(ReplaceFailure::Refused(NeedsUnknownConsent.into()));
        }
        let mut units =
            super::ScopeUnits::recorded(entry.scope.clone()).with_main_launch(&entry.info.launch);
        units.extend_derived(
            hosts
                .generations
                .iter()
                .copied()
                .chain([entry.generation])
                .filter_map(|generation| crate::scope::unit_name(id, generation)),
        );
        units.extend_derived(self.lost_agent_scopes(id).await?);
        units.require_sweep();
        hosts.roots.extend(
            entry
                .run
                .leftover_child_root()
                .map_err(anyhow::Error::msg)?,
        );
        self.recheck_bulk_replace(entry, request).await?;
        self.recheck_replace_goal(request, prepared).await?;
        if super::replace::unknown_agent(entry) {
            request.check_unknown(entry)?;
        }
        if entry.direct.is_none() {
            // A spare can send a perfectly readable terminal down
            // this path. Its work may have changed during preflight.
            if !runs_direct(entry.snapshot.kind)
                && matches!(entry_evidence(entry), TerminalEvidence::Owned(_))
            {
                request.check_terminal_consent(entry)?;
            } else {
                request.check_consent(entry, false, false)?;
            }
        }
        let failure = super::direct_agents::ChatFailure::of(entry);
        self.close_chat(
            entry,
            |reading| {
                super::direct_agents::check_lost_chat(failure, request, &reading.status).is_ok()
            },
            |reading, _| {
                super::direct_agents::check_lost_chat(failure, request, &reading.status)
                    .expect_err("the same reading refused the close")
            },
        )
        .await?;
        // The runtime could have adopted its child during preflight.
        // Until the sweep succeeds it can still serve a retry.
        if let Some(old) = &entry.direct {
            match old.pinned_child_root() {
                Ok(root) => hosts.roots.extend(root),
                Err(why) => {
                    // Nothing has been swept yet. Closing the input
                    // alone doesn't make the stop uncertain.
                    self.reopen_closed_direct_runtime(entry).await;
                    return Err(ReplaceFailure::Refused(anyhow::Error::msg(why)));
                }
            }
        }
        if let Err(error) = self
            .sweep_agent_roots(entry, units, hosts.roots.iter().copied())
            .await
        {
            self.reopen_closed_direct_runtime(entry).await;
            return Err(ReplaceFailure::StopUnclear(error.context(
                "Farhelm couldn't confirm that the old agent stopped. No new agent started. Try again."
            )));
        }
        let highest = hosts.highest;
        let (conversation, carry) = if runs_direct(entry.snapshot.kind) {
            super::direct_agents::replacement_chat_state(entry, None)
        } else {
            (None, Recovery::default())
        };
        hosts.end(self, entry).await.map_err(|error| {
            ReplaceFailure::stopped(error.context(
                "The old agent was stopped. Farhelm couldn't confirm that its host ended. Try again."
            ))
        })?;
        self.commit_direct_config_overrides(entry, Some(lifecycle))
            .await
            .map_err(|error| {
                ReplaceFailure::stopped(error.context(
                    "The old agent was stopped, but Farhelm couldn't save its model and effort.",
                ))
            })?;
        Ok(Stopped {
            old: Lost(entry),
            highest,
            kept_later: false,
            conversation,
            carry,
        })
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
            if request.source == Source::Bulk && !runs_direct(entry.snapshot.kind) {
                let dir = crate::hook_report::session_dir(&self.state_dir, &entry.info.id)
                    .ok_or_else(super::RequestError::bulk_unverified)?;
                self.bulk_snapshot(entry, &dir).await?;
            }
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
                return Err(ReplaceFailure::stopped(error.context(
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
            agent_instance: claim.agent_instance.clone(),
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
