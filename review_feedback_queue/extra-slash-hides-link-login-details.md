# An extra slash after https: hides login details and look-alikes from the link warning

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A program's hyperlink can show text that reads as one site but opens another by putting the familiar site before an @.
Farhelm is meant to always warn about that. Writing three slashes instead of two after https: makes the warning
disappear.

## Details

Bucket: `other`. A missed spoofing warning, while the hover still shows the exact target with its real host. Harm needs
a person to ignore that correct display, and R-6KVKF calls the warning 'an aid, not a guarantee'. Uncertain: a triager
who counts a missed warning as security-impacting would choose `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-6KVKF (`CONTRACT/terminal-links.md`) accepts a listed set of misses. This one is not
listed.

Location: `crates/gui/farhelm-grid-model/src/link_claims/scan.rs:388`

`Scanner::scheme` (`scan.rs:388-429`) always sets the authority to the cluster right after `://` (`scan.rs:423`). For
http and https the URL parser skips every further `/` and `\` there. The sibling anchor `Scanner::http` does skip that
run and says why (`scan.rs:431-479`, `The authority starts after any run of / and \, as the URL parser reads it`), but
it declines `//` and leaves it to `scheme()`. For `https:///paypal.com@evil.test/x` `accept()` (`scan.rs:719-855`)
therefore sees `/` at once, ends an empty authority (`scan.rs:757-784`), and never notes the `@` as userinfo or judges
the real authority for changed clusters or a look-alike ending. Form.userinfo and Form.disguised are both false.
`compare::matches` (`compare.rs:62-74`) then parses the text as written, giving https://paypal.com@evil.test/x, which
equals a target of https://paypal.com@evil.test/x, so nothing is reported. The two-slash spelling of the same label is
reported as Credentials. The same hole hides folding in the site, e.g. a fullwidth or ideographic dot after three
slashes. `https://\...` behaves the same because a backslash also ends the authority. This contradicts R-S42ZX
(`CONTRACT/terminal-links.md`): an address that needed folding in its scheme or site, or has login details first, always
warns; the spelling is not among the misses R-6KVKF lists. When label and target differ in place, the plain mismatch
still warns; only the always-warn cases are lost.

Route: any program output in an attached terminal emitting OSC 8 with that label and target; hover shows no warning,
click opens it. The hover still shows the exact target with its host emphasized. Verify by reading, or with a unit test
in `link_claims/tests.rs`.

Fix: for http/https in `scheme()`, advance the authority over any run of `/` and `\` before building the anchor, as
`http()` does.

Confidence: confirmed by source reading, not executed.

Possible cover: R-6KVKF accepts a listed set of misses, this one not listed.
