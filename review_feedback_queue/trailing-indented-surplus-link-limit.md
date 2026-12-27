# Indented surplus rows can activate links past the original line length limit

Reviewed commit: f129acaab7ef978c6849c7d2d7fed7cfe6c01891

## TLDR

On a table line with extra values, a web address or file path can become clickable even though the line is too long to
offer links.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-2/l4` at `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:3275`.

Under crates/gui/farhelm-gui/src/direct_agent/, transcript.rs:3274–3285 drops indentation before storing the surplus
line as Host. Only Cells carries within_link_limit(line). view.rs:6661–6663,6756–6763 passes the shortened literal to
links.rs:188–190 for ordinary recognition. view.rs:7887–7890,7978–7984 supplies its probes. Compare a complete unquoted
row whose original length exceeds the limit by less than its indentation and whose remaining text has a standalone
printed address, with and without surplus cells. R-NFHM0 in direct_agent/INTERNALS.md requires original-line limits.
Preserve eligibility on literal rows as well and omit recognition when over budget. Raw margins are stripped before cell
parsing and regular cells keep the original length check.

Suggested bucket: other, a narrow correctness discrepancy on long malformed rows.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
