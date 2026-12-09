# Comments still call spec questions open after #5199 settled them

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

542278a54 (#5199) settled several spec questions, but comments citing them still say they are open: Goose's
environment-switched reporter (R-Y307A), the empty fleet's focus home (R-R9CNH, where one comment also names the wrong
control), the sequence pill's fade (R-CST41) and the archive cue's outline flight (R-Z7E2H, now required with a known
gap). A reader would treat settled behavior as provisional, or build toward the wrong answer.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 5
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

NOTE: Bare mentions of the old root specs in the copied records are spelled here as their frozen copies' paths
(`spec-lore/frozen/SPEC.md`, `spec-lore/frozen/SPEC_impl.md`), which the repository's spec checker requires; nothing
else in them was changed.

### goose.rs calls Goose's environment-switched reporter "an open question" though R-Y307A now settles it as a named exception.

Reviewer record `r02/f3` (finding); location: crates/farhelm-supervisor/src/agent_kind/goose.rs:96.

Reviewer's TLDR: A reader of the Goose integration code is told that using the environment to switch Goose's reporter is
an unresolved spec question, when the spec now explicitly accepts it as the single named exception to "integration is
never switched through the environment". Someone could reasonably treat the code path as provisional, or reopen a
decision that was made.

crates/farhelm-supervisor/src/agent_kind/goose.rs:95-96 reads "That is the one use of the environment to control
integration (an open question, R-Y307A)." When b77af4809c wrote this, R-Y307A really was an open question
(crates/farhelm-supervisor/src/agent_kind/CONTRACT.md at b77af4809c, line 804-805 and the open-question block at 893).
Commit 542278a54 (#5199) resolved it: at the tip, R-Y307A says "`FARHELM_GOOSE_REPORTER_ENABLED` switches that reporter
through the environment, R-SRHNS's one named exception", and R-SRHNS (CONTRACT/session-creation.md) has "Exception:
Goose's reporter on resume ... This is a named exception for that one case". #5199 did not update goose.rs
(`git log b77af4809c..0707b8918 -- crates/farhelm-supervisor/src/agent_kind/goose.rs` is empty). The pre-b77af4809c text
said "spec-lore/frozen/SPEC.md's one accepted use", which is what the tip spec says again. Fix: "That is the one use of
the environment to control integration (R-Y307A, the named exception to R-SRHNS)." Other code comments citing rules as
open questions that #5199 settled may be similarly stale and are worth one grep, though none other was found in this
group's files.

Reviewer's suggested bucket: other (comment-only, stale citation).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### Session list module doc misstates R-R9CNH and the empty-fleet focus home.

Reviewer record `r06/f1` (finding); location: crates/gui/farhelm-gui/src/session_list.rs:149.

Reviewer's TLDR: A developer reading the session list's module documentation is told two false things: that the session
pane puts focus on the sidebar's New button when the fleet is empty, and that the spec leaves open which control is home
over an empty fleet. The spec says Welcome's Start a session is home, and the code does that. Anyone relying on the
comment could "fix" the code toward New or believe the home control is unspecified.

crates/gui/farhelm-gui/src/session_list.rs:149-150 at the tip reads: "The session pane makes New the focus target when
the helm confirms the fleet is empty (R-R9CNH leaves which control is home there open)." Before b77af4809c the
parenthesis was (spec-lore/frozen/SPEC.md, "Where focus rests"); the rewrite replaced it with a claim that R-R9CNH
leaves the home control open. R-R9CNH (CONTRACT/keyboard-focus.md:53 summary, :319 detail "Home over an empty fleet")
says focus rests on Welcome's **Start a session** in the main pane with no terminal on screen and an empty fleet, and
that while Start a session is disabled the window has no home control; its enforced_by tests are in
session_pane/tests.rs. The code agrees with the rule, not the comment: session_pane.rs:284 "Start a session is home over
a proven empty fleet", :591 "Welcome's Start a session is home over a proven empty fleet"; session_pane/tests.rs:684
"Removing the last session ... transfers focus to Start a session". host_rail/tests.rs (same commit) cites R-R9CNH
correctly. So the 'New' half of the sentence was already stale before the commit, and the rewrite added a false
statement about the rule rather than citing what it says. The same false parenthetical appears in
crates/gui/farhelm-gui/src/session_pane.rs:75 ("R-R9CNH, which leaves the empty fleet's home an open question"), outside
this group's file range; the fix should cover both. Verify: read the two comment lines and R-R9CNH's detail. Fix: reword
session_list.rs:149-150 to "The session pane makes Welcome's Start a session home when the helm confirms the fleet is
empty (R-R9CNH)" and drop the 'leaves open' clause in session_pane.rs:75.

Reviewer's suggested bucket: other (documentation error with no security or data-loss consequence).

Confidence: confirmed.

proposed_drop: none

possible_cover: none known; another citation group covering session_pane.rs may report the session_pane.rs:75 half.

### Module doc says R-R9CNH is an open question after the spec settled it

Reviewer record `r08/f2` (finding); location: crates/gui/farhelm-gui/src/session_pane.rs:75.

Reviewer's TLDR: The session pane's module docs say Welcome's Start a session button is home "(R-R9CNH, which leaves the
empty fleet's home an open question)". At the tip, R-R9CNH is settled. It states that with no terminal on screen and an
empty fleet, focus rests on Start a session. A reader would think the code's choice of Start a session is provisional,
and that switching home to the sidebar's New would be within spec. It would not be.

crates/gui/farhelm-gui/src/session_pane.rs:74-75 at the tip. When b77af4809c wrote this text, R-R9CNH's summary
(CONTRACT/keyboard-focus.md:54 at b77af4809c) read "which control is home is undecided: Welcome's Start a session in the
main pane, or the sidebar's New (open question)", and its detail section held an open-question block, so the
parenthetical was accurate then. Commit 542278a54 (#5199) rewrote R-R9CNH to "With no terminal on screen and an empty
fleet, focus rests on Welcome's Start a session in the main pane; while it is disabled the window has no home control"
(CONTRACT/keyboard-focus.md:53 and detail :319 at the tip) and did not update this comment. Verify with git show
b77af4809c:CONTRACT/keyboard-focus.md versus the tip. Fix: drop the clause, leaving "(R-R9CNH)". The other scope files
contain no similar "open question" reference to a spec rule; a grep found only unrelated uses of the phrase for UI
questions.

Reviewer's suggested bucket: other (stale comment, no behavior impact).

Confidence: confirmed.

proposed_drop: none

possible_cover: possibly the spec group that reviews #5199 (542278a54), if it checked code comments that cited the
questions it settled.

### armed_tests.rs still calls the pill's fade R-CST41's open question after it was settled

Reviewer record `r09/f2` (finding); location: crates/gui/farhelm-gui/src/templates/armed_tests.rs:453.

Reviewer's TLDR: A reader of the fade test is told the spec has not decided whether the sequence pill fades in, so they
may treat the test as pinning a provisional choice; the spec has since decided it does fade.

crates/gui/farhelm-gui/src/templates/armed_tests.rs:453-454 (the_pill_fades_in_once_per_sequence) says 'R-CST41: the
pill comes in with a short fade, switched off under reduced motion, never looping (whether it fades is that rule's open
question)'. b77af4809c wrote this when R-CST41 carried an open-question block on the entrance (git show
b77af4809c:CONTRACT/templates-quick-launch.md, lines 521-527). 542278a54 (#5199, 'settle the spec tree's open
questions') removed it: at the tip CONTRACT/templates-quick-launch.md:508-516 states 'It fades in over 200 ms at full
size, without scaling, and has no entrance motion under reduced motion', with no open question, and
spec-lore/HISTORY.md:636 records the 2026-12-08 decision. The parenthesis is now false. Fix: drop it, or say the fade is
200 ms at full size per R-CST41. (The b77af4809c text was accurate at its commit; the defect is in the resulting text at
the tip, which #5199 missed.)

Reviewer's suggested bucket: other (stale comment; no behavior effect).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### Citing comments were not updated when the spec settled its open questions: the archive cue's module doc says whether the outline flies into the trash is an open question (R-Z7E2H now requires it, with the missing flight a known gap), and a trash test quotes R-HHXP7's superseded wording.

Reviewer record `r10/f2` (finding); location: crates/gui/farhelm-gui/src/trash/cue.rs:3-5.

Reviewer's TLDR: A reader of the cue's code is told the outline's flight into the trash is undecided, so they would
treat the wiggle-only cue as complete and might not build the flight. The spec now says the flight is part of the cue
and its absence is a known gap to fix. Likewise, a reader of the trash recheck test is shown R-HHXP7's pre-settlement
wording, which leaves out the settled rule that a failed read does not end the rechecks; searching the rule for the
quoted sentence finds nothing.

crates/gui/farhelm-gui/src/trash/cue.rs:3-5 reads "R-Z7E2H: only the client that issued a session Delete plays an
archive cue, and only when the host confirms that a checkout moved; the trash then wiggles briefly, and reduced motion
skips the cue (whether the row's dashed outline first flies into the trash is that rule's open question)". At
b77af4809c, CONTRACT/checkouts-trash.md's R-Z7E2H did carry an open-question ("whether the row's outline flies into the
trash is undecided"; detail `open-question: P0198.1 ... I0424.15 ...`), so the rewrite was accurate then. At the tip
R-Z7E2H (CONTRACT/checkouts-trash.md:93 summary, :372 detail) says "The row's dashed outline flies into the trash, which
then wiggles briefly; reduced motion skips the whole cue" and "Known gap: the desktop app plays only the wiggle
(`crates/gui/farhelm-gui/src/trash/cue.rs`); the outline's flight waits for an overlay above the sidebar that only the
layer manager may draw (R-MM3BQ)." Verify: `git show b77af4809c:CONTRACT/checkouts-trash.md | grep -n -A8 R-Z7E2H`
versus the tip file. Fix: say the rule asks for the outline's flight and this module plays only the wiggle, a known gap
of R-Z7E2H waiting on R-MM3BQ's overlay. Second location (revision 2, moved from f1 item 13):
crates/gui/farhelm-gui/src/trash/tests.rs:284-285, the docstring of
only_a_host_freeing_space_is_rechecked_until_it_reports_completion, quotes R-HHXP7 as "The window rechecks only hosts
that last reported active removal, every few seconds, and idle hosts are not polled" and "a listing that reports
completion ends the rechecks". Those were the rule's words at b77af4809c
(`git show b77af4809c:CONTRACT/checkouts-trash.md`, lines 87 and 356-357), when the rule carried an open question about
failed reads. 542278a54 rewrote the rule to "every few seconds until they report completion, a failed read included",
and 0d9f33249 (#5200) removed its known gap and edited this same test file without updating the docstring. At the tip
(CONTRACT/checkouts-trash.md:87, :354-359) neither quoted sentence is in the rule, and the quote omits the settled point
that a failed read does not end the rechecks, which is exactly what #5200 changed; the second quote remains true in
substance. Fix: quote the current rule text. No other file in this group's scope names a settled open question (searched
the in-scope files for 'open question'/'undecided').

Reviewer's suggested bucket: other (comment accuracy; behavior matches the rule's recorded gap).

Confidence: confirmed.

proposed_drop: none

possible_cover: none
