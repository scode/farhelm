# History: crates/farhelm-proto/src/gui_api

Read before changing or removing a cited rule; nothing here is a current rule.

## Superseded designs

- 2026-12-25 (R-RQCY2, R-17MA0): the session query was always in the ordered lane, so a filter change waited for every
  slow ordered command sent before it, whichever host that was for. It now waits only for the session query before it;
  source: the `host-commands-do-not-wait` plan
