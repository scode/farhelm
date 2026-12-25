# Retry on a connected host drops the working connection without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user opens the menu of a green, connected host from the keyboard and presses Enter on the first item, or clicks
Retry to see whether the host is all right. The host goes back to "Connecting", and its open terminals detach and attach
again. Nothing said that the connection would be dropped.

## Details

`offers` gives Retry in every state except a running deletion (`crates/gui/farhelm-gui/src/hosts/offers.rs:622`), and
the menu's focus starts there. Its words are "Try the connection again" and "Reconnect to this host now"
(`crates/gui/farhelm-gui/src/hosts/menu.rs:334-338`). The helm's part is a real reconnect: "drop whatever connection it
has, reload its row, and attempt it again from scratch" (`crates/farhelm-helm/src/manager.rs:3700-3705`).

Retry is useful on a connected host that misbehaves, so it should stay. Fix: on a connected host, call it "Reconnect",
with "Drop this connection and connect again" below, and do not start the menu's focus on it.

Bucket: `other`. The interruption is usually short, and the sessions keep running.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: none found.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
