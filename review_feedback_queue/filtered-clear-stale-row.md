# Filtering out /clear during a mode update can bring back a stale row that keeps refusing Enter

Reviewed commit: a54c031a3f46bf7c7c77df22d0ee308fd375c410

## TLDR

Backspacing from a different slash command can show an ordinary Clear after the agent has changed modes. Enter refuses
instead of showing what clearing restores.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review agy/l9 at `crates/gui/farhelm-gui/src/direct_agent/slash.rs:1828`.

Resolved by following a filtered command list. Under crates/gui/farhelm-gui/src/direct_agent, slash.rs:482-500 freezes
ordinary Clear. With /m showing, view.rs:4313-4325 checks only the visible entries and pick via slash.rs:1815-1829.
Backspace to / then type /clear. view.rs:6862 and slash.rs:1918-1927 reuse the catalog, checking only
obsolete_permissions for a permission query. Builtins pass slash.rs:1529-1533, so view.rs:5138-5179 runs the stale
ordinary row and slash.rs:948-955 refuses instead of revealing the new terms. No wrong clear is sent. Recheck
restoration on refilter before presenting the row. Check a mode update while Clear is filtered out and verify fresh
disclosure before Enter per CONTRACT/direct-agents.md:184-186.

Reviewer priority — other, closing and reopening the menu recovers. Confidence: confirmed by source inspection only.

Possible overlap — R-QHC43 preserves menu order at CONTRACT/direct-agents.md:1280-1282 but also requires the restoration
disclosure.
