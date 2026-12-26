# Some refusals name hosts by an internal number the app never shows

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Some refusals read 'host 7 identity is Some("old"), not the expected "new"'. The app shows names and never numbers, so
the user cannot tell which host is meant.

## Details

The store's errors print host numbers (`crates/farhelm-helm/src/store.rs:2762`, 2857, 2887, 2895 and 2911), and
`IdentityMismatch` prints optional values in debug form.

Verify: read those texts and follow `provisioning_error`, which passes them on unchanged. Fix: look up the host's shown
name where the reply is built, and explain the identity mismatch in plain language.

Suggested bucket: `other`, because the states are uncommon and the advice is otherwise right.

Confidence: Confirmed from source for the texts and their route. The identity case needs a particular timing.

Possible cover: R-JWFRY requires the entry that holds a machine to be named 'by name', so it supports the finding. The
refusals of a host that is listed twice name the other entry since `plans/queue/host-updates-land-safely.md`, PR 3.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
