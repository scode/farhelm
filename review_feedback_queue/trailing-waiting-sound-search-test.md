# The waiting sound search test passes even if all static help is removed from the index

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test cannot detect a regression that makes the waiting sound impossible to find by its help text.

## Details

Review report commands-2/f2 on ae010c88b28ad3f4e8b17ffe2cf39a664f9f1cb9

crates/gui/farhelm-gui/src/settings/search/tests.rs:444-463 tests only “bell” positively. settings/search.rs:235 gives
every sound the synonym “sound bell”. Entry::matches at :137-154 accepts that field independently of the help. Omitting
all three help sources at :131 would still satisfy both the positive match and every exclusion in the test. Add a
positive term unique to the static tooltip such as “answer” (settings/choices.rs:491) while keeping the negative cases.

Suggested bucket: other, test coverage only. Confidence: confirmed by source inspection.

Possible cover: related to l2 but independent of whether newly displayed words are indexed

Proposed drop: none
