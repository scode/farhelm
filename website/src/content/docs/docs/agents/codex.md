---
title: Codex
description: Running Codex in Farhelm — sign-in, models, permissions, per-session profiles, Restart, and quirks.
sidebar:
  order: 10
---

Codex is one of Farhelm's first-class agents. Farhelm tracks whether it is running, waiting on you, or idle, captures
its conversation for **Restart**, and tells it how to use `farhelm agent` automatically.

## Installing and signing in

Install Codex (`codex`) on each host where you want to run it and sign in there as usual. Farhelm does not modify or
intermediate a subscription login.

Keep Codex up to date: Farhelm passes `--no-daemon` (introduced in Codex 0.156.0) and uses Codex's per-session
`--profile`, `--enable`, and `--approve-for-me` flags (verified from Codex 0.172.0 onward). Farhelm does not probe
Codex's version or fall back to older flags, so an outdated `codex` fails to start visibly.

If you configure a Codex API endpoint in Farhelm for a remote host or sandbox, Farhelm supplies that provider through
the session's temporary profile rather than editing your `config.toml`. Any bearer token travels in the session's
environment and is never written to the profile file. Running `codex` by hand in an ordinary terminal tab continues to
use your normal Codex configuration.

## Models, effort, and permissions

In the [session launcher](/docs/using/start-a-session/), pick **Codex** (or type a Codex model or family name such as
`luna`, `sol`, or `astra`). **Model** and **Effort** (`low`, `medium`, `high`) are optional — leave them blank to use
Codex's own defaults, or type a custom model ID if a newer model is not listed yet.

