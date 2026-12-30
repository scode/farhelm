---
title: Tensorlake sandboxes
description: Connect Tensorlake, build reusable recipes and snapshots, and run sessions in cloud sandboxes.
sidebar:
  order: 6.5
---

Farhelm can create [Tensorlake](https://tensorlake.ai) sandboxes in the cloud and run sessions on them the same way it
runs sessions on an [SSH host](/docs/using/manage-hosts/). You can add a Tensorlake sandbox as a host you keep around
for multiple sessions, or launch a **sandbox session** — a session in a Tensorlake sandbox of its own, created from a
recipe when the session starts and deleted when its last session is deleted.

:::caution[Experimental]

Tensorlake support is early and experimental. Expect rough edges and breaking changes between releases. You are
responsible for making sure sandboxes are not running and billing you when you do not want them to — and snapshot
storage continues to bill even while a sandbox is suspended.

:::

## Connect your Tensorlake account

Open [Settings](/docs/using/settings/) from the navigation rail and go to **Tensorlake**. Farhelm creates sandboxes in
the Tensorlake project your API key belongs to.

1. **Save an API key.** Paste your Tensorlake API key under **API key** and click **Save** (you can manage the same key
   in **Settings → Credentials**). Saving a replacement key checks which recorded sandboxes, builds, and snapshots the
   new key can see and asks (**Save anyway**) if any stay unconfirmed. Click **Test** to verify Farhelm can list
   sandboxes in your project; **Clear** asks to confirm before removing the key. The
   [helm](/docs/how-it-works/the-pieces/) stores the key unencrypted in its state folder and never displays it back in
   Settings, though it can be included in an opt-in [Settings export](/docs/using/settings/#export--import).
2. **Create and register Farhelm's SSH key.** Farhelm connects to Tensorlake sandboxes using a dedicated SSH key kept in
   the helm's state. Click **Create SSH key** to generate it (opening Settings never creates one on its own). Copy the
   shown `tl sbx ssh keys add --name farhelm-<tag> '...'` command and run it in a terminal on any machine where
   Tensorlake's `tl` CLI is signed in.

Farhelm cannot check whether you registered that SSH key, because a Tensorlake API key cannot list SSH keys. If the key
is not registered, you will see an error the first time Farhelm builds a snapshot or creates a sandbox. The
four-character `<tag>` in the command identifies this helm and appears in the names of every sandbox it creates.

At the bottom of **Settings → Tensorlake**, **Create Tensorlake sandboxes without asking** is off by default so you
always confirm before Farhelm starts a billing sandbox. Turning it on skips the creation confirmation when adding a
Tensorlake sandbox host or launching a sandbox session. The general **Set up new hosts without asking** switch under
Hosts never skips Tensorlake confirmations.

:::note[Replacing or clearing your API key]

Farhelm keeps one Tensorlake API key at a time. When you replace it, Farhelm checks which recorded sandboxes, builds,
and snapshots the new key can reach and asks (**Save anyway**) if any remain unconfirmed. Any sandbox or recipe whose
cleanup no saved key can confirm stays listed until you confirm **Forget sandbox** (in **Hosts**) or **Delete anyway**
(on the recipe). Forgetting deletes nothing at Tensorlake — those sandboxes and snapshots may continue billing, and any
credentials Farhelm delivered to a live sandbox remain there until you remove the sandbox or revoke the tokens.

:::

## Save named credentials

Open **Settings → Credentials** (the lock icon) to store named **GitHub tokens** and **API endpoint tokens**. Recipes —
and [SSH hosts](/docs/using/manage-hosts/#choose-credentials-for-an-ssh-host) — reference these credentials by name
rather than embedding secret values, and Farhelm never bakes them into snapshots. Instead, it writes selected
credentials into its private state on each sandbox over the host connection.

Credential names use lowercase letters, digits, and hyphens, and neither the name nor the credential kind can change
after creation. Like the Tensorlake API key, saved values are write-only in Settings, stored unencrypted in the helm's
state folder (anyone who can read that folder can read them; see [Security model](/docs/how-it-works/security-model/)),
and only leave the helm in an opt-in [Settings export](/docs/using/settings/#export--import).

When you replace a saved token, Farhelm pushes the new value to connected hosts already using it and delivers it to
disconnected hosts on their next connection. Already-running agents and terminal tabs keep the environment they started
with — **Restart** a session or open a new tab to pick up a replacement. Deleting a saved credential always asks to
confirm, and you cannot delete a credential while any recipe or SSH host still references it. Removing a credential from
Farhelm cleans up delivered files best-effort at the next opportunity, so if a token leaks, revoke it with the provider
as well.

## Make a recipe

Recipes live in **Settings → Recipes** and describe the environment Farhelm builds for Tensorlake sandboxes (and, for
compatible bases, [container sessions](/docs/agents/containerized-sessions/) on a container host). You can also click
**New recipe…** directly inside the **Add host** dialog when adding a Tensorlake sandbox.

A recipe name uses lowercase letters, digits, and hyphens (up to 32 characters, starting with a letter and not ending
with a hyphen) and cannot be renamed later; to change a recipe's name, create a new recipe. You can give any recipe an
optional **Label** and change or clear it whenever you like — the label shows beside the recipe's name in **Settings →
Recipes**, **Add host**, and the session launcher (and travels in configuration exports), while hosts, launch templates,
and approvals continue to use the recipe name. Each recipe's page in Settings lists the hosts currently using it; you
cannot delete a recipe while any host or container still uses it (a refused Delete names the blocking hosts — or the
container host and blocking containers — to remove first), and if deleting a recipe leaves cleanup unfinished, the
recipe stays listed naming the providers that still need cleanup. If no saved API key can confirm cleanup of a recipe's
snapshots or build sandboxes, deleting the recipe asks (**Delete anyway**) and warns they may still exist and bill in
Tensorlake.

Each recipe holds:

- **Size (Tensorlake-capable bases only):** whole-number CPUs, memory (GB), and disk (GB). Container-only recipes do not
  ask for a size; switching back to a Tensorlake-capable base restores any saved size. Changing size affects only
  sandboxes created afterwards.
- **Software:** a base plus optional Ubuntu `apt` packages (one per line). When Farhelm builds a snapshot, it installs
  your listed packages along with Claude Code, Codex (using their official installers), and the `gh` CLI.
  - **Managed Ubuntu** works on both Tensorlake sandboxes and Podman container hosts.
  - **Your image** and **Your snapshot** are Tensorlake-only and point to an existing image name or snapshot ID in your
    Tensorlake project. A custom base must boot `systemd` as init, allow passwordless `sudo`, be Ubuntu or Debian with
    `apt`, and include `bash`, `curl`, and `git`; the build checks these first and stops on the first missing
    requirement. You cannot select a snapshot that Farhelm itself built for a recipe as a base, because Farhelm deletes
    old recipe snapshots when rebuilding, and saving a recipe against a snapshot that is currently being deleted is
    refused.
  - **Container image** is for Podman container hosts only and cannot run on Tensorlake; a custom image shares the
    custom-base requirements above and must already contain the configured **Container login user** (see
    [Container sessions](/docs/agents/containerized-sessions/#recipes-and-images)).
- **Tunnels:** ports inside the sandbox that forward to hosts and ports reachable from your helm's machine.
- **GitHub:** **None** or a saved GitHub token from **Settings → Credentials**. When set, Farhelm injects `GH_TOKEN`
  into new agents, terminal tabs, restarts, and managed checkout clones, and configures Git to use that token directly
  for `https://github.com` over HTTPS — even without `gh` installed (still configuring `gh` when present, replacing your
  own Git credential helpers for `github.com` while leaving URL logins and `~/.netrc` first; older supervisors need an
  update first).
- **Agents:** optional API endpoint configuration for Claude Code and Codex.

### Agent API endpoints

Farhelm does not store or forward consumer subscription logins or OAuth tokens for coding agents. If you use a consumer
subscription with Claude Code or Codex, leave that agent set to **None** and sign in directly inside the sandbox (or
carry your own setup in a custom base).

If you route Claude Code or Codex through an API endpoint or gateway, switch the agent to **API endpoint**, enter the
base URL, and optionally choose a saved API endpoint token from **Settings → Credentials**. A Codex API endpoint applies
only to terminal Codex and prevents launching **Codex (Farhelm)**; for Claude Code, Farhelm applies the endpoint after
login shell startup on updated hosts, though Claude Code's own settings can still interfere. If your gateway does not
require a token, leave the token set to **None**: Codex omits the `Authorization` header, while Claude Code sends
`Authorization: Bearer farhelm-tokenless`, which the endpoint must ignore (if your gateway rejects that header, leave
Claude Code set to **None** and configure it in your base image). Farhelm passes the endpoint settings to sessions it
launches and restarts — and for Claude Code, to terminal tabs as well (for Codex, commands you type manually in a
terminal tab use your shell's own Codex configuration).

Avoid mixing Farhelm-managed endpoint credentials with credentials already baked into a custom base for the same agent;
Farhelm does not reconcile the two. If your gateway requires extra HTTP headers beyond a bearer token, leave the agent
set to **None** and configure it in your base image instead.

### Tunnels to your side

Recipe tunnels let processes inside a sandbox reach a service on your helm's machine or local network — for example, a
local API gateway, proxy, or internal service that is not exposed to the internet.

Each tunnel row (up to 32 tunnels per recipe, shown beside **Add tunnel**) takes three values:

- **Inside port:** the port listening on `127.0.0.1` inside the sandbox.
- **Host** and **Port:** the target address and port as seen from your helm's machine.

For example, setting **Inside port** to `8080`, **Host** to `127.0.0.1`, and **Port** to `8080` lets an agent endpoint
URL of `http://127.0.0.1:8080` reach a gateway running on your Mac.

Tunnels are established when Farhelm connects to the sandbox (never baked into snapshots) and stay open only while the
helm is connected. If you edit a recipe's tunnels, existing sandboxes pick up the change the next time they connect.

These recipe tunnels carry traffic from the sandbox back to your side. To open a web server running inside a remote
session in your browser, Cmd-click its localhost link in the session terminal or accept the tunnel option in the
[approval dialog](/docs/using/approve-agent-requests/).

## Build or rebuild a snapshot

Saving a recipe never starts a snapshot build automatically, because builds spin up a temporary Tensorlake sandbox
(`farhelm-build-...`) and bill while they run.

In **Settings → Recipes**, each recipe lists your **Tensorlake** account and each eligible container host separately so
you can see where the recipe is ready (including each container host's image build time and recorded Claude Code and
Codex versions — updated by **Rebuild**, not by re-preparing), what is blocking it elsewhere, and where cleanup is
pending. Create Farhelm's SSH key first if you have not already, then click **Build snapshot** on a
Tensorlake-compatible recipe (or **Rebuild snapshot** once it has one, or **Retry** after a failed or interrupted
build). Starting a temporary builder or preparation sandbox can take several minutes when Tensorlake is busy. You can
also build a missing snapshot directly from the session launcher under **New sandbox**. Farhelm boots a builder sandbox
from your base, verifies the base requirements, installs your Ubuntu packages, Claude Code, Codex, and `gh`, takes a
filesystem snapshot, and terminates the builder.

Editing a recipe's base or packages does not rebuild on its own — the recipe's **Tensorlake** row warns when the
snapshot is out of date, or when the recipe's disk size is now smaller than its built snapshot (the editor shows both
sizes before you save, and **Add host**, the session launcher, and quick-launch shortcuts explain why the recipe cannot
be used until you **Rebuild snapshot** or raise the disk size again). Rebuilding replaces the recorded snapshot only
after the new build completes, then deletes the old recorded snapshot; sandboxes already running from the old snapshot
keep running. When cleaning up a temporary builder or preparation sandbox (whether a build finishes or fails), Farhelm
spares any snapshot that another recipe on this helm uses as its base — once that temporary sandbox is cleaned up,
Farhelm no longer tracks that kept snapshot, so it continues billing in Tensorlake until you delete it there. If a build
fails, the previous snapshot stays in use.

**First-use preparation:** The first time you create a host or launch a sandbox session from a built snapshot, Farhelm
runs a short **Prepare snapshot** step that installs the [supervisor](/docs/how-it-works/the-pieces/) so new sandboxes
boot ready to connect without reinstalling Farhelm every time. That prepared snapshot is reused automatically and only
refreshed when it is more than 24 hours old, after Farhelm updates, or after you rebuild the software snapshot. Your
credentials and tunnels are never written into either snapshot.

## Add a Tensorlake sandbox as a host

If you want a Tensorlake sandbox you keep around across multiple sessions, open **Add host** from the navigation rail
(see [Manage hosts](/docs/using/manage-hosts/)) and select **Tensorlake sandbox**.

Enter a display **Name** for the host in Farhelm (the underlying sandbox in Tensorlake gets a generated
`farhelm-host-...` name) and select a **Recipe** (or click **New recipe…** to create one inline). Click **Continue** to
review which setup work can incur charges, the CPU, memory, and disk limits (which do not cap runtime or total cost),
idle suspension, and who deletes the sandbox, then confirm. Even when confirmations are skipped, **Add host** warns
before generating a missing SSH key. Unlike a sandbox session launch, adding a Tensorlake host automatically builds the
recipe's snapshot first if none exists yet.

Once setup finishes, the sandbox appears in your navigation rail and behaves like any remote host. On Tensorlake's Usage
Credits plan, Tensorlake suspends a Tensorlake sandbox host after 24 hours without a Farhelm connection — for example,
while your Mac is asleep.

## Give each session its own sandbox

A **sandbox session** runs in a Tensorlake sandbox created for that session from a recipe, then removes the sandbox when
you delete its last session.

To start one, click **+** (New session) to open the session launcher (see
[Start a session](/docs/using/start-a-session/)), choose **New sandbox** in the host picker (always listed, and tagged
**needs setup** with an **Open Settings → Tensorlake** button until your API key and SSH key are configured), and pick a
recipe. Sandbox session launches never start a missing snapshot build automatically; if a recipe has no snapshot yet,
click **Build snapshot** (or **Retry**) right beside it in the launcher, or build it in **Settings → Recipes**. When a
launch may need to prepare a recipe's snapshot first (about a minute in a billed temporary sandbox), the launcher notes
that up front, and the progress message at the bottom of the window shows what it is doing and why while preparing. You
can also click **Save as template** in the launcher to save a **New sandbox** setup directly.

Confirm the **Create a sandbox for this session?** prompt (unless **Create Tensorlake sandboxes without asking** is on),
which shows the sandbox's CPU, memory, and disk limits, which setup work can incur charges, idle suspension, and
cleanup. Farhelm creates a named sandbox (`farhelm-sess-...`), starts the supervisor inside it, delivers your recipe's
credentials and tunnels, and launches the agent. If the launch fails before the session is created, Farhelm attempts to
delete that newly created sandbox and its snapshots automatically (if the creation reply is lost and cleanup also fails,
Farhelm warns that the session may have started and tells you to check **Hosts** before deleting or launching again; see
[When a launch fails](/docs/using/start-a-session/#when-a-launch-fails)).

A few things work differently for sandbox sessions than for other hosts:

- **Out of the navigation rail:** A sandbox session's host gets no permanent icon in the navigation rail. Its sessions
  appear under **All**, labeled `<recipe> sandbox`, and in **Hosts** and the sidebar attention list it appears as
  `<recipe> sandbox · <suffix>` unless you set an alias (**Details** still shows the full resource name).
- **Home folder by default:** Unless you use a managed checkout, the session starts in the sandbox's home folder; you
  cannot browse or pick another folder before the sandbox exists.
- **Idle suspension:** While connected, Farhelm automatically suspends idle Tensorlake sandboxes after 30 minutes by
  default (adjustable or off in **Settings → Hosts**). Once your helm disconnects (such as when your Mac sleeps or
  Farhelm quits), Tensorlake's fixed 30-minute idle timeout still suspends the sandbox even if Farhelm's timer is off.
- **Session actions:** **Restart** and **Replace** stay inside the existing sandbox and keep its files. **Clone**,
  pressing **+** (New session) while viewing a sandbox session, recent setups, and
  [launch templates](/docs/using/launch-templates/) targeting a recipe all create a fresh sandbox from the recipe rather
  than copying the old sandbox's disk.
- **YOLO and folder trust:** New sandbox hosts allow YOLO launches without asking (see
  [Confirm a YOLO launch](/docs/using/start-a-session/#confirm-a-yolo-launch)), and sandbox sessions grant folder trust
  automatically for supported agents (unlike standalone Tensorlake sandboxes added with **Add host**, which follow
  **Settings → Agents**; see [Folder trust](/docs/using/start-a-session/#folder-trust)).
- **Agent confinement:** An agent inside a sandbox session can use `farhelm agent` commands only within its own sandbox
  — it cannot list or target other hosts, change templates or hosts, or create another sandbox. An agent on another host
  can request a new sandbox session with `farhelm agent create --recipe <name>`, which always prompts you with an
  [approval dialog](/docs/using/approve-agent-requests/) naming the recipe, its CPUs, memory, and disk, and noting that
  the sandbox bills while running (and may need to prepare a snapshot first using a billed temporary sandbox).

### Managed checkouts

When you [start from a managed checkout](/docs/using/start-a-session/#start-from-a-managed-checkout) in a new sandbox
session, Farhelm clones the GitHub repository into your default checkout folder if one is configured, or into the
sandbox's home folder otherwise. If the recipe selects a named GitHub token, Git uses it automatically for
`https://github.com` HTTPS clones (with or without `gh` installed), so private repositories work without manual
authentication.

Deleting a sandbox session never moves its checkout to the checkout trash. Deleting the sandbox's last session destroys
the sandbox and every file in it permanently; deleting one session when other sessions remain in the same sandbox
discards that session's checkout unless another session still shares it.

## Suspend and resume

Suspending a Tensorlake sandbox freezes its running processes and preserves its files so CPU and memory billing stops
while you are away. Snapshot storage still bills while the sandbox is suspended.

While connected, Farhelm automatically suspends idle Tensorlake sandboxes (both Tensorlake sandbox hosts and sandbox
sessions) after **30 minutes** by default; you can adjust the delay or turn it off under **Auto-suspend idle Tensorlake
sandboxes** in **Settings → Hosts**. Waiting agents count as idle (unless an
[Antigravity (Farhelm)](/docs/agents/antigravity/#antigravity-farhelm) or **Codex (Farhelm)** session has confirmed
background work still running), typing in any terminal (including extra shell tabs) resets the timer, and background or
foreground commands in extra shell tabs do not keep the sandbox awake (they pause until you **Resume**). Once Farhelm
disconnects, Tensorlake's own idle timeout still applies even if Farhelm's timer is off. Farhelm never resumes a sandbox
on its own — if a sandbox suspends while you are away, Farhelm shows it as **Suspended** (with the time and reason when
known) and waits for you to resume it.

To suspend a sandbox:

- For a Tensorlake sandbox host, open **Hosts** and choose **Suspend**.
- For a sandbox session, click **Suspend** in the session toolbar (left of **Stop and suspend**) or choose **Suspend**
  from the session row menu.

If any session on the sandbox is working, or Farhelm cannot verify that every session there is idle, it asks for
confirmation (listing up to five known sessions on the sandbox) before suspending. While suspension is in progress,
**Hosts** shows **Suspending…** until Tensorlake confirms the sandbox is suspended, and Farhelm will not launch a new
session into it until suspension finishes.

:::note[Stop and suspend on sandbox sessions]

For a sandbox session, **Stop and suspend** replaces plain **Stop** in both the session toolbar and the session row menu
so stopping an agent does not leave its sandbox running and billing. It stops the session cleanly before suspending the
sandbox, freezing any other sessions in that sandbox until you **Resume** (if Stop fails, the sandbox stays up). On a
standalone Tensorlake sandbox host, plain **Stop** still ends only the agent and leaves the sandbox running and billing.

:::

To resume a suspended sandbox, click **Resume** in **Hosts**, on the suspended session view, or in the session row menu.
For a Tensorlake sandbox host whose setup has finished, starting or restarting a session on it from the session launcher
also resumes the sandbox and waits for it to reconnect before launching (if setup has not finished yet, launching
refuses and points to **Hosts** to resume and rerun setup). While a sandbox is suspended, **Stop** (or **Stop and
suspend**), **Restart**, and **Replace** are disabled, while **Clone** (which starts a fresh sandbox) and **Delete**
remain available. See [What survives what](/docs/how-it-works/what-survives-what/) for how sessions behave across
disconnects and restarts.

### Track running sandboxes in the sidebar

Whenever one or more Tensorlake sandboxes in your Hosts list are running — or may still be billing because Farhelm
cannot confirm they are suspended — a **Metered hosts** counter appears near the foot of the navigation rail (between
**Notifications** and **Hosts**). It hides itself when the count is zero.

The counter includes both standalone Tensorlake sandbox hosts and sandbox sessions, even when a host has disconnected (a
dropped connection never proves billing stopped). It turns amber when any counted sandbox has an uncertain state, has a
failed deletion, or is connected with zero sessions. Hover the button for a breakdown (including why it is amber, or if
the host list failed to refresh), and click it to jump straight to the first counted sandbox in **Hosts** without
changing your session filter.

This count tracks only sandboxes registered on this helm. It does not include unowned sandboxes in your Tensorlake
account (check [Sandboxes not on this helm](#sandboxes-not-on-this-helm) below) or snapshot storage charges on suspended
sandboxes.

### Suspend, stop, or resume several sessions at once

You can [mark several sessions](/docs/using/session-list/#mark-several-sessions) in the session list to act on their
sandboxes together from the bulk bar or combined context menu, grouped per sandbox:

- **Stop and suspend** stops the marked sessions on each sandbox first and then suspends that sandbox, freezing any
  unmarked sessions on the same sandbox (asking first before stopping a working agent or live shell unless **Skip
  session confirmations** is on). If a Stop fails or leaves cleanup unfinished, that sandbox stays running while other
  sandboxes proceed.
- **Suspend** freezes the marked sessions' sandboxes without stopping their agents.
- **Resume** wakes suspended sandboxes without asking.
- Plain bulk **Stop** skips sandbox sessions (leaving them marked) and sessions whose host details cannot be verified,
  while still stopping sessions on standalone Tensorlake sandbox hosts without suspending them. Marking only sandbox or
  retired sessions hides plain **Stop** altogether, and while the host list cannot be read, bulk **Stop** is disabled
  for all hosts.

See [Acting on several sessions at once](/docs/using/stop-restart-resume/#acting-on-several-sessions-at-once) for how
bulk actions interact with other session types.

## Delete a sandbox

Because Farhelm owns the cloud machine, removing a Tensorlake sandbox host from **Hosts** is labeled **Delete sandbox**
instead of **Remove**. It terminates the sandbox in Tensorlake and deletes its snapshots — except any snapshot that a
recipe on this helm uses as its base (which keeps billing in Tensorlake until you delete it there).

**Delete sandbox** always asks for confirmation naming the sandbox, listing up to five known sessions on it, and warning
that its files and sessions will be gone; **Remove hosts without asking** never skips it. Agents cannot delete a
Tensorlake sandbox host. Farhelm removes the host from your list only after Tensorlake confirms both the sandbox and its
snapshots are deleted. If no saved API key can confirm the deletion (for example, after clearing or replacing your key),
the host stays listed and **Delete sandbox** in **Hosts** offers a second confirmation (**Forget sandbox**) warning that
the sandbox and its snapshots may still exist, continue billing, and hold delivered credentials. After a failed setup
with neither a recorded sandbox ID nor a pending creation request, **Delete sandbox** removes only the local entry (with
or without a key) and warns you to check Tensorlake for leftovers.

### Delete a session in its own sandbox

Deleting a sandbox session always asks for confirmation, even when you skip ordinary session confirmations, because
deleting the sandbox's last session destroys the entire sandbox, all of its files and unpushed changes, and its
snapshots (again sparing any snapshot a recipe on this helm uses as its base).

When the sandbox is connected, Farhelm asks the sandbox's supervisor to delete the session and check whether any other
sessions remain:

- If another session is still running or listed in that sandbox (for example, one spawned by an agent), Farhelm removes
  only the session you chose and leaves the sandbox running.
- If it was the last session, Farhelm blocks any new sessions from starting in that sandbox, then terminates the sandbox
  and deletes its snapshots (sparing any recipe base).

If the sandbox is suspended or unreachable when you delete the session, Farhelm cannot ask its supervisor whether other
sessions exist there. It offers **Delete session and sandbox**, with a warning that it destroys everything in the
sandbox immediately (if the sandbox reconnects while that prompt is open, Farhelm replaces it with a fresh per-session
confirmation), or you can resume the sandbox first so Farhelm can delete only that session. Deleting a session or bulk
Delete never offers to forget an unconfirmed sandbox — it points you to **Delete sandbox** in **Hosts**. If a Delete
runs past 20 seconds, any late failure lands in **Notifications** in the navigation rail; if sandbox cleanup fails
partway through, the sandbox stays visible in **Hosts** with the error and **Retry**, and in the sidebar attention list
under **Delete failed** with the failure reason and **Details** (which opens **Hosts**).

## Sandboxes not on this helm

In **Settings → Tensorlake**, **Sandboxes not on this helm** lists any sandboxes in your Tensorlake account whose names
start with Farhelm's reserved prefixes (`farhelm-host-`, `farhelm-sess-`, `farhelm-build-`, or `farhelm-prepare-`) that
this helm does not own. Sandboxes without those prefixes are never shown here.

Entries appear here when another Farhelm helm shares the same Tensorlake API key (marked **from another helm**), or when
an interrupted build, preparation, or launch left a sandbox behind without a host record. Farhelm never deletes unowned
sandboxes automatically. Click **Refresh** to check your account, and use **Delete** (which shows the sandbox's last
known state, warns if another helm may still be using it, and spares any snapshot used as a recipe base on this helm) on
any leftover you want terminated along with its snapshots. Checking this list occasionally — alongside your Tensorlake
dashboard — helps make sure no leftover sandbox is quietly billing you.

## Where to go next

- Want local isolated environments with no cloud billing? See
  [Containerized sessions](/docs/agents/containerized-sessions/).
- Save a recipe as a reusable shortcut in [Launch templates](/docs/using/launch-templates/).
- Control what agents can request inside and outside sandboxes in
  [Approve agent requests](/docs/using/approve-agent-requests/).
