+++
kind = "area"
scope = "What survives what (client, helm, supervisor restarts, reboot), Interrupted after reboot, local and remote supervisor lifecycle, mixed versions and protocol refusals, upgrade floor and epochs, data-compatibility policy, legacy sessions and the recorded terminal kind"
+++

# Durability and upgrades

This part is what survives what: which component restarts sessions outlive, what a reboot does to them, how the local
and remote supervisors come back, and what an upgrade promises about mixed versions, stored data, sessions from before
launch kinds and the terminal kind each session records. Restart's own promises are in the sessions-restart part; the
container and sandbox specifics are in the environments parts.

## Summary

**What sessions depend on**

- R-RGH57: Sessions depend on exactly one thing staying up, their host (for environment sessions, the sandbox or
  container); every other component is disposable (exceptions in R-X1JQC).
- R-S5M76: Suspending an environment freezes its processes and Resume continues them; deleting its last session or the
  environment ends it and removes its files.
- R-DJ6DB: A container host reboot stops its containers; their automatic start and interrupted sessions follow the
  environments-containers part.
- R-X1JQC: Clients and the helm can close, crash or restart freely and sessions keep running, local and remote
  (exceptions in detail: sandbox idle timeout, and Linux accounts without lingering).
- R-5519D: A supervisor restart (crash, upgrade, manual) never interrupts its sessions; terminals and agents outlive it,
  and only a host reboot takes sessions down.
- R-4EKRW: Sessions keep running while the supervisor is down and reattach when it returns.
- R-SXRF9: While no supervisor runs, a terminal keeps only a bounded amount of its program's output; past that the
  oldest output is lost (known gap).
- R-T1RQ1: Sessions persist across app restarts, terminal state intact.
- R-5CS5T: Local sessions have full behavioral parity with remote ones; only availability differs.

**How supervisors come back**

- R-QG9WJ: The desktop app starts its local supervisor, which keeps running after the app quits; nothing starts it at
  login or restarts it after a crash until the app is opened.
- R-GP8GQ: A remote Mac set up over SSH has launchd restart its supervisor after a crash; an Update replaces only the
  supervisor, leaving terminal hosts, agents and tab shells running.
- R-N565P: After a remote Mac reboots, the user chooses Update in the host menu to start the supervisor job; automatic
  loading at screen login is unverified (known gap).
- R-WYK2G: After a host reboot the supervisor starts automatically on Linux hosts with system integration; the desktop's
  local supervisor returns when the app or binary next starts.
- R-6BT3F: After an older supervisor database is restored, a session whose agent still runs from a later Restart shows
  that agent and its real status, so Restart asks as usual. If something from a later Restart may still run but cannot
  be read, the session shows as unknown, not as ended. A directly integrated agent found this way shows as unknown until
  it reports its status (accepted second-restart gap in detail). Restored state alone proves neither current checks nor
  live authority. Farhelm never takes over another agent. When it finds a later launch of another agent, the session
  shows as unknown and Restart is refused while its host may remain. Delete and Replace in the app still work (conflicts
  at the restored launch number, discovery and retry limits in detail).

**After a reboot**

- R-RATX7: Whenever the supervisor comes back it classifies interruption: after a boot, sessions last known running show
  as Interrupted, a lost-track state, not a claim.
- R-CZ0W6: Known-exited sessions keep their status, except where R-6BT3F says otherwise after an older supervisor
  database is restored, and when the supervisor gives up for good on reading a directly integrated agent or cannot read
  a later launch's host (in detail); an exit during downtime without a reboot shows exited with the retained exit code,
  or an unknown code, never an invented one.
- R-8D35C: An interrupted session's terminal contents are gone (there is no conversation history store), but the
  conversation itself is recoverable.
- R-2DFP2: An interrupted session shows a centered neutral card explaining that a reboot or update ended the agent, with
  no terminal. It offers Restart when resumable and Replace, otherwise only Replace with the reason (legacy, Cursor and
  old Grok exceptions in detail).
- R-W0R12: Nothing respawns unattended. An agent restarts or is replaced only when the user chooses it. The interrupted
  card's Restart runs on one click except for an active or unknown Codex (Farhelm) goal (R-D5TWK) or disabled Claude
  (Farhelm) access (R-XAMK5).
- R-M2A6W: The system never presumes the original OS process survived a reboot.

**The failure model**

- R-XJFA6: Cleanup and resume rules cover single ordinary failures, not an exactly timed supervisor crash or two rare
  faults coinciding (accepted outcomes in detail).
- R-5CAC5: Corrupting the supervisor's or helm's database, bricking an installation, or similar lasting damage is never
  accepted, however unlikely the trigger.

**Mixed versions and the protocol**

- R-0776A: Mixed versions across the helm and supervisors are a normal steady state, since each host updates on its own
  schedule.
- R-7H7DZ: Incompatible versions refuse to connect with a clear, actionable error; there is no silent degradation.
- R-HECB1: There is no compatibility across helm–supervisor protocol versions; after a protocol change, older
  supervisors refuse to connect and show they need an update.
- R-JS9B1: Builds sharing a protocol version interoperate; builds on different protocol versions exchange nothing beyond
  the refusing greeting.
