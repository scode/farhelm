# Choosing an agent with Enter can launch it in YOLO mode before the warning is seen

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The launcher warns with a red "Permissions changed" banner and an Undo button when switching agents turns a Guarded
setup into YOLO mode, in which the agent acts without approval. A keyboard user who moves to such an agent's button
(OpenCode, Pi or Goose, for example) and presses Enter gets no chance to read it. That one key press selects the agent,
changes the permission and launches the session. On a host that the user has set to start YOLO sessions without asking,
the agent is running before the warning can be read, and the dialog has closed.

## Details

Bucket: `highest`, uncertain. One key press turns a Guarded mode the user chose into YOLO and starts the agent without
approvals, and neither the new mode nor the warning made for it is ever drawn. Earlier findings about permission modes
were kept in `high` because the form showed the mode that would run, which is not so here. The argument for `high` is
that the user turned off the host's YOLO question and chose that agent by name; on hosts with the default setting the
question still appears. Turning off that question is not consent to leaving Guarded without being told, so the higher
bucket is used.

The agent row's Enter handler (`crates/gui/farhelm-gui/src/launcher/view/choices.rs:482-484`) applies the choice and
then calls `press_after_choice` (`launcher/view.rs:1523`), which launches through `press_current` and `press_at` (1529
and 1581). Nothing on that path checks whether the choice has just raised an escalation. The banner is drawn only on the
next frame, and an accepted launch closes the dialog. The helm's guard returns early for a host with
`yolo_without_asking` (`crates/farhelm-helm/src/yolo_guard.rs:68`).

In two cases no warning is raised at all, and Enter on the agent's button still launches in a YOLO mode that was not
drawn first. One is the first agent chosen in a form whose permission is only remembered from an earlier launch. The
other is an agent chosen after the shell. `escalation_since` (`crates/gui/farhelm-gui/src/launcher/draft.rs:1088-1112`)
returns nothing for both, which R-5RZZ4 specifies for the first. By a click or the arrow keys these cases are harmless,
because the form shows YOLO before Launch.

Which users can get there: those who reach the buttons with Tab. On a Mac with Keyboard navigation turned off, Tab skips
them.

Verify: in a launcher test, start from a complete Claude Guarded draft on a host that does not ask, focus the OpenCode
button, press Enter, and check whether a launch is sent.

Fix: when the choice made by this key press raises the permission, apply it and show the banner, and leave the launch
for the next Enter. The check should compare what the form showed before the key with what would launch, and not depend
on the banner, because the two cases above raise none.

Possible cover: R-YPHS5 specifies that Enter on a choice picks it and launches. R-2456G and R-5RZZ4 specify the banner
and its Undo. None of them mentions a press that does both, and a banner nobody can see does not do what R-2456G wants
from it.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
