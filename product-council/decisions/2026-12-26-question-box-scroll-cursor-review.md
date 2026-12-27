# Follow-ups after keeping the active typing line in view in growing text boxes

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of question-box-scroll-cursor
- Commit: 398e2d8fad79cf03cc71de12d9cae3a0c767234f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent updates made growing text boxes inside scrolling panels (agent question forms, New session, Templates, Settings,
and Feedback) automatically scroll the enclosing panel just far enough to keep the active typing line visible whenever
your edits wrap text, add line breaks, paste multiple lines, or show a visible preview of invisible characters (such as
control characters) above a field — without pulling you back when you scroll up to read earlier text. Two follow-up
questions came up afterward:

1. **Uncommitted input-method text that wraps a growing text box does not scroll into view until you confirm it:** When
   you compose text with an input method (for example, typing Chinese, Japanese, or Korean) and an uncommitted phrase
   wraps onto a new line below the visible edge of the panel, the panel does not scroll to reveal that line until you
   confirm the composition — unless the text happens to contain invisible characters whose preview banner above the
   field changes, which already scrolls immediately. Should Farhelm leave this limit as it is for good, set it aside for
   later review, or plan a small follow-up so changes to uncommitted input-method text immediately scroll the enclosing
   panel across every scrolling form?
2. **Anything else needed after keeping the active typing line in view in growing text boxes:** Beyond item 1, does
   anything else in this update need a fix, follow-up, or decision?

## As the user

1. I am writing a long answer in Japanese, Chinese, or Korean in an agent question form or another scrolling dialog.
   Once the form fills up, my typing line sits at the bottom edge of the panel. Each time a phrase I am composing wraps
   onto a new line before I confirm it, the words I am choosing slip out of sight right when I need to see them to pick
   the right characters. Because ordinary Latin-script typing scrolls immediately — and even input-method text scrolls
   immediately if my answer happens to trigger the invisible-character preview above the field — typing in my language
   feels broken.
2. Overall, the update works well: when I type or paste a long answer into a growing box inside a scrolling panel, the
   line I am editing stays visible as my answer grows. When I scroll up to reread the question or earlier text, the
   panel stays where I put it, and editing again brings my active line back into view. The only minor quirk left is that
   if I move through a very tall answer using only the arrow keys, the cursor can move outside the visible area until I
   scroll manually or type an edit.

## Decision

1. **Uncommitted input-method text that wraps a growing text box does not scroll into view until you confirm it —
   confident:** Plan a small follow-up so that whenever you type, change, or cancel an unconfirmed input-method phrase
   in a focused growing box, the enclosing panel immediately scrolls just enough to keep the active typing line in view
   across every scrolling form (even if you had scrolled away beforehand), matching ordinary typing while still letting
   you scroll away manually between edits. Leaving this limit as is or setting it aside for later review was turned down
   because composing is everyday typing for people writing in Chinese, Japanese, or Korean, seeing the uncommitted
   phrase is essential to picking the right characters, and Farhelm can already read the uncommitted text and scroll the
   panel on each edit without reopening the earlier choice to ignore arrow-key cursor movement.
   - _Limits:_ None.
2. **Anything else needed after keeping the active typing line in view in growing text boxes — confident:** Nothing else
   needs to happen beyond item 1. Keep the earlier choice to scroll on edits rather than on arrow-key cursor movement
   alone.
   - _Limits:_ Moving the cursor with arrow keys alone through an answer taller than the visible panel can leave the
     cursor scrolled out of view until you scroll manually or type an edit (avoidable by also scrolling on cursor
     movement; small because nothing is lost, scrolling or typing brings the line back right away, and the maintainer
     deliberately chose to scroll only on edits so manual scrolling stays in control until you actually change text).

## Why

