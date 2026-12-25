# Launch is greyed out without a reason while Farhelm checks an agent's Restart setup

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When the user picks Grok Build or Antigravity, Farhelm looks up whether Restart setup is on. Until the answer arrives,
Launch is grey and pressing it does nothing. Nothing says that a check is running, and the button's help still reads
"Start the session". The answer normally comes at once. If a slow host is still working on another request, it can take
up to about twenty seconds, and the app looks broken until a question suddenly appears.

## Details

Picking the agent stores a pending question and starts a read of the setting
(`crates/gui/farhelm-gui/src/launcher/view/hook_question.rs:169-223`). While it is pending (`:257-265`) the launcher
counts as busy (`launcher/view.rs:2700`), and a press returns silently (`view.rs:1594-1596`). The help text is computed
only from the form's own refusal (`view.rs:3298-3312`), so it does not mention the check.

The read goes through the ordered queue (`operations::read` in `crates/gui/farhelm-gui/src/operations.rs:820-827`). The
helm starts an ordered command only after the previous one has been answered
(`crates/farhelm-helm/src/ui_channel.rs:10-13`), and a command that waits for a host may take twenty seconds
(`crates/farhelm-helm/src/sessions.rs:3880-3888`). The launcher's own folder check is one of those commands, so typing a
folder on a slow host and then picking Grok is enough.

To verify, delay a host's answer to a folder check, pick Grok Build with its setup off and press Launch.

Fix: read this setting outside the ordered queue, which `read_unordered` (`operations.rs:831`) already allows. While it
is pending, show a line such as "Checking Restart setup", or let the user launch and ask at that point.

Suggested bucket: other. It concerns two agents, needs a slow host request at the same moment and ends by itself.
Confidence: confirmed from source; the wait was not observed.

Possible cover: the plan `host-commands-do-not-wait`, which fixed `slow-host-check-stalls-other-actions.md`, moved host
probes and some Settings requests out of the ordered queue. It did not move this read, the folder check, Restart or
Replace, and it does not give the button a reason. R-FECK4 specifies the ordering and R-XCQ5R says when the question is
offered; neither accepts a button that is dead without explanation.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
