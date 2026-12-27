# Follow-ups after terminal scrolling, tab-switch cleanup, and right-to-left text fixes

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of terminal-scrolls-and-draws
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes fixed twelve terminal scrolling, tab-switching, text-size, display, and right-to-left text bugs:
scrolling back on a disconnected terminal even when its program had taken the mouse, fixing Linux mouse-wheel scroll
distances and making small touchpad and wheel movements add up smoothly, telling terminal programs when a tab loses
focus while clearing link highlights and stopping pending file checks on tab switch, redrawing disconnected terminals
right away when text size changes, stopping moving the pointer without clicking over a terminal from clearing a
selection or blocking automatic Enter after voice dictation, fixing multi-part emoji icons, keeping tab characters with
a background color as tabs when copying, not erasing characters left of the cursor when a terminal program deletes past
the end of a line, displaying wrapped Hebrew and Arabic paragraphs in reading order, and keeping as much of the start of
a collapsed right-to-left chat preview line as fits. Three follow-up questions came out of reviewing these changes:

1. **Switching from a chat view to a shell tab leaves a pending host file check running:** This has no visible effect on
   screen. When you rest the pointer on a printed file path, Farhelm asks the host whether that file exists. Terminal
   tabs now cancel any pending file check immediately when you switch to another tab, whereas switching from an agent's
   chat view (as opposed to a terminal tab) to a shell tab clears the link highlight visually without cancelling the
   pending check on the host, so the host finishes a check nobody is waiting for. Should the council recommend leaving
   this as is or making a small follow-up so leaving a chat view cancels any pending host file check immediately,
   matching terminal tabs?
2. **Hebrew or Arabic sentences containing a file name still swap clauses within a line in chat view:** Wrapped Hebrew
   and Arabic paragraphs now display their wrapped lines in reading order, but in an agent's chat view, a Hebrew or
   Arabic sentence containing a Latin file name or command still arranges its clauses left-to-right around that file
   name within a single line — so a sentence meaning "Delete one file and not another" can read as "and not another,
   delete one file", inverting its meaning. Approval cards already lay out mixed right-to-left sentences cleanly, and
   this chat-view bug is already recorded as a high-priority issue to review later. Should Farhelm leave it to be
   weighed later with other recorded issues, fix it right away so chat prose reads in its natural direction (keeping
   code, file paths, and commands left-to-right) and update Farhelm's written text-direction rules to match, or leave it
   as is for good?
3. **Anything else needed after these changes:** Beyond those two questions, does anything else in these changes need a
   fix, follow-up, or decision?

## As the user

1. I rest the pointer on a file name in an agent's chat reply, then switch to a shell tab before the host finishes
   checking whether the file exists. On screen the highlight disappears right away, so on a fast host I notice nothing;
   on a slow or stalled remote host, an abandoned file check keeps running in the background after I have left the view.
2. I chat with an agent in Hebrew or Arabic. It replies with a sentence naming two files — for example, "Delete the old
   config and not the new config" with two English file names. Because Farhelm arranges the Hebrew words left-to-right
   around the file names, the sentence reads backwards and can tell me to delete the wrong file, with nothing on screen
   hinting at a display bug. Once chat sentences do read right-to-left, I also expect any clickable file path or inline
   code inside them to keep its color and hover underline on the right words rather than shifting onto neighboring text.
3. My connection drops while a full-screen program that used the mouse is running in a terminal. I can now scroll back
   through the retained output to read an error message, and I drag across it to copy it — but plain dragging selects
   nothing. Because a separate recent change stopped showing the Option/Shift-drag workaround notice on disconnected
   terminals, dragging now fails silently with no hint on screen. Separately, if I scroll or click inside a terminal
   whose running program uses the mouse while a dictated message is still uploading, the prompt is pasted into the
   terminal but waits for me to press Enter myself without saying why.

## Decision

1. **Switching from a chat view to a shell tab leaves a pending host file check running — confident:** Make a small
   follow-up so switching away from a chat view cancels any pending host file check immediately, matching terminal tabs,
   while leaving user-started downloads and copies alone. Leaving it as is was turned down because Farhelm's file-link
   behavior is supposed to cancel checks when leaving a link, a slow or stalled host can otherwise keep an abandoned
   check running indefinitely, and reusing the same cleanup behavior terminals already use keeps the change tiny.
   - _Limits:_ None visible to the user. A check that had already reached the host before cancellation arrived may still
     finish on the host, though its result is ignored and cannot affect the next hover (necessary network race; no
     visible effect).
