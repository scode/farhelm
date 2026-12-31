# Installing and uninstalling Farhelm

This describes the standalone shell installer and `farhelm uninstall`. It covers the installation on your machine;
removing Farhelm from a host the helm set up over SSH is a separate operation, the uninstall item in that host's menu in
the hosts panel (see the docs site's Manage hosts page).

## Installation and updates

The installer temporarily supports only the macOS desktop app on Apple silicon, including when invoked under Rosetta.
Intel Macs and other platforms are refused. Only the installer is limited: Linux remains supported for session hosts,
which the Farhelm app sets up over SSH, and the app also runs on Linux, with its own helm as on macOS. No Linux build of
the app is released yet, so there you run it from a build of the source, and it does not update itself.

Installation needs `curl`, `tar` with gzip support, and one of `sha256sum`, `shasum` or `openssl` for checksum
verification. Farhelm supports only bash and zsh as login shells. With another login shell, agents, terminal tabs or
Farhelm itself may fail to start.

Run the installer as your normal user:

```sh
curl -fsSL https://get.farhelm.io/install.sh | sh
```

The installer ignores `~/.curlrc`. If the script downloads but the installer can't reach get.farhelm.io, check your
connection and proxy settings. If you need a proxy or a custom CA bundle, export `https_proxy` or `CURL_CA_BUNDLE`
before running the command, or set it on the `sh` side of the pipe.

The installer downloads the release and its checksums from get.farhelm.io over HTTPS, checks the archives against those
checksums, and installs `~/Applications/Farhelm.app`. Run by hand, it cannot check the release's signature, since
nothing on a fresh machine has a key to check it with; it trusts get.farhelm.io. The app is the whole installation and
the way to start Farhelm: open it from Spotlight, Launchpad or `~/Applications`. For the Terminal, the installer also
makes `~/.local/bin/farhelm` a link into the app, so `farhelm` works in a shell whose `PATH` includes `~/.local/bin`.
Those locations are fixed. Keep both directories writable only by you: the update safeguards assume another account
cannot create or replace files there.

Re-run the installer to update. It defaults to the latest stable release on get.farhelm.io; `FARHELM_VERSION` selects a
specific version published there, including a prerelease. Set it on the `sh` side of the pipe:

```sh
curl -fsSL https://get.farhelm.io/install.sh | FARHELM_VERSION=0.39.0 sh
```

Each release has an upgrade floor, currently 0.39.0: the oldest installed version it supports updating from. An
installation below that floor is refused before the update starts, and so is Update of a remote host below it. An
installation at 0.23.0 or later can step through 0.39.0 first (the command above): open it, update any remote hosts
older than 0.39.0 from it, then update normally. Otherwise stop local sessions and their terminals, quit Farhelm, run
`farhelm uninstall`, then run the installer again; a remote host below the floor has to be removed and set up again, as
Update's refusal explains. Uninstall keeps your data on disk, but reinstalling does not promise that the new release can
use every feature's older data. If your release has no uninstall command, follow the manual fallback under
[Uninstalling](#uninstalling). Development builds and versions Farhelm cannot parse are not treated as below the floor.
Updates from supported versions preserve user data. Running the installer again for the same version refreshes the
installed files.

Farhelm also keeps itself up to date. Shortly after it starts, and about once a day after that, the app checks
get.farhelm.io for the latest stable release (never a prerelease). When that release is newer than the installed
version, the app checks that the release is signed with one of the keys built into it, then runs this same installer in
the background, pinned to that release; nothing on screen changes while it works. When a newer version is installed,
whether the app installed it or you ran the installer yourself, the version number at the top of the sidebar turns red
with an up-arrow in front of it, and its hover says which version is installed. Select it and choose **restart to
update** to quit Farhelm and open it again on the new version (your sessions keep running), or **what's new** to see the
release notes; quitting and reopening Farhelm any other way finishes the update too. To check right away, choose **check
for updates** in the `?` menu or **update** in the menu of the **local (this machine)** host. When no update is waiting,
selecting the version number also checks. Hover over it to see how the check went. You can also choose **Check for
updates** in **Settings → App**. While Farhelm still reports the result, you can see it and any recovery steps under
**Version** there, even after the result disappears from the sidebar.

An automatic install failure shows **check failed** beside the version immediately, with the reason in its hover. If the
app cannot check which release is latest, that notice appears only after automatic checks have failed for at least three
days; finding the latest release successfully ends that streak. Failed automatic work is logged and tried again at the
next check, without changing the daily schedule. To stop the automatic checks and installs, untick **install updates
automatically** in the settings dialog (the gear at the foot of the navigation rail). This also stops an update whose
installer has not started yet, unless you have asked for a check meanwhile; an installer that has already started
finishes, including its download of the new version. The running app also pauses automatic checks and installs if it
cannot read the saved setting. You can still check on demand or run the installer yourself. With automatic updates on, a
version you pinned with `FARHELM_VERSION` that is older than the latest stable release is replaced by it at the next
automatic check, which includes the one at startup. This applies only to the app installed at
`~/Applications/Farhelm.app`; a build from main never updates itself. If you move the app out of `~/Applications` while
it runs, a check you ask for fails and says that this copy can't be updated.

Farhelm keeps drafts in its prompt box, first messages you edit in the launcher and partial answers to agents' questions
in memory only. If **Restart to update**, the app menu’s **Quit Farhelm** (Cmd+Q) or closing the main window would
discard any of them, Farhelm lists the affected sessions, says how many first messages the launcher holds and lets you
cancel. It also asks if a session shows a message that failed or might not have reached the agent and the app holds the
only copy, even if the prompt box is empty. It doesn't ask about messages you can reach only through prompt history
(Up). Cancel and copy anything you want to keep before you quit.

If another install or uninstall is running, or the installation changed during an automatic check, Farhelm tries again
every minute while automatic updates are on, even if the clock moves backwards. If you ask for a check while that check
is running, you see why it couldn't finish and the retries continue. A check you start yourself that finds the
installation busy leaves the daily schedule and any pending retry alone.

Keep Farhelm in the Applications folder in your home folder. If you open a release from somewhere else, the sidebar
explains why that copy can't update. Quit Farhelm and check `~/Applications`. If Farhelm is already installed there,
open that copy. If the space is empty, move Farhelm.app back and reopen it there. Don't replace anything. If you can't
tell what's there, check before moving the app.

You can update while Farhelm is open. The running Farhelm keeps working as it was, on the version it started with:
sessions keep running, new sessions start, and agents' `farhelm` commands and conversation tracking keep working. Quit
and reopen Farhelm to finish the update; after that, everything, including sessions started before the update, uses the
new version. Reopening right after quitting is fine: the new Farhelm waits a few seconds for the old one to finish
shutting down.

How that works, in case you look inside the app: each version's `farhelm` lives in its own folder,
`Farhelm.app/Contents/Versions/<version>/`, and `Contents/Versions/installed` names the one the next start uses. An
update adds the new version's folder, then replaces the app's main program, then `installed`, then `Info.plist`, so
stopping it at any point leaves an app that starts either the old version or the new one; re-running the installer
finishes the job. `Contents/MacOS/farhelm` is a small script that runs the right version: the one the running Farhelm
started from, for commands that come from inside its sessions, and otherwise the installed one. Each update removes
version folders other than the new one, the one it replaced, and the one a running Farhelm started from.

Installations from before the side-by-side layout are below the upgrade floor and must be removed before a fresh
install. The installer also refuses a `Versions/` folder whose `installed` record is missing or unreadable, because it
cannot establish which version would be updated. The Terminal command may then be unable to start uninstall either; use
the manual fallback under [Uninstalling](#uninstalling).

The installer leaves an unrecognized `Farhelm.app` alone. For a current installation at `~/Applications/Farhelm.app`,
the Terminal command path in the [installation record](#installation-records) can be out of date. This lets you update
after renaming your home folder. It also means the installer can update a recognized copy from another account if you
put it there. The update records the path to your current Terminal command.

A `farhelm` in `~/.local/bin` that the installer did not put there, such as a wrapper script of your own, is kept under
a visible name like `farhelm.replaced-20260928T221500Z` in the same directory, and the installer's closing message names
it. Delete the kept copy once you no longer need it. A `farhelm-desktop` of your own in `~/.local/bin` is left alone.

Only one installer run (or uninstall) changes `Farhelm.app` at a time. Each takes a lock on `~/Applications` that the
system releases when the run ends, however it ends, so an interrupted run never leaves it behind: a run that finds it
held waits a few seconds and then exits with an error before changing anything; re-run once the other run is done. Older
installers use a lock folder instead, `~/Applications/.farhelm-app.lock`; the installer takes that too, so the two never
run together. If an older installer was interrupted and left that folder behind, the installer says so and changes
nothing; once no installer is running, remove the folder by hand. An installer interrupted part way leaves an app that
still starts, records that the install is unfinished, and is finished by running the installer again; on a volume where
files cannot be locked the installer refuses and leaves the installed version as it is.

Releases that cannot be updated while running (from before this layout) and releases without the Mac app resources are
refused before anything changes. Leave `FARHELM_VERSION` unset for the latest stable release. A release older than the
installer you run (releases after 0.31.0 have this installer) is installed by that release's own installer: this one
downloads it from the release's folder, checks it against the release's checksums, and runs it before changing anything,
so going back to an older release with `FARHELM_VERSION` works with the newest `install.sh`.

Installation does not start Farhelm or register services. The desktop app manages its own helm and local supervisor.

## Installation records

The installer writes a hidden record inside the app that names the installation it created. Uninstall uses it to
recognize its own artifacts before deleting them. It records no running processes or sessions.

| Record file                                                 | Contents, in field order                                                                                                                                                                                                                                                                                                                                                |
| ----------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `~/Applications/Farhelm.app/Contents/.farhelm-installation` | The identifier `farhelm-app-v2`; the absolute path of the Terminal link this installation owns (`~/.local/bin/farhelm`, with symlinks in the folder resolved); a random installation id; a generation number; and a state, `complete`, `installing` or `removing`. Records written by older installers have only the first two fields, which means complete with no id. |

The record is NUL-separated, with a final NUL; it is not a line-oriented text file. The installer creates it with
owner-only read/write permissions (`0600`). Uninstall requires it to belong to the invoking user and refuses a record
writable by other users. It holds no checksums, because every other file in the app changes on every update; uninstall
checks the app's layout and file ownership instead (below). Leave the record in place while the installation exists or
removal needs retrying.

Running Farhelm also keeps a one-line `running-version` file in its state directory (`~/.local/state/farhelm` unless
`XDG_STATE_HOME` says otherwise), naming the version it started from. The installer reads it to keep that version, and
uninstall removes it.

Older Linux installations, made by installers from before the installer became Mac-only, keep their record
`~/.local/bin/.farhelm-installation` (or beside `farhelm` in a custom directory): the identifier `farhelm-standalone`,
the absolute executable-directory path with symlinks resolved, and the SHA-256 checksums of `farhelm` and (empty)
`farhelm-desktop`. Uninstall still uses it there.

## Uninstalling

Uninstall first verifies that the files it would remove belong to the selected installation. On a Mac it reads the app's
record above and checks that the app holds exactly the files and folders the installer creates, as real files and
folders owned by you; on Linux it compares the installed files with the record's checksums. These are the **ownership
checks** described below; they concern files, not running processes.

Before removing the software, stop local sessions and their additional terminals, quit the desktop app, and stop
manually started Farhelm processes. **This is your responsibility: uninstall does not detect live sessions or refuse
because they are running.** On macOS it does refuse while the desktop app (or another Farhelm supervisor or helm using
the default state directory) holds its state-directory lock. Sessions can survive their supervisor, so quitting the app
or supervisor alone is not enough. Stop any services that run Farhelm yourself; uninstall stops none (see
[Services from `farhelm helm setup`](#services-from-farhelm-helm-setup)).

Preview the operation without changing files or stopping anything:

```sh
farhelm uninstall --dry-run
```

Then run `farhelm uninstall` and confirm once. For noninteractive use, `farhelm uninstall --yes` skips the prompt; the
same ownership checks still apply. If your macOS release has no uninstall command, an update below the floor cannot
provide it. The manual fallback also applies when a missing or unreadable installed-version record prevents the Terminal
command from starting, or an old uninstall leaves a recordless app in place. After stopping sessions and their
terminals, quitting Farhelm and stopping manually started Farhelm processes, restart the Mac with "Reopen windows when
logging back in" turned off. Farhelm's background service keeps running after you quit the app, and a restart ends it;
left running, it could go on serving a new installation from the old version. After rebooting, without opening Farhelm
again, check that `~/Applications/Farhelm.app` is the Farhelm app you meant to remove. If it is, move it to the Trash.
Otherwise, leave it alone. Remove `~/.local/bin/farhelm` if it is that installation's link or old installed binary, and
`~/.local/bin/farhelm-desktop` if it is that installation's old copy; keep wrappers or files you placed there yourself.
Leave the data directory and unrelated files alone. Then run the installer for a fresh installation. The installer
cannot provide an uninstall upgrade on Linux either.

The command selects the installation containing the CLI you invoked. On a Mac, run it as
`~/.local/bin/farhelm uninstall` (or `farhelm uninstall` when `~/.local/bin` is on your `PATH`), which reaches the
installed version inside the app; a `farhelm` that is not inside an installed app refuses and names that command. It
removes the whole app, every version kept in it, the `running-version` file, and the Terminal link, if the link still
points into the app; a `~/.local/bin/farhelm` that is something else by then is left in place and reported. On Linux,
invoke the intended installation's CLI by its full path when there are several, and check the preview; a symlink used to
invoke the CLI resolves to its installation.

## What protects against inappropriate deletion

The ownership checks happen before any files or services are removed. A familiar filename is not enough to authorize
deletion: invalid ownership records or unexpected entries inside the app bundle cause a refusal. Linux installation
files are also checked for changed contents. On macOS, the app's record, layout, file types and ownership are checked,
but file contents are not: modifications to recognized app files do not prevent their removal. Uninstall also checks
file types and ownership; a symlink in place of a claimed file cannot redirect deletion to its target. It removes only
recognized files and the app's empty directories, rather than recursively deleting whatever happens to be inside an
installation directory or the app.

Your session history, attachments, credentials, host registry, preferences, logs and cached payloads remain. The output
names each data folder it knows that exists: the one your shell selects and the default one. Other custom data locations
also remain untouched. Project directories, agent tools and their data, programs you installed separately, unrelated
files, and shared directories such as `~/.local/bin` and `~/Applications` are preserved. There is no purge option.
Uninstalling a helm does not remove remote installations or stop sessions on remote hosts.

If you used managed checkouts, Farhelm leaves any spare repository copies in hidden `.farhelm-spares` folders inside
your checkout folders. You can delete those hidden folders by hand after uninstalling.

If you let Farhelm install its hooks for Grok or Antigravity, those files stay too, and the agent keeps running them.
The output names the ones it finds, and you delete them by hand. It looks in `~/.grok/hooks/farhelm.json` (and under
`GROK_HOME`, if your shell sets it) and `~/.gemini/config/plugins/farhelm`. The plan shown before uninstalling a remote
host names them in the same way, except under a custom `GROK_HOME`. Both checks skip the Antigravity plugin path if it
holds a file or a symbolic link, even a link to a folder.

Uninstall also refuses, with nothing removed, when an install or update of this installation holds its lock, and when
what it is about to remove changed after you confirmed; an install or update started while uninstall is running refuses
in turn.

On a Mac, uninstall also refuses when a program holds a lock on a version of Farhelm in the app. The message names the
version and gives an `lsof` command to list possible blockers, or just the path if the command would be unsafe to paste.
The list can include programs keeping sessions alive without holding the lock. Don't quit a program just because it
appears in the list. Quit Farhelm Desktop and stop any Farhelm commands you started, then run uninstall again.

On a volume where files cannot be locked, Mac uninstall refuses and explains how to remove Farhelm by hand. Note the app
path in the message from `farhelm uninstall` before you follow its reboot steps. After rebooting, check that the app at
that path is the Farhelm app you meant to remove. If it is, move it to the Trash. Otherwise, leave it alone. Remove the
command at `~/.local/bin/farhelm` only if it belongs to this installation. Leave other links and wrappers alone.

If you interrupt an uninstall after confirming (Ctrl-C, a closed terminal), the app records that an uninstall was
interrupted and the retry finishes it; on Linux it can leave `.farhelm-install.lock` in the installation's directory,
and the retry then refuses and names it: once nothing is running, remove it as the message says. The command does not
inspect running processes or prove that sessions have stopped.

An uninstall from 0.31.0 or an earlier release, typed in a session that still runs such a release, refuses the record
that newer installers write and asks to rerun the installer. Quit Farhelm and run `~/.local/bin/farhelm uninstall` from
a terminal outside Farhelm instead (or `env -u FARHELM_SUPERVISOR_SOCK ~/.local/bin/farhelm uninstall` from a shell that
has the session's variables); if an upgrade was interrupted, run the installer first. Opening Farhelm once on the new
release also moves its sessions there.

## Services from `farhelm helm setup`

Earlier releases had `farhelm helm setup`, which installed systemd user services running a helm and a supervisor on a
Linux machine. That command is gone, and uninstall no longer stops or removes those services. If you used it, they stay
installed and keep running the `farhelm` they were set up with (usually `~/.local/bin/farhelm`): once uninstall removes
that `farhelm` they fail on their next start, and the helm service fails the next time it starts once that `farhelm` is
replaced with a release that no longer has `farhelm helm run`. While the helm service runs, the Farhelm app on that
machine refuses to open, saying Farhelm appears to be already open, because that service holds the lock on the same
state directory the app uses (unless you set up with a different `--state-dir`); remove the service first. The services
are `farhelm-helm.service` and, unless you set up with `--no-supervisor`, `farhelm-supervisor.service`, in
`~/.config/systemd/user` (or `$XDG_CONFIG_HOME/systemd/user`). Each file setup wrote starts with
`# managed-by: farhelm helm setup`. To remove one, run `systemctl --user disable --now` with its name and delete its
file. Setup may also have left a `.farhelm-setup.lock` file in that directory, which you can delete with them.

## Refusals and interrupted removal

A refusal names the path and the check or concrete error that prevented removal. Investigate that evidence rather than
deleting the named file just to get past the check. On a Mac, missing or invalid ownership records may require rerunning
the installer to repair the installation. Preserve any intentional modifications before reinstalling. On a Mac that the
Farhelm app set up as a host, the refusal says to uninstall it from that host's menu in the app. If that Mac also has
Farhelm.app, remove Farhelm.app first: the host's uninstall is refused while it is there.

On Linux the installer cannot repair anything, since it refuses to run there. If the Farhelm app set the computer up as
a host, uninstall it from that host's menu in the app. Otherwise stop Farhelm, then delete the `farhelm` program the
message names. Check any `.farhelm-installation`, `.farhelm-install.lock` or `.farhelm.old` beside it. An interrupted
update can leave a previous copy of `farhelm` at `.farhelm.old`. Delete each item only if it belongs to this Farhelm
installation and no install or update is running. Leave unrelated files and folders alone.

Removal can fail after some work has completed, for example if deleting a file fails. The output reports completed
actions and the failure. Uninstall removes everything else before the files `farhelm uninstall` itself needs (on a Mac
the Terminal link, the script in `Contents/MacOS/farhelm`, `Contents/Versions/installed`, the folders of the version it
runs as and the installed version; on Linux the CLI), so you can resolve the problem and rerun the same command.
Already-removed files do not by themselves prevent retrying. If removal fails within that last group on a Mac, what
remains of `Farhelm.app` holds no data; move it to the Trash. If only tidying the final executable-directory ownership
record fails after a Linux CLI is gone, uninstall reports the leftover record without treating the software removal as
failed. Successful uninstall retains user data and does not mean every trace of Farhelm has been erased.
