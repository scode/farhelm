# Paste via file upload requested while disconnected can start uploading after reconnect instead of refusing

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

A paste requested on a disconnected terminal can upload and insert a path after automatic reconnection without another
request.

## Details

The reviewer traced this behavior to an earlier change, 7a91219346199d9c6d570bb0b2ebdf72f125527f. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, 7a91219346199d9c6d570bb0b2ebdf72f125527f. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `upload-1/l21` at `crates/gui/farhelm-gui/src/terminal/attached.rs:1711`.

Commit `7a91219346199d9c6d570bb0b2ebdf72f125527f` (pre-existing upload branch, retained by
96b759266b5f297cdaaeffde7dec8cecd7242211)

crates/gui/farhelm-gui/src/terminal/attached.rs:2623-2632 registers the action even while reconnecting. At :1675-1695
the request captures None when not live. Wayland can wait for a foreign clipboard at
vendor/gpui_platform_linux/src/linux/wayland/client.rs:1536-1560. Ordinary reconnect at attached.rs:1222-1246,1270-1285
leaves that task alive, unlike :1359 on protocol fault. The file, image and via-upload text branches at :1710-1718
discard the stamp and :1751 checks only new readiness. Compare R-ZQQ17's visible refusal with clipboard completion
before versus after replay. Capture refusal at invocation and honor it for upload payloads, retaining live checks on
arrival. Separate from an upload already accepted when live.

Suggested bucket: other, timing-dependent unexpected upload to the same session.

Confidence: confirmed by source for the ordering.

Possible cover: R-ZQQ17, R-5VAXZ.

Proposed drop: none.

## Review through 4ef2ac63

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

Use Paste via file upload while reconnecting. If the clipboard responds after the session comes back, the file can be
uploaded and its path inserted instead of the visible refusal.

### Source from `reconnect/l13`

Change under review: 7a91219346199d9c6d570bb0b2ebdf72f125527f (terminal), 25e286d63a03e492e3a73b84ca6c84f641a47c22
(direct agent). Pre-existing at the reconnect boundary, not introduced by #6408–6410.

Location: `crates/gui/farhelm-gui/src/terminal/attached.rs:1688-1731`

Resolved the action path. With a focused, non-inert terminal and a dropped stream,
crates/gui/farhelm-gui/src/terminal/attached.rs:2630-2641 still registers the action. At :1688-1731 only ordinary text
uses the captured attachment. A delayed clipboard read or an earlier queued read lets replay finish before :1745-1771
checks readiness. The now-live terminal starts an upload and :1992-2026 can type its path.
direct_agent/view.rs:10635-10637,6283-6302,5948-5981 similarly checks only on arrival. CONTRACT/attachments.md:41-42
R-ZQQ17 promises visible refusal when disconnected. The rule for completion of an already admitted transfer R-FSQB0 is
separate. Compare terminal/attachments/tests.rs:1424-1443, which reconnects only after the clipboard has answered.
Preserve the initial refusal state for nonempty payloads and still check eligibility on delivery. Empty or failed reads
should remain silent. Additional checks establish focus and asynchronous delivery under the changed card. GUI
terminal/attached/tests.rs:1616-1648 retains focus on drop and terminal/attached.rs:2733-2738 tracks it.
vendor/gpui_platform_linux/src/linux/wayland/client.rs:1536-1560 reads via the platform executors with window focus
retained. The new grid wait before any message at crates/farhelm-supervisor/src/service/grid_stream.rs:450-452 can be
the interval in which the chord lands. spec-lore/HISTORY.md:2369-2374 confirms the direct agent refusal. This is an
admission timing issue, not an early grid input.

Suggested bucket: other, timing-dependent unexpected attachment after a requested paste.

Confidence: confirmed by source for delayed clipboard delivery across successful replay. No evidence of automatic
submission.

possible_cover: messages/l7 involves retained tasks across inert state, which is unnecessary here.

proposed_drop: none
