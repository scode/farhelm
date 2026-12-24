# The line saying why a tab could not be closed never wraps, so its cause runs off the pane

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When closing a terminal tab fails, Farhelm shows why under the tabs. The text stays on one line however long it is. The
real messages are long and put the cause last, so in an ordinary window the cause is off the right edge, with no way to
scroll to it or see it elsewhere.

## Details

Bucket: `other`. It hides an error's detail, not the fact of the error.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-set-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:2895`

TerminalSet::render builds the line as a flex row of 'Close tab: ' and host_text::element(&failure.message)
(set.rs:2895-2908). host_text::element (crates/gui/farhelm-gui/src/host_text.rs:262) is a plain div with the text, and
neither has min_w_0. A flex item's automatic minimum width is then the whole unwrapped line, because GPUI measures text
with no wrap width unless the available width is definite (vendor/gpui/src/elements/text.rs:738-745). The app documents
this exact failure in HostSentence's render (host_text.rs, the comment on min_w_0): 'Without it a flex item's minimum
width is its whole unwrapped line ... so a long session title in a dialog summary ran past the dialog's edge and was cut
off there'. Other flex rows holding host text set min_w_0, for example crates/gui/farhelm-gui/src/notices_bell.rs:765
and hosts/setup.rs:1080.

Route: any close the supervisor refuses while the tab stays listed. close_host_tab
(crates/farhelm-supervisor/src/service/core/host_tabs.rs) writes, for example, "terminal tab <36-character id>'s
processes were reaped but its terminal host could not be confirmed ended: \<why>", over 110 characters before the
reason, and a longer form when the sweep fails too. The words are shown nowhere else in the window.

Why it is wrong: R-W9PAV (CONTRACT/terminal-tabs.md:199) requires the close to report what it could not confirm, and
R-0GZCQ requires failures to surface; the part that says what failed is what is lost.

Verify: by source as above; not run, so the width at which a given message is cut was not measured. A GUI test could
refuse a close with a long message and check that the message's bounds stay within the pane. The existing tests use
'injected close failure' and 'no such terminal tab' (tests.rs:3866-3967) and compare painted text, which passes for text
outside the window too.

Fix: draw the line as a HostSentence, as the session's own failure line does
(crates/gui/farhelm-gui/src/session_list/outcome.rs:288), or give the message min_w_0.

Confidence: confirmed by source.

The same line also has no accessibility role, which is a separate finding; drawing it as a `HostSentence` with a name
fixes both.
