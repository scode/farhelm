### What this was about

Farhelm declined an entire Antigravity (Farhelm) question form if a suggested answer contained a line break, even when
the text box could show several lines. You can now review, edit or submit that answer with its blank lines intact,
including after a supervisor restart.

### Things you should know

As agreed, Windows line endings in incoming multi-line suggestions count as one line break for both length limits.
Farhelm saves and submits each as a single newline. A saved suggestion containing a carriage return still fails the
restore check. Tabs, standalone carriage returns, hidden formatting controls and line breaks in date, date-time, email
and URI suggestions still cause Farhelm to decline the form.

### Open questions and possible follow-ups

None.

### PRs

- [#6745](https://github.com/scode/farhelm/pull/6745/changes) allows ordinary line breaks in multi-line suggested
  answers.

### Checks run, reused and skipped

The recorder ran `cargo nextest run --locked -p farhelm-supervisor -p farhelm-gui --lib` with
`-E "test(/direct_agent::.*questions::/) | test(/direct_agent::checkpoint::/)"` for the focused suite and
`-E "test(=direct_agent::tests::questions::a_suggested_answer_keeps_its_blank_line)"` for the isolated run.

- Recorded Linux nextest runs for the supervisor and GUI question tests and supervisor checkpoint tests, four slots and
  no retries. The first run (`26a103b5-fff2-4ad3-9fc9-c079b704c2bc`) exposed a new test reading the answer before moving
  focus to it. The corrected test passed alone (`6af7d655-c514-4d2d-bad3-ab2cdb6bfbad`) and all 121 passed together
  (`a0cc3de6-12d5-43d4-9708-3559e697ce1e`).
- Clippy with warnings denied for both crates, Rust formatting, dprint, whitespace, changelog format and spec checks
  passed. The only spec warning naming a touched file concerned an unrelated link in the task list. The test delay check
  passed on retry after a timeout.
- No earlier evidence reused. Skipped the full suite and screenshot comparisons because only form validation changed,
  with no change to drawing, the protocol or the saved format.

### Review gate

Opus High found one changelog issue. Question forms had reached release candidates only, so I updated the existing
feature entry under the unreleased follow-up rule instead of adding the separate fix entry the plan assumed. Both spec
reviewers checked the change. One flagged the same test focus issue, and an independent delta review verified the
correction. Skipped wording review because no in-app wording changed.

### Landing

#### What else landed

Six plans landed together in this round, this one second. The others are `direct-agent-usage` (the context reading
beside the prompt, #6749); `provisioning-tests-need-binary` (the tests that install a host, #6750);
`dim-blocked-question-actions` (the dimmed buttons of a question form, #6748); `file-link-refusal-advice` (the advice
after a refused click on a file, #6747); `failed-agent-delete-replace-words` (the words of Delete and Replace after a
failure, #6746).

Since this plan was started, main had gained the plans of the round before this one (#6721 to #6723, #6729 to #6733,
#6735 to #6738 and #6742), a few plans from before that (#6698 to #6703 and #6720), a script that lets agents compare
the reference pictures on a rented machine (#6753), the product council's opinions (#6755), and changes to TODOs, plans,
rules' texts and the planning tools (#6751, #6754, #6756, #6757, #6759 and #6760). It had also gained #6718 and #6719.
None of that changes how a form from the agent is read. `dim-blocked-question-actions`, in this round, dims the form's
buttons while they can't be used and says when an approval is the reason, but doesn't change its text boxes. Only
TODO.md and the history file of the rules conflicted, and I kept both sides.

#### The landing's review

Two reviewers checked this plan against the written rules and read its code and tests for bugs. One more read all six
plans against each other and against what main gained. They found nothing wrong with the change itself and nothing that
needs a decision from you.

I corrected one text. This PR edits the draft of the release note about question forms, whose background part still said
that Escape doesn't stop the turn while a form waits. Since `stop-first-then-clear` (#6722) it does, after it has put
the form away. The draft now says so. I checked it against the rules and the other release note about Escape myself.

#### What changed in the report

- The test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.

#### Leftovers

One small thing, which I left because it changes nothing that is sent and is older than this plan: if an answer ends
with a line break, the form's review step doesn't show that last break. The answer still contains it. This was already
so for answers you type, and can now happen with a suggested answer too. Nothing tracks it.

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
