# Cursor contract now includes commands that can store a resume command

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

The retirement rule overlooks user-written Resume commands saved with Cursor.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `retire/r4`, log line 24, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `CONTRACT/harness-cursor.md:8-10,24-25,52-54`

TLDR: Saved commands that declared Cursor can still have a user-written Resume command. The enlarged rule says none
exists. The app keeps the text, and Restart is correctly unavailable.

Details: The new scope explicitly covers commands, but R-K14V2 says “Cursor and OpenCode launches have no stored resume
command”.

R-FZ2CQ and R-2XND9 in CONTRACT/session-creation.md:108-111 allow a user-supplied command.
crates/farhelm-proto/src/session_launch.rs:231-242,492,510 retain it.
crates/gui/farhelm-gui/src/launcher/draft.rs:123-124,741-742 preserve it for editing, and
crates/farhelm-supervisor/src/agent_kind/mod.rs:2291-2301 states an explicit template is stored but never run.

R-HPYP7 forbids Restart independently of that text. Limit the absent-command statement to built-in agent launches and
mention declared commands can retain one.

Bucket other, confidence confirmed by source, caveat the sentence itself predates this patch and can be read narrowly,
but the new scope names both kinds.

possible_cover: none. proposed_drop: no. Basis: spec scope and summary accuracy. No execution. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61 preserves the contract finding only. Pre-retirement parent
c3b1e7ee64164d7b5623c8398a287f16d0028aae session_launch.rs:185-190,204-242 also accepted an explicit valid resume
command.

At tip the supervisor refuses Restart independently of stored text, and helm sessions.rs:2364-2378,2390-2397,3511-3522
disallows Cursor reuse. The drift/d7 fixture at crates/farhelm/tests/e2e/agent_listing_real_stack.rs:582-587 supplies
None, so its missing post-adoption probe cannot resolve the wording issue. Picker/p3 concerns eligible supported
sessions, separate from a Cursor restart.

## Triage note (Grok (old))

The `grok-build` plan (#5306) retired Grok (old) alongside Cursor. During triage, check whether the Grok (old)
equivalent in the product rules has the same gap and widen the outcome if so.
