### What this was about

Dragging over a few words of an agent reply copied the whole paragraph. In a table it copied whole rows. In Antigravity,
Codex and Claude Code conversations, the highlight and clipboard now follow the characters you select in either
direction. A drag over “feature-sized PRs” copies those words without the reply age or extra breaks where the line
wraps.

### Things you should know

Release copies once and leaves the highlight for Copy. Double-click either half of “feature-sized” to take the whole
word. Triple-click to take a logical line or one table cell. Crossing cells keeps partial text at either end, with tabs
between cells and newlines between rows. Copy table still takes the full table.

The selection survives new text after it, including formatting completed later in a reply. A replacement or a narrower
pane hiding selected command text clears it. Widening the pane leaves newly visible words out of an earlier selection.
As agreed, a work heading copies as one summary. Separate status and time labels stay out.

### Open questions and possible follow-ups

- The agreed four-pixel threshold still lets a slipped click replace the clipboard with a few characters or a work
  summary. I kept that feedback open because changing the threshold or adding a notice would change the agreed gestures.
- When several characters share one glyph, the renderer gives us just its total width. We divide that width evenly for
  hit testing, so the pointer boundary can be approximate. More precision would require richer font measurements.
- Plan only the first history milestone next, in two changes. A user returning to a chat saw replies from the sixth
  onward and could no longer recall the original prompt with Up-arrow. We don't know where the loss occurred. This plan
  changes how you copy what's visible and leaves retention alone. Test reconnecting with a synthetic turn of 14 replies,
  142 commands and 37 file changes. First shorten older finished tool results only in the copy sent on reconnect,
  marking omissions so the original prompt and all replies can fit. The supervisor still has any retained detail, but
  reconnecting alone won't show it. Then apply that priority to what the supervisor keeps, where discarded detail
  becomes unrecoverable. Protect the newest 64 KiB of finished tool output in both steps. Reassess before storage or
  paging because the desktop can still trim history separately.

### The PRs

- [#7512](https://github.com/scode/farhelm/pull/7512/changes) lets you select parts of replies and table cells.

### Checks run, reused and skipped

At `90828bdae`, all 1,562 selected Linux tests passed with
`cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib -E 'test(/^(direct_agent::|host_text::|selection::)/)'`
(run `c0e6a323-e84f-4705-b8a6-9b5c2e66a411`). Pointer and clipboard tests cover all three agents with synthetic replies.
Rendered tests check the edges of the highlight in styled prose, right-to-left text and wrapped cells. Earlier runs
exposed pixel rounding in two assertions, stale folded text on resize and selection loss when bold text finished
streaming. The next round caught releases outside the pane and drags onto replaced rows. I fixed those cases and reran
the suite. No earlier passes were reused.

`cargo fmt --all -- --check`, `git diff --check`, `dprint check` on changed Markdown,
`python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check` (371 warnings, no errors),
`python3 scripts/check-agents-md.py`, `python3 -B scripts/todo-picker.py check` and
`python3 releasing/check-changelog.py format` passed.
`cargo clippy --locked -p farhelm-gui -p farhelm-grid-model --all-targets` passed with warnings on unchanged manifest
settings, enum sizes and test clones. I left those alone because they are unrelated to selection. The harness exercised
Mac activation and Copy routing on Linux. No Mac was configured to verify native font layout.

### Review gate

Opus reviewed the implementation. I addressed its findings on streaming replies, drag handling, clipped titles and test
coverage. The full spec review led to changes for interleaved replies, pinned headings, resizing during a drag and the
Copied confirmation. Independent reviews of the changes verified the corrections. A separate test of revealing a link
while the confirmation is visible remains optional. The review traced that path, and the regression test exercises a
change to the copied text through streaming output. No in-app wording changed, so I skipped the wording review.
