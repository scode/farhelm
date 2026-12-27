# An upload failure can redirect Discard to a different, unseen recording

Reviewed commit: 882d219372c3d4d2c7739e587decf0503026deb9

## TLDR

While the user is looking at a newer recording, a failed upload can bring an older recording back under the same Discard
button and delete the wrong speech.

## Details

R-5NHH8 could allow early input delivered before presentation, and R-G9KB0 retains that exception. The report does not
establish a subsecond bound on the presentation delay. Neither first-click protection nor R-NX2GG settles irreversible
substitution. Retain for judgment. See `CONTRACT/helm-connection.md` (Summary), `CONTRACT/helm-connection.md` (R-G9KB0:
Input acts on the frame shown), `CONTRACT/helm-connection.md` (R-5NHH8: Sub-second early input).

### Evidence at the reviewed revision

R-5NHH8 could allow early input delivered before presentation, and R-G9KB0 retains that exception. The report does not
establish a subsecond bound on the presentation delay. Neither first-click protection nor R-NX2GG settles irreversible
substitution. Retain for judgment. See `CONTRACT/helm-connection.md` (Summary), `CONTRACT/helm-connection.md` (R-G9KB0:
Input acts on the frame shown), `CONTRACT/helm-connection.md` (R-5NHH8: Sub-second early input).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-3/l7` at `crates/gui/farhelm-gui/src/voice/overlay.rs:543-577`.

crates/gui/farhelm-gui/src/voice/recordings.rs:568-589 skips an uploading older A, showing waiting B. On definitive
failure A becomes first again (687-706). A key event such as key-up while dirty draws A without presenting it
(vendor/gpui/src/window.rs:7249-7254). Mouse down before presentation hits that rendered tree (7169-7182). Additional
source confirmation: vendor/gpui/src/window.rs:4404,4442-4458 separates draw from present, and
crates/gui/farhelm-gui/src/components/button.rs:1512-1515 and components/mod.rs:479-490 add no presentation check. The
recording-specific element ID protects only a switch between down and up. Here both go to A, even if presented between
down and up. In a roomy terminal the controls are bottom aligned (voice/overlay.rs:405-440) and both bars have the same
controls. Lines 543-577 install A's unguarded handler. voice/recordings.rs:548-560 removes A from memory and disk, even
if no upload published. session_pane/tests.rs:5409-5434 covers only a change after mouse down. Bind bar actions to a
presented recording with prompt.rs:1269-1276 shown_before_press (R-G9KB0, R-DT3YT).

Suggested bucket: highest, actual deletion of a different recording that can be the only copy.

Confidence: confirmed by source ordering, no runtime exercise.

Possible cover: R-5NHH8 permits early input as delivered but R-G9KB0 requires the shown target and R-NX2GG does not
cover irreversible local deletion.

Proposed drop: none

Synthesis: Distinct from speech-1/l4 (old live Cancel handler reads the new capture) and speech-2/l2 (two completed
clicks after reflow). Here one ordinary click begins against an already replaced, unpresented handler for a kept
recording. No second click or lookup of current capture is required. The proposed fix must check presentation at press
even with a stable recording ID.
