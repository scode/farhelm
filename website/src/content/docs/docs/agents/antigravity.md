---
title: Antigravity
description: Launch Antigravity CLI with Farhelm, set up Restart, and try the experimental Antigravity (ACP).
sidebar:
  order: 10
---

Choose **Antigravity** on the session launcher's **Agent** tab to start the Antigravity CLI (`agy`). Install it and sign
in on each [host](/docs/using/manage-hosts/) where you run it. Use the launcher to pick a Gemini model and effort, or
leave them to Antigravity's settings. **Guarded** requests auto mode. Antigravity uses its default mode if auto mode is
unavailable on your account or host. See the
[Antigravity CLI mode requirements](https://antigravity.google/docs/cli/modes#requirements-and-limitations) and
[supported agents and permission modes](/docs/agents/).

The launcher also offers **Antigravity (ACP)**, an experimental way to run the same CLI in a session that Farhelm draws
itself instead of showing Antigravity's terminal. [Antigravity (ACP)](#antigravity-acp) at the end of this page covers
it; everything before that is about **Antigravity**.

## Workspace trust

Antigravity asks whether to trust a directory it doesn't know. Farhelm shows the session as waiting while the question
is on screen. To skip the question on local hosts, SSH hosts and persistent hosts you create with **Add host**, turn on
**Skip Antigravity's workspace trust question** under **Settings → Agents → Antigravity**. It applies both to
directories you select and to managed checkouts. A session in its own sandbox or container trusts the workspace whatever
the switch says. The switch is off by default because trusting a directory lets its hooks, settings and commands run as
if you had approved them.

For that launch, the session's working directory replaces Antigravity's saved list of trusted directories. Farhelm
leaves your saved settings file alone. Farhelm makes a best-effort check for `--settings` in **Custom** permission flags
and skips its own trust option when it recognizes yours. See
[when Farhelm applies trust settings](/docs/using/start-a-session/#workspace-trust).

## Set up Restart

Turn on **Set up conversation hooks on all hosts** in **Settings → Agents → Antigravity**, or choose **Set up and
launch** when the session launcher offers it. The setting starts off. Once enabled, Farhelm installs or updates its
plugin at `~/.gemini/config/plugins/farhelm/` on each machine where it starts Antigravity, including inside a container
or sandbox. **Restart** becomes available after your first prompt, once Antigravity reports the conversation. Outside
Farhelm the hooks run and send Antigravity its expected empty reply.

A session started while the setting was off cannot be restarted, and a note above its terminal says so. Turn the setting
on and start a new session.

To remove the hooks, turn the setting off, delete that plugin directory from the machines where it was installed, and
start a new Antigravity process. If you previously set up hooks by hand, you can remove the old `farhelm` entry from
`~/.gemini/config/hooks.json` separately. You can open a conversation by ID with the setting off.

## Find a conversation ID

In the main Antigravity conversation, run `/help` and look for **Conversation** on the **General** tab. Enter that ID in
**Conversation ID**, under **More options** in the session launcher, when you want to open that conversation directly.
See [Stop, restart, and resume](/docs/using/stop-restart-resume/).

## Gotchas and quirks

- If **Restart** stays unavailable after your first prompt or opens the previous conversation, check `/hooks` in
  Antigravity. Then check the session's log at `<state dir>/hook-log/<session id>.log` (the state directory is usually
  `~/.local/state/farhelm`). [Agent hook injection](/docs/how-it-works/agent-hook-injection/#when-something-goes-wrong)
  explains its lines. You can also [find the conversation ID](/docs/agents/antigravity/#find-a-conversation-id) and open
  it directly.
- When Antigravity reports a conversation, Farhelm checks that the first line of its log records user input. This keeps
  subagent reports from changing **Restart**. The check was verified with Antigravity CLI 1.5.13. A missing or
  unreadable log or a first line over 64 KiB can leave **Restart** on the previous conversation or unavailable. A later
  report can establish the main conversation once its log can be read. A CLI update that changes the format can make
  Farhelm ignore every new report without a notification.
- Farhelm shows basic running and idle status by watching whether the screen changes. The workspace trust question shows
  as waiting in the session list. For approvals during a conversation, read and answer them in the terminal.
- If you start `agy` through a script, see [Agent wrappers](/docs/agents/agent-wrappers/) for what the script must pass
  on.
- Antigravity's conversation hooks do not introduce `$farhelm` requests.
- If you pick an effort but leave **Model** on **Harness default**, Antigravity applies the effort to the model it has
  saved. It can print `Warning: --effort is not supported for the current model. Ignoring the flag.` as it starts, even
  when it then uses the effort, and it ignores the effort if the saved model is one of its Orchestrator models. Pick a
  model in the session launcher to avoid both.

## Antigravity (ACP)

:::caution[Experimental]

Antigravity (ACP) is experimental: how it works, and what it offers, may change from one release to the next.
**Antigravity** stays the ordinary way to run Antigravity in Farhelm, unchanged.

:::

Antigravity (ACP) runs the same Antigravity CLI, as `agy acp`, but Farhelm talks to it through the Agent Client Protocol
(ACP), a way for a program to drive a coding agent directly, instead of showing the agent's terminal interface. Farhelm
draws the session itself: the agent's transcript in the terminal's colors and font, with a prompt editor at the bottom
where you write to the agent. Scrolling, selecting, copying, folding and editing your prompt all happen in Farhelm's
window, so none of them waits on the host. Because the agent tells Farhelm what it is doing, the session list shows
exactly when it is working, idle or waiting for your approval.
[Work in a session](/docs/using/work-in-a-session/#antigravity-acp-sessions) covers the transcript, the prompt editor
and answering the agent's questions.

### Start an Antigravity (ACP) session

Choose **Antigravity (ACP)**, the chip with the amber **Experimental** badge, on the session launcher's **Agent** tab;
an amber warning right under the agent chips says what experimental means here. Install the Antigravity CLI and sign in
on the host, as for **Antigravity**. An agent can start one for you with `farhelm agent create --agent antigravity-acp`
([Approve what agents do](/docs/using/approve-agent-requests/)).

It offers Antigravity's Gemini models and efforts. Farhelm sets them through the protocol once the agent has started,
not as flags. When the agent does not offer the model or effort you chose, it keeps its own. Typing a Gemini model in
the launcher with no agent chosen still picks **Antigravity**, not Antigravity (ACP).

**Guarded** puts the agent in its auto mode through the protocol as it starts, or in its default mode where auto mode is
not offered, as for **Antigravity**. **YOLO** starts it with `--dangerously-skip-permissions`. There is no **Custom**
choice. If you choose Guarded and the agent is in neither mode and cannot be put in one, because it offers neither or
refuses the switch, Farhelm does not run it unguarded: the start fails, and a notice in the transcript names the mode
the agent runs in and says that a YOLO launch runs it in that mode. Your initial prompt is never sent. **Restart** fails
the same way; to run the agent in that mode, choose YOLO in **Restart with** or **Replace with**. If the agent switches
to a mode without checks later in the session, the shield turns YOLO for the rest of that run
([Permission modes](/docs/agents/#permission-modes)).

An **Initial prompt** is sent as your first message once the agent has its settings. A **Conversation ID** under **More
options** opens that conversation through the protocol rather than as an argument
([Continue a conversation you know](/docs/using/start-a-session/#continue-a-conversation-you-know)). When the agent
cannot continue it, the session does not start a new conversation in its place: it fails with an error naming the
conversation, as a Restart does, your initial prompt is not sent, and **Replace** starts it over
([Restart, `$farhelm` and settings](#restart-farhelm-and-settings)). A **Wrapper prefix** works too, with one extra
rule: the wrapper must not print anything to its standard output, which carries the agent's messages to Farhelm
([Agent wrappers](/docs/agents/agent-wrappers/)). The **Command** tab cannot declare Antigravity (ACP) as its agent;
start it from the **Agent** tab.

In a [managed checkout](/docs/using/start-a-session/#start-from-a-managed-checkout), the session has no terminal for Git
to talk to you in. The clone runs without one: its output appears as notices in the transcript while the agent starts,
and Git cannot ask you for a password, so a clone that needs one fails instead of waiting. The notices are hidden once
the agent is ready, and stay when the clone or the agent's start fails
([The transcript](/docs/using/work-in-a-session/#the-transcript)).

### Restart, `$farhelm` and settings

The agent tells Farhelm which conversation it is in as soon as it opens one, which it does as it starts, so **Restart**
becomes available a moment later, before your first prompt, with no hook setup. Restart starts the agent again and
continues that conversation through the protocol; it never starts a new one. When the agent cannot continue
conversations at all, **Restart** is not offered, and **Restart with** a launch whose agent can is the way back to the
conversation. [Stop, restart, and resume](/docs/using/stop-restart-resume/#restart-an-antigravity-acp-session) says what
happens to the transcript, and what happens when the conversation cannot be continued.

Farhelm adds the same line about the `farhelm agent` command to the agent's instructions that Claude and Codex get from
their hooks, so `$farhelm` requests work. When **Blocked agents** in Settings asks agents to tell you when they are
blocked, Antigravity (ACP) is asked too. `FARHELM_AGENT_INSTRUCTIONS=off` on the host leaves both out
([Agent hook injection](/docs/how-it-works/agent-hook-injection/#antigravity-acp-needs-no-hooks)).

Antigravity (ACP) needs no conversation hooks and no workspace-trust switch. Its page under **Settings → Agents** says
that it is experimental and has nothing to set up.

### Gotchas for Antigravity (ACP)

- While only a command the agent left running in the background (a dev server, a watcher) keeps its turn open, the
  session still shows the turn as working and its status as running. Send your next prompt anyway: a background command
  alone does not hold it up, so it goes at once, ends that turn, and the command keeps running. Cancelling the turn
  (Ctrl+C in an empty editor, or Escape there with nothing queued) stops those commands too
  ([Send prompts](/docs/using/work-in-a-session/#send-prompts)).
- The transcript is kept in memory on the host, up to a limit. A very long session loses its oldest part, and output
  that the host could not keep while nobody was reading it shows as a gap notice. A host reboot loses the transcript;
  **Restart** can still continue the conversation. See [What survives what](/docs/how-it-works/what-survives-what/).
- If output lost in a gap may have settled an approval request, Farhelm withdraws the request with a notice rather than
  letting you answer something that may already be settled.
- Unlike **Antigravity**, its approval requests count as waiting, so they play the waiting sound and can send
  [ntfy alerts](/docs/using/session-list/#ntfy-alerts).
- **Stop** and **Restart** can refuse and change nothing, for example while Farhelm is still connecting to the agent
  after the host's [supervisor](/docs/how-it-works/the-pieces/) restarted. The message says what helps;
  [Restart an Antigravity (ACP) session](/docs/using/stop-restart-resume/#restart-an-antigravity-acp-session) explains
  the cases.
