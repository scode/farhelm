# Open session can repeatedly bounce back after a filtered deletion with no way to redirect the recording in that filter

Reviewed commit: 184406a42e4f68bcf4e44d484be29855c9f8370c

## TLDR

When a recording’s session is deleted while a filter is on, Open session can lead straight back to another session.
Nothing tells the user to clear filters to recover the recording.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-2/l5` at `crates/gui/farhelm-gui/src/voice/notice.rs:334-350`.

Under crates/gui/farhelm-gui/src/, session.rs:311-323 requires an unfiltered list, so voice/notice.rs:334-350,379-395
keeps offering Open or honoring Dismiss. Open at :252-255 selects the missing key. session_list/filters.rs:394-425
requests it explicitly and session_list/selection.rs:140-148,161-181 treats the successful uncut omission as deletion
and moves on. The notice ignores that proof. Check a deleted hidden session with an active status filter and another
matching row. R-269TH explicitly recognizes this evidence, whereas CONTRACT/voice-dictation.md:250-252 R-3J7J9 requires
an unfiltered listing. Reconcile the rules by requesting an unfiltered lookup on a failed Open or explain the need to
clear filters. No need to infer deletion from an ordinary filtered omission.

Suggested bucket: other, the recording remains recoverable by clearing filters.

Confidence: confirmed by source only.

Possible cover: R-3J7J9 requires unfiltered proof but does not accept the unsuccessful navigation or explain how to
recover.

Proposed drop: none Revision: Confirmed the selection caller at crates/gui/farhelm-gui/src/session_list.rs:599-604 uses
the additional evidence. The proposed fix preserves the strict recording rule unless that rule is deliberately changed.
