# Ctrl+/ sends nothing to the terminal program, where common terminals send the undo character

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Pressing Ctrl+/ in a Farhelm terminal does nothing. In common terminal programs, over SSH too, it sends the same
character as Ctrl+_, which Emacs and shell line editing use for undo and editors often bind to toggle a comment.

## Details

Bucket: `other`. One chord is missing. On macOS Ctrl+_ still works. On Linux the text size shortcut takes that one,
which makes the gap larger there than the reviewer assumed, but programs usually have another way to undo.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-3/f7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-Y5AV7 accepts only that the text size shortcut takes Ctrl+Shift+− on Linux. It says
nothing about Ctrl+/. The module docs' byte-for-byte parity with xterm.js is not a rule.

Location: `crates/gui/farhelm-input-mapping/src/keys.rs:446`

Route, by source: US layout, Ctrl+/, in a focused live terminal, Linux or macOS.

- `infer()` gives keyCode 191 for "/" (`keys.rs`, `ascii_key`, 326-367). `client_action`'s Ctrl-only arm accepts
  letters, 32, 51-56 and 219-221 (the `ctrl && !shift && !alt && !meta` arm). 191 is not listed, so the action is Pass
  and `map_key` returns Text { cancel: false }.
- On Linux the key then types nothing, because text input takes at most Shift. On macOS it goes on to AppKit's input
  context; what AppKit does with it was not established.
- The supervisor has no sequence for it either: `other_key` returns None for 191 with Ctrl alone
  (`crates/farhelm-supervisor/src/grid_input.rs:482-494`), and the key table pins an empty result
  (`tests/fixtures/grid-keys.jsonl:1184`, sixth entry).
- No app shortcut claims the chord: a search of `crates/gui/farhelm-gui/src/actions.rs` for ctrl-/ found nothing.

On macOS, Ctrl+Shift+- (Ctrl+_) still sends 0x1f. On Linux the text size shortcut takes that chord: R-Y5AV7
(`CONTRACT/terminal-core.md`) says 'Accepted gap: Ctrl+_ is undo in readline and emacs, and inside a terminal on Linux
the text size shortcut takes it.' There, neither usual undo chord reaches the program.

This is a faithful port of xterm.js, and `grid_input.rs:11-18` calls these bytes Farhelm's input contract. No spec rule
repeats that for this chord. R-CAP7W says "If it works over plain SSH it must work in Farhelm's terminal", and R-PT2FR's
list "is the whole set of accepted divergences". The spec and the pinned table therefore disagree, and the maintainer
has to pick one.

Verify: `map_key` with key "/" and control set returns Text; `encode_key`("/", "Slash", 191, CTRL, ..) is empty.

Fix: add 191 to the Ctrl arm in both `client_action` and `other_key`, giving 0x1f, and update the two tables. Or list
the chord in R-PT2FR.

Confidence: likely. That Farhelm sends nothing on Linux is confirmed by reading. That other terminals send 0x1f is from
general knowledge and was not checked here.

Possible cover: the module docs at `grid_input.rs:11-18` (byte-for-byte parity with xterm.js) and the pinned key table.
Neither is a rule.
