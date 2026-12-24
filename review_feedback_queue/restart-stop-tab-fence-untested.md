# The tests for ending a restarting session's tabs during shutdown pass without that step

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Farhelm shuts down while a session is restarting, Restart must not bring that session's extra terminals back
connected. The code does this, but the two tests for it would not notice if that step were lost, because shutdown itself
has already disconnected those terminals before the step runs.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`. The untested step is a
backstop.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-hosts-1/l3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/host_relaunches.rs:401`.

R-Z1G1R (`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`, about line 244) says a Restart that puts
the session back, published or restored, after the stop began stops the tab runtimes. That is
`Supervisor::fence_republished_tabs` (`crates/farhelm-supervisor/src/service/core/host_handover.rs:494`), called at
`core.rs:14191` (restore) and `core.rs:14494` (publication). The rule cites
`a_stop_during_a_restart_closes_its_host_tab` and `a_stop_during_a_failed_restart_closes_its_host_tab`, both through
`stop_during_a_restart_closes_its_host_tab` (`host_relaunches.rs:401`). That helper holds the Restart in its window,
runs the whole orderly stop, waits until the tab's status channel closes, and only then releases the Restart. The stop
reaches the tab through `restarting_tabs` (`gather_host_terminals`, same file), so the runtime has already ended. The
Restart then puts the same tab cell back, and the stop has set the flag that makes a re-adoption refuse to install a new
runtime. The closing check, 'no tab runtime came back connected', therefore holds with both fence calls deleted. The
tests do pin the stop's own gather, which is their first claim. The failed variant's stated reason, that the restore
returns the tab cell 'with its own fence', is not tested.

Other coverage: the only unit test calling the fence, `readoption_republication_wakes_a_tab_after_the_restart_window`
(`crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs:3669`), checks its wake when no stop has begun;
`readoption_of_a_tab_obeys_the_cell_and_stop_fences` (3625) checks the re-adoption install, not this function.

How to verify: follow the helper with both fence calls imagined away. What a fix looks like: a unit test that marks the
supervisor as stopping while the restarting session's tab runtime is still connected, as after a gather that timed out
on the session map's lock, then republishes and requires the runtime to end. Source analysis only; nothing was executed.

Consequence if the fence were lost: small as far as the reviewer established. An ordinary stop gathers those tabs
itself, and a second gather runs at the end of the stop (`close_host_terminals`), so the fence matters mainly when the
first gather timed out.

Reviewer's suggested bucket: other, because the shipped code is correct and only test coverage of a backstop is missing.

Confidence: confirmed from source.

Possible cover: R-Z1G1R names these tests; none accepts the gap.
