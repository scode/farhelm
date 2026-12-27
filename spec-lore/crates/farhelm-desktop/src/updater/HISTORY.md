# History: crates/farhelm-desktop/src/updater

Read before changing or removing a cited rule; nothing here is a current rule.

## Corrections at the spec split

- undated (R-FG2CB): the old text named the Running record `Contents/Versions/running`; no such file exists at the
  frozen revision, and the Running record is `running-version` in the supervisor's state directory
  (`farhelm_supervisor::app_bundle::RUNNING_RECORD`); source: I0754.1.

## Location warning

- 2026-12-26 (R-K1TMQ) The maintainer adopted recommendation 4 in
  `product-council/decisions/2026-12-26-app-updates-keep-choices-review.md`. A moved release can explain why it cannot
  update without starting a worker or offering controls for a different installation.
