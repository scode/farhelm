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
