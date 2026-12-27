# A crowded minimum-size Mac window clips the kept recording’s failure explanation above the terminal

Reviewed commit: 1c862fa6d296c7d09cb713316a7efdae3abcff27

## TLDR

With other notices and attachment messages open, the reason for a stopped recording can be above the visible terminal,
with no way to scroll that message in place.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-1/l12` at `crates/gui/farhelm-gui/src/voice/overlay.rs:543-562`.

Commit `1c862fa6d296c7d09cb713316a7efdae3abcff27` introduced the terminal bar. 882d219372c3d4d2c7739e587decf0503026deb9
added saved upload errors.

Search 4 resolves the previous missing premise with a fixed shipped reason. Under crates/gui/farhelm-gui/src/,
bootstrap.rs:66,202 and sidebar/tests.rs:719-755 establish 720 by 560 and a 320-wide pane with a wide sidebar. A full
notice stack takes 280 (main_view.rs:591-610). The floating macOS app row and session row take 48 each
(sidebar.rs:361-373, sidebar/header.rs:65, desktop/title_band.rs:50, session_pane/header.rs:505-538), and details takes
at least 30 (session_pane/details.rs:119,404). session_pane.rs:1193-1230 gives the terminal at most 154. A full
attachment strip takes another third (terminal/attachments.rs:434-480). It can coexist because only a successful
recording upload clears earlier lines at 1127-1134. The voice row thus gets at most 103 pixels.
voice/overlay.rs:375-389,405-440,495-505,543-562 has 20 px outer padding, 16 px padding and border, 8 px gap and a
button row, leaving about two 17 px lines for the whole status. Its text is at most 276 px wide. The fixed UploadUnknown
explanation at voice/files.rs:131-133 plus duration and saved status requires more than this at 13 px (theme.rs:606).
terminal/attached.rs:2585-2587,2756-2786 clips the nonshrinking bottom stack. Only chat gets a scrolling box and
tooltip. Keep controls visible and bound the terminal message with scrolling too. Compare R-3J7J9 and R-MC1DX. Length
checks: crates/farhelm-helm-client/src/transfers.rs:69,680-698,709-720 accepts error bodies through 4 MiB before lossy
decoding and trimming, falling back to empty over that cap and fixed wording for 401. terminal/attachments.rs:1447-1462
sends full nonempty messages to the bar via voice/recordings.rs:695-706. No smaller voice-specific maximum. The case
above needs no large host error.

Suggested bucket: other, diagnostic visibility. The accessible label remains.

Confidence: confirmed by source layout constraints, exact wrapping and timing not observed.

Possible cover: none

Proposed drop: none Tighter bound: main_view.rs:319-339 also inserts a nonshrinking 48 px title strip above banners
(desktop/title_band.rs:255-260). With full banners the actual maximum terminal height here is 106 px. With the full
strip the voice area is at most 71 px. Even the 20 px outer padding, 16 px shell padding and border, 8 px gap and just
two 17 px lines already exceed that before counting buttons. No font-width assumption needed. Other sessions' kept
notices can fill the banner stack. terminal/attachments.rs:1393-1408 keeps earlier lines visible on a failed upload.

### Related checks

speech-3/c8 (crates/farhelm-supervisor/src/service/uploads.rs:1005-1011). Set aside as duplicate of speech-1/l12, not a
separate finding. The staging failure includes the entire canonical publication directory, potentially longer than the
configured path. See also :954-965, crates/farhelm-helm/src/uploads.rs:892-933 and
crates/gui/farhelm-gui/src/sidebar.rs:98. This narrows the missing input but does not by itself establish actual clipped
line count. Chat has an explicit scroll region at voice/overlay.rs:548-561, so the same lack of scrolling does not
extend to chat. Not highest. Discovery: speech-1/l12 has since established the minimum-size case using fixed row heights
and the strip's share. The earlier line-count question is resolved there. No separate item.
