# At app start a chime plays for remote sessions whose agents stopped while the app was closed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Open Farhelm in the morning with an agent on a remote host that asked its question overnight, and a chime plays a moment
after the window opens, once that host connects, although nothing just happened. With Turn finished on, an agent that
finished while the app was closed chimes the same way. The spec promises that what is already there at startup is
silent.

## Details

Bucket: `other`. A spurious chime at start; no work is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/sounds/owner.rs:119`.

SoundRules records only the UI session's first snapshot silently (`crates/gui/farhelm-gui/src/sounds/rules.rs`,
observe(): 'previous' is None once). That snapshot never waits on a host
(`crates/farhelm-helm/src/ui_channel.rs:221-223`), and desktop startup waits only for this machine's own supervisor to
connect (`crates/farhelm-desktop/src/lib.rs:1674-1735`). For a host not connected yet the helm serves rows from its
durable session cache, 'in every non-connected state and across a helm restart' (`crates/farhelm-helm/src/aggregate.rs`,
comment above `counts_toward_notice`), marked stale (`aggregate.rs:220`). The embedded helm stops with the app, so the
cached status is the previous run's, for example Running. When the host connects, the refreshed row says Waiting or
Idle. The owner builds statuses from every ordered row without looking at row.stale (`owner.rs`, observe()), and the
view number does not move when a row goes from last-known to live, so the rules see Running->Waiting (or Running->Idle)
and ring. A remote host with no recorded identity has no durable cache, so its sessions are absent from the first
snapshot and each one already waiting rings on connect, because an absent session counts as not waiting (`rules.rs`,
events()). Compare R-XZV0T: the ntfy alerts take each host's first successful observation after helm start or reconnect
as the quiet baseline.

The test that claims the rule (`sounds/owner/tests.rs`, `the_start_and_a_reset_record_what_is_there_silently`) puts live
statuses straight into the first snapshot, and no test under sounds/ uses a stale row, although the shared fixture has
.stale().

Verify: read the path above, or write an owner test whose start snapshot holds a stale running row and whose next push
holds the same row live and waiting. Fix: record silently a session's first live status in the UI session, or treat a
stale row's status as unknown history. Whether a reconnect later in the run should also be quiet is a product question:
R-J5VZS speaks only of startup.

Confidence: confirmed from source, not observed in a run. For this machine's own sessions the startup wait is for the
connection, and whether its first listing has landed by the first snapshot was not checked, so no claim is made there.
