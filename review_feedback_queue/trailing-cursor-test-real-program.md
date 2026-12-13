# The Cursor replacement test can start a real vendor program

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

A replacement test can start the installed Cursor program if shell startup changes the search path.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `drift/d3`, log line 24, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/farhelm/tests/e2e/agent_listing_real_stack.rs:691-698,859-882`

TLDR: If Bash startup puts the real Cursor program first, this ordinary integration test can start it instead of the
fake and fail waiting for the fake response.

Details: scripts/record-test-run.py:1172-1180 retains non-FARHELM variables. The test overrides HOME and SHELL only, and
crates/farhelm/tests/e2e/harness.rs:683-712 passes no removals. structured_launches.rs:41-50,237-270 prepends the fake
wrapper directory in .bash_profile. But
crates/farhelm-supervisor/src/service/core/host_launch.rs:112-120,141-169,513-520 keeps BASH_ENV.
service/core.rs:15382-15402 sends the replacement's bare “cursor-agent --model 'user choice'” through bash -c. A
noninteractive startup file prepending an absolute vendor directory can change the order after the login profile.
launch.rs:1640-1661 also places the build directory ahead of the wrapper. Only after execution does the test check the
wrapper's second invocation. Use the quoted absolute private executable as in structured_launches.rs:763-786, retaining
the basename, saved command and argv checks.

Bucket other, maintainer test isolation.

Confidence confirmed conditional on that startup PATH or sibling executable, neither observed. No claim about
credentials, vendor turns or damage. Caveat: the shared helper predates this change, the new plain replacement adds the
exposed invocation.

possible_cover: CONTRACT/session-creation.md:577-586 R-C35HY “Bash honors an inherited `BASH_ENV` startup file and
exported Bash functions” and :599-609 R-HV33S “other programs in the same directory take precedence” concern the
product, not the fixture's choice to rely on PATH. crates/farhelm-supervisor/src/launch/CONTRACT.md:170-185
R-6G6MQ/R-V1J5W and crates/farhelm/tests/e2e/command_shell.rs:81-115 establish startup order. proposed_drop: false.
Source only. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. Preserved. Tip
crates/farhelm-helm/src/sessions.rs:4911-4953,4972-4986 builds the replacement from the explicit with body.
crates/farhelm-proto/src/session_launch.rs:316-324,414-418 gives that command no agent declaration.

R-Z3TQ4 CONTRACT/session-creation.md:438-442 states “YOLO, the agent type and how to resume come only from the user's
explicit declarations.” Thus neither the original Cursor retirement guard nor the staged scenario allowlist in d6
protects this bare executable lookup. structured_launches.rs:245-247 expressly says “Keep both on the fixture's own
executable.” No finding against product launch or GUI consent semantics. Only the conditional test isolation issue is
established.

## Triage note (Grok (old))

The `grok-build` plan (#5306) added retired-agent upgrade and replacement coverage for Grok (old) alongside Cursor.
During triage, check whether the Grok (old) test equivalent has the same gap and widen the outcome if so.
