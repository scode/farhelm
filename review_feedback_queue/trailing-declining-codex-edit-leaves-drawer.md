# Declining a Codex edit leaves its drawer closed even with the full request retained

Reviewed commit: 4202cc9c28b46500c00eb1f7758f80980186f53e

## TLDR

An edit the user rejected can stay folded or count as a failure.

## Details

Review codex-9/l5 at 4202cc9c28b46500c00eb1f7758f80980186f53e

crates/farhelm-supervisor/src/direct_agent/codex/requests/permissions.rs:214-219,252 supplies RejectOnce but no
tool_call for any request. projection/tools.rs:271,315 maps a declined edit to Edit and Cancelled.
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1473-1494 only marks refusals with a tool_call, so :2856-2862
keeps that drawer closed. R-F20D9 at GUI CONTRACT.md:735-744 expressly includes rejected edits. Pass the matching
projected root tool ID at intake and preserve it through adoption. Check live and replayed root edit declines through
the actual request builder. The GUI fixture at transcript.rs:5078-5119 supplies an association directly. This is
independent of missing command exit codes.

Suggested bucket: other, wrong fold and potentially misleading failure count. Confidence: confirmed by source for
declined edits.

Possible coverage: none

Synthesis: The missing association directly contradicts R-5B6V2 at
crates/farhelm-proto/src/direct_agent/CONTRACT.md:264-269. projection.rs:132 and projection/tools.rs:18 already provide
the root item key and minted stream ID. Keep child calls outside the root transcript. This issue applies to live
retained evidence without depending on replay trimming.
