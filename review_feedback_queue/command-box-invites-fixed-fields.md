# In Restart with and Replace with, the command box asks for things those modes refuse

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens "Restart with" and clicks the command box, which reads "Restart session: type an agent, host, folder, model
or name…". They type "codex" and are told "You can't change the agent type during a restart." Four of the five things
the box asks for are fixed. The box also says "⏎ launches", where Enter really restarts the session and can stop its
working agent. "Replace with" asks for a host and a folder that it refuses too.

## Details

The placeholder is one sentence for every mode, with only its first words changing
(crates/gui/farhelm-gui/src/launcher/view.rs:864-868). The accessible name
(crates/gui/farhelm-gui/src/launcher/view/search.rs:82), the "⏎ launches" chip and its spoken text
(crates/gui/farhelm-gui/src/launcher/view/search.rs:773-777) and the hover help
(crates/gui/farhelm-gui/src/launcher/view/search.rs:785) are the same everywhere. `LaunchDraft::holds`
(crates/gui/farhelm-gui/src/launcher/draft.rs:761-767) fixes every held field in Restart with, and the host and
destination in Replace with. Effort and permissions, which do work in Restart with, are not in the placeholder. The main
button already uses the right word for each mode.

To verify, open both modes and read the box, its chip and its hover help.

A fix would word the placeholder, accessible name, chip and help for each mode and name only what that mode can change.

Confidence: confirmed from source. Bucket: `other`; the refusal explains itself and the button and summary line state
the real action. R-9JKB8 asks for a placeholder naming its mode and a return hint, and does not accept inviting fixed
fields. R-THAT6 settles that such rows are refused. This finding came from the whole-product user-experience review and
was read from source, not run.
