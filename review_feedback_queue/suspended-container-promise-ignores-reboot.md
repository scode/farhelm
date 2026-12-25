# A suspended container promises to keep its processes, but a reboot of its machine ends them

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user suspends a container in the middle of an agent's work. The page says "Its processes are preserved and continue
when you resume it." The machine restarts overnight, for updates say. A paused container's memory does not survive that,
so the agent and everything it held in memory are gone. Farhelm then starts the container by itself, and nothing says
that the suspended work was lost.

## Details

Bucket: `highest`, uncertain. The bucket rules name lost processes, and a wrong statement counts there when it could
lead a reader into a data-loss mistake. Someone who is told that the processes are preserved and continue may suspend
the container and then restart the machine. What speaks against it: the restart would end the processes without Suspend
too, the same text says that the memory stays in use on the container host, and files and saved conversations survive.
If triage finds that the user cannot be misled by it, this is `other`.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

The words are in `crates/gui/farhelm-gui/src/environment_ui.rs`, `suspend_help` (1393) and `suspended_explanation`
(1415-1424). The Tensorlake sentence beside it is the same but is true there, since a suspended sandbox is saved.

After a reboot `status` (`crates/farhelm-helm/src/environment/podman.rs:1668-1700`) sees a container that is not running
and reports it as stopped, and the manager's automatic start starts it. Nothing remembers that it had been suspended.

Fix: add 'until the machine restarts' to both texts. When a container that was suspended is found stopped, say that its
processes ended because the machine or Podman restarted.

Confidence: confirmed from source for the words and for Farhelm's handling, also on the main branch checked while
recording. The loss does not depend on the state Podman reports afterwards: a paused container's memory is lost when its
machine restarts. That Farhelm then finds the container stopped, and so starts it by itself, was not observed; R-3B3G0
says that a reboot leaves it stopped.

Possible cover: R-3B3G0, R-XNR62, R-DJ308 and R-BNK7N describe suspending and starting, and are silent about a reboot.
