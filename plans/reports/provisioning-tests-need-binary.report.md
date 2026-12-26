## What this was about

The tests for installing, updating and uninstalling a host could pass on a fresh checkout without doing any of those
things. They looked for a debug build of Farhelm and skipped if it was missing. An old build could also give a
misleading result. As requested, the tests now run as integration tests so Cargo builds the binary they exercise.

## Things you should know

This changes test coverage only. A missing binary fails the test, including when `FARHELM_TEST_BINARY` points to a
missing file. The CentOS check still supplies a static musl build because the runner's ordinary binary won't run there.
Ordinary runs can still skip a case if the required systemd user manager or SSH destination is unavailable. The CentOS
check treats a skip as a failure.

## Open questions and possible follow-ups

None.

## PRs

- [#6750](https://github.com/scode/farhelm/pull/6750/changes) requires a current Farhelm binary in the host tests.

## Checks run, reused and skipped

- Both `cargo nextest run --locked -p farhelm --test provisioning_real` (36b68f68-c0e5-4971-a8d8-546b67325e6b) and
  `cargo test --locked -p farhelm --test provisioning_real` (85108ba2-e345-4025-8c61-b31ee2cad975) passed all five tests
  on Linux. The local systemd and SSH cases ran, as did the live terminal host and missing override tests. These runs
  covered the submitted tree after review changes to the fixture.
- `scripts/test-provision-centos.sh` (5b7fa64a-7f54-4f94-9b9c-ccb54d18dade, inner run
  572dfe25-e35c-40cd-801d-c9082d6f18e2) selected and passed exactly the SSH case on CentOS Stream 9, exercising the
  payload override.
- Reused `cargo nextest run --locked -p farhelm-helm --lib -E 'test(/provisioning::/)'`
  (232bbeee-0f12-4a06-b7bf-2d678e8d2d84). All 561 selected tests passed at 29d96cac. Only comments in the new
  integration test changed afterwards. The Rust test sleep check also passed on retry after a timeout.
- Clippy passed with warnings denied for all targets in both affected crates and separately for the shipped binary. Rust
  formatting, crate layering, shell syntax and ShellCheck passed. The spec and agent instruction checks found no errors
  (381 and 11 warnings respectively). Dprint flagged existing wrapping in unrelated parts of the validation and
  full-suite instructions. I left those paragraphs alone to keep the change scoped to provisioning.
- Skipped the full workspace suite because the targeted tests cover the moved fixtures and production behavior is
  unchanged.

## Review outcome

Opus High found no correctness issue. I used the supervisor's existing session lookup to avoid exposing a database query
through the helm. Both spec reviewers completed their checks. I corrected and verified comments locally about the local
test's Update planner, provisional session status and remote uninstall. No product rule changed. I skipped the wording
review because no in-app text changed.

### Landing

#### What else landed

Six plans landed together in this round, this one third. The others are `direct-agent-usage` (the context reading beside
the prompt, #6749); `form-multiline-defaults` (line breaks in suggested answers, #6745); `dim-blocked-question-actions`
(the dimmed buttons of a question form, #6748); `file-link-refusal-advice` (the advice after a refused click on a file,
#6747); `failed-agent-delete-replace-words` (the words of Delete and Replace after a failure, #6746).

Since this plan was started, main had gained the plans of the round before this one (#6721 to #6723, #6729 to #6733,
#6735 to #6738 and #6742), a few plans from before that (#6698 to #6703 and #6720), a script that lets agents compare
the reference pictures on a rented machine (#6753), the product council's opinions (#6755), and changes to TODOs, plans,
rules' texts and the planning tools (#6751, #6754, #6756, #6757, #6759 and #6760). It had also gained #6719. None of
that changes how a host is installed, updated or uninstalled. Only TODO.md conflicted, and I kept both sides.

#### The landing's review

Two reviewers checked this plan against the written rules and read its code and tests for bugs. One more read all six
plans against each other and against what main gained. One of them compared the moved tests with their old text line by
line and found that they still check the same things. Nothing needed a decision from you.

I corrected one detail. A helper that only the moved tests use was still built into the helm's own unit tests, where
nothing called it any more, so building those tests alone would have warned about unused code. The project's required
checks build everything together and would not have shown it. I checked that build myself.

#### What changed in the report

- The test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The run on CentOS is the executor's, from before the rebase. I did not repeat it: main changed neither the script nor
  the code that installs a host, and my correction doesn't reach it.

#### Leftovers

None. As the report says, a case can still skip itself on a machine without a systemd user manager or without SSH to
itself. In the landing's run none of them did.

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
