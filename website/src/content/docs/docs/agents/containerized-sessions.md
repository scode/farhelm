---
title: Container sessions
description: Run a session inside its own rootless Podman container on a Linux remote host.
sidebar:
  order: 61
---

A container session runs inside its own rootless Podman container on one of your Linux
[remote hosts](/docs/using/manage-hosts/). Farhelm creates the container from a recipe when you launch the session,
boots systemd and a [supervisor](/docs/how-it-works/the-pieces/) inside it, and removes the container when you delete
its last session. It gives you the same isolated, per-session workflow as a
[Tensorlake sandbox](/docs/using/tensorlake-sandboxes/), running on a Linux machine you already own.

:::caution[Experimental]

Container sessions are experimental. They run inside rootless Podman on a Linux remote host. Docker and macOS container
hosts are not supported.

:::

## Container host requirements

There is no separate **Add host → Podman** step or per-host toggle. Any Linux remote host you have added to Farhelm can
act as a container host once it has:

- Rootless Podman 4.9.3 or later
- cgroup v2 with the systemd cgroup manager
- A working `systemd-run --user` session
- `sha256sum` and `tr`

A sandbox or another container cannot itself host containers.

Farhelm checks your Linux remote hosts in the background whenever you open the session launcher. You can also inspect
every container host's status and run a fresh check with **Refresh** under **Settings → Containers** (see
[Settings](/docs/using/settings/)). If a host cannot run new containers, both the session launcher and **Settings →
Containers** tell you why; existing containers on that host keep running and stay reachable. If a usable host's account
does not have `systemd` lingering enabled, containers and sessions may end when the account's last login closes
(including when closing Farhelm ends its SSH connection) — both the session launcher and **Settings → Containers** warn
about this and offer a **Keep sessions running** button to turn lingering on for that account (or show the
administrator's `sudo loginctl enable-linger` command if refused).

While containers or built recipe images still exist on a container host:

- **Address changes**: you can edit the SSH destination in **Host settings** only when Farhelm confirms the new address
  reaches the same machine and account (asking for SSH sign-in right under the Destination field if needed). Toggling
  **Tailscale host** remains blocked.
- **Uninstall**: Farhelm refuses **Uninstall** before changing anything on the host until those containers and images
  are cleaned up.
- **Remove and Forget**: **Remove** refuses while the machine is reachable so Farhelm does not lose its path to clean
  up. If the machine is gone, unreachable, or cannot be confirmed, **Remove** offers **Forget this host** (confirming
  **Forget host**, which always asks even with **Remove hosts without asking** on) to drop Farhelm's records without
  touching anything left on that machine — including delivered credentials. (If a container host with no recorded
  machine identity still answers over SSH before disconnecting or timing out, Farhelm withholds **Forget this host** so
  you can fix SSH and clean up its containers and images instead.)

## Recipes and images

Container sessions share the same recipe catalog under **Settings → Recipes** as
[Tensorlake sandboxes](/docs/using/tensorlake-sandboxes/#make-a-recipe). Each recipe defines the base software, optional
Ubuntu packages, agent credentials, optional GitHub token, and outbound tunnels:

- **Base image:** choose **Managed Ubuntu** (which works for both Tensorlake sandboxes and containers) or a custom
  **container image** with a login user (containers only). A custom base must already contain the configured **Container
  login user**, run systemd as init, allow passwordless `sudo`, be Ubuntu or Debian with `apt`, and include `bash`,
  `curl`, and `git`. You cannot use an image Farhelm built (or one built on top of one) as a base, Tensorlake image and
  snapshot bases cannot run in containers, and container-only recipes do not ask for a sandbox size.
- **Credentials and tunnels:** any [named credentials](/docs/using/tensorlake-sandboxes/#save-named-credentials) and
  [outbound tunnels](/docs/using/tensorlake-sandboxes/#tunnels-to-your-side) selected in the recipe are delivered when
  each container connects, never baked into the built image.

Farhelm keeps built images per recipe and container host. Unlike Tensorlake (where you build a snapshot manually first),
launching a container session for a recipe builds any missing image on that container host automatically during the
first launch. **Settings → Recipes** lists your Tensorlake account and each eligible container host separately under
each recipe so you can see where the recipe is ready, when each container host's software image was built and which
Claude Code and Codex versions were recorded then, what is blocking it, and where cleanup is pending. Farhelm's prepared
supervisor layer on top of the built software image refreshes automatically after 24 hours or after a Farhelm version
change, leaving the installed agents alone; click **Rebuild** for that host to update Claude Code, Codex, and the
recipe's packages. Editing a recipe's base image or packages does not auto-rebuild on launch — while the updated base
can still run in a container, **Settings → Recipes** and the session launcher warn that the recipe changed since the
image was built, and new containers keep using the old image until you click **Rebuild** for that host (switching a
recipe to a Tensorlake-only base immediately marks it incompatible in **New container** instead). If a Podman check,
build, or preparation step fails, Farhelm names the step that failed beside the error output, and the previous working
image stays in use. Superseded images Farhelm built are cleaned up once no container uses them; your own base images are
never deleted.

## Starting a container session

Open the [session launcher](/docs/using/start-a-session/) with **+** (New session), select **New container** in the host
menu, and pick a **Recipe** and a **Container host**. You can also click **Save as template** in the launcher to save a
**New container** setup directly.

From there you can either start from a [managed checkout](/docs/using/start-a-session/#start-from-a-managed-checkout)
(cloned inside the container, using your default checkout folder if configured or the container's home folder otherwise)
or start directly in the container's home folder. Because the container does not exist until launch, folder browsing and
recent folders are not offered.

Recent setups remember your recipe, container host, agent, and repository choice even after a container is deleted.
Applying one later creates a fresh container from that recipe.

## Working inside the container

Once started, a container session works like any other session. Terminal tabs, attachments, file links, downloads, and
status tracking all talk to the supervisor inside the container. Opening a
[remote localhost link](/docs/using/work-in-a-session/#open-a-remote-localhost-link) tunnels to loopback inside the
container itself, not to the container host.

In the session list, container sessions show `<recipe> container on <host>` with a container icon. The container also
appears in **Hosts** and the sidebar attention list as `<recipe> container on <host> · <suffix>` unless you set an alias
(**Details** shows the full resource name), without taking a permanent icon on the navigation rail. While a container is
**Stopped** or **Suspended**, **Hosts** hides **Update** and setup/update retries until the container starts again.

Session actions follow the container's lifecycle:

- **Restart** and **Replace** stay inside the existing container and keep its files.
- **Clone** creates a brand-new container from the same recipe on the same container host, carrying over your launch and
  repository choices rather than copying the old container's disk.

Agents running inside a container session can only use the Farhelm CLI within their own container; see
[Agents in sandboxes and containers](/docs/using/approve-agent-requests/#agents-in-sandboxes-and-containers). An agent
on another host can ask to launch a new container session, which always prompts with an
[approval dialog](/docs/using/approve-agent-requests/#new-sandboxes-and-containers).

## Stopping and deleting

Because a container has its own running processes and filesystem, stopping, suspending, and deleting do distinct things:

- **Stop** ends the selected agent and its terminal tabs, leaving the container itself running.
- **Suspend** freezes the whole container with rootless Podman pause. Its processes stop using CPU while staying in
  memory on the container host. **Stop and suspend** stops the agent cleanly first and then freezes the container.
  **Resume** unpauses it and picks up right where those processes left off. Both actions apply to the whole container,
  including any other sessions inside it; **Hosts** and suspended sessions show when and why a container was suspended
  when known. Unlike Tensorlake sandboxes, Farhelm never auto-suspends idle Podman containers. Marking several sessions
  in the [session list](/docs/using/session-list/#mark-several-sessions) also lets you **Stop**, **Stop and suspend**,
  **Suspend**, or **Resume** containers together.
- **Container host reboots and unexpected stops:** if the container host reboots (which also stops paused processes
  while keeping saved files), or something stops or out-of-memory kills the container outside Farhelm, the container
  keeps its files and shows as **Stopped** (not **Suspended**). As soon as Podman on that container host answers —
  without waiting for Farhelm's supervisor on the container host to reconnect — Farhelm tries once to start the
  container automatically; you can also start it manually with **Resume** or by launching on it. After it comes back,
  sessions that were running come back **exited** (if the container stopped on the same boot) or **interrupted** (if the
  container host rebooted), and you can use **Restart** to resume their conversations. Agents never restart on their
  own. See [What survives what](/docs/how-it-works/what-survives-what/) for what else survives restarts and reboots.
- **Delete:** deleting a container session always asks for confirmation, even if you turned on skipping session
  confirmations. If other sessions remain in the container, only the chosen session is removed and the container stays.
  If it is the container's last session, Farhelm deletes the whole container along with all its checkouts, files, and
  unpushed work — nothing moves to the checkout trash. When the container is paused or unreachable, Farhelm offers a
  whole-container delete with a warning that everything inside (including unlisted sessions) will be destroyed (if the
  container reconnects while that prompt is open, Farhelm replaces it with a fresh per-session confirmation). Late
  whole-container delete failures on an unsealed container report in **Notifications** in the navigation rail. You can
  also remove the whole container directly from **Hosts** with **Delete container** (which lists known sessions on the
  container before you confirm).

If a container launch is interrupted or a cleanup fails, Farhelm leaves the container discoverable rather than deleting
anything silently. Failed deletions show **Delete failed** with the reason and **Details** in the sidebar attention
list, and you can open **Settings → Containers** (**Containers not on this helm**, where each leftover row — and its
**Delete** confirmation — shows the container host, recipe, purpose, last known state, and creation time, with a
tailored prompt for temporary image helpers that hold no sessions or checkouts, and any hosts not asked listed under
**Not checked**) or **Hosts** to delete leftovers explicitly.

## Proxies and containment

Farhelm does not bind-mount your container host's folders, home folder, checkouts, or its own host state into a
container session. Everything the agent touches lives inside the container's own rootless Podman filesystem.

Rootless Podman is the containment boundary. Containers can still reach the internet, your LAN, your tailnet, and cloud
metadata endpoints, and Farhelm imposes no network policy or CPU and memory limits beyond whatever Podman configuration
is set on the container host. See the [security model](/docs/how-it-works/security-model/) for how Farhelm treats
isolation across hosts, sandboxes, and containers.

Each new container inherits proxy environment variables from the container host's systemd user manager at creation time,
and those apply to every session started inside it. Changing proxy settings on the container host affects only
containers created afterwards. Images Farhelm builds for a recipe do not carry the building host's proxy settings.

## Earlier containerized sessions

Earlier versions of Farhelm supported a different containerized session mode that ran the supervisor outside the
container and bind-mounted a host folder. That model has been retired. You cannot create new sessions with it or open
terminals on old ones; any remaining sessions from that model support **Delete** only, and old templates or recent
setups that reference it will ask you to remove the retired setting before use.

## Next steps

- Set up shared recipes, named credentials, and outbound tunnels on
  [Tensorlake sandboxes](/docs/using/tensorlake-sandboxes/).
- See how agent CLI permissions work in containers on
  [Approve what agents do](/docs/using/approve-agent-requests/#agents-in-sandboxes-and-containers).
