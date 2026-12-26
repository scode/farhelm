# Follow-ups after making Restart find the right conversation

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of restart-finds-the-conversation
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

When an agent switches conversations or finishes a reply, it sends Farhelm a background update so Farhelm knows which
conversation to reopen when you press Restart. Recent changes made Farhelm retry temporary read errors for up to a
minute before giving up on recording a conversation, resume Claude by conversation ID after a finished reply (posting a
bell notification naming the old conversation if it ever has to start fresh), skip slow or noisy login-shell startup
output when checking Grok's version, and accept longer custom wrapper commands around an agent as well as full session
file paths. Five follow-up questions came out of reviewing what landed:

1. **Rolled-back fresh-start notification pushing out the oldest bell entry:** When Restart starts a fresh Claude
   conversation because no saved conversation file is found, Farhelm saves a bell notification naming the old
   conversation before starting the new agent so a crash cannot erase that ID, and removes that notification if the new
   launch fails and the old conversation is kept on the session. Because each session keeps at most 10 notifications, a
   failed launch on a session that already holds 10 notifications permanently drops the 10th oldest notification even
   though no fresh start happened. Should Farhelm leave notification storage as it is, wait to save the notification
   until the new launch succeeds, or prevent a rolled-back notification from pushing out an existing one?
2. **Retrying a failed finished-reply check during Claude Restart:** When you press Restart right as Claude finishes its
   first reply, Farhelm checks once after stopping Claude for a waiting background update that Claude finished that
   reply, instead of waiting for its normal one-minute retry window. If reading that update fails right then, Restart
   either stops Claude and fails (so a second Restart works) or—if Claude's saved file is also somewhere Farhelm cannot
   find (for example moved or placed in a custom folder by a wrapper)—opens a fresh conversation and posts a bell
   notification naming the old one. Should Farhelm leave this single check as it is, retry briefly during Restart, or
   rework how finished replies are detected before stopping Claude?
3. **Separate one-minute retry window for a second unreadable conversation:** When Farhelm temporarily cannot read a
   newly switched conversation, it retries for up to one minute using one shared clock per session until that
   conversation is either recorded or given up on. If you switch to another conversation during that same minute and
   reading it also fails, the second conversation gets only whatever time remains from the first failure rather than its
   own full minute. Should Farhelm keep the shared per-session minute, or give each newly switched conversation its own
   one-minute retry window?
4. **Grok Restart refused by login-shell background output:** Before restarting Grok, Farhelm checks Grok's version
   through your login shell, skipping output printed during shell startup so slow or noisy shells do not break the
   check. However, if your login shell starts a background program that prints text while the version check itself is
   running, that stray output mixes into the version check and Restart refuses without stopping your session, saying it
   could not verify Grok 2.x. Should Farhelm leave this refusal as it is, separate Grok's version output from shell
   background output (or parse around stray lines), or cache the Grok path or shell environment to avoid running
   login-shell startup on every Restart?
5. **Anything else needed now that these Restart changes have landed:** Considering everything that landed, does
   anything else need a fix or follow-up?

## As the user

1. I have a Claude session whose bell already holds 10 older warnings I have not cleared. I press Restart, Farhelm finds
   no saved conversation file and prepares a fresh start, and then the new launch fails and restores my old conversation
   on the session. The oldest warning at the bottom of the bell disappears even though nothing replaced it. Usually I
   would only care about the failed Restart, unless that oldest warning held the only record of an earlier conversation
   I still wanted to recover.
2. Claude finishes answering my first question, and I press Restart right away to change a setting. If a brief read
   glitch hits the host at that exact moment, either Restart stops Claude and tells me to try again (and a second
   Restart resumes my conversation), or—only if Claude's saved file is also somewhere Farhelm cannot find—Restart opens
   a fresh conversation and posts a bell notification naming the old conversation so I can reopen it.
3. While the host is briefly having trouble reading conversation files, I switch conversations in a session (for example
   in Codex), realize I picked the wrong one, and switch again within the same minute. Because the second conversation
   shares whatever seconds remain from the first failure, if the host recovers right after that first minute ends,
   Farhelm gives up on recording the second conversation. Later, Restart brings back the conversation from before both
   switches (or is not offered at all if no earlier conversation was saved).
4. Grok starts normally on my host, so I know my Grok installation is fine. When I press Restart, Farhelm refuses and
   tells me it could not verify Grok 2.x and how to upgrade from 1.x—because a background program started by my login
   shell printed a line during the check. Retrying starts a new login shell and runs the same background program again,
   so Restart can fail over and over while blaming Grok instead of my shell.
5. Two real problems show up when I try to use what landed. First, when a Claude Restart opens a fresh conversation, the
   session bell shows a 36-character conversation ID and tells me to enter it under **More options** in **Restart
   with…**—but I cannot select the text, there is no copy button, and opening **Restart with…** immediately closes the
   bell, forcing me to write the ID down or take a screenshot. Second, if I switch conversations (for instance in Codex)
   while a brief read glitch keeps Farhelm retrying to record the new conversation, pressing Restart stops my new
   conversation and quietly resumes the older saved one instead of telling me the switch has not been recorded yet.
   (Separately, restarting an unused Claude session before typing anything still posts a fresh-start bell warning, and
   entering a Pi or OMP session file path with spaces or accented letters is still refused, now with an error explaining
   why.)

## Decision

1. **Rolled-back fresh-start notification pushing out the oldest bell entry — tentative:** Recommendation (two of three
   members): leave notification storage as it is, accepting that a failed, rolled-back fresh-start Restart on a session
   whose bell already holds 10 notifications can drop the 10th oldest notification. Waiting to save the notification
   until after the new launch succeeds was turned down by all three members because a crash or stop of Farhelm's
   background service mid-restart would silently lose the old conversation ID. One member recommends keeping one extra
   hidden entry (still showing only the newest 10) so a rolled-back notification never pushes out the 10th entry.
   - _Limits:_ On a session whose bell already holds 10 notifications, a failed fresh-start Restart that restores the
     old conversation permanently removes the 10th oldest notification—which could itself hold an earlier dropped
     conversation ID—leaving nine visible entries (avoidable by keeping an 11th hidden entry until a fresh start
     finishes; small according to the majority because a full bell, a missing-file fresh start, and a failed launch must
     all happen together and the oldest entry is already next to age out, though the dissenting member considers an 11th
     hidden entry cheap enough to avoid losing a recovery ID).
2. **Retrying a failed finished-reply check during Claude Restart — tentative:** Recommendation (two of three members):
   leave Restart's single check after stopping Claude as it is, without adding a retry loop after Claude stops.
   Reworking finished-reply detection before stopping Claude was turned down by all three members as disproportionate
   complexity for a rare timing coincidence, and waiting a full minute was turned down because the app times out a
   Restart after 20 seconds. One member recommends retrying briefly within Restart's 20-second timeout when a background
   update from this session is still waiting to be read, and explaining why Restart could not finish if it still cannot
   verify the conversation (using the same check for unrecorded conversation updates proposed in item 5).
   - _Limits:_ If a read error hits right as Claude finishes its first reply and Restart stops Claude before Farhelm
     finishes recording it in the background, Restart can either fail after stopping Claude so a second Restart is
     needed, or—if Claude's saved file is also somewhere Farhelm cannot find—open a fresh conversation with a bell
     notification naming the old ID (avoidable for brief glitches via a brief retry inside Restart, while outages longer
     than Restart's 20-second timeout are necessary; small according to the majority because it requires a rare timing
     coincidence right at the end of a first reply—and a missing file as well for a fresh start—and nothing is deleted).
