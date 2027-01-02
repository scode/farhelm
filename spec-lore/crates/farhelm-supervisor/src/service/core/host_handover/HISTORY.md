# History: crates/farhelm-supervisor/src/service/core/host_handover

Decisions and retired designs behind the rules for terminals across supervisor restarts. Read before changing or
removing a cited rule; nothing here is a current rule.

## Hosts that cannot be used

- 2027-01-01 (R-PJ6RK, R-6EKEX) A chat record can hide a terminal with no record of its own. In-place Replace needs the
  terminal's socket for the same reason Delete does. When two terminals claim the same launch, a single socket can't
  establish that both ended. See plan `replace-agent-in-supervisor`.

- 2027-01-01 (R-PJ6RK) In-place Replace can change a terminal to a chat. The agent ID changes with it, preserving the
  reason a chat record can't name a terminal row's agent.

- 2027-01-01 (R-S1W5K) Publishing a replacement can precede shutdown of the old terminal runtime. A chat Restart
  following a damaged record during that interval could take over the old connection. Keep its socket on the held
  Restart row through shutdown. Source is plan `tell-agents-apart`.

- 2027-01-01 (R-PJ6RK, R-6EKEX, R-T57RJ) A later chat record used to leave a terminal row alone. That could hide a
  running chat and release its checkout. An undone start can leave that record even at the row's generation. The record
  lets confirmed Delete find the chat. Only a terminal found at the same generation needs a placeholder, since the chat
  record cannot lead Delete to it. Source is plan `tell-agents-apart`.

- 2027-01-01 (R-6EKEX, R-PJ6RK, R-X4F82) The maintainer's decision of 2026-12-31 limits adoption after a restore to the
  same agent (R-6BT3F). Restoring the launch files as well can even leave another agent claiming the row's own
  generation without a record. Keeping its socket lets Delete find it without trusting its history. See plan
  `tell-agents-apart`.

- 2026-12-26 (R-06A3M) In planning `durable-launch-records-and-force-delete`, the maintainer approved explaining how to
  delete the session when Close cannot read a tab's record. The 2026-12-24 advice that Delete would fail too assumed
  there was no override. Close itself still requires proof of the tab's identity.

- 2026-12-22 (R-6EKEX): a no-tabs Delete had to settle the socket of every main placeholder afresh, one left by a failed
  retry included, so a session whose host had hung could no longer be deleted that way once a reconnect had failed. Only
  a startup placeholder, which never adopted a process, is settled now; a handle that kept its adopted process is ended
  through that process (R-NNGTQ, R-9BG71); source: plan `readoption-placeholder-adopted-process`.
- 2026-12-24 (R-6EKEX, R-PJ6RK): the maintainer decided that a start recognizes a newer running agent. A reload used to
  match a row only to its own launch, or to what its own socket and record named, so after an older `supervisor.db` was
  restored it overlooked the host of a later Restart, and a later host it could not read left the backup's record
  speaking for the session. A row is now moved to the later launch first, and an unreadable one lists the session as
  unknown whatever the row records; source: triage outcome `restart-stops-hidden-working-agent-unasked.md` ("Recognize
  the newer running agent at startup"), plan `restored-backup-keeps-newer-work`.

- 2026-12-26 (R-06A3M): the maintainer confirmed that a tab left as a placeholder at startup can be closed from its
  launch record. Close checks it afresh, so even a record that has since been repaired can establish which terminal to
  end. This revises the 2026-12-24 ruling to refuse the close and name a possible Delete. See the planning answers for
  `close-and-delete-frozen-shell-tabs` and `spec-lore/HISTORY.md`, "Destructive consent".

## The startup reclaim

- 2026-12-26 (R-ZS4XF) After a force-delete a live host may be unknown even if nobody removed a record by hand. The user
  accepted that possibility before the session went away. The same reclaim may end that orphan on a later start. The
  database rollback guarantee stands. See plan `durable-launch-records-and-force-delete`, R-M9NRD.

- undated (R-AVBFC, R-ZS4XF): the maintainer approved the startup reclaim of orphaned terminal hosts, recorded with the
  terminal-host design as the user's decision "Approve startup reclaim", as an exception to the rule against start-up
  sweeps (R-7NVTN); the source gives no date; source: I0021.1
- 2026-11-02 (R-S3JXN): decided, as a logged decision of the change that added the reclaim, that a session or tab counts
  as known by its launch records too, not only by the database; source: I0021.2
- 2026-12-12 (R-ZBTJ4): the rule said the agent-host reclaim runs after the reload "has started a runtime for every
  `agent_host` row". Once the reload recovered unconfirmed launches through their launch records (R-1PMHJ), an
  unconfirmed row whose recovery stayed unresolved got no runtime. The rule now names the rows that get one (a confirmed
  address, or an unconfirmed launch whose own-generation host the reload verified) and says which unadopted hosts the
  reclaim leaves (a tag naming a known session, of any generation, or one that cannot be read, R-45HRB); no change to
  when the reclaim runs; source: plan agent-run-cleanup, PR 02, and its review.

## The orderly stop

- 2026-11-04 (R-32BBS): accepted that extreme cumulative resizes on a quiet terminal can exhaust the host's journal
  without making a checkpoint due, losing terminal history on a later recovery; source: I0262.10

## The old private tmux server

- undated (R-X6Y2C): releases before terminal hosts ran every terminal in a private tmux server per state directory, and
  later releases kept those old terminals running beside terminal hosts; source: I0280.1
- undated (R-VVMEA): the maintainer chose to start anyway when ending the old terminals fails and treat old sessions as
  ended, accepting that a Restart could then start a second agent beside one still running; source: I0281.8
- 2026-12-17 (R-X6Y2C, R-P7ADY, R-YWV5Y, R-V5RB2, R-VVMEA, R-ABT0Q, R-MZK4K, R-FJ0RX, R-VCHS6): the startup step that
  ended the state directory's old private tmux server, swept what its terminals left, converted old-kind rows to
  interrupted with one notice each, and resolved old-terminal warnings at every start was removed with the stored tmux
  kind once the upgrade floor reached v0.39.0, the first release that ran it. The schema 42 upgrade (R-4XKDA) settles
  any row still recorded as a tmux one instead. A tmux.sock or tmux.conf that a failed ending left stays in the state
  directory, unread (R-A9FF3), and a server that survived such a failure is no longer looked for; source: the
  maintainer's planning answers for the `remove-remaining-tmux-remnants` plan.

retired: R-X6Y2C

retired: R-P7ADY

retired: R-YWV5Y

retired: R-V5RB2

retired: R-VVMEA

retired: R-ABT0Q

retired: R-MZK4K

retired: R-FJ0RX

retired: R-VCHS6
