# Closing a direct-agent surface leaves the put-back note claiming the prompt is in the editor

Reviewed commit: ff174b181d8687e1419254ed7cbb20aa3cbde200

## TLDR

If a reconnect or refusal puts a prompt back into the editor and the agent then exits, fails setup, or loses its
session, the editor disappears and is replaced by the closed status line, yet the warning above it still says "it is
back in the editor" with no editor on screen and no control capable of clearing it.

## Details

Bucket: `other`. From the trailing review of
`847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90..ff174b181d8687e1419254ed7cbb20aa3cbde200` (run
`39098e91-ece4-443f-9ed1-a97b4fecbce1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `DirectAgentView::drop_unsendable` omits `put_back_gone()` when no new unsendable prompt replaces `self.unsent`

Reviewer record `prompt-notes-attachments-and-status/f4` (finding, log line 4); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:2406-2423`.

- Reviewed commit: `ff174b181d8687e1419254ed7cbb20aa3cbde200` (interaction between
  `b19850ef13a97f8ed895f4ccb8a81634a9fde586` `#5656` and `8545f9231432c769c76ad8d1f83848911f05173b` `#5660`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

Commit `b19850ef13a97f8ed895f4ccb8a81634a9fde586` (`#5656`) introduced `put_back_gone()` to retire `Unsent::Restored`
(`"...; it is back in the editor."`, keeping `Unsent::Others(more)` if additional prompts are in history) when the
editor is emptied or cleared.

When the surface closes (`DirectAgentOutput::Exited`, `DirectAgentPhase::Failed`, or `DirectAgentPhase::SessionLost`),
`DirectAgentView::drop_unsendable` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:2406-2423`) only overwrites
`self.unsent` when `self.restore` or `self.in_flight` holds a prompt:

```rust
let restore = self.restore.take().map(|restore| (restore.text, restore.attachments));
let first = restore.or_else(|| self.in_flight.pop_front().map(InFlight::handed));
self.in_flight.clear();
if let Some(prompt) = first {
    self.unsent = Some(Unsent::Dropped(closed, prompt));
}
```

When a prompt was already put back into the editor on an earlier draw (`self.restore` is `None` and `self.in_flight` is
empty), `first` is `None`, so `self.unsent` stays `Some(Unsent::Restored { why, more })`. Meanwhile `composer()`
(`view.rs:5305-5307`) returns `None` whenever `self.closed().is_some()`, replacing the editor with the closed status
line (`ended`) plus any `closed_chips()` (`#5660`).

`prompt_warnings()` (`view.rs:5684-5725`) continues to render `Unsent::Restored` above the closed line
(`"The connection dropped before this prompt was confirmed; it is back in the editor."` or `REFUSED_TEXT` /
`RETRACTED_TEXT`) when no editor is drawn. Moreover, because `self.composer` still holds the hidden draft text in
memory, even removing the last visible chip on the closed surface (`remove_chip` -> `retire_put_back_if_emptied` ->
`!self.has_draft(cx)`) sees the hidden composer text and leaves the stale `"it is back in the editor"` note stuck on
screen with no way to dismiss it.

How to verify: inspect `crates/gui/farhelm-gui/src/direct_agent/view.rs:2406-2423,5305-5307,5684-5725`, or add a GPUI
test that puts a prompt back into the editor (drawing a frame so `self.restore` settles into `Unsent::Restored`), then
delivers `DirectAgentOutput::Exited`.

Fix: in `drop_unsendable` (`view.rs:2420-2422`), add an `else { self.put_back_gone(); }` branch so `Unsent::Restored`
retires when the editor closes (keeping `Unsent::Others(more)` when `more.count > 0`, or `None` otherwise; the draft
itself remains kept in `drafts::PromptDrafts` per `R-F8PMQ` and chips remain visible via `closed_chips` per `R-1S9PD`).

### Provenance

Trailing code review of `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90..ff174b181d8687e1419254ed7cbb20aa3cbde200` (run
`39098e91-ece4-443f-9ed1-a97b4fecbce1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `prompt-notes-attachments-and-status/f4` (finding), group `prompt-notes-attachments-and-status`, findings log line 4