- R-5V0X2: Code and tests do not decode, exercise or shim another protocol version's messages, and reviews push back on
  additions that do.

**Stored data across versions**

- R-14F9Q: The durability guarantees do not promise support for every historical data schema or a downgrade path between
  arbitrary versions.
- R-3YWFV: Supporting many historical data schemas and hardening every upgrade or downgrade path are not current design
  goals; revisit as the project matures.
- R-FZ8NX: Compatibility of persisted data is decided per feature, separately from protocol compatibility.
- R-DEZFA: A change to a record stored in a database that older builds can't read, or would misread, bumps that
  database's schema version, even when it also bumps the protocol (disposable caches excepted, detail).
- R-7J8AC: Deciding compatibility per feature is no blanket permission for destructive migrations or ordinary runtime
  data loss.
- R-W79B6: During feature design, agents must alert the maintainer to potential loss of data or state before proceeding;
  a mere schema-version bump is not worth raising.
- R-K25S1: Supervisor database upgrades are one-way: older supervisors refuse the newer schema, and going back needs a
  pre-upgrade copy of the state directory, losing later changes.
- R-TJR3D: Downgrading across the profile removal and launch-kinds change is not supported; older releases cannot read
  the new launch records (accepted).
- R-CC2S1: Configuration export includes ordinary SSH host outbound tunnels only on separate opt-in (validation and
  replacement in detail). Installation identity, app-local files and per-install preferences such as the pinned
  microphone stay on this machine. Only same-version imports of the self-contained bundle are guaranteed. Other versions
  warn bluntly of possible undefined behavior and allow forward migration on a temporary copy. Newer schemas are refused
  untouched. Confirmed import replaces the portable configuration, keeping this machine's own host identity, sessions,
  permission grants and any saved automatic remote-host update choice the file leaves unset (detail). An imported SSH
  host matching this machine's identity loses that identity, its grants, credential choices and tunnels, and its
  container templates are disabled (R-43XN2). Import is refused until this machine's own host has connected to this
  Farhelm once, which takes Take over first when another Farhelm manages it, and, once Farhelm since it started has
  found this host, on the same protocol version, with a changed identity (R-NEN0F) or one that another entry holds
  (R-JWFRY), until it connects again or its new identity is adopted, failed Retries included (detail).

**The upgrade floor**

- R-Q1FGJ: Every release has an upgrade floor (currently v0.39.0); installations at or above it update through their
  normal path onto their existing state, and the new helm can update their supervisors.
- R-JPMV3: The upgrade floor governs update mechanics; data compatibility is decided with the maintainer per feature.
- R-H8QAW: The floor does not constrain stored-data formats: data is kept on uninstall, but a reinstall does not promise
  every feature reads older data.
- R-52R0D: Raise the upgrade floor only when an update needs upgrade logic an earlier release shipped, in the change
  that first relies on it; the new floor is the first release of the previous epoch.
- R-FT86W: The change that needs a floor raise changes the floor in its own PR and names it in the PR and changelog
  fragment.
- R-DCB7K: Before a release proceeds, the maintainer is shown the new floor, its promotion date, age and stable releases
  since, and accepts it or picks an earlier base; there is no automatic threshold.
- R-JJ8B8: The target release's installer refuses a below-floor installation (app-initiated and Terminal) with an
  uninstall-then-reinstall remedy; the app keeps a reinstall warning.
- R-G8EEG: The helm refuses Update on an observed below-floor supervisor version, on either protocol path and again when
  a retained plan executes, with the manual recovery of R-KFY6N.
- R-HZP4G: An unobserved supervisor version, development builds and unparseable versions never count as below the floor;
  prereleases use SemVer precedence, so a floor's own prereleases are below it.

**Sessions from before launch kinds**

- R-H7DBX: Sessions created before launch kinds existed keep working after the upgrade.
- R-XAK2B: A pre-existing session not made from structured choices (from a profile or a typed command) stays a legacy
  session that keeps its stored command, agent type and resume command.
- R-XMAS1: For a legacy session only, Farhelm's arguments are appended after the stored command's arguments.
- R-TXQH8: A legacy session is restartable only if its stored resume command can resume a captured conversation; one
  relying on a fresh restart cannot be restarted.
- R-EY4Z6: Plain Replace, `farhelm agent replace` without launch flags or a template, `farhelm agent clone`,
  `farhelm spawn --inherit-agent` and Restart with refuse a legacy session, with a remedy: Clone alone for
  `agent clone`, a new launch for `spawn --inherit-agent`, launch flags or a template for `agent replace`, Replace with
  for the others.
- R-92RSQ: For a legacy session, Clone and Replace with open the launcher on the command launch kind with only the
  stored command filled in.
- R-C6P0Z: An interrupted legacy session that cannot be restarted offers Replace with in place of Replace; so does every
  other interrupted legacy session (R-2DFP2).
- R-YCPM5: A legacy session has no YOLO assertion and carries the unclassified permission mark.

**The terminal kind**

- R-GYJQN: Each session records whether its agent's terminal runs in Farhelm's own single-terminal process or its
  directly integrated agent runs in Farhelm's own agent host (a tmux-era accepted gap in detail).
