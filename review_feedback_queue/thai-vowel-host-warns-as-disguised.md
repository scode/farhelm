# An honest Thai or Lao web address with the common vowel "am" always gets the look-alike warning

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A link whose text is a Thai web address written with the everyday vowel SARA AM, and which goes to exactly that address,
gets the loud warning that the address uses look-alike or invisible characters. The link is honest, and the warning
can't be avoided when writing such an address normally.

## Details

Bucket: `other`. A false alarm that makes the real warning easier to ignore. The link and the shown target are right.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f17`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-S42ZX folds compatibility forms and always warns when folding was needed in the site. It
gives fullwidth letters as its example and doesn't mention ordinary spelling letters that happen to have a compatibility
form.

Location: `crates/gui/farhelm-grid-model/src/link_claims/fold.rs:119`

`Folded::new` marks a cluster `changed` when its folded form differs from the NFC form of the original (`fold.rs`,
`changed: view != nfc.normalize(original)`). The folded form starts with NFKC. U+0E33 (Thai SARA AM) and U+0EB3 (Lao AM)
have compatibility decompositions, to U+0E4D U+0E32 and U+0ECD U+0EB2, that NFC does not apply (checked with Python's
unicodedata). So a host holding either letter has a changed cluster in its authority, `Scanner::accept` sets `disguised`
on both forms, and `compare::matches` refuses a disguised form whatever it parses to (`compare.rs`,
`if form.disguised || form.userinfo`). The hover then warns Disguised even when label and target are the same address.
U+0E33 is the normal way to type that vowel, not a presentation form.

Rule: R-S42ZX (`CONTRACT/terminal-links.md`) says compatibility forms are folded and always warn, giving fullwidth
letters as the example. `fold.rs`'s own module text says marks are kept so that `a Devanagari or Thai host` does not
`look changed`, so this result is not intended. The test for that, `honest_marks_do_not_disguise_a_host`, has a
Devanagari host and no Thai one.

Route: any OSC 8 hyperlink whose text is a URL with such a host. Verify by reading.

Fix: compare the view with a form that has these two decompositions applied, or leave the two letters alone when
folding. Lao U+0EDC and U+0EDD behave the same way.

Confidence: confirmed by source reading and the Unicode data, not executed.

Possible cover: R-S42ZX read literally; it does not mention spelling letters that happen to have a compatibility form.
