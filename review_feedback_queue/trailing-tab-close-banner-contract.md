# The window banner for a refused tab close lacks its own spec route for duplicate IDs

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A future change to the banner shown after a tab disappears can lose the exact ID without the reviewer being directed to
that requirement.

## Details

Review report identity-3/l6 on 494f4e6eed221c4a42c4adc30910f3ce13f2f722

The layers manifest claims notices.rs at line 29. crates/gui/farhelm-gui/src/notices.rs:904–956 now stores and composes
the structured refusal for this distinct display surface. Reverting that composition to plain host text would still
satisfy general escaping but lose the distinction between spaces and literal escapes. scripts/spec-for
crates/gui/farhelm-gui/src/notices.rs routes only R-07RYQ in security and no hosts-connection part. Pin R-JWFRY and
R-ZTSHZ in layers/CONTRACT.md:6 as in store/CONTRACT.md:6. Synthesis clarification:
terminal/set.rs:3609–3612,3701,3755–3762 selects and builds the reason under terminal/CONTRACT.md's R-JWFRY pin and
whole security part. session_list also implements both parts. The separate effect here is retaining the already built
sentence when the tab vanishes, for both the announced and painted banner (notices.rs:157,195,953–956). R-V5WP6 alone
allows ordinary HostText, and R-53H0K covers persistence rather than spelling. The test
a_duplicate_identity_survives_the_move_from_tab_to_notice lives under terminal/set/tests.rs, so its own routing does not
repair a notices.rs-only change. This is distinct from routing for the original refusal producer. The combined patch
routes both through other modules, masking this omission.

Suggested bucket: other, review coverage only

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
