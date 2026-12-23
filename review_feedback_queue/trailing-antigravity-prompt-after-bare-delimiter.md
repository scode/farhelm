# Antigravity's initial prompt option lands behind a bare -- in Custom flags

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

If the user's Custom flags for Antigravity contain a bare --, and the session is started with an initial prompt,
Antigravity is handed Farhelm's prompt option as plain text after the --. The session does not start on the requested
message in the documented way.

## Details

Bucket: `other`. The prompt can be typed again. How `agy` treats the option there is unverified. The approved
`helm-hosts-and-launch-gaps` plan report told the maintainer about this and recommended leaving it until someone runs
into it.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `helm-config/f1`

An Antigravity session with a bare -- in Custom flags still gets its initial prompt option after the --, so the first
message is not submitted as asked

Location: `crates/farhelm-supervisor/src/service/core.rs:16113` (findings log line 15).

Commit: a1c0e09cad9042d75a28431dcb1b3b153572c6d4 (incomplete fix; the prompt placement itself predates it).

Details: The commit puts trust words, the conversation selector and {farhelm_args} before the user's -- because
everything after it is read as operands (crates/farhelm-helm/src/launches.rs, custom_positional_tail; R-72T7N in
crates/farhelm-helm/src/launches/INTERNALS.md). prepare_launch then appends LaunchHarness::initial_prompt_arguments at
the very end of argv (crates/farhelm-supervisor/src/service/core.rs:16113). For Antigravity that is an option,
--prompt-interactive=\<text> (crates/farhelm-proto/src/launch.rs, initial_prompt_arguments), so it lands behind the --.
validate_initial_prompt (crates/farhelm-proto/src/session_launch.rs) checks only the harness, so it admits the
combination. R-Q3RE3 says initial prompts work for fresh and named starts and R-DN4FH describes the option; neither has
a -- exception. R-72T7N says 'The supervisor appends it last (R-Y27QW)', which states the placement but not that it
defeats the Antigravity option, and accepts nothing. For Claude, Codex, Muse, OMP and Grok Build the prompt is '--
\<text>', so after a user's -- the second -- is itself an operand.

What the contracts record: CONTRACT/harness-antigravity.md has no statement about words after --. The only live
Antigravity case with a -- (crates/farhelm/tests/e2e/real_agent_capture/drift/permission_modes.rs, delimited_custom)
ends its Custom words in -- with nothing behind it and passes no initial prompt, so it does not cover this. 'agy ends
its options at --' is asserted in R-72T7N and in that file's comments, with no recorded observation.

Exactly what stays unverified: that agy treats --prompt-interactive=\<text> after a -- as an operand rather than as an
option.

Verify: compose an Antigravity Custom launch with flags ending in -- and an initial prompt, and inspect the final argv
in a prepare_launch unit test; then check agy's own handling.

Fix: insert the prompt arguments before the Custom tail for Antigravity (the supervisor has the selection), or refuse an
initial prompt with a -- in Custom flags.

Suggested bucket: other. It needs two uncommon choices together, and nothing is lost: the prompt can be typed again.
Confidence: likely; the placement is confirmed from source, agy's handling is not.

possible_cover: none known.

proposed_drop: none.
