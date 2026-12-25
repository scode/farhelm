# The connection attempt counter shows "Attempt 1" for the first two tries

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user watches a host reconnect with Details on. The line reads "Attempt 1" for the first try, then "Attempt 1: waiting
for the next connection attempt" with an error, then "Attempt 1" again for the second try, as if the first had
restarted. From then on the number is one too low, and it never reaches the seven tries that are made.

## Details

Suggested bucket: `other`. It is a small wrong number in a details line.

The helm counts attempts from zero (`crates/farhelm-helm/src/manager.rs`, `connect_phase`, about 5495-5513), and the
value reaches the app unchanged. The app draws `(*attempt).max(1)`
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:494`), so zero and one both become 1.

Fix: show the attempt plus one. The test `a_connecting_hosts_detail_says_how_far_its_attempt_got` in
`crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs` pins 0 as "Attempt 1" and 2 as "Attempt 2" and has to change.

Confidence: confirmed from source.

Possible cover: none found.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
