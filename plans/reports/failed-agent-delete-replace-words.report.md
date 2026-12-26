# Delete and Replace after an agent fails

## What this was about

When Farhelm kept a failed Antigravity (Farhelm) session, the error could say cleanup was unconfirmed while Delete and
Replace said the agent “has ended”. The prompts now say the agent failed and explain what you lose. Delete discards the
session. Replace discards any conversation the session could resume.

## Things you should know

This includes bulk actions and Replace with… in the session launcher. Only the wording changed. When Farhelm still
considers the agent potentially running, it still warns that the action will kill it. Open tabs still get their own
warning. The same safeguards apply if the session changes while a question is open.

## Open questions and possible follow-ups

None.

## Pull requests

- [#6746](https://github.com/scode/farhelm/pull/6746/changes) Correct the failed-agent warnings.

## Checks run, reused and skipped

- On Linux, the recorder ran `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/session_list::/)'` to exercise
  the prompts and consent checks. All 884 selected tests passed, including the tabbed launcher and both bulk cases (run
  `afb72e93-b8cc-4641-a23e-fb21bba0970b`). Reused the result from `96537ac2b452` (empty working copy `ffe84daa0e68`)
  because only wrapping, a comment and the spec changed afterwards.
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` and `python3 -B scripts/check-gui-lints.py` passed
  for the GUI and its lint rules. The test-delay check (`python -B scripts/check-test-sleeps.py`) timed out twice under
  load, then passed with the pinned parsers on Python 3.12. All 337 delays had a rationale.
- `cargo fmt --all --check`, `dprint check` on the spec and TODO, `python3 -B scripts/spec-for check` and
  `python3 releasing/check-changelog.py format` passed. The later comment edit also passed rustfmt.
- Skipped broader suites and screenshot comparisons because only confirmation text changed, with no layout or captured
  scene changes.

## Review gate

Opus at high effort found a stale comment and two formatting issues, all fixed. The combined PR and stack spec review
found the summary still allowed the old claim. Updated the summary alongside the planned detail and verified locally
that no warnings or review scope changed. Gemini 4 Neon at high effort found no wording issues.

### Landing

#### What else landed

Six plans landed together in this round, this one last. The others are `direct-agent-usage` (the context reading beside
the prompt, #6749); `form-multiline-defaults` (line breaks in suggested answers, #6745);
`provisioning-tests-need-binary` (the tests that install a host, #6750); `dim-blocked-question-actions` (the dimmed
buttons of a question form, #6748); `file-link-refusal-advice` (the advice after a refused click on a file, #6747).

Since this plan was started, main had gained the plans of the round before this one (#6721 to #6723, #6729 to #6733,
#6735 to #6738 and #6742), a few plans from before that (#6698 to #6703 and #6720), a script that lets agents compare
the reference pictures on a rented machine (#6753), the product council's opinions (#6755), and changes to TODOs, plans,
rules' texts and the planning tools (#6751, #6754, #6756, #6757, #6759 and #6760). None of that changes what Delete or
Replace say about a failed agent. Nothing conflicted.

#### The landing's review

One reviewer checked this plan against the written rules and read its code and tests for bugs. One more read all six
plans against each other and against what main gained. They found nothing wrong and nothing that needs a decision from
you. I changed nothing.

#### What changed in the report

- The test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.

#### Leftovers

None.

#### Checks

Checks run now, on the six plans of this round together. What lands is the content of commit 05176fbd. Merging gives the
commits new ids. The large runs are from an earlier state of the round, 6c593973. After those the landing changed the
host's side of the chat sessions in one place, how one helper of the install tests is built, the release note about
question forms, texts of rules, and the review feedback queue. The unit tests of the two programs this touches, the
supervisor and the helm, then ran again on c98dad53, which has the code that lands. I did not repeat the larger runs.
After that came only the release note, and what main had gained in the meantime: follow-up TODOs from your reviews
(#6757), small corrections in rules (#6759), a principle for the product council (#6760) and two delivered reports, for
plans that are not in this round. None of it is code, so I repeated only the checks of the texts.

On the test worker (Linux on arm64):

- On c98dad53: all unit tests of the supervisor, `cargo nextest run --locked -p farhelm-supervisor --lib`; 2543 passed,
  12 are ignored by design (run 78cdfc90-17c3-4406-857c-0eb6b1b2904a). All unit tests of the helm, built on their own,
  `cargo nextest run --locked -p farhelm-helm --lib`; 2638 passed, 2 are ignored by design (run
  2fc5df3f-c7af-4516-9e22-636c6c2b044c). `cargo clippy --locked --all-targets -- -D warnings` passed, and so did the
  same for the helm alone.
- On 6c593973: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6330 passed, 19 are
  ignored by design (run 97c67d81-d7a2-4163-933c-2fd12b798cbc). The workspace's clippy passed there too.
- On 6c593973: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49
  steps in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  38f49fb2-1391-48c1-ac07-2dea309afa46). Every step of the second passed (run 40e58f05-398c-44ed-9f50-56d70cdb554f).

On two rented cloud machines (Linux on x86_64), both on 6c593973:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7687 passed, 180 are
  ignored by design (run df39af35-7bd2-464c-b0ad-185a85b7bdd4). The five tests that `provisioning-tests-need-binary`
  moved are among them and really ran, over SSH too. So is the test that builds a real container image. One of those
  that passed checked nothing, because it needs zsh and the machine had none.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  019fe2d6-56c4-4815-bd97-86cc0168d474).

On the development machine:

- On 6c593973: `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98
  passed (run dc3a6f5b-4b18-4d34-9213-2ec8eb8de931). `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-crate-layering.py`, and `shellcheck` and `bash -n` on the changed script passed.
- On a19a70a0, which lacks only what main gained last, these passed: `python3 -B scripts/spec-for check` (0 errors, also
  at each of the round's six commits), `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter. The first and the fifth also passed on
  05176fbd.
- `dprint check` (Markdown formatting) on the changed files names only one file, which main already had unformatted.

Reused: the executor's run of the install tests on CentOS, `scripts/test-provision-centos.sh` (run
5b7fa64a-7f54-4f94-9b9c-ccb54d18dade). Main has changed neither the script nor the code that installs a host since.

Skipped:

- A real screen reader. An unattended run can't judge what one says.
- Trying the changes by hand, on Linux or on a Mac. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
