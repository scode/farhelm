---
title: Codex
description: Running Codex in Farhelm — sign-in, models, permissions, per-session profiles, Restart, and experimental Codex (Farhelm).
sidebar:
  order: 10
---

Farhelm runs Codex (`codex`) in two ways:

- **Codex**: runs `codex` inside a normal session terminal. It is one of Farhelm's first-class agents — Farhelm tracks
  whether it is running, waiting on you, or idle, captures its conversation for **Restart**, and tells it how to use
  `farhelm agent` automatically. Use this for everyday work.
- **[Codex (Farhelm)](#codex-farhelm)** (experimental): runs `codex --no-daemon app-server --listen stdio://` and draws
  a local transcript and prompt editor inside Farhelm instead of Codex's terminal UI.

Everything below up to [Codex (Farhelm)](#codex-farhelm) applies to standard terminal Codex.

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
  include `-p`, `--profile`, `--no-daemon`, or `--dangerously-bypass-hook-trust` in Custom flags — Farhelm manages those
  itself and refuses duplicates.

You can [supply the first message](/docs/using/start-a-session/#supply-the-first-message) from the launcher, or enter a
conversation ID to [continue a conversation you know](/docs/using/start-a-session/#continue-a-conversation-you-know).

## Folder trust

On your Mac, remote SSH hosts, and standalone Tensorlake sandboxes added with **Add host**, **Settings** → **Agents** →
**Codex** → **Trust folders automatically in Codex** is off by default (this switch governs both terminal Codex and
experimental **Codex (Farhelm)**). While Codex's folder-trust prompt is on screen and that switch is off, Farhelm shows
a hint above the terminal.

Turning the switch on sends folder trust through Farhelm's temporary per-session profile (or launch option for **Codex
(Farhelm)**) rather than editing your `config.toml`. Even with the switch off, starting **Codex (Farhelm)** in a folder
with no saved trust choice can cause Codex itself to save trust before your first message when it has write access, so
later Codex sessions can load that project's settings. As when you approve it yourself, trusting a folder lets the
repository's hooks, settings, and commands run. In a sandbox session or container session, folder trust is granted
automatically. See [Folder trust](/docs/using/start-a-session/#folder-trust) for details.

## The profile Farhelm writes

Some launch choices — conversation hooks, reasoning effort, folder trust, Guarded settings for later conversations, and
a Farhelm-configured API endpoint — travel to Codex in a temporary per-session profile file (`--profile`) inside Codex's
configuration folder. Your own `config.toml` is never edited, no API token is written to the file, and if a launch has
none of those settings to pass, no profile file is written at all.

Right before launching Codex from the **Agent** tab, Farhelm briefly asks Codex for its configuration folder so the
profile lands in the right place even if `CODEX_HOME` is customized or set by an
[agent wrapper](/docs/agents/agent-wrappers/). That check adds about a second to startup, runs any wrapper prefix twice
(once for the check, once for the session), and runs without the session's terminal — so a wrapper cannot prompt for a
password (such as `sudo`) or other interactive input during it. If Codex or your wrapper cannot answer, or the folder is
not writable, the launch fails with an error instead of starting silently without your settings (use a
[custom command](/docs/agents/custom-commands/) declaring Codex if your wrapper needs interactive input). (Custom
commands declaring Codex skip this check and use the login shell's `CODEX_HOME` directly — see below.)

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

## Codex (Farhelm)

:::caution[Experimental]

Codex (Farhelm) is early and not recommended for everyday work yet. Behavior and layout may change or break between
releases. Use standard **Codex** above for daily driving.

:::

Codex (Farhelm) runs `codex --no-daemon app-server --listen stdio://` and speaks Codex's app-server protocol directly
instead of running Codex's terminal UI. Farhelm draws the session itself as a local, terminal-styled transcript with a
prompt editor at the bottom, sharing the same layout, indented work groups, prompt strip (leading with **Codex** before
interactive **Model**, **Effort**, and **Permissions** pickers, plus a `Context XX%` gauge with exact token counts on
hover from the last model call — or a `Context ~XX%` estimate after manual `/compact` on Codex 0.180.0 or later — which
can lag the conversation), links, attachments, and keyboard shortcuts as
[Antigravity (Farhelm)](/docs/agents/antigravity/#antigravity-farhelm) (see
[Work in a session](/docs/using/work-in-a-session/#antigravity-farhelm-sessions)).

Here is what works differently from standard terminal Codex:

- **Sign-in and API endpoints**: Codex (Farhelm) uses your existing Codex installation and sign-in on the session's host
  — Farhelm never signs you in or forwards subscription credentials. Launches are refused on any host or recipe that has
  a Farhelm-configured Codex API endpoint (even without a token), and Farhelm never sends a Codex endpoint token to a
  Codex (Farhelm) process.
- **No per-session profile or home check**: Because launch settings travel over the protocol rather than a temporary
  profile file, Codex (Farhelm) skips the pre-launch `CODEX_HOME` check and never writes a profile file. It still runs
  with `--no-daemon`, and its instructions are appended to Codex's developer instructions over the protocol (when
  readable cleanly; written into Codex's thread history on disk).
- **Steering vs. queueing**: While a turn is running, pressing `Enter` steers the active turn, while clicking **Queue**
  or pressing `Ctrl+Enter` queues your message to send after the current turn finishes. A message sent during a turn
  stays dim at the end of the conversation with a quiet wait line (such as `Waiting for the current step · 12s`) until
  Codex actually adds it — counting toward the limit of 16 waiting prompts until then; if the turn ends first, Farhelm
  warns that Codex may not have received it and keeps it in `Up` prompt history. Queued messages live in the host-side
  queue, survive disconnects and Farhelm restarts, show what they are waiting for (such as a permission answer or a
  stopped turn), and can be pulled back with `Esc` (showing pending progress if take-back takes more than a second).
- **Mid-session `/model`, `/effort`, `/permission`, and `/compact`**: Pick **Model** or **Effort** from the prompt strip
  or type `/model` or `/effort`. Choices apply on the next new turn (not on a steer) and show directly on the prompt
  strip right away — with `Next turn` while another turn is running, `Checking` once sent while Codex confirms them
  (during which `/clear` waits), and `Unconfirmed` if verification fails or another turn overtakes it. Plain **Restart**
  keeps `/model` and `/effort` choices only once a turn has confirmed them. While idle with nothing pending, `/compact`
  summarizes the conversation to free context while keeping your draft editable (refusing sends, steering, and **Queue**
  until compaction finishes; compaction itself can use tokens, and context estimates after compaction require Codex
  0.180.0 or later). For changing access mid-session with **Permissions** or `/permission`, see
  [Switching permissions mid-session](#switching-permissions-mid-session) below.
- **Permissions and question forms**: Codex (Farhelm) asks inline for single-turn file edits (showing the patch) and
  network or file access requests, and supports structured question forms (which always require reviewing your answers
  before **Submit**; **Decline** and **Cancel question** are not offered). Command-execution approvals and MCP input
  requests are refused.
- **Linked subagents and background work**: When Codex spawns linked subagents, up to three rows pin above the activity
  line without mixing their chat history into the main transcript, showing the task name Codex gave them (such as
  `ui/review`) when available. Hover a subagent row to see its full name and what it was asked to do (hidden while a
  permission request or question form waits). A subagent's permission request marks the session **Waiting** without
  blocking you from prompting the main agent. Confirmed background work and subagents keep the session **Running** after
  a turn ends (and can outlive a `/clear`, with a warning in the new conversation).
- **Restart, Open by ID, and active-goal confirmation**: **Restart**, **Restart with…**, and opening by **Conversation
  ID** accept only a root conversation saved by Codex (Farhelm) on that host in the same folder (not terminal Codex
  conversations or subagent threads, and not in a new sandbox or container). Before stopping or resuming, Farhelm checks
  whether the conversation has an active goal; if a goal is active or Farhelm cannot tell, it asks for explicit
  confirmation (starting on **Cancel**, and requiring **Allow** on an approval dialog for agent requests — never skipped
  by **Skip session confirmations** or standing host permissions, and skipped by bulk **Restart/Replace**) because Codex
  may start work and spend money before your first message.

### Switching permissions mid-session

While a **Codex (Farhelm)** session is idle (no running turn, queued prompts, pending requests, or background work) on a
supported Codex configuration, you can choose **Permissions** on the prompt strip or type `/permission` to stage
**Read-only**, **Workspace write**, or **Full access** for your next turn:

- **Applies to your next new turn only**: A staged choice appears on the prompt strip with a `Next turn` cue even while
  idle. It takes effect only on your next new prompt — never on a steer or a queued message — and expires visibly with a
  notice if other work intervenes or you disconnect before sending.
- **Conversation-wide once accepted**: Once Codex accepts that turn, the chosen permission level applies to subsequent
  messages from everyone in the conversation.
- **`/clear` and Restart restore launch permissions**: Mid-session permission choices never change the session's launch
  settings. Running `/clear` discards any live override and restores the launch permissions — Farhelm names the restored
  setting in the `/clear` row before proceeding and again when the new conversation opens, because restoring a **YOLO**
  launch gives Codex _more_ access if you had narrowed permissions during the run. **Restart** also returns to launch
  permissions.
- **Session-list shield**: While a broader-access request is pending, after Codex accepts **Full access** or may have
  run without checks, or whenever Farhelm cannot verify current permissions (including while disconnected), the session
  list shows an amber shield with a hover explanation. Run-long warnings survive `/clear` and supervisor restarts until
  **Restart** or **Replace** (see
  [Permission shields in the session list](/docs/agents/#permission-shields-in-the-session-list)).

### Start a Codex (Farhelm) session

In the [session launcher](/docs/using/start-a-session/), pick **Codex (Farhelm)** (marked with an **Experimental**
badge). Typing a Codex model or family name such as `sol` without picking an agent still selects standard **Codex**, so
select **Codex (Farhelm)** explicitly when you want it.

Codex (Farhelm) shares standard Codex's model catalog and reasoning efforts (`low`, `medium`, `high`), applied over the
protocol. Permission modes are **Guarded** (default — workspace-write sandbox and automatic review over the protocol;
human review is unavailable) and **YOLO** (unrestricted access over the protocol, with no CLI flag). There is no
**Custom** permission-flags mode, though [agent wrappers](/docs/agents/agent-wrappers/) are supported (keep stdout
clean).

Codex (Farhelm) shares **Settings → Agents → Codex → Trust folders automatically in Codex** (linked via **Open Codex
folder trust** on **Settings → Agents → Codex (Farhelm)**). Even with that switch off, starting Codex (Farhelm) in a
folder with no saved trust choice can cause Codex itself to save trust before your first message when it has write
access.

Initial prompts become the session's first protocol turn, and voice dictation attaches audio only when the chosen model
has confirmed audio support. From the CLI (`farhelm agent create` or `farhelm spawn`), pass `--agent codex-direct`.
Codex (Farhelm) runs only as an agent launch, not as a custom **Command** launch.

---

Next: see [Agents](/docs/agents/), [Start a session](/docs/using/start-a-session/),
[Stop, restart, and resume](/docs/using/stop-restart-resume/), or [Agent wrappers](/docs/agents/agent-wrappers/).
