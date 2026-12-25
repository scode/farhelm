# Questions about a plain command session speak of an agent and a conversation it does not have

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts a session that runs an ordinary command, for example `npm run dev`. When they press Replace to start it
again, Farhelm asks: "Still running - replacing kills the agent and discards the conversation". There is no agent and no
conversation. Stop asks whether to "Stop the agent", and after the command ends, Restart's help explains that Farhelm
can't resume conversations for "this agent". The user may wonder whether they are on the wrong session, or what
conversation they are about to lose.

## Details

`program_word` (`crates/gui/farhelm-gui/src/session_list/stop.rs:120-126`) returns "shell" when `launch.is_shell()` and
"agent" for everything else. `replaced_program` in `session_list/replace.rs` makes the same test. `is_shell` is true
only for a launcher selection of Bash or Zsh (`crates/farhelm-proto/src/session_launch.rs:282`), so every command launch
is called an agent. `offer_clause` in `session_list/restart.rs` does the same for a session that reports no
conversation.

A command that wraps a real agent has a recognized agent kind or a declared agent type, so the two cases can be told
apart. A fix says "the command" and leaves out the conversation when the launch is a command without a recognized or
declared agent.

Confidence: confirmed from source, not run. Suggested bucket: other, because it is confusing wording and nothing is
lost. R-94YRK specifies "shell" for Bash and Zsh and does not mention commands. R-B6ZV0 itself speaks of "the agent,
shell or command". This came from the whole-product user-experience review.
