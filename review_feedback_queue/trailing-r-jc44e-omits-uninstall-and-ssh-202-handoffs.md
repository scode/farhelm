# Spec text: R-JC44E's 'Only ...' accepted-form list omits confirmed host uninstall and SSH sign-in 202 handoffs

Reviewed commit: 064b172655c6ac1f2e3ac9cbb1306bafc133efa8

## TLDR

No runtime bug, but `R-JC44E` in `farhelm-helm/CONTRACT.md` now lists an exhaustive "Only ..." set of 202 Accepted
responses that omits confirmed host uninstall and interactive SSH sign-in.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### R-JC44E's tightened 'Only ...' accepted-form list omits confirmed host uninstall and interactive SSH sign-in 202 handoffs

Reviewer record `spec-accuracy/f2` (finding, log line 3); location: `crates/farhelm-helm/CONTRACT.md:104`.

Reviewed commit: 064b172655c6ac1f2e3ac9cbb1306bafc133efa8 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none Caveats: Spec-accuracy defect in an internal module contract
(`crates/farhelm-helm/CONTRACT.md` and `crates/farhelm-helm/INTERNALS.md` R-ZAP99); no runtime bug. TLDR: The helm
contract rule R-JC44E was tightened to state an exclusive list of commands that return HTTP 202 Accepted, but omits
remote host uninstall runs and interactive SSH sign-in pending replies, both of which also return HTTP 202 Accepted.
Details: Commit `064b172655c6ac1f2e3ac9cbb1306bafc133efa8` tightened `R-JC44E`'s summary in
`crates/farhelm-helm/CONTRACT.md:104-106` to a closed list:
`Only provisioning, host update, recipe builds, environment session creates and Podman probe refreshes use the accepted form; every other command bounds its host wait...`,
and `R-ZAP99` in `crates/farhelm-helm/INTERNALS.md:73` states
`The accepted form is reserved for the commands R-JC44E names`. However, two other shipped responses in
`crates/farhelm-helm/src/provisioning/http.rs` also return `StatusCode::ACCEPTED` (HTTP 202):

1. Confirmed remote host uninstall (`POST /api/hosts/{id}/uninstall` with a confirmation body) at
   `crates/farhelm-helm/src/provisioning/http.rs:308-313` returns `(StatusCode::ACCEPTED, axum::Json(run))` without a
   reply bound, just like `provision_host` and `update_host`. Because `R-JC44E` lists `provisioning` and `host update`
   separately, `provisioning` reads as host setup/add rather than covering uninstall.
2. Interactive SSH sign-in handoffs (`pending_sign_in` ->
   `(StatusCode::ACCEPTED, axum::Json(PendingSshSignIn { attempt }))` via `provisioning_error`) at
   `crates/farhelm-helm/src/provisioning/http.rs:356-360, 386-392`, used by Add discovery/setup planning
   (`POST /api/hosts/probe`), manual Update planning (`POST /api/hosts/{id}/update`), manual Uninstall planning
   (`POST /api/hosts/{id}/uninstall`), and takeover (`POST /api/hosts/take-over`), and already specified in
   `crates/farhelm-helm/src/provisioning/CONTRACT.md:264-267` (`R-V13MW`, `R-MQHGT`). How to verify: Inspect every
   `StatusCode::ACCEPTED` site in `crates/farhelm-helm/src/` (`provisioning/http.rs:231,267,310,388`,
   `hosts.rs:1844,5801`, `sessions/sandbox.rs:100`, `tensorlake/recipes.rs:724`) against
   `crates/farhelm-helm/CONTRACT.md:104-106,234-243` and `crates/farhelm-helm/src/provisioning/CONTRACT.md:264-267`.
   Fix: Update `R-JC44E` (summary and detail) in `crates/farhelm-helm/CONTRACT.md` to name host uninstall alongside
   provisioning/add and host update (e.g., `provisioning runs (add, update, uninstall)`) and note interactive SSH
   sign-in pending attempts (`R-V13MW`, `R-MQHGT`) alongside recipe builds (Tensorlake snapshot builds and Podman
   container rebuilds), environment session creates, and Podman probe refreshes.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-accuracy/f2` (finding), group `spec-accuracy`, findings log line 3
