# A setup failure can remove the inline SSH question before its expiry arrives

Reviewed commit: b0b16174c7669a755f8bd1dc47eb48b798516579

## TLDR

In Add host or an address change, a timed-out question can disappear while the user is still typing instead of waiting
for dismissal.

## Details

Review hosts-14/l1 at b0b16174c7669a755f8bd1dc47eb48b798516579

Static inspection at range end. crates/farhelm-helm/src/ui_channel.rs:279-292,928-955 reads questions then completions
independently. An unrelated refresh can read the still-open question, then the sign-in can expire
(ssh_sign_in.rs:941-943) and publish failure before the second GET. That refresh sends failure without removal.
crates/gui/farhelm-gui/src/hosts/setup_sign_in.rs:208-224,181-185 immediately finishes on failure even with the question
listed. hosts/add.rs:1193-1204 and hosts/settings/new_address.rs:244-261 see expired false and discard the form. A later
removal cannot restore it. Both inline tests send expiry first. Check the reverse ordering, defer completion while its
question remains listed or snapshot completions before questions and emit removals first with failed reads handled.
Synthesis evidence: crates/farhelm-helm/src/provisioning/setup_sign_in.rs:535-555,594-602 publishes failure separately
after SSH ends. crates/gui/farhelm-gui/src/store.rs:67-80 sets the local flag only in the questions event. The tests in
hosts/add/tests.rs:551-552 and hosts/settings/tests/new_address.rs:122-123 both settle that event first, which cannot
exercise a refresh straddling settlement.

Suggested bucket: other, rare loss of the notice in a still-modal editor. Confidence: confirmed by source. No further
effect on user work established.

Possible coverage: none, R-K0SBY and R-D7K2G require keeping the notice.
