# Refused host actions name hosts by internal numbers the app never shows

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user reinstalls a machine and adds it again under another address. Later they choose Adopt on the old entry. The
dialog answers "adopting host 2's new identity: host 7 already holds identity ...; host 2 cannot adopt it". Hosts are
shown by nickname or address everywhere else, and no screen shows a number. The user cannot tell which entry is host 7
or that the old entry can simply be removed. Refusals of Retry and Take over use the same style, for example "host 2 is
not registered".

## Details

Suggested bucket: `other`. After the dialog is closed, the row turns into the duplicate message, which does name the
other entry.

The texts are in `crates/farhelm-helm/src/store.rs`: `HostNotFound` near 2661, `IdentityClaimed` at 2718 and
`StaleAttempt` near 2736. More are in `ManagerError` (`crates/farhelm-helm/src/manager.rs:1661-1687`), some with
internal phase words. `adopt` adds the prefix "adopting host N's new identity"
(`crates/farhelm-helm/src/manager.rs:3625`). `http_error` sends the whole chain, and its comment says that the UI shows
this body verbatim (`crates/farhelm-helm/src/lib.rs:1885-1899`). The app shows it as the reason in the refusal dialog
(`crates/gui/farhelm-gui/src/hosts/refusal.rs`) or as the row's error line. The comment above `IdentityClaimed` calls
this the usual shape of a reinstalled host that was added again.

Fix: resolve display names before the text leaves the helm, as the store already does for a nickname collision, and say
"this host" for the host acted on. Word the claimed case like the duplicate row, for example: "build-box" is already the
entry for this machine. Remove one of the two entries. `crates/gui/farhelm-gui/src/hosts/remedies/tests.rs` uses these
texts as fixtures.

Confidence: confirmed from source for the texts and their display.

Possible cover: R-K156Q specifies that the row becomes a duplicate on the next attempt, and R-JWFRY that the row then
names the other entry. Neither speaks of the refusal's own words. `identity-refusal-shown-as-host-error.md` is about
setup and Update.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
