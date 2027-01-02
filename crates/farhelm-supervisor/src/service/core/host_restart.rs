//! Restarting an agent in a new terminal host.
//!
//! A terminal host runs one child for its whole life and has no message to
//! start another, so a Restart of an agent whose terminal is a host never
//! reuses that host: it starts a new one for the new launch generation,
//! through the same start a create uses (`host_launch`: the launch record,
//! the `host_scan` fence, adoption), and ends the old host once the new
//! launch is published. A session with no terminal (its host ended, or it
//! ran in an earlier release's tmux, which schema 42 left with no address)
//! restarts here too, into a new, empty host. [`OldTerminal`] holds the
//! listing while [`NewTerminal`] starts and publishes the replacement.
//! Replace can start here even if the previous agent ran in a chat.
//! Only the dimensions survive from a previous terminal, if any.
//!
//! [`Supervisor::restart_session_named`] owns the sequence up to the new
//! launch. Its [`Supervisor::settle_and_stop_terminal_agent`] calls
//! [`Supervisor::settle_outstanding_launches`] between the two consent
//! checks. Settling can fence a starter even if the second check refuses.
//! Stopping the agent leaves its host in place for the history read.
//!
//! ## What the new host starts with
//!
//! R-TK73X and R-YHMHC promise that Restart keeps whatever
//! scrollback the terminal retained and does not repaint the previous run's
//! visible frame. A new host has neither by itself, so it is seeded with an initial snapshot holding the old
//! emulator's history above a blank screen in default modes, at the old
//! terminal's size (`farhelm_terminal_emulator::Emulator::history_seed`).
//! The seed is read after the agent is stopped and before the generation is
//! claimed ([`Supervisor::restart_seed`]). An orderly supervisor stop can
//! interrupt that read, leaving the agent stopped without a new launch
//! (R-817Q5). Only a running runtime can supply a seed (R-KTME5). Older
//! history may be trimmed to fit the host's `MAX_SNAPSHOT` (R-PDDWJ).
//!
//! ## Viewers
//!
//! A viewer attached to the old host was detached before the relaunch
//! (`Supervisor::detach_for_restart`, "session restarted"), and attaches
//! again to whatever the session's terminal is then: the
//! new host's grid stream, whose history is the seed. Nothing streams from
//! the old host after the restart.
//!
//! ## Ending the old host, and what a failure leaves
//!
//! The old host is ended ([`Supervisor::end_launch_host`]: its runtime's
//! `Shutdown`, else the verified signal to the process the runtime adopted;
//! only on a platform that named no peer, so that no process was adopted, a
//! host at its socket whose tag names this session) once the new launch is
//! published, and its launch records are removed once it is confirmed ended.
//! That is the success path and the one where only the confirmation's write
//! failed (the new host is then published as launching). Ending it before the
//! reply keeps the session's Delete out meanwhile; the reply can wait for a
//! wedged old host up to the runtime's 15-second `Shutdown` bound plus the
//! verified signal's graces. A crash leaves
//! the next start enough to converge (`host_handover`): before the replacement
//! has a launch record, the old host is taken back as the row's terminal by the
//! first start that can read it (one that cannot adopts nothing and leaves it
//! for the next); after the new launch started, the reload confirms it and ends
//! the old host as superseded. A failed end is logged and left to that same
//! rule or to the session's Delete, which finds the host by its launch record:
//! the restart itself has succeeded.
//!
//! ## A replacement that fails
//!
//! [`Supervisor::unwind_failed_host_relaunch`] establishes whether the
//! host, starter and process tree are gone. A definitive failure lets the
//! old terminal come back on Restart, subject to an orderly stop. When
//! switching agents the old terminal requires a committed undo. Only a successful
//! undo restores the previous launch settings and any cleared capture.
//! An unconfirmed host, scope or process sweep keeps the launching row. The
//! session then holds no terminal, the old runtime is stopped, and both
//! generations' hosts stay reachable through their records or tags.

use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use farhelm_proto::{ErrorKind, SessionInfo, SessionLaunch, TabInfo};
use tracing::{info, warn};

use super::host_launch::{AtRecordedSocket, HostLeft, HostSpawnFailure, SpawnedInHost};
use super::relaunch::{self, NewAgent, OldAgent, Opening, ReplaceFailure, Started};
use super::replace::{ReplaceRequest, Stopped};
use super::replace_start::FreshAgent;
use super::{
    CaptureState, FarhelmArgsMode, RELAUNCH_COLS, RELAUNCH_ROWS, RelaunchFailure, RelaunchPlan,
    Relaunched, RequestError, SessionEntry, SessionSnapshot, ShellSource, Supervisor,
    launch_scope_unit, relaunched_entry, republished_terminal, truncate_for_error,
};
use crate::agent_kind::{IntegrationSnapshot, LaunchPhase};
use crate::hosts::HostTerminal;
use crate::launch::LaunchArtifacts;
use crate::service::session_hosts::{SessionRecord, read_session_record};
use crate::service::sweep::{
    ScopeUnits, SweepTarget, reap_process_tree_with_podman_deadline, reap_recorded_scope,
};
use crate::store::{LastOutcome, OfferBasis, RelaunchClaim, TerminalKind};

/// How long the restart waits for the old host to have settled before it
/// encodes the seed: its runtime caught up with the host's journal (a host
/// recovered at a supervisor's start replays its journal on its own), and
/// its exit record processed (the record comes after the old program's
/// drained output, so the program's last words are in). A host that is gone
/// is settled at once. When the bound runs out the seed is taken from what
/// the emulator holds then, and the restarted terminal lacks whatever had
/// not been processed; that is logged.
const SEED_SETTLE: Duration = Duration::from_secs(5);

/// What a Restart's new host starts with: the previous terminal's history seed,
/// read before the generation is claimed ([`Supervisor::restart_seed`]),
/// and the previous terminal's size.
pub(super) struct RestartSeed {
    /// The initial snapshot; `None` when there is no old history to keep (a
    /// host's emulator lost), which starts the new terminal empty.
    blob: Option<Vec<u8>>,
    cols: u16,
    rows: u16,
}

/// Evidence from settling recorded agent starts, carried into the process sweep.
/// A gone current host's record still distinguishes an unresolved launch from one that never started.
#[derive(Default)]
pub(super) struct SettledAgentLaunches {
    /// Includes artifacts of hosts retired during settlement.
    pub(super) highest: Option<i64>,
    /// An undo must leave this host discoverable even though the new
    /// generation will move past it.
    pub(super) kept_later: bool,
    pub(super) roots: Vec<(u32, u64)>,
    /// Replace must sweep even a gone terminal's scope. Restart has
    /// historically swept just the recorded scope and the chat launches.
    terminal_scopes: Vec<i64>,
    pub(super) gone_records: Vec<PathBuf>,
    /// A chat's record is the only way back to its scope and host.
    /// Keep it through the sweep even when the host has gone.
    pub(super) chat_launches: Vec<(i64, PathBuf, Option<super::direct_agents::EarlierHost>)>,
}

impl SettledAgentLaunches {
    /// The session can have jobs in more than its recorded scope after
    /// restoring an older database. Only derive names from agent records.
    pub(super) fn scope_units(&self, entry: &SessionEntry) -> ScopeUnits {
        let mut units = ScopeUnits::recorded(entry.scope.clone());
        let chats = self
            .chat_launches
            .iter()
            .map(|(generation, _, _)| generation);
        units.extend_derived(
            chats
                .chain(&self.terminal_scopes)
                .filter_map(|generation| crate::scope::unit_name(&entry.info.id, *generation)),
        );
        units.normalize();
        units
    }
}

/// A restored database can know only the previous agent. Restart's
/// refusal points to Replace, which would be circular here.
pub(super) fn other_agent_replace_refusal() -> anyhow::Error {
    super::replace::NeedsCleanup::OtherAgent.into()
}

/// Read the records Restart will settle before fencing any starter. Both
/// Restarts need to know if the other kind's socket directory has to pass
/// inspection first. Keep read errors in order so a damaged record still
/// gives the caller's usual refusal when its turn comes.
///
/// A terminal Restart skips launches through its held host's generation, so
/// even a damaged record from one of those launches cannot block Restart.
/// A chat or an in-place Replace passes no cutoff and excludes the
/// runtime's own record after reading it.
pub(super) async fn restart_records(
    paths: Vec<PathBuf>,
    held_generation: Option<i64>,
) -> Vec<(i64, PathBuf, anyhow::Result<SessionRecord>)> {
    let mut records = Vec::new();
    for path in paths {
        let Some((_, crate::launch::LaunchFileOf::Launch(generation))) = path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(crate::launch::parse_launch_file_name)
        else {
            continue; // Tab records never participate in Restart.
        };
        if held_generation.is_some_and(|held| generation <= held) {
            continue;
        }
        if let Some(record) = read_session_record(&path).await.transpose() {
            records.push((generation, path, record));
        }
    }
    records
}

/// Retire a settled gone host's launch record once its remaining cleanup is confirmed.
pub(crate) async fn retire_gone_launch_records(records: impl IntoIterator<Item = PathBuf>) {
    for path in records {
        if let Err(error) = tokio::fs::remove_file(&path).await
            && error.kind() != std::io::ErrorKind::NotFound
        {
            warn!(path = %path.display(), %error, "could not remove the settled launch record");
        }
    }
}

/// Restart a terminal agent under the lifecycle claim held by the caller's task.
/// The old entry still describes the run whose history can come back after a failed start.
pub(super) async fn restart(
    sup: &Supervisor,
    entry: &Arc<SessionEntry>,
    snapshot: &SessionSnapshot,
    plan: RelaunchPlan,
) -> anyhow::Result<SessionInfo> {
    let RelaunchPlan {
        stopped_agent,
        highest,
        kept_later,
        setup_persistent_hooks,
        extra_instructions,
        clear_capture,
        argv,
        phase,
        launch_cwd,
        restart_with,
        seed,
    } = plan;
    // Restart with stores the replacement before the new process can report.
    // Use the same settings for its shell source, hook decisions and reply.
    let (launch, integration) = match &restart_with {
        Some(bundle) => (&bundle.launch, &bundle.snapshot),
        None => (&entry.info.launch, &entry.snapshot),
    };
    let opening = Opening {
        stopped_agent,
        retire_profiles: true,
        basis: OfferBasis {
            captured_conversation: snapshot.captured_conversation.clone(),
            capture_ownership_version: snapshot.capture_ownership_version,
        },
        // An older release may have started this session without a scope.
        // Select again for the launch we're about to record.
        scoped: sup
            .scope_selected(&entry.info.id)
            .await
            .map_err(|error| relaunch::before_start_failed(error.into(), stopped_agent))?,
        clear_capture,
        kind: TerminalKind::Host,
        replacement: restart_with.as_ref().map(|bundle| &bundle.launch),
        highest,
        kept_later,
        fresh_start: (phase == LaunchPhase::Start).then_some(launch),
    };
    // A late writer may still hold the old capture cell. Both recovery
    // and publication need the fresh one if the claim clears the capture.
    let prepared = if clear_capture {
        relaunch::with_capture(entry, CaptureState::Unclaimed)
    } else {
        Arc::clone(entry)
    };
    let old = OldTerminal {
        entry: &prepared,
        launch,
        kept_later,
    };
    let new = NewTerminal {
        entry: &prepared,
        launch,
        integration,
        phase,
        fresh: None,
    };
    let input = TerminalStart {
        argv,
        launch_cwd,
        seed,
        prompt: None,
        session_token: None,
        setup_persistent_hooks,
        extra_instructions,
    };
    relaunch::restart(sup, entry, opening, old, new, input).await
}

/// A new agent can use the terminal's dimensions, never its visible
/// screen or history. The caller already checked the start command, or
/// the transient resume command if the user named a conversation.
pub(super) async fn replace(
    sup: &Supervisor,
    entry: &Arc<SessionEntry>,
    request: &super::replace::ReplaceRequest,
    prepared: super::replace::Prepared,
    opening: super::relaunch::ReplaceOpening,
    old: impl OldAgent,
) -> Result<SessionInfo, super::relaunch::ReplaceFailure> {
    let launch = &prepared.launch;
    let new = NewTerminal {
        entry,
        launch,
        integration: &IntegrationSnapshot::of(launch),
        phase: if request.named_start.is_some() {
            LaunchPhase::Resume
        } else {
            LaunchPhase::Start
        },
        fresh: Some(FreshAgent::new(entry, &opening, None)),
    };
    let input = TerminalStart {
        argv: prepared.argv,
        launch_cwd: prepared.launch_cwd,
        seed: entry.terminal.as_ref().map(|terminal| {
            let size = terminal.size();
            RestartSeed {
                blob: None,
                cols: size.cols,
                rows: size.rows,
            }
        }),
        prompt: request.prompt.clone(),
        session_token: Some(prepared.session_token),
        setup_persistent_hooks: request.setup_persistent_hooks,
        extra_instructions: request.extra_instructions.clone(),
    };
    super::relaunch::replace(sup, entry, opening, old, new, input).await
}

/// On a failed undo the store can keep the requested launch even
/// though only the previous terminal is available.
pub(super) struct OldTerminal<'a> {
    entry: &'a Arc<SessionEntry>,
    launch: &'a SessionLaunch,
    kept_later: bool,
}

/// The replacement starts from the requested settings and history seed.
/// It can publish without access to the previous host.
struct NewTerminal<'a> {
    entry: &'a Arc<SessionEntry>,
    launch: &'a SessionLaunch,
    integration: &'a IntegrationSnapshot,
    phase: LaunchPhase,
    fresh: Option<FreshAgent>,
}

/// Inputs consumed by the spawn. Use the verified directory even if a symlink
/// in the path recorded on the session has since been repointed.
struct TerminalStart {
    argv: Vec<String>,
    launch_cwd: String,
    seed: Option<RestartSeed>,
    prompt: Option<String>,
    /// Replace reads this during admission. Restart still reads it
    /// after claiming the generation so a read failure takes its usual undo.
    session_token: Option<String>,
    setup_persistent_hooks: bool,
    extra_instructions: Option<String>,
}

/// An adopted host needs its files for teardown if the row disappeared.
/// Otherwise publish its hook decisions and the tabs sampled before spawn.
struct Replacement {
    terminal: HostTerminal,
    artifacts: LaunchArtifacts,
    scope: Option<String>,
    hooked: bool,
    tracking_skip: Option<farhelm_proto::TrackingSkip>,
    persistent_hook_setup: farhelm_proto::PersistentHookSetup,
    tabs: Vec<TabInfo>,
}

impl OldAgent for OldTerminal<'_> {
    fn gone(&self) -> anyhow::Error {
        RequestError::new(
            ErrorKind::Conflict,
            format!(
                "session {} was deleted while its restart was being prepared, so \
                 nothing was relaunched",
                truncate_for_error(&self.entry.info.id)
            ),
        )
        .into()
    }

    /// Hold a listing of the previous run while it is unavailable for attachment.
    /// Read the original entry here. The one prepared for publication
    /// may already have a fresh capture cell.
    async fn prepare(&self, sup: &Supervisor, entry: &SessionEntry) {
        let id = entry.info.id.clone();
        let current_row = crate::service::status::entry_info(entry);
        // The lifecycle claim queues Stop and Delete. Removing the entry
        // also prevents attachments during teardown. Swap in a held row
        // under the same lock so clients never deselect a missing session
        // or mistake teardown for an exit. Publication hides this row,
        // but the old terminal still needs its socket until end_old.
        {
            let mut sessions = sup.sessions.lock().await;
            let mut held = sup
                .last_listed
                .lock()
                .expect("last-listed mutex poisoned")
                .get(&id)
                .filter(|row| row.launch_order == current_row.launch_order)
                .cloned()
                .unwrap_or_else(|| current_row.clone());
            // Keep the last stable status only for the same generation. With no
            // matching listing, use this run’s own reading. Rename and the
            // permission latch can advance without another list request.
            held.title = current_row.title;
            held.screen_yolo |= current_row.screen_yolo;
            // Hold the availability of the terminal being replaced. The last
            // listing can predate its loss, and the entry's row is a snapshot.
            held.terminal_missing =
                crate::service::status::agent_terminal_missing(entry.terminal.as_ref());
            // Tabs survive Restart. The last listing may predate an open or close.
            held.tabs = sup.session_tabs(entry);
            sup.restarting_rows
                .lock()
                .expect("restarting-rows mutex poisoned")
                .insert(
                    id.clone(),
                    crate::service::listing::RestartRow {
                        info: held,
                        activity: Arc::clone(&entry.run.activity),
                        old_socket: entry
                            .terminal
                            .as_ref()
                            .and_then(|host| host.socket().file_name())
                            .map(ToOwned::to_owned),
                    },
                );
            // The session's host tabs keep running across the Restart, so
            // an orderly stop in the window must still reach them
            // (`Supervisor::restarting_tabs`).
            sup.restarting_tabs
                .lock()
                .expect("restarting-tabs mutex poisoned")
                .insert(id.clone(), entry.session.host_tabs.clone());
            sessions.remove(&id);
        }
    }

    async fn restore(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        error: anyhow::Error,
        undo: anyhow::Result<Option<i64>>,
    ) -> anyhow::Error {
        let entry = if matches!(undo, Ok(Some(_))) {
            relaunch::restored_entry(self.entry, claim)
        } else {
            Arc::clone(self.entry)
        };
        recover_terminal(
            sup,
            &entry,
            self.launch,
            claim,
            error,
            Recovery::Undo {
                undo,
                kept_later: self.kept_later,
            },
        )
        .await
    }

    async fn tear_down(&self, sup: &Supervisor, teardown: &mut Vec<String>) {
        let id = &self.entry.info.id;
        let old = self.entry.terminal.as_ref();
        if let Some(old) = old.filter(|old| !old.is_startup_placeholder()) {
            match sup.end_launch_host(Some(old), old.socket(), id).await {
                Ok(()) => sup.remove_records_naming(id, old.socket()).await,
                Err(why) => teardown.push(format!(
                    "its previous terminal host at {} ({why})",
                    old.socket().display()
                )),
            }
        }
    }

    fn abandon(&self) {
        if let Some(old) = &self.entry.terminal {
            old.abort();
        }
    }

    async fn finish_failure(&self, sup: &Supervisor) {
        {
            let _sessions = sup.sessions.lock().await;
            let id = &self.entry.info.id;
            sup.restarting_rows
                .lock()
                .expect("restarting-rows mutex poisoned")
                .remove(id);
            // A deletion can skip publication entirely. An orderly
            // stop may already have gathered these tabs from the hold.
            if let Some(tabs) = sup.release_relaunch_tabs(id) {
                sup.fence_republished_tabs(&tabs);
            }
        }
        // Hinted either way: a restored entry is a change from the
        // window above, and so is a session that stays off the map
        // because a delete removed it meanwhile.
        sup.hint_sessions_changed();
    }

    /// Keep the socket held even after the new entry took over the tabs.
    async fn end_old(&self, sup: &Supervisor, interrupted: bool) {
        let id = &self.entry.info.id;
        if let Some(old) = &self.entry.terminal {
            if interrupted {
                old.abort();
            } else {
                sup.end_superseded_host(id, old).await;
            }
        }
        // A concurrent chat Restart can encounter a damaged record naming
        // this socket. Only release it once the old runtime has given it up,
        // including on the simulated crash path.
        {
            let _sessions = sup.sessions.lock().await;
            sup.restarting_rows
                .lock()
                .expect("restarting-rows mutex poisoned")
                .remove(id);
        }
    }
}

