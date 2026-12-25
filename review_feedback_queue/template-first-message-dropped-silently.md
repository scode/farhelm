# A template's first message is dropped without a word when another agent is chosen

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A saved template starts Claude with the instruction to review yesterday's commits. The user asks an agent to run it with
Goose this time. Goose takes no first message, so Farhelm drops the instruction and starts the session. The card shows
no prompt and gives no hint, and the command says "created". Agent and user both believe the review is running, while
the session waits for input.

## Details

`resolve_with` (`crates/farhelm-helm/src/agent_launch.rs:363-371`) keeps the prompt only when the final agent type
supports one, through `state.prompt.filter(…)`. The comment calls a leftover prompt "dormant", an idea that fits the
app's launcher, where the user sees the form. An explicit `--prompt` with such an agent is refused by name. The test
`initial_prompt_resolution_is_transient_and_explicit_flags_win` pins the silent drop for Bash. The manual lists the
agents that take no prompt, but not that a template's prompt is dropped.

Fix: refuse, naming the template's prompt and the agent, as for an explicit prompt. Or create the session and say on the
card and in the output that the template's first message was not sent.

Suggested bucket: `other`, because it needs an agent override on a template with a prompt, and the session shows that
nothing is running.

Confidence: confirmed from source.

Possible cover: R-26DT9 (`CONTRACT/agent-cli-launch.md`) says that these agents "refuse" initial prompts, which this
path does not do.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
