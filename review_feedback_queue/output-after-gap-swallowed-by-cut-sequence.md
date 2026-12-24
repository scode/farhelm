# After an output gap, a terminal can swallow the plain output that follows

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a terminal prints so fast that Farhelm loses part of its output, and the loss begins in the middle of a title, link
or clipboard sequence, what the program prints next is swallowed instead of shown. The terminal shows its notice about
lost output and looks stuck until the program sends another control sequence. The swallowed lines are gone from the
history.

## Details

Bucket: `high`. Output Farhelm still has is swallowed and never reaches the history, and the terminal looks stuck, in
plain command output that sends no escape sequences. It needs a gap that starts inside a sequence, but rarity does not
lower the bucket. `other` is possible, because the notice already says output was lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `terminal-emulator-1/l2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-0FVFV` accepts that such gaps happen, and `R-32BEC` accepts what the lost output itself
did (scrollback lines, the screen, modes, other settings). Neither covers output kept after the gap, which `R-RVW58`
says the terminal carries on with.

Location: `crates/farhelm-supervisor/src/hosts/terminal.rs:4024`

What the user sees: the notice about lost history (R-RVW58), and then none of the plain text that follows, not even its
line breaks. When the string finally ends, it is acted on: the title or link target is the first half joined to whatever
text followed, or, for a clipboard write whose joined payload still decodes as base64 of UTF-8 text, the clipboard gets
text the program never sent. A partial CSI instead eats a few bytes after the gap and may run as a different command.

What clears it: ESC, CAN or SUB (also BEL for an OSC string). `on_gap` sets `redraw_wanted`, and `ask_for_redraw`
(`terminal.rs:3982-4003`) resizes the terminal one row smaller and back, so a full-screen agent repaints with escape
sequences and clears it almost at once; the swallowed lines are gone from its history. A plain command running in a
shell or tab (a build log, `cat`) ignores the resize, so the text stays hidden until something emits an escape. A
supervisor restart also clears it, since recovery starts from a snapshot taken at a clean boundary. While it lasts the
emulator is not clean, so `start_encode` (3732) takes no checkpoint.

The host never parses escape sequences (`crates/terminal-host/SPEC.md:14`), and 'where one Output ends and the next
begins carries no meaning', so a gap can start at any byte. A client that falls behind while an encode runs gets one
mid-stream ('receives the gap and continues after it'); R-0FVFV accepts that such gaps happen. `on_gap` (4024-4061)
moves the position and may flush a synchronized update, but leaves the parser as it is. vte's `advance_osc_string`
(`vendor/vte/src/lib.rs:448`) then goes on collecting. The recovery path is not affected at the start of the gap:
`on_snapshot` (3517) rebuilds the emulator from a clean state, and a reconnect whose snapshot record is older than the
emulator's position (3523) behaves like the live case. In either path the first bytes after a gap can also be the tail
of a cut sequence, printed as text, since the host trims output records from the front byte by byte; that follows from
the loss itself and is not part of this finding.

Rules: R-RVW58 says the terminal carries on 'from its state before the lost output ... with the output kept after it'.
R-32BEC's accepted list covers what the lost output did (scrollback lines, the screen, modes, other settings), not
output kept after the gap. `tests.rs` `a_gap_keeps_the_emulator_and_asks_for_a_redraw` feeds `abc`, a gap and `def`,
always at the ground state, so it cannot notice. Verify: the same test with `ESC ] 2 ; ab` before the gap; `def` never
reaches the screen. Fix: give the emulator a call that drops an unfinished sequence without dispatching it, and use it
in `on_gap`. Feeding CAN is not enough, because vte dispatches the partial OSC on CAN (`lib.rs:455-459`).

Reviewer's suggested bucket: other. It needs a gap that starts inside a sequence and then output without escapes.
Confidence: confirmed from source and spec, not executed.

Possible cover: R-32BEC and R-0FVFV in part, see above.

The defect is in the supervisor's code, which owns the call; the emulator crate offers no method for it today.
