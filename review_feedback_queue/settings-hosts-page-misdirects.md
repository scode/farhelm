# The Hosts page in Settings lists no hosts and messages in Settings seem to point to it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Two places are called Hosts: the panel in the main window that lists the machines, and a page in Settings. The page in
Settings holds three switches and the auto-suspend picker and does not say where the machines are. Someone who opens it
to change a server's address is stuck. It is worse in Settings, Recipes: deleting a recipe that a host uses says "A host
uses it. Delete that host in Hosts first, or this will be refused." The word Hosts is right there in the sidebar, and
that page is the wrong one.

## Details

The page is only the three switches and the picker (`crates/gui/farhelm-gui/src/settings.rs:1774-1785`), and its
description is "Host updates, confirmations and auto-suspend" (`crates/gui/farhelm-gui/src/settings/frame.rs:133`). The
recipe editor's messages are at `crates/gui/farhelm-gui/src/settings/recipes/editor/users.rs:46`, `89`, `92`, `122`,
`186` and `189`. The Export & import page has the same wording ("will show Take over in Hosts",
`crates/gui/farhelm-gui/src/settings/transfer.rs:113-114`, `780` and `831`). All are drawn inside Settings.

A fix adds one line or a button to the page saying that hosts are added, edited and removed in the Hosts panel of the
main window, and names that panel distinctly in messages shown inside Settings, for example "in the Hosts panel".

Confidence: confirmed from source.

Suggested bucket: `other`. The user loses time and can still find the panel.

Possible cover: `R-AP3N5` lists a Hosts section and does not discuss the shared name. `R-9BKQW` allows messages outside
its list to name a setting in words only, but these name a place that reads as another place.

This came from the whole-product user-experience review. It was read in source, not run.

After an import this comes at an important step, because none of the remote sessions can be used until the user finds
the right panel. The strings could say "Close Settings, then choose Take over for each host in the Hosts panel", or the
result line could have a button that opens that panel. R-9BKQW lists the messages with such a button and would need this
one added. The queued plan `config-transfer-is-safe` adds a line to the import question that also says "open Hosts" and
needs the same care.
