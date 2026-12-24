# After Restart, the old run's last line can run into the new run's first line

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the old terminal had a line that wrapped exactly across the edge between its scrollback and its screen, Restart keeps
the first half marked as continuing on the next line, which now belongs to the new program. Copying across the two gives
one joined line, and a web address cut there absorbs the new program's text, so a click opens a wrong address. Widening
the window pulls the new text up into the old line.

## Details

Bucket: `other`. Text is joined or misplaced, not lost, and it needs a wrapped line exactly at the boundary. A click can
open a wrong address, but one made of text the terminal shows.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `terminal-emulator-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover. `R-N0G1M` and `R-TK73X` describe the seed as the old history above a blank
screen; neither mentions a line that continues past that edge.

Location: `crates/farhelm-terminal-emulator/src/snapshot/v1/paint.rs:404`

`paint_history` (`paint.rs:404-441`) paints every history row as it is, with blank rows in place of the screen. For the
newest history row, `paint_rows` sees WRAPLINE on its last cell (`paint.rs:1199`) and restores the flag with the wrap
trick, though the row it continued into, the old screen's top row, is not in the seed. Neither `history_seed_until`
(`snapshot/mod.rs:541-570`) nor decode (`v1/mod.rs:381-519`) clears it. Restart uses the seed as the new terminal's
initial snapshot (`crates/farhelm-supervisor/src/service/core/host_restart.rs`, `restart_seed`). From there:

(1) Without a resize: the flag goes to the viewer as `wraps` (`crates/farhelm-supervisor/src/grid_output.rs:153`).
`GridModel::wraps_after` (`crates/gui/farhelm-grid-model/src/lib.rs:529`) joins the rows for a copied selection
(`selection.rs:364-377`, no line break between them), for printed web addresses (`links.rs` `url_window`, 520-575) and
for paths (`paths.rs:396`). That model already refuses such a join between history and an alternate screen
(`has_screen_break_after`, `lib.rs:520-526`), because those are separate buffers; the seed's edge is the same kind of
break but is not marked. So an agent on the alternate screen is not affected while it is there.

(2) On widening: `grow_columns` (`vendor/alacritty_terminal/src/grid/resize.rs:88-155`) reflows on exactly that flag and
moves cells of the new program's first row onto the old history row, where a repaint does not take them back.

R-N0G1M says the seed is the history above a blank screen; R-TK73X says what is carried is the scrollback's text, styles
and links.

Tests: `tests/snapshot.rs` `the_history_seed_keeps_history_and_nothing_else` compares history cell for cell but ends its
history on an unwrapped row, so it neither shows nor forbids this. The golden seed `restart-seed`
(`tests/snapshot_golden.rs:425-434`: 12 columns, `and a wrapped long line` cut at the boundary) contains exactly this
row; its recorded state keeps the wrap flag, and `scripts_still_encode_to_their_golden_blobs` pins the encoder's bytes
for it. Nothing in the tests says the flag there is wanted.

Verify: restore that golden blob, feed `hello`, and read the flag on history line -1, or copy across the two rows in the
grid model. Fix: leave the format alone and clear WRAPLINE (and a leading wide spacer) on the newest history row when a
seed starts a new terminal. A seed blob does not say it is one, so the clearing has to happen where the caller knows, or
in the live emulator before the seed is taken. Changing what the encoder writes would fail the golden comparison.

Reviewer's suggested bucket: other. Needs a wrapped line exactly at the boundary and a new program that prints on the
primary screen; text is joined or misplaced, not lost. Confidence: confirmed from source and the fixture, not executed.
