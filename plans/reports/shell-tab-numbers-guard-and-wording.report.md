### What this was about

Closing Terminal 1 used to rename Terminal 2. A close question could then name the wrong tab, and a failed close could
identify the shell only by an internal ID. Worse, if a shell exited just before you pressed the close shortcut, you
could kill the shell that took its place.

### Things you should know

- As requested, new shell tabs keep their numbers through other tabs closing and supervisor restarts. A new tab takes
  the number after the highest still in use, starting at 1 when none remain. A tab awaiting cleanup can still hold its
  number.
- Older tabs and tabs whose numbers cannot yet be read get temporary names. If two numbers later match, the older tab
  keeps its number. A name change cancels an unanswered close question. An older host can still send an ID and an older
  app can show a different number from a Stop notice.
- Close and Stop explain what failed and when Farhelm keeps trying. A failed close suggests waiting, updating,
  restarting or deleting only when that advice fits. Delete can still fail on another tab. The existing ability to close
  a frozen tab that Farhelm can verify stays intact.
- With Skip session confirmations on, the next ⌘W on Mac or Ctrl+Shift+W on Linux asks once if a shell disappeared on
  its own and revealed another shell tab. A press before the redraw does nothing and preserves the question. You can
  still close tabs in succession. If a refused or timed-out close takes more than 3.5 seconds to remove the tab, the
  next shortcut can ask again. The Mac safeguard before deleting the session is unchanged.

### Open questions and possible follow-ups

No decision needed. Dismissing errors remains part of the broader work on action errors. The separate issue of Ctrl+D or
Enter reaching a newly revealed shell needs its own input policy. This plan covers the close shortcut. The next docs
refresh should cover numbering and the shortcut exception because code plans leave user guides alone.

### PRs

