# The launcher's empty search results blame spelling, or point to a Model field that is not there

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The launcher's command box gives a wrong reason when the chosen agent has no such setting. With Grok, Bash or Zsh
chosen, "model:fast" answers "No model matches. Enter a custom model ID in the Model field instead.", but no Model field
is shown. With Cursor, OpenCode or Grok, "effort:high" answers "No effort matches", as if the word were misspelled. On
the Command tab, "perms:yolo" answers "No permissions match", although that tab has its own YOLO choice.

## Details

`empty_message` (crates/gui/farhelm-gui/src/launcher/search.rs:950-983) picks its words from the query's label alone. It
is not told which agent is chosen or which tab is open. `offers_model` (crates/farhelm-proto/src/launch.rs:531-549) is
false for both Grok agents, Bash and Zsh, and `model_row` in crates/gui/farhelm-gui/src/launcher/view/model_field.rs
then draws no field. `offers_effort` (launch.rs:597-615) is false for Cursor, OpenCode, Grok and the shells. Permission
rows exist only on the Agent tab (crates/gui/farhelm-gui/src/launcher/search.rs:787), and bare `yolo` on the Command tab
falls to the row that names the session.

To verify, call `search` with Grok chosen and `model:fast`, with OpenCode and `effort:high`, and on the Command tab with
`perms:yolo`.

A fix would pass the chosen agent and tab to `empty_message` and say that the agent has no model choice or no effort
setting, or that YOLO for a command is set in the form below.

Confidence: confirmed from source. Bucket: `other`; the words mislead and nothing is lost. R-PZ31S asks a scoped query
to show a live reason. R-DGSFQ and R-6HS4Y specify that the controls are missing and say nothing about these messages.
This finding came from the whole-product user-experience review and was read from source, not run.
