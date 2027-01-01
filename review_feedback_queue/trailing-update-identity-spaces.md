# Update’s new identity comparison does not visibly spell spaces as required

Reviewed commit: ceb78c6a09e619c44b5359c1a5ca59537163625a

## TLDR

The refusal compares two host IDs but can leave their spacing differences hard to see.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/l10` at `crates/farhelm-helm/src/provisioning/service.rs:576–582`.

Source only. service.rs:576–582 uses manager.rs:828–845 debug quoting for both IDs. Ordinary spaces remain spaces.
farhelm-proto/src/io.rs:518–519 bounds the opaque identity by length. The GUI receives the sentence as a whole,
hosts/refusal.rs:95,240 and hosts/progress.rs:791, so the comparison bypasses gui/farhelm-gui/src/host_text.rs:117–124.
R-ZTSHZ requires visible spacing. Use shared identity spelling for each ID before interpolation and check formatting
against the GUI identity convention.

Suggested bucket: other, presentation contract only. Normal UUIDs have no spaces and no adoption is performed by this
refusal.

Confidence: confirmed by source for accepted strings.

Possible cover: none.

Proposed drop: none.

## Review through e9b79ca5 (identity-1/l2)

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

An ID shown in a setup or Update refusal can look different in Hosts, where the user is asked to compare it. A literal
escape in one ID can look like a space in another.

Review report identity-1/l2 on 6375f55ee296edae4d76d567fd0341072da31d5c

Source confirms the newly added registration and probe paths in
crates/farhelm-helm/src/provisioning/service.rs:4432-4447 call shared_identity at 619-620. It uses peer_text
(crates/farhelm-helm/src/manager.rs:850-870), whose Debug formatting leaves ordinary spaces and literal < intact. Hosts
uses install_id (crates/gui/farhelm-gui/src/hosts/identity/phase.rs:303-307,648-659). Compare the distinct spellings at
crates/farhelm-proto/src/text.rs:425-426. Use escaped_identity from text.rs:320 for compared IDs and preserve that
spelling through the GUI. Check both literal spaces and the literal escape in registration and Update messages. Further
range-end verification confirms the later structured formatting does not fix this. Only DuplicateUninstall receives the
structured value at service.rs:3798-3800. Setup and Update errors take 3823-3825 with None, so
crates/gui/farhelm-gui/src/hosts/progress.rs:589-592 displays ordinary host text. The strict spelling is specified by
crates/gui/farhelm-gui/src/components/CONTRACT.md:261-266. Adjust the peer_text expectation in
crates/farhelm-helm/src/provisioning.rs:8200 onward too.

Synthesis: The same comparison problem extends to the pre-existing mismatch and unverified ID messages in
service.rs:557-565,686-701,715-720. Use the same strict spelling for all of these. The host Update probe at 2320-2339
and confirmation at 4056-4085 intentionally prefer downgrade, schema and upgrade-floor refusals. Those other diagnostics
describe builds, paths or schemas, not compared installation IDs. This finding concerns host provisioning only.
crates/gui/farhelm-gui/src/hosts/menu.rs:839-856 dispatches local release checks separately from host Update (R-TSR6T,
R-FCGYX). No installer change is indicated.

Suggested bucket: other. Comparison and diagnostic inconsistency, no change in actual ID matching.

Confidence: confirmed by source.

Possible cover: R-ZTSHZ, R-JWFRY. The generic formatter predates this change, which extends it to new refusals.

Proposed drop: none
