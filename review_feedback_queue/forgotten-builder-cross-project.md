# A forgotten builder can replace a different project's unanswered create in the ledger

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Reusing a recipe name across projects can silently leave the new builder running and billing after Delete.

## Details

### Source from `sandbox-keys/l9`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/build.rs:1157`

Paths relative to crates/farhelm-helm/src/tensorlake/. build.rs:158-178 gives both incarnations the same name. Forget
under an inaccessible key (1740-1779) drops the machine locally, leaving it running.
../environment/recipes.rs:1134,945-979 allow recreating the recipe. A new project can build at the free name, and a lost
reply plus failed immediate lookup leaves its create recorded (build.rs:1022-1065). Switch back to the first key. With
no set-aside record, records.rs:137-142 allows that key to answer by name. build.rs:1157-1178 replaces the second
project's pending record with the first ID and sweeps it. Subsequent recipe deletion can succeed with nothing pointing
to the new billed machine. R-HEJ53 and R-0JKHE. Restrict recovery to the sender or verified same project even without
set-asides. build_key_tests.rs:265-290 covers only a still-recorded older machine.

Suggested bucket: high because the billing record disappears without consent for the new machine. No user session shown
on builders.

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
