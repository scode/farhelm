# Screen readers get neither a failed tab close's reason nor the tab-limit notice

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Someone using a screen reader closes a terminal tab and the close fails. The reason appears on screen but does not exist
for the screen reader, so it seems that nothing happened. The same goes for the notice that says a session has too many
tabs open to show this one.

## Details

Bucket: `other`. A screen reader user misses an error or a notice; nothing is lost or acted on wrongly.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-set-2/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-R42A3`'s known gap names approval cards and the Add host request, not these surfaces.

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:2895`

both are divs with an id and plain text children and no role (the refusal line, set.rs:2895-2908; the not-attached
notice, set.rs:2912-2922). In GPUI a div has an accessibility role only if one is set
(vendor/gpui/src/elements/div.rs:2019), an element's default role is none (vendor/gpui/src/element.rs:115), and a plain
string child has no id and does not override that (vendor/gpui/src/elements/text.rs:248 and 314). host_text::element
adds none, as its neighbouring docs say ('no accessible name of its own'), and HostSentence's render comment states the
consequence: GPUI puts an element in the accessibility tree 'only when it declares a role; a div's label alone is
dropped'. No other surface carries either text.

Why it is wrong: R-R6TZG (CONTRACT/keyboard-focus.md:178), exact text: 'All consent, warning and status text shown in
the desktop app is exposed to assistive technology'. Its only stated gap is 'some approval text (R-R42A3)', whose list
names approval cards and the Add host request, not these. The session's own failure line shows the intended way: it is a
HostSentence with a name (crates/gui/farhelm-gui/src/session_list/outcome.rs:288).

Verify: by source as above; not run with a screen reader. A GUI test could look for the refusal's words in the driver
nodes' spoken text (test_support::spoken). The existing tests check only the drawn bounds and painted text
(tests.rs:3866-3967, 1152, 1708).

Fix: draw the refusal as a HostSentence with an accessible name, which also fixes its missing line wrapping (a separate
finding), and give the notice a label role and name. Whether the refusal should also be announced as it arrives is a
choice for the maintainer; the rule asks that the text be exposed.

Confidence: confirmed by source.

Possible cover: R-R42A3's known gap, which does not list these surfaces.
