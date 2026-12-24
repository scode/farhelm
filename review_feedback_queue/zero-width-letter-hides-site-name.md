# Any program can hide a site name from the link warning with a zero-width letter in its ending

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A program's hyperlink can show what looks like a familiar site name while opening another site, with no warning. A
Korean combining letter placed in or after the ending never appears on screen, but it makes the check treat the name as
ordinary dotted text.

## Details

Bucket: `other`. A missed spoofing warning, while the hover still shows the exact target with its real host. Harm needs
a person to ignore that correct display, and R-6KVKF calls the warning 'an aid, not a guarantee'. Uncertain: a triager
who counts a missed warning as security-impacting would choose `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f19`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-6KVKF lists endings left off the common list, not a common ending with an unseen letter
in it.

Location: `crates/gui/farhelm-grid-model/src/link_claims/scan.rs:287`

This is separate from the Hangul filler U+1160, which the check treats as a space. Here the characters are ordinary
letters to the check: Hangul vowels and final consonants such as U+1161 and U+11A8. After a Latin letter the emulator
does not attach them as Hangul (`vendor/alacritty_terminal/src/term/mod.rs:1248-1263`), so they take the ordinary path,
have width 0 and are stored with the cell before them (`mod.rs:1525-1548`). The vendored test at `mod.rs:3929-3952` pins
that storage for U+1161 and U+11A8 after a non-Hangul base. `crates/farhelm-supervisor/src/grid_output.rs:225-247` sends
the cell as one run of width 1 holding both characters. The app paints that run under a mask of exactly its one cell
(`crates/gui/farhelm-gui/src/terminal.rs:1137-1143`, 1355-1384). The Latin letter keeps its full-cell advance, so the
Hangul letter starts at the right edge and is clipped (harfrust 0.5.2 keeps a character that is not a mark in a cluster
of its own, `src/hb/ot_shape.rs:603-680`, and cosmic-text 0.19.0 replaces only that cluster from a fallback font,
`src/shape.rs:327-397`). `paypal.com` followed by U+1161 therefore looks like `paypal.com` in ten cells.

In the check, these are category Lo, neither format characters nor marks, so folding keeps them
(`link_claims/fold.rs:94-118`) and the name pattern takes them (`scan.rs:40-41`). The last label becomes `com` plus the
letter, whose A-label is not in the root list. `lookalike_ending` (`scan.rs:287-298`) needs a Latin, Greek or Cyrillic
look-alike letter, and Hangul is none of those. qualify (`scan.rs:624-660`) refuses the name even with a `/` after it,
so no address is recorded and nothing is compared. The same name without the letter warns as a mismatch. A label with a
scheme or `www.` is still an address and warns.

Other characters with the same effect: unicode-width 0.2.3 (`src/lib.rs:122-147`, the crate's documented rules) also
gives width 0 to letters with the Prepend grapheme property, such as U+0D4E, and to U+A8FA. Neither group is a format
character or a mark, so folding keeps them. The letters spoil an ending exactly as the Hangul ones do. U+A8FA is
punctuation, so it cuts the name wherever it stands: `paypal`, U+A8FA, `.com` leaves only `paypal` and `.com`. A fix
limited to Hangul would leave these.

R-S42ZX (`CONTRACT/terminal-links.md`) says invisible characters are folded to recognize addresses. No test puts such a
letter in a label.

Route: any program output in an attached terminal: an OSC 8 hyperlink with that label. The hover still shows the real
target.

How to verify: judge that label against another host and expect a warning; today there is none.

Fix: fold by what the terminal shows, not by a list of Hangul: any character with no cell of its own that does not
combine with its base (Hangul vowels and finals after a non-Hangul base, the prepended letters, U+A8FA) is invisible in
the recognition view, so the ending is seen and the address is marked disguised. That covers U+1160 too, once it stops
being a separator.

Confidence: confirmed from source for Linux, not executed. For macOS likely, on the unverified premise that CoreText
also leaves the Latin letter's glyph and advance alone and draws the extra letter after it.

Possible cover: none; R-6KVKF lists endings off the common list (`docs.rs`), not a common ending with an unseen letter
in it.
