# The help for agent commands prints notes meant for Farhelm's own developers

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone runs `farhelm agent --help` or `farhelm agent create --help` to learn what the command does. Between the useful
lines they read notes written for people who work on Farhelm's source: why an attribute is set, and why a folder is "a
plain `String`, not a `PathBuf`". What they need to know about the folder, that it must be a path on the target host,
has to be dug out of that.

## Details

The command-line parser turns a whole `///` comment into the long help. Two of them carry developer notes.

- `crates/farhelm/src/main.rs:150-158`, on the `Agent` command: a paragraph about `disable_help_subcommand` and
  `AgentCmd::Help`.

- `crates/farhelm/src/main.rs:386-392`, on the `--cwd` option of `agent create`: a paragraph about `String`, `PathBuf`
  and "THIS process's current directory".

The same file already avoids this elsewhere. The `Licenses` command keeps such notes in `//` comments so that they stay
out of `--help` (`main.rs:173-176`), and the title argument of `rename` says that its doc comment names no internal
symbols.

Fix: move both paragraphs to `//` comments, and say plainly that `--cwd` is the full path of a folder on the target
host, or one that starts with `~`. To verify, print both help screens and look for Rust names.

Suggested bucket: `other`, because nothing breaks and the real information is still on the screen.

Confidence: confirmed from source.

Possible cover: none found.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
