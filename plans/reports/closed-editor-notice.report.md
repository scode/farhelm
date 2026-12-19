## What this was about

After a disconnect, Farhelm can put an unconfirmed prompt back in the editor. If the agent then exited, the desktop app
showed the ended status and still said the prompt was back in the editor. There was no editor left on screen. After
reviewing prompt history, you chose to remove that message and keep the draft.

## Things you should know

The message now goes away when the agent exits, you stop it, setup fails or the agent loses its session. A connection
drop or a temporarily disabled pane alone leaves it in place. The draft survives and you can still remove attached
files. Nothing is resent.

If other prompts came back at the same time, you still see how many went into history, why when known, and how many
files need attaching again. That count stops suggesting Up until the editor returns. A new warning naming a dropped
prompt takes priority. The other prompts stay in history.

The editor can disappear before Farhelm has heard which prompts reached the agent. The message disappears immediately,
but Farhelm waits for that answer before calling a prompt dropped.

## Open questions and possible follow-ups

I’d stop here on sharing draft handling. All the ways an agent closes now use the same check. I found no remaining path
where one of those callers could forget to save a draft or remove this notice. Moving more into a shared operation would
obscure the timing difference between closing the editor and deciding what got through.

Replacing all the text in one edit can still leave the notice until the box empties, a prompt or command clears it, or
the agent closes. That’s the accepted limitation. Separately, a warning that names a rejected prompt or one taken back
from the queue can still suggest Up after closure. This change leaves those warnings alone.

## PRs

- [#5751](https://github.com/scode/farhelm/pull/5751/changes) removes the stale editor notice.

## Checks run, reused and skipped

Linux, pinned nextest through the recorder, four slots, no retries. All runs used
`cargo nextest run -p farhelm-gui --lib -E '<selection>'`.

- The existing `test(the_note_over_a_put_back_prompt_goes_with_its_last_chip)` passed on the original code
  (958e4e1f-c399-497d-a59e-5d87ece33c1a).
- Before the fix, `test(an_exit_retires_the_put_back_note_and_keeps_the_draft)` failed because the notice remained after
  the ended status replaced the editor (0539e893-fe0e-45d0-98a3-2a33d8ee67d3).
- All 476 tests matching `test(/^direct_agent::/)` passed after the fix (5a1969d4-b1b2-406f-802c-1326a6eec135). After
  review I strengthened the checks for a temporarily disabled pane and for history when a new warning wins. All 476
  passed again (83ab3aab-a355-4248-80e8-c969137a6c19).

I ran `cargo fmt -p farhelm-gui -- --check`, `cargo clippy -p farhelm-gui --all-targets -- -D warnings` and
`python -B scripts/check-test-sleeps.py` for the Rust changes. For the spec and bookkeeping I ran `dprint check` on the
changed Markdown, `git diff --check HEAD^ HEAD`, `python3 -B scripts/todo-picker.py check`,
`python3 scripts/check-agents-md.py`, `python3 -B scripts/spec-for check` and
`python3 releasing/check-changelog.py format`. All passed with unrelated warnings from the instructions and spec checks.

I reused no earlier checks for the final revision. I skipped the workspace suite and screenshot comparisons because only
the desktop notice changed, the GUI tests check the drawn and accessible text, and no screenshot covers this case.

## Review gate

Opus 5.5 at high effort found no correctness issues. I strengthened the tests as described above, simplified the wording
helper’s input and clarified the comments and changelog context. The whole PR was reviewed clean against the specs at
4d5f1614. Gemini 4 Neon at high effort found no in-app wording issues.

### Landing

#### What else landed

This was the only plan in its round. Since the PR's base, main gained one other plan, clear-retry-late-reply (#5750),
which adds a supervisor test for a late reply to a retried `/clear`, plus bookkeeping: the record of the latest periodic
code review and the review items it queued. None of it touches the desktop app's handling of returned prompts, and the
landing's cross-plan review found no interaction with this plan. The only rebase conflict was in TODO.md, where this
plan and main each removed a different entry; both removals were kept. Otherwise the rebase left the plan's changes
exactly as the executor delivered and tested them.

Two queued review items describe nearby desktop behavior after the agent closes: a prompt taken back from the queue that
may still have reached the agent, and a paste into a closed session. This change leaves both as they were, so both items
still stand.

#### The landing's spec review

It ran, because main had gained code since the PR's base, and was clean. The plan's change to the rule for the
returned-prompt notice (R-A70GF) matches the wording approved in the plan, and the code and new tests agree with it.
Nothing main gained changes a rule or what the plan relies on.

The reviewer noted a few optional items that need nothing now. The desktop agent pane's spec has no history entry
recording your choice to retire the notice when the editor closes while keeping the draft; no rule requires one. The
notes that name a refused prompt or one taken back from the queue can still suggest pressing Up after the agent closes,
which the plan left out of scope and the report already mentions. One small wording issue in the pane's specs predates
this change: "lost its connection" in the rule for how a session closes (R-F20D9) means the agent lost its session, not
that the connection dropped.

#### Fixes the landing made

None.

#### Checks

Checks run now, on the plan's PR rebased onto the latest main, which is the tree that landed:
`python3 -B scripts/spec-for check` (0 errors), `cargo fmt -p farhelm-gui -- --check`, `dprint check` on the changed
Markdown, `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
`python3 scripts/check-agents-md.py`, `python -B scripts/check-test-sleeps.py` (no unexplained delays) and
`git diff --check` on the PR's changes. All passed. After the merge, the landing confirmed that main matches the tested
tree apart from the queue's own files.

Reused: the executor's recorder runs of `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'` (runs
5a1969d4-b1b2-406f-802c-1326a6eec135 and 83ab3aab-a355-4248-80e8-c969137a6c19, 476 passed each) and its
`cargo clippy -p farhelm-gui --all-targets -- -D warnings`. The later test run and the clippy run covered the PR as
delivered (`4d5f1614`); the earlier run preceded the executor's review edits. Since then main gained only the supervisor
test from clear-retry-late-reply and bookkeeping, none of which the desktop app builds or depends on, and the rebase
left the PR's own code identical, so the tested code is the code that landed.

Skipped: broader suites and screenshot comparisons, for the executor's reason: only the desktop notice changed, the
desktop tests check its drawn and accessible text, and no screenshot covers this case.
