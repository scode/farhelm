# Two managed-checkout retry tests cannot detect a duplicate checkout record

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Two tests promise to catch a bug where repeating a 'new checkout' request leaves a duplicate ownership record behind.
They would still pass if it did. No user-visible fault is shown; the product code looks correct from reading it.

## Details

Bucket: `other`. A weak assertion in two tests; no product defect is known.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-3/f1`. Source and contract analysis only, unless the text says
otherwise.

a_fresh_checkout_creates_exactly_one_directory_and_replays ends with member_working_copy(...).is_some() and the message
'the original registry row stands; no second row was minted' (`crates/farhelm-supervisor/src/service/core.rs:37910`).
an_ambiguous_planned_checkout_never_adopts_a_foreign_directory does the same with 'no second plan row was minted'
(core.rs:41322). member_working_copy (crates/farhelm-supervisor/src/store.rs:4112-4132) returns the first membership and
drops the rest, so is_some() cannot tell one record from two. The schema does not prevent two: working_copies has no
UNIQUE on origin_session_id and working_copy_members is keyed on the pair (store.rs:1904-1927). The directory counts
beside these checks catch a second directory, but not a second planned record without one, which is the case the second
test names. A duplicate would matter: origin_working_copy reports two origins as ambiguous (working_copies.rs:973 and
the test at 3218-3231).

How to verify: read the two assertions against member_working_copy. Fix: assert working_copy_rows().len() == 1 and the
original id, as neighboring tests do.

Confidence: confirmed from source; nothing was run.