2. **Hebrew or Arabic sentences containing a file name in chat view — confident:** Make a follow-up right away so chat
   prose (including replies, headings, table cells, questions, and both collapsed preview lines and expanded messages)
   reads in its natural language direction while keeping inline code, code blocks, file paths, and commands
   left-to-right, and update Farhelm's written text-direction rules to cover chat prose alongside approval cards. As all
   three council members agreed during follow-up discussion, fix misplaced link colors and hover underlines in
   right-to-left text inside this same follow-up: laying out mixed sentences right-to-left without fixing how Farhelm
   draws colors and underlines would cause file-path links and inline code inside Hebrew or Arabic replies to lose their
   highlight colors and underlines or paint the wrong words. Waiting for a later review pass or leaving it as is was
   turned down because inverting the meaning of an agent's instruction can make a user act on the opposite meaning
   without realizing anything is wrong.
   - _Limits:_ A Hebrew or Arabic sentence that starts with a Latin word or file name may still be laid out
     left-to-right because plain text does not state its language direction and Farhelm guesses direction from the first
     letter with a clear left-to-right or right-to-left alphabet (necessary, because plain text lacks explicit direction
     information). Right-to-left chat paragraphs stay left-aligned rather than right-aligned (avoidable layout choice;
     small).
3. **Anything else — tentative (recommendation):** Leave disconnected-terminal drag selection and explaining why
   automatic Enter was withheld after scrolling or clicking to be weighed later with other recorded follow-up issues,
   with misplaced colors and underlines in right-to-left text folded into item 2 above. Two of three council members
   recommend no additional immediate follow-up, assuming the on-screen notice still tells users to hold Option or Shift;
   the third member checked the latest version of the app, found that a separate recent change had already stopped
   showing that notice on disconnected terminals (so plain dragging now fails silently), and recommends promoting
   disconnected-terminal drag selection into a small follow-up now. Keeping automatic Enter withheld after scrolling or
   clicking a terminal whose program uses the mouse during a dictated upload was supported unanimously because a scroll
   wheel can send arrow keys and a click can change an on-screen choice in that program, making automatic submission
   unsafe; explaining why Enter was withheld belongs in a later pass alongside the broader recorded issue covering all
   cases where an uploaded dictation waits for Enter. Adding a manual Mac check for shortened right-to-left preview
   lines was turned down because the way Farhelm measures how much text fits works the same way on macOS and Linux, and
   automated Mac tests already passed.
   - _Limits:_ Until a later pass schedules the fix, dragging to select on a disconnected terminal whose program had
     used the mouse selects nothing unless you hold Option or Shift — and because a separate recent change stopped
     showing the workaround notice on disconnected terminals, nothing on screen tells the user about Option or Shift
     (avoidable by giving mouse ownership back to the terminal on disconnect, matching scrolling; the two majority
     members treated this as small assuming the notice still taught the workaround, while the dissenting member found
     the notice is gone and argued that silent failure justifies fixing it now). Scrolling or clicking a terminal whose
     running program uses the mouse while a dictated message uploads leaves the pasted prompt waiting for Enter without
     explaining why (withholding automatic Enter is necessary because Farhelm cannot know what the program did with the
     input; the missing explanation is avoidable and already recorded for a later pass; small, because the text stays
     pasted and one Enter sends it). On Linux, high-resolution scroll wheels over programs that use the mouse can send
     up to three steps per notch (avoidable; small, and the Linux app does not yet ship with an installer), and a
     collapsed Arabic preview line may occasionally stop one letter early in connected script (avoidable with extra
     measurements; small).

## Why