impl NewAgent for NewTerminal<'_> {
    type Input = TerminalStart;
    type Host = Replacement;
    type Published = SessionInfo;
    type Evidence = ();

    fn unconfirmed(&self, error: &anyhow::Error) {
        warn!(session = %self.entry.info.id, error = %format!("{error:#}"),
            "could not confirm this relaunch durably; publishing it as launching so the agent stays reachable");
    }

    /// A credential or spec error predates any host. Once a host might
    /// exist, only the unwind can establish that the start left nothing.
    async fn start(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        scope: Option<String>,
        input: TerminalStart,
    ) -> Result<Started<Replacement>, RelaunchFailure> {
        let TerminalStart {
            argv,
            launch_cwd,
            seed,
            prompt,
            session_token,
            setup_persistent_hooks,
            extra_instructions,
        } = input;
        let entry = self.entry.as_ref();
        let (launch, snapshot, phase) = (self.launch, self.integration, self.phase);
        let generation = claim.generation;
        let tabs = sup.session_tabs(entry);
        let id = entry.info.id.clone();
        let RestartSeed { blob, cols, rows } = seed.unwrap_or(RestartSeed {
            blob: None,
            cols: RELAUNCH_COLS,
            rows: RELAUNCH_ROWS,
        });
        // Read before anything starts: a credential read failure leaves the
        // previous terminal as it was.
        let credential = match session_token {
            Some(token) => Ok(Some(token)),
            None => sup.store.session_token(&id).await,
        };
        let session_token = match credential {
            Ok(Some(token)) => token,
            Ok(None) => {
                return Err(RelaunchFailure::before_spawn(anyhow::anyhow!(
                    "session {} vanished before its spawn credential could be read",
                    truncate_for_error(&id)
                )));
            }
            Err(error) => {
                return Err(RelaunchFailure::before_spawn(
                    error.context("reading this session's spawn credential for a relaunch"),
                ));
            }
        };
        let spawned = sup
            .spawn_agent_in_host(
                &id,
                &session_token,
                generation,
                claim.agent_instance.as_deref(),
                argv,
                // The phase picks a command launch's shell source to match
                // `argv`: its resume command text, or its start command text
                // for a restart that starts fresh.
                ShellSource::of(launch, phase),
                // The selected launch determines the hook flags, including
                // any change in reporting requested through Restart with.
                snapshot,
                FarhelmArgsMode::of(launch, phase),
                &launch_cwd,
                cols,
                rows,
                scope.as_deref(),
                // A relaunch never prepares the checkout. Only a new
                // agent gets a first prompt, appended after expansion.
                None,
                prompt.as_deref().map(|text| {
                    (
                        launch
                            .agent_selection()
                            .expect("validated initial prompt")
                            .harness,
                        text,
                    )
                }),
                blob,
                setup_persistent_hooks,
                extra_instructions.as_deref(),
            )
            .await;
        let SpawnedInHost {
            host,
            artifacts,
            hooked,
            tracking_skip,
            persistent_hook_setup,
            spawning,
        } = match spawned {
            Ok(spawned) => spawned,
            Err(HostSpawnFailure::Spec(error)) => {
                let context = if self.fresh.is_some() {
                    "publishing the new agent's launch spec"
                } else {
                    "publishing this restart's launch spec"
                };
                return Err(RelaunchFailure::before_spawn(error.context(context)));
            }
            // A simulated crash inside the start: return as a killed
            // supervisor would, restoring nothing durable.
            #[cfg(any(test, feature = "test-seams"))]
            Err(HostSpawnFailure::Interrupted(error)) => {
                return Err(RelaunchFailure::ambiguous(error));
            }
            Err(HostSpawnFailure::Host {
                artifacts,
                error,
                left,
            }) => {
                return Err(sup
                    .unwind_failed_host_relaunch(&id, scope.as_deref(), left, &artifacts, error)
                    .await);
            }
        };
        Ok(Started {
            address: host.recorded_address().to_string(),
            spawning,
            host: Replacement {
                terminal: host,
                artifacts,
                scope,
                hooked,
                tracking_skip,
                persistent_hook_setup,
                tabs,
            },
        })
    }

    fn interrupt(&self, host: Replacement) {
        host.terminal.abort();
    }

    async fn ambiguous(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        error: anyhow::Error,
        (): (),
        scope_cleanup_unconfirmed: bool,
    ) -> anyhow::Error {
        if let Some(fresh) = &self.fresh {
            // The launch can have set up hooks before losing its host.
            // Only the new generation's decision can explain a missing report.
            let id = &self.entry.info.id;
            let mut published = fresh.entry(
                self.entry,
                self.launch,
                claim,
                None,
                None,
                LastOutcome::Launching,
            );
            match sup.store.session(id).await {
                Ok(None) => return error,
                Ok(Some(row)) if row.generation == claim.generation => {
                    published.info.persistent_hook_setup = row.persistent_hook_setup;
                    published.run.tracking_skip = row.tracking_skip;
                    published.info.tracking_skip = crate::service::status::tracking_blocker(
                        published.info.restart_offer,
                        None,
                        row.tracking_skip,
                    );
                }
                // A failed lookup can't prove deletion. Leave the session reachable for cleanup.
                _ => {}
            }
            sup.publish_fresh(|| published).await;
            sup.hint_sessions_changed();
            return error;
        }
        recover_terminal(
            sup,
            self.entry,
            self.launch,
            claim,
            error,
            Recovery::Kept {
                scope_cleanup_unconfirmed,
            },
        )
        .await
    }

    async fn tear_down(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        host: &Replacement,
    ) -> Vec<String> {
        sup.tear_down_relaunch_deleted_meanwhile(
            &self.entry.info.id,
            claim.generation,
            host.scope.as_deref(),
            &host.terminal,
            &host.artifacts,
        )
        .await
    }

    async fn deleted(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        host: Replacement,
        teardown: Vec<String>,
    ) -> anyhow::Error {
        let error = deleted_error(&self.entry.info.id, &host.artifacts, teardown).await;
        // Check the row again as on an ambiguous start. Confirmation also
        // matches the generation, so a missed update alone cannot prove deletion.
        self.ambiguous(sup, claim, error, (), false).await
    }

    /// An unsaved confirmation leaves the new agent reachable. Only a
    /// successful confirmation can tell us an exit already won the race.
    async fn publish(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        host: Replacement,
        outcome: LastOutcome,
        confirmed: bool,
    ) -> SessionInfo {
        let Replacement {
            terminal,
            scope,
            hooked,
            tracking_skip,
            persistent_hook_setup,
            tabs,
            ..
        } = host;
        if confirmed {
            let id = &self.entry.info.id;
            if outcome != LastOutcome::Running {
                warn!(
                    session = %id, outcome = ?outcome,
                    "this relaunch's confirmation lost a race; publishing what committed"
                );
            }
            info!(session = %id, socket = %terminal.socket().display(), "session restarted in a new terminal host");
        }
        if let Some(fresh) = &self.fresh {
            let published = sup
                .publish_fresh(|| {
                    let mut published = fresh.entry(
                        self.entry,
                        self.launch,
                        claim,
                        sup.publishable(Some(terminal)),
                        None,
                        outcome,
                    );
                    published.run.hooked = super::hook_flag(hooked);
                    published.run.tracking_skip = tracking_skip;
                    published.info.tracking_skip = crate::service::status::tracking_blocker(
                        published.info.restart_offer,
                        None,
                        tracking_skip,
                    );
                    published.info.persistent_hook_setup = persistent_hook_setup;
                    published.info.tabs = tabs;
                    published
                })
                .await;
            sup.hint_sessions_changed();
            return published.info.clone();
        }
        sup.publish_relaunched(
            self.entry,
            self.launch,
            self.integration,
            claim.generation,
            Relaunched {
                terminal,
                scope,
                outcome,
                hooked,
                tracking_skip,
                persistent_hook_setup,
                tabs,
            },
        )
        .await
    }

    fn reply(&self, published: SessionInfo) -> SessionInfo {
        published
    }
}

/// A definitive failure can reuse the old terminal after a committed
/// undo. Restart can also use it when the settings couldn't be restored.
enum Recovery {
    Undo {
        undo: anyhow::Result<Option<i64>>,
        kept_later: bool,
    },
    Kept {
        scope_cleanup_unconfirmed: bool,
    },
}

/// Keep the previous terminal on undo, subject to an orderly stop.
/// Its settings and capture can come back only if the store actually restored them.
async fn recover_terminal(
    sup: &Supervisor,
    entry: &SessionEntry,
    launch: &SessionLaunch,
    claim: &RelaunchClaim,
    mut error: anyhow::Error,
    recovery: Recovery,
) -> anyhow::Error {
    let kept_later = matches!(
        recovery,
        Recovery::Undo {
            kept_later: true,
            ..
        }
    );
    let id = entry.info.id.clone();
    let definitive = matches!(recovery, Recovery::Undo { .. });
    let cleanup_owed = matches!(
        recovery,
        Recovery::Kept {
            scope_cleanup_unconfirmed: true,
            ..
        }
    );
    // The undo may take one more generation. A pending cleanup below
    // still belongs to the failed launch, never to the restored one.
    let generation = match &recovery {
        Recovery::Undo {
            undo: Ok(Some(generation)),
            ..
        } => *generation,
        _ => claim.generation,
    };
    let scope = launch_scope_unit(
        &id,
        generation,
        if definitive {
            claim.prior.scoped
        } else {
            claim.scoped
        },
    );
    let previous_launch_restored = match recovery {
        Recovery::Undo {
            undo: Ok(restored), ..
        } => {
            // Preserve the terminal's outcome even for a write that found
            // no row. The lookup below decides whether to republish at all.
            *entry.run.outcome.lock().expect("outcome mutex poisoned") =
                claim.prior.outcome.clone();
            restored.is_some()
        }
        Recovery::Undo { undo: Err(e), .. } => {
            warn!(target: super::RESTART_LOG_TARGET,
                session = %id, error = %format!("{e:#}"),
                "could not restore the outcome this failed restart replaced; the \
                 session lists as unknown until it is restarted again"
            );
            *entry.run.outcome.lock().expect("outcome mutex poisoned") = LastOutcome::Launching;
            false
        }
        Recovery::Kept { .. } => {
            // The replacement may still run. Reload settles the claim.
            *entry.run.outcome.lock().expect("outcome mutex poisoned") = LastOutcome::Launching;
            false
        }
    };
    let launch_boot_ended = previous_launch_restored && claim.prior.launch_boot_ended;

    // Even an ambiguous start can have prepared hook files. Recover
    // the decisions for the launch the store kept, unless the lookup
    // shows the session was deleted while Restart was in flight.
    let mut recovered_info = entry.info.clone();
    // Only a confirmed rollback can reuse the old decision if the settlement read fails.
    let mut tracking_skip = if previous_launch_restored && !kept_later {
        entry.run.tracking_skip
    } else {
        None
    };
    if !previous_launch_restored {
        recovered_info.invocation = launch.display_command();
        recovered_info.agent_kind = launch.agent_kind();
        recovered_info.launch = launch.clone();
    }
    let still_exists = match sup.store.session(&id).await {
        Ok(Some(row)) => {
            recovered_info.persistent_hook_setup = row.persistent_hook_setup;
            if row.generation == generation {
                tracking_skip = row.tracking_skip;
            }
            true
        }
        Ok(None) => false,
        // Unknown is treated as "still there": losing a live
        // session from the map costs its terminal, its stop and
        // its delete, while keeping a doomed entry costs one
        // confusing row until the next reload.
        Err(e) => {
            warn!(target: super::RESTART_LOG_TARGET,
                session = %id, error = %format!("{e:#}"),
                "could not confirm whether this session still exists after a \
                 failed restart; keeping its entry"
            );
            true
        }
    };
    if !still_exists
        && cleanup_owed
        && let Err(save_error) = sup
            .store
            .record_pending_scope_cleanup(&id, claim.generation)
            .await
    {
        error = error.context(format!(
            "could not save the failed restart's scope cleanup for the next start: {save_error:#}"
        ));
    }
    let mut sessions = sup.sessions.lock().await;
    sup.release_relaunch_tabs(&id);
    // An orderly stop may already have gathered the tabs from the
    // held cell. It won't see any runtime brought back after that.
    sup.fence_republished_tabs(&entry.session.host_tabs);
    // Restored only while the row exists, and, for a host
    // runtime, only before an orderly stop gathers the host
    // terminals it closes (`Supervisor::publishable`, as for a
    // successful relaunch): the runtime was off the map while the
    // stop gathered, so nothing else would close it.
    // A launch went to a new host, never into the previous
    // terminal, so an ambiguous one leaves no terminal to name
    // even when the previous one survives.
    let terminal = if still_exists {
        sup.publishable(republished_terminal(definitive, entry.terminal.clone()))
    } else {
        None
    };
    // On an ambiguous start the old agent already gave up its runtime.
    // On undo a deleted session has no entry to take it back.
    if definitive
        && !still_exists
        && let Some(previous) = &entry.terminal
    {
        previous.abort();
    }
    if still_exists {
        let capture = entry.run.capture.lock().expect("capture mutex poisoned");
        let integration = IntegrationSnapshot::of(&recovered_info.launch);
        recovered_info.restart_offer = integration.restart_offer(
            capture.committed_conversation(),
            capture.committed_ownership_version().unwrap_or(0),
        );
        recovered_info.tracking_skip = crate::service::status::tracking_blocker(
            recovered_info.restart_offer,
            capture.committed_conversation(),
            tracking_skip,
        );
        drop(capture);
        let mut recovered = relaunched_entry(
            entry,
            recovered_info,
            terminal,
            generation,
            scope,
            entry
                .run
                .outcome
                .lock()
                .expect("outcome mutex poisoned")
                .clone(),
            launch_boot_ended,
        );
        let run = &mut Arc::get_mut(&mut recovered).expect("not published yet").run;
        run.tracking_skip = tracking_skip;
        if previous_launch_restored {
            run.recovery = entry.run.recovery;
        }
        sessions.insert(id.clone(), recovered);
    }
    drop(sessions);
    error
}

/// Remove the remaining launch files only once both hosts have had
/// their chance to use the records. Include any failures in the reply.
async fn deleted_error(
    id: &str,
    artifacts: &LaunchArtifacts,
    mut teardown: Vec<String>,
) -> anyhow::Error {
    artifacts
        .remove_deleted_relaunch_fail_closed(&mut teardown)
        .await;
    let message = if teardown.is_empty() {
        format!(
            "session {} was deleted while it was being relaunched, so the new agent was torn \
                 back down",
            truncate_for_error(id)
        )
    } else {
        // Never "torn back down" over a failure: something survives.
        format!(
            "session {} was deleted while it was being relaunched, and the new agent could \
                 NOT be fully torn back down: {}",
            truncate_for_error(id),
            teardown.join("; ")
        )
    };
    RequestError::new(ErrorKind::Conflict, message).into()
}

