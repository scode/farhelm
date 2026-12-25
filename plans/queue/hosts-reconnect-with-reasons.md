# Lost connections come back, and refusals keep their reason

After a dropped connection, Farhelm reconnects sooner, says why it was refused, and takes your typing only once it knows
how the program wants it. It also stops updating by itself a host that another Farhelm manages.

## Goal

- A host on a version Farhelm can't talk to is never updated by itself when this Farhelm has never connected to it, a
  different installation answers there, or this Farhelm knows that another one manages it. That knowledge survives a
  restart. (PR 9)
- The "Session unavailable — reconnecting" card shows the reason when the last attempt was refused with one, whether the
  host or Farhelm itself gave it. The retries go on. (PR 6)
- An agent in the Farhelm interface whose connection was healthy for a while is reconnected quickly after the next drop,
  however many drops came before. (PR 1)
- An error from such an agent still quotes its last error line when that line is very long, cut and marked as cut. (PR
  1)
- A file dropped on a terminal tab during that session's Restart is uploaded, not refused with "no such session". (PR 2)
- An older supervisor that finds a database from a newer one says so, and does not ask for an upgrade. (PR 3)
- Text after lost terminal output shows, even when the loss cut a control sequence in half. (PR 4)
- After a supervisor restart, a terminal takes keys and pastes only once Farhelm has caught up with its output, or after
  three seconds. (PR 5)
- Coming back to a session kept in the background on a connected host reconnects it at once. (PR 7)
- An agent's request waits for at most about two minutes on a dead connection to an ordinary SSH host before it learns
  that the connection is gone. A host too old to know the limit still shows that it needs an update. (PR 8)

## Outcomes

- `older-protocol-host-hides-other-owner.md`, `fix code`, PR 9. Never update automatically a host that this Farhelm has
  never connected to. Remember on the host entry that another Farhelm manages it. Also report the owner across protocol
  versions.
- `reconnect-card-hides-host-refusal-reason.md`, `fix code`, PR 6. Carry the last refusal's text in the reconnect status
  and show it as an extra line on the card, keeping the retries. No protocol change.
- `direct-reconnect-backoff-never-resets.md`, `fix code`, PR 1. Reset the delay to its first value once a connection was
  adopted, or only after it stayed up some seconds, so that a host failing right after adoption still backs off.
- `shell-tab-upload-during-restart-says-no-session.md`, `fix code`, PR 2. While the session is being restarted, wait for
  the restart or answer that it is restarting. Add a test.
- `input-encoded-before-replay-ends.md`, `fix spec+code` (R-M37BD), PR 5. A new viewer waits, up to a limit, until the
  terminal has caught up before it is shown as live. The attach rule states it.
- `output-after-gap-swallowed-by-cut-sequence.md`, `fix code`, PR 4. At a gap, drop an unfinished control sequence
  without acting on it. Test with a title sequence cut by the gap. Sending CAN is not enough. A change to the vendored
  parser also changes its patch file.
- `older-supervisor-says-database-needs-upgrade.md`, `fix code`, PR 3. Give newer data the message for newer data.
- `parked-session-waits-out-reconnect.md`, `fix code`, PR 7. Nudge a kept view when it is shown again on a reachable
  host. The entry names a fuller shape that also watches each hidden session's host.
- `long-stderr-line-dropped-from-error.md`, `fix code`, PR 1. Use the beginning of a dropped error line, which the line
  splitter already returns, as the line, with a mark that it was cut.
- `agent-command-hangs-on-dead-link.md`, `fix spec+code` (R-D7275, R-6E396), PR 8. Give ordinary SSH connections the
  heartbeat and silence deadline that hosts with tunnels have, within R-6E396's version limits. Do not simply retire
  older links. The rule states the behavior.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### By the maintainer, all on 2026-12-24

- Very rare cases whose result matters: "Fix the 13 where Farhelm would act wrongly or leave you stuck, leave the rest".
  (PR 9)
- One slow, failed or oversized thing must not block what is around it: "Fix all". (PRs 7 and 8)
- Keys and pastes in the terminal: "Fix all but the four that need a rare mode or a half-erased wide character", with "A
  paste in the first moment after a reconnect waits until Farhelm knows how the program wants it." (PR 5)
- The other findings are recorded as fixes in the ledger with their criteria.
- 2026-12-24, `update-host-of-another-farhelm`: should your own Update still work on a host that another Farhelm
  manages, when the two versions can't talk to each other? "Keep Update as it is". (PR 9)
- 2026-12-24, `hosts-known-before-this-release`: when this release first starts, may Farhelm go on updating by itself
  the remote hosts it was already using? "Yes, keep updating them". (PR 9)
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-D7275,
  R-6E396, R-GFD8X, R-4QT1V, R-4KHFN, R-RXATZ, R-V1376, R-39HEM, R-V0PFN, R-QPEP8, R-NEN0F, R-FS03P, R-0AYHN.

### By the planner

- **PR 1 measures how long the connection lasted.** A connection that lasted at least the longest delay (10 seconds)
  resets the delay. One rule covers the adoption and the failure right after it, and `serve` need not report whether it
  adopted.
- **PR 2 lets the upload wait for the restart.** The transfer already waits for the session's lifecycle claim and checks
  the session again under it. Only the early check is wrong.
- **PR 4 replaces the parser; it does not patch the vendored one.** The emulator can put a new parser in place and carry
  over the one character it needs. An open synchronized update is drawn first, because its held bytes can end in the cut
  sequence.
- **PR 5 waits up to three seconds, before the screen is read.** The viewer gives up after five seconds without a
  message, and the wait for its size takes up to one more. Waiting first also shows the current screen at once, not a
  replay passing by.
- **PR 6 shows only the last attempt's reason.** An older reason could be untrue by then.
- **PR 7 takes the smaller shape.** It is what the entry asks for. A session that stays hidden learns what became of its
  message at its stream's next attempt, at most 30 seconds later, as today, and R-58N4A now says so. Reconnecting never
  resends a prompt (R-A70GF). The fuller shape needs a second watcher over hidden sessions.
- **PR 8 passes the limit on every ordinary SSH supervisor connection** and removes the code that reconnected when
  tunnels were added to a connection without it.
- **PR 8 asks once more without the limit when a host refuses the option.** The outcome wants the limit "within
  R-6E396's version limits", and its Decision says that a faster way "falls back to the slower way when it fails". Only
  Farhelm older than 0.36.0 refuses the option, and its protocol (68 or lower) is refused anyway. So the second dial
  only learns the version, or that no supervisor runs there, and no connection without the limit is ever used.
- **PR 9 keeps one fact per host entry: nothing known, this Farhelm connected, or another Farhelm manages it.** The
  recorded installation identity can't stand in for "has connected": importing settings brings identities along, and it
  stays when an entry gets another address.
- **PR 9 lets the owner across versions be missing.** Supervisors already released don't report it. The rule about never
  having connected covers them.
- **PR 9 leaves the user's Update available**, Update all included, on a host that another Farhelm manages and that this
  version can't talk to, as today. Take over needs matching versions, so refusing Update would leave someone whose other
  computer is gone without a way back. The outcome is about automatic updates only. The hover names the other Farhelm.
  The maintainer chose this.
- **PR 9 does not change Add.** An agent's add only lists a host, and the automatic update that made it harmful no
  longer follows.
- **PR 9 leaves Setup and Update on a silent host as they are**, although the entry now remembers another owner. Take
  over needs the host to answer, so refusing could leave the user stuck. The maintainer's answer about Update covers
  this.
- **PR 9 compares identities before an automatic update.** A skewed hello already carries the host's identity, and only
  the helm drops it. Without the comparison, a different machine at a known address would still be updated.
- **PR 9 marks existing hosts by signs of an earlier connection.** Imports carry no credential delivery record, so an
  imported host that was never reached stays unmarked. Databases from before schema 108 kept no such record for SSH
  hosts but also predate imports, so there an identity is enough. The maintainer accepted what the database can't tell.

## Implementation outline

Supervisor paths are relative to `crates/farhelm-supervisor/src/`, helm paths to `crates/farhelm-helm/src/`, app paths
to `crates/gui/farhelm-gui/src/`. No PR changes the protocol version. New tests are added to the `enforced_by` of the
rule they pin.

### PR 1: agents in the Farhelm interface: delay and long error lines

- `run` in `direct_agent/runtime.rs` doubles `backoff` after every ended connection and never resets it. Take the time
  around `serve`. If it lasted at least `RECONNECT_MAX`, set `backoff` to `RECONNECT_FIRST` before the wait.
- The stderr arm of `on_output` ignores what `Lines::feed` reports as dropped. Feed the data one newline-terminated
  piece at a time, as `on_stdout` does, so that a piece gives a line or a dropped beginning and the order holds. Hand a
  dropped beginning to `on_stderr_line` with " … [cut]" behind it, first shortened so that the line fits the error's 500
  bytes. Otherwise `clamp_text` in `excerpt` would cut it again and name a length that isn't the line's.
- Not built: a longer stderr limit.

Tests in `direct_agent/runtime/tests.rs`: with paused time, several quick failures, then a connection that lasts, then a
drop: the next attempt comes after the first delay. A host failing right after adoption still backs off. A 5 KiB line
followed by a short one appear in that order in the error, the first marked as cut. A line split over two records counts
once.

Rules: R-8SQ2T, R-XSS0B, R-20EX4, R-ZE9PQ, R-0GZCQ.

### PR 2: uploads during a Restart

`handle_begin_upload` (`service/handlers.rs`) looks only in `sessions`, and a Restart takes the session out of that map.
When it is missing, look in `Supervisor::restarting_rows` while still holding `sessions` (that is the lock order), check
`require_active_launch` on the held row, and go on. `stage_upload` then waits for the restart's claim, and
`stage_claimed` finds the new entry. If the Restart ended with the session gone, the existing refusal is true.

Tests: hold a Restart open with `restart_window_gate`, begin an upload, release, and the upload commits. The same with a
Delete's lifecycle: a session that is in neither map is still refused at once.

Rules: R-0GZCQ, R-S6GA7.

### PR 3: the message for a newer database

In `apply_schema` (`store.rs`), refuse for the missing right to migrate only when `version < SCHEMA_VERSION`. A higher
version matches no migration step and reaches the existing message at the end ("this build only understands version …").
Confirm that while editing.

