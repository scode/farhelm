---
title: Claude
description: "What is specific to running Claude Code under Farhelm."
sidebar:
  order: 10
---

The [support matrix](/docs/agents/) is the main reference for what Farhelm does with Claude. This page only adds what is
specific to Claude.

## Gotchas and quirks

- Guarded selects Claude's auto mode with `--permission-mode auto`: its classifier can approve or block actions without
  asking about everything. Your allow rules, hooks and later mode switches can loosen it. See
  [Permission modes](/docs/agents/#permission-modes). Farhelm also tries to notice **bypass permissions on** in Claude's
  status line and show a YOLO shield; this is best effort, not a check of your allow rules or hooks.
- Claude may ask whether you trust a directory the first time it starts there. Answer in the session's terminal, or, on
  a local host, an SSH host or a persistent host you create with **Add host**, enable **Answer Claude's "trust this
  folder?"** under **Settings → Agents → Claude Code**. The switch lets Farhelm edit Claude's own settings when you
  launch a Claude Code session from the **Agent** tab. See
  [workspace trust](/docs/using/start-a-session/#workspace-trust) for disposable sessions, the home directory
  protections and when Farhelm removes the entry.
- If you start Claude through a [wrapper prefix](/docs/agents/agent-wrappers/) or a
  [custom command](/docs/agents/custom-commands/), Farhelm can follow its conversation through multiple wrappers that
  stay running. Each wrapper must pass Claude's arguments and environment through. See
  [Agent wrappers](/docs/agents/agent-wrappers/) for the requirements and how Farhelm switches back at the end of a turn
  if another Claude started inside the session reports first.
- Claude saves a conversation only once you send it a first prompt. If you restart a Claude session before that, there
  is nothing to resume, so Restart starts Claude afresh in the same directory instead. The same happens if the
  conversation's file was removed later, by Claude's own cleanup for example. Farhelm checks whether the conversation
  file Claude named exists, so a wrapper that gives Claude a different view of its home directory than the host has (a
  separately mounted `~/.claude`, say) makes every Restart start afresh.
- On a Linux host, Claude's own way of opening links does not reach your browser through Farhelm. Ask it to run
  `farhelm agent open-url -- <url>` instead
  ([Open links from a remote session](/docs/using/approve-agent-requests/#open-links-from-a-remote-session)).
