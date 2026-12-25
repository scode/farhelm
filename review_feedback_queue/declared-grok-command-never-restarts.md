# A custom command that declares Grok Build never gets Restart, and nothing says which option is missing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user follows the guide for custom commands: on the Command tab they choose Grok Build as the agent type and enter
`grok {farhelm_args}` with a matching resume command. The session works, but Restart never becomes available. The cause
is a missing Grok option, `--no-leader`. Farhelm adds it for ordinary Grok sessions and not for custom commands, while
the Grok guide says Farhelm always supplies it. The notification that follows only asks for feedback.

## Details

Farhelm accepts a report about a Grok conversation only when the Grok process itself was started with `--no-leader`
(R-ZWC3B). A test at `crates/farhelm-supervisor/src/procs.rs:3277` rejects plain `grok`. For a session from the Agent
tab the helm adds the option (`crates/farhelm-helm/src/launches.rs:758-760`). In a custom command, `{farhelm_args}`
expands to nothing for Grok (`crates/farhelm-supervisor/src/agent_kind/mod.rs:797-820` and `hook_tail_args`), and saving
the command raises no objection. For OpenCode and Codex the same placeholder does supply the option that serves this
purpose.

What the user can read does not help:

- `website/src/content/docs/docs/agents/custom-commands.md:46-60` says only that Grok needs its hook setup.
- `website/src/content/docs/docs/agents/grok.md:53-55` says not to pass the option because "Farhelm always supplies
  `--no-leader` itself".
- The notification (`crates/farhelm-supervisor/src/service/notifications.rs:227-240`) says that Farhelm has not received
  the ID and asks for feedback. The hint about custom commands that other agents get is left out for Grok.

Farhelm's live test for a declared Grok command writes `grok --no-leader` into the command itself
(`crates/farhelm/tests/e2e/real_agent_capture/drift/declared_command.rs:103-105`), so it does not show the gap.

To verify, check what `{farhelm_args}` expands to for a command declared as Grok Build, or run that command with hooks
set up and submit a prompt.

Fix: let `{farhelm_args}` supply `--no-leader` for Grok when the command does not already contain it. Otherwise refuse
or warn when the command is saved. In either case correct both guides and add the hint about custom commands to the
notification.

Suggested bucket: high. Every session started this way is affected, the user followed the guide, and nothing lets them
find the cause. Confidence: confirmed from source for the missing option and the refusal; not observed running.

Possible cover: R-SJG9F promises the option only for commands that Farhelm generates. R-ZWC3B refuses reports without it
and does not mention telling the user. R-RW2D3 calls Grok's tracking partial, which does not cover wrong instructions
for setting it up.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
