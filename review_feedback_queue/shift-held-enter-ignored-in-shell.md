# In a shell tab, Enter does nothing when Shift is still held

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone types a command in a shell tab that ends with a capital or a shifted symbol, such as grep -L or a closing quote,
and presses Enter before letting go of Shift. In bash nothing happens: the command stays on the line and does not run,
with no message.

In vim, the same slip at the end of a line likely ends insert mode, so what the person types next is taken as commands.
Farhelm sends this key as Escape followed by Enter, because Claude Code and Codex read that as a new line. It sends it
to shells and other programs too.

## Details

Suggested bucket: `other`. Pressing Enter again works, and vim can undo.

Confidence: confirmed from source and `R-3X53C` for the bytes and for bash. That vim reads the pair as Escape and then
Enter with its default settings is general knowledge and was not run.

- `encode_key` (`crates/farhelm-supervisor/src/grid_input.rs:318`) puts ESC before the carriage return when the key is
  Enter and Shift is the only modifier. It does not know which kind of tab or program it is for.

- `shift_enter_is_esc_cr_in_one_atomic_input_frame` (`grid_input/tests.rs`) pins the bytes.

Possible cover: `R-869QJ` (`CONTRACT/terminal-core.md`) applies this to 'every terminal tab, the agent's and shell tabs
alike'. `R-3X53C` says stock zsh inserts a new line and bash's default 'quietly ignores the pair', and gives as its
reason that the same shells do so under Ghostty. The maintainer may judge that this decides the bash part. Neither rule
mentions vim or a Shift held by accident, and what Ghostty sends by default was not checked.

Verify: in a bash tab type a command and press Shift+Enter. In vim's insert mode do the same and type a word.

Fix: send a plain carriage return in shell tabs and keep ESC CR in agent tabs. This gives up zsh's multi-line entry with
the key and breaks Shift+Enter for an agent started by hand in a shell tab, so it needs a decision and a change to both
rules. Keeping the behavior and saying in the rule that it is accepted is the alternative.

This came from the whole-product user-experience review at the reviewed commit. It is based on reading source.
