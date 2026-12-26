# A busy host's menu greys its commands without saying why

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user adds a host, notices a wrong setting and opens the host's menu while setup is still running. Settings, Retry,
Uninstall and Remove are grey. Below them it still says "Try the connection again" or "Connection, appearance, and
permissions". Nothing says that the running setup is the reason, or that the commands come back when it ends.

## Details

`offers` folds work in flight and a running setup, Update or uninstall into one `busy` flag
(`crates/gui/farhelm-gui/src/hosts/offers.rs:579-580`) and turns each command off from it (612-626). The menu passes
only the flag on and keeps the fixed description and help (`crates/gui/farhelm-gui/src/hosts/menu.rs:331-348`, 529-540,
550-560).

Suspend and Resume do replace their help with a reason during a session launch, the greyed Update of this computer
explains itself, and a session's menu gives reasons as well. The ring on the host's icon is the only hint here.

Fix: let the offers carry the reason and show it as the description and help of each greyed command, for example
"Available when the update finishes".

Bucket: `other`. It passes by itself, and the ring usually explains it.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: none found. The plan `host-setup-questions-hold` gives a session launch as the reason in this menu, but
not the host's own work.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
