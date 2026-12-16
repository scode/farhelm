# composer_pasted ends a history walk without retiring Unsent::Restored

Reviewed commit: ff174b181d8687e1419254ed7cbb20aa3cbde200

## TLDR

If a reconnect puts a prompt back into the editor, you press Up to walk to an earlier prompt whose command name contains
escaped characters, and you paste the identical text over that command name, the history walk ends and discards the
set-aside put-back prompt — yet the warning above the editor still claims the put-back prompt is back in the editor.

## Details

Bucket: `other`. From the trailing review of
`847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90..ff174b181d8687e1419254ed7cbb20aa3cbde200` (run
`39098e91-ece4-443f-9ed1-a97b4fecbce1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `DirectAgentView::composer_pasted` `touched` branch clears `self.history` without `put_back_gone()` or `cx.notify()`

Reviewer record `prompt-notes-attachments-and-status/f5` (finding, log line 10, discovered during Turn 2 cross-group
synthesis); location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:4303-4317`.

- Reviewed commit: `ff174b181d8687e1419254ed7cbb20aa3cbde200` (interaction between
  `829d55261fee820be5b4a078b24477e475d85521` `#5647` and `b19850ef13a97f8ed895f4ccb8a81634a9fde586` `#5656`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

Commit `b19850ef13a97f8ed895f4ccb8a81634a9fde586` (`#5656`) updated `composer_changed`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:3591,3615-3619`) so that any edit during a history walk
(`let walked = self.history.take().is_some();`) retires `Unsent::Restored` via `self.put_back_gone()` when
`self.chips.is_empty()`, because ending the walk discards the set-aside put-back draft permanently.

However, `DirectAgentView::composer_pasted` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4303-4317`) has a second
path that ends a history walk and persists the walked entry as the draft without triggering `composer_changed` (when
pasting text identical to what it replaces over an escaped command name, where Kit raises no `InputEvent::Change`):

```rust
if touched {
    self.slash.completed = self
        .slash
        .completed
        .take()
        .and_then(slash::Completed::fallback);
    self.history = None;
    self.keep_draft(cx);
}
```

Because `self.history = None` discards the set-aside put-back draft without checking `walked && self.chips.is_empty()`
and calling `self.put_back_gone()` (and `cx.notify()`), `Unsent::Restored` stays visible claiming the put-back prompt is
still in the editor even though the set-aside prompt is gone and Down can no longer bring it back.

How to verify: inspect `crates/gui/farhelm-gui/src/direct_agent/view.rs:3591-3619,4303-4317`, or add a GPUI test where a
put-back prompt is in the editor (no chips), the user presses Up to an earlier prompt with an escaped command name, and
pastes the exact same escaped command name over it.

Fix: in `composer_pasted` (`view.rs:4315-4317`), capture `let walked = self.history.take().is_some();`, call
`if walked && self.chips.is_empty() { self.put_back_gone(); }`, and call `cx.notify()`, matching `composer_changed`.

### Provenance

Trailing code review of `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90..ff174b181d8687e1419254ed7cbb20aa3cbde200` (run
`39098e91-ece4-443f-9ed1-a97b4fecbce1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `prompt-notes-attachments-and-status/f5` (finding), group `prompt-notes-attachments-and-status`, findings log line 10
