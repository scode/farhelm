# A power loss just after a start can leave a session that can never be deleted

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts a session or opens a shell tab, and moments later the battery dies or the machine freezes and is reset.
Back up, the session shows as interrupted, and it can never be deleted. Every Delete says "could not check this
session's hosts, so nothing was deleted" and names an internal file. Rebooting or restarting Farhelm does not change
that. If the damaged record belonged to the agent, Restart refuses too and says to try again. The only way out is to
remove the named file by hand, and nothing says so.

## Details

Bucket: `other`. It needs a power loss or crash within seconds, up to perhaps half a minute, but the result is permanent
and has no remedy in the app.

Farhelm records the process behind each new terminal in a small file:
`crates/farhelm-supervisor/src/service/core/host_launch.rs:616` for agents and `service/core/host_tabs.rs:708` for tabs.
Both use `write_private_file` (`crates/farhelm-common/src/files.rs:499`), which does not flush to disk. That is fine for
launch files that nothing reads after a crash, but these records are read by startup, Restart and Delete.

An unreadable record refuses Delete (`service/session_hosts.rs:439`, worded at `service/handlers.rs:1498`) and, when it
is the agent's, Restart (`service/core/host_restart.rs:613`). A tab whose record is damaged stays in the strip and
refuses Close with "deleting the session ends it", which is false here. `damaged-tab-close-advice-cannot-work.md`
records that sentence.

Fix: flush the record before the process starts. Also, after a reboot, ignore records written before it, readable or
not, because no process they name can still run. Startup already detects a reboot.

Verify: start a supervisor in a test over an empty tab record or agent record and delete the session.

Rules: R-M9NRD makes Delete refuse an unreadable record because "the host it names may still run", which is not so after
a reboot. R-1P2ZG lists unreadable records as a known gap, without a reason and without this cause.

Confidence: likely. The missing flush and what an unreadable record does are confirmed from source. The unverified
premise is that a power loss leaves an empty or damaged file under the final name, which is known behavior of common
filesystems for unflushed new files and was not tested. Found in the whole-product user-experience review.
