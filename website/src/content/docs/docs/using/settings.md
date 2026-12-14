---
title: Settings
description: What each section of Settings holds, and which page covers it.
sidebar:
  order: 8.5
---

The gear at the foot of the [navigation rail](/docs/using/manage-hosts/), the column of icons down the left edge of the
sidebar, opens Settings at **Sessions**. The section list groups its sections under **General**, **Where sessions run**,
**Agents** and **Custom agents**, and stays beside the page as you scroll. The page heading tells you where its settings
apply.

Switches outside forms save as soon as you change them. A dot beside a field or section marks an unsaved change. Use
**Save** or **Discard** at the bottom of the dialog. Your drafts stay while you move between sections. Closing first
waits for a save, test, delete, configuration export or import check that is still running; if it fails, Settings stays
open on that page with the reason. If you close with changes left to save, Settings lists the affected forms and lets
you save, discard or keep editing.

Type part of a section's name, a setting's name or its description in **Search** to look across Settings. While you
search, the section list keeps only the sections with matches and shows how many each has. Click a result to jump to it,
or use the arrow keys and Enter from the search field. Escape clears the search before it closes Settings. Cmd+F on a
Mac, or Ctrl+F on Linux, gets you to the field from anywhere in Settings, except that in a Linux text field Ctrl+F moves
the cursor instead.

The sections below follow the order in Settings.

## Sessions

