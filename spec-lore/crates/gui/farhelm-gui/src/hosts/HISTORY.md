# History: crates/gui/farhelm-gui/src/hosts

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-12-30 (R-PJQMQ) The raw socket failure appeared before the instruction to reopen Farhelm. A plain sentence now
  explains the missing supervisor and **Last connection error** keeps the original failure below the remedy. Source:
  plan `host-connection-and-ssh-diagnostics`.

- 2026-12-08 (R-D7QG0): decided that the red host identity token keeps its own shade, distinct from the danger color in
  both themes, settling the open question between I0914.3 (the same value as `--danger`) and the code's distinct values;
  source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-18 (R-VJ0D4): the maintainer decided that the checkout folder, like credentials, gets Discard and Save in the
  dialog's pinned footer and is asked about on close like credentials (still Keep editing and Discard, with no Save),
  which closes the known gap where closing the dialog dropped an unsaved folder draft without asking; source: maintainer
  decision 2026-12-18 on the planning questions page of `redesign-host-settings-dialog`
- 2026-12-18 (R-VJ0D4): the maintainer decided to close the remaining known gap, where the close controls (and Escape on
  another section past a field whose save was refused) dropped a typed Destination or Alias without asking: closing now
  asks about it together with Checkouts and Credentials in one question naming every unsaved section, worded only as
  dropping local changes (a timed-out Destination save can still apply after Discard), and Discard declines to close
  when a save started or a section it did not name became unsaved; source: maintainer follow-up decision 2026-12-18 on
  `redesign-host-settings-dialog` after reviewing its first report
- 2026-12-19 (R-VJ0D4, R-35CEX, R-9XYC5): the maintainer added Tunnels to ordinary SSH hosts after Credentials. The
  draft joins the same close question and keeps the identity seen at open. Since a changed list can reconnect the host,
  Save refuses during a launch like a destination change. Source: `ssh-host-outbound-tunnels`, decisions 2 and 5.
- 2026-12-21 (R-F21VA) The maintainer's decision in `environment-create-consent` keeps skip authorization with the
  provider. Add follows the acknowledged decision and the helm checks it again when consuming a skipped offer.
- 2026-12-21 (R-J6JKN, R-A4B89) In `sandbox-create-flows`, the maintainer chose a centered setup confirmation in place
  of Add host with initial focus on Create. The launcher shares the summary and keeps its inline question with Cancel
  focused.
- 2026-12-22 (R-F21VA): the maintainer chose to state that a skipped Add uses the size the probe found, rather than have
  the form compare the plan with the size it showed at Continue; source: triage outcome
  `trailing-add-host-skip-ignores-displayed-size.md` (Q10)
- 2026-12-22 (R-A4B89): the maintainer's decision on R-YNKQ8 moved this question's initial focus from Create to Cancel,
  replacing that part of the 2026-12-21 decision; source: the `act-on-shown-frame` plan.
- 2026-12-24 (R-VJ0D4): a new address that waits for its sign-in counts as unsaved rather than as a save that is out,
  because the wait lasts until the user answers and would otherwise hold Host settings open for minutes. This was the
  planner's choice; the maintainer approved the wording. Source: the `containers-leave-nothing-behind` plan.
- 2026-12-24 (R-VJ0D4): Host settings also stay open while a switch or an icon choice is being saved, and a close
  pressed meanwhile goes on by itself once that is done. Until then they closed over such a save, and a refusal that
  arrived afterwards showed only in Hosts. The maintainer decided that a refused action is reported where the user acted
  ("Fix them all") and approved the wording; holding the close rather than posting a notice was the planner's choice,
  because Settings already does it that way (R-NR1D5). Source: triage outcome
  `host-switch-refusal-after-settings-close.md`, plan `host-settings-keep-edits`.
- 2026-12-26 (R-D7K2G) The maintainer chose to keep expired SSH questions open until dismissal so typing cannot spill
  into a terminal. Only the notice survives expiry. The answer still goes away with its question ID. See triage outcome
  `sign-in-question-vanishes-unannounced.md`, plan `expired-signin`.
