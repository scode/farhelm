# An open question to close Terminal 2 can end the shell now called Terminal 1

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses close on Terminal 2 and is asked "Close Terminal 2?". Before they answer, Terminal 1's shell finishes
and its tab goes. The tabs are renumbered: the one being asked about is now Terminal 1, and the next one is now Terminal
2. The question still says Terminal 2. Someone who reads it against the tabs on screen and confirms ends the shell now
labelled Terminal 1, while the tab labelled Terminal 2 keeps running.

## Details

Bucket: `highest`, uncertain. The words that authorize ending a shell name another live tab than the one ended, and
ending a shell loses whatever runs in it. `review_feedback_queue/AGENTS.md`, "Priority buckets", says that what a
destructive confirmation says is the limit of what the user agreed to, even when its text went stale. Against that, the
tab ended is the one the user pressed close on, and a question opened from the strip hangs from that tab's own close
button, so triage may well lower it to `other`. A question opened from the all-tabs list hangs from the list's button
and has no such hint.

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:720-752`. `ask_to_close` builds the title, the line and the
button's help from the label at that moment and acts on the tab's id. Nothing rewords or closes the question when the
strip renumbers in `follow_tabs` (`:1548`).

How to verify: `a_close_question_closes_its_own_tab_after_the_strip_renumbers` (`terminal/set/tests.rs:3826`) pins this
sequence: with three tabs it asks about Terminal 2, removes the first tab, sees the strip read Terminal 1 and Terminal
2, sees the question still say "Close Terminal 2?", and confirms that the tab now called Terminal 1 is closed. Its doc
comment calls the unchanged name "a recorded deviation" from the old app, which reworded the question. No rule in the
spec tree records that deviation.

Fix: tabs that keep their number for life would remove the cause, and a separate finding asks for that. On its own, the
question could be reworded when its tab's label changes, as bulk questions already are, or closed.

Possible cover: R-CYFE7 freezes what a question shows, and its reason is to stop an action from running on state the
user was not shown. It does not discuss a name that has come to mean another tab. R-MSEN9 says "A tab Close applies only
to the tab its question named", which speaks for the finding. R-C8Q6V lets labels lag, bounded by R-2SRFP, under which
what a destructive action is shown must be current. The plan `tab-closes-ask-and-report` closes the question when its
own tab goes and does nothing when another tab goes.

Confidence: confirmed from source and the existing test's text, not executed. From the whole-product user-experience
review.
