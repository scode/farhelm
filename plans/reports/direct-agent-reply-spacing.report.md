### What this was about

In the Farhelm chat view in 0.48.0-rc.14, progress replies between tool calls sometimes left their bullet and age on an
empty line above the text. Starting a reply with two newlines reproduced that layout. The original input wasn't
available.

### Things you should know

Farhelm now waits for the first line it will show before drawing a bullet. When the reply is complete and its time is
known, the age appears on that line too. This works as text arrives and when you reopen the conversation.

Only ordinary leading blank lines disappear. Indentation, paragraph breaks, trailing blanks, quoted lines and blank
lines in code stay. A reply made entirely of padding draws nothing but still separates groups of tool calls and counts
as an answer. The recorded conversation is unchanged.

### Open questions and possible follow-ups

None for the fix. The spec review noted an old rule count in the explanation for the transcript spec's size exception.
That explanation already calls for separate summary maintenance. It has no effect on the size check or on replies.

### PRs

- [#6742](https://github.com/scode/farhelm/pull/6742/changes) keeps the bullet and age beside the first visible line.

### Checks run, reused and skipped

- On Linux, `cargo nextest run -p farhelm-gui --lib --release -E 'test(reply_padding_never)'` failed as expected before
  the fix on the first newline (`c71f6ec1-6054-4ef7-960a-aa1ce4c3c39e`).
- All 963 tests passed with `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'`
  (`8069aa44-cdbe-4858-bc2c-fb591597f996`). This covers streaming, replay, grouping, table copy, selection and
  scrolling. I first ran that suite with `--release` (`6fccf45f-0f69-46b1-9962-12762d231260`). The new tests passed but
  293 others failed. GPUI disables the selectors these tests use in release builds. I checked one failure with
  `-E 'test(a_clamp_to_the_exact_bottom)'` in the normal profile (`e103cc4d-9c16-4306-85f3-708005ab49ef`) before running
  the suite there.
- The 14 release transcript benchmarks ran (`a11f912e-62e2-4714-a254-c27dae2b2e86`) and the long comparison of drawing
  visible rows against drawing everything passed (`fbcde245-7596-45c5-91bf-03b56ee13364`). These use
  `--release --run-ignored only` with `test(/rendering::benchmark_/)` and `test(shows_in_nothing_for_long)`.
- Reused the passing `check-gui-goldens.py --scene 'direct-agent-*'` comparison (`bc6921c2-e3d5-46f4-bb3b-1d34c8f04371`)
  from the working tree on `a037856b` with the fix applied. Rendering code is identical to the final revision. Only
  tests and prose changed afterwards.
- GUI Clippy with warnings denied, Rust formatting, dprint, test delay, spec, changelog format and diff checks passed.
  Skipped other suites and live sessions because only reply layout changed and the recorded synthetic input reproduces
  it.

### Review gate

Opus High found no implementation problem. I added the suggested grouping test and gave the bullet fix its own changelog
entry because it affected the previous stable release. The combined PR and whole-plan spec review was clean at
`da0f23e7`. Skipped the wording review because no in-app wording changed.

### Landing

#### What else landed

Four plans landed together in this round, this one last. Before it came `accept-six-edge-cases` (#6735 to #6738),
`tests-gui-sessions` (#6729 to #6733) and `stop-first-then-clear` (#6721 to #6723). The last of these also works on the
chat view and adds a line to the transcript when the host refuses `/clear`. If that line comes in the middle of a reply,
the reply goes on above it as one piece, so its bullet and age stay at its first visible line. Nothing else in it
touches how replies are drawn.

Since this plan was started, main had gained the six plans of the round before this one (#6649 to #6720, with gaps), and
a documentation note on the interface toolkit (#6741). None of that touches how replies are drawn. Only TODO.md
conflicted, and I kept both sides.

#### The landing's review

One reviewer checked this plan against the written rules and read its code and tests for bugs. One more read all four
plans against each other and against what main gained. They found nothing wrong and nothing that needs a decision from
you.

I changed one text: the explanation for the size of the file with the transcript's rules counted 13 rules, and there
are 15. That is the leftover which the report mentions. I checked it myself.

#### What changed in the report

- **The old rule count** is corrected, as described above, so the report's one leftover is gone. The rules' short forms
  are still longer than the project's own limit, which that explanation allows for now.
- The test results in the report are from before the landing's rebase, and the reused comparison of reference pictures
  was made before `stop-first-then-clear` changed the same code. The results below are from after it, reference pictures
  included. I did not repeat the speed measurements.
- The PR is no longer a draft.

#### Leftovers

One, which I left: the short forms of the chat view's rules are still longer than the project's own limit. They were
before this plan, and shortening them is a task of its own that has nothing to do with replies. The file's explanation
says that it waits for that upkeep. It has no effect on the app.

#### Checks

Checks run now, on the four plans of this round together. What lands is the content of commit 9400c79d. Merging gives
the commits new ids. While I was checking, main also gained #6753, which lets agents compare the reference pictures on a
rented machine. While the round was landing came the product council's opinions on earlier plans (#6755) and new buttons
on your plan review page (#6756). They change only scripts, instructions for agents and records, none of which these
plans touch, so I repeated nothing for them. One run is from an earlier state of the round, ac8ad8e0. Between that and
9400c79d, the landing changed only the app's code and tests, the text of a rule, the explanation for the size of a rule
file, and review records.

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
