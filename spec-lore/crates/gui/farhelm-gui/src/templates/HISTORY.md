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
