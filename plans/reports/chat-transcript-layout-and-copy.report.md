### What this was about

In a long chat, an arriving reply could move the text under a selection. There was no scrollbar and no jump button until
more lines arrived. Wide tables had arrows that ignored clicks, and copying a table gave no confirmation. Replies looked
flat, thoughts could start blank or show raw formatting, and missing history or an empty tool drawer gave no
explanation.

### Things you should know

Selecting text now pauses following. Release resumes it unless you scrolled up or opened work to inspect it. The
scrollbar uses the existing padding. **↓ Latest** moves aside for a wide table's arrows even when a form leaves little
space. Each click pans three quarters of the visible table. **✓ Copied** stays on that table for 1.5 seconds.

Heading levels 1 through 3 each have a distinct style. The rest share one. Thoughts start at the first visible line and
show emphasis and inline code. Fenced examples and Markdown links in thoughts keep their spelling when copied.

The history notice explains the size limit. It cannot restore discarded messages. Empty tool drawers distinguish a
pending result, a finished call with nothing to show and a missing finish. A hidden result can still exist. For example,
older saved calls may lack a count of images left out. New ACP calls count unsupported content, and an unreadable edit
keeps a partial result from looking like the full edit total.

### Open questions and possible follow-ups

The eight findings are resolved. The shared scrollbar and copy confirmation fit this chat too. Of the 14 remaining
conversation findings, I recommend planning one next step on selecting text beyond the visible pane. Holding a selection
steady still leaves readers using the wheel to extend it across screens. Decide how dragging at the edge should scroll
before tackling finer selection or copying Markdown. Those change what gets copied and fell outside this plan.

I recommend deferring two findings excluded in triage because they would change existing product rules.

- After someone types a custom answer, the conversation can show “Other” beside “Lemonade”. Using the nearby
  multiple-choice question would make the answer easier to recognize, but the agent may have sent two independent
  fields. Keep the supplied label until the agent can say which question the answer belongs to.
- When a work group contains only two reads, opening “2 reads” can reveal another “2 reads”. Skipping that inner group
  would save a click. The current two levels preserve separate choices about what stays open. Decide how to preserve
  those choices as work arrives or older lines drop out before combining the headings.

### PRs

- [#7418](https://github.com/scode/farhelm/pull/7418/changes) keeps chat steady during selection and adds the scrollbar
  and jump button.
- [#7422](https://github.com/scode/farhelm/pull/7422/changes) confirms table copies and lets users click the scroll
  arrows.
- [#7432](https://github.com/scode/farhelm/pull/7432/changes) distinguishes headings, formats thoughts and explains
  missing history and tool details.

### Checks run, reused and skipped

The supervisor passed 292 tests for ACP and transcript limits. Of 1,399 affected GUI tests, 1,397 passed at ae6591e8.
Two expected the old empty drawer. Only their expectations changed, and both passed at c8c841c4. All screenshot
comparisons passed after updating the 12 compact chat pictures that gained **↓ Latest**. Formatting, changelog, test
delay, instruction, spec and TODO checks passed. The last edits only clarified specs, so I reused the runtime checks and
rechecked the specs and formatting.

Strict Clippy stopped on the existing size difference between protocol event variants. With that and two other existing
lint categories reported as warnings, all targets for the GUI and supervisor passed. All diagnostics were in unchanged
files. I left unrelated cleanup out and skipped the full workspace suite because the affected tests cover the changed
behavior.

### Review gate

Each draft passed independent review after fixes. The whole stack was reviewed, then corrected locally to align seven
spec statements with the reviewed behavior. The wording review proposed two changes to the table arrows. I kept “More
columns to the left” and “More columns to the right” as the plan explicitly requires those names for both hover help and
accessibility.

### Landing

This was the only plan in the round. Main gained chat recovery guidance, prompt and permission handling, keyboard
navigation and other changes to the same desktop controls. I kept the recovery guidance alongside the new drawer
behavior. Three other conversation findings had already been resolved on main, leaving 11 after this plan, down from the
14 in the delivery report.

The independent review of the changes together and the full three-part review of the rebased stack found cases that the
original tests missed. A tall form could leave only one line for the chat. Dragging down could then take you to the
oldest message. Growing an open conversation could also leave the scrollbar responding to the previous length. The
scrollbar now leaves room to drag and uses the same layout as the messages underneath it.

A command with 23 lines and an image can now have a 24th line explaining the missing image. When the agent corrects a
success to a failure, the preview switches from the first 12 lines to the last 12. Treating the old expansion control as
output could move the reader by 11 lines. The control no longer anchors that switch. An edit whose path is too long to
show still contributes to a known total when another part is omitted or the encoded result needs shortening. An
unreadable edit still means the total is unknown.

I closed the review entries for the preview jump and table copy confirmation. One wording issue remains in the queue. A
paragraph wrapping to eight lines can count as one new line. The plan explicitly keeps that count, and **↓ Latest** now
gets you back even when the count is zero.

The independent review of the combined changes covered all three versions. The full spec review was followed by two
independent reviews of the fixes. The last one confirmed that the edit count survives even when encoding forces the
first cut. The landing edits did not change the app's wording.

The SSH worker was unreachable. On an x86_64 Linux boat,
`cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor --lib` filtered to direct agents, Markdown, scrollbars,
transcripts, tables and selection passed 2,335 tests before repairs (0a8ec1c7-59de-4d03-b9ae-47602a9e4fe9) and 2,339
including the regressions at 9b807fa5 (4bbfe3c8-e866-47bb-afb3-2fea6dcf6961). The full
`python3 scripts/check-gui-goldens.py` comparison passed against all 892 references
(668cecbd-1aae-4d41-bcad-f168c48fdba7). I reused the GUI results at 9b807fa5 because only supervisor event fitting and
its tests changed afterwards.

On the final stack, the same nextest command filtered to the supervisor’s direct-agent tests passed all 821, including
six combinations of long paths, images, unreadable edits and size cuts (a912a54b-b69e-4a2d-ab3e-14c95c1d5f1f).

The spec, test delay, agent instruction, TODO, changelog, whitespace and formatting checks passed. I skipped another
strict Clippy run because the existing protocol warning still stops it, and the workspace and platform suites because
these changes are covered by the targeted tests and screenshot comparison.

The original delivery report omitted the exact commands and recorder IDs. The plan record identifies the original two
GUI failures as 40ea8667-7ce1-4770-8039-15f6dc4c4058. I couldn't establish full recorder IDs for the original
supervisor, retry and final screenshot passes from that record. The landing checks above cover those cases
independently.
