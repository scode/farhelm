# Finishing a voice upload can move keyboard focus off an attachment strip that remains visible

Reviewed commit: 9f9821bbf192ceaf5eb75d2958ed029890ee7557

## TLDR

While reading attachment errors with the keyboard, the next scroll key can go to the terminal when a recording finishes,
even though the messages are still there.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `upload-1/l20` at `crates/gui/farhelm-gui/src/terminal/attached.rs:2586`.

Under crates/gui/farhelm-gui/src/, offer bad UTF-8 names during a voice upload.
terminal/attachments.rs:918-933,1015-1017,1127-1134 keeps those later lines. Tab to the strip before the recording
lands. voice/recordings.rs:568-590 and voice/overlay.rs:543-565 give the uploading bar a recording-specific ID. On
successful delivery terminal/attached.rs:1991,2559-2599 replaces the strip's ID-bearing parent with an anonymous box.
terminal/attachments.rs:494-497 uses focus.rs:2237-2245's keyed handle. vendor/gpui/src/element.rs:376-410 and
window.rs:3905-3914,5358-5375 include ancestor IDs in its key, so the same strip gets a new handle. focus.rs:1092-1110
recovers to the terminal. Keep the handle on the attachment owner or under a stable parent. Check across bar removal
with later messages remaining.

Suggested bucket: other, keyboard disruption.

Confidence: confirmed by source, no execution.

Possible cover: R-S0XCJ accepts new keys going home when the focused control goes away. Here that control remains
visible and usable (R-QGTVP).

Proposed drop: none. Discovery clarification: corrected the handle creation line after checking numbered source. R-QTNR6
protects a control that still holds focus. vendor/gpui/src/view.rs:223-231 gives the strip no independent view identity.
