# An agent is told to delete and recreate a template whose command it cannot see

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user asks an agent to make a template use another model. The template runs a command the user wrote. Farhelm refuses
and tells the agent to delete the template and create it again. The agent was never shown the command, only that one is
set. The user expects the template to come back and allows the delete. The agent then creates one without the command
and the resume command, and the user's text is gone unless they kept it elsewhere.

## Details

`changes_launch_kind` (`crates/farhelm-helm/src/agent_requests.rs:4104-4110`) gives this advice in every case.
`AgentTemplate::listed` (`crates/farhelm-proto/src/lib.rs:3009-3020`) takes the command and resume command out of what
agents see. The manual warns in another place that "you cannot copy a template you did not write"
(`crates/farhelm/src/agent_instructions.rs:233-234`), but it repeats the advice to delete and recreate (223-225), and
the refusal has no warning. The delete card does show the whole template with its commands
(`crates/gui/farhelm-gui/src/approvals/model.rs:612-627`). An agent's delete offers no undo of its own.

Fix: when the stored template holds a command, say that agents cannot see its text, that a model belongs in the command
itself, and that the user can change the template in Templates. Do not suggest deleting it.

Suggested bucket: `highest`, because following Farhelm's own advice destroys text the user wrote. A template's command
is user-owned work. It is not certain that the route is established, since the user has to allow a delete card that
shows the command, so it is placed in the higher bucket. Otherwise it is `high`.

Confidence: confirmed from source for the text and the withheld fields. That the agent follows the advice is likely.

Possible cover: R-4BFBR (`CONTRACT/agent-cli-launch.md`) says "delete and recreate instead". R-WVMVV's own reason is
that "an agent cannot reproduce a template it did not write", which contradicts the advice.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
