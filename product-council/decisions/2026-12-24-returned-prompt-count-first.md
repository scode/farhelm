# What is left to do after reordering returned-prompt counts?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of returned-prompt-count-first
- Commit: 90e39036849b454319f1f45a09af1f333d07e955
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Notes above the Antigravity (Farhelm) prompt editor now show how many other prompts came back before quoting the first,
stop mentioning Up or re-attaching files when the agent has ended, and count how many prompts were lost when the agent
ends. Three questions came out of reviewing what landed:

1. **Cut-off file re-attach reminder on narrow panes.** Putting the count first pushes the reminder to re-attach files
   past the two-line limit on narrow panes (roughly under 500 px), a regression that can let someone recall and resend a
   prompt without its screenshots or files. Leave it as-is, give the file reminder its own row, or shorten/reorder the
   sentence?
2. **Three pre-existing note-lifetime quirks.** While a question form hides the editor, a returned-prompt note still
   says "Up recalls them"; after a Restart, "The agent cannot take prompts, so this one and N more were lost" stays up
   in the present tense until you send another prompt; and retracting a queued prompt after Restart overwrites that
   lost-prompts note and its count. Leave all three, plan a follow-up for some or all, or fix now?
3. **Anything else in the report.** Does anything else in this plan's report or landing notes need action?

## As the user

1. With Farhelm in half my screen beside my editor, several prompts—including one with a screenshot—come back after a
   restart. The two-line warning cuts off before mentioning my missing file, so I press Up and send the text alone,
   wasting a turn.
2. After I click Restart on a broken agent and the editor comes back ready, a yellow warning still says "The agent
   cannot take prompts", making me wonder whether Restart worked. Likewise, while a question form replaces the editor,
   the note still tells me Up recalls prompts even though Up moves through form options instead.
3. Beyond the cut-off file reminder and those two stale hints, the notes give me the count I needed, while keeping lost
   prompt text on the host is already queued separately.

## Decision

1. **Cut-off file re-attach reminder (confident): plan a follow-up to give the missing-file reminder its own dedicated
   row above the editor** whenever returned prompts lost attachments, removing the file hint from the two-line main
   note. Shortening or reordering the sentence was turned down because the longest Restart note already fills two lines
   at 320 px right after the prompt count before any hint begins. The extra row temporarily takes one line of transcript
   space only while files need re-attaching (avoidable only by risking truncation again, small), and on very narrow
   panes the quote and Up hint can still clip (small), while matching files to individual prompts stays for broader
   prompt-recovery work (small).
