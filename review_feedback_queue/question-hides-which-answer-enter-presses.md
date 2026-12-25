# A question opened with the mouse does not show which button Enter presses

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user clicks Suspend on a sandbox. The question shows a plain Cancel and a filled Suspend, with no mark on either.
They press Enter, as they would for a default button. The question closes without a word, because Enter pressed Cancel.
The user thinks that the sandbox is suspended, and it keeps running and billing.

In the question for deleting a session it is the other way round: Enter deletes, and nothing on screen says so.

Trash is the sharpest case. After a click on Delete all, Enter permanently deletes every checkout in the trash,
uncommitted and unpushed work included, and no button is marked as the one that Enter presses.

## Details

Bucket: `other`. The questions that start on Cancel fail to the safe side, and most wrong guesses cost only another try.
The question for Trash's Delete all (`confirmation`, `crates/gui/farhelm-gui/src/trash/dialog.rs`, from about line 975)
starts on "Delete permanently", so a wrong guess there erases checkouts for good. That case alone could be argued
higher. It is not used to raise the bucket, because R-YNKQ8 accepts that a new Enter goes ahead there, and gives its
reason, and because the question says what is deleted. How often people press Enter after a click is a judgment.

An opened question always focuses one of its answers. `shows_ring` (`crates/gui/farhelm-gui/src/focus.rs:2238`) draws
the mark only when the latest press in the window was a key, and a click clears that. The Enter is itself the first key
press and acts at once. `prompt.rs:1081` gives the buttons only their colour tier, and the filled look follows the kind
of answer, not the one that has focus. Suspend, for example, starts on Cancel
(`crates/gui/farhelm-gui/src/session_list/environment.rs:678`).

Rules: R-YNKQ8, R-4PAGG and R-DJG9G (`CONTRACT/keyboard-focus.md`) say which questions start on which answer. R-QA2VK
(`crates/gui/farhelm-gui/src/focus/CONTRACT.md`) limits the ring to key presses, without a reason. None says that the
user should not be told.

Fix: while a question is open, always mark the answer that Enter would press, whatever opened it. This can be a mark of
its own for the default answer, so that R-QA2VK keeps holding for ordinary controls.

Verify: open a question by a click in a GUI test, and check that the focused answer is marked before any key.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
