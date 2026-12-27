# Follow-ups after allowing line breaks in suggested multi-line form answers

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of form-multiline-defaults
- Commit: 398e2d8fad79cf03cc71de12d9cae3a0c767234f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes updated Antigravity question forms so that an agent's suggested default answer for a multi-line
plain-text field can contain ordinary line breaks (including blank lines, with Windows line endings converted to
standard line breaks before checking answer length limits and saving the waiting question), instead of Farhelm
automatically declining the whole form with a warning. Tabs, standalone carriage returns, hidden or direction-changing
characters, and line breaks in single-line formatted fields (such as dates, times, emails, and web addresses) remain
rejected. Two follow-up questions came out of reviewing this change:

1. **Trailing line break hidden on the review step and submitted-form view:** When you fill out a multi-step agent
   question form, the final Review step shows each answer before you click "Submit", and you can also open the record of
   any submitted form in the conversation afterward. If a multi-line answer ends with a line break — either because you
   pressed Enter at the end or because the agent suggested an answer ending with one — both the Review step and the
   opened submitted-form record leave out that single final empty line (internal blank lines still appear, and multiple
   trailing line breaks show one fewer empty line at the end). Clicking "Submit" still sends the exact text including
   the trailing line break, and the text box shows it while you are editing. Should Farhelm leave this as it is
   (matching how conversation replies and terminals display text), change the Review step and submitted-form display in
   a small follow-up so trailing line breaks are visibly shown or marked, or set it aside for later review?
2. **Anything else needed after allowing multi-line suggested defaults:** Beyond that trailing line break display
   question, does anything else in this change need a fix, follow-up, or decision?

## As the user

1. I fill out an agent's question form that has a multi-line answer — for example, a commit message, a note, or a
   snippet of text — and the answer ends with a line break, either because I left the cursor on an empty last line or
   because the agent suggested one (which I can carry straight to the Review step without opening the text box to edit
   it). While editing the field, I can see that empty bottom line. On the Review step before submitting, every line of
   text and every blank line between paragraphs appears, but the final trailing empty line does not. For ordinary prose
   I would not notice or care; only when checking exact text where a final line break matters (such as file contents or
   expected command output) would I wonder whether the line break is still there, and clicking "Edit" on the Review step
   shows that it is.
2. An Antigravity agent sends a question form with a multi-line suggested answer, such as a commit message with a
   subject, a blank line, and a body. Instead of Farhelm automatically declining the whole form, it opens cleanly with
   the multi-line suggestion intact, lets me edit or submit it unchanged, and keeps the suggestion intact if the
   supervisor restarts while the question is waiting. Suggestions containing tabs, stray carriage returns, hidden
   characters, or line breaks in single-line fields are still automatically declined with a warning.

## Decision

1. **Trailing line break hidden on the review step and submitted-form view — tentative (recommendation, 2 of 3):** Leave
   the Review step and the opened submitted-form display as they are, matching how conversation replies and terminals
   render text, while continuing to submit the exact answer including any trailing line break. Changing the display was
   turned down by the majority because drawing an extra empty line looks like uneven spacing between answers rather than
   a clear trailing break, while adding a visible end-of-line marker adds unfamiliar clutter to ordinary prose answers
   for a rare edge case where nothing is lost and clicking "Edit" on Review confirms the exact ending. The third council
   member (unsure) recommends adding a subdued, separate indicator for trailing line breaks on both the Review step and
   the opened submitted-form record, because an agent's suggested answer can go straight to Review without the user ever
   editing the field.
   - _Limits:_ Someone checking on the Review screen whether an answer ends with a trailing line break has to click
     "Edit" to see it, and an opened record of an already-submitted form does not display that final trailing empty line
     either (avoidable, since an answer-specific display rule or indicator could show it; small, because the trailing
     line break is still sent unchanged, internal blank lines are shown, and ordinary prose answers are unaffected).
