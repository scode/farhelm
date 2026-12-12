---
title: Grok Build 2.x
description: How to switch to unified Grok, set up Restart and reuse choices from an old Grok session.
sidebar:
  order: 10
---

Choose **Grok Build 2.x** in the [session launcher](/docs/using/start-a-session/). If you already have a **Grok (old)**
session, [read this before stopping it](#existing-grok-sessions). Farhelm can't restart it.

## Setup

Install and sign in to the unified Grok Build CLI on each host where you'll run it. To
[switch an existing installation](https://docs.grok.com/build/whats-new), run `grok update --channel unified` there.
Check `grok --version`. The first version number must start with `2.` even if the same line mentions a 1.x public
version. Farhelm checks the version when it starts Grok directly and leaves the channel choice to you.

Grok can ask whether you trust the directory, for example when it finds hooks in a new project. Answer in the terminal.
Farhelm can't answer for you or tell when Grok is waiting, so the session can show **Idle** while the question is up.

For [**Restart**](/docs/using/stop-restart-resume/), turn on **Set up conversation hooks on all hosts** in **Settings →
Agents → Grok Build 2.x**, or choose **Set up and launch** when the session launcher offers it. Setup starts off.
Farhelm keeps your previous Grok setting and whether you dismissed the offer and hint.

When setup is on, Farhelm installs or updates `~/.grok/hooks/farhelm.json` each time it starts Grok, including in a
container or sandbox. Farhelm can replace the whole file. Keep your own hooks elsewhere. Grok still starts if setup
fails. If you leave setup off, hooks you installed yourself or Farhelm installed earlier can still report the
conversation and enable **Restart**. Outside Farhelm the hooks exit quietly.

If the [supervisor](/docs/how-it-works/the-pieces/), the program that runs sessions on the host, has `GROK_HOME` set,
Farhelm uses `$GROK_HOME/hooks/farhelm.json` instead. Setting `GROK_HOME` only in a shell startup file does not reach
the supervisor. To remove the hooks, turn the setting off, delete the file on each host and start a new Grok process.

## Launching

Farhelm runs `grok --no-leader` so each session has its own Grok backend. That costs some memory. Native subagents still
work. If you use a [wrapper prefix](/docs/agents/agent-wrappers/) or [custom command](/docs/agents/custom-commands/),
you're responsible for running 2.x with that flag on both start and resume. Farhelm doesn't run your command to check
the version.

**Guarded**, the default, passes `--permission-mode auto` for auto-review even if Grok's default is always-approve. Grok
can allow an action, refuse it or ask you. **YOLO** passes `--always-approve`. **Custom** passes your own permission
flags and counts as YOLO. Leave `--leader` and `--no-leader` out of **Custom**. Farhelm already passes `--no-leader` to
keep the backend private to the session.

Your allow rules and later mode switches can change what Grok does. Check the mode in the terminal. Farhelm tries to
notice **always-approve** on Grok's status line and show a YOLO shield, but can miss it. See
[Permission modes](/docs/agents/#permission-modes).

You can [supply a first message](/docs/using/start-a-session/#supply-the-first-message) and
[open a conversation by ID](/docs/using/start-a-session/#continue-a-conversation-you-know). Farhelm offers no model or
effort choice for Grok. Grok's hooks don't introduce `$farhelm` requests.

## Restarting a conversation

Grok normally reports the conversation ID at startup. **Restart** also needs Grok's saved files, normally available
after the first reply in a new conversation or as soon as Grok loads a saved one. Typing an ID in the launcher doesn't
by itself enable **Restart**.

Farhelm checks the reported transcript and Grok's saved session metadata and database before offering **Restart** and
again before stopping the agent. If the checks fail, Farhelm refuses that restart. A change to how Grok stores
conversations or runs its backend can leave **Restart** unavailable until Farhelm catches up. If the button stays greyed
out, check for a directory-trust question, then
[check the hooks and log](/docs/how-it-works/agent-hook-injection/#when-something-goes-wrong).

Even with working hooks, Farhelm can't verify a conversation if its database and write-ahead log together exceed 256
MiB. The first line of the transcript, the metadata file (`meta.json`) and the session manifest in the database must
each fit in 64 KiB. If you hit a limit, try reopening the conversation in Grok itself.

:::caution[Check the terminal after a restart]

Even after those checks pass, Grok can show a lookup error and open a new conversation itself, for example if you
changed `GROK_HOME`. Farhelm asks for the exact ID once. It never retries with a fresh start or a different ID. As soon
as Farhelm accepts the new conversation ID, **Restart** becomes unavailable until it can verify the new conversation. If
you keep working there, **Restart** follows that conversation. You can reopen the original in Grok itself using the
original data directory.

:::

## Gotchas and quirks

- Farhelm follows one conversation per session. After `/new`, wait for the first reply before restarting. If Grok exits
  before reporting the change, **Restart** can bring back the previous conversation. Use separate sessions for
  conversations you want to keep, including forks.
- If you start another Grok inside the session and it reports first, **Restart** can briefly offer its conversation.
  Farhelm switches back when the original Grok next reports starting or loading a conversation and posts a notification.

On Linux, Grok Build 2.0.15 asked for directory trust on a Guarded launch in a fresh project with a start hook. In a
fresh directory without hooks it went straight to the prompt. On that version, reopening a conversation by ID with
auto-review still prompted for an edit covered by an ask rule, even though the conversation started in always-approve
mode. These CLI checks haven't been run on a Mac.

## Existing Grok sessions

You can keep working in a running **Grok (old)** session. Farhelm keeps the saved command, permissions and conversation
ID, including for stopped and interrupted sessions. It doesn't convert them to 2.x. **Restart** is unavailable because
Farhelm can't verify that 2.x can reopen the conversation with the saved command and permissions, even if the hooks
still report. Save what you'll need before stopping. **Restart with…** and plain **Replace** are unavailable too.

Choose [**Clone**](/docs/using/stop-restart-resume/#the-headers-actions) to keep the original session, or **Replace
with…** to start over in the same directory and delete the original session, including its tabs and terminal history. If
the terminal is gone, the card in its place offers **Replace with…**.
[Earlier experimental containerized sessions](/docs/agents/containerized-sessions/#earlier-containerized-sessions) still
offer only **Delete**.

- On the **Agent** tab, choose **Grok Build 2.x** or another agent. Check the permissions and wrapper before launching.
- On the **Command** tab, Farhelm keeps your text. Change the declaration and check both commands. To drop the
  declaration, turn off **Resume** if set, choose **None** for **Agent type** and remove `{farhelm_args}`. Check
  [**Runs in YOLO mode**](/docs/agents/custom-commands/#the-fields) against the command you'll run.

[Edit templates that selected or declared old Grok](/docs/using/launch-templates/#edit-a-template) before using them. In
scripts use `--agent grok-build`. Farhelm refuses `--agent grok`. If you already had a
[custom agent with the ID `grok-build`](/docs/agents/custom-agents/#using-a-custom-agent), check your scripts before
running them again. That flag now selects the built-in agent.
