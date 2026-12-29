# A recovered boot ID clears a previous boot’s damaged tab record but leaves the unclosable tab on screen

Reviewed commit: 42be1f69607cc734fd21d872dd7c6c3de79f120a

## TLDR

After reboot, if the first check for a boot ID fails and the next succeeds, a damaged old tab can stay listed until
another supervisor restart. Close reports that the record is missing.

## Details

Review launch-7/l6 at 42be1f69607cc734fd21d872dd7c6c3de79f120a

In crates/farhelm-supervisor/src/service/core.rs:7575-7596,7707-7717 an unavailable boot ID prevents clearing stale
files. service/core/host_tabs.rs:1982-1992 makes an unreadable placeholder. On the serve reload
core.rs:8759-8769,8788-8803 passes every tab back. With a successful second read, :7716 removes the obsolete file.
host_tabs.rs:1954-1965 copies the placeholder regardless, :325-330 lists it, hosts/terminal.rs:739 disallows retry and
host_tabs.rs:1279 refuses Close. Compare startup_clears_earlier_boot_records_before_reloading_sessions with a boot
source returning None then the new ID. Exclude placeholder IDs positively identified as cleared in this pass, preserving
live runtimes.

Suggested bucket: other, rare phantom tab. Confidence: confirmed by source for that sequence, no execution.

Possible coverage: R-CKFZJ, R-T4JF9 preserves constructor handles but does not address evidence newly proved stale.
R-XJFA6 covers coinciding faults for listed consequences, not a retained phantom tab.

### Related report from launch-10/f1

A second startup check can learn that a tab is gone and delete its record but keep showing a tab that cannot be closed.

Review launch-10/f1 at 42be1f69607cc734fd21d872dd7c6c3de79f120a interaction with
cc4ae54be523ddc1042e005014d751985e7ee75b.

In crates/farhelm-supervisor/src/service, when the first boot ID read fails, core.rs:7575,7707–7716 skips old-record
cleanup. An undecodable old tagged regular record creates a placeholder (core/host_tabs.rs:1982–1991). The second reload
carries that tab at core.rs:8759–8769. If it gets the current boot ID, it clears the old record at 7716, but
core/host_tabs.rs:1954–1969 retains the placeholder before listing. A complete listing sets unread_tabs false at
core.rs:8707 so there is no directory retry. Even with a second listing failure, recovery passes held tabs back at
8997,9029 and never removes them. Close refuses at core/host_tabs.rs:1279. Compare the two boot reads with
startup_clears_earlier_boot_records_before_reloading_sessions. Retire placeholders proven to originate from records
cleared by the second reload. Preserve live and untagged handles.

Suggested bucket: other, transient boot lookup failure leaves a phantom until next startup. Confidence: confirmed by
static source.

Possible coverage: launch-7 l6, R-T4JF9 keeps held runtimes but does not explicitly accept placeholders whose records
R-CKFZJ just invalidated.
