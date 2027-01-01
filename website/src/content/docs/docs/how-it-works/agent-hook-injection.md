---
title: Agent hook injection
description: How Farhelm tracks which conversation an agent is running so Restart resumes the right one, what you may notice, and how to turn it off.
sidebar:
  order: 4
---

:::caution[Subject to change]

How Farhelm hooks into each agent depends on that agent's CLI flags and hook interfaces, which change frequently. Expect
these details to shift between releases.

:::

When you click **Restart** — or pick up an interrupted session after a reboot (see
[Close Farhelm and come back](/docs/get-started/first-session/#close-farhelm-and-come-back)) — Farhelm needs to resume
the exact conversation that session was running. Guessing from the newest file on disk breaks as soon as two sessions
share a folder, or when you run `/clear` or `/new` inside an agent.

Instead of guessing, Farhelm hooks into the agent so the agent reports its own conversation back to the supervisor
whenever it starts or switches conversations. On supported agents, the start hook also gives the agent a one-line
pointer saying that `$farhelm <request>` means to use the `farhelm agent` CLI (plus the blocked-agent instruction if you
turned on **Ask agents to notify when blocked** in Settings, which yields if you ask the agent in conversation not to
notify you). Full CLI instructions are only printed when an agent actually runs `farhelm agent instructions`.

## How each agent is wired up

Agents fall into three groups depending on what their CLI supports:

- **Automatic per-launch hooks:** [Claude Code](/docs/agents/claude/) (terminal mode), [Codex](/docs/agents/codex/)
  (terminal mode), [Muse](/docs/agents/muse/), [Goose](/docs/agents/goose/), [Pi](/docs/agents/pi/), and
  [OMP](/docs/agents/omp/) receive Farhelm's hook or tracking extension through launch arguments for that run only.
  Nothing is written into your own agent config files. (Terminal Codex is the one small exception: Farhelm writes a
  temporary Farhelm-named per-session profile file in Codex's config folder without touching your `config.toml`, and
  removes it on **Restart** or **Delete** — see
  [The profile Farhelm writes](/docs/agents/codex/#the-profile-farhelm-writes).)
- **Opt-in hook files on disk:** [Grok](/docs/agents/grok/#setup) and
  [Antigravity](/docs/agents/antigravity/#set-up-restart) (terminal mode) load hooks from their own config folders
  rather than from launch flags. This setup is off by default; Farhelm asks before installing its hook file
  (`~/.grok/hooks/farhelm.json` for Grok, or Farhelm's plugin folder for Antigravity) and lets you toggle it in
  **Settings → Agents**. Because the files live in the agent's config folder, they stay on disk if you later turn the
  setting off or uninstall Farhelm (both Settings and uninstall name the path to delete) and only answer the agent
  quietly when you run Grok or Antigravity outside Farhelm or after uninstalling. These persistent hooks do not carry
  the `farhelm agent` instructions pointer.
- <span id="antigravity-farhelm-needs-no-hooks"></span>**Protocol-native (no hooks needed):**
  [Antigravity (Farhelm)](/docs/agents/antigravity/#antigravity-farhelm),
  [Claude (Farhelm)](/docs/agents/claude/#claude-farhelm), and [Codex (Farhelm)](/docs/agents/codex/#codex-farhelm)
  report their conversations directly over the agent protocol and receive Farhelm's instructions over the protocol (in
  the system prompt for Antigravity (Farhelm), appended to Claude Code's system prompt preset on start and resume and
  kept across `/clear` for Claude (Farhelm), or appended to developer instructions when readable cleanly for Codex
  (Farhelm)). They need no hooks and have no hook setup switch.

OpenCode has no conversation hooks in Farhelm, so **Restart** is not offered for OpenCode sessions.

[Custom commands](/docs/agents/custom-commands/#declaring-the-agent) get the same per-launch hooks whenever you declare
an **Agent type** and put `{farhelm_args}` in your command — with one exception: if a custom command declared as Claude
Code passes `--settings` before a bare `--`, Farhelm leaves out its tracking hooks so it does not override your
settings, and **Restart** may be unavailable.

## What you will see

By design, Farhelm's hooks stay silent inside your session whether they work or fail: no terminal output, no non-zero
exits, and no error messages injected into the conversation. If a hook cannot reach the supervisor — for example, while
the supervisor is restarting — it queues the report on the host or gives up within a short timeout so it never stalls
the agent.

There are a few visible traces you may still notice because of how individual agents behave:

- **Codex's hook-trust line:** on hooked launches, Codex prints a hook-trust warning above its prompt because Farhelm
  passes Codex's per-launch hook-trust bypass flag. While that flag is active, any untrusted hooks already sitting in
  that Codex config folder (or in a trusted project's `.codex/` folder) also run on that launch.
- **Agent hook inspectors:** running an agent's own hook viewer (such as `/hooks` in Claude Code) shows Farhelm's entry
  for the current session.
- **When Restart becomes available:** Terminal Claude Code reports its conversation at startup, whereas **Claude
  (Farhelm)**, Codex, **Codex (Farhelm)**, Muse, and Antigravity report only after you send your first prompt. Until
  that first report arrives, **Restart** stays unavailable.

## Turning it off

Two environment variables on the supervisor control hook behavior on a host. Both are read once when the supervisor
starts, so restart the supervisor on that host after changing them:

- **`FARHELM_AGENT_HOOKS`** controls conversation hooks:
  - Unset, empty, or `all` — allow hook setup for every supported agent (the default).
  - `none` — skip hook setup for all agents.
  - A comma-separated list of agent names (`claude`, `codex`, `goose`, `pi`, `omp`, `muse`, `grok`, `antigravity`) —
    allow hook setup _only_ for the listed agents, for example `FARHELM_AGENT_HOOKS=claude,codex`. An unrecognized value
    logs a warning and falls back to `all`.

  For agents with per-launch hooks, skipping setup leaves out the hook flags and the `farhelm agent` instructions
  pointer. Sessions still launch, but Farhelm can't track new conversations for **Restart**. Codex still receives
  `--no-daemon` and OpenCode still receives `--standalone` so their child processes stay with the session.

  For Grok and terminal Antigravity, excluding the agent stops installation and updates on this host. Hooks already on
  disk can still report conversation IDs inside Farhelm.

- **`FARHELM_AGENT_INSTRUCTIONS=off`** removes the one-line `farhelm agent` pointer and the blocked-agent instruction
  from every agent — including [Antigravity (Farhelm)](/docs/agents/antigravity/#antigravity-farhelm), **Claude
  (Farhelm)** (taking effect on the next start or **Restart**), and **Codex (Farhelm)** (for Codex (Farhelm), this
  applies to new conversations and future compactions rather than erasing earlier thread history) — while keeping
  conversation tracking and **Restart** enabled.

For Grok and terminal Antigravity, you can turn off setup across all hosts in **Settings → Agents**. As with
`FARHELM_AGENT_HOOKS`, installed hooks can still report conversation IDs and **Restart** can become available once
Farhelm has checked the saved conversation. Removing the [Grok hook file](/docs/agents/grok/#setup) or the entire
[Antigravity plugin folder](/docs/agents/antigravity/#set-up-restart) on each affected host prevents future launches
from loading it; an already-running session may keep reporting conversation IDs until it exits. Leave any hooks you
installed elsewhere alone.

## When something goes wrong

When Farhelm skipped conversation tracking at launch for a known reason — host policy (`FARHELM_AGENT_HOOKS`), a Claude
Code custom command passing `--settings` before `--`, or an unavailable Pi or OMP tracking extension — **Restart** and
**Restart with…** name that cause directly and remember it even after you reopen the session (and whenever **Restart
with…** is available for a session without a captured conversation, **Restart**'s hover help points straight to it in
the **Restart** menu).

For other cases, because hooks stay quiet in your terminal, diagnostics are written to the host's Farhelm state folder:

```text
~/.local/state/farhelm/hook-log/<session-id>.log
```

If `XDG_STATE_HOME` is set on the host, the folder is `$XDG_STATE_HOME/farhelm/hook-log/` instead. Each session has its
own log file showing whether hooks were added, skipped, or failed to report, and why. Check that log first if
**Restart** stays unavailable after you have sent a prompt, or if **Restart** does not follow a `/clear` or `/new`.

A few common reasons **Restart** is unavailable:

- You have not sent a first prompt yet in **Claude (Farhelm)** (including after `/clear`), Codex, **Codex (Farhelm)**,
  Muse, or Antigravity.
- The [Grok hook file](/docs/agents/grok/#setup) or
  [terminal Antigravity plugin](/docs/agents/antigravity/#set-up-restart) is missing on this host. If the host allows
  it, turn on setup and start the agent again.
- A custom command declared as Claude Code passed its own `--settings` flag before `--`, causing Farhelm to skip its
  tracking hooks.
- The conversation file on disk was removed, moved, or compressed after the hook reported it — Farhelm refuses to guess
  another conversation. (For terminal Claude Code, once a turn has finished, **Restart** resumes by ID without checking
  for the file on disk; before a finished turn, a missing file starts fresh and notifies the session bell.)
- Nested wrapper scripts around [OMP](/docs/agents/omp/) prevented Farhelm from verifying the foreground process.

If Farhelm did not capture a conversation — or if you turned hooks off — you can still resume manually. Grab the
conversation ID (or session file path for Pi and OMP) from the agent's own history (see
[Find a conversation ID](/docs/agents/antigravity/#find-a-conversation-id) for Antigravity) and enter it under **More
options** in the session launcher
([Continue a conversation you know](/docs/using/start-a-session/#continue-a-conversation-you-know)), or use **Restart
with…** where supported.

## Next

- [Stop, restart, and resume](/docs/using/stop-restart-resume/) — what **Restart** promises and when to use **Replace**
  instead.
- [Agents](/docs/agents/) — per-agent capabilities and permission modes.
- [Custom commands](/docs/agents/custom-commands/) — how `{farhelm_args}` opts a custom command into hooks.
