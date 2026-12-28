### What this was about

Command+B on Mac or Ctrl+Shift+B on Linux could leave you stuck in a question, the transcript or the session header. You
can now use it there to reach Sessions. Press it again and you get the same answer field back if it's still open. If
you've taken up a question but that field is gone, focus goes to the question frame where Enter can't submit. Minimized
and withdrawn questions stay closed. Selecting a different session still takes you there.

### Things you should know

- Menus, dialogs, approvals and text composition still get first use of the keyboard.
- After an approval, Enter could stop the turn and withdraw an answer you hadn't sent, even a single choice on a
  minimized form. Dismissing a Tunnel and open warning could also leave Enter on Discard for an interrupted recording or
  Cancel for a new token in Settings. Farhelm now keeps a safe return point when it can and moves away from actions that
  would lose that work. To discard it deliberately, move back to the action.
- The same problem turned up in the session header, its menus and the controls for marked sessions. Which actions can
  lose work in one press depends on whether they'll ask first. For example, with Skip session confirmations on, Replace
  can strand a draft containing only a file even on the recovery screen. Returning from a warning now avoids that button
  and Remove attachment on an unsent draft. Deliberate actions still follow the existing confirmation settings.

### Open questions and possible follow-ups

The keyboard shortcuts guide says Escape returns focus to where it was. The next docs refresh should mention the
exception for a control that could lose work. The plan excludes website edits.

### PRs

