# A site name written with an unlisted dot look-alike gets no link warning

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Link text can imitate a site name by replacing its full stop with another character that looks like one. Farhelm knows
four such characters and warns for them, but not for others, so the link opens elsewhere with no warning.

## Details

Bucket: `other`. A missed spoofing warning, while the hover still shows the exact target with its real host. Harm needs
a person to ignore that correct display, and R-6KVKF calls the warning 'an aid, not a guarantee'. Uncertain: a triager
who counts a missed warning as security-impacting would choose `highest`. How closely each character resembles a full
stop in the app's fonts was not checked.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f16`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-6KVKF (`CONTRACT/terminal-links.md`) accepts a listed set of misses. This one is not
listed.

Location: `crates/gui/farhelm-grid-model/src/link_claims/fold.rs:55`

`lookalike()` (`fold.rs`) maps U+3002, U+FF0E, U+FF61 and U+2024 to `.`. Other dot-shaped characters are not in it, and
Unicode's NFKC normalization leaves them unchanged (checked with Python's unicodedata): U+A4F8 (Lisu tone letter),
U+0701 and U+0702 (Syriac full stops), U+06D4 (Arabic full stop), U+0660 (Arabic zero). With one of them as the only or
last dot of a name without a scheme, no address is found. U+A4F8 is a letter, so `github<U+A4F8>com` is a single label
to NAME (`scan.rs:41-42`) and `qualify()` needs a dotted name (`scan.rs:634-636`). U+0701, U+0702 and U+06D4 are
punctuation NAME does not take, leaving two plain words. The label then mentions nothing and `judge()` stays silent.

Limits: with a scheme or `//` the address is found and warns, because the host does not parse to the target. If a later
dot is real, the name still counts and warns. In the emulator these characters take a cell of their own, so nothing is
hidden; the imitation rests on how the font draws them, which was not checked, and U+A4F8 is the closest in shape.

Rule: R-S42ZX (`CONTRACT/terminal-links.md`) says look-alike punctuation is folded to recognize addresses and always
warns when folding was needed in the site. R-6KVKF, the list of accepted misses, does not mention characters outside the
table.

Tests: `disguised_addresses_still_warn` covers only U+3002. A name spelled entirely in look-alike letters is a separate
finding: there an explicit condition in the code lets it through, while here the table is just short.

Route: any program output in an attached terminal: an OSC 8 hyperlink with that label. The hover still shows the real
target. Verify by reading.

Fix: add the single-dot entries of Unicode's confusables data for `.` to the table, or state in R-6KVKF that the table
is not complete.

Confidence: confirmed by source reading that no warning is given, not executed; how closely each character resembles a
full stop in the app's fonts is unverified.

Possible cover: R-6KVKF's first sentence (a listed set of disguises go unwarned), but this one is not listed.
