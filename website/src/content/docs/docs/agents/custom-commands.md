---
title: Custom commands
description: Run an arbitrary command line from the session launcher, with optional agent tracking and resume support.
sidebar:
  order: 50
---

The **Command** tab in the [session launcher](/docs/using/start-a-session/) lets you run any command line you want
inside a Farhelm session, in whichever folder and host you pick.

Use it when you want full control over an agent's flags, want to write your own resume command, need `{cwd}` in the
command line, or want to run a tool Farhelm has no built-in support for. If you only need to put a prefix like `nice` or
`direnv exec .` in front of a built-in agent, use an [agent wrapper](/docs/agents/agent-wrappers/) on the **Agent** tab
instead so you keep Farhelm's model, effort, and permission controls. If you want a reusable entry for another agent CLI
on the **Agent** tab, see [Custom agents](/docs/agents/custom-agents/).

## The fields

The **Command** tab has four controls:

- **Agent command** — the command line Farhelm runs through non-login, non-interactive `bash -c` inside the session's
  working folder. Your login shell's environment and `PATH` are loaded first, so bare programs on `PATH` like `claude`
  or `codex` work the same way they do in a terminal — however, login-shell aliases and unexported shell functions are
  not available (put programs on `PATH` or load functions inside the command itself). Bash features — `~`, environment
  variables, globs, pipes, redirections, compound commands — keep their normal Bash meaning. If you need the session's
  working folder as an argument, write `{cwd}` as its own unquoted word; Farhelm substitutes the folder path
  single-quoted.
