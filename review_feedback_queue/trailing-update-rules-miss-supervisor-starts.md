# Update rules miss a supervisor that starts answering between planning and recheck

Reviewed commit: 07f0401251fdebf4f3ebb7afb01b5dc71caf21d1

## TLDR

A host silent when Update is chosen can still have its update stopped before installation if its supervisor starts
answering. The new text says only the end of the run can catch the mismatch.

## Details

Review hosts-3/l4 at 07f0401251fdebf4f3ebb7afb01b5dc71caf21d1

In crates/farhelm-helm/src/provisioning/service.rs:2211-2212,2305,2343 an absent supervisor retains the recorded
identity in the plan. The fresh probe at 3890-3937 independently matches a responding supervisor. Lines 4308-4324 reject
a different identity before the installation. Compare the changed comment at 2359-2364 with R-0AYHN. Qualify lines
809-815 with the requirement that the supervisor remains silent or on a different protocol at revalidation. This is a
documentation mismatch, with no change to shipped update behavior.

Suggested bucket: other, incorrect description of when a refusal can happen. Confidence: confirmed by source.

Possible coverage: R-4G4QQ requires a fresh check but does not address the wording.
