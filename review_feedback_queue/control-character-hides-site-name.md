# A compromised host can hide a site name from the link warning with a control character

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A malicious remote host can make link text look exactly like a familiar site name while Farhelm's warning does not see
an address in it. Ordinary programs can't do this. The panel shown when hovering the link still names the real
destination.

## Details

Bucket: `other`. A missed spoofing warning, while the hover still shows the exact target with its real host. Harm needs
a person to ignore that correct display, and R-6KVKF calls the warning 'an aid, not a guarantee'. Uncertain: a triager
who counts a missed warning as security-impacting would choose `highest`. It also needs a compromised or altered
supervisor, which R-BN9KY treats as untrusted.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: FILTER.md's filter for unestablished routes was considered, since no shipped supervisor
sends such a cell. It was not applied, because remote supervisors are a trust boundary.

Location: `crates/gui/farhelm-grid-model/src/link_claims/fold.rs:100`

Folding removes format characters and combining marks only (`fold.rs:36-37`, 98-103); general category Cc is kept. The
renderer drops every control character before shaping (`crates/gui/farhelm-gui/src/terminal.rs:1106-1111`).
`Run::validate` (`crates/farhelm-proto/src/grid.rs:796-850`) accepts a run of width 1 or 2 holding any UTF-8, controls
included. A cell holding the dot of `paypal.com` plus a control character therefore draws as the plain name, but NAME
(`scan.rs:41-42`) breaks at the control into `paypal.` and `com`, which are no address, so nothing warns. R-S42ZX says
invisible characters are folded to recognize addresses.

Route: the shipped emulator never stores a control character this way. `vendor/vte/src/lib.rs:799` sends C0 and C1 to
execute instead of print. DEL is passed to print (vte `ansi.rs:1339-1346`) and on to `Term::input`, where unicode-width
returns None for U+007F to U+009F (unicode-width 0.2.3 `src/lookup.rs:58-64`) and input returns without storing it
(`vendor/alacritty_terminal/src/term/mod.rs:1531-1534`). A tab is stored in a cell but exported as a space
(`crates/farhelm-supervisor/src/grid_output.rs:201`). Only a supervisor that sends its own cells can do it. R-BN9KY
treats remote supervisor messages as untrusted, so it still counts. The hover shows the real target. An ordinary program
gets the same effect with an invisible Hangul filler (U+1160), which is a separate finding. Verify by reading.

Fix: remove Cc in the fold and count the cluster as changed, or refuse control characters in run text at decode.

Confidence: confirmed by source reading, not executed.
