# The sidebar's notifications panel cannot be scrolled by keyboard past entries without a button

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When the rail's notifications do not fit in the window, a user working by keyboard can move only from button to button.
Notices that have no button, such as what a late Delete left behind or an old announcement, can stay out of view with no
key that scrolls to them. Closing the panel still marks them read.

## Details

Bucket: `other`. Needs a full panel and keyboard-only use; the pointer still scrolls.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-R42A3 (`CONTRACT/keyboard-focus.md`) names 'The session bell's list' as a known gap and
does not name this panel. If the maintainer meant both lists, the rule text needs widening instead.

Location: `crates/gui/farhelm-gui/src/rail_notices.rs:597`.

NoticesPanel wraps its entries in `focus::scroll_region` (`rail_notices.rs`, .child(`focus::scroll_region`(body,
&self.scroll))). That only scrolls a focused control into view (`crates/gui/farhelm-gui/src/focus.rs:1362-1379`) and
takes no keys. The panel uses neither `components::scroll_stop` nor `scroll_from_controls` (R-KNSJK, R-4QMTF). The
LateDelete entry (`detail_entry`) and a resolved announcement (`announcement_entry`) draw no control, and Clear resolved
and Close sit outside the scrolling body. A panel is capped at the content height less 16 px (`notices_bell.rs`,
`window_cap`). So an overflowing panel whose entries are all of those kinds cannot be scrolled by keyboard at all, and
one that ends in several of them cannot be scrolled to its end. A late Delete's detail is host text of some length,
which makes overflow easier. On close, `unread_shown` includes the off-screen entries, and for a late Delete reading
also resolves it (R-T383X); that part is as R-K4XZ4 specifies.

R-W4PPP: 'Every scrollable region can be reached and scrolled by keyboard alone on every platform'; R-A06TZ asks for a
tab stop where the content holds nothing focusable. R-R42A3 lists the UI's known differences and names only 'The session
bell's list', so the rail panel is not covered.

Verify: read the two functions; or a test with enough `late_delete` notices to overflow a short window, checking that
some key scrolls the panel. Fix: draw the entries through the component layer's scroll stop, or let Page Up/Down, Home
and End scroll from the panel; the session bell's list needs the same.

Confidence: confirmed from source, not observed in a run.

Possible cover: R-R42A3 (`CONTRACT/keyboard-focus.md`) names 'The session bell's list' as a known gap and does not name
this panel. If the maintainer meant both lists, the rule text needs widening instead.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. The list behind a
session's own bell has the same defect, and the fix here should include it as a requirement. When a session has more
notifications than fit, a keyboard user reads the first ones and no key scrolls to the older ones. The one control they
can always reach is Clear all, which removes the warnings they have not seen.

From source: `crates/gui/farhelm-gui/src/notices_bell.rs:545-588` wraps the entries in `focus::scroll_region`. That
helper only scrolls to a focused control (`crates/gui/farhelm-gui/src/focus.rs:1484-1505`), and an entry holds none
unless its text has a documentation link. The file handles no scroll keys. The shared scroll box
(`crates/gui/farhelm-gui/src/components/scroll_box.rs`) already is a named tab stop that takes them.

R-R42A3 names this list among the differences that are each "a known gap until fixed". When it is fixed, remove it from
that list and from the exception that R-W4PPP makes for it.
