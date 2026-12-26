# Two hosts with the same short name cannot be told apart in the attention list or the filter

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has devbox.east.example and devbox.west.example, without aliases. After a release both rows say "devbox ·
Update available", each with an Update button that starts without asking. They want to update only the idle one and have
to hover over each row to find out which is which. Filtering by either shows a chip that says "devbox".

## Details

`attention_name` uses `short_name` (`crates/gui/farhelm-gui/src/hosts/identity.rs:46-49`, 85-100), which keeps the first
label of the host name and drops the user name. It never looks at the other hosts. The filter chip and the empty message
use the short name too (`crates/gui/farhelm-gui/src/session_list/filters.rs:615`, 723). The two hosts also have the same
default icon. Hovering gives the full identity, and the Hosts panel shows the full name.

Fix: when two listed hosts share a short name, show the full display name for both in these places.

Bucket: `other`. An alias or an icon of its own settles it, and hovering tells.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-G048R (`CONTRACT/hosts-connection.md`) says "Short names may coincide and are display only". It gives
no reason and says nothing about telling such hosts apart.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
