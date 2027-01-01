# Templates reports a number shortcut as unassigned while its menu shows a stored owner

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A shortcut can point to a missing template. Templates now says nothing is assigned, but the key menu names the
assignment that choosing the key will move.

## Details

Review report templates-2/f1 on 236ccd2bf12972465568fd8b0ee28378568d1e5f

Source only. Under crates/gui/farhelm-gui/src/templates/, dispatch.rs:519-536 collapses an absent target and absent
binding for direct presses. dialog.rs:153-166,188-191 then uses sequence.rs:462-464 even for a stored assignment.
Compare dialog.rs:1585-1592, which displays the stored owner, and dialog_tests.rs:522-535
(a_pushed_binding_retires_the_hint_only_when_its_template_exists), which keeps the same hint with a different-case
owner. Synthesis confirmed the test compares the complete hint before and after that push, then requires it to disappear
once the exact owner arrives. Verify by tracing the same map through both lookups. Distinguish missing targets or say
the shortcut has no available template. Keep the binding hint.

Suggested bucket: other, conflicting instructions without a wrong launch. Confidence: confirmed by source.

Possible cover: CONTRACT/templates-quick-launch.md R-1PGRT permits a missing owner, R-DBAH9 calls for a hint. Neither
requires claiming the key is free.

Proposed drop: none.
