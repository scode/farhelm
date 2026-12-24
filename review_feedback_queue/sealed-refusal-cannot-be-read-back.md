# One saved refusal kind can be written but not read back, and the test meant to catch that omits it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm saves why it refused a create, so that a retry gets the same answer. One kind ('this environment is being
deleted') can be written but not read back, and the test that says it tries every kind leaves it out. Nothing shipped
saves that kind today. If a later change did, a retry would get an internal error instead of the original answer.

## Details

Bucket: `other`. Test gap and a latent decoding defect with no route to the user today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-store-4/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/store.rs:14516`

error_kind_column (store.rs:1101-1124) maps ErrorKind::Sealed to "sealed" and TakenOver to "taken_over".
error_kind_from_column (store.rs:1129-1143) has an arm for taken_over but none for sealed, so it bails.
every_reservation_outcome_shape_round_trips (store.rs, list at about 14516-14531) says in its doc 'Every `ErrorKind` is
exercised so a new variant with no on-disk spelling fails here rather than in the field', but lists 8 kinds and omits
TakenOver and Sealed (enum at crates/farhelm-proto/src/lib.rs:522-610). It cannot fail for the reason it claims. How to
verify: compare the two match blocks and the list. Fix: add the "sealed" arm and build the test's list from an
exhaustive match.

Route checked: refuse_when_sealed (service/core.rs:9545) is called at core.rs:9437 (inspect-only, returns), 9564
(check_create_launch) and 13227 (Restart); the tab-open check is core.rs:15342. After check_create_launch fails,
create_session_admitted records the refusal only when its kind is Conflict (core.rs:9649-9655), so Sealed is returned
unrecorded, as the encoder's comment says. The fresh refusal at core.rs:9317 always records CheckoutConflict. No shipped
writer of "sealed" was found.

Confidence: confirmed from source.