3. **Separate one-minute retry window for a second unreadable conversation — tentative:** Recommendation (two of three
   members): keep the shared per-session one-minute retry window until an unrecorded conversation either succeeds or
   expires. Giving each conversation its own fresh minute was turned down by the majority because a read glitch still
   failing near 60 seconds rarely clears in the second minute, and repeated conversation switches during a lasting
   failure would keep extending retries and blocking bulk Replace (replacing multiple sessions at once) for that session
   while Farhelm is still waiting to verify its conversation. One member recommends giving each newly switched
   conversation its own one-minute deadline so switching twice during a single brief host glitch does not leave the
   second conversation with almost no retry time.
   - _Limits:_ A second conversation switch arriving while an earlier unreadable switch for the same session is still
     retrying gets only the remaining seconds of the first minute; if the outage clears after that first minute ends,
     Farhelm gives up on recording the second conversation and a later Restart may resume an older one—or not be offered
     if no earlier conversation was saved (avoidable by giving each newly switched conversation its own one-minute
     deadline; small according to the majority because it only helps faults that clear specifically across the 60-second
     boundary, and the conversation stays in the agent's own history).
4. **Grok Restart refused by login-shell background output — confident:** Fix this in a small follow-up by capturing
   Grok's version-check output separately from the login shell's output after shell startup finishes, so background
   programs started by the shell cannot mix text into it, while keeping the strict version check and existing time
   limits. Searching mixed output for a version pattern was turned down because another program's text could falsely
   pass as Grok 2.x, and caching the Grok path or shell environment was turned down because it could go stale after
   upgrading Grok or editing shell startup files.
   - _Limits:_ A login shell that hangs past 10 seconds, a Grok version check that hangs past 5 seconds, or an
     unrecognizable answer from Grok itself still refuses Restart before stopping the session (necessary to keep the app
     responsive and avoid stopping a working session without confirming compatibility).
5. **Anything else needed now that these Restart changes have landed — tentative:** Unanimous recommendation (all three
   members confident): add a **Copy conversation ID** button (reachable by keyboard) to the dropped-Claude-conversation
   bell notification—and one member notes giving the bell's Podman warning the same copy control for its container
   IDs—so you do not have to transcribe a 36-character ID before opening **Restart with…** closes the bell. Split
   recommendation (two of three members): also make an ordinary Restart (where you did not pick a specific conversation
   under **Restart with…**) refuse before stopping the agent when Farhelm is still trying to verify a newer conversation
   for that session after a brief check, instead of quietly stopping the new conversation and resuming an older saved
   one; the third member thinks that case is too rare and warns that an unfinished update that has not hit a read error
   does not expire after a minute, so a blanket refusal could block Restart much longer unless limited to failed reads.
   All three agree nothing else needs follow-up beyond these items and the decisions above: keep posting the fresh-start
   bell warning even for apparently unused Claude sessions (suppressing it would require keeping a saved record across
   restarts of whether you sent a prompt in each conversation and risks bringing back silent loss), leave user
   documentation updates to the next docs refresh, and leave Pi and OMP paths with spaces or accented letters to
   separate work.
   - _Limits:_ If only the copy button is built, pressing Restart while Farhelm is still retrying a failed read of a
     newer conversation can quietly return to an older saved conversation (avoidable by refusing an ordinary Restart
     while a newer conversation for that session is still retrying; two members treat it as worth fixing now while one
     treats it as small and rare). Even with both fixes, a conversation switch the agent never told Farhelm about
     remains unknowable, and a copied ID cannot recover a conversation Claude never saved or has deleted (necessary).
     Restarting an unused Claude session before typing anything still posts an unneeded bell warning (avoidable by
     keeping a saved record across restarts of whether you sent a prompt in each conversation; small, costs a moment).
     Entering a Pi or OMP session file path with spaces or accented letters is still refused, now with an error
     explaining why (avoidable as separate work; small and pre-existing). User documentation lags the new behavior until
     the next docs refresh (avoidable; small because the bell explains what to do).

## Why

1. Moving the notification write after launch commits (Option B) reintroduces silent conversation loss if the supervisor
   stops or crashes while ending the old host (`may_record()` turns false on shutdown while the old conversation is
   already cleared). Leaving storage as it is (Option A, members A and C) accepts dropping the 10th oldest entry on a
   three-way coincidence (a full 10-entry bell, a pre-first-turn missing-file fresh start, and a definitive pre-spawn
   rollback), avoiding extra storage, read-limit, crash-reconciliation, and `abort_relaunch` withdrawal coupling in
   `service/core.rs` and `service/notifications.rs`. Member B's counter-proposal (Option C: retain 11 rows internally
   and return only the newest 10) avoids a general staging subsystem, making the trade-off genuinely close when the 10th
   entry itself could hold an earlier recovery ID.
2. A finished-turn report from the same Claude process Farhelm pinned at start is accepted by `judge_report_pin` without
   reading `/proc`, and when Claude's saved file is visible on disk Restart resumes cleanly even if `capture_pass(true)`
   leaves a report pending. Adding a post-stop retry loop (Option B) risks eating into the 20-second Restart timeout
   (`R-JEEEJ`) and, if it refuses after stopping the agent, conflicts with `R-31KTP`'s non-refusing post-stop rule and
   could turn working resumes with a visible file into stopped-agent failures. Member B favors retrying briefly only
   because a session-specific pending-report check (already used by bulk Replace) would be shared with Q5.
3. `admit_report_file` clears `report_retries` whenever a report settles (succeeds or expires), so normal subsequent
   switches always get a full minute. In `service/report_files.rs` (`ReportRetry.first_failed_read`), resetting the
   clock when `report.conversation` changes is small (~15 lines), and Member B rightly noted that one host outage can
   affect two ordinary Codex switches in a minute where later end-of-turn reports only confirm an already-recorded
   conversation. Members A and C still favored Option A because transient read glitches normally clear in seconds—so a
   fault still failing near 60 seconds rarely self-heals specifically in seconds 61–120—and keeping one bounded clock
   per session prevents repeated switches from extending retries and blocking bulk Replace indefinitely (`R-ARERC`).
4. Unlike a new Grok session—whose launch shim runs `grok --version` directly without login-shell stdout—Restart spawns
   a fresh login shell on every attempt, so a login-shell background job that writes during the check causes repeated
   refusals with a misleading upgrade message (`R-HRGEV`'s accepted background-job gap for direct agents only covers
   holding stdout open, not mixing startup output with agent output). Separating `grok --version`'s output onto its own
   channel after shell startup (via a private temp file or internal helper reusing `grok_version_output`, rather than
   loose regex parsing or shared-stdout markers that can still interleave) fixes the failure cleanly while keeping the
   strict parser, size bound, exit-status check, and timeouts in `bounded_command.rs` and `launch.rs`, without
   stale-cache risk (Option C).
5. Two code-verified gaps stood out from what landed. First, `crates/gui/farhelm-gui/src/notices_bell.rs` (`entry_text`)
   renders session notifications as non-selectable text, and opening `Restart with…` closes the bell popover, breaking
   the recovery instructions in `service/notifications.rs`; carrying the dropped ID as an additive optional field on
   `SessionNotification` lets the bell render a keyboard-accessible **Copy conversation ID** button without scraping
   prose (and Member A noted the same gap is already tracked for Podman container IDs). Second, unlike Grok's
   clear-on-pending path, PR 1 leaves the previous saved conversation in place while a newer report retries on disk, and
   plain Restart (`service/core.rs`) proceeds with that older conversation if `capture_pass(true)` leaves the newer
   report waiting; Members B and C recommend reusing bulk Replace's per-session pending-report check _before_ stopping
   the agent on unnamed Restarts, while Member A noted that the failure requires a switch, a read failure, and a Restart
   within about a minute and cautioned that waiting reports without a time limit could block Restart too long unless
   scoped strictly to failed reads. The remaining leftovers—unneeded bell warnings on unused Claude sessions (in-memory
   typing state cannot survive supervisor restarts without risking silent loss), queued docs notes
   (`website/docs-notes.d/claude-fresh-restart-notification.md`), pre-existing ASCII-only Pi/OMP path validation,
   > 4096-byte relay wording, and test-only quirks—need no follow-up.