- [#6952](https://github.com/scode/farhelm/pull/6952/changes) keeps tab numbers and withdraws stale questions.
- [#6957](https://github.com/scode/farhelm/pull/6957/changes) names the affected tab and explains recovery.
- [#6962](https://github.com/scode/farhelm/pull/6962/changes) asks before closing a newly revealed shell.

### Checks run, reused and skipped

- 495 targeted Linux tests passed on the final code, including supervisor restarts, Close, Stop, Delete, recovery,
  shortcut and Settings tests. Inspected and updated the four changed Settings screenshots in light and dark themes.
- Reused the wire and cache checks from 47b50bfa because the encoding and cache did not change afterward. Reused
  Settings transfer coverage from dd6aa6cb except for the revised help, which ran again. One old test expected an
  immediate close after redraw. Updated it to require confirmation and verified the full selection passed.
- Formatting, changelog, instruction, TODO, test-delay and spec checks passed. The spec checker reported 381 warnings.
  The Linux GUI tests exercise Mac shortcut dispatch. No native Mac run or full workspace suite, given the targeted
  coverage and no changes to platform key bindings.

Recorded Linux runs used `python3 scripts/record-test-run.py --runner nextest … -- cargo nextest run --locked … -E …`
with four slots and no retries.

- Wire, cache, numbering and adoption passed in `b046f2b8-2309-4338-bf3d-d5ec8702855e`. Stale frames passed in
  `77a8e45f-1fd8-43ee-834e-968a12507e61`.
- Close and Stop passed in `3181dbeb-3d8d-4649-83d1-a966e5fa79d1` and `4b5f0b0e-f06d-41ea-8b1c-f85bcd643e6c`.
- The old redraw expectation failed in `9b8091b3-99c1-42a4-b769-ea972fcb5f07`. The corrected case passed in
  `22228c4d-9954-4563-a5d2-0027650713e3` and the tab and Settings selection passed in
  `6365d9c3-80a0-4f2d-88e2-365a6a9b6367`.
- Revised tab labels, Stop and Delete passed in `b54da1c9-fdb6-438b-87e1-8f605ed80b71`, the confirmation guard in
  `79dd9d48-1b33-4ceb-b396-7909547af59f` and final wording and recovery in `cec8e9e0-85e4-418d-82a1-7ec72db61bfa`.
- `python3 scripts/record-test-run.py … -- python3 scripts/check-gui-goldens.py --jobs 16 --update` passed in
  `494c4ed6-7d41-46e8-8053-fa5625aad39b` and after wording changes in `d1e63b20-9af6-4d57-9f6c-a475a76a60ef`.

### Review gate

Opus High reviewed each draft. Whole-stack spec review found, among other things, that a hidden shell could be reported
under a visible tab's name. Follow-up review caught a click that could bypass the new question. Both fixes passed
regression tests. The stack was reviewed, then verified by delta review. Gemini 4 Neon High prompted six wording fixes,
checked locally with the corresponding tests and screenshots.

### Landing

Main added a confirmation before replacing a session with an unsent draft. The merged Settings help and its test cover
both that exception and the one after a shell exits. The chat plan from this round changed the terminal reconnect
control without changing which tab receives Close.

The independent cross-plan review and full five-part review of the rebased tab changes found three cases to fix. A
refusal now uses the name on screen when the user acted, even if the next frame has a new number. Switching sessions
still posts the refusal immediately but preserves the short window in which a disappearing tab counts as a deliberate
close. When Close or Stop finds a newer terminal format and can't verify the process, it uses the existing upgrade
advice even if the terminal was merely busy on the previous attempt. The checks for permission to end a process are
unchanged.

The close attempt now outlives the pane, including when switching away drops it entirely. The app checks the time when
the tab disappears. Resetting the window’s connection to the helm clears the recent attempts without leaving a timer
running. The failure notice survives. The independent wording review suggested platform-specific help. I kept the Mac
safeguard against deleting a session and the Mac and Linux shortcuts for closing a tab together so the shared setting
explains both exceptions wherever you read it.

I added the shortcut rule to the operation store’s review checklist so changes to how long the app remembers a close get
checked against it. Only that reference and plan records changed after the 285-test run.

The Linux arm64 worker also ran the supervisor and end-to-end tests for tab close.

`cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(session_hosts::) | test(host_tabs::) | test(closing_a_placeholder) | test(closing_an_unreadable_tab)'`

All 52 tests passed at `93ef24aa` (run `b496e0f7-52cb-434d-b032-7f6ca27d7c55`). This includes the fresh protocol
mismatch without a known process. Subsequent edits left this code unchanged.

The independent reviewers checked the landing fixes in follow-up reviews of the changed code and tests.

The Linux arm64 test worker ran these selections through `python3 scripts/record-test-run.py --runner nextest` with four
slots. No runtime skips.

`cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor -p farhelm-proto --lib -E 'test(direct_agent) | test(reconnect) | test(tab) | test(terminal::set) | test(settings::) | test(hosts::) | test(host_terminals)'`

Passed 3,697 tests on the combined tree at `01546692` (run `b89c5c3b-7e3a-4f87-8a65-3f16a13eb1cf`). Reused for the
unchanged behavior. Later fixes got focused runs.

`cargo nextest run --locked -p farhelm-gui --lib -E 'test(action_notes::) | test(a_refusal_names_the_tab) | test(a_refused_close_still_counts) | test(a_recently_refused) | test(skip_confirmations_help)'`

Passed 29 tests at `c49d4054` (run `41438810-774c-4679-a47d-44b17317d6ca`) before the out-of-order reply fix.

`cargo nextest run --locked -p farhelm-gui --lib -E 'test(action_notes::) | test(a_refusal_names_the_tab) | test(a_refused_close) | test(a_close_refused) | test(a_refused_close_still_counts) | test(a_recently_refused) | test(skip_confirmations_help)'`

Passed 37 tests at `28261b30` (run `3210605a-4aa4-4ba3-a000-e4243b42d8cb`).

`cargo nextest run --locked -p farhelm-gui --lib -E 'test(action_notes::) | test(a_refusal_names_the_tab) | test(a_refused_close) | test(a_close_refused) | test(when_another_tab) | test(closing_tabs_in_a_row) | test(a_recently_refused) | test(skip_confirmations_help)'`

Passed 42 tests at `1c749bdb` (run `4cf838c4-6ddb-4002-a1c8-1ae32644bbfe`).

`cargo nextest run --locked -p farhelm-gui --lib -E 'test(action_notes::) | test(terminal::set::) | test(operations::)'`

Passed 285 tests at `0a7c5b2f` (run `d050c47c-a6b3-4d59-80ac-5ca7b86828d0`), including request number reuse after
recovery and clearing recent tab closes on reset.

On Linux x86-64, `python3 scripts/check-gui-goldens.py --jobs 16 --update` passed on the same initial tree (run
`0e89d511-8d62-45c6-8f1b-c077922bd370`). I inspected and published 12 chat question images with the revised spacing and
four Settings images with the combined help. Later fixes leave those scenes unchanged.

Both rebased stacks passed `python3 -B scripts/spec-for check` with 385 warnings for chat and 384 for the combined
stack. These include references to rules outside the citing module. The reviews checked the affected rules and found no
missing implementation responsibility to add. Rust formatting, `git diff --check`, instruction, TODO, test delay and
changelog checks passed. `dprint check` passed on changed Markdown. Its full run flagged six unchanged files in the Mac
test instructions and triage archive. I left them alone because they are outside these plans. Skipped manual CI, the
full workspace and native Mac tests because the focused Linux runs cover the interactions and platform key bindings did
not change.
