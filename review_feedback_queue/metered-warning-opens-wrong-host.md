# The amber metered-hosts button opens a healthy host, not the one it warns about

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has three sandboxes that cost money while they run. Two are in use, and the third has no sessions left. The
button turns amber and says "3 running. 1 has no sessions. Open Hosts to check." They press it, and Hosts opens at the
first sandbox, which is fine. They may suspend or delete the wrong one, or go through all of them.

## Details

`Billing::read` keeps only `first`, the first counted host in registry order, and plain counts of empty hosts and failed
deletions (`crates/gui/farhelm-gui/src/session_list/host_rail.rs:394-405`). `words` names no host (427-449). The press
reveals `first` (505-508). `ink` turns amber for an uncertain, empty or failed host (452-458).

Fix: while the button is amber, reveal the first host that causes it, and name that host in the help when there is only
one.

Bucket: `other`. It needs two or more billed environments, and Delete asks and names the sandbox.

Confidence: confirmed from source for the host it opens. That a user then acts on the wrong one is likely, not
established. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-K8ZS0 (`CONTRACT/hosts-ui.md`) specifies "A press opens Hosts at the first counted host in registry
order". It gives no reason and does not accept this effect.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
