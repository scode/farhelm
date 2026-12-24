# The test that default launches add no options would miss a permission bypass

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The end-to-end test meant to show that an agent started with default choices gets no extra options would still pass if
Farhelm started Claude or Antigravity with all permission checks switched off. No product bug is shown; the safety net
has a hole.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-sessions-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/structured_launches.rs:1112`.

`structured_launches_forward_to_ready_processes_and_survive_a_fresh_generation` (line 1078) launches Codex, Claude,
Muse, Grok Build and Antigravity with model, effort and permissions all None and asserts that argv contains none of
`--model`, `--effort`, `--yolo`, `--force`, `--always-approve` or a `model_reasoning_effort` word (lines 1112-1115,
'default selections must omit structured flags'). The same file's `assert_forwarded` names the flags that would matter:
Claude and Antigravity YOLO is `--dangerously-skip-permissions` (line 962), Codex's model flag is `-m` (line 862),
Muse's effort flag is `--reasoning-effort` (line 907). None of the three is in the deny list, so for Claude and
Antigravity the permission half cannot fail. The command is composed by the test's own FakeHarness::invocation, so the
regression this would miss is one in what the supervisor adds when it expands `{farhelm_args}` or rewrites argv. Verify
by comparing the matches! list with `assert_forwarded`.

Fix: add the three spellings, or derive the forbidden set per harness from the table `assert_forwarded` uses.

Reviewer's suggested bucket: other; test coverage only, no user-visible defect established.

Confidence: confirmed (source reading; not executed).

Possible cover: none known.
