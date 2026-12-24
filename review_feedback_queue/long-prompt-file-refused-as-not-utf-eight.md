# A prompt file over 64 KiB with non-ASCII text can be refused as "not UTF-8" instead of too long

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An agent passes a valid UTF-8 message file that is larger than the 64 KiB limit. If the cut-off point happens to fall in
the middle of a non-ASCII character, Farhelm says the file is not valid UTF-8, which is false and sends the caller to
fix the wrong thing.

## Details

Bucket: `other`. The request is refused either way and nothing is lost; only the stated reason is wrong.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `cli-1/f1`, `cli-3/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Not filtered: FILTER.md's rare-diagnostics filter needs a rare trigger (a timing window, a
crash, or input the shipped clients never send), and an over-long prompt file is ordinary CLI input.

Location: `crates/farhelm/src/main.rs:1264`

`read_initial_prompt` (`crates/farhelm/src/main.rs:1255-1268`) wraps the reader in take(`TEMPLATE_FIELDS_CAP` + 1) at
line 1264 and calls `read_to_string` on it. When the limit falls inside a multi-byte sequence, `read_to_string` fails on
the truncated tail and line 1266 reports 'cannot read a UTF-8 prompt: ...' before `parse_initial_prompt` runs.
`read_agent_prompt` uses the same reader.

Verify by source: Take ends the stream at the limit and `read_to_string` validates everything it read.

Fix: read bytes, check the length against the cap, then convert to UTF-8.

The size wording the caller should have received is in `check_initial_prompt`: 'must fit within the 64 KiB launch
budget' (`crates/farhelm-proto/src/launcher.rs:543-546`). The defect applies to `--prompt-file` and `-` on create,
spawn, template create and edit, and prompt. `TEMPLATE_FIELDS_CAP` + 1 is 65537 bytes, which is not a multiple of 2, 3
or 4, so a file made only of two-, three- or four-byte characters hits it whenever it is over the cap. Mixed text hits
it depending on where the cut falls.

Test gap: `initial_prompt_flags_refuse_controls_conflicts_and_oversized_files` and
`prompt_refuses_invalid_literal_and_file_contents_before_dialing` (`crates/farhelm/tests/agent_cli.rs`) build the
oversized file from ASCII `x` only. R-HTJXG (`CONTRACT/agent-cli-launch.md`) says 'The CLI reads at most one launch
budget of UTF-8 text.' A file of 21,846 three-byte characters reproduces the case.

Confidence: confirmed by source, not executed.
