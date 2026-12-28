# A retry that overlaps adoption can write the previous installation’s manager back to the entry

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Adopting a replacement host can leave it labelled as managed by the old host’s Farhelm and keep it out of automatic
updates.

## Details

### Source from `host-connection/l2`

Change under review: 6e604e9dd1fe1ccd54c834e66159f0b1a6abeb8c

Location: `crates/farhelm-helm/src/store.rs:10644`

Source ordering at range end in crates/farhelm-helm/src. hosts.rs:2247,2309 expose adoption and retry. An idle mismatch
does wait (manager.rs:5377), but after a retry wakes it the actor awaits a reload at :5064 before replacing the visible
mismatch at :5684. Adoption can still snapshot it at :3683. With the old installation answering again, the retry can
obtain its ownership refusal (:6532-6565) before adoption publishes its nudge. If adoption commits first but its
continuation has not yet run, the actor can pass :5176 and write Other at :5388 after store.rs:10808 cleared the record.
store.rs:10643-47 explicitly discards the current identity and checks only unchanged paths, destination and Tailscale.
The publication guard cannot roll back this write. A later skew with no owner report retains it (:5316-5345). Serialize
the write with adoption and check incarnation, or compare the expected identity in the transaction including
first-contact handling. Check by tracing the two continuations across adoption commit and manager publication.

Suggested bucket: other, rare misleading owner and suppressed update. Confidence: confirmed by source for the Other
write. Synthesis resolves the scheduling premise. lib.rs:834-835,974,1043-1044 places retry outside the mutation
ownership layer. manager.rs:14393-14425 also explicitly exercises retry during an outstanding adoption. Retry can finish
reading the original row (:7495-7500) while the visible mismatch is still present, before the actor resumes and sets
Connecting. Adoption snapshots that mismatch, then awaits the store (:3697). While that transaction holds the database
the actor can resume with its old row, or resume after commit before adoption is polled again. The same-protocol old
host's refusal with a matching recorded identity requires no claimant lookup (:6545-6565). After :4783 finds no nudge,
:5388 writes even if adoption now publishes and nudges (:3753-3782). No pending nudge or incarnation guard is checked
within the write. This ordering only requires the two tasks to be scheduled independently. No execution observation. No
lost work established.

Possible cover: R-F3K7T crates/farhelm-helm/src/store/CONTRACT.md:209 and R-39HEM require adoption to reset the record.
Proposed drop: none.