Test beside `opening_without_the_right_to_migrate_refuses_an_old_database`: a version above the build's, opened without
that right, gives the newer-data message and leaves the file unchanged.

Rules: R-BPV4V, R-K25S1, R-0GZCQ.

### PR 4: a sequence cut by lost output

- Add one method to `Emulator` (`crates/farhelm-terminal-emulator/src/emulator.rs`) for a gap: draw an open synchronized
  update with `flush_sync`, then replace `parser` with a new `Processor` that gets the old one's `preceding_char`.
- Call it in `on_gap` (`hosts/terminal.rs`) with the existing flush mode, after the branch that crosses `seen_end` and
  before the resize. The effects go to the same `answers`.
- Correct the comment there that says only a size change flushes an open update.
- Not built: a change under `vendor/`.

Tests. In `hosts/terminal/tests.rs`, beside `a_gap_keeps_the_emulator_and_asks_for_a_redraw`: `ESC ] 2 ; ab`, a gap,
`def`: the screen shows `def` and the title is unchanged; the same when the gap ends inside the title, whose end then
shows as text. In the emulator crate: the same for a cut CSI, a cut DCS and half a UTF-8 character; an update left open
whose held bytes end in a cut title is drawn and swallows nothing; colors and modes stay; repeating the previous
character still works.

Rules: R-RVW58, R-32BEC, R-XDFJ3, R-KWAS6, R-K1786, R-NV78E, R-0M7ZV, R-JMPVP.

### PR 5: a viewer waits for the catch-up

In `GridStream::catch_up` (`service/grid_stream.rs`), wait before `await_attach_size` for up to three seconds until
`caught_up`, ending early when the status channel closes or the terminal is unavailable. Let both waits share one
private helper: a timeout around `status.changed()` with a condition on the status. The constant sits beside
`ATTACH_SIZE_WAIT` and its comment names the viewer's five seconds (`replay_idle` in
`crates/farhelm-helm-client/src/channel.rs`). It promises only the two waits: taking the first snapshot can add to them
(R-0FVFV), and a viewer that gives up retries. A terminal that is caught up, as nearly always, waits for nothing.
`send_input` stays as it is (R-GMX29).

Tests in `service/grid_stream/tests.rs`, with `adopt_test_host_recovering`: no message goes out while the replay is
held; once it ends, the first screen is the current one, and a paste after `ReplayComplete` is bracketed as the replayed
mode says. With paused time, a replay that never ends gives the screen after three seconds. A runtime that ends
meanwhile ends the attachment.

Rules: R-M37BD, R-6F2BJ, R-21907, R-Z2KD2, R-GMX29, R-XDFJ3, R-0FVFV, R-R9RPJ, R-N7GHQ, R-YP71A, R-MHG07.

### PR 6: the reason on the reconnect card

- `serve` in `crates/farhelm-helm-client/src/terminal.rs` logs the reason of a detach that keeps recovering, then drops
  it. Carry it in `Ended::Dropped` when the attempt never attached, and from there in `StreamState::Reconnecting` beside
  the status. `ReconnectStatus` stays `Copy`. Every ended attempt replaces it, also with nothing.
- `reconnect_card` (`terminal/chrome.rs`) gets one more optional line. Both callers keep the reason with their status:
  `terminal/attached.rs` and `direct_agent/view.rs`. The text can come from a host, so it is drawn with the existing
  escaped host text (`HostText`), also in the line's accessible name. Nothing on the card says that the host gave the
  reason: `refused_attach_notice` in the helm's `terminal.rs` sends the helm's own refusals the same way. The card
  already scrolls.
- The fake stream (`crates/farhelm-helm-client/src/fake/terminal.rs`) follows, and so does its parity test. Correct the
  comment on `refused_as_missing_tab` in the helm's `terminal.rs` that says the reason reaches only the log.
- Add `R-48MNQ` to `implements_rules` in the manifest of `crates/farhelm-helm-client/CONTRACT.md`: this crate now
  decides what the card can say.
- The line's wording gets the user-facing text review.

Tests: the stream reports the reason of a refused attempt, drops it when the next attempt can't reach the helm, and
keeps its ladder. The card shows it for a terminal and for the Farhelm interface, with control characters escaped in the
text and the accessible name, and shows no line without one. A refusal by the helm itself, because the host isn't
connected, shows the helm's words.

Rules: R-48MNQ, R-GRV1B, R-07RYQ, R-R6TZG, R-NVPBC, R-FCWQN, R-2VD3M, R-ZE9PQ, R-X2Z4P, R-W4PPP.

### PR 7: a kept view shown again

`SessionPane::sync` (`session_pane.rs`) already reconnects a mounted set at once when its session stops being
unreachable (`stale`). A set taken back because another session was open misses that, because `Mounted::new` starts with
`stale: false`. Start it as `parked.is_some()`: nobody watched its host meanwhile. `sync` hands over a parked set only
while the unavailable card does not show, so the existing nudge fires in the same pass. It does nothing on a stream that
is attached or already dialing, or that waits for the user. Say this second meaning in the comments on the field and on
the nudge. The other place that takes a parked set back, behind the open session's own card, is covered already.

Two comments in `session_pane/unavailable_tests.rs` quote R-58N4A's old summary; let them cite the rule instead.

Not built: watching the hosts of hidden sessions.

Test beside `a_parked_surface_waits_behind_the_unavailable_card_and_returns_when_the_host_answers`
(`terminal/set/tests.rs`): park a session with a waiting message, let its stream reach a long wait, let the row go stale
and fresh again while another session is open, and only then return (otherwise the existing nudge passes the test): the
stream is asked to reconnect at once. Returning with a live stream asks for nothing.

Rules: R-58N4A, R-A70GF, R-CZFGC, R-WHJ9X, R-S4T8H, R-FCWQN, R-QT6HH, R-MSPRF, R-2VD3M.

### PR 8: heartbeat and limit on ordinary SSH connections

- `HostAccess::stdio_argv` (`access.rs`) serves supervisor dials. Let it always add `--stdin-idle-limit-secs` for a
  remote route, and drop its tunnels parameter. The provisioning probes build their command in `provisioning/backend.rs`
  from `RemoteRoute::stdin_idle_limit_secs`, which stays `None` for ordinary SSH. `connect` in `transport.rs` no longer
  reads the tunnels.
- When such a dial's remote command ends before the hello with status 2 (how the argument parser of an older Farhelm
  refuses an unknown option), dial once more in the same attempt, without the option and the heartbeat, inside the same
  time limit. `attempt` in `manager.rs` already sees the natural exit status (R-V5KSH). The second dial's result is the
  attempt's result, whether a version refusal or a failure of its own, so that a stopped supervisor is still named. Only
  a matching hello is closed and reports the first dial's failure. No other failure, and no environment, is dialed
  twice. Record at that place why status 2 is read this way (R-R73TB).
- `connected_resources` in `manager.rs` then can't meet an ordinary SSH host without the limit, so tunnels are never
  claimed on such a connection (R-RXATZ). Remove `watchdog_retry`, the comparison and the redial. The save's own
  reconnect stays.
- `SupervisorClient::start_for_host_with_heartbeat` already sends the heartbeat every 30 seconds. The local supervisor
  connection has neither.
- Correct the comments that say which connections have the limit, and cite R-D7275 there instead of listing them:
  `stdio_proxy` in `crates/farhelm/src/main.rs` (it still names a Tensorlake capability check),
  `TransportConnection::watchdog_enabled` in `transport.rs`, `start_for_host_with_heartbeat` in `client.rs`, and
  `stdio_argv`, `STDIN_IDLE_LIMIT_SECS` and `stdin_idle_limit_secs` in `access.rs`. The help text of
  `--stdin-idle-limit-secs` stays.
- In `crates/farhelm-proto/CONTRACT.md`, the introduction and one allowance still say "environment-host heartbeat" and
  "environment heartbeat"; say "supervisor connection heartbeat".
- Not built: retiring older connections, or a time limit on the supervisor's side.

Tests: ordinary SSH dials carry the option with and without tunnels; probes still don't
(`saved_ssh_host_tunnels_never_enable_the_probe_watchdog`). A host that ends the first dial with status 2 is dialed once
more without the option and shows the version difference; status 2 and then 75 shows that no supervisor is running; with
any other first status there is no second dial; a second dial whose hello matches is closed, gives the first failure and
claims no tunnels. Change `environment_stdio_is_unconditional_and_inner_exec_is_quoted`,
`ssh_tunnel_saves_during_dial_and_before_publication_replace_obsolete_connections` and
`ssh_host_tunnels_follow_identity_and_the_live_connection` to it. Remove
`a_repeated_watchdog_mismatch_fails_tunnels_without_a_dial_loop`, whose case is gone. In `service/agent_relay.rs`: when
the dead older link ends, a request waiting on it is answered.

Version facts: the option is in every release since 0.36.0. Releases before it speak protocol 68 or lower, and this one
speaks 117, so a host that refuses the option is always refused for its version too.

Rules: R-D7275, R-6E396, R-GFD8X, R-EPJJZ, R-4QT1V, R-4KHFN, R-RXATZ, R-V1376, R-V5KSH, R-18MN3, R-HECB1, R-7H7DZ,
R-A3JGM, R-66SF7, R-87DJZ, R-657YV, R-56C4C, R-R73TB, R-39S58, R-5910C, R-96PYD, R-8K281, R-PHYNF, R-4VYWH, R-KFY6N,
R-DP4DG.

### PR 9: hosts that another Farhelm manages

- **The fact.** One nullable text column on `hosts` in `helm.db`, in the next free schema step: null for nothing known,
  `this-farhelm`, or the other Farhelm's four-character tag. The step sets `this-farhelm` where the row shows an earlier
  connection, so that hosts in use keep their automatic updates: an identity, and on an ordinary SSH host also a stored
  credential delivery record (`tensorlake_credential_delivery`; every connected SSH host gets one, and an export resets
  it). In a database that was below schema 108 when the upgrade began, an identity is enough: such a version recorded no
  delivery for ordinary SSH hosts, and it could not import settings either. The step therefore needs the version the
  database had before the first step ran. The writer is guarded by the dialed settings, like `set_sign_in_needed`. The
  manager writes it when a host connects and when it learns of another owner. Every write that changes the dialed
  settings clears it (`update_ssh_destination`, `set_ssh_tailscale`, the discovery write that moves a row to other
  remote paths, and `admit_tensorlake_install` and `admit_podman_install`; a write that leaves the remote paths as they
  were keeps it), and so do adopting an identity and importing settings; the import writes null itself, since an older
  bundle passes through the schema step on its temporary copy. A change bumps the hosts feed. Exports leave it out.
