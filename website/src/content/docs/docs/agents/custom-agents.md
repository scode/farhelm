---
title: Custom agents
description: Register your own CLI coding agent in Farhelm, launch it from the session launcher, and wire up session restart.
sidebar:
  order: 45
---

If you run a CLI coding agent that Farhelm does not ship built-in support for — an internal tool, a new open-source
agent, or a script that adapts another program — you can register it as a custom agent. Once registered, it shows up in
the [session launcher](/docs/using/start-a-session/) across every host,
[Tensorlake sandbox](/docs/using/tensorlake-sandboxes/), and [container session](/docs/agents/containerized-sessions/)
connected to your [helm](/docs/how-it-works/the-pieces/).

If you only want to run an ad-hoc shell command without registering a harness, use
[Custom commands](/docs/agents/custom-commands/). If you want to run a built-in agent behind a wrapper script or prefix,
use [Agent wrappers](/docs/agents/agent-wrappers/).

## Registering a custom agent

Open **Settings → Custom agents** (from the gear icon in the navigation rail; see [Settings](/docs/using/settings/)) and
choose **+ Add custom agent**. Registrations belong to your helm and are available on every host, sandbox, and container
it manages.

Each registration has five fields:

- **Display name:** the label shown in the session launcher and session list. You can rename it later without breaking
  existing sessions or templates.
- **ID:** a stable identifier made of lowercase letters, digits, and internal hyphens (up to 32 characters, and not
  matching a built-in agent name). Farhelm suggests an ID from your display name while you create the entry; once saved,
  the ID stays fixed because launch templates and CLI flags refer to it.
- **Command:** the executable to run — a program name on `PATH` (such as `my-agent`), an absolute path
  (`/opt/bin/my-agent`), or a path under `~/` (`~/bin/my-agent`). Enter only the executable, with no arguments or
  placeholders; Farhelm invokes the same command on every host.
- **Supports session resumption:** off by default; enable this if your agent accepts `--resume <id>` to reopen a
  previous conversation on **Agent**-tab launches (**Command**-tab launches use their own resume command regardless of
  this switch). Farhelm passes `--resume <id>` when you launch with a conversation ID and when you use **Restart**.
- **Supports session reporting:** enable this if your agent (or a wrapper around it) reports its conversation ID to
  Farhelm using `farhelm custom-agent report-conversation --id <id>`.

As you fill out the form, Settings previews the exact start (and, when enabled, resume) command lines Farhelm will
build:

```text
<command> [--model <model>] [--effort <effort>]
<command> [--model <model>] [--effort <effort>] --resume <id>
```

Editing a registration does not alter sessions that are already running — they keep the commands and capabilities they
started with, while **Restart with** picks up the updated registration. If you delete a registration, existing sessions
keep their saved resume command and fall back to showing the agent's ID in the session list. When **Restart with…** is
blocked because **Supports session resumption** is off or the registration was deleted, Farhelm offers an **Open
Settings → Custom agents** button that opens that agent's switch directly (or opens **Add custom agent** with its ID
pre-filled if deleted).

## Using a custom agent

Registered agents appear in the **Custom** group of the [session launcher](/docs/using/start-a-session/), where you can
search for them by either display name or ID.

- **Models, effort, wrappers, and templates:** you can pass literal model and effort values (lowercase letters, digits,
  underscores, and hyphens) when launching or saving a template, and Farhelm forwards them with `--model` and
  `--effort`. Custom agents work with [agent wrappers](/docs/agents/agent-wrappers/) and launch templates just like
  built-in agents.
- **Status and initial prompts:** Farhelm tracks a custom agent's **running** and **idle** status from terminal screen
  activity rather than agent-specific integration, and custom agents do not take an initial prompt from the launcher.
- **Declaring a custom agent on the Command tab:** when you launch a [custom command](/docs/agents/custom-commands/),
  you can declare either a registered custom agent or generic **Custom** so Farhelm knows what the command runs and
  handles its restart and permission rules accordingly.

## YOLO permissions

Because Farhelm cannot know whether a custom agent asks before editing files or running shell commands, every custom
agent launch always counts as YOLO. On hosts configured to confirm before YOLO launches, Farhelm asks before starting
the session (see [Confirm a YOLO launch](/docs/using/start-a-session/#confirm-a-yolo-launch)).

The same rule applies when you declare a registered custom agent or generic **Custom** on the **Command** tab or in a
launch template: it counts as YOLO, and a template declared as **Custom** cannot save an explicit "no" for YOLO.

## Restart and conversation reporting

Plain **Restart** reopens a custom agent's conversation when both capabilities are wired up:

1. **Supports session resumption** is turned on so Farhelm saves a `--resume <id>` command for the session.
2. **Supports session reporting** is turned on and your agent (or wrapper) calls
   `farhelm custom-agent report-conversation --id <id>` once it knows its conversation ID.

The reporting command is safe to call unconditionally from an agent or wrapper script: it stays silent and exits with
status 0 even when it cannot record a report (such as outside a Farhelm session), and valid reports still succeed if the
[supervisor](/docs/how-it-works/the-pieces/) is temporarily restarting. If your agent spawns nested child agents,
Farhelm checks process ancestry so a nested process cannot overwrite the parent session's conversation.

## The custom-agent contract

The exact flag conventions, environment details, and reporting rules live in the
[Custom agent contract](/docs/agents/custom-agents/contract/). You can also print the same contract offline from any
machine where `farhelm` is installed:

```sh
farhelm custom-agent spec
```

The custom-agent contract is minimal and does not carry a stability guarantee yet. Check its changelog on the contract
page (or in `farhelm custom-agent spec`) when upgrading Farhelm.

## Next steps

- Read the full [Custom agent contract](/docs/agents/custom-agents/contract/) before writing a wrapper or integration.
- See [Agents](/docs/agents/) for built-in agents, [Agent wrappers](/docs/agents/agent-wrappers/) for wrapping commands,
  and [Custom commands](/docs/agents/custom-commands/) for one-off commands.
