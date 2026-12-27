# A late read completion can scroll the reader away from the newly folded reads

Reviewed commit: fabc8273200f73e86a07d0093b1a19bc3b15fb6e

## TLDR

While reading an open stretch of work, a reader can be moved into older output when adjacent reads finish and fold
together.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-1/l5` at `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:822`.

Commit `fabc8273200f73e86a07d0093b1a19bc3b15fb6e` (enabled by b359d2984b8e09a5a88ee5123555a6b15c63d660).

Source analysis confirms the missing fallback. R-Q76YA (src/direct_agent/INTERNALS.md under crates/gui/farhelm-gui)
requires the innermost surviving heading to replace a row lost to collapse. Consider the top at a completed single read,
then a pending read and a separate command, with earlier rows above. When the second completes both read rows become one
closed exploration. In src/direct_agent/transcript.rs:811–839 the outer heading is above top, old.heading is absent,
new.inside(heading) finds the new exploration heading, and both new row ranges are empty. The next command wins instead.
src/direct_agent/view.rs:9431–9447 preserves its former inset two lines down, putting older content at top instead of
the new heading. The test in transcript/work.rs:1725–1733 explicitly expects the next row for an inner collapse,
contrary to the contract. Check both that assertion and a late completion with rows above and below. Return a stand-in
for new.heading when a visible member becomes hidden, retaining the outer fallback when that too goes.

Suggested bucket: other, reading position only.

Confidence: confirmed by source, no execution.

Possible cover: R-Q76YA requires the opposite.

Proposed drop: none.
