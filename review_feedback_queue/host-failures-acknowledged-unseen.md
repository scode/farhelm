# Opening Hosts marks every host failure as seen, also those the user never saw

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm treats a failed setup or update as seen because the Hosts panel is open, even when the failing row is off
screen. Two hosts fail; the user presses Details on one, reads it and goes back, and the mark on the other is gone too.
Or the user presses Update all in a long list and one update fails further down: nothing in view changes, and the
session list shows no warning afterwards. The user believes everything was updated.

## Details

In `crates/gui/farhelm-gui/src/hosts/status.rs`, `State::opened()` (about 346 to 352) clears the setup and update
warnings of every host. `HostWarning::follow` (about 297 to 325) and `State::raise` (about 338) set a warning only while
Hosts is closed. `reveal_host` in `crates/gui/farhelm-gui/src/session_list/attention.rs:616-627` opens Hosts for one
host and so triggers the clearing for all.

A failed run does open its own row, and the reason stays readable there for someone who scrolls to it.

Verify: read `opened`, `raise` and `follow`. Fix: raise the warning whatever is open, and acknowledge it when that
host's row has been drawn in view. Or show a line at the top of Hosts that names the failed hosts and leads to them.

Suggested bucket: `other`, because it needs several failures or a list longer than the window, and the reason stays on
the row.

Confidence: Confirmed from source.

Possible cover: R-6V03Q says the mark shows until Hosts opens. It specifies the rule and gives no reason that covers a
row the user never saw.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.

A host that is still on an older version keeps its Update row in the sidebar. A failed setup, or an update that failed
after the new version connected, leaves nothing there. R-QSNZS specifies the same acknowledgement as R-6V03Q and gives
no reason for clearing all warnings at once.
