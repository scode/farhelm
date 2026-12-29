# Stop approval for an exited session omits the background job warning required by R-A4QZ1

Reviewed commit: e44ba28b589d2f922f7564a17a4e7c22b19a7052

## TLDR

Approving an agent's request to stop an already exited session can end background jobs without the card saying so.

## Details

Review lifecycle-8/l1 at e44ba28b589d2f922f7564a17a4e7c22b19a7052

CONTRACT/destructive-consent.md:301-311 explicitly requires help covering jobs after exit and cites the Stop/Delete card
test. The change updates only Delete. crates/farhelm-helm/src/agent_requests.rs:628-647 offers Stop and forwards
approval, with an exited target covered at 9030-9040. crates/farhelm-helm/src/approvals.rs:938 supplies Exited.
crates/gui/farhelm-gui/src/approvals/model.rs:680-685,955,976-990 says Stop ends the main program even if restarted and
possibly tabs. With zero tabs and an exited program this leaves the actual cleanup unexplained. Compare the warning at
:902 for Delete. Include the cleanup warning in both Stop scope variants and assert the exited zero-tab card text.
Synthesis: the test cited by R-A4QZ1, crates/gui/farhelm-gui/src/approvals/model_tests.rs:1402-1459, actually pins
Stop's old exhaustive fact list without that warning, with facts unavailable. Only the Delete branch tests the new
disclosure. R-1K60C protects changed tab counts, independently of these jobs. No retargeting analogous to Trash Delete
all is needed to trigger this omission.

Suggested bucket: other. Missing required disclosure. R-A4QZ1 explicitly includes leftover jobs within consent, so no
additional unauthorized teardown established. Confidence: confirmed by source.

Possible coverage: R-A4QZ1 authorizes cleanup but requires disclosure.