- R-4AQ0Y: Upgrading a database from before schema 34 refuses, naming the session or pending create, when a stored tmux
  session name differs from the one the session's identity gives, rather than guess.

## Rules

### R-RGH57: The host is the one thing that must stay up

For environment sessions that host is their sandbox or container. Every other component is disposable, with the
exceptions of R-X1JQC. Acceptance scenario: after a Mac reboot, a remote session is untouched.

enforced_by: review

### R-S5M76: Suspending and deleting an environment

For an environment session's host (sandbox or container), suspension freezes its processes and Resume continues them,
whereas deleting its last session, or deleting the environment itself, ends it and removes its files. The environments
parts have the details.

enforced_by: review

### R-DJ6DB: A container host reboot

Whether the stopped containers start automatically, and how their interrupted sessions behave, follows the
environments-containers part (R-3B3G0, R-XNR62).

enforced_by: review

### R-X1JQC: Clients and the helm are disposable

Clients and the helm can close, crash or restart freely (closing the app, network loss, Mac sleep, a helm upgrade) and
sessions keep running, local and remote. Idle billed sandboxes can freeze until resumed (R-AM9XZ). Farhelm times idle
while connected, starting afresh on restart. After disconnection Tensorlake's fallback is 30 minutes for session
sandboxes and 24 hours on Usage Credits for standalone hosts.

On a Linux host whose account does not linger, the system may end the account's processes, sessions and containers
included, when its last login ends, and Farhelm's own SSH connection can be that login. Host setup turns lingering on
where it is allowed and says so where it is not (R-QS055); the container check warns about it (R-8A4M7).

enforced_by: review

### R-5519D: A supervisor restart never interrupts sessions

The supervisor itself restarting (crash, upgrade, manual restart) must not interrupt its sessions. Terminals and agent
processes outlive the supervisor process; only a host reboot takes sessions down. Acceptance scenario: restart the Linux
supervisor while its session runs; the terminal is uninterrupted and no state is lost.

Why: it makes updates, the desktop app's automatic ones included, routine instead of scary.

enforced_by: test:crates/farhelm/tests/e2e/host_processes.rs::a_host_agent_survives_an_orderly_supervisor_restart,
test:crates/farhelm/tests/e2e/host_processes.rs::a_host_agent_survives_a_killed_supervisor,
test:crates/farhelm/tests/e2e/host_restarts.rs::an_orderly_restart_keeps_a_host_agent_running_with_its_screen,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::persisted_sessions_survive_a_supervisor_restart

### R-4EKRW: Sessions reattach when the supervisor returns

Beyond R-5519D: sessions keep running while the supervisor is down and reattach when it returns.

enforced_by:
test:crates/farhelm/tests/e2e/host_restarts.rs::a_crash_recovers_a_host_terminal_from_its_snapshot_and_tail,
test:crates/farhelm/tests/e2e/tab_lifecycle_edges.rs::a_supervisor_restart_leaves_a_tabs_shell_and_scrollback_untouched

### R-SXRF9: Output kept while no supervisor runs

The bound and the gap it leaves are R-GMR3K in the terminal-core part.

enforced_by: review

### R-T1RQ1: Sessions persist across app restarts

Acceptance scenario: quit and relaunch the app; local and remote sessions are still running, terminal state intact,
exactly as left.

enforced_by: review

### R-5CS5T: Local and remote parity

enforced_by: review

### R-QG9WJ: The desktop app's local supervisor

The desktop app's local supervisor is started by the app (or started manually, as the hosts parts describe) and keeps
running after the app quits. Nothing starts it at login or restarts it after a crash before the app is opened again.

enforced_by: review

### R-GP8GQ: A remote Mac's supervisor

A remote Mac set up over SSH has its supervisor restarted by launchd after a crash. An Update replaces only that
supervisor: its terminal hosts, agents and terminal-tab shells keep running.

enforced_by: test:crates/farhelm-helm/src/provisioning/macos.rs::plist_preserves_children_and_escapes_arguments, review

### R-N565P: A remote Mac after a reboot

enforced_by: review

### R-WYK2G: Supervisors after a host reboot

When a host reboots, its supervisor starts automatically on Linux hosts with the system-integration layer. The desktop
app's local supervisor returns when the app or binary is next started. A remote Mac's reboot behavior is R-N565P and is
stated in its setup plan.

enforced_by: review

### R-6BT3F: An agent restarted after the restored backup

Until live identity and evidence are established, show no green shield and offer no permission change. Trust
current-format continuity only for the same running process and conversation with an uninterrupted journal. Keep
evidence of possible unrestricted access on a gap.

The session's agent may have been replaced since the backup. Farhelm checks which agent it found (R-6F34G). A switch
between a terminal and a directly integrated agent always means another agent. Farhelm considers later launches newest
first, passing over one only once its host and starter are gone. If that search finds another agent, Farhelm leaves the
restored record alone. The session shows as unknown and Restart refuses even if that agent has exited, because its host
can outlive it. Delete and Replace in the app can still end that host with the usual consent (R-9BG71). If the host goes
away, the session can stay unknown and Restart can keep refusing until the supervisor starts again.

