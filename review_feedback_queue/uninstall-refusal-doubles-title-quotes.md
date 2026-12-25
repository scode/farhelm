# Uninstall lists running sessions in doubled quotation marks

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user chooses Uninstall while sessions still run on the host, which is the most ordinary refusal. The dialog lists
them as ""fix login"", ""say \"hi\""". It looks broken, just where the user has to match the names with their session
list.

## Details

`require_no_running_sessions` puts quotation marks around `peer_text(&session.title)`
(`crates/farhelm-helm/src/provisioning/service.rs:4399-4404`), and `peer_text` already returns a quoted and escaped
string (`crates/farhelm-helm/src/manager.rs:828-851`). The test for this refusal only looks for `"alpha"`, which doubled
marks satisfy, and the app's own test texts show single marks that the helm does not produce.

Fix: leave out the outer marks. The sentence could also say which sessions are running and which only have a terminal
tab open, since the remedy differs.

Bucket: `other`. It is cosmetic, but in a common message.

Confidence: confirmed from source. Main has changed nearby uninstall texts since then, not this one, as of `f3cacd97a`.

Possible cover: none found.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
