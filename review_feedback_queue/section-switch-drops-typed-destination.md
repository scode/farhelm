# Switching section in Host settings silently drops a typed destination or alias

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user edits a host's SSH destination and, before saving, clicks Tunnels to check something. Back on Connection the
row shows the old destination and an Edit button. The typing is gone, and nothing says so. Someone who does not look
closely believes that the new address is saved, and the host goes on failing to connect. The same dialog keeps unsaved
folders, credentials and tunnels, and closing it would have asked first.

## Details

`HostSettingsDialog::show` (`crates/gui/farhelm-gui/src/hosts/settings.rs:1311-1326`) clears the open field whenever the
page leaves Connection and no save is out, without asking whether anything was typed. The reason given is that Escape on
another page must not close a field nobody can see. `dismissed` already ignores a field on a page that is not shown
(`crates/gui/farhelm-gui/src/hosts/settings.rs:326-331`), as it has to for a field whose save was refused, which is
kept.

`switching_away_cancels_an_idle_connection_field` in `crates/gui/farhelm-gui/src/hosts/settings/tests.rs` pins the loss
with typed text. Fix: cancel only a field in which nothing was typed. Keep a typed one, give Connection the dot for
unsaved changes, and let the question on closing cover it, as it does today.

Bucket: `other`. It is a few words of input, quickly typed again, but the loss is silent.

Confidence: confirmed from source and the test. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-48RSY (`CONTRACT/hosts-connection.md`) specifies it: an open Destination or Alias field with no save
out is cancelled, "so Escape on another section never cancels a field nobody can see". That is a reason about Escape. It
does not say that losing typed text is accepted. The plan `host-settings-keep-edits` keeps this sentence.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
