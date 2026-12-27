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
