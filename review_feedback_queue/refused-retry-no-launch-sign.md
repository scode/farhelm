# A refused retry can remove a session that ran before reboot. The rule names the loss but does not justify accepting it

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

**Unverified after investigation.** If a reboot interrupts a session before its start is confirmed, a refused repeat can
remove the original session from the list and lose its saved title and launch choices.

## Details

Independent check. store.rs:3700–3715,7254–7276,15709–15738 and core.rs:11616–11630 confirm removal. Pinned
store/CONTRACT.md:489–497 names the exact reboot gap, and store/HISTORY.md:61–64 confirms acceptance. Neither explains
why accepting that loss is preferable. The indistinguishability rationale appears in code, leaving the required
justification in the rule itself unsupported for both proposed drops.

### Source from `checkouts/f1`

Change under review: 59ded198c1b7709f3fab97dc259064d4dca307eb (reviewed change narrows a pre-existing removal path and
documents the residual gap).

Location: `crates/farhelm-supervisor/src/store.rs:3705–3715`

At the pinned head, crates/farhelm-supervisor/src/service/core.rs:11228–11242,11347–11364 allows retry validation when
physical evidence is absent and the row has no address, conversation source or later generation. A changed folder or
launch can cause refusal at :10851–10870. crates/farhelm-supervisor/src/store.rs:3700–3715,7254–7276 treats an
interrupted generation-zero row without those signs as removable while the reservation is pending. The transaction
deletes the row and settles the refusal at :7277–7304. core.rs:11616–11630 removes the list entry after success. Compare
the interrupted cases at store.rs:15709–15738 with R-DS43B. These checks establish the result for that row shape. The
test does not establish the history of any particular interrupted session.

Suggested bucket: highest for potential loss of the saved session record. No evidence of checkout file loss.

Confidence: Confirmed by source and contract for the described state, with no execution. Independent verdict AMBIGUOUS
on whether the loss qualifies for an accepted-gap exclusion. The missing premise is the rule’s own reason for preferring
removal over retaining an ambiguous session. A documented maintainer decision explaining that tradeoff in R-DS43B would
settle acceptance. Otherwise consider retaining ambiguous rows until explicit cleanup.

Possible cover: crates/farhelm-supervisor/src/store/CONTRACT.md:489–497 R-DS43B says “Known gap: a session that ran can
show none of them, for example when a reboot interrupted it before its launch was confirmed, and is then removed.”
spec-lore/crates/farhelm-supervisor/src/store/HISTORY.md:61–64 records acceptance. Those were the basis of the previous
proposed drop, now withdrawn. store.rs:3700–3703,4914–4919 explains that reboot also marks never-launched rows
interrupted. Neither the rule nor the history explains why the loss is preferable, and code commentary does not supply
the rule-level justification required by the brief.

Proposed drop: none