1. **Chat-view hover cancellation:** `R-HDDB6` requires leaving a link hover to cancel its in-flight check.
   `AttachedTerminal::tab_hidden` now does this (`#6513`), whereas `DirectAgentView::tab_hidden` calls
   `TranscriptLinks::hidden` which clears the hover state and relies on the next paint to call `follow_hover` — which
   never runs while the chat view is hidden. There is no deadline on these host requests, so a slow or stalled host can
   leave one pending indefinitely. Calling `self.follow_hover(cx)` inside `TranscriptLinks::hidden` in
   `crates/gui/farhelm-gui/src/direct_agent/links.rs` (plus a unit test) fixes the inconsistency in roughly one line,
   matching Principle 12 ("Fix the pattern, not the instance") and prior maintainer rulings on cheap internal loose ends
   (`2026-12-24-internal-loose-ends.md`).
2. **Right-to-left chat prose and style runs:** Reversing the meaning of a coding agent's reply is a high-severity
   correctness and safety bug, and `HostSentence::by_first_letter` in `crates/gui/farhelm-gui/src/host_text.rs` already
   solves it for approval cards (`approvals/card.rs`). Applying natural prose direction to prose rows in
   `crates/gui/farhelm-gui/src/direct_agent/view.rs` (`Markdown` replies, headings, table cells, collapsed and expanded
   rows) while keeping `RowText::Host` technical spans (code, commands, paths) isolated left-to-right — and updating
   `R-V21EK` / `R-67S0N` — closes `review_feedback_queue/approval-hides-right-to-left-prompt.md` without another triage
   round-trip. Crucially, `paint_line` in `vendor/gpui/src/text_system/line.rs` advances through style runs only forward
   by `glyph.index`; once Q5 lays out mixed Hebrew/Arabic sentences right-to-left, trailing Hebrew glyphs draw first
   with higher byte indices and skip past middle Latin file-path or inline-code style runs, breaking link underlines and
   highlights (`R-F53V8`, `R-NFHM0`). Fixing `review_feedback_queue/right-to-left-style-runs-misplaced.md` inside Q5's
   follow-up prevents Q5 from regressing link visibility.
3. **Anything else:** Hosted Mac automated tests already passed the macOS wrapped-RTL test at landing, and the
   closed-row binary search uses engine-independent width measurement, so no manual Mac check is warranted (Principle
   15). Withholding automatic Enter after scrolling or clicking a mouse-reporting terminal during dictation upload
   (`review_feedback_queue/pointer-motion-counts-as-typing.md`) is the safer default because wheel turns can become
   arrow keys and clicks can change prompts, and explaining withheld sends belongs in
   `review_feedback_queue/withheld-dictation-send-unexplained.md` through ordinary triage. For disconnected-terminal
   drag selection (`review_feedback_queue/wheel-dead-on-disconnected-terminal.md`), the majority (Members B and C)
   treated it as non-urgent triage work because handling drags spanning disconnect/reconnect takes care and they
   believed the on-screen notice named the Option/Shift workaround; Member A verified the current code and found that
   later commit `#6579` restricted that drag notice to terminals that accept input, leaving disconnected drag selection
   failing silently.

## Where the members differed

- **Q4 (unanimous in round 1):** All three members chose Option B (confident) from the start, agreeing that cancelling
  in-flight chat file checks on tab switch is a one-line consistency fix matching `R-HDDB6` and terminal tabs. No debate
  was needed.
- **Q5 (unanimous in round 1):** All three members chose Option B (confident) from the start, agreeing that inverted
  meaning in Hebrew/Arabic chat replies warrants an immediate follow-up updating `R-V21EK` rather than waiting for
  triage. Member A also noted in round 1 that `review_feedback_queue/right-to-left-style-runs-misplaced.md` should be
  fixed alongside Q5, which all three members confirmed during the Q6 debate. No Q5 debate was needed.