impl Supervisor {
    /// The Restart seed of `old`, the host terminal a Restart of session
    /// `id` replaces, and its size: its history above a blank screen in
    /// default modes (module docs). A crash during the read leaves the old
    /// generation on record, with the agent already stopped.
    ///
    /// Waits up to [`SEED_SETTLE`] for the runtime to have settled (caught
    /// up with its journal, and the exit record processed, or the host
    /// gone), then asks the runtime for the seed (`HostTerminal::history_seed`,
    /// encoded on the blocking pool). A host that is gone gives none: its
    /// runtime has ended, and the new terminal starts empty, as after a
    /// supervisor restart (R-KTME5). The old runtime is still on the session
    /// map while the seed is encoded, so an orderly stop
    /// that begins meanwhile cancels the encode as it closes every runtime;
    /// a seed missing while the supervisor is stopping refuses the Restart,
    /// before the new generation is claimed. A seed missing for
    /// any other reason (an encoder that failed, an emulator lost) starts
    /// the new terminal empty, logged, rather than refuse over its history.
    pub(super) async fn restart_seed(
        &self,
        id: &str,
        old: &HostTerminal,
    ) -> anyhow::Result<RestartSeed> {
        let settled = |host: &HostTerminal| {
            let status = host.status();
            match status.liveness {
                crate::hosts::Liveness::Gone | crate::hosts::Liveness::Unavailable { .. } => true,
                crate::hosts::Liveness::Running { .. } | crate::hosts::Liveness::Exited { .. } => {
                    status.caught_up
                        && matches!(
                            status.evidence(),
                            crate::hosts::HostEvidence::Owned { dead: true, .. }
                        )
                }
            }
        };
        let mut status = old.subscribe();
        let in_time = tokio::time::timeout(SEED_SETTLE, async {
            while !settled(old) {
                if status.changed().await.is_err() {
                    break;
                }
            }
        })
        .await;
        if in_time.is_err() && !settled(old) {
            warn!(session = %id, bound = ?SEED_SETTLE, status = ?old.status(),
                "the previous terminal had not settled when the restart read its history; the \
                 restarted terminal keeps what had been processed by then");
        }
        let size = old.size();
        let gone = matches!(old.liveness(), crate::hosts::Liveness::Gone);
        let seed = if gone {
            None
        } else {
            old.history_seed(terminal_host::protocol::MAX_SNAPSHOT)
                .await
        };
        let blob = match seed {
            Some(seed) => {
                if seed.dropped_history_lines > 0 {
                    info!(session = %id, dropped = seed.dropped_history_lines,
                        "the restart's history seed left out the oldest lines to fit");
                }
                Some(seed.blob)
            }
            None if self.stopping.load(std::sync::atomic::Ordering::SeqCst) => {
                return Err(RequestError::new(
                    ErrorKind::Internal,
                    "the supervisor is stopping, so this session's agent, now stopped, was not \
                     restarted; restart it again once Farhelm is running",
                )
                .into());
            }
            None if gone => {
                info!(session = %id,
                    "the previous terminal's host is gone, so the restarted terminal starts empty");
                None
            }
            None => {
                warn!(session = %id,
                    "the previous terminal's history could not be read, so the restarted terminal \
                     starts empty");
                None
            }
        };
        Ok(RestartSeed {
            blob,
            cols: size.cols,
            rows: size.rows,
        })
    }

    /// Delete can only help when the session owns the terminal (R-EEMBV).
    pub(crate) fn wrong_terminal_advice(ours: bool) -> String {
        let terminal = if ours {
            "a terminal tab or another launch of this session"
        } else {
            "a terminal belonging to another session"
        };
        let mut message = format!(
            "{terminal}, so Farhelm can't tell whether the recorded agent is still running."
        );
        if ours {
            message.push_str(" Deleting this session ends that terminal. ");
            message.push_str(crate::direct_agent::runtime::DELETE_LOSS);
        }
        message
            .push_str(" Rebooting the host ends all terminals on it. After a reboot, try again.");
        message
    }

    /// Only the held set decides whether a connection is safe (R-K6QFQ).
    /// Look up a name for the refusal afterwards. A session can be off
    /// the map during Restart or have closed the tab in the meantime.
    /// Pass a fresh snapshot from held_terminals or other_terminals.
    /// The error completes "The launch record at ... points to ...".
    pub(crate) async fn check_unheld_terminal(
        &self,
        held: &HashSet<OsString>,
        id: &str,
        name: &std::ffi::OsStr,
        allow_main: bool,
        next: &str,
    ) -> Result<(), String> {
        if !held.contains(name) {
            return Ok(());
        }
        let sessions = self.sessions.lock().await;
        let own = sessions.get(id).into_iter();
        let others = sessions.values().filter(|entry| entry.info.id != id);
        for entry in own.chain(others) {
            let here = entry.info.id == id;
            let title = || format!("{:?}", truncate_for_error(&entry.info.title));
            let tabs = super::host_tabs_of(&entry.session.host_tabs);
            if let Some(tab) = tabs
                .iter()
                .find(|tab| tab.host.socket().file_name() == Some(name))
            {
                let where_ = if here {
                    "in this session".into()
                } else {
                    format!("in session {}", title())
                };
                if tab.finished() {
                    return Err(format!(
                        "a terminal tab {where_} that Farhelm is still cleaning up. Wait a moment, then {next}"
                    ));
                }
                let label = crate::service::session_hosts::refusal_tab_name(&tabs, &tab.tab_id);
                return Err(format!("{label} {where_}. Close that tab, then {next}"));
            }
            if !(here && allow_main)
                && entry
                    .terminal
                    .as_ref()
                    .is_some_and(|host| host.socket().file_name() == Some(name))
            {
                return Err(if here {
                    "this session's main terminal. Restart this session, then try again. If you can't restart it, rebooting the host ends all terminals on it. After a reboot, try again.".into()
                } else {
                    format!(
                        "the main terminal of session {}. Restart or delete that session, then {next}",
                        title()
                    )
                });
            }
        }
        Err(format!(
            "a terminal that is still in use. Wait a moment, then {next}"
        ))
    }

    /// Directory recovery can find a terminal while the first stage
    /// exits. Let it run, then exclude scans from the last check through
    /// contact, including retries. A single-host retry already has a
    /// handle in the held set (R-WQRM7). Drop the shared guard here,
    /// before the caller takes host_scan exclusively to remove a socket.
    pub(crate) async fn settle_unheld_terminal(
        &self,
        id: &str,
        record: &super::LaunchHostRecord,
        socket: &Path,
        allow_main: bool,
        conflict: impl Fn(String) -> RequestError,
        refused: impl Fn(String) -> anyhow::Error,
    ) -> anyhow::Result<super::AtRecordedSocket> {
        let check = async || {
            let held = if allow_main {
                self.other_terminals(id).await
            } else {
                self.held_terminals().await.sockets
            };
            self.check_unheld_terminal(
                &held,
                id,
                record.socket.as_str().as_ref(),
                allow_main,
                "try again.",
            )
            .await
            .map_err(&conflict)
        };
        check().await?;
        super::host_launch::fence_starter(record.starter, socket, &self.seams.faults)
            .await
            .map_err(&refused)?;
        let _scan = self.host_scan.read().await;
        check().await?;
        super::host_launch::contact_recorded_terminal(socket, &self.seams.faults)
            .await
            .map_err(refused)
    }

