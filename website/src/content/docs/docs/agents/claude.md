---
title: Claude
description: Running Claude Code in Farhelm — sign-in, models, permissions, folder trust, Restart, and experimental Claude (Farhelm).
sidebar:
  order: 10
---

Farhelm runs Claude Code (`claude`) in two ways:

- **Claude Code**: runs `claude` inside a normal session terminal. It is one of Farhelm's first-class agents — Farhelm
  tracks whether it is running, waiting on you, or idle, captures its conversation for **Restart**, and tells it how to
  use `farhelm agent` automatically. Use this for everyday work.
- **[Claude (Farhelm)](#claude-farhelm)** (experimental): runs your installed Claude Code through Anthropic's official
  Claude Agent SDK and draws a local transcript and prompt editor inside Farhelm instead of Claude's terminal UI.

Everything below up to [Claude (Farhelm)](#claude-farhelm) applies to standard terminal Claude Code.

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
Farhelm shows a hint above the terminal pointing to **Settings** → **Agents** → **Claude Code** (which holds both
**Allow Claude (Farhelm)** and **Answer Claude's "trust this folder?"**). See
[Folder trust](/docs/using/start-a-session/#folder-trust) for how trust behaves across hosts and sandboxes.

The **Answer Claude's "trust this folder?"** switch governs both terminal Claude Code and experimental **Claude
(Farhelm)**, and is off by default for two reasons:

1. Granting trust lets the repository's Claude hooks and commands run, just as answering Yes yourself does.
2. For terminal Claude Code, Claude has no per-launch CLI flag for folder trust, so Farhelm edits Claude's settings file
   (normally `~/.claude.json` on the session's host, which also holds sign-in and per-folder state). Farhelm replaces
   the file atomically and changes only that folder's trust key, and it never adds trust for your home folder or any
   folder above it (including `/`), since Claude inherits trust into subfolders. (**Claude (Farhelm)** never edits
   `~/.claude.json`, so it can start in your home folder and folders above it, though it still requires this switch to
   be on for every start and **Restart**.)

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

## Claude (Farhelm)

:::caution[Experimental]

Claude (Farhelm) is early and not recommended for everyday work yet. Behavior and layout may change or break between
releases. Use standard **Claude Code** above for daily driving.

:::

Claude (Farhelm) runs your installed Claude Code through Anthropic's official Claude Agent SDK instead of running
Claude's terminal UI. Farhelm draws the session itself as a local, terminal-styled transcript with a prompt editor at
the bottom, sharing the same layout, folded work groups, character/word/line text selection, links, attachments, and
keyboard shortcuts as [Antigravity (Farhelm)](/docs/agents/antigravity/#antigravity-farhelm) (see
[Work in a session](/docs/using/work-in-a-session/#antigravity-farhelm-sessions)). When space allows, the prompt strip
shows an estimated `Context ~NN%` gauge (updating after ordinary replies and `/compact`), with exact counts and a note
that it is based on Claude's effective context window on hover.

Here is what works differently from standard terminal Claude Code:

- **Linux x86-64 SSH hosts only**: Claude (Farhelm) runs only on remote Linux x86-64 SSH hosts. It is not available on
  your Mac, on non-x86-64 hosts, in [Tensorlake sandboxes](/docs/using/tensorlake-sandboxes/) (neither sandbox sessions
  nor standalone sandboxes added with **Add host**), or in [container sessions](/docs/agents/containerized-sessions/).
- **Host prerequisites and setup guide**: Before creating or restarting a session, Farhelm checks that the session host
  has **Node.js 20 or later** (with `npm` and write access to npm's global folder), **Claude Code 2.1.354 or later**
  (`claude`, signed in on that host), and **Claude Agent SDK 0.3.354 or later** installed globally
  (`npm install -g @anthropic-ai/claude-agent-sdk`). In the session launcher, **Set up Claude on the session host**
  expands copyable commands without losing your draft so you can install missing prerequisites and retry. Unlike Codex
  (Farhelm), Claude (Farhelm) uses a Farhelm-configured Claude API endpoint on an SSH host (leaving host configuration
  alone when set to **None**).
- **Opt-in consent and potential charges**: Claude (Farhelm) starts off per helm under **Settings → Agents → Claude Code
  → Allow Claude (Farhelm)** (also linked from **Settings → Agents → Claude (Farhelm)**). Turning it on — in Settings,
  on first interactive launch, or on an interactive **Restart** after turning it off — opens **Enable Claude
  (Farhelm)?** explaining that Farhelm runs Claude Code through the Agent SDK using the host's account settings, that
  usage charges may apply even if you already use Claude Code in a terminal, and linking to
  [Anthropic's compliance guidance](https://code.claude.com/docs/en/legal-and-compliance). Turning it off blocks new
  starts and restarts (including agent requests and bulk operations) while leaving running sessions alone. Consent stays
  local to your helm and is never exported in configuration transfer or enabled by templates, agent approvals, **Skip
  session confirmations**, or folder trust.
- **Folder trust required on every start**: Because Claude (Farhelm) cannot show Claude's interactive folder-trust
  prompt, **Settings → Agents → Claude Code → Answer Claude's "trust this folder?"** must be on for every start,
  **Restart**, **Replace**, and agent-requested launch. Project hooks, commands, and servers may run without asking.
  Farhelm never edits `~/.claude.json` for Claude (Farhelm), pins the resolved folder through approval and launch, and
  allows starting in your home folder and folders above it.
- **Queueing while busy, prompt status, and no voice dictation**: Prompts sent while a turn is running wait in the
  host-side queue and go out in order once the current turn finishes (Claude (Farhelm) does not steer an active turn).
  Waiting messages show a dim line underneath saying what they are waiting for and for how long until Claude picks them
  up, and while Claude has not started on a message the activity line reads `Waiting for Claude`. If one of your Claude
  hooks blocks a prompt, a warning under it says so and shows the hook's reason. Voice dictation is not available for
  Claude (Farhelm) — Farhelm refuses before opening the microphone and will not send a kept recording to a Claude
  (Farhelm) session.
- **Inline approvals, question forms, and subagents**: In **Guarded** mode, Farhelm asks inline (**Allow once** or
  **Deny**) for supported built-in tools (file reads and edits, searches, notebook edits, web search/fetch, and Bash
  commands without sandbox or domain exceptions), including from subagents. Requests from MCP servers, unsupported
  tools, commands requesting sandbox exceptions, and credential-looking prompts are declined with a notice, and built-in
  tools that change permissions or folders or schedule remote work (such as plan mode, worktrees, and scheduled or
  remote triggers) are excluded at launch. Structured blocking questions open as submit-only forms (no **Decline** or
  **Cancel question**). Live subagents pin in up to three rows above the activity line with reported progress (hover a
  row for its full name and any known assignment or progress, hidden while a permission request or question form waits),
  and a waiting subagent marks the session **Waiting** without blocking main prompts. Interrupting a turn with `Esc` or
  `Ctrl+C` can stop background agents while leaving running commands going — use **Stop** to end the session.
- **Launch-only settings, `/clear`, and `/compact`**: Model, effort, and permissions cannot be changed mid-session — use
  **Restart with…** instead. `/model`, `/effort`, and `/permission` are omitted from the `/` menu (typing `/model` or
  `/effort` keeps your draft and points to **Restart with…** without sending anything), leaving `/clear` and (in
  sessions started on updated builds) `/compact` ahead of agent commands; typing a bare `/` leaves `/clear` unselected
  so `Enter` alone cannot accidentally clear the conversation. While idle with nothing pending, `/compact` summarizes
  the conversation to free context while letting you keep editing your draft (compaction itself can use tokens, and
  updates the estimated context gauge when available). `Esc` cannot cancel an in-progress `/clear` and explains how to
  stop the session instead.
- **Restart, hooks, and no Open by ID**: Conversation tracking and **Restart** work natively through the Agent SDK with
  no terminal hooks; Farhelm appends its `farhelm agent` pointer (and blocked-agent instruction when enabled) to Claude
  Code's system prompt preset on start and resume (kept across `/clear`). **Restart** and **Restart with…** become
  available only after Claude confirms a prompt on the conversation (not at startup, and after `/clear` only once the
  new conversation has a confirmed prompt), and warn that Claude may continue work and incur charges. Opening an
  existing conversation by ID (`--conversation` or **Conversation ID** in the launcher or **Restart with…**) is not
  supported.

### Start a Claude (Farhelm) session

In the [session launcher](/docs/using/start-a-session/), pick **Claude (Farhelm)** (marked with an **Experimental**
badge). Typing a Claude model or family name such as `opus` or `sonnet` without picking an agent still selects standard
**Claude Code**, so select **Claude (Farhelm)** explicitly when you want it.

Claude (Farhelm) shares standard Claude Code's model catalog and effort levels (`low`, `medium`, `high`, `xhigh`,
`max`), passed through the Agent SDK. Permission modes are **Guarded** (default — requires Claude's `auto` mode,
verified at launch, resume, and `/clear`, and fails closed if auto mode cannot be confirmed or is lost mid-session) and
**YOLO** (unrestricted access). There is no **Custom** permission-flags mode, though
[agent wrappers](/docs/agents/agent-wrappers/) are supported (keep stdout clean and expose `node`, `npm`, and `claude`
outside the project folder without interactive prompts).

Initial prompts become the session's first turn through the SDK. From the CLI (`farhelm agent create` or
`farhelm spawn`), pass `--agent claude-direct`. Claude (Farhelm) runs only as an agent launch, not as a custom
**Command** launch.

---

Next: see [Agents](/docs/agents/), [Start a session](/docs/using/start-a-session/),
[Stop, restart, and resume](/docs/using/stop-restart-resume/), or [Settings](/docs/using/settings/).
