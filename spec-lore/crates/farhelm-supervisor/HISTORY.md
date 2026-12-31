# History: crates/farhelm-supervisor

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-12-31 (R-A9FF3) The state directory can hold two Claude adapters so installing support for manual compaction
  leaves running sessions alone.

- undated (R-4RH4T): the state directory's symlink TOCTOU gap was decided won't-fix during the M1 review; source:
  I0461.2
- 2026-12-23 (R-HS9EM): the maintainer confirmed that sessions on a Mac inherit the raised open-file limit. Keeping them
  at the old one would take code at every place that starts a session, for no program known to need it; source: the
  `localhost-tunnel-cap` plan