## Where the members differed

- **Q1:** In round 1, A and C chose Option A (leave as is) while B chose Option C (keep the 10th notification intact on
  rollback). In round 2, B narrowed Option C to keeping an 11th hidden internal record while returning only the newest
  10, avoiding a general staging subsystem; A conceded that removes the staging-state objection, but both A and C held
  confidently to Option A because the three-way coincidence is too rare for the extra storage, read-limit, and rollback
  plumbing. Result: 2–1 tentative for Option A.
- **Q2:** In round 1, A and C chose Option A (leave Restart's single post-stop check as is) while B chose Option B
  (retry briefly when a report for this session is still waiting). In round 2, A and C held confidently to Option A—with
  C adding that refusing after stopping Claude conflicts with the non-refusing post-stop rule and could turn working
  resumes into failures—while B held confidently to Option B on the strength of sharing the per-session pending-report
  check with Q5. Result: 2–1 tentative for Option A.
- **Q3:** In round 1, A and C chose Option A (keep the shared per-session minute) while B chose Option B (give each
  newly reported conversation its own minute). In round 2, A and C agreed with B that one host outage can affect two
  ordinary switches in a minute (and A noted Codex's later finished-turn reports do not rescue a missed switch), but
  both still held confidently to Option A because a glitch lasting nearly a full minute rarely clears in the next minute
  and a shared clock bounds bulk-Replace delays; B held confidently to Option B. Result: 2–1 tentative for Option A.
- **Q4:** In round 1, A and B chose Option B (fix in a small follow-up) while C chose Option A (leave as is). In round
  2, C moved confidently to Option B after A and B pointed out that every retry runs the same login shell and can fail
  repeatedly with a wrong upgrade message while new Grok launches succeed on the same host. Within Option B, B and C
  favored genuine output-channel isolation over A's captured-output-between-markers approach because shared stdout can
  still interleave. Result: unanimous confident decision for Option B.
- **Q5 (chair correction on script comparison):** In round 1, A chose Option A (unsure, raising unneeded bell warnings
  on unused Claude sessions), C chose Option A (confident), and B chose Option B (confident, raising both the uncopyable
  Claude conversation ID in the bell and unnamed Restarts quietly resuming an older conversation while a newer report
  retries). After the chair verified both findings in the code for round 2, A and C moved to Option B, so the script
  reported unanimous confident agreement on Option B. The chair corrected Q5 to `tentative` because the three members
  agreed unanimously and confidently only on adding a **Copy conversation ID** button to the dropped-Claude-conversation
  bell notification (with A also noting the matching Podman container ID copy button), while splitting 2–1 on B's second
  proposal: B and C recommended also refusing unnamed Restarts before stopping the agent when a newer conversation
  report for that session is still waiting, whereas A argued against it as too rare and warned that waiting reports
  without a time limit could block Restart unless restricted to failed reads.

## Members' answers

### Q1: A, first answer

#### As the user

I'd need a session whose bell already holds ten notifications, which takes trouble spread over many launches. I then
press Restart on a Claude session with no saved conversation, and the new launch also fails. My old conversation comes
back, and the oldest line in the bell is gone. I wouldn't notice. I'd care about the failed Restart, which I'm told
about.

#### Decision

Leave it. The bell keeps the ten newest notifications, and in this one situation it may keep nine.

#### Why

It needs a full bell, a fresh-start Restart and a failed launch all at once. What goes is the oldest entry, which the
next real notification would push out anyway.

B is worse for users. Saving the notification only after the launch means a crash or ordinary stop of the host service
in between could lose the name of a conversation I had just been in. That is the loss this plan set out to prevent.

C is possible, but it adds a "pending" kind of notification, or a second moment when old ones are trimmed. That is more
to keep correct, for almost no benefit.

#### What the user would still run into

- The oldest of ten notifications can disappear although nothing replaced it. Nothing fundamental requires this.
  Removing it would mean trimming only once the launch has succeeded. A typical user wouldn't meet it.

#### Doubts

The oldest entry could itself name an earlier dropped conversation. That conversation would still be on disk if Claude
had saved it, and the entry was next to go anyway.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I'd need ten warnings already on one session, a Restart that finds no saved conversation, and a launch that then fails.
My old conversation comes back and the oldest warning is gone. I wouldn't notice, and I'd be busy with the failed
Restart.

#### Decision

Leave it. In this one situation the bell can end up with nine notifications instead of ten.

#### Why

It takes a full bell, a fresh start and a failed launch together. What goes is the entry that the next real warning
would remove anyway. Saving the notification later (B) would be worse, because a crash could then lose the name of a
conversation I had just been in.

Keeping one hidden spare entry (C) would work, but it still needs its own change, test and rule for something almost
nobody will see.

#### What the user would still run into

- The oldest of ten notifications can disappear although nothing replaced it. Nothing fundamental requires this.
  Removing it would mean storing eleven and showing ten. A typical user wouldn't meet it.

#### Doubts

The fix is cheap enough that someone already changing this code could reasonably include it.

#### What changed

My answer didn't, but one reason did. I said C needs a "pending" kind of notification. Member B is right that it
doesn't: one spare hidden entry is enough. Their best argument is that the lost warning may hold the only record of an
older conversation's ID. That is true, but the entry was next to go, and Claude still has the conversation if it ever
saved it.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I restart a Claude session that has accumulated several warnings. The restart fails, and I go back to the bell to look
up an earlier problem. One warning has disappeared, even though nothing new took its place.

I might never notice. But the missing warning could itself contain the only record I have of another conversation I
wanted to recover.

#### Decision

Keep the ten most recent notifications that actually belong in the session's history. A failed Restart that restores the
old conversation should leave that history intact.

#### Why

The ten-item limit is reasonable. Spending one of those ten places on something that never happened is harder to
justify.

The new notification is particularly valuable because it can hold the only remaining copy of a conversation ID. Moving
its write later would increase the chance of losing that ID during a crash.

There is a relatively simple alternative. The store can retain one extra record internally while a notification can
still be withdrawn, and expose only the newest ten. Restart already serializes attempts on the same session. The
rollback should restore the conversation and withdraw its notification together.

That deserves a small follow-up. I wouldn't build a general system for staging notifications.

#### What the user would still run into

An eleventh genuine notification still removes the oldest. Keeping a longer history would take more storage, but ten is
reasonable for a session's warnings. It takes repeated problems in the same session for that limit to matter.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I restart a Claude session, the restart fails, and the oldest warning disappears from the bell. I'd probably never
notice. I'd care if that warning contained the ID of another conversation I was trying to recover.

#### Decision

Keep the ten most recent notifications that actually belong in the session's history. A failed Restart that restores the
old conversation should leave that history intact.

#### Why

The notification naming a dropped conversation can be the only remaining record of its ID in Farhelm. Moving the write
later would increase the risk of losing that information.

There's a simpler way to preserve both notifications. Keep eleven records internally and return the newest ten whenever
the history is requested. Withdrawing the newest record naturally exposes the previous tenth. Restart already serializes
attempts on the same session.

That requires neither a new pending state nor a cleanup step after a successful launch. The extra storage is one bounded
notification per session.

#### What the user would still run into

A genuine eleventh notification still removes the oldest from view. A longer history would be inexpensive, but the
existing limit seems reasonable for warnings accumulated over multiple launches.

#### Doubts

None about the decision, provided the extra internal record stays out of the visible history.

#### What changed

A and C persuaded me that the circumstances are particularly uncommon. Their strongest objection was the complexity of
managing provisional notifications. Keeping one extra record permanently avoids that complexity and makes the fix
inexpensive enough to justify.

Option: C Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I have a long-running Claude session whose bell already holds 10 older notices I haven't cleared. Before Claude finishes
a turn in its current conversation, I click Restart, Farhelm can't find a saved file, tries to start fresh, and then
fails before the new Claude even starts—putting my old conversation back. If I later scroll to the very bottom of that
session's bell history, the 10th oldest notice is gone even though no fresh start happened. I would almost never notice
or care, since a 10-item history already drops old notices on the next warning anyway.

#### Decision

Leave notification storage as it is, accepting that a rolled-back Claude fresh-start Restart can push out the 10th
oldest notification on a session whose bell is already full.

#### Why

Writing the notice only after launch commits (Option B) is strictly worse: ending the old host can take seconds, and
during an orderly supervisor stop or crash in that window (`may_record()` turns false on shutdown) the old conversation
is already cleared in the store while the bell stays silent—reintroducing silent conversation loss. Changing
notification storage or pruning (Option C) adds staged state and crash-cleanup rules to prevent a three-way coincidence:
a session holding 10 uncleared notices, hitting a pre-first-turn missing-file fresh start, and then suffering a
definitive pre-spawn rollback. The worst loss is the oldest historical diagnostic on a full bell, not user work.

#### What the user would still run into

A session already holding 10 notifications loses its oldest one if a fresh-start Restart rolls back. Nothing fundamental
requires this—deferring the 10-row prune until launch commits or keeping staged notices outside the cap would avoid
it—but a typical user is unlikely to hit all three conditions at once or miss the oldest notice.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I'd need a single Claude session whose bell already holds 10 uncleared warnings from past problems, hit Restart before a
finished turn when Claude's saved file is missing, and then have that Restart fail before starting and put my old
conversation back. Only then does the 10th oldest entry vanish from the bottom of the bell's history. I'd notice the
failed Restart, not the oldest old warning aging out.

#### Decision

Leave notification storage as it is, accepting that a rolled-back Claude fresh-start Restart can push out the 10th
oldest notification on a session whose bell is already full.

#### Why

Writing the notification only after launch commits (Option B) reintroduces silent conversation loss during an orderly
stop or crash while the old host ends. Member B's Option C (keeping an 11th row internally while a notice can still be
withdrawn and exposing only 10) still adds new storage and lifecycle state: inserting without the 10-row prune, limiting
reads to 10, pruning on publication and non-restored failures, reconciling an 11th row after crashes, and coupling
notification withdrawal into `abort_relaunch`. That plumbing exists only for a three-way coincidence whose worst loss is
the 10th oldest diagnostic—already next in line to age out on the very next notice.

#### What the user would still run into

A session already holding 10 notifications loses its oldest one if a fresh-start Restart rolls back. Nothing fundamental
requires this—retaining a temporary 11th slot until commit would avoid it—but a typical user is unlikely to hit all
three conditions together or miss the oldest entry.

#### Doubts

None.

#### What changed

Held Option A. Member B's best point—that the 10th entry could itself hold an earlier dropped conversation ID, and
keeping an 11th internal slot avoids a general staging subsystem—didn't outweigh the extra read/prune/crash-cleanup
state for an entry already at the edge of the 10-item cap under a three-way coincidence.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I start Claude, it finishes its first reply, and I press Restart while the host is briefly unable to read a process or
file. Usually I get my conversation back anyway, because Claude's saved file is there. At worst Restart fails and works
when I press it again. If the saved file is also out of sight, I get a new conversation and a bell notification naming
the old one.

#### Decision

Leave it. Restart checks once for a last report from Claude, and doesn't wait for a failing read to recover.

#### Why

Several things must coincide: the conversation has no earlier recorded finished turn, a read fails, and Restart comes
before the retry succeeds. Losing the thread also needs Claude's file to be moved or hidden. Even then the conversation
isn't deleted, and the bell gives its ID and how to reopen it.

A short retry would help only with very brief failures. It would also add waiting to a step where the agent is already
stopped, and the app gives up on a Restart after 20 seconds. Recording finished turns some other way (C) is a redesign
for a case nobody has reported. The maintainer named complexity for rare cases as a reason to decide otherwise.

#### What the user would still run into

- A Restart can fail with the agent stopped, and a second one works. This is avoidable with a short retry, but very
  rare.
- A Restart can open a new conversation although a turn had finished, and I'd have to reopen the old one by its ID. This
  is avoidable the same way, and rarer still. Nothing is deleted.

#### Doubts

Someone whose wrapper always hides Claude's files needs one coincidence fewer. They still need a failed read around the
first finished turn.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

Claude finishes its first answer and I restart it at once. Nearly always I get my conversation back. If the host fails
to read or save something at that moment, Restart may fail and work on the second press. If Claude's saved file is also
out of sight, I get a new conversation, and the bell names the old one.

#### Decision

Leave Restart's single check as it is.

#### Why

It takes a first finished turn, a Restart before that turn is recorded, and a failure at the same moment. Losing the
thread also needs a moved or hidden file. Even then the conversation still exists.

A brief retry would help only when the failure clears within seconds. It would also hold the user at a point where the
agent is already stopped. The weak part of recovery is getting the ID out of the bell, and I'd fix that in Q5, because
it helps every fresh start and not just this one.

#### What the user would still run into

- A Restart can fail with the agent stopped, and a second one works. A short retry would avoid some of these. Very rare.
- A new conversation can open although a turn had finished. A short retry would avoid some of these too. Rarer still,
  and nothing is deleted.

#### Doubts

If Q5's copy button isn't built, reopening the old conversation is harder than the bell suggests.

#### What changed

Nothing in the decision. Members B and C both point out that a report from the Claude process Farhelm already follows
needs no process lookup. That makes the case rarer than I assumed and strengthens leaving it. Member B's idea of reusing
the bulk Replace check is sound, but it doesn't make the situation more likely.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

Claude has just finished answering my first question. I restart it to change a setting. I expect to carry on discussing
the answer I just read.

If the session stops and tells me to try again, that's irritating. If it opens an empty conversation, I have to work out
whether the answer survived and how to get back to it.

#### Decision

Retry briefly when Farhelm knows a report from this session is still waiting. If it still cannot establish which
conversation to resume, explain the problem and preserve the opportunity to retry.

#### Why

The timing problem is narrower than the brief suggests. A report from the same Claude process that Farhelm is already
following requires no process lookup. A failed read of the report file itself can still leave it waiting, as can other
failures applying it.

The existing Restart check waits for a pass over the reports, but doesn't use the result to establish whether this
session's report was actually processed. Farhelm already distinguishes those outcomes for bulk Replace.

Reuse that distinction for this session alone, with a short retry within Restart's existing wait budget. Leave an
explicitly named conversation alone. Waiting a full minute would exceed the app's 20-second wait for the host.

#### What the user would still run into

A persistent failure discovered after Claude stops can still leave the agent stopped. Farhelm cannot establish the final
conversation until Claude can no longer change it. A longer wait could spare some second attempts, but this requires
both a late report and a continuing read failure.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

Claude finishes answering my first question, and I restart it to change a setting. I expect to continue discussing the
answer I just read.

If Restart briefly waits to establish which conversation to reopen, I'm unlikely to notice. If it opens an empty
conversation, I have to stop working and recover the previous one.

#### Decision

Retry briefly when a report from this session is still waiting. If Farhelm still cannot establish whether to start
fresh, keep the conversation available for another attempt and explain why Restart couldn't finish.

#### Why

The normal case needs no extra wait. Reports from the same Claude process ordinarily require no process lookup, and a
visible saved file usually leads to the correct outcome anyway.

The reason to fix this is shared with Q5. Restart needs to distinguish a session whose reports have been processed from
one whose latest report is still waiting. Bulk Replace already makes that distinction for an individual session.

Use that same distinction here. Keep retries comfortably inside the remaining 20-second host wait and leave explicitly
named conversations alone.

#### What the user would still run into

A persistent failure discovered after Claude stops can leave the session stopped, requiring another Restart. Waiting
longer could avoid some second attempts, but the user would already need a first finished turn, a coincident read
failure and a failure lasting through the additional wait.

#### Doubts

None if the check is shared with Q5.

#### What changed

C's argument against repeating a check over every session is persuasive. I wouldn't build a special retry mechanism
solely for this Claude case. The broader problem in Q5 justifies a session-specific check that also handles this one.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I send my first prompt in a new Claude session and press Restart right as Claude finishes that first turn. I expect
Restart to resume my conversation. If a brief read glitch happens at that exact split-second, either Restart refuses
with Claude already stopped (and clicking Restart again resumes it), or—only if the saved file is also hidden or
moved—Restart starts fresh and the bell gives me the old conversation's ID so I can reopen it. Either way I have a clear
recovery path, and hitting a transient read failure at that exact instant is extraordinarily unlikely.

#### Decision

Leave Restart's single post-stop check as it is, without adding a retry wait loop during Restart.

#### Why

Normal Claude sessions almost never hit this path. When the finished-turn report comes from the same Claude process that
started the session, `judge_report_pin` accepts it without reading `/proc` at all. Even if a transient file, store, or
dead-child-pin read error occurs during `capture_pass(true)`, Restart still resumes cleanly whenever Claude's saved file
is visible on disk (or refuses safely if the watcher admits the report right before `begin_relaunch_named`, and a second
Restart succeeds). Only a four-way coincidence—first turn just finishing, Restart stopping Claude before the ~100 ms
watcher runs, a transient read error at that instant, and a hidden or moved file—causes a fresh start, and the bell
still names the old ID. Retrying inside Restart (Options B and C) risks eating into the 20-second Restart timeout
(`R-JEEEJ`) and requires session-scoped drain logic because `capture_pass` drains every session.

#### What the user would still run into

In that simultaneous timing-and-read-failure window on a first finished turn, Restart can either refuse (requiring a
second click) or, if the file is also hidden, start fresh with a bell notice naming the old ID. A bounded per-session
retry in Restart would narrow this (though outages longer than Restart's wait budget remain fundamental), but a typical
user will almost never encounter it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I press Restart right as Claude finishes its first turn in a new conversation, while a brief read glitch happens on the
host. Almost always Claude's saved file is there and Restart resumes my conversation anyway; at worst Restart stops
Claude, tells me to try again, and the second Restart works. Only if the saved file is also hidden or moved does Restart
start fresh—and the bell still names the old conversation so I can reopen it.

#### Decision

Leave Restart's single post-stop report check as it is, without adding a retry wait loop after Claude stops.

#### Why

When the finished-turn report comes from the same Claude process Farhelm pinned at start, `judge_report_pin` accepts it
without reading `/proc`. Even when a file, store, or dead-child-pin read error leaves that report pending during
`capture_pass(true)`, an ordinary Claude session whose file is on disk still resumes cleanly. Member B's Option
B—retrying briefly after stop and refusing if the report still hasn't settled—would break `R-31KTP`'s non-refusing
post-stop rule and turn working resumes into stopped-agent failures whenever a report stays blocked, while adding wait
time against the 20-second Restart timeout (`R-JEEEJ`) for a four-way timing coincidence. The pre-stop pending-report
check belongs before stopping the agent (see Q5), not after.

#### What the user would still run into

In that narrow simultaneous race on a first finished turn, Restart can either refuse after stopping (requiring a second
click) or, if the file is also hidden, start fresh with a bell notice naming the old ID. A bounded post-stop retry would
narrow it, but a typical user will almost never encounter it.

#### Doubts

None.

#### What changed

Held Option A. Member B's proposal to reuse bulk Replace's pending-report check after stopping Claude didn't persuade
me: unlike pre-stop checks, refusing after the agent is stopped turns ordinary resumes with a visible file into failures
and risks eating into Restart's 20-second wait budget for a rare four-way coincidence.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I start a new conversation in a session, and the host can't read what it needs. Within the same minute I start another
one, and that read fails too. Later, Restart may bring back an earlier conversation or not be offered. I'd dislike that,
but I can't picture reaching it unless the host was already in serious trouble.

#### Decision

Leave the shared minute as it is.

#### Why

The retry exists for passing hiccups, which normally clear within seconds. If reads are still failing late in that
minute, the cause is probably lasting, and a fresh minute would rarely change the result.

Once a report is settled, either way, the clock starts over. For Claude, every finished turn sends another report, so
the next turn gets its own full minute.

The fix isn't large, but it isn't free. The clock would have to follow each conversation, and switching back and forth
must not extend the retries forever, because a waiting report also blocks replacing sessions in bulk. That is extra
state for two failures in one minute.

#### What the user would still run into

- A second new conversation can get less than a minute of retries and then not be recorded, so Restart goes back to an
  earlier one or isn't offered. Nothing fundamental requires this. Removing it means keeping a clock per conversation. A
  typical user wouldn't meet it, and the conversation stays in the agent's own history.

#### Doubts

I confirmed the repeated report after each turn for Claude, but not for every other agent. An agent that reports a
conversation only once would depend more on this minute.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I switch conversations in Codex, notice I picked the wrong one, and switch again while the host can't read files. Later,
Restart brings back the conversation from before both switches. That would confuse me, but it needs the host to be
failing for most of a minute while I'm switching.

#### Decision

Leave the shared minute as it is.

#### Why

The user gains only if the trouble outlasts the first minute and then clears before the second conversation's own minute
would have ended. Shorter trouble is already covered, and longer trouble defeats both designs.

A clock per conversation is a small change, but it lets repeated switching extend the retries, and a waiting report
blocks replacing the session in bulk.

#### What the user would still run into

- A second new conversation can get less than a minute of retries and then not be recorded, so Restart goes back to an
  earlier one or isn't offered. Nothing fundamental requires this. Removing it means keeping the clock with each report.
  A typical user wouldn't meet it, and the conversation stays in the agent's own history.

#### Doubts

For Codex a miss lasts longer than I suggested before. Its later end-of-turn reports only confirm a conversation Farhelm
already recorded, so they don't rescue a missed one as Claude's do.

#### What changed

Member B is right that two failures close together can share one cause, so they aren't independent coincidences, and
that switching twice in a minute is ordinary. That makes the start of the scenario likelier. It doesn't change the
narrow window in which a fresh minute would help, so I keep my answer.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I switch conversations in Codex, realize I picked the wrong one, and switch again. The host is having trouble reading
files for a minute or so. I come back later and Restart takes me to the conversation I was in before either switch.

I would have no reason to suspect that my first choice used up the time Farhelm would spend trying to remember my second
one.

#### Decision

Give each newly reported conversation its own minute of retries. A newer report that supersedes an older one gets the
full allowance.

#### Why

Two failed reads close together needn't be independent coincidences. A single host problem can cause both. Switching
conversations twice within a minute is quite ordinary.

The present timer belongs to the session. A replacement report can therefore arrive with almost no time left, or get no
retry at all on its first failure.

Farhelm already distinguishes a report put back for another attempt from one that replaced it. Keep the deadline with
the report being retried. Preserve the existing limits on how many reports wait and how often Farhelm reads them.

#### What the user would still run into

An unreadable report can still fail after a minute. Farhelm cannot verify a conversation without the necessary evidence.
A longer allowance would help some outages, at the cost of more work and a longer wait before bulk Replace can proceed.

Repeatedly switching conversations during a sustained failure can extend that wait. Someone actively switching
conversations is unlikely to be trying to replace that same session in bulk.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I switch conversations in Codex, realize I picked the wrong one, and switch again. The host is temporarily having
trouble reading files. Later, Restart brings back the conversation I was in before either switch.

I wouldn't expect my first choice to use up the time Farhelm spends trying to remember my second one.

#### Decision

Give a newly reported conversation its own minute of retries. Repeated attempts to read the same report keep their
original deadline.

#### Why

A single host problem can explain both failures. The second report can arrive so late in the first minute that its first
failed read is also its last.

The distinction matters particularly for Codex. A subsequent finished-turn report ordinarily confirms an existing
selection. It cannot generally recover a new selection that was never recorded.

Keep the current retry pace and fixed number of waiting reports. Track which report the deadline belongs to, replacing
that deadline when a newer conversation supersedes it.

#### What the user would still run into

Repeatedly switching conversations during a sustained failure could keep bulk Replace unavailable longer. Preventing
that would require a separate policy for outstanding reports during bulk replacement. Someone actively switching
conversations in a session is unlikely to be trying to replace it in bulk at the same time.

A failure lasting beyond the new minute can still prevent recording the conversation. A longer allowance would cost more
background work and delay replacement further.

#### Doubts

The existing limit on how long bulk Replace waits is a legitimate competing consideration.

#### What changed

A and C clarified the cost of extending that wait. I still favor the change because it is small, and a later finished
turn cannot reliably repair a missed selection across agents.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I switch conversations inside a session while something on the host is temporarily preventing Farhelm from reading a
conversation file or process. Before that read recovers—within the same minute—I switch to yet another conversation, and
that second report also fails to read transiently. Instead of getting a full new minute, the second conversation only
gets whatever seconds remain from the first failure, so if the glitch clears just after the first minute ends, Farhelm
gives up on recording the second conversation. That chain of simultaneous failures is hard to picture hitting in real
use.

#### Decision

Keep the shared per-session one-minute retry window until a report settles.

#### Why

`admit_report_file` already clears `report_retries` whenever a report settles (succeeds or expires), so a later
conversation already gets a full minute in every normal case. A shortened window occurs only when a second conversation
report overwrites a still-failing, unsettled report mid-minute, also hits a transient read failure, and the fault clears
specifically in the gap between the two deadlines. Although resetting `first_failed_read` when `report.conversation`
changes in `ReportRetry` is small (~15 lines), the shared per-session clock was deliberately chosen to bound repeated
reads and how long bulk Replace refuses a session during a persistent read problem. Opening a follow-up PR and updating
the rule for a three-way edge case isn't worth the churn.

#### What the user would still run into

If a second unreadable conversation report arrives while an earlier unreadable report is still retrying, it shares the
remaining time of that first minute. Nothing fundamental requires this—tracking the active report's conversation in
`ReportRetry` would give each one a full minute—but a typical user is unlikely to hit back-to-back unreadable reports
whose fault clears right in that gap.

#### Doubts

Because the code change for Option B is tiny (~15 lines in `report_files.rs`), a reasonable maintainer could prefer
giving each conversation report its own minute, though the bounded-session trade-off makes Option A cleaner.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

While the host is having trouble reading conversation files or processes, I switch conversations in a session and then
switch again within the same minute before the first report recovers. The second conversation only gets the remaining
seconds of that first minute, so if the host recovers just after the minute ends, Farhelm gives up on recording the
second conversation and Restart could go back to an earlier one. That still requires an outage lasting right across the
one-minute boundary alongside two switches inside that minute.

#### Decision

Keep the shared per-session one-minute retry window until a report settles.

#### Why

`admit_report_file` already clears the timer whenever a report settles (succeeds or expires), so normal subsequent
switches get a full minute. Member B rightly notes that one host hiccup can affect two switches in a minute rather than
requiring two independent faults. Even so, passing read glitches typically clear in seconds; a fault still failing near
the 60-second mark is usually persistent rather than about to self-heal in seconds 61–120. Keeping one bounded clock per
session also caps repeated reads and bulk-Replace refusals during sustained failures without tracking per-conversation
deadlines. Opening a follow-up PR and changing `R-ARERC` for a narrow 60–120-second recovery window isn't justified.

#### What the user would still run into

A second unreadable conversation report that overwrites an unsettled, still-failing report shares the remaining seconds
of that first minute. Tracking the active conversation in `ReportRetry` (~15 lines) would give each a full minute, but
few users would hit a 60–120-second transient fault with two switches inside it.

#### Doubts

Because resetting the clock when `report.conversation` changes is very small, a reasonable maintainer could still prefer
Option B for cleaner per-conversation behavior.

#### What changed

Held Option A. Member B's best argument—that one host glitch can hit two ordinary switches within a minute—corrected my
Round 1 "two independent faults" framing, but Member A's point holds: a read still failing near 60 seconds is rarely
about to clear in seconds 61–120, so the bounded per-session clock remains the better trade-off.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

My shell's startup files run something in the background that prints a line a moment later, such as a weather or update
check. Grok starts fine in Farhelm. When I press Restart, I'm told that Farhelm couldn't verify Grok 2.x and how to
upgrade from 1.x. My Grok is fine. I try again, and my shell starts the same job again, so it may fail every time. I'd
waste time on Grok and never suspect my shell.

#### Decision

Fix it with a small follow-up: Restart looks only at what Grok itself printed, so background output from my shell can't
cause a refusal.

#### Why

The brief calls this occasional, but each attempt starts a new login shell and so the same background job. For an
affected user it can repeat, and the message blames the wrong thing. The maintainer already agreed to fix that for slow
and noisy shells, and this is the remaining piece of the same problem.

It is also inconsistent. The check made when Grok launches runs without a login shell, so the same setup starts but may
not restart.

The fix is small: the check captures Grok's output separately, then prints it between markers, and Farhelm reads only
that part. The version test stays strict. I'd avoid searching mixed output for something like a version, because a stray
line could then pass for Grok's answer. Caching the version or the shell's environment (C) adds state that can go stale.

#### What the user would still run into

None from this decision. Shells that need over 10 seconds are still refused, but with the real reason.

#### Doubts

I read the code and didn't reproduce it. Few people have startup jobs that print at that moment, so leaving it would be
defensible if the fix grew.

Option: B Confidence: confident Limits: none

### Q4: A, final answer

#### As the user

Grok starts fine, but Restart says Farhelm couldn't verify Grok 2.x and tells me how to upgrade from 1.x. My version is
fine. Trying again starts my shell again, and with it the same background job, so it may fail every time. Nothing points
me to my shell.

#### Decision

Fix it with a small follow-up. Restart should judge only what Grok itself printed, and still refuse if Grok can't show a
supported version.

#### Why

A refusal that stops nothing is safe, but one that repeats and blames the wrong program leaves the user without Restart.
The maintainer already chose to fix this for slow and noisy shells.

The fix is small. The check already runs a short script after the shell is ready. That script can capture Grok's output
separately and then print it between markers, and Farhelm reads only that part. The version test stays strict, and
nothing is cached.

#### What the user would still run into

None from this decision. A shell or Grok that hangs is still refused, with the real reason.

#### Doubts

I read the code and didn't reproduce it. Few people have such a startup job.

#### What changed

Nothing. Member C's best argument is that true isolation needs a new internal helper program. It doesn't, because the
existing script can do it. Member C also cites an accepted gap for directly integrated agents. That gap is only that a
background program can hold the connection open. There, what startup files print is deliberately kept away from the
agent's output, which is the separation missing here. "Retrying works" isn't reliable either, since each try starts the
same job.

Option: B Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

Grok starts normally on my host, but Restart says Farhelm couldn't verify the version. I check the version myself and
it's fine. Trying again might work, or the same thing might happen every time because my shell starts the same
background job every time.

I'd be reluctant to change a working shell setup to get one Farhelm command back.

#### Decision

Isolate the output of Grok's version check from anything started by the login shell. Keep refusing Restart before
stopping the session if Grok itself cannot establish a supported version.

#### Why

A refusal is safer than stopping a working session on uncertain evidence. But the user can reasonably expect a working
installation to pass this check consistently.

The current marker separates output by time. It cannot distinguish who wrote the bytes after it. Searching for a
plausible version anywhere in that output introduces the opposite problem, where another program's output can pass the
check.

Give the version command its own output channel after shell startup. Keep the current deadlines and strict version
check. This also preserves the reason for using the login shell in the first place, which is to find the Grok the user's
current setup would run. Caching that choice risks checking an outdated installation.

#### What the user would still run into

A hung shell, a hung Grok command or an unrecognizable answer from Grok still prevents Restart. Some time limit is
necessary for a responsive app, and Farhelm cannot safely establish compatibility without an answer.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

Grok starts normally, but Restart says Farhelm couldn't verify the installed version and suggests an upgrade. I check
the version myself and it's fine.

Trying again might work. It might also fail every time because my shell starts the same background job on every attempt.
I'd have little reason to suspect that job.

#### Decision

Isolate Grok's version output from anything the login shell starts in the background. Keep refusing Restart before
stopping the session when Grok itself cannot establish a supported version.

#### Why

The user has a working Grok installation and a misleading explanation for why it won't restart. This is the same problem
the plan addressed for slow and noisy shell startup.

The existing marker distinguishes when output arrived. It cannot establish which program produced it. Give the version
command a separate output channel, retaining the strict version parser, size limit, deadlines and exit-status check.

Searching mixed output for a plausible version risks accepting the wrong answer. Caching the executable or environment
risks checking something different from what the next launch will use.

#### What the user would still run into

A hung shell, an unresponsive Grok command or an unrecognizable answer can still prevent Restart. A responsive
application needs a deadline, and Farhelm needs reliable evidence of compatibility before proceeding.

#### Doubts

None about the direction.

#### What changed

C makes a good case that relatively few shell configurations will trigger this. A identifies the stronger consideration
for me. Every attempt repeats shell startup, so the affected user may have no working Restart at all. I would still
require genuine output isolation, since markers alone leave room for interleaved output.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I use Grok on a host where my login shell starts a background program that happens to print text right while Restart is
checking Grok's version. Restart refuses without stopping my session, telling me it couldn't verify Grok Build 2.x and
suggesting an upgrade—even though Grok 2.x is installed—and trying Restart again can work once the background job is
quiet. That message would be confusing if it happened, though almost nobody has a login-shell background job that prints
asynchronously to stdout after startup, because it would also garble their own terminal prompt on every SSH login.

#### Decision

Leave Grok's version check as it is, accepting a safe pre-stop refusal if a login-shell background process prints to
stdout during the check.

#### Why

The common shell issues—slow startup, banners over 4 KiB, and background daemons holding stdout open—are already fixed.
Background daemons left running by startup files that actually write to stdout are rare and are already an accepted gap
even for directly integrated agents (`R-HRGEV`). Option B's loose parsing is risky: scanning noisy output for a `2.x.y`
pattern can misread interleaved bytes or falsely accept Grok 1.x. True isolation (running `grok --version` through a new
`farhelm internal` helper with its own private pipe) works, but adds a new internal CLI path for a rare, Grok-only,
safe-refusal edge case. Option C (caching the resolved binary or shell environment) risks going stale when a user
upgrades Grok or edits their shell startup.

#### What the user would still run into

If a login-shell background job prints to stdout during the brief `grok --version` check, Grok Restart refuses safely
with the generic upgrade message and nothing is stopped. This is avoidable—an internal helper spawning `grok --version`
with a private stdout pipe would isolate it—but very few users have shell configs that print asynchronously after
startup, and retrying works.

#### Doubts

If real users hit shell plugins that asynchronously print during `-l -i -c`, an internal helper reusing
`grok_version_output` would cleanly isolate the check.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

Grok launches normally on my host, but when I press Restart, Farhelm says it couldn't verify Grok Build 2.x and suggests
upgrading from 1.x—even though Grok 2.x is installed. If my login shell starts a background helper that prints a line
right after startup, retrying Restart starts the same login shell and can fail over and over, sending me off to debug
Grok while my shell is actually the culprit.

#### Decision

Fix this in a small follow-up by isolating Grok's version-check output onto its own channel after the login shell
finishes starting, so background shell output can never mix into it while keeping the strict version check and timeouts.

#### Why

Every Restart launches a fresh login shell, so an affected user can hit repeated refusals with a misleading upgrade
message—while creating a new Grok session succeeds on the exact same host because the launch shim checks
`grok --version` directly without login-shell stdout. Unlike direct-agent pipes (`R-HRGEV`), which must be parked before
shell startup, `grok --version` runs _after_ shell startup, so giving it its own output channel (for example a private
temp file created by the supervisor or a small internal helper reusing `grok_version_output` with its own pipe)
completely excludes login-shell background jobs. Avoid loose regex scanning on mixed stdout (risks false positives) and
avoid printing captured output between markers on shared stdout (still open to interleaving). Caching the binary or
environment (Option C) risks going stale after upgrades or shell edits.

#### What the user would still run into

A login shell that hangs past 10 seconds, a `grok --version` that hangs past 5 seconds, or an unrecognizable answer from
Grok itself still refuses Restart. Bounded waits and strict verification are necessary to keep Restart responsive and
safe.

#### Doubts

None.

#### What changed

Changed from Option A to Option B (`Limits` from `small` to `necessary`). Member A and Member B convinced me with two
points I underweighted: retrying spawns the same login shell and can fail repeatedly with a wrong upgrade message, and
New Grok sessions succeed on the same host because the shim isolates `grok --version`'s output.

Option: B Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

The ordinary thing I'd notice is the new bell notification. I open Claude, change my mind about a setting before typing
anything, and press Restart. The bell says that my previous conversation wasn't resumed because no saved copy was found.
There was nothing to save. The same can happen after I clear a conversation and restart before my next prompt. I'd read
it, see "If you already sent a prompt in it", and move on.

#### Decision

Nothing else needs to happen. Keep the notification even for sessions that look unused.

#### Why

Farhelm can't reliably tell "never used" from "used, but the file is out of sight". What it knows about typing is kept
only in memory, covers the whole launch and not each conversation, and is lost when the host service restarts. A wrong
guess would bring back the silent loss this plan removed. An unneeded notification is the cheaper mistake.

The other leftovers are minor. A note for the next docs refresh exists, the limit named for an overlong ID is a wording
detail, and the test weak spots don't affect users.

#### What the user would still run into

- An unneeded notification after restarting an unused Claude conversation. Nothing fundamental requires it. Removing it
  would take a lasting record of whether a prompt was sent in each conversation. A typical user may see it, but would
  lose only a moment.
- Pi and OMP session files whose path has accented letters can't be opened by path. Lifting that is separate work. It
  was so before, few people would hit it, and the refusal now gives the reason.

#### Doubts

If people often restart unused sessions, the bell could become noise they ignore, and a sensible person could want that
fixed now. The finished Restart was also never run against a real Claude, only the behavior it relies on. The next
requested run of the real-agent tests should cover it.

Option: A Confidence: unsure Limits: small

### Q5: A, final answer

#### As the user

Restart opened a new Claude conversation, and I want the old one back. The bell gives me its ID, 36 characters long, and
tells me to enter it under More options. I can't select it, there is no copy button, and opening that dialog closes the
bell. I'd have to write it down or photograph my screen. At the moment I'm most worried about my work, that feels
broken.

#### Decision

Let the user copy the conversation ID from the notification with one button, reachable by keyboard. Give the bell's
Podman warning the same way to copy its container IDs.

#### Why

The notification exists so that the user can reopen the conversation, and the step it recommends is barely doable. This
isn't a rare timing case: everyone who follows the advice meets it.

An open review finding describes the same problem for Podman container IDs, so one fix should cover both. Farhelm
already has a copy button to reuse. The ID should travel separately from the sentence, so that the button copies exactly
the ID.

I wouldn't add member B's other proposal, refusing Restart while a newer conversation is still being checked. It needs a
failed read, a switch and a Restart within about a minute. Some waiting reports have no time limit, so a simple refusal
could also block Restart for much longer.

#### What the user would still run into

- In that rare case, Restart can bring back the previous conversation without saying so. This is avoidable with a
  refusal limited to failed reads. The newer conversation stays in the agent's own history.
- Restarting an unused Claude conversation still posts a notification nobody needs. Avoiding it needs a lasting record
  of sent prompts. It costs a moment.
- Accented Pi and OMP session file paths are still refused, now with the reason. This is separate, older work.

#### Doubts

The silent return to an older conversation goes against "don't fail silently". Someone could want it fixed despite its
rarity.

#### What changed

I moved from A to B. I had checked that the bell names the ID, but not whether anyone could get it out of there. Member
B did, and the code confirms it. That is more serious than the unneeded notifications I was unsure about.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I switch from one Codex conversation to another while the host is struggling, then press Restart. Getting the previous
conversation back would be especially confusing if I had already asked a question in the new one.

There's another problem with recovering a Claude conversation. The bell tells me to enter a long ID under More options.
Opening that dialog closes the bell. I need a way to take the ID with me.

#### Decision

Prevent an ordinary Restart from silently choosing an older conversation while Farhelm is still trying to verify a newer
one. Also give the Claude recovery notification a **Copy conversation ID** button.

#### Why

The first problem extends beyond Q2. Codex leaves the previous conversation recorded while a new transcript read is
being retried. Restart runs a reconciliation pass, but it can still proceed with that previous conversation if the pass
leaves the new report waiting. The old transcript can pass its own check perfectly well.

Use the same session-specific pending-report check proposed in Q2 before stopping the agent. If verification ultimately
fails, tell the user that the latest switch couldn't be recorded.

The bell currently draws the ID as ordinary, non-selectable text. Farhelm already has copy controls elsewhere. Carry the
ID separately with the notification so the button copies exactly what was shown, without extracting it from a sentence.

#### What the user would still run into

An unreported switch remains unknowable. A copied ID cannot recover a conversation Claude never saved or has since
deleted. Both are necessary limits.

#### Doubts

None. The existing documentation note covers the outdated pages.

Option: B Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

I switch Codex conversations and ask a question in the new one. Restart then brings back the previous conversation. I
may continue working for some time before realizing the agent is missing important context.

Separately, Claude's bell tells me to enter a long conversation ID under More options. Opening that dialog closes the
bell, and I can't copy the ID. I'd have to transcribe it somewhere first.

#### Decision

Prevent an ordinary Restart from silently returning to an older conversation while Farhelm is still checking a newer
one. Add **Copy conversation ID** to the Claude recovery notification.

#### Why

A successful pass through the waiting reports doesn't establish that every report was processed. Codex can retain the
previous conversation while verification of a new selection is pending. Checking the previous transcript again can
succeed and still resume the wrong conversation.

Retry briefly for the affected session. If its selection remains uncertain, refuse before stopping the agent and explain
why. Tell the user if verification ultimately fails. Explicitly naming a conversation remains an independent choice.

For Claude, carry the ID separately with the notification and use the existing copy control. That makes the recovery
instructions practical without requiring an automatic restart from the bell.

#### What the user would still run into

Farhelm cannot know about an unreported conversation switch. A copied ID cannot recover a conversation Claude never
saved or has since deleted. An unused Claude session can still generate an unnecessary warning because a missing file
alone cannot establish that nothing was saved.

#### Doubts

None.

#### What changed

The chair confirmed both problems. A's argument for retaining notifications on apparently unused sessions is sound. It
strengthens the case for making genuinely useful recovery notifications actionable. Neither member's discussion of the
other leftovers resolves the possibility of silently resuming an older conversation.

Option: B Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

Across Claude, Codex, Grok, long wrappers, and Pi or OMP session files, Restart now keeps track of my conversation
through brief read glitches, resumes Claude by ID after a finished turn even behind wrappers or folder changes, tells me
on the bell with the old ID if it ever has to start fresh, tolerates slow or noisy shells on Grok, accepts 256-word
wrappers, and accepts full session file paths with clear error messages. Nothing else in daily use stands out as broken
from this work.

#### Decision

Nothing else needs to happen beyond Q1–Q4.

#### Why

Everything promised by the plan landed cleanly, and the retry-pacing concern noted in the report is already fixed on
`main` (`#6358`), as are the old-text review findings. The remaining leftovers do not warrant follow-up work:

- **Docs pages** are already queued in `website/docs-notes.d/claude-fresh-restart-notification.md` for the next docs
  refresh.
- **Agent `--conversation` values over 4096 bytes** say "conversation ID or session file path" with the 4096 limit at
  the relay because the agent kind isn't resolved yet (129–4096 bytes already gets the exact 128-byte refusal from the
  helm).
- **Non-ASCII or spaced Pi/OMP session file paths** are a pre-existing restriction that now gives an accurate error
  message; widening selector grammar for file paths would be separate feature work, not a regression from this plan.
- **Post-stop store failure** is an existing accepted failure mode for Restart, and the two test weak spots
  (`expire_report_read_retries` assuming >60 s uptime and a unit-level store-fault test) have no user impact.

#### What the user would still run into

- Entering a Pi or OMP session file path containing spaces or non-ASCII characters (such as an accented folder name) is
  still refused, even though Farhelm captures such paths automatically. Widening selector validation for file paths
  would avoid it, but it is pre-existing on secondary harnesses and now clearly explained.
- User documentation lags the new Claude Restart behavior until the next docs refresh. Avoidable, and small because the
  in-app bell text is self-explanatory.

#### Doubts

If tests regularly run on freshly booted VMs under 60 seconds of uptime, `expire_report_read_retries` in
`report_files.rs` could panic until switched from `Instant::checked_sub` to a test flag.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

Two real snags show up when I try to use what just landed. First, when a Claude Restart starts fresh, the session bell
shows a long conversation ID and tells me to enter it under More options in Restart with…—but I can't select or copy the
text, and opening Restart with… immediately closes the bell popover, forcing me to transcribe or screenshot a
36-character ID. Second, if I switch conversations in Codex while a brief host read error is keeping my new report
retrying, and I press Restart, Farhelm stops my new conversation and quietly resumes the older one instead of telling me
the switch isn't recorded yet.

#### Decision

Do two small follow-ups beyond Q1–Q4: add a **Copy conversation ID** button to the dropped-Claude-conversation bell
notification, and make unnamed Restarts refuse before stopping the agent when this session still has a waiting
conversation report that couldn't be settled.

#### Why

Both gaps are verified in the code and undermine this plan's core promise:

- `notices_bell.rs` (`entry_text`) renders non-selectable `host_text`, and opening any menu or dialog closes the
  popover, breaking the bell's own recovery advice. Carrying the dropped ID as an additive optional field on
  `SessionNotification` (no protocol bump) lets the bell show a clean **Copy conversation ID** button without scraping
  prose.
- Unlike Grok (PR 2), PR 1 leaves the old capture in place while a retrying report waits on disk, and plain Restart
  (`core.rs:13655`) ignores `capture_pass(true)` leaving a report pending—silently stopping conversation B to resume A.
  Reusing bulk Replace's per-session pending-report check _before_ stopping anything on unnamed Restarts fails safely
  and works across Codex and pinned harnesses alike.

The other leftovers (queued docs note, pre-existing ASCII-only Pi/OMP paths, unused-session bell notices, >4096-byte
relay wording, test uptime quirk) don't need follow-up work.

#### What the user would still run into

- An unreported conversation switch remains unknowable, and a copied ID can't recover a conversation Claude never saved
  or deleted (necessary).
- Entering a Pi or OMP session file path with spaces or non-ASCII characters is still refused with the reason,
  restarting an unused Claude session still posts the bell notice, and user docs lag until the next refresh (all
  avoidable, small).

#### Doubts

None.

#### What changed

Changed from Option A to Option B. Member B caught two verified, user-facing gaps in what landed that I missed in Round
1: the uncopyable UUID in a bell popover that closes before you can enter it, and unnamed Restarts ignoring pending
retrying reports before stopping the agent.

Option: B Confidence: confident Limits: small
