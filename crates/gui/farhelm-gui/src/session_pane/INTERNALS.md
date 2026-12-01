# Session pane: internals

Rules for changing the session pane. It has one rule of its own so far, on the trust hint band. Which store and
connection state the pane follows, and how the open session's recovery card and its host's reachability decide whether
the pane mounts terminals, is R-RXT95 in the session list's INTERNALS
(`crates/gui/farhelm-gui/src/session_list/INTERNALS.md`), which binds both views. Tab restoration, which the pane hosts,
is the terminal's (`crates/gui/farhelm-gui/src/terminal`).

## Summary

- R-Z8BKW: The trust band keeps its × hide while hidden, so a redraw never brings it back before the question leaves the
  screen, and it is a row of the pane's layout above the terminal, which the terminal's ordinary fit sizes around.

## Rules

### R-Z8BKW: The band's hide and its place in the layout

Beyond R-FX96Y (× hides only the current occurrence, until the question leaves the screen) and R-1SNM2 (the band takes
layout space instead of covering the question): the band's state, the × hide included, is kept while the band is hidden
(`TrustBand` in `crates/gui/farhelm-gui/src/session_pane/trust_band.rs`), not in anything drawn, so a local × lasts
until the question actually leaves the screen and a redraw never brings a hidden band back. How long the code keeps it,
across switches between sessions included, is documented at `TrustBand`'s `hidden` field. The band is a row of the
pane's layout between the top row and the terminal, so the terminal's existing fit to its measured pane gives the band's
height to the band rather than the grid sitting under it; the band adds no resize path of its own.

enforced_by: test:trust_band_tests.rs::hide_lasts_until_the_question_leaves,
test:trust_band_tests.rs::the_band_reads_trust_then_shows_above_the_terminal_without_taking_focus
