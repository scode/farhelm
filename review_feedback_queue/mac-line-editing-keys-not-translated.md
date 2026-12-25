# On a Mac, the usual keys for moving by word and clearing a line do not work at a shell prompt

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Mac users expect Option+Left and Option+Right to jump by a word, Cmd+Left and Cmd+Right to go to the ends of the line,
and Cmd+Backspace to clear it. In a Farhelm shell tab on a Mac's default shell, zsh, the Option keys likely do not move
the cursor by a word and may leave stray characters such as ;3D in the command. The Cmd arrows do nothing. Cmd+Backspace
deletes a single character.

Option+B and Option+F, the shell's own keys for moving by word, type symbols instead. No setting changes any of this.
Option+Backspace does delete a word, so only some of the family works.

## Details

Suggested bucket: `high`. These are everyday editing keys for Mac users, in every shell tab. Ctrl+A, Ctrl+U and Escape
followed by B still work, so the maintainer may prefer `other`.

Confidence: confirmed from source for what is sent. Likely for zsh: that an unconfigured zsh leaves ESC [1;3D unbound,
and what it then prints, is general knowledge that was not checked. One reviewer listed the default bindings of bash 5.2
and found the two sequences bound to word movement, so the Option arrows work there, on most Linux hosts included.
Agents that read modified arrows themselves are not affected.

- `key_sequence` (`crates/farhelm-supervisor/src/grid_input.rs`) encodes Option+Left and Option+Right as ESC [1;3D and
  ESC [1;3C on every platform. `tests/fixtures/grid-keys.jsonl` pins them.

- The same function returns nothing for an arrow with Cmd (`37..=40 if meta => return None`), and `client_action`
  (`crates/gui/farhelm-input-mapping/src/keys.rs`) does not send it either.

- Its Backspace arm looks only at Ctrl and Alt, so Cmd+Backspace sends the plain delete byte.

- `map_key` (`keys.rs:163`) leaves Option with a printable key to text input on a Mac, and the encoder notes that
  `macOptionIsMeta` is off. There is no preference for it.

- `TERMINAL_KEYS` (`crates/gui/farhelm-gui/src/actions.rs`) has no row for any of these keys.

Possible cover: `R-9066H` keeps the legacy xterm encoding but says nothing about these keys. `R-CAP7W` asks for what
works over plain SSH, and `R-PT2FR`'s list, which calls itself complete, does not name them. The specification uses
Ghostty as its reference terminal for Shift+Enter (`R-3X53C`). From general knowledge, Ghostty sends ESC b, ESC f,
Ctrl+A, Ctrl+E and Ctrl+U for these keys on a Mac.

Verify: press each key in a zsh started without the user's configuration, on a Mac.

Fix: for a Mac, send ESC b and ESC f for Option alone with Left and Right, 0x01 and 0x05 for Cmd with Left and Right,
and 0x15 for Cmd+Backspace, and update both key tables. Check first that the supported agents still move by word. An
'Option as Meta' setting would be a separate decision.

This came from the whole-product user-experience review at the reviewed commit. It is based on reading source.
