# Any program can hide a site name from the link warning with an invisible Hangul filler

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A program's hyperlink can show what looks like a familiar site name while opening another site, and Farhelm gives no
warning, because an invisible character inside the name makes the check read it as two separate words. The panel shown
when hovering the link still names the real destination.

## Details

Bucket: `other`. A missed spoofing warning, while the hover still shows the exact target with its real host. Harm needs
a person to ignore that correct display, and R-6KVKF calls the warning 'an aid, not a guarantee'. Uncertain: a triager
who counts a missed warning as security-impacting would choose `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f9`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-6KVKF accepts 'an invisible character before an address whose visible text is the target
itself'. That is a different case: here the character is inside the name and the target differs.

Location: `crates/gui/farhelm-grid-model/src/link_claims.rs:212`

`separates()` (`link_claims.rs:203-214`) treats U+1160 as whitespace that ends a token. In the emulator U+1160 has width
0 and is stored with the cell before it (`vendor/alacritty_terminal/src/term/mod.rs:1525-1548`; unicode-width 0.2.3),
and `grid_output.rs` sends it in the run's text. So `paypal`, U+1160, `.com` fills ten adjacent cells, but `scan_label`
(`link_claims.rs:217-242`) cuts it into `paypal` and `.com`, neither an address. With U+200D in the same place, folding
removes the character and the label warns. R-S42ZX (`CONTRACT/terminal-links.md`) says invisible characters are folded
to recognize addresses.

Why nothing shows on screen (source, not executed): a run that is not plain ASCII is one piece, painted under a content
mask of exactly its own cells (`crates/gui/farhelm-gui/src/terminal.rs:1137-1143`, 1355-1384). The filler is not a mark,
so harfrust 0.5.2 keeps it in a cluster of its own (`src/hb/ot_shape.rs:603-680`), and cosmic-text 0.19.0 replaces only
that cluster from a fallback font (`src/shape.rs:327-397`). The letter keeps the bundled font's glyph and its full
one-cell advance, so a blank glyph, a drawn one or a missing-glyph box for the filler all start at the cell's right edge
and are clipped. The cell differs from the advance by at most half a logical pixel divided by the number of columns
(`crates/gui/farhelm-input-mapping/src/pointer.rs:49-52`). The bundled regular, bold and italic faces have no character
in U+1100-11FF.

Route: any program output in an attached terminal: an OSC 8 hyperlink with that label. The hover still shows the real
target.

Fix: treat U+1160 as an invisible character to fold, not a separator.

Confidence: confirmed from source for Linux. For macOS likely: the same clip applies, and the unverified premise is that
CoreText also leaves the letter's glyph and advance alone and draws the filler after it.

Possible cover: R-6KVKF does not list it.
