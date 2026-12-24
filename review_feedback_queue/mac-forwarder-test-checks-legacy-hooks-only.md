# The test that Mac sessions get the stable launcher checks only the legacy hook path

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac, every session must be given the app's stable `farhelm` launcher for its conversation reporting, because the
numbered version folder it started from can be removed by a later update. The automated check that claims to guarantee
this does not look at how new sessions are actually started. A mistake there would silently stop running sessions from
reporting their conversation after an update, which can cost them Restart, and no unit test found would notice.

## Details

Bucket: `other`. Test gap; the shipped line is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-7/f2`. Source and contract analysis only, unless the text says
otherwise.

`a_supervisor_in_the_versioned_layout_hands_sessions_the_forwarder`
(crates/farhelm-supervisor/src/service/core.rs:29049) says it is "Pinned on the values sessions actually receive: the
hook command line, a reporter variable, ...". For both of those it calls `sup.with_hook_argv` (29077, 29090), a
test-only function (15899) that runs the legacy injection used only for sessions from before launch kinds. Every newer
launch goes through `Supervisor::with_farhelm_args` (15922, called from `prepare_launch` at 16098), which passes
`self.session_farhelm_exe_str` on its own line, 15941. Changing 15941 to the supervisor's own program leaves this test
green. Its sibling outside the layout (29242) has the same shape. The other tests do not close the gap:
`farhelm_args_expand_at_the_placeholder_per_kind_phase_and_setting` (34178) passes a literal path to the pure function;
`a_claude_create_carries_the_hook_flags_into_its_launch_spec` does drive a real create and reads the launch spec, but
outside the layout, where the forwarder and the supervisor's program are the same path; tests/persistent_hooks.rs covers
only the Grok hook file (16356). The test is cited as enforcement of R-ND8DR
(crates/farhelm-supervisor/src/installation/CONTRACT.md). It is also cited for the tab rule R-KEMQY
(crates/farhelm-supervisor/src/launch/CONTRACT.md), which it does not exercise; the tab test at 29173 does. Verify:
change the argument at 15941 in a scratch copy and see which tests fail. Fix: create a Claude and a Goose session with a
supervisor in the layout and assert on the published launch spec, as the Claude wiring test does outside it.

Confidence: confirmed by source for what the named tests call. The absence of another covering test comes from a search
of every use of these functions, not from a mutation run.
