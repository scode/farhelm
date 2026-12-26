# Nothing shows that a pressed Launch is waiting while Farhelm checks an agent's Restart setup

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When the user picks Grok Build or Antigravity, Farhelm looks up whether Restart setup is on. A press of Launch before
the answer is kept and goes out afterwards, but nothing says so, and the button looks as if it had not been pressed. The
answer normally comes at once. If a slow host is still working on another request, it can take up to about twenty
seconds, and the app looks broken until the session starts or a question suddenly appears.

## Details

Picking the agent stores a pending question and starts a read of the setting (`check_hook_question` in
`crates/gui/farhelm-gui/src/launcher/view/hook_question.rs`). A press while it is pending is stored without a word
(`press_during_read` there), and the help text is computed only from the form's own refusal, so it does not mention the
check. Until the plan `launcher-finds-agents-and-models`, Launch was grey during the check and dropped the press; that
part of this report is fixed.

The read goes through the ordered queue (`operations::read` in `crates/gui/farhelm-gui/src/operations.rs:820-827`). The
helm starts an ordered command only after the previous one has been answered
(`crates/farhelm-helm/src/ui_channel.rs:10-13`), and a command that waits for a host may take twenty seconds
(`crates/farhelm-helm/src/sessions.rs:3880-3888`). The launcher's own folder check is one of those commands, so typing a
folder on a slow host and then picking Grok is enough.

To verify, delay a host's answer to a folder check, pick Grok Build with its setup off and press Launch.

Fix: read this setting outside the ordered queue, which `read_unordered` (`operations.rs:831`) already allows. While a
press waits for it, show a line such as "Checking Restart setup".

Suggested bucket: other. It concerns two agents, needs a slow host request at the same moment and ends by itself.
Confidence: confirmed from source; the wait was not observed.

Possible cover: the plan `host-commands-do-not-wait`, which fixed `slow-host-check-stalls-other-actions.md`, moved host
probes and some Settings requests out of the ordered queue. It did not move this read, the folder check, Restart or
Replace. R-FECK4 specifies the ordering, R-XCQ5R says when the question is offered, and R-P8CTX says that the press
waits; none accepts that a long wait goes unsaid.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
