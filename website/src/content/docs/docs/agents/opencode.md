---
title: OpenCode
description: "What is specific to running OpenCode under Farhelm."
sidebar:
  order: 10
---

The [support matrix](/docs/agents/) is the main reference for what Farhelm does with OpenCode. This page only adds what
is specific to OpenCode.

## Choosing a model

Leave **Model** blank in the [session launcher](/docs/using/start-a-session/#choose-the-agent-and-how-it-runs) to use
OpenCode's configured default. Farhelm leaves the environment variable `OPENCODE_CONFIG_CONTENT` alone.

To choose a model, pick a suggestion or type a name from OpenCode's own provider. Farhelm refuses other providers. For
example, if you enter `grok-4.6` or `opencode/grok-4.6`, Farhelm sets `OPENCODE_CONFIG_CONTENT` to
`{"model":"opencode/grok-4.6"}` for this launch. Programs OpenCode starts can inherit it. Farhelm doesn't edit your
configuration files or saved conversations.

If you choose a model and the variable is already set on the session's host, even to an empty string, OpenCode won't
start. The session shows **Exited** and the terminal names the variable without printing its contents. Leave **Model**
blank and try again. OpenCode runs in [YOLO mode](/docs/agents/#permission-modes) with `--auto`, so overwriting the
variable could drop rules that explicitly deny actions. Only unset it if you've accounted for those settings elsewhere.

Farhelm checks the variable after your login shell and any [wrapper](/docs/agents/agent-wrappers/) have set up the
environment. With a model chosen, the first program your wrapper sees is a shell that checks the variable and starts
OpenCode. Make sure the wrapper forwards the whole command, even when it doesn't start with `opencode`.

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

## Gotchas and quirks

If OpenCode rejects a flag at startup, the session shows **Exited**. If OpenCode 2.x complains about `--model`, you may
be running a command saved by an older version of Farhelm. Plain
[**Replace**](/docs/using/stop-restart-resume/#the-headers-actions), `farhelm agent clone` and
`farhelm spawn --inherit-agent` copy the saved command.

Use **+** (New session), **Clone** in the app or **Replace with** to build a fresh command from your choices on the
**Agent** tab. This also works with [launch templates](/docs/using/launch-templates/), `farhelm agent create` and
`farhelm spawn` without `--inherit-agent`. Farhelm's own `--model` option still works.

If you want to keep the original session, try **+** (New session) or **Clone** in the app first. **Replace** and
**Replace with** can delete the original as soon as Farhelm creates the new session, even if OpenCode immediately
rejects a flag or the check for `OPENCODE_CONFIG_CONTENT` stops it from starting.

If the shell starts but can't find `opencode`, the session shows **Exited** with the reason in the terminal. With
**Model** blank and no wrapper, Farhelm starts `opencode` directly, so a missing program shows
[**Error**](/docs/using/start-a-session/#when-a-launch-fails).