2. **Pre-existing note-lifetime quirks (confident): plan a small follow-up for the first two quirks and leave the third
   alone** (combining cleanly with Q1's warning layout work). Hide the "Up recalls" hint while an open question form
   replaces the editor, and phrase the failed/lost-session note in the past tense ("The agent couldn't take prompts…")
   while keeping it visible until the next send. Keeping two concurrent note rows for the third quirk was turned down
   because it requires another viewer or agent to queue a prompt right after Restart and retracting it while typing
   before sending anything yourself (avoidable, small and rare).
3. **Anything else (tentative — recommend doing nothing else):** two members conclude nothing else needs action beyond
   Q1 and Q2, noting that recovering lost prompt text is already planned separately, a rare wording mismatch when the
   connection drops during a prompt take-back on an ended session is already tracked separately, and collapsing the
   count of additional prompts to "came back" without calling out "unconfirmed" when prompts return for different
   reasons only risks a duplicate send if reconnecting also failed to find a delivered prompt in the conversation
   history. The third member (`unsure`) recommends a planned follow-up to preserve a compact group warning ("Some may
   already have reached the agent") whenever any returned prompt might have arrived before a disconnect. Omitting that
   uncertainty warning when prompts return for mixed reasons is avoidable (small given how rarely the conditions align).

## Why

- On Q1, `direct_agent/view.rs` already gives attachment refusals their own row in `prompt_warnings`, and the plan's
  real-font layout test proved that 61-character Restart leads already saturate two lines at 320 px—so moving
  `"without their N files"` after the count still clips on narrow panes.
- On Q2, using past tense (`"couldn't take prompts"`) is truthful both before and after Restart without adding dismiss
  state, and checking `dock_open()` in `prompt_warnings` reuses the same draw-time editor-visibility rule already used
  for closed sessions.
- On Q3, `settle_cut_off` in `view.rs` matches in-flight prompts by unique ID against the reconnect snapshot's
  transcript and queue, so a prompt that actually ran is only returned if the snapshot also dropped earlier rows or
  another viewer cleared the conversation; meanwhile, adding more text to the prefix competes with the two-line limit.

## Where the members differed

- **Q4 (file reminder):** Member A initially favored shortening the sentence (`unsure`); in round 2 A joined B and C on
  giving the missing-file reminder its own conditional row once the 320 px layout measurement showed rewording still
  clips.
- **Q5 (three quirks):** In round 1, A wanted only quirk 2, C wanted quirks 1 and 2, and B wanted all three (and marked
  `Limits: avoidable` for the separately tracked lost prompt text). In round 2, all three converged confidently on
  fixing quirks 1 and 2 and leaving quirk 3 alone (`Limits: small`).
- **Q6 (anything else):** Members A and C held Option A throughout; Member B initially wanted an immediate PR for
  individual uncertain prompts, then softened to Option B (`unsure`) for a compact planned group warning.

## Members' answers

### Q4: A, first answer

#### As the user

I have Farhelm in half the screen. I sent a few prompts, one with a screenshot, and the agent restarted. A yellow note
says that several prompts came back, but it's cut off before it mentions files. I press Up, see my text and send it. The
agent answers that it sees no screenshot. That costs me a turn and some irritation, but the prompt text isn't lost.

#### Decision

Say that the files are missing right after the count, before the hint about Up. For example: "Rejected by the host, and
2 other prompts came back without their 3 files (Up recalls them)". Don't add a row.

#### Why

The missing files matter more than the hint about Up, so they should come first. The app already says "without their 3
files" in similar notes, and it's shorter than "press Up to recall, then re-attach 3 files". This only changes the order
and wording of one sentence.

The case is rare and the harm small, so I wouldn't spend a permanent row or new layout rules on it. But this change made
it worse, and rewording is about as cheap as a fix gets.

#### What the user would still run into

In the very narrowest pane, or with the largest text, the reminder could still be cut off in the longest notes unless
their opening words are shortened too. A row of its own would remove that. A typical user wouldn't run into it, because
it takes a tiny pane, several returned prompts and files all at once.

I'd also still have to attach the files again, because Up brings back only text. Nothing fundamental requires that.
Removing it means keeping attachments in the prompt history, which is a larger change. The missing file chips above the
editor are a visible sign.

#### Doubts

I estimated the fit from text lengths and didn't measure it. Leaving it alone is defensible, given how rare it is and
the maintainer's view on extreme window sizes.

Option: C Confidence: unsure Limits: small

### Q4: A, final answer

#### As the user

Farhelm fills half my screen. Several prompts come back after a restart, one of them with a screenshot. The note is cut
off before it mentions files, so I press Up, send the text, and the agent says it sees no screenshot. I want to know
about the files before I send, however wide my window is.

#### Decision

Whenever returned prompts have lost their files and I can attach files again, a separate line above the editor says how
many need re-attaching. It's never cut off. The main note no longer mentions files, so more of the quoted prompt fits.

#### Why

The files are something I have to act on, so the reminder shouldn't compete with a quote for two lines. The extra line
appears only when files were lost, so it costs nothing the rest of the time.

Farhelm already gives refused attachments a line of their own, so this follows a familiar pattern. The plan has to make
sure that the editor and a permission request's buttons still fit in a short window, since the space set aside for
warnings there is limited.

#### What the user would still run into

- In a very narrow pane, the quote and the hint about Up can still be cut off. The count and the file reminder remain
  visible, and Up shows the text.
- The line gives a total, not which prompt had which file, and I still have to attach the files myself. Nothing
  fundamental requires that. Removing it means that recalled prompts keep their attachments, which is a larger change
  that belongs with the planned work on keeping prompts.

These limits need several returned prompts, or files among them, so most people will rarely meet them.

#### Doubts

None.

#### What changed

I moved from C to B. The layout test shows that the longest note already fills both lines at 320 pixels just after the
count. My rewording would only have made the cut happen at a narrower width, and I had admitted that it could still
fail. B removes the problem for one line in a rare situation.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I have Farhelm beside my editor. The connection drops while I'm sending several prompts, including one with a
screenshot. When I return, Farhelm tells me several prompts came back. I recall the one asking the agent to investigate
the screenshot and send it again. Only when the agent asks for the screenshot do I realize it was missing.

I'd want to know that before I send.

#### Decision

Give the missing-file reminder its own row whenever returned prompts need files attached again. Preserve the prompt
count and make the reminder available to screen readers too.

#### Why

The number of returned prompts and the missing files tell me two different things I need to act on. Neither should
compete with the quote for space.

The exact width where the regression starts is an estimate. The existing layout checks do establish that at the
supported minimum width even the words immediately following the prompt count can disappear. Shortening the sentence
risks repeating this problem when another important qualification needs adding.

One extra row, only during recovery involving files, is a modest cost. Check that the editor and permission controls
remain reachable in short windows.

#### What the user would still run into

The transcript temporarily loses a line of space. Avoiding that would require fitting both warnings into the existing
space or shortening the preview.

A total file count still leaves me matching files to prompts myself. Removing that limitation requires remembering each
prompt's attachments and showing them when recalled. That's worth including in the broader prompt-recovery work,
especially for prompts consisting entirely of files.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I have Farhelm beside my editor. Several prompts come back after a restart, including one asking the agent to
investigate a screenshot. I press Up, recognize my text and send it. Only when the agent asks for the screenshot do I
realize it was missing.

I'd want to see that warning before sending.

#### Decision

Give the missing-file reminder its own row above the editor whenever returned prompts need files attached again. Keep
the prompt count before the quote.

#### Why

A's shorter wording would help some users. It cannot reliably solve the problem merely by moving the file count ahead of
Up. The report's measurements show that the longest Restart explanation already fills both lines at the minimum pane
width before either hint begins.

We could shorten every explanation until both counts fit. That would make the wording compete for space again whenever
another important qualification came along.

The separate row costs space only when files actually need reattaching. Farhelm already gives attachment refusals their
own row. Check the combined layout in short windows so the extra warning leaves the editor and permission controls
usable.

#### What the user would still run into

The transcript temporarily loses a line. Avoiding that would require shortening the remaining explanation or preview. At
the narrowest widths the quote and Up hint can still be clipped.

A total file count doesn't identify which files belonged to which prompt. Removing that limitation would require
retaining attachment information with individual history entries. That deserves consideration alongside prompt recovery.

#### Doubts

None.

#### What changed

I kept B. A's concern about spending space on an unusual combination is fair, but the row is temporary and conditional.
It solves the regression without requiring every future explanation to fit a precise character budget.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I run Farhelm in a half-screen window beside my editor. I send a couple of prompts with screenshots attached, and the
agent restarts or the connection drops before confirming them. Above the prompt box, Farhelm tells me my prompts came
back, but the two-line cutoff chops off the part saying I need to re-attach my files. I press Up, see my prompt text,
and hit Enter—sending it without the screenshots, wasting a turn and wondering why the agent doesn't see what I meant.

#### Decision

Plan a follow-up to put the file re-attach reminder on its own separate row above the editor whenever returned prompts
lost attachments, so it is never cut off at any pane width.

#### Why

Silently dropping attachments because the warning was truncated breaks principles 4 and 5, and this is a regression on
completely ordinary widths: with Farhelm's sidebar open, a ~500 px main pane is a standard half-screen laptop window. In
`direct_agent/view.rs`, the note uses 13 px monospace and `before_quote` reaches 116–118 characters on Restart and
disconnect notes with files, clipping right around ~500 px. Option C cannot actually solve narrow panes: the plan's
real-font test already proved `"The agent restarted before confirming this prompt, and 2 more…"` fills two lines at 320
px before any recall or file hint starts. Giving the re-attach reminder its own unclamped row (matching
`attachment_refusal` in `prompt_warnings`) costs zero vertical space when no files were attached, guarantees visibility
at every width and text size, and shortens the main note so more of the recall hint and quote fit too.

#### What the user would still run into

- When returned prompts had files, the warning temporarily takes one extra row above the editor until the next prompt is
  sent (avoidable only by risking truncation again; small).
- On very narrow panes (roughly 320–400 px), the quoted prompt—and on the longest Restart note, the "Up recalls them"
  hint—can still clip past two lines (avoidable by clamping only the quote on its own line, at the cost of always using
  two lines on wide panes; small since the count, file reminder, and screen-reader text all stay intact).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I keep Farhelm in a half-screen window beside my editor. Several prompts I sent—one with a screenshot—come back after a
restart or dropped connection. Above the prompt box, the two-line warning tells me how many prompts came back, then cuts
off before saying my files were dropped. I press Up, see my text, and hit Enter without realizing the screenshot is
gone, wasting a turn.

#### Decision

Plan a follow-up to show the missing-file reminder on its own dedicated row above the editor whenever returned prompts
lost attachments, so it is never cut off at any width.

#### Why

Truncating the attachment warning around ~500 px (a normal half-screen pane beside Farhelm's sidebar) is a regression
that causes users to resend prompts missing their files (principles 4, 5). Putting the reminder on its own unclamped row
in `prompt_warnings`—matching how attachment refusals already get their own row—costs zero vertical space for text-only
prompts, guarantees visibility at every width and text size, and shortens the main note row by ~28 characters so more of
the recall hint and quote fit too.

Option C cannot reliably fit even at moderate narrow widths. The plan's real-font test measured that
`"The agent restarted before confirming this prompt, and 2 more…"` (~61 characters) already fills two lines at 320 px
before any recall or file hint starts. Moving `"without their 3 files"` right after the count still reaches ~91–93
characters on Restart and disconnect notes—clipping below ~400–450 px in 13 px monospace and always failing at 320 px.

#### What the user would still run into

- When returned prompts had files, the warning temporarily takes one extra row above the editor until the next prompt is
  sent (avoidable only by risking truncation again; small).
- On very narrow panes (~320–400 px), the quoted prompt and (on the longest Restart note) `"Up recalls them"` can still
  clip past two lines (avoidable by clamping only the quote on its own line, which would force two lines on wide panes
  too; small).
- A combined file count still does not say which returned prompt each file belonged to (avoidable by storing per-prompt
  attachments in history, which belongs to broader prompt-recovery work; small).

#### Doubts

None.

#### What changed

Held B and added Member B's point about matching files to individual prompts under limits. Member A's Option C ("without
their N files" right after the count) is the cleanest zero-row attempt, but real-font measurements show the Restart and
disconnect leads plus count already fill or nearly fill two lines in narrow panes, so rewording still truncates the file
reminder rather than solving it.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

The second one I'd notice. The agent breaks, I press Restart, and it comes back ready. But a yellow note still says "The
agent cannot take prompts". I'd wonder whether the restart had worked.

The first is minor. The note says Up recalls my prompts, but a form is open and Up moves through its options. I answer
or minimize the form, and Up works.

For the third I can't come up with a realistic situation.

#### Decision

Fix only the second, by putting the note in the past tense: "The agent couldn't take prompts, so this one and 2 more
were lost". The note should stay until the next prompt is sent. Leave the other two alone.

#### Why

The note is worth keeping after a Restart, because it's the only record of what was lost. What's wrong is that it
describes the present. A change of tense makes it true before and after the Restart, for one lost prompt or several. The
note for an agent that ended already reads this way.

This can go along with the planned work to keep lost prompts on the host, which has to rewrite these notes anyway. It
doesn't need a plan of its own.

The third is even rarer than it sounds. Sending a prompt from this window already clears the note, so the prompt I take
back would have to come from somewhere else, such as another window.

#### What the user would still run into

The Up hint is briefly wrong while a form is open. In the third case the count of lost prompts disappears. Neither is
fundamental. Removing them would take extra rules for when notes change or combine. A typical user wouldn't be bothered:
the first corrects itself, and the third needs several unlikely things at once. The text of those prompts was already
gone, and the planned host work is what saves it.

#### Doubts

If the host work comes soon, the wording may be replaced before anyone sees it.

Option: B Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I restart a broken agent and it comes back ready, but a yellow note still says "The agent cannot take prompts". I'd
wonder whether the restart had worked. Another time a note says Up recalls my prompts, but a question form is open and
Up moves through its options. That's a smaller annoyance, but the note is still telling me something untrue.

I can't picture myself hitting the third one.

#### Decision

Plan one small follow-up for the first two, together with the file reminder from Q4:

- While a question form has taken the editor's place, the note doesn't offer Up. The offer returns with the editor.
- The note about lost prompts speaks in the past tense, such as "The agent couldn't take prompts, so this one and 2 more
  were lost". It stays until the next prompt is sent.

Leave the third alone.

#### Why

Both fixes make a sentence true, and both are cheap. The notes already drop the Up hint when the agent has ended and
there's no editor, so a form in the editor's place is the same rule applied once more. The file reminder should stay
visible while a form is open, because it will matter as soon as the editor is back.

The third needs a prompt queued from somewhere else after a Restart, which I then take back while typing and before
sending anything myself. Handling it means showing two kinds of note at once, which isn't worth it.

#### What the user would still run into

In that third case, the count of lost prompts disappears. A second note would remove this limit, but a typical user
won't get there. With an empty editor and a permission request waiting, Up can also move between the answers while a
note offers recall. That ends once the request is answered.

The text of lost prompts is still gone. That isn't a result of this decision: it's older, and the maintainer's list
already has the work that fixes it.

#### Doubts

If the work on keeping lost prompts comes first, it should absorb the change of tense.

#### What changed

I now include the first quirk. B and C are right that an instruction should be true when it's shown, and extending the
existing rule is simple. B's case for the third didn't persuade me, because B also calls it narrower than the brief
suggests. I keep `small`, because the lost text is a separate problem with its own entry.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

A note says Up recalls my prompts, but pressing Up moves between answers to the agent's question. Later, after
restarting the agent, I see both a ready editor and a warning that the agent cannot take prompts. I can't tell whether
restarting worked.

If I take back another prompt, I'd also expect to retain the information about what I lost earlier.

#### Decision

Plan a follow-up covering all three. Show recall instructions when the editor can use them, describe a previous run's
losses in the past tense, and keep lost and recoverable prompts separately accounted for when both exist.

#### Why

An instruction should describe what the key does now. Apply that rule wherever something else owns Up, including
permission choices and command menus. While a form is open, saying that prompts are in history is sufficient.

A historical warning such as “The previous run lost 3 prompts” can remain useful after Restart without contradicting the
current status.

The third case is narrower than the brief suggests. Restart empties the old queue, and sending another prompt normally
clears the warning. A new queued prompt can still come from another agent, and typing can begin while a retraction is
being confirmed. Keeping the two counts distinct also solves the reverse problem, where a loss warning replaces
information about earlier recoverable prompts.

#### What the user would still run into

The lost text itself remains unavailable under today's behavior. Fixing that requires the separately agreed work to
preserve prompts on the host across session switches and app closure. The wording follow-up should accompany that work
without creating a second temporary store in the open chat.

#### Doubts

None about the behavior. The count changes may be simpler to deliver alongside host-side recovery.

Option: B Confidence: confident Limits: avoidable

### Q5: B, final answer

#### As the user

I press Up because a note says it recalls my prompts. Instead, it moves through an open question's choices. Later, I
restart an agent that stopped accepting prompts. The editor comes back, but a warning still says the agent cannot take
prompts. I'd wonder whether restarting worked.

I don't expect to take back somebody else's queued prompt before sending anything myself after that restart.

#### Decision

Fix the first two quirks in a follow-up. Omit the recall hint while the question form occupies the editor, and describe
the failure in the past tense while keeping the lost-prompt warning until the next send. Leave the third quirk alone for
now.

#### Why

A temporarily incorrect keyboard instruction is still worth correcting when the form's visibility is already known. The
warning can continue to say that prompts are in history. Past tense works before and after Restart without introducing
another rule about when the warning disappears.

The third case requires a new queued prompt from elsewhere, since Restart empties the old queue and sending from this
view clears the warning. The user must then take that prompt back and begin typing before the retraction completes.
Maintaining two independent warnings for that sequence isn't worthwhile.

#### What the user would still run into

In that unusual sequence, the newer warning can replace the earlier loss count. Preserving both would require separate
notices or combined accounting.

Recovering the actual lost text remains important and belongs to the separate host-side recovery work.

#### Doubts

None.

#### What changed

I dropped the third fix and changed the limit to small. The others persuaded me that preserving the count in this
particular sequence adds little. I had also charged the independently tracked loss of prompt text against a decision
about warning lifetime.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

Two of these quirks can trip me up, and one won't. First, if an agent fails or loses its session while my prompts are on
their way, the natural fix is clicking Restart. Right after Restart succeeds and the prompt box comes back, seeing a
yellow warning still saying "The agent cannot take prompts, so this one and 2 more were lost" makes it look like Restart
failed—yet I still want the quote on screen until I send my next prompt so I can retype what was lost. Second, if a
returned-prompt note sits below an open agent question form claiming "Up recalls them", pressing Up moves the form's
options instead of recalling prompts. Third, retracting someone else's queued prompt right after a Restart before I've
sent anything myself isn't something I'll realistically hit.

#### Decision

Plan a small follow-up to fix the first two quirks and leave the third alone: hide the "Up recalls" hint while an open
question form replaces the editor, and switch the failed/lost-session note to past tense once a Restart makes the agent
able to take prompts again (while keeping the note visible until the next send).

#### Why

Quirk 2 displays an outright present-tense falsehood on the standard recovery path; switching
`Closed::Failed | Closed::Lost` wording to past tense when `!closed` (e.g., "The previous run couldn't take prompts…",
matching how "The agent ended…" stays truthful after Restart) fixes it without erasing the lost prompt's quote right
when the user wants to retype it. Quirk 1 is a small check in `prompt_warnings` reusing the same draw-time
editor-visibility logic that hides Up when closed. Quirk 3 is practically unreachable in single-user use: sending any
prompt from this view clears `self.unsent` via `HistoryExit::Sent`, so it requires a second viewer to queue a prompt on
the restarted run while this viewer hasn't sent anything, drafts text, and retracts that prompt (principle 8). Planning
a follow-up (B over C) fits because wording and `R-A70GF` change, and it pairs naturally with Q4 in `prompt_warnings`.

#### What the user would still run into

- If another viewer queues a prompt right after Restart and you retract it while typing before sending anything
  yourself, that note replaces the lost-prompts note (avoidable with a separate row; small and rare).
- The past-tense lost-prompt note still stays up until your next send (avoidable by clearing on Restart, which would
  erase the quote you're retyping, or adding a dismiss button; small).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

If an agent fails or loses its session while my prompts are on their way, I click Restart to fix it. Seeing a yellow
warning still saying "The agent cannot take prompts, so this one and 2 more were lost" right above my freshly working
prompt box makes it look like Restart failed—yet I still want the quote on screen until my next send so I can retype
what was lost. Similarly, if an agent question form opens in place of the prompt box while a returned-prompt note sits
below it claiming "Up recalls them", Up actually moves through form options instead. Retracting a queued prompt right
after Restart without having sent anything myself is too contrived to matter.

#### Decision

Plan a small follow-up for the first two quirks and leave the third alone: put the failed/lost-session lost-prompt note
in the past tense ("The agent couldn't take prompts…") while keeping it up until the next send, and omit the "Up
recalls" hint whenever an open question form replaces the editor.

#### Why

Changing `"cannot"` to `"couldn't"` (Member A's phrasing) is truthful both before and after Restart with zero extra
state, matching `"The agent ended…"`, and keeps the quote visible while the user retypes. Hiding `"Up recalls"` when
`dock_open()` replaces the editor is a tiny condition in `prompt_warnings` reusing the same draw-time check already used
when the session is closed; unlike permission bars or slash menus, the editor is literally off screen then.

Leaving Quirk 3 alone holds: sending any prompt from this view clears `self.unsent` via `HistoryExit::Sent`, so
triggering it requires another viewer or agent to queue a prompt on the restarted run while this viewer hasn't sent
anything, drafts text, and retracts that prompt (principle 8). Adding a second concurrent note slot for lost vs.
recoverable prompts would add state and clutter for a "lost prompts" distinction that the already-queued host-side
recovery work in `TODO.md` will eliminate anyway.

#### What the user would still run into

- If another viewer queues a prompt right after Restart and you retract it while typing before sending anything
  yourself, that note replaces the lost-prompts note (avoidable with a separate row; small and rare).
- The past-tense lost-prompt note stays up until your next send (avoidable by clearing on Restart, which erases the
  quote you're retyping, or adding a dismiss button; small).
- The lost prompt text itself stays unavailable until the separately agreed and queued host-side prompt-recovery work
  lands (not a limit of this wording/lifetime fix).

#### Doubts

None.

#### What changed

Kept B (`Limits: small`) and adopted Member A's simpler past-tense-always wording ("couldn't take prompts") for Quirk 2.
Member A's case for skipping Quirk 1 is reasonable, but since `prompt_warnings` already hides `Up` when no editor is
drawn and we are editing it for Quirk 2 (and Q4), keeping the hint accurate while a form replaces the editor is almost
free. Member B's case for Quirk 3 and `Limits: avoidable` didn't change my view: the multi-viewer race is rare, the
reverse case is already superseded by the separately queued host-side prompt-recovery `TODO.md` item, and that
already-decided host work shouldn't re-escalate this wording follow-up as `avoidable`.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

Several prompts come back, and the note now tells me how many. That's what I needed. If the agent dies with prompts
unsent, I learn how many were lost, but I still can't get their text back. That would really bother me.

#### Decision

Nothing new needs to happen. The serious remaining problem, getting lost prompts back after a Restart, is already on the
maintainer's list and should be done as planned.

#### Why

I checked the report's other points:

- **Lost prompt text:** `TODO.md` has an entry to keep these prompts on the host, so that Up brings them back even after
  switching sessions or closing the app. That matches what the maintainer asked for.
- **Wrong reason for a prompt I took back:** when the connection drops and the agent ends at the same time, the note can
  give the wrong reason. This is rare and already in the review queue.
- **Counted prompts no longer say "unconfirmed":** I might resend one that the agent already received. The note still
  gives the quoted prompt's own reason, and the conversation shows what arrived in most cases. Giving each prompt's
  reason would bring back the long notes this change removed.
- **The quote can be pushed out of view in a narrow pane:** the count matters more, and Up shows the text.

#### What the user would still run into

A prompt could be sent twice because the note didn't say it was unconfirmed. Farhelm sometimes can't know whether the
agent got a prompt, but it could say so. Doing that would take a longer note or a list of the returned prompts. It needs
a dropped connection and several prompts with different reasons, so a typical user wouldn't meet it.

Until the planned work is done, the text of lost prompts stays lost. That problem is older than this change and is
tracked separately.

#### Doubts

None, as long as the entry about lost prompts really gets done.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

The host rejects a prompt while I'm typing another. Then the connection drops with a second prompt on its way. The note
says that the first was rejected and one other prompt came back. If the agent did get the second one, I might send it
twice.

Normally I wouldn't be misled, because after reconnecting, a prompt that the agent received appears in the conversation
and isn't returned to me at all.

#### Decision

Keep the shorter wording, and do nothing else beyond Q4 and Q5. Lost prompt text and the wrong reason for a taken-back
prompt continue under their existing entries.

#### Why

B's concern is a fair one, since "may have run" is the one reason that changes what I should do. So I checked when it
can happen. After a reconnect, Farhelm looks for each uncertain prompt in the conversation and the queue, and returns
only those it can't find. A prompt that did arrive goes missing only if its row is gone, for example because the
conversation was trimmed, cleared, or restarted.

So a misleading note needs a mix of reasons, a dropped connection and a missing row, all together. If the quoted prompt
is itself the uncertain one, the note still says so.

The old wording wasn't a dependable warning either. It came after the quote, where a long prompt cut it off.

#### What the user would still run into

In that rare mix, I could send a prompt twice without being warned. Farhelm can't always know whether a prompt arrived,
but it could say that it doesn't know, so the missing warning isn't fundamental. Adding a few words such as "some may
have been sent" would remove it. A typical user wouldn't run into this, because it takes all of those conditions at
once.

#### Doubts

A repeated instruction can matter if it publishes or deletes something. Once Q4 frees space in the note, whoever plans
that work could add those few words if they fit. I wouldn't require it.

#### What changed

My answer is the same, but I now have a better reason for it. B's strongest point is the risk of repeating an action
with real effects. The check after reconnecting already prevents that in ordinary cases, so I don't think it calls for a
prompt fix.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I send two instructions. Farhelm says the host rejected the first and another prompt came back. I take that to mean I
should send both again. But the second asked the agent to publish something, and the connection dropped before Farhelm
learned whether it had already done so.

I'd want a warning before repeating that instruction, even if Farhelm can't tell me the outcome.

#### Decision

Fix the missing uncertainty warning promptly in a small follow-up PR. Whenever any returned prompt might already have
reached the agent, say so visibly before the quote and identify the affected prompt when I recall it. Never resend
automatically.

#### Why

The new wording deliberately drops information about why additional prompts came back. An existing test demonstrates the
exact combination of a confirmed rejection followed by an unconfirmed prompt. The same reassuring sentence now covers
that case and two confirmed rejections.

The plan acknowledges the risk of sending twice. This was a planner's tradeoff, and I would reverse it. Farhelm doesn't
need to enumerate every reason. It needs to preserve the distinction that changes whether retrying is safe. Carry that
distinction through mixed groups and subsequent returns, alongside the count and missing-file reminder.

The separate work on lost text and interrupted retractions should continue under their existing records.

#### What the user would still run into

Sometimes neither the remaining conversation nor the host's records establish whether an instruction reached the agent.
Farhelm cannot reconstruct that fact from a missing confirmation. The user may need to check what happened before
deciding whether to send it again.

#### Doubts

None about preserving the warning. Identifying individual uncertain prompts may take more work than restoring the group
warning and can follow it.

Option: B Confidence: confident Limits: necessary

### Q6: B, final answer

#### As the user

I send two instructions. Farhelm tells me the host rejected the first and another prompt came back. I take that to mean
I can send both again. But the second asked the agent to publish something, and the connection dropped before Farhelm
learned whether it had already done so.

I'd want to know that before repeating the instruction.

#### Decision

Plan a follow-up to preserve a visible warning whenever any returned prompt might already have reached the agent. A
short warning covering the group is sufficient initially. Leave recovery of lost text and interrupted retractions to
their existing work.

#### Why

The others correctly identify several conditions that must coincide before a duplicate action actually happens. That
lowers the urgency. The consequence still deserves attention when the remedy can be modest.

Farhelm already distinguishes a confirmed rejection from an interrupted delivery. Preserve whether the group contains
any uncertain deliveries as prompts are counted together. A sentence such as “3 prompts came back. Some may already have
reached the agent” conveys the important distinction without listing every reason. Put that information before the quote
and check its visibility alongside Q4's file reminder.

The existing test demonstrates that a rejected prompt and an unconfirmed one can share a note. It doesn't establish how
often the uncertain prompt actually ran.

#### What the user would still run into

A group warning leaves the user checking which prompt might have run. Identifying individual uncertain entries would
require carrying that information into prompt history. The mixed case is unusual, and a visible warning gives the user
reason to check before repeating anything.

Sometimes the available records genuinely cannot establish delivery.

#### Doubts

The frequency of consequential duplicate sends is unknown. Leaving this until the broader recovery work is defensible.

#### What changed

I kept B but withdrew the recommendation for an immediate PR and individual warnings. The strongest argument against my
original proposal was its cost relative to the narrow trigger. A compact group warning addresses the risk without an
exhaustive account of every prompt.

Option: B Confidence: unsure Limits: small

### Q6: C, first answer

#### As the user

With the count now before the quote, lost prompts counted when the agent ends, and dead Up/re-attach hints removed when
no editor is shown, the returned-prompt notes now tell me what happened clearly. Beyond keeping the file re-attach
reminder visible on narrow panes (Q4) and fixing the stale present-tense and question-form hints (Q5), nothing else from
this change needs attention.

#### Decision

Do nothing else for `returned-prompt-count-first` beyond Q4 and Q5.

#### Why

Every other gap mentioned in the report is either already tracked or an acceptable tradeoff:

- Recovering the full text of prompts lost when the agent ends already has its own `TODO.md` entry ("Keep prompts an
  Antigravity (Farhelm) agent never got, on the host") following the maintainer's earlier council decision.
- The edge case where a cut-off retraction on a closed session with a trimmed transcript gets the unconfirmed note
  instead of a dropped note is already tracked in
  `review_feedback_queue/trailing-closed-run-cutoff-retraction-maybe-sent.md`.
- Omitting per-prompt reasons when prompts come back for mixed reasons can theoretically hide that a later counted
  prompt was cut off and unconfirmed, but triggering that requires a rejection/retraction beside a draft followed by a
  disconnect before a second prompt settles, plus a snapshot missing a delivered prompt—too rare to bloat the two-line
  prefix (principle 8).
- The wording polish ("1 other prompt", "then re-attach") improved clarity cleanly.

#### What the user would still run into

- If prompts return for mixed reasons and a later one was cut off by a disconnect yet missing from a truncated reconnect
  snapshot, the count says "came back" rather than "unconfirmed", risking a duplicate resend (avoidable by listing
  reasons separately, which worsens truncation; small and rare).
- At the narrowest 320 px pane and maximum text size, the longest Restart note clips "more" to "mo…" right after the
  number (avoidable by shortening approved wording or allowing more lines; small at an extreme size).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

Returned-prompt notes now put the count before the quote, count lost prompts when the agent ends, and drop dead Up and
re-attach hints when no editor is shown. Beyond keeping the file reminder visible on narrow panes (Q4) and fixing the
stale present-tense and question-form hints (Q5), nothing else from this change needs immediate work.

#### Decision

Do nothing else for `returned-prompt-count-first` beyond Q4 and Q5.

#### Why

Member B raises a real concern—accidentally resending a side-effecting prompt—but checking `view.rs` shows why the risk
here is far narrower than it sounds. On reconnect, `settle_cut_off` settles every in-flight prompt by unique ID against
the snapshot's transcript and queue (`self.transcript.has_prompt(&id)`), so a prompt the agent actually received is
never returned unless the snapshot also dropped earlier rows or another viewer ran `/clear`. Even in the test Member B
cites (`tests.rs:2311–2325`), the second prompt genuinely never arrived. For a Restart, any normal cut-off prompt
already leads with `"The agent restarted before confirming this prompt"`; hiding it behind `"wasn't sent"` requires a
refused prompt waiting in the single-frame `self.restore` slot at the exact moment a Restart lands alongside a second
in-flight prompt. Furthermore, `more_unsent_text` and `others_unsent_text` already collapsed mixed reasons to
`"came back"` before this plan. Restoring per-prompt uncertainty tags in the prefix and history walk adds complexity and
worsens two-line truncation (the exact pressure in Q4) for a multi-condition edge case (principle 8). Lost prompt text
and the closed-run cut-off retraction remain tracked in `TODO.md` and `review_feedback_queue/`.

#### What the user would still run into

- If a refused or retracted prompt sits beside a draft, a second prompt is cut off by a disconnect, AND that second
  prompt actually reached the agent yet was omitted from a truncated reconnect snapshot (or hidden by another viewer's
  `/clear`), the note says only `"came back"` rather than `"unconfirmed"` (avoidable by tracking and surfacing
  per-prompt uncertainty in the note and history walk, at the cost of extra state and longer prefixes; small given how
  many unlikely conditions must align).
- At 320 px and maximum text size, the longest Restart note clips `"more"` to `"mo…"` after the number (avoidable; small
  at an extreme size).

#### Doubts

None.

#### What changed

Nothing changed my vote. Member B's strongest argument is that hiding `"unconfirmed"` risks resending a side-effecting
prompt; I held A because reconnect ID settlement already filters out delivered prompts except when a snapshot also omits
earlier rows (or `/clear` raced), Restart notes already warn `"before confirming"` outside a single-frame race,
mixed-reason notes already dropped `"unconfirmed"` before this plan, and adding per-prompt uncertainty to the prefix
worsens the narrow-pane crowding we just hit in Q4.

Option: A Confidence: confident Limits: small
