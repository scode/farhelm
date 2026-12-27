# A missing session hides the uncertain upload outcome before the user chooses whether to redirect

Reviewed commit: 882d219372c3d4d2c7739e587decf0503026deb9

## TLDR

When the old session disappears, the only remaining recording notice can offer to send the recording elsewhere without
telling the user a copy may still exist on the original host.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-2/l10` at `crates/gui/farhelm-gui/src/voice/notice.rs:379-393`.

Trace an upload whose reply was lost, followed by the supervisor starting from a database backup predating that session.
CONTRACT/attachments.md:212-217 (R-FGZ0Q) explicitly keeps its attachment directory in this case. Absence from a full
listing is sufficient for voice/notice.rs:346-348 under crates/gui/farhelm-gui/src. Lines 379-393 omit the reason and
maybe_uploaded in Place::Gone, and 134-148 give only local storage status. CONTRACT/voice-dictation.md:225-229,289-291
requires the reason and warning until the audio changes or goes to another session. Neither has happened when the user
sees this choice. Compare voice/recordings.rs:293-305, which changes ownership only on sending. Preserve the unknown
result in the gone notice and check its text before redirect. A completed Delete normally removes the file, but absence
alone is weaker.

Suggested bucket: other, lost upload information before deciding on another copy.

Confidence: confirmed by source and specified backup behavior, no execution.

Possible cover: R-A24HN covers actual deletion only. R-3J7J9 requires a gone notice but does not waive R-MC1DX.

Proposed drop: none Attribution correction: 184406a42e4f68bcf4e44d484be29855c9f8370c introduced the gone branch, but it
is the later upload change that added this obligation to the same notice and wired only Place::Session. Coordinate with
speech-3. Their f4 addresses summary wording, not the missing warning in the gone branch.