- **Q6 (tentative 2-to-1 split after three rounds):**
  - _Agreed parts:_ By round 3, all three members agreed confidently that `right-to-left-style-runs-misplaced.md` must
    be fixed inside Q5's follow-up (so Q5 does not regress link colors and underlines in Hebrew/Arabic chat replies),
    and that scrolling or clicking during dictation upload stays in ordinary triage.
  - _Round 1:_ Members A and C chose Option A (confident: leave disconnected-terminal drag selection and dictation
    scrolling in ordinary triage; A folded `right-to-left-style-runs-misplaced` into Q5 while C left it separate).
    Member B chose Option B (confident: promote disconnected-terminal drag selection, explaining withheld dictation
    Enter, and `right-to-left-style-runs-misplaced`).
  - _Round 2:_ Member B moved to Option A (confident), agreeing with A to fold style-run painting into Q5 and leave
    disconnected-terminal drag selection and dictation upload explanation in ordinary triage. At the same time, Member C
    moved from Option A to Option B (confident) after verifying `paint_line` in `vendor/gpui/src/text_system/line.rs`
    and arguing that disconnected-terminal drag selection should also be promoted now to finish `R-VW7J4`.
  - _Round 3:_ Members B and C converged on Option A (confident) — C moving back from B to A once style-run painting was
    agreed as part of Q5, reasoning that disconnected-terminal drag selection is already queued, loses nothing, and
    shows the Option/Shift workaround in the notice. However, Member A moved from Option A to Option B (confident) after
    checking the current code and discovering a fact that changes the premise of B and C's reasoning: a later change
    (`#6579`) restricted the Option/Shift drag notice to terminals that take input, so the notice no longer appears on a
    disconnected terminal (and `review_feedback_queue/wheel-dead-on-disconnected-terminal.md` still describes the older
    behavior). Because dragging on a disconnected mouse-reporting terminal now fails silently with no on-screen hint
    while scrolling works on the same screen, Member A recommended promoting disconnected-terminal drag selection into a
    small follow-up now.
  - _Best argument against the majority recommendation (Member A's verified finding):_ Both majority members assumed the
    Option/Shift-drag workaround was still discoverable from the on-screen notice, but `#6579` removed that notice on
    disconnected terminals. Without it, dragging across an error message on a disconnected screen fails silently with no
    way for a user to discover Option/Shift, making the silent failure harder to leave for ordinary triage.

## Members' answers

### Q4: A, first answer

#### As the user

I rest the pointer on a file name in an agent's chat, then switch to a shell tab. I see nothing wrong. The host finishes
one tiny check that nobody needs. I can't think of a situation where I'd notice.

#### Decision

Make the small follow-up: leaving a chat view cancels the check at once, as leaving a terminal tab does. It isn't urgent
and can go along with other work on the chat view.

#### Why

This is about consistency, not a visible problem. The written rule says that leaving a link cancels its check. Terminals
now follow it and the chat view doesn't.

Normally the next redraw cancels the check, but a hidden chat isn't redrawn. The function that does it already exists,
so hiding the chat only needs to call it after clearing the hover. That is about one line and a test. The maintainer
chose to fix small loose ends like this before and dropped only the costlier ones. Leaving it would mean writing down an
exception or having later reviews find it again, and both cost more than the fix.

#### What the user would still run into

None.

#### Doubts

The benefit is close to nothing, so it would be reasonable to leave it. If the fix turned out to need more than a few
lines, I'd drop it.

Option: B Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I hover over a filename in an agent's reply, switch to a shell tab to investigate something, then return. I expect the
filename to be checked again when I point at it, particularly if I just changed the file in the shell.

I wouldn't notice an unnecessary check finishing in the background.

#### Decision

Cancel the chat's pending file check when the chat disappears, and check again on a new hover. Leave downloads and
copies I explicitly started alone.

#### Why

The practical benefit is modest, but the change is particularly simple. Both views already share the machinery that
checks a file and abandons a request when the hover ends.

The chat clears its hover when hidden, but ordinarily tells that machinery about the change during drawing. A hidden
chat stops drawing. The terminal already handles this exact situation explicitly.

There is also no deadline on these requests. A slow or stalled host can leave one pending for considerably longer than
the brief's description suggests.

This fits the maintainer's earlier decision to remove inexpensive internal loose ends, including work that continues
after the user leaves a view.

#### What the user would still run into

None. A host might finish a check that had already reached it before cancellation took effect. That race is unavoidable
and has no visible consequence. The result should have no authority over the next hover.

#### Doubts

None. I would keep the change limited to ending the hover through the existing shared machinery.

Option: B Confidence: confident Limits: none

### Q4: C, first answer

#### As the user

I hover over a file path in an agent's chat view and immediately switch to a shell tab before the host finishes checking
whether the file exists. On screen the highlight disappears as expected, so I wouldn't notice anything broken in
ordinary fast-host use, though on a slow or stalled remote filesystem I wouldn't want Farhelm keeping an abandoned file
check running in the background while I work in another tab.

#### Decision

Plan a small follow-up so switching away from a chat view immediately cancels any in-flight host file check, matching
how terminal tabs already behave.

#### Why

Even though the user rarely sees a symptom, the inconsistency violates Farhelm's own file-link rule (`R-HDDB6`: leaving
a hover cancels the check)—the exact rule that prompted fixing `AttachedTerminal::tab_hidden` in `#6513`. Leaving one
surface cancelling checks on tab switch and its sibling not doing so breaks Principle 12 ("Fix the pattern, not the
instance") and leaves an untracked spec gap. The fix is essentially one line (`self.follow_hover(cx);` in
`TranscriptLinks::hidden` in `direct_agent/links.rs`, plus a test), which also re-arms any failed loopback-tunnel check
on tab switch and stops unnecessary background work on slow hosts, matching the maintainer's precedent on cheap
loose-end fixes (`2026-12-24-internal-loose-ends.md`).

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q5: A, first answer

