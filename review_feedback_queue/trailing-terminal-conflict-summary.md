# The tab-open rule’s summary omits the required conflict response for a missing main terminal

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

An implementation following only the summary could tell clients the session is missing when the session still exists and
only its terminal is gone.

## Details

Review report terminal-2/f1 on 7d76aaa10edd7d70cb24e85a3051b4cc81093e34

Corrected the range-end NotFound citation after tracing the connecting wait.
crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:116-118 says “an ended host is the restart gap and an
unreadable one refuses the open.” Lines 374-376 now require “Refuse the open as a conflict even when Restart is
unavailable (R-3XDE5, R-1B2H0).” A surviving plain command session with no terminal meets the summary if New terminal
refuses with NotFound, but that violates the detail and crates/farhelm/tests/e2e/tab_lifecycle_edges.rs:101-114. The
code correctly distinguishes no session (core.rs:17045-17052) from no terminal (core/host_tabs.rs:140-149). Put that
Conflict requirement in the summary too.

Suggested bucket: other, a spec-only interoperability omission

Confidence: confirmed by source inspection only.

Possible cover: R-HHQBD

Proposed drop: none
