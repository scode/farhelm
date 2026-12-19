---
kind: fixed
---

Tailscale hosts now connect on a Mac where the Tailscale app is the only Tailscale installed. Before, connecting failed
there with "Could not read the local Tailscale status" whenever the Tailscale app was running and Farhelm could not find
a `tailscale` command-line tool on its `PATH`, so the host stayed unreachable.

Farhelm now always runs Tailscale in its command-line mode (`TAILSCALE_BE_CLI=1`), for the status lookup and for the
`tailscale nc` connection it uses when Tailscale runs in userspace networking mode. It no longer depends on finding a
`tailscale` wrapper on `PATH` or on terminal variables being set. Observed with Tailscale 1.106.7. The plan's release
note section is the maintainer's entry: "Tailscale hosts now work even if the desktop app is the only Tailscale you have
installed on your laptop. Previously, it would only work if you had the Tailscale CLI on PATH." (Plan
`force-tailscale-cli-mode`.)

A follow-up PR (plan `tailscale-user-applications`) also finds the app when it is installed only in the user's own
`~/Applications` folder, checking there before `/Applications`, as macOS itself does. Cite both PRs together for this
entry; the app's location does not otherwise change anything for the user.