**Skip session confirmations** makes stop, delete, replace, restart and closing a shell tab act on the first click
([Stop, restart, and resume](/docs/using/stop-restart-resume/#stop-or-delete)); it does not change the host questions
below, the YOLO question, the trash's questions or the [configuration import](#export--import) question, and deleting a
single session that has shell tabs open, or a sandbox or container session, still asks. **Name sessions on quick
launch** offers to name a session while its agent starts
([Launch templates](/docs/using/launch-templates/#quick-launch)). **Color terminal frames by host** colors each
terminal's frame to match its host's icon.

## Appearance

Preview and choose **System**, **Dark** or **Light**. **System** follows your computer's own setting. The terminal stays
dark in every appearance.

## Terminal

The [terminal link choices](/docs/using/session-list/#terminal-links), the file types that open with Cmd-click
(Ctrl-click on Linux), and on a Mac, [tunnels](/docs/using/work-in-a-session/#open-a-remote-localhost-link) for remote
localhost links. The link choices apply to terminals; a web link in an
[Antigravity (ACP) session's transcript](/docs/using/work-in-a-session/#antigravity-acp-sessions) opens on a click
whatever they say.

## Notifications

[Sounds](/docs/using/session-list/#sounds-when-an-agent-needs-you) and
[ntfy alerts](/docs/using/session-list/#ntfy-alerts), whose **Grace period** sets how long an alert waits for you to get
to the session first and whose **Quiet hours** lower or silence alerts during hours you choose. **Blocked agents**
decides whether the agents Farhelm starts are asked to tell you when they are blocked, with or without ntfy. Use the
play button beside any sound to hear it once. **Check for announcements** lets Farhelm look for announcements from the
project when it starts and every 12 hours; new ones show up in the bell. Turn it off to stop those checks. Announcements
you have already seen stay under **?** → **Announcements**.

## Credentials

GitHub tokens and API endpoint tokens that recipes and SSH hosts can use
([Save named credentials](/docs/using/tensorlake-sandboxes/#save-named-credentials)), and the **Tensorlake API key**,
the same form as under [Tensorlake](#tensorlake). These are stored on the helm that shows you all your sessions. Each
credential shows which recipes and SSH hosts use it, and you cannot delete it while any of them do. An SSH host chooses
its credentials in its own settings
([Choose credentials for an SSH host](/docs/using/manage-hosts/#choose-credentials-for-an-ssh-host)).
[The pieces](/docs/how-it-works/the-pieces/)

## Export & import

Moves your Farhelm setup to another machine, such as a new laptop. **Export configuration…** saves a file with your
preferences, remote SSH hosts, launch templates, checkout settings, custom agents, recipes, alert settings and recent
GitHub repositories. It leaves out this machine's identity, your running sessions, and the app's own settings such as
automatic updates and window layout. On the other machine, **Import configuration…** reads that file.

Importing is only guaranteed to work in the exact same Farhelm version that exported the file, so update both machines
to the same version first. When the versions differ, Farhelm says so plainly and offers **Try to import it anyway**;
settings may then be misread or silently dropped even if the import appears to succeed. A file from a newer Farhelm that
stores its configuration in a form this one cannot read is refused outright; update the machine you import into first.

Saved credentials stay out of the file unless you check **Include credentials (unencrypted)** before exporting: your
named credentials, your Tensorlake API key, and your ntfy access token and topic. The file is not encrypted, so anyone
who has it can read them. Delete it once you have imported it. Without credentials, the import clears the ones saved on
the machine you import into, and you add them again there, then choose them again in the recipes and hosts that used
them.

An import completely replaces the configuration of the Farhelm you import into, and cannot be undone. Before anything
changes, Farhelm shows what the file holds, which version exported it and any unsaved Settings changes the import would
discard, and asks you to confirm; Enter on that question cancels. It keeps that machine's identity, the sessions running
on it and the **Always allow** answers given for it. Remote SSH hosts your old machine still manages show **Take over**
in **Hosts** ([Take over a host from another Farhelm](/docs/using/manage-hosts/#take-over-a-host-from-another-farhelm)).
Farhelm refuses the import while a sandbox or container it created still exists, or while a recipe still has built
images or unfinished work, and names what to delete first. It also refuses while a session is starting, a host is being
added, changed or removed, or Settings is still saving, testing, clearing or deleting something; import again once that
finishes.

The import closes any [localhost tunnels](/docs/using/work-in-a-session/#open-a-remote-localhost-link) that are open,
and the machine you import into asks its one-time tunnel warning again before the next one opens. If the import ends
without a clear answer, for example because the connection to the helm dropped, Settings says the configuration may have
been replaced and shows whatever the helm now holds; check it before importing again.

## App

**App** appears only in the installed Farhelm app on your Mac, the one that updates itself. Its **Version** row shows
the release you're running, and **Check for updates** beside it
[checks for an update now](/docs/using/update-and-uninstall/#check-for-an-update-now). The answer appears beside the
version number at the top of the sidebar.

**Install updates automatically** is about updating Farhelm itself
([Turn automatic updates off](/docs/using/update-and-uninstall/#turn-automatic-updates-off)). **Show what's new after
updates** controls whether Farhelm shows highlights after you upgrade a stable release.

## Hosts

**Update remote hosts automatically** starts on and updates your remote hosts while Farhelm is open
([Update a host](/docs/using/manage-hosts/#update-a-host)). **Set up new hosts without asking** and **Remove hosts
without asking** skip those two questions for SSH hosts when you add or remove one yourself. Turn them off to be asked
again. Taking over a host that another Farhelm manages always asks.
[Agents' host requests](/docs/using/approve-agent-requests/#host-changes) still need your approval.

## Checkouts

**Default checkout folder**, **Post-clone command** and
[**Keep a checkout ready for faster launches**](/docs/using/start-a-session/#prepared-checkouts), for
[managed checkouts](/docs/using/start-a-session/#start-from-a-managed-checkout).

## Containers

Whether each host is ready to run [Podman containers](/docs/agents/containerized-sessions/), and container leftovers.

## Recipes

The shared catalog of recipes that [Tensorlake sandboxes](/docs/using/tensorlake-sandboxes/) and
[container sessions](/docs/agents/containerized-sessions/) start from, with each recipe's Tensorlake snapshot and its
build status on each container host.

## Tensorlake

Your Tensorlake account, the SSH key Farhelm uses for sandboxes, **Create Tensorlake sandboxes without asking**, and
[**Sandboxes not on this helm**](/docs/using/tensorlake-sandboxes/#sandboxes-not-on-this-helm). Deleting a sandbox
always asks.

## Agents

Choose your agent under **Agents**. Every agent has a page, including agents with no settings to configure. Agents with
a directory-trust switch have it on their own page, alongside the switch for their hint above the terminal where
available. [Workspace trust](/docs/using/start-a-session/#workspace-trust)

[Grok Build 2.x](/docs/agents/grok/#setup) and [Antigravity](/docs/agents/antigravity/#set-up-restart) have their own
**Set up conversation hooks on all hosts** switches. Both start off. Turning setup off leaves installed hooks in place
and they can still report. **Show the hook setup prompt and hint** restores the offer in the launcher and the hint above
sessions started without setup. Grok Build 2.x keeps both choices from your previous Grok settings.

The experimental [Antigravity (ACP)](/docs/agents/antigravity/#antigravity-acp) has a page of its own that says it is
experimental and has nothing to set up: it needs neither conversation hooks nor a directory-trust switch.

## Custom agents

**+ Add custom agent** registers your own coding agent, so it appears in the session launcher beside the agents Farhelm
knows. Each agent you register gets its own page here, where you can edit or delete it.
[Custom agents](/docs/agents/custom-agents/) explains the fields and the program Farhelm starts.

## Next

[Approve what agents do](/docs/using/approve-agent-requests/) covers the questions Farhelm asks before an agent acts.
