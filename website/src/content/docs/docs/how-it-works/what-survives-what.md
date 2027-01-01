---
title: What survives what
description: Which events a session, its terminal contents, and its conversation survive.
sidebar:
  order: 2
  badge:
    text: Stub
    variant: caution
---

:::note[Stub]

This page is planned but not written yet. The text below says what it will cover.

:::

The product's core promise as one table: across quitting Farhelm, restarting a host's supervisor, and rebooting a host,
what happens to the session, its terminal contents, and the agent's conversation (including the Linux exception where an
account without `systemd` lingering may end its sessions and containers when its last login ends, and Farhelm's own SSH
connection can be that login). This is the canonical statement of those guarantees; other pages link here rather than
restating them. Getting a stopped agent back is in [Stop, restart, and resume](/docs/using/stop-restart-resume/). It
will also cover [container session lifecycle](/docs/agents/containerized-sessions/#stopping-and-deleting). Suspend
preserves processes and memory, and Farhelm never auto-suspends idle containers. A host reboot stops the container and
keeps its files. Farhelm attempts to start it again once the container host's Podman answers (without waiting for
Farhelm's supervisor on that container host to reconnect). The interrupted agent waits for you to choose Restart. It
will also cover another Farhelm [taking over a host](/docs/using/manage-hosts/#take-over-a-host-from-another-farhelm):
its sessions keep running, and this Farhelm loses access to them until it takes the host back. And Tensorlake sandbox
idle suspension: while connected, Farhelm automatically suspends idle Tensorlake sandboxes after a configurable timeout
(default 30 minutes in **Settings → Hosts**; typing and open voice recordings reset or hold off the timer, while jobs in
extra shell tabs do not); once Farhelm's connection to a
[sandbox session](/docs/using/tensorlake-sandboxes/#give-each-session-its-own-sandbox) ends, Tensorlake's 30-minute idle
timeout freezes its processes until the sandbox is resumed; and on Tensorlake's Usage Credits plan, a
[sandbox host](/docs/using/tensorlake-sandboxes/#suspend-and-resume) suspends after 24 hours without a connection. It
will also cover [Antigravity (Farhelm)](/docs/agents/antigravity/#antigravity-farhelm),
[Claude (Farhelm)](/docs/agents/claude/#claude-farhelm), and [Codex (Farhelm)](/docs/agents/codex/#codex-farhelm)
sessions: the agent runs on its host in a small Farhelm process of its own, so a turn keeps going, and an approval
request or waiting question form keeps waiting, while the host's supervisor restarts or updates, while Farhelm is
closed, and, for a session on a remote host, while your Mac sleeps or loses its connection to that host (partial
question-form answers survive session switches while waiting; quitting, closing the main window, or restarting to update
warns before discarding visible unfinished input — nonblank drafts, active recovery notices, partial answers, draft
attachments, and an edited first message in the session launcher — while messages available only through `Up` prompt
history can be lost without a warning; in **Claude (Farhelm)** and **Codex (Farhelm)**, background subagents and
commands can also outlive a turn and keep running across `/clear`, and interrupting a **Claude (Farhelm)** turn may
leave running commands going until **Stop**). The prompts waiting in its
[queue](/docs/using/work-in-a-session/#send-prompts) are kept there too, so they survive switching sessions, closing or
updating Farhelm, a lost connection and a supervisor restart, and go out in order once the agent can take them (messages
typed while `/clear` is opening a new conversation are held in the desktop app instead, so closing the app loses them).
Queued prompts do not survive the agent's run: **Restart** starts with nothing queued and warns about messages the
earlier run did not receive (or may not have received), letting you recall them (along with their attachments) with `Up`
until a new conversation opens; an agent that ends or stops talking to Farhelm warns the same way. Whenever a host goes
offline, **Session unavailable** lets you view and copy drafts and unfinished messages still held on your Mac, showing
which may have reached the agent. That process keeps the transcript in memory, up to a limit: a gap notice marks output
it could not keep while nothing read it, an approval request lost in such a gap is withdrawn with a notice, and a host
reboot loses the transcript and queued prompts (while Farhelm stays open, the interrupted session keeps the last queue
the app saw for copying before you restart or replace; after a reboot, **Restart** in **Antigravity (Farhelm)** asks
Antigravity to replay earlier messages when available, falling back to resuming without history if loading fails or
hangs and you click **Restart** again), while **Restart** can still continue the conversation and keeps accepted
`/model` and `/effort` choices across `/clear` and plain **Restart** in **Antigravity (Farhelm)** and **Codex
(Farhelm)** (in **Codex (Farhelm)**, once a turn confirms them; **Restart with…** resets them on submit; **Claude
(Farhelm)** has no mid-session `/model`, `/effort`, or `/permission` switches, requires a confirmed prompt before
**Restart** and after `/clear`, and re-checks **Allow Claude (Farhelm)** and folder trust on **Restart**). Mid-session
`/permission` choices never alter launch settings: **Restart** and `/clear` return to launch permissions (and in
**Antigravity (Farhelm)**, switching modes never removes a YOLO launch bypass), while run-long permission warnings stay
latched across supervisor restarts and `/clear` until **Restart** or **Replace**. It will also cover interrupted
[voice recordings](/docs/using/work-in-a-session/#dictate-a-prompt), which are saved privately on your Mac and survive
session switches, quitting Farhelm, and crashes until delivered or discarded (if disk saving fails, the recording stays
in memory and quitting loses it, with a warning on the recording bar even when another recording in the same session is
the unsaved one).