- [#7181](https://github.com/scode/farhelm/pull/7181/changes) Return safely to unfinished answers and edits.

### Checks run, reused and skipped

I ran the GUI tests on Linux for keyboard ownership, approvals, unsent answers, editors, recordings and session actions.
All 3,403 selected tests passed on `70ce5b7b`, the same tree as `591c6f18` (`a235d845-447b-48d8-b798-ce76879bba19`).

`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Sessions shortcut, question and warning focus' --concurrency '4 nextest slots, 0 retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(layers_tests::|approvals::|focus_tests::|shortcuts::|actions_tests::|session_tests::|session_list::|session_pane::|main_view|direct_agent::tests::(questions|stopping)|settings::|templates::|components::tests::|dictation::|voice::|desktop::|direct_agent::(drafts|question)::)/)'`

The initial selection passed 2,545 tests (`a574b500-34fd-4a69-b21c-aee385fe43ed`). I expanded it to cover adjacent
controls and editors. The first run passed 3,392 (`36dab27d-0879-477b-9269-40ca4f8b9273`). One old test assumed clearing
a choice was safe if separate text survived (`62d877f1-b899-4f46-acf4-73658b090bc5`). The corrected test passed on its
own (`2b2b9920-f87f-4eb8-8cc3-6d014218d80a`) and subsequent runs passed 3,400 and 3,402
(`5f1c8109-3c3e-4591-8c3b-74b3d318f58e`, `f8d205c5-568d-4149-a5c6-30f45ff0c4e3`).

Earlier focused runs exposed test setup problems with frame timing, missing qualification, session state and recording
labels (`8f75a43c-24bd-4bac-9e3b-30df8002e0a8`, `b34150c2-f8ab-4ec2-93c9-c972d14516d6`,
`e5cddd62-be8c-424a-a937-dbaa20b5b3a5`). All 17 passed after correcting the fixtures
(`03598980-10a1-43f1-8615-6253dac8b2c3`). A marked Restart test expected a live terminal with an ended session selected
(`84035ac7-f7ef-4daf-866f-d03f23f6f7ff`). It passed with a separate live session selected
(`02e61583-8feb-4081-b3c2-31a556829875`). The expanded warning selection passed all 22
(`e4d77948-22bf-4219-a671-e0b9e5071d76`).

The recovery card case passed on its own (`be84dd21-a9c2-4391-81f7-459f71eb3f75`) before the final run. The final run
also checked that Enter neither removes nor sends an uploaded recording after a warning.

I reused the eight passing screenshot jobs on `d5d4ee61` (`31fa10f3-5325-41d0-863a-e349495bb8e3`). Later focus changes
don't change what those scenes draw.

`env FARHELM_GOLDENS_DIR=<references> python3 scripts/record-test-run.py --kind development --selection 'GPUI app goldens' --concurrency 'one renderer process per CPU' --keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py --jobs 16`

Formatting, whitespace, instruction links, test delays, TODO and changelog checks passed. The spec checker reported 366
warnings and no errors. Clippy passed with existing warnings in manifests and unrelated chat code. I skipped unrelated
suites, live agents and installers because the change is confined to GUI focus.

### Review gate

Opus review caught choice-only answers and additional session actions and prompted tests with a fresh Enter after
returning. The full spec review and focused reviews caught omissions in the rules, split menus and draft protection,
including the recovery screen. The final focused review verified the corrections. The wording review found no issues
with the new accessible label “Question controls.”

### Landing

The Sessions shortcut now works from questions, the transcript and the session header, and returns to the answer you
left. Closing a warning opened from an approval no longer leaves Enter on a button that throws away unsent answers,
unsaved edits or an interrupted recording.

This landed third of four plans in the round, after modal-restart-save and session-jump-visibility, and before
reuse-chat-formatting. Main had also gained the clearer Stop permissions and two fixes for editing prompts since it was
based. Three independent reviewers checked the whole change again. A fourth compared everything landing together and
found no conflict.

**One more case fixed at landing.** A reviewer found a way Enter could still answer a question you hadn't touched.
Suppose a chat has an interrupted recording and an empty prompt, and a question opens by itself with the agent's choice
already selected. You move to the recording's Discard, then choose Tunnel and open on an approval. The approval expires
while the warning is up. When you dismiss the warning, focus used to go to the prompt behind the question, where Enter
sent that choice. It now goes to the transcript, where Enter does nothing. I added a test. It fails without the fix and
passes with it. Two independent reviewers agreed with the fix. They found that my test used a kind of question one Enter
can't send, so I changed it to one it can. A third reviewer checked that change.

I also corrected a rule in the specification. It listed unsent text and answers as work to protect on this path, but not
a file attached to an unsent prompt. The app already protected the file.

**Two related gaps remain.** Neither has a TODO entry.

The first is about sending something too early. If you came from a button that has gone, or from one that asks before
acting such as Delete, closing the warning or pressing Escape on the approval can still put focus where Enter sends
something. With a finished set of answers, that's Submit. With an unsent prompt, it's the prompt. If a question opened
by itself and you haven't touched it, Enter in the prompt can send the agent's preselected choice once no approval is
waiting. It takes a new press of Enter each time. The specification allows this today, and it was like this before this
plan. I left it because your request covered buttons that throw work away, and these don't. Using the same safe places
here too would be a small change.

The second is Cancel during live dictation. If focus was there before the warning, it goes back there, and Enter drops
what you've just said. I left it because your request covered interrupted recordings, which stay until you deal with
them.

The executor's note about the keyboard shortcuts guide still stands. The next docs refresh should mention that Escape
doesn't return to a control that could lose work.

**Run at landing, for all four plans together.** All 7,599 unit tests of the desktop app passed on a Linux cloud
machine, because the test worker couldn't be reached (`a196218a-7884-44ac-818c-998753c11728`). Another 28 are marked to
run only on request, so this run left them out. The full Linux screenshot comparison matched
(`d552e738-77b1-4d83-9ec3-30bb57d5eb71`). A lint of the whole project passed on the final code. I turned off three style
rules that earlier landings found main already breaks. The formatting, whitespace, specification, TODO, changelog,
instruction and test delay checks passed.

The screenshot comparison ran before the small landing fix in safe-session-focus. I didn't repeat it, because the fix
changes one condition about where the keyboard goes and nothing that is drawn. The unit tests ran with the fix. I then
corrected its new test and ran the tests for closing a warning opened from an approval again. They passed
(`061c73c1-61f6-4e7f-995a-0d0ebfc9cdef`). Without the fix, and with the check of where focus lands set aside, only the
new test failed, because Enter had sent the answer (`47eceeee-3f05-4136-9848-28922a1ccbb8`).

**Skipped.** End-to-end, helm and supervisor tests, because these plans change only the desktop app. The chat benchmarks
weren't repeated. I ran nothing on a Mac.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-gui --lib -E 'test(card_warning)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