    /// Stop the old agent while keeping its terminal available for an
    /// undo, whatever kind of agent comes next. Admission already checked
    /// consent once. Terminal input stays open during settlement, so
    /// check the latest work reading just before the sweep (R-BB0YW).
    pub(super) async fn stop_terminal_for_replace<'a>(
        &self,
        entry: &'a Arc<SessionEntry>,
        request: &ReplaceRequest,
        prepared: &super::replace::Prepared,
        _lifecycle: &super::KeyedGuard,
        files: &crate::service::session_hosts::LaunchFiles,
    ) -> Result<Stopped<OldTerminal<'a>>, ReplaceFailure> {
        let agent = super::TerminalAgentToStop::inspect(entry, super::TerminalRelaunch::Replace)?;
        let outstanding = self
            .settle_outstanding_launches(entry, Some((request, files)))
            .await?;
        let units = outstanding.scope_units(entry);
        self.recheck_bulk_replace(entry, request).await?;
        // These pins came from a host reporting a running child. Neither
        // the displayed terminal's exit nor its idle status covers them.
        // A leftover child of a gone host is in `agent` and doesn't count.
        if !outstanding.roots.is_empty() {
            request.consent.check_unobserved()?;
        }
        self.recheck_replace_goal(request, prepared).await?;
        request.check_terminal_consent(entry)?;
        let (highest, kept_later) = self
            .stop_settled_terminal_agent(&entry.info.id, agent, outstanding, units)
            .await
            .map_err(|failure| {
                let message = failure.message(super::CleanupAction::Stop);
                match failure {
                    super::StopFailure::Unrecorded(_) => {
                        ReplaceFailure::Refused(anyhow::Error::msg(message))
                    }
                    _ => ReplaceFailure::Stopped(anyhow::anyhow!(
                        "The old agent may have stopped. No new agent started. {message}"
                    )),
                }
            })?;
        Ok(Stopped {
            old: OldTerminal {
                entry,
                launch: &entry.info.launch,
                kept_later,
            },
            highest,
            kept_later,
            // The final report drain can still change a terminal's ID.
            conversation: None,
            carry: Default::default(),
        })
    }

    /// Settle every launch of session `session_id`'s agent that its launch
    /// records say may have started a host after the host its terminal holds
    /// (`held`: those of later launch generations than its tag's, or every
    /// one when it holds no host or its tag cannot be read; never a tab's
    /// record, whose host the Restart leaves as it is), before a Restart
    /// stops the agent and claims a generation: the sweep roots of programs
    /// found running in such hosts, which the caller roots into its stop of
    /// the agent, or why the restart is refused.
    ///
    /// A host start can outlive the request (or the supervisor) that made it:
    /// its recorded first stage still holds the whole spec, its socket not
    /// yet bound, and nothing the restart's sweep can reach carries a marker
    /// or a scope yet. Released after the next launch started, it would start
    /// a second agent on the same conversation. A chat record goes through
    /// [`Self::settle_chat_launch`] and its scope joins the sweep even
    /// when its host has gone. Each terminal record is settled as a
    /// retried create settles its own ([`Supervisor::settle_launch_record`]):
    /// its first stage is waited for and then ended with the verified signal,
    /// and a second stage forked before that is waited out. Then:
    ///
    /// - nothing at its socket: the record (and a socket file a killed host
    ///   left) is removed, except for the current generation's record, which
    ///   the caller retires only after confirming its process sweep;
    /// - another agent of this session at the current generation or later
    ///   refuses Restart before the sweep (R-RZ3CE), even after exit.
    /// - a host tagged for the recorded agent launch: its running program is pinned
    ///   over the connection as a sweep root; the host is left as it was
    ///   (an earlier generation's host is ended at a later start as
    ///   superseded, or by Delete through its record);
    /// - any other tag leaves the start unaccounted for and refuses the operation;
    /// - anything that cannot be told (a first stage not confirmed ended, a
    ///   record that cannot be read, a host that does not answer usefully or
    ///   whose running program cannot be pinned): an error, which refuses
    ///   the Restart before anything is stopped. A host may answer on
    ///   retry. Retrying cannot repair a damaged record, so that refusal
    ///   names the record and explains how to recover (R-M9NRD).
    ///
    /// Replace reads even the records through the held generation. A
    /// damaged record or one naming a held socket refuses Replace even
    /// there, except for the held terminal's own record. At its number
    /// a chat has its own record to settle. Two terminals would have
    /// only one record between them, so refuse before the sweep.
    /// Replace defers retiring every gone record until the sweep confirms
    /// the corresponding scope is empty. Both operations check for held
    /// terminals before settlement and again under host_scan at each
    /// socket (R-RZ3CE).
    ///
    /// Runs under the session's lifecycle claim, which keeps the session's
    /// own creates, Restarts, Deletes and re-adoption away from its hosts.
    /// Costs one directory listing when the session has no records beside
    /// its current host's.
    pub(super) async fn settle_outstanding_launches(
        &self,
        entry: &SessionEntry,
        replace: Option<(&ReplaceRequest, &crate::service::session_hosts::LaunchFiles)>,
    ) -> anyhow::Result<SettledAgentLaunches> {
        let session_id = entry.info.id.as_str();
        let held = entry
            .terminal
            .as_ref()
            .and_then(|host| host.socket().file_name());
        let held_generation = entry.held_terminal_generation();
        let (replace, files) = match replace {
            Some((request, files)) => (Some(request), files.clone()),
            None => (None, self.launch_files_of(session_id).await?),
        };
        let mut settled = SettledAgentLaunches {
            highest: files.highest,
            ..Default::default()
        };
        let cutoff = if replace.is_some() {
            None
        } else {
            held_generation
        };
        let mut records = restart_records(files.records, cutoff).await;
        if replace.is_some()
            && records
                .iter()
                .any(|(_, _, record)| matches!(record, Ok(SessionRecord::Terminal(_))))
        {
            crate::hosts::existing_hosts_dir(&std::path::absolute(&self.state_dir)?)?;
        }
        let chat_refusal = |error| match replace {
            Some(_) => error,
            None => super::direct_agents::chat_settlement_refusal(entry, error),
        };
        if records
            .iter()
            .any(|(_, _, record)| matches!(record, Ok(SessionRecord::Agent(_))))
        {
            crate::hosts::existing_agents_dir(&std::path::absolute(&self.state_dir)?)
                .map_err(|error| chat_refusal(error.into()))?;
        }
        // Filter once so preflight and settlement skip exactly the same
        // sockets. Replace must catch a second record for our own host.
        records.retain(|(generation, _, record)| {
            !matches!(record, Ok(SessionRecord::Terminal(record))
                if held == Some(std::ffi::OsStr::new(record.socket.as_str()))
                    && (replace.is_none() || held_generation == Some(*generation)))
        });
        let opening = if replace.is_some() {
            "No agent was replaced."
        } else {
            "Nothing was stopped or restarted."
        };
        let conflict = |path: &Path, why: String| {
            RequestError::new(
                ErrorKind::Conflict,
                format!(
                    "{opening} The launch record at {} points to {why}",
                    path.display()
                ),
            )
        };
        // Even a valid earlier record can cost a starter its life. Check
        // the whole listing against one snapshot before acting on any of it.
        if records
            .iter()
            .any(|(_, _, record)| matches!(record, Ok(SessionRecord::Terminal(_))))
        {
            let snapshot = self.held_terminals().await;
            for (_, path, record) in &records {
                if let Ok(SessionRecord::Terminal(record)) = record {
                    self.check_unheld_terminal(
                        &snapshot.sockets,
                        session_id,
                        record.socket.as_str().as_ref(),
                        false,
                        "try again.",
                    )
                    .await
                    .map_err(|why| conflict(path, why))?;
                }
            }
        }
        for (generation, path, record) in records {
            // A restore can leave a second agent at the listed launch
            // number, even when we have a terminal for that number.
            let already_settled = held_generation.is_some_and(|held| generation < held)
                && generation < entry.generation;
            let refused = |why: String| {
                if replace.is_some() {
                    return anyhow::anyhow!(
                        "Farhelm couldn't check the terminal recorded in {}. No agent was replaced. Try again. {why}",
                        path.display()
                    );
                }
                anyhow::Error::new(RequestError::new(
                    ErrorKind::Conflict,
                    format!(
                        "an earlier start of this session's terminal host (recorded in {}) could \
                         not be settled, so nothing was stopped or restarted; try again: {why}",
                        path.display()
                    ),
                ))
            };
            let record = match record {
                Ok(SessionRecord::Terminal(record)) => record,
                Ok(SessionRecord::Agent(record)) => {
                    if already_settled {
                        if self.held_agent_sockets().await.contains(&record.socket) {
                            anyhow::bail!("a session is already using the recorded agent process");
                        }
                        continue;
                    }
                    let (host, root) = self
                        .settle_chat_launch(
                            session_id,
                            entry.generation,
                            generation,
                            &path,
                            &record,
                            None,
                            replace,
                        )
                        .await
                        .map_err(chat_refusal)?;
                    settled
                        .roots
                        .extend(root.map(|root| (root.pid, root.start)));
                    settled.chat_launches.push((generation, path, host));
                    continue;
                }
                Err(error) => {
                    warn!(record = %path.display(), %error, "unreadable terminal launch record");
                    let message =
                        crate::service::session_hosts::damaged_record_message(&path, true);
                    if replace.is_some() {
                        anyhow::bail!(message);
                    }
                    return Err(RequestError::new(
                        ErrorKind::Conflict,
                        format!("Nothing was stopped or restarted. {message}"),
                    )
                    .into());
                }
            };
            let socket = self.recorded_socket(&record)?;
            if replace.is_some() {
                if already_settled {
                    continue;
                }
                settled.terminal_scopes.push(generation);
            }
            match self
                .settle_unheld_terminal(
                    session_id,
                    &record,
                    &socket,
                    false,
                    |why| conflict(&path, why),
                    refused,
                )
                .await?
            {
                super::AtRecordedSocket::Gone => {
                    self.remove_ended_socket(&socket).await;
                    if generation == entry.generation || replace.is_some() {
                        settled.gone_records.push(path);
                    } else {
                        retire_gone_launch_records([path]).await;
                    }
                }
                super::AtRecordedSocket::Answered {
                    mut connection,
                    info,
                } => match crate::hosts::HostTag::decode(&info.tag) {
                    Ok(tag)
                        if tag.session_id == session_id
                            && matches!(tag.role, crate::hosts::HostRole::Agent { generation: found, .. } if found == generation) =>
                    {
                        // The agent we show may have been replaced since the
                        // backup. Only earlier agents were already stopped
                        // with consent. Check the host even if its child exited.
                        if generation >= entry.generation
                            && !tag.role.is_agent_instance(entry.agent_instance.as_deref())
                        {
                            if replace.is_some() {
                                return Err(other_agent_replace_refusal());
                            }
                            return Err(RequestError::new(
                                ErrorKind::Conflict,
                                super::other_agent_restart_refusal(info.child_exit.is_some()),
                            )
                            .into());
                        }
                        settled.kept_later |= generation > entry.generation;
                        let (child, info) = crate::hosts::terminal::pin_child(&mut *connection)
                            .await
                            .map_err(|error| refused(error.to_string()))?;
                        match child {
                            crate::hosts::terminal::Child::Running(root) => {
                                info!(session = %session_id, socket = %socket.display(),
                                    "an earlier start of this session's terminal host runs a \
                                     program; stopping it before the restart");
                                settled.roots.push((root.pid, root.start));
                            }
                            crate::hosts::terminal::Child::Reaped => {}
                            crate::hosts::terminal::Child::Unpinned => {
                                return Err(refused(format!(
                                    "its program {} runs but could not be read",
                                    info.child_pid
                                )));
                            }
                        }
                    }
                    Ok(tag) => {
                        return Err(conflict(
                            &path,
                            Self::wrong_terminal_advice(tag.session_id == session_id),
                        )
                        .into());
                    }
                    Err(_) if replace.is_some() => {
                        return Err(super::replace::NeedsCleanup::Unreadable.into());
                    }
                    Err(unreadable) => return Err(refused(unreadable.to_string())),
                },
                super::AtRecordedSocket::NoAnswer(_) | super::AtRecordedSocket::NoInfo { .. }
                    if replace.is_some() =>
                {
                    return Err(super::replace::NeedsCleanup::Unreadable.into());
                }
                super::AtRecordedSocket::NoAnswer(error) => return Err(refused(error.to_string())),
                super::AtRecordedSocket::NoInfo { error, .. } => {
                    return Err(refused(error.to_string()));
                }
            }
        }
        Ok(settled)
    }

    /// End `old`, the host a confirmed restart of `session_id` replaced,
    /// and remove the launch records naming it once it is confirmed ended.
    /// A host that cannot be confirmed ended is logged and left with its
    /// records: the session's Delete settles it by them, and the next
    /// startup ends it as superseded. Its runtime is stopped either way.
    async fn end_superseded_host(&self, session_id: &str, old: &HostTerminal) {
        if old.is_startup_placeholder() {
            // A startup placeholder adopted no process to end; Restart
            // refuses an unreadable host before it gets here. Its records
            // stay for Delete and the next startup. A handle that kept its
            // adopted process goes on: that process is ended below, never
            // what serves the socket now.
            return;
        }
        match self
            .end_launch_host(Some(old), old.socket(), session_id)
            .await
        {
            Ok(()) => {
                self.remove_records_naming(session_id, old.socket()).await;
            }
            Err(why) => {
                old.abort();
                warn!(
                    session = %session_id, socket = %old.socket().display(), %why,
                    "the restart's previous terminal host may still run; its session's Delete or \
                     the next supervisor start ends it"
                );
            }
        }
    }

    /// Retire the records of the terminal host confirmed ended at `socket`.
    /// Check every generation of `session_id`. A definitively failed Restart
    /// leaves the earlier host as the session's terminal under the new
    /// generation. An agent host with the same socket name lives in a
    /// different directory. Leave its record alone. Read and removal
    /// failures are only logged.
    pub(super) async fn remove_records_naming(&self, session_id: &str, socket: &Path) {
        let records = match self.launch_records_of(session_id).await {
            Ok(records) => records,
            Err(error) => {
                warn!(session = %session_id, error = %format!("{error:#}"),
                    "could not list the launch records of an ended terminal host");
                return;
            }
        };
        let name = socket.file_name().and_then(|name| name.to_str());
        for path in records {
            match read_session_record(&path).await {
                Ok(Some(SessionRecord::Terminal(record)))
                    if Some(record.socket.to_string().as_str()) == name =>
                {
                    if let Err(error) = tokio::fs::remove_file(&path).await
                        && error.kind() != std::io::ErrorKind::NotFound
                    {
                        warn!(path = %path.display(), %error,
                            "could not remove an ended terminal host's launch record");
                    }
                }
                Ok(_) => {}
                Err(error) => {
                    warn!(path = %path.display(), error = %format!("{error:#}"),
                        "could not read a launch record while removing an ended host's");
                }
            }
        }
    }

    /// Unwind a host relaunch whose start failed, once it is established
    /// that nothing of it runs, deciding from what the start itself could
    /// tell ([`HostLeft`]).
    ///
    /// A start that left nothing, or a host it may have left that is then
    /// confirmed ended ([`Supervisor::end_host_tagged_for`], by the protocol
    /// or the verified signal, never a host another tag names), has its
    /// process tree reaped and its unconsumed artifacts removed
    /// (`scope` is the failed launch's own unit, which the scope wrapper
    /// may have created). A definitive failure lets the previous run's record
    /// and terminal come back. A host that cannot be confirmed ended, or a
    /// reap that cannot be confirmed, keeps the launching record and the
    /// launch record, ambiguous: an agent may run under the new
    /// generation.
    ///
    /// The reap starts from the new host's child when that host still
    /// answered for it. A child read before a host whose end is then not
    /// confirmed is swept too, since nothing else remembers it (R-XJFA6),
    /// but the failure stays ambiguous and any scope cleanup stays owed
    /// (R-9A5TQ). Without a child to start from, such a host gets no sweep:
    /// an empty scope proves nothing while the launcher may still start
    /// something.
    async fn unwind_failed_host_relaunch(
        &self,
        id: &str,
        scope: Option<&str>,
        left: HostLeft,
        artifacts: &LaunchArtifacts,
        error: anyhow::Error,
    ) -> RelaunchFailure {
        let error = error.context(format!(
            "relaunching session {} in a new terminal host",
            truncate_for_error(id)
        ));
        let unresolved_scope = |error| RelaunchFailure {
            scope_cleanup_unconfirmed: scope.is_some(),
            ..RelaunchFailure::ambiguous(error)
        };
        let mut child = Ok(None);
        if let HostLeft::MayRemain { socket } = left {
            let end = self.end_host_tagged_for(&socket, id).await;
            child = end.child;
            let ended = match end.ended {
                Ok(()) => {
                    // Shutdown can confirm one process ended while a second stage
                    // that has yet to bind can still start. Fence the record before
                    // an apparently empty scope can settle this launch.
                    self.confirm_failed_restart_host_gone(artifacts).await
                }
                Err(error) => Err(anyhow::Error::msg(error)),
            };
            if let Err(why) = ended {
                let mut error = error;
                if matches!(child, Ok(Some(_)))
                    && let Err(sweep) = self
                        .sweep_failed_start(id, scope.map(str::to_string), child)
                        .await
                {
                    error = error.context(format!(
                        "the failed launch's process tree could not be swept ({sweep:#})"
                    ));
                }
                return unresolved_scope(error.context(format!(
                    "a terminal host may still be running at {} ({why:#}), so the launch is kept as a \
                     launching record rather than unwound",
                    socket.display()
                )));
            }
        }
        let mut error = artifacts
            .remove_unconsumed_relaunch_fail_closed(error)
            .await;
        // The start's child may have run for a moment (a host that ended
        // before it could be adopted), or may still run (one that was
        // reported ready and could not be adopted). Reap through its
        // confirmed scope when sufficient, otherwise through the portable
        // sweep; ending the host alone does not establish that its child or
        // its descendants are gone.
        if let Err(sweep) = self
            .sweep_failed_start(id, scope.map(str::to_string), child)
            .await
        {
            return unresolved_scope(error.context(format!(
                "and the failed launch's process tree could not be swept ({sweep:#})"
            )));
        }
        // Only now that nothing of the relaunch runs: an agent that may still
        // be running keeps the profile it started with, so an unconfirmed
        // sweep above leaves the profile for the retained record's Restart or
        // Delete, as a failed create does.
        artifacts.remove_profile_best_effort().await;
        // Retain the failed generation's launch record while its recorded
        // scope could still hold descendants. A later cleanup needs both.
        if !artifacts.remove_host_record_best_effort().await {
            error =
                error.context("and the failed relaunch's launch host record could not be removed");
        }
        RelaunchFailure::definitive(error)
    }

    /// End the replacement and its process tree when the row is gone.
    /// Keep its launch record with any unresolved scope cleanup so
    /// startup can fence the recorded start. The caller combines these
    /// failures with any from ending the old host.
    async fn tear_down_relaunch_deleted_meanwhile(
        &self,
        id: &str,
        generation: i64,
        scope: Option<&str>,
        new: &HostTerminal,
        artifacts: &LaunchArtifacts,
    ) -> Vec<String> {
        let mut teardown = Vec::new();
        // The tree first, from the child the new host's adoption pinned:
        // ending a host hangs up its child and nothing beyond it.
        let swept = self
            .sweep_failed_start(
                id,
                scope.map(str::to_string),
                Ok(new.status().pinned_child_identity()),
            )
            .await;
        let tree_ended = swept.is_ok();
        if let Err(error) = swept {
            teardown.push(format!("the new agent's process tree ({error:#})"));
        }
        if scope.is_some()
            && !tree_ended
            && let Err(error) = self
                .store
                .record_pending_scope_cleanup(id, generation)
                .await
        {
            warn!(session = %id, generation, error = %format!("{error:#}"),
                "could not save the failed restart's scope cleanup for the next start");
            teardown.push(format!("saving the new agent's scope cleanup ({error:#})"));
        }
        match self.end_launch_host(Some(new), new.socket(), id).await {
            Ok(()) if tree_ended => {
                artifacts.remove_host_record_best_effort().await;
            }
            Ok(()) => {}
            Err(why) => teardown.push(format!(
                "its new terminal host at {} ({why})",
                new.socket().display()
            )),
        }
        teardown
    }

    /// Finish the scope cleanups that failed Restarts of deleted sessions left in
    /// `supervisor.db`, before serving and even when no session rows remain.
    ///
    /// Each obligation names one launch generation, whose launch record (when one is left)
    /// is settled first ([`Self::settle_failed_restart_host`]). Older obligations may have
    /// no record because the previous supervisor removed it after confirming the host gone.
    /// A record's starter must be fenced before an empty scope can satisfy the obligation,
    /// since a start still under way could create the scope after the sweep looked.
    ///
    /// A replacement host that still answers at the recorded socket is the other shape a
    /// failed teardown leaves (its sweep and its host's end both failed). Such a host has
    /// already started its agent, so once its tag shows it is exactly this launch's, the
    /// scope is swept and the host is shut down over the connection the settle opened.
    /// Its record and the obligation are retired only once both the sweep and the host's
    /// end are confirmed. A host with any other tag, or one that cannot be read, is left
    /// alone with the record and the obligation, as is anything the settle cannot tell.
    ///
    /// A direct agent's failed Restart leaves the same obligation, with an agent host's
    /// launch record, when its session was deleted meanwhile (a session that still exists
    /// leaves the launch to its own next Restart or Delete instead, R-SQ6T4). The terminal
    /// settle refuses that record; [`Self::settle_failed_direct_restart_host`] settles it
    /// instead, ending an answering replacement itself, and only the sweep is left here.
    pub(super) async fn retry_pending_scope_cleanups(&self, deadline: tokio::time::Instant) {
        // Leave enough of the remaining startup budget for the ordinary signals and confirmation after the
        // optional Podman stop. An answering replacement host is shut down in that same remainder, after
        // the sweep; `hosts::stop::shut_down` can take around 25 seconds at worst (its `Shutdown`, the
        // end wait, then the verified signal's graces). The deadline cutting it short is safe: the record
        // and the obligation are only retired after a confirmed end, so the next start tries again.
        let now = tokio::time::Instant::now();
        let podman_deadline = now
            + deadline
                .saturating_duration_since(now)
                .saturating_sub(Duration::from_secs(10));
        let work = async {
            let pending = match self.store.pending_scope_cleanups().await {
                Ok(pending) => pending,
                Err(error) => {
                    warn!(error = %format!("{error:#}"), "could not read pending restart scope cleanups");
                    return;
                }
            };
            if pending.is_empty() {
                return;
            }
            let known = match self.store.known_session_ids().await {
                Ok(known) => known,
                Err(error) => {
                    warn!(error = %format!("{error:#}"), "could not identify sessions to protect during restart scope cleanup");
                    return;
                }
            };
            let held = self.held_terminals().await;
            for (id, generation) in pending {
                if let Some(unit) = crate::scope::unit_name(&id, generation) {
                    let restored = known.contains(&id);
                    if restored {
                        match self.store.session(&id).await {
                            Ok(Some(row)) if row.generation == generation => {
                                warn!(session = %id, generation,
                                    "the restored session still owns the pending restart scope");
                                continue;
                            }
                            Ok(_) => {}
                            Err(error) => {
                                warn!(session = %id, generation, error = %format!("{error:#}"),
                                    "could not check which generation the restored session owns");
                                continue;
                            }
                        }
                    }
                    let artifacts = LaunchArtifacts::for_launch(&self.state_dir, &id, generation);
                    let artifacts = match artifacts.resolve_host(self.boot_tag()).await {
                        Ok(found) => found,
                        Err(error) => {
                            warn!(session = %id, generation, %error,
                                "restart scope cleanup could not locate its host record");
                            continue;
                        }
                    };
                    // A direct agent's Restart records an agent host, which
                    // only its own settle can read and end (`direct_agents`);
                    // once it has, what is left is the sweep, as for a
                    // terminal host that is gone.
                    let answering = if super::is_agent_launch_record(artifacts.host()).await {
                        match self
                            .settle_failed_direct_restart_host(&id, generation, &artifacts)
                            .await
                        {
                            Ok(()) => None,
                            Err(error) => {
                                warn!(session = %id, generation, error = %format!("{error:#}"),
                                    "restart scope cleanup is waiting for its recorded agent host");
                                continue;
                            }
                        }
                    } else {
                        match self
                            .settle_failed_restart_host(&artifacts, &held.sockets)
                            .await
                        {
                            Ok(FailedRestartHost::Gone) => None,
                            // Only a host tagged for exactly this session's launch generation
                            // is the replacement the obligation was left for. Anything else at
                            // the recorded socket says nothing about whether that replacement's
                            // scope can still fill, so the host, the record and the obligation
                            // are all left for a later start, untouched.
                            Ok(FailedRestartHost::Answered {
                                socket,
                                connection,
                                info,
                            }) => match crate::hosts::HostTag::decode(&info.tag) {
                                Ok(tag)
                                    if tag.session_id == id
                                        && matches!(tag.role, crate::hosts::HostRole::Agent { generation: found, .. } if found == generation) =>
                                {
                                    Some((socket, connection))
                                }
                                Ok(tag) => {
                                    warn!(session = %id, generation, socket = %socket.display(), ?tag,
                                    "the failed restart's recorded socket serves a host for another \
                                     terminal; leaving it and the restart scope cleanup in place");
                                    continue;
                                }
                                Err(unreadable) => {
                                    warn!(session = %id, generation, socket = %socket.display(),
                                    %unreadable,
                                    "the failed restart's recorded host carries a tag this build \
                                     cannot read; leaving it and the restart scope cleanup in place");
                                    continue;
                                }
                            },
                            Err(error) => {
                                warn!(session = %id, generation, error = %format!("{error:#}"),
                                "restart scope cleanup is waiting for its recorded host start");
                                continue;
                            }
                        }
                    };
                    let sweep = if restored {
                        reap_recorded_scope(&self.seams.scopes, unit, &id, podman_deadline).await
                    } else {
                        reap_process_tree_with_podman_deadline(
                            &self.seams.scopes,
                            ScopeUnits::recorded(Some(unit)),
                            None,
                            &id,
                            &SweepTarget::AgentOnly,
                            Some(podman_deadline),
                        )
                        .await
                    };
                    let swept = match sweep {
                        Ok(_) => true,
                        Err(error) => {
                            warn!(session = %id, generation, error = %format!("{error:#}"),
                                "restart scope cleanup is still unconfirmed");
                            false
                        }
                    };
                    // The answering host is ended even when the sweep failed. No session's
                    // terminal holds it, so only this retry, or a Delete of a session that
                    // reuses the ID (which settles every launch record of that ID), would
                    // ever end it, and its hangup reaches the agent the sweep could not
                    // confirm gone. With the host gone the next
                    // start settles the record as gone and retries the sweep alone, the
                    // shape this retry already handles; the record and the obligation stay
                    // until both are confirmed.
                    if let Some((socket, connection)) = answering {
                        match crate::hosts::stop::shut_down(
                            *connection,
                            &socket,
                            crate::hosts::StopLimits::default(),
                        )
                        .await
                        {
                            crate::hosts::HostOutcome::Stopped(how) => {
                                info!(session = %id, generation, socket = %socket.display(),
                                    how = %how, "ended a failed restart's terminal host");
                                self.remove_ended_socket(&socket).await;
                            }
                            crate::hosts::HostOutcome::Unconfirmed(why) => {
                                warn!(session = %id, generation, socket = %socket.display(), %why,
                                    "a failed restart's terminal host may still run; its restart \
                                     scope cleanup stays for the next start");
                                continue;
                            }
                        }
                    }
                    if !swept {
                        continue;
                    }
                    if !artifacts.remove_host_record_best_effort().await {
                        continue;
                    }
                } else {
                    warn!(session = ?id, generation, "discarding pending restart cleanup with an invalid session id");
                }
                if let Err(error) = self
                    .store
                    .retire_pending_scope_cleanup(&id, generation)
                    .await
                {
                    warn!(session = ?id, generation, error = %format!("{error:#}"),
                        "could not retire pending restart scope cleanup");
                }
            }
        };
        if tokio::time::timeout_at(deadline, work).await.is_err() {
            warn!(
                "restart scope cleanup ran out of startup time; remaining obligations stay for the next start"
            );
        }
    }

    /// Confirm that a failed Restart's replacement left no host running, for the unwind
    /// of a replacement whose start failed ([`Self::unwind_failed_host_relaunch`]).
    ///
    /// A host that answers at the recorded socket is an error here, never something to
    /// end: an unwind that found its replacement live must keep the Restart ambiguous
    /// rather than restore the previous terminal over a running agent. No held sockets
    /// are checked: the recorded socket is the one this Restart's own failed start drew.
    async fn confirm_failed_restart_host_gone(
        &self,
        artifacts: &LaunchArtifacts,
    ) -> anyhow::Result<()> {
        match self
            .settle_failed_restart_host(artifacts, &HashSet::new())
            .await?
        {
            FailedRestartHost::Gone => Ok(()),
            // The connection drops here, which leaves the host as it was.
            FailedRestartHost::Answered { socket, .. } => {
                anyhow::bail!("the recorded host at {} is still running", socket.display())
            }
        }
    }

    /// Settle a failed Restart's exact launch record before cleanup can trust a vacant
    /// scope: its first stage fenced, then what answers at its socket
    /// ([`Self::settle_launch_record`]).
    ///
    /// [`FailedRestartHost::Gone`] when there is no record (or an empty one) or nothing
    /// serves its socket, whose leftover file is then removed. A host that answers comes
    /// back with the connection that now owns it, for the caller to judge by its tag. An
    /// error for everything that cannot be told: a record that is not a regular file or
    /// cannot be read, a first stage that may still run, something at the socket that
    /// does not answer usefully, and a socket in `held_sockets`. A live terminal holding
    /// the socket may be part of a restored session, and must stay connected and alone.
    ///
    /// This runs both for an ordinary failed Restart unwinding with its row still present
    /// and for a deleted session's obligation at startup: it can wait for a still-running
    /// first stage, end it with the verified signal and remove its socket before the
    /// caller removes the record.
    async fn settle_failed_restart_host(
        &self,
        artifacts: &LaunchArtifacts,
        held_sockets: &HashSet<OsString>,
    ) -> anyhow::Result<FailedRestartHost> {
        let path = artifacts.host();
        match tokio::fs::symlink_metadata(path).await {
            Ok(metadata) if metadata.is_file() => {}
            Ok(_) => anyhow::bail!("the failed restart's launch record is not a regular file"),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(FailedRestartHost::Gone);
            }
            Err(error) => {
                return Err(anyhow::Error::new(error)
                    .context("checking the failed restart's launch record"));
            }
        }
        let Some(record) = super::read_launch_record(path).await? else {
            return Ok(FailedRestartHost::Gone);
        };
        crate::hosts::existing_hosts_dir(&std::path::absolute(&self.state_dir)?)?;
        let socket = self.recorded_socket(&record)?;
        if socket
            .file_name()
            .is_some_and(|name| held_sockets.contains(name))
        {
            anyhow::bail!("the recorded socket is still held by a terminal");
        }
        match self.settle_launch_record(&record, &socket).await {
            Ok(AtRecordedSocket::Gone) => {
                self.remove_ended_socket(&socket).await;
                Ok(FailedRestartHost::Gone)
            }
            Ok(AtRecordedSocket::Answered { connection, info }) => {
                Ok(FailedRestartHost::Answered {
                    socket,
                    connection,
                    info,
                })
            }
            Ok(AtRecordedSocket::NoAnswer(error)) => Err(error.into()),
            Ok(AtRecordedSocket::NoInfo { error, .. }) => Err(error.into()),
            Err(error) => Err(anyhow::Error::msg(error)),
        }
    }
}

