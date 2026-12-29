# A stale Answer press can start a new SSH connection retry when the question expires

Reviewed commit: de61bc055404a995a832cd3d573f54440b6c5954

## TLDR

Someone trying to open a waiting sign-in question can instead start a new connection attempt.

## Details

Review hosts-4/l9 at de61bc055404a995a832cd3d573f54440b6c5954 (pre-range, remains after #6670)

crates/gui/farhelm-gui/src/session_list/attention.rs:1046 passes the displayed state but sign_in.rs:531-553 uses it only
for the label. At 588-615 the handler chooses the action from the live question and host. If the question was withdrawn
and the host went to SignInNeeded before the new state was presented (crates/farhelm-helm/src/manager.rs:5696-5698), the
prior Answer handler now sends Retry. hosts/remedies.rs:217-230 guards only against a switch to machine deletion.
R-DT3YT requires carrying command-determining state. Check the question expiry transition before presentation and bind
the presented mode and question ID, ignoring a mismatch.

Suggested bucket: other, an unwanted retry, no deletion or answer submitted. Confidence: likely, depends on presentation
timing.

Possible coverage: R-9ZQ3Y describes both actions separately, no stale-action exception found.
