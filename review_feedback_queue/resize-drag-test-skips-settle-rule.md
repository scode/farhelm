# The resize-drag test cited for the settle rule passes without it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. The test meant to prove that dragging a window's edge resends the scrollback once, not
at every step, would probably still pass if that protection were removed.

## Details

Bucket: `other`. Test strength only; the behavior looks right by reading.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-hosts-terminal-3/f2`. Source and contract analysis only, unless the text says
otherwise.

a_resize_drag_resets_history_once_it_settles resizes eight times and between steps waits only for sized()
(tests.rs:264), i.e. for the runtime's status, never for the sender to observe the step. Cycles are at least
MIN_CYCLE_INTERVAL (8 ms) apart (crates/farhelm-supervisor/src/service/grid_stream.rs:235, 691), and the in-process
stand-in host answers a resize without delay, so on a quiet machine the drag is over within a cycle or two. With
RELAYOUT_SETTLE removed the sender would reset once per cycle it ran, so one or two resets, still below the assertion's
limit of 4 (steps / 2). The test therefore measures cycle coalescing. Its sibling
a_resize_drag_during_a_long_catch_up_resets_once_it_settles (tests.rs:421) does wait for a frame at every width and so
does exercise the rule. R-7MX1P (crates/farhelm-supervisor/src/grid/CONTRACT.md) cites the weak one in enforced_by, not
the sibling.

Verify: reason with RELAYOUT_SETTLE = 0 through cycle().

Fix: wait for a frame of each step's width as the sibling does, and cite the sibling too.

Confidence: likely. The unverified premise is how long the stand-in host takes per resize on a quiet machine (not
measured).

Possible cover: none known.
