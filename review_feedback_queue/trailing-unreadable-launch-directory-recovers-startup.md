# An unreadable launch directory that recovers after startup can restore a phantom previous-boot tab

Reviewed commit: cc4ae54be523ddc1042e005014d751985e7ee75b

## TLDR

If the supervisor regains access to launch records after startup, a damaged tab record from a previous boot can leave an
unclosable tab until another supervisor restart.

## Details

Review launch-7/l5 at cc4ae54be523ddc1042e005014d751985e7ee75b (later integration with
42be1f69607cc734fd21d872dd7c6c3de79f120a)

In crates/farhelm-supervisor/src/service/core.rs:7716 startup cannot clear stale files while listing fails
(service/launch_artifacts.rs:911-937). On recovery core.rs:8991-9029 installs tabs from
service/core/host_tabs.rs:1969-1991,2278-2324 without filtering other boots. A damaged record creates a permanent
placeholder (hosts/terminal.rs:739). Close looks for this boot or legacy only (host_tabs.rs:1242-1279 and
launch.rs:1446-1455). Trace the stale damaged tab fixture from
startup_clears_earlier_boot_records_before_reloading_sessions through
launch_directory_recovery_moves_only_the_unknown_terminal. Filter positively obsolete tagged records when enumerating
for adoption without sweeping files during recovery.

Suggested bucket: other, rare stale tab. Confidence: confirmed by source under these conditions, no execution.

Possible coverage: R-WQRM7 excludes startup sweeps during recovery, not filtering. R-DCCV6 explicitly includes startup
folder recovery. Related l6 has a separate trigger.

### Related report from launch-10/l5

When the launch folder becomes readable again, a tab from a previous boot can reappear even though its shell is gone.

Review launch-10/l5 at cc4ae54be523ddc1042e005014d751985e7ee75b interacting with
42be1f69607cc734fd21d872dd7c6c3de79f120a.

Static trace in crates/farhelm-supervisor/src/service. core.rs:7714–7716 attempts startup cleanup but
launch_artifacts.rs:911–920 cannot enumerate a folder during the outage. core.rs:8990–9029 later adopts tabs without
sweeping (required by R-S1W5K). core/host_tabs.rs:2300–2321 parses all tab names regardless of boot, and 1982–1991
creates a placeholder for an undecodable regular record without asking a host. The known boot makes this absence certain
under R-CKFZJ and CONTRACT/terminal-tabs.md:149. Close looks only at current or legacy filenames
(core/host_tabs.rs:1241–1243, ../launch.rs:1448–1454). Filter stale regular records on retry using the established boot
tag, retaining untagged and unknown-boot records. Check by comparing
startup_clears_earlier_boot_records_before_reloading_sessions with
launch_directory_recovery_moves_only_the_unknown_terminal, which uses an untagged tab.

Suggested bucket: other, spurious tab and cleanup obstruction until next start. Confidence: confirmed by source for an
undecodable regular record.

Possible coverage: launch-7 l5. R-DCCV6 specifically requires recovery from incomplete startup listing. A newer record
format need not imply any additional filesystem failure.
