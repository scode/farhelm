# History: crates/gui/farhelm-gui/src/prompt

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-11-15 (R-HJR7J, R-VMEW7): the move to Cancel after a refusal came in as the port of the old host remove dialog's
  behavior; source: I0138.6.
- 2026-11-16 (R-HJR7J, R-53Q3V): the maintainer directed that a refusal not take focus back from a user who moved on,
  with presses on the question itself not counting; the product rule on moving on does not record the departure (open
  question on both rules); source: I0138.4, I0138.6.

## Earlier behavior

- undated (R-CYFE7): the old GUI's largest bug class was an action that ran on state the user was not shown; frozen
  confirmations are the structural fix; source: I0128.1.
- undated (R-BW9DK): before rewording in place, the bulk Stop and Delete question was closed and re-asked, which moved
  focus back to the starting answer on every listing change and could take focus out of an approval card beside the
  dialog; source: I0137.7.
- undated (R-TRBNN, R-VMEW7): the host remove confirmation ports the old dialog (`HostRemoveDialog` in the old hosts
  settings dialog at reference commit `24bc0580`), which stayed up through its request with the helm's refusal, and
  whose refusal moved focus to Cancel "so the refusal can be dismissed with Enter or Escape"; source: I0138.13.
- undated (R-2ZREY): the per-route refusals of a target changed since its prompt came in with commit `6aef8dc2`; source:
  I0126.3.
