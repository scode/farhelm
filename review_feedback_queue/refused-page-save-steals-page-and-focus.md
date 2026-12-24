# A refused Settings Save pulls the user back to its page after they moved on

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Press Save on Checkouts, click another section and start typing. If the helm then refuses the save, Settings jumps back
to Checkouts and clears an active search. Your next keys go to the nearest control there, which can be a switch that
saves as soon as Space is pressed. What you typed on the other page is kept.

## Details

Bucket: `other`. The window is one helm round trip, normally milliseconds, and no typed text is lost. A flipped switch
is possible but was not shown.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-core-2/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The 'Races a person would have to win inside a sub-second window' filter is close, but the
user's next key can flip a switch that saves at once, which is a consequence outside it (possible, not shown for a
layout). R-32JTB accepts waiting for a round trip, not this.

Location: `crates/gui/farhelm-gui/src/settings/editing.rs:932`.

edit_finished (crates/gui/farhelm-gui/src/settings/editing.rs:909-935) calls reveal_edit_failure for every refused loop
save, including a footer Save, whose loop has close == None. reveal_save_failure then calls search.clear and
show(section). No moved-on test is made and SaveLoop records no press for a page Save. When the focused field is no
longer drawn, the window's focus-lost listener runs recover (crates/gui/farhelm-gui/src/focus.rs, attach and recover),
which picks closest_control (crates/gui/farhelm-gui/src/focus.rs:1331): the tab stop in the dialog whose center is
nearest the lost one, falling back to the dialog itself. Pages with a footer form also hold save-at-once switches (the
spare switch on Checkouts, the sound switches on Notifications), so a Space meant for the text can flip one;
presented_switch (crates/gui/farhelm-gui/src/settings/configured.rs) stops only a Space that arrives before the new page
is on screen. Which control is nearest depends on layout and was not worked out for any page. R-V4P1S
(CONTRACT/keyboard-focus.md): once the user has moved on, a later result moves no focus, and the result shows up where
it belongs. The failed page keeps its error line across section switches, so the reason is not lost by staying.
close_settled in the same file does test focus::has_moved_on. Showing the failed page is specified only for a close that
saves (R-MBG7X, R-4ZHP5).

Verify: Checkouts footer Save, click Notifications, type in the topic field, reply 400 to the PUT, look at the heading
and the focused control. No existing test read covers a page Save refused from another page.

Fix: record the press for a page Save and skip the reveal when has_moved_on; a refused Checkouts value may then need a
visible sign on its section, since its discarded draft leaves no unsaved dot.

Confidence: confirmed by source for the page switch, the search clearing and the focus rule; a flipped switch is
possible, not shown for a given layout.

Possible cover: R-32JTB accepts waiting for a round trip, not this.
