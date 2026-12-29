# Main terminal can keep telling the user to repair an already repaired folder after the socket disappears

Reviewed commit: 39072d9beefe5e95397abfce5415890f921d62eb

## TLDR

After the folder is fixed, reconnecting can keep showing the old folder problem and repair instructions if the terminal
is still running without its original socket.

## Details

Review hosts-16/l6 at 39072d9beefe5e95397abfce5415890f921d62eb

Under crates/farhelm-supervisor/src/, trace re-adoption of a previously running main terminal with a live process pin. A
refused folder scan at service/core/host_handover.rs:2130-2138 installs NotScanned(UnsafeFolder) via
hosts/registry.rs:154-162 and service/core/host_handover.rs:2242-2250. hosts/terminal.rs:2213-2223,2242-2245 preserves
the process pins. Once the scan succeeds but the address is missing, service/core/host_handover.rs:1755-1756,2177-2183
returns Absent. At :2211-2220,2252 that preserves the entire old reason while either pin requires retention. Every fresh
attach at service/handlers.rs:1871-1873 therefore marks an obsolete repair as necessary even though the folder passed.
R-48MNQ calls for applicable advice and R-JARWN distinguishes a confirmed repair from an indefinite read failure.
Preserve the pins but update the reason to a retryable missing address when keeping a previously unsafe placeholder
after a successful scan. Check the combination of service/core/tests/host_terminals.rs:4372 and :6201, which separately
cover pin retention and folder repair.

Suggested bucket: other, incorrect persistent advice in a rare combined failure. Confidence: confirmed by source only.

Possible coverage: R-DK22X in crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md:74-75,347-350
requires retaining the unavailable handle for Delete. Clarification after checking its test at
core/tests/host_terminals.rs:4372-4400, which checks the pins and continued unreadability. Preserve those properties and
update the attach explanation separately if necessary. The rule does not accept obsolete repair advice.
