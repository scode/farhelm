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
   in **Settings → Credentials**). Click **Test** to verify Farhelm can list sandboxes in your project; **Clear**
   removes the key. The [helm](/docs/how-it-works/the-pieces/) stores the key unencrypted in its state folder and never
   displays it back in Settings, though it can be included in an opt-in
   [Settings export](/docs/using/settings/#export--import).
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
with — **Restart** a session or open a new tab to pick up a replacement. You cannot delete a credential while any recipe
or SSH host still references it. Removing a credential from Farhelm cleans up delivered files best-effort at the next
opportunity, so if a token leaks, revoke it with the provider as well.

## Make a recipe

Recipes live in **Settings → Recipes** and describe the environment Farhelm builds for Tensorlake sandboxes (and, for
compatible bases, [container sessions](/docs/agents/containerized-sessions/) on a container host). You can also click
**New recipe…** directly inside the **Add host** dialog when adding a Tensorlake sandbox.

A recipe name uses lowercase letters, digits, and hyphens (up to 32 characters, starting with a letter and not ending
with a hyphen) and cannot be renamed later; to rename one, create a new recipe. You cannot delete a recipe while a host
still uses it.

Each recipe holds:

- **Size (Tensorlake sandboxes only):** whole-number CPUs, memory (GB), and disk (GB). Changing size affects only
  sandboxes created afterwards.
- **Software:** a base plus optional Ubuntu `apt` packages (one per line). When Farhelm builds a snapshot, it installs
  your listed packages along with Claude Code, Codex (using their official installers), and the `gh` CLI.
  - **Managed Ubuntu** works on both Tensorlake sandboxes and Podman container hosts.
  - **Your image** and **Your snapshot** are Tensorlake-only and point to an existing image name or snapshot ID in your
    Tensorlake project. A custom base must boot `systemd` as init, allow passwordless `sudo`, be Ubuntu or Debian with
    `apt`, and include `bash`, `curl`, and `git`; the build checks these first and stops on the first missing
    requirement. You cannot select a snapshot that Farhelm itself built for a recipe as a base, because Farhelm deletes
    old recipe snapshots when rebuilding.
  - **Container image** is for Podman container hosts only and cannot run on Tensorlake.
- **Tunnels:** ports inside the sandbox that forward to hosts and ports reachable from your helm's machine.
- **GitHub:** **None** or a saved GitHub token from **Settings → Credentials**. When set, Farhelm injects `GH_TOKEN`
  into new agents, terminal tabs, restarts, and managed checkout clones, and configures `gh` as Git's credential helper
  for `github.com` in the sandbox so private HTTPS clones work without extra setup.
- **Agents:** optional API endpoint configuration for Claude Code and Codex.

### Agent API endpoints

Farhelm does not store or forward consumer subscription logins or OAuth tokens for coding agents. If you use a consumer
subscription with Claude Code or Codex, leave that agent set to **None** and sign in directly inside the sandbox (or
carry your own setup in a custom base).

If you route Claude Code or Codex through an API endpoint or gateway, switch the agent to **API endpoint**, enter the
base URL, and optionally choose a saved API endpoint token from **Settings → Credentials** (leave the token set to
**None** if your gateway does not require one). Farhelm passes the endpoint settings to sessions it launches and
restarts — and for Claude Code, to terminal tabs as well (for Codex, commands you type manually in a terminal tab use
your shell's own Codex configuration).

Avoid mixing Farhelm-managed endpoint credentials with credentials already baked into a custom base for the same agent;
Farhelm does not reconcile the two. If your gateway requires extra HTTP headers beyond a bearer token, leave the agent
set to **None** and configure it in your base image instead.

### Tunnels to your side

Recipe tunnels let processes inside a sandbox reach a service on your helm's machine or local network — for example, a
local API gateway, proxy, or internal service that is not exposed to the internet.

Each tunnel row takes three values:

- **Sandbox port:** the port listening on `127.0.0.1` inside the sandbox.
- **Host** and **Port:** the target address and port as seen from your helm's machine.

For example, setting **Sandbox port** to `8080`, **Host** to `127.0.0.1`, and **Port** to `8080` lets an agent endpoint
URL of `http://127.0.0.1:8080` reach a gateway running on your Mac.

Tunnels are established when Farhelm connects to the sandbox (never baked into snapshots) and stay open only while the
helm is connected. If you edit a recipe's tunnels, existing sandboxes pick up the change the next time they connect.

These recipe tunnels carry traffic from the sandbox back to your side. To open a web server running inside a remote
session in your browser, Cmd-click its localhost link in the session terminal or accept the tunnel option in the
[approval dialog](/docs/using/approve-agent-requests/).

## Build or rebuild a snapshot

Saving a recipe never starts a snapshot build automatically, because builds spin up a temporary Tensorlake sandbox
(`farhelm-build-...`) and bill while they run.

In **Settings → Recipes**, click **Build snapshot** on a Tensorlake-compatible recipe (or **Rebuild snapshot** once it
has one, or **Retry** after a failed or interrupted build). Farhelm boots a builder sandbox from your base, verifies the
base requirements, installs your Ubuntu packages, Claude Code, Codex, and `gh`, takes a filesystem snapshot, and
terminates the builder.

Editing a recipe's base or packages does not rebuild on its own — the recipe row warns when the snapshot is out of date,
or when the recipe's disk size is now smaller than the built snapshot (which prevents new sandboxes from starting).
Rebuilding replaces the recorded snapshot only after the new build completes, then deletes the old snapshot; sandboxes
already running from the old snapshot keep running. If a build fails, the previous snapshot stays in use and Farhelm
cleans up the builder.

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
review the size, setup steps, and billing notice, then confirm. Unlike a sandbox session launch, adding a Tensorlake
host automatically builds the recipe's snapshot first if none exists yet.

Once setup finishes, the sandbox appears in your navigation rail and behaves like any remote host. On Tensorlake's Usage
Credits plan, Tensorlake suspends a Tensorlake sandbox host after 24 hours without a Farhelm connection — for example,
while your Mac is asleep.

## Give each session its own sandbox

A **sandbox session** runs in a Tensorlake sandbox created for that session from a recipe, then removes the sandbox when
you delete its last session.

To start one, click **+** (New session) to open the session launcher (see
[Start a session](/docs/using/start-a-session/)), choose **New sandbox** in the host picker, and pick a recipe. The
recipe must already have a built snapshot — sandbox session launches never start a missing snapshot build, so build it
first in **Settings → Recipes**.

Confirm the **Create a sandbox for this session?** prompt (unless **Create Tensorlake sandboxes without asking** is on).
Farhelm creates a named sandbox (`farhelm-sess-...`), starts the supervisor inside it, delivers your recipe's
credentials and tunnels, and launches the agent. If the launch fails before the session is created, Farhelm attempts to
delete that newly created sandbox and its snapshots automatically (see
[When a launch fails](/docs/using/start-a-session/#when-a-launch-fails)).

A few things work differently for sandbox sessions than for other hosts:

- **Out of the navigation rail:** A sandbox session's host gets no permanent icon in the navigation rail. Its sessions
  appear under **All**, labeled `<recipe> sandbox`, and you can inspect diagnostics or run updates from **Hosts**.
- **Home folder by default:** Unless you use a managed checkout, the session starts in the sandbox's home folder; you
  cannot browse or pick another folder before the sandbox exists.
- **30-minute idle timeout:** Sandbox sessions always use a fixed 30-minute Tensorlake idle timeout. An active
  connection from your helm counts as activity, so the timer runs once the helm disconnects (such as when your Mac
  sleeps or Farhelm quits).
- **Session actions:** **Restart** and **Replace** stay inside the existing sandbox and keep its files. **Clone**,
  pressing **+** (New session) while viewing a sandbox session, recent setups, and
  [launch templates](/docs/using/launch-templates/) targeting a recipe all create a fresh sandbox from the recipe rather
  than copying the old sandbox's disk.
- **YOLO and workspace trust:** New sandbox hosts allow YOLO launches without asking (see
  [Confirm a YOLO launch](/docs/using/start-a-session/#confirm-a-yolo-launch)), and setup seeds Claude Code's workspace
  trust for the sandbox home folder (see [Workspace trust](/docs/using/start-a-session/#workspace-trust)).
- **Agent confinement:** An agent inside a sandbox session can use `farhelm agent` commands only within its own sandbox
  — it cannot list or target other hosts, change templates or hosts, or create another sandbox. An agent on another host
  can request a new sandbox session with `farhelm agent create --recipe <name>`, which always prompts you with an
  [approval dialog](/docs/using/approve-agent-requests/) naming the recipe and noting that the sandbox bills while
  running.

### Managed checkouts

When you [start from a managed checkout](/docs/using/start-a-session/#start-from-a-managed-checkout) in a new sandbox
session, Farhelm clones the GitHub repository into your default checkout folder if one is configured, or into the
sandbox's home folder otherwise. If the recipe selects a named GitHub token, `GH_TOKEN` and `gh`'s Git credential helper
are ready before the clone runs, so private repositories work without manual authentication.

Deleting a sandbox session never moves its checkout to the checkout trash. Deleting the sandbox's last session destroys
the sandbox and every file in it permanently; deleting one session when other sessions remain in the same sandbox
discards that session's checkout unless another session still shares it.

## Suspend and resume

Suspending a Tensorlake sandbox freezes its running processes and preserves its files so CPU and memory billing stops
while you are away. Snapshot storage still bills while the sandbox is suspended.

Farhelm never suspends a sandbox automatically and never resumes one on its own — if Tensorlake's idle timeout suspends
a sandbox while your Mac is asleep, Farhelm shows it as **Suspended** when you come back and waits for you to resume it.

To suspend a sandbox:

- For a Tensorlake sandbox host, open **Hosts** and choose **Suspend**.
- For a sandbox session, click **Suspend** in the session toolbar (left of **Stop**) or choose **Suspend** from the
  session row menu.

If any session on the sandbox is working, or Farhelm cannot verify that every session there is idle, it asks for
confirmation before suspending.

:::note[Stop does not stop billing]

Plain **Stop** ends the agent and its terminal tabs, but leaves the sandbox running and billing. In a sandbox session,
**Stop**'s confirmation offers **Stop and suspend**, and the session row menu always offers **Stop and suspend** (even
when ordinary session confirmations are skipped). It waits for the session to stop cleanly before suspending the
sandbox.

:::

To resume a suspended sandbox, click **Resume** in **Hosts**, on the suspended session view, or in the session row menu.
For a Tensorlake sandbox host, starting or restarting a session on it from the session launcher also resumes the sandbox
and waits for it to reconnect before launching. While a sandbox is suspended, **Stop**, **Restart**, and **Replace** are
disabled, while **Clone** (which starts a fresh sandbox) and **Delete** remain available. See
[What survives what](/docs/how-it-works/what-survives-what/) for how sessions behave across disconnects and restarts.

## Delete a sandbox

Because Farhelm owns the cloud machine, removing a Tensorlake sandbox host from **Hosts** is labeled **Delete sandbox**
instead of **Remove**. It terminates the sandbox in Tensorlake and deletes all of its snapshots so suspend snapshots do
not continue billing.

**Delete sandbox** always asks for confirmation naming the sandbox and warning that its files and sessions will be gone;
**Remove hosts without asking** never skips it. Agents cannot delete a Tensorlake sandbox host. Farhelm removes the host
from your list only after Tensorlake confirms both the sandbox and its snapshots are deleted — if Tensorlake refuses or
no API key is saved, the host stays listed with the reason so you can retry.

### Delete a session in its own sandbox

Deleting a sandbox session always asks for confirmation, even when you skip ordinary session confirmations, because
deleting the sandbox's last session destroys the entire sandbox, all of its files and unpushed changes, and its
snapshots.

When the sandbox is connected, Farhelm asks the sandbox's supervisor to delete the session and check whether any other
sessions remain:

- If another session is still running or listed in that sandbox (for example, one spawned by an agent), Farhelm removes
  only the session you chose and leaves the sandbox running.
- If it was the last session, Farhelm blocks any new sessions from starting in that sandbox, then terminates the sandbox
  and deletes its snapshots.

If the sandbox is suspended or unreachable when you delete the session, Farhelm cannot ask its supervisor whether other
sessions exist there. It offers **Delete session and sandbox**, with a warning that it destroys everything in the
sandbox immediately, or you can resume the sandbox first so Farhelm can delete only that session. If sandbox cleanup
fails partway through, the sandbox stays visible in **Hosts** and the sidebar attention area with the error and
**Retry**.

## Sandboxes not on this helm

In **Settings → Tensorlake**, **Sandboxes not on this helm** lists any sandboxes in your Tensorlake account whose names
start with Farhelm's reserved prefixes (`farhelm-host-`, `farhelm-sess-`, `farhelm-build-`, or `farhelm-prepare-`) that
this helm does not own. Sandboxes without those prefixes are never shown here.

Entries appear here when another Farhelm helm shares the same Tensorlake API key (marked **from another helm**), or when
an interrupted build, preparation, or launch left a sandbox behind without a host record. Farhelm never deletes unowned
sandboxes automatically. Click **Refresh** to check your account, and use **Delete** (which asks for confirmation) on
any leftover you want terminated along with its snapshots. Checking this list occasionally — alongside your Tensorlake
dashboard — helps make sure no leftover sandbox is quietly billing you.

## Where to go next

- Want local isolated environments with no cloud billing? See
  [Containerized sessions](/docs/agents/containerized-sessions/).
- Save a recipe as a reusable shortcut in [Launch templates](/docs/using/launch-templates/).
- Control what agents can request inside and outside sandboxes in
  [Approve agent requests](/docs/using/approve-agent-requests/).
