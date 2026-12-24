# Two spec rules disagree on whether a live agent terminal with a missing socket file is gone

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If something other than Farhelm deletes the small socket file of a running agent's terminal, the next restart of
Farhelm's background service lists the agent as ended although it still runs. Farhelm's rules call such a deletion
unsupported, so the behavior is accepted. But two of its rules disagree about what should happen, and a reader cannot
tell which one is meant.

## Details

Bucket: `other`. A contradiction between two spec rules. The behavior behind it needs an unsupported outside deletion,
so its consequence does not count toward the bucket.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-hosts-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The behavior itself is covered: CONTRACT/terminal-core.md R-EQ4P1 puts 'removing its
socket' 'outside every Farhelm guarantee' and says not to add code to recover from it, and an outside deletion is the
only known route. What remains, and is not covered, is that two spec rules contradict each other about this case.

R-HQRVS (crates/farhelm-supervisor/src/hosts/CONTRACT.md) says a socket is never judged gone while a live process of the
user names it. R-HR1TV (crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md) says a row's host is
absent when 'its named socket is unserved or missing'. The code follows R-HR1TV; neither detail section reconciles them.

HostRegistry::scan classifies only entries it lists (hosts/registry.rs:716-762), so by_name returns None for a host
whose socket file is missing, and by_named_socket returns RowHost::Absent on NotFound with no process search
(service/core/host_handover.rs:1259-1260). The reload then proposes ObservedExit for a row last known Running or
StopRequested. The client judges the same situation the other way (hosts/client.rs:1352-1377), and socket_process
documents this very case (hosts/process.rs:198-201).

Consequence, from source: Restart settles the launch record through the client, finds the process and refuses, so no
second agent starts while the record exists; Delete can still end it. host_may_remain (host_handover.rs:1146-1171)
answers false on the same missing file, so the startup sweep can release the claim of a session still preparing its
checkout. The sweep removes only the private directory named .\<repo>:claimed-\<session>-\<generation> under Farhelm's
reserved spare folder (spare_checkouts.rs:518-575, 113-120), a clone Farhelm made itself, whose entries the launch moves
into the session's folder before the agent starts (spare_take.rs, take_with_rename). Losing it can fail that session's
setup; it does not touch the session's own folder or the user's work.

Routes checked: every supervisor removal re-judges (registry.rs:334-368); a supervisor without the state directory's
lock scans and ends nothing (host_handover.rs:709-721, core.rs:7756); the stop command unlinks only after a confirmed
stop; the remote uninstall's own rm of socket files runs only after that command exits 0
(farhelm-helm/src/provisioning/backend.rs stop, provisioning/macos.rs). No shipped route to a live host with a missing
socket file was found; an outside deletion is the only known one.

Verify: with a live host for a Running row, unlink its socket, reload, and read the row's outcome. Fix, if wanted:
reword R-HR1TV or R-HQRVS so one of them states the missing-file case; R-EQ4P1 says not to add code for it.

Confidence: confirmed for the code path and the conflicting rule texts (source only, nothing run).

Possible cover: R-EQ4P1 (CONTRACT/terminal-core.md) accepts the behavior: 'Talking to a terminal host or an agent host,
signalling it or removing its socket is outside every Farhelm guarantee, including cleanup on Stop, Restart, Delete and
tab close. Do not add code or complexity to detect, track, clean up after, or recover from that.' It says that this
holds for the user by hand or a program running in a session, and does not name a deletion by another program outside a
session. It does not cover the contradiction. R-70EK9 covers the stop command.

What would move this to `highest`: a shipped or ordinary route that leaves a live terminal host without its socket file.
