# Shutdown can skip awaiting listeners already removed by the tunnel watcher

Reviewed commit: 6e2f7dc0b62d94066eed85da8e8ce3690b3a6a20

## TLDR

If Farhelm quits during automatic cleanup, host connections can shut down before local tunnel tasks finish.

## Details

Review hosts-4/l5 at 6e2f7dc0b62d94066eed85da8e8ce3690b3a6a20

crates/farhelm-helm/src/lib.rs:1746-1754 drops watch when shutdown wins the select. tunnels.rs:189-205 removes the
entire batch before awaiting the first stop. Cancellation there drops the entries, whose Drop requests abort without
joining (lines 102-113). The subsequent shutdown at 245 cannot join those removed entries, so the normal relay drain at
438-439 need not complete before manager shutdown as R-05VEM requires. Check shutdown with a pending stop as in the
controlled close test at 1346. Signal the watcher to stop and await its current cleanup before shutting down tunnels.

Suggested bucket: other, shutdown ordering only, abort still requested. Confidence: confirmed by source for loss of
ordering, no lasting port leak claimed.

Possible coverage: none

Scope correction: the ordering promise is specifically in sessions/CONTRACT.md:207-209. Entry::drop aborts every removed
task, and dropping accept_loop's JoinSet also aborts its relay tasks (tunnels.rs:102-113,405-439). This only loses the
join barrier. A local port or socket may finish closing during host teardown instead of before it. No established
visible malfunction, continued service after quit, or durable leak. Keep as other solely for the explicit order
guarantee. Desktop lifetime: crates/farhelm-desktop/src/lib.rs:288-300 requests helm shutdown without waiting for it.
macOS normally exits before the final checkpoint (store/INTERNALS.md:111-115). Process exit releases sockets in any
event. The ordering defect concerns the embedded shutdown sequence if it runs, with no evidence of any extra wait or
listener left behind for the desktop user. The desktop comment at crates/farhelm-desktop/src/lib.rs:906-919 confirms
macOS exits inside the event loop without the bootstrap join. Linux joins the monitor but lacks the Mac tunneled-link
feature. This confines the practical Mac effect to teardown before process exit.
