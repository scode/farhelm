# Answer is blocked while the originating address dialog remains open, including after section switches

Reviewed commit: 6489c61d1b886eefeaece9c8a224f996b2843aca

## TLDR

Users who switch sections while waiting for SSH see Answer behind the dialog but cannot use it. Closing the dialog and
discarding also cancels that question. They must return to Connection.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-1/l7` at `crates/gui/farhelm-gui/src/sign_in/tests.rs:579–613`.

Source only. Narrowed on synthesis because hosts/settings/new_address.rs:275–283 documents an exception on window loss
or reset that can leave an orphan question. The claim concerns a continuous wait in the initiating dialog.
CONTRACT/keyboard-focus.md:57,95–96 (R-1V053 vs R-1Q5TH) promises access at any time while forbidding clicks behind a
modal. CONTRACT/hosts-connection.md:201–203 extends the attention row promise to unsaved addresses. Under
crates/gui/farhelm-gui/src/, hosts/settings.rs:199,938,1310,1366–1371 opens a modal, retains the question across
sections and cancels it on release or discard. layers.rs:54–60 documents the veil. sign_in/tests.rs:579–613 checks a
label, removes the question, completes the save, closes settings, then fabricates another question on the completed
attempt before clicking. That cannot establish access during the original wait despite
hosts/settings/new_address.rs:21–23 saying either place works. Preserve modality, specify the inline exception and offer
a way back to the pending question within settings, or otherwise reconcile these requirements. Verify the active wait
with a section switch and real input routing.

Suggested bucket: other. Inline route remains available.

Confidence: confirmed contract conflict by source.

Possible cover: R-1Q5TH requires modality. R-1V053 has no explicit exception for a question tied to a modal dialog.

Proposed drop: none
