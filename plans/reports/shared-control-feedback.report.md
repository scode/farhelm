### What this was about

A confirmation could look frozen for up to 20 seconds. Clicking a greyed-out button hid the explanation of why it was
unavailable. Several Copy buttons gave no sign that the click registered. On Linux, changing text size or copying the
folder or command could take the keyboard away from the terminal.

### Things you should know

- A question that waits for a reply now shows a spinner and “Working…”. Screen readers get one polite announcement per
  attempt. The question still waits for the reply so it can show a refusal or offer to forget a host. The wait and
  cancellation rules are unchanged.
- Pressing an unavailable control shows its help immediately, even after Tab with the mouse still. A surrounding menu
  takes precedence. Controls that answer a click themselves, such as Launch on an incomplete form, keep doing so.
- Shared Copy buttons show “✓ Copied” for 1.5 seconds. That confirms the click. Farhelm cannot verify that the system
  clipboard accepted the text. Short buttons reserve a little more room at rest so clicking leaves nearby controls in
  place. The confirmation disappears if the text to copy changes.
- On Linux, clicking the text size controls or copying the folder or command keeps typing in the terminal. Tab still
  reaches those controls.

### Open questions and possible follow-ups

No decision needed for this stack. The four reports are resolved in shared controls and removed from the effort index. I
recommend one separate follow-up. Copy table in agent replies still has its own handler that looks up the table when
clicked. It can find that the table has gone away. Check that the confirmation appears only when Farhelm actually writes
the table and that the button keeps its size. Other reports about which parts of a reply to copy need separate decisions
about content, so I would leave them for later.

### PRs

- [#7296](https://github.com/scode/farhelm/pull/7296/changes) Show progress while a confirmation waits.
- [#7301](https://github.com/scode/farhelm/pull/7301/changes) Show the reason when an unavailable control is pressed.
- [#7310](https://github.com/scode/farhelm/pull/7310/changes) Confirm copies in place and preserve keyboard focus.

### Checks run, reused and skipped

- Linux GUI tests ran with `cargo nextest run --locked -p farhelm-gui --lib`. All 175 prompt, Tensorlake and Replace
  tests passed at `e113a75f` (`a19ac2de-c17a-4af5-a7f2-63b21f58ea7b`). All 367 component, layer, focus and hover tests
  passed at `47c262c7` (`3c2f50fa-3525-4f29-81d8-cfcf52082dc1`). The combined selection added session pane, copy button,
  copy field and text size tests. All 1,034 passed on the revised stack at `ebd15d79`
  (`39635a53-e82f-42b0-a326-68070ef94234`). One earlier check ended with exit 143 before testing began. I reran the full
  selection.
- The first screenshot comparison showed 18 expected changes in nine light and dark scenes. I inspected them, including
  the narrow approval dialog. A full refresh reproduced them exactly. All 892 screenshots matched at `9eb59f76`
  (`bb03fc41-07c9-476a-9330-2bbfdfc43363`). I reused that comparison because subsequent changes affect screen reader
  announcements, their tests and the spec. The visible layout and text are unchanged.
- Rust and Markdown formatting, whitespace, spec, instruction, changelog and TODO checks passed. The test delay checker
  timed out once under load and passed on retry. Strict Clippy stopped on an existing large enum in the protocol crate.
  Ordinary all-target GUI Clippy completed with warnings only in unchanged code.
- Tests exercised both platform click policies on Linux. No native Mac run or full workspace suite. The changes concern
  shared GUI behavior and leave platform integration and host operations alone.

### Review gate

Opus reviewed each draft at high effort. I stopped hidden questions from animating and spinner ticks from refreshing the
chat, tested the surrounding menu and every affected control, and clarified who handles a copy click.

The whole stack was reviewed against the spec, then verified via delta review. A question that leaves the sidebar and
returns could repeat its announcement. It now announces progress only on the first accessible frame of each attempt. The
final user-facing text review found no wording issues.
