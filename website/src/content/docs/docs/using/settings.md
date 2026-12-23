---
title: Settings
description: Search and change Farhelm's shared settings, see what each section controls, and export or import your configuration.
sidebar:
  order: 8.5
---

Click the gear at the foot of the [navigation rail](/docs/using/manage-hosts/) to open **Settings**. It opens on
**Sessions** with focus on the first switch.

Almost every setting here belongs to your [helm](/docs/how-it-works/the-pieces/), applies across every host connected to
it, and updates live — including changes made from the command line or by an agent. The one per-installation exception
is **Install updates automatically** under **App**.

## Search, save, and discard

- **Search**: Use the **Search** box at the top of the section list, or press `Cmd+F` anywhere in Settings, to filter by
  section name, label, or help text. Click a result or press `Enter` to jump directly to that control. Press `Escape`
  once to clear your query before closing Settings.
- **Switches and choices**: Toggle switches, radio choices, and pickers (including the **Voice** shortcut and microphone
  and the **Hosts** idle auto-suspend delay) save immediately when you change them.
- **Forms**: Pages with text fields or editors (**Terminal** file types, **Voice** preamble, **Notifications** blocked
  agents and ntfy alerts, **Credentials**, **Checkouts**, **Recipes**, and **Custom agents**) mark edited fields and
  sections with a dot and show **Save** and **Discard** in the footer. Switching sections keeps your unsaved drafts in
  place; if you close Settings with unsaved forms, Farhelm asks once whether to **Save**, **Discard**, or **Keep
  editing**.

## General

### Sessions

Controls how session actions, quick launches, and terminal frames behave:

