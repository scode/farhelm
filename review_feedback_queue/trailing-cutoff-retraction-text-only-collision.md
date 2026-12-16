# Cut-off retraction settlement compares text alone, colliding on attachment-only prompts

Reviewed commit: ff174b181d8687e1419254ed7cbb20aa3cbde200

## TLDR

If you press Escape to pull back a queued file-only prompt (no text) and the connection drops before the host confirms
the pull-back, any earlier file-only prompt in the conversation causes Farhelm to assume your prompt may already have
been sent even when the complete transcript proves it was not. Instead of putting the prompt's files back into your
empty editor, Farhelm drops the chips and warns you to re-attach them.

## Details

Bucket: `other`. From the trailing review of
`847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90..ff174b181d8687e1419254ed7cbb20aa3cbde200` (run
`39098e91-ece4-443f-9ed1-a97b4fecbce1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `DirectAgentView::settle_stale` uses `transcript.prompts()` instead of `sent_prompts()` for cut-off retractions

Reviewer record `prompt-notes-attachments-and-status/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:2236-2240`.

- Reviewed commit: `ff174b181d8687e1419254ed7cbb20aa3cbde200` (left unupdated in
  `7c9a98ba4afea40c1edb6fc885a4feb96180fe25` `#5652`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

Commit `7c9a98ba4afea40c1edb6fc885a4feb96180fe25` (`#5652`) updated cut-off send settlement (`settle_cut_off` at
`crates/gui/farhelm-gui/src/direct_agent/view.rs:2297-2316`) and replacement-run matching (`reached_the_supervisor` at
`view.rs:2340-2346`) to compare `(text, attachments)` via `Transcript::sent_prompts()` / `Transcript::last_prompt()`,
because attachment-only prompts all share empty text `""`.

However, `DirectAgentView::settle_stale` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:2231-2248`) still checks a
cut-off retraction against the transcript by text alone:

```rust
let held = self.transcript.held().iter().any(|prompt| {
    prompt.text == retracting.text && prompt.attachments == retracting.attachments
});
if !held {
    let shown = self.transcript.earlier_omitted()
        || self
            .transcript
            .prompts()
            .any(|prompt| prompt == retracting.text);
```

While `held` compares both `text` and `attachments`, `shown` calls `self.transcript.prompts()` (which yields only
`text: &str`, `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:865-870`) instead of
`self.transcript.sent_prompts()`.

When a conversation already contains an earlier attachment-only prompt (`text: ""`, `attachments: ["/srv/up/a.txt"]`)
and the user retracts a different queued attachment-only prompt (`text: ""`, `attachments: ["/srv/up/b.txt"]`) across a
reconnect where the host did retract it (so it is neither held nor present in the full transcript), `shown` evaluates to
`true`. `settle_stale` routes the prompt to `maybe_sent` instead of `never_sent`, pushing `""` to `self.cleared` (prompt
history, which does not preserve chips) and displaying `Unsent::Named` (`1 file to attach again`) instead of restoring
the chip to the empty editor.

Spec wording note: `R-A70GF` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:125-126`) and `R-DBDAA`
(`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:99-100`) also still say "with no prompt of its text" for cut-off
retractions, whereas `#5652` updated the cut-off send sentence in `R-A70GF` to "has its text and attachments".

How to verify: inspect `crates/gui/farhelm-gui/src/direct_agent/view.rs:2231-2248`, or add a GPUI test with an earlier
attachment-only prompt in the snapshot (`earlier_omitted: false`) and a retracted attachment-only prompt with a
different attachment path cut off by reconnect.

Fix: update `settle_stale` at `view.rs:2237-2240` to check
`self.transcript.sent_prompts().any(|(text, attachments)| text == retracting.text && attachments == retracting.attachments.as_slice())`,
update `R-A70GF` and `R-DBDAA` wording from "of its text" to "with its text and attachments", and add a regression test.

### Provenance

Trailing code review of `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90..ff174b181d8687e1419254ed7cbb20aa3cbde200` (run
`39098e91-ece4-443f-9ed1-a97b4fecbce1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `prompt-notes-attachments-and-status/f1` (finding), group `prompt-notes-attachments-and-status`, findings log line 1