/// What a failed Restart's launch record left, once settled
/// ([`Supervisor::settle_failed_restart_host`]).
enum FailedRestartHost {
    /// No host runs at the recorded socket and none can start there: the record is
    /// missing or empty, or its first stage is fenced and nothing serves the socket.
    Gone,
    /// A host answered at the recorded socket, which no terminal on the map holds. Its
    /// first stage is fenced, and a host that answers has already started its one child,
    /// so it can start nothing more. Whose host it is, `info`'s tag says; `connection`
    /// owns the host now (boxed, as in [`AtRecordedSocket::Answered`]), and dropping it
    /// leaves the host as it was.
    Answered {
        socket: PathBuf,
        connection: Box<crate::hosts::HostConnection>,
        info: terminal_host::protocol::Info,
    },
}

/// On the supervisor's one expected starter wait, bring any late host
/// to readiness before reaping the stand-in. The stand-in doesn't name
/// the socket on its command line, so even the client's process search finds
/// nothing there. Only the wait on the recorded identity releases the start.
#[cfg(all(test, target_os = "linux"))]
pub(super) async fn waiting_replacement(
    state: &Path,
    scopes: crate::scope::ScopeManager,
    start: impl Fn() -> Option<crate::hosts::StartingHost> + Send + Sync + 'static,
) -> (Arc<Supervisor>, crate::hosts::HostProcess) {
    use super::{FaultHooks, SupervisorSeams, SupervisorTimeouts, tests::dummy_exe};

    let child = tokio::process::Command::new("sleep")
        .arg("600")
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let starter = crate::hosts::HostProcess::current(child.id().unwrap()).unwrap();
    let child = std::sync::Mutex::new(Some(child));
    let waiting = move || {
        let mut child = child.lock().unwrap().take().expect("one starter wait");
        assert!(starter.is_running().unwrap());
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                if let Some(host) = start() {
                    host.finish().await.expect("the late host reported ready");
                }
                child.kill().await.unwrap();
            })
        });
    };
    let sup = Supervisor::new_with_seams(
        state,
        dummy_exe(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(scopes),
            faults: FaultHooks {
                launch_starter_waiting: Some(Arc::new(waiting)),
                ..FaultHooks::default()
            },
            ..SupervisorSeams::default()
        },
    )
    .await
    .unwrap();
    (sup, starter)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::super::tests::{StateDir, dummy_exe, entry_with};
    use super::super::{RelaunchDisposition, SupervisorSeams, SupervisorTimeouts};
    use super::*;

    /// An empty scope can still acquire an agent while its starter runs.
    /// Only a socket that stays vacant through the fence lets the unwind
    /// sweep and release the previous terminal for restoration. An answer
    /// there must survive with the failed launch's evidence.
    /// This checks the unwind's decision. Restart acts on it later,
    /// outside this test, when it restores or retains the launch.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn failed_terminal_restart_checks_again_after_the_starter_ends() {
        use super::super::host_launch::LaunchHostRecord;
        use crate::hosts::{self, ConnectError, HostConnection, HostRole, HostTag};
        use crate::scope::{ScopeManager, ScopeOp};

        for late in [false, true] {
            let state = StateDir::new();
            let id = uuid::Uuid::new_v4().to_string();
            let unit = crate::scope::unit_name(&id, 2).unwrap();
            let ops = Arc::new(std::sync::Mutex::new(Vec::new()));
            let sink = Arc::clone(&ops);
            let scopes = ScopeManager::fake_vanishing(
                0,
                Arc::new(move |op| {
                    sink.lock().unwrap().push(op.clone());
                }),
            );
            let name = hosts::free_host_name(state.path()).unwrap();
            let socket = name.socket_in(&hosts::hosts_dir(state.path()));
            let (sup, starter) = waiting_replacement(state.path(), scopes, {
                let name = name.clone();
                let dir = state.path().to_path_buf();
                let tag = HostTag {
                    session_id: id.clone(),
                    created_ns: hosts::tag::creation_stamp(),
                    role: HostRole::Agent {
                        generation: 2,
                        agent_instance: None,
                    },
                };
                move || {
                    late.then(|| {
                        hosts::start_host(
                            &hosts::test_program::unit_test_host_program(),
                            &dir,
                            name.clone(),
                            hosts::ChildSpec {
                                argv: vec!["/bin/true".into()],
                                cwd: dir.clone(),
                                env: vec![],
                                size: terminal_host::protocol::Size { cols: 80, rows: 24 },
                                journal_cap: hosts::DEFAULT_JOURNAL_CAP,
                                initial_snapshot: None,
                            },
                            &tag,
                        )
                        .unwrap()
                    })
                }
            })
            .await;
            let artifacts = LaunchArtifacts::for_launch(state.path(), &id, 2);
            let record = LaunchHostRecord {
                socket: name,
                starter,
            }
            .encode();
            std::fs::write(artifacts.host(), &record).unwrap();
            std::fs::write(artifacts.spec(), "unconsumed").unwrap();
            assert!(starter.is_running().unwrap());
            assert!(matches!(
                HostConnection::connect(&socket).await,
                Err(ConnectError::Gone(_))
            ));
            assert!(sup.seams.scopes.available().await);
            assert!(!sup.seams.scopes.exists(&unit).await.unwrap());
            ops.lock().unwrap().clear();
            let failure = sup
                .unwind_failed_host_relaunch(
                    &id,
                    Some(&unit),
                    HostLeft::MayRemain {
                        socket: socket.clone(),
                    },
                    &artifacts,
                    anyhow::anyhow!("start failed"),
                )
                .await;
            assert!(!starter.is_running().unwrap());
            assert_eq!(ops.lock().unwrap().contains(&ScopeOp::Exists(unit)), !late);
            assert_eq!(failure.scope_cleanup_unconfirmed, late);
            if late {
                assert_eq!(failure.disposition, RelaunchDisposition::Ambiguous(()));
                assert!(
                    format!("{:#}", failure.error).contains("is still running"),
                    "{:#}",
                    failure.error
                );
                assert_eq!(std::fs::read_to_string(artifacts.host()).unwrap(), record);
                assert!(artifacts.spec().is_file());
                assert_replacement_answers(&socket, &id, 2).await;
                sup.end_launch_host(None, &socket, &id).await.unwrap();
            } else {
                assert_eq!(failure.disposition, RelaunchDisposition::Definitive);
                assert!(!artifacts.host().try_exists().unwrap());
                assert!(!artifacts.spec().try_exists().unwrap());
            }
        }
    }

    /// The portable sweep cannot confirm a scrubbed process in a recorded scope.
    /// Restart keeps the failed generation when the scope manager is unavailable,
    /// and with it the per-launch profile its shim recorded writing.
    ///
    /// Why the profile: an agent the sweep could not confirm gone may still be
    /// running and reading the profile it started with, so the unwind unlinks
    /// it only after a confirmed sweep (R-1C96D); here it must survive, with
    /// its record, for the kept record's Restart or Delete.
    #[farhelm_testtrace::test]
    async fn failed_relaunch_keeps_its_record_when_its_scope_cannot_be_confirmed() {
        let state = StateDir::new();
        let scopes = crate::scope::ScopeManager::fake_reprobing(false, false, Arc::new(|_| {}));
        let seams = SupervisorSeams {
            scopes: Arc::new(scopes),
            ..SupervisorSeams::default()
        };
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            seams,
        )
        .await
        .unwrap();
        let id = uuid::Uuid::new_v4().to_string();
        let scope = crate::scope::unit_name(&id, 1).unwrap();
        let artifacts = LaunchArtifacts::for_launch(state.path(), &id, 1);
        let record = super::super::host_launch::LaunchHostRecord {
            socket: crate::hosts::free_host_name(state.path()).unwrap(),
            starter: crate::hosts::HostProcess {
                pid: std::process::id(),
                start: 0,
            },
        };
        std::fs::write(artifacts.host(), record.encode())
            .expect("failed generation's record exists");
        let home = state.path().join("agent-home");
        std::fs::create_dir(&home).unwrap();
        let profile = home.join(format!("farhelm-{id}-1.config.toml"));
        std::fs::write(&profile, "x = 1\n").unwrap();
        std::fs::write(artifacts.profile_record(), profile.to_str().unwrap()).unwrap();
        let failure = sup
            .unwind_failed_host_relaunch(
                &id,
                Some(&scope),
                HostLeft::Nothing,
                &artifacts,
                anyhow::anyhow!("start failed"),
            )
            .await;
        assert_eq!(failure.disposition, RelaunchDisposition::Ambiguous(()));
        assert!(failure.scope_cleanup_unconfirmed);
        assert!(format!("{:#}", failure.error).contains(&scope));
        assert!(artifacts.host().exists());
        assert!(
            profile.exists() && artifacts.profile_record().exists(),
            "an unconfirmed sweep keeps the profile the agent may still be reading"
        );
    }

    /// A replacement whose row disappeared has no stored scope flag. The launch record only names its host,
    /// so the retry must come from the separate obligation even when there are no sessions to rediscover.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn a_deleted_restarts_scope_is_retried_at_startup_after_its_host_is_gone() {
        use super::super::host_launch::LaunchHostRecord;
        use super::super::tests::serve_until_answering;
        use crate::scope::{ScopeManager, ScopeOp};

        for unrelated_session in [false, true] {
            let state = StateDir::new();
            let id = uuid::Uuid::new_v4().to_string();
            let generation = 3;
            let unit = crate::scope::unit_name(&id, generation).unwrap();
            let name =
                crate::hosts::free_host_name(state.path()).expect("allocate host socket name");
            let socket = name.socket_in(&crate::hosts::hosts_dir(state.path()));
            let artifacts = LaunchArtifacts::for_launch(state.path(), &id, generation);
            let sup = supervisor_with_scopes(
                &state,
                ScopeManager::fake_reprobing(false, false, Arc::new(|_| {})),
            )
            .await;
            store_launching_row(&sup, &id, generation, true, None).await;
            let row = sup
                .store
                .session(&id)
                .await
                .unwrap()
                .expect("replacement launch row");
            assert!(row.launch_scoped);
            assert_eq!(row.generation, generation);
            let other_id = uuid::Uuid::new_v4().to_string();
            if unrelated_session {
                store_launching_row(&sup, &other_id, 0, true, None).await;
            }
            sup.store
                .delete_session(&id, None)
                .await
                .expect("delete during restart");
            assert!(sup.store.session(&id).await.unwrap().is_none());
            let record = LaunchHostRecord {
                socket: name,
                starter: crate::hosts::HostProcess {
                    pid: std::process::id(),
                    start: 0,
                },
            };
            std::fs::write(artifacts.host(), record.encode())
                .expect("replacement's launch record exists");
            assert!(!socket.exists(), "the replacement host is already gone");

            let teardown = sup
                .tear_down_relaunch_deleted_meanwhile(
                    &id,
                    generation,
                    Some(&unit),
                    &HostTerminal::gone(&socket, None),
                    &artifacts,
                )
                .await;
            let error = deleted_error(&id, &artifacts, teardown).await;
            assert!(format!("{error:#}").contains(&unit));
            assert!(
                artifacts.host().exists(),
                "the host record is still needed while the scope is unresolved"
            );
            let obligation = [(id.clone(), generation)];
            assert_eq!(
                sup.store.pending_scope_cleanups().await.unwrap(),
                obligation
            );
            drop(sup);

            let sup = supervisor_with_scopes(
                &state,
                ScopeManager::fake_reprobing(false, false, Arc::new(|_| {})),
            )
            .await;
            let serving = serve_until_answering(&sup).await;
            assert_eq!(
                sup.store.pending_scope_cleanups().await.unwrap(),
                obligation
            );
            assert!(
                artifacts.host().exists(),
                "another failed sweep keeps the record"
            );
            serving.abort();
            assert!(serving.await.unwrap_err().is_cancelled());
            drop(sup);

            let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
            let sink = Arc::clone(&observed);
            let sup = supervisor_with_scopes(
                &state,
                ScopeManager::fake_vanishing_after_signal(
                    "SIGTERM",
                    Arc::new(move |op| {
                        sink.lock().unwrap().push(op.clone());
                    }),
                ),
            )
            .await;
            // Constructing a supervisor alone does not claim the right to serve or consume this obligation.
            assert_eq!(
                sup.store.pending_scope_cleanups().await.unwrap(),
                obligation
            );
            let serving = serve_until_answering(&sup).await;
            assert!(sup.store.pending_scope_cleanups().await.unwrap().is_empty());
            assert!(
                !artifacts.host().exists(),
                "successful cleanup retires the record"
            );
            {
                let operations = observed.lock().unwrap();
                let signal = ScopeOp::Kill {
                    unit: unit.clone(),
                    signal: "SIGTERM".into(),
                };
                let at = operations
                    .iter()
                    .position(|op| op == &signal)
                    .expect("startup signals the recorded generation");
                assert!(operations[..at].contains(&ScopeOp::Exists(unit.clone())));
                assert!(operations[at + 1..].contains(&ScopeOp::Exists(unit.clone())));
                assert!(
                    operations.iter().all(|op| match op {
                        ScopeOp::Kill {
                            unit: signalled, ..
                        } => signalled == &unit,
                        _ => true,
                    }),
                    "startup leaves unrelated scopes alone: {operations:?}"
                );
            }
            assert!(sup.store.session(&id).await.unwrap().is_none());
            assert_eq!(
                sup.store.session(&other_id).await.unwrap().is_some(),
                unrelated_session
            );
            serving.abort();
            assert!(serving.await.unwrap_err().is_cancelled());
        }
    }

    /// Why: a direct agent's failed Restart whose sweep of the new scope
    /// failed, and whose session was deleted meanwhile, leaves that scope
    /// to this retry (R-SQ6T4; a session that still exists leaves it to its
    /// own next Restart or Delete instead). Its launch record is an agent
    /// host's, which the terminal settle refuses by design. Without the
    /// agent-record settle the obligation would wait on that refusal at
    /// every start, and the scope would never be swept.
    ///
    /// Specified: with no session row, and an agent launch record whose
    /// start has ended and whose agent host still answers with the failed
    /// generation's tag, a start whose sweep fails ends that host but keeps
    /// both the record and the obligation; a start whose sweep succeeds
    /// signals exactly the recorded generation's scope, then retires the
    /// obligation and removes the record.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn a_deleted_sessions_failed_direct_restart_scope_is_retried_at_startup() {
        use super::super::direct_agents::AgentLaunchRecord;
        use crate::direct_agent::runtime::tests::{agent_host_ended, tagged_agent_host};
        use crate::scope::{ScopeManager, ScopeOp};

        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let generation = 2;
        let unit = crate::scope::unit_name(&id, generation).unwrap();
        let artifacts = LaunchArtifacts::for_launch(state.path(), &id, generation);
        std::fs::create_dir_all(artifacts.host().parent().unwrap()).unwrap();
        // An answering replacement (gate b r2 nit 5): the retry must end it
        // before it sweeps, not only cope with a socket nothing serves.
        let replacement = tagged_agent_host(state.path(), &id, generation).await;
        let name = replacement
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap();
        let record = AgentLaunchRecord {
            socket: crate::hosts::HostName::parse(name).unwrap(),
            starter: ended_starter(),
        };
        std::fs::write(artifacts.host(), record.encode()).unwrap();
        let obligation = [(id.clone(), generation)];

        let sup = supervisor_with_scopes(
            &state,
            ScopeManager::fake_reprobing(false, false, Arc::new(|_| {})),
        )
        .await;
        sup.store
            .record_pending_scope_cleanup(&id, generation)
            .await
            .unwrap();
        sup.retry_pending_scope_cleanups(tokio::time::Instant::now() + Duration::from_secs(30))
            .await;
        assert_eq!(
            sup.store.pending_scope_cleanups().await.unwrap(),
            obligation
        );
        assert!(artifacts.host().exists(), "a failed sweep keeps the record");
        assert!(
            agent_host_ended(&replacement).await,
            "the answering replacement was ended before the sweep"
        );
        drop(sup);

        let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = Arc::clone(&observed);
        let sup = supervisor_with_scopes(
            &state,
            ScopeManager::fake_vanishing_after_signal(
                "SIGTERM",
                Arc::new(move |op| sink.lock().unwrap().push(op.clone())),
            ),
        )
        .await;
        sup.retry_pending_scope_cleanups(tokio::time::Instant::now() + Duration::from_secs(30))
            .await;
        assert!(sup.store.pending_scope_cleanups().await.unwrap().is_empty());
        assert!(
            !artifacts.host().exists(),
            "a confirmed sweep retires the record"
        );
        let operations = observed.lock().unwrap();
        assert!(
            operations.contains(&ScopeOp::Kill {
                unit: unit.clone(),
                signal: "SIGTERM".into(),
            }),
            "the recorded generation's scope was signalled: {operations:?}"
        );
        assert!(
            operations.iter().all(|op| match op {
                ScopeOp::Kill {
                    unit: signalled, ..
                } => signalled == &unit,
                _ => true,
            }),
            "no other scope was signalled: {operations:?}"
        );
    }

    /// Why: the startup retry settles a deleted session's failed direct
    /// Restart host with a plain shutdown, never a pinning end. Its sweep
    /// takes no roots, so a pin adds nothing there, and a pin that refused
    /// (a host whose running child cannot be read) would never even ask
    /// that replacement to end, leaving it running at every start
    /// (R-SQ6T4).
    ///
    /// Specified: with no session row, an ended first stage, and an agent
    /// host answering with the failed generation's tag that says its child
    /// runs but names one that cannot be pinned, a start asks that host to
    /// shut down. The stand-in is served by this test's own process, which
    /// never ends and whose command line names no socket, so its end is not
    /// confirmed and the verified signal refuses it (R-SCC4F, R-FYA95): the
    /// obligation and the record stay. A real host's end retiring both is
    /// the previous test's.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn a_deleted_restarts_replacement_with_an_unreadable_child_is_shut_down_without_a_pin_at_startup()
     {
        use super::super::direct_agents::AgentLaunchRecord;
        use crate::direct_agent::runtime::tests::StandInAgentHost;
        use crate::hosts::tag::{HostRole, HostTag};
        use crate::scope::ScopeManager;

        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let generation = 2;
        let artifacts = LaunchArtifacts::for_launch(state.path(), &id, generation);
        std::fs::create_dir_all(artifacts.host().parent().unwrap()).unwrap();
        let agents = crate::hosts::ensure_agents_dir(state.path()).unwrap();
        let name = crate::hosts::HostName::random().unwrap();
        let tag = HostTag {
            session_id: id.clone(),
            created_ns: crate::hosts::tag::creation_stamp(),
            role: HostRole::Agent {
                generation,
                agent_instance: None,
            },
        };
        let replacement =
            StandInAgentHost::unpinnable(&agents.join(name.to_string()), tag.encode().unwrap());
        let record = AgentLaunchRecord {
            socket: name,
            starter: ended_starter(),
        };
        std::fs::write(artifacts.host(), record.encode()).unwrap();

        let sup = supervisor_with_scopes(
            &state,
            ScopeManager::fake_vanishing_after_signal("SIGTERM", Arc::new(|_| {})),
        )
        .await;
        sup.store
            .record_pending_scope_cleanup(&id, generation)
            .await
            .unwrap();
        sup.retry_pending_scope_cleanups(tokio::time::Instant::now() + Duration::from_secs(30))
            .await;
        assert!(
            replacement
                .shut_down
                .load(std::sync::atomic::Ordering::SeqCst),
            "the replacement was shut down without its child pinned"
        );
        assert!(
            !sup.store.pending_scope_cleanups().await.unwrap().is_empty(),
            "an end not confirmed keeps the obligation"
        );
        assert!(
            artifacts.host().exists(),
            "an end not confirmed keeps the record"
        );
        replacement.task.abort();
    }

    /// Why: the start-up retry of a deleted session's failed direct Restart
    /// reaches its agent host by the socket name a launch record holds, and
    /// the agent host's client cannot tell who listens there. While the
    /// agent socket directory is refused, the retry must not fence, connect
    /// to or end anything, and must not take the refusal for a gone host
    /// (R-9K9QQ): the obligation is retired only once host and scope are
    /// confirmed (R-3QJK3), so it waits for a start that finds the
    /// directory private.
    /// A refusal that held up every other obligation would turn one bad
    /// directory into lost cleanup for unrelated sessions.
    ///
    /// Specified: with no session row, an ended first stage, an agent host
    /// answering with the failed generation's tag and the agent socket
    /// directory at mode 0755, a retry keeps that obligation and its record
    /// and signals no scope of that launch, while another deleted session's
    /// obligation, with no record, is swept and retired in the same pass.
    /// Back at 0700 the host still answers, and the next retry ends it,
    /// signals the launch's scope and retires the obligation and the record.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn a_failed_direct_restarts_cleanup_waits_while_the_agents_directory_is_refused() {
        use std::os::unix::fs::PermissionsExt as _;

        use super::super::direct_agents::AgentLaunchRecord;
        use crate::direct_agent::runtime::tests::{
            agent_host_answers, agent_host_ended, tagged_agent_host,
        };
        use crate::scope::{ScopeManager, ScopeOp};

        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let generation = 2;
        let unit = crate::scope::unit_name(&id, generation).unwrap();
        let artifacts = LaunchArtifacts::for_launch(state.path(), &id, generation);
        std::fs::create_dir_all(artifacts.host().parent().unwrap()).unwrap();
        let replacement = tagged_agent_host(state.path(), &id, generation).await;
        let name = replacement
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap();
        let record = AgentLaunchRecord {
            socket: crate::hosts::HostName::parse(name).unwrap(),
            starter: ended_starter(),
        };
        std::fs::write(artifacts.host(), record.encode()).unwrap();
        let other = uuid::Uuid::new_v4().to_string();
        let other_unit = crate::scope::unit_name(&other, 1).unwrap();
        let agents = crate::hosts::agents_dir(state.path());
        let mode = |mode| std::fs::set_permissions(&agents, std::fs::Permissions::from_mode(mode));
        mode(0o755).unwrap();

        let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = Arc::clone(&observed);
        let scopes = || {
            let sink = Arc::clone(&sink);
            ScopeManager::fake_vanishing_after_signal(
                "SIGTERM",
                Arc::new(move |op| sink.lock().unwrap().push(op.clone())),
            )
        };
        let sup = supervisor_with_scopes(&state, scopes()).await;
        for (session, generation) in [(&id, generation), (&other, 1)] {
            sup.store
                .record_pending_scope_cleanup(session, generation)
                .await
                .unwrap();
        }
        sup.retry_pending_scope_cleanups(tokio::time::Instant::now() + Duration::from_secs(30))
            .await;
        assert_eq!(
            sup.store.pending_scope_cleanups().await.unwrap(),
            [(id.clone(), generation)],
            "only the obligation behind the refused directory is kept"
        );
        assert!(artifacts.host().exists(), "its record is kept");
        {
            let operations = observed.lock().unwrap();
            let killed = |wanted: &str| {
                operations.iter().any(
                    |op| matches!(op, ScopeOp::Kill { unit: signalled, .. } if signalled == wanted),
                )
            };
            assert!(
                !killed(&unit),
                "nothing of that launch was swept: {operations:?}"
            );
            assert!(
                killed(&other_unit),
                "the other obligation was swept: {operations:?}"
            );
        }
        drop(sup);

        mode(0o700).unwrap();
        assert!(
            agent_host_answers(&replacement).await,
            "the host behind the refused directory was left running"
        );
        observed.lock().unwrap().clear();
        let sup = supervisor_with_scopes(&state, scopes()).await;
        sup.retry_pending_scope_cleanups(tokio::time::Instant::now() + Duration::from_secs(30))
            .await;
        assert!(sup.store.pending_scope_cleanups().await.unwrap().is_empty());
        assert!(
            !artifacts.host().exists(),
            "a confirmed cleanup retires the record"
        );
        assert!(agent_host_ended(&replacement).await, "the host was ended");
        let operations = observed.lock().unwrap();
        assert!(
            operations.contains(&ScopeOp::Kill {
                unit: unit.clone(),
                signal: "SIGTERM".into(),
            }),
            "the recorded generation's scope was signalled: {operations:?}"
        );
    }

    /// Both Restart paths have to distinguish a failed lookup from proof of deletion (R-9A5TQ).
    #[cfg(target_os = "linux")]
    #[derive(Clone, Copy, Debug)]
    enum RestartRow {
        Present,
        Deleted,
        Unreadable,
    }

    #[cfg(target_os = "linux")]
    impl RestartRow {
        const CASES: [Self; 3] = [Self::Present, Self::Deleted, Self::Unreadable];

        /// Establish what the failed Restart will see. For a lookup failure break only the
        /// session decoder. Closing the database would mask an attempted write.
        async fn prepare(self, store: &crate::store::SessionStore, db: &Path, id: &str) {
            match self {
                Self::Present => assert!(store.session(id).await.unwrap().is_some()),
                Self::Deleted => {
                    store.delete_session(id, None).await.unwrap();
                    assert!(store.session(id).await.unwrap().is_none());
                }
                Self::Unreadable => {
                    let changed = rusqlite::Connection::open(db)
                        .unwrap()
                        .execute(
                            "UPDATE sessions SET outcome_state = 'teleported' WHERE id = ?1",
                            [id],
                        )
                        .unwrap();
                    assert_eq!(changed, 1);
                    assert!(store.session(id).await.is_err());
                }
            }
        }

        /// Check the entire list before the positive control so a write for the wrong launch
        /// can't pass. The control must work even with the unreadable row still in place.
        async fn check(self, sup: &Supervisor, id: &str, generation: i64) {
            // The terminal start hook uses a separate connection. Check the premise on the
            // supervisor's own connection too, before testing that it can still write.
            let row = sup.store.session(id).await;
            match self {
                Self::Present => assert!(row.unwrap().is_some()),
                Self::Deleted => assert!(row.unwrap().is_none()),
                Self::Unreadable => assert!(row.is_err()),
            }
            let pending = sup.store.pending_scope_cleanups().await.unwrap();
            let expected = [(id.to_owned(), generation)];
            match self {
                Self::Deleted => assert_eq!(pending, expected),
                Self::Present | Self::Unreadable => {
                    assert!(
                        pending.is_empty(),
                        "{self:?}: unexpected cleanup {pending:?}"
                    );
                    sup.store
                        .record_pending_scope_cleanup(id, generation)
                        .await
                        .unwrap();
                    assert_eq!(sup.store.pending_scope_cleanups().await.unwrap(), expected);
                }
            }
        }
    }

    /// After a failed direct sweep only a deleted session leaves a startup retry. A surviving
    /// session can settle the launch itself, even if Restart couldn't read its row.
    /// Recording cleanup for it would widen the approved startup retry (R-TTSY5, R-7NVTN).
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn a_kept_sessions_failed_direct_restart_records_no_pending_cleanup() {
        use crate::scope::ScopeManager;

        for row in RestartRow::CASES {
            let state = StateDir::new();
            let sup = supervisor_with_scopes(&state, ScopeManager::disabled()).await;
            let id = uuid::Uuid::new_v4().to_string();
            // Any surviving generation counts, even one older than the failed replacement.
            store_launching_row(&sup, &id, 1, true, None).await;
            row.prepare(&sup.store, &state.path().join("supervisor.db"), &id)
                .await;
            sup.leave_failed_direct_restart_scope(&id, 2).await;
            row.check(&sup, &id, 2).await;
        }
    }

    /// Why: a failed direct Restart of a kept session leaves its launch
    /// record, and possibly an agent host that still answers and a scope
    /// its sweep could not confirm empty (R-SQ6T4). The session's next
    /// Restart is one of the two things that settle it; without that, the
    /// failed launch's agent could resume the conversation beside the new
    /// one, and its record would wait for a Delete that may never come.
    /// The row stays on the failed launch's generation (generations never go
    /// back), so the running launch must be told apart by the socket its
    /// runtime reads: keyed by the row's generation, the settle would end
    /// the running agent's host and keep the failed one's.
    ///
    /// Specified: with a running launch (generation 1, whose socket the
    /// runtime reads) and a failed one (generation 2, the row's), each with
    /// a record and an answering agent host, the settle returns generation
    /// 2 as settled and generation 1 as the running launch, ending neither
    /// host; the sweep before the restart then signals both generations'
    /// scopes with both hosts still answering; ending the settled hosts then
    /// ends only generation 2's and removes its record, keeping generation
    /// 1's, whose host the Restart itself ends once the new one is
    /// published.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn a_kept_sessions_next_restart_settles_its_failed_generation() {
        use super::super::direct_agents::AgentLaunchRecord;
        use crate::direct_agent::runtime::tests::{
            agent_host_answers, agent_host_ended, tagged_agent_host,
        };
        use crate::scope::{ScopeManager, ScopeOp};

        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = Arc::clone(&observed);
        let sup = supervisor_with_scopes(
            &state,
            ScopeManager::fake_vanishing_after_signal(
                "SIGTERM",
                Arc::new(move |op| sink.lock().unwrap().push(op.clone())),
            ),
        )
        .await;
        let mut sockets = Vec::new();
        for generation in [1, 2] {
            let socket = tagged_agent_host(state.path(), &id, generation).await;
            let record = LaunchArtifacts::for_launch(state.path(), &id, generation)
                .host()
                .to_path_buf();
            std::fs::create_dir_all(record.parent().unwrap()).unwrap();
            let name = socket.file_name().and_then(|name| name.to_str()).unwrap();
            std::fs::write(
                &record,
                AgentLaunchRecord {
                    socket: crate::hosts::HostName::parse(name).unwrap(),
                    starter: ended_starter(),
                }
                .encode(),
            )
            .unwrap();
            sockets.push((socket, record));
        }
        let [(running, running_record), (failed, failed_record)] = &sockets[..] else {
            unreachable!("two launches were planted");
        };
        assert!(
            agent_host_answers(failed).await,
            "premise: the failed launch's host answers"
        );

        let mut earlier = sup
            .settle_earlier_agent_hosts(&id, 1, None, Some(running), None)
            .await
            .expect("the failed launch's host is this session's");
        assert_eq!(
            earlier
                .settled
                .iter()
                .map(|(generation, _)| *generation)
                .collect::<Vec<_>>(),
            [2]
        );
        assert_eq!(earlier.running, Some(1), "found by the runtime's socket");
        // Not probed by connecting: an agent host serves one client, so a
        // probe would take the host over from the connection the settle
        // kept, and the end below would then fail. A host that was shut
        // down removes its socket file (`crates/agent-host/CONTRACT.md`,
        // R-QKWRB), so the file still being there says it was not.
        assert!(
            failed.exists() && earlier.hosts.len() == 1,
            "the settle ends no agent host: the failed launch's host still runs for the sweep"
        );

        // The entry as a supervisor that reloaded the row has it: on the
        // failed launch's generation and scope.
        let mut entry = entry_with(None, LastOutcome::Running);
        entry.info.id = id.clone();
        entry.generation = 2;
        entry.scope = crate::scope::unit_name(&id, 2);
        sup.sweep_before_direct_restart(&entry, &earlier, None)
            .await
            .expect("both scopes are confirmed empty");
        assert!(
            failed.exists(),
            "the sweep ran with the failed launch's host still running"
        );
        assert!(
            failed_record.exists(),
            "the sweep alone removes no record: the settled host has not been ended yet"
        );
        sup.end_earlier_agent_hosts(&id, &mut earlier)
            .await
            .expect("the failed launch's host ends");
        assert!(
            agent_host_ended(failed).await,
            "the failed launch's host was ended"
        );
        assert!(
            agent_host_answers(running).await,
            "the running launch's host is left for the Restart to end"
        );
        {
            let operations = observed.lock().unwrap();
            for generation in [1, 2] {
                let unit = crate::scope::unit_name(&id, generation).unwrap();
                assert!(
                    operations.contains(&ScopeOp::Kill {
                        unit,
                        signal: "SIGTERM".into(),
                    }),
                    "generation {generation}'s scope was signalled: {operations:?}"
                );
            }
        }
        assert!(
            !failed_record.exists(),
            "the settled launch's record is removed"
        );
        assert!(running_record.exists(), "the running launch's record stays");
        sup.end_agent_host(running, &id)
            .await
            .expect("end the running launch's host");
    }

    /// A failed first stage can leave a scope. Keep the launch record in all three cases,
    /// but arrange a startup retry only when deletion leaves nobody to settle the launch.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn a_failed_replacement_keeps_scope_cleanup_when_its_row_is_deleted() {
        for row in RestartRow::CASES {
            fail_terminal_replacement(row).await;
        }
    }

    /// Ordinary Delete waits for the lifecycle claim. Change the row at the start seam so
    /// the claim succeeds and only the unwind sees the deletion or lookup error.
    #[cfg(target_os = "linux")]
    async fn fail_terminal_replacement(case: RestartRow) {
        use super::super::{FaultHooks, RelaunchPlan};
        use crate::scope::ScopeManager;
        use std::os::unix::fs::PermissionsExt;

        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let sup = supervisor_with_scopes(&state, ScopeManager::disabled()).await;
        store_launching_row(&sup, &id, 0, false, None).await;
        drop(sup);

        let program = state.path().join("refusing-host");
        std::fs::write(&program, "#!/bin/sh\ncat >/dev/null\nexit 1\n").unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        let db_path = state.path().join("supervisor.db");
        let session_id = id.clone();
        let on_start = move || {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let store = crate::store::SessionStore::open(&db_path, false).await?;
                    let row = store.session(&session_id).await?.expect("replacement row");
                    assert_eq!(row.generation, 1);
                    assert!(row.launch_scoped);
                    case.prepare(&store, &db_path, &session_id).await;
                    Ok(())
                })
            })
        };
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                host_program: Some(program),
                scopes: Arc::new(ScopeManager::fake_failing_kills(Arc::new(|_| {}))),
                faults: FaultHooks {
                    host_start_interrupt: Some(Arc::new(on_start)),
                    ..FaultHooks::default()
                },
                ..SupervisorSeams::default()
            },
        )
        .await
        .unwrap();
        let entry = sup.sessions.lock().await[&id].clone();
        let snapshot = sup.session_snapshot(&id).await.unwrap().unwrap();
        let _lifecycle = sup.lifecycle_locks.claim(&id).await;
        let error = sup
            .relaunch(
                &entry,
                &snapshot,
                RelaunchPlan {
                    stopped_agent: false,
                    highest: None,
                    kept_later: false,
                    extra_instructions: None,
                    setup_persistent_hooks: false,
                    clear_capture: false,
                    argv: vec!["sh".into(), "-c".into(), "exit 0".into()],
                    phase: crate::agent_kind::LaunchPhase::Resume,
                    launch_cwd: state.path().to_string_lossy().into_owned(),
                    restart_with: None,
                    seed: None,
                },
            )
            .await
            .expect_err("the replacement failed before confirmation");
        assert!(
            format!("{error:#}").contains("process tree could not be swept"),
            "{error:#}"
        );
        case.check(&sup, &id, 1).await;
        assert_eq!(
            sup.sessions.lock().await.contains_key(&id),
            !matches!(case, RestartRow::Deleted)
        );
        assert!(
            LaunchArtifacts::for_launch(state.path(), &id, 1)
                .resolve_host(sup.boot_tag())
                .await
                .unwrap()
                .host()
                .is_file()
        );
    }

    /// Why: a deleted session has nothing but this Restart to end the agent
    /// it started. When the new host's end cannot be confirmed the unwind
    /// used to stop there, with the agent it could have read still running.
    /// Ending that agent must not settle the launch either: the host may
    /// still run, so the launch's scope is owed to the next start
    /// (R-9A5TQ).
    ///
    /// Specified: the first stage dies after its host serves the socket, the
    /// host never ends, and the row is deleted meanwhile. The Restart fails
    /// naming the host that may still run. The host's child has ended, and
    /// the launch's record and scope obligation are kept although its scope
    /// checks out empty. The host is a stand-in in this process, which is
    /// why its end is never confirmed.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn a_deleted_sessions_failed_replacement_ends_its_agent_and_keeps_its_scope_cleanup() {
        use super::super::tests::host_terminals::poll_until;
        use super::super::{FaultHooks, RelaunchPlan};
        use crate::hosts::terminal::test_host::start_test_host_at;
        use crate::hosts::{HostRole, HostTag};
        use crate::procs::{ProcessState, read_process};
        use crate::scope::ScopeManager;
        use std::os::unix::fs::PermissionsExt;

        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let sup = supervisor_with_scopes(&state, ScopeManager::disabled()).await;
        store_launching_row(&sup, &id, 0, false, None).await;
        drop(sup);

        let reported = state.path().join("new-socket");
        let program = state.path().join("dying-starter");
        std::fs::write(
            &program,
            format!(
                "#!/bin/sh\n\
                 printf '%s' \"$4\" > '{path}.tmp' && mv '{path}.tmp' '{path}'\n\
                 while [ ! -S \"$4\" ]; do sleep 0.01; done\n\
                 kill -9 $$\n",
                path = reported.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        let db_path = state.path().join("supervisor.db");
        let session_id = id.clone();
        let on_start = move || {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let store = crate::store::SessionStore::open(&db_path, false).await?;
                    RestartRow::Deleted
                        .prepare(&store, &db_path, &session_id)
                        .await;
                    Ok(())
                })
            })
        };
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                host_program: Some(program),
                scopes: Arc::new(ScopeManager::fake_vanishing(0, Arc::new(|_| {}))),
                faults: FaultHooks {
                    host_start_interrupt: Some(Arc::new(on_start)),
                    ..FaultHooks::default()
                },
                ..SupervisorSeams::default()
            },
        )
        .await
        .unwrap();
        let entry = sup.sessions.lock().await[&id].clone();
        let snapshot = sup.session_snapshot(&id).await.unwrap().unwrap();
        let _lifecycle = sup.lifecycle_locks.claim(&id).await;
        let tag = HostTag {
            session_id: id.clone(),
            created_ns: crate::hosts::tag::creation_stamp(),
            role: HostRole::Agent {
                generation: 1,
                agent_instance: None,
            },
        }
        .encode()
        .unwrap();
        let bind = async {
            poll_until("the new host's start", || reported.exists()).await;
            let socket = PathBuf::from(std::fs::read_to_string(&reported).unwrap());
            start_test_host_at(&socket, tag, false)
        };
        let (failed, host) = tokio::join!(
            sup.relaunch(
                &entry,
                &snapshot,
                RelaunchPlan {
                    stopped_agent: false,
                    highest: None,
                    kept_later: false,
                    extra_instructions: None,
                    setup_persistent_hooks: false,
                    clear_capture: false,
                    argv: vec!["sh".into(), "-c".into(), "exit 0".into()],
                    phase: crate::agent_kind::LaunchPhase::Resume,
                    launch_cwd: state.path().to_string_lossy().into_owned(),
                    restart_with: None,
                    seed: None,
                },
            ),
            bind
        );
        let message = format!("{:#}", failed.expect_err("the replacement failed"));
        let child = read_process(host.child_pid()).unwrap();
        assert!(
            child.is_none_or(|(_, _, state)| state != ProcessState::Running),
            "the new host's child still runs: {message}"
        );
        assert!(message.contains("may still be running"), "{message}");
        assert!(!message.contains("could not be swept"), "{message}");
        RestartRow::Deleted.check(&sup, &id, 1).await;
        assert!(
            LaunchArtifacts::for_launch(state.path(), &id, 1)
                .resolve_host(sup.boot_tag())
                .await
                .unwrap()
                .host()
                .is_file()
        );
    }

    /// Why: the sweep after a failed start trusts what the ended host said
    /// about its child. A host that says its child runs, while the process
    /// table shows none, must come back as unread and not as a host with no
    /// child, or the cleanup would count as confirmed (R-TMNM3). And that
    /// answer must not spare the host (R-FPGPW).
    ///
    /// Specified: ending such a host reports its child as unreadable, with
    /// the child's pid, and has asked the host to shut down.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn a_new_hosts_unreadable_child_is_reported_and_the_host_is_still_asked_to_end() {
        use crate::hosts::terminal::test_host::start_test_host_at;
        use crate::hosts::{HostRole, HostTag};

        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let sup = supervisor_with_scopes(&state, crate::scope::ScopeManager::disabled()).await;
        let socket = crate::hosts::free_host_name(state.path())
            .unwrap()
            .socket_in(&crate::hosts::hosts_dir(state.path()));
        let tag = HostTag {
            session_id: id.clone(),
            created_ns: crate::hosts::tag::creation_stamp(),
            role: HostRole::Agent {
                generation: 1,
                agent_instance: None,
            },
        };
        let host = start_test_host_at(&socket, tag.encode().unwrap(), false);
        host.kill_child();
        let end = sup.end_host_tagged_for(&socket, &id).await;
        let unread = end.child.expect_err("the child could not be read");
        assert!(
            unread.contains(&format!("its child {} runs", host.child_pid())),
            "{unread}"
        );
        assert!(host.shutdown_seen(), "the host was asked to end");
    }

    /// Why: a host slow enough to fail its adoption can also go silent in the
    /// middle of the cleanup. It has said by then that its child runs, and a
    /// child that ignores the hangup outlives it, so calling that "no child"
    /// would count the cleanup as confirmed and give the session's previous
    /// run back over a live agent (R-KQHJK, R-TMNM3).
    ///
    /// Specified: ending a host that answers one `Info`, naming a running
    /// child, and then ends the connection reports the child as unread, with
    /// its pid. If that answer says the child has exited, there is no child.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn a_new_host_that_goes_silent_after_naming_a_running_child_leaves_it_unread() {
        use crate::hosts::terminal::test_host::{TestHostSpec, start_test_host};
        use crate::hosts::{HostRole, HostTag};

        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let sup = supervisor_with_scopes(&state, crate::scope::ScopeManager::disabled()).await;
        for exited in [None, Some(0)] {
            let socket = crate::hosts::free_host_name(state.path())
                .unwrap()
                .socket_in(&crate::hosts::hosts_dir(state.path()));
            let tag = HostTag {
                session_id: id.clone(),
                created_ns: crate::hosts::tag::creation_stamp(),
                role: HostRole::Agent {
                    generation: 1,
                    agent_instance: None,
                },
            };
            let host = start_test_host(TestHostSpec {
                socket: Some(socket.clone()),
                tag: tag.encode().unwrap(),
                exited,
                ..TestHostSpec::default()
            });
            host.answer_one_info();
            let end = sup.end_host_tagged_for(&socket, &id).await;
            assert!(!host.shutdown_seen(), "premise: the host went silent first");
            match exited {
                None => {
                    let unread = end.child.expect_err("the child was not read");
                    assert!(
                        unread.contains(&format!("its child {} runs", host.child_pid()))
                            && unread.contains("stopped answering"),
                        "{unread}"
                    );
                }
                Some(_) => assert_eq!(end.child, Ok(None)),
            }
        }
    }

    /// A host starter can create a scope after an early check found it absent. The startup
    /// deadline preserves both pieces of evidence until a later attempt can fence that starter.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn pending_restart_cleanup_checks_its_starter_before_its_scope() {
        use super::super::{FaultHooks, host_launch::LaunchHostRecord};
        use crate::scope::{ScopeManager, ScopeOp};
        use std::sync::atomic::{AtomicBool, Ordering};
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let name = crate::hosts::free_host_name(state.path()).unwrap();
        let socket = name.socket_in(&crate::hosts::hosts_dir(state.path()));
        let mut child = tokio::process::Command::new("/usr/bin/python3")
            .args([
                "-u",
                "-c",
                "import os, socket, sys\nprint('ready')\nassert input() == 'start'\ns = socket.socket(socket.AF_UNIX)\ns.bind(sys.argv[1])\ns.listen()\nprint('bound')\nassert input() == 'stop'\ns.close()\nos.unlink(sys.argv[1])",
            ])
            .arg(&socket)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let mut gate = child.stdin.take().unwrap();
        let mut progress = BufReader::new(child.stdout.take().unwrap()).lines();
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(5), progress.next_line())
                .await
                .unwrap()
                .unwrap()
                .as_deref(),
            Some("ready"),
        );
        let starter = crate::hosts::HostProcess::current(child.id().unwrap()).unwrap();
        let artifacts = LaunchArtifacts::for_launch(state.path(), &id, 1);
        let unit = crate::scope::unit_name(&id, 1).unwrap();
        let scope_ops = Arc::new(std::sync::Mutex::new(Vec::new()));
        let track_scope_ops: crate::scope::ScopeOpSink = Arc::new({
            let scope_ops = Arc::clone(&scope_ops);
            move |op| scope_ops.lock().unwrap().push(op.clone())
        });
        let absent_scope = Arc::new(ScopeManager::fake_vanishing(
            0,
            Arc::clone(&track_scope_ops),
        ));
        let waited_for_starter = Arc::new(AtomicBool::new(false));
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                scopes: Arc::clone(&absent_scope),
                faults: FaultHooks {
                    launch_starter_waiting: Some(Arc::new({
                        let waited_for_starter = Arc::clone(&waited_for_starter);
                        move || waited_for_starter.store(true, Ordering::Relaxed)
                    })),
                    ..FaultHooks::default()
                },
                ..SupervisorSeams::default()
            },
        )
        .await
        .unwrap();
        std::fs::write(
            artifacts.host(),
            LaunchHostRecord {
                socket: name,
                starter,
            }
            .encode(),
        )
        .unwrap();
        sup.store
            .record_pending_scope_cleanup(&id, 1)
            .await
            .unwrap();
        assert!(starter.is_running().unwrap());
        assert!(!socket.exists());
        assert!(absent_scope.available().await);
        assert!(!absent_scope.exists(&unit).await.unwrap());
        scope_ops.lock().unwrap().clear();

        sup.retry_pending_scope_cleanups(tokio::time::Instant::now() + Duration::from_secs(2))
            .await;
        assert!(
            waited_for_starter.load(Ordering::Relaxed),
            "the retry reached the starter fence"
        );
        assert!(starter.is_running().unwrap());
        assert!(
            !scope_ops
                .lock()
                .unwrap()
                .iter()
                .any(|op| matches!(op, ScopeOp::Exists(_)))
        );
        assert!(artifacts.host().is_file());
        assert_eq!(
            sup.store.pending_scope_cleanups().await.unwrap(),
            [(id.clone(), 1)]
        );

        gate.write_all(b"start\n").await.unwrap();
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(5), progress.next_line())
                .await
                .unwrap()
                .unwrap()
                .as_deref(),
            Some("bound"),
        );
        assert!(
            socket.exists(),
            "the held starter could still bring up a host"
        );
        // An orderly host end removes its socket. The scope can still outlive
        // the host, so the next startup sees a live scope at the same identity.
        gate.write_all(b"stop\n").await.unwrap();
        assert!(
            tokio::time::timeout(Duration::from_secs(5), child.wait())
                .await
                .unwrap()
                .unwrap()
                .success()
        );
        assert!(!starter.is_running().unwrap());
        assert!(!socket.exists());
        drop(sup);
        let scopes = ScopeManager::fake_vanishing_after_signal("SIGTERM", track_scope_ops);
        let sup = supervisor_with_scopes(&state, scopes).await;
        sup.retry_pending_scope_cleanups(tokio::time::Instant::now() + Duration::from_secs(5))
            .await;
        {
            let operations = scope_ops.lock().unwrap();
            let signal = ScopeOp::Kill {
                unit: unit.clone(),
                signal: "SIGTERM".into(),
            };
            let sent = operations
                .iter()
                .position(|op| op == &signal)
                .expect("retry signalled the replacement's scope");
            assert!(operations[sent + 1..].contains(&ScopeOp::Exists(unit)));
        }
        assert!(!artifacts.host().exists());
        assert!(sup.store.pending_scope_cleanups().await.unwrap().is_empty());
    }

    /// Restart cleanup must spare the process of a restored session even when only its
    /// create reservation remains. The old scope has disappeared, so cleanup would
    /// otherwise fall back to the session marker shared by both launches.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn pending_restart_cleanup_leaves_the_restored_sessions_process_running() {
        use super::super::tests::serve_until_answering;
        use crate::store::{DedupScope, IntentClaim};
        use std::process::Stdio;
        use tokio::io::{AsyncBufReadExt, BufReader};

        for reservation_only in [false, true] {
            let state = StateDir::new();
            let id = uuid::Uuid::new_v4().to_string();
            let scopes = crate::scope::ScopeManager::fake_vanishing(0, Arc::new(|_| {}));
            let sup = supervisor_with_scopes(&state, scopes).await;
            let claim = reservation_only.then(|| IntentClaim {
                intent_key: "restored-start".into(),
                fingerprint: "restored-start".into(),
                dedup_scope: DedupScope::Permanent,
            });
            store_launching_row(&sup, &id, 2, false, claim).await;
            if reservation_only {
                sup.store.delete_session(&id, None).await.unwrap();
                assert!(sup.store.session(&id).await.unwrap().is_none());
                assert_eq!(
                    sup.store.known_session_ids().await.unwrap(),
                    HashSet::from([id.clone()]),
                    "the reservation alone owns the ID",
                );
            }
            sup.store
                .record_pending_scope_cleanup(&id, 1)
                .await
                .unwrap();
            // Wait until the child is executing before reading its marker from /proc.
            // The open input pipe keeps that same process around for the cleanup check.
            let mut new_agent = tokio::process::Command::new("/bin/sh")
                .args(["-c", "printf 'ready\\n'; read -r unused"])
                .env(crate::launch::SESSION_ID_ENV_VAR, &id)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .kill_on_drop(true)
                .spawn()
                .unwrap();
            let mut progress = BufReader::new(new_agent.stdout.take().unwrap()).lines();
            assert_eq!(
                tokio::time::timeout(Duration::from_secs(5), progress.next_line())
                    .await
                    .expect("the marked child did not report readiness")
                    .unwrap()
                    .as_deref(),
                Some("ready"),
            );
            let pid = new_agent.id().unwrap();
            let environs = std::fs::read(format!("/proc/{pid}/environ")).unwrap();
            let marker = format!("{}={id}", crate::launch::SESSION_ID_ENV_VAR);
            assert!(
                environs
                    .split(|&byte| byte == 0)
                    .any(|item| item == marker.as_bytes())
            );
            assert!(new_agent.try_wait().unwrap().is_none());

            let serving = serve_until_answering(&sup).await;
            assert!(sup.store.pending_scope_cleanups().await.unwrap().is_empty());
            assert_eq!(
                sup.store
                    .session(&id)
                    .await
                    .unwrap()
                    .map(|row| row.generation),
                if reservation_only { None } else { Some(2) },
            );
            assert!(sup.store.known_session_ids().await.unwrap().contains(&id));
            assert!(
                new_agent.try_wait().unwrap().is_none(),
                "the restored session stays alive"
            );
            new_agent.kill().await.unwrap();
            serving.abort();
            assert!(serving.await.unwrap_err().is_cancelled());
        }
    }

    // ---- A failed restart's replacement host that still answers ------------------------

    /// A deleted restart's replacement host that still answers is cleaned up at the next
    /// start: its scope swept, the host shut down, and its record and obligation retired.
    ///
    /// Why: when a Restart loses its row mid-relaunch and neither its new agent's scope
    /// sweep nor the end of its new host succeeds, the host keeps answering at its
    /// recorded socket. Startup host reclaim leaves that record and socket to the pending
    /// cleanup, so if the cleanup treated an answering host as a reason to wait, nothing
    /// would ever end the host, sweep the scope or retire the obligation (the bug this
    /// pins). Spec: with a real host tagged for the session's pending generation answering
    /// at the recorded socket, the scope present, and the record and obligation in place
    /// (premises checked after the supervisor restarts), serving sends the scope SIGTERM
    /// and checks it again, ends the host's process, removes its socket, and leaves no
    /// record and no obligation.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn a_deleted_restarts_answering_replacement_is_ended_and_its_cleanup_retired_at_startup()
    {
        use super::super::tests::serve_until_answering;
        use crate::scope::{ScopeManager, ScopeOp};

        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let generation = 2;
        let unit = crate::scope::unit_name(&id, generation).unwrap();
        let artifacts = LaunchArtifacts::for_launch(state.path(), &id, generation);
        let sup = supervisor_with_scopes(
            &state,
            ScopeManager::fake_reprobing(false, false, Arc::new(|_| {})),
        )
        .await;
        let (socket, host) = plant_answering_replacement(&sup, &state, &id, generation).await;
        drop(sup);

        let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = Arc::clone(&observed);
        let sup = supervisor_with_scopes(
            &state,
            ScopeManager::fake_vanishing_after_signal(
                "SIGTERM",
                Arc::new(move |op| sink.lock().unwrap().push(op.clone())),
            ),
        )
        .await;
        // The restart and its reload left everything the cleanup needs in place.
        assert_replacement_answers(&socket, &id, generation).await;
        assert!(host.is_running().unwrap());
        // The fake answers existence only once its availability probe has run.
        assert!(sup.seams.scopes.available().await);
        assert!(sup.seams.scopes.exists(&unit).await.unwrap());
        assert!(artifacts.host().is_file());
        assert_eq!(
            sup.store.pending_scope_cleanups().await.unwrap(),
            [(id.clone(), generation)]
        );
        observed.lock().unwrap().clear();

        let serving = serve_until_answering(&sup).await;
        {
            let operations = observed.lock().unwrap();
            let signal = ScopeOp::Kill {
                unit: unit.clone(),
                signal: "SIGTERM".into(),
            };
            let sent = operations
                .iter()
                .position(|op| op == &signal)
                .expect("startup signalled the replacement's scope");
            assert!(operations[sent + 1..].contains(&ScopeOp::Exists(unit.clone())));
        }
        assert!(
            !host.is_running().unwrap(),
            "the answering replacement host was ended"
        );
        assert!(!socket.exists(), "the ended host's socket was removed");
        assert!(!artifacts.host().exists(), "the launch record was retired");
        assert!(sup.store.pending_scope_cleanups().await.unwrap().is_empty());
        serving.abort();
        assert!(serving.await.unwrap_err().is_cancelled());
    }

    /// An answering replacement is ended even when its scope sweep fails, and its record
    /// and obligation stay until a later start confirms the sweep.
    ///
    /// Why: no session's terminal holds the host, so only this retry (or the Delete of a
    /// session that reuses the ID) would end it; ending it moves the leftover to the shape
    /// the gone-host retry already handles. Retiring
    /// the record or the obligation on the host's end alone would drop the only evidence
    /// that the scope may still hold the agent. Spec: with the answering host planted and
    /// the scope manager unavailable, the retry ends the host's process and removes its
    /// socket, and keeps the record and the obligation; a later retry with a scope that
    /// retires on SIGTERM signals it and retires both.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn an_answering_replacement_is_ended_even_when_its_scope_sweep_fails() {
        use crate::scope::{ScopeManager, ScopeOp};

        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let generation = 1;
        let unit = crate::scope::unit_name(&id, generation).unwrap();
        let artifacts = LaunchArtifacts::for_launch(state.path(), &id, generation);
        let sup = supervisor_with_scopes(
            &state,
            ScopeManager::fake_reprobing(false, false, Arc::new(|_| {})),
        )
        .await;
        let (socket, host) = plant_answering_replacement(&sup, &state, &id, generation).await;
        assert!(!sup.seams.scopes.available().await);

        sup.retry_pending_scope_cleanups(tokio::time::Instant::now() + Duration::from_secs(30))
            .await;
        assert!(!host.is_running().unwrap(), "the host was ended anyway");
        assert!(!socket.exists());
        assert!(
            artifacts.host().is_file(),
            "an unconfirmed sweep keeps the record"
        );
        assert_eq!(
            sup.store.pending_scope_cleanups().await.unwrap(),
            [(id.clone(), generation)]
        );
        drop(sup);

        let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = Arc::clone(&observed);
        let sup = supervisor_with_scopes(
            &state,
            ScopeManager::fake_vanishing_after_signal(
                "SIGTERM",
                Arc::new(move |op| sink.lock().unwrap().push(op.clone())),
            ),
        )
        .await;
        sup.retry_pending_scope_cleanups(tokio::time::Instant::now() + Duration::from_secs(30))
            .await;
        assert!(observed.lock().unwrap().contains(&ScopeOp::Kill {
            unit,
            signal: "SIGTERM".into(),
        }));
        assert!(!artifacts.host().exists());
        assert!(sup.store.pending_scope_cleanups().await.unwrap().is_empty());
    }

    /// A host at the recorded socket whose tag cannot be read, names another launch
    /// generation of the session, or names another session, is left alone with the record
    /// and the obligation.
    ///
    /// Why: only a host tagged for exactly the pending launch is the replacement the
    /// obligation was left for. Anything else says nothing about whether that launch's
    /// scope can still fill, and ending a host on the strength of its socket name alone
    /// could end someone else's terminal. Each half of the tag match (session and
    /// generation) has a case of its own, so dropping either fails this test. Spec: for a
    /// stand-in host at the recorded socket carrying unreadable tag bytes, one tagged for
    /// the same session's next generation, and one tagged for another session at the
    /// same generation (premises: each tag decodes as the case says, and the retry's
    /// settle connects to the host), the retry sends it no `Shutdown`, touches no scope,
    /// and keeps the record and the obligation.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn pending_restart_cleanup_leaves_a_host_tagged_for_another_launch_alone() {
        use super::super::host_launch::LaunchHostRecord;
        use crate::hosts::terminal::test_host::{TestHostSpec, start_test_host};
        use crate::scope::{ScopeManager, ScopeOp};

        /// The three ways a host at the recorded socket can fail to be this launch's.
        #[derive(Debug, Clone, Copy)]
        enum Mismatch {
            Unreadable,
            OtherGeneration,
            OtherSession,
        }

        let generation = 3;
        for mismatch in [
            Mismatch::Unreadable,
            Mismatch::OtherGeneration,
            Mismatch::OtherSession,
        ] {
            let state = StateDir::new();
            let id = uuid::Uuid::new_v4().to_string();
            let tagged = |session_id: String, generation: i64| {
                crate::hosts::HostTag {
                    session_id,
                    created_ns: 1,
                    role: crate::hosts::HostRole::Agent {
                        generation,
                        agent_instance: None,
                    },
                }
                .encode()
                .unwrap()
            };
            let tag = match mismatch {
                Mismatch::Unreadable => b"not a host tag".to_vec(),
                Mismatch::OtherGeneration => tagged(id.clone(), generation + 1),
                Mismatch::OtherSession => tagged(uuid::Uuid::new_v4().to_string(), generation),
            };
            match (mismatch, crate::hosts::HostTag::decode(&tag)) {
                (Mismatch::Unreadable, Err(_)) => {}
                (Mismatch::OtherGeneration, Ok(decoded)) => {
                    assert_eq!(decoded.session_id, id);
                    assert_eq!(
                        decoded.role,
                        crate::hosts::HostRole::Agent {
                            generation: generation + 1,
                            agent_instance: None
                        }
                    );
                }
                (Mismatch::OtherSession, Ok(decoded)) => {
                    assert_ne!(decoded.session_id, id);
                    assert_eq!(
                        decoded.role,
                        crate::hosts::HostRole::Agent {
                            generation,
                            agent_instance: None
                        }
                    );
                }
                (mismatch, decoded) => panic!("fixture: {mismatch:?} decoded as {decoded:?}"),
            }
            let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
            let sink = Arc::clone(&observed);
            let sup = supervisor_with_scopes(
                &state,
                ScopeManager::fake_vanishing_after_signal(
                    "SIGTERM",
                    Arc::new(move |op| sink.lock().unwrap().push(op.clone())),
                ),
            )
            .await;
            let name = crate::hosts::free_host_name(state.path()).unwrap();
            let stand_in = start_test_host(TestHostSpec {
                socket: Some(name.socket_in(&crate::hosts::hosts_dir(state.path()))),
                tag,
                ..TestHostSpec::default()
            });
            let artifacts = LaunchArtifacts::for_launch(state.path(), &id, generation);
            std::fs::write(
                artifacts.host(),
                LaunchHostRecord {
                    socket: name,
                    starter: ended_starter(),
                }
                .encode(),
            )
            .unwrap();
            sup.store
                .record_pending_scope_cleanup(&id, generation)
                .await
                .unwrap();
            assert_eq!(stand_in.connections(), 0);

            sup.retry_pending_scope_cleanups(tokio::time::Instant::now() + Duration::from_secs(30))
                .await;
            assert!(
                stand_in.connections() >= 1,
                "the retry reached the host at the recorded socket"
            );
            assert!(!stand_in.shutdown_seen(), "the host was not shut down");
            {
                // An availability probe is not a sweep; a check or a signal would be.
                let operations = observed.lock().unwrap();
                assert!(
                    operations.iter().all(|op| matches!(op, ScopeOp::Probe)),
                    "no scope was looked at or signalled: {operations:?}"
                );
            }
            assert!(artifacts.host().is_file());
            assert_eq!(
                sup.store.pending_scope_cleanups().await.unwrap(),
                [(id.clone(), generation)]
            );
            stand_in.close().await;
        }
    }

    /// A restored session's live terminal at the recorded socket is never shut down, even
    /// when its tag names exactly the pending launch.
    ///
    /// Why: the tag check cannot tell this case apart, so the held-socket guard is the
    /// only thing protecting it. A session that reuses the deleted ID can launch at the
    /// pending generation G (overwriting that generation's launch record with its own
    /// host's), then have a Restart to G+1 fail definitively: its row is then at G+1,
    /// past the skip for a row that owns the pending generation, while its terminal is
    /// still the generation-G host tagged exactly for the pending launch. Spec: with a
    /// row at G+1, a terminal on the map that is a real host tagged for the session's
    /// agent at G, and G's launch record naming that host's socket (premises checked),
    /// the retry leaves the host's process running at its socket, touches no scope, and
    /// keeps the record and the obligation.
    ///
    /// A real host rather than a stand-in, because a stand-in serves one client at a time:
    /// the retry's own connection would time out behind the runtime's, and the test would
    /// pass with the guard removed (checked by removing it).
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn pending_restart_cleanup_leaves_a_restored_sessions_held_terminal_alone() {
        use super::super::tests::entry_with;
        use crate::scope::{ScopeManager, ScopeOp};

        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let generation = 2;
        let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = Arc::clone(&observed);
        let sup = supervisor_with_scopes(
            &state,
            ScopeManager::fake_vanishing_after_signal(
                "SIGTERM",
                Arc::new(move |op| sink.lock().unwrap().push(op.clone())),
            ),
        )
        .await;
        let (socket, host) = plant_answering_replacement(&sup, &state, &id, generation).await;
        store_launching_row(&sup, &id, generation + 1, true, None).await;
        let terminal = HostTerminal::adopt(
            &socket,
            crate::hosts::Adoption::Fresh,
            crate::hosts::HostTerminalOptions::default(),
        )
        .await
        .expect("adopt the restored session's terminal");
        let mut entry = entry_with(Some(terminal.clone()), LastOutcome::Running);
        entry.info.id = id.clone();
        sup.sessions
            .lock()
            .await
            .insert(id.clone(), Arc::new(entry));
        let artifacts = LaunchArtifacts::for_launch(state.path(), &id, generation);
        // The restored row is past the pending generation, so only the guard can spare it.
        assert_eq!(
            sup.store
                .session(&id)
                .await
                .unwrap()
                .map(|row| row.generation),
            Some(generation + 1)
        );
        assert!(
            sup.held_terminals()
                .await
                .sockets
                .contains(socket.file_name().unwrap()),
            "the restored session's terminal holds the recorded socket"
        );
        assert!(host.is_running().unwrap());
        assert!(sup.store.known_session_ids().await.unwrap().contains(&id));

        sup.retry_pending_scope_cleanups(tokio::time::Instant::now() + Duration::from_secs(30))
            .await;
        assert!(host.is_running().unwrap(), "the held host was not ended");
        assert!(socket.exists(), "the held host still serves its socket");
        {
            let operations = observed.lock().unwrap();
            assert!(
                operations.iter().all(|op| matches!(op, ScopeOp::Probe)),
                "no scope was looked at or signalled: {operations:?}"
            );
        }
        assert!(artifacts.host().is_file());
        assert_eq!(
            sup.store.pending_scope_cleanups().await.unwrap(),
            [(id.clone(), generation)]
        );
        // The state directory's teardown ends the host itself.
        sup.sessions.lock().await.remove(&id);
        terminal.abort();
    }

    /// Start a real terminal host for `id`'s launch `generation` from this test binary,
    /// and record it as that launch's host with the generation's scope cleanup pending:
    /// what a Restart leaves when its row was deleted mid-relaunch and both the sweep of
    /// its new agent's scope and the end of its new host failed. The host's child is a
    /// `sleep` that the host's end hangs up. Returns the host's socket and its process,
    /// with the premise that the host answers with that tag checked. The held-terminal
    /// test reuses it for a restored session's own host at that generation, which leaves
    /// the same record and obligation behind.
    #[cfg(target_os = "linux")]
    async fn plant_answering_replacement(
        sup: &Supervisor,
        state: &StateDir,
        id: &str,
        generation: i64,
    ) -> (PathBuf, crate::hosts::HostProcess) {
        use super::super::host_launch::LaunchHostRecord;

        let child = crate::hosts::ChildSpec {
            argv: vec!["/bin/sh".into(), "-c".into(), "exec sleep 600".into()],
            cwd: state.path().to_path_buf(),
            env: vec![("PATH".into(), "/usr/bin:/bin".into())],
            size: terminal_host::protocol::Size { cols: 80, rows: 24 },
            journal_cap: crate::hosts::DEFAULT_JOURNAL_CAP,
            initial_snapshot: None,
        };
        let tag = crate::hosts::HostTag {
            session_id: id.to_string(),
            created_ns: crate::hosts::tag::creation_stamp(),
            role: crate::hosts::HostRole::Agent {
                generation,
                agent_instance: None,
            },
        };
        let spawned = crate::hosts::spawn_host(
            &crate::hosts::test_program::unit_test_host_program(),
            state.path(),
            child,
            &tag,
        )
        .await
        .expect("start the replacement's terminal host");
        std::fs::write(
            LaunchArtifacts::for_launch(state.path(), id, generation).host(),
            LaunchHostRecord {
                socket: spawned.name,
                starter: ended_starter(),
            }
            .encode(),
        )
        .expect("write the replacement's launch record");
        sup.store
            .record_pending_scope_cleanup(id, generation)
            .await
            .expect("record the replacement's scope cleanup");
        let host = assert_replacement_answers(&spawned.socket, id, generation).await;
        assert!(host.is_running().unwrap());
        (spawned.socket, host)
    }

    /// Assert that a host answers at `socket` with a tag naming `id`'s agent of launch
    /// `generation`, and return its process. The connection ends here, which leaves the
    /// host as it was.
    #[cfg(target_os = "linux")]
    async fn assert_replacement_answers(
        socket: &Path,
        id: &str,
        generation: i64,
    ) -> crate::hosts::HostProcess {
        let mut connection = crate::hosts::HostConnection::connect(socket)
            .await
            .expect("the replacement host answers");
        let info = connection
            .info()
            .await
            .expect("the replacement reports itself");
        let tag = crate::hosts::HostTag::decode(&info.tag).expect("a readable tag");
        assert_eq!(tag.session_id, id);
        assert_eq!(
            tag.role,
            crate::hosts::HostRole::Agent {
                generation,
                agent_instance: None
            }
        );
        connection.peer().expect("the host's process is known")
    }

    /// A first stage that can fork nothing more: this process's pid with a start time it
    /// never had, which the starter fence reads as a process that has ended.
    #[cfg(target_os = "linux")]
    fn ended_starter() -> crate::hosts::HostProcess {
        crate::hosts::HostProcess {
            pid: std::process::id(),
            start: 0,
        }
    }

    /// Give each start a new manager observation against the same isolated database.
    #[cfg(target_os = "linux")]
    async fn supervisor_with_scopes(
        state: &StateDir,
        scopes: crate::scope::ScopeManager,
    ) -> Arc<Supervisor> {
        Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                scopes: Arc::new(scopes),
                ..SupervisorSeams::default()
            },
        )
        .await
        .expect("open supervisor")
    }

    /// Plant an unconfirmed host row. A claim lets the fixture leave the ID known after removing the row.
    #[cfg(target_os = "linux")]
    async fn store_launching_row(
        sup: &Supervisor,
        id: &str,
        generation: i64,
        scoped: bool,
        claim: Option<crate::store::IntentClaim>,
    ) {
        sup.store
            .insert_session(
                crate::store::StoredSession {
                    agent_instance: None,
                    id: id.to_string(),
                    title: id.to_string(),
                    created_at: 1,
                    last_activity_at: 1,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp".to_string(),
                    canonical_cwd: None,
                    launch: SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: farhelm_proto::AgentKind::Generic,
                        resume_template: None,
                    },
                    terminal_address: String::new(),
                    terminal_kind: crate::store::TerminalKind::Host,
                    outcome: LastOutcome::Launching,
                    captured_conversation: None,
                    generation,
                    launch_scoped: scoped,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    launch_hooked: false,
                    handoff_marker_expected: false,
                    omp_launch_program: None,
                    omp_reporter_asset: None,
                    capture_ownership_version: 0,
                    conversation_source: None,
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                },
                claim,
            )
            .await
            .expect("insert launching row");
    }
}
