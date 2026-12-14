# History: crates/gui/farhelm-gui/src/approvals

Read before changing or removing a cited rule; nothing here is a current rule.

## The tunnel warning's consent save

- 2026-12-13 (R-CJBKS): superseded design: the warning's Allow closed it before the consent save came back, so a failed
  save showed outside the dialog (for a Cmd-click, in the session's tunnel notice) with no retry from the warning, which
  conflicted with R-GYPW2 and R-0GZCQ. The maintainer's triage decision of 2026-12-12 (outcome
  `trailing-tunnel-consent-save.md`, `fix spec+code`) made the warning a fallible centered question that stays up until
  the save is stored; source: that triage decision.

## Queued host-add opens

- undated (R-XKQCM): the old (browser) app queued host-add dialog opens in click order instead of refusing them while
  another dialog was open; the GPUI app refuses the open with a reason on the card; source: I0897.4
