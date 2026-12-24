# No test covers how the transcript passes Shift, gesture starts and pointer moves to table panning

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Panning a wide table with Shift+wheel, and starting a new pan on another table after moving the pointer, could stop
working without any test noticing.

## Details

Bucket: `other`. A coverage gap; the wiring reads correctly.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-transcript-3/f2`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs:57`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

R-PW8TS promises Shift+wheel panning and that a moved pointer or a new gesture ends the old pan. The decisions are
tested only on the bare Pans type (pan.rs: a_shifted_wheel_pans_whoever_turned_it, momentum_stays_with_its_table), which
takes shift, begins and pointer_moved as arguments. The view supplies them: table_wheel passes event.modifiers.shift and
`event.touch_phase == TouchPhase::Started` (view.rs:7677-7683), and the scroller's mouse-move listener calls
pans.pointer_moved (view.rs:9244-9247). The only view-level helper, Harness::swipe (tests/tables.rs:57-66), always sends
Modifiers::none() and the default touch phase, and no table test moves the pointer between two swipes on different
tables. A search of direct_agent/tests.rs, tests/work.rs and tests/tables.rs found no scroll event with Shift and no
touch_phase. Passing false for shift, or removing the pointer_moved call, would therefore fail nothing. The
tests/tables.rs module doc says that which wheel events pan is tested where it is decided, which leaves this wiring
unmentioned. A fix: one view-level test that sends a vertical event with Shift over a wide table and expects a pan, and
one that pans table A, moves the pointer to table B and expects B to pan at once.

Confidence: confirmed by source search; no test was run and no mutation was tried.

Possible cover: none known. R-PW8TS's enforced_by list ends in `review`, which may be meant to cover it.
