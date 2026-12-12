# A reattached transcript can label an earlier approval with a new question and answer

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

A shortened transcript after Restart can pair an old answer with a new permission question that is still waiting.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `restore/r27`, log line 87, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:272-297,451-471,499-509`

Reviewed commit 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf, with restart carry in
5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f. TLDR After Restart the transcript can say a user chose an option on a question
that is actually still waiting for their answer.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 in crates/farhelm-supervisor/src/,
service/core/direct_agents.rs:1756-1778,1893,742-743 and direct_agent.rs:117-123 carry history but create a new driver.
direct_agent/acp.rs:457,1955-1968,1995-2008 reuses p0 and o0 from the previous run. A session/resume preserves its old
PermissionResolved. The retained suffix in direct_agent/transcript.rs:435-449 can start after the corresponding
PermissionRequested but at or before the resolution. When the new run's first question is pending on reattach, GUI
direct_agent/transcript.rs:272-286 seeds seen_asks from that pending question before applying the earlier run's events.
:456-471 uses its title and option label to render the previous resolution at :954-958, even when the original choice
meant something else. The separator at :499-509 comes too late to correct this.

R-F20D9 crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:239-240 “the transcript keeps one line recording the
answer”. Replay the history with a separate per-run lookup, discard it on the separator and install the snapshot's
pending requests after replay.

Check a clipped previous resolution and a current question using the same generated request and option IDs.

Bucket other for an incorrect history line, source confirmed given a cut between request and answer and an overlapping
pending ID. No new approval, no wrong button dispatch, no claim of real-world frequency or execution. Distinct from r5,
ready/r18, send/s27 and s30, which concern active actions or tool details. Existing lookup left out of the reviewed run
separation.

possible_cover ordinary history loss can explain a missing original label, not substitution of another run's.
proposed_drop false. Reviewed revision GUI transcript.rs:272-297,451-471,499-509,947-952.

At tip acp.rs:2336-2345 stores only the generated identifiers in the resolution.

R-TK73X CONTRACT/sessions-restart.md:251-254 keeps the older history in the resume case. GUI transcript.rs:1817-1846
checks the label only with a complete request immediately before the answer. A later PermissionRequested for the new run
arriving during the same snapshot replay cannot relabel the already built Item::Permission. The false line appears above
the separator. This is an inaccurate historical record, not a claim that the current question is automatically resolved.
