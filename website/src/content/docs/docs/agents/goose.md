---
title: Goose
description: Launch options, permission modes, conversation tracking, and caveats for Goose sessions in Farhelm.
sidebar:
  order: 10
---

Goose runs in Farhelm through `goose session` with full [session restart](/docs/using/stop-restart-resume/) support and
basic activity status.

## Launch choices

Open the [session launcher](/docs/using/start-a-session/#choose-the-agent-and-how-it-runs) and pick **Goose**:

- **Model**: Optional. Leave it blank to use Goose's own configured default, or pick one of Farhelm's suggested
  OpenRouter models (or type any OpenRouter model ID). Explicit model choices are passed to Goose with
  `--provider openrouter`.
- **Effort**: Optional. Choose **Off**, **Low**, **Medium**, **High**, or **Max** (`GOOSE_THINKING_EFFORT`), or leave it
  on **Default**.
- **Permissions**: **YOLO** (`GOOSE_MODE=auto`) is selected by default because Goose has no Guarded mode; starting in
  YOLO still prompts you to [confirm the launch](/docs/using/start-a-session/#confirm-a-yolo-launch). You can also
  choose **Approve** (asks before every tool action), **Smart approve** (asks only before actions Goose judges risky),
  or **Chat** (conversation only, no tools). See [permission modes](/docs/agents/#permission-modes) for how these map
  across agents.
- **Initial prompt**: Not supported. Goose's interactive session command does not accept a starting message on the
  command line, so the [first-message field](/docs/using/start-a-session/#supply-the-first-message) is unavailable for
  Goose. Type your first prompt directly in the terminal once Goose opens.

You can still set a [wrapper prefix](/docs/agents/agent-wrappers/) under **More options**.

## Restart and Session ID

Farhelm learns Goose's conversation as soon as Goose starts, so **Restart** is normally available right away (see
[how Farhelm tracks agent conversations](/docs/how-it-works/agent-hook-injection/)).

To open an existing Goose conversation, expand **More options** and enter its **Session ID** (see
[Continue a conversation you know](/docs/using/start-a-session/#continue-a-conversation-you-know)).

Two caveats to keep in mind:

- **Conversations started outside Farhelm**: Farhelm can only track a Goose conversation that was originally started
  inside Farhelm. Opening an external conversation by **Session ID** works for that launch, but plain **Restart** stays
  unavailable. If you use **Restart with** to switch an existing session to a different **Session ID**, Farhelm clears
  the previous Restart target until the new conversation checks in.
- **Native Goose sub-agents**: If Goose spawns a native sub-agent (or a nested Goose run inside the session), that child
  run can overwrite the session's **Restart** target.

## Status detection

Goose uses Farhelm's basic activity detection: the [session list](/docs/using/session-list/) shows **Running** while
output near the bottom of the terminal is changing and **Idle** once it settles. Farhelm does not recognize Goose's
approval prompts or questions as **Waiting**, so a prompt in **Approve** or **Smart approve** mode shows as **Idle**
once the screen stops moving.
