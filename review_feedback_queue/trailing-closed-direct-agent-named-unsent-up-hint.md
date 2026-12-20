# Closed direct-agent surface still shows `(Up)` recall hints in `Unsent::Named` notes

Reviewed commit: cd41810293663d8cb52501a1b3794ccbb16d915a

## TLDR

When a directly integrated agent closes while a warning names a prompt that went to prompt history beside an existing
draft (or counts extra prompts beside a named prompt), the warning still tells you to press Up to recall it even though
the closed status line has replaced the editor and Up does nothing.

## Details

Bucket: `other` (minor UI wording inaccuracy on a closed surface; no data loss, security impact, or blocked action).
From the trailing review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `DirectAgentView::prompt_warnings` passes `closed` to `Unsent::Others` but not `Unsent::Named`

Reviewer record `gui-session-pane-and-host-error/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:5791-5805`.

- Reviewed commit: `274581c8466adfc168f352c382fb289a0ff925d4` (group commit `cd41810293663d8cb52501a1b3794ccbb16d915a`,
  `#5751`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

Commit `cd41810293663d8cb52501a1b3794ccbb16d915a` updated `DirectAgentView::prompt_warnings`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:5788-5790`) to pass `self.closed().is_some()` to `others_unsent_text`
(`view.rs:529-542`) so `Unsent::Others` omits ` (Up)` when the closed status line replaces the editor. The new test
`clearing_the_editor_leaves_the_notes_naming_prompts_never_put_back`
(`crates/gui/farhelm-gui/src/direct_agent/tests.rs:3214-3216`) checks that `Unsent::Named` notes survive closure, but
only exercises `HandedBack::CutOff` with `more.count == 0` (`UNSENT_NAMED_TEXT` has no `Up` hint).

In `view.rs:5791-5805`, `Unsent::Named` still calls `named_text(*why, more.count, *files)` (`view.rs:589-609`) and
`more_unsent_text(*why, *more, false)` (`view.rs:503-523`) without checking `self.closed().is_some()`. On a closed
surface (`render_composer` returns `None` at `view.rs:5370` and `on_vertical_if` at `view.rs:5401` is unmounted):

1. `HandedBack::Retracted` and `HandedBack::Refused` still display `(Up recalls it)` or
   `(press Up to recall, and re-attach ...)` (`view.rs:576, 580, 599, 602`).
2. Any `Unsent::Named` with `more.count > 0` (including `HandedBack::CutOff`) still appends
   `... in the prompt history (Up)...` (`view.rs:512-521`).

Fix: pass `closed: bool` (`self.closed().is_some()`) into `named_text` and `more_unsent_text` for `Unsent::Named` so
closed surfaces omit the `Up` hint consistently across both `Unsent::Others` and `Unsent::Named`.

### Provenance

Trailing code review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `gui-session-pane-and-host-error/f1` (finding), group `gui-session-pane-and-host-error`, findings log line 1
