# Nothing tests that an outer Grok Build session takes back its conversation from a nested one

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a Grok started inside a Grok session reports first, Farhelm should switch back to the outer conversation at its next
session start, so that Restart resumes the right one. Every new Grok session is Grok Build 2.x, but the only test of
that switch uses the old Grok type, which can no longer be launched. The switch could stop working unnoticed.

## Details

Bucket: `other`. Missing test coverage; no wrong behavior is established.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-launch-3/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/hook_identity.rs:3616`

R-5JY58 (CONTRACT/harness-grok.md) names grok_parent_corrects_a_child_first_selection as its end-to-end enforcement.
That test drives an old Grok fixture (hook_identity.rs:3610-3622) whose emitter is the grok process itself. R-WCS3E
makes Grok Build 2.x the only Grok for new launches, and there the emitter is the private Node backend below the grok
process (procs/grok.rs:6-7, 40-44). The unit test named beside it,
grok_attributes_the_nested_reporter_and_keeps_its_ancestors, also calls grok_corridor with unified false. The Grok Build
end-to-end module (hook_identity.rs, mod grok_build, around line 3868) covers restart, a new selection, a replaced
backend and record checks, by test name and fixture; its fixture starts no nested Grok. Searching the supervisor's core
tests and this file found no use of the Grok correction notice for a Grok Build launch. Fix: add a Grok Build case with
a nested private backend under the outer one, asserting the correction and its single notice.

Confidence: confirmed for the named tests; the absence elsewhere rests on a text search, not a full read of every test.

Open question that such a test, or a recorded process tree, would help settle: whether the outer backend is an ancestor
of a nested one at all. `ReportPin::judge` (`agent_kind/report_pin.rs`) corrects only when the new emitter is in the
stored pin's recorded ancestors. That holds if Grok Build runs its shell tool below the Node backend, and not if it runs
it from the grok program. Nothing in the repository says which.
