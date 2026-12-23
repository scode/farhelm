---
title: Muse
description: Running Muse Code in Farhelm — launch options, folder trust, Restart, status detection, and quirks.
sidebar:
  order: 10
---

Farhelm launches Muse Code (`muse`), tracks its conversations for **Restart**, tells it how to use `farhelm agent`, and
reads its basic screen states. Install `muse` on each host where you want to run it and sign in there as usual. For
conversation tracking and **Restart**, use Muse 1.4.14 or newer.

## Launch choices

In the [session launcher](/docs/using/start-a-session/), pick **Muse Code** (or choose a suggested Muse model:
`muse-wonder-1.0`, `muse-ember-1.1`, or `muse-spark-1.3`). **Model** and **Effort** (`minimal`, `low`, `medium`, `high`,
and `xhigh` on all three, plus `max` on `muse-ember-1.1`, custom model IDs, or when no model is chosen) are optional —
leave them blank to use Muse's defaults, or type a custom model ID.

Muse offers three [permission modes](/docs/agents/#permission-modes):

- **Guarded** (default): runs `muse --permission-profile :auto-review`, using Muse's AI reviewer and workspace sandbox.
- **YOLO**: runs `muse --yolo`, disabling approval prompts and the sandbox and trusting the folder for that run. Hosts
  set to confirm YOLO launches ask before starting
  ([Confirm a YOLO launch](/docs/using/start-a-session/#confirm-a-yolo-launch)).
- **Custom**: passes your own permission flags instead of Farhelm's, and counts as YOLO for host confirmations.

You can [supply the first message](/docs/using/start-a-session/#supply-the-first-message) when starting a fresh Muse
session. Muse's `resume` subcommand does not take a message argument, so the first-message field is not available when
you start on a named conversation.

## Folder trust

On your Mac, remote SSH hosts, and standalone Tensorlake sandboxes added with **Add host**, **Settings** → **Agents** →
**Muse Code** → **Answer Muse's workspace-trust question** is off by default. While Muse's trust prompt is on screen and
that switch is off, Farhelm shows a hint above the terminal.

Turning the switch on adds `--trust-workspace` to each Muse launch without changing Muse's saved configuration. As when
you answer Yes yourself, the repository's hooks, settings, and commands can then run. YOLO launches, sandbox sessions,
and container sessions trust the folder automatically. See [Folder trust](/docs/using/start-a-session/#folder-trust) for
details.

## Restarting a conversation

On Muse 1.4.14 and newer, Farhelm passes per-launch `SessionStart` and `Stop` hooks on the command line without
installing plugins or editing Muse's configuration (see
[how agent hooks work](/docs/how-it-works/agent-hook-injection/)).

Muse reports its conversation UUID when you send your **first prompt**, not when the process opens. Once captured,
[Restart](/docs/using/stop-restart-resume/) resumes that conversation with `muse resume <id>` while keeping your
permission flags. You can also enter a conversation ID in the launcher to
[continue a conversation you know](/docs/using/start-a-session/#continue-a-conversation-you-know).

Two caveats to know about:

- **After `/clear` or `/new`:** Muse changes its conversation ID right away, but waits until you send a prompt before
  firing its next `SessionStart` hook. If you hit **Restart** before sending a prompt in the new conversation, Farhelm
  can still resume the previous one.
- **Older Muse sessions:** Muse sessions created before Farhelm added Muse conversation tracking have no stored resume
  command. **Restart** stays unavailable for those sessions until you start a fresh one with **Replace** or **Clone**.

## Status detection and quirks

Muse's screen reader recognizes Muse's Working, Thinking, and Calling tools indicators, its input prompt at rest, and
shows **waiting** (firing Waiting sounds and ntfy alerts) for folder-trust prompts, question forms, and shell command
approvals. The trust hint bar above the terminal applies only to the folder-trust prompt, and opening `/model` leaves
the previous status in place. Unrecognized prompt layouts can still read **idle** or fall back to generic activity
status (**running** while output changes, **idle** when quiet).

Farhelm does not probe Muse's version. An older `muse` without per-launch hook support still launches, and **Restart**
will explain why it cannot resume. Resident [agent wrappers](/docs/agents/agent-wrappers/) above `muse` work with
conversation tracking.

Next: see [Agents](/docs/agents/), [Start a session](/docs/using/start-a-session/), or
[Stop, restart, and resume](/docs/using/stop-restart-resume/).