The same holds at the recorded launch number if the only terminal host claiming the session's terminal launch belongs to
another agent, or if the session has no saved address and a record of the other kind still points to a host or starter
that may remain (R-6EKEX). All this takes a launch Farhelm can find. Restoring the launch files too can hide a newer
directly integrated agent, or a newer terminal agent in a session recorded as directly integrated.

Farhelm drops the backup's status as soon as it finds a later launch of the session's own directly integrated agent and
keeps trying to reach it without a supervisor restart (R-N0Z5E).

Accepted gap: if the supervisor restarts again before that chat reports its first status, the session returns to
ordinary provisional waiting for status until the host reports or is confirmed gone (R-A2A3P, R-N0Z5E).

When Farhelm takes over a later launch of the same agent, the session keeps the backup's launch settings, so the
settings and permission mark shown may not be those of the running agent (R-B7Q33). It keeps the backup's conversation
until the running agent reports a newer one, so a Restart before that may resume the older conversation. An OMP agent's
reports are refused until its next Restart, with a notification, because the backup lacks the launch facts they are
checked against (R-KZNCQ, R-KX083), and a launch found this way gets no silent-hook warning (R-AX2Y8). A direct agent's
model and effort come from the running agent; if it has none saved, the backup's launch settings apply (R-ZRWZT). The
newer values were lost with the newer database (R-K25S1).

If no later launch remains at startup, Farhelm checks the backup's record as at any start. Subject to the host checks
above, a session recorded as ended stays so (R-CZ0W6), and one recorded as running shows as exited or, after a reboot,
as interrupted (R-RATX7). Sessions the backup does not list stay unlisted (R-QGMNC).

While the launch folder cannot be read, agents that Farhelm reaches and that still run keep working. Other sessions are
unknown until it can be read again.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::another_terminal_agent_blocks_recovery_until_its_host_is_gone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_chat_of_another_agent_blocks_restart_but_not_confirmed_delete,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_later_chat_keeps_a_terminal_session_unknown,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_terminal_blocks_chat_restart_but_not_confirmed_delete,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::launch_directory_recovery_moves_only_the_unknown_terminal,
test:crates/farhelm/tests/e2e/host_relaunches.rs::an_agent_restarted_after_the_restored_backup_is_found,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_direct_host_needs_only_one_probe_before_its_first_status,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reload_finds_a_direct_agent_restarted_after_the_backup,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unreadable_later_terminal_launch_is_unknown_whatever_the_backup_says,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unreadable_later_direct_launch_is_unknown_whatever_the_backup_says,
test:crates/farhelm-supervisor/src/service/core.rs::omp_reports_from_a_launch_found_after_a_restore_are_refused_and_notify

### R-RATX7: Interrupted is a lost-track state

Interruption is classified whenever the supervisor comes back. After a boot, sessions last known running show as
**Interrupted**: explicitly a lost-track state, not a claim about what happened in between. The agent may have exited on
its own moments before the reboot; the supervisor cannot know, and interrupted says exactly that. Acceptance scenario:
after a Mac reboot the local session shows interrupted, and opening it offers a resume that restores the conversation.

enforced_by:
test:crates/farhelm/tests/e2e/boot_id_durable_outcome.rs::a_reboot_interrupts_live_sessions_and_preserves_ended_ones,
test:crates/farhelm-supervisor/src/store.rs::record_boot_interrupts_live_sessions_and_spares_ended_ones,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::an_interrupted_session_resumes_its_conversation_in_a_fresh_terminal

### R-CZ0W6: Known exits keep their status

Sessions already known exited (including user-stopped ones) keep their status, with these exceptions. After an older
supervisor database is restored, R-6BT3F says what a session shows. When the supervisor refuses a directly integrated
agent's host for good, the session shows no status even if it was known to have exited (R-N0Z5E, R-A2A3P), because its
agent may still be running. The same holds for any agent when the supervisor cannot read a later launch's host, or, for
a session whose agent it does not find running, while it cannot list its launch records in full (R-6EKEX). An exit
during supervisor downtime with no reboot involved shows as exited, with the true exit code when the surviving terminal
still holds it, and an unknown code otherwise. Reporting a code the terminal genuinely retains is not guessing;
inventing one where nothing retains it would be.

enforced_by:
test:crates/farhelm/tests/e2e/boot_id_durable_outcome.rs::a_reboot_interrupts_live_sessions_and_preserves_ended_ones,
test:crates/farhelm/tests/e2e/host_restarts.rs::an_exit_while_no_supervisor_was_attached_is_recorded_with_its_code,
test:crates/farhelm-supervisor/src/service/status.rs::a_host_refused_for_good_lists_as_an_authoritative_unknown, review

### R-8D35C: Terminal contents are gone, the conversation is not

The conversation is recovered by Restart where the session can resume (the sessions-restart part); the terminal-core
part says there is no conversation history store.

enforced_by:
test:crates/farhelm/tests/e2e/restart_with_resume.rs::an_interrupted_session_resumes_its_conversation_in_a_fresh_terminal

### R-2DFP2: The interrupted card