2. **Anything else needed — confident:** Nothing else needs to happen beyond item 1. Reopening the refusal of tabs in
   suggested multi-line answers was turned down because that boundary was already settled and there is no evidence of
   agents hitting it often enough to justify displaying tabs distinctly now. Persisting unsent form edits across
   quitting Farhelm was turned down here because losing unfinished edits on quit is a separate, pre-existing behavior of
   all question forms (unrelated to allowing multi-line defaults) and belongs with broader decisions about saving
   unfinished drafts.
   - _Limits:_ A suggested multi-line answer that contains a tab character still causes Farhelm to decline the whole
     form with a warning (avoidable by accepting tabs in multi-line fields once they are displayed distinctly; small,
     because most suggested answers are short prose, the user is told when it happens, and the agent can ask again).
     Separately — and not a limit introduced or changed by this decision — quitting Farhelm or resetting the app's
     connection to the helm loses unsent edits in any question form while the agent's original waiting suggestion
     survives.

## Why

1. Both the review step (`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs`, `review_row` calling
   `dock_prose`) and the expanded record of a submitted form render answers through
   `crates/farhelm-proto/src/direct_agent.rs` (`layout_lines` calling `exact_lines`), which intentionally omits a final
   trailing `\n` while preserving internal blank lines so conversation replies and terminals do not gain extra trailing
   space. For the majority, a trailing newline in plain text is routine and harmless — unlike hidden formatting
   characters or omitted actions covered by the 2026-12-24 ruling (`2026-12-24-questions-show-what-you-agree-to.md`) —
   and nothing is dropped on submit. All three members agreed an empty trailing row alone reads like uneven spacing; the
   majority judged a bespoke trailing-newline symbol to be visual clutter and an extra display convention not worth
   maintaining for a rare byte-exact case (even though `R-YC4WY` says Review shows "exactly what will be sent"). Member
   B remained unsure for Option B because a suggested default can bypass the editor entirely and reach Review unseen.