#### As the user

I work with an agent in Hebrew. It writes "Delete `config.old` and not `config.new`", and the parts appear in the wrong
order, so I may read the opposite. I'd act on that, or stop trusting the chat. File names and commands appear in nearly
every reply from a coding agent, so I'd hit this all the time.

#### Decision

Fix it now. Chat prose reads in its own direction, while code, paths and commands inside it stay left to right. Links
and code must also keep their colors and underlines on the right words.

#### Why

Text that says the opposite of what the agent wrote is serious, even if few people use Hebrew or Arabic. Approval cards
already have the same fix, and the queue rates this high. Waiting for triage would only ask a question the maintainer
has effectively answered.

It takes more than switching on the approval cards' setting. Chat prose, inline code included, is drawn as one piece, so
each code span and path needs its own left-to-right protection.

There is also a trap. Colors and underlines are applied in drawing order and only move forward through the text. Today a
file name between Hebrew words usually gets the right color. Once the sentence runs right to left, it often wouldn't.
The queued finding `right-to-left-style-runs-misplaced` should therefore be fixed in the same work.

#### What the user would still run into

A Hebrew sentence that starts with a Latin word or file name may still be laid out left to right, because direction is
guessed from the first letter. Plain text doesn't state its direction, so any method has to guess.

#### Doubts

Nobody has looked at real Hebrew or Arabic in the Mac app. The color problem comes from reading the code.

Option: B Confidence: confident Limits: necessary

### Q5: B, first answer

#### As the user

An agent tells me in Hebrew which of two files to delete and which to keep. Both filenames are in English. I read the
reply, switch to a shell, and carry out the instruction.

If Farhelm has rearranged the words around those filenames, I can confidently do the opposite of what the agent
intended. There is no reason I would suspect a display problem.

#### Decision

Fix the reading direction of chat prose now, including mixed-language replies, questions and expanded messages. Keep
code, commands and paths in their expected direction and preserve which text each link opens.

#### Why

Correcting the order of wrapped rows leaves a more consequential error within each row. It can change the meaning of an
instruction even when the entire sentence fits comfortably on screen.

The approval-card work already demonstrates the problem and a suitable remedy. Its tests compare the positions of two
Latin filenames inside a Hebrew instruction.

Chat needs more care because prose, inline code, link labels and expanded destinations can share a sentence. Choose
direction for the surrounding prose and isolate the technical parts independently. Check both collapsed and expanded
representations, and verify that copying and clicking still refer to the intended text.

Update the shared direction rule and the directly integrated agent's rendering rule together. Use the existing
high-priority finding to track the work.

#### What the user would still run into

A sentence beginning with an unfamiliar Latin name may have ambiguous intended direction. Recognizing technical spans
separately will help, but an author can supply plain text with no indication of which language governs it. Perfect
inference requires information Farhelm doesn't have.

#### Doubts

None about the priority. Applying the approval-card setting indiscriminately to every chat value would be insufficient.

Option: B Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

I'm chatting with a directly integrated agent in Hebrew or Arabic, and it writes a sentence mentioning two files—for
example, "Delete `old.rs` and not `new.rs`". Because Farhelm orders the sentence's pieces left-to-right around the file
name, the clauses swap within the row so it reads like "and not `new.rs`, delete `old.rs`". That reverses what the agent
actually said, and I could easily act on the opposite meaning. I'd want chat messages to read in my language's natural
direction, just as approval cards already do, while keeping file names, paths, and commands left-to-right.

