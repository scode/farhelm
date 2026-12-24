# Both tests cited for 'an unfinished paste writes nothing' cancel before the input is handled

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. The two tests that are meant to prove that a half-sent paste never reaches the program
would still pass if that protection were removed.

## Details

Bucket: `other`. Test strength only; two tests the rule does not cite do exercise the behavior.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-hosts-terminal-3/f3`. Source and contract analysis only, unless the text says
otherwise.

a_paste_whose_last_part_never_arrives_writes_nothing (tests.rs:1091) creates HostAttach (which spawns the pump), sends
two parts and drops the attachment with no await in between. The same holds for the paste half of
a_takeover_writes_nothing_of_a_half_collected_paste: both HostAttach::new calls, the 'old' part and
drop(old.cancel.take()) all happen before the first await. farhelm_testtrace::test builds a current-thread runtime by
default (crates/farhelm-testtrace-macros/src/lib.rs:252), so the old pump is first polled only after its cancel was
sent, and Pump::run (crates/farhelm-supervisor/src/service/grid_stream.rs, biased select with cancelled first) stops
without looking at its queue. If collect_paste queued every part at once instead of collecting them, nothing would be
written here either, and both tests would pass. broken_input_is_refused has the same weakness in its last assertion.

The behavior itself is right by reading, and two tests the rule does not cite do exercise it:
a_paste_past_the_backlog_writes_nothing (its docstring says it fences the pump for exactly this reason) and
answers_and_other_input_never_land_inside_a_paste (the first DA1 answer must arrive alone after a part was sent).

Verify: read the tests for an await between send_input and the drop.

Fix: send a one-off through the pump and wait for it, as the backlog test does, before dropping; and cite the two tests
that work.

Confidence: confirmed by source reading, not executed or mutated.

Possible cover: none known.
