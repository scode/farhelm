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