- **Skip session confirmations** (off by default): Stop, delete, replace, restart, and close terminal tabs on the first
  click. Deleting a session that still has open terminal tabs, or deleting any
  [sandbox session](/docs/using/tensorlake-sandboxes/) or [container session](/docs/agents/containerized-sessions/),
  still asks first. For **Suspend** and **Stop and suspend**, this switch skips only the open-tabs check — host activity
  and mixed-selection warnings still ask. YOLO launches, host actions, trash, and configuration imports follow their own
  confirmation rules. See [Stop, restart, and resume](/docs/using/stop-restart-resume/#stop-or-delete).
- **Name sessions on quick launch** (on by default): Prompts you to name a quick-launched session while its agent
  starts. Press `Enter` to keep the default name. See [Quick launch](/docs/using/launch-templates/#quick-launch).
- **Color terminal frames by host** (off by default): Tints the thin frame around each session's terminal to match its
  host icon color while keeping the terminal background unchanged.

### Appearance

Choose **System** (default), **Dark**, or **Light**. **System** follows your Mac's appearance live. Terminals always
keep their dark palette.

### Terminal

- **Terminal web links**: Choose what happens when you click a web link in a terminal — **Open in Farhelm only**
  (default), **Open in Farhelm and pass click to program**, or **Pass click to program only**. See
  [Terminal links](/docs/using/session-list/#terminal-links).
- **Allow tunnels from remote sessions** (off by default): Lets Farhelm open `localhost` links from remote sessions
  through your Mac. Turning it on shows a security warning first; turning it off closes every open tunnel immediately.
  See [Open a remote localhost link](/docs/using/work-in-a-session/#open-a-remote-localhost-link).
- **File types to open with Cmd-click**: Comma-separated file extensions that `Cmd`-click opens in your default app
  after downloading. Save an empty field if you want downloads to save without opening automatically. HTML and
  extensions outside Farhelm's recognized set show a standing warning beside the field.

### Voice

Configures [voice dictation](/docs/using/work-in-a-session/#dictate-a-prompt) on your Mac (Farhelm sends audio directly
to the agent as a WAV attachment without external transcription):

- **Voice shortcut** (default **Right Option**; saves immediately): Hold to talk and release to send, or tap for
  hands-free recording. Click to capture a side-specific modifier (`Left`/`Right` Option, Command, Control, or Shift), a
  modifier chord, or `F5`–`F12`; press `Escape` to cancel rebinding without closing Settings. Included in configuration
  exports.
- **Microphone** (**System Default** or a specific macOS input; saves immediately): Shared with the recording pill and
  the microphone picker in the session details bar, and switches live during recording. Stays local to this Mac and is
  never included in configuration exports.
- **Voice preamble** (saves via **Save** / **Discard** in the footer): Single-line ASCII text (up to 2,000 characters)
  sent alongside `voice-<n>.wav` telling the model to interpret the recording directly. Can be reset to the default text
  at any time and is included in configuration exports.

### Notifications

- **Sounds**: Four switches, each with a play button to preview the sound — **Session waiting**, **Approval request**,
  **Turn finished** (off by default), and **SSH sign-in**. The other three start on. The session currently open in an
  active window stays quiet. See
  [Sounds when an agent needs you](/docs/using/session-list/#sounds-when-an-agent-needs-you).
- **Check for announcements** (on by default): Checks for Farhelm announcements at startup and every 12 hours.
- **Blocked agents**: Turn on **Ask agents to notify when blocked** to instruct supported agents to run
  `farhelm agent notify` when they get stuck, and optionally customize what counts as blocked. Telling an agent in
  conversation not to notify always overrides this instruction.
- **ntfy alerts**: Optional push alerts when a session waits for you or when an agent reports itself blocked. Turn on
  **Enable ntfy alerts**, choose which alerts to send (**Agent is waiting for an answer** covers questions and approvals
  in Claude Code, Codex, Muse Code, and Antigravity (Farhelm) plus folder-trust prompts in Antigravity, while **Agent is
  blocked** starts off and handles blocked reports from any agent), and configure the server URL (`https://ntfy.sh` by
  default), topic, optional access token, priority, **Grace period** (default 10 seconds), and optional **Quiet hours**
  (in your helm machine's local time). Click **Save**, then use **Send test** to verify the saved configuration even
  while alerts are turned off — connection errors and server rejections appear inline. See
  [ntfy alerts](/docs/using/session-list/#ntfy-alerts).

### Credentials

Holds named **GitHub tokens** and **API endpoint tokens** that you attach to environment recipes or
[SSH hosts](/docs/using/manage-hosts/#choose-credentials-for-an-ssh-host), along with your **Tensorlake API key** (the
same key shown under **Tensorlake**).

Saved secrets are stored unencrypted on disk and are write-only once saved — Settings never displays a secret back, and
you cannot delete a credential while a recipe or SSH host still references it. See
[Save named credentials](/docs/using/tensorlake-sandboxes/#save-named-credentials) and
[The security model](/docs/how-it-works/security-model/).

### Export & import

Move your Farhelm configuration to another machine without re-entering hosts, templates, recipes, and agents by hand.

**Export configuration…** writes a `.tar.gz` bundle containing your shared preferences (including your voice shortcut
and preamble), remote SSH hosts, launch templates, checkout settings, custom agents, recipes, alert settings, and recent
GitHub repositories. It leaves out this machine's identity, running sessions, launch and folder history, notices and
announcements, your pinned microphone choice, and per-app settings such as automatic updates and window layout.

Two opt-in checkboxes reset to unchecked every time Settings opens:

- **Include credentials (unencrypted)**: Unchecked by default, leaving named credentials, your Tensorlake API key, and
  your ntfy token and topic behind (alerts arrive turned off on the destination machine, and recipes and SSH hosts keep
  their API endpoint base URLs without token names). When checked, those secrets are written in plain text; delete the
  file once you finish moving it.
- **Include SSH host outbound tunnels**: Unchecked by default, leaving SSH host outbound tunnels out of the bundle. When
  checked, imported SSH hosts keep their outbound tunnels and can reach those local services on the new machine once
  connected; importing a bundle without tunnels clears any existing SSH host outbound tunnels on this helm.

:::caution[Same-version guarantee]

Importing is currently guaranteed to work only between installations running the exact same Farhelm version. If you pick
a file exported by an older version, Farhelm shows a warning and asks you to choose **Import anyway** (migrating a
temporary copy forward). Files from a newer database schema are refused.

:::

**Import configuration…** inspects the file you choose and lists what it holds before changing anything. Confirming
**Replace configuration** (or **Import anyway**) replaces your active configuration completely rather than merging:

- Your Mac's local host and any sessions running locally stay intact.
- Remote SSH hosts are replaced with the ones in the file, and open remote-session tunnels close. If the file lists this
  machine as a remote SSH host, Farhelm still imports the host but clears its permissions, credential choices, and
  outbound tunnels so you can fix its address and re-enable them after connecting.
- Remote SSH hosts still managed by your old machine show **Take over** in **Hosts** until you claim them here. See
  [Take over a host from another Farhelm](/docs/using/manage-hosts/#take-over-a-host-from-another-farhelm).

Farhelm refuses to import while this machine still has a Tensorlake sandbox, a container session, or a recipe with built
images or unfinished work (naming what to delete first), or while another Settings save, host change, or launch is in
flight. If a connection error leaves the outcome uncertain mid-import, Farhelm reports that the configuration may have
been replaced rather than claiming nothing changed.

### App

Shown in the installed desktop app. Displays the running version with a **Check for updates** button, **Install updates
automatically** (on by default; applies to this installation only), and **Show what's new after updates** (on by
default; shared across your helm). See [Update and uninstall](/docs/using/update-and-uninstall/).

## Where sessions run

### Hosts

Helm-wide defaults for host lifecycle actions:

- **Update remote hosts automatically** (on by default): Updates remote hosts whenever a newer Farhelm release is
  available while Farhelm is open. Never updates your Mac.
- **Set up new hosts without asking** (off by default): Sets up a new SSH host as soon as Farhelm finishes checking it,
  without showing the plan first. Does not apply to Tensorlake sandboxes.
- **Remove hosts without asking** (off by default): Forgets an SSH host as soon as you choose **Remove** (its sessions
  keep running). Deleting a Tensorlake sandbox still asks.
- **Auto-suspend idle Tensorlake sandboxes** (**30 minutes** by default): Automatically suspends idle Tensorlake
  sandboxes while connected (**Off**, **15 minutes**, **30 minutes**, **1 hour**, **2 hours**, or **4 hours**). Waiting
  agents count as idle, typing resets the timer, and commands in extra shell tabs do not keep a sandbox awake.

Settings for an individual host — such as its checkout folder, SSH credentials, or outbound tunnels — live in **Hosts**.
See [Host settings](/docs/using/manage-hosts/#host-settings).

### Checkouts

Defaults for [managed checkouts](/docs/using/start-a-session/#start-from-a-managed-checkout):

- **Default checkout folder**: Where Farhelm places new managed checkouts on hosts that do not set their own folder (`~`
  expands to each host's home folder, and missing folders are created on first use). Save an empty field to clear the
  default.
- **Post-clone command**: An optional multi-line command that runs in each new managed checkout after cloning and before
  the agent starts. Applies to all hosts unless overridden per host from the CLI.
- **Keep a checkout ready for faster launches** (on by default): Keeps one cached copy of each repository per host in
  the background so the next managed checkout updates that copy instead of cloning from scratch. Keeping that cached
  copy uses extra disk space, prepares without prompting for credentials, leaves unchanged files with older timestamps,
  and runs Git hooks ahead of time. See
  [how cached checkouts differ from a fresh clone](/docs/using/start-a-session/#prepared-checkouts).

### Containers

Shows whether each Linux host is ready to run [container sessions](/docs/agents/containerized-sessions/) with rootless
Podman, along with a refreshable **Containers not on this helm** list for leftover containers from interrupted launches
that you can delete explicitly.

### Recipes

The helm-wide catalog of environment recipes used by [container sessions](/docs/agents/containerized-sessions/) and
[Tensorlake sandboxes](/docs/using/tensorlake-sandboxes/#make-a-recipe): optional display label, base image, Ubuntu
packages, outbound tunnels, GitHub token, agent API endpoints, and (for Tensorlake-capable bases) CPU, memory, and disk
size. Each recipe lists readiness separately for your **Tensorlake** account and each eligible container host, with
**Build snapshot** and **Rebuild** actions, along with the hosts currently using it.

### Tensorlake

Experimental cloud sandboxes in your Tensorlake project: save, test, or clear your **Tensorlake API key**, create and
copy the `tl sbx ssh keys add` registration command for Farhelm's SSH key, toggle **Create Tensorlake sandboxes without
asking** (off by default), and inspect or delete unowned sandboxes under **Sandboxes not on this helm**. See
[Tensorlake sandboxes](/docs/using/tensorlake-sandboxes/).

## Agents

Every built-in agent has its own page here (shells like Bash and Zsh do not). Agents with no configurable options still
have a page saying so.

- **Folder trust**: [Claude](/docs/agents/claude/), [Codex](/docs/agents/codex/), [Muse](/docs/agents/muse/),
  [Pi](/docs/agents/pi/), and [Antigravity](/docs/agents/antigravity/) each have an off-by-default switch to trust
  folders (or, for Pi, project settings and extensions) automatically when starting agent sessions on your Mac, SSH
  hosts, and standalone Tensorlake sandboxes added with **Add host**, plus (except Pi) a switch to show or hide the
  trust hint above the terminal. Sandbox sessions and container sessions trust their folders automatically regardless of
  these switches. See [Folder trust](/docs/using/start-a-session/#folder-trust).
- **Conversation hooks**: [Grok](/docs/agents/grok/) and [Antigravity](/docs/agents/antigravity/) have an opt-in switch
  to install persistent conversation hooks in the agent's configuration across all hosts so **Restart** can resume
  conversations, plus a switch for the hook setup prompt and hint.
- **[Antigravity (Farhelm)](/docs/using/work-in-a-session/#antigravity-farhelm-sessions)**: Explains that the
  experimental protocol integration needs no hook or folder-trust setup.

See [Agents](/docs/agents/) for per-agent behavior and setup details.

## Custom agents

Lists each custom agent registered on this helm, plus **+ Add custom agent** to register an agent command and declare
whether it supports resuming conversations so **Restart** can pick up where it left off. See
[Custom agents](/docs/agents/custom-agents/).
