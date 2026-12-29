# Spec conflict lets sandbox suspension ignore a live Codex Error with incomplete child observations

Reviewed commit: 4202cc9c28b46500c00eb1f7758f80980186f53e

## TLDR

When Codex loses its protocol connection while still running, the sandbox can freeze without warning even though Farhelm
lost track of background jobs.

## Details

Review codex-8/l3 at 4202cc9c28b46500c00eb1f7758f80980186f53e

Source only. crates/farhelm-supervisor/src/direct_agent/codex.rs:598-610,639-647 marks a gap and explicitly warns that
work can continue. codex/children.rs:639-650,706-711 clears confirmed counts and sets incomplete.
direct_agent/runtime.rs:3194-3195,3960-3965,4015-4020 distinguishes live Error from an ended process.
service/status.rs:906-909 suppresses the incomplete flag because crates/farhelm-proto/src/lib.rs:1118-1127 treats every
Error as ended. lib.rs:1672-1680 and crates/farhelm-helm/src/environment/auto_suspend.rs:27-30,140 then see no veto.
crates/gui/farhelm-gui/src/session_list/environment.rs:325 likewise sees no uncertainty. Check a still-running failed
process with a gap through the listing. Preserve incomplete for a live Error using the existing process-liveness check,
clearing it on exit or Stop. Further validation: crates/farhelm-supervisor/src/direct_agent/runtime.rs:3911-3926 returns
Some(true) while connected without exit, even for Failed. codex.rs:1500-1506 retains the roster in that phase. The
status module explicitly directs omission, so reconcile it with the product rules in the same fix. Synthesis: A second
gap during recovery calls fail in crates/farhelm-supervisor/src/direct_agent/codex.rs:1228-1261.
CONTRACT/session-status-row.md:501-505 R-2FVZK explicitly preserves uncertainty for suspension after reattachment.
CONTRACT/environments-sandbox-sessions.md:588-594 R-0AT2H accepts mistaken readings but expressly says an agent unable
to account for all its background work keeps billing. The driver knows about this gap. The loss occurs when publishing
the status. The reconnect age exception R-4WQD3 concerns timestamps only. The test in
crates/farhelm-helm/src/environment/auto_suspend.rs:474-484 begins with flags already on a row and cannot catch their
omission upstream.

Suggested bucket: other, reversible interruption on a rare failure. Confidence: confirmed source path, spec intent
conflicts.

Possible coverage: crates/farhelm-supervisor/src/service/status/CONTRACT.md:372-375 R-4WW32 “Omit both on ended
statuses, including Error, and on terminal sessions.” It gives no reason to ignore a still-running process after a gap.
CONTRACT/environments-sandbox-sessions.md:518-519 R-AM9XZ says “Otherwise” before allowing Error.
CONTRACT/harness-codex.md:343-344 R-D2MYX and CONTRACT/tensorlake-hosts.md:346-350 R-0QQ0X require incomplete
information to block automatic suspension or prompt respectively. Product rules govern per R-STXSN.
