# Session pane: internals

Rules for changing the session pane: which store and connection state decide what it mounts, and the trust hint band.
How the session list follows the same store is R-RXT95 in the session list's INTERNALS
(`crates/gui/farhelm-gui/src/session_list/INTERNALS.md`). Tab restoration, which the pane hosts, is the terminal's
(`crates/gui/farhelm-gui/src/terminal`).

## Summary

- R-75PZX: The pane follows the connection, keyed on the session through `PerSession`, and the store for the open
  session's recovery card, whether its row lists shell tabs, its host's reachability and whether it is retired; these
  decide whether it mounts terminals and whether they are inert, and when they allow terminals, a set it parked for the
  session is mounted rather than new ones; it follows the store for its parked sessions too, and drops a parked set as
  soon as the store shows its session gone, retired or in its recovery card, which in the open session replaces only the
  main surface when shell tabs are listed.
- R-Z8BKW: The trust band keeps its × hide while hidden, so a redraw never brings it back before the question leaves the
  screen, and it is a row of the pane's layout above the terminal, which the terminal's ordinary fit sizes around.

## Rules

### R-75PZX: What decides what the pane mounts

The session pane (`crates/gui/farhelm-gui/src/session_pane.rs`) follows the connection, keyed on the session through
`PerSession`, and follows the store for the open session's recovery card (Interrupted or `terminal_missing`), whether
its row lists shell tabs, its host's reachability and whether the session is retired. These decide whether the pane
mounts terminals, including the separate shell tabs and a directly integrated agent's surface in the agent terminal's
place, and whether they are inert under the unavailable card. A set the pane parked for the session while another
session showed (R-CZFGC) does not change that: while the unavailable card stands in for the terminals the set stays
parked, and once the host answers it is mounted in place of new ones, so the session keeps one attachment. The recovery
card drops a parked set. In the open session it takes the main surface's place and leaves the shell tabs attached, and
that set stays while the card applies. With no shell tab listed when the card takes over, the whole set goes (R-S4T8H),
unless the shown shell tab has only just gone: the set alone remembers that for the next Cmd+W (R-X3S14). The pane
follows the store for its parked sessions too, so a parked set goes as soon as the store shows its session gone, retired
or behind that card (R-CZFGC).

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::interruption_drops_the_terminal_and_recovery_mounts_a_new_one,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::an_interrupted_session_whose_host_drops_away_mounts_no_terminal,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::a_card_beside_a_tab_mounts_no_agent_terminal_as_its_host_drops_away,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_shown_shell_tab_stays_as_the_agents_terminal_goes_and_comes_back,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_parked_surface_waits_behind_the_unavailable_card_and_returns_when_the_host_answers,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_parked_surface_goes_when_its_session_does,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_parked_surface_goes_when_its_session_shows_the_recovery_card,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::leaving_a_session_in_its_recovery_card_parks_nothing,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::returning_before_the_agent_is_ready_reuses_the_surface_and_its_stream,
review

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
