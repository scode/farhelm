# Queued bulk Replace can absorb a late launch recovery copy after confirmation.

Reviewed commit: 39cbe59946e98904d374f12f26a7e7f58c44392a

## TLDR

A first message can become recoverable after the marked sessions were confirmed. If the affected session already had a
draft, the batch silently treats that first message as covered.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review yolo/l2 at `crates/gui/farhelm-gui/src/session_list/replace.rs:568`.

Change 39cbe59946e98904d374f12f26a7e7f58c44392a (late baseline, boolean guard from
1c09beda5c7eedbb01c6675a2bd1525471982762)

Separate from l1's live queued start. Paths relative to crates/gui/farhelm-gui/src unless stated. A pending Replace with
can publish its new session before finishing the original deletion
(crates/farhelm-helm/src/sessions.rs:6394-6461,6517-6575). launcher/launch.rs:17-27,872-903,1206-1236 keeps the first
message in the hidden launcher until success. The new chat can already receive a draft at startup
(direct_agent/tests.rs:2259-2280). If setup fails before capture, the ended, nonresumable chat qualifies for marked
Replace (crates/farhelm-proto/src/lib.rs:1692-1718, session_list/bulk.rs:836-854,999-1001). Confirm with the draft
before the first launcher reply. While waiting behind another row on this host, the reply transfers the first message to
the failed chat (drafts.rs:638-691,975-993). No change to run, guard, or eligibility required.
session_list/bulk.rs:417-425,685-716,761 checks only a boolean. session_list/replace.rs:568 adopts the first message
into the later baseline. drafts.rs:1325-1330,1354-1359 then admits it through session_list/replace_yolo.rs:370-378.
Freeze per-row recovery identities with the presented warning and reject gains before dispatch. Compare
session_list/bulk_start_tests.rs:1149-1210 which only covers no loss changing to some loss.

Reviewer priority — highest, loss of the only first-message copy. Confidence: confirmed source ordering, no runtime
observation. Revision resolves the handoff. crates/farhelm-helm/src/sessions.rs:2449-2472 records the create before
teardown, :6750-6764 returns the new session. Use one-time YOLO consent for that launch. Plain marked Replace need not
wait for this launcher (session_list/menu.rs:1044-1062,1089-1097). direct_agent/tests.rs:6677-6706 specifically shows
startup failure before the reply leaves the initial copy recoverable. drafts.rs:747-763,686-688 stores the late text
unless settled. session_list/bulk.rs:1749-1799 runs the next dispatch check after the prior reply. The earlier
conjecture about a still-working queued start is unnecessary and ordinary working sessions are excluded by
crates/farhelm-proto/src/lib.rs:1692-1694. This route uses an ended session with unchanged status instead. The timing
requires the first launch's success before its reply bound. Attribution revision from git blame on
session_list/bulk.rs:686. Additional verification of eligibility and timing: crates/farhelm-helm/src/ui_channel.rs:18-25
pushes state while a command runs. launcher/launch.rs:727-736 locks only the old source. An earlier pinned sibling on
the same host can keep the new row queued. Choose a setup failure before any conversation was named with a known exit
and all output read. crates/farhelm-supervisor/src/service/core.rs:15972-16087 and
service/core/tests/direct_agents.rs:8032-8076 distinguish that eligible case from an unrecorded conversation. The
reply's transfer changes only the local recovery set. CONTRACT/session-creation.md:458-468 explains why a successful
create alone cannot retire this copy.

Possible overlap — R-4B1FS, R-WCVME. Different timing from consent/l2 and drafts/l2.
