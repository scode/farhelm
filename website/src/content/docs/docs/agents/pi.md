---
title: Pi
description: Launch options, project resource approval, conversation tracking, and caveats for Pi sessions in Farhelm.
sidebar:
  order: 10
---

Pi runs in Farhelm with [session restart](/docs/using/stop-restart-resume/) support, an optional setting for approving
project resources at launch, and basic activity status.

## Launch choices

Open the [session launcher](/docs/using/start-a-session/#choose-the-agent-and-how-it-runs) and pick **Pi**:

- **Model**: Optional. Leave it blank to use Pi's own configured default, or pick one of Farhelm's suggested OpenRouter
  models (or type any OpenRouter model ID). Explicit model choices are passed with `--provider openrouter`.
- **Effort**: Optional. Choose from seven thinking levels (**Off**, **Minimal**, **Low**, **Medium**, **High**,
  **xhigh**, or **Max**, passed through `--thinking`), or leave it on **Default**.
- **Permissions**: **YOLO** only. Pi has no built-in tool approval gate, so Farhelm labels every Pi launch **YOLO** and
  asks you to [confirm the launch](/docs/using/start-a-session/#confirm-a-yolo-launch) unless confirmations are skipped.
  See [permission modes](/docs/agents/#permission-modes).
- **Initial prompt**: Not supported. Pi treats a leading `@` as a file attachment even after `--`, so Farhelm does not
  offer the [first-message field](/docs/using/start-a-session/#supply-the-first-message) for Pi. Type your first prompt
  directly once Pi opens.

## Approving project resources

Pi's **YOLO** label covers tool actions, not project-level settings and extensions in the folder you open. Those are
controlled separately by the **Approve Pi project resources** switch in **Settings → Agents → Pi** (see
[Folder trust](/docs/using/start-a-session/#folder-trust)).

On your Mac, remote SSH hosts, and standalone Tensorlake sandboxes added with **Add host**, the switch is off by default
(`--no-approve`). Turning it on passes `--approve` on new launches so Pi loads the folder's project settings and
extensions without prompting, while leaving Pi's own saved configuration untouched. Sandbox sessions and container
sessions approve project resources by default.

Unlike Claude Code, Codex, Muse Code, and Antigravity, Farhelm does not detect Pi's project-resource prompt on screen
and does not show an inline hint banner in the terminal — enable the switch directly in Settings if you want it.

## Restart and Session file

Farhelm tracks Pi's conversation through a bundled extension loaded at launch (see
[how Farhelm tracks agent conversations](/docs/how-it-works/agent-hook-injection/)). **Restart** normally becomes
available after Pi's first reply.

To open an existing Pi conversation, expand **More options** and enter its **Session file** path (see
[Continue a conversation you know](/docs/using/start-a-session/#continue-a-conversation-you-know)). Relative paths are
resolved from the session's folder, and `~` is not expanded.

Before resuming, Farhelm verifies that the recorded session file still exists and still matches the conversation. If the
file is missing or changed — or if Pi runs without a session file — Farhelm withdraws **Restart** (and notifies you if
the file is missing) rather than silently starting a fresh conversation. A temporary error reading the file refuses only
that attempt and keeps **Restart** available so you can try again.

:::note

If a third-party Pi extension spawns a child Pi process that loads Farhelm's tracking extension, that child can
overwrite or clear the session's **Restart** target.

:::

## Status detection

Pi uses Farhelm's basic activity detection: the [session list](/docs/using/session-list/) shows **Running** while output
near the bottom of the terminal is changing and **Idle** once it settles. Farhelm does not detect a **Waiting** state
for Pi.
