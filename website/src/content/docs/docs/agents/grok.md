---
title: Grok Build 2.x
description: Running Grok Build 2.x in Farhelm — hook setup, launch options, Restart, status limits, and retired Grok sessions.
sidebar:
  order: 10
---

Farhelm runs the unified Grok Build 2.x `grok` CLI. You can launch it with Guarded, YOLO, or Custom permissions, and
optionally let Farhelm install Grok hooks so **Restart** can resume your conversations.

## Setup

Install Grok Build 2.x (`grok`) on each host where you want to run it and sign in there as usual. Grok Build 1.x is not
supported.

Grok reads its [hooks](/docs/how-it-works/agent-hook-injection/) from a file in its own configuration folder rather than
from a per-launch flag, so Farhelm never writes that file unless you opt in. The first time you pick **Grok Build 2.x**
in the [session launcher](/docs/using/start-a-session/), Farhelm offers three choices:

- **Set up and launch** (**Set up and replace** in **Replace with…**): turns on hook setup for all hosts and launches
  the session.
- **Launch without** (**Replace without** in **Replace with…**): launches without changing Grok's configuration, and
  asks again next time.
- **Don't ask again**: dismisses the launcher prompt across Farhelm without launching.

You can also change this setting or restore dismissed prompts any time under **Settings** → **Agents** → **Grok Build
2.x** (**Set up conversation tracking hooks on all hosts at launch**).

When enabled, Farhelm creates and keeps updated `~/.grok/hooks/farhelm.json` (or `$GROK_HOME/hooks/farhelm.json` if the
supervisor has `GROK_HOME` set) before each Grok launch. Any manual hooks you have in other files keep working.

:::note

Turning off setup stops future installations and updates. An installed hook can still report the conversation ID to
Farhelm, so **Restart** may still become available. Deleting `~/.grok/hooks/farhelm.json` (or
`$GROK_HOME/hooks/farhelm.json`) on every host where you started Grok while setup was on prevents future launches from
loading it; an already-running Grok session may keep reporting conversation IDs until it exits.

Uninstalling Farhelm also leaves the file in place. Outside Farhelm, the hook answers Grok silently. Hooks installed by
an updated supervisor do the same after you uninstall Farhelm.

:::

If you launch without setup, Grok runs normally. Farhelm shows a dismissible hint above the terminal until it can resume
the conversation. Without an installed hook, Farhelm can't track the conversation for **Restart**.

## Launching

Pick **Grok Build 2.x** in the [session launcher](/docs/using/start-a-session/) (or pass `--agent grok-build` on the
command line). Farhelm does not offer a model or effort picker for Grok Build 2.x; Grok uses its own defaults, or you
can switch inside Grok.

Grok Build 2.x offers three [permission modes](/docs/agents/#permission-modes):

- **Guarded** (default): passes `--permission-mode auto`, keeping Grok's approval checks active even if your own Grok
  default is unrestricted.
- **YOLO**: passes `--always-approve`. Hosts set to confirm YOLO launches ask before starting
  ([Confirm a YOLO launch](/docs/using/start-a-session/#confirm-a-yolo-launch)).
- **Custom**: passes your own permission flags instead of Farhelm's, and counts as YOLO for host confirmations. Do not
  pass `--leader` or `--no-leader` in Custom flags — Farhelm always supplies `--no-leader` itself so Grok's backend
  stays inside the session.

You can [supply the first message](/docs/using/start-a-session/#supply-the-first-message) or enter a conversation UUID
to [continue a conversation you know](/docs/using/start-a-session/#continue-a-conversation-you-know).

Current limits to keep in mind:

- **Status detection:** Grok Build 2.x uses generic activity status in the [session list](/docs/using/session-list/)
  (**running** while output changes, **idle** once quiet). Approval prompts and questions do not show as **waiting**.
- **Agent instructions:** Farhelm's Grok hooks do not automatically deliver `farhelm agent` instructions or the
  blocked-agent notification instruction.

## Restarting a conversation

When an [installed hook](/docs/agents/grok/#setup) reports a conversation UUID, Farhelm verifies the saved conversation
files before offering [Restart](/docs/using/stop-restart-resume/). **Restart** relaunches Grok with your permission
flags and `--resume <uuid>`.

Before resuming, Farhelm checks that the saved conversation files still exist and match that UUID. If they are missing
or mismatched, **Restart** becomes unavailable rather than silently opening a different conversation.

Two quirks to expect:

- If Grok itself fails to load a verified UUID on resume and opens a new conversation instead, Farhelm follows that new
  conversation once Grok reports it.
- After `/new` inside Grok, the new conversation stays pending until Grok saves and reports it. If Grok exits or crashes
  before that happens, Farhelm can still hold the previous UUID as its last known conversation.

## Existing Grok sessions

Sessions and templates created with the retired **Grok (old)** agent remain readable in your session list and
[Templates](/docs/using/launch-templates/), but Farhelm no longer starts new **Grok (old)** sessions and hides its
recent setups.

For an existing **Grok (old)** session, plain **Restart**, **Restart with**, and plain **Replace** are unavailable. Use
**Replace with…** or **Clone** and switch the agent to **Grok Build 2.x** (or another agent or custom command) to keep
working in the same folder. Templates that select or declare **Grok (old)** must be edited to change or remove it before
you can save or apply them.

Next: see [Agents](/docs/agents/), [Start a session](/docs/using/start-a-session/),
[Stop, restart, and resume](/docs/using/stop-restart-resume/), or [Settings](/docs/using/settings/).