Opening an interrupted session shows a centered neutral card in the empty terminal area explaining that a host reboot or
a Farhelm update ended the agent and that it needs an intentional restart. The terminal stays absent until the user
restarts the session or confirms replacement (Restart exceptions in R-W0R12). The card offers Restart when the session
can resume its conversation (R-3XDE5), and Replace, which starts a fresh session under the same settings and keeps its
inline destructive confirmation. A session that cannot resume offers only Replace and says why. For any legacy session
(R-EY4Z6, R-C6P0Z) or a session that selected or declared Cursor (R-HPYP7) or old Grok (R-FYFY9), the card offers
Replace with in place of Replace. A legacy or old Grok session can still offer Restart if resumable (R-TXQH8, R-RQBTB).

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::cursor_recovery_requires_replace_with,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::old_grok_recovery_explains_both_restart_refusals,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::an_interrupted_session_opens_on_its_card_with_no_terminal,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::a_resumable_legacy_session_offers_restart_but_only_edited_replacement,
review

### R-W0R12: Nothing respawns unattended

Nothing respawns unattended. An agent, especially one launched with permissive flags, restarts or is replaced only when
the user chooses it. An interrupted agent has no work to stop (R-ZHVGQ). One click on Restart is enough (R-A8JR4) unless
a goal could start work on its own or Claude (Farhelm) needs to be enabled again (R-XAMK5). Then warn and ask, starting
on Cancel even with Skip session confirmations on (R-4PAGG). Replace keeps its destructive confirmation.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::claude_restart_from_the_card_preserves_the_stop_guard,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::an_interrupted_goal_waits_for_consent_and_never_gets_stop_permission,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::only_a_verified_inactive_goal_resumes_immediately, review

### R-M2A6W: No presumed survivors after a reboot

After a reboot, the system must not presume that the session's original OS process survived.

enforced_by:
test:crates/farhelm/tests/e2e/boot_id_durable_outcome.rs::a_reboot_interrupts_live_sessions_and_preserves_ended_ones,
review

### R-XJFA6: Single ordinary failures

These cleanup and resume rules cover single ordinary failures. They do not extend to a supervisor crash that lands at
one exact moment of an operation, or to two independent rare faults coinciding (a crash and a failed systemd probe, a
transient database read failure and a host that reports no identity, a lost report and a reused process number, and the
like). Under those conditions it is accepted that:

- a process on any host, the helm machine's own included, is left untracked, is later killed without the usual warning,
  or keeps running beside a relaunch or a new launch (Replace, New or Clone) in the same folder;
- the main terminal can remain unattachable until the next supervisor start if its terminal host's socket was still
  missing during startup discovery;
- a session's recorded conversation is wrong until the agent next reports one, so Restart may resume a different
  conversation of that agent;
- the helm reconnects a host to its previous destination until the next reload.

These are exceptions, for those conditions only, to: Restart reaping leftover descendants before it relaunches; terminal
attachment after supervisor recovery; failing visibly when cleanup is unconfirmed; Restart resuming the conversation the
agent last reported; and a corrected destination taking effect. In the maintainer's words, they are accepted when they
are of the "the process on the remote host got killed" kind. Conversation tracking also has accepted limits that need no
crash or coinciding faults (R-BPTZ2, R-J0AV3, R-GC9N8). R-5CAC5 bounds this allowance.

enforced_by: review

### R-5CAC5: Lasting damage is never accepted

This bounds the accepted-failure model of R-XJFA6.

enforced_by: review

### R-0776A: Mixed versions are normal

Each host is updated on its own schedule: remote hosts when the user updates them, the Mac app when it restarts into an
installed update.

enforced_by: review

### R-7H7DZ: Incompatible versions refuse to connect

When helm and supervisor versions are incompatible, they refuse to connect and show a clear, actionable error.

enforced_by: test:crates/farhelm-proto/src/io.rs::handshake_refuses_protocol_mismatch,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_peer_one_protocol_version_behind_is_refused_before_it_can_attach,
review

### R-HECB1: No compatibility across protocol versions

When a release changes the helm–supervisor protocol version, the user upgrades the supervisors that helm manages; until
then those hosts refuse to connect and show that they need an update. Updating remote hosts is part of an ordinary
upgrade, not a downside of a design choice or a reason to avoid a protocol bump (R-Y8JWQ).

enforced_by:
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_peer_one_protocol_version_behind_is_refused_before_it_can_attach,
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::the_badge_needs_an_available_update_and_an_older_build_or_protocol

### R-JS9B1: Only the greeting crosses protocol versions

Builds that share a protocol version interoperate (the mixed-version steady state of R-0776A).

enforced_by:
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_peer_one_protocol_version_behind_is_refused_before_it_can_attach

### R-5V0X2: No cross-version message handling

Because builds on different protocol versions never talk past the greeting (R-JS9B1), code and tests do not decode,
exercise or shim another protocol version's messages, and reviews should push back on additions that do.

enforced_by: review

### R-14F9Q: No promise of every schema or downgrade path

The runtime guarantees of this part do not establish support for every historical data schema, nor a downgrade path
between arbitrary versions.

enforced_by: review

### R-3YWFV: Broad compatibility is not a current goal

