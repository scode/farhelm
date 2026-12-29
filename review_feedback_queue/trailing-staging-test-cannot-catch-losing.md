# Staging test cannot catch losing either half of the filename check

Reviewed commit: 95e2e7b42821ce47cd1268fb8513d844c012e882

## TLDR

A cleanup change that starts deleting unrelated temporary files could pass the revised regression test.

## Details

Review release-1/f1 at 95e2e7b42821ce47cd1268fb8513d844c012e882

crates/farhelm-helm/src/provisioning/payloads.rs:50-52,410-414 requires both the .farhelm-stage- prefix and .tmp suffix.
The only unrelated aged regular file at crates/farhelm-helm/src/provisioning.rs:19185-19186,19206-19214 is
.tmp-unrelated, matching neither. Either check alone spares it, so the assertion at 19237-19240 cannot distinguish
either partial guard from the full rule. Add old single-link files matching just the prefix and just the suffix and
require both to survive. The production code currently checks both.

Suggested bucket: other, regression coverage only. Confidence: confirmed by source.

Possible coverage: none
