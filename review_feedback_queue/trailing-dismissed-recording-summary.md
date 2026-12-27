# Recording notice rule omits the upload exception

Reviewed commit: 184406a42e4f68bcf4e44d484be29855c9f8370c

## TLDR

The summary still suggests showing a window notice for a recording while it uploads, contrary to the detailed
instructions.

## Details

Later fix names Hide notice and its lifetime in the summary. The detail excludes uploads, but that condition still lacks
a summary qualification. Retain the upload ambiguity. See `CONTRACT/voice-dictation.md` (Summary),
`CONTRACT/voice-dictation.md` (R-3J7J9: Keeping a recording).

### Evidence at the reviewed revision

Later fix names Hide notice and its lifetime in the summary. The detail excludes uploads, but that condition still lacks
a summary qualification. Retain the upload ambiguity. See `CONTRACT/voice-dictation.md` (Summary),
`CONTRACT/voice-dictation.md` (R-3J7J9: Keeping a recording).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-2/f5` at `CONTRACT/voice-dictation.md:39-44`.

R-3J7J9 says a window notice names the recording while its session status is absent. The exception for Dismiss
introduced in #6187 at :242-249 reverses this instruction. A switch followed by Dismiss and another store push must
leave it hidden (voice/notice.rs:379-391), except after proof the session is gone. #6217 added a further exception at
:229-230 for uploads. Qualify the summary to cover only waiting recordings and explicitly point to dismissal,
reappearance and upload cases. The existing session-switch test in crates/gui/farhelm-gui/src/session_pane/tests.rs and
late-suspension test :3881-3896 would catch unconditional reposting.

Suggested bucket: other, contradictory spec guidance. Revision corrects the bucket rationale and pins the dismissal
check at session_pane/tests.rs:3449-3455.

Confidence: confirmed by source only.

Possible cover: R-3J7J9 detail is correct. This is a spec consistency issue.

Proposed drop: none
