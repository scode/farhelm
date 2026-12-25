# A Codex wrapper can't ask for input during the check before a launch

Before a Codex launch from the Agent tab that carries a per-session profile, Farhelm runs the wrapper with
`codex app-server` once, without the session's terminal (R-ERPMS, `CONTRACT/launch-agent-options.md`). Conversation
hooks alone are enough for such a profile, so this is nearly every such launch (R-T7RS3, `CONTRACT/harness-codex.md`).
The agent wrappers page says that the wrapper must pass that subcommand through, and the Codex page says that the launch
fails when the wrapper can't answer. Neither says that it can't ask for a password or other input during that first run.

What a user can trip over: a wrapper that asks for a `sudo` password works for other agents, but the Codex launch fails
after about half a minute. A custom command is the way out.
