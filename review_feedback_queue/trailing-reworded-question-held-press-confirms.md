# A press held while a question is reworded confirms the new words

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

A bulk Stop, Delete or Stop and suspend question can change its text while it is open, for example because a listed
session just opened terminal tabs the stop would kill. If the mouse button is already down on Confirm when that happens
and is let go once the new text is up, the new text is confirmed although the user pressed on the old one.

## Details

Bucket: `highest`. The bucket rests on a destructive answer reaching consequences that were not on screen when the user
pressed. Both the change and a shown frame must fall within one mouse press.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `questions-and-guards/f2` (findings log line 10); location:
`crates/gui/farhelm-gui/src/prompt.rs:839`. Source and contract analysis only.

Commit: 4fc7c8928e325338e1f7f8b1fa67499d156aa655 (#5988) wrote the general form of this behavior into Prompt::answer's
doc. For rewords it predates the range (Open::reword's doc at b0f6112436cd has the same sentence). Present at the
range's end.

Details (source analysis, not executed): Prompt::answer (crates/gui/farhelm-gui/src/prompt.rs:839) compares wording with
drawn_wording when the click completes. Its doc says 'a mouse press that began before the frame was shown and is
released after it answers'; Open::reword's doc says such a press 'answers the new words, as the old app's did'. The
button keeps its id prompt-confirm across a reword and GPUI keeps pending_mouse_down in element state by id
(vendor/gpui-pre/src/elements/div.rs:3046-3231), so the click completes and hands over the new frozen value.

Was it ever accepted in rule text: no. Before the range R-45WFZ was titled 'Old answers cannot authorize new words' and
said an answer 'that arrives after a reword and before a frame showing the new words is on screen does nothing'; now it
says an answer 'does nothing until a frame showing what the question now asks is on screen' and 'An ignored press isn't
replayed'. Neither mentions a press begun earlier. The acceptance is only in the two code docs. Rules against it:
R-G7ACS 'Never add targets, accept an old answer after a reword' and 'Tab, failed-run or ended-agent changes need a new
answer even if wording matches'; R-5939G 'requires a fresh answer'; R-G9KB0 'uses the target, consent and preconditions
of the frame the user was shown'; R-XRNS6 'destructive confirmations ... act only on the action and consent already
shown'. R-CYFE7 ('an answer acts on the value presented with the confirmation it answers') and R-DT3YT say nothing of
press or release. R-YNKQ8 concerns only where focus starts. R-5NHH8 accepts 'An action taken in the sub-second window
before the screen updates ... carried out as delivered'; delivered here would be the old value, and R-YT23K and R-XRNS6
keep destructive guards out of it. The accepted gap in R-G7ACS and R-5939G covers a newer failed run with identical
words, confirmed by a fresh answer after the frame.

Which open questions can widen: (1) bulk Stop: Target::frozen_as takes the live row's guard and consequence
(session_list/bulk.rs, reconciled), so new tabs clear refuse_if_tabs_open and an ended agent that runs again clears
refuse_if_agent_running; the failed run can change. (2) bulk Delete: the same through delete::guard; the environment
lane stays frozen, and an environment row can change only its failed-run or ended-agent guard. (3) bulk Stop and
suspend: Row::capture at Stage::Question (session_list/bulk_environment.rs), as for Stop, plus the skip and warning
text; the list of other sessions stays from the fetched activity. None can gain a session. (4) the launcher's inline
YOLO and hook questions: refresh_value swaps the live source warning and launch in place under the same buttons
(launcher/view/yolo_question.rs show_launch, hook_question.rs show_launch), so a Replace with or Restart with whose
source starts running has the same press gap; those rules (R-6DWQA) keep the warning live but do not mention it. The
import question never rewords, so a late import cannot widen it. Refused fallible answers are not affected: a busy
button has no click handler (components/button.rs, handler filtered by active), so a press begun while busy leaves
nothing to complete.

Verify: open a bulk Stop, show it, mouse down on Confirm, push a listing where a target gains a tab, show a frame, mouse
up; the request has refuse_if_tabs_open false. Fix: remember the wording at mouse down (capture phase) and refuse a
pointer answer whose wording differs at release, as the ask bar does with RenderedAsk::pressed, and say so in R-45WFZ.

Suggested bucket: highest: a destructive answer reaches consequences not shown when the user pressed (killed shells,
deleted sessions), and every step is in shipped code. Rare: the change and a shown frame must both fall within one mouse
press. Confidence: confirmed from source.

possible_cover: none in rule text; only the code docs quoted above.

proposed_drop: none
