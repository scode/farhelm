# A returning host can switch the recovery pane to a remembered shell after the user has already interacted

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A returning host can switch the recovery pane to a remembered shell after the user has already interacted

## Details

### Source from `recovery/l6`

Change under review: 9ae7b6bd3e649070c589c71fe3ae22c6359b3c8b

Location: `crates/gui/farhelm-gui/src/session_pane.rs:657`

Open a previously visited session while its host is unreachable. session_pane.rs:630–636 mounts no set. Press a key on
the unavailable card. When the host returns with a missing agent and the remembered shell listed, :657–678 creates the
set. terminal/set.rs:1306–1309 takes the input mark only now and :1357,1812–1823,1886–1902 immediately consumes it, so
the earlier key cannot suppress restoration. Same issue when a lone recovery card gains a late roster.
CONTRACT/session-view.md:159–164 R-7HFD2 requires no key or click since opening. Carry the opening mark in Mounted and
use it for delayed set creation. Verify by tracing a previously chosen tab through the stale-to-reachable branch. This
newly affects recovery with tabs, even though delayed ordinary mounts already shared the issue.

Suggested bucket: other — unexpected tab choice on delayed recovery, no demonstrated loss. Confidence: confirmed (source
only).

Possible cover: none

Proposed drop: none