2. Inspecting `ddb930f3e` (#6745) and `plans/reports/form-multiline-defaults.report.md` confirms the landed behavior is
   complete and scoped cleanly: `read_text` normalizes `\r\n` to `\n` in one pass before length checks and storage only
   for unformatted plain-text fields (matching `question.rs::takes_lines`), `questions_fit` accepts `\n` on checkpoint
   restore while rejecting any `\r`, `is_presentation_unsafe` stays untouched for single-line callers, tests cover
   incoming forms, restored checkpoints, and untouched GUI submission, and the unreleased changelog fragment was amended
   rather than duplicated. Tab rejection was explicitly accepted at planning (`R-FW5K0`). Losing unsent form edits on
   app quit or connection reset affects blank forms, single-line forms, and multi-line forms identically, and the
   maintainer recently declined quit-persistence in related chat-draft work; all three members agreed it sits outside
   this change.

## Where the members differed

- **Q1:** In round 1, Members A and C chose Option A (`confident`, `small`) while Member B chose Option B (`confident`,
  `small`), also uncovering that the opened record of a submitted form shares the same omission. In round 2, A and C
  convinced B that an empty trailing row alone looks like uneven spacing; B narrowed its proposal to a subdued
  trailing-break indicator and dropped its confidence to `unsure`, while A and C held Option A (`confident`). Best
  argument against the majority recommendation: an agent's suggested answer can go straight to Review without the user
  opening the editor, and the written rule promises Review shows exactly what will be sent, so an invisible trailing
  newline could slip past someone checking exact file contents or test output.
- **Q2:** All three members chose Option A (`confident`) in round 1, but Member B initially marked `Limits: avoidable`
  because quitting Farhelm or resetting its connection loses unsent form edits. In round 2, B withdrew the `avoidable`
  rating after agreeing with A and C that losing unfinished edits on quit is a pre-existing limitation of all forms
  rather than a limit of allowing multi-line defaults, and C updated its `Limits` from `none` to `small` to acknowledge
  A's direct point about tab-containing suggestions.

## Members' answers

### Q1: A, first answer

#### As the user

I type a commit message into an agent's question, leave the cursor on an empty last line, and go to the review step. I
see my words but not the empty line. I wouldn't notice. If someone pointed it out, I wouldn't care, because nothing I
wrote is missing and the agent reads the same answer.

I can't think of a realistic question where one line break at the very end changes what the agent does.

#### Decision

Leave it. The review keeps showing every line with text on it and every blank line between them, and the answer is still
sent exactly as entered.

#### Why

The review exists so I can catch a wrong answer before sending it, and an invisible ending can't make my answer wrong in
any way I'd act on. Drawing the extra line would only look like slightly more space before the next question. Marking it
with a symbol would add clutter that needs explaining.

I checked the code. Only the last line break is dropped, and blank lines in the middle are drawn. The rule does say the
review shows "exactly what will be sent", so this is a small departure from its wording. The fix would be a few lines.
That makes it harmless to include when someone next edits the review, but not worth a follow-up or a queue entry.

#### What the user would still run into

- **An unseen final line break in the review.** Nothing fundamental requires it, and a few lines of code would remove
  it. A typical user wouldn't notice or be bothered. Nothing they made is lost.

#### Doubts

An agent could ask for text to be written to a file byte for byte. Even then, the line break is sent.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I check my answers before sending them. An answer whose text ends with an empty line looks the same as one without it. I
don't notice, because every word and every blank line inside the text is there.

B imagines that I paste the contents of a file. If I did notice the empty line was gone, I'd press Edit, see it still
there, and carry on.

#### Decision

Leave it. The review and the submitted answer keep showing all the text and the blank lines between it, and the answer
is sent exactly as entered.

#### Why

The review should help me catch an answer I'd want to change. A line break at the very end almost never makes me want to
change anything.

Showing it well costs more than I said before. B is right that an empty line alone would look like spacing between
answers, so it needs a visible mark. Then people who don't care about line endings would see an unfamiliar symbol and
wonder what it means.

#### What the user would still run into

- **A final line break isn't visible in the review or in the opened record of a submitted form.** Nothing fundamental
  requires it. Removing it would take a display rule and a mark just for answers. A typical user wouldn't be bothered,
  and nothing they wrote is lost.

#### Doubts

The written rule promises that the review shows "exactly what will be sent". Someone who reads that strictly would side
with B.

#### What changed

My answer didn't. B's best argument is that a file's final newline can matter. But it is sent, and I can confirm it with
one press of Edit. B also showed that the opened record of a submitted form has the same gap, which I had missed. It
doesn't make the gap more harmful.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I paste a block of text that the agent will use as the contents of a file. I want the file to end with a newline. I can
see the extra line while editing, but when I move to Review it disappears. I go back to check whether Farhelm removed
it. If the agent suggested the text and I went straight to Review, I might never realize the newline was there.

#### Decision

Show trailing line breaks in answers on Review and when I open the submitted form in the conversation. Leave ordinary
conversation replies and terminals alone.

#### Why

Review is where I check exactly what I'm sending. A final newline can matter even when all the words are right.

The answer survives intact. The display loses the distinction because both Review and the expanded record of a submitted
form use the ordinary conversation line splitter. A small answer-specific display rule would fix both places. I'd favor
a visually distinct indication of the ending when an empty line alone would look like spacing between fields. It should
distinguish multiple trailing breaks too.

#### What the user would still run into

The collapsed record of a submitted form still shows only a summary. Opening it reveals the complete answer. That's
intentional and unlikely to bother anyone who knows it opens.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

An agent asks me for the expected output of a command so it can write a test. It suggests an answer and I go straight to
Review. Whether the output ends with a newline matters here. I can't tell from Review, and I may have no reason to
suspect there's anything to check.

For ordinary prose or a commit message, I probably wouldn't care.

#### Decision

Indicate trailing line breaks on Review and in the expanded record of a submitted form. Leave ordinary conversation
replies and terminals alone.

#### Why

The useful distinction is between reading a message and checking a value I'm about to send. Review expressly promises
the latter. The suggestion can go straight to Review without my ever seeing the editor.

Both Review and the expanded record already obtain the complete answer before splitting it into display lines. A shared
answer-specific display rule could preserve the distinction in both places. I'd use a subdued, clearly separate
indication of the ending, which doesn't become part of the answer.

#### What the user would still run into

An occasional extra indication on an otherwise ordinary prose answer. That's avoidable by showing it only on demand, but
making people discover how to check an invisible difference seems worse.

#### Doubts

I don't know how often agents ask for text whose exact ending matters. The benefit could be quite small.

#### What changed

A and C convinced me that an extra blank row alone is a poor fix. It looks like spacing. I still favor an explicit
indication because a suggested answer can bypass the editor, and sending the right bytes doesn't help someone detect a
wrong suggestion.

Option: B Confidence: unsure Limits: small

### Q1: C, first answer

#### As the user

I fill out a multi-step agent question form where one field takes several lines—say a commit message, note, or text
snippet—and either I press Enter at the end or the agent's suggested answer ends with a line break. While typing in the
text box, I can see the cursor's blank line at the bottom. When I reach the review screen to check my answers before
clicking Submit, that trailing blank line isn't shown, so the answer looks the same as one without it. In ordinary use I
wouldn't notice or care; a trailing newline at the end of a multi-line reply is routine and doesn't change what the text
says.

#### Decision

Leave the review step as it is. Keep rendering answers the same way terminals and conversation replies do, without
adding an empty trailing row, while still submitting the exact text entered.

#### Why

A trailing line break on a plain-text form answer is harmless and commonplace—tools and agents frequently emit
newline-terminated text—unlike the deceptive omissions or hidden formatting characters that the maintainer's earlier
approval-card ruling targeted. Rendering an extra blank line on the review screen would mostly look like uneven spacing
between review rows rather than clearly signaling a trailing newline, and adding a visible newline marker would add
visual clutter and diverge from how the submitted answer renders in the transcript right above it (`question_dock.rs`
and the transcript both use `layout_lines`, which intentionally drops a final trailing newline).

#### What the user would still run into

Someone who specifically wants to verify on the review screen whether an answer ends with an extra line break has to
click Edit to check it. Nothing fundamental requires this—the review step could draw an extra blank line or a
trailing-newline indicator—but a typical user is unlikely to run into or be bothered by it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I fill out a multi-step agent question form where one field takes several lines—a commit message, note, or text
snippet—and either I press Enter at the end or the agent's suggestion ends with a line break. I see the empty bottom
line while typing, and when I reach the review screen that trailing blank line isn't shown, even though clicking Submit
sends it verbatim. In ordinary use I wouldn't notice or care; a trailing newline at the end of a multi-line answer is
routine and doesn't change what the text says.

#### Decision

Leave the review step as it is. Keep rendering answers the same way terminals and conversation replies do, without
adding an empty trailing row or a special trailing-newline marker, while still submitting the exact text entered.

#### Why

Member B's strongest example—pasting exact file contents that must end with a newline—is rare in agent question forms,
and nothing is actually lost or altered because the trailing newline is still submitted verbatim and visible whenever
you edit the field. Meanwhile, fixing Review (and the expanded submitted-form record) requires either an empty bottom
line that reads like uneven row spacing, or a bespoke trailing-newline indicator that would add visual noise to
completely ordinary newline-terminated text and diverge from how terminals and chat replies render right above it
(`layout_lines` drops only the final trailing break while preserving internal blank lines). That extra convention isn't
worth it for a rare edge case with no data loss.

#### What the user would still run into

Someone who specifically wants to confirm on the review screen whether an answer ends with a trailing line break has to
click Edit to check. Nothing fundamental requires this—Review could show an extra blank row or indicator—but a typical
user is unlikely to run into or be bothered by it.

#### Doubts

None.

#### What changed

Nothing changed my vote. Member B's file-contents example is the strongest case for B, and I agree Review slightly
departs from showing every byte, but the trailing newline is still sent intact, the scenario is rare in question forms,
and adding a custom newline marker would clutter ordinary answers.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

An agent suggests a commit message with a subject, a blank line and a body. It used to be declined before I ever saw it.
Now it appears in the box as written, and I can edit or submit it. That is what I'd expect.

If the suggestion contains a tab, such as an indented code snippet, the question is still declined and I get a warning.
I'd find that a little strict, but I'm told about it.

#### Decision

Nothing else needs to happen.

#### Why

I read the change and its tests. Line breaks are accepted only in boxes that can show them, Windows line endings are
converted before length limits are checked, and a waiting question survives a restart with its blank lines intact.
Characters that could hide something are still refused.

The tab refusal was agreed when this was planned. I found no evidence of agents running into it, so reopening it now
would be guesswork.

#### What the user would still run into

- **A suggestion containing a tab still gets the whole form declined, with a warning.** Nothing fundamental requires it.
  Farhelm could accept tabs in multi-line boxes once it's clear that the box shows them distinctly. A typical user would
  rarely meet it, because most suggested answers are short prose, and the agent can ask again.

#### Doubts

If agents start suggesting code or Makefile snippets as answers, the tab limit would become annoying and should be
revisited.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

An agent suggests a message of several paragraphs. I can read it, edit it, switch to another session and come back to
it. If I quit Farhelm halfway through editing, my edits are gone and the original suggestion is back. That would annoy
me, but it's true of every question form and has nothing to do with line breaks.

#### Decision

Nothing else needs to happen for this change.

#### Why

The change does what was agreed, and I found nothing wrong with it.

Losing unsent edits on quitting shouldn't make this decision tentative. The question is what this change still needs.
The change didn't cause that loss, and no decision about line breaks would remove it. The same loss applies to a
one-line answer.

The maintainer has also seen a closely related case. For unsent chat messages, they chose the fixes without the separate
option to keep drafts after the app closes. That wasn't about forms, so it doesn't settle them. If forms deserve better,
it should be asked as its own question, together with chat drafts.

#### What the user would still run into

- **A suggestion containing a tab still gets the form declined, with a warning.** This is avoidable by accepting tabs in
  multi-line boxes. A typical user would rarely meet it, and the agent can ask again.

Separately, and not a limit of this decision, unsent edits in any form are lost on quitting.

#### Doubts

Multi-line suggestions make longer edits more likely, so the existing loss could hurt slightly more than before.

#### What changed

My answer didn't, but B named a real loss that I should have mentioned. I agree that losing something the user wrote is
never small. I don't count it here because it belongs to forms in general.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

Antigravity asks me to edit a proposed message with a subject, a blank line and a body. I expect to be able to accept it
unchanged, edit the second paragraph, or look at another session and come back. If the host restarts while the question
is waiting, I expect the same suggestion to be there.

#### Decision

Keep the change as landed, apart from Q1. I found no additional problem with accepting multi-line suggestions.

#### Why

The change makes the suggestion subject to the same length checks as the answer I'll actually send. Windows line endings
count once, including when checking a minimum length. Blank lines survive submission and restoration of the waiting
question.

The exception is confined to ordinary newlines in free text. It doesn't relax the checks on formatted fields, other
hidden characters or previously saved suggestions containing carriage returns. The tests cover the distinction between
incoming and saved text and submitting an untouched suggestion.

#### What the user would still run into

Quitting the app or resetting its connection to the helm can lose my unsent edits, even though the agent's original
suggestion survives. That's a real, avoidable loss. Keeping edits would require private draft storage and matching them
back to the same waiting question. It's an existing limitation of forms generally. The maintainer recently declined to
include persistence after quitting in the related chat-draft work, so I wouldn't reopen it as part of this change.

#### Doubts

None about the change itself.

Option: A Confidence: confident Limits: avoidable

### Q2: B, final answer

#### As the user

Antigravity suggests a commit message with a subject, a blank line and a body. I can accept it or change a paragraph. If
I switch sessions and come back, I expect my edits to remain. If the supervisor restarts while the question waits, I
expect the original suggestion to remain available.

#### Decision

Nothing else needs to happen for multi-line suggestions beyond Q1.

#### Why

The landed change accepts ordinary line breaks where the editor can show them, normalizes Windows endings before
checking length, and preserves blank lines through restoration and submission. It keeps single-line fields and other
hidden characters subject to their previous checks.

The maintainer explicitly chose those boundaries. The change doesn't introduce a separate way of storing or editing a
user's unfinished answer.

#### What the user would still run into

A suggested code snippet containing tabs can still cause the whole form to be declined, with an explanation. Farhelm
could accept tabs if it displayed them distinctly. This is a small limitation for ordinary prose suggestions, and I
found no evidence that tabbed suggestions are common enough to revisit the decision.

#### Doubts

None.

#### What changed

I withdraw my earlier `avoidable` classification here. Losing unfinished edits on quitting remains serious. But that
happens equally with a blank form, a single-line suggestion or a multi-line suggestion. This decision neither introduces
nor worsens it. The maintainer also considered persistence after quitting separately in the related chat-draft work. It
belongs with that broader decision about unfinished work, outside this one.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

An Antigravity agent sends a question form with a multi-line suggested answer, including blank lines or Windows line
endings. The form opens cleanly instead of being declined whole, shows the suggestion across multiple lines without a
false hidden-character warning, survives a restart, and submits the text as shown. Tabs, stray carriage returns,
invisible formatting controls, and line breaks inside single-line fields like emails or dates are still refused so
nothing hidden gets sent behind my back. Beyond Q1, I don't hit any surprise or missing piece.

#### Decision

Do nothing else for this change beyond Q1.

#### Why

Checking the landed change (`ddb930f3e`) confirms every part of the planned behavior is in place: `read_text` normalizes
`\r\n` to `\n` in one pass before length checks and storage only for unformatted plain-text fields (matching
`question.rs::takes_lines`), `questions_fit` accepts `\n` on restore while refusing any `\r`, `is_presentation_unsafe`
stays untouched for single-line callers, tests cover incoming forms, restored checkpoints, and GUI submission, and the
unreleased changelog fragment was amended rather than duplicated.

#### What the user would still run into

None beyond Q1 and the maintainer's already-settled rule that forms whose suggested defaults contain tabs or other
unsafe characters are declined.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q2: C, final answer

#### As the user

An Antigravity agent sends a question form with a multi-line suggested answer containing blank lines or Windows line
endings. The form opens cleanly instead of being declined whole, shows the suggestion across multiple lines without a
false hidden-character warning, survives a restart, and submits as shown. Tabs, stray carriage returns, invisible
formatting controls, and line breaks in single-line fields like emails or dates still decline the form with a warning.
Beyond Q1, nothing about this change trips me up.

#### Decision

Do nothing else for this change beyond Q1.

#### Why

Checking `ddb930f3e` confirms every requirement of `form-multiline-defaults` landed cleanly: `read_text` normalizes
`\r\n` once before length checks only for unformatted plain-text fields, `questions_fit` accepts `\n` on restore while
refusing any `\r`, and `is_presentation_unsafe` stays unchanged for single-line callers.

On the `Limits` question: losing unsent form edits when quitting the app or resetting its connection (Member B's point)
is a general, pre-existing behavior of all forms—unrelated to allowing line breaks in suggested defaults, and already
declined by the maintainer for unsent drafts generally—so it should not count as an avoidable limit of _this_ decision.
By contrast, Member A's point—that an agent suggesting a tab-indented snippet still gets the whole form declined—is
directly part of this change, explicitly confirmed by the maintainer, and `small`.

#### What the user would still run into

A suggested multi-line answer containing a literal tab still causes the form to be declined with a warning. Nothing
fundamental requires this—Farhelm could eventually allow tabs in multi-line boxes if shown distinctly—but it was
explicitly accepted at planning, most suggestions are short prose, and the user is told when it happens.

#### Doubts

None.

#### What changed

My Option A vote didn't change, but I updated `Limits` from `none` to `small` to acknowledge Member A's direct point
about tab-containing suggestions. I disagreed with Member B's `Limits: avoidable` rating because losing unsent form
edits on quit is a separate, pre-existing, maintainer-settled draft limitation outside this change's scope.

Option: A Confidence: confident Limits: small
