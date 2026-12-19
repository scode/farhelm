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

### Landing

#### What else landed

Two other plans were stacked after this one in the same round, to land right after it: two-prompt-retractions (#5741),
which adds supervisor tests for taking back two queued prompts across a lost connection, and restart-helper-checks
(#5743), which adds supervisor tests for a replacement that starts late after a failed Restart. Neither changes product
code, and neither touches the desktop's prompt editor or the spec wording this plan edited, so the landing's cross-plan
review found no interaction. Since this plan's base, main had gained only queue bookkeeping. The only rebase conflict
was in TODO.md, where each plan removed its own entry; all removals were kept.

#### The landing's spec review

It ran, because the round had three plans, and was clean. The reviewer confirmed that the two wording changes the plan
was approved with (when Enter may run Farhelm's `/clear`, and what a kept draft remembers) went in word for word. It
also reviewed one sentence the plan did not list, in the spec's internal description of the slash-command menu: pressing
Up into prompt history now closes the menu even when it was hidden because the pane was too small, and remembers which
command was highlighted together with the draft that history browsing put aside. That sentence describes the behavior
the plan asked for and needs no decision from you. Typing Farhelm's own `/clear` and pressing Enter still runs it as
before. The fix only stops a pick the user made on the agent's `/clear` from being forgotten.

It noted, for the record only, that the plan said no release note was needed while the PR adds a changelog entry. Every
fix adds one, so the entry is correct; the release curation can drop it if it is too small to mention.

#### Fixes the landing made

None. Separately, the cross-plan review noticed that the effort brief for prompt management in directly integrated
agents still lists this plan's work (keeping the agent's `/clear` selected across prompt history) as its next step, and
cites the review finding this plan resolved and removed from the queue. The brief is updated at the effort's own review,
so the landing left it alone; expect to mark that step done there.

Nothing in the executor's report was made untrue.

#### Checks

Checks run now, on the round's three plans (hidden-clear-history, two-prompt-retractions and restart-helper-checks),
each rebased onto the latest main and stacked in that order. Each plan lands from its place in that stack, and after
each merge the landing confirmed that main matches the tested tree up to that plan, apart from queue bookkeeping:

- `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all -- --check`, `dprint check` on the changed Markdown
  files, `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 scripts/check-agents-md.py` (one unrelated warning about an old citation in the triage archive) and
  `python -B scripts/check-test-sleeps.py` (319 delays inspected, none lacking a rationale).
- On the test worker (arm64 Linux): `cargo clippy -p farhelm-gui -p farhelm-supervisor --all-targets -- -D warnings`,
  clean. Then, through the recorder, `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'`
  (0ddeb358-c797-4e73-bc44-244f27ce1d23, 472 passed), the desktop's tests for the prompt editor of directly integrated
  agents, and
  `cargo nextest run -p farhelm-supervisor --lib -E 'test(/^direct_agent::/) | test(checks_again_after_the_starter_ends) | test(failed_restart) | test(failed_relaunch) | test(failed_replacement) | test(pending_restart_cleanup) | test(host_restart::)'`
  (25ba9db0-df69-4465-9b19-94d55b6fd929, 270 passed), the supervisor's tests for directly integrated agents and for a
  failed Restart. Every new test from the three plans ran and passed. nextest's skipped count is only the tests the
  filters excluded; none skipped itself at runtime.

Reused: the executors' `git diff --check` runs, since the rebase left each plan's own diff unchanged. Their test, Clippy
and formatting runs are superseded by the reruns above.

Skipped: other crates' tests and the end-to-end suites, since the three plans change only the desktop's prompt editor
and add supervisor tests, with no saved format, wire message or interface changed; screenshot comparisons, since no
layout changed; and macOS, which an unattended landing cannot reach, while the change is platform-independent editor
logic and Linux-only or portable supervisor tests.
