# The spec promises 'could not read to the end' for a cut session list; the app says 'list truncated'

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When there are more sessions than the app loads, the line above the list says 'Showing 500 of 700 sessions (list
truncated)'. The product spec promises different words, 'could not read to the end', which no part of the desktop app
shows. The user is still told that the list is incomplete.

## Details

Bucket: `other`. A wording conflict between spec and app. The warning itself is shown.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-list-core-1/f1`, `gui-list-core-2/f2`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: That queue item covers other rules left stale by the same commit (R-B54V2, R-RGF7Y,
R-VCW6N). It does not name these rules. One change could fix both. (trailing-spec-rules-stale-after-5669-wording.md)

Location: `crates/gui/farhelm-gui/src/session_list.rs:1497`

`count_line` (`session_list.rs:1488-1505`) formats both cut cases with 'list truncated'; the empty case is
`CUT_SENTENCE` (`session_list/filters.rs:98-99`). `CONTRACT/session-list.md:272` says a cut list 'says "could not read
to the end"', and the rule's detail (line 1225) defines what that wording means. In crates/ the phrase occurs only in
comments, docs and spec text. The strings changed in 6add9ae0f ('rewrite in-app user-facing copy in plain language
(#5669)'). The cited test pins the new words (`session_list/tests.rs:1467`). The doc of
`filters/tests.rs::a_cut_empty_answer_says_only_what_could_be_read` (lines 364-367) still specifies the old sentence,
while its assertions expect the new one.

Verify: compare those lines.

Fix: bring the rule and the test docs in line with the shipped words, or restore the phrase.

Reviewer's suggested bucket: other. A wording mismatch between spec and app; the warning itself is shown.

Confidence: confirmed.

Possible cover: `trailing-spec-rules-stale-after-5669-wording.md` lists other rules left stale by the same commit, but
not these.

More places: `crates/farhelm-helm/src/ui_channel/CONTRACT.md:301` (R-CTQCG) also quotes the old phrase as the list's
text. The second shipped string is at `session_list.rs:1501`. The tests that assert the new words are
`session_list/tests.rs:1467`, `filters/tests.rs:385` and :392, and `order/tests.rs:753-756`. A second test doc still
specifies the old sentence (`order/tests.rs:741-742`).

Related leftover: R-CYJQ1 (`CONTRACT/session-list.md:28`) and R-XDAA9 (:425) promise an 'unsupported filter' warning
that the app no longer has, because the helm always applies or refuses a filter (`filters.rs` module docs, last NOTE).

The rule's real promise, that the warning means only that the cap was hit, still holds.
