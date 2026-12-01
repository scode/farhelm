# History: crates/gui/farhelm-gui/src/store

Read before changing or removing a cited rule; nothing here is a current rule.

## Per-device settings became helm preferences

- 2026-11-13 (R-ZX8CM): maintainer decision: the settings the old app kept per device (appearance, sidebar width, host
  rail, status sounds, terminal text size) became helm preferences in the new app, so they return with the new snapshot
  after a reset; source: I0069.9
- undated (R-ZX8CM): at the frozen revision SPEC_impl remarked that SPEC.md no longer called the sidebar width,
  appearance, terminal text size or status sounds per device but still called the host rail per device; that remark was
  already stale, since SPEC.md listed the host rail's expansion among the shared helm preferences and
  `crates/farhelm-proto/src/ui_channel.rs` has the `host_rail_open` preference; source: I0069.10

## Port provenance

- undated (R-KDK16, R-NY4Y2): the prototype had five confirmed and one candidate missed-notification bugs, found by
  review or by turning caching on, never by its own tests (the prototype's REPORT.md, "Missed-notification bugs"); this
  is why caching goes only through the wrapper; source: I0198.1
- undated (R-7P3DR): the busy (not disabled) Save keeps the old app's Save behavior; source: I0148.8
- undated (R-NFHE1): busy lines with their own wording are those ported verbatim from the old app (the terminal's
  "Another tunnel action is still waiting"); the shared busy reason is for lines that had no old-app wording; source:
  I0143.4