#### Decision

Plan a follow-up right away so agent chat prose reads in its natural direction while keeping code, file paths, and
commands left-to-right, and update the written text-direction rule to cover chat prose alongside approval cards.

#### Why

Text that can invert the meaning of an agent's instructions is a high-severity correctness and safety issue, not minor
polish. Leaving it in the review queue (Option A) only defers a decision we already have all the facts to make and
forces another triage round-trip. The mechanism (`HostSentence::by_first_letter`) already exists and is tested in
`host_text.rs` and used on approval cards (`approvals/card.rs`), so extending it to prose rows in `direct_agent/view.rs`
(`sentence` / `markdown_sentence`) while leaving code blocks, commands, and paths left-to-right is straightforward and
keeps the product consistent across surfaces.

#### What the user would still run into

- A Hebrew or Arabic sentence that starts with a Latin file name still lays out left-to-right. Necessary under Unicode
  first-strong isolation (`FSI`), because the first strong character sets the direction.
- Colors and underlines inside a single unbroken Hebrew or Arabic stretch can still land on the wrong words (separate
  queued GPUI painting bug, `right-to-left-style-runs-misplaced.md`; avoidable by looking up style runs by glyph index,
  small for typical users).
- Right-to-left chat paragraphs stay left-aligned rather than right-aligned (avoidable layout choice, small).

#### Doubts

Care is needed in `direct_agent/view.rs` to distinguish prose rows (`Markdown` replies, headings, table cells) from
technical `RowText::Host` rows (commands, diffs, code) so technical text never flips right-to-left.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

The wheel works on a disconnected terminal, resized text stays readable, and moving the mouse no longer drops my
selection. Two annoyances remain. Dragging to select on a disconnected terminal can do nothing if its program used the
mouse. Scrolling an agent while a dictated message uploads leaves the message unsent, so I press Enter myself.

#### Decision

Nothing else needs to happen beyond Q4 and Q5. The remaining problems are already in the review queue with their fixes
described, and can go through ordinary triage.

#### Why

I checked the report's leftovers against the queue:

- **Selecting on a disconnected terminal:** queued. Holding Option or Shift while dragging works, and the notice says
  so.
- **Scrolling or clicking during a dictated upload:** queued. It needs a real choice, because in some programs the wheel
  arrives as arrow keys and can change the prompt.
- **Misplaced colors in Hebrew and Arabic:** queued, and it should be done together with Q5.
- **The docs page that doesn't mention clicks and scrolling:** the next docs refresh can add it. The page already needs
  other dictation corrections.
- **Fast wheels on Linux sending up to three steps:** this is minor, and that app has no installer yet.

I read most of the code changes and found no new bug.

#### What the user would still run into

Both annoyances above, until triage. Nothing fundamental requires the first. Removing it means giving the mouse back to
the terminal when the connection drops. Each has an easy way around and loses nothing, so I'd call them small.

#### Doubts

If the queue won't be triaged soon, selecting on a disconnected terminal is the one I'd pull forward, because copying
the output is a main reason to keep that screen.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

My connection drops, and an error message is still on screen. I can scroll to it, but when I drag across it to copy,
nothing is selected and nothing tells me why. Copying that text is a main reason to keep the screen up. I'd conclude
that it can't be copied.

#### Decision

Let ordinary dragging select and copy text on a disconnected terminal, as a small follow-up now. Colors and underlines
in Hebrew and Arabic text are fixed inside Q5's work. Scrolling or clicking during a dictated upload stays in ordinary
triage.

#### Why

