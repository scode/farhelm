# Settings search misses the waiting sound for “bell blocked” despite the new visible help

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

People looking for the bell that rings for blocked agents cannot find it by those words.

## Details

Review report commands-2/l2 on ae010c88b28ad3f4e8b17ffe2cf39a664f9f1cb9

The new help at crates/gui/farhelm-gui/src/settings/ntfy.rs:372-379 explicitly says the bell rings when an agent reports
it is blocked. settings/choices.rs:911-916 draws this but :491 and :551-554 still supply only the old tooltip to
settings/search.rs:126-154. The sound synonyms at :235 include bell but no blocked. Trace both terms through
Entry::matches. R-JTDBW (CONTRACT/settings-and-preferences.md:88-91,465-473) promises search by help except dynamic
agent names. The blocked sentence is static. Index the static blocked explanation alongside the tooltip, preserve name
exclusions and prompt prefix rules, and cover both terms in settings/search/tests.rs:444. This closes the lead after
verifying all fields and synonyms.

Suggested bucket: other, a discoverability issue with the switch still accessible directly. Confidence: confirmed by
source inspection.

Possible cover: none

Proposed drop: none
