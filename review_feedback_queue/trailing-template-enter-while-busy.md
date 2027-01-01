# Enter can save a template while the same Save button shows busy during a pending preference write

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

With an unrelated preference change still pending, Save can be disabled while Enter in a field submits the very same
draft.

## Details

Review report templates-2/l4 on 3816a07e90b17a243ecc8e0f837905cc530f80d9

Source trace under crates/gui/farhelm-gui/src/. An approval card can open a tunnel warning over an edited template and
its request can end before the preference write settles (approvals/tunnel.rs:18-28,119-128,168-176 and
terminal/tunnels.rs:960-981). templates/dialog.rs:1650-1669 counts every pending preferences operation for the footer,
and templates/editor.rs:1611,1634 makes Save busy. The field remains editable (editor.rs:1021-1023). Enter at
editor.rs:1897-1901 calls dialog.rs:639-648, where writing at 484-492 ignores that same pending write if this opening
has never changed a shortcut (394). The template has its own key at editor.rs:1075-1079,1152-1154. Check both predicates
with the same operation set. Share one availability check for the two submission routes. The mismatch is in the UI. No
concurrent server execution or Settings draft being sent out of turn is claimed. Synthesis checked #7535
(10e444ef500d7d959812222e241d0f9490316fc1). settings.rs:1121-1127,2613-2627 and settings/editing.rs:1147-1163 guard only
the Settings dialog’s own save loop. R-2743Q and R-MBG7X cover Settings pages and closing saves. The warning above
Templates is independent. store/CONTRACT.md R-RY5HT and R-XMES4 keep preference and template work on separate keys. No
Settings save need remain open for this path.

Suggested bucket: other, rare inconsistent availability, no wrong target established. Confidence: confirmed by source
and contract. Updated after checking approvals/INTERNALS.md:134-144 (R-CJBKS explicitly preserves this pending state)
and operations.rs:539-546,1548-1555 (admission excludes only the same key).

Possible cover: R-KJ5VF, R-1RSBF, R-MFVYP. #7535 does not cover Templates.

Proposed drop: none.
