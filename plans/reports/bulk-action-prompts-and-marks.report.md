# Confirming actions on marked sessions

## What this was about

A confirmation could ask another question on each row or end with a colon and no session title. The rows now say what
will happen. Restart at the top of a session explains that the conversation resumes and terminal tabs stay open. Replace
on an interrupted session also reads as a complete sentence.

## Things you should know

- When Farhelm has permanently lost a session's status, the agent may still be running. Replace now asks even with
  **Skip session confirmations** on, just as Delete does. Waiting for the first status after a supervisor restart
  doesn't force a question. Restart itself still doesn't ask about an unknown status.
- With confirmations skipped, one question covers the marked sessions if any Replace would close a terminal tab or act
  on a permanently lost status. Confirm attempts that Replace as part of the batch. The supervisor can still refuse it
  if it cannot verify the session. With confirmations on, Restart/Replace still leaves out a session whose agent may be
  running and points you to its own Replace. This avoids asking you to confirm a bulk replacement the supervisor may
  have to refuse. An open tab alone triggers a question.
- A session skipped because it changed while waiting for Restart/Replace stays marked for another try. Changing your
  selection during the batch still takes precedence.
- Delete counts each whole sandbox and container once. The title, button, help and warnings update together if a session
  drops out. Marking every listed session on a connected host doesn't establish that the host itself will go. Disabled
  buttons now distinguish deletion in progress from a failed deletion you can retry in Hosts.

## Open questions and possible follow-ups

Failed and busy rows and those refused during a host change still clear with the batch. The decision about keeping
failed rows marked belongs to a separate review item, as requested.

The next docs refresh should cover the lost-status exception in Settings, the session list and the Restart guide, and
correct older advice about skipping sessions with open tabs. Code plans leave those pages to the docs flow. The session
list mapping in `website/CONTRACT.md` now includes destructive consent.

## PRs

