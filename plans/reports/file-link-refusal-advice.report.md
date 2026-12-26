## What this was about

After Escape closed a file preview in a terminal or conversation, clicking the path suggested enlarging the window. The
preview had fit. The message now says to move the pointer away and hover again. In a terminal, a second click used to
clear the explanation. It now repeats the reason, even on a double-click or if you switch to Copy.

## Things you should know

Enlarging the window is still the advice for a preview that didn't fit or was too tall beside the pointer. A panel
covering the preview gets its own explanation. A replacement path under the pointer gets a fresh check.

As decided during planning, Open uses the download message because opening a file starts with downloading it. Copy uses
the copy message. Clicks on files over 100 MB stay silent. So do clicks while a preview is only waiting to reach the
screen. If a cover restarts that wait, closing the preview before a clear frame reaches the screen leaves the wait in
effect.

## Open questions and possible follow-ups

None.

## PRs

- [#6747](https://github.com/scode/farhelm/pull/6747/changes) explains how to retry refused file clicks in terminals and
  conversations.

## Checks run, reused and skipped

- Ran the GUI library tests for terminal files, disclosures and attached terminals, and conversation files and links
  through the nextest recorder on Linux. All 402 selected tests passed in both runs. No runtime skips. Run
  `586523be-2052-4000-a186-3ef22a6a1f8c` covered the initial change. Run `3886ec57-2464-4ab3-b98f-67cf38da4af2` included
  the added repeat click after a covering panel disappears.

  ```sh
  python3 scripts/record-test-run.py --runner nextest --kind development --selection 'file and link refusals' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/terminal::files::|terminal::disclosure::|terminal::attached::|direct_agent::.*file|direct_agent::.*link/)'
  ```

- Ran Clippy on all GUI crate targets with warnings denied and checked the GUI lint rules (120 demonstrations). Both
  passed. Cargo reported unrelated manifest warnings.
- Ran Rust formatting, the test delay checker (337 delays, all explained), Markdown formatting, spec and instruction
  checks and changelog format. The delay checker timed out once under load and passed on retry. The spec and instruction
  checks reported warnings and no errors.
- No earlier test results reused. Skipped the full workspace suite and desktop smoke tests because the focused tests
  exercise the changed gestures and preview placement directly. No transfer or host protocol changed.

## Review outcome

Opus High found two stale comments, a gap in repeat-click coverage and a case where the spec needed to distinguish a
closed preview from one still waiting for a clear frame. All three were addressed.

The spec review confirmed the seven rule changes and found a missing record of the wording decision. A separate delta
review verified the added history entry. Gemini 4 Neon High found no user-facing wording issues.

### Landing

#### What else landed

Six plans landed together in this round, this one fifth. The others are `direct-agent-usage` (the context reading beside
the prompt, #6749); `form-multiline-defaults` (line breaks in suggested answers, #6745);
`provisioning-tests-need-binary` (the tests that install a host, #6750); `dim-blocked-question-actions` (the dimmed
buttons of a question form, #6748); `failed-agent-delete-replace-words` (the words of Delete and Replace after a
failure, #6746).

Since this plan was started, main had gained the plans of the round before this one (#6721 to #6723, #6729 to #6733,
#6735 to #6738 and #6742), a few plans from before that (#6698 to #6703 and #6720), a script that lets agents compare
the reference pictures on a rented machine (#6753), the product council's opinions (#6755), and changes to TODOs, plans,
rules' texts and the planning tools (#6751, #6754, #6756, #6757, #6759 and #6760). None of that changes the previews of
files or what a click on one does. #6732 added a test about clicking a changed path in a terminal, which still passes.
Only TODO.md conflicted, and I kept both sides.

#### The landing's review

One reviewer checked this plan against the written rules and read its code and tests for bugs. One more read all six
plans against each other and against what main gained. They found nothing wrong and nothing that needs a decision from
you. I changed nothing. The first reviewer had five optional suggestions: clearer wording in three texts that only
developers read, one more test to name beside a rule, and one more test to write, for a repeated click after something
covered the preview only while the mouse button was down. I left them out, since none of them changes what a user sees.
One of the three texts, a rule, is slightly too broad: it reads as if a click stays silent whenever a preview was closed
before it was fully shown, but if that preview was also cut off, the click does get the advice to hover again. The
reviewer knew of no ordinary way to get there.

#### What changed in the report

- The test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.

#### Leftovers

None from the landing. As the report says, clicks on files over 100 MB stay silent, which you had decided earlier.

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
