# Long options lose the distinguishing text and current marker

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Long model or effort names can hide their distinguishing text and current selection.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l18`, log line 62, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:791-822`

TLDR: Models with long shared names can look identical in the menu, including on hover. The marker showing which is
current can disappear too.

Details: slash.rs:791-807 appends the ID and current marker last. Lines 811-823 constrain the entire label to TEXT_WIDTH
and truncate, with only generic help (“Switch the agent to this ...”). The accessible name still has the full value.
view.rs:2686-2734 also clips the settings line.

R-QHC43 CONTRACT/direct-agents.md:41-44 requires the active setting when advertised. No general prohibition on clipping
inferred from R-SXMET CONTRACT/desktop-chrome-and-ui.md:108-109, which concerns only the quick switcher. Keep the
current indicator outside the truncated span and provide escaped full hover detail or a suffix-preserving ID, then check
long same-prefix labels with real metrics. No misexecution or data loss claimed.

Bucket: other.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: none. proposed_drop: false. Basis: cited source and contract above. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: Narrow the claim to visible usability.

R-QHC43 CONTRACT/direct-agents.md:48-51 names the status line. The menu's current marker is also promised by the mapped
work-in-a-session.mdx:293-294. The model and effort may be present in accessible text even while the suffix is clipped
visually (slash.rs:790-822, view.rs:3090-3137,3152-3164). ACP name and ID come from acp.rs:2822-2831. This is
conditional on sufficient rendered length. No measurement or general claim that truncation is forbidden. Separate from
badge badge10 on launcher choices. Retain other.
