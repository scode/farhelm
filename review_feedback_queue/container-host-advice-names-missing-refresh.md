# The launcher tells the user to press Refresh for a container host, but has no Refresh

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user picks New container on a host whose Podman check failed. The note and the refusal after Launch say, for example,
"This container host needs a fresh Podman check. Press Refresh." The launcher has no Refresh and no button to where it
is, the Containers page in Settings. Reopening the launcher also starts a new check, but nothing says so.

## Details

The texts are in `crates/farhelm-helm/src/environment/podman_probe.rs` at lines 37, 84, 1470, 1511, 1512 and 1533.
`container_reason` (`crates/gui/farhelm-gui/src/launcher/request.rs:175`) passes them through, and the launcher shows
them on the disabled option, in the note under Container host and as the refusal. Line 938 turns the reason into a
refusal without a link. The Refresh button is at `crates/gui/farhelm-gui/src/settings/containers.rs:491`, and
`crates/gui/farhelm-gui/src/settings/link.rs` has no link to that page.

Fix: word the reasons as "press Refresh in Settings, under Containers", or keep them neutral and let each surface add
its own step. Give the launcher's refusal and note a button to that page, or a Check again of their own.

Confidence: confirmed from source. Suggested bucket: `other`.

Possible cover: R-9BKQW lists the messages that get a button and says that others may name a setting in words only.
These name none. R-2D97P asks only for the reason.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.

The same sentences also show in failed launches and rebuilds. The launcher says "This host needs a Podman check"
(`crates/gui/farhelm-gui/src/launcher/request.rs:164`) while that check is already running. "Checking Podman on this
host..." would be true.