1. **Following uncommitted input-method text immediately (Q1):** For anyone using an input method, composing unconfirmed
   text is ordinary typing, and failing to scroll the active line into view breaks the feature right when the user needs
   to read candidate characters. In commit `76b36d328` (#6765), `crates/gui/farhelm-gui/src/components/text_input.rs`
   (`TextInputState::assemble`) arms `request_edit_reveal()` only from `InputEvent::Change`, which GPUI Kit does not
   emit for uncommitted preedit text. Yet `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs` (`read_field`,
   lines 674–679) and its tests already demonstrate that during composition GPUI Kit updates the field's text, triggers
   redraws, and returns accurate preedit bounds from documented `range_to_bounds` — no fork of GPUI Kit or private API
   is needed. Tracking the last-seen text for reveal inside `components/text_input.rs` (separately from committed
   `TextInputEvent::Changed`, reset on `set_text`, `set_text_at_end`, and `Blur`, rather than triggering broadly on
   wrapped height which would also fire on window resizes) fixes every scrolling form at once and can simplify
   `question_dock.rs`'s hidden-character workaround. Composing is editing, so this stays within the maintainer's
   2026-12-26 edits-only choice.
2. **Nothing else needed beyond Q1 (Q2):** Inspecting commit `76b36d328` (#6765) and the report confirms that
   `focus::reveal_bounds` handles innermost-first nested scroll panels with margin and delta accounting, `TextInput`
   clamps caret bounds to `input_bounds()` once a box reaches its row cap and scrolls internally, programmatic
   `set_text` and pointer clicks do not arm reveals, `respell_text` preserves pending reveals, `question_dock.rs` keeps
   its first-appearance adjustment for newly focused fields, and GUI tests cover soft wrapping, `Shift+Enter`, pasting,
   hidden-character wrapping, composition cancellation, and manual scrolling. Leaving arrow-key cursor movement out of
   auto-scroll matches the maintainer's deliberate planning choice.

## Where the members differed

- On Q1, all three members agreed unanimously and confidently on Option B from round 1 with no debate needed. Member B
  noted that triggering on wrapped height alone would be too broad because window resizes also change wrapping (and
  flagged watching copy cost on large drafts), while Member C noted that if a platform input method wraps purely through
  visual composition styling without changing the text string, watching wrapped bounds while focused would catch that
  too.
- On Q2, all three members agreed unanimously and confidently on Option A from round 1 with no debate needed, each
  noting the same small, already-accepted limit that arrow-key cursor movement does not scroll the enclosing panel.

## Members' answers

### Q1: A, first answer

#### As the user

I write in Japanese, answering an agent's long question. Once the form is full, my typing line sits at its bottom edge.
Each time a phrase wraps before I confirm it, the words I'm choosing slip out of sight. I need to see them at that
moment, because I'm picking the right characters. In a long answer this could happen every few lines. I'd conclude that
Farhelm wasn't tested with my language.

#### Decision

Make the panel follow unconfirmed text exactly as it follows ordinary typing, in every scrolling form. Do it as a small
follow-up.

#### Why

For someone who types this way, this is everyday use. The feature promises to keep the typing line in view, and it fails
at a moment a Latin-script user never sees.

I confirmed the cause. The text component deliberately sends no change event for unconfirmed text. The form already
works around that, but only for hidden characters. The shared text box could compare its current text with what it last
saw, which would replace that special case and fix every form at once. The one-time scroll step already exists, and so
does a test helper that imitates composing. No fork of the component is needed.

The maintainer's "edits only" choice was about arrow keys. Composing is editing, so this doesn't reopen it.

#### What the user would still run into

None.

#### Doubts

I read the code and didn't run it. The fix must not scroll when Farhelm itself changes the text, or when only the cursor
moves.

Option: B Confidence: confident Limits: none

### Q1: B, first answer

#### As the user

I'm writing a long answer in Japanese. Just as I reach the bottom of the form, the phrase I'm composing wraps out of
sight. I need to see that phrase to decide which conversion to accept. Having it reappear after I accept is too late.

I'd expect typing to feel the same throughout the answer, regardless of which language I'm using.

#### Decision

Keep the typing line visible while I'm composing, including when I change or cancel an uncommitted phrase. Apply this
across growing text boxes in scrolling forms.

#### Why

For someone who regularly uses an input method, composing is ordinary typing. The problem recurs whenever a sufficiently
long answer reaches the edge of the panel.

Farhelm can already read the uncommitted text. The question form uses that ability when an escaped copy changes above
the field. The shared input should recognize composition edits independently of whether that copy exists and use the
existing one-shot reveal after layout.

I'd keep the maintainer's decisions about manual scrolling and the unmodified input library. A change in the field's
height alone is too broad a trigger because resizing a window can also change how text wraps.

#### What the user would still run into

None specific to composition. Scrolling away deliberately should still work until the next edit.

#### Doubts

The shared input needs to distinguish composition changes from ordinary redraws without repeatedly copying large drafts.
That affects the implementation choice, but the existing question form demonstrates that the relevant text is available.

Option: B Confidence: confident Limits: none

### Q1: C, first answer

#### As the user

I'm typing Chinese, Japanese, or Korean into a long agent-question answer or prompt at the bottom of a scrolling dialog.
As my uncommitted phrase wraps onto a new line below the panel's edge, I'm suddenly typing blind—right when I need to
see the phrase to pick the right characters before committing. Worse, if my text happens to contain a hidden character,
the panel already scrolls right away, so ordinary text feels broken for no reason I could guess.

#### Decision

Plan a small follow-up so that whenever uncommitted input-method text changes inside a focused growing box (including
cancelling a composition), the surrounding panel scrolls immediately to keep the typing line in view, just like ordinary
edits.

#### Why

Input-method users are an everyday user group, not a rare edge case, and needing to see preedit text before committing
is fundamental to how input methods work. Fixing this in the shared input component handles every scrolling panel at
once rather than only agent questions with hidden characters.

This requires neither forking GPUI Kit nor using hidden Kit APIs. `question_dock.rs`'s existing tests already
demonstrate that during composition Kit updates the field's text, triggers redraws, and returns accurate preedit bounds
from documented `range_to_bounds`. Tracking the last-seen text for reveal separately from committed
`TextInputEvent::Changed` inside `components/text_input.rs` (reset on `set_text`, `set_text_at_end`, and `Blur`) is
small, keeps manual scrolling intact between keystrokes, and can even simplify `question_dock.rs`'s special-case reveal
hook.

#### What the user would still run into

None.

#### Doubts

If a platform input method wraps a line purely through visual composition styling without changing the text string,
text-change tracking alone would miss it; watching wrapped bounds or height while focused would catch that too if
needed.

Option: B Confidence: confident Limits: none

### Q2: A, first answer

#### As the user

I type a long answer and the line stays visible. I scroll up to reread the question and nothing pulls me back. When I
type again, I return to my line. That's what I'd want.

If I move up through a tall answer with the arrow keys, the cursor can leave the visible part of the form until I type.
I might notice that occasionally.

#### Decision

Nothing else needs to happen beyond Q1.

#### Why

The plan, report and code agree on the behavior. The tests cover wrapping, pasting, manual scrolling, tall boxes and
cancelled compositions. The landing review found no bugs.

The maintainer chose on the planning page to follow edits and not arrow keys. That was a deliberate choice, made with
this feature in view, and nothing new argues against it.

#### What the user would still run into

- **Arrow keys don't scroll the panel.** Nothing fundamental requires this. Following keyboard cursor movement as well
  would remove it. It's small, because nothing is lost, typing or scrolling brings the cursor back, and it only shows
  when an answer is taller than the visible form.

#### Doubts

Someone who edits long answers entirely from the keyboard may want arrow keys to scroll too. If that comes up in real
use, it's worth raising with the maintainer again.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I paste a long answer, add a paragraph, then scroll back to reread the question. I want the form to stay where I put it
while I read. When I start editing again, I want to see the line I'm changing, even if it's somewhere in the middle of a
very long answer.

I expect the same behavior when editing a launch prompt or writing feedback.

#### Decision

Keep the landed behavior, with the composition follow-up in Q1. I found no other change that needs action.

#### Why

The change addresses the original problem at the shared text field. It measures the typing line after wrapping, accounts
for scrolling inside the field and moves enclosing panels only as far as needed.

The added tests cover soft wrapping, explicit line breaks, the field reaching its height limit, manual scrolling, nested
panels and the extra copy that spells out hidden characters. They also check that later redraws and programmatic
replacements leave scrolling alone.

The question form retains a separate first appearance adjustment. That makes sense because a newly focused field can
have no position yet.

#### What the user would still run into

Moving the cursor with arrow keys alone can take it outside the surrounding panel's visible area. The next edit brings
it back. Following keyboard navigation separately could remove that limitation.

I would keep the maintainer's edits-only choice here. It is a modest inconvenience when navigating a tall answer, and it
leaves deliberate scrolling predictable.

#### Doubts

None beyond Q1.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

Typing, pasting, pressing Shift+Enter, or revealing escaped hidden characters in a growing box inside a scrolling form
keeps my active typing line in view without jumping back to the top of a tall box or fighting me when I scroll up to
re-read earlier text.

#### Decision

Nothing else needs to happen for this plan beyond Q1.

#### Why

Reviewing the landed commit (`76b36d328`), `focus::reveal_bounds` handles innermost-first nested scroll regions with
margin and delta accounting cleanly, `TextInput` clamps caret bounds to `input_bounds()` once a box hits its row cap and
scrolls internally, programmatic `set_text` and pointer clicks never arm a reveal, `respell_text` preserves pending
reveals, and real-text GUI tests cover wrapping, `Shift+Enter`, hidden-character wrapping, composition cancellation, and
manual scrolling. Edits-only triggering (rather than arrow-key navigation) was already settled with the maintainer
during planning.

#### What the user would still run into

Moving the cursor with arrow keys alone into lines scrolled out of view does not scroll the surrounding panel until you
scroll manually or type an edit. Nothing fundamental requires this—tracking cursor moves could remove it—but the
maintainer already chose edits-only reveal, and a typical user can scroll the panel normally or type to bring the line
back.

#### Doubts

None.

Option: A Confidence: confident Limits: small
