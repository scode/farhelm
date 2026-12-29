# Known-local Mac loopback labels reveal silently despite the disclosure rule

Reviewed commit: dbdbb4828acdc21740a8394d151285b196eade9f

## TLDR

Once the Mac knows a session is local, an early click can show the loopback address without the explanation promised for
Mac loopback links.

## Details

Review chat-9/l7 at dbdbb4828acdc21740a8394d151285b196eade9f

Synthesis resolved the lead as a spec discrepancy. In crates/gui/farhelm-gui/src/, terminal/INTERNALS.md:354-356
(R-E8249) says “A Mac loopback link still explains why it did not open” even on reveal. Compare
direct_agent/CONTRACT.md:648-649 and CONTRACT/open-url-and-tunnels.md:282-289. A local answer maps to Direct at
terminal/tunnels.rs:598-609. Trace an unpresented label press at direct_agent/links.rs:1763-1769 to 1992-2004, where
Direct skips the explanation. tests.rs:18018-18036 under direct_agent checks local opening after presentation only. The
history at spec-lore/HISTORY.md:25-29 describes preserving earlier protections, suggesting the intended exception may be
known-local sessions. If so narrow the rule to unknown and remote, otherwise explain the early reveal for local loopback
too.

Suggested bucket: other — Inconsistent feedback, no unintended navigation. Confidence: confirmed source versus literal
wording, intended breadth uncertain.

Possible coverage: R-47Y29 specifically requires refusals while unknown or remote but does not state a known-local
exception to R-E8249.

Possible overlap with crates/gui/farhelm-gui/src/terminal/INTERNALS.md — R-E8249: A link click needs its whole display
visible and uncovered. The general Mac explanation appears broader than the unknown and remote cases in R-47Y29. No
explicit known-local exception settles the discrepancy.
