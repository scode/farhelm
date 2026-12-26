## What this was about

An agent asks to rename one session. If you choose **Always allow from …**, agents on that host can also manage sessions
on other machines and change or delete launch templates. The button named the host, but you had to look in settings to
find out how much access you were giving it. You asked to have that explained before the choice.

## Things you should know

The approval dialog now describes each lasting choice it offers and names the switch under Permissions in the requesting
host's settings that turns it off. The same-host choice excludes other hosts and templates. Public and local-network
links each have their own permission. The permissions themselves haven't changed.

The request identifies the host but doesn't say whether it's a sandbox or container tied to a session. The explanation
therefore describes both cases. Confined agents still can't manage sessions elsewhere. In a small window you may have to
scroll above the answer buttons to read all of this.

## Open questions and possible follow-ups

A confined agent may still get two Always allow choices with the same effective reach. Removing one would change the
available answers. That's a separate open finding, outside this wording change.

## PRs

- [#6893](https://github.com/scode/farhelm/pull/6893/changes) explains lasting permissions in approval dialogs.

## Checks run, reused and skipped

- Recorded `cargo nextest run --locked -p farhelm-gui -E 'test(approvals::)'` on Ubuntu x86-64. Three tests assumed a
  shorter request (4e00e8d6-dbba-433d-98fb-8d8b759bcb02). After adjusting the fixtures, only those three ran and passed
  (focused control, prompt lines and stable position) (c86420ed-0041-440d-be74-361fa3f2fc65). Another full approval run
  found a disagreement at the scroll indicator's one-pixel boundary (3e13b124-b449-4276-99ea-9b80b74410d6). The isolated
  more-below test confirmed exactly one pixel (5504f9b4-bb70-40a5-9a6c-58e4456a4c52) and passed after aligning the test
  with the indicator's existing tolerance (d8ff7292-a45b-49c3-800f-61d19c3e8492).
- All 147 approval tests passed before and after the wording review (4bf748ae-1c92-40b7-844c-6bc877707d28 and
  699641d7-8efd-43a8-b94d-6041a7bf72d9).
- Ran two recorded full GUI screenshot updates with `python3 scripts/check-gui-goldens.py --jobs 16 --update` on Ubuntu
  (ae152c60-5868-4026-bbc5-1f90fbccc1b2 and 86446473-5d8d-4dd2-9de7-33747686d5b8). Inspected all 16 changed pictures
  from the final render, including narrow dialogs and the terminal with an approval covering a link.
- Rust formatting, changed Markdown including the new archive entry, test delays, changelog format, instruction links
  and spec structure passed. The spec checker reported 385 warnings. No earlier work was reused. Skipped native macOS
  and unrelated suites because the change affects shared dialog text and layout. The permission checks didn't change.

## Review

Spec review deferred to landing (#6855). Opus High flagged the space used by the explanations, screenshot coverage,
permission exceptions and how the release note described the change. The descriptions now use the smaller text used for
permissions, and the template examples no longer offer a session-only choice. An independent review checked the
one-pixel test correction. The final Neon High review led to five wording changes, including naming the requesting host
and explaining how to undo each choice.

### Landing

#### What else landed

Fourteen plans landed together in this round, this one eighth. The others are `session-activity-and-status-follow-ups`,
`close-and-delete-frozen-shell-tabs`, `guarded-advice`, `preserve-isolation`, `edit-hidden-command`,
`mac-uninstall-list`, `fresh-template-base`, `settings-consent`, `interrupt-jobs`, `suspend-limits`, `restart-jobs`,
`tab-job-lifetime` and `replace-history`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `active-downloads-list` (#6842, #6853 and #6864), `background-file-uploads` (#6875),
  `menu-escape-focus-and-waiting-forms` (#6847, #6856, #6861 and #6868), `chat-malformed-requests-and-transcript`
  (#6845, #6848, #6850 and #6857), `chat-shortened-file-edits` (#6844, #6846 and #6852) and `recipe-reconnect` (#6872).
- Three small plans that only record that you closed a finding: `close-chat-speech` (#6869), `close-dialog-scroll`
  (#6870) and `close-request-length` (#6873).

`menu-escape-focus-and-waiting-forms` changed when Enter and Escape count after something closes. The approval dialog's
longer text doesn't affect that.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). One reviewer did it, and
read the code and the tests for bugs. One more read all fourteen plans of the round against each other and against what
main gained. They found one thing to fix and nothing that needs a decision from you.

The history beside the written rules didn't record your decision behind the new text. It does now (#6893). Four more
reviewers, who hadn't seen the first review, read this entry and found nothing wrong with it.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- An agent inside a sandbox or container may still get two "Always allow" choices that allow the same. Taking one away
  would change the answers you can give, so it is outside this wording change. A finding in the queue tracks it
  (`sandbox-card-offers-equal-grants`).

The landing leaves nothing else.

#### Checks

Checks run now, on the fourteen plans of this round together, at commit 5c93be42 unless another is named. The first
reviewers read commit f0865db5, the second group 4705a888 and the third e2c74820. After e2c74820 the landing changed
only one check in one test. While the round was landing, main gained records of the product council's opinions (#6912),
corrections to the written rules (#6914), and TODO entries and wishes from plans you had reviewed (#6915). None of these
changes code. The landing rebased the round onto them as commit f0ea8b72 and kept both sides in two places: a list of
rules that a reviewer gets to read, and two counts in the index of the user experience effort. The code is the same as
in 5c93be42, so the runs there still count. Two more reviewers read the rebased round and found nothing wrong. After
that, main gained two changes to the instructions and tools for reviewing plans (#6917 and #6918), which touch nothing
here. Merging gives the commits new ids.

On the test worker (Linux on arm64):

- The tests of failed starts and failed Restarts that the last change concerns,
  `cargo nextest run --locked -p farhelm-supervisor --lib` with a filter for them; all 29 passed (run
  a296ed23-28ee-44aa-9434-60e9a898edc8). `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings`
  passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, at e2c74820. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  1151ea4d-a9fc-4d5a-be75-0755a5a94116). Every step of the second passed (run ed0f5f2d-3c72-4c72-8010-9c7e609753ba).

On two rented cloud machines (Linux on x86_64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`, at e2c74820; 6763 passed, 19 are
  ignored by design (run fda16280-80da-4889-94fa-70e09555f28d).
- All supervisor tests on failed creations and on Antigravity (Farhelm) sessions, at e2c74820; all 165 passed (run
  7e735e75-be41-4e01-bda4-0d1c077d8e6c).
- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, at 7b854d80; 8057 of 8059
  passed, and the other two still expected old error messages (see below) (run 903fd03b-fdcd-47b1-947f-82b2b3816078).
  180 are ignored by design. One of the tests that passed, `the_protocol_survives_a_login_zsh`, passes without checking
  anything where zsh is not installed, as here. After 7b854d80 the landing changed only those tests, one more test and a
  list that decides which rules a reviewer gets to read.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py --update`, at 4705a888 with two changed comments
  (run 76f25054-b862-490b-8ad7-2423dfd3d176). Four pictures changed on purpose (#6884). The landing looked at them and
  published them. After that nothing changed in what the app draws.

On the development machine, at f0ea8b72, these passed: `python3 -B scripts/spec-for check` (0 errors) at each of the
round's 18 commits, `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
f0aeb01e-e26f-447e-ba8f-a800f4fce9d8), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Earlier runs that failed, and why:

- The first build, at 21255c25, didn't compile, because plans of this round meet in the same code (run
  12dfd5e4-afe5-471a-89c3-4e61b150ef23). The landing fixed it.
- At 8233e2a9, one app test failed, because it covered a case that a plan of this round makes impossible (run
  42fe589e-3043-4c5c-b440-9cd0a2d94cd9). The landing took the case out (#6884). Clippy refused two lines there, which
  the landing also fixed. The reference pictures differed only in the four named above.
- Five supervisor tests that main gained while the plans were being built expected error messages that this round
  rewords on purpose. They failed at 8233e2a9 (run f273df35-41b1-4c3c-8569-a53819e1aa1f), three of them again at
  4705a888 (run 2c5577e1-4e20-4369-b9fa-a5cfea4748c4), and the other two at 7b854d80, where the other 2697 supervisor
  unit tests passed (run e359bab9-6d73-417c-a54d-f21f3ba6ac5a). The landing updated them (#6890), and they pass in the
  runs above.

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent, a real screen reader and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
