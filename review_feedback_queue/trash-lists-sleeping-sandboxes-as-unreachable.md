# Trash shows every suspended sandbox as an unreachable host whose trash cannot be checked

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has six sandbox sessions, five of them suspended to save money, and opens Trash to free space on their own
machine. Besides that machine there are five cards saying "Count unknown" and "This host isn't reachable, so its trashed
checkouts can't be checked or deleted." The user may think the sandboxes are broken, or resume and pay for them to look
for trash. Deleting a session there normally erases its checkout and puts nothing in Trash.

## Details

`shows_host_section` (`crates/gui/farhelm-gui/src/trash/dialog.rs:779-785`) keeps a card for every host that is not
connected, and one sentence serves them all (`:875-880`). The list is built from every registered host, without looking
at whether it is a session's own sandbox or container (`trash.rs:421-449`).

The same sentence is shown for a host that is connecting, needs a sign-in, needs an update or belongs to another
Farhelm, though the app knows those states (`crates/farhelm-proto/src/ui_channel.rs:1386-1489`) and the Hosts panel
names them with a remedy.

A user's Delete in a sandbox or container discards the checkout (`R-NZZMZ`, `R-0KDNY`). An agent's Delete inside its own
sandbox still moves it to that sandbox's trash (`R-G6MD5`), so leaving these hosts out altogether would hide a rare real
case.

A fix leaves out suspended sandboxes and containers with nothing known in their trash, or lists them in one quiet line,
and shows other hosts' real state.

Confidence: confirmed from source.

Suggested bucket: `other`. It is confusing and noisy, and nothing is lost.

Possible cover: `R-DNR1S` says that unreachable hosts stay visible in Trash, without a reason and without mentioning
suspended sandboxes.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
