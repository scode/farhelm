# Uninstall after sign-in can recommend Adopt when another entry already holds the ID

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If the host changes identity while Uninstall waits for sign-in and another entry then connects to that installation,
following the new Adopt advice fails.

## Details

Review report cleanup-1/l11 on ffe35a6840fe7a5050b80636453f9ed59d7535cc

Trace the ordering in crates/farhelm-helm/src/manager.rs:18537–18590. A mismatch remains frozen after another entry
records the reported ID, and Adopt is refused. During a setup question the sessions connection still runs
(provisioning/service.rs:2898–2908,2974–2985). The new recheck at 2784–2796 calls 2765–2778. At 4453–4462 only Duplicate
checks the current holder. provisioning/uninstall_refusal.rs:66–73 therefore recommends Adopt even in that registry
state. Verify against the mismatch case in provisioning/tests/automatic_sign_in.rs:2090–2197 with the manager ordering
above. For a confirmed claim use duplicate_claim (service.rs:4469–4496) and Uninstall’s typed duplicate guidance,
retaining Remove per CONTRACT/hosts-provisioning.md:617–624 R-RZVT2 and CONTRACT/hosts-connection.md:582–590 R-JWFRY.
Leave the actor offer intact.

Pass 2 comparison with identity-1/l3. Share the raw claim check at service.rs:4470–4496, preserving the mismatch when no
holder is confirmed. The Update gate at 4579–4594 returns text. Its claimed_mismatch helper at 4443–4449 renders
shared_identity at 619–636, whose advice can include removing either SSH entry. Uninstall needs its own branch at
2765–2778 to pass raw holder and ID through uninstall_refusal.rs:89–102. Changing only Update or passing its formatted
advice to Uninstall would leave the latter unfixed under R-JWFRY. Check initial Uninstall planning at 2960 as well as
confirmation.

Suggested bucket: other, a failed extra recovery action. Both operations refuse safely.

Confidence: confirmed by source, no runtime observation.

Possible cover: identity-1/l3 covers Update’s separate handler. crates/farhelm-helm/src/manager/CONTRACT.md:468–472
R-K156Q explains the frozen offer, without requiring a new recommendation.

Proposed drop: none
