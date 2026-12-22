# HostSentence::folded_title ignores named_by_parent when truncated, duplicating labels on narrow recording rows

Reviewed commit: 8ed204b2ee85179eb357104fcd09b6d8ac5b5692

## TLDR

When a folded voice recording row or a queued/sending voice recording row is narrow enough to truncate with an ellipsis,
assistive technology and the test bridge see two nested labels for the same row: the enclosing row label with its
collapsed/queued/sending state, plus an inner child repeating the bare recording title.

## Details

Bucket: `other` (accessibility tree duplicate label on narrow truncated recording rows; no missing announcements or
functional loss).

From the trailing review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only. Independently corroborated by `direct-agent-readable-replies`
(`c1`) on `47a0a6f85288a3a81cad91b8d58f3862e950823b`.

### `HostSentence::folded_title` emits `Role::Label` unconditionally on truncation

Reviewer record `voice-prompt-folding/l3` (finding, log line 13); location:
`crates/gui/farhelm-gui/src/host_text.rs:667-672` at `8ed204b2` (`host_text.rs:777-782` at `47a0a6f8`).

- Reviewed commit: `8ed204b2ee85179eb357104fcd09b6d8ac5b5692` (still present at
  `47a0a6f85288a3a81cad91b8d58f3862e950823b`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Affects only truncated (`line.width > width`) rows whose sentence uses `.named_by_parent()`. Cross-group
  verification confirmed no `#5896`/`#5898` caller passes `.named_by_parent()` into `folded_title`.

Commit `8ed204b2` introduced the only two callers that pass `.named_by_parent()` sentences into
`DirectAgentView::folded_title` -> `HostSentence::folded_title`:

1. `DirectAgentView::row` (`direct_agent/view.rs:5604-5616` at `8ed204b2`), where the enclosing drawer head owns
   `.role(Role::Label).aria_label(sentence.clone().text(", collapsed").accessible_name())`.
2. `DirectAgentView::waiting_prompt` (`direct_agent/view.rs:6753-6765` at `8ed204b2`, `view.rs:6909-6920` at
   `47a0a6f8`), where the enclosing `div` owns
   `.role(Role::Label).aria_label(title.clone().text(suffix).accessible_name())`.

When the title overflows the available width (`line.width > width`), `HostSentence::folded_title`
(`host_text.rs:777-782` at `47a0a6f8`) ignores `self.named_by_parent` and unconditionally builds:

```rust
div()
    .id(self.id.clone())
    .role(Role::Label)
    .aria_label(self.accessible_name())
    .child(StyledText::new(shown).with_highlights(highlights))
    .into_any_element()
```

Compare `HostSentence::render` (`host_text.rs:1190` at `47a0a6f8`), which checks
`let name = (!self.named_by_parent).then(|| self.accessible_name());`.

Fix: Guard `.role(Role::Label).aria_label(...)` in `HostSentence::folded_title` on `!self.named_by_parent`, matching
`HostSentence::render`.

### Provenance

Trailing code review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-prompt-folding/l3` (finding), group `voice-prompt-folding`, findings log line 13
