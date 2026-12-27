# Restored question call loses the group’s open state and reading position after a cut

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

When details arrive late for an answered question, work the user is reading can fold closed as earlier history drops
away.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-1/l10` at `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1586`.

crates/farhelm-supervisor/src/direct_agent/acp.rs:4852–4903 forwards late body reports even after completion. In
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:302–309 a completed empty question call disappears. Open the
adjacent earlier work after that. Lines 2041–2045 mark only those visible members. A late nonempty body (1282–1316)
restores the call in place, so 1872 and 572–584 give it the open group's appearance. Lines 1586–1609 never spread that
choice or reading state to the restored member. An ordinary update skips measurement and a finish only repairs
exploration groups (1954–1964). When the cut at 1004–1005 keeps only this call, neither choice survives. Compare
R-W4Y0S, INTERNALS.md:268–276, and replay inheritance at 928–940. Restore both outer choice and inspection on membership
changes, respecting conflicting choices and excluding non-work.

Suggested bucket: other, recoverable display disruption.

Confidence: confirmed by source, no execution.

Possible cover: neighbouring l7, independently validated. Distinct from sole-call disappearance l6.

Proposed drop: none.

### work-2/l7 — Late details restoring a question call can lose the surviving work’s open state after a cut

`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1586`

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202` (corrected attribution: this later commit introduced absorption into
b359d2984b8e09a5a88ee5123555a6b15c63d660's work groups)

When a completed question tool later gains output, it can appear inside work the reader opened but fold shut and resume
scrolling when earlier work is trimmed.

Source resolves the lead. crates/farhelm-supervisor/src/direct_agent/acp.rs:4721-4736,4867-4902,6578-6589 forwards late
content for ended calls. In crates/gui/farhelm-gui/src/direct_agent/transcript.rs:302-309,1282-1301 that can make an
omitted question tool work again. Consider a command followed by this empty call and its settled answer. Open the
command group after the call disappeared. A late body on the call rejoins it to the open command via :567-585 and
transcript/work.rs:249-276, but :1586-1609 skips even exploration inheritance on nonfinish and never propagates outer
choices or inspection. Cutting just the command loses both (:1003-1006, :638-677 on replay). Check
tests/questions.rs:2148-2181 with the body arriving separately and a snapshot retaining the tool. Handle changes in
absorption on every update and propagate work and inspection to the whole joined group before any cut, respecting
conflicting choices. Count changes of grouping separately from actual new output.

Suggested bucket: other, needs late content and a cut.

Confidence: confirmed by source, agent frequency unknown.

Possible cover: R-W4Y0S and R-Q76YA. Related to l4, the reverse membership transition.

Proposed drop: none Synthesis cross-reference added because work-1/l10 identifies the same restoration and cut. Count
once.
