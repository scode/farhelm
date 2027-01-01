---
title: Antigravity
description: Run the Antigravity CLI in Farhelm, set up folder trust and Restart hooks, or try experimental Antigravity (Farhelm).
sidebar:
  order: 10
---

Farhelm runs the Antigravity CLI (`agy`) in two ways:

- **Antigravity**: runs `agy` inside a normal session terminal. Use this for everyday work.
- **[Antigravity (Farhelm)](#antigravity-farhelm)** (experimental): runs `agy acp` and draws a local transcript and
  prompt editor inside Farhelm instead of Antigravity's terminal UI.

Everything below up to [Antigravity (Farhelm)](#antigravity-farhelm) applies to standard terminal-based Antigravity.
Whichever mode you pick, `agy` needs to be installed and signed in on the host where you start the session. See
[Start a session](/docs/using/start-a-session/) for the launcher basics and [Supported agents](/docs/agents/) for how
Farhelm handles agents overall.

## Models, effort, and permissions

The session launcher suggests three Gemini models — `gemini-4-neon`, `gemini-4-carbon`, and `gemini-4-hydrogen` — and
also accepts any custom model ID. All three support `low`, `medium`, and `high` reasoning effort; `gemini-4-neon`,
`gemini-4-hydrogen`, and custom model IDs also support `xhigh`.

For [permission modes](/docs/agents/#permission-modes), Antigravity offers three choices:

- **Guarded** (default): passes `--mode auto` so Antigravity handles routine actions and asks before riskier ones
  (falling back to its default mode if `auto` is unavailable).
- **YOLO**: passes `--dangerously-skip-permissions`.
- **Custom**: passes your own permission flags straight to `agy`. Farhelm does not inspect what custom flags allow, so
  Custom sessions count as YOLO for host confirmation rules.

Initial prompts work for both fresh starts and named conversations (passed via `--prompt-interactive`), and you can
prefix any launch with an [agent wrapper](/docs/agents/agent-wrappers/).

## Folder trust

When Antigravity opens a folder it has not seen before, it asks whether to trust it. While that prompt is on screen,
Farhelm marks the session **waiting** in the [session list](/docs/using/session-list/) and shows a hint bar above the
terminal.

On your Mac, SSH hosts, and standalone Tensorlake sandboxes added with **Add host**, skipping that prompt is off by
default. To skip it automatically, open **Settings → Agents → Antigravity** and turn on **Skip Antigravity's workspace
trust question**. In a [sandbox session](/docs/using/tensorlake-sandboxes/#give-each-session-its-own-sandbox) or
[container session](/docs/agents/containerized-sessions/), Farhelm skips the trust prompt automatically without changing
that setting.

Farhelm passes a per-launch `--settings` option naming the session's folder, leaving Antigravity's saved configuration
file untouched. One caveat: for that launch, `--settings` replaces Antigravity's saved list of trusted folders rather
than merging with it. If you pass your own `--settings` flag under **Custom** permissions, Farhelm skips adding its own.
Literal **Command** launches never receive Farhelm's trust flag.

## Set up Restart

Unlike agents where Farhelm attaches per-launch hooks without touching your configuration (see
[how Farhelm sets up agent hooks](/docs/how-it-works/agent-hook-injection/)), Antigravity reads its hooks from a plugin
folder of its own. Because installing them changes Antigravity's configuration on the host, Farhelm keeps this off by
default until you opt in.

Terminal Antigravity runs without the plugin. For **Restart**, Farhelm needs a hook that reports the conversation ID
(see [Stop, restart, and resume](/docs/using/stop-restart-resume/)). You can still use **Replace** to start fresh in the
same folder or open a conversation explicitly by ID.

To turn on Restart support, do either of the following:

- Choose **Set up and launch** when the session launcher offers it on an Antigravity launch (in **Replace with…**, the
  choices read **Set up and replace** and **Replace without**). Choosing **Launch without** keeps the offer for next
  time; **Don't ask again** dismisses it across Farhelm.
- Open **Settings → Agents → Antigravity** (or click the link in the hint bar above a running Antigravity session) and
  turn on **Set up conversation tracking hooks on all hosts at launch**.

When this setting is on, Farhelm writes `plugin.json` and `hooks.json` under `~/.gemini/config/plugins/farhelm/` before
each Antigravity launch on every host. Keep two things in mind:

- The files stay on each machine and also run in `agy` sessions you start outside Farhelm, where the hook does nothing
  except return an empty response so Antigravity continues normally (and hooks installed by an updated supervisor return
  cleanly if `farhelm` is uninstalled).
- Turning off setup stops future installations and updates. An installed plugin can still report the conversation ID
  inside Farhelm, so **Restart** may still become available. Deleting the entire `~/.gemini/config/plugins/farhelm/`
  folder on every host where you started terminal Antigravity while setup was on prevents future launches from loading
  it; an already-running session may keep reporting conversation IDs until it exits. Uninstalling Farhelm also leaves
  the folder in place.

Farhelm owns `~/.gemini/config/plugins/farhelm/` and may overwrite it on future starts; any manual hooks you keep
elsewhere in your Antigravity configuration are left alone.

## Find a conversation ID

To reopen an existing Antigravity conversation directly — whether or not Restart hooks are enabled — paste its ID into
**Conversation ID** under **More options** in the session launcher (or pass `--conversation <ID>` on the CLI). Named
conversations require an existing folder rather than a new managed checkout.

To find recent conversation IDs on the host where the session runs, run:

```bash
agy conversations list --sort age
```

By default `agy conversations list` sorts by disk size and shows 20 entries; `--sort age` puts recent conversations
first, and `--limit 0` shows all of them.

## Gotchas and quirks

- **Approval prompts do not trigger Waiting**: Aside from Antigravity's folder-trust question, Farhelm only tells
  **running** from **idle** by watching terminal output. Antigravity's own tool-approval prompts show as **running** or
  **idle**, never **waiting**, so waiting notifications will not fire for them. If you need accurate **waiting**
  detection on approvals, try [Antigravity (Farhelm)](#antigravity-farhelm) below.
- **No automatic Farhelm CLI or blocked-agent instructions**: Farhelm does not currently give terminal Antigravity
  sessions automatic instructions about the `farhelm agent` CLI or notifying you when blocked
  ([Antigravity (Farhelm)](#antigravity-farhelm) gets both). You can still run `farhelm agent` commands or ask
  Antigravity to use them yourself (see [Approve what agents do](/docs/using/approve-agent-requests/)).
- **Picking an effort without a model**: If you leave **Model** on **Agent default** and choose an effort level, Farhelm
  still passes `--effort` without `--model`. Antigravity may print a startup warning about the effort before its models
  finish loading, or ignore the effort if your saved default is an Orchestrator model that does not accept one.
  Selecting a model explicitly in the launcher avoids both.
- **Transcript format changes**: Farhelm checks Antigravity's transcript to make sure subagent activity does not
  overwrite the main conversation used by **Restart**. If an Antigravity CLI update changes that transcript format, new
  conversations can stop updating for **Restart** silently until Farhelm is updated to match.

## Antigravity (Farhelm)

:::caution[Experimental]

Antigravity (Farhelm) is early and not recommended for everyday work yet. Behavior and layout may change or break
between releases. Use standard **Antigravity** above for daily driving.

:::

Antigravity (Farhelm) runs `agy acp` and talks to Antigravity over the Agent Client Protocol instead of running its
terminal UI. Farhelm draws the session itself as a local, terminal-styled transcript with a prompt editor at the bottom,
and follows your shared terminal text size.

Here is what works differently from standard Antigravity:

- **Exact waiting status and inline approvals**: When Antigravity asks permission to run a command or edit a file — or
  sends a blocking question form — Farhelm marks the session **waiting** until you answer. Permission prompts pin
  directly above the editor, keeping your draft visible alongside them and showing the command, path, or diff reported
  in the agent's public fields (details an agent puts only in private protocol fields are not shown). Plain typing and
  `Enter` stay in the prompt editor even when it is empty; you can click an option, press `Tab` to move focus to the
  permission answers (then `Up`/`Down` and `Enter`, `Space` on a focused button, or `y`/`a`/`n`/`1`–`9`), or press
  `Option+1`, `Option+2`, and so on directly from the editor after a brief 0.4-second safety delay. While any Farhelm
  [approval dialog](/docs/using/approve-agent-requests/) is waiting, chat permission requests are dimmed and held back
  (`Answer the approval above first`) until you answer it. You can click **Copy** beside a waiting permission request to
  copy the full exact request text (warning on hover if hidden characters are present, and working even while answers
  are held back). If an option is partly out of view, the first press scrolls to it and a second press sends your
  answer.
- **Question forms**: When Antigravity asks a structured question (multiple-choice or write-in), a form opens in place
  of the prompt editor and marks the session **waiting**. Step through questions with **Next** / **Back**, check your
  choices on **Review answers** before clicking **Submit** (or **Submit answers**), or choose **Decline** or **Cancel
  question**. Press `Esc` or click **Minimize** to put the form away while keeping your partial answers across session
  switches (quitting or replacing asks before discarding unsent form answers), and click **Answer →** on the activity
  line to reopen it. Once settled, a single-line summary row stays in the transcript.
- **No hook or folder-trust setup**: Conversation tracking, **Restart**, and Farhelm's agent instructions (including
  blocked-agent notifications when enabled in Settings) all travel over the protocol. Nothing is written to
  `~/.gemini/config/plugins/farhelm/`, and **Settings → Agents → Antigravity (Farhelm)** needs no setup switches.
- **Collapsible transcript, markdown tables, links, and attachments**: A tinted band separates your prompts from
  Antigravity's replies. Replies render styled monospace markdown including block quotes, italics,
  [Markdown web-link labels](/docs/using/work-in-a-session/#markdown-links-in-replies) (hover to preview the full
  address before clicking, click early to reveal the URL inline without opening, or right-click for **Copy link** and
  open actions), and pipe tables drawn as aligned columns (wide tables pan sideways on their own — including with
  clickable side arrows — column headers stay pinned while scrolling down, and **Copy table** copies tab-separated
  cells). Long paths in replies, attachments, and folded tool titles shorten in the middle so the file name stays
  visible; clicking a shortened path shows the full path before you can download it. Web links and host file paths work
  just like in a terminal, including `Cmd`-click localhost tunneling on remote hosts (see
  [Work in a session](/docs/using/work-in-a-session/)). Pasting or dropping files and screenshots — or pressing
  `Cmd+Shift+V` to upload clipboard text as a file — attaches them as removable chips on your next prompt, and sent
  voice prompts fold to show the recording name and duration (open one to view the dictation instruction and full path;
  anything you typed or edited stays visible).
- **Slash commands**: Type `/` at the start of a single-line prompt to open the command menu above the activity line.
  **Farhelm**'s built-in commands appear first — `/model`, `/effort`, `/permission` (see
  [Switching permissions mid-session](#switching-permissions-mid-session) below), and `/clear` (starts a fresh
  conversation when the agent is idle and ready; refused while a turn, permission request, blocking question form, or
  queued prompt is active, keeping your draft and saying what is in the way, with refusal notes clearing automatically
  once the blocker ends) — followed by commands advertised by **Antigravity (Farhelm)**, each with its mark and origin
  label (if both define the same name such as `/clear`, typing it and pressing `Enter` runs Farhelm's unless you pick or
  `Tab`-complete the agent's row). Accepted `/model` and `/effort` choices persist across `/clear` and plain **Restart**
  (even after a host reboot) while the new or restarted conversation still offers them; **Restart with…** opens on the
  launch settings and clears saved mid-session choices on submit, while the session row and details bar continue showing
  the original launch settings. Mid-session `/permission` changes do not carry across `/clear` or **Restart** (`/clear`
  restores the session's launch permissions). Any unrecognized `/command` is sent as a normal prompt.
- **Mid-turn prompts and host-side prompt queue**: Press `Enter` to send a prompt (`Shift+Enter` adds a new line). If
  you send a prompt while Antigravity is mid-turn, Farhelm hands it straight to Antigravity and marks the open turn as
  overtaken (showing `Sent, can't confirm pickup` without a timer under the message because Antigravity does not report
  when it reads one) — any commands the agent left running keep going in place, and cancelling with `Esc` or `Ctrl+C`
  ends them too. While a blocking question form is waiting, `Enter` keeps your draft and asks you to answer the question
  first, and `Ctrl+C` does not stop the turn (**Stop turn** stops it immediately). While a live permission change is in
  flight, new prompts are refused before queueing (keeping your draft and attachments intact) until it finishes. Prompts
  sent while the agent is still starting, stopping a turn, or waiting on a permission question wait in a queue on the
  session's host (showing a dim wait line underneath with what they are waiting for and for how long, and showing
  pending progress if taking one back takes more than a second), surviving session switches, app restarts, disconnects,
  and Farhelm restarts on the host. Pressing `Esc` works even with a draft or attachments in the editor (keeping your
  draft intact) and steps through putting away an open question form, taking back the newest queued prompt, stopping the
  open turn, refusing a permission request between turns, or cancelling an unanswered setting change or `/clear`
  (pressing `Esc` or `Ctrl+C` while disconnected explains that it did not stop the agent and will not retry on
  reconnect).
- **Shell tabs alongside it**: Additional tabs you open in the session are regular shell terminals in the same folder,
  independent of the Antigravity (Farhelm) transcript.

The agent runs on the session's host, so active turns and pending permission prompts survive closing the desktop app or
restarting Farhelm on the host (see [What survives what](/docs/how-it-works/what-survives-what/)). The host keeps the
transcript in memory up to a fixed limit — very long sessions can trim older output and show a notice where lines were
dropped, and the in-memory transcript does not survive a host reboot. After a reboot (when Farhelm has no conversation
to carry), **Restart** asks Antigravity to replay earlier messages when available, though Antigravity may return only
part of the conversation. If loading history fails — or hangs and you click **Restart** again while the host still
remembers the interrupted load — Farhelm falls back to resuming without history if Antigravity offers it and warns you
once ready; once you have restarted and exchanged new messages, later **Restart**s keep those messages and will not fill
in the older gap. When the agent exits or is stopped, the transcript stays viewable and a status line replaces the
prompt editor (an unexpected crash appends the agent's last error output just before the exit). While **Replace** is
running or waiting on a YOLO confirmation, the prompt editor stays visible and read-only so you can still select and
copy your draft (with a **Cancel** button beside it during YOLO confirmation to resume editing).

### Transcript layout and timing

- **Activity line and settings strip**: Short conversations sit right above the prompt until they fill the pane; once a
  conversation overflows, a scrollbar and a **↓ Latest** button (counting new lines while scrolled up) let you navigate.
  Drag over any part of a reply or table cell to select and copy text by character (double-click selects a word,
  triple-click selects a line or cell, and dragging holds the text in place even while new output arrives); work-group
  headings still copy as a whole summary, and **Copy table** copies the entire table. One activity line pinned above the
  prompt editor appears while the agent is busy or waiting, showing `Sending`, the latest unfinished tool call (with its
  own elapsed time after 5 seconds and `(+N more)` when several are open), `Thinking`, `Working`, plan progress, and
  elapsed turn time, or `Not connected` when the connection stops and will not return on its own. When a ready agent is
  idle and nothing waits, the activity line disappears — there is no `Ready` line. A spinner moves while a prompt is
  sending or a turn runs (standing still under reduced motion or when the window is unfocused), and a steady amber
  `Waiting for your answer` (or question form status) takes its place whenever a permission request or question form
  waits. Along the top edge of the prompt editor sits the prompt strip, leading with **Antigravity** followed by
  **Model**, **Effort**, and **Permissions** — joined to your draft by a line that turns green once ready, with a green
  block caret while the editor has focus. Hover over **Model**, **Effort**, or **Permissions** to preview and click
  choices (or press `Tab`, `Left`/`Right`, and `Enter`) without disturbing your draft. When Antigravity reports context
  usage and space allows, that strip also shows a `Context 42%` gauge (dim below 75%, amber at 75%+, red at 90%+) with
  exact token counts on hover.
- **Folded work groups and expandable previews**: All uninterrupted thoughts and tool calls of every kind between a
  prompt and reply fold into one initially closed work-group row — indented from the left edge along with its expanded
  details so replies stay easy to scan (showing live counts such as `13 reads · 2 commands · 1 failed`, and settling to
  a compact duration such as `Worked for 48s` or `Turn 1m 03s` when the turn ends normally). Inside an open work group,
  consecutive successful reads and searches fold together, and only failed, cancelled, or rejected calls start open —
  completed commands fold marked `exit unknown` because Antigravity does not report an exit status. Open tool, edit, and
  thought drawers show a 12-line preview (`… N more lines` to expand or fold the full retained body), except running,
  failed, and cancelled commands, which show their last 12 lines first with `… N earlier lines` above. Farhelm strips
  terminal color and cursor codes and collapses progress rewrites in startup notices, error output, and command output,
  while leaving permission requests raw.
- **Reply ages and elapsed durations**: Completed replies show how long ago they arrived (hover for the exact local
  time; separate timestamps and status labels stay out of copied text). Finished turn durations appear on the settled
  work-group row (plain replies with no work show no turn duration, and overtaken turns omit turn duration);
  activity-line turn and tool times use compact units (`1m 5s`, `38s`), while open tool drawers and permission waits use
  `m:ss` or `h:mm:ss`. Times are left blank when Farhelm lacks live observations, such as replies loaded from earlier
  conversations or across output gaps.
- **Prompt history, undelivered recall, and uploads**: Walking prompt history with `Up` recalls each prompt together
  with its attached files and voice recordings (even prompts sent with only files; missing files are named so you can
  attach them again), while `Down` returns the draft, attachments, cursor, and selection you set aside (or saves an
  unsent draft in history if you leave the walk another way). Consecutive `Up`/`Down` presses keep walking history until
  you edit or move the cursor or selection, after which they move through wrapped lines first. When a run ends or
  restarts with messages the agent did not receive (or may not have received), Farhelm warns about them and makes each
  one recallable with `Up` (with its attachments) until a new conversation opens; Quit and Replace do not warn about
  messages reachable only through `Up`, and while a host is offline, **Session unavailable** lets you view and copy
  drafts and unfinished messages held locally. Pasting prefers copied files or images over accompanying text, and upload
  progress or errors appear in their own scrollable row between the transcript and the prompt editor rather than
  covering recent replies.

### Switching permissions mid-session

While an **Antigravity (Farhelm)** session is ready and idle (no open turn, queued prompts, permission request, question
form, or other setting change in flight), you can choose **Permissions** on the prompt strip or type `/permission` to
switch among the modes Antigravity advertises:

- **New prompts wait for the switch**: While a permission switch is in flight, Farhelm refuses new prompts before
  queueing — keeping your draft, files, and voice recordings intact — until the switch finishes or you cancel waiting
  with `Esc`.
- **YOLO launch bypass stays in place**: If you launched the session in **YOLO** (`--dangerously-skip-permissions`),
  switching modes leaves that bypass in place (`YOLO` remains shown beside the mode on the prompt strip). Start a new
  session without YOLO to remove the bypass.
- **`/clear` and Restart restore launch permissions**: Unlike `/model` and `/effort`, mid-session `/permission` choices
  never change the session's launch settings. Running `/clear` restores the launch permissions (naming the restored mode
  in the `/clear` row before proceeding and again when the new conversation opens), and **Restart** returns to launch
  permissions.
- **Session-list shield**: Whenever Farhelm cannot verify current permissions (including while disconnected), while a
  broader-access switch is pending, or after an unrestricted switch or YOLO launch, the session list shows an amber
  shield with a hover explanation. Run-long warnings survive `/clear` and supervisor restarts until **Restart** or
  **Replace** (see [Permission shields in the session list](/docs/agents/#permission-shields-in-the-session-list)).

### Start an Antigravity (Farhelm) session

In the [session launcher](/docs/using/start-a-session/), pick **Antigravity (Farhelm)** (marked with an **Experimental**
badge). Typing a Gemini model name such as `neon` without picking an agent still selects standard **Antigravity**, so
select **Antigravity (Farhelm)** explicitly when you want it.

Antigravity (Farhelm) shares the same Gemini models and reasoning efforts as standard Antigravity, applied over the
protocol rather than as command-line flags. Permission modes are **Guarded** (default, applied over the protocol —
Antigravity must confirm an asking mode through its ACP configuration options on launch and `/clear`, or the session
stops before sending prompts) and **YOLO** (`--dangerously-skip-permissions`). There is no **Custom** permission-flags
mode, though [agent wrappers](/docs/agents/agent-wrappers/) are supported.

Initial prompts become the session's first protocol turn, and pasting a [conversation ID](#find-a-conversation-id) opens
that conversation over the protocol. From the CLI (`farhelm agent create` or `farhelm spawn`), pass
`--agent antigravity-acp`. Antigravity (Farhelm) runs only as an agent launch, not as a custom **Command** launch.

---

For cross-agent behavior, see [Supported agents](/docs/agents/),
[Stop, restart, and resume](/docs/using/stop-restart-resume/), and [Work in a session](/docs/using/work-in-a-session/).
