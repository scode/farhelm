# After a lost helm connection, a new container or sandbox that fails to start is never reported

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user launches into a new container, which takes minutes, and closes the laptop. On waking, the window reconnects and
says only that anything done right before may not have gone through. The progress box is gone. If the launch succeeds, a
session appears. If it fails, for example because the download broke off, nothing says so: no launcher, no notice, and
the new host is removed again. The user waits for a session that never comes, and the settings they had entered are
gone.

## Details

The held launcher belongs to one connection to the helm (`crates/gui/farhelm-gui/src/launcher/launch.rs`, module docs).
`a_reset_during_the_wait_leaves_nothing_behind` (`launcher/environment_launch_tests.rs:566`) pins that a failure pushed
after the reset brings nothing back and posts no notice.

The reason does reach the window. The helm goes on listing the failed run under the removed host's ID, because "they
carry those launches' outcomes" (`runs` and `ended_launches`, `crates/farhelm-helm/src/provisioning/service.rs:4276`).
The Hosts panel looks runs up for each listed host (`hosts.rs:588`), and the warning state drops hosts that are no
longer listed (`hosts/status.rs:395`), so nothing draws it. While the launch still runs, its new host is listed in Hosts
with its progress. If removing the host failed, it stays there with the reason. If the helm itself restarted, the run
ends with it.

Fix: after a reset, show a notice with the message of any failed session launch whose host is gone, and pick up the
progress of one that is still running.

Confidence: confirmed from source for what happens after a reset. That an ordinary sleep breaks the window's own
connection rests on R-PT9X1, which lists "a machine that slept" as a cause, and was not observed. Suggested bucket:
`other`; it needs a reset during the wait, and nothing but the draft is lost.

Possible cover: R-2N7QS says that no action tracks its own fate across a reset, and R-KD04V that drafts are lost.
Neither speaks of an accepted launch whose failure is known afterwards. R-YDC47 says that accepted work carries on and
"the session list shows its result", which is not true of a failed environment launch.

Found by the whole-product user-experience review. Source reading only; nothing was run.
