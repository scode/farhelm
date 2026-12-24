# A Delete that fails after its process cleanup drops the warning about a running Podman container

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If Podman could not stop a container that a session started, Delete is supposed to say so. When the same Delete then
fails at a later step, the user is told only about that failure. The retry succeeds and says nothing about the
container, so it can keep running unnoticed.

## Details

Bucket: `other`. A missing warning about a container left running, after two coinciding failures. No work is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-teardown-1/l2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: CONTRACT/durability-and-upgrades.md R-XJFA6 is partial cover. It accepts, for 'two
independent rare faults coinciding', that 'a process on any host ... is left untracked', as an exception to 'failing
visibly when cleanup is unconfirmed'. It applies only if an unconfirmed Podman stop and a later Delete failure both
count as rare faults, and it does not speak of dropping a warning already in hand. Triage should decide.

finish_teardown_steps keeps reap_process_tree's Reaped in `reaped` and reads podman_notice() only at teardown.rs:730,
for the success reply. Every error return between the sweep and success drops it: hosts.end (`?` ->
TeardownError::HostShutdown), agent_hosts.end (same), and the final FailClosed return after a failed artifact,
attachment or store step. sweep.rs attaches Reaped to the error only when the sweep itself failed under Refuse (end of
reap_process_tree_with_sweep), so a sweep that succeeded with Podman failures leaves nothing on the later error.
stop_live_agent, by contrast, saves the notice even when the step after its sweep (recording the outcome) fails
(sweep.rs:2187). A retried Delete cannot regenerate the warning: Podman targets are discovered from conmon monitors that
are members of the selected live scopes (R-6X36H), and the first Delete killed and confirmed those scopes. R-WJ1HG
(CONTRACT/process-cleanup.md): "Delete warns in its reply unless it destroys the environment".

Verify by reading; a test would combine a failing podman stop seam with a host end that does not confirm.

Fix: on an error after the sweep, save the notice to the kept session's notifications (notify_podman_cleanup already
does this) or add it to the failure message.

Confidence: confirmed from source; not executed.

Possible cover: none accepts it outright. R-1N89H and R-QV14R (CONTRACT/sessions-delete.md) accept partially removed
state while the row remains and a later Delete can finish; they do not speak of a warning that no later Delete can give.
R-XJFA6 (CONTRACT/durability-and-upgrades.md) accepts, for "two independent rare faults coinciding", that "a process on
any host ... is left untracked", and lists "failing visibly when cleanup is unconfirmed" as excepted. That is partial
cover: it applies only if both failures count as rare faults, and it does not name a warning already in hand being
discarded. R-5CAC5, which bounds it, concerns lasting damage and does not apply.
