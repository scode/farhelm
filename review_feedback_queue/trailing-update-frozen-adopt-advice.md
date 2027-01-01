# Update still recommends Adopt for an already frozen mismatch after another entry claims that ID

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Update can recommend adopting an ID that Farhelm already knows belongs to another entry. Following the advice gets a
refusal.

## Details

Review report identity-1/l3 on 6375f55ee296edae4d76d567fd0341072da31d5c (incomplete fix, earlier gate predates the
range)

The sequence in crates/farhelm-helm/src/manager.rs:18537-18590 leaves a mismatch frozen while another entry claims the
reported ID. Before Adopt, Update is available on ordinary SSH entries
(crates/gui/farhelm-gui/src/hosts/offers.rs:660-674). crates/farhelm-helm/src/provisioning/service.rs:2286-2291 refuses
before the new check at 4512-4517. The mismatch branch at 4584-4586 goes straight to the Adopt advice at 686-692. Reuse
claimed_mismatch here too for confirmed holders, leaving the actor's existing offer intact per R-89MR5. Verify by
tracing the manager test's state at 18580 through the early Update gate.

Synthesis: The same early gate runs again at confirmation, including after setup sign-in
(service.rs:4034,4045,4547-4554). It bypasses the newer claim check at 4056-4063 just as planning does. A stored
Duplicate does use the lookup at 4587-4593. This is distinct from the build and schema precedence on fresh probes
(R-89MR5). The affected action is remote host Update, not the local release check or installer
(crates/gui/farhelm-gui/src/hosts/menu.rs:839-856). The UI can still offer Adopt until a refusal, as R-K156Q describes.

Suggested bucket: other. A misleading remedy with a safe refusal.

Confidence: confirmed by source.

Possible cover: R-K156Q permits a stale Adopt offer until attempted. R-89MR5 preserves it. Neither requires recommending
it in Update's refusal.

Proposed drop: none
