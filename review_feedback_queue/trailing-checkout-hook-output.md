# A verbose checkout hook can hide its own failure from the startup transcript

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

Long checkout hooks can hide their own failure message from the startup transcript.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `ready/r26`, log line 71, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `CONTRACT/checkouts.md:674-680`

TLDR A failed checkout can leave the first progress lines on screen but omit the reason the checkout stopped.

Details: R-20EX4 CONTRACT/checkouts.md:676-680 says “their output reaches the session’s surface as notices” and “stay
when a stage or the agent’s own setup fails, since they then say what went wrong”.
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md R-8SQ2T:255-256 (tip :275-276) also calls for visibility while
starting. launch.rs:308-318 routes launch output to stderr and :2167-2196 runs a user-configured post-clone hook. After
40 short nonblank lines the hook can report an error and exit unsuccessfully. Even the extra stage failure printed by
abort_preparation at :2554,2563 falls outside direct_agent/runtime.rs:83-87,580-603, which admits only the first 40
lines as notices. The tail goes to the status excerpt. :663-670 emits exit without the tail. Tip
f677bd92fbe8e8a2e05117c293808c31e9ce5f61 runtime.rs:593-615,676-683,1284-1297 still does this. The new failed-run
display keeps only notices it received (GUI direct_agent/transcript.rs:713-724 at review). Keep bounded trailing
diagnostics and indicate omissions, or surface the final stderr excerpt on failed setup.

Check a failed verbose post-clone stage with a distinct last line.

Bucket other, confirmed by source only. The cap predates the patch, the newly specified reason for keeping notices on
failure does not account for it. The launch sentinel or session list may still identify the failed stage. No replay,
large transcript, legacy adoption or incomplete line required, unlike restore/r21, r12 or the r25 hypothesis.

possible_cover bounded transcript not reached and no explicit exception for this earlier cut. proposed_drop false. The
parent of the reviewed commit, CONTRACT/checkouts.md:673-676, already promised output as notices. The amended rule adds
the specific failure-retention rationale at :677-678. This is an existing implementation limit missed by the amended
spec, not a new reduction in output.
