# `put_back` skips advertised-command escaping for leading-space look-alike names without a send record

Reviewed commit: 2f38931ed43dd21b510c24c7b0be669b4ed99f2a

## TLDR

If an agent advertises two commands whose names start with a space — one containing a hidden or direction-changing
character (such as ` <U+202E>cmd` raw) and one spelling that escape notation in plain text (` <U+202E>cmd` literal) —
recalling or putting back older prompts from before the current UI session (or from another viewer) displays both
identically in the editor as `/ <U+202E>cmd ...`, defeating the look-alike separation introduced by `#5617`.

## Details

Bucket: `highest` (uncertain `highest`/`high`/`other`; recorded in the higher bucket per the unattended trailing-review
rule). What the bucket rests on: agent-controlled look-alike spoofing violating `R-67S0N`/`R-3K9DF`/`R-51AQN` in the
same class as `#5617`. What would move it down to `high` or `other`: no raw bidi character is rendered, and triggering
it requires both a leading-space agent command name and `Sent::Unknown` (no send record from this UI session).

From the trailing review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Leading-whitespace early return runs before `advertised_name` in `slash::put_back`

Reviewer record `prompt-history-and-editor/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/direct_agent/slash.rs:871-883` (at tip `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`).

- Reviewed commit: `2f38931ed43dd21b510c24c7b0be669b4ed99f2a` (still present at
  `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`)
- Suggested bucket: `highest` (borderline `highest`/`high`/`other`)
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

In `crates/gui/farhelm-gui/src/direct_agent/slash.rs:871-883` (`put_back`), the `Sent::Command(_) | Sent::Unknown` arm
runs:

```rust
if (rest.is_empty() || rest.starts_with(char::is_whitespace)) && !hidden(possible) {
    return (prompt.to_owned(), None);
}
let advertised = advertised_name(rest, meta).filter(...);
```

`crates/farhelm-proto/src/direct_agent.rs:927-941` (`check_id`) permits leading spaces in `CommandInfo::name` (rejecting
only empty strings, >256 bytes, or `char::is_control`), and `slash.rs:873` anticipates command names starting with a
space. When an agent advertises both `" \u{202e}cmd"` and `" <U+202E>cmd"`:

- Recalling `"/ \u{202e}cmd x"` with `Sent::Unknown` has `hidden(possible) == true`, passes line 874, matches
  `advertised_name`, and displays `"/ <U+202E>cmd x"` (with a `Completed` record sending raw `"/ \u{202e}cmd x"`).
- Recalling `"/ <U+202E>cmd x"` with `Sent::Unknown` has `rest.starts_with(char::is_whitespace) == true` and
  `hidden(possible) == false`, so line 874 returns `("/ <U+202E>cmd x", None)` before `advertised_name` runs. It
  displays `"/ <U+202E>cmd x"` — identical to the hidden-character command's escaped spelling — violating `R-67S0N` and
  `R-51AQN`. By contrast, Tab and `Sent::Command(" <U+202E>cmd")` both display `"/ <U+003C>U+202E>cmd x"`.

How to verify: call `slash::put_back("/ <U+202E>cmd x", Sent::Unknown, &meta)` where `meta.commands` contains
`command(" \u{202e}cmd", None)` and `command(" <U+202E>cmd", None)`. It returns `("/ <U+202E>cmd x", None)` instead of
`("/ <U+003C>U+202E>cmd x", Some(...))`.

Fix: check `if rest.is_empty() { return (prompt.to_owned(), None); }` first, run `advertised_name(rest, meta)` before
the leading-whitespace early return, and only return `(prompt.to_owned(), None)` for leading whitespace when
`advertised` is `None` and `!hidden(possible)` (which `first_word` at `slash.rs:939` already handles).

### Provenance

Trailing code review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `prompt-history-and-editor/f1` (finding), group `prompt-history-and-editor`, findings log line 1
