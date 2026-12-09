# After backing out of a busy destructive question, the refusal leaves focus on the answer, so Enter resends it

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

A user confirms a destructive question that runs a request (Delete sandbox, a container deletion, host Remove), then
tries to back out while it is busy with Escape, Close or a click on the backdrop. When the request comes back refused,
focus stays on the re-armed confirming answer, so the next Enter sends the destructive request again. The settled focus
rules (R-53Q3V, R-8E0C9) require focus to stay there, but no rule says the resend is accepted, and R-VMEW7's stated
reason says focus goes to Cancel precisely so Enter does not resend a refused action.

## Details

Bucket: `highest`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 2
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

### R-VMEW7's stated reason contradicts the settled R-53Q3V/R-HJR7J, and the accepted Enter-resend case is not in the spec.

Reviewer record `m02/f1` (finding); location: crates/gui/farhelm-gui/src/prompt/CONTRACT.md:375.

Reviewer's TLDR: The prompt contract tells a reader that after a refused answer focus goes to Cancel 'so the refusal can
be dismissed with Enter or Escape rather than Enter sending the refused action again'. Under the decided rule, if the
user pressed anything while the request ran (including Escape on the busy question or a click on its backdrop) focus
stays on the re-armed confirming answer, and Enter sends the refused action again. The maintainer accepted that,
according to a code comment, but the spec still states the opposite as the rule's purpose, so a reader of the spec gets
the safety property wrong and a reviewer could 'fix' the code back.

- crates/gui/farhelm-gui/src/prompt/CONTRACT.md:375-382 (R-VMEW7): 'After a failure ... a centered one moves it to
  Cancel unless the user has moved on (R-HJR7J) ... Why: so the refusal can be dismissed with Enter or Escape rather
  than Enter sending the refused action again.'
- Same file :395-401 (R-53Q3V): a press on the veil or empty space, or an Escape or Close the question held, counts as
  moving on, 'so the refusal does not move focus to Cancel and focus stays on the re-armed answer'.
  CONTRACT/keyboard-focus.md:183-186 (R-8E0C9 detail) agrees.
- spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md:12-16 records the 2026-12-08 decision reversing I0138.5 but not
  the Enter-resend consequence I0138.5 gave as its reason.
- The code matches R-53Q3V: prompt.rs:885-907 (Prompt::settle) moves focus to Cancel only when attempt_mark has not been
  superseded, and :768-772 (attempt_mark docs) count the question's own presses; :897-901 states the accepted tradeoff.
- Fix: amend R-VMEW7's Why to say the move protects a user who has not moved on, and that a user who moved on (presses
  on the question included) keeps focus even on the re-armed answer by the 2026-12-08 decision (R-53Q3V); add the resend
  consequence to the prompt HISTORY entry.

Reviewer's suggested bucket: other. The resent action is one the user confirmed once, the helm re-checks it, and the
behavior is a decided tradeoff; the defect is spec text that misstates it.

Confidence: confirmed (spec text, decision record and prompt.rs read at tip).

proposed_drop: none

possible_cover: none known

### Refusal after Escape/veil/Close press leaves focus on the re-armed risky answer (Enter resends)

Reviewer record `c10/c1` (candidate, set aside by its reviewer); location: crates/gui/farhelm-gui/src/prompt.rs:893.

Revised in turn 3 after m02's cross-group input (m02/f1, R-VMEW7's Why); the outcome is unchanged. Considered: after
489e16bf29, a centered fallible question (host Remove, and the machine-deleting 'Delete sandbox'/container deletion,
which starts on Cancel per R-4PAGG) whose attempt the user tried to back out of with Escape, Close or a veil press (all
held while busy) gets its refusal with focus left on the re-armed confirming answer, so the next Enter resends the
destructive request. A double-click on the answer has the same effect, since its second mouse-down counts as a click.
Set aside: the code does what the spec mandates, so this is not a code defect.
crates/gui/farhelm-gui/src/prompt/CONTRACT.md R-53Q3V states the outcome as a requirement: each such press 'counts as
moving on (R-8E0C9), so the refusal does not move focus to Cancel and focus stays on the re-armed answer'.
CONTRACT/keyboard-focus.md R-8E0C9 says the same, and spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md records the
maintainer decision of 2026-12-08 that adopted the general rule. R-VMEW7 does not forbid the resend. Its rule body moves
focus to Cancel only 'unless the user has moved on (R-HJR7J)', which defers to the same moved-on test. Only its Why ('so
the refusal can be dismissed with Enter or Escape rather than Enter sending the refused action again') contradicts the
settled outcome. That Why is a spec-text soundness defect, which m02/f1 records; it is not re-recorded here. The R-53Q3V
detail gives no rationale of its own for leaving focus on a resend-capable answer, and the HISTORY entry records the
decision without one either. A triager who wants that tradeoff justified will find the question under m02/f1. Not
highest: a resend performs exactly the action the user already confirmed on that frozen question (R-CYFE7), and it needs
a fresh Enter on the visibly focused answer. The code comment at prompt.rs:893-903 names the Enter-resends consequence
explicitly.

### Triage notes

Bucket `highest`, uncertain. Both reviewers suggested other: the resent action is one the user confirmed once, and the
helm re-checks it. c10's reviewer set the resend aside as spec-mandated; the independent drop check disagreed, because
R-53Q3V and R-8E0C9 require the focus placement but never name or accept the resend (only the code comment at
prompt.rs:897-901 does), and it pointed out the destructive scope. Recorded as highest because the user's back-out
signals they no longer want the deletion that a stray Enter then performs. Triage can lower it if a back-out press is
judged not to revoke the original confirmation, and either way R-VMEW7's Why needs fixing.
