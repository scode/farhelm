---
title: OpenCode
description: Launch options, model selection, one-time Session ID starts, and command cleanup for OpenCode sessions in Farhelm.
sidebar:
  order: 10
---

OpenCode runs in Farhelm as a terminal session with model selection, YOLO mode, and isolated tool-command cleanup,
without automatic conversation tracking or **Restart**.

## Launch choices

Open the [session launcher](/docs/using/start-a-session/#choose-the-agent-and-how-it-runs) and pick **OpenCode**:

- **Model**: Optional. Leave it blank (**Agent default**) to use OpenCode's own configured default or a provider from
  your own OpenCode configuration. When you choose a model explicitly, Farhelm suggests OpenCode Zen models
  (`opencode/...`) and also accepts any custom Zen model name — either `opencode/<model>` or a bare `<model>` name,
  which Farhelm qualifies as `opencode/<model>`. An empty `opencode/` prefix or any other provider prefix is refused
  under **Model** before launch.
- **Effort**: Not offered for OpenCode.
- **Permissions**: **YOLO** only. Farhelm passes `--auto`, which auto-approves permissions that are not explicitly
  denied, and asks you to [confirm the launch](/docs/using/start-a-session/#confirm-a-yolo-launch) unless confirmations
  are skipped. See [permission modes](/docs/agents/#permission-modes).
- **Initial prompt**: Supported. You can
  [supply the first message](/docs/using/start-a-session/#supply-the-first-message) in the launcher.

:::note

When you pick a model explicitly in the launcher, Farhelm passes it through `OPENCODE_CONFIG_CONTENT` without editing
OpenCode's config files. If `OPENCODE_CONFIG_CONTENT` is already set in your login shell or
[wrapper prefix](/docs/agents/agent-wrappers/) — even if empty — Farhelm exits before starting OpenCode rather than
overwriting settings that could hold explicit permission denials. Leave **Model** blank to keep your existing variable,
or unset `OPENCODE_CONFIG_CONTENT` before launching (see
[When a launch fails](/docs/using/start-a-session/#when-a-launch-fails)).

:::

## Why Restart is unavailable

Farhelm does not track OpenCode conversations automatically, so **Restart** is always unavailable for OpenCode sessions.
Use **Replace** when you want a fresh OpenCode session in the same folder (see
[Stop, restart, and resume](/docs/using/stop-restart-resume/)).

If you already know an OpenCode **Session ID**, expand **More options** in the session launcher and enter it there (see
[Continue a conversation you know](/docs/using/start-a-session/#continue-a-conversation-you-know)). That opens the
conversation for that launch only — plain **Restart** remains unavailable afterward.

## Commands OpenCode runs

OpenCode 2.x can run tool commands through a shared background service. When two sessions share that service, stopping
or deleting the session that started it can cut off commands belonging to the other session.

To keep each session's tool commands inside the session that requested them, Farhelm passes `--standalone` on every new
OpenCode launch — including named **Session ID** starts and [custom commands](/docs/agents/custom-commands/) that
declare OpenCode. That lets **Stop** and **Delete** clean up the session's own tool commands without affecting other
OpenCode sessions.

If you use an [agent wrapper](/docs/agents/agent-wrappers/), a custom command, or an older OpenCode version that does
not accept `--standalone`, the launch fails visibly rather than silently falling back without the flag.

## Status detection

OpenCode uses Farhelm's basic activity detection: the [session list](/docs/using/session-list/) shows **Running** while
output near the bottom of the terminal is changing and **Idle** once it settles. Farhelm does not detect a **Waiting**
state for OpenCode.
