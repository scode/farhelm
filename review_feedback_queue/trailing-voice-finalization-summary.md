# Voice summaries omit automatic upload after leaving during finalization and the bar on inserting into a reopened chat

Reviewed commit: 4bf393c9e39aa2d8d7bb916d33008e971e5d7f50

## TLDR

Someone following the short rules could leave a sent recording waiting locally or put its words into a chat the user has
since reopened.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-3/f3` at `CONTRACT/voice-dictation.md:32-58`.

Compare CONTRACT/voice-dictation.md:32-38,48-58 with :178-182 and :355-357. Leave just after Send before the last
buffer, then return before upload completes. Continuing an existing upload does not require starting one in this case. A
currently visible and usable chat does not reveal the earlier departure. The details require automatic upload and
keeping the result out of the draft. Include both conditions in the summaries of R-2P4J5 and R-27FD6 so a summary-only
reader preserves them.

Suggested bucket: other, specification guidance gap.

Confidence: confirmed by textual comparison only.

Possible cover: none

Proposed drop: none

Synthesis: Concrete summary repairs using the unchanged details at lines 179–181 and 356–358. Append to R-2P4J5 “After
Send but before the last audio arrives, leaving or agent exit still starts upload without typing. Connection loss or
host suspension waits for another Send.” In R-27FD6 add “the user left before capture finished even if now back,” before
“or no slot is left”.
