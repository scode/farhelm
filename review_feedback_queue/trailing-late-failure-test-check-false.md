# Late failure test can check for a false success before the publisher has finished

Reviewed commit: 18aa6cde20a484aca4c5b8ca105ce93ccb94cb6c

## TLDR

The test can miss a regression where a lost answer also signals success and clears the waiting message.

## Details

Review navigation-5/l4 at 18aa6cde20a484aca4c5b8ca105ce93ccb94cb6c

crates/farhelm-helm/src/sessions_tests.rs:3560-64 promises neither outcome advances the counter. At :3634-49 it waits
for a fresh notice, then at :3698-3704 checks once, ending the fixture after the lost reply.
crates/farhelm-helm/src/notices.rs:834-842 wakes observers inside the database call. The detached task at
crates/farhelm-helm/src/sessions.rs:4676-4695 awaits that call before processing any success key. Thus a notice can
already be readable before an erroneous key is applied. A subsequent attempt may expose this for a refusal, but the lost
answer is always last (:3607-10). Verify by comparing the two wake points with the assertion. Synchronize on completion
of the publication task or also assert the absent success key at the classification boundary. No runtime failure
observed.

Suggested bucket: other, incomplete regression coverage only. Confidence: confirmed from source ordering.

Possible coverage: none
