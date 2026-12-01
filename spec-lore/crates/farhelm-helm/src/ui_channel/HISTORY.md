# History: crates/farhelm-helm/src/ui_channel

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-11-15 (R-QFYPG, R-RZ0MY): the maintainer decided that the app is single-UI, so every terminal attach displaces
  and code adds no handling for several UIs or several viewers of one session; the product's one-UI seat is dated
  2026-11-12 under "One GUI at a time", and helm-client code comments attribute the 2026-11-15 decisions to the
  migration's orchestrator, so these may be two separate decisions; source: I0075.1, I0075.3.

## Rejected designs

- undated (R-4J40Y, R-GR6H6, R-ZXD2P, R-CTQCG): the GUI reading the open session with `GET /api/sessions/{id}` was
  rejected: it would be pushed state fetched (stale between reads), and it waits on the host without a bound; carrying
  the open session in the session collection replaced it; source: I0058.5.

## Earlier behavior

- undated (R-TBQ1Z): the previous client reread the shared preferences before an automatic pick; the pushed preferences
  superseded that reread; source: I0056.3.
- undated (R-7RSVJ): the data that stays a re-issued query rather than a pushed collection was defined as the data the
  previous GUI polled; source: I0056.7.
