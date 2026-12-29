# Lost Delete test can check the port while the watcher is still closing it

Reviewed commit: 6e2f7dc0b62d94066eed85da8e8ce3690b3a6a20

## TLDR

The new test can report a failure even if the tunnel shuts down correctly.

## Details

Review hosts-4/l8 at 6e2f7dc0b62d94066eed85da8e8ce3690b3a6a20

crates/farhelm-helm/src/tunnels.rs:1931-1940 accepts any feed wake (including the host refresh) and checks list
emptiness, then 1994-1999 requires connection refusal. Lines 189-205 remove the entry before awaiting stop. Even on a
single thread, the test future can resume between watcher removal and the accept task dropping the socket at 438. A
connect can start on a still-bound port. The other test at 2020 waits for the live relay to end first. Check task
ordering against 102-108 and 298-315. Acquire and release mutation after observing absence before probing the port.

Suggested bucket: other, potential false test failure only. Confidence: likely, actual scheduling and connect result
unobserved.

Possible coverage: none
