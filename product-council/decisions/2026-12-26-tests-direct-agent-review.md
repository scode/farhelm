# Follow-ups after refusing permission prompts for cancelled agent steps and strengthening chat-view checks

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of tests-direct-agent
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

When a directly integrated agent announces a step ("run this command") and later sends a permission request referring to
it, the request itself often carries only a short label, relying on Farhelm remembering the command. Whenever Farhelm no
longer has that command — for example because Farhelm had to mark the step cancelled after a turn ended, output was
lost, or Farhelm reconnected — Farhelm now refuses the permission request with a warning instead of showing an Allow
button without the command it would run. Shortened-text notices also now report how many bytes were actually cut rather
than the size of the whole text. Six automated checks for the chat view were also strengthened to protect existing
behavior: sideways swiping over wide tables (two checks), ignoring duplicate full conversation reloads during the same
connection, dropping a clipboard paste if you already left the editor before the clipboard answered, updating
voice-recording timers alongside how long ago replies were sent on one shared one-second clock instead of running an
extra timer, and keeping unfinished-step counts visible in narrow headings. Two follow-up questions came out of
reviewing these changes:

1. **Permission requests after a new step reusing an ID finishes in sessions upgraded from an early prerelease:**
   Normally, when Farhelm is refusing permission requests under a step ID whose command details were lost (either
   because Farhelm cancelled the step or because an older build's saved session did not preserve a running step's
   command), the agent starting a brand-new step under that ID lifts the refusal for good — even after that new step
   finishes cleanly. One corner case remains when upgrading Farhelm mid-turn from an early prerelease build. Those early
   prereleases neither saved a running step's command details nor recorded whether a running step's saved ID came from
   the agent or was a placeholder ID Farhelm invented for a different unlabeled step. So after a mid-turn upgrade from
   an early prerelease, if a running step's saved ID happens to match the shape of one of Farhelm's placeholders,
   Farhelm leaves that old running step on its books without known command details until the turn ends — and does not
   clear it when a new step starts under that ID, because the placeholder-shaped ID might have belonged to a different
   unlabeled running step. While the new step is running, permission requests match the new step (whose command is
   known) and work normally. Once the new step finishes, however, if the agent sends another permission request under
   that ID without starting another step, Farhelm still sees the old pre-upgrade running step (whose command is unknown)
   and refuses the request with a warning until the turn ends. Farhelm's written product rules say starting a new step
   lifts the refusal, without noting this early-prerelease exception. It errs on the safe side — refusing rather than
   showing an Allow button when Farhelm cannot be sure which step the request belongs to — clears when the turn ends,
   and disappears as sessions from early prereleases age out. Should Farhelm leave both its behavior and its written
   rules alone, change its behavior so starting a new step clears that earlier pre-upgrade running step, or keep the
   cautious refusal and add one clarifying sentence to the written product rules?
2. **Anything else needed after these changes:** Beyond item 1, does anything else in these changes need a fix or
   follow-up? Three small omissions remain in Farhelm's written product rules (none of which change how the app
   behaves): the rule on sideways swiping over wide tables lists what lets go of the table you were swiping (so a fresh
   swipe is not treated as leftover momentum from the previous one) — a pause, a moved pointer, or scrolling up or down
   — but leaves out starting a new swipe gesture (which Farhelm already handles wherever the system reports a new
   gesture), and the written product rules on dropping a clipboard paste after you leave the editor and on sharing a
   single one-second clock for voice-recording timers and how long ago replies were sent (instead of running an extra
   timer) do not yet reference the automated checks that now guard them. Should Farhelm leave those written rules as
   they are, or make the three small documentation-only updates?

## As the user

1. There is no realistic everyday situation where a user runs into this. You would have to upgrade Farhelm mid-turn from
   an early prerelease build while an agent is running a step whose saved ID happens to match the shape of one of
   Farhelm's placeholders (making it indistinguishable from a different unlabeled step Farhelm had given a placeholder
   ID), and then during that same turn the agent would have to start and finish a second step reusing that exact ID and
   send yet another permission request under that ID without announcing a new step (something no real agent has been
   seen to do). Even if all of that lined up, Farhelm would safely refuse the request with a warning rather than showing
   an Allow button when it cannot be sure which step it belongs to, and the next turn would work normally.
2. Nothing changes visibly in Farhelm. Swiping sideways over wide tables (including letting go of the previous table
   when you start a new swipe where the system reports it), dropping a clipboard paste if you already left the editor,
   updating voice-recording timers alongside how long ago replies were sent on one shared clock instead of running an
   extra timer, showing accurate cut-text byte counts, and refusing permission requests when a step's command is missing
   all already work as intended. A user would only feel the effect indirectly if a future change broke one of those
   behaviors because the written rules left it out or did not point to the check guarding it.

