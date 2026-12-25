# Colored output shows as control codes in an agent's conversation

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Your shell prints a colored message at login, or a command run after the checkout forces color. While the agent starts,
the conversation shows lines full of `<U+001B>[1;32m`. A download meter appears as one long line with `<U+000D>` between
its figures. If the start fails, the error in the session list quotes the same litter, just when you most need to read
it. Colored test output in the agent's commands would look the same.

## Details

`on_stderr_line` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1121-1152`) trims a startup line and passes it
on as a notice, and `excerpt` (1476-1505) quotes the last ones in the session's error, where the codes use up part of
its 500 bytes. Command output is passed on as it came (`content_text` and `body_part`,
`crates/farhelm-supervisor/src/direct_agent/acp.rs:6043` and `6100-6120`). The app takes only line breaks and tabs as
layout, and its host text spells out every other control character; a test pins `<U+001B>[31mred`
(`crates/gui/farhelm-gui/src/host_text.rs:1843`). The agent is started as if it had a color terminal (`TERM` and
`COLORTERM` in `crates/farhelm-supervisor/src/service/core/host_launch.rs:153-154`), although nothing here can draw
colors.

Fix: on the host, remove color and cursor sequences from startup lines and command output, and keep only what follows
the last carriage return in a line. The app goes on escaping everything else, and approval requests stay as they are,
since hidden characters matter there.

Suggested bucket: `other`; `high` if Antigravity regularly passes colored output through. Confidence: confirmed for the
path and the drawing, and for startup lines. Not verified: how often Antigravity's command output holds such codes,
since many programs drop color without a terminal.

Possible cover: R-07RYQ and R-TVR0D require invisible characters to be visible in this text. Removing known color
sequences before the text reaches the app does not conflict with them, and neither accepts unreadable output.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
