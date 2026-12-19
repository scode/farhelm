## What this was about

Farhelm and an agent can both offer `/clear`. If you highlighted the agent’s command with the arrow keys, shrank the
pane until the menu disappeared, then pressed Up and Down to browse prompt history, Enter could start a new conversation
and discard queued prompts.

The agreed behavior was to remember the highlight even when the menu ran out of room. Enter now asks you to choose
again. It sends neither command and keeps the draft, attachments and queue intact.

## Things you should know

The same protection applies if you remove an attachment while browsing and then switch away and back. The draft returns
with the remaining attachments. The choice stays with that draft throughout the walk. Typing Farhelm’s `/clear` normally
or explicitly dismissing the menu still works as before.

## Open questions and possible follow-ups

I recommend stopping here. The choice was lost on the way into history. Once saved there, both ways back already had
what they needed to recover the draft. I found no other lost draft or stale notice on these paths. The separate notice
after an agent exits was outside this investigation.

## PRs

- [#5742](https://github.com/scode/farhelm/pull/5742/changes) preserves the hidden command choice across prompt history.

## Checks run, reused and skipped

- Before the fix, `cargo nextest run -p farhelm-gui --lib -E 'test(hidden_clear_history)'` reproduced the unwanted
  new-conversation request in both cases (run `6a3678b4-d826-40d8-bdc8-9c8964f40a12`).
- To cover the two regressions and related editor behavior,
  `cargo nextest run -p farhelm-gui --lib -E 'test(direct_agent::tests::)'` passed all 435 selected tests before and
  after the save refinement (runs `0ecd105b-4833-4892-8c5b-5625ec5a43c4` and `25b81490-02f1-47c3-8591-d56a4c742919`). No
  earlier results reused.
- `cargo fmt -p farhelm-gui --check`, `dprint check` on changed Markdown, `git diff --check`,
  `python3 releasing/check-changelog.py format`, `python -B scripts/check-test-sleeps.py`,
  `python3 scripts/check-agents-md.py` and `python3 -B scripts/spec-for check --warnings --diff` passed for formatting,
  test delays and repository consistency. Existing archive and spec routing warnings remain.
- Skipped screenshot comparisons and broader runtime suites because only the prompt editor’s in-memory choice changed.
  No layout or host behavior changed.

## Review gate

Opus 5.5 reviewed the fix. I refreshed the saved choice when history closes the menu so a changed default also survives
reopening, clarified the comments and linked the tests from the spec. The combined PR and whole-stack spec review was
clean at `d8939653fe66`. No in-app wording changed, so the wording review did not apply.
