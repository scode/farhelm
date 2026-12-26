# On Linux the usual copy key does nothing in a terminal

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Terminals on Linux normally copy selected text with Ctrl+Shift+C. In a Farhelm terminal that key does nothing and gives
no sign of it. Farhelm copies a selection by itself when the drag ends, so usually the text is already on the clipboard.
If something else was copied in the meantime, pressing the key on the text that is still highlighted leaves the other
text there, and the next paste inserts the wrong thing.

In a session with a directly integrated agent, the same key does copy the selection.

## Details

Suggested bucket: `other`. The automatic copy covers the common case, and selecting again works.

Confidence: confirmed from source.

- `TERMINAL_KEYS` (`crates/gui/farhelm-gui/src/actions.rs:1382`) binds `CopyTerminalSelection` to Cmd+C and has
  `linux: None`. The table's comment says: 'Linux has no copy chord: neither the product's rules nor the old app's
  terminal settles one, and every completed selection is copied as it is made.'

- The key therefore goes to the program. `other_key` (`crates/farhelm-supervisor/src/grid_input.rs`) sends Ctrl with
  Shift only for `_` and `@`, so nothing is sent. It does not interrupt the agent.

- `crates/gui/farhelm-gui/src/direct_agent/view.rs:256` documents Ctrl+Shift+C as the copy key there. The list of
  reserved dictation shortcuts (`crates/farhelm-proto/src/voice.rs`) already contains `ctrl-shift-c`.

Possible cover: `docs/gpui/parity/terminal.md` notes the missing key. No rule accepts it.

Verify: `terminal_key_owner` for Ctrl+Shift+C on Linux gives the program, and encoding it gives no bytes.

Fix: give the copy row a Linux chord, Ctrl+Shift+C, and update the table's comment and the shortcuts list.

This came from the whole-product user-experience review at the reviewed commit. It is based on reading source.
