### What this was about

In agent chat, recalling or taking back a message could put the cursor at the start. Up could replace a paragraph while
you were moving through its wrapped lines. A voice recording finishing its upload could move the cursor or lose a
selection while you typed.

### Things you should know

Recalled and returned messages now open at the end. Keep pressing Up and Down to browse, even across long prompts.
Moving the cursor or selecting text gives the arrows back to the editor until you reach the first or last displayed row.
Down past the newest entry restores your draft, files and selections, including which end you were editing. Editing a
recalled prompt keeps the displaced draft in history.

A recording keeps the selection you have when the upload finishes. If the draft was empty and automatic sending is
withheld, typing starts before the added instruction. Undo removes the instruction and keeps the recording. As agreed,
during input method composition Farhelm attaches the recording alone and explains why it skipped the instruction.

### Open questions and possible follow-ups

At a line wrap, the end of one row and the start of the next share an insertion point. After restoring a draft or adding
audio the cursor can appear at the start of the lower row. Typing still goes between the same characters. The current
editor supports restoring the position but offers no way to choose which side to draw it on.

The keyboard shortcuts guide still describes the first and last lines. The next docs refresh should mention wrapped rows
and consecutive browsing. This plan leaves website documentation to that separate process.

### PRs

- [#7172](https://github.com/scode/farhelm/pull/7172/changes) keeps your place when browsing and returning prompts.
- [#7173](https://github.com/scode/farhelm/pull/7173/changes) preserves selections when recordings arrive.

### Checks run, reused and skipped

On Linux, the recorder ran
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(direct_agent::) | test(components::tests::dialog::) | test(components::tests::text_input::)'`
with four slots and no retries to cover chat and shared editor behavior. All 1,405 selected tests passed
(`f8a02133-3b67-4625-a157-83e12cc38a8b`). After review fixes all 1,407 passed (`dc315649-e8c3-4833-ba6a-4533e51b2a68`).
Diff, Rust and Markdown formatting, changelog, spec structure and test delay checks passed. The spec checker issued 366
warnings. Reused the second run at be7be1c824f5 for the final spec mapping edit because no code or tests changed.
Skipped the full workspace suite because only desktop prompt editing changed.

### Review gate

Independent Opus reviews led to fixes for scrolling long selections into view and pressing Up on the oldest entry, plus
checks of composition and recording completion while browsing prompt history. No in-app wording changed, so no wording
review was needed. The combined spec review found a missing link from the shared editor to the audio selection rule. I
added it and verified locally that a review of the editor alone now includes that rule.