Revisit broader compatibility as the project matures, and record future breaking transitions when there is an
expectation of users beyond the maintainer.

enforced_by: review

### R-FZ8NX: Persisted data is decided per feature

Whether a build can use data an earlier build persisted is a separate question from protocol compatibility (R-HECB1),
decided per feature. The upgrade floor governs which installed versions the update mechanics support (R-JPMV3).

enforced_by: review

### R-DEZFA: Stored records version with their database

Some database columns hold JSON, often in the protocol's own types. The schema version is the only version those records
have. Bump the schema of every database that stores the type when a change could make an older build fail on a record or
misread it: a new tagged variant, a new field on a strictly decoded type, a new required field, or a new meaning for an
existing value. This applies even if no table changes, and a protocol bump for the same change does not replace it
(R-GHG95). A new optional field that an older build can ignore harmlessly needs no bump.

No bump is needed for a disposable cache: older builds skip an entry they can't read, and losing it costs the user
nothing because it is fetched again. The cached session list is one (R-W8FW7).

Why: an older build refuses a protocol it doesn't know, but that doesn't stop it from opening a database whose schema
number it does know. It would then fail on the record, and one unreadable notice fails the whole notice list. Refusing
the database at startup is clearer.

enforced_by: review

### R-7J8AC: Per-feature compatibility is not permission to lose data

The relaxed compatibility stance is not blanket permission for destructive migrations or ordinary runtime data loss.

enforced_by: review

### R-W79B6: Surface potential data loss to the maintainer

During feature design, agents must alert the maintainer to potential loss of data or state before proceeding with a
change that could cause it. The mere fact that a schema version was bumped, so that older releases refuse the newer data
and nothing is lost, is not worth raising.

enforced_by: review

### R-K25S1: Supervisor database upgrades are one-way

A supervisor from before an upgrade does not start on the upgraded database: it refuses it as having a newer schema
version than it understands, and that machine stays unreachable until a build at least as new runs there again. Going
back otherwise needs a copy of the state directory taken before the upgrade, restored together with the older version,
losing whatever changed after the copy. This holds for every supervisor database upgrade, including those that changed
how a session's terminal is recorded. An older helm's refusal to Update a host already on a newer schema is R-DKVDX.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::open_refuses_an_unrecognized_schema_version, review

### R-TJR3D: No downgrade across launch kinds

Confirmed by the maintainer on 2026-10-03: downgrading across the change that removed profiles and introduced launch
kinds is not supported. An older release cannot read the new launch records, and removed profiles are not restored.

enforced_by: review

### R-CC2S1: Moving a configuration between machines

