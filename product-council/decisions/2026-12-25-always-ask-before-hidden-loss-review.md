# Follow-ups after asking before hidden losses in session actions and shell tabs

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of always-ask-before-hidden-loss
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm now asks before a single press can end or erase work you are not looking at: replacing a session (or running
bulk Restart/Replace on marked sessions) when open shell tabs would close, pressing Cmd+W on a Mac right after a
session's last shell tab exits (which would otherwise delete the whole session when confirmations are skipped), deleting
a saved token in the credential editor, and pressing the close-tab shortcut within an instant of switching back to a
session before its shell tab has appeared on screen. Five follow-up questions came out of reviewing these changes:

1. **Promise that restarting resumes a Claude conversation:** In the bulk Restart/Replace confirmation dialog, each
   restarted session says "Restarting resumes the conversation". For a Claude session that has not yet finished a first
   reply and whose saved conversation file cannot be found, Restart actually starts a fresh conversation (and notifies
   you through the session bell naming the old conversation). A later change updated the separate approval card shown
   when an AI agent asks permission to restart a session, while this bulk dialog and other Restart explanations still
   promise resuming without qualification. Should Farhelm keep the bulk Restart/Replace wording plain, update just the
   bulk rows, or update all Restart explanations (single and bulk) so none unconditionally promises resuming when Claude
   can start fresh?
2. **Dangling colons and incomplete wording on bulk confirmation rows:** Rows in the bulk Restart/Replace dialog put the
   session title first and reuse phrasing meant to introduce a title, leaving a cut-off colon at the end (such as
   "Restarting resumes the conversation:"). Bulk Delete has the same bug (such as "Delete anyway:") and bulk Stop asks a
   redundant nested question ("Stop this session?"), and two single-session prompts that omit a trailing title—Restart
   in the top bar and Replace on the interrupted session card—also end in a dangling colon. Should Farhelm leave this to
   be handled alongside the existing bulk Delete report, fix bulk Restart/Replace, Delete, and Stop (plus those two
   single-session prompts) together now, or plan a separate follow-up to redesign how bulk dialogs build their row text?
3. **Terminal sessions that restart and fail again while a bulk dialog is open:** While a bulk Restart/Replace dialog is
   open, Farhelm drops any session that changed underneath you so you do not act on a stale state. For chat-view agents
   Farhelm tracks each specific failed run, while sessions running an agent in a terminal do not track individual failed
   runs in the session list. If a failed terminal agent session is restarted elsewhere and immediately fails again with
   the same error message before the session list updates once, the open dialog keeps listing it instead of dropping it.
   Should Farhelm leave terminal agent sessions without per-run tracking in the session list, or plan a follow-up to
   track their failed runs too?
4. **Selection marks on sessions skipped while waiting their turn in bulk Restart/Replace:** After you confirm a bulk
   Restart/Replace on several marked sessions, if one changes while waiting its turn behind earlier sessions, Farhelm
   skips it safely and shows a note on its row telling you to try again—but still clears its selection mark, so you have
   to find and mark it again by hand. Should Farhelm leave mark clearing as it is, fix bulk Restart/Replace now so those
   skipped sessions stay marked, or plan a follow-up across all bulk actions (Restart/Replace, Stop, and Delete)?
5. **Anything else needed now that these changes are in place:** Beyond those four questions (and two other issues
   already fixed in later changes—typing with a non-Latin input method such as Japanese or Chinese before Cmd+W, and the
   bulk dialog closing without explanation when the session list fails to load), does anything else in these changes or
   in the minor notes left from review need a fix or follow-up?

## As the user

1. After a reboot, I select ten sessions—several of them Claude sessions—and press Restart/Replace. One session has an
   open shell tab, so a confirmation dialog lists all ten. Beside my Claude sessions I expect a plain line saying that
   restarting resumes the conversation; if every Claude row warned that it might start a new conversation instead, I
   would worry about losing an afternoon's work even on sessions with dozens of completed replies. On the other hand, if
   I sent Claude a long first prompt and it stopped before replying, seeing an unqualified promise to resume and then
   getting an empty conversation would surprise me even though the bell names the old conversation.
2. I mark several sessions and press Delete, Stop, or Restart/Replace. Under each session title the warning cuts off
   with a trailing colon—"Delete anyway:" or "Restarting resumes the conversation:"—or asks "Stop this session?" under
   "Stop 3 sessions?". Right where I am slowing down to decide what work to destroy, it looks as if part of the warning
   failed to load, and "Delete anyway:" on an ended session does not even say what deletion will do.
3. I have a bulk Restart/Replace dialog open on several failed terminal agent sessions. While I read it, another window
   or agent restarts one of them and it crashes again in a split second with the exact same error message before my list
   refreshes once. When I confirm, Farhelm restarts or replaces that already-failed session as I asked. Nothing running
   is killed, and I would almost never hit this.
4. I mark fifteen ended sessions on one host and press Restart/Replace. While earlier sessions are starting, two others
   change before their turn comes. Farhelm skips them and shows "this session changed before its turn. Try again." on
   their rows—but clears their marks and closes the bulk action bar, making me hunt through a long list and re-mark them
   just to follow its own advice. If those same sessions had changed one second earlier while the confirmation dialog
   was open, they would have stayed marked.
5. I have Skip session confirmations turned on and two shell tabs open: a build is running in the first tab, and I
   finish a quick check in the second. I type `exit` in the second tab and immediately press Cmd+W (or the Linux
   close-tab shortcut) out of habit. The second tab is already gone from `exit`, the build's tab has taken its place,
   and my shortcut immediately kills my build without asking—even though Settings told me pressing Cmd+W right after a
   shell tab closes still asks.

## Decision

1. **Promise that restarting resumes a Claude conversation — tentative (recommendation):** Keep the bulk Restart/Replace
   wording plain ("Restarting resumes the conversation") without adding a fresh-start caveat to every Claude row, and
   leave the other Restart texts unchanged. The nicer alternative of warning only on Claude sessions that have not yet
   finished a reply was turned down because the app does not know from the session list whether a first reply finished,
   and hedging every Claude row would cause false alarm on ordinary restarts and distract from warnings about open shell
   tabs closing. The minority position (one council member) is to describe Restart as trying to resume the conversation
   across all Restart explanations and note Claude's possible fresh start once without repeating it on every row.
   - _Limits:_ A Claude session interrupted before finishing its first reply whose saved conversation file is missing
     starts a fresh conversation after the dialog promised to resume, with the session bell explaining what happened and
     naming the old conversation (avoidable by hedging every Claude Restart row or having the host report whether a
     first reply finished; small because it requires both an unfinished first reply and a missing file, deletes nothing,
     and the bell names the old conversation).
2. **Dangling colons and incomplete wording on bulk confirmation rows — confident:** Fix bulk Restart/Replace, Delete,
   and Stop together now in one wording cleanup so every bulk row is a complete sentence stating what happens to that
   session, with no dangling colons or nested questions, using one shared way of writing bulk consequence sentences so
   future bulk dialogs do not copy the bug again. Fix the two single-session prompts that omit a trailing title—Restart
   in the top bar and Replace on the interrupted session card—in the same pass. Waiting to handle this later or planning
   a separate redesign was turned down because users see this broken wording on every bulk confirmation and the fix is
   plain text cleanup.
   - _Limits:_ None.
3. **Terminal sessions that restart and fail again while a bulk dialog is open — confident:** Leave terminal agent
   sessions without per-run tracking in the session list for open bulk Restart/Replace dialogs. Sessions still drop out
   whenever they start running again, change state, or fail with a different error message. Adding per-run tracking for
   terminal agents across Farhelm was turned down because a failed terminal agent has already ended, so the unlikely
   pair of events only causes an extra retry of an ended session and does not justify the extra complexity.
   - _Limits:_ If a failed terminal agent session is restarted elsewhere and immediately fails again with identical
     error text between two session-list updates while a bulk Restart/Replace dialog sits open, confirming still
     restarts or replaces it instead of dropping it (avoidable by tracking each terminal run in the session list and
     checking it on the host; small because it needs two unlikely concurrent events with identical error text and only
     acts on an already-ended session).
