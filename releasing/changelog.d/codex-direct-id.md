---
kind: added
---
Choose **Codex (Farhelm)** in the session launcher to chat using the host's existing Codex sign-in, steer a running
turn or queue your next message. This option is experimental, and Codex can save trust for a new project even with
automatic folder trust off.

Guarded sessions use automatic review. Human review isn't available. If you have a custom agent named `codex-direct`,
you can still launch it from the app, but `--agent codex-direct` now selects Codex (Farhelm).

Restart keeps the last model and effort Codex confirmed. If Farhelm cannot confirm a switch, it warns you.

The prompt strip shows your choice immediately. During a turn, the menu distinguishes the current settings from the
ones you picked for the next turn.

Codex warnings appear in the conversation. MCP servers start quietly unless something goes wrong, in which case
Farhelm suggests what to check.
