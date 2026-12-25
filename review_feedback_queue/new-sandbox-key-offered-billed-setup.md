# Add host offers billed sandbox setup with an SSH key that cannot be registered yet

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user adds their first Tensorlake sandbox. While checking, Farhelm creates its SSH key, then shows the plan and the
billing. Nothing in the plan says that the new key must first be registered with Tensorlake. The user approves, billed
work starts, and setup stops with an error about the key. A small note at the bottom says that a new key must be
registered, without saying how or where, and it shows on every visit, also to users whose key has worked for months, so
it is easy to ignore.

## Details

`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:946-949` calls `ensure_host_key` exactly when no usable key
exists, so the helm knows at that moment that the key is new. Neither the reply nor `setup_disclosure`
(`crates/farhelm-helm/src/environment/mod.rs:605-652`) says so.

The note is the constant `probe_note` (`crates/gui/farhelm-gui/src/environment_ui.rs:273-279`), drawn in Add host's
footer whenever the API key is saved (`crates/gui/farhelm-gui/src/hosts/add.rs:1595-1601`). It does not depend on
whether the SSH key exists. The failure text is `AUTH_REFUSED_MESSAGE`
(`crates/farhelm-helm/src/tensorlake/ssh.rs:182`), and the failed host's row has no link to Settings.

New sandbox does better: `setup_words` (`crates/gui/farhelm-gui/src/environment_ui.rs`, about 1096) names Settings,
offers a button to it, and is dropped once a recipe has a built snapshot (R-DHHS2).

Verify: follow a probe with no key through to the plan. Fix: when the check created the key, stop and show the
registration command or a link to Settings before offering the plan. Otherwise show the note only while there is no key,
with the same reminder and button as New sandbox.

Suggested bucket: `high`, because it is the normal first use of this kind of host, it starts billed work that cannot
succeed, and it leaves a failed host behind.

Confidence: Confirmed from source. That Tensorlake refuses an unregistered key rests on the product's own error and
reminder.

Possible cover: R-Y8MF7 requires Add to disclose a possible new key before the check, and it does. R-DHHS2 covers the
launcher's reminder. `plans/queue/sandbox-launcher-polish.md` changes the launcher and not Add host.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