4. **Selection marks on sessions skipped while waiting their turn in bulk Restart/Replace — confident:** Fix bulk
   Restart/Replace now in a small change so any session skipped because it changed while waiting its turn keeps its
   selection mark, matching how Farhelm already keeps marks on sessions that change while the confirmation dialog is
   open and on bulk Stop sessions skipped while waiting, while still preserving any selection changes made while the
   batch runs. A separate follow-up across all bulk actions was turned down because bulk Stop already keeps marks when
   it skips a waiting session and bulk Delete does not skip changed sessions before sending them to the host.
   - _Limits:_
     - If a skipped session changed because its agent started running again, keeping its mark hides the Restart/Replace
       action on the bulk bar until you unmark it (avoidable by adding a separate retry selection; small because the
       mark is visible and one click clears it).
     - Sessions whose request was sent to the host and failed, or that already had another action running, still clear
       their marks across bulk actions (avoidable; small because each row shows what happened, and changing failed-row
       mark clearing is already tracked as a separate question).
5. **Anything else needed now that these changes are in place — tentative (recommendation):** Plan a follow-up to ask
   before closing the newly shown shell tab when the previous shell tab disappeared on its own (for example, after
   typing `exit`) and the close shortcut is the very next input, on both Mac and Linux, while keeping consecutive tab
   closes fast when you closed the previous tab through Farhelm's own close shortcut or close button, and update
   Settings help to describe that distinction. Leave the outdated website guides to the next regular documentation
   update, and leave the other minor review notes alone (such as a session waiting its turn in a bulk Restart/Replace
   whose sandbox was suspended, which is already refused cleanly with a note on the row). Keeping all multi-tab closes
   unguarded was turned down because a shell exiting on its own does not show intent to close the next tab and can
   silently destroy a build or unsaved work in that neighboring shell. This is tentative because all three council
   members were unsure: extending Skip session confirmations' protection to a second shell tab changes an earlier choice
   to keep consecutive tab closes uninterrupted, and the maintainer may prefer keeping that exception strictly to
   session deletion.
   - _Limits:_
     - Typing `exit` in one shell tab and then deliberately pressing the close shortcut right away with no input in
       between to close the tab underneath will ask once (necessary, because Farhelm cannot tell a deliberate press from
       a reflex press).
     - After any other key or click intervenes, an accidental close shortcut still closes the newly shown shell tab
       immediately when confirmations are skipped (necessary, for the same reason).
     - Documentation pages—including the session list guide still saying bulk Restart/Replace skips sessions with open
       tabs—stay outdated until the next regular documentation update (avoidable by editing docs now; small because
       regular documentation updates cover recent changes and the app itself asks and explains).

## Why

1. Once Claude finishes even one turn, Restart resumes by conversation ID and never silently falls back to a fresh start
   (`R-KFY26`). Claude writes its conversation file when the first prompt is submitted, so a missing file almost always
   means nothing was said, though an interrupted first turn, a missed completion report, or a wrapper hiding files can
   trigger the fallback. The host decides only after stopping the agent, and although
   `AgentKind::restart_can_start_fresh` exists in `farhelm-proto`, session rows do not tell the app whether a first turn
   finished—so hedging in the UI would attach a fresh-start caveat to every Claude Restart row, nearly always falsely,
   diluting the real warnings about open tabs closing. Unlike the agent approval card (`ea4088587`), which authorizes
   running an exact host command and must show both resume and fallback commands, ordinary confirmation prose is clearer
   without hedging every narrow exception.
2. Users see dangling colons every time a bulk confirmation opens, and the bug already spread once when
   `restart::bulk_consequence` copied `bulk.rs`'s reuse of colon-ended single-session strings (`delete::consequence`,
   `replace::consequence`, `stop::consequence`). Replacing `:` with `.` is not enough—`"Delete anyway."` on an ended
   session and `"Stop this session?"` still fail to state the consequence—so giving bulk rows their own complete
   statements while keeping the underlying checks (running agents, open tabs, checkout deletion) shared fixes both the
   current text and future drift in one small change, closing
   `review_feedback_queue/bulk-delete-rows-end-mid-sentence.md` and resolving the dangling-colon part of
   `restart-question-omits-what-stays.md`. Existing tests pin the exact wording, so the diff touches test expectations,
   but no state or logic changes.
3. Chat-view agents need `failed_run` because a failed chat-view session can still have a live agent process running in
   the background, so acting on a newer failed run risks killing an agent the user was never asked about. For a terminal
   agent, an `Error` status means the launch failed and the agent has already ended. If an external restart stays
   running long enough to reach any list update, the open dialog drops the session; if it fails with a different error
   message, the dialog rewords itself and requires a fresh click; and the host still enforces its own checks on bulk
   Restart and Replace. Closing the remaining identical-text double race would require minting and carrying terminal run
   IDs across the supervisor, protocol, helm, queued request checks, and desktop app with compatibility for older
   supervisors—high cross-layer complexity for one extra retry of an already-ended session.
