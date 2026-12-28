# Pending host recovery can delete a different project's same-name sandbox

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A rare name collision after forgetting a host can delete that old sandbox and its sessions while leaving the intended
sandbox untracked.

## Details

### Source from `sandbox-keys/l6`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/hosts.rs:981`

Paths relative to crates/farhelm-helm/src/tensorlake/. ../provisioning/tensorlake_add.rs:159-180,524,883 uses a stable
tag, slug and four random hex digits. After forgetting an unreachable running host in A, another Add with the same slug
in B can reuse the name. An ambiguous create leaves only the name. Under A's key, hosts.rs:981-1041 accepts the old ID,
replaces B's record and terminates A's sandbox. reach.rs:143-149 accepts every success. hosts_key_tests.rs:368-390
removes the other same-name machine before testing. Require evidence of the sending project before replacing a pending
binding under a different key. This predates the patch in part, but the new Forget path now permits name reuse while the
old sandbox is still running.

Suggested bucket: highest because a collision can terminate unrelated user work. The scope of the name-based
authorization needs review.

Confidence: confirmed source path conditional on a random suffix repeat

Possible cover: CONTRACT/tensorlake-hosts.md:27 R-2GEDF explicitly recovers by exact name. CONTRACT/security.md:398-402
R-8HR8Y treats reserved names as Farhelm's. Neither explicitly discusses losing the other project's outstanding create
or consent to delete another host's sessions under R-MSEN9.

Proposed drop: none
