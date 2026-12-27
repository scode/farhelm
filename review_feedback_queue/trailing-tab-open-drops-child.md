# Failed tab open discards the child identity just read from the host before shutdown

Reviewed commit: 299c194624fb6c2d9cd06334861c0801333b2b10

## TLDR

On a Mac a failed tab open can leave the shell’s foreground program running with no tab to stop it, even though Farhelm
identified it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `delete-1/l14` at `crates/farhelm-supervisor/src/service/core/host_launch.rs:809`.

Commit `299c194624fb6c2d9cd06334861c0801333b2b10` (shared helper now obtains the pin, underlying cleanup limitation
predates the change)

Under crates/farhelm-supervisor/src/service/core, host_tabs.rs:762–775 returns MayRemain on failed adoption of a ready
terminal. At :830 the shared end_launch_host(None, ...) calls host_launch.rs:809 which takes only .ended from
end_host_tagged_for, discarding the verified child or error at :867–895. host_tabs.rs:832–838 then passes no root and
removes the record on host shutdown. An unscoped shell that replaces itself at startup with a foreground program lacking
the markers and ignoring hangup can survive. The same applies to a reported running child whose pin failed, without a
cleanup warning. Pass the pin through to core.rs:16268–16297 after rechecking and report uncertainty. Compare
crates/farhelm/tests/e2e/host_tabs.rs:835–883 which requires a scope.

Suggested bucket: other, failed-open cleanup leak.

Confidence: confirmed by source for discarded identity, conditional on the foreground program’s marker and hangup
behavior.

Possible cover: R-1S92G covers startup programs. R-VWAAM accepts detached processes that cannot be identified, whereas
this is the identified foreground child. R-KQHJK names create and Restart but the same helper runs on this path.

Proposed drop: none
