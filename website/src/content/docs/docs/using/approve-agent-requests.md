---
title: Approve what agents do
description: How Farhelm asks before an agent starts or changes sessions, edits templates, manages hosts, or opens links.
sidebar:
  order: 9
---

An agent running inside a Farhelm session can work with your Farhelm setup using the `$farhelm` skill in conversation or
by running `farhelm agent` and `farhelm spawn` commands in its shell. It can inspect your hosts, sessions, agents, and
templates, mark itself blocked with a reason (`farhelm agent notify`), or ask Farhelm to take action: start, clone,
rename, stop, restart, replace, or delete sessions; create, edit, or delete
[launch templates](/docs/using/launch-templates/); add, edit, or remove hosts; and open links in your browser.

Read-only commands and `farhelm agent notify` (which marks the session blocked and can trigger an
[ntfy alert](/docs/using/session-list/#ntfy-alerts)) run right away without interrupting you. Asking an agent
`$farhelm help` in conversation gives you a short summary of what it can do through Farhelm without querying your hosts
or changing anything.

Every command that creates, changes, or deletes something — or opens a link — stops and asks you first in the Farhelm
window, unless you have turned off prompts for that host. Farhelm cannot tell whether an agent or a person typed a
command inside a session, so both go through the same checks. Because these commands are handled by the
[helm](/docs/how-it-works/the-pieces/), Farhelm has to be open and connected to the host for them to work; the only
exception is `farhelm agent instructions`, which prints the built-in manual offline.

<span id="the-card"></span>

## The approval dialog

When an agent requests an action that needs approval, an approval dialog appears centered near the top of the main area
(below an open session's tabs), leaving the sidebar and your terminal usable. Press `Cmd+Shift+A` from anywhere in the
window (even from a focused terminal or over another dialog) to focus a waiting approval dialog, `Tab` or `Shift+Tab` to
move through its enabled buttons and waiting request headers (even with macOS Keyboard navigation off), and `Escape` to
return without answering. In a short window, `Page Up`, `Page Down`, `Home`, and `End` scroll the dialog while a button
has focus; if scrolling hides that button, `Enter` or `Space` scrolls it back into view first instead of activating it.
If more than one request is waiting, the oldest stays expanded and the rest sit as clickable headers underneath with a
count of how many are waiting; each waiting header shows the action, its target (when it has one), the asking session,
and that session's host so you can tell requests apart before opening one.

Every approval dialog shows who asked (the host — including both the recipe label and exact resource name or alias for a
sandbox or container — session title, and session ID), the action, and what it targets: the destination host, folder or
[managed checkout](/docs/using/start-a-session/#start-from-a-managed-checkout), agent or command (showing both the
current display name and registration ID separately for custom agents), permissions and
[folder trust](/docs/using/start-a-session/#folder-trust) chips, any initial prompt, or the full launch template being
written (for a session replacement, the dialog shows both the session being removed and the new session being started).
Values the agent supplied — titles, paths, commands, prompts, URLs — are shown as labelled data rather than woven into
Farhelm's own sentences, so an agent cannot disguise its input as Farhelm's wording.

While a request waits:

- You have nine minutes to answer. If you do not answer in time, Farhelm refuses the request and clears the dialog.
- Clicking **Deny** (or deleting the asking session while it waits) refuses the request and tells the agent you
  declined.
- If no Farhelm window is open when the request arrives, Farhelm refuses it immediately and tells the agent to have you
  open Farhelm and retry.
- Waiting for approval leaves terminals and the rest of the app usable, except that permission requests and
  question-form submissions in [Antigravity (Farhelm)](/docs/agents/antigravity/#antigravity-farhelm), **Claude
  (Farhelm)**, and **Codex (Farhelm)** sessions are held back (`Answer the approval above first`) until all waiting
  approval dialogs are answered. The asking session also cannot queue a second change until its current one is answered.
  Link requests do not block other session commands.
- A session cannot delete or replace itself through the agent CLI (it can stop itself, and restarting itself warns that
  its own CLI reply may be cut off).
- When an agent asks to **Stop** a session, the approval dialog shows the session's live status and how many terminal
  tabs would close, pausing the answers briefly whenever either changes, and pins a live summary directly above the
  answer buttons stating whether Stop will close all open tabs or refuse if any tab is open. If you approve while the
  dialog shows zero open tabs, Farhelm refuses to stop the session if any tab is open when it checks (approval still
  covers a new main program that starts while the dialog waits).

## Stop asking for a host

Every approval dialog lets you approve that one request or click **Deny**. Most session and template dialogs also let
you grant standing permission to the asking host so Farhelm stops asking for future requests from it:

- **Always allow on `<host>` only** appears on session actions whose target (and clone source, for a clone) is on the
  asking host itself. Choosing it turns on **Manage sessions on this host without asking** for that host and approves
  the current request. Requests for other hosts, template changes, and host changes still ask.
- **Always allow from `<host>`** turns on **Run farhelm commands without asking** for that host and approves the current
  request. Agents on that host can then manage sessions on any host and edit or delete launch templates without asking.

Either **Always allow** option applies going forward; other approval dialogs already waiting still need their own
answers. If you choose **Always allow** on a **Stop** dialog and Farhelm refuses that Stop because a terminal tab opened
in the meantime, the saved **Always allow** permission still stays on and future Stop requests it covers can close tabs
without asking.

You can turn either switch on or off at any time in [Host settings](/docs/using/manage-hosts/#host-settings) under
**Permissions**, where each switch keeps its own saved state. Turning on **Run farhelm commands without asking** gives
agents on that host control over your other hosts as well — including editing templates that other hosts launch from —
so leave it off on hosts you do not trust with that reach. See [Security model](/docs/how-it-works/security-model/) for
how Farhelm separates trust across hosts.

Even with **Run farhelm commands without asking** on, four kinds of requests always require your explicit approval with
no **Always allow** option: [host changes](#host-changes), agent-supplied
[wrapper prefixes](#yolo-sessions-and-custom-commands) (including template edits that leave a wrapper prefix in place),
[new sandboxes or containers](#new-sandboxes-and-containers), and resuming a **Codex (Farhelm)** conversation that has
an active or unknown goal (since Codex may start work and spend money before your first message).

## YOLO sessions and custom commands

A host's YOLO setting applies to agents too, and is stricter than launching interactively from the session launcher.

On any host where **Start YOLO sessions without asking** is off (see
[Confirm a YOLO launch](/docs/using/start-a-session/#confirm-a-yolo-launch) and
[Host settings](/docs/using/manage-hosts/#host-settings)), Farhelm refuses an agent's create, spawn, clone, or replace
outright — without showing an approval dialog — if the launch is:

- a YOLO session (agents have no flag to override this), or
- a [custom command](/docs/agents/custom-commands/) launch, because Farhelm cannot check what an arbitrary command line
  does.

The refusal names the host and says that turning on **Start YOLO sessions without asking** for it lets agents make that
launch.

Non-YOLO agent launches, [Bash and Zsh shells](/docs/agents/shells/), and plain restarts of existing sessions (including
YOLO ones, because Restart only re-runs the session's already-saved launch — except a **Codex (Farhelm)** session with
an active or unknown goal, which always asks) pass this check and follow the host's normal approval rules. Agent
requests to start or restart **Claude (Farhelm)** also require a Linux x86-64 SSH host (never a sandbox or container)
and require **Allow Claude (Farhelm)** and Claude's folder-trust switch to already be turned on in
[Settings](/docs/using/settings/) — approving an agent request never enables either setting, and `--conversation` is
refused.

[Agent wrappers](/docs/agents/agent-wrappers/) have one extra safeguard on hosts that ask before YOLO launches. A
wrapper prefix coming from a launch template you configured counts as yours and follows the host's normal approval
rules. A wrapper prefix the agent supplied itself — or inherited from another session via clone, replace, or
`--inherit-agent` — always opens a direct **Allow** or **Deny** approval dialog showing the complete command, even when
the host runs commands without asking. Any agent template edit that leaves a wrapper prefix in a template also requires
a direct **Allow** or **Deny**. On a host where **Start YOLO sessions without asking** is on, that extra wrapper gate
does not apply.

### Replacing a session

An agent can use `farhelm agent replace` to start a fresh session in another session's folder and
[managed checkout](/docs/using/start-a-session/#start-from-a-managed-checkout), then delete the old session. As with
**Replace** in the UI (see [Replace and clone](/docs/using/stop-restart-resume/#replace-and-clone)), the old session's
saved output is lost and you can no longer use **Restart** on it to resume that conversation.

- **Copying vs. changing the launch:** Without launch flags or a template, `farhelm agent replace` copies the old
  session's launch and applies the host's current [folder trust](/docs/using/start-a-session/#folder-trust) setting.
  With launch flags or a [launch template](/docs/using/launch-templates/), it builds a new launch instead — leaving out
  permissions uses the new agent's default rather than keeping the old session's mode, and a template can match the
  session's folder through `~` or a symlink on that host.
- **Inspecting saved settings first:** Agents can run `farhelm agent sessions --json` to read a session's saved model,
  effort, and permissions before replacing it (changes made inside the running session do not appear in that list).
- **Approvals and lost replies:** Each replacement opens an approval dialog showing both the session being removed and
  the replacement being started, unless standing permissions on the asking host cover it (YOLO, custom-command, and
  wrapper rules above still apply, and a session cannot replace itself). If a reply is lost mid-replacement, the agent
  checks `farhelm agent sessions` rather than retrying — treating the replacement as finished only if the old session is
  gone and the replacement is listed, and stopping to tell you otherwise.

## Host changes

Agents can ask to add an SSH host (`farhelm agent host add`, optionally as a Tailscale host), change a host's alias,
icon, or color (`farhelm agent host edit`), or remove a host from your list (`farhelm agent host remove`).

Host changes always require your explicit approval. Neither **Manage sessions on this host without asking** nor **Run
farhelm commands without asking** covers them, and their approval dialogs never offer **Always allow**.

- **Adding a host** never opens the Add host dialog by itself or steals focus. The approval dialog offers **Review
  host…** and **Deny**. Clicking **Review host…** opens the prefilled Add host dialog where you can review or edit the
  destination, alias, and **Tailscale host** checkbox; clicking **Add** approves with the values currently in the dialog
  (and if Farhelm needs to set up the host, it still asks before installing regardless of your settings). Canceling or
  pressing Escape denies the request.
- **Editing a host** can change only its alias, icon, and color — never its SSH destination or permissions. The approval
  dialog shows each changed field's old and new values.
- **Removing a host** forgets it from your list without stopping its [supervisor](/docs/how-it-works/the-pieces/) or
  sessions, just like removing a host from the UI. An agent cannot remove your Mac or its own host.
- If you change any of the shown fields or retarget the host in the UI while an edit approval dialog is waiting, Farhelm
  refuses the edit rather than overwriting your change. A waiting removal is refused only if the host was retargeted to
  a different address (renaming or recoloring does not cancel it).

## Open links from a remote session

Agents and tools in a remote session can ask to open an HTTP or HTTPS URL in your Mac's browser using
`farhelm agent open-url`. On remote hosts, Farhelm also sets `BROWSER` in new sessions and terminal tabs (when `BROWSER`
is not already set), so CLI tools that launch a browser — such as login flows — automatically route through Farhelm.

Opening links has its own two host permissions in [Host settings](/docs/using/manage-hosts/#host-settings), separate
from command permissions (neither grants the other):

- **Open links without asking** covers public addresses.
- **Open local-network links without asking** covers local addresses (`localhost`, loopback and private IP ranges,
  `.local`, `.internal`, `.lan`, single-label names, and similar). Public link permission never covers local-network
  links, and the approval dialog calls them out explicitly. Farhelm classifies links from the URL text without resolving
  DNS, so a public-looking hostname that resolves to a private address on your network is treated as public.

When a link asks for approval, the approval dialog displays the entire URL as labelled data. Clicking **Always allow
from `<host>`** on a link dialog turns on only that link category (public or local-network) for that host, never command
permissions. Once the matching permission is on, future links in that category open directly in your browser without a
dialog.

When a remote session asks to open a `localhost` or loopback URL (for example, a dev server running on that remote
host), the approval dialog offers **Tunnel and open** first, naming the remote host and port, alongside **Open** (which
opens the raw address on your Mac instead) and **Deny**. **Tunnel and open** forwards that port over Farhelm's
connection using the same warning and lifetime as Cmd-clicking a loopback link in the terminal — see
[Open a remote localhost link](/docs/using/work-in-a-session/#open-a-remote-localhost-link). Standing link permissions
always open the raw URL and never create tunnels automatically, and login redirects to a remote `localhost` are not
forwarded automatically.

## Agents in sandboxes and containers

An agent running inside a [sandbox session](/docs/using/tensorlake-sandboxes/#give-each-session-its-own-sandbox) (a
session in a Tensorlake sandbox of its own, created from a recipe when the session starts) or a
[container session](/docs/agents/containerized-sessions/) can act through Farhelm only inside its own sandbox or
container. It cannot reach your Mac, your other remote hosts, or any other sandbox or container.

From inside a sandbox or container session:

- `farhelm agent hosts` and `farhelm agent sessions` show only that sandbox or container and the sessions inside it.
- `farhelm spawn` and `farhelm agent create` start sessions only inside that same sandbox or container, and session
  actions (rename, stop, restart, replace, delete) work only on sessions there. Deleting or replacing another session
  inside the same sandbox or container removes only that session and keeps the sandbox or container running.
- Cloning sessions, listing or editing launch templates, managing hosts, and launching new sandboxes or containers are
  all refused.
- `farhelm agent open-url` keeps working under that sandbox or container's own link permissions, and
  `farhelm agent notify` works as usual.

Within its own sandbox or container, the normal approval rules apply using that sandbox or container's own settings
(which start with YOLO launches allowed without asking, and acting commands asking for approval).

The boundary works in the other direction too: agents on your Mac or other remote hosts cannot start new sessions inside
an existing sandbox or container, and they cannot delete or replace a sandbox or container session — only you can delete
or replace one from the UI.

## New sandboxes and containers

Agents on your Mac or a remote host can ask to start a new [Tensorlake sandbox](/docs/using/tensorlake-sandboxes/) or
[container session](/docs/agents/containerized-sessions/) — directly with `farhelm agent create --recipe <name>` (adding
`--container-host <host>` for a container), through a launch template that targets a recipe, or by cloning an existing
sandbox or container session (which creates a fresh sandbox or container from the same recipe rather than copying the
source's disk).

Every request that creates a new sandbox or container always opens its own approval dialog with only **Allow** and
**Deny**, no matter what permissions the asking host has. The dialog names the recipe and where the new sandbox or
container will run; for a new Tensorlake sandbox, it also shows the sandbox's CPUs, memory, and disk, and notes that the
sandbox bills while it runs and that Farhelm may have to prepare a snapshot first using a billed temporary sandbox of up
to the same size. Clicking **Allow** starts the launch immediately without a second billing prompt (even when **Create
Tensorlake sandboxes without asking** is off), and **Deny** creates nothing.

After you approve, Farhelm runs the launch with progress shown in the app. The CLI waits up to 30 minutes for the new
session to come up and prints its ID when ready; if the wait ends while the launch is still running, the launch
continues in the background and the session appears in the [session list](/docs/using/session-list/) once it starts. If
the launch later fails after nobody is waiting and Farhelm removes the environment, **Notifications** in the navigation
rail reports why.

## Next

- Configure standing permissions in [Host settings](/docs/using/manage-hosts/#host-settings).
- Read [Security model](/docs/how-it-works/security-model/) for how Farhelm isolates hosts, sandboxes, and containers.
- Set up reusable configurations with [Launch templates](/docs/using/launch-templates/) and
  [Agent wrappers](/docs/agents/agent-wrappers/).