Codex offers three [permission modes](/docs/agents/#permission-modes):

- **Guarded** (default): passes `--approve-for-me` and writes Guarded's approval, workspace-write sandbox, and automatic
  reviewer settings into the session's temporary profile. Because `--approve-for-me` only covers the first conversation
  the process opens, putting those settings in the profile keeps later conversations in the same session (after `/new`
  or `/clear`) Guarded as well.
- **YOLO**: passes `--yolo`. Hosts set to confirm YOLO launches ask you to
  [confirm before starting](/docs/using/start-a-session/#confirm-a-yolo-launch).
- **Custom**: passes your own permission flags instead of Farhelm's, and counts as YOLO for host confirmations. Do not
  include `-p` or `--profile` in Custom flags — Farhelm uses `--profile` for its own per-session profile and refuses
  duplicates.

You can [supply the first message](/docs/using/start-a-session/#supply-the-first-message) from the launcher, or enter a
conversation ID to [continue a conversation you know](/docs/using/start-a-session/#continue-a-conversation-you-know).

## Folder trust

On your Mac, remote SSH hosts, and standalone Tensorlake sandboxes added with **Add host**, **Settings** → **Agents** →
**Codex** → **Answer Codex's folder-trust question** is off by default. While Codex's folder-trust prompt is on screen
and that switch is off, Farhelm shows a hint above the terminal.

Turning the switch on sends folder trust through Farhelm's temporary per-session profile rather than editing your
`config.toml`. As when you approve it yourself, trusting a folder lets the repository's hooks, settings, and commands
run. In a sandbox session or container session, folder trust is granted automatically. See
[Folder trust](/docs/using/start-a-session/#folder-trust) for details.

## The profile Farhelm writes

Some launch choices — conversation hooks, reasoning effort, folder trust, Guarded settings for later conversations, and
a Farhelm-configured API endpoint — travel to Codex in a temporary per-session profile file (`--profile`) inside Codex's
configuration folder. Your own `config.toml` is never edited, no API token is written to the file, and if a launch has
none of those settings to pass, no profile file is written at all.

Right before launching Codex from the **Agent** tab, Farhelm briefly asks Codex for its configuration folder so the
profile lands in the right place even if `CODEX_HOME` is customized or set by an
[agent wrapper](/docs/agents/agent-wrappers/). That check adds about a second to startup and runs any wrapper prefix
twice (once for the check, once for the session). If Codex or your wrapper cannot answer, or the folder is not writable,
the launch fails with an error instead of starting silently without your settings. (Custom commands declaring Codex skip
this check and use the login shell's `CODEX_HOME` directly — see below.)

Farhelm deletes the temporary profile file when the session restarts, is deleted, or fails to start.

Two things to keep in mind about the profile:

- **Project config overrides:** A trusted project's own `.codex/config.toml` takes precedence over the temporary
  profile, including reasoning effort, hooks, a custom API endpoint, and (for conversations after the first) Guarded's
  settings.
- **Wrappers that isolate `.codex`:** If a wrapper runs Codex inside a container or sandbox with its own separate
  `.codex` folder that the host cannot write to, Codex will not see the host-written profile and will run without those
  profile settings (or fail to start if the host cannot write the reported path).

## Restart and conversations

Farhelm attaches conversation hooks through the per-session profile (see
[how agent hooks work](/docs/how-it-works/agent-hook-injection/)). Codex reports its conversation when you send your
**first prompt**, not when the process opens, so [Restart](/docs/using/stop-restart-resume/) becomes available after
your first prompt.

Once captured, **Restart** resumes that exact thread with `codex resume <id>`, even when multiple sessions share a
folder. Compaction keeps the same conversation. Running `/clear` switches Farhelm off the old conversation immediately;
**Restart** waits until the new conversation's transcript is saved before becoming available again.

Before resuming, Farhelm verifies that the recorded transcript still exists and matches. If it is missing or changed,
**Restart** refuses rather than starting fresh or guessing another conversation.

## Gotchas and quirks

- **No shared background server (`--no-daemon`):** Farhelm always launches Codex with `--no-daemon`, even when hooks are
  off, so commands Codex runs keep the session's environment and process ownership. In a
  [custom command](/docs/agents/custom-commands/) that declares Codex and includes `{farhelm_args}`, `--no-daemon` goes
  there too. Commands that put `{farhelm_args}` after `exec`, pass `--remote`, or run subcommands like `codex agents` or
  `codex queue` will fail because Codex rejects `--no-daemon` in those positions.
- **Hook-trust warning above the prompt box:** On launches with Farhelm's hooks attached, Codex prints a hook-trust
  warning line above its prompt box. Because Farhelm currently bypasses Codex's per-hook review for those launches, any
  other untrusted hooks in the same Codex configuration folder — and hooks in a trusted project's `.codex/` folder —
  also run without Codex's per-hook prompt.
- **Custom commands with `CODEX_HOME`:** For a [custom command](/docs/agents/custom-commands/) declaring Codex, Farhelm
  does not probe Codex for its configuration folder; it writes the per-session profile into the login shell's
  `CODEX_HOME` (or `~/.codex` when unset). If your custom command, a `codex` wrapper script on your `PATH`, or another
  runner points Codex at a different folder, the session runs silently without Farhelm's conversation hooks or custom
  API endpoint. Use an **Agent**-tab launch with an [agent wrapper](/docs/agents/agent-wrappers/) instead when you need
  Farhelm to follow a custom `CODEX_HOME`.
- **Conversations started via MCP or unknown sources:** Farhelm follows conversations started from Codex's terminal UI,
  `codex exec`, or an app server. A conversation started through an MCP tool or an unrecognized source is not adopted
  for **Restart**.
- **Status detection:** Codex has a dedicated screen reader in Farhelm, so busy indicators, the idle prompt, and
  approval prompts update the [session list](/docs/using/session-list/) directly; unrecognized screens fall back to
  output-change detection.

Next: see [Agents](/docs/agents/), [Start a session](/docs/using/start-a-session/),
[Stop, restart, and resume](/docs/using/stop-restart-resume/), or [Agent wrappers](/docs/agents/agent-wrappers/).
