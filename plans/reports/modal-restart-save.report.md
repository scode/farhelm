### What this was about

While the launcher saved an answer to Restart setup, you could still change the draft. Opening Save as template could
even prevent the launch you had just confirmed. You asked to hold the form during either save and preserve the time left
to undo a permission change.

### Things you should know

Set up and launch waits for the save, then launches once if the destination and connection still allow it. Don't ask
again saves your preference and leaves the draft open. During either save you can't edit the draft, close the launcher
or start another launch from it. If saving fails, the same question explains why before editing resumes. Cancel and
Escape work as soon as the write ends.

If Save as template is already open or a template is waiting for the model list, the question explains the wait. Press
the answer again once the earlier action finishes. Launch without still writes nothing.

If you had two seconds left to undo a permission change, you still have two seconds after the save or after the error
appears. There is no second warning.

Text editing has a separate cost. Making the fields read-only preserves the text, selection and Copy but clears typing
Undo and Redo, even for hidden fields, a failed save or Don't ask again. I kept the existing tradeoff for saves to stop
input methods from changing the draft before the next redraw.

### Open questions and possible follow-ups

No decision needed. Agent chips and tabs keep their usual appearance during the save so the question can return focus
when it closes. They ignore changes. On macOS, a focused dropdown that becomes unavailable can move focus to a nearby
control. I kept the usual focus rules because changing the shared controls would affect other dialogs.

### PRs

- [#7176](https://github.com/scode/farhelm/pull/7176/changes) holds the launcher while either Restart setup answer
  saves.

### Checks run, reused and skipped

All 1,234 selected Linux tests passed at `75ed7591` (same tree as snapshot `db2ad324`, run
`fc10b67d-641d-402f-a696-1d1b1d96bbc0`). The same selection passed again after the wording fixes at `2b22220f` (snapshot
`d788b3c0`, run `3eb894ab-07e1-4ed1-9cac-d14a3919e246`). No runtime skips. The selection covers launcher edits, template
shortcuts, checkout reloads and question handling.

```sh
cargo nextest run --locked -p farhelm-gui --lib -E 'test(launcher::) | test(templates::dispatch_tests::) | test(prompt::) | test(checkout_field)'
```

Three early attempts exposed test setup mistakes in advancing the clock and answering the folder check in order
(`1ec579a4-a857-4f54-9892-fcf15c13d08f`, `87a6faca-d9e5-421a-ae77-dac6617b480f`,
`ba5110c9-c090-4780-85e5-57420537cb25`). The next run and its trace showed that disabling the agent chip broke focus
return on dismissal (`821b47c6-e56f-4dd9-aeb5-e339c46b5ada`, `3fd82b9a-9437-4a97-98f5-e7045bbd56c0`). The focused
regression passed after keeping those controls focusable (`f4c578ff-c645-427b-a27a-a8c338f0f205`).

An earlier selection passed all 1,230 tests (`444b56bb-b90d-4de8-9943-036e277e2c0b`). A new model-list test also needed
to answer the folder check started by hovering (`f7e692b5-b8d9-4f00-a5d6-b02cdcca5a6d`). Its focused rerun passed
(`5e5ad685-7b6a-4385-a921-7ba5502b3465`).

Rust and Markdown formatting, whitespace, changelog, TODO, instructions and test-delay checks passed. Spec checks
reported 366 warnings and no errors. No earlier test pass substituted for the final run. Skipped the full suite and live
sessions because the change is local to launcher interactions. No screenshot scene shows the save in progress. I
assessed macOS focus by reading the code.

### Review gate

Two independent code reviews led to stronger checks for input before redraw, focus and overlapping folder updates.

The whole-plan spec review at `6a8d63fb` found that Escape could lose unapplied model text and Settings could cover the
result. Both are now guarded. A model list that arrives during the save can apply pending text after release without
authorizing a launch. I also updated the rules that future reviews of these controls see.

A review of those fixes at `298527e2` found that focusing Model during a save could let “Agent default” become part of a
custom model ID. The focused field now restores its normal editing behavior on release. The follow-up review at
`75ed7591` passed.

The wording review suggested shortening both wait messages. I applied and verified both changes locally at `2b22220f`.
They now explain what to finish first without suggesting that Don't ask again changes Restart setup.

### Landing

While Farhelm saves an answer to Restart setup, the launcher now stays as it is until the result is known. The time left
to undo a permission change waits too.

This landed first of four plans in the round. The others were session-jump-visibility, safe-session-focus and
reuse-chat-formatting. Main had also gained the clearer Stop permissions and two fixes for editing prompts since this
plan was based. None of it affects this change. Two independent reviewers checked the whole change again and found
nothing to fix. A third compared everything landing together and found no conflict. I added four of this plan's new
tests to the specification, under the rules they check.

**Two leftovers I didn't fix.** Neither has a TODO entry.

- If you have half-typed a model name and moved down to a match, then answer the question through a screen reader's
  press action, the highlight is lost and the typed text stays. Enter could then use that text as a custom model name. A
  mouse or the keyboard can't get into this state. A reviewer found it by reading the code. I left it because it is hard
  to reach and nobody has reproduced it.
- The Build button for an image still works during the save. It changes no draft and starts no session, so it doesn't
  break the hold you asked for.

The executor's two caveats still stand. Saving clears typing Undo in the launcher's fields, and on a Mac the keyboard
can move from a dropdown to a nearby control during the save.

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
