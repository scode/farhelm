---
title: Install Farhelm
description: Install the Farhelm desktop app on an Apple-silicon Mac.
sidebar:
  order: 1
---

## Requirements

Farhelm runs as a desktop app on Apple-silicon Macs. Intel Macs are not supported, and a Linux desktop app is not yet
supported (Linux machines are supported as [remote hosts](/docs/get-started/add-a-remote-host/)).

To run sessions, you also need at least one supported coding agent installed on the machine where you plan to run them.
See [Agents](/docs/agents/) for what Farhelm works with.

Your login shell needs to be bash or zsh, on your Mac and on every remote host. Other shells aren't supported: agents
and terminal tabs may not start, and on your Mac, Farhelm may not open.

## Run the installer

Run the installer in a terminal as your normal user (it does not need root permissions):

```sh
curl -fsSL https://get.farhelm.io/install.sh | sh
```

The installer downloads the latest stable release from `get.farhelm.io` over HTTPS, verifies the archives against that
release's `SHA256SUMS`, and puts Farhelm in place.

## What gets installed

The installer places two things in your home folder and leaves everything else untouched:

- `~/Applications/Farhelm.app` — the desktop app, which bundles everything Farhelm needs: the
  [helm](/docs/how-it-works/the-pieces/) (which tracks your hosts and serves the UI) and the local
  [supervisor](/docs/how-it-works/the-pieces/) (which keeps sessions on your Mac running). Keep it in `~/Applications`
  rather than moving it to `/Applications` so automatic updates keep working.
- `~/.local/bin/farhelm` — a link into the app so you can run `farhelm` from a terminal when `~/.local/bin` is on your
  `PATH`. If you already have your own `farhelm` file there, the installer keeps a copy under a renamed filename in the
  same folder and tells you where it went.

The installer does not create or start any background login services. Opening the app starts and manages Farhelm's helm
and local supervisor automatically.

If you ever want to remove Farhelm later, run `~/.local/bin/farhelm uninstall` — see
[Uninstall Farhelm](/docs/get-started/uninstall/) for what it removes and what stays on disk.

## Open Farhelm

Open **Farhelm** from Spotlight, Launchpad, or `~/Applications`. When the window opens, your Mac is already connected
and ready to run sessions.

Farhelm checks for updates on its own and installs new stable releases in the background; see
[Update and uninstall](/docs/using/update-and-uninstall/) for how updates work or how to install a specific version.

## Next

Continue to [Your first session](/docs/get-started/first-session/) to launch a coding agent on your Mac.
