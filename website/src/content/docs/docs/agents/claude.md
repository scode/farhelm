---
title: Claude
description: Running Claude Code in Farhelm — sign-in, models, permissions, folder trust, Restart, and quirks.
sidebar:
  order: 10
---

Claude Code is one of Farhelm's first-class agents. Farhelm tracks whether it is running, waiting on you, or idle,
captures its conversation for **Restart**, and tells it how to use `farhelm agent` automatically.

## Installing and signing in

Install Claude Code (`claude`) on each host where you want to run it, and sign in on that host the way you normally do.
If you use a Claude consumer subscription, Farhelm leaves your sign-in alone and does not modify or proxy it.

If you configure an API endpoint for Claude on a remote host or sandbox in Farhelm, Farhelm passes that endpoint to the
session. If you configure an endpoint without a token (token set to **None**), Farhelm sends
`Authorization: Bearer farhelm-tokenless`, which the endpoint must ignore (if your gateway rejects that header, leave
Claude set to **None** in Farhelm and configure it on the host instead). Otherwise Claude uses whatever login or
configuration already lives on that host. Keep `claude` reasonably current; Farhelm does not install or manage Claude
versions.

## Models, effort, and permissions

In the [session launcher](/docs/using/start-a-session/), pick **Claude Code** (or type a Claude model or family name
such as `opus`, `sonnet`, or `fable` — the launcher suggests Claude Opus 5.6, Sonnet 5.6, and Fable 5.2, with Fable 5
under **Older models**). **Model** and **Effort** (`low`, `medium`, `high`, `xhigh`, `max`) are both optional — leave
either blank to use Claude's own default, or type a custom model ID if a newer model is not in the list yet.

Claude offers three [permission modes](/docs/agents/#permission-modes):

- **Guarded** (default): runs with `--permission-mode auto`, using Claude's automatic permission classifier rather than
  approving every action unconditionally.
- **YOLO**: runs with `--dangerously-skip-permissions`. On hosts set to confirm YOLO launches, Farhelm asks you to
  [confirm before starting](/docs/using/start-a-session/#confirm-a-yolo-launch).
- **Custom**: passes your own permission flags instead of Farhelm's. Because Farhelm cannot know what custom flags
  allow, it treats Custom launches as YOLO for confirmation checks. Do not include `--settings` in Custom flags —
  Farhelm passes `--settings` for conversation tracking and Claude Code honors only the last `--settings` flag, so
  Farhelm refuses it here (put your settings in Claude's own settings files instead; on the **Command** tab, a custom
  command declaring Claude can still pass `--settings` before `--`, in which case Farhelm keeps your flag and skips
  conversation tracking, so **Restart** may be unavailable).

You can also [supply the first message](/docs/using/start-a-session/#supply-the-first-message) from the launcher, or
enter a conversation ID to
[continue a conversation you know](/docs/using/start-a-session/#continue-a-conversation-you-know).

## Folder trust

On your Mac, remote SSH hosts, and standalone Tensorlake sandboxes added with **Add host**, Claude asks whether you
trust a folder the first time it opens there. While that question is on screen and Farhelm's trust switch is off,
Farhelm shows a hint above the terminal pointing to **Settings** → **Agents** → **Claude Code**. See
[Folder trust](/docs/using/start-a-session/#folder-trust) for how trust behaves across hosts and sandboxes.

The **Answer Claude's "trust this folder?"** switch is off by default for two reasons:

1. Granting trust lets the repository's Claude hooks and commands run, just as answering Yes yourself does.
2. Claude has no per-launch CLI flag for folder trust, so Farhelm edits Claude's settings file (normally
   `~/.claude.json` on the session's host, which also holds sign-in and per-folder state). Farhelm replaces the file
   atomically and changes only that folder's trust key, and it never adds trust for your home folder or any folder above
   it (including `/`), since Claude inherits trust into subfolders.

:::caution

A Claude session exiting at the exact same moment as a launch can rarely race the file write and lose an update from
either side. A future Claude update could also change `~/.claude.json` or its locking without warning, causing the edit
to stop working or collide with Claude's own writes.

:::

When Farhelm adds trust on the first launch in a new managed checkout, it tries to remove that trust entry when the
checkout is trashed. In a folder you picked yourself, the trust entry stays after the session ends. In a sandbox session
or container session, folder trust is set up automatically.

If an [agent wrapper](/docs/agents/agent-wrappers/) points Claude at a different config file, Farhelm's edit may not
reach that file and Claude may still ask.

## Restart and conversations

Farhelm attaches per-launch `SessionStart` and `Stop` hooks on the command line without editing Claude's configuration
on disk (see [how agent hooks work](/docs/how-it-works/agent-hook-injection/)). Farhelm learns the conversation ID as
soon as Claude starts and follows it across `/clear` and compaction, so [Restart](/docs/using/stop-restart-resume/)
resumes that exact conversation with `--resume <id>`, even when several sessions share a folder.

Once Claude has finished a turn in the conversation, **Restart** resumes by ID without checking for the transcript file
on disk — if Claude itself cannot find the conversation, it exits with its own error
(`No conversation found with session ID`) until you **Replace**. Before a finished turn is recorded (for example, before
your first prompt), if Farhelm finds no saved transcript file, **Restart** starts Claude fresh and adds a notice on the
session's bell naming the dropped conversation ID (with a **Copy** button) and how to try reopening it.

## Gotchas and quirks

- **Nested Claude processes:** Once Farhelm sees the top-level Claude process report, a sub-agent or nested `claude` run
  inside the session cannot take over **Restart**. If a nested `claude` somehow reports before the parent ever does,
  Farhelm corrects back to the parent the next time the parent reports (start, resume, `/clear`, compact, or the end of
  a turn) and notifies you.
- **Opening links from Linux hosts:** On Linux hosts, Claude Code treats `BROWSER` as an executable name rather than a
  command template, so Farhelm's normal browser forwarding does not work when Claude tries to open a link. Inside a
  Farhelm session, Claude can call `farhelm agent open-url` instead, which brings up Farhelm's
  [approval dialog](/docs/using/approve-agent-requests/).
- **Wrappers:** Resident wrapper scripts above `claude` work with conversation tracking. See
  [Agent wrappers](/docs/agents/agent-wrappers/) for setup details.
- **Status detection:** Claude Code has a dedicated screen reader in Farhelm, so busy indicators, the prompt at rest,
  and approval or question prompts update status in the [session list](/docs/using/session-list/) directly. Unrecognized
  screens fall back to checking whether terminal output is still changing.

Next: see [Agents](/docs/agents/), [Start a session](/docs/using/start-a-session/),
[Stop, restart, and resume](/docs/using/stop-restart-resume/), or [Settings](/docs/using/settings/).
