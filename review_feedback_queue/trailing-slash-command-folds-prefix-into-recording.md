# Choosing or completing a slash command can fold part of the command into a voice recording

Reviewed commit: 8ed204b2ee85179eb357104fcd09b6d8ac5b5692

## TLDR

When a voice recording with a slash-prefixed custom preamble is sitting in the prompt editor and the user picks or
Tab-completes a slash command from the menu, Farhelm can fold the leading prefix of the sent command inside the
collapsed Voice prompt row and display only the truncated tail of the command as the user's prompt.

## Details

Bucket: `other` (localized transcript-display bug requiring a slash-prefixed custom voice preamble that lands in the
draft before using the slash menu; the full command text still reaches the agent).

From the trailing review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Slash menu run/completion/fill paths preserve prefix `instruction` ranges via `follow_instructions`

Reviewer record `voice-prompt-folding/l1` (finding, log line 6); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:3268-3275,4343-4353,4534-4556` (at `8ed204b2`).

- Reviewed commit: `8ed204b2ee85179eb357104fcd09b6d8ac5b5692`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Source analysis only. Requires a slash-prefixed voice preamble (`VoicePreamble::parse` at
  `crates/farhelm-proto/src/voice.rs:116-129` allows `/`, and `R-27FD6`/`R-P8XKC` support slash-prefixed preambles) that
  lands in the draft without auto-sending (e.g., while an approval prompt is open, another chip is attached, or the tab
  was hidden).

Three slash-menu actions replace editor text with a command or completion without clearing `instruction` ranges, passing
the replacement through `follow_instructions` instead:

1. `DirectAgentView::send_prompt` (`view.rs:3268-3275`), called from `submit` (`view.rs:3150-3211`) and
   `click_slash_entry` (`view.rs:4265-4269`) when running an advertised `Entry::Agent` row (`Entry::run` at
   `slash.rs:688` returns `Run::Prompt(format!("/{}", name.raw()))`). `send_prompt` assumes `text` differs from
   `state.text(cx)` only by unescaping a command name and calls
   `follow_instructions(&mut recordings, &state.text(cx), &text)`. If the draft was `"/cl"` (instruction `0..3`) or
   `"/cle"` and the user chooses `"/clean"`, `follow_instructions("/cle", "/clean")` sees `prefix = 4, suffix = 0`,
   keeps `instruction = Some(0..3)`, and sends
   `SendPrompt { text: "/clean", recordings: [{ instruction: Some(0..3), .. }] }`. The echoed transcript folds `"/cl"`
   into the recording drawer and shows `"ean"` as the user's prompt.
2. `DirectAgentView::complete_slash` (`view.rs:4534-4556`) replaces editor text with `entry.completion()` (e.g.
   `"/clean "`) and calls `self.keep_draft(cx)` -> `follow_draft_edit` -> `follow_instructions`, retaining `Some(0..3)`
   inside `"/clean "`.
3. `DirectAgentView::run_slash` (`view.rs:4343-4353`) handles `Run::Fill` (`"/model "` or `"/effort "`) via
   `state.set_text_at_end(text, ...)` followed by `self.keep_draft(cx)`, likewise retaining any matching prefix
   instruction (e.g. `"/mo"`) inside `"/model "`.

This violates `CONTRACT/direct-agents.md` `R-MQKCY` ("Fold only an instruction Farhelm recorded inserting and the user
left unedited. Everything else in the prompt stays visible there.") and `direct_agent/INTERNALS.md` `R-04EA0`.

Fix: Call `forget_instructions(&mut recordings)` when sending a prompt produced by selecting/clicking a slash menu
`Entry::Agent` row, and call `forget_instructions(&mut self.recordings)` in `complete_slash` and `Run::Fill` before
`keep_current_ranges(cx)` (reserving `follow_instructions` in `send_prompt` strictly for unescaping an intact
`slash::Completed` command name in the editor's own draft).

### Provenance

Trailing code review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-prompt-folding/l1` (finding), group `voice-prompt-folding`, findings log line 6
