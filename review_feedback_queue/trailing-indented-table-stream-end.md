# An indented table stays unfinished while an unindented following line streams

Reviewed commit: f129acaab7ef978c6849c7d2d7fed7cfe6c01891

## TLDR

Copy table can remain unavailable and final column sizing can wait throughout the next paragraph, even after the agent
has clearly left an indented table.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-2/l10` at `crates/gui/farhelm-gui/src/direct_agent/table.rs:104`.

Under crates/gui/farhelm-gui/src/direct_agent/, table.rs:86–110 rejects a line with a different margin but breaks before
completing the open table whenever the line lacks a newline. Correcting the earlier line reference, lines 152–155 then
use ended=false. Consider a complete four-space-indented table followed by unindented ordinary text already containing a
pipe. No append to that line can restore the required prefix. CONTRACT/direct-agents.md:780–788,805–808 (R-PW8TS) ends a
table on different indentation and requires final sizing once no more rows can join. This is distinct from a partial
matching row without its pipe or a mere pause. transcript.rs:3205–3216 still reports growing, grid.rs:429–445 uses that
for sizing and view.rs:7825 omits the button required at INTERNALS.md:602. Check the unfinished margin case alongside
table.rs:389–401, which checks only finished input. Complete the table once the prefix irreversibly rules out its
margin, allowing for incomplete quote marks and indentation.

Suggested bucket: other, a temporary delay until a line break or reply end.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
