# The main tab can go blank when a host returns with a cut session list

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

After a host outage the shell can still be selected, but switching back to the agent can show an empty pane instead of
the recovery explanation.

## Details

### Source from `recovery/l11`

Change under review: 9ae7b6bd3e649070c589c71fe3ae22c6359b3c8b (new shell-to-main route)

Location: `crates/gui/farhelm-gui/src/session_pane.rs:1203`

Start on a recovery card with shell tabs. A rendered stale row clears card_row (session_pane.rs:1199–1220). On return an
older selected session can fall outside the host cap (farhelm-helm/src/ui_channel.rs:664–679, GUI
session_list/selection.rs:134–150, R-G9MQX). With no row, session_pane/card.rs:143–145 and unavailable.rs:133–140 both
say false. session_pane.rs:680–699 keeps the set's card state, but :1173–1184,1220–1229,1285–1289 draws neither card and
renders the set. Main resolves to an empty div in terminal/set.rs:1130–1135,3362–3368. Additional verification of
reachability: session_pane/carried_tests.rs:370–406 shows a host filter, selected_cut removing the carried row and
selection staying, and :409–416 covers stale carried rows. session_pane/header.rs:491–521 draws the strip even without a
row. Use a host crossing the 500-session cap while disconnected, then select main from a surviving shell. Holding a row
only until stale predates this change. The new route is via the retained strip and its empty main stand-in. Keep a
non-actionable explanation while the main stand-in lacks a current row, without enabling stale actions.

Suggested bucket: other, requires outage and cut roster. Confidence: confirmed from source for this ordering, no runtime
observation.

Possible cover: R-ZA9CQ accepts failure to notice deletion, not blank content for a surviving session.

Proposed drop: none
