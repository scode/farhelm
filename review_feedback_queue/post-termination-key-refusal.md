# A rejected key after termination skips the host's forget question

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If Tensorlake rejects the key partway through Delete sandbox, Hosts can tell the user to retry without offering to
forget the entry.

## Details

### Source from `sandbox-keys/l10`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/hosts.rs:1043`

Relative to crates/farhelm-helm/src/tensorlake/. CONTRACT/tensorlake-hosts.md:192-199 (R-ZSN74) includes rejection or
refusal of access to a snapshot. A timely 401 after a successful terminate, for instance on snapshot deletion, takes
hosts.rs:1043-1075 and 1223-1254 to Unavailable. Only initial lookup and termination use settle (reach.rs:146-154).
../hosts.rs:1853-1864 needs DeletionUnconfirmed to offer the question. hosts_key_tests.rs:247-289 checks text from the
helper directly, not route classification. Preserve the distinction between Auth and ordinary failures throughout
cleanup and identify what is still unconfirmed. Recipe machine sweeps similarly convert later Auth via reach.rs:108-114
and build.rs:1545-1571. No assumption of permanent partial permissions is needed for the missing offer on the first
refusal.

Suggested bucket: other, a retry after revocation will normally get the offer on the first request

Confidence: confirmed by source for a mid-operation Auth reply, no observed vendor behavior

Possible cover: none

Proposed drop: none
