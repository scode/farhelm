# A file upload finishing between send and redraw skips the 400 ms pause for clicks and Alt-digit

Reviewed commit: 5fb7c4acd1cc918b52ef17057b21a7127ee8b30c

## TLDR

Likely, based on source inspection. If an upload finishes immediately after sending a message, a click or Alt-digit can
answer a waiting permission request during the promised pause.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `approval-1/l3` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:8544`.

At head crates/gui/farhelm-gui/src/direct_agent/view.rs:4146-4168,4210-4216 allows sending text while a file is
uploading and clears the draft. The upload callback at 9604,5736-5766 adds a chip independently. If it runs before the
next draw, has_draft (4511-4517) is true both before and after. Lines 8544-8552 never reset the guard or pending press,
4559 accepts a refilled draft and 4627-4631 permits Alt-digit. R-N40W8 requires a restart however the editor empties.
Verify by reviewing the upload completion order relative to the send in the pause test, with the same visible option and
no intervening redraw. Invalidate on transition to empty in the edit/send/chip paths, keeping the draw fallback.

Suggested bucket: high, a stray input can answer a real request, though uncommon. Actual loss of user work would require
further effects not established here.

Confidence: likely, source only, requires upload completion before the next redraw.

Possible cover: R-K1HWE assumes every empty editor is seen before the next key, which does not cover async refill.

Proposed drop: none
