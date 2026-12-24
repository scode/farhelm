# A hyphen right after a site name hides it from the link warning

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Link text naming a familiar site followed directly by a hyphen gets no warning even though the link opens another site.
The panel shown when hovering the link still names the real destination.

## Details

Bucket: `other`. A missed spoofing warning, while the hover still shows the exact target with its real host. Harm needs
a person to ignore that correct display, and R-6KVKF calls the warning 'an aid, not a guarantee'. Uncertain: a triager
who counts a missed warning as security-impacting would choose `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-6KVKF accepts 'a `_` glued before a host' as a miss and says nothing about hyphens.

Location: `crates/gui/farhelm-grid-model/src/link_claims/scan.rs:42`

NAME (`scan.rs:41-42`) takes `-` as a label character with no rule that a label cannot end in one. For `paypal.com-` or
`paypal.com--Sign` the last label is `com-` or `com--Sign`. `endings::a_label` returns it unchanged
(`endings.rs:68-76`), `is_bare` and `is_real` reject it, and `lookalike_ending` needs a non-ASCII letter, so qualify
(`scan.rs:613-652`) refuses and the label mentions no address. An em dash, comma or underscore in the same place is
handled. R-4880G (`CONTRACT/terminal-links.md`) says an address counts when `glued to punctuation`; R-6KVKF lists a `_`
glued before a host as an accepted miss but nothing about hyphens. No test in `link_claims/tests.rs` pins it (the only
trailing-hyphen case is a URL path, `tests.rs:720`). `https://paypal.com-` is still found by its scheme. A leading
hyphen has the opposite fault: `-github.com` is read as the host `-github.com`, so it warns even when the link does go
to github.com, while `-https://` is deliberately handled (`tests.rs:326-345`).

Route: any OSC 8 hyperlink with such a label. Verify by reading.

Fix: strip leading and trailing hyphens from the name before judging its ending and start the host after leading ones.

Confidence: confirmed by source reading, not executed.

Possible cover: none found (R-6KVKF does not list it).