We all relied on the notice that names the way around it, holding Option or Shift. The current code no longer shows that
notice on a disconnected terminal. A later change (#6579) limits it to terminals that take input, which is right, since
the notice is about a running program. The queued finding still describes the old behavior.

So the drag now fails silently, and the user has no way to learn the extra key. The wheel works on the same screen, so
the difference makes no sense to them.

The cause is narrow. A press still counts as the program's although no program is listening. The terminal should own the
mouse whenever it isn't live, as it already does after the program exits. The follow-up must also handle a button held
while the connection drops or returns.

#### What the user would still run into

Scrolling or clicking while a dictated message uploads can leave it waiting for Enter, without saying so. Farhelm can't
know whether that input changed the prompt, so holding back is right. The missing explanation is avoidable and already
queued as its own finding. The text stays visible, and one key sends it.

#### Doubts

I read the code and ran nothing. If a reconnect usually follows within seconds, fewer people will meet this.

#### What changed

I moved from A to B. I had called this small because the notice taught the workaround. Checking the code showed that it
no longer appears there, which removes my main reason for waiting. Member C's conclusion is right, although the
misleading notice they describe is gone too.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

My connection drops while I am looking at a terminal program. I can scroll back through the retained output, but
dragging across an error message selects nothing. Farhelm then suggests using a copy command in a program I cannot
reach.

Separately, I dictate a prompt and scroll while it uploads. The prompt appears, but the agent never starts working. I
would like to know why.

#### Decision

Let ordinary dragging select and copy from a disconnected terminal wherever its retained output is interactive. Keep
withholding automatic Enter after mouse input sent to a program, explain when the prompt needs my Enter, and fix
misplaced right-to-left link styling alongside the chat work.

#### Why

A disconnected program cannot handle the mouse. The same reasoning that restored scrolling applies to selection. Make
the decision about who owns the mouse consistently, including through disconnection and reconnection during a drag.

Scrolling is different during dictation. A wheel turn can become arrow keys in a full-screen program, and clicks can
change a choice. Farhelm cannot generally know their effect. Keeping the prompt editable is safer. The existing finding
about unexplained withheld submission and the next documentation refresh should cover this.

The text painter advances through styles in source order even when drawing letters in reverse order. Correcting prose
direction makes it particularly important to keep underlines and colors attached to their actual links.

#### What the user would still run into

Some harmless scrolling would still require an extra Enter. Automatically distinguishing harmless scrolling from a
changed prompt would require knowledge of the terminal program's state that Farhelm lacks.

A closed Arabic row may occasionally fit another joined letter. Finding the exact longest prefix would require more
measurements for very little benefit.

#### Doubts

None. I would retain the existing Mac wheel behavior and avoid another manual testing requirement.

Option: B Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

My connection drops while I am investigating an error. I can scroll back to the relevant output, but dragging across it
selects nothing. The notice suggests a copy command that cannot work before telling me how to select with Option or
Shift.

That is confusing, although I can still get the text I need.

#### Decision

Leave disconnected-terminal selection and the explanation for withheld dictation submission in ordinary triage. Fix
misplaced colors and underlines as part of Q5's chat-direction change.

#### Why

The disconnected terminal should eventually handle selection locally, just as it handles scrolling. The misleading
advice should disappear with that fix. The existing finding describes both problems, and the working alternative is
available in the notice itself.

A complete fix must also handle a drag that starts before disconnection or continues through reconnection. That deserves
its own focused change.

The styling issue has a different priority. Q5 changes the drawing order of mixed-language sentences, exposing the
painter's assumption that styles always advance in text order. Shipping those changes separately risks breaking
previously correct link and code highlighting.

Withholding Enter after mouse input remains sensible because scrolling can send arrow keys and clicking can change a
choice.

#### What the user would still run into

Until triage, copying from some disconnected terminals requires an extra modifier, and a dictated prompt can wait for
Enter without explanation. Both are avoidable through the queued changes. Neither loses work, and both have
straightforward workarounds.

#### Doubts

None.

#### What changed

C makes a persuasive case for fixing selection. The remaining disagreement is timing. The workaround is discoverable,
the output remains available, and Q5 introduces no new selection problem. I would keep the existing priority.

Option: A Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

Scrolling a disconnected terminal, Linux wheel distances and smooth-scroll accumulation, tab-switch focus reports and
hover clearing, text-size redraws on disconnected terminals, buttonless pointer motion over terminals, keycap emojis
after the mark cap, styled blank tabs, deleting past line ends, wrapped Hebrew/Arabic row order, and closed
right-to-left chat row cuts all work as expected now. Beyond cancelling chat file checks on tab switch (Q4) and fixing
mixed Hebrew/Arabic sentences in chat view (Q5), nothing else from this plan calls for urgent action.

#### Decision

Nothing else needs to happen after `terminal-scrolls-and-draws` beyond Q4 and Q5.

#### Why

The nine landed commits are clean and well-tested, and the hosted Mac run at landing already compiled and passed the
macOS wrapped-RTL test (`on_macos_core_text_keeps_a_sentence_flowing_and_its_host_parts_isolated`). Per Principle 15, we
should not schedule a manual Mac look-over for the closed-row binary search, whose width measurement is
engine-independent. The remaining user-facing follow-ups—selecting text on a disconnected mouse-reporting terminal
(`wheel-dead-on-disconnected-terminal.md`), scrolling/clicking during dictation upload
(`pointer-motion-counts-as-typing.md`), and misplaced style runs in unbroken RTL text
(`right-to-left-style-runs-misplaced.md`)—are already recorded in the review queue for normal triage, and none is an
urgent regression from this plan. Leaving the docs page without every mouse-input exception for dictation Enter follows
Principle 17.

#### What the user would still run into

- Dragging to select on a disconnected terminal whose program used mouse reporting still needs Option/Shift-drag, and
  the drag notice first suggests the program's copy command (already queued; avoidable, small since the workaround is
  right in the notice).
