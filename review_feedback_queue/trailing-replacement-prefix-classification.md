# A clipped edit can hide the whole removal

Reviewed commit: 58e25fd370c65289499c86b6a5c901406db2703d

## TLDR

A long edit can hide the entire removed side in Tool details even when the line counts are correct.

## Details

Later partial fix. R-BGGMT now carries full counts when known even if clipped. Matching suffixes of retained complete
lines can still erase a side in the drawer. The accepted gap covers cuts inside first lines only.
distant-edits-drawn-as-rewrite shows too much intervening text. See `crates/farhelm-proto/src/direct_agent/CONTRACT.md`
(R-BGGMT: How a diff is drawn), `crates/farhelm-supervisor/src/direct_agent/transcript.rs` (cut_diff).

### Evidence at the reviewed revision

Later partial fix. R-BGGMT now carries full counts when known even if clipped. Matching suffixes of retained complete
lines can still erase a side in the drawer. The accepted gap covers cuts inside first lines only.
distant-edits-drawn-as-rewrite shows too much intervening text. See `crates/farhelm-proto/src/direct_agent/CONTRACT.md`
(R-BGGMT: How a diff is drawn), `crates/farhelm-supervisor/src/direct_agent/transcript.rs` (cut_diff).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `render-2/l1` at `crates/farhelm-supervisor/src/direct_agent/transcript.rs:607-612`.

Synthesis confirms the live path by source only.
crates/farhelm-supervisor/src/direct_agent/acp.rs:4836-4838,4880,6344-6346,6582 fits all supplied drawer bodies.
runtime.rs:1994-2004 publishes the fitted event unchanged for tools, with fit_event returning early at
transcript.rs:250-252 for this small result. The GUI applies the body at
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1267-1275,1297-1299,1313-1315.
crates/farhelm-supervisor/src/direct_agent/transcript.rs:214-225,579-612,619-631 crops each side independently. Consider
a one-line old region, a different first new line, then a copy of the old line, then a new line exceeding remaining
space. With a different final line there is no original common suffix. The two kept prefixes now end in the same
complete line. crates/farhelm-proto/src/direct_agent.rs:1375-1383 strips that suffix when
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2692-2696,2718-2722,2741-2744 calculates counts and rows. This
drops the first removed line promised by R-BGGMT (proto direct_agent/CONTRACT.md:357-364) without either first line
being cut inside. The notice survives. The test at supervisor transcript.rs:2266-2309 specifically requires a nonempty
prefix on each originally nonempty side. Its disjoint old/new names cannot trigger the suffix overlap. This
distinguishes the intended drawn result from merely storing the first line in the event. Verify by reasoning about the
suffix over retained prefixes and require both first lines whenever they differ. Trim the longer prefix further when a
new equal suffix would swallow a side, retaining at least one line on each nonempty side.

Suggested bucket: other, limited to incomplete display of already marked long edits.

Confidence: confirmed by source.

Possible cover: R-BGGMT allows matching first lines cut inside only.

Proposed drop: none.