## Decision

1. **Permission requests after a new step reusing an ID finishes in sessions upgraded from an early prerelease —
   confident:** Keep the cautious refusal as it is, and add one clarifying sentence to Farhelm's written product rules
   stating that in a session upgraded mid-turn from an early prerelease, a pre-upgrade running step with a
   placeholder-shaped ID keeps later permission requests sent under that ID without starting another step refused after
   a new step reusing that ID finishes, until the turn ends (bundled with the small rule updates in item 2). Changing
   how permissions are handled was turned down because it adds risk — and, since early-prerelease saved sessions cannot
   tell an agent's ID apart from a placeholder Farhelm invented for a different unlabeled step, clearing that earlier
   running step could lose track of an unrelated step — for a nearly extinct prerelease corner case that already errs on
   the safe side. Leaving the written rule out of sync was turned down because written product rules should match what
   Farhelm actually does so future work does not misread them.
   - _Limits:_ In that early-prerelease upgrade corner case, a further permission request sent under that ID without
     starting another step after a new step reusing that ID finishes is refused with a warning until the turn ends
     (avoidable by clearing the old pre-upgrade running step when a new step starts, at the risk of losing track of a
     different running step because early-prerelease saved sessions cannot distinguish agent IDs from Farhelm's
     placeholders; small, because typical users will never hit it, it ages out with early prerelease sessions, and it
     errs on the safe side).
2. **Anything else needed after these changes — confident:** Make the three small documentation-only updates to the
   written product rules together with item 1's clarifying sentence: add starting a new swipe gesture (where the system
   reports it) to the rule on swiping over wide tables, and add the two missing references to the automated checks for
   late clipboard pastes and the shared one-second clock. Leave all shipped app behavior alone. Leaving the written
   rules incomplete was turned down because keeping rules and their checks accurate costs only a few lines with no risk
   to the app and helps future changes avoid breaking guarded behavior.
   - _Limits:_ On systems that do not reliably tell Farhelm when one swipe ends and the next begins, an immediate second
     swipe can still be treated as leftover momentum from the first until the pointer moves, you pause, or you scroll up
     or down (necessary, because Farhelm cannot separate gestures the system does not distinguish). The documentation
     updates themselves introduce no new limit.

## Why

1. Checkpoint formats 1 and 2 were written only by early 0.47 prereleases (stable 0.47.0 already wrote a newer format,
   and current builds are at format 9). In `crates/farhelm-supervisor/src/direct_agent/acp.rs`, those older formats did
   not preserve whether a saved identifier was supplied literally by the agent or synthesized by Farhelm as a hash key
   (`call.key == *raw && call.id == *raw && (call.running || newest.is_none())`), so clearing the adopted running record
   during `start_tool` could discard information about a different step and complicate drawer reporting for no practical
   benefit. Permission requests while the newly announced step is running still work normally; only a bare request after
   that new step finishes stays refused until the turn ends. Adding one clarifying clause to `R-AE47K`'s accepted gap in
   `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` costs ~2 lines, carries zero code risk, honors the
   maintainer's ruling to bring written rules into consistency with implementation
   (`2026-12-24-wrong-written-rules.md`), and stops future spec reviews from re-flagging it.
