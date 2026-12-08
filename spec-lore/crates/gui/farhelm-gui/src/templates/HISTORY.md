# History: crates/gui/farhelm-gui/src/templates

Read before changing or removing a cited rule; nothing here is a current rule.

## Ported from the old app

- undated (R-BSNBS): the Cmd+J list's refusal while a launcher is prepared out of sight matches the old key listener's
  "preparing" context; the refusal during a host change in flight is new (the old list opened then and refused only the
  pick); source: I0859.12
- undated (R-QR5S8, R-REJTJ): a refused batch's alert sits where the old launcher said why a template did not apply; the
  six-second expiry for every origin's banner is also the old launcher's behavior; source: I0860.4, I0862.5
- undated (R-9356G): a quick launch returning the sidebar from Hosts to Sessions copies the old app, which did it
  through the list's New; source: I0859.10
- undated (R-RTA1T, R-XEKMZ, R-6BFEX): the refusal words for a failed template read, for a switcher pick and for a
  destination that is not `owner/repo` are the old app's; source: I0857.9, I0859.7, I0875.6

## Sequence pill

- undated (R-NHPWW, R-SG8P5): the old app's pill came in with a 200 ms fade and scale (`launch-sequence-enter`) and used
  the old stylesheet's amber tokens; the frozen implementation spec said the GPUI pill drew no entrance, while the code
  at the freeze already faded it in without the scale; source: I0861.7, I0861.9

## Dispatch

- undated (R-GZH60): the pilot dropped I0857.18 as mechanism stated in dispatch.rs; the pilot review reinstated the
  save-before-launch ordering as a rule because a queue refactor could keep the no-snapshot mechanism and still break
  the ordering; source: I0857.18

## Decisions

- 2026-12-08 (R-SG8P5): decided that the sequence pill keeps its place centered on the main pane, 9 pixels lower in the
  Mac window while a session is open, settling the open question between P0132.12 and I0861.7; source: resolved on the
  maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-NHPWW): decided that the sequence pill fades in at full size without scaling, settling the open question
  between P0132.12 (fade and scale) and I0172.2, I0861.9; source: resolved on the maintainer's behalf 2026-12-08, at
  their request, as a question needing no product judgment
- 2026-12-08 (R-NX9XK): decided that the sequence pill's candidates follow the live template list in the store, settling
  the open question between P0132.13 (a catalog read when the prefix starts) and I0861.8; source: resolved on the
  maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-VYHXV): decided that focus goes to the launcher's search when a batch's edits remove the focused
  control, settling the open question between P0130.4 and I0860.5; the code still hands it to the closest remaining
  launcher control; source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no
  product judgment
