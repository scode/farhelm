# The activity rule and GUI test disagree on forms outside turns, a state the supervisor excludes

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

The interface specification and test disagree about an idle agent’s question. No current user-visible omission is
established.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-3/f1` at `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:618`.

Revising the earlier recommendation because crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:1525,1557-1560
(R-FW5K0) cancels forms with no open turn and withdraws them at turn end, as acp.rs:4384-4395,3580-3584 implement.
Corrected the turn-end reference because line 5684 concerns output loss.
crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:618-623 R-F20D9 says “Everything after the first item needs a
running turn”, including forms, whereas view.rs:8344-8346 says “A permission request or a form can wait with no turn
open (R-S4ME6)”, and tests/strip.rs:593-607 expressly requires that synthetic case to display. Quoting both sides to
make the scope of the disagreement explicit. Distinguish what the GUI does if given such state from what the supervisor
can produce. Qualify the test and comment and make the GUI list explicit about handling pending forms independently of
turn state.

Suggested bucket: other, spec and test inconsistency only.

Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none.

### questions-4/f3 — Activity spec requires an open turn for a form the GUI displays independently

`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:618`

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202`

Clarify which activity items require a running turn.

CONTRACT.md:609-610 separates forms from the turn but 618-623 requires a turn for every item after the first, including
forms. view.rs:8344-8346,8372-8392 and tests/strip.rs:593-607 allow forms alone. Supervisor acp.rs:4384-4395,3580-3584
and R-FW5K0 limit actual production requests. This is a GUI contract inconsistency, not evidence of an observed
standalone production form. Exempt the form count from that sentence.

Suggested bucket: other, spec correctness.

Confidence: confirmed from source.

Possible cover: work-3/f1

Proposed drop: none