2. Reviewing all four landed commits (`66d3d5088`, `2b6640f2a`, `1c0fe6df6`, `4772ebf71`) shows no remaining product
   gaps: the cut-text count, stale-permission refusals, and six repaired chat-view tests all match prior maintainer
   decisions, and the unrelated flaky test found during landing is already logged. The three missing rule lines left out
   of the executor's pre-approved scope are genuine documentation gaps:
   - `R-PW8TS` in `crates/gui/farhelm-gui/src/components/CONTRACT.md` lists what ends a table pan ("A pause, a moved
     pointer or a turn up or down") and omits a new swipe/gesture reported by the system, even though the app already
     handles it and `a_new_gesture_or_a_moved_pointer_lets_go_of_a_table` now guards it.
   - `R-5W6NH` (`CONTRACT/terminal-links.md`) and `R-43P5B` (`CONTRACT/direct-agents.md`) do not yet list the repaired
     tests (`a_late_paste_is_dropped_once_the_user_moved_on_and_one_that_lands_is_kept` and
     `a_recording_beside_reply_ages_shares_the_one_second_clock`) in their `enforced_by` fields. Bundling these three
     edits with Q7's clarifying sentence makes one ~7-line doc-only spec-sync PR with zero risk, consistent with
     `2026-12-24-wrong-written-rules.md`.

## Where the members differed

- **Q7:** All three members agreed unanimously and confidently on Option C from round 1. Member A noted that leaving the
  rule alone too (Option A) would be somewhat defensible since the prerelease format is practically extinct, while
  Member B pointed out that the older saved format lost the distinction between literal and synthesized step identifiers
  so clearing it could discard information about another step; all three agreed on keeping the fail-closed behavior and
  adding the one-sentence rule clarification.
- **Q8:** All three members agreed unanimously and confidently on Option B from round 1, independently identifying the
  exact same three documentation-only rule updates to bundle with Q7 and confirming that no other behavior or test
  changes are needed.

## Members' answers

### Q7: A, first answer

#### As the user

I can't come up with a realistic situation. The agent would have to name its steps in the exact shape of Farhelm's own
internal replacement IDs. It would also have to be in the middle of such a step while I updated from an early
prerelease, and then reuse that ID in the same turn. Even then I'd see a refused request with a warning, and the next
turn would be fine.

#### Decision

Leave the behavior alone and correct the one sentence in the written rule that is wrong about it.

#### Why

The user gains nothing from a code change. The old saved formats were written by prereleases of 0.47. The stable 0.47.0
already wrote a newer one. Changing approval code for this adds risk for no benefit, and the current behavior errs on
the safe side.

The rule is a different matter. It describes this very case and says that only a new start lifts the refusal, which
isn't quite so. The maintainer has agreed to correct written rules that are wrong, because agents treat them as binding.
Otherwise the next reviewer will report the same mismatch again. One clause is enough: if the new step ends in the same
turn, requests about it stay refused until the turn ends.

It can go in with the rule corrections in Q8.

#### What the user would still run into

The refusal described above. Nothing fundamental requires it, and removing it would take a small change to how old steps
are tracked. A typical user would never meet it, and nothing is lost.

#### Doubts

Leaving the rule alone as well (A) would be defensible, since the case is practically extinct.

Option: C Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I update Farhelm while an agent is working. Later I see a warning that Farhelm refused a request because it no longer
has the details. I'd prefer to see the command and decide, but I wouldn't want an Allow button attached to a description
that might belong to another command.

I can't identify an ordinary agent interaction that would produce this particular sequence.

#### Decision

Keep the conservative refusal and document the precise upgrade exception. A newly announced step can still ask while
it's running, but another request after it finishes can be refused until the original turn ends.

#### Why

The old saved identifier could have been supplied literally by the agent or assigned by Farhelm to stand in for a
different identifier. The old format didn't preserve the distinction. Clearing the old running record merely because a
new step used that spelling could discard information about a different step.

The current behavior allows a request while the newly announced step is running and its action is known. The extra
refusal happens after that step finishes, while the older record still looks live.

This requires an old saved format, an unusually shaped identifier, reuse within the same turn and another permission
request after completion. I wouldn't complicate permission handling for that combination. The maintainer has explicitly
asked for discrepancies between written rules and behavior to be resolved, so leaving the rule untouched is a poor
choice.

#### What the user would still run into

A legitimate request can be refused with a warning. The original ambiguity cannot be recovered. A more permissive policy
could avoid the refusal by accepting uncertainty about which step was meant.

#### Doubts

None.

Option: C\
Confidence: confident\
Limits: necessary

### Q7: C, first answer

#### As the user

I would need to have a live agent session saved by a much older Farhelm version, upgrade mid-turn while a step is
running whose internal ID happens to match Farhelm's own hash format, and then have the agent start and finish a
brand-new step under that exact same ID and send yet another permission request under it without announcing a new step,
all before the turn finishes. If all of that ever happened, Farhelm would safely refuse the request with a warning and
clear the refusal as soon as the turn ends.

#### Decision

Leave the code as it is, and add a brief note to the written rule stating that an adopted running step from an older
build keeps bare requests under that ID refused until its turn ends.

#### Why

Changing `acp.rs` (B) to clear the legacy running marker during `start_tool` adds subtle state handling (and questions
about how to report the old step's drawer) for a four-way corner case on checkpoint formats 1 and 2 (seven formats
behind today's format 9) that already fails closed and self-clears at turn end.

However, leaving the written rule out of sync (A) contradicts the maintainer's ruling in
`2026-12-24-wrong-written-rules.md` ("if we discover that the spec is inconsistent with the implementation, we always
want to bring it into consistency") and already caused a landing reviewer to flag `R-AE47K`. Adding one clarifying
clause to `R-AE47K`'s accepted gap costs ~2 lines, carries zero code risk, stops future spec reviews from re-flagging
it, and bundles cleanly with Q8's small rule updates.

#### What the user would still run into

In that four-way legacy-upgrade corner case, a bare permission request after a reused step finishes is cancelled with a
warning until the turn ends. Removing this is avoidable (clearing the legacy running marker when a new step starts), but
a typical user will never encounter it, it ages out with old checkpoints, and it fails safe.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q8: A, first answer

#### As the user

I wouldn't notice anything. Swiping over tables, late pastes and the recording clock already work as they should. A
permission request that would have hidden its command is now refused with a warning, which is what I'd want.

#### Decision

Nothing changes for the user. Make the three small corrections to the written rules that the report left over.

#### Why

The report names them, and the first is still missing from the rule:

- The rule on panning wide tables lists what ends a pan but leaves out a new swipe, which the app already handles and a
  test now checks.
- The rule on late pastes doesn't name the test that now guards it.
- The rule on the shared one-second clock doesn't name its new test either.

The executor left these because they were outside its approved scope, not because they were wrong. The maintainer has
since agreed to correct incomplete rules and lists, including entries costing only a few lines. These are text only,
need no plan of their own, and can go in one small documentation change with Q7.

The report's other limits were accepted by the maintainer or follow from the approved rule. The unrelated flaky test
found during landing is already recorded in both places it belongs.

#### What the user would still run into

None from this decision.

#### Doubts

This is housekeeping. If nobody picks it up, no user is affected.

Option: B Confidence: confident Limits: none

### Q8: B, first answer

#### As the user

I pan a wide table, then immediately start a new swipe over the next table. I expect the second table to move. I also
expect momentum from the first swipe to leave the second table alone.

Those behaviors already work where the system tells Farhelm a new swipe has begun. I wouldn't notice the remaining
corrections directly.

#### Decision

Keep the current chat behavior. Complete the written rule for table panning and add the two missing references to the
tests for late pastes and the shared recording clock.

#### Why

The table rule lists several ways a pan ends. The code also recognizes the start of a new gesture, even before it moves
anything, and the new test explicitly protects that behavior. Someone working from the written list could reasonably
overlook it.

The paste and recording tests are already cited in the direct-agent rules. Adding them to the corresponding general
rules is a small improvement to how future changes are checked. These three corrections can go together.

I found no additional product change warranted by the four commits. The byte count describes what the particular cut
omitted. The permission changes follow the maintainer's explicit decisions about restarts, lost information and the
bounded history of steps.

#### What the user would still run into

Some systems don't reliably report the boundary between gestures, so an immediate second swipe can look like momentum
until the pointer moves or there's a pause. Farhelm can't reliably distinguish those inputs from the events it receives.

The documentation corrections introduce no further limitation.

#### Doubts

None.

Option: B\
Confidence: confident\
Limits: necessary

### Q8: C, first answer

#### As the user

I never read Farhelm's written rules, so nothing in the app looks wrong after `tests-direct-agent`. I would only care if
a future change broke table panning, late paste cancellation, or shared clock usage because a rule left out a behavior
or didn't point to the test guarding it.

#### Decision

Bundle a tiny doc-only spec-sync follow-up (together with Q7's note on legacy checkpoints) to add a new gesture to the
table-panning rule and add the missing test citations for the repaired late-paste and one-second-clock tests.

#### Why

Checking `CONTRACT/direct-agents.md`, `CONTRACT/terminal-links.md`, and
`crates/gui/farhelm-gui/src/components/CONTRACT.md` confirms the two leftovers in `tests-direct-agent.report.md`:

- `R-PW8TS` lists what ends a table pan ("A pause, a moved pointer or a turn up or down") and omits a new swipe/gesture
  reported by the system, even though the app already implements it and `tests-direct-agent` just added
  `a_new_gesture_or_a_moved_pointer_lets_go_of_a_table` to `R-PW8TS`'s `enforced_by`.
- `R-5W6NH` (Wayland paste ordering) and `R-43P5B` (the shared one-second clock) do not yet list the newly repaired
  tests (`a_late_paste_is_dropped_once_the_user_moved_on_and_one_that_lands_is_kept` and
  `a_recording_beside_reply_ages_shares_the_one_second_clock`) in their `enforced_by`.

The executor left them out only because they were outside the plan's pre-approved rule list. Per
`2026-12-24-wrong-written-rules.md`, keeping rules and test links accurate is always worth ~5 lines of doc-only edits,
and combining them with Q7 makes one tiny, zero-risk spec-hygiene PR. Everything else in `tests-direct-agent` — the
shortened-text byte count, ended-step permission refusals, and six repaired tests — landed cleanly.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none
