# Adding a machine that is already listed under another address gives an unreadable refusal

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has 'devbox' in the list and later adds the same machine by its IP address or another SSH name. After the sign-in
Add host answers 'host 3 already holds discovered identity "6f1c..."'. Hosts have names in the app, never numbers, and
the user has not heard of identities. Nothing says 'this is the same machine as devbox, which you already have', so it
looks as if the machine or Farhelm were broken, and there is no way on.

## Details

`register_probed_ssh_host` (`crates/farhelm-helm/src/store.rs:8803-8827`) finds that another entry holds the reported
identity and returns `IdentityClaimedBeforeRegistration`, whose text is at `crates/farhelm-helm/src/store.rs:2729`.
`provisioning_error` (`crates/farhelm-helm/src/provisioning/http.rs`) and `http_error` pass it on unchanged, and Add
host shows a refusal's words as they are (`crates/gui/farhelm-gui/src/hosts/add.rs:553`).

The neighbouring text for a destination that is already listed names the entry the way the user sees it
(`AlreadyAdded`), so the pattern exists.

Two machines cloned from one disk image also report the same identity, so the words must not claim more than is known.
Verify: follow those places. Fix: for example 'This machine answers as "devbox", which is already in your list. Use that
host, or change its SSH destination in its settings.'

Suggested bucket: `high`, because it is an ordinary thing to do, and the answer is a dead end that names nothing the
user knows.

Confidence: Confirmed from source.

Possible cover: R-JWFRY says that for two entries reaching one machine Farhelm names the entry that holds it 'by name'.
This text does not, so the rule supports the finding. `aliased-host-add-refused-for-destination.md` concerns a clash of
names and not of machines.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
