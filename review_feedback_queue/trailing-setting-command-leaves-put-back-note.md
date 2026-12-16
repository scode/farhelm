# Successful /model or /effort empties the editor while leaving the put-back note visible

Reviewed commit: ff174b181d8687e1419254ed7cbb20aa3cbde200

## TLDR

When a reconnect puts an unconfirmed prompt back into the editor, replacing it with a setting command such as
`/model carbon` or `/effort high` (or recalling one with Up) and pressing Enter empties the editor while the warning
above it still says the prompt "is back in the editor".

## Details

Bucket: `other`. From the trailing review of
`847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90..ff174b181d8687e1419254ed7cbb20aa3cbde200` (run
`39098e91-ece4-443f-9ed1-a97b4fecbce1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `DirectAgentView::run_slash` leaves `Unsent::Restored` on setting commands, and `#5656` left `R-A70GF` stale

Reviewer record `prompt-notes-attachments-and-status/f3` (finding, log lines 3 and 13); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:3998-4005`.

- Reviewed commit: `ff174b181d8687e1419254ed7cbb20aa3cbde200` (introduced in `b19850ef13a97f8ed895f4ccb8a81634a9fde586`
  `#5656`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none` (related to `trailing-r-a70gf-summary-dropped-setting-changes.md`, which tracks `R-A70GF`'s
  summary dropping the pre-`#5656` setting-changes clause; this item covers `#5656`'s runtime bug and unupdated
  `R-A70GF` detail)

Commit `b19850ef13a97f8ed895f4ccb8a81634a9fde586` (`#5656`) retired `Unsent::Restored` (`UNSENT_TEXT`:
`"The connection dropped before this prompt was confirmed; it is back in the editor."`, `view.rs:480-481`, plus
`REFUSED_TEXT` / `RETRACTED_TEXT`) whenever the editor is emptied of text and chips (`retire_put_back_if_emptied`) or
`/clear` runs (`put_back_gone`), so the note does not falsely claim a prompt sits in an empty editor.

However, in `DirectAgentView::run_slash` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:3997-4008`), dispatching a
setting command (`Run::SetConfig`, i.e., `/model` or `/effort`, where `clear == false`) unconditionally clears the
editor and drops any history walk:

```rust
handle.input(attachment, vec![input]);
state.set_text("", window, cx);
if clear {
    self.put_back_gone();
}
self.history = None;
self.keep_draft(cx);
```

Because `state.set_text("", ...)` raises no `composer_changed` event and `put_back_gone()` is gated on `if clear`,
running `/model <choice>` or `/effort <choice>` after replacing a put-back prompt (or walking up to a recalled
`/model ...` command) leaves the editor completely empty (zero text, zero chips, empty kept draft) while `self.unsent`
stays `Some(Unsent::Restored { .. })`, displaying
`"The connection dropped before this prompt was confirmed; it is back in the editor."` over an empty editor.

Spec staleness (`R-A70GF`, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:149-151`): `#5656` did not update
`R-A70GF` at all (neither documenting `Unsent::Restored` retirement / `Unsent::Others` nor listing its 8 new tests in
`enforced_by`), leaving `R-A70GF:149-151` stating "A setting change such as `/model` or `/effort` sends no prompt and
settles none, so it leaves every note this rule describes in place, whether it goes through or is refused: a prompt put
back or named beside a draft, one named as uncertain at `/clear`, and the first of the prompts dropped." That wording
predates `#5656` and contradicts it whenever a successful setting change leaves no text and no chips in the editor.

How to verify: inspect `crates/gui/farhelm-gui/src/direct_agent/view.rs:3997-4008` and
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:149-151`, or add a GPUI test where a put-back prompt is replaced
with `/model <choice>` (or walked via Up) and dispatched with Enter.

Fix: in `run_slash` after `state.set_text("", window, cx)` and `self.history = None`, call
`self.retire_put_back_if_emptied(cx)` in the `!clear` branch (retiring `Unsent::Restored` to `Unsent::Others` or `None`
when neither text nor chips remain, while preserving it if chips remain and keeping `Unsent::Named`, `Unsent::Dropped`,
`Unsent::Replaced`, and `uncertain_before_clear` intact), and update `R-A70GF` in
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` to document `Unsent::Restored` retirement and `#5656`'s tests.

### Provenance

Trailing code review of `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90..ff174b181d8687e1419254ed7cbb20aa3cbde200` (run
`39098e91-ece4-443f-9ed1-a97b4fecbce1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `prompt-notes-attachments-and-status/f3` (finding), group `prompt-notes-attachments-and-status`, findings log lines 3
  and 13
