# Waiting headers for matching titles sound identical, and the spec is ambiguous about requiring IDs alongside titles

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Screen-reader users cannot distinguish two requests from different identically titled sessions on one host without
opening them.

## Details

Review report approvals-1/l1 on 9331652f87a6619ef79e90e3643487d5f75895ff

Source confirms approvals/model.rs:595-609 selects a title instead of the target ID.
crates/gui/farhelm-gui/src/approvals/region.rs:1070-1105 also omits the requester ID for a title and constructs the
accessible name solely from those fields. In approvals/region_tests.rs:548-590 the exact expected name excludes both
IDs. Compare the resulting names when titles coincide but session IDs differ. Include the complete strictly spelled
references in the accessible name independently of the visual title choice, and pin this case. No execution.

Suggested bucket: other, the header only opens the card.

Confidence: confirmed ambiguity and identical names by source. Synthesis narrows the contract claim.
CONTRACT/agent-cli-approvals.md:88-93 says “give the whole values and complete entry-prefixed IDs in the accessible
name”. At :493-497 it instead says “A session is named by its quoted title or, without one, by its shortened bare ID”
and “including any complete entry-prefixed ID”. crates/gui/farhelm-gui/src/components/CONTRACT.md:261-267 requires the
complete accessible spelling of an abbreviated ID. That rule alone does not require an ID alongside a title. Clarify
both sections together if IDs should only accompany untitled sessions. The consequence is limited to choosing a header.
Expanded cards and answers keep their own identities.

Possible cover: R-8H1WV

Proposed drop: none