- **Skipping.** `HostSnapshot` and the actor status carry the fact. `connection_needs_update` in
  `provisioning/automatic.rs` gets it and accepts a version difference only with `this-farhelm`, without a reported
  other owner, and when the identity the host reports is absent or equals the recorded one. The owner and the identity
  come with the published state, so a scan can't run ahead of the database write. Both the scan and the admission check
  use that function.
- **Comment.** Where `provisioning/service.rs` registers a skewed host with `identity: None`, any reason that says no
  identity could be exchanged becomes R-DMXPN's.
- **Telling.** `HostState::VersionSkew` and its view get an optional tag of the other Farhelm. `skew_remediation` names
  it, and so does `hover` in the app's `hosts/update.rs`, which the inline button and the attention list share. The
  wording gets the user-facing text review.
- **Unchanged:** `known_owner_refusal`, `require_update_trusted`, Update all, Always update and Add. The checks when a
  host is added don't read the reported owner or identity.
- **Reporting across versions.** `VersionSkew` (`crates/farhelm-proto/src/io.rs`) carries the peer's helm identity, the
  owner refusal and the reported host identity, which the hello already carries. The helm values are kept only if they
  pass the hello's checks. The supervisor's skew arm (`service/connection.rs`) fills `helm_owner_refusal` with the
  read-only half of `admit_helm`, moved into a function both use. It claims nothing. If the owner can't be determined,
  for whatever reason, log it, leave the field out and send the hello as today (R-3SF5E). The field exists and older
  helms ignore it there, so the protocol version stays.
- **Not built:** Take over across protocol versions, a list of owners, a new screen.

Tests: a skewed host is skipped without the fact, after an import, after a change of address, remote paths or Tailscale
mode, with another owner, and when it reports another identity than recorded, and updated with `this-farhelm`. A
sandbox's setup rerun with other paths clears the fact, and one with the same paths keeps it. Another owner learned
before a restart is still known after it and cleared by a connection. A host on a higher protocol version with another
owner is a problem row without the edge, and one on a lower version a required Update row without it. The user's Update
works on such a skewed host, also after it stops answering, and its hover and its sentence name the other Farhelm. The
schema step marks a row with an identity and a delivery record, and not an imported row with an identity alone; in a
database from before schema 108 an identity alone is enough; importing an older bundle leaves the column null. In the
supervisor: a helm on another version is told the owner, the owner itself is told nothing, no ownership is recorded, an
owner that can't be read still gives the version refusal, and so does an owner value that decodes but has a bad tag.

Accepted by the maintainer: nothing in the database tells a host that another Farhelm took over before this release from
one that is still this Farhelm's. v0.47.0 speaks protocol 107 and main 117, so most remote hosts will be on another
protocol when this release first starts, and such a host can still be updated by itself once. The other way round, an
SSH host that did not connect while v0.47.0 was in use has no sign and waits for one Update by hand.

Rules: R-67TBP, R-JPHQX, R-15A3P, R-CCWQD, R-PKRT6, R-39HEM, R-1JVBZ, R-V0PFN, R-QPEP8, R-B6TC1, R-XJVWX, R-NEN0F,
R-3SF5E, R-TJ142, R-PKF9T, R-T9NMW, R-MXNY1, R-FS03P, R-TNCXY, R-SRMYE, R-JBJRM, R-231E4, R-T95MM, R-D625E, R-QEC6R,
R-DMXPN, R-0AYHN, R-36WYV, R-WXT75, R-ZXJSR, R-R4XDT, R-5PK8W, R-GC02T, R-GHG95, R-62WE3, R-P57RP, R-SJNQK, R-7H7DZ,
R-YDKKK, R-XQSR9, R-YQD2C, R-NQMYN, R-S5F87, R-HK5RP, R-3FF5Q, R-7D4YH, R-Y54PP.

## PR stack

| # | Bookmark                      | Findings                                                                       | Size | Rule files                                                                                                                                                                                                                                                                                                                        |
| - | ----------------------------- | ------------------------------------------------------------------------------ | ---- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `direct-delay-and-error-line` | `direct-reconnect-backoff-never-resets`, `long-stderr-line-dropped-from-error` | 80   | none                                                                                                                                                                                                                                                                                                                              |
| 2 | `upload-during-restart`       | `shell-tab-upload-during-restart-says-no-session`                              | 30   | none                                                                                                                                                                                                                                                                                                                              |
| 3 | `newer-database-message`      | `older-supervisor-says-database-needs-upgrade`                                 | 15   | none                                                                                                                                                                                                                                                                                                                              |
| 4 | `gap-drops-cut-sequence`      | `output-after-gap-swallowed-by-cut-sequence`                                   | 80   | `crates/farhelm-supervisor/src/hosts/terminal/INTERNALS.md`, `crates/farhelm-terminal-emulator/CONTRACT.md`                                                                                                                                                                                                                       |
| 5 | `attach-waits-for-catch-up`   | `input-encoded-before-replay-ends`                                             | 70   | `crates/farhelm-supervisor/src/grid/CONTRACT.md`                                                                                                                                                                                                                                                                                  |
| 6 | `reconnect-card-reason`       | `reconnect-card-hides-host-refusal-reason`                                     | 120  | `CONTRACT/session-view.md`, `crates/farhelm-helm-client/CONTRACT.md`                                                                                                                                                                                                                                                              |
| 7 | `kept-view-reconnects`        | `parked-session-waits-out-reconnect`                                           | 35   | `CONTRACT/session-view.md`                                                                                                                                                                                                                                                                                                        |
| 8 | `ssh-heartbeat`               | `agent-command-hangs-on-dead-link`                                             | 150  | `CONTRACT/environments-sandbox-sessions.md`, `CONTRACT/agent-cli-core.md`, `CONTRACT/security.md`, `crates/farhelm/CONTRACT.md`, `crates/farhelm-proto/CONTRACT.md`, `crates/farhelm-helm/src/client/CONTRACT.md`, `crates/farhelm-helm/src/manager/CONTRACT.md`, `crates/farhelm-helm/src/environment/INTERNALS.md`              |
| 9 | `other-owner-remembered`      | `older-protocol-host-hides-other-owner`                                        | 240  | `CONTRACT/hosts-connection.md`, `CONTRACT/hosts-provisioning.md`, `CONTRACT/hosts-ui.md`, `crates/farhelm-proto/CONTRACT.md`, `crates/farhelm-supervisor/src/service/CONTRACT.md`, `crates/farhelm-helm/src/manager/CONTRACT.md`, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, `crates/farhelm-helm/src/store/CONTRACT.md` |

Sizes are lines with tests, without the bookkeeping. PR 9 is above triage's estimate of 140 because an import and an
address change need a fact of their own. PR 8 is above its estimate of 90 because of the second dial for old hosts.

## Dependencies

- `host-updates-land-safely.md`: its PRs 7 and 8 change which hosts automatic updates skip, the owner check for a silent
  host, and the texts of R-39HEM and R-QPEP8. PR 9 changes the same checks and the same sentences.

Shared text only, no need to wait:

- `sandbox-setup-recovers.md` adds "A host that another Farhelm owns has no available Update (R-QPEP8)." to R-67TBP. PR
  9 adds the same sentence with "except on an older protocol version". Once both have landed, only PR 9's sentence
  stays, whichever lands last.
- `tab-closes-ask-and-report.md` changes four words in R-48MNQ's exceptions.
- `direct-history-survives-restart.md` touches `direct_agent/runtime.rs` and `session_pane.rs`; `files-arrive-whole.md`
  touches uploads.
