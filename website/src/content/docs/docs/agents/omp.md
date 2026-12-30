---
title: OMP
description: Launch options, Guarded write mode, conversation tracking, and caveats for OMP sessions in Farhelm.
sidebar:
  order: 10
---

OMP (`omp`, the `@oh-my-pi/pi-coding-agent` CLI) runs in Farhelm with Guarded mode by default,
[session restart](/docs/using/stop-restart-resume/) support, and basic activity status.

## Launch choices

Open the [session launcher](/docs/using/start-a-session/#choose-the-agent-and-how-it-runs) and pick **OMP**:

- **Model**: Optional. Leave it blank to use OMP's own configured default, or pick one of Farhelm's suggested OpenRouter
  models (or type any OpenRouter model ID). Explicit model choices are passed with `--provider openrouter`.
- **Effort**: Optional. Choose from seven thinking levels (**Off**, **Minimal**, **Low**, **Medium**, **High**,
  **xhigh**, or **Max**, passed through `--thinking`), or leave it on **Default**. OMP's own `auto` thinking level is
  not offered in the launcher.
- **Permissions**: **Guarded** is selected by default — OMP's write mode (`--approval-mode write`), which approves edits
  inside your folder automatically and asks before other actions. You can also pick **YOLO** (`--approval-mode yolo`),
  **Approve** (`--approval-mode always-ask`, asks before every tool action), or **Custom** permission flags (Farhelm
  refuses `--append-system-prompt` in Custom flags because Farhelm passes it itself and OMP keeps only the last one; put
  extra instructions in your first message instead). See [permission modes](/docs/agents/#permission-modes).
- **Initial prompt**: Supported. You can
  [supply the first message](/docs/using/start-a-session/#supply-the-first-message) in the launcher.

## Restart and Session file

Farhelm tracks OMP's conversation through a bundled extension loaded at launch (see
[how Farhelm tracks agent conversations](/docs/how-it-works/agent-hook-injection/)). **Restart** normally becomes
available after OMP's first reply — or right away after `/new`, which OMP saves immediately.

To open an existing OMP conversation, expand **More options** and enter its **Session file** path (see
[Continue a conversation you know](/docs/using/start-a-session/#continue-a-conversation-you-know)). Relative paths are
resolved from the session's folder, and `~` is not expanded.

Before resuming, Farhelm checks that the recorded session file still exists and still matches the conversation. If the
file was moved, deleted, compressed to `.jsonl.gz`, or stored outside a regular session file, Farhelm withdraws
**Restart** (and notifies you if the file is missing) rather than silently starting a fresh conversation. A temporary
error reading the file refuses only that attempt and keeps **Restart** available so you can try again.

## Status detection

OMP uses Farhelm's basic activity detection: the [session list](/docs/using/session-list/) shows **Running** while
output near the bottom of the terminal is changing and **Idle** once it settles. Farhelm does not detect a **Waiting**
state for OMP, so approval prompts in **Guarded** or **Approve** mode show as **Idle** once the screen stops moving.

## Caveats

- **Wrappers and process layout**: Farhelm only accepts conversation tracking from the foreground OMP runtime
  (Bun-executed or compiled `omp`) under the session's terminal. Running OMP through Node, an unrecognized
  [agent wrapper](/docs/agents/agent-wrappers/), or an `npm` script on a host where `/bin/sh` is `dash` (which leaves an
  extra `sh -c` process running above OMP) works as a terminal session, but **Restart** stays unavailable. If you
  declare OMP on a [custom command](/docs/agents/custom-commands/), make sure the command accepts the flags Farhelm
  inserts at `{farhelm_args}`.
- **Farhelm upgrades**: If a Farhelm update changes OMP's bundled tracking extension, already-running OMP sessions lose
  conversation tracking and show a session-tracking notification. Use **Restart** to restore tracking with the current
  extension and resume the last saved conversation (or **Replace with…** to start fresh when no saved conversation can
  resume). If the extension file on disk differs from what the current Farhelm build installs, the notification names
  the file to remove first so Farhelm can reinstall it.
- **Moving session files**: OMP can move a session file without emitting an event. If OMP exits right after moving a
  file, the saved path can go stale and **Restart** will be unavailable for that session.
