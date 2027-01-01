# Frozen Update test can pass after a host probe or inspection despite claiming refusal before contact

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A regression contacting a host before rejecting Update could pass the test that promises to catch it.

## Details

Review report identity-1/l5 on 6375f55ee296edae4d76d567fd0341072da31d5c (expanded test retains an earlier blind spot)

crates/farhelm-helm/src/provisioning.rs:6477-6625 checks refusal words and an empty operations log for frozen mismatch
and duplicate states, including after the ID changes hands. The fake records actions at 640, but probe increments probes
at 799-804, installed_version writes asked_programs at 826-833, and inspect reads the scripted outcome at 843-849
without recording an action. Moving the refusal after probing but before mutation could satisfy all assertions. Check
zero probes on both backend instances and track inspection calls explicitly. Production currently checks first at
crates/farhelm-helm/src/provisioning/service.rs:2286-2308.

Suggested bucket: other. Test coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