- [#6827](https://github.com/scode/farhelm/pull/6827/changes) explains each action and closes the two reports that moved
  to the user experience effort.
- [#6831](https://github.com/scode/farhelm/pull/6831/changes) keeps changed sessions marked.
- [#6839](https://github.com/scode/farhelm/pull/6839/changes) asks before Replace on lost status and names what Delete
  removes.

## Checks run, reused and skipped

- Recorded `cargo nextest run --locked -p farhelm-gui --lib` selections on Linux with four slots and no retries. Session
  list, session view and prompts passed 1,266 tests (46359cd8-7313-4d57-8434-ea175000d714). Restart wording passed 10
  (f2be95bd-b586-4dbd-a0fd-575118b5609c), bulk actions 175 (e5bfe7cb-dcba-4595-9696-17db749acd23).
- Adding Settings transfer and provider wording exposed five failures (5a470907-248f-4640-9880-ae056cadeece). Four tests
  aimed the pointer at a missing selector and one assertion landed in the wrong fixture. The corrected selection passed
  59 tests (007a6d61-4a53-48e7-a423-b2abff56972b), then all 1,335 passed (5c81544a-ae3b-48a0-9f68-1b936a57813f).
- After wording edits, three Stop tests passed (3a24a3c5-482b-438d-9c5d-0aefd8c41b7b), then 99 Delete, Restart and bulk
  tests on the first PR (a7d3eac9-4a1e-470a-b498-f2b692e0550e). All 1,335 selected tests passed on d2d9d3132c19
  (ce669a5e-2b3d-453b-91ec-1506bd1d22dc), including the 720 px layout.
- Reused the full `scripts/check-gui-goldens.py --update` at 116364335c60 (9e5ad0ef-9c4e-4c6f-b906-e85a80d5eab8).
  Inspected and published four Settings pictures. Later changes didn't touch those scenes or the Settings wording.
- GUI Clippy with warnings denied, Rust formatting, dprint on included changed Markdown, changelog format, TODO picker,
  agent instructions, spec and test sleep checks passed. Skipped full workspace and end-to-end runs because the changes
  are confined to GUI prompts and selection state with direct tests. No protocol, storage or service changes.

## Review gate

Opus High reviewed each PR. Corrections included the moved reports, a mixed selection with a retired session, header
confirmation coverage and stale comments. The marks PR passed spec review clean. The final PR and the three-part
whole-stack review were corrected and verified locally after review, including the mixed Stop explanation and comments.
No approval gaps remained. The first PR needed only the whole-stack spec pass. The final Gemini 4 Neon High wording
review led to four changes, including counts in Delete titles, clearer Stop help and shorter Restart and Delete
sentences.

### Landing

#### What else landed

Four plans landed together in this round, this one last. The others are:

- `dictation-kept-recording-follow-ups` (#6813, #6819, #6829, #6835 and #6840)
- `approval-card-focus-and-shortcut` (#6815, #6824 and #6833)
- `sidebar-width-drag-and-read-state` (#6822, #6828, #6832 and #6841)

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `slash-menu-keeps-the-pick` (#6812 and #6821), `returned-prompt-missing-file-row` (#6823), `recent-agent-views`
  (#6818) and `launcher-and-template-form-polish` (#6811, #6814, #6817 and #6826).
- `container-host-and-lifecycle-follow-ups` (#6788, #6795, #6798 and #6808), `config-transfer-follow-ups` (#6780, #6793
  and #6804), `file-transfer-errors-and-banners` (#6785, #6794, #6803 and #6806), `template-validation-and-stacking`
  (#6801, #6807 and #6810) and `atomic-template-rename` (#6805 and #6809).

`sidebar-width-drag-and-read-state` works on the same rows and the same heading, and the landing joined the two in this
plan's changes. While a Shift-drag holds the heading still, a disabled **Stop** or **Delete** keeps the explanation it
had when the drag began, and that is now this plan's explanation (#6839). The questions for marked sessions show the
open session as read while its mark is being saved. That comes from the sidebar plan (#6828), and the landing kept it
when it joined this plan's changes with it. The reviewers read the joined version.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the four plans against each other and against what main gained. They found no bug and nothing that
needs a decision from you.

After that, the landing only added the name of one of this plan's tests to the rule it checks (#6839). I did this
myself, and nobody else reviewed it.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

From the report:

- Sessions whose action failed, and those that were busy or refused while their host was changing, still lose their
  marks when the batch ends. You asked to keep the failed ones separate, and the plan left the others as they were. A
  finding that waits for triage (`failed-bulk-rows-lose-their-marks`) covers all of them. It proposes to clear only the
  marks of sessions where the action succeeded.
- Three pages of the website are out of date: Settings and the page on Stop, Restart and Resume don't say that Replace
  or Delete still asks when a session's status is lost for good, or that Replace asks when it would close a terminal
  tab. The page on the session list doesn't mention the question about a lost status either. It still says that a marked
  Restart/Replace skips sessions with an open tab unless you skip confirmations. Part of this was already wrong before
  this plan. Only a docs refresh may edit these pages, so the plan and the landing left them. Nothing tracks it.

The landing leaves nothing else.

#### Checks

Checks run now, on the four plans of this round together. What lands is the content of commit 64bac07d. Merging gives
the commits new ids. Commit 2e8b20fb is the version the reviewers read. After it, the landing changed only the text of
rules and one draft release note, so the runs on it still count.

On the test worker (Linux on arm64), on 2e8b20fb:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6629 passed, 19 are ignored by
  design (run afd4f6ca-6be8-4491-b596-93a54ff9ed5f).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 tests in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run 5cd9b2fb-0913-4e91-b08e-48a5cf7a121d). Every
  step of the second passed (run 19adea8d-b5a2-47b6-867b-ccd652fe87e8).

On two rented cloud machines (Linux on x86_64), on 2e8b20fb:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  734cb22c-24f5-4eed-85cc-05e895c80abd).
- All unit tests of the helm and of the messages between Farhelm's parts,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-helm --lib`; 3244 passed, 3 are ignored by design (run
  391b0d56-31d6-4aff-99c2-860834ed7fb4).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` passed.

On the development machine, on 64bac07d, these passed: `python3 -B scripts/spec-for check` (0 errors) at each of the
round's 15 commits, `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
54520e0f-2a56-49dc-ba8f-6a2f2677dbe4), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter. They had
also passed on 2e8b20fb and on a version in between (the 98 tests in runs e5356003-97e4-47e4-a25b-637617ecf3a3 and
46161f0a-1589-44ce-82e2-d71404b9212b).

Reused:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, from an earlier round, on
  commit 894dab9f (7928 passed, 180 are ignored by design, run 722e4c5f-7d41-4afa-a8fe-7f93f7578e60). One of those that
  passed checked nothing, because it needs zsh and the machine had none. The run still counts, because outside the app
  the only code that changed after that commit is the list of shortcuts that dictation can't use, and the new run of the
  helm's tests above covers that. The rest was comments.

While the round was landing, #6854 and #6855 also merged. The first only adds records of the product council's advice.
The second records your decisions on findings and closes four of them. Neither changes code or rules, and nothing in
them contradicts the four plans, so no check was repeated for them.

Skipped:

- A Mac, a real agent, a real microphone and a real screen reader. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
