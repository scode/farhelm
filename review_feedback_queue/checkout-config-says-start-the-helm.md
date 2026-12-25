# The checkout settings command tells the user to start "the helm", which no command does

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user runs the checkout settings command over SSH on a remote host, or with a mistyped state folder. It answers that
there is no helm database and to start or update the helm first. There is no such program to start: it runs inside the
desktop app, on one machine. Nothing says to run the command there. If the command is older than the app, it gives the
same advice, although the app is the newer side and updating it changes nothing.

## Details

`HelmStore::open_existing_inner` (`crates/farhelm-helm/src/store.rs:6625-6654`) has two texts. A missing file gives "no
helm database at …" and then "start (or update) the helm first, then retry". Any other version, older or newer, gives
"start (or update) the helm to create or migrate it", from one `version != SCHEMA_VERSION` check. All five verbs of
`checkout-config` pass them on (`crates/farhelm-helm/src/checkout_config.rs:1755-1761`). The help of `farhelm helm`
itself says that the helm runs inside the desktop app and "nothing here starts one".

Fix, one text per case. Missing: "No Farhelm settings on this machine. Run this on the computer where you use the
Farhelm app, after opening it once, or check --state-dir." Older: open the Farhelm app to update it. Newer: this
`farhelm` command is older than the app and has to be updated. Tests in `crates/farhelm/tests/checkout_config_cli.rs`
(54-56, 74-76, 99-102) and in `checkout_config.rs` pin the present phrase.

Suggested bucket: `other`, because the command is rarely used and nothing is lost.

Confidence: confirmed from source for both texts. How often a command is older than the app is not known.

Possible cover: R-XXY10 and R-YBCRR require the refusal, not its words. R-0GZCQ asks for an actionable error.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.

After an update, before the app has been opened once, the command speaks of schema versions instead, though opening
Farhelm is the whole remedy. The same change should cover that text. R-D81RN is the rule to compare.