4. To the user, changing one second before Confirm (which keeps the mark) and changing while waiting behind an earlier
   session (which cleared it) are the same situation with the same `"Try again."` note. In
   `crates/gui/farhelm-gui/src/session_list/bulk.rs`, `Target::changed_since_press` runs only for `Guard::Start`, bulk
   Delete has no local changed-while-waiting skip, and bulk Stop's dispatch-time local skip (`exclude_stop`) already
   retains marks via `batch.targets.retain(...)`. Adding that same few-line retention to `changed_since_press` (plus
   aligning `R-Q4DVY`'s detail text with its summary "Skipped rows keep their marks") finishes the skipped-row rule now
   without reopening the maintainer's 2026-12-20 ruling on failed rows
   (`review_feedback_queue/failed-bulk-rows-lose-their-marks.md`).
5. The plan left multi-tab fallback unguarded so someone pressing Cmd+W repeatedly to close several tabs in a row would
   not be interrupted, assuming the risk was only closing the whole session. An adjacent shell tab can hold a running
   build, server, or unsaved editor work, and distinguishing a tab that vanished on its own (`follow_tabs` with no close
   request in flight from this window) from one closed via Farhelm's own shortcut or close button preserves fast
   consecutive closes while closing the `exit` + close-shortcut trap—and can be coordinated with
   `key-after-shell-exit-hits-next-terminal` for repeated Ctrl+D or Enter. Care is needed around tab-list vs. reply
   ordering when distinguishing self-exit from an in-flight local close, and the Mac `Cmd+W` fix (`#6255`) has still
   been verified only in unit tests simulating macOS on Linux rather than on a physical Mac. All other leftovers need no
   action: `website/src/data/docs-refresh.json` sits at `2026-12-23`, so the next normal docs refresh picks up all five
   commits (`5d193ff05`, `4270f75cf`, `e4537b847`, `d2cdfd613`, `d9b78800c`); waiting sessions in a suspended sandbox
   are refused cleanly with a row reason; `R-MSEN9`'s main rule already covers Settings Delete; and the two minor test
   leftovers have neighboring coverage.

## Where the members differed

- **Q1:** Held 2–1 across both rounds. In round 1, A and C confidently chose Option A (keep the wording plain), while B
  confidently chose Option C (update all Restart explanations to warn of Claude's possible fresh start). In round 2, B
  agreed with A and C that repeating a caveat on every Claude row distracts from tab warnings, and narrowed its proposal
  to short "tries to resume" wording plus a single mention of Claude's fallback, but held Option C confidently. A and C
  held Option A confidently. Best argument against the recommendation: "tries to resume" is nearly as short as "resumes"
  and avoids an unconditional promise when an interrupted first turn with a missing transcript can still start empty.
- **Q2:** In round 1, A and B confidently chose Option B (fix directly now, including the two titleless single-session
  prompts), while C confidently chose Option C (plan a follow-up for a shared bulk statement-formatting convention). In
  round 2, A and B agreed to include a shared bulk-row statement convention in the immediate cleanup, and C moved to
  Option B, making it unanimous and confident.
- **Q3:** In round 1, A and C confidently chose Option A (leave as is), while B chose Option B (`unsure`), arguing that
  acting on a newer run should not depend on how fast it failed while already doubting the cross-layer cost. In round 2,
  B moved to Option A confidently, agreeing that the different consequences of chat-view and terminal failures justify
  different safeguards.
- **Q4:** In round 1, A and B confidently chose Option C (plan a follow-up across Restart/Replace, Stop, and Delete)
  while C confidently chose Option B (fix Restart/Replace now) after checking `session_list/bulk.rs`. Once it was
  confirmed that bulk Stop's waiting skip already preserves marks and bulk Delete has no local changed-while-waiting
  skip, A and B both moved to Option B in round 2, making it unanimous and confident. (A also mentioned keeping marks on
  host-change skips in Restart/Replace while C noted those as a small remaining limit; all three converged on the
  immediate Option B fix for `changed_since_press`.)
- **Q5:** In round 1, A and C confidently chose Option A (nothing else needed beyond Q1–Q4, treating multi-tab close
  fallback as harmless and leaving guides to the normal docs refresh), while B chose Option B (`unsure`), raising the
  `exit` + close-shortcut hazard for a neighboring shell tab and also suggesting updating the guides. In round 2, A and
  C both moved to Option B (`unsure`) on guarding the self-exited shell-tab fallback, and B accepted leaving the guides
  to the normal docs refresh. All three ended on Option B (`unsure`), noting the best argument against changing it: the
  maintainer may prefer keeping Skip session confirmations' exception strictly to session deletion so closing shells
  stays uninterrupted.

## Members' answers

### Q1: A, first answer

#### As the user

After a reboot I mark ten sessions and press Restart/Replace. Because one replacement would close an open terminal tab,
a question lists all ten, and each Claude row says that restarting resumes its conversation. One of those Claude
sessions had only just been started, and I had never sent it anything. It comes back empty, which is how I left it. I
wouldn't notice.

I'd care if a real conversation came back empty. That needs a first turn that never finished and a saved file Farhelm
can't find. The bell would then name the old conversation.

#### Decision

Leave the promise as it is. "Restarting resumes the conversation" is a fair general description.

#### Why

Claude writes its file when the first prompt is submitted, so a missing file almost always means nothing was said. Once
Claude has finished a turn, Farhelm resumes by ID and never silently starts over.

The app can't tell from the session list which sessions would start fresh, because the host decides after stopping the
agent. Accurate wording would therefore put a caveat on every Claude row, nearly always for nothing. That would dilute
the lines that matter here, about which tabs close.

The approval card is different. It shows the exact commands you are allowing, so leaving one out was a real gap.

#### What the user would still run into

- A Claude session behind a wrapper that hides its files, interrupted during its first turn, can start empty after this
  promise. Nothing fundamental requires the wording. Removing the limit takes a caveat on every Claude row. A typical
  user won't meet it, and the bell explains it.

#### Doubts

The maintainer has usually chosen to correct every untrue message. This one is true in nearly every case.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

After a reboot I mark ten sessions and confirm Restart/Replace. Each Claude row says that restarting resumes its
conversation, and it does. One Claude session was opened but never used, and it comes back as empty as I left it.

If every Claude row warned that it may start a new conversation, I'd stop and wonder whether to risk an afternoon's
work. For any session where Claude has finished a turn, that worry would be false.

#### Decision

Leave the wording as it is, in the bulk question and in the other Restart texts.

#### Why

A caveat only helps if it tells me which session to worry about. This one can't, because the app doesn't know which
Claude sessions have a finished turn. The warning would sit on every Claude session, nearly always for nothing.

Restart falls back only when no turn has finished and the saved file is missing. The bell then names the old
conversation, and nothing is deleted. The approval card is different, because it lists the exact commands being allowed.

#### What the user would still run into

- An unfinished first conversation whose file is missing starts empty despite the promise. Nothing fundamental requires
  that wording. Removing the limit takes a caveat on every Claude row, or telling the app which sessions have a finished
  turn. A typical user won't meet it.

#### Doubts

The product rules do admit that a conversation with real content can be affected. The maintainer has also usually chosen
to correct untrue messages.

#### What changed

Nothing. B's example is the strongest case: a long first prompt, stopped before any reply. But Claude writes its file
when the first prompt is submitted, so that session normally resumes with the prompt intact. It goes wrong only if the
file is also missing or hidden. C's point that a caveat would cause false alarm strengthens my view.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I sent Claude a long first prompt, and the session stopped before I got a reply. I mark it alongside several other
sessions and read that restarting resumes the conversation. I take that to mean Claude will still have my instructions.

Getting an empty conversation instead would surprise me. The bell explains what happened, but I would have liked to know
before deciding whether to restart.

#### Decision

Make every Restart explanation accurate about Claude's possible fresh start, including the single-session controls,
recovery card and bulk question. Keep the notification naming the previous conversation.

#### Why

The distinction between Restart and Replace is precisely what I'm relying on when I choose between them.

Farhelm can have a conversation with real content and no recorded finished turn. An interrupted first turn is one
example. The final check for a saved conversation happens after the old agent stops, so the question can't reliably
predict the outcome.

Farhelm already knows which agents can start fresh. Use that knowledge consistently. The approval card already describes
the fallback in its details, although its summary still promises resumption.

A short explanation such as “Restart tries to resume this conversation. Claude may start a new one if no saved
conversation is found” would cover the uncertainty without adding another question.

#### What the user would still run into

Farhelm cannot promise to recover a conversation Claude never saved. It also cannot know in advance whether Claude will
save something just before stopping. Both limits are necessary.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

I sent Claude a long first prompt and the session stopped before it finished. When I restart several sessions together,
Farhelm tells me this one will resume its conversation. I'd rely on that when deciding whether to proceed.

If I had never sent Claude anything, getting an empty conversation wouldn't bother me at all.

#### Decision

Describe Restart as trying to resume the conversation wherever Farhelm explains it. Explain Claude's possible fresh
start once in a relevant question or its accompanying help, without repeating a warning on every row.

#### Why

“Restart tries to resume the conversation” is almost as short as the current wording and avoids promising an outcome
Farhelm cannot guarantee.

The exception includes conversations with real content. An interrupted first turn, a missed completion report or a
conversation captured by an older version can leave Farhelm without a recorded finished turn. A missing transcript can
then lead to a fresh start.

The supervisor makes the final decision after stopping the agent. The desktop app already knows which agent kinds can
start fresh, even though it cannot predict the outcome for each session.

#### What the user would still run into

Farhelm cannot recover a conversation Claude never saved or know beforehand whether Claude will save it just before
stopping. Both limits are necessary.

#### Doubts

None.

#### What changed

A and C convinced me that repeating a fresh-start warning on every Claude row would distract from the warnings about
closing tabs. Their argument doesn't justify an unconditional promise when a similarly short, accurate description is
available.

Option: C Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I select several sessions after a reboot—some Claude sessions that will restart, and another session with an open shell
tab that will be replaced—and open the confirmation dialog. Beside my Claude sessions I expect a plain description like
"Restarting resumes the conversation." If Farhelm warned me on every Claude session that Restart might start a fresh
conversation if nothing was saved, I would worry my afternoon's work might be wiped even when I have dozens of completed
turns. In the rare case where I opened a Claude session, never finished a first turn, and its file was missing, getting
a fresh start with a session bell explaining what happened and naming the old conversation is already clear.

#### Decision

Keep the bulk Restart/Replace wording plain as it is: describe Restart as resuming the conversation, without adding a
fresh-start caveat for Claude sessions.

#### Why

Once a Claude session has finished even one turn, Restart now resumes by conversation ID and never falls back to a fresh
start. The fallback only happens before any first turn completes when no saved file is found, and Farhelm already rings
the session bell with the old conversation ID so you can try reopening it.

Although `AgentKind::restart_can_start_fresh` already exists in `farhelm-proto`, the app does not know from a session
row whether a first turn has finished, so using it would hedge every Claude Restart row. The agent approval card
(`ea4088587`) is different: it authorizes executing an exact shell command on the host, so it must show both the resume
and fallback start commands. In ordinary UI prose, describing Restart plainly without every narrow exception keeps
normal restarts clear and avoids false alarm.

#### What the user would still run into

If a Claude session has no finished turn and its saved file is missing (for instance, moved or hidden behind a wrapper
before the first reply), the bulk dialog says it will resume, and Restart instead starts fresh and explains via the
bell. This is avoidable by hedging all Claude Restart rows via `restart_can_start_fresh`, but small: no finished turn
existed, nothing is deleted, and the bell names the old ID.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I select several sessions after a reboot—some Claude sessions that will restart, and another session with an open shell
tab that will be replaced—and open the confirmation dialog. Beside my Claude sessions I expect a plain description like
"Restarting resumes the conversation." If Farhelm warned me on every Claude session that Restart might start fresh if
nothing was saved, I would worry my afternoon's work might be wiped even after dozens of completed turns. In the narrow
case where I opened a Claude session, never finished a first turn, and its file was missing, getting a fresh start with
a session bell explaining what happened and naming the old conversation is already clear.

#### Decision

Keep the bulk Restart/Replace wording plain as it is: describe Restart as resuming the conversation, without adding a
fresh-start caveat for Claude sessions.

#### Why

Once Claude has finished even one turn, Restart resumes by conversation ID and never falls back to a fresh start
(R-KFY26). The fallback happens only before a first turn finishes when no saved file is found, and the bell already
names the dropped conversation ID so the user can try reopening it.

Because a session row does not tell the app whether a first turn has finished, using
`AgentKind::restart_can_start_fresh` would add a fresh-start caveat to every Claude Restart row. That adds anxiety to
normal restarts and dilutes the warnings that actually matter in the bulk dialog (which sessions are replaced and which
tabs close). Unlike the agent approval card—which authorizes executing an exact shell command—ordinary UI wording should
describe Restart plainly without every narrow exception.

#### What the user would still run into

If a Claude session stops before finishing its first turn and its saved file is missing, the bulk dialog says it will
resume, and Restart instead starts fresh and explains via the bell. This is avoidable by hedging every Claude Restart
row, but small: nothing is deleted, and the bell names the old ID.

#### Doubts

None.

#### What changed

Held Option A. Member B's interrupted-first-turn example is real, but hedging every Claude Restart everywhere would
attach a fresh-start warning to the 99% of Claude restarts that have finished turns and can never start fresh, making
normal confirmations noisier and more alarming.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I mark a few sessions and press Delete. Under each title I read "Delete anyway:" and then nothing. Did something fail to
load? Anyway despite what? Restart/Replace does the same with "Restarting resumes the conversation:". I'd see this every
time one of these questions opens. It wouldn't stop me, but it looks broken exactly where I'm deciding what to destroy.

#### Decision

Fix it now for bulk Restart/Replace, Delete and Stop together. Each row gets a complete sentence saying what happens to
that session. The same pass should cover the two single-session questions that also end in a colon with nothing after
it: Restart in the top bar, and Replace on the interrupted card.

#### Why

This appears in ordinary use, not in a rare case. For an ended session, "Delete anyway:" says nothing at all about the
consequence.

It is only wording, with no new states. The single-session texts were written to come before a title, while the bulk
rows put the title first. Bulk rows should get sentences of their own, and swapping the last colon for a period isn't
enough: "Delete anyway." and "Stop this session?" would still be poor rows. That is most of what C asks for, without a
separate plan.

Waiting for triage only delays an obvious repair. The queued finding `bulk-delete-rows-end-mid-sentence` should be
closed by this change. `restart-question-omits-what-stays` covers the two single-session questions and also asks for
more content, so it should be closed or narrowed.

#### What the user would still run into

None.

#### Doubts

Existing tests pin the present words, so the change touches more lines than its size suggests.

Option: B Confidence: confident Limits: none

### Q2: A, final answer

#### As the user

I mark a few sessions and press Delete. Under a title I read "Delete anyway:" and then nothing. It looks as if part of
the warning failed to load, just where I'm deciding what to destroy. I'd see this every time.

#### Decision

Fix it now for bulk Restart/Replace, Delete and Stop together, giving every row a complete sentence about what happens
to that session. Include the two single-session questions that end in a colon with nothing after it: Restart in the top
bar, and Replace on the interrupted card.

#### Why

This is in ordinary use, and it is only wording. For an ended session, "Delete anyway:" doesn't state the consequence at
all.

The cause is that rows which put the title first borrow text written to come before a title. The fix should therefore
give bulk rows their own statements, not just swap the punctuation. The decisions about what is running and which tabs
close stay shared.

#### What the user would still run into

None.

#### Doubts

Existing tests pin the present words, so the change touches more lines than its size suggests.

#### What changed

My choice is the same. C is right that the mistake was copied once and could be copied again. Bulk rows with their own
statements already prevent that, and it fits in the same small change. A separately planned follow-up would only delay a
repair that all three of us want.

Option: B Confidence: confident Limits: none

### Q2: B, first answer

#### As the user

I'm checking a list of sessions before deleting them. One says “Delete anyway:” and another says that deleting kills the
agent, followed by a colon and nothing else. I'd wonder whether the rest of the warning was missing.

I'd be particularly puzzled by “Delete anyway” on a session where I hadn't seen a warning in the first place.

#### Decision

Fix bulk Restart/Replace, Delete and Stop together in a small wording change. Give each row a complete statement of what
will happen, and correct the same unfinished sentences in individual questions that omit the session title.

#### Why

These questions are where I deliberately slow down to check what I'm about to lose. Their wording should make that easy.

The problem extends beyond punctuation. An ended session's Delete row should say that deletion removes the session. A
Stop row should say what remains to stop or close.

The bulk questions put titles first, while some individual questions put them last. The recovery card's Replace question
and individual Restart question omit the trailing title altogether, yet also end their explanations with a colon.

Keep the decisions about running agents, tabs and other consequences shared. Let each presentation supply the
appropriate sentence ending and wording. That is small enough to do alongside Q1 without a separate formatting project.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q2: B, final answer

#### As the user

I mark several sessions and press Delete. One row says “Delete anyway:” and nothing follows it. I'd wonder what warning
I had missed. The same unfinished wording on Restart/Replace makes me wonder whether part of the question failed to
load.

#### Decision

Fix bulk Restart/Replace, Delete and Stop together now. Give each row a complete statement of its consequences, and
correct the two individual questions that also leave a colon hanging.

#### Why

These are common questions about potentially destructive actions. An ended session's Delete row should explain that the
session will be removed. A Stop row should describe what will stop or close.

Use one convention for constructing complete statements in bulk rows. Keep the underlying decisions about running agents
and open tabs shared with individual questions. This avoids repeating the mistake the next time a bulk action is added.

The same change should address the unfinished sentences in the individual Restart question and the recovery card's
Replace question. Both omit the title their punctuation was intended to introduce.

The existing review findings can be closed or narrowed according to what this change resolves.

#### What the user would still run into

None.

#### Doubts

None.

#### What changed

C makes a good case for a shared formatting convention because this mistake has already spread between actions. I would
include that convention in the immediate wording cleanup. I see no additional design work that warrants postponing it
for a separate plan.

Option: B Confidence: confident Limits: none

### Q2: C, first answer

#### As the user

I mark a few sessions and press Delete, Stop, or Restart/Replace. In the confirmation dialog, each row shows the session
title first and then ends abruptly with a colon and nothing after it—such as "Restarting resumes the conversation:" or
"Delete anyway:"—or asks a redundant question like "Stop this session?" under "Stop 3 sessions?". In a dialog warning me
about losing work, text ending in a dangling colon looks truncated, as if part of the warning failed to appear, and
"Delete anyway:" on an ended session does not say what will happen.

#### Decision

Fix all bulk confirmation rows (Restart/Replace, Delete, and Stop) in a follow-up so every row is a complete, plain
sentence explaining what happens to that session, with no dangling colons or nested questions, using one shared
convention so future bulk dialogs do not repeat this mistake.

#### Why

This is visible every time a user confirms a bulk Delete, Stop, or Restart/Replace, and it already recurred once: bulk
Restart/Replace copied the dangling-colon bug directly from bulk Delete because `bulk.rs` reuses single-session
consequence strings (`delete::consequence`, `replace::consequence`, `stop::consequence`) that were written to introduce
a quoted title below them, and `restart::bulk_consequence` mimicked that colon. Setting one shared statement-formatting
convention for bulk rows fixes the pattern rather than patching individual strings and closes
`bulk-delete-rows-end-mid-sentence.md` cleanly.

While touching these consequence builders, the same follow-up can also drop the trailing colons on the two
single-session prompts that draw no title below their consequence (`replace::question` on `Surface::Card`, now shown
more often after PR 1, and `restart::question`). The inherent complexity is very low—pure UI text and formatting
structure with wording review.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q2: C, final answer

#### As the user

I mark a few sessions and press Delete, Stop, or Restart/Replace. In the confirmation dialog, each row shows the session
title first and then ends abruptly with a colon and nothing after it—such as "Restarting resumes the conversation:" or
"Delete anyway:"—or asks a redundant question like "Stop this session?" under "Stop 3 sessions?". In a dialog warning me
about losing work, text ending in a dangling colon looks cut off, and "Delete anyway:" on an ended session does not even
say what will happen.

#### Decision

Fix bulk Restart/Replace, Delete, and Stop together now in one wording cleanup so every bulk row is a complete sentence
stating what happens to that session, with no dangling colons or nested questions, and fix the same trailing colon on
single-session Restart and recovery-card Replace prompts that omit a title below.

#### Why

Users hit this every time a bulk confirmation opens, and the bug already recurred when bulk Restart/Replace copied bulk
Delete's reuse of colon-ended single-session strings. Giving bulk rows their own complete statements (with a wording
review and a test checking bulk consequences do not end in `:` or `?`) prevents future drift just as cleanly as a
separate planned follow-up, without delaying an obvious fix.

This closes `bulk-delete-rows-end-mid-sentence.md` and resolves the dangling-colon part of
`restart-question-omits-what-stays.md` (which can be closed or narrowed to its extra-content request). The change is
pure UI text and test updates, with low inherent complexity.

#### What the user would still run into

None.

#### Doubts

None.

#### What changed

Changed from Option C to Option B. Members A and B are right that giving bulk rows their own complete statements—and
fixing the two no-title single-session prompts at the same time—is small enough to do directly now without planning a
separate formatting project.

Option: B Confidence: confident Limits: none

### Q3: A, first answer

#### As the user

I can't come up with a realistic situation. I would have the question open while somebody, or another window, restarts
one of the listed sessions. Its agent would have to fail again before my list updates even once. I'd still see a failed
session, and I'd still want it restarted. I would notice nothing.

#### Decision

Leave it as it is.

#### Why

The question protects a running agent from being ended by an answer that was about an older one. Here the newer agent
has already ended too, so nothing running is lost, and the outcome is what I asked for.

If the agent is running again when the list updates, the session leaves the question. The host also checks each request
itself: a bulk Restart needs the session to have ended or lost its terminal. A bulk Replace is refused if the session
can now resume, or if its running program or open tabs changed.

Chat-view agents need the run identifier because their failure can leave the agent running. Carrying one for terminal
agents would add a field to every session row and new comparison rules, all for a case that needs two unlikely things
within a moment.

#### What the user would still run into

- A session that failed a second time stays listed as if nothing had happened. Nothing fundamental requires this, and
  removing it means sending a run identifier with every terminal session. A typical user would neither meet it nor be
  bothered.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I still can't describe a realistic situation. While I read the question, something else would have to restart one of the
listed sessions, and it would have to fail again before my list updates even once. I'd see a failed session and still
want it restarted.

#### Decision

Leave it as it is.

#### Why

The question must not end an agent I wasn't asked about. Here the newer agent has already ended, so the worst result is
one more retry of a session I asked to retry.

If the agent is running when the list updates, the session drops out. If it failed with a different message, the
question is reworded and needs a fresh answer. The host makes its own checks too: it refuses a bulk Restart unless the
session has ended or lost its terminal, and refuses a bulk Replace if the running program or open tabs changed.

Closing the rest means carrying a run identifier through every part of Farhelm and checking it at each step. That is a
lot of lasting complexity for two unlikely things at once.

#### What the user would still run into

- A session that failed a second time stays listed as if nothing had happened. Nothing fundamental requires it, and
  removing it takes the identifier described above. A typical user would neither meet it nor be bothered.

#### Doubts

None.

#### What changed

Nothing. B's best argument is that the outcome shouldn't depend on how quickly the newer run failed. That is fair as a
principle, but B also says that the usual consequence is one extra retry of an ended agent. That doesn't justify the
cost.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I'm bringing back several sessions after a failure. While I'm reviewing the question, another agent retries one of them
and it fails again immediately. I would probably never notice that happened.

If I did know about the retry, I'd want to inspect the new failure before starting it yet again. I'd expect Farhelm to
leave that session out, just as it would if the retry had stayed running long enough for me to see it.

#### Decision

Have bulk Restart/Replace recognize a newer terminal run even when it has already ended again. Skip that session with an
explanation, both while the question is open and while it waits its turn.

#### Why

Whether Farhelm acts on a newer run shouldn't depend on how quickly that run failed. The maintainer accepted following
newer failures for several other bulk questions, but expressly left Restart/Replace outside that exception.

The supervisor already distinguishes successive terminal launches. Carry that identity through the session list and
check it again when acting on a queued request. Checking only the displayed row would leave the same problem when the
list is delayed or filtered.

This requires work across several parts of Farhelm. The existing checks already prevent many harmful outcomes, including
restarting an ordinary live, idle agent. The remaining case requires another restart and a quick failure, so I would
schedule it behind more consequential consent problems.

#### What the user would still run into

A genuine second failure would require another deliberate attempt. That is necessary to let the user decide about the
new run.

#### Doubts

The benefit may be too small to justify extending the requests and their checks across the whole system. The immediate
consequence is usually an extra retry of an already ended agent.

Option: B Confidence: unsure Limits: necessary

### Q3: B, final answer

#### As the user

I'm reviewing several failed sessions to restart. While the question is open, another agent retries one of them and it
immediately fails again. I still see a failed session and would probably still want it restarted.

I'd want to inspect the newer failure if I knew about it, but I struggle to find an ordinary situation where the extra
attempt would materially hurt me.

#### Decision

Leave the handling of terminal sessions unchanged. Continue dropping sessions that visibly start running again or
otherwise cease to qualify.

#### Why

The important protection here is against ending a newer agent without permission. A failed chat-view agent can still be
running. A terminal agent whose launch failed has ended.

The supervisor also checks that a bulk Restart still qualifies and that a bulk Replace remains appropriate before
creating the replacement and deleting its source.

The remaining problem requires a concurrent restart and another failure before the desktop observes the intervening run.
The supervisor already distinguishes terminal launches, but exposing and enforcing that identity throughout the request
path adds complexity for little practical benefit in this case.

#### What the user would still run into

An immediately failed retry can remain in the question and receive another attempt. Carrying the launch identity through
the session list and requests would prevent that. It is unlikely to bother a typical user because the agent has already
ended again and the requested action still fits.

#### Doubts

None.

#### What changed

A and C persuaded me that I had given too much weight to consistency between terminal and chat-view failures. Their
different consequences justify different safeguards. The existing host checks make the remaining risk small enough to
accept.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I open a bulk Restart/Replace dialog that includes a failed terminal session. While I read the dialog, something else
restarts that same session and it crashes again in a split second, with the exact same error message, before my session
list even refreshes once. When I click Confirm, Farhelm restarts or replaces that failed session as I asked. I would
almost certainly never encounter this, and if I did, the session was already failed and ended—nothing running was killed
and no work from a split-second crash was lost.

#### Decision

Leave this as it is and do not add run identifiers to terminal session rows for open bulk Restart/Replace dialogs.

#### Why

For a chat-view agent, a failed session can still have a live agent process running in the background, so acting on a
newer failed run can kill an agent the user was never asked about; carrying `failed_run` there prevents real harm. For a
terminal agent, an `Error` status already means the launch failed and the agent has ended. If the external restart
succeeds or runs long enough to appear in any list update, the open dialog already drops the session; if it crashes with
a different error message, the dialog already rewords itself and requires a fresh click.

Only the double race—restarted elsewhere and crashed again with identical text coalesced between two list updates while
the dialog sits open—slips through, with negligible consequence. Closing it requires minting terminal run IDs in the
supervisor and extending the wire protocol, helm, and app with compatibility handling for older supervisors. That
cross-layer complexity is not worth paying for a tiny, doubly rare edge case.

#### What the user would still run into

If a failed terminal session is restarted elsewhere and immediately fails again with identical error text between two
session-list updates while a bulk Restart/Replace dialog is open, Confirm still restarts or replaces it. This is
avoidable by carrying a run ID on terminal rows across supervisor, protocol, helm, and app, but small: it needs two
unlikely concurrent events and acts only on an already-ended session.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I open a bulk Restart/Replace dialog that includes a failed terminal session. While I read the dialog, something else
restarts that session and it crashes again in a split second, with the exact same error message, before my session list
refreshes once. When I click Confirm, Farhelm restarts or replaces that failed session as I asked. I would almost
certainly never encounter this, and if I did, the session was already failed and ended—nothing running was killed and no
work from a split-second crash was lost.

#### Decision

Leave this as it is and do not add run identifiers to terminal session rows for open bulk Restart/Replace dialogs.

#### Why

Chat-view agents need `failed_run` because a failed session can still have a live agent process running in the
background. For a terminal agent, an `Error` status means the launch failed and the agent has already ended. If an
external restart stays running long enough to reach any list update, the open dialog drops the session; if it fails
again with a different error message, the dialog rewords itself and requires a fresh click.

Only a double race—restarted elsewhere and crashed again with identical text coalesced between two list updates while
the dialog sits open—slips through, with negligible consequence. Closing it requires minting terminal run IDs in the
supervisor and carrying them through the protocol, helm, queued request checks, and app with compatibility for older
supervisors. That cross-layer complexity is not justified for an extra retry of an already-ended session.

#### What the user would still run into

If a failed terminal session is restarted elsewhere and immediately crashes again with identical error text between two
list updates while a bulk Restart/Replace dialog is open, Confirm still acts on it. Avoidable by adding terminal run IDs
across supervisor, protocol, helm, and app, but small: it needs two unlikely concurrent events and acts only on an
already-ended session.

#### Doubts

None.

#### What changed

Held Option A. Member B's best argument is wanting to inspect a new failure, but a different failure message already
rewords the dialog and surfaces it; only an identical-text split-second crash slips through, and even Member B doubted
the cross-layer cost is worth that tiny benefit.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I restart fifteen sessions. One is skipped, and its row says "this session changed before its turn. Try again." But the
marks are gone, so the bar I'd try again with has disappeared. With one session I'd use its own menu and shrug. With
several, scattered over a long list, I'd have to hunt for them. I'd expect whatever wasn't done to stay marked.

#### Decision

A session that a bulk action skipped without sending anything keeps its mark, in Restart/Replace, Stop and Delete alike.
Handle this together with the queued finding about failed sessions losing their marks.

#### Why

The brief is wrong on two points.

- **Other bulk actions don't all clear the mark.** A queued Stop that is skipped because of its host already keeps it,
  and so does a session that drops out of the open question. The product rule says "Skipped rows keep their marks",
  following the maintainer's confirmation of 2026-12-20. Its detailed text then clears them for sessions already
  accepted into the batch.
- **It isn't untracked.** `failed-bulk-rows-lose-their-marks` covers the same code for Stop and Delete, but doesn't name
  this case.

So one rule should cover all three actions. Fixing only Restart/Replace would add another variation. The change is
small, since the Stop case already does it. It isn't urgent, because nothing is lost.

#### What the user would still run into

- Sessions whose request was sent and failed still lose their marks. Nothing fundamental requires it, but the maintainer
  confirmed it, and each row shows its failure. The queued finding asks whether to change that.
- A skipped session that is running again stays marked, which hides Restart/Replace until it is unmarked. This is small,
  because the mark is visible.

#### Doubts

The case is rare by itself. The queued finding about failures is what makes the work worthwhile.

Option: C Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I restart fifteen sessions on one host. Two are skipped, and their rows say to try again. But the marks are gone, so I
have to hunt for those two in a long list. If they had changed a second earlier, while the question was open, they would
still be marked.

#### Decision

In bulk Restart/Replace, a session that is skipped when its turn comes keeps its mark. That covers one that changed
while waiting, and one held back because a host is being added or changed. Do it now as a small change.

#### Why

"Try again" should leave me able to try again. Sessions that drop out of the open question already keep their marks, and
so does a queued Stop that is skipped when its turn comes. The product rule's summary says the same: "Skipped rows keep
their marks."

Restart/Replace is the exception, and the few lines that Stop uses would fix it. The detailed rule needs a matching
sentence.

#### What the user would still run into

- A skipped session that is running again stays marked and hides Restart/Replace until it is unmarked. This is avoidable
  but small, because the mark is visible and one click clears it.
- Sessions that were busy, or whose request failed, still lose their marks, in Stop and Delete too. Nothing fundamental
  requires it, but the maintainer confirmed it for failures on 2026-12-20. The queued finding
  `failed-bulk-rows-lose-their-marks` asks whether to change that. It is small, because each row says what happened.

#### Doubts

The case is rare by itself. The fix is worth making only because it is so small.

#### What changed

I moved from C to B. C (the member) and the chair are right that Stop and Delete have no skip for a session that changed
while waiting, and that Stop's own skip already keeps the mark. I had asked for one change across all three actions, but
only Restart/Replace needs it. It doesn't have to wait for the broader question about failures.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I mark a dozen sessions and ask Farhelm to bring them back. Two change before it gets to them. The rows say to try
again, but their marks have disappeared. Now I have to find those two among all the sessions that just started moving
around the list.

I'd expect the unfinished ones to be the ones still marked.

#### Decision

Keep sessions marked whenever a bulk action skips them because their state changed before Farhelm could act. Preserve
any newer selection choices I made while waiting.

#### Why

The user experience shouldn't depend on whether the change happened just before or just after I confirmed the question.

Farhelm already keeps marks when a session drops out of an open Restart/Replace question. Bulk Stop also keeps a mark
when a late check finds that the session no longer qualifies. The brief overstates the consistency of clearing marks.

The maintainer previously distinguished skipped sessions from admitted actions that failed. I'd keep that distinction. A
session withheld because the requested action no longer fits should count as skipped, even if it had already joined the
queue. Ordinary failed attempts can retain their existing behavior.

The batch already tracks which marks to clear and protects later selection changes. This looks like a small extension of
the existing rule.

#### What the user would still run into

If a skipped agent is running again, its mark can prevent Restart/Replace from being offered for the remaining marked
sessions. I may need to remove that mark. A separate retry selection could avoid this, but the situation requires both a
changed session and other pending retries, and the visible mark explains it.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I restart fifteen sessions. Two are skipped because they changed before their turn. Their rows tell me to try again, but
the marks disappear and I have to find them among the sessions I just restarted.

I'd expect those two to stay selected so I can review them and retry.

#### Decision

Keep the mark on a session skipped because it changed while waiting for bulk Restart/Replace. Respect any selection
changes I made while the batch was running.

#### Why

A session that changes just before confirmation already keeps its mark. A session that changes just afterwards deserves
the same treatment.

The existing bulk Stop handling provides the precedent. It keeps the mark when a late host check excludes a session.
Bulk Delete has no equivalent local check for a changed session while waiting.

This makes the correction small and consistent with the maintainer's distinction between skipped sessions and failed
attempts. Whether a request that was actually sent and failed should retain its mark is a separate question already
awaiting triage.

#### What the user would still run into

A skipped session that is running again can hide Restart/Replace until I unmark it. A separate retry selection could
avoid that inconvenience, but the existing visible marks make the remedy straightforward.

Requests that were sent and failed still clear their marks. Changing that would require revisiting the separate decision
about failures.

#### Doubts

None.

#### What changed

C and the chair established that Restart/Replace is the only action with this particular omission. My earlier
recommendation sought consistency across all three actions. Fixing Restart/Replace alone achieves it.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I mark several ended sessions on one host and press Restart/Replace. While the first session is restarting, another
marked session changes—say a terminal tab opens or its conversation finishes reporting—so Farhelm safely skips it when
its turn comes and puts a note on its row saying "Not started — this session changed before its turn. Try again." When
the batch finishes, Farhelm clears that session's mark anyway and closes the bulk bar. If several sessions were skipped
or scrolled out of view, I have to hunt for the notes and re-mark them by hand just to follow Farhelm's own advice to
try again.

#### Decision

Keep the selection mark on any session skipped because it changed while waiting its turn in a bulk Restart/Replace,
matching how Farhelm already keeps the mark when a session changes while the confirmation dialog is open.

#### Why

To the user, "changed one second before I clicked Confirm" (which already keeps the mark) and "changed one second after,
while waiting behind session 1" (which clears it) are the same situation with the same "Try again." message. Keeping the
mark lets the user see that something was skipped—even if scrolled off-screen—and retry in one click.

Checking `session_list/bulk.rs` shows Option C's premise is unnecessary: bulk Stop and bulk Delete do not have a local
changed-while-waiting skip (`Target::changed_since_press` only runs for `Guard::Start`), and bulk Stop's only
dispatch-time local skip (`exclude_stop`) already retains the mark via `batch.targets.retain(...)`. Adding that same
3-line retention to `changed_since_press` (plus a one-sentence update to `R-Q4DVY` and a test) is trivial and completes
the pattern.

#### What the user would still run into

- If a skipped session changed because its agent started running again, it stays marked and the bulk bar switches away
  from Restart/Replace until cleared—the same behavior already seen when a session starts running while the dialog is
  open (avoidable, small: one click on Clear or Escape, and it surfaces why it was skipped).
- Sessions that fail on the host or hit a mid-batch host change still clear their marks when the batch finishes
  (avoidable, small).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I mark several ended sessions on one host and press Restart/Replace. While the first session is restarting, another
marked session changes—say a terminal tab opens or its conversation finishes reporting—so Farhelm safely skips it when
its turn comes and puts a note on its row saying "Not started — this session changed before its turn. Try again." When
the batch finishes, Farhelm clears that session's mark anyway and closes the bulk bar. If several sessions were skipped
or scrolled out of view, I have to hunt for the notes and re-mark them by hand just to try again.

#### Decision

Fix this now for bulk Restart/Replace so any session skipped because it changed while waiting its turn keeps its
selection mark, matching how Farhelm already keeps the mark when a session changes while the confirmation dialog is
open.

#### Why

To the user, changing right before Confirm (which already keeps the mark) and changing while waiting behind session 1
(which clears it) are the same situation with the same "Try again." line. Keeping the mark surfaces skipped rows even
when scrolled off-screen and lets the user retry in one click.

As verified in `session_list/bulk.rs`, bulk Stop and bulk Delete have no local changed-while-waiting skip
(`Target::changed_since_press` is only for `Guard::Start`), and bulk Stop's dispatch-time local skip (`exclude_stop`)
already retains the mark via `batch.targets.retain(...)`. Adding that same 3-line retention to `changed_since_press`
(plus a one-line `R-Q4DVY` update and a test) completes the "skipped as changed" pattern immediately without blocking on
triage of `failed-bulk-rows-lose-their-marks.md`, which asks to revisit the maintainer's 2026-12-20 ruling on failed
(and busy) rows.

#### What the user would still run into

- If a skipped session changed because its agent started running again, it stays marked and hides Restart/Replace until
  cleared—the same behavior already seen when a session starts running while the dialog is open (avoidable, small: one
  click on Clear or Escape, and the mark explains why).
- Failed rows, busy rows, and mid-batch host-change skips still clear their marks until
  `failed-bulk-rows-lose-their-marks.md` is triaged (avoidable, small).

#### Doubts

None.

#### What changed

Held Option B. Members A and B favor C to align all three bulk actions and tie into
`failed-bulk-rows-lose-their-marks.md`, but because Stop's dispatch-time skip already retains marks and Delete has no
local changed-while-waiting skip, Option B does not create a special case—it finishes the changed-while-waiting pattern
now in 3 lines and leaves the broader failed-row ruling to its own triage.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I'm now asked before Replace closes my tabs, before Cmd+W takes a session just after a tab closed, and before a saved
token is erased. That is what I'd want.

If I read the documentation, it still says that Restart/Replace skips sessions with an open shell tab. In the app I get
a question that lists what will close, so the stale page can't cost me anything by itself.

#### Decision

Nothing else needs to happen beyond Q1–Q4.

#### Why

I went through the report's remaining leftovers:

- **Documentation:** the pages are out of date, but code changes may not edit them. The next docs refresh reads the
  history and the changelog, so it should pick this up.
- **A waiting session whose sandbox was suspended:** the request is refused and the row says why.
- **The help for Skip session confirmations:** it leaves out one harmless case, where another tab takes the closed one's
  place.
- **Two weak tests:** the behavior they name is also covered by neighboring tests. Whoever edits those files next can
  tighten them.

Two serious concerns nearby are already queued as highest priority: Restart/Replace replaces sessions without asking
when no tab is open, and pressing it again after a refused Restart can delete that session. They predate this plan, and
it deliberately decided only about open tabs. They need their own triage, not a second entry here.

#### What the user would still run into

- The documentation describes the old behavior until the next refresh. Nothing fundamental requires that, and removing
  it takes a docs session. Few users would be bothered, because the app asks and explains.

#### Doubts

Nobody has pressed Cmd+W on a real Mac for this change. Its tests imitate the Mac on Linux. I read the code and ran
nothing.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I have confirmations turned off. A build runs in one terminal tab. In the next one I type `exit` and press Cmd+W out of
habit. That tab is already gone and the build's tab has taken its place, so the build is killed without a question.
Settings told me that Cmd+W right after a terminal tab closes asks. I'd be angry, and I'd have reason to be.

#### Decision

When a terminal tab exits by itself and another one takes its place, the close shortcut asks before closing that one, if
nothing else was pressed in between. This applies on Mac and Linux. Closing several tabs in a row with the shortcut or
the close button stays as fast as today.

#### Why

This is the same habit and the same surprise that the plan set out to fix, with a build lost instead of a session. The
plan left it out because asking would annoy someone closing several tabs in a row. B's distinction removes that
objection: a shell that exited by itself is not a tab I just closed.

A queued finding, `key-after-shell-exit-hits-next-terminal`, describes the same cause for a repeated Ctrl+D or Enter.
The two should be planned together, so that one rule covers them. The sentence in Settings then becomes true for this
case.

The outdated documentation needs nothing special, because the next docs refresh covers it.

#### What the user would still run into

- Someone who types `exit` and really does want to close the next tab answers one extra question. This is necessary,
  because Farhelm can't know which was meant.
- After any other key or click, a mistaken press still closes the tab at once. This is necessary for the same reason.

#### Doubts

It needs confirmations off, two terminal tabs and work running in the second one. The current behavior was a deliberate
choice in the plan and has its own test. The maintainer may prefer that closing tabs is never interrupted. Nobody has
tried any of this on a real Mac.

#### What changed

I moved from A to B. I had called this case harmless, and C did too. That is wrong: closing the neighboring tab ends
whatever runs in it. I checked the code and the test, and both confirm that it closes without a question.

Option: B Confidence: unsure Limits: necessary

### Q5: B, first answer

#### As the user

I have a build running in one shell tab. In another, I type `exit` and immediately press Cmd+W out of habit. The first
tab has already taken its place. With confirmations skipped, my build is killed.

Settings told me Cmd+W right after a tab closes would ask. I'd be surprised even if I hadn't read that sentence.

I'd also be misled by the session list guide, which still says bulk Restart/Replace skips sessions with open tabs when
confirmations are on.

#### Decision

Protect the next close shortcut when a shell tab disappears on its own and another shell takes its place. Keep
deliberate consecutive tab closes fast, and update Settings and the affected guides to describe the actual behavior.

#### Why

The same reflex that can delete a session can destroy work in an adjacent shell. Showing that shell for a frame doesn't
give me time to recognize it.

This goes beyond the plan's explicit decision to leave consecutive tab closes alone. I would distinguish a shell exiting
on its own from my having just used Farhelm's close control. The latter is good evidence that I may be closing several
tabs deliberately. Apply the distinction to both platforms' close shortcuts.

The documentation discrepancies are still present. The credential confirmation and the handling of sessions hidden after
confirmation need no further behavior changes.

#### What the user would still run into

Someone intentionally closing another shell immediately after typing `exit` would get one extra question. Farhelm cannot
distinguish that intention from the accidental press.

#### Doubts

The maintainer may prefer consecutive closes to stay entirely uninterrupted. The plan explicitly chose that behavior,
although its reasoning considered the risk to the session and overlooked work in the neighboring shell.

Option: B Confidence: unsure Limits: necessary

### Q5: B, final answer

#### As the user

I have a build running in one shell tab. In another I type `exit` and immediately press Cmd+W out of habit. The build's
tab has already taken its place, and Farhelm kills the build.

I'd be particularly surprised because Settings says Cmd+W right after a terminal tab closes still asks.

#### Decision

Ask before closing the newly displayed shell tab when its predecessor disappeared on its own and the close shortcut is
my next input. Preserve rapid consecutive closes when I deliberately closed the previous tab through Farhelm, and
describe the distinction accurately in Settings.

#### Why

Closing another shell can terminate everything running inside it. A neighboring tab can contain an editor with unsaved
work, a long-running build or a server.

The plan deliberately preserved consecutive tab closes. That makes sense when I initiated the previous close using
Farhelm's controls. A shell exiting independently provides much weaker evidence that I intend to close the next one too.

The existing protection already tracks whether another input intervened. Extending it to this case requires
distinguishing deliberate closes from a disappearing shell. The same reasoning applies to Linux's close-tab shortcut.

#### What the user would still run into

An intentional close immediately after typing `exit` would require confirmation. Farhelm cannot reliably distinguish
that intention from a habitual press.

The guides remain outdated until the normal documentation refresh. A dedicated refresh could remove that temporary
inconvenience sooner.

#### Doubts

The extra question could annoy users who routinely close several shells by mixing `exit` and keyboard shortcuts.

#### What changed

I accept A and C's argument that the documentation refresh can handle the stale guides. I disagree that closing a
neighboring shell is harmless. Neither answer accounts for work running inside it. That risk warrants reconsidering this
narrow exception to the plan.

Option: B Confidence: unsure Limits: small

### Q5: C, first answer

#### As the user

With all five fixes from `always-ask-before-hidden-loss` now live—plus the later fixes for input-method typing and
unread session lists—every hidden-loss trap this plan targeted now asks before destroying work or ignores premature
shortcuts. The only visible rough edges left are the wording and mark-retention items already covered in Q1–Q4, plus the
website docs temporarily describing the old behavior until the next docs refresh.

#### Decision

No additional code fix or follow-up plan is needed beyond Q1–Q4; let the next normal docs refresh update the outdated
documentation pages.

#### Why

Reviewing all five landed commits (`5d193ff05`, `4270f75cf`, `e4537b847`, `d2cdfd613`, `d9b78800c`), their contracts,
and the report's remaining leftovers turns up no unaddressed product bug:

- **Stale docs** (`session-list.mdx`, `stop-restart-resume.mdx`, `settings.md`, `keyboard-shortcuts.mdx`):
  `website/src/data/docs-refresh.json` sits at `2026-12-23`, before these commits, and all five commits have clear
  `CONTRACT/` rules and `releasing/changelog.d/` fragments. Under `website/AGENTS.md`, the next dedicated docs refresh
  picks them up automatically.
- **Settings help for Cmd+W:** omitting the multi-tab case keeps the already-long Settings help readable, and closing
  another tab is harmless.
- **Waiting Restart/Replace in a sandbox suspended mid-batch:** the helm cleanly refuses it, keeps the sandbox
  suspended, and shows the reason on the row; nothing is lost.
- **R-MSEN9 example list and the two minor test leftovers:** `R-MSEN9`'s main sentence already covers Settings Delete
  questions; `a_suspended_environment_takes_its_session_out_of_the_question` checks the exact shared `Targets` list
  passed to Confirm, and the close-shortcut fix is already proven by its sibling test and premise check.

#### What the user would still run into

- Documentation pages—most notably the session list page claiming Restart/Replace skips sessions with open tabs—stay
  outdated until the next docs refresh runs (avoidable by running a docs refresh, small as a follow-up from this plan
  because that refresh is already the standing process for everything since 2026-12-23).
- The Settings help for Skip session confirmations does not mention that Cmd+W closes the next open tab normally when
  another tab takes the closed one's place (avoidable, small).

#### Doubts

The Mac `Cmd+W` fix (`#6255`) was verified only by unit tests simulating macOS on Linux, not pressed on a physical Mac;
while GPUI's `KeyDownEvent` and `ModifiersChangedEvent` handling in `focus.rs` looks sound from source, an actual Mac
smoke check has not been run.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I have Skip session confirmations turned on, with a build running in Shell Tab 1 and a quick shell in Shell Tab 2. I
type `exit` in Tab 2 and immediately press Cmd+W (or the Linux close-tab shortcut) out of habit. Tab 2 already closed
from `exit`, Tab 1 took its place, and my shortcut immediately kills Tab 1 and my running build without asking. That is
the exact same muscle-memory trap Farhelm just guarded for the last tab—and Settings even told me pressing Cmd+W right
after a tab closes asks—yet it still destroys work in a neighboring shell tab.

#### Decision

Follow up to ask before closing the newly shown shell tab when the previous shell tab disappeared on its own (such as
after typing `exit`) and no other input occurred in between, on both Mac and Linux, while keeping consecutive closes via
Farhelm's own close shortcut or button fast. Leave the rest of the report's leftovers alone (the next normal docs
refresh will update the outdated guides).

#### Why

The plan excluded multi-tab fallback only to avoid annoying someone pressing Cmd+W repeatedly to close several tabs in a
row. Distinguishing a tab that vanished on its own (`follow_tabs` with no close request in flight from this window) from
one closed by this window's own shortcut or close button preserves fast consecutive tab closes while closing the exact
`exit` + close-shortcut hazard for neighboring shells, and brings behavior in line with what Settings help already
implies.

Everything else beyond Q1–Q4 needs no follow-up: `website/src/data/docs-refresh.json` sits at `2026-12-23`, so the next
scheduled docs refresh will pick up all five commits automatically, and the remaining report leftovers (R-MSEN9
examples, suspended waiting rows, minor test tightening) have no real user harm.

#### What the user would still run into

- Typing `exit` in one shell tab and then deliberately pressing the close shortcut right away to close the tab
  underneath without typing or clicking first will ask once (necessary: Farhelm cannot tell that apart from a reflex
  press).
- Documentation pages stay outdated until the next scheduled docs refresh runs (avoidable, small).

#### Doubts

Adding another exception under Skip session confirmations narrows that setting beyond session deletion, and
distinguishing self-exit from an in-flight local close in `follow_tabs` needs care around listing-vs-reply ordering.
Also, the Mac `Cmd+W` path has still not been tested on a physical Mac. The maintainer may prefer keeping the exception
strictly to session deletion.

#### What changed

Changed from Option A to Option B (`unsure`). Member B's `exit` + close-shortcut scenario with a second shell tab showed
a real flaw in the plan's reasoning: guarding only tabs that disappeared on their own protects a running build in an
adjacent tab without slowing down consecutive deliberate tab closes. Marked `unsure` because extending Skip session
confirmations' exceptions is a maintainer call; unlike Member B, I would still leave the guides to the normal docs
refresh rather than adding a separate docs task.

Option: B Confidence: unsure Limits: small
