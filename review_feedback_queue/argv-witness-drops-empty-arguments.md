# End-to-end tests of an agent's command line cannot see a stray empty argument

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Some agents may treat an empty extra argument as an empty first message or a bad option. The end-to-end tests that claim
to compare an agent's exact command line would still pass if Farhelm added one. Tests of the separate steps would
probably catch it first.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-sessions-2/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/structured_launches.rs:838`.

`decode_generation_argv` splits the wrapper's NUL-terminated witness and then applies .filter(|word| !word.is_empty())
(`structured_launches.rs:838`). The filter handles the piece after the final NUL, but it also removes every genuinely
empty argument. The witness itself is faithful: the wrapper prints printf '%s\0' "$@", so an empty argument is present
in the bytes and lost only in the decoder. Every caller of `observed_argv` and `observed_argv_in_state` is affected. The
clearest case is the doc at 1075, which says `launch_saved_cursor` (1011) checks that Farhelm's argument slot 'still
expands to nothing': its `assert_eq` on the full argument list would also pass if the slot became one empty argument.
The exact comparisons in the OpenCode, Guarded Codex and Grok Build retry tests here, and those in
`agent_listing_real_stack.rs` and `github_checkouts.rs`, have the same blind spot.

Cover found: `farhelm_args_expand_at_the_placeholder_per_kind_phase_and_setting`
(`crates/farhelm-supervisor/src/service/core.rs:34178`) pins the argument list exactly when the slot is empty.
`original_bytes_survive_and_values_are_not_rescanned` (`crates/farhelm-proto/src/command_shell.rs:339`) pins that a
command launch's empty slot renders as nothing and an empty argument as ''. What no test found checks is the assembled
path, in the running agent. No product defect is shown.

How to verify: read the decoder; source only, nothing was run.

Fix: strip exactly one trailing NUL and split without the filter, and add a decoder unit test with an empty middle and
an empty last argument. A launch with no arguments prints a single NUL, the same as one empty argument, so print the
argument count too if that case matters.

Reviewer's suggested bucket: other, at the low end. Test-only.

Confidence: confirmed for the decoder; likely for the absence of an assembled-path check elsewhere (searched by text,
not read in full).

Possible cover: none known.
