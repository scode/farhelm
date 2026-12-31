---
title: Agent wrappers
description: Run a built-in agent or shell through a prefix command such as nice, direnv, or a custom environment script.
sidebar:
  order: 60
---

Sometimes you want Farhelm to handle a built-in agent's model, effort, permission mode, and **Restart** behavior, while
still running it through a prefix command on the host — `nice`, `direnv exec .`, `env`, or a small script that loads
credentials or a toolchain.

In the [session launcher](/docs/using/start-a-session/), open **More options** on the **Agent** tab and enter your
prefix in **Wrapper prefix**. A few typical examples:

- `direnv exec .` — load the folder's `.envrc` before starting the agent.
- `nice -n 10` — run the agent at lower scheduling priority.
- `env HTTP_PROXY=http://localhost:8080` — pass an extra environment variable to one session.
- `~/bin/with-project-env` — run a helper script of your own before executing the agent.

Farhelm puts your prefix in front of the command it builds for both the initial launch and **Restart**, then runs the
combined line through non-login, non-interactive `bash -c` with Farhelm's own arguments single-quoted after your prefix.
Quotes, variables, and Bash syntax in your prefix keep their usual shell meaning, though login-shell aliases and
unexported shell functions are not available — put programs on `PATH` or load functions inside the prefix. There are no
placeholders like `{cwd}` here — the session is already in its working folder when the prefix runs.

Wrapper prefixes work with built-in agents, Bash and Zsh shells, and [custom agents](/docs/agents/custom-agents/).
Farhelm remembers the last wrapper prefix you launched with for each agent (launching without one clears that agent's
remembered prefix), and launch templates can save a prefix as well.

## Wrapper prefix vs. custom command

Use **Wrapper prefix** when you want Farhelm to keep building and updating the agent's launch arguments — model, effort,
permission flags, hooks, and the resume command used by **Restart** — and you only need to wrap how that command is
invoked.

Switch to a [custom command](/docs/agents/custom-commands/) when you want to pass your own flags directly to the agent,
interpolate `{cwd}` into the command line, write your own resume command, or run a program that is not a built-in agent
or shell.

## What the wrapper must pass through

Farhelm does not inspect what your wrapper does; you are telling Farhelm that the prefix will run the chosen agent with
everything Farhelm appends after it. For a wrapped session to behave normally:

- **Forward every argument untouched.** In a shell script, end with `exec "$@"`. Farhelm appends the agent executable
  along with its model, effort, permission, hook, and resume arguments after your prefix.
- **Use `exec` when you can.** Replacing the wrapper shell with the agent process keeps the process tree shallow. Most
  built-in agents still track conversations through a resident wrapper script, though [OMP](/docs/agents/omp/) can lose
  conversation tracking under nested wrappers.
- **Keep the session environment intact.** Farhelm passes session markers and integration settings through the
  environment. Clearing the environment (for example with `env -i`) breaks
  [conversation tracking](/docs/how-it-works/agent-hook-injection/) and weakens process cleanup.
- **Keep standard output clean for [Antigravity (Farhelm)](/docs/agents/antigravity/#antigravity-farhelm), Claude
  (Farhelm), and Codex (Farhelm).** Farhelm speaks the agent protocol over the process's standard output, so anything
  your wrapper prints to stdout breaks startup. Write any wrapper diagnostics to stderr instead.

Three agent-specific details are worth knowing if you wrap [Codex](/docs/agents/codex/),
[Claude (Farhelm)](/docs/agents/claude/#claude-farhelm), or OpenCode:

- When a terminal Codex launch uses Farhelm's [per-session profile](/docs/agents/codex/#the-profile-farhelm-writes)
  (such as Guarded mode, effort, folder trust, or hooks), Farhelm runs your wrapper once before the session starts —
  without the session's terminal — to ask Codex where its config folder lives. Your wrapper therefore runs twice for
  that launch, must pass through Codex subcommands like `app-server` (not only interactive launches), and cannot ask for
  a password (such as `sudo`) or other interactive input during that check; use a
  [custom command](/docs/agents/custom-commands/) declaring Codex if your wrapper needs interactive input. (**Codex
  (Farhelm)** does not use a per-session profile or run that check.)
- Before creating or restarting a **Claude (Farhelm)** session, Farhelm runs your wrapper non-interactively to verify
  that `node` (20 or later), `npm`, `claude`, and the global `@anthropic-ai/claude-agent-sdk` package are available on
  the host. Your wrapper runs before launch as well as for the session, cannot ask for interactive input, and must
  expose `npm` and `claude` on absolute paths outside the project folder.
- When you pick an explicit OpenCode model in the launcher, Farhelm sets `OPENCODE_CONFIG_CONTENT` after your wrapper
  runs and refuses to start if your wrapper (or login shell) already set that variable. Leave **Model** blank if your
  wrapper sets `OPENCODE_CONFIG_CONTENT` itself.

## What happens on Stop

**Stop**, **Restart**, **Replace**, and **Delete** end the session's process tree — the wrapper, the agent, and ordinary
background processes the agent started (see [Stop, restart, and resume](/docs/using/stop-restart-resume/)).

On Linux hosts, Farhelm requires a working systemd user manager for every new session, Restart, and terminal tab,
running each session in a systemd scope and tearing down the whole scope (including stopping rootless Podman containers
started inside it). On macOS hosts, Farhelm relies on the terminal's process tree and a session environment marker to
find background descendants. That is another reason to keep the environment intact in a wrapper, and why detached
daemons that wipe their environment or containers started outside rootless Podman (such as Docker) can outlive **Stop**.

## Next

- [Custom commands](/docs/agents/custom-commands/) — write the full launch and resume commands yourself.
- [Start a session](/docs/using/start-a-session/) — all fields in the session launcher.
- [Stop, restart, and resume](/docs/using/stop-restart-resume/) — how session teardown and **Restart** behave.
