# Restart with accepts an edited agent command, restarts the agent and does not use the edit

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user runs an agent from the Command tab, with a start command and a resume command. They open "Restart with…", change
a flag in Agent command, the first field, and see it marked as changed. Pressing Restart stops the agent and brings it
back exactly as before, because a restart runs only the resume command. Nothing says that the edit was not used. The
user works on with the wrong model, or with a permission flag they believe they removed.

## Details

`command_fields` (`crates/gui/farhelm-gui/src/launcher/view.rs:2360-2400`) draws Agent command in this mode with the
help "The command line Farhelm runs in Bash, exactly as written", which isn't true of this restart.
`crates/gui/farhelm-gui/src/launcher/view/changed.rs` marks the edit, and `restart_edit`
(`crates/gui/farhelm-gui/src/launcher/request.rs:719`) counts it, so Restart becomes active with the help "Relaunch this
session with these settings". The Resume command's help says that it is "used to resume a conversation on restart"
(`view.rs:2620`), which hints at the split without saying that the other field is ignored.

The website says it in one sentence (`website/src/content/docs/docs/agents/custom-commands.md:97`): an edit to the start
command takes effect on a later Clone or Replace. No such words were found in the launcher.

To verify, read those places and the test R-Q07H8 names; nothing was run. A fix puts a line under Agent command in this
mode, for example "Used by Replace and Clone. Restart runs the Resume command below.", and says it more strongly when
only that field has changed.

The bucket is `high` because the most prominent field of the form silently does nothing after stopping the agent, and
because the ignored edit can be the removal of a flag that skips permission checks. The session keeps the permissions it
already had and gains none, which is why this is not placed in `highest`. If triage sees the unnoticed permission flag
as a security consequence, it belongs there.

Possible cover: R-Q07H8 specifies that such an edit "takes effect only on the next Clone or Replace". It gives no reason
and doesn't say that leaving the user uninformed is accepted.

Confidence: confirmed from source, not run. Suggested bucket: `high`. This came from the whole-product user-experience
review at the reviewed commit. The problem is still in the source on main as of 2026-12-24.
