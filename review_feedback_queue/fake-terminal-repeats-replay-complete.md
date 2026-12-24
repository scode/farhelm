# The fake terminal can report the end of replay twice, which the real one never does

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing goes wrong for the user today. The app's tests use a stand-in for the terminal connection, and one test exists
to keep it honest. That test misses a difference: the stand-in can announce the end of a session's replayed output twice
or late, which the real connection never does, so an app test could check something that cannot happen.

## Details

Bucket: `other`. A test fake that can differ from the real stream; no GUI test was found that relies on it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-crate-2/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm-client/src/terminal/tests/parity.rs`.

The fake's `replay_complete` (`crates/farhelm-helm-client/src/fake/terminal.rs:307-312`) requires a socket, goes live,
sets `replay_ended` and emits `StreamEvent::ReplayComplete` without checking whether `replay_ended` was already true;
its sibling `replay_idle` does assert that `replay_ended` is false. The real stream emits only if
`catch_up.take().is_some()` (`crates/farhelm-helm-client/src/terminal.rs`, serve loop), so it drops a second or late
marker, and StreamEvent documents ReplayComplete as at most once per attachment and never after ReplayIdle. script() and
`fault_scripts()` in `parity.rs` send at most one marker per attachment, and the module note that lists what is excluded
names timing and the idle bound, not this. A GUI test that calls `replay_complete` after `replay_idle`, or twice, would
exercise an event order production cannot deliver, or miss that production delivers nothing. The late marker itself is
real: `catch_up.rs` has a real-stream test for a marker after ReplayIdle. A repeated marker on one attachment is not
something the current supervisor sends (one send site each in `grid_stream.rs:581` and `direct_stream.rs:240`).

Confidence: high on the code difference (source inspection only), low on present impact; no GUI test was found that
relies on it.

Possible cover: none known.
