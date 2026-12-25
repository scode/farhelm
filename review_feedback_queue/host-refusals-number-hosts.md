# Some refusals name hosts by an internal number the app never shows

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Some refusals read 'host 7 already has a provisioning operation in flight' or 'host 7 identity is Some("old"), not the
expected "new"'. The app shows names and never numbers, so the user cannot tell which host is meant.

## Details

`Busy` (`crates/farhelm-helm/src/provisioning/http.rs:30`) is returned when an automatic update claims the host while
the user's Update is still checking it. The store's errors print numbers too (`crates/farhelm-helm/src/store.rs:2558`,
2651, about 2697, 2718 and 2736), and `IdentityMismatch` prints optional values in debug form.

Verify: read those texts and follow `provisioning_error`, which passes them on unchanged. Fix: look up the host's shown
name where the reply is built, and say what is running.

Suggested bucket: `other`, because the states are uncommon and the advice is otherwise right.

Confidence: Confirmed from source for the texts and their route. The busy and identity cases need a particular timing.

Possible cover: R-JWFRY requires the entry that holds a machine to be named 'by name', so it supports the finding. The
refusals of a host that is listed twice name the other entry since `plans/queue/host-updates-land-safely.md`, PR 3.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
