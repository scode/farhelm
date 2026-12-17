---
title: Uninstall Farhelm
description: Remove Farhelm from your Mac and from any remote hosts you set up.
sidebar:
  order: 5
---

Uninstalling Farhelm on your Mac only removes the local app — it never contacts remote hosts or stops sessions running
on them. If you also want to remove Farhelm from your remote hosts, uninstall them from the app first, then uninstall
Farhelm on your Mac.

## Remove Farhelm from remote hosts

Remote hosts are uninstalled from inside the Farhelm app, one host at a time:

1. Stop any running sessions on that host and close any open terminal tabs for it. Farhelm refuses to uninstall a remote
   host while sessions or terminals are still active there.
2. Open **Hosts** at the foot of the navigation rail, open the host's menu, and choose **Uninstall**.
3. Review the plan Farhelm builds over SSH. It lists the exact paths and background service it will remove:
   `~/.local/lib/farhelm` and either the user-level `systemd` unit on Linux or the `launchd` job on a remote Mac.
   Nothing changes on the host until you confirm.
4. Confirm **Uninstall**. Once it finishes, Farhelm removes the host from your list of hosts and shows a notice naming
   the kept data folder on that machine.

Remote uninstall leaves the host's Farhelm data folder (`~/.local/state/farhelm`), your project folders, any
[managed checkouts](/docs/using/start-a-session/) (along with any cached repository copies kept in the background), and
your installed coding agents untouched. On Linux, your user `linger` setting is also left alone.

If you only want Farhelm on your Mac to stop tracking a remote host without touching what is installed on it, use
**Remove** in the host menu instead — see [Manage hosts](/docs/using/manage-hosts/).

## Uninstall Farhelm from your Mac

Removing Farhelm on your Mac is done from a terminal with `farhelm uninstall` (the **Hosts** view does not uninstall
your Mac).

### 1. Stop local sessions and quit Farhelm

Before running the command, stop any local sessions, close their extra terminals, and quit the Farhelm desktop app.

:::caution

Sessions and their terminals keep running even after you quit Farhelm or stop the local supervisor, and
`farhelm uninstall` does not stop sessions for you. See [What survives what](/docs/how-it-works/what-survives-what/) for
how sessions outlive the app.

:::

On your Mac, `farhelm uninstall` stops the local supervisor that the desktop app started, and refuses to remove anything
if the desktop app is still open or another process is still running a copy of Farhelm from inside the app.

### 2. Preview and run uninstall

To see what will be removed and what will be kept without changing anything:

```sh
~/.local/bin/farhelm uninstall --dry-run
```

If `~/.local/bin` is on your `PATH`, `farhelm uninstall --dry-run` works as well.

When you are ready, run uninstall and confirm at the prompt (or pass `--yes` to skip the prompt):

```sh
~/.local/bin/farhelm uninstall
```

### What gets removed and what stays

`farhelm uninstall` removes:

- `~/Applications/Farhelm.app`, including every Farhelm version kept inside it.
- `~/.local/bin/farhelm`, provided it still links into `Farhelm.app`. If you replaced it with a file or script of your
  own, Farhelm leaves it alone and tells you.

`farhelm uninstall` keeps:

- Your Farhelm data folder (`~/.local/state/farhelm`, or `$XDG_STATE_HOME/farhelm` if set), which holds session history,
  attachments, credentials, your list of hosts, preferences, and logs. The command prints its path when it finishes;
  there is no `--purge` flag.
- Your project folders, any managed checkouts (and any cached repository copies Farhelm kept in the background in your
  checkout folder), your installed coding agents and their settings, and unrelated files in `~/Applications` or
  `~/.local/bin`.
- Everything on your remote hosts, including sessions still running there.

### If uninstall refuses or stops partway

`farhelm uninstall` verifies that `~/Applications/Farhelm.app` belongs to the Farhelm installer before deleting
anything. If it refuses — because the app is still open, an update is running, or an unexpected file is inside the app —
read the message, fix what it names, and run `~/.local/bin/farhelm uninstall` again.

If an uninstall is interrupted partway through, rerunning `~/.local/bin/farhelm uninstall` picks up where it left off
and finishes removing the app.

If `farhelm uninstall` cannot run at all (for example, on an older release that predates it or a broken installation),
stop your local sessions and quit Farhelm, move `~/Applications/Farhelm.app` to the Trash, and delete
`~/.local/bin/farhelm` if it is Farhelm's link.

## Delete saved data (optional)

If you want to erase Farhelm's saved state after uninstalling, delete the data folder by hand on your Mac (and on any
remote hosts you uninstalled from):

```sh
rm -rf ~/.local/state/farhelm
```

If you set `XDG_STATE_HOME`, remove `$XDG_STATE_HOME/farhelm` instead. Deleting this folder removes session history,
preferences, credentials, and your list of hosts, while leaving your project folders, managed checkouts, and coding
agents intact.

## Related

- [Update and uninstall](/docs/using/update-and-uninstall/) for keeping Farhelm up to date and reinstalling later.
- [Install Farhelm](/docs/get-started/install/) if you want to install Farhelm again.
