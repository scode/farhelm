# The interrupted-session Delete warning is absent from agent-requested Delete cards despite the new every-entry-point wording

Reviewed commit: 5851f69d1c605400955c319ce2880a68a534622f

## TLDR

When approving another agent's request to delete an interrupted session, the user gets no warning about losing the
chance to resume it in Farhelm.

## Details

Review lifecycle-8/l4 at 5851f69d1c605400955c319ce2880a68a534622f

CONTRACT/sessions-delete.md:85-91 now says “From every entry point” and requires explaining resume loss.
crates/farhelm-helm/src/agent_requests.rs:3171-3199,3247 reads the status but groups tabless ended targets under
NothingAlive. crates/farhelm-proto/src/approvals.rs:348-358 carries no interruption flag.
crates/gui/farhelm-gui/src/approvals/model.rs:709-728,902-909 gives only the target, cleanup and checkout facts. Compare
session_list/delete.rs:272-292. Check an approval-required request for an interrupted target. Explain loss of resume on
Delete cards generally or carry the original snapshot fact. Clarify scope if only direct desktop controls were intended.
Synthesis: sessions-delete.md:8-11 spans GUI and helm. The list of row/header/shortcut/bulk at :87-90 specifically
qualifies the open-tab rule. The interruption sentence lacks that qualifier. agent_requests.rs:3195-3212 forwards
exactly the original target and guard, so this is a disclosure issue, separate from substituting targets or missing late
root checks. A general conditional warning avoids consulting live state in the handler. StopStatus::Interrupted at
approvals/model.rs:953 belongs to Stop only.

Suggested bucket: other. The user still explicitly agrees to deletion of this session. No additional deletion
established. Confidence: likely. Omission confirmed by source, applicability of “every entry point” to the card is the
open interpretation.

Possible coverage: CONTRACT/agent-cli-core.md R-WEFWM specifies other disclosures without excluding this one.
CONTRACT/agent-cli-approvals.md R-050NV waives certain cards, outside the case here.
