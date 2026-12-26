## What this was about

If an agent tried to set a model on a template that runs a command, Farhelm refused and told it to delete and recreate
the template. The listing tells the agent that a command is set but omits its text. Even with approval to delete, the
agent might have no way to put the command or its resume command back.

## Things you should know

As requested, both the refusal and the agent instructions now point to editing the existing template in Templates. The
refusal still happens before approval and leaves the saved commands alone. A new template with conflicting settings used
to get the same advice. There's no saved copy to edit in that case, so the message explains which flags to omit for each
kind of launch.

## Open questions and possible follow-ups

None. Agents can still request deletion with approval. The decision concerned the advice, and left permissions alone.

## PRs

- [#6883](https://github.com/scode/farhelm/pull/6883/changes) preserves hidden commands by pointing to an in-place edit.

## Checks run, reused and skipped

On Linux x86_64, through the test recorder with four slots and no retries, ran
`cargo nextest run --locked -p farhelm -p farhelm-helm --lib --bin farhelm -E 'test(/agent_instructions::|template/)'`
for the manual, template writes, hidden commands and refusal paths. All 101 passed on 4ecfd330 (run
`6ab1ec46-8903-4fbc-8f8b-fd429cebf618`). After review, all 101 passed again on b7814bb2 (run
`46464407-bea8-4f43-bc93-d157d91b86d2`). Neither run reported a runtime skip. The final wording passed the same 101
tests (run `2b8e32e7-7178-44fe-aaca-07022b72d6b3`, no runtime skips). The tested revision f298667d has the same tree as
PR head 458a5d78.

Checked Rust formatting, whitespace, test delays, agent instructions, changelog format and spec structure (385 warnings,
zero errors). Checked Markdown formatting on the changed files, limiting the archive check to the new entry because
older frozen entries fail formatting. Reused the tests after adding the PR link, which only changed the archive. Skipped
the full suite, live agents and manual CI because the change only affects guidance and the selected tests exercise both
paths.

## Review gate

Opus High reviewed the change. I clarified both ways to fix a new template, restored the warning about copying commands
and the separate explanation of retired templates, and tightened the tests. Spec review deferred to landing (#6855). The
work follows the approved plan, so the landing monitor will run the full spec review once on the rebased change.

Gemini 4 Neon High reviewed the wording through Antigravity. Both suggestions are in the PR. The refusal names both ways
a template can change and includes `--prompt-file` among the conflicting flags on creation.
