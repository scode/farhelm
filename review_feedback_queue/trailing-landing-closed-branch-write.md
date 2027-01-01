# A closed PR’s branch can be rewritten after the records wait or on automatic retry

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Closing a PR during a landing can still leave the rejected branch rewritten on the server.

## Details

Review report tooling-1/l1 on 6658412700db4926d22d6fe497eb4340f03fadf4

scripts/plans-landing/landing.py:835-837 refuses a closed PR initially. If bookkeeping intervenes on main and the
remaining PR is closed with its branch intact, 809-814 accepts an unchanged bookmark and retrieves CLOSED. Unlike the
first attempt, 781-794 uses that reply to prepare and push without checking state. With one remaining PR already based
on main, no retarget is needed. The bookkeeping rebase changes its commit. The closed-state refusal in wait_for_pulls at
699-701 comes only after the push. It prevents a merge. Compare the separate cases at
scripts/plans-landing/test-landing.py:832 and the bookkeeping retry test. Validate the refreshed PR list before retrying
and refresh it after the long records push at 857-861. Synthesis extends this to the first attempt because 829 and
857-861 bracket a potentially half-hour wait with a Git fetch only. Closing without moving the branch evades news(). The
exact claim guard at 784 still applies. This is a PR branch effect. At 694-715 and 794-799 CLOSED stops advancement, and
402-410 independently requires OPEN on main at the prepared commit before each move.

Suggested bucket: other, unwanted maintainer branch update.

Confidence: confirmed by source for a closed PR whose branch remains writable. No execution.

Possible cover: none

Proposed drop: none
