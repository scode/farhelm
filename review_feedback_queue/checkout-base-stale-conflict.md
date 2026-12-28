# A new base equal to the last occupied checkout candidate can stay stuck on the old conflict

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

When numbering runs out, applying a template using that last displayed name as a new base can leave the launcher
reporting the old conflict even with the next folder free.

## Details

### Source from `templates/l13`

Change under review: 10497694c7d7eda9fea35f578902477d552a620f (#6294, incomplete fix, preview cache predates it)

Location: `crates/gui/farhelm-gui/src/launcher/view/checkout.rs:379`

Under crates/gui/farhelm-gui/src/, launcher/draft.rs:1497-1506 stops after review-50 is taken. A name-only template
setting the base to review-50 (templates/apply.rs:731-735) resets the counter at launcher/draft.rs:1525-1534. The title
remains review-50. launcher/view/checkout.rs:372-393 keys previews by effective title without the base or numbering
policy. launcher/view/latest.rs:65-74,84-88 retains the failed answer on an equal key, and
launcher/view/checkout.rs:708-715 only advances when a new response arrives. No preview of review-50-2 follows. The same
collision exists for a typed occupied name converted to a base of the same spelling. Compare R-M7QSN
CONTRACT/checkouts.md:124-125,642-645. Include the numbered base in preview identity or reconsider cached occupancy on a
changed base. templates/apply_tests.rs:1638-1660 checks the draft title only and uses distinct visible titles.

Suggested bucket: other, needs manual intervention to restart numbering. Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none

Revision: verified key equality and retained failure, including the changed-base case addressed by #6294.
