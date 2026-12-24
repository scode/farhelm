# The nested-Codex check during a pending clear cannot fail

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After a user clears a Codex conversation, Farhelm briefly waits to learn whether the new one can be resumed. A second
Codex started inside the first must not take the session over during that wait, or Restart could later bring back the
wrong conversation. The test step that covers this moment would pass even if a nested one could take over.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-agents-2/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/codex_identity.rs:1181`.

In `nested_native_codex_reports_cannot_replace_the_foreground_conversation`, after clear-pending the test runs
nested-ephemeral (`codex_identity.rs:1186`) and then checks only (1) that the child's id differs from B's, (2)
`assert_nested_hook_reached_supervisor`, which accepts either an acked or a refused verdict, and (3) that the offer is
NotCaptured. The offer is NotCaptured both when B stays pending and when a fileless child has replaced it.
`durable_binding` is not compared across the step, although the other nested steps compare it. The stimulus is also
blunt: the fixture's ephemeral child reports source 'startup' with `transcript_path` null
(`crates/farhelm-fixtures/src/fake_agent/codex_conversation.rs`, nested() and ephemeral()), and
`report_codex_conversation` (`crates/farhelm-supervisor/src/service/core/vendor/codex.rs`) refuses any non-clear
SessionStart with no persisted record after the pin check, so this report is refused whether or not the pin works. The
two shapes that could displace a pending binding, a child with a valid record and a fileless clear, run only while A is
already bound (nested-shell-persisted, nested-shell-fileless, nested-shell-native). The product judges the pin before it
looks at the binding, so shipped behavior is correct by source.

Fix: while B is pending, run nested-shell-fileless and nested-shell-persisted, require a refused verdict naming the
pinned process, and compare `durable_binding` before and after.

Reviewer's suggested bucket: other (test gap; no shipped defect).

Confidence: confirmed from source.

Possible cover: partial only. The supervisor test `codex_pin_blocks_rivals_and_releases_only_outside_a_dead_chain`
(`crates/farhelm-supervisor/src/service/core.rs:23880`) sends a rival with a valid record and compares binding and pin,
but over a ready binding, never a pending one. `codex_pin_ancestor_correction_is_verified_and_notified_once`
(`core.rs:23599`) covers corrections, also from a ready binding. The rest of `codex_identity.rs` (1314-1764) has no
nested step after a clear, and a search of `hook_identity.rs` for Codex shows only a launch-flag test and one pin read,
no nested Codex case. The ungated compact at line 1458 of the same test function is a different step and a different
defect.
