# The per-send window test passes with one shared acceptance count for both messages

Reviewed commit: 6a14eb78efda24869ad0080499f599da11513e97

## TLDR

A regression could tell a user that an older message definitely never arrived when it may have arrived. The test named
for each send’s individual window would miss it.

## Details

Review messages-8/l8 at 6a14eb78efda24869ad0080499f599da11513e97

Source only. crates/gui/farhelm-gui/src/direct_agent/outbox.rs:562-581 seeds both sends at count 100. Lines 840-865 echo
b without advancing that count and expect the same result for both missing IDs in every case. Even using the last known
count for all pending messages would pass this test. Lines 671-688 test a single delayed write. R-A70GF requires the
count at each send. Inspect the comparison at lines 515-519, which currently uses the individual count correctly.
Strengthen the test with an intervening unrelated saved notice advancing the count so one missing ID falls just outside
the 64-acceptance window and the other just inside. Assert different outcomes by ID.

Suggested bucket: other, a test coverage defect only. Confidence: confirmed by static fixture and assertion analysis.

Possible coverage: none.