- Scrolling or clicking a mouse-reporting terminal during dictation upload still withholds automatic Enter (already
  queued; small since the text is pasted and one Enter sends it).
- Colors/underlines in unbroken styled RTL runs can misalign (already queued; avoidable, small).
- On Linux, high-resolution wheels over mouse-reporting programs can send up to three steps per notch where an ordinary
  wheel sends one (small, Linux unreleased), and a closed Arabic row may occasionally cut one joining letter early
  (small).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

When a terminal loses its connection while its program was using the mouse, I can now scroll back to read an error, but
plain dragging highlights nothing until the notice reminds me at the end to hold Option or Shift, which works. Scrolling
while a dictated message uploads still leaves the prompt waiting for me to press Enter. Neither loses work. Meanwhile,
once Hebrew or Arabic chat replies flow right-to-left (Q5), links and inline code must keep their colors and underlines
so I can see what is clickable.

#### Decision

Nothing else needs a separate follow-up beyond Q4 and Q5, provided Q5's follow-up also fixes misplaced colors and
underlines in right-to-left text. Leave disconnected-terminal drag selection and explaining withheld dictation
submission in ordinary triage.

#### Why

All three members now agree that `right-to-left-style-runs-misplaced` must be folded into Q5, because `paint_line`'s
forward-only style scan (`vendor/gpui/src/text_system/line.rs`) would otherwise break link underlines and inline-code
highlights on Latin file paths inside Hebrew/Arabic replies once Q5 switches them to right-to-left.

With that folded into Q5, disconnected-terminal drag selection (`wheel-dead-on-disconnected-terminal.md`) does not need
to jump ordinary triage on its own. It is already queued with its fix described, was not regressed by
`terminal-scrolls-and-draws`, loses no data, has a working workaround shown in the notice (Option/Shift-drag), and needs
careful handling of buttons held across disconnect and reconnect. Likewise, withholding Enter after clicks or scrolling
during dictation upload is the safer default when Farhelm cannot know what the program did with them, and explaining
withheld sends belongs in the existing queued finding (`withheld-dictation-send-unexplained.md`).

#### What the user would still run into

- Until triage, selecting on a disconnected mouse-reporting terminal requires holding Option or Shift (avoidable by
  giving mouse ownership back on disconnect; small since the notice names the workaround and nothing is lost).
- Until triage, scrolling or clicking a mouse-reporting terminal during dictation upload leaves the prompt pasted but
  waiting for Enter without explaining why (small).
- On Linux, high-resolution wheels over mouse-reporting programs can send up to three steps per notch (small, Linux
  unreleased), and a closed Arabic row may occasionally cut one joining letter early (small).

#### Doubts

None.

#### What changed

Changed from Option B to Option A (with `right-to-left-style-runs-misplaced` folded into Q5). Once style-run painting is
part of Q5's scope, Members A and B convinced me that disconnected-terminal drag selection alone does not justify
bypassing ordinary triage: it is already queued, loses nothing, wasn't regressed here, and shows a working workaround on
screen.

Option: A Confidence: confident Limits: small