- **Runs in YOLO mode** (**Yes (YOLO)** or **No**) — Farhelm never parses your command line to guess what permissions it
  grants. You tell Farhelm whether the command bypasses safety checks (human approval, classifier or AI review, or
  sandboxing). Choosing **Yes (YOLO)** marks the session YOLO and triggers the host's
  [YOLO confirmation](/docs/using/start-a-session/#confirm-a-yolo-launch) when that host asks before YOLO launches. Your
  answer applies to the resume command too.
- **Agent type** — leave this on **None** to run a plain command with generic running/idle status and no **Restart**, or
  select the agent your command runs to enable status detection, conversation tracking, and optional **Restart**.
- **Resume** and **Resume command** — shown once you select an **Agent type**. Check **Resume** and provide the command
  Farhelm should run when you click **Restart**. Farhelm never derives a resume command from your start command; you
  write it yourself, with both `{conversation}` and `{farhelm_args}` as unquoted standalone words.

Every placeholder (`{cwd}`, `{farhelm_args}`, `{conversation}`) must appear as its own unquoted word — never inside
quotes and never glued to another flag (write `--resume {conversation}`, not `--resume={conversation}` or `"{cwd}"`).
Farhelm single-quotes every substituted value for you and refuses misplaced placeholders before launching or saving a
template.

## Declaring the agent

Picking an **Agent type** tells Farhelm which agent your command launches. You can declare any built-in terminal agent
([Claude Code](/docs/agents/claude/), [Codex](/docs/agents/codex/), [Muse](/docs/agents/muse/),
[Goose](/docs/agents/goose/), [Pi](/docs/agents/pi/), [OMP](/docs/agents/omp/), [Grok Build 2.x](/docs/agents/grok/),
[Antigravity](/docs/agents/antigravity/), or [OpenCode](/docs/agents/opencode/)) or a
[custom agent](/docs/agents/custom-agents/). Bash, Zsh,
[Antigravity (Farhelm)](/docs/agents/antigravity/#antigravity-farhelm), **Claude (Farhelm)**, and **Codex (Farhelm)**
cannot be declared on the **Command** tab.

When you declare an **Agent type**:

- **Include `{farhelm_args}` once in your Agent command** (and once in your **Resume command** if you enable
  **Resume**), in the position where the agent accepts Farhelm's launch arguments — conversation hooks, Codex's
  `--no-daemon`, OpenCode's `--standalone`, and similar integration flags. For an agent that needs no launch flags,
  Farhelm expands `{farhelm_args}` to nothing, so the rule works the same way across every agent.
- **You get that agent's status reading** (such as waiting-for-approval detection on Claude Code and Codex) instead of
  generic running/idle activity.
- **You get conversation tracking** through [agent hook injection](/docs/how-it-works/agent-hook-injection/) where the
  agent supports it (unless a Claude command passes its own `--settings` flag — see below). For
  [Grok](/docs/agents/grok/#setup) and [Antigravity](/docs/agents/antigravity/#set-up-restart), capture needs a
  reporting hook installed on the host: enabling opt-in setup in **Settings → Agents** installs and updates it, while a
  hook already on disk can still report conversations even with setup turned off.
- **You can opt into Restart** by checking **Resume** and writing a **Resume command** that uses `{conversation}` for
  the captured conversation ID (or verified session file path for [Pi](/docs/agents/pi/) and [OMP](/docs/agents/omp/)).

A couple of typical examples:

```bash
# Claude Code — Agent command
claude {farhelm_args} --permission-mode auto --model opus

# Claude Code — Resume command
claude {farhelm_args} --permission-mode auto --resume {conversation}
```

```bash
# Codex — Agent command
codex {farhelm_args} --approve-for-me

# Codex — Resume command
codex {farhelm_args} --approve-for-me resume {conversation}
```

A few details to watch out for when declaring an agent:

- For **Claude Code**, a custom command can pass `--settings` (unlike **Custom** permission flags on the **Agent** tab,
  which refuse it). If your start or resume command contains `--settings` before any bare `--`, Farhelm keeps your flag
  and leaves out its tracking hooks so it does not override your settings, and **Restart** may be unavailable
  (**Restart** and **Restart with…** explain when tracking was skipped for `--settings`, host policy, or an unavailable
  Pi or OMP extension). Passing `--settings` indirectly (through a wrapper script, variable, or after `--`) can instead
  let Farhelm's `--settings` override yours, since Claude Code honors only the last one.
- For **Codex**, put `{farhelm_args}` where Codex accepts `--no-daemon` (before subcommands like `resume`, not after
  `exec`). Codex commands can also use `{codex:trusted-cwd}` or `{codex:untrusted-cwd}` as standalone words if you want
  Farhelm to substitute its trust markers.
- When you declare a **custom agent**, **Runs in YOLO mode** is fixed to **Yes (YOLO)**.

## Stop, Restart, Replace, and Clone

- **Stop** ends your command and its process tree and closes the session's terminal tabs, the same as for any other
  session.
- **Restart** and **Restart with** are available only when you declared an **Agent type**, enabled **Resume** with a
  **Resume command**, and Farhelm has captured a conversation from the running agent. Without all three, **Restart**
  stays unavailable rather than running a fresh start — use **Replace** when you want to start over. **Restart with**
  lets you edit the commands and YOLO setting while keeping the agent type, host, and folder fixed; because it runs the
  resume command immediately, any edit to the start command takes effect on a later **Clone** or **Replace**.
- **Replace** creates a new session in the same folder using your saved start command and deletes the old one. **Replace
  with** opens the launcher pre-filled so you can edit the command or switch to the **Agent** tab before replacing.
- **Clone** opens a fresh launcher pre-filled with your command fields and leaves the original session untouched.

On hosts that ask before YOLO launches, an agent using `farhelm agent` cannot start custom commands (see
[Approve agent requests](/docs/using/approve-agent-requests/)).

## Next

- [Agent wrappers](/docs/agents/agent-wrappers/) — wrap a built-in agent without giving up Farhelm's launch controls.
- [Agent hook injection](/docs/how-it-works/agent-hook-injection/) — how `{farhelm_args}` tracks conversations for
  **Restart**.
- [Stop, restart, and resume](/docs/using/stop-restart-resume/) — how **Stop**, **Restart**, **Replace**, and **Clone**
  work across sessions.
