---
title: Update or uninstall Farhelm
description: Keep Farhelm up to date on your Mac and remote hosts, turn off automatic updates, or uninstall Farhelm.
sidebar:
  order: 7
---

Farhelm keeps itself up to date automatically on your Mac without interrupting running sessions. Remote hosts update
separately, and you can turn automatic updates off or uninstall Farhelm whenever you want.

## How app updates work

When you run Farhelm from `~/Applications/Farhelm.app`, it checks for a new stable release shortly after starting and
roughly once a day after that. Prereleases are not installed automatically. If you open Farhelm from another folder (for
example, after moving it to `/Applications`), it cannot update itself and shows a warning explaining how to return to
the installed copy.

If a newer stable release is available, Farhelm verifies its signed checksums and installer against compiled-in keys,
then installs it quietly in the background. Updates are never forced: the running app stays on its current version and
your sessions keep running.

Once an update is installed and waiting for a restart, the version number at the top of the sidebar turns into a red
pill with an up-arrow. Click it to open its menu:

- **Restart to update** quits and reopens Farhelm on the new version. Your sessions keep running across the restart —
  see [What survives what](/docs/how-it-works/what-survives-what/).
- **What's new** opens the release notes in your browser.

After you upgrade to a new stable release, Farhelm can show a **What's new in Farhelm** dialog on startup summarizing
what changed since your previous release. You can close it with **Got it**, click **Don't show again**, or change the
preference later in [Settings](/docs/using/settings/) → **App** → **Show what's new after updates**.

Every update check also reads signed release advisories. Farhelm will not install a withdrawn release; if a release you
are running or waiting to restart into has been withdrawn, or if Farhelm can no longer verify its updates and needs a
reinstall, the version readout shows a warning explaining what to do.

## Check for an update now

You can check for and install a newer stable release on demand from any of these places:

- Click the version number at the top of the sidebar.
- Open **?** at the bottom of the [navigation rail](/docs/using/manage-hosts/) and select **Check for updates**.
- Open [Settings](/docs/using/settings/) → **App** and click **Check for updates**.
- Open your Mac's host menu in **Hosts** (or right-click your Mac's icon in the navigation rail) and select **Update**.

Progress (**Checking…**, **Installing…**) and the outcome (**Up to date** or **Check failed**, with the reason on hover)
appear beside the version number in the sidebar and under **Version** in **Settings → App**, where the latest result
stays visible without closing Settings.

You can also update by hand in a terminal by re-running the [install script](/docs/get-started/install/) (set
`FARHELM_VERSION` if you want a specific release or prerelease). Updating while Farhelm is running is safe: the app
notices the newly installed version within about a minute and shows the red update pill so you can restart when ready.

### Upgrading from older releases

Updating requires Farhelm **v0.39.0** or later on both your Mac and your remote hosts; updating an installation older
than `v0.39.0` is refused before anything changes.

- **From v0.23.0 through v0.38.x**: Step through `v0.39.0` first:

  ```bash
  curl -fsSL https://get.farhelm.io/install.sh | FARHELM_VERSION=0.39.0 sh
  ```

  Open Farhelm on `v0.39.0`, update any remote hosts older than `v0.39.0` from there, and then update normally to the
  latest release.
- **From releases older than v0.23.0** (or if you prefer not to step through `v0.39.0`): Stop your local sessions, quit
  Farhelm, run `farhelm uninstall` (your data stays on disk), and reinstall with the
  [install script](/docs/get-started/install/). For any remote host older than `v0.39.0`, follow the manual recovery
  steps in Update's refusal (stop the old service and remove Farhelm's installation folder on that host), then remove
  the host from **Hosts** and add it again.

## Turn automatic updates off

Open [Settings](/docs/using/settings/) → **App** and turn off **Install updates automatically**.

With automatic updates off, Farhelm stops background startup and daily update checks, stops background installs, and
stops checking release advisories in the background. On-demand checks from the version readout, **?** menu, Settings, or
your Mac's host menu still work, and if you install a newer release by hand in a terminal, the red update pill still
appears when it is ready for a restart.

## Update remote hosts

The app updater updates Farhelm on your Mac only. Remote hosts have their own update controls and an independent
**Update remote hosts automatically** setting. See [Update a host](/docs/using/manage-hosts/#update-a-host) for how to
update remote hosts or turn automatic remote updates off.

## Uninstall Farhelm

To remove Farhelm from your Mac:

1. Stop your local sessions and their terminals, then quit Farhelm.
2. Run `farhelm uninstall` in a terminal.

`farhelm uninstall` shows the files it will remove (`~/Applications/Farhelm.app` and the `~/.local/bin/farhelm` symlink)
and the data it will keep, asks you to confirm before changing anything, and then stops the app's local
[supervisor](/docs/how-it-works/the-pieces/) if it is still running and removes the files. Use `--dry-run` to preview
what it will do without making changes, or `--yes` to skip the confirmation prompt.

Uninstalling keeps your persistent user data on disk — session history, host list, settings, credentials, and logs — and
prints the existing data folder path(s) (`~/.local/state/farhelm` and/or `$XDG_STATE_HOME/farhelm`) when it finishes so
you can delete them yourself if you want a clean slate. It also leaves your project folders, managed checkouts (without
printing their paths, along with any hidden `.farhelm-spares` folders holding cached repository copies inside your
checkout folders, which you can delete by hand), installed agents, any Grok or Antigravity hook files Farhelm set up
(naming those found in standard locations with how to remove them), and everything on your remote hosts (sessions on
remote hosts keep running).

For the full uninstall guide, manual cleanup paths, and removing Farhelm from remote hosts, see
[Uninstall Farhelm](/docs/get-started/uninstall/).
