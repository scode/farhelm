### What this was about

Clicking an explanation in Settings could grant folder trust across hosts or turn conversation hooks back on while
someone was trying to copy the path to remove them. Both switches save immediately.

### Things you should know

Only the switch and its short label now change the setting. The agent icon and explanatory paragraphs sit outside the
click target. The switch is now beside its label on the left. The full explanations stay available to screen readers.
Selecting and copying text also works while Settings waits for the saved choice. A slower file copy started earlier
cannot overwrite that copy.

### Open questions and possible follow-ups

None.

### PRs

- [#6888](https://github.com/scode/farhelm/pull/6888/changes) separates the explanations from the switches.

### Checks run, reused and skipped

- On Linux, 584 Settings tests passed before review (c025ccdc-a35a-462c-907f-de211da404b0). After review, all 689
  selected tests passed (35982a58-18d3-4fab-ba6e-b3422ba55c72). Both ran `cargo nextest run --locked -p farhelm-gui`
  with four slots and no retries. The second run added the dialog layer and checkbox tests. The tests exercise
  selection, copying, label clicks, Space, accessible descriptions and the save requests. They dispatch the Mac Edit
  menu action on Linux. The native Mac menu itself was not exercised because the change is in shared action handling.
- `python3 scripts/check-gui-goldens.py --jobs 16 --update` on Linux produced 820 images
  (69b52662-e3b4-4ebe-9089-4dcb9933cea8). I inspected and refreshed the 12 changed references for six agent pages in
  both themes.
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` passed before and after review. One interrupted
  attempt returned no result. Rust formatting, Markdown formatting on the changed entries, whitespace, instruction, spec
  structure, test delay and changelog checks passed with existing warnings. The runtime checks cover 9cafdedb, before
  the screenshot references and archive link were added. Those data changes do not affect the compiled controls.

### Review gate

Opus High found that copying with focus on the dialog could bypass clipboard tracking. The fix covers that focus state
and the Edit menu, keeps the label's usual contrast and updates the comments and screenshots. User-facing text review
was skipped because no in-app wording changed. Spec review deferred to landing (#6855).
