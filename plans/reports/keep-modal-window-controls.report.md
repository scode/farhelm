### What this was about

Opening a dialog could leave the window stuck over information you needed to fill it in. On Linux the window buttons
Farhelm draws stopped responding. Pressing the title bar could also close the quick switcher or Keyboard shortcuts.

### Things you should know

You can now move the window without closing a dialog or taking focus from it. The Linux title bar also accepts
double-clicks and its Minimize, Maximize or Restore, and Close buttons. Close still follows the normal close path for
that window. On Mac, you can drag or double-click the empty background of the title band. Tabs, text, buttons and the
sidebar resize edge behind the dialog stay inactive.

A title-bar gesture leaves the switcher and Keyboard shortcuts open. A later click on the backdrop still dismisses them.
Approval cards above a dialog keep taking answers.

### Open questions and possible follow-ups

None.

### PRs

- [#7076](https://github.com/scode/farhelm/pull/7076/changes) Keep window controls usable during dialogs.

### Checks run, reused and skipped

- All 301 selected tests passed on Linux x86-64 at `ebf85149f961` in recorded run
  `19bb8afe-e0ac-49e8-99ec-4dba2c412aa8`, with four slots and no retries. Used
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(approvals::region_tests::) | test(templates::armed_tests::) | test(desktop::) | test(layers_tests::) | test(shortcuts::tests::) | test(session_list::quick_switcher::tests::)'`
  to check window gestures, dismissal, approval cards, focus and shortcut sequences. The test checkout matched the final
  PR tree exactly. Reused the agent instruction check from `c3afaaa59066` because no file paths or instructions changed
  after it ran.
- Formatting, whitespace, changelog, spec structure, agent instructions and test-delay checks passed. Skipped the full
  suite and screenshots because the risk was pointer dispatch and dialog placement, both exercised through simulated
  windows. The Linux worker exercised Mac gesture decisions on simulated rows. It could not run the Mac-only real-row
  tests or verify native window movement on Mac.

### Review gate

Opus high found that a Mac title-bar press could bypass input tracking, leaving a delayed response free to move focus.
Window gestures now run after the app counts the press. Review also led to excluding covered dialogs and cards from drag
targets, using the same bar height for placement and the backdrop in tests, and adding coverage for activation,
approvals and dismissal. No in-app wording changed, so the wording review did not apply.

The full spec review caught a right-click or middle-click on the Mac title band dismissing a popup. A second reviewer
verified the corrections through `18773bfd5da6` in a clean delta review. Only the primary button can drag or zoom.
