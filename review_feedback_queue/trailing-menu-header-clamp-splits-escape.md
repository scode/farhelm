# MenuHeader::clamp_sentence splits a <U+XXXX> escape at offset 62 or 63 of the 64-char budget

Reviewed commit: 237c202e2810704163df6c056e5676c0f3926668

## TLDR

When a host or session name has an escaped invisible or direction-changing character whose `<U+XXXX>` spelling starts at
character 62 or 63 of the 64-character accessible-name cap, the menu toggle and menu accessible name cut inside the
escape and end with `<…` or `<U…` instead of dropping the whole escape.

## Details

Bucket: `other`. From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### MenuHeader::clamp_sentence splits a <U+XXXX> escape when it begins at offset 62 or 63 of the 64-char budget

Reviewer record `disposable-labels-and-sidebar/f2` (finding, log line 8); location:
`crates/gui/farhelm-gui/src/components/menu_header.rs:108`.

Reviewed commit: 237c202e2810704163df6c056e5676c0f3926668 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none

TLDR: When a host or session name has an escaped invisible or direction-changing character whose `<U+XXXX>` spelling
starts at character 62 or 63 of the 64-character accessible-name cap, the menu toggle and menu accessible name cut
inside the escape and end with `<…` or `<U…` instead of dropping the whole escape.

Details:

- Commit 237c202e2810704163df6c056e5676c0f3926668 extracted `MenuHeader::clamp_sentence`
  (`crates/gui/farhelm-gui/src/components/menu_header.rs:108-119`, used by `MenuHeader::clamp_name` and
  `hosts::menu::actions_label`), carrying forward `kept.rfind("<U+")` against the truncated slice `&name[..cut]` (`cut`
  at `prefix.chars().count() + NAME_CHARS`, where `NAME_CHARS = 64`).
- When an escape `<U+XXXX>` starts at index 62 (`kept` ends with `"<U"`) or index 63 (`kept` ends with `"<"`), `kept`
  does not contain the full `"<U+"` prefix, so `kept.rfind("<U+")` returns `None` and `clamp_sentence` returns
  `format!("{kept}…")` (`...<U…` or `...<…`), splitting the escape in contradiction of its documented invariant ("Never
  cut inside an escape (`<U+202E>`), which would otherwise read as different characters").
- Note: this bug pre-existed in `MenuHeader::clamp_name` and was carried into the new `clamp_sentence` helper in this
  commit; the unit test `a_long_name_is_cut_with_an_ellipsis_and_never_inside_an_escape` (`menu_header.rs:171-180`) only
  tested offset 60 (`"b".repeat(60) + "\u{202E}tail"`), where `kept` contained `"<U+2"`.
- How to verify: call `MenuHeader::clamp_name(&HostText::from_host(format!("{}\u{202E}tail", "b".repeat(62))))` (returns
  62 `b`s + `"<U…"`) and with `"b".repeat(63)` (returns 63 `b`s + `"<…"`).
- Fix: search `kept.rfind('<')` and back off to `open` when
  `name[open..].starts_with("<U+") && !kept[open..].contains('>')` (note literal `<U+` in host text already has its `<`
  escaped to `<U+003C>`, so any `<U+` in `name` is an actual escape), and add regression assertions for offsets 62
  and 63.

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `disposable-labels-and-sidebar/f2` (finding), group `disposable-labels-and-sidebar`, findings log line 8
