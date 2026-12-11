---
title: Existing Cursor sessions
description: What happens to your Cursor sessions, commands and templates when you update Farhelm.
sidebar:
  hidden: true
---

Farhelm no longer offers Cursor for new sessions. You can keep working in an open Cursor session. The update keeps your
sessions, including stopped and interrupted ones, with the commands and permissions they started with. Farhelm doesn't
switch them to another agent.

If you're also updating past the switch away from tmux,
[Farhelm ends the old terminals](/docs/using/new-terminals/#what-happened-to-old-terminals), including Cursor's.

## Before you stop Cursor

Save anything you'll need from the conversation. Farhelm shows basic activity but can't track or resume a Cursor
conversation. **Restart**, **Restart with…** and plain **Replace** are unavailable. This also applies if you chose
Cursor as the **Agent type** for a [custom command](/docs/agents/custom-commands/).

Farhelm still watches Cursor's status line for a mode that bypasses safety checks. If it sees one, the
[permission shield](/docs/agents/#permission-modes) turns to YOLO even for a command you said would keep the checks.
Farhelm can miss a change, so check the mode in the terminal.

## Start another session

Choose [**Clone**](/docs/using/stop-restart-resume/#the-headers-actions) to keep the original session, or **Replace
with…** to start a new one on the same host in the same directory. **Replace with…** deletes the original session,
including its shell tabs and terminal history, once the new session starts. If the terminal is gone, the card in its
place offers **Replace with…**.

Both open the [session launcher](/docs/using/start-a-session/) with your saved choices. If you chose Cursor on the
**Agent** tab, you'll see it there but can't launch it. Pick another [agent](/docs/agents/) or switch to **Command**.
Check the model and permissions before launching.

If you declared Cursor on the **Command** tab, Farhelm keeps the command you wrote. To run it without declaring an
agent, turn off **Resume** if set, choose **None** for **Agent type** and remove `{farhelm_args}`. Answer
[**Runs in YOLO mode**](/docs/agents/custom-commands/#the-fields) for the command you'll run. You can still run a
command that calls `cursor-agent` this way.

[Earlier experimental containerized sessions](/docs/agents/containerized-sessions/#earlier-containerized-sessions) still
offer only **Delete**.

## Templates and scripts

[Edit any templates that chose Cursor](/docs/using/launch-templates/#edit-a-template) before using them again. In
scripts that use `--agent cursor`, choose another agent from `farhelm agent agents`. You can't register a
[custom agent](/docs/agents/custom-agents/) with the ID `cursor`. See
[Approve what agents do](/docs/using/approve-agent-requests/) for the limits on copying a session from the command line.
