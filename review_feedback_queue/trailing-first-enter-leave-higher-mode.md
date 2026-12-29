# First Enter can leave the higher mode offscreen, yet the next Enter launches after a frame

Reviewed commit: df8ef626f6e520d1c63f496c5f336c7334b43df1

## TLDR

On a scrolled launcher, choosing the first agent can leave its higher permissions below the visible area. Pressing Enter
again can launch without the user seeing the new mode.

## Details

Review launch-6/l7 at df8ef626f6e520d1c63f496c5f336c7334b43df1

Synthesis resolves the lead by layout inspection. Under crates/gui/farhelm-gui/src, launcher/view.rs:3087,3122-3135 puts
permissions after the chip group. launcher/view/choices.rs:452-466,510-523 and components/radio_group.rs:847,917 allow
rows of custom registrations between a built-in chip and permissions. The form scrolls independently at
launcher/view.rs:4084-4106. With the focused OpenCode chip in view and further rows below the fold, choices.rs:566-583
increments a revision but keeps focus and requests no reveal. The frame capture in view.rs:3625,2152-2160 is independent
of clipping. The first-pick case at launcher/view_tests.rs:3483-3526,3547-3556 has no pinned banner or host question and
checks the accessibility toggle, not its visible bounds. Compare R-YPHS5. Show the changed mode in a pinned area or
reveal it before allowing the next Enter. Check the visible bounds in a short window with many registrations. Distinct
from l1 because even a presented frame does not suffice here.

Suggested bucket: highest, the launch can proceed with the higher mode undisclosed. No data loss observed. Confidence:
confirmed conditional route by source. Discovery 2 checked crates/farhelm-helm/src/custom_agents.rs:76-85,121-148 (all
registrations, no count cap), launcher/view/choices.rs:498-523 and
components/radio_group.rs:128-137,906-919,1083-1087,1112-1124. Even ignoring text, marked chips have 8 px horizontal
padding plus borders, 6 px gaps and 26 px minimum height. In a wide 960 px card with a 704 px body cap
(launcher/view.rs:133,4482-4493), a sufficiently long registry, e.g. 1500 distinct short registrations, forces more than
a viewport of wrapping between built-ins and permissions. focus.rs:1924-1936 follows the focused chip, not the mode.
This establishes existence independent of font metrics. No assertion of typical registry size or measured clipping.

Possible coverage: R-5RZZ4 intentionally omits the first banner, but R-YPHS5 explicitly requires showing the mode even
then.
