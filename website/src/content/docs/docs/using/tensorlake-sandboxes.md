---
title: Tensorlake sandboxes
description: Create a cloud host from a recipe, run sessions there, and delete it when you are done.
sidebar:
  order: 6.5
---

:::caution[Experimental]

Tensorlake support is early and experimental. Expect rough edges, and expect it to change between releases. You are
responsible for making sure your sandboxes are not running, and billing you, when you do not want them to.

:::

A Tensorlake sandbox is a Linux machine in your Tensorlake project that Farhelm creates and uses as a host. You choose
its size and software in a saved recipe, then start [sessions](/docs/using/start-a-session/) on it like any other host.
When it is suspended, its processes and sessions stay intact, and you [resume it](#suspend-and-resume) where you left
off.

You can also [give a session its own sandbox](#give-each-session-its-own-sandbox), created when the session starts and
deleted together with the last session in it.

Sandboxes bill while running, including while their agents are idle. Snapshot storage also costs money, including while
a sandbox is suspended; see [Tensorlake pricing](https://www.tensorlake.ai/pricing) for current terms. Building a
recipe's snapshot, and preparing it for new hosts, each use a temporary sandbox that bills too. Closing Farhelm does not
delete your sandboxes.

## Connect your Tensorlake account

Open Settings from the gear at the foot of the [navigation rail](/docs/using/manage-hosts/), the column of icons down
the left edge of the sidebar, and choose **Tensorlake**.

1. Create an API key in the Tensorlake dashboard for the project you want to use. Paste it under **API key** and press
   **Save**, then **Test**. Test checks the saved key by listing the project's sandboxes; save a replacement before
   testing it. **Clear** removes the saved key.
2. Choose **Create SSH key**. Farhelm keeps its own SSH key for these hosts on the machine running your
   [helm](/docs/how-it-works/the-pieces/), the program that brings your hosts' sessions together.
3. Use **Copy** beside the registration command and run it in a terminal on any machine where Tensorlake's `tl` CLI is
   signed in to your account. It has the form `tl sbx ssh keys add --name farhelm-<tag> '<public key>'`; the copied
   command already contains Farhelm's public key. Do this once for this helm.

Farhelm stores the API key **unencrypted on the helm's machine**, in its state directory. It never shows the saved key
again. Farhelm cannot check SSH key registration with an API key; an unregistered key shows up as an error during the
first sandbox setup or snapshot build.

You can also save, test or clear the same API key in Settings → **Credentials**, where it is labelled **Tensorlake API
key**. Both places show whether a key is saved; neither shows its value again.

A [configuration export](/docs/using/settings/#export--import) carries the key only when you check **Include credentials
(unencrypted)**, and then in plain text. Importing a file without credentials clears the key saved on the machine you
import into. Farhelm refuses an import while a sandbox it created still exists or a recipe still has built snapshots or
unfinished work, so delete those first.

## Save named credentials

Settings → **Credentials** has lists for GitHub tokens and API endpoint tokens. Each has a name you choose, fixed once
saved. **Edit** replaces its value while keeping that name. A blank replacement keeps the saved value. If you close
Settings with a value typed but not saved, Settings asks whether to save it first.

**Not encrypted on disk:** Farhelm stores these values in plain text on the machine running the helm. Anyone who can
read its state directory can read them. Farhelm never shows a saved value again.

Recipes select named API endpoint tokens and GitHub tokens as described below, and an SSH host you added selects them in
its own settings ([Choose credentials for an SSH host](/docs/using/manage-hosts/#choose-credentials-for-an-ssh-host)).

Farhelm does not store or send Claude Code or Codex subscription logins. To use a subscription on a host, sign in to
Claude Code or Codex yourself in a terminal there. To set agents up automatically, point them at an
[API endpoint](#agent-api-endpoints), such as a proxy or load balancer reached through a
[tunnel](#tunnels-to-your-side). You are responsible for keeping that use within your provider's terms of service.

## Make a recipe

Choose **New recipe** in Settings → **Recipes**. Recipes are shared by Tensorlake sandboxes and
[Podman container sessions](/docs/agents/containerized-sessions/). A recipe keeps their base, packages, credentials and
tunnels. A [launch template](/docs/using/launch-templates/) keeps choices for starting a session.

Settings → **Tensorlake** keeps the account, SSH key, creation confirmation and sandbox leftovers. **Recipes** holds the
shared recipe catalog.

Give the recipe a name. **CPUs**, **Memory, GB** and **Disk, GB** set the size of Tensorlake sandboxes. Podman
containers use the host account's Podman configuration for resource limits. Tensorlake decides what your plan allows
when the sandbox is created. Names use lowercase letters, digits and hyphens, start with a letter, end with a letter or
digit, and have at most 32 characters. A saved recipe cannot be renamed; create another recipe for a different name.

Under **Software**, choose the base Farhelm builds on:

- **Managed Ubuntu** uses Tensorlake's Ubuntu image with systemd for sandboxes and a pinned Ubuntu image for Podman.
- **Your image** takes an image name from your Tensorlake project and works only for Tensorlake.
- **Your snapshot** takes a snapshot ID from that project and works only for Tensorlake.
- **Container image** takes an image reference and **Container login user** for Podman only.

A recipe's supported destinations and build status appear in the list. An unsupported recipe remains visible in the
launcher with the reason it cannot be used there.

A custom base must run systemd as its init system, allow sudo without a password, be Ubuntu or Debian with apt, and
include bash, curl and git. The build checks these first and names the first missing requirement. A base containing an
existing Farhelm supervisor installation is refused because it would copy another host's identity: when Farhelm prepares
the recipe's snapshot for new hosts, with the reason on the recipe's row, or at host setup. You cannot select a snapshot
Farhelm manages for a recipe: a later rebuild would delete it.

For any base, enter optional **Ubuntu packages**, separated by spaces or newlines. Farhelm builds a Tensorlake snapshot
or a Podman image with those packages, Claude Code and Codex from their official installers. Each environment gets
Farhelm's [supervisor, the program that keeps its sessions running](/docs/how-it-works/the-pieces/).

**Cancel** and **Save** stay at the bottom of the editor while its fields scroll. Saving a recipe does not build a
snapshot or image, or create a host.

Changing the base keeps the previous built snapshot until a successful rebuild replaces it. Hosts already created from
it keep their software.

Recipes saved under the old **Use an existing image or snapshot** choice become custom bases with no built snapshot.
Build one before adding another host, or let adding the host build it. Existing hosts keep working, and **Re-run** setup
on those hosts does not start a snapshot build. Old package recipes keep their built snapshots.

### Agent API endpoints

Under **Agents**, choose **API endpoint** for Claude Code, Codex, or both, then set a base URL and choose a named
endpoint token. Create the token in Settings → **Credentials** first; **None** in the token picker uses the endpoint
without a token. A base URL can point at a [tunnel](#tunnels-to-your-side), such as `http://127.0.0.1:8080`. Farhelm
sends the credentials to each host when it is added or connects, for every base. Recipe changes reach existing hosts at
their next connection or setup.

Replacing a token in Credentials keeps its name, so you do not need to edit the recipes that use it. Changing a base URL
keeps the selected token name. A credential cannot be deleted while a recipe or an
[SSH host](/docs/using/manage-hosts/#choose-credentials-for-an-ssh-host) uses it; choose **None** or another name in
those recipes and hosts first. Replacing a token sends its new value to hosts already using it. Disconnected hosts
receive it when they next connect.

If a host cannot receive a replacement, the save still succeeds and says **Saved; not delivered to** that host, with a
reason. The host stays usable, with an amber mark and the reason in its details. Farhelm tries again at its next
connection or when you replace the credential again.

:::caution[Endpoint tokens after upgrading]

Tokens previously saved inside recipes are removed. Re-enter them in Settings → **Credentials**, then select their names
in the recipes.

:::

Each agent's choice is **None** or **API endpoint**. With **None**, Farhelm sets nothing up for that agent's sign-in: it
uses credentials already set up on the host, such as a login you made there yourself or settings in the base image.

For Claude Code **API endpoint**, a new Farhelm session or terminal on that host gets the recipe's Claude credentials.
Use **Restart** on an existing session to pick up a replacement. Claude started outside a Farhelm terminal uses that
shell's own credentials. Claude settings already in the recipe's base image, such as a base URL in
`~/.claude/settings.json`, take precedence over the recipe, and Claude would then send the recipe's token to that URL;
choose **None** for such an image. On a new host made from a recipe, Claude can go straight to the session once it has
credentials and uses its default config file. Farhelm preserves any first-run choices already set in the image.

For Codex **API endpoint**, Farhelm supplies the endpoint whenever it starts or resumes a Codex session, through the
[temporary profile it writes for each launch](/docs/agents/codex/#the-profile-farhelm-writes). The profile names the
environment variable that holds the token, never the token itself. A trusted project's own `.codex/config.toml` can take
precedence over it, and a custom command that sets `CODEX_HOME` in its own text makes Codex start without it, with no
error ([why](/docs/agents/codex/#the-profile-farhelm-writes)). Use **Restart** to pick up a replacement in a running
session. Typing `codex` in a terminal tab uses that shell's usual Codex settings. A
[custom command](/docs/agents/custom-commands/) that runs Codex gets the endpoint only when it declares Codex as its
agent type. On upgrade, Farhelm removes the old provider selection and bearer it had written to Codex's settings on
hosts where it recorded that delivery. If your base image already sets a token on the `farhelm` provider, Codex can send
it to the recipe's URL even when the recipe's token picker says **None**. To use the image's own configuration, choose
**None** as the Codex mode.

:::caution[Subscription logins after upgrading]

Earlier releases could save Claude Code and Codex subscription logins and send them to hosts. Upgrading removes those
saved logins and switches the affected agents in your recipes to **None**. A Codex login already on a host stays there
until you sign out in Codex on that host.

When a host made from a recipe next connects, Farhelm removes the old Claude Code subscription token from the
credentials it gives new sessions, even if it never recorded sending the token. If Farhelm cannot read a token selected
for Claude Code or Codex, it leaves both agents' credentials in place and warns you in the host's details. New sessions
can still get the old token until the next successful connection.

Older releases also wrote tokens to `~/.claude/settings.json`. Farhelm cleans up those settings only where it recorded
writing them. If cleanup fails, the token can stay there. The host's details show a warning, and Farhelm tries again
when the host reconnects or you replace a token the host uses.

Running agents keep the credentials they started with. After cleanup, use
[**Restart**](/docs/using/stop-restart-resume/) or start a new session.

:::

### Tunnels to your side

Each row under **Tunnels to your side** maps a port inside a sandbox or container to a host and port reachable from the
helm's machine. For example, port `8080` inside → host `127.0.0.1`, port `8080` lets programs there use `127.0.0.1:8080`
to reach a service on the helm's machine. **Anything in that environment, agents included, can use these tunnels.**

Tunnels run while Farhelm is connected to the host and stop when it disconnects or the host is suspended or deleted.
Changes to recipe tunnels reach existing hosts at their next connection. Host details show each mapping and its status;
a failed tunnel makes the host's dot amber and shows the reason while Farhelm retries.

Tunnels use the host's existing connection, including your SSH configuration and **ProxyJump**. They close when the helm
quits or crashes, and within about two minutes when its machine goes silent. These are separate from
[opening a remote localhost link](/docs/using/work-in-a-session/#open-a-remote-localhost-link) in your browser, which
carries traffic in the other direction.

## Build or rebuild a snapshot

In **Settings → Recipes**, each recipe's row shows its Tensorlake snapshot, with **Build snapshot** while it has none
and **Rebuild snapshot** once it has one, and a status line with **Rebuild** for each container host. Build the first
snapshot there, or let adding the first ordinary sandbox host build it. A sandbox session needs that snapshot before
launch. Status shows build progress, age and failure reasons; a failed build offers **Retry**.

New hosts and sandbox sessions start from a second, prepared snapshot with Farhelm already installed. The first one to
need it prepares it, which takes about a minute; the recipe's row says whether it is ready.

**Rebuild snapshot** also picks up fresh packages and agents, or changes to the recipe's base or packages. A Tensorlake
rebuild replaces the old snapshot and deletes it once the new one is ready. Hosts already created from the old snapshot
keep running; their software and size do not change. A failed rebuild keeps the previous snapshot available. Size
changes apply to new hosts, and base or package changes apply to new hosts after a rebuild. If you reduce the disk below
the snapshot's size, rebuild before adding a host.

The recipe's row warns if Farhelm could not delete an old build sandbox or snapshot; the next build or deleting the
recipe retries that cleanup. Deleting a recipe cancels any running build and deletes the snapshots and container images
Farhelm built for it; your own base image or snapshot is kept. It is refused while a host uses the recipe, and container
images still in use must be released first.

## Give each session its own sandbox

A sandbox session runs in a Tensorlake sandbox of its own, created from a recipe when the session starts. The recipe
needs a built Tensorlake snapshot first.

In the [session launcher](/docs/using/start-a-session/#choose-where-it-runs), choose **New sandbox** from the **Host**
menu, then a **Recipe**. **New sandbox** shows once a Tensorlake API key is saved. Each recipe is listed with its CPUs
and memory, and one that cannot start a sandbox yet is unavailable with the reason, such as **No snapshot yet** or a
missing SSH key that you create in Settings → **Tensorlake**. **Folder** is fixed to the sandbox's home directory,
without **Browse** or recent directories; choose **Managed checkout** to clone a repository inside the sandbox instead.
Below **Folder**, once Farhelm's SSH key exists, the launcher shows the command that registers that key with Tensorlake,
with **Copy registration command**, because Farhelm cannot check whether you have run it. The **Agent** and **Command**
tabs both work. Claude Code, Codex, Muse Code, Pi and Antigravity trust the sandbox's workspace by default
([Workspace trust](/docs/using/start-a-session/#workspace-trust)).

**Launch** first asks **Create a sandbox for this session?** under the launcher's buttons. The question names the recipe
with its CPU, memory and disk, says what bills while the sandbox runs and while it is suspended, and links Tensorlake
pricing. **Cancel**, where focus starts, creates nothing and keeps your choices; **Create and launch** creates the
sandbox and starts the session. Changing anything in the launcher withdraws the question, and the next **Launch** asks
again. **Create Tensorlake sandboxes without asking** in Settings → **Tensorlake** skips it. While the sandbox is
created, the launch's progress names each step: preparing the recipe's snapshot when needed, creating the sandbox, and
starting Farhelm in it.

A [launch template](/docs/using/launch-templates/) can choose **New sandbox** and a recipe too. Started with its
[quick-launch or number key](/docs/using/launch-templates/#quick-launch), it opens the launcher on the same question,
unless that setting skips it. **Save as template** is not offered for a new sandbox. **Clone** of a sandbox session
opens the launcher on **New sandbox** with the source's recipe, for a fresh sandbox with **Folder** at its home
directory, or a fresh managed checkout of the same repository inside when the source was in one; nothing from the source
sandbox's files comes along. If that recipe has been deleted since, it stays chosen and shows as unavailable, so you
pick another before launching. Opening **+** (New session) while a sandbox session is open preselects its recipe the
same way; a quick launch keeps its template's choices instead. You can also pick an earlier sandbox launch from the
launcher's [recent setups](/docs/using/start-a-session/#launch-a-setup-you-used-before).

An agent starts a sandbox session with `farhelm agent create --recipe <name>`, and Farhelm shows a card for it every
time ([New sandboxes and containers](/docs/using/approve-agent-requests/#new-sandboxes-and-containers)). If you type the
command in a session's terminal yourself, it asks the same way. The session starts in the sandbox's home directory, or
with `--gh` in a fresh [managed checkout](/docs/using/start-a-session/#start-from-a-managed-checkout) there.

**Restart** and **Replace** keep the existing sandbox and its files. **Suspend** freezes the entire sandbox with its
processes intact; **Resume** continues them. **Stop** ends the agent and its terminal tabs while the sandbox keeps
running and billing. **Stop and suspend** does both. A session sandbox uses a 30-minute idle timeout after its
connection from Farhelm ends. (On Tensorlake's Usage Credits plan, an ordinary host sandbox instead suspends after 24
hours without a connection from Farhelm.)

These sandboxes appear in **Hosts** and the sidebar's update and problem notices, without permanent navigation rail
icons. A sandbox left by interrupted setup or failed cleanup stays listed there. Agents in sandbox sessions can ask
Farhelm to act only within their own sandbox
([Agents in sandboxes and containers](/docs/using/approve-agent-requests/#agents-in-sandboxes-and-containers)). An agent
there that deletes another session removes only that session, never the sandbox.

### Delete a session in its own sandbox

**Delete** always asks first, because the sandbox may go with the session. Its confirmation says both outcomes: the
session and its checkout are deleted, and if it is the last session in the sandbox, the sandbox, every process and file
in it and its snapshots are deleted too. Unless another session still uses it, the checkout is deleted for good; it does
not go to the [checkout trash](/docs/using/session-list/#managed-checkout-trash). If other sessions are still there, for
example ones an agent started or one a failed Replace left behind, the sandbox stays and Farhelm tells you how many
("The sandbox stays: 2 other sessions are in it"). A failed Replace itself preserves the sandbox; its error identifies
the machine to recover work from.

Delete checks with the Farhelm running inside the sandbox, the only place that knows every session in it. When that
check cannot happen, because the sandbox is suspended or unreachable or its Farhelm needs an update, or it gets no
answer, Delete offers **Delete session and sandbox** instead. Its confirmation warns that every session, process, file,
checkout, unpushed change and snapshot in the sandbox will be removed, including sessions Farhelm does not list. To
delete just the one session, [resume](#suspend-and-resume) or update the sandbox first.

While Farhelm deletes a sandbox, **Hosts** and the sidebar show it as **Deleting…**, and its sessions' actions are
unavailable. If that fails after its last session was deleted, it shows **Deleting failed** with the reason, and
**Retry** deletes it again.

Deleting several [marked sessions](/docs/using/stop-restart-resume/#stop-or-delete) works the same way, one session at a
time. The confirmation says which marked sessions are in a sandbox Farhelm cannot check with, and those take their whole
sandbox with them. **Delete sandbox** in **Hosts** always deletes the whole sandbox
([Delete a sandbox](#delete-a-sandbox)).

## Add a sandbox host

Open **Add host** and choose **Tensorlake sandbox**. Enter a **Name**, which is how Farhelm shows the host, and choose a
**Recipe**. **New recipe…** opens the same editor inside this dialog, with **Cancel** and **Save** in its footer. Choose
**Save** to save the recipe and return to the host form. Recipes that only work for containers are listed as
unavailable, with the reason. The selected recipe's summary shows its size, base, packages and tunnels. Farhelm
generates the sandbox's name; **Name** is the name you see on the host and its sessions.

Choose **Continue**, review the size and numbered setup steps, then **Create sandbox**. **Back** lets you change the
name or recipe before creating anything. The confirmation groups billing, the pricing link and the 24-hour idle limit
together. **Create Tensorlake sandboxes without asking** in Settings → **Tensorlake** skips this question; it starts
off. **Set up new hosts without asking** under Hosts does not skip it.

The host appears in **Hosts** as soon as setup starts, with progress for the snapshot build and **Prepare snapshot**
when needed, sandbox creation, and connecting to Farhelm, which starts when the sandbox boots. If setup fails, its
details show why; **Re-run** continues setup on the same sandbox. Use [Delete sandbox](#delete-a-sandbox) if you do not
want to keep it.

New Tensorlake hosts have **Start YOLO sessions without asking** on. This skips Farhelm's
[YOLO confirmation](/docs/using/start-a-session/#confirm-a-yolo-launch); you still choose the session's permission mode
in the launcher. Turn the host setting off if you want that question. The other host permissions start off.

### Managed checkouts

[Managed checkouts](/docs/using/start-a-session/#start-from-a-managed-checkout) of private GitHub repositories can use a
named token from Settings → **Credentials**. Select it under **GitHub** in the host's recipe. New agents, terminal tabs
and restarted agents receive it as `GH_TOKEN`, including the Git clone that prepares a fresh checkout.

Farhelm-built snapshots include GitHub's `gh` command and Farhelm sets up its Git helper on the host. Hosts created from
old reused images, or older snapshots without `gh`, need it installed for private GitHub checkouts over HTTPS. If it is
missing, the host stays usable and its details say private clones need gh. Older hosts also need **Update** before their
Farhelm can deliver the token.

Replacing the token in Credentials sends it to connected hosts; other hosts receive it when they next connect. Recipe
selection changes wait for the next connection or setup. Existing programs keep their environment. Selecting **None**
removes Farhelm's token file, leaving any Git authentication you configured yourself. Public repositories need no token.

## Suspend and resume

Suspending keeps a sandbox's processes, files and sessions intact, and stops its CPU and memory billing; snapshot
storage still bills. To suspend a sandbox host, choose **Suspend** in its `⋯` menu in **Hosts**. Farhelm checks the
host's sessions first and suspends at once only when none of them is working, shells included. Otherwise, or when it
cannot check them, it asks first, with focus on **Cancel**, because suspending freezes anything still at work until you
resume the host. While a session launch on the host is in progress, its **Suspend** and **Resume** are unavailable. The
host shows **Suspending…** while Tensorlake suspends it, then **Suspended**.

A suspended host has **Resume** on its row in **Hosts** and in its menu, and an open session on it offers **Resume
host**. Resume does not ask. Farhelm shows **Resuming…**, then **Connecting** until it can reach the host again, and the
open session's terminal reconnects as soon as the host is back.

A [sandbox session](#give-each-session-its-own-sandbox) has its own **Suspend** and **Resume** in its menu too, which
act on the whole sandbox, and the same **Suspend** and **Resume** in **Hosts** work on its sandbox.

On Tensorlake's Usage Credits plan, Tensorlake suspends a sandbox after 24 hours without a connection from Farhelm, for
example while the helm's machine is asleep. An idle agent while Farhelm stays connected does not start that countdown.
Farhelm does not suspend idle hosts itself or resume them without a user action. After Farhelm disconnects, configured
tunnels leave no separate connection keeping the sandbox awake.

Starting a session on a suspended host resumes it first;
[Start a session](/docs/using/start-a-session/#when-a-launch-fails) says what the launcher shows meanwhile.

## Delete a sandbox

**Delete sandbox** in the host's menu permanently deletes the sandbox, its files, sessions and snapshots taken from it.
It always asks for confirmation, even with **Remove hosts without asking** on. There is no **Uninstall** or forget-only
option for these hosts. Keep any work you need elsewhere before deleting. The recipe and its prepared snapshot remain
available for another host.

While Farhelm deletes it, the host shows **Deleting…**. If deletion fails, the host stays listed with the reason; choose
**Delete sandbox** again to finish. A saved API key is needed to delete it. Agents cannot delete Tensorlake hosts.

### Sandboxes not on this helm

Settings → **Tensorlake** lists **Sandboxes not on this helm** alongside the account settings. The recipe catalog is
under **Recipes**. These Farhelm-created sandboxes have no host, snapshot build or preparation on this helm. They can
remain after interrupted setup, lost helm state, or creation by another helm; the latter are marked **from another
helm**. Sandboxes you created outside Farhelm do not appear, unless their names start with `farhelm-host-`,
`farhelm-sess-`, `farhelm-build-` or `farhelm-prepare-`: Farhelm treats any sandbox named that way as its own.

Nothing is deleted automatically. Check the name and state before choosing **Delete**: confirmation deletes that
sandbox's files, sessions and snapshots too. Failed cleanup stays visible with **Retry cleanup**. **Refresh** beside the
heading checks the list again, shows **Checking…** while it runs, and says **None found** with the time checked when the
list is empty. The section stays visible with a saved API key, so an empty result still confirms the check.

Next: [Start a session](/docs/using/start-a-session/), or [Manage hosts](/docs/using/manage-hosts/) for host settings
and updates.
