# Chat Send test never checks the claimed prompt attachment

Reviewed commit: 1c862fa6d296c7d09cb713316a7efdae3abcff27

## TLDR

The chat test can pass when the recording disappears without reaching the prompt.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-1/f4` at `crates/gui/farhelm-gui/src/session_pane/tests.rs:5564`.

crates/gui/farhelm-gui/src/session_pane/tests.rs:5564-5598 ignores _agent and _view. It proves the upload bytes and
disappearance of the status after the host returns a path. Dropping the path and calling delivered would satisfy both
assertions without attaching it. Inspect the direct agent request or staged draft as appropriate and assert
/srv/voice.wav and the voice instruction on the intended prompt.

Suggested bucket: other, test coverage only

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