A configuration export is one file holding this helm's configuration: hosts, launch templates, custom agents, checkout
settings, recipes, shared preferences, alert settings, recent GitHub repositories and, when the user opts in, saved
credentials (without them the ntfy topic stays behind too, so alerts arrive turned off, and recipes and SSH hosts keep
their API endpoint base URLs but name no token). It leaves out what identifies this installation (its registry
namespace, its own host's identity), this installation's sessions, its launch, folder and environment history, notices
and announcements, its per-install preferences and everything the desktop app keeps on its own machine (its window
state, its device credential, its local settings files). The voice shortcut and preamble travel with the shared
preferences. The pinned microphone stays on this machine, and import keeps the receiving machine's own choice.

Ordinary SSH host outbound tunnels travel only if the user opts in separately in **Settings → Export & import**, which
explains what those hosts can reach once connected (R-GTD84). A confirmed import takes the file's validated mappings
with non-colliding SSH hosts (an imported SSH host whose identity matches this machine's loses its outbound tunnels
along with its identity, grants, saved credential choices and container templates' place, R-YQD2C, R-43XN2). Importing a
file that installs no SSH host outbound tunnels, including an older file without the setting or one whose only tunnels
belonged to a colliding host, clears any ordinary SSH host outbound tunnels on this helm.

Only an import into the same Farhelm version that exported the file is guaranteed to work. A file from another version
is refused unless the user accepts a blunt warning that importing it may result in undefined behavior; an accepted older
file is migrated forward with the ordinary schema migrations, on a temporary copy, never in place. A file whose database
schema is newer than this Farhelm's is refused without being changed or migrated, whatever the user accepts.

A confirmed import replaces the active helm configuration completely rather than merging: this machine's own host keeps
its identity, its sessions and its permission grants (a grant judged the installation that made it, R-SFYZQ), an
automatic remote-host update choice the file leaves unset keeps this machine's saved one (R-4VKET), and every other
ordinary SSH host is replaced by the file's (an imported SSH host whose identity matches this machine's arrives without
its identity, permission grants, saved credential choices or outbound tunnels, and container templates pointing at it
are disabled; every other imported host's templates follow it, including those of a host that never had a recorded
identity, R-YQD2C, R-43XN2). While this machine holds an environment host or a recipe with built images or unfinished
work, the import is refused and names what must go first. It is also refused, and says so, until this machine's own host
has connected to this Farhelm once. The same goes once Farhelm, since it started, has found on the same protocol version
that this host's supervisor reports a different identity than the recorded one (R-NEN0F), or one that another entry
holds (R-JWFRY). Neither a failed Retry nor removing the other entry lifts that refusal, only this host connecting again
or the user adopting its new identity. On another protocol version the reported identity is unconfirmed and refuses
nothing (R-NEN0F). An ordinary outage with no such conflict found since Farhelm started still allows an import, also
after a restart while this host stays unreachable. This machine's entry in Hosts says what it needs; when another
Farhelm still manages this machine, that is Take over (R-T95MM). Until then this Farhelm can't tell whether an SSH host
in the file is this same machine, and that host would keep its permission grants, saved credential choices, outbound
tunnels and enabled container templates. An imported SSH host's supervisor still belongs to the machine that exported
the file, so its row offers Take over (R-QPEP8) before its sessions can be used here.

enforced_by: test:crates/farhelm-helm/src/store/config_bundle.rs::an_older_bundle_is_migrated_on_a_temporary_copy,
test:crates/farhelm-helm/src/store/config_bundle.rs::import_keeps_per_install_preferences_and_resets_tunnel_consent,
test:crates/farhelm-helm/src/store/config_bundle.rs::newer_and_zero_schemas_are_refused_before_confirmation,
test:crates/farhelm-helm/src/store/config_bundle.rs::import_keeps_this_machine_and_replaces_its_remote_hosts,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_imported_host_claiming_this_machine_arrives_without_its_trust,
test:crates/farhelm-helm/src/store/config_bundle.rs::import_parks_only_the_colliding_hosts_container_templates,
test:crates/farhelm-helm/src/config_routes_tests.rs::a_version_mismatch_imports_only_when_the_request_accepts_it,
test:crates/farhelm-helm/src/config_routes_tests.rs::an_import_replaces_the_hosts_the_running_helm_connects_to,
test:crates/farhelm-helm/src/store/config_bundle.rs::ssh_host_tunnels_travel_only_on_their_own_opt_in,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_import_waits_until_this_machine_has_an_identity,
test:crates/farhelm-helm/src/config_routes_tests.rs::an_import_is_refused_while_this_machine_reports_another_identity,
test:crates/farhelm-helm/src/config_routes_tests.rs::an_import_is_refused_while_this_machine_is_a_duplicate_of_an_ssh_host,
test:crates/farhelm-helm/src/config_routes_tests.rs::a_failed_retry_keeps_an_import_blocked_after_a_local_mismatch,
test:crates/farhelm-helm/src/config_routes_tests.rs::a_skewed_retry_keeps_an_import_blocked_after_a_local_mismatch,
test:crates/farhelm-helm/src/config_routes_tests.rs::adopting_the_local_identity_allows_an_import_before_reconnection,
test:crates/farhelm-helm/src/config_routes_tests.rs::reviving_the_local_actor_keeps_an_import_blocked_after_a_mismatch,
test:crates/farhelm-helm/src/manager.rs::a_retry_after_failed_setup_sends_the_newly_recorded_identity,
test:crates/farhelm-helm/src/config_routes_tests.rs::a_skewed_local_identity_does_not_block_import,
test:crates/farhelm-helm/src/config_routes_tests.rs::an_import_goes_through_while_this_machine_is_only_unreachable,
review

### R-Q1FGJ: Every release has an upgrade floor

Every release has an **upgrade floor**, the oldest release it supports updating from, currently v0.39.0 (initially
v0.23.0). Installations at or above that floor must update through their normal path and come up on their existing
state, and the new helm must be able to update their supervisors.

enforced_by: review

### R-JPMV3: The floor governs update mechanics

The floor controls update mechanics, not data-schema compatibility. Data compatibility (which old data a release still
reads) is decided with the maintainer per feature (R-FZ8NX, R-W79B6).

enforced_by: review

### R-H8QAW: The floor and stored data

Beyond R-JPMV3: uninstall keeps local data, and the remote remedy lets the user keep the host's data directory too; a
reinstall does not promise that every feature can read that older data. Whether a feature's own data survives remains
decided per feature.

enforced_by:
test:crates/farhelm-helm/src/provisioning.rs::upgrade_floor_advice_preserves_shared_directories_and_unknown_data, review

### R-52R0D: When to raise the floor

The periods between floor raises are **upgrade epochs**. An agent raises the floor in the change that first relies on an
earlier release's upgrade logic, and only then: the new floor is the first release of the previous epoch, so an
installation can cross one epoch through its normal update path. The release procedure surfaces the raise for the
maintainer's decision (R-DCB7K).

enforced_by: review

### R-FT86W: A floor raise is its own PR

The change that needs the floor raise changes the floor in its own PR and names the raise in the PR and in its changelog
fragment.

enforced_by: review

### R-DCB7K: The maintainer accepts each floor raise

Before a release proceeds, its release procedure shows the maintainer the new floor, when it was promoted, its age and
how many stable releases have shipped since; the maintainer accepts it or chooses an earlier base. There is no automatic
waiting threshold.

enforced_by: review

### R-JJ8B8: The installer refuses below-floor installations

Beyond R-DPG2Z (the installer's refusal and its steps): the refusal applies to both app-initiated and Terminal updates.
The app recognizes that refusal and keeps a reinstall warning; older apps show an ordinary install failure instead.

enforced_by:
test:crates/farhelm-supervisor/src/installation/install/tests.rs::an_update_below_the_floor_preserves_the_existing_installation,
test:crates/farhelm-desktop/src/updater.rs::installer_statuses_keep_floor_refusal_distinct_from_retry_and_failure,
test:crates/farhelm-desktop/src/updater.rs::a_floor_refusal_keeps_uninstall_advice_until_a_newer_installation_arrives

### R-G8EEG: Update refuses a below-floor host

The helm checks the probed supervisor version against the upgrade floor at planning and again when a retained plan
executes, on both connected and protocol-skewed paths, beside the downgrade and newer-schema refusals. A refused host
gets the manual recovery of R-KFY6N.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::update_refuses_a_host_below_its_upgrade_floor, review

### R-HZP4G: What counts as below the floor

An unobserved supervisor version, including when the supervisor is stopped, gives the helm no evidence that the host is
below the floor. Setup of an SSH host and Update ask a stopped host's installed program for its version, but only to
avoid a downgrade (R-V0PFN). That version isn't checked against the floor. Development builds and unparseable versions
are exempt from the version comparison. Release candidates and dev releases use ordinary SemVer precedence, so a floor
release's own prereleases are below it.

enforced_by:
test:crates/farhelm-proto/src/version.rs::the_upgrade_floor_uses_release_precedence_and_exempts_unknown_builds, review

### R-H7DBX: Sessions from before launch kinds keep working

They keep working after the upgrade that introduced launch kinds, as structured agent launches or as legacy sessions
(R-XAK2B). A session created from structured choices becomes an agent launch: its stored commands were composed by
Farhelm and never contain a bare `--`, so the upgrade places `{farhelm_args}` exactly where the previous release
appended Farhelm's arguments, and from then on it behaves like any other agent launch.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::schema_26_converts_structured_rows_and_keeps_the_rest_legacy

### R-XAK2B: Legacy sessions

Every pre-existing session not created from structured choices (one created from a profile or a typed command) stays a
legacy session rather than being converted.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::schema_26_converts_structured_rows_and_keeps_the_rest_legacy

### R-XMAS1: A legacy session's argument placement

For a legacy session, Farhelm's arguments are appended after its stored command's arguments, where releases before
launch kinds put them. This placement applies only to legacy sessions.

enforced_by: review

### R-TXQH8: Restarting a legacy session

Restart follows the general rule (R-3XDE5): it is offered only when the stored resume command can resume a captured
conversation. So a legacy session that relied on a fresh restart, or on a resume command without `{conversation}`,
cannot be restarted.

enforced_by: review

### R-EY4Z6: What a legacy session refuses

Why: Replace with deletes the original session, so naming it to an agent that asked for a copy would steer the user
toward a destructive action (R-33S1Z).

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::plain_replace_of_a_legacy_session_is_refused_with_its_remedy,
test:crates/farhelm-helm/src/agent_requests.rs::clone_of_a_legacy_source_is_refused_with_a_remedy,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_requires_launch_flags_for_an_uncopyable_source,
test:crates/farhelm-supervisor/src/service/core.rs::restart_with_keeps_kind_and_type_and_needs_a_resume_command, review

### R-92RSQ: Clone and Replace with of a legacy session

The launcher opens with the stored command filled in and nothing else, for the user to finish.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::clone_seeds_command_and_legacy_launches_on_the_command_tab

### R-C6P0Z: An interrupted legacy session's card

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::a_legacy_sessions_card_offers_replace_with_in_place_of_replace

### R-YCPM5: A legacy session's permission mark

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::a_command_or_legacy_description_names_the_assertion_and_the_command,
review

### R-GYJQN: The terminal kind is recorded

The kind is a small Farhelm process of the session's own that keeps that one terminal alive (a terminal host), or the
agent host that keeps a directly integrated agent's pipes and output. Reattaching to an agent host after a supervisor
restart rests on it. Sessions that earlier releases recorded as running in tmux were rewritten to terminal hosts with no
recorded terminal by the database upgrade to schema 42.

Accepted gap: where an earlier release failed to end its private tmux server, or that server outlived a host recovered
from below the upgrade floor (R-KFY6N), an agent can still run there while its session shows Interrupted, and nothing
ends that server except the user or a reboot. The supervisor does not track that agent: a Clone starts a second agent
beside it, and a Restart or Replace reaches it only through the session's process markers and scopes (R-KSHJ6, R-V41AF),
so one beyond those keeps running beside the new agent (the interrupted card's Restart: R-A8JR4).

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::a_host_terminal_kind_round_trips_and_survives_an_aborted_relaunch,
test:crates/farhelm-supervisor/src/store.rs::the_agent_host_kind_migration_rebuilds_sessions_and_keeps_every_row

### R-4AQ0Y: A hand-edited tmux name refuses the upgrade

The step to schema 34, which stays in the upgrade path for databases from before it, stopped storing tmux session names.
An upgrade through it that finds a stored tmux session name other than the one the session's own identity gives (only a
hand edit makes one) refuses, naming the session (or the pending create request), rather than change it by a guess.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::schema_34_refuses_a_stored_tmux_name_it_would_not_derive
