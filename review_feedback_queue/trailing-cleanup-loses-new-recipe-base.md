# Saving a recipe during snapshot cleanup at the reviewed revision

Reviewed commit: 76422b73b66ba35abe30742e1a1a8f5c0e2d27c6

## TLDR

At the reviewed revision, a recipe saved during cleanup could lose its base. Later changes protect ordinary saves on the
same helm. No current recurrence has been established.

## Details

The independent check rejected treating the old exception as current. It separately found that R-NEGBF now protects
ordinary same-helm saves through per-snapshot claims. This is a historical report retained for that disagreement. No new
failure of those claims was established.

### Evidence at the reviewed revision

The independent check rejected treating the old exception as current. It separately found that R-NEGBF now protects
ordinary same-helm saves through per-snapshot claims. This is a historical report retained for that disagreement. No new
failure of those claims was established.

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `folders-1/f1` at `crates/farhelm-helm/src/tensorlake/hosts.rs:801`.

At the reviewed revision, crates/farhelm-helm/src/tensorlake/hosts.rs:745–759,801 and
crates/farhelm-helm/src/tensorlake/orphans.rs:303–316 read recipes once before deleting snapshots.
crates/farhelm-helm/src/environment/recipes.rs:1214–1226 permitted a concurrent save after that read. The original
acceptance in crates/farhelm-helm/src/tensorlake/INTERNALS.md:509–520 and
crates/farhelm-helm/src/tensorlake/CONTRACT.md:693–700 covered both recorded sandbox and leftover cleanup. The
disagreement concerns whether that acceptance still supports exclusion. Current INTERNALS.md:541–553 and
CONTRACT.md:800–808 in the same directory supersede it. The independent assessment identifies a separate basis for
exclusion in the later fix. Each deletion now claims its snapshot against ordinary recipe saves on that helm, including
during leftover cleanup (CONTRACT/environments-recipes.md:754–768,
crates/farhelm-helm/src/tensorlake/hosts.rs:1075–1114, crates/farhelm-helm/src/tensorlake/orphans.rs:307 and
crates/farhelm-helm/src/environment/recipes.rs:983,1083–1108,1460,1506). Retained as a historical finding. Configuration
import and forgotten outcomes remain separate exceptions. This record establishes no continuing instance of the original
race through either exception.

Suggested bucket: highest, snapshot loss at the reviewed revision.

Confidence: Confirmed by source at the reviewed revision. Later correction and its limits are based on the independent
source and contract assessment. No execution.

Possible cover: R-PEHDG and R-BY75T at the reviewed revision. Superseded acceptance and later fix as detailed above.

Proposed drop: none
