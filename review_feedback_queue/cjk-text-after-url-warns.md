# Chinese or Japanese text after a URL and a comma is read as part of the URL, so honest links warn

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Link text such as a URL followed by a Chinese comma and more words warns although the link goes to that URL. When the
URL is only a site, the warning even says it uses look-alike characters.

## Details

Bucket: `other`. A false alarm that makes the real warning easier to ignore. The link and the shown target are right.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f18`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-38NZE treats only trailing sentence punctuation as decoration and says 'Otherwise the
comparison is strict'. It doesn't consider prose that follows without a space.

Location: `crates/gui/farhelm-grid-model/src/link_claims/scan.rs:782`

These languages put no space after punctuation, so the whole phrase is one token. An address runs to the token's end
unless a terminator or unbalanced closer comes first (`Scanner::accept`, `scan.rs`, `The rest of the extent`), and `，`
and `。` are neither (terminator, `scan.rs:79-86`). They are trimmed only when last (decoration, `scan.rs:98-106`). For
`https://github.com/x，` followed by words, both the raw and trimmed forms keep the comma and the words in the path, so
neither matches and the reason is Mismatch. For `https://github.com，` followed by words, they land in the host; `，`
folds to `,`, so the cluster counts as changed and the reason is Disguised.

The scanner handles the other side of the same habit: prose glued before a scheme is cut off (`scan.rs`, `scheme`,
`those scripts don't put a space before a URL`). Tests cover the comma or full stop only at the end of the label
(`example_labels_mention_exactly_these_addresses`,
`trailing_punctuation_that_folds_does_not_make_a_mismatch_disguised`). R-4880G says an address counts in prose; R-38NZE
treats only trailing sentence punctuation as decoration.

Such text touching a site name without a scheme is a separate finding; here the scheme is written and punctuation
separates the words.

Limit on a fix: `。` in a host must stay visible to the disguise check, and a real path can contain it, so punctuation
cannot simply become a terminator. A further reading, cut before the first such mark that another-script letter follows,
could be accepted when it names the target exactly.

Route: any OSC 8 hyperlink with such text. Verify by reading.

Confidence: confirmed by source reading, not executed.

Possible cover: R-38NZE's `Otherwise the comparison is strict`.
