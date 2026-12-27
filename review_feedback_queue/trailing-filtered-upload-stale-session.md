# A session deletion seen during upload can leave an unusable Open session notice after filtering

Reviewed commit: 882d219372c3d4d2c7739e587decf0503026deb9

## TLDR

Farhelm can offer to reopen a deleted session instead of letting the user send the recording elsewhere until another
complete listing arrives.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-3/l6` at `crates/gui/farhelm-gui/src/voice/notice.rs:335`.

In crates/gui/farhelm-gui/src/voice/notice.rs:334-351 only waiting recordings remember removals.
voice/recordings.rs:97-102,596-609 exclude queued and uploading recordings. When a complete listing removes the session
while its sent recording is outstanding, then a filter is applied before the transfer resolves, session.rs:310-324
cannot recover that proof. On the recording's return notice.rs:379-394 offers the dismissible session notice. R-3J7J9
requires remembering the proof. Separate tracking title and disappearance for all retained recordings from displaying
waiting ones. Inspect session_pane/tests.rs:3905-3939 with its listing changes occurring during a pending upload instead
of after an interruption. Listing updates and upload replies are independent (R-HTCR3).

Suggested bucket: other, recovery delayed until filter cleared. Audio retained.

Confidence: confirmed by source for this event order.

Possible cover: none

Proposed drop: none

Synthesis: Unlike speech-2/l5, a complete unfiltered proof was available here and excluded solely because an upload was
outstanding. Their named lookup can help recovery but does not fulfill the requirement to remember a proof already
received. Preserve both cases.
