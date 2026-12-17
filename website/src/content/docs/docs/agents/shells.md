---
title: Shell sessions
description: Standalone Bash and Zsh sessions in Farhelm — when to use them, how status works, and how to start fresh.
sidebar:
  order: 40
---

You can start a standalone **Bash** or **Zsh** session from the
[session launcher](/docs/using/start-a-session/#choose-the-agent-and-how-it-runs) with no coding agent behind it. It
lives in your [session list](/docs/using/session-list/) like any other session — in a folder on your Mac, a remote host,
a Tensorlake sandbox, or a container — and stays running across disconnects.

If you already have an agent session open and just want a shell beside it, you do not need a separate shell session:
[open a shell tab inside the agent session](/docs/using/work-in-a-session/#open-a-shell-beside-the-agent) instead.

## Launch options

Shell sessions skip all agent-only controls: there is no model, reasoning effort, permission mode, initial prompt, or
conversation field.

Under **More options**, you can still set a [wrapper prefix](/docs/agents/agent-wrappers/) to run before `bash` or
`zsh`. Launch templates can also target a shell directly (`agent: bash` or `agent: zsh`). Bash and Zsh are launch types
of their own and cannot be selected as the agent type of a [custom command](/docs/agents/custom-commands/).

## Status detection

Shell sessions use Farhelm's basic activity detection: Farhelm checks the bottom of the visible terminal and marks the
session **Running** when output is changing and **Idle** after consecutive unchanged samples, whether or not a prompt is
visible.

There is no **Waiting** state. Redraws higher up the screen outside the sampled bottom area may not show as **Running**,
and **Idle** can take slightly longer to settle when many live sessions share the same host.

## Stopping and starting fresh

A shell has no conversation to resume, so **Restart** is always unavailable. Use **Replace** to start a fresh shell in
the same folder (including from an interrupted shell session), and **Stop** or **Delete** as with any other session (see
[Stop, restart, and resume](/docs/using/stop-restart-resume/)).
