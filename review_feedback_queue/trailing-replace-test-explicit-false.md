# The Replace with regression test sends explicit false while the launcher omits the field

Reviewed commit: a957c1f5336a107c9900c2805f59a3760ce3ba9a

## TLDR

The test intended to protect the user's own Replace with choices could pass if the helm stopped remembering them for
requests the desktop actually sends.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `menus-2/f1` at `crates/farhelm-helm/src/sessions_tests.rs:5390`.

crates/farhelm-proto/src/session_requests.rs:185-186 omits false. crates/gui/farhelm-gui/src/launcher/request.rs:873
sets false. crates/farhelm-helm/src/sessions_tests.rs:5385-5391,5435-5443 always supplies the boolean, even for the case
described as without the mark. The round-trip check at 15680-15690 exercises only true. A change defaulting omission to
true would escape these checks while explicit false still worked. Source inspection shows the current default is correct
(crates/farhelm-helm/src/sessions.rs:5057-5058). Verify by comparing serialization and fixture. Omit the field for the
launcher case or serialize both using ReplaceSessionBody.

Suggested bucket: other, test coverage only.

Confidence: confirmed from source, no execution.

Possible cover: none

Proposed drop: none Revision: corrected the launcher field line at range end.
