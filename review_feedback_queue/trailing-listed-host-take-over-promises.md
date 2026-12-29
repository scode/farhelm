# Listed-host Take over promises removal even when credential cleanup may fail

Reviewed commit: 3c00935aaa3d6e32b901f7f81077a7204d4f6762

## TLDR

The confirmation says any credential set to None is removed, although a failed delivery can leave the previous copy in
place.

## Details

Review hosts-13/f2 at 3c00935aaa3d6e32b901f7f81077a7204d4f6762

crates/gui/farhelm-gui/src/hosts/remedies.rs:88-102 selects Listed for nonlocal rows. hosts/add.rs:695-710 qualifies
removal only for local and newly added hosts. Compare CONTRACT/environments-credentials.md:406-414 (R-42X20) and
crates/farhelm-helm/src/credentials/CONTRACT.md:404-418 (R-VFXDK). Cleanup is due on connection, not guaranteed by
accepting ownership. Say Farhelm tries to replace or remove delivered files and name the Claude and Codex endpoints
(R-T95MM). Keep the last-copy warning. Assert that qualification for a listed host in hosts/remedies/tests.rs:220-239.

Suggested bucket: other, inaccurate completion promise, no additional loss established. Confidence: confirmed from
source.

Possible coverage: R-T95MM summary uses similar shorthand, R-42X20 explains the limitation. Synthesis extension: correct
CONTRACT/hosts-connection.md:126-128 as well. Its unqualified “Choosing None removes the corresponding copies” conflicts
with best effort in R-42X20. Lines 686-689 already use “tries” for new hosts.
crates/farhelm-helm/src/manager.rs:6633-6644 attaches the SSH delivery lease without requiring successful removal.
provisioning/credential_delivery.rs:419-429 tracks individual failures. The listed test can reject an omitted warning
but accepts both absolute and qualified wording.
