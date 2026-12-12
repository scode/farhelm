# Older sessions can still wait indefinitely on a background command after upgrade

Reviewed commit: e8c8f0ae711a54939abeca3e16fd4453f046b658

## TLDR

The guidance misses that an already open session can keep waiting indefinitely for background work after upgrade.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `send/s9`, log line 57, reviewed `e8c8f0ae711a54939abeca3e16fd4453f046b658`.

Location — `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:585-588`

TLDR An already-open session adopted from an older checkpoint can still queue the next prompt behind a never-ending
command until Restart. An agent still opening at upgrade can instead take mid-turn prompts immediately.

R-S4ME6 “a session restored from a checkpoint written before the flag existed keeps queueing until its next start or
Restart.” direct_agent/acp.rs:588-615 restores startup requests, :1641,1659-1661,1676 process the opening reply,
:855-871 unconditionally set the flag, :1047-1049 release queued prompts. Already-open checkpoints keep false
(acp/tests.rs:1844 test a_session_restored_from_before_the_flag_keeps_queueing).

At tip GUI direct_agent/view.rs:1407-1412 waits on running turns when false.

R-7SXR6 CONTRACT/harness-antigravity.md:67-68,227-231 lists only permission wait and background status. Mapped docs at
tip website/src/content/docs/docs/agents/antigravity.md:147-151 “a background command alone does not hold it up” and
using/work-in-a-session.mdx:230-235 omit the upgrade exception. Qualify user promise and guidance with Restart for
already-open pre-flag sessions and scope the R-S4ME6 detail and acp.rs:867-870 comment accordingly.

Check both sides of opening at adoption.

Bucket other, confirmed conditional compatibility behavior, exposure depends on use of older build.

possible_cover R-S4ME6 deliberately keeps prior behavior once open, not justification for omitting the caveat.
proposed_drop false. Supersedes initial wording. Synthesis f677bd92fbe8e8a2e05117c293808c31e9ce5f61: proto
direct_agent.rs:413-420 and supervisor acp/tests.rs:1917-1935 confirm intentional false on already-open adoption, and
acp.rs:1397-1415 keeps that value through /clear. The boundary is the opening response (:893-910,1731,1751,1766), not
necessarily the agent reaching Ready. A saved configuring session can also keep false.

R-S4ME6 :664-667 makes false deliberate. Product guidance and that rule’s blanket description are the concern, not
compatibility or a known released population. Other retained, no coverage drop.
