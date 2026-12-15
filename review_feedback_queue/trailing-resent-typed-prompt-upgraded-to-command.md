# Resending a recalled typed prompt or fallback upgrades its send record to `Sent::Command` and escapes literal `<U+`

Reviewed commit: 2f38931ed43dd21b510c24c7b0be669b4ed99f2a

## TLDR

If you type and send a literal prompt whose first word matches an advertised agent command containing `<U+` (for
example, `/evil<U+202E>cmd x`), recall it from prompt history, and press Enter to send it again, Farhelm reclassifies
that prompt as having been sent as the agent's command instead of as typed. The next recall or put-back after a
reconnect then rewrites your text to `/evil<U+003C>U+202E>cmd x`, and if the agent withdraws that command before you
press Enter, Farhelm sends the altered text.

## Details

Bucket: `other`. From the trailing review of
`fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `Completed::sent_name` does not distinguish literal first-word/fallback prompt guards from actual command completions

Reviewer record `prompt-history-and-editor/f2` (finding, log line 2); location:
`crates/gui/farhelm-gui/src/direct_agent/slash.rs:1210-1215` (at tip `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`).

- Reviewed commit: `2f38931ed43dd21b510c24c7b0be669b4ed99f2a` (still present at
  `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`)
- Suggested bucket: `other` (narrow trigger requiring an advertised literal `<U+` command name matching a manually typed
  prompt; reviewer noted it could move to `high` only if mutating resent literal `<U+` prompts were judged material UX
  degradation)
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

`Completed::sent_name` (`slash.rs:1210-1215`) returns `Some(self.name.as_str())` whenever `meta.commands` contains a
command equal to `self.name`:

```rust
pub(crate) fn sent_name(&self, meta: &SessionMeta) -> Option<&str> {
    meta.commands
        .iter()
        .any(|command| command.name == self.name)
        .then_some(self.name.as_str())
}
```

`Completed` does not distinguish a record created for an actual agent command name (`Completed::of`, `reading` for
`Sent::Command` / `advertised_name`) from a first-word prompt-intent guard created by `first_word` (`slash.rs:936-964`,
used for `Sent::Typed`, unproven no-hidden `Sent::Unknown`, and the fallback of an edited unplaced stretch at
`slash.rs:890-894`).

Trace:

1. Agent advertises `evil<U+202E>cmd` (literal ASCII, as in `look_alike_commands()`).
2. User manually types `/evil<U+202E>cmd x` and presses Enter (`view.rs:2633` sends with `command = None`, recording
   `Sent::Typed`).
3. User presses Up: `read_back` (`view.rs:3238-3246`) reads `Sent::Typed`; `put_back` calls
   `first_word("/evil<U+202E>cmd x", "evil<U+202E>cmd x", false)` -> displays `"/evil<U+202E>cmd x"` with
   `Completed { name: "evil<U+202E>cmd", spelled: "/evil<U+202E>cmd", restored: true, fallback: None }`.
4. User presses Enter to resend (or resends an edited recalled prompt whose first word still matches):
   `view.rs:2627-2631` takes `by_completion` and computes `command = completed.sent_name(meta)` ->
   `Some("evil<U+202E>cmd")`, overwriting `Sent::Typed` with `Sent::Command("evil<U+202E>cmd")`.
5. User presses Up again (or the link drops and the prompt is put back): `read_back` reads `Sent::Command`; `reading`
   (`slash.rs:909`) escapes `<U+` and displays `"/evil<U+003C>U+202E>cmd x"`, violating `R-3K9DF` / `R-67S0N` /
   `R-51AQN` ("a prompt that went out as the user typed it holds no name Farhelm wrote and comes back exactly as it
   went"). If the agent withdraws `evil<U+202E>cmd` before Enter, `Completed::run` sends `"/evil<U+003C>U+202E>cmd x"`
   instead of what the user typed.

The same promotion occurs when resending a prompt previously sent as shown after a hidden command was withdrawn
(`slash.rs:851-853`) if the agent later advertises the literal look-alike name, or when sending after an unplaced
stretch falls back to its first-word `Completed` record (`slash.rs:890-894`).

How to verify: in a test with `look_alike_commands()`, type `/evil<U+202E>cmd x`, press Enter (confirm `sent_command` is
`Some(None)`), press Up (editor shows `/evil<U+202E>cmd x`), press Enter again, check `sent_command` (now
`Some(Some("evil<U+202E>cmd"))`), and press Up again (editor now shows `/evil<U+003C>U+202E>cmd x`).

Fix: track in `Completed` whether `name` is an actual agent command name (`true` for `Completed::of` and `reading` from
`Sent::Command` / `advertised_name`, `false` for `first_word` and `fallback`), and have `Completed::sent_name` return
`None` when the record is only a literal prompt-intent guard.

### Provenance

Trailing code review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `prompt-history-and-editor/f2` (finding), group `prompt-history-and-editor`, findings log line 2