- `replaced-key-keeps-sandboxes.md` and `removed-credentials-stay-removed.md` add `helm.db` schema steps. Take the next
  free number.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/hosts-reconnect-with-reasons`: after claiming the plan, find its directory with
`cargo xtask records path plan/hosts-reconnect-with-reasons`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/hosts-reconnect-with-reasons/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-hosts-reconnect-with-reasons-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-S6GA7, R-0GZCQ: an accepted upload finishes on the supervisor's task; every refusal is true and says what to do.
- R-BPV4V, R-K25S1: a newer database is refused, never migrated or read.
- R-8SQ2T, R-XSS0B, R-20EX4: the error keeps its bounds and its order.
- R-RVW58, R-32BEC, R-XDFJ3: a gap keeps the terminal's state, and what the gap swallowed stays lost.
- R-NV78E, R-0M7ZV: effects of an update drawn at a gap follow the bytes; no query is answered twice.
- R-JMPVP: a snapshot is taken only between sequences; the new parser is such a point.
- R-6F2BJ, R-Z2KD2, R-GMX29, R-21907: what a viewer is sent, and input encoded without waiting.
- R-NVPBC, R-FCWQN, R-MSPRF, R-2VD3M, R-QT6HH, R-X2Z4P: which detaches retry, and the ladder. Neither changes.
- R-CZFGC, R-WHJ9X, R-S4T8H: kept views return and retry; nothing mounts on an unreachable host.
- R-W4PPP: the card stays reachable by keyboard when it grows.
- R-5910C, R-PHYNF, R-4VYWH, R-96PYD, R-8K281: requests go to the newest link and fail when there is none.
- R-EPJJZ, R-39S58: the writer owns the heartbeat; a clean end still drains.
- R-KFY6N, R-HZP4G, R-G8EEG, R-0776A, R-Q1FGJ: the upgrade floor and its manual remedy.
- R-JPHQX, R-15A3P, R-CCWQD, R-2CZJV, R-9Z36J, R-GE1TY, R-TH874: which row, words and Update a host on another version
  gets.
- R-PKRT6: automatic updates go on including sandboxes that this Farhelm connected to.
- R-HJNNB, R-FNM4N, R-H3RQE, R-D77PC, R-TJX56: retry cadence, one time limit per attempt, and the attempt's true error.
- R-R87KW, R-D550Q, R-5CAC5, R-7J8AC, R-W79B6: the schema step is atomic and loses nothing.
- R-K2MDD, R-RVCQW, R-JH5V2, R-NX4XQ, R-WQRM7, R-0FVFV: gaps, attaches and adoption otherwise stay.
- R-0FP2B, R-J9RA4, R-Q8FVZ, R-FCR49, R-D4WDY: how a supervisor records and changes its owner.
- R-JBJRM, R-231E4, R-T95MM, R-SJNQK: one owner, claimed only by a host connection, changed only by Take over. Reporting
  claims nothing.
- R-QEC6R, R-0AYHN, R-KT45S, R-BN9KY: ownership is no security boundary; an owner a host reports only holds back
  automatic updates of that host.
- R-D625E, R-DMXPN, R-X43PM: an agent never takes a host over; what Add does with a skewed host stays.
- R-WXT75, R-ZXJSR, R-R4XDT, R-5PK8W, R-TJ142, R-XFK4F: how automatic updates run. A skipped host uses up no attempt.
- R-YDKKK, R-XQSR9, R-YQD2C: the new column is classified, left out of exports and cleared on import.
- R-NQMYN, R-S5F87, R-3FF5Q: adoption clears the fact in its own transaction; it is written only if the row still
  matches what was dialed; a change reaches Hosts.
- R-67TBP, R-KNYCP, R-4NQ49, R-X9NQB, R-X1ZRS: Update all and Always update keep their hosts.
- R-R9RPJ, R-N7GHQ, R-YP71A, R-MHG07: an attach waits only for its own terminal's replay, for a bounded time;
  unavailable hosts are refused before takeover.
- R-RXATZ, R-DP4DG, R-MX8V1, R-D2FPQ: no tunnels without the watchdog; who claims ports and the reconnect on a save
  stay.
- R-V5KSH, R-18MN3: exit statuses keep their meaning; only an observed status 2 leads to the second dial.
- R-66SF7, R-XMMNT, R-FVFYT: what a request learns when its connection ends, and the delete fence, stay.
- R-07RYQ, R-R6TZG, R-7KPFS: the reason is escaped, and reaches assistive technology.
- R-JS9B1, R-5V0X2, R-3SF5E: only the hello crosses protocol versions, and it goes out on every version difference.
- R-NEN0F, R-JWFRY: apart from its new exception, another installation at a known address is never treated as the
  recorded one.
- R-PKF9T, R-6DMQT: one owning helm; the record only keeps this helm away and shares nothing.
- R-T9NMW, R-MXNY1: a changed destination keeps every setting; only the record of who manages the host starts over.
- R-87DJZ, R-657YV, R-56C4C, R-YB868: how long an agent's request waits and what it reports; an approval holds only for
  its connection.
- R-A70GF: a reconnect never resends a prompt.
- R-MGAHC, R-48NJ4, R-A84PB, R-Z88Y9, R-08DR0: fault restarts, marked and closed tabs, and what mounts stay as they are.
- R-FSQB0, R-EDBS2, R-8QVF2, R-632BV, R-A24HN: an upload waiting for a Restart blocks no typing, publishes nothing
  early, shows its failure and ends with a Delete.
- R-WFZ1D, R-HWSRK, R-TZ3PE, R-F6GJV, R-QX3VH, R-FPTP7: what a gap shows, when snapshots are taken, and how terminals
  recover.
- R-XWR3K, R-H2BKR, R-A265B, R-G76VW, R-XP62R, R-R73TB: the stdio helper, the environments' limit and the refusals
  without a helm stay.
- R-CC2S1, R-GTD84: the fact stays on this machine.
- `crates/terminal-host/SPEC.md`: the host, its frames and its journal stay as they are.
- R-GHG95, R-62WE3, R-7H7DZ, R-HECB1, R-AF6SM, R-A3JGM: only optional fields; the version refusal stays, with both
  versions, also for hosts older than 0.36.0.
- R-7NVTN: no start-up sweep. The schema step fills the column once.

### Must change

**R-KWAS6**, `crates/farhelm-supervisor/src/hosts/terminal/INTERNALS.md`, PR 4. Follows from the outcome ("drop an
unfinished control sequence without acting on it"); read literally, today's text forbids replacing the parser.

- Current summary: "A gap never resets a healthy emulator: the runtime carries on, marks history trimmed for this
  runtime's life, and after any replay asks the program to redraw with a one-row resize and back."
- Proposed summary: "A gap never resets a healthy emulator's screen, history or modes: the runtime draws an open
  synchronized update, drops a control sequence or character the gap cut short without acting on it, carries on, marks
  history trimmed for this runtime's life, and after any replay asks the program to redraw with a one-row resize and
  back."
- Current detail: "Beyond R-RVW58: a gap never resets a healthy emulator. The runtime carries on after it, marks the
  history trimmed for the viewer for as long as that runtime runs (a snapshot cannot carry the mark), and, once any
  replay is over, asks the program to redraw by resizing the terminal one row smaller and back. It asks the same after
  restoring a snapshot that left out the screens or was drawn with another character width table.

  Why: Linux sends no `SIGWINCH` for a resize to the size in force (checked on Linux 6.8; the BSD tty code macOS uses
  compares the same way, read from its source, not tested)."
- Proposed detail: "Beyond R-RVW58: a gap never resets a healthy emulator's screen, history or modes. The runtime first
  draws a synchronized update left open, whose held bytes can themselves end in a cut sequence. It then drops an
  unfinished control sequence or character without acting on it, so that the text after the gap is not read as the rest
  of it. It carries on after the gap, marks the history trimmed for the viewer for as long as that runtime runs (a
  snapshot cannot carry the mark), and, once any replay is over, asks the program to redraw by resizing the terminal one
  row smaller and back. It asks the same after restoring a snapshot that left out the screens or was drawn with another
  character width table.

  Accepted: when the gap ends inside the sequence it cut, the rest of that sequence is read as ordinary output and can
  show as text, because the runtime can't tell where the sequence ended.

  Why: Linux sends no `SIGWINCH` for a resize to the size in force (checked on Linux 6.8; the BSD tty code macOS uses
  compares the same way, read from its source, not tested)."

**R-K1786**, `crates/farhelm-terminal-emulator/CONTRACT.md`, PR 4. Follows from the outcome (an unfinished sequence can
sit inside a held update). Adds one more moment to a list of moments.

- Current summary: "`vte` holds a synchronized update until it ends or its bytes reach its 2 MiB buffer; the terminal
  runtime must wake at its 150 ms deadline on its own clock to draw it, and also draws an open one on child exit, at
  replay end and before a resize."
- Proposed summary: "`vte` holds a synchronized update until it ends or its bytes reach its 2 MiB buffer; the terminal
  runtime must wake at its 150 ms deadline on its own clock to draw it, and also draws an open one on child exit, at
  replay end, at a gap in the output (R-KWAS6) and before a resize."
- Current detail: "`vte`'s 150 ms safety deadline is not self-driving: the terminal runtime wakes at the deadline on its
  own clock and draws the update. It also draws one left open when the child exits, when a replay ends and before a
  resize."
- Proposed detail: "`vte`'s 150 ms safety deadline is not self-driving: the terminal runtime wakes at the deadline on
  its own clock and draws the update. It also draws one left open when the child exits, when a replay ends, at a gap in
  the output and before a resize. What else happens at a gap is R-KWAS6."

**R-M37BD**, `crates/farhelm-supervisor/src/grid/CONTRACT.md`, PR 5. Follows from the outcome ("Rules to change:
R-M37BD", "state that in the attach rule"); the outcome asks for a limit, so the gap past it does too.

- Current summary: "An attach waits up to a second for the viewer's size, then sends `hello`, `state`, the visible
  screen, the history once oldest first in messages of about 32 KiB, and `ReplayComplete`."
- Proposed summary: "An attach waits up to three seconds for a terminal still replaying its journal to catch up, then up
  to a second for the viewer's size, then sends `hello`, `state`, the visible screen, the history once oldest first in
  messages of about 32 KiB, and `ReplayComplete`. After a longer replay the viewer's input can still be encoded for a
  past screen (accepted gap)."
- Current detail: "Beyond R-6F2BJ: an attach waits up to a second for the viewer's size to take effect, then sends
  `hello`, `state`, the visible screen, the history once (oldest first, in messages of about 32 KiB, which bounds what
  one attachment can have queued on the connection), and `ReplayComplete`."
- Proposed detail: "Beyond R-6F2BJ: while the runtime is still catching up with its host's journal (after a supervisor
  restart, or after a running supervisor adopted the host again, R-WQRM7), an attach first waits up to three seconds for
  it. It then waits up to a second for the viewer's size to take effect, and sends `hello`, `state`, the visible screen,
  the history once (oldest first, in messages of about 32 KiB, which bounds what one attachment can have queued on the
  connection), and `ReplayComplete`. The catch-up comes first because a new size takes effect only after the replayed
  output.

  Why: a viewer types once it has `ReplayComplete`, and before the catch-up the modes are a past screen's (R-21907), so
  a paste of several lines could run line by line. The waits together stay under the five seconds after which a viewer
  that got no message gives the attempt up.

  Accepted gap: when the replay takes longer than the wait, the viewer goes live anyway, and until the replay ends its
  keys, pastes and mouse input can be encoded for a past screen's modes."

**R-48MNQ**, `CONTRACT/session-view.md`, PR 6. Follows from the outcome ("show it as an extra line on the card, keeping
the retries").

- Current summary: "A dropped terminal stream between window and helm shows the same card with
  `Session unavailable — reconnecting` and Reconnect now, not a red banner (exceptions in detail)."
- Proposed summary: "A dropped terminal stream between window and helm shows the same card with
  `Session unavailable — reconnecting`, the reason if the last attempt was refused with one, and Reconnect now, not a
  red banner (exceptions in detail)."
- Current detail: "A dropped terminal stream between the window and the helm uses the same card with
  `Session unavailable — reconnecting` and a neutral `Reconnect now` button. Recoverable drops show no red detach
  banner.

  Exceptions: the recovery card (R-ZW3YM) takes over when a reachable host reports no agent terminal; stall decisions
  keep their explicit banners; and a window displaced from the seat says so in place of everything else (the
  helm-connection part's one GUI at a time)."
- Proposed detail: "A dropped terminal stream between the window and the helm uses the same card with
  `Session unavailable — reconnecting` and a neutral `Reconnect now` button. Recoverable drops show no red detach
  banner. When the last attempt was refused with a reason, whether the host or the helm gave it, the card also shows
  that reason while the retries go on. The next attempt's result replaces or removes it.

  Exceptions: the recovery card (R-ZW3YM) takes over when a reachable host reports no agent terminal; stall decisions
  keep their explicit banners; and a window displaced from the seat says so in place of everything else (the
  helm-connection part's one GUI at a time)."

**R-GRV1B**, `crates/farhelm-helm-client/CONTRACT.md`, PR 6. Follows from the outcome ("Carry the last refusal's text in
the reconnect status").

- Current summary: "The reconnect card is told each wait and attempt: attempt number, the six retries it counts against,
  the phase (retrying or probing) and the next delay."
- Proposed summary: "The reconnect card is told each wait and attempt: attempt number, the six retries it counts
  against, the phase (retrying or probing), the next delay, and the reason if the last attempt was refused with one."
- Current detail: "Beyond R-X2Z4P (the recovery phase is visible in the terminal with an immediate retry): the stream
  reports each wait and each attempt to the terminal's or direct agent's reconnect card as it goes, with the attempt
  number, the six retries it counts against, the phase (retrying or probing) and the next attempt's delay."
- Proposed detail: "Beyond R-X2Z4P (the recovery phase is visible in the terminal with an immediate retry): the stream
  reports each wait and each attempt to the terminal's or direct agent's reconnect card as it goes, with the attempt
  number, the six retries it counts against, the phase (retrying or probing), the next attempt's delay, and the reason
  if the last attempt was refused with one. Every ended attempt replaces the reason, with nothing when it had none."

**R-58N4A**, `CONTRACT/session-view.md`, PR 7. Follows from the outcome, which asks only for the nudge when the view is
shown again; today's text promises more than the app does for a hidden session.

- Current summary: "When the host returns, retained terminals retry promptly and automatically; a rebooted session still
  shows its interrupted card."
- Proposed summary: "When the host returns, the open session's retained terminals retry promptly and automatically, and
  a session kept in the background retries within 30 seconds or when the user returns to it; a rebooted session still
  shows its interrupted card."
- Current detail: none.
- Proposed detail: "A session kept in the background (R-CZFGC) isn't told that its host is back. Its stream retries at
  its next attempt, at most 30 seconds later (R-FCWQN). Returning to the session ends that wait."

**R-D7275**, `CONTRACT/environments-sandbox-sessions.md`, PR 8. Follows from the outcome ("Rules to change: R-D7275,
R-6E396"). New title: "Where the deadline applies".

- Current summary: "Ordinary SSH hosts without configured outbound tunnels have no input-silence deadline. Older helms
  that omit the deadline also leave the helper waiting (known gap)."
- Proposed summary: "Every supervisor connection a current helm makes to an environment or ordinary SSH host ends after
  about two minutes without input from the helm, tunnels or not. Checks for setup, Update and uninstall on ordinary SSH
  hosts, and connections from older helms that omit the deadline, have no such limit (known gap)."
- Current detail: "Current helms set the deadline on every environment supervisor connection and on ordinary SSH
  supervisor connections when the host has outbound tunnels configured (R-GFD8X). Older helms that omit the deadline
  leave the helper waiting."
- Proposed detail: "Current helms set the deadline on every environment supervisor connection and on every ordinary SSH
  supervisor connection, with or without outbound tunnels (R-GFD8X). Until it passes, an agent's request can still wait
  on a connection whose helm is gone (R-96PYD). When the helm's computer sleeps for longer, the connection ends and is
  made again after it wakes. An agent's request that was waiting for the user's approval ends with it; one that would
  change something reports its outcome as unknown (R-66SF7).

  Provisioning checks on ordinary SSH hosts set no deadline (R-6E396). Older helms that omit the deadline leave the
  helper waiting. Farhelm older than 0.36.0 refuses the option before the hello, so the helm then asks such a host once
  more without it, only to learn its version (R-6E396); the host shows that it needs an update (R-HECB1)."

**R-6E396**, `crates/farhelm-helm/src/client/CONTRACT.md`, PR 8. Follows from the outcome ("Rules to change: R-D7275,
R-6E396", "within R-6E396's version limits", and the Decision's "falls back to the slower way when it fails").

- Current summary: "Every environment stdio route passes `--stdin-idle-limit-secs 120`. Ordinary SSH routes pass it only
  on a supervisor dial with outbound tunnels configured, never on provisioning probes. One decision per dial enables
  both the deadline and the 30-second writer heartbeat. Never claim tunnels on a connection without the watchdog."
- Proposed summary: "Every environment stdio route and every ordinary SSH supervisor dial passes
  `--stdin-idle-limit-secs 120`; provisioning probes on ordinary SSH hosts never do. A dial that passes it also enables
  the 30-second writer heartbeat. An ordinary SSH host that refuses it is dialed once more without it, only to learn its
  version. Never claim tunnels on a connection without the watchdog."
- Current detail: "The remote `internal stdio` proxy has no input deadline by default (R-D7275). Every supported
  environment helper accepts the option. An older ordinary SSH host may reject it before hello, so discovery, Update and
  Uninstall probes on those hosts always keep the default, even with tunnels configured. The saved confirmation plan
  stays unchanged.

  The supervisor transport decides once per attempt whether to pass the option and carries that decision to the client
  writer (R-GFD8X). Reading the settings again for the heartbeat could leave a live connection with a deadline and no
  heartbeat. If tunnels now require a watchdog the dial omitted, reconnect before claiming any ports (R-4QT1V).

  Why: killing a Podman exec client does not reliably end its in-container process, so the helper's own stdin watchdog
  supplies the bound."
- Proposed detail: "The remote `internal stdio` proxy has no input deadline by default (R-D7275). Every supported
  environment helper accepts the option. An ordinary SSH host older than 0.36.0 rejects it before hello, so discovery,
  Update and Uninstall probes on ordinary SSH hosts always keep the default. The saved confirmation plan stays
  unchanged.

  When the remote command of an ordinary SSH supervisor dial ends before hello with status 2, which is how an older
  Farhelm refuses an unknown option, the same attempt dials once more without the option. That dial's version refusal or
  failure is the attempt's result, so a stopped supervisor is still named (R-V5KSH). If its hello matches after all, the
  helm closes it and reports the first dial's failure, so no connection without the deadline is ever used.

  The option and the heartbeat go together: a connection with a deadline and no heartbeat would end while idle.

  Why: killing a Podman exec client does not reliably end its in-container process, and an SSH server can keep a dead
  connection long after a network change, so the helper's own stdin watchdog supplies the bound."

**R-GFD8X**, `crates/farhelm-proto/CONTRACT.md`, PR 8. Follows from the outcome (the same heartbeat for ordinary SSH
connections).

- Current summary: "Current helms set a two-minute input-silence limit on every environment supervisor connection and on
  ordinary SSH supervisor connections only with outbound tunnels configured. On those connections the client writer
  sends an empty channel-zero data frame every 30 s as heartbeat, without a new control variant or protocol bump."
- Proposed summary: "Current helms set a two-minute input-silence limit on every environment and ordinary SSH supervisor
  connection. On those connections the client writer sends an empty channel-zero data frame every 30 s as heartbeat,
  without a new control variant or protocol bump."
- Current detail: "The input deadline and heartbeat go together (R-D7275, R-6E396). The client's writer emits the
  heartbeat between queued frames, giving a due heartbeat priority. No channel can be allocated at zero, so the
  supervisor's data router ignores the frame, older supervisors included."
- The detail stays.

**R-4QT1V**, `crates/farhelm-helm/src/manager/CONTRACT.md`, PR 8. Follows from the outcome (every dial has the watchdog,
so the redial for a missing one goes). Remove `a_repeated_watchdog_mismatch_fails_tunnels_without_a_dial_loop` from its
`enforced_by`.

- The summary stays.
- Current detail: "The router owns the request (R-97TAW). Refuse over 16 KiB with 413. Decode and validate the whole
  list before taking the host write lock. Malformed bodies, an omitted `expected_identity` and invalid mappings get 400.
  Under the lock, refuse a missing host (including an unpublished SSH entry, R-1A68K) with 404 and any other kind or a
  changed identity with 409. Explicit null requires the identity still to be absent. Refusals write nothing.

  Serialize the identity check and replacement with adoption (R-NQMYN). The write can revoke access, so commit at FULL
  (R-7D4YH). An unchanged list skips both feed invalidation and reconnect. Return the host view on success. Saving
  doesn't wait for the new connection or guarantee the listeners are up.

  A changed list, even an empty one, retires the connected supervisor client without closing its shared SSH master or
  stopping sessions. A save can land after the actor reads the tunnels but before it publishes its client. That client
  must also retire and reconnect immediately. If a successful dial omitted the watchdog and the host now has tunnels,
  reconnect with the watchdog before claiming any ports (R-6E396). The save itself never wakes a disconnected, frozen,
  sign-in-waiting or held host, including identity mismatch, duplicate and ownership refusals."
- Proposed detail: "The router owns the request (R-97TAW). Refuse over 16 KiB with 413. Decode and validate the whole
  list before taking the host write lock. Malformed bodies, an omitted `expected_identity` and invalid mappings get 400.
  Under the lock, refuse a missing host (including an unpublished SSH entry, R-1A68K) with 404 and any other kind or a
  changed identity with 409. Explicit null requires the identity still to be absent. Refusals write nothing.

  Serialize the identity check and replacement with adoption (R-NQMYN). The write can revoke access, so commit at FULL
  (R-7D4YH). An unchanged list skips both feed invalidation and reconnect. Return the host view on success. Saving
  doesn't wait for the new connection or guarantee the listeners are up.

  A changed list, even an empty one, retires the connected supervisor client without closing its shared SSH master or
  stopping sessions. A save can land after the actor reads the tunnels but before it publishes its client. That client
  must also retire and reconnect immediately. The save itself never wakes a disconnected, frozen, sign-in-waiting or
  held host, including identity mismatch, duplicate and ownership refusals."

**R-4KHFN**, `crates/farhelm/CONTRACT.md`, PR 8. Follows from the outcome.

- The summary stays.
- Current detail: "The watchdog enforces the input-silence limit on environment supervisor connections and on ordinary
  SSH supervisor connections with outbound tunnels configured (R-GFD8X, R-RXATZ). Blocked supervisor writes or stdout
  backpressure cannot defeat expiry, which closes the socket even while a gateway retains its TCP peer."
- Proposed detail: "The watchdog enforces the input-silence limit on environment and ordinary SSH supervisor connections
  (R-GFD8X, R-RXATZ). Blocked supervisor writes or stdout backpressure cannot defeat expiry, which closes the socket
  even while a gateway retains its TCP peer."

**R-RXATZ**, `CONTRACT/security.md`, PR 8. Follows from the outcome; the promise about tunnels is unchanged.

- The summary stays.
- Current detail: "The two-minute stdin watchdog covers environments and ordinary SSH hosts with outbound tunnels
  (R-GFD8X, R-6E396). Held connections close with the listeners."
- Proposed detail: "The two-minute stdin watchdog covers environments and ordinary SSH hosts (R-GFD8X, R-6E396). Held
  connections close with the listeners."

**R-V1376**, `crates/farhelm-helm/src/environment/INTERNALS.md`, PR 8. Follows from the outcome; drops a second list of
the covered connections, which is what goes stale.

- Current summary: "The 120-second stdio stdin watchdog covers every environment connection and ordinary SSH supervisor
  connections with outbound tunnels configured. No tunnel-specific heartbeat or watcher keeps a sandbox awake."
- Proposed summary: "The supervisor connection's heartbeat and stdin watchdog (R-6E396) also end tunnel listeners when
  the helm goes silent. No tunnel-specific heartbeat or watcher keeps a sandbox awake."
- Current detail: "The supervisor connection's heartbeat and watchdog cover the listeners too (R-6E396, R-RXATZ).
  Disconnecting leaves no separate connection to keep a sandbox awake."
- The detail stays.

**R-5910C**, `CONTRACT/agent-cli-core.md`, PR 8. Follows from the outcome, which chose the deadline over retiring older
links; records the wait that is left.

- Current summary: "Without a connected helm, agent verbs other than `farhelm agent instructions` fail at once with "no
  helm is connected to this host" and a remedy, never a supervisor-only fallback."
- Proposed summary: "Without a connected helm, agent verbs other than `farhelm agent instructions` fail at once with "no
  helm is connected to this host" and a remedy, never a supervisor-only fallback (a helm that vanished without closing
  its connection counts as connected until that connection ends: see detail)."
- Current detail: "The failure is reported as such at once, with opening Farhelm and checking that this host is
  connected as the remedy. It never falls back silently to what the supervisor alone could have answered.

  Why: the supervisor cannot tell Farhelm being closed from Farhelm being unable to reach the host, so the remedy covers
  both."
- Proposed detail: "The failure is reported as such at once, with opening Farhelm and checking that this host is
  connected as the remedy. It never falls back silently to what the supervisor alone could have answered.

  A connection whose helm vanished, for example after a network change, ends after about two minutes (R-D7275). A
  request sent on it meanwhile gets no answer. A listing or `farhelm agent notify` gives up after about 30 seconds
  (R-87DJZ), or fails as unavailable if the connection ends first. A verb that can wait for the user's approval waits
  until the connection ends, and one that changes something then reports that the outcome is unknown (R-66SF7).

  Why: the supervisor cannot tell Farhelm being closed from Farhelm being unable to reach the host, so the remedy covers
  both."

**R-39HEM**, `CONTRACT/hosts-provisioning.md`, PR 9. Follows from the outcome ("Never update automatically a host that
this Farhelm has never connected to"), except the accepted gap for hosts from before this release, which follows from
the maintainer's answer to `hosts-known-before-this-release`.

- Current, as `host-updates-land-safely.md` leaves it, summary: "Automatic updates exclude the local host, busy hosts,
  hosts with newer builds, hosts running a development build and, until Farhelm restarts, hosts whose latest run is a
  failed Uninstall; busy hosts are reconsidered when their work finishes."
- Proposed summary: "Automatic updates exclude the local host, busy hosts, hosts with newer builds, hosts running a
  development build, hosts on another protocol version that this helm hasn't connected to with the entry's current
  connection settings, that report another identity than the entry records, or that this helm knows another helm manages
  and, until Farhelm restarts, hosts whose latest run is a failed Uninstall; busy hosts are reconsidered when their work
  finishes."
- Current, as `host-updates-land-safely.md` leaves it, detail: "A busy host is reconsidered even if it became busy
  during planning. A host whose Uninstall failed is skipped until the user starts another setup, Update or Uninstall
  there, so that an automatic update doesn't undo the removal. Retrying the connection or editing the host doesn't end
  the skip.

  Accepted gap: Farhelm forgets the failed Uninstall when it restarts.

  Why: for development builds, a devbuild under test put that build there, and the user's own Update can still put a
  release back."
- Proposed detail: "A busy host is reconsidered even if it became busy during planning. A host whose Uninstall failed is
  skipped until the user starts another setup, Update or Uninstall there, so that an automatic update doesn't undo the
  removal. Retrying the connection or editing the host doesn't end the skip.

  On another protocol version, a host says who manages it only if its supervisor has the release that added this, or a
  later one (R-FS03P). So this helm must have connected to the host before, and not have learned since that another helm
  manages it. Changing the entry's connection settings (destination, Tailscale, program or state folder), adopting
  another identity and importing settings each start this over. A host that reports another identity than the entry
  records is a different installation (R-NEN0F), so it is skipped too.

  Accepted gap: Farhelm forgets the failed Uninstall when it restarts.

  Accepted gap: an entry from before Farhelm kept this record counts as connected to if it holds signs of an earlier
  connection. If the first contact after that release is on another protocol version, a host that another helm took over
  earlier can still be updated automatically once. An SSH host last reached before v0.47.0 can lack such signs; if it
  then answers on another protocol version, it waits for the user's Update.

  Why: for development builds, a devbuild under test put that build there, and the user's own Update can still put a
  release back. An automatic update of a host that another helm manages can lock that helm out."

**R-1JVBZ**, `CONTRACT/hosts-provisioning.md`, PR 9. Follows from the outcome; the badge goes on marking hosts that
R-39HEM now skips.

- Current summary: "While on, the helm starts the same authorized Update for every host the update badge marks, protocol
  updates included, while Farhelm is open, even in the background."
- Proposed summary: "While on, the helm starts the same authorized Update for every host the update badge marks, except
  those R-39HEM skips, protocol updates included, while Farhelm is open, even in the background."
- Current detail: "Enabling the switch also considers hosts that already need an update."
- The detail stays.

**R-V0PFN**, `CONTRACT/hosts-provisioning.md`, PR 9. Goes with the last paragraph of R-QPEP8 and follows from the
maintainer's answer to `update-host-of-another-farhelm`. Only its last clause changes.

- The summary stays.
- Current, as `host-updates-land-safely.md` leaves it, detail: "The user updates the helm instead. When nothing answers,
  planning and confirmation each ask the installed program for its version. If it gives none that can be compared,
  Update goes ahead, since Update is also how a stopped or broken installation is repaired (R-N565P).

  Accepted gap: while nothing answers, Update checks neither the host's database version (R-XFK4F) nor the upgrade floor
  (R-KFY6N), and it can't see an owner this helm doesn't already know about (R-QPEP8)."
- Proposed detail: "The user updates the helm instead. When nothing answers, planning and confirmation each ask the
  installed program for its version. If it gives none that can be compared, Update goes ahead, since Update is also how
  a stopped or broken installation is repaired (R-N565P).

  Accepted gap: while nothing answers, Update checks neither the host's database version (R-XFK4F) nor the upgrade floor
  (R-KFY6N), and it refuses because of another owner only while Hosts still shows Take over (R-QPEP8)."

**R-67TBP**, `CONTRACT/hosts-provisioning.md`, PR 9. Writes down which hosts of another Farhelm have an available
Update, as in the app today; follows from the maintainer's answer to `update-host-of-another-farhelm`. If
`sandbox-setup-recovers.md` has landed, its sentence "A host that another Farhelm owns has no available Update
(R-QPEP8)." is there already, and this one replaces it.

- The summary stays.
- Current detail: "It makes the same authorized request as each host's own Update. A host's Update is available when it
  is a remote host with nothing running or in flight on it that does not run a newer Farhelm. A host already busy with
  setup or another run is skipped rather than queued, so an add in flight cannot turn the click into a delayed update
  after its setup finishes. Each remote host keeps its own validation, progress and result, so one failure does not hide
  or delay the others."
- Proposed detail: "It makes the same authorized request as each host's own Update. A host's Update is available when it
  is a remote host with nothing running or in flight on it that does not run a newer Farhelm. A host that another
  Farhelm owns has no available Update, except on an older protocol version (R-QPEP8). A host already busy with setup or
  another run is skipped rather than queued, so an add in flight cannot turn the click into a delayed update after its
  setup finishes. Each remote host keeps its own validation, progress and result, so one failure does not hide or delay
  the others."

**R-QPEP8**, `CONTRACT/hosts-connection.md`, PR 9. That automatic updates skip a remembered owner follows from the
outcome; that the user's Update stays available follows from the maintainer's answer to
`update-host-of-another-farhelm`.

- Current, as `host-updates-land-safely.md` leaves it, summary: "A listed host owned by another helm shows Take over in
  Hosts and refuses Setup, Update and uninstall until it is taken over (Setup and Update can't tell on a silent host
  whose other owner this helm doesn't know: see detail)."
- Proposed summary: "A listed host owned by another helm shows Take over in Hosts and refuses Setup, Update and
  uninstall until it is taken over. Exceptions, in detail: on another protocol version, where taking over is impossible,
  ownership alone doesn't block Setup and Update; and where nothing answers, Setup and Update are refused only while
  Hosts still shows Take over."
- Current, as `host-updates-land-safely.md` leaves it, detail: "When nothing answers on the host and this helm doesn't
  already know about the other owner, for example after a restart, Setup and Update can't tell and go ahead. For Update
  this is an accepted gap (R-V0PFN)."
- Proposed detail: "On another protocol version there is no way to take over, so ownership alone doesn't block the
  user's Setup and Update, Update all included. After the update, the host can be taken over. A host with a newer
  Farhelm still gets no Update (R-V0PFN); there, this Farhelm has to be updated first. When this helm knows that another
  one manages the host, Hosts says so, and so does the Update button's hover where Update is offered, and automatic
  updates skip the host (R-39HEM).

  For automatic updates, this helm remembers the other owner on the host entry, also across restarts, until it connects
  to the host itself, or the user changes the entry's connection settings or adopts another identity.

  When nothing answers on the host, Setup and Update are refused only while Hosts still shows Take over from an earlier
  answer. Otherwise they go ahead, even if the entry remembers another owner, for example after a restart or when that
  owner was last seen on another protocol version, because Take over needs the host to answer (accepted gap; for Update
  see also R-V0PFN)."

**R-NEN0F**, `CONTRACT/hosts-connection.md`, PR 9. The helm now sees the identity that a host on another version
reports, which the outcome uses only to hold back automatic updates. That the user's Update goes ahead there is settled
by R-DMXPN and R-0AYHN.

- Current summary: "If a destination presents a different identity than recorded, the helm says so and asks whether to
  adopt the new host or fix the destination; it never silently merges."
- Proposed summary: "If a destination presents a different identity than recorded, the helm says so and asks whether to
  adopt the new host or fix the destination (on another protocol version only once the versions match: see detail); it
  never silently merges."
- Current detail: "Examples: a wiped and reinstalled host, a recycled address."
- Proposed detail: "Examples: a wiped and reinstalled host, a recycled address.

  On another protocol version, a different reported identity only keeps automatic updates away (R-39HEM). The helm
  doesn't ask yet, and the user's own Update goes ahead without an identity check (R-DMXPN, R-0AYHN). It asks at the
  first contact on the same protocol version, before anything connects."

**R-B6TC1**, `CONTRACT/hosts-ui.md`, PR 9. Follows from the maintainer's answer to `update-host-of-another-farhelm`. The
attention list's Update shows the same hover.

- The summary stays.
- Current detail: "On a remote host with Update available, an outlined `↑ Update` button accompanies the words
  (`Old version` or `Needs update`): amber for an optional compatible-build update, red for a required update when the
  host's protocol is lower. The dot keeps its color and the accessible status keeps its words. Hover names both builds
  (and both protocols for a skew), says whether updating is optional or required, and explains that clicking updates the
  host to the helm's version. Clicking starts the menu's Update without confirmation, and inline progress replaces the
  button.

  Exceptions: local hosts, hosts whose update options are still loading, and hosts occupied by setup or another run keep
  the plain words with no button."
- Proposed detail: "On a remote host with Update available, an outlined `↑ Update` button accompanies the words
  (`Old version` or `Needs update`): amber for an optional compatible-build update, red for a required update when the
  host's protocol is lower. The dot keeps its color and the accessible status keeps its words. Hover names both builds
  (and both protocols for a skew), says whether updating is optional or required, and explains that clicking updates the
  host to the helm's version. When this helm knows that another one manages a host it can't talk to, hover says so, and
  that the other helm can connect after the update only if it runs this protocol version too. Clicking starts the menu's
  Update without confirmation, and inline progress replaces the button.

  Exceptions: local hosts, hosts whose update options are still loading, and hosts occupied by setup or another run keep
  the plain words with no button."

**R-XJVWX**, `CONTRACT/hosts-ui.md`, PR 9. Says that such a host keeps the row it has today; follows from the
maintainer's answer to `update-host-of-another-farhelm`.

- Current summary: "An attention row has an amber left edge while SSH needs an answer or retry, setup or update failed,
  or the host has an identity or ownership problem."
- Proposed summary: "An attention row has an amber left edge while SSH needs an answer or retry, setup or update failed,
  or the host has an identity or ownership problem (another owner on a different protocol version gives none: see
  detail)."
- Current detail: "An attention row keeps an amber left edge while SSH needs an answer or retry, a setup or update
  failure needs attention, or a host has an identity or ownership problem."
- Proposed detail: "An attention row keeps an amber left edge while SSH needs an answer or retry, a setup or update
  failure needs attention, or a host has an identity or ownership problem.

  Another helm's ownership of a host on a different protocol version gives no edge. On a lower protocol with its Update
  on offer, the host is a required Update row (R-X9NQB), and the Update button's hover names the other helm (R-B6TC1).
  Otherwise it is a problem row for the protocol difference (R-JPHQX)."

**R-FS03P**, `CONTRACT/hosts-connection.md`, PR 9. Follows from the outcome ("Also reporting the owner across protocol
versions").

- Current summary: "The supervisor refuses a helm other than its owner and reports who owns it and when that helm last
  connected."
- Proposed summary: "The supervisor refuses a helm other than its owner and reports who owns it and when that helm last
  connected, also when it refuses the helm for its protocol version."
- Current detail: none.
- Proposed detail: "When it refuses for the protocol version, it reports the owner only if the helm identified itself in
  a form this version can read. Supervisors from before this was added report no owner then."

**R-TNCXY**, `crates/farhelm-supervisor/src/service/CONTRACT.md`, PR 9. Follows from the outcome ("Also reporting the
owner across protocol versions").

- Current summary: "With the same protocol, a supervisor refusing a different helm returns `helm_owner_refusal` with the
  owner's tag, whether it is connected, its last accepted host hello's time and an opaque ownership revision."
- Proposed summary: "A supervisor that refuses a different helm returns `helm_owner_refusal` with the owner's tag,
  whether it is connected, its last accepted host hello's time and an opaque ownership revision. When it refuses for the
  protocol version, it does so only where it can tell (see detail), so a missing field there proves nothing."
- Current detail: "Beyond R-FS03P (the supervisor refuses a different helm and reports who owns it and when that helm
  last connected): the refusal rides in the hello as `helm_owner_refusal`, with the connected flag and the ownership
  revision. The host identity and schema remain in the hello. After a takeover, the previous owner sees the refusal on
  its next dial."
- Proposed detail: "Beyond R-FS03P (the supervisor refuses a different helm and reports who owns it and when that helm
  last connected): the refusal rides in the hello as `helm_owner_refusal`, with the connected flag and the ownership
  revision. The host identity and schema remain in the hello. After a takeover, the previous owner sees the refusal on
  its next dial.

  On a protocol difference the supervisor only reads the owner record: it claims nothing and accepts no takeover. It
  leaves the field out when the helm's identity is missing or fails the hello's checks (R-GC02T), when the hello expects
  another host identity, or when the owner can't be read. Its hello goes out in every case (R-3SF5E)."

**R-GC02T**, `crates/farhelm-proto/CONTRACT.md`, PR 9. Follows from the outcome (owner reported across versions); the
version refusal must not get lost over it (R-7H7DZ).

- Current summary: "Every retained free-text field of the hello is length-capped at handshake decode (in detail),
  refused rather than truncated, with only length (never shape) checked; the helm's id and display tags are checked by
  fixed length and character class, and the unretained role is uncapped."
- Proposed summary: "Every retained free-text field of the hello is length-capped at handshake decode (in detail),
  refused rather than truncated, with only length (never shape) checked; the helm's id and display tags are checked by
  fixed length and character class, and the unretained role is uncapped. On a protocol difference, helm and owner values
  that fail are ignored instead; later protocol versions keep the required fields of both objects, so that they still
  decode."
- Current detail: "The length-capped fields are `build_version`, `host_identity`, `helm.expected_host_identity`,
  `helm.take_over` and `helm_owner_refusal.owner_revision` (256 bytes each), `auth.session_id` (1024 bytes, the session
  id cap) and `auth.token` (128 bytes). The helm's `helm.id` must be 64 ASCII hex characters and its display tags
  (`helm.tag`, `helm_owner_refusal.tag`) 4 lowercase ASCII letters or digits. `role` is not capped, because nothing
  retains it.

  Why: the peer's counterpart retains these for the connection's whole life, so an unbounded one is a memory cost a peer
  chooses for the other side on every reconnect; a shortened identity would map two distinct hosts onto one claim; a
  host identity is opaque to every consumer, so a format check would invent a compatibility rule nothing else has."
- Proposed detail: "The length-capped fields are `build_version`, `host_identity`, `helm.expected_host_identity`,
  `helm.take_over` and `helm_owner_refusal.owner_revision` (256 bytes each), `auth.session_id` (1024 bytes, the session
  id cap) and `auth.token` (128 bytes). The helm's `helm.id` must be 64 ASCII hex characters and its display tags
  (`helm.tag`, `helm_owner_refusal.tag`) 4 lowercase ASCII letters or digits. `role` is not capped, because nothing
  retains it.

  When the protocol versions differ, a `helm` or `helm_owner_refusal` value that fails these checks counts as absent, so
  that the refusal still names both versions (R-7H7DZ). Only a value that decodes can be ignored: if a later protocol
  version renamed, removed or retyped a required field of either object, the whole hello would fail and the version
  refusal would be lost.

  Why: the peer's counterpart retains these for the connection's whole life, so an unbounded one is a memory cost a peer
  chooses for the other side on every reconnect; a shortened identity would map two distinct hosts onto one claim; a
  host identity is opaque to every consumer, so a format check would invent a compatibility rule nothing else has."

**R-SRMYE**, `crates/farhelm-helm/src/manager/CONTRACT.md`, PR 9. Follows from the outcome.

- Current summary: "The version-skew state carries both protocol versions, the peer's build and remediation text."
- Proposed summary: "The version-skew state carries both protocol versions, the peer's build and remediation text, and,
  when another helm is known to manage the host, that helm's tag, which the remediation text names."
- Current detail: "Why: errors must be actionable, not merely diagnostic."
- The detail stays.

**R-36WYV**, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 9. Follows from the outcome; the version refusal can
now also name the owner.

- Current summary: "A supervisor that answers the hello with a different protocol version is a distinct discovery
  outcome (present, build known, no identity exchanged), not a probe failure."
- Proposed summary: "A supervisor that answers the hello with a different protocol version is a distinct discovery
  outcome (present, build known, its owner known if it reports another one, identity never confirmed), not a probe
  failure."
- Current detail: "Presence is proven (only a live supervisor sends a hello) and the skew payload names its build, but
  nothing after the refusal, in particular no identity, was exchanged."
- Proposed detail: "Presence is proven (only a live supervisor sends a hello). The skew payload names the build, the
  host identity the peer reports and, from supervisors that report it, another helm that owns the host (R-FS03P).
  Nothing after the refusal was exchanged. The reported identity is never recorded or trusted; it only holds back
  automatic updates when it differs from the recorded one (R-39HEM)."

**R-DMXPN**, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 9. Follows from the outcome through R-39HEM; Add and
the user's Update don't change.

- Current summary: "On protocol skew, Add registers the host as discovered with an unknown identity; Update proceeds,
  carrying the recorded identity forward unverified."
- Proposed summary: "On protocol skew, Add registers the host as discovered with an unknown identity; the user's Update
  proceeds, carrying the recorded identity forward unverified (automatic updates: R-39HEM)."
- Current detail: "Add registers such a host as discovered (identity unknown), so it surfaces with the manager's
  version-skew state and the update action.

  Why: demanding an identity the old peer can never transmit would make exactly the host Update exists for permanently
  un-updatable."
- Proposed detail: "Add registers such a host as discovered (identity unknown), so it surfaces with the manager's
  version-skew state and the update action.

  Why: a skewed peer may be too old to report an identity, and one it does report proves nothing (R-0AYHN), so demanding
  proof would make exactly the host Update exists for permanently un-updatable."

**R-0AYHN**, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 9. Follows from the outcome; adds a bound for the
owner such a peer can report and weakens none.

- The summary stays.
- Current detail: "Nothing in a skewed hello proves the peer is old: any process at the ssh destination can send a
  wrong-protocol hello, and doing so exempts it from the identity checks a healthy peer faces at update planning and
  confirmation. What such a peer gains is bounded, and these bounds must hold:

  - the update pushes payloads to it (it learns nothing from the helm beyond the binaries) at paths it named;
  - ssh host-key verification is not weakened anywhere in this flow;
  - adoption after the update still runs the full hello, so a wrong identity freezes the host as identity-mismatch and
    fails the run at attach rather than being taken over.

  Why: the alternative, demanding identity proof an old peer cannot give, is not a mitigation; it is the bug the skew
  outcome exists to fix."
- Proposed detail: "Nothing in a skewed hello proves the peer is old: any process at the ssh destination can send a
  wrong-protocol hello, and doing so exempts it from the identity checks a healthy peer faces at update planning and
  confirmation. What such a peer gains is bounded, and these bounds must hold:

  - the update pushes payloads to it (it learns nothing from the helm beyond the binaries) at paths it named;
  - ssh host-key verification is not weakened anywhere in this flow;
  - an owner it reports is kept as a checked four-character tag on that host's own entry, where it only holds back
    automatic updates and is named in Hosts; an identity it reports is only compared with the recorded one, and a
    difference holds back automatic updates too;
  - adoption after the update still runs the full hello, so a wrong identity freezes the host as identity-mismatch and
    fails the run at attach rather than being taken over.

  Why: the alternative, demanding identity proof an old peer cannot give, is not a mitigation; it is the bug the skew
  outcome exists to fix."

**R-YDKKK**, `crates/farhelm-helm/src/store/CONTRACT.md`, PR 9. Follows from the outcome; the list of what an export
never holds gets the new record.

- The summary stays.
- Current detail: "The manifest names the format (`farhelm-config-bundle`, layout version 1), the exporting build's
  version, the schema version of the database beside it, whether credentials are included, and the launch templates that
  were bound to the exporting machine's own host. Both members are regular files at mode 0600.

  Never exported: the registry namespace, the creation build, entry UUIDs, the exporting machine's own host identity and
  permission grants, credential incarnations, sign-in, session, viewer-state, launch, folder and environment history,
  Podman claim, notice and announcement rows, environment hosts, recipe state, provider and delivery columns, and the
  per-install preferences (last selection, visit history, last container host, What's new baseline, welcome, the retired
  workspace-trust memory, pinned voice input device and tunnel consent). SSH hosts keep their identities, so the
  importing helm verifies each and offers Take over. A template bound to an environment host is bound to the unmatchable
  `host-not-exported`. App-level files and the Tensorlake SSH key are never part of a bundle. An export this version
  could not import again is refused: one over the import caps, or one whose scrubbed copy fails the import's own checks
  (R-XQSR9).

  Unless the user opts into exporting ordinary SSH host outbound tunnels, the scrub sets `hosts.tunnels_json` to NULL.
  This leaves the mappings in recipes alone.

  Without credentials, the named credential catalog is deleted, recipes and SSH hosts keep their API endpoint base URLs
  but name no token, the ntfy token and topic are removed with alerts off (keeping the blocked-agent choice, R-8FHWR),
  and the Tensorlake API key is removed. With credentials, secrets stay and each credential's incarnation is replaced by
  a placeholder. The scrub deletes under `secure_delete` and the copy is then compacted, so no removed value survives in
  free pages or statistics.

  Why: a moved configuration must not make two installations look alike, and the file may leave the user's control."
- Proposed detail: "The manifest names the format (`farhelm-config-bundle`, layout version 1), the exporting build's
  version, the schema version of the database beside it, whether credentials are included, and the launch templates that
  were bound to the exporting machine's own host. Both members are regular files at mode 0600.

  Never exported: the registry namespace, the creation build, entry UUIDs, the exporting machine's own host identity and
  permission grants, credential incarnations, sign-in, session, viewer-state, launch, folder and environment history,
  Podman claim, notice and announcement rows, environment hosts, recipe state, provider and delivery columns, what this
  helm knows about who manages each host, and the per-install preferences (last selection, visit history, last container
  host, What's new baseline, welcome, the retired workspace-trust memory, pinned voice input device and tunnel consent).
  SSH hosts keep their identities, so the importing helm verifies each and offers Take over. A template bound to an
  environment host is bound to the unmatchable `host-not-exported`. App-level files and the Tensorlake SSH key are never
  part of a bundle. An export this version could not import again is refused: one over the import caps, or one whose
  scrubbed copy fails the import's own checks (R-XQSR9).

  Unless the user opts into exporting ordinary SSH host outbound tunnels, the scrub sets `hosts.tunnels_json` to NULL.
  This leaves the mappings in recipes alone.

  Without credentials, the named credential catalog is deleted, recipes and SSH hosts keep their API endpoint base URLs
  but name no token, the ntfy token and topic are removed with alerts off (keeping the blocked-agent choice, R-8FHWR),
  and the Tensorlake API key is removed. With credentials, secrets stay and each credential's incarnation is replaced by
  a placeholder. The scrub deletes under `secure_delete` and the copy is then compacted, so no removed value survives in
  free pages or statistics.

  Why: a moved configuration must not make two installations look alike, and the file may leave the user's control."

**New rule**, `crates/farhelm-helm/src/store/CONTRACT.md`, PR 9. Follows from the outcome ("remember on the host
entry"). The executor gives it an ID as the spec tree asks. New title: "Who manages a host".

- Current summary: none.
- Proposed summary: "One nullable `hosts` column records what this helm knows about who manages the host: nothing
  (NULL), this helm since it connected, or another helm's tag. Writes match the dialed configuration; a change of the
  connection settings, adoption and import clear it; exports leave it out."
- Current detail: none.
- Proposed detail: "R-39HEM and R-QPEP8 say what the record decides. The column is appended without rebuilding `hosts`.
  A write is refused if the row no longer matches the configuration that was dialed, as for identity (R-S5F87). A change
  to that configuration (destination, remote program, remote state directory or Tailscale mode) clears it in the same
  write, whichever route makes the change. Adoption clears it in its own transaction (R-NQMYN). An import writes NULL
  itself, also for a bundle from an older version. Ordinary writes use NORMAL sync: ownership is not a security boundary
  (R-QEC6R).

  The schema step marks a row as connected to only where it holds signs of an earlier connection: an identity, and on an
  ordinary SSH host also a credential delivery record, which a first connection writes and no import carries (R-HK5RP).
  An identity alone is no sign, because imports carry identities (R-YQD2C), except in a database that was below schema
  108 when the upgrade began: it recorded no delivery for ordinary SSH hosts and predates imports."

History, in the PR that changes the rule, in the matching `HISTORY.md` under `spec-lore/`:

- PR 5 (R-M37BD; the file is new), PR 7 (R-58N4A), PR 8 (R-D7275, R-6E396, R-GFD8X, R-4KHFN, R-V1376, R-RXATZ, R-4QT1V)
  and PR 9 (R-39HEM, R-1JVBZ, R-V0PFN, R-67TBP, R-QPEP8, R-NEN0F, R-FS03P, R-B6TC1, R-XJVWX, R-DMXPN, R-GC02T): a dated
  entry with the maintainer's decision, the triage outcome as its source, and the answer to the question where one
  applies. PR 8's entry says that it supersedes the choice of 2026-12-19 to leave the limit off SSH hosts without
  tunnels, and that the reason given then still holds: a host that refuses the option still reaches the hello through
  the second dial.
- PR 8 also, in `spec-lore/crates/HISTORY.md` under "Agent relay", for R-5910C: a connection whose helm vanished counts
  as connected until the silence deadline ends it. Retiring older links when a new one is admitted was rejected, because
  a duplicate host entry's connection is admitted and dropped right after its hello and would take the live connection
  with it.

### Concerns

- R-3BX7G (what another helm or supervisor sees): yes. PR 8 sends the existing heartbeat and option to more hosts, and
  asks again without it when a host refuses the option. PR 9 fills an existing optional hello field in one more case.
  Contracts: `crates/farhelm-proto/CONTRACT.md`, `crates/farhelm/CONTRACT.md`,
  `crates/farhelm-supervisor/src/service/CONTRACT.md`, `crates/SHARED/agent-relay.md`.
- R-6D400 (running hosts, adoption, replay, snapshots): yes, only on the supervisor's side. PRs 4 and 5 change how it
  handles a gap and a replay. No frame, stored snapshot or host protocol changes. Contract:
  `crates/terminal-host/SPEC.md`.
- R-RDJKN (get.farhelm.io, farhelm.io, feedback): no.
- R-ZM4W8 (what survives a restart): yes. PR 9 adds a `helm.db` column in a one-way step. PR 3 changes only a message.
  Contracts: `crates/farhelm-helm/src/store/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`,
  `CONTRACT/settings-and-preferences.md`.
- R-QMPWJ (sessions from an older build): no. Nothing stored for a session changes.
- R-C5698 (installer, updater, release): no.
- Older or newer component, message, stored format: yes, as under R-3BX7G and R-ZM4W8. The hello's shape is unchanged,
  so its fixture is too.
- What survives a restart, or what a running session needs after an update: yes, the new column. Running sessions need
  nothing.
- Installer, updater, Mac bundle, release site: no.
- The CLI agents are taught, or what an agent sees in its terminal: no new command or flag. An agent's request on a dead
  connection fails sooner, and a long sleep ends one that waits for approval, with the existing messages.
- Outbound connection, credential flow, trust decision, destructive action: a trust decision, yes. PR 9 narrows what
  automatic updates may do and keeps the user's own Update. PR 8's second dial goes to the same host in the same way.
- Per-harness or per-provider branch: no. The limit is chosen by the exhaustive match on routes.

## Release note

No release note needed.
