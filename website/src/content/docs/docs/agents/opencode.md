---
title: OpenCode
description: "What is specific to running OpenCode under Farhelm."
sidebar:
  order: 10
---

The [support matrix](/docs/agents/) is the main reference for what Farhelm does with OpenCode. This page only adds what
is specific to OpenCode.

## Commands OpenCode runs

Farhelm starts OpenCode with `--standalone` so each session runs its own commands. If you ask OpenCode to run a build,
for example, [stopping or deleting](/docs/using/stop-restart-resume/#stop-or-delete) that session stops the build too.
Stopping a different OpenCode session leaves it running. By default OpenCode 2.x shares a background service, so without
the flag the build can belong to whichever session started that service first.

The [usual cleanup limits](/docs/agents/agent-wrappers/#what-happens-on-stop) apply. On a Mac, or on Linux without a
working systemd user manager, a program that detaches and hides or overwrites its environment can survive.

Once you [update Farhelm on the host](/docs/using/manage-hosts/#update-a-host), new OpenCode sessions get the flag even
when they inherit an older session's setup. The update leaves running sessions and existing shared services alone.
Sessions started before Farhelm 0.22 from a typed command or profile keep their old behavior.

On the **Agent** tab, Farhelm puts `--standalone` after the
[OpenCode session ID](/docs/using/start-a-session/#continue-a-conversation-you-know) if you supply one and before any
[initial prompt](/docs/using/start-a-session/#supply-the-first-message). The ID is for that start only. Farhelm can't
track an OpenCode conversation, so **Restart** stays unavailable.

If you use a [wrapper](/docs/agents/agent-wrappers/#what-the-wrapper-must-pass-through) or a
[custom command](/docs/agents/custom-commands/#declaring-the-agent), make sure `--standalone` reaches OpenCode as an
option. OpenCode refuses it together with `--server`. Farhelm doesn't check your OpenCode version or retry without the
flag if your command or an older OpenCode rejects it.

If OpenCode starts and immediately rejects the flag, the new session shows **Exited**.
[**Replace** and **Replace with**](/docs/using/stop-restart-resume/#the-headers-actions) can still delete the original
session. If you're unsure, try **Clone** first to leave the original alone.

## Gotchas and quirks

- Only models from OpenCode's own provider can be chosen. A model name without a provider, such as `grok-4.6`, is passed
  to OpenCode as `opencode/grok-4.6`, and a name that starts with any other provider is refused.
