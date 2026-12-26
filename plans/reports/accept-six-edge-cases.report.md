# Four accepted cases

## What this was about

On December 24 you accepted four cases where a destructive action can do more than someone might expect. The rules now
explain why each is accepted. Nothing changes for users. Two other findings from the original six moved to separate
plans for Ctrl+C and recalled slash commands.

## Things you should know

- If another Farhelm takes over a host while a Delete waits on the supervisor, the new owner gets no warning of the
  pending Delete. The original request still runs with its guards because the user already authorized it.
- If the session restarts while an agent's Stop request waits for approval, Allow stops the new program. The approval
  covers the session's main program and all its terminal tabs. It identifies no particular run. A changed host
  connection still causes refusal.
- When the list shows at least one open tab, Stop, Delete or Replace can close another tab too new to be counted. The
  app can't take input in that tab until it first appears in the list. Stop can skip the question. Delete and Replace
  still ask. When the list showed no tabs, the guard still refuses an open one.
- Uninstall on a remote Mac can delete files on a disk mounted inside Farhelm's program folder when the mount listing is
  ambiguous. Such a mount is extremely unlikely, and refusing every ambiguous line used to let unrelated disks block
  uninstall.

## Open questions and possible follow-ups

Whether an agent's Stop approval should show the session's status and tab count remains a separate feedback item. This
decision covered which run Stop can end. The plan leaves the display unchanged.

The next docs refresh can qualify the guide's statement that the host refuses extra running work, in the session and
settings guides mention that Replace still asks with tabs open, and clarify that the Mac removal plan names a folder as
a whole. The existing guides describe ordinary cases. This plan only changes the rules and review records.

## Pull requests

- [#6735](https://github.com/scode/farhelm/pull/6735/changes) covers Delete after takeover.
- [#6736](https://github.com/scode/farhelm/pull/6736/changes) covers an agent's Stop request after a restart.
- [#6737](https://github.com/scode/farhelm/pull/6737/changes) covers a terminal tab opened too recently to count.
- [#6738](https://github.com/scode/farhelm/pull/6738/changes) covers a mounted disk with an ambiguous name.

## Checks run, reused and skipped

I checked each case against the implementation. I ran `python3 -B scripts/spec-for check` and
`python3 scripts/check-agents-md.py` for rule and heading references, and `git diff --check` and targeted `dprint check`
for formatting. The full archive has older formatting differences, so I checked the appended entries separately and left
old records untouched. No prior runs reused. No runtime tests because the stack changes only rules, their history and
review records.

## Review gate

Opus reviewed each PR. I clarified authorization without a confirmation, why Stop covers a newer run, and how the tab
exception applies with several tabs open. I corrected a stale reference in the separate Stop feedback item. Each spec
review passed, then I verified the archive links locally. Both parts of the full spec review were clean at
`71a96c23f2da`. No in-app wording changed, so the user-facing text review did not apply.

### Landing

#### What else landed

Four plans landed together in this round, this one first. After it come `tests-gui-sessions` (#6729 to #6733),
`stop-first-then-clear` (#6721 to #6723) and `direct-agent-reply-spacing` (#6742). None of them changes the rules that
this plan changes. `stop-first-then-clear` is about stopping one answer of the agent inside a chat. The Stop in this
plan ends the whole session.

Since this plan was started, main had gained the six plans of the round before this one (#6649 to #6720, with gaps), and
a documentation note on the interface toolkit (#6741). It also gained two small fixes in the app: later clicks of a
double-click no longer answer permission requests, forms and approval cards (#6734), and the warning about importing
settings stands at the top of its question (#6739). None of that changes the four cases. The triage records and the
review queue's index conflicted, and I kept both sides.

#### The landing's review

Two reviewers shared the written rules between them and checked this plan against them. One more read all four plans
against each other and against what main gained. They found nothing to fix, and nothing that needs a decision from you.
The landing changed nothing in this plan.

#### What changed in the report

Nothing in the report became untrue. The PRs are no longer drafts.

#### Leftovers

What the report lists still stands, with its reasons: the open question whether an agent's Stop request should show the
session's status and tabs, which stays in the review queue, and the sentences in the docs for the next docs refresh. The
reviewers added nothing to that.

#### Checks

Checks run now, on the four plans of this round together. What lands is the content of commit 9400c79d. Merging gives
the commits new ids. While I was checking, main also gained #6753, which lets agents compare the reference pictures on a
rented machine. It changes only a script and instructions for agents, none of which these plans touch, so I repeated
nothing for it. One run is from an earlier state of the round, ac8ad8e0. Between that and 9400c79d, the landing changed
only the app's code and tests, the text of a rule, the explanation for the size of a rule file, and review records.

On the test worker (Linux on arm64), all on 9400c79d:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6310 passed, and the 19 others
  are ignored by design (run 18a575e1-5731-48df-86de-d769e80c3b43).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 steps in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run d97f13dc-1c22-4980-b852-fe56a8a0df62). Every
  step of the second passed (run 30519fbc-fd9e-468d-a2fd-2eb9a075bbfd).

Also there, the tests for the landing's own fixes to `stop-first-then-clear`, each with its fix taken out: the first
three failed (run 1e309b80-c1d9-48d9-84f6-2416da72fbc0), and so did the fourth (run
c52b9a64-86a8-4f51-9395-65c421114d65). That is what they are for.

On a rented cloud machine (Linux on x86_64):

- On the earlier state, ac8ad8e0: all tests except the app's,
  `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7671 passed, and the 180 others are ignored by design
  (run a8c05a7f-2a1c-4387-ab8b-4712b2ad5bd9). The end-to-end tests are among them, also the one that builds a real
  container image. One of those that passed checked nothing, because it needs zsh and the machine had none.
- A first attempt ended while it was still compiling, probably because the machine ran out of memory (run
  791fe527-2c47-4e20-9c02-3425cf4da603). It says nothing about the tests. The run above was built in smaller steps.

On the development machine, all on 9400c79d:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  4b3115c0-c45c-43af-b5ed-117be385d939).
- `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98 passed (run
  0fdf4a47-e586-45eb-a9d4-6d786d335c7b).
- These passed: `python3 -B scripts/spec-for check` (0 errors, also at each of the round's 13 commits),
  `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) on the changed files names only one file, which main already had unformatted.

Skipped:

- A real screen reader. An unattended run can't judge what one says.
- Trying the changes by hand, on Linux or on a Mac. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- The tests of the installer. The round changes nothing that they cover.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase.
- The project's own on-demand CI. Landing does not require it.
