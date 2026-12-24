# Farhelm can refuse to open while the background process it just started is still cleaning up

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Farhelm starts its background process and that process is still tidying up old files (a large leftover repository
cache, say), Farhelm can give up after about 15 seconds and refuse to open, although everything is fine and it meant to
wait longer. Opening it again later normally works.

## Details

Bucket: `other`. One launch is refused although everything is healthy, and a later launch normally works. It would be
`high` if cleanups over 15 seconds turned out to be common, which was not measured.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `desktop-1/f3`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-CDH7S describes this same window but covers only the supervisor of an earlier launch.
FILTER.md's rare-glitch filter was not applied: a slow cleanup is none of the rare triggers it lists.

Location: `crates/farhelm-desktop/src/lib.rs:1532`

`await_managed_supervisor_serving` (`crates/farhelm-desktop/src/lib.rs:1510-1543`) promises to wait
`MANAGED_SUPERVISOR_SERVING_WAIT` (`STATE_DIR_CLAIM_WAIT` + 15 s, `lib.rs:1485-1486`) for the child it spawned. Its
`if answered? {` returns any probe error at once while the child is alive. The probe is `discover_local_supervisor`,
whose hello is bounded by `PROBE_TIMEOUT`, 15 s (`crates/farhelm-helm/src/provisioning/backend.rs:21`, 2877-2895), and a
timed-out hello is not positive absence. The supervisor binds its socket
(`crates/farhelm-supervisor/src/service/core.rs:8875`) and only then runs the launch-folder sweep, the repository-cache
sweep with its recursive removals, attachment reconciliation and trash recovery before its accept loop. A client
connecting in that window gets no hello. So sweeps longer than 15 s make the first probe after the bind fail and the
launch refuse. The app's own docs know the window: `plan_local_supervisor` (`lib.rs:934-942`) and R-CDH7S describe it,
and `await_own_supervisor_answering` (`lib.rs:1003-1034`) treats a probe error there as not answering yet. Only this
wait does not. The supervisor keeps running, so a later launch normally goes through that tolerant path and opens. The
three `waiting_for_the_managed_supervisor` tests (`lib.rs:3346`, 3373, 3397) only ever let the probe return true or
false, never an error, so none covers this.

Fix: keep polling on a probe error until the deadline, bound each probe by the time left, and report the last error if
the wait runs out.

Confidence: confirmed for the control flow; likely for how often a sweep passes 15 s, which was not measured.

Possible cover: none; R-CDH7S covers only the supervisor of an earlier launch.
