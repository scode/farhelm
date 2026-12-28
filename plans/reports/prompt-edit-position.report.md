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

### Landing

Recalled and returned messages now open with the cursor at the end, and a finished recording no longer moves your cursor
or selection. I changed nothing in the plan's code.

This was the only plan in the round. Since it was based, main had gained only planning text, so nothing that landed
could affect it. The change I merged is the one the executor delivered. An independent reviewer read it against what
main gained and found no conflict. Because the executor had already had all of it reviewed, a second one checked it
against only the rules for the desktop app, and looked for bugs in general. Neither asked for a change. I read the
change and its tests myself too.

**Up can seem stuck on your oldest message.** Say you recall the oldest one and it fills several rows. The cursor is at
the end, and pressing Up again does nothing, because there is nothing older to show. Press Left or click in the text
first, and Up then moves through its rows. This follows from the choice to keep browsing until you move or edit. Letting
that second Up move the cursor instead would mean that one press too many ends the browsing. I left it because it is
what you agreed to, and it has no TODO entry.

The two points the executor left open still stand. At the exact point where a line wraps, the cursor can be drawn on the
lower row, because the editor offers no way to choose the row. The keyboard shortcuts guide still describes the first
and last lines, and is left for the next docs refresh. Neither has a TODO entry.

**Run at landing.** The executor had run the chat and text editor tests. Other parts of the app share that editor, so I
ran all of the desktop app's unit tests. All 7,567 passed on a Linux cloud machine, because the test worker couldn't be
reached (`96eeeedd-aa2b-47ca-8da8-0a21a4274a15`). Another 19 are marked to run only on request, so this run left them
out. One of them is the screenshot comparison, which I ran separately. The full Linux screenshot comparison matched
(`425496bd-b979-40e0-95d8-138aa50e01e9`). A lint of the whole project passed. I turned off three style rules that
earlier landings found main already breaks. The formatting, whitespace, specification, TODO, changelog, instruction and
test delay checks passed.

**Reused.** My own unit test, screenshot and lint runs. They ran before I moved the change onto the latest main. They
still count, because main had gained only planning text and the change itself stayed the same. I ran the other checks
again afterwards.

**Skipped.** End-to-end, helm, supervisor and command line tests, because only the desktop app changed. I ran nothing on
a Mac.

```sh
cargo nextest run --locked -p farhelm-gui --lib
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
