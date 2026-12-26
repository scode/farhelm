# Follow-ups after making tab closes ask first and report failures

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of tab-closes-ask-and-report
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes to shell tabs in Farhelm made closing a tab ask once before ending it (withdrawing the question if that
tab exits on its own), made failed-close messages wrap and work with screen readers, turned failures whose tab
disappears into sticky window notices, kept shell tabs usable beside the recovery card when an agent terminal is lost,
and gave clearer errors when a tab's saved tracking file is damaged or unreachable. Six follow-up questions came out of
reviewing what landed:

1. **Failed tab-close behavior after a dropped connection or on an already-gone tab:** During implementation, two parts
   of the planned failed-close behavior were changed to match how Farhelm already works rather than building new
   behavior. First, if Farhelm loses its connection while a tab close is in progress, you see only Farhelm's usual
   connection-lost notice (saying recent actions may or may not have gone through) instead of a separate failed-close
   notice. Second, if a tab close is refused because the tab, session, or host is already gone, Farhelm never posts a
   window notice, but while that tab is still briefly listed in the tab strip, a red "Close tab: ..." refusal line can
   still appear under the strip rather than staying completely silent. Should Farhelm keep both changes as landed, keep
   the connection-lost notice while silencing the brief under-strip refusal for already-gone tabs, or restore both
   original promises (adding a separate failed-close notice on disconnect and keeping already-gone refusals completely
   silent)?
2. **Preventing and recovering from sessions stuck with a damaged tab record:** When the saved file Farhelm uses to keep
   track of a shell tab's terminal becomes damaged on disk (for example, after a sudden power loss right after opening a
   session or shell tab), Farhelm now explains what is wrong, names the damaged file, and warns that deleting the
   session will be refused too. However, the session still cannot be closed or deleted from inside the app—even after
   restarting Farhelm or rebooting—so removing an internal file by hand is the only way out (while removing the record
   automatically on its own could leave behind a running shell that Farhelm no longer tracks). Should Farhelm leave
   manual file removal as the only way out, fix only prevention (writing saved session and tab records reliably to disk
   before starting their shells and ignoring pre-reboot damaged records after a reboot), or do both prevention and an
   in-app way to force-delete a stuck session after an explicit warning that an untracked shell may keep running?
3. **Close refusal advising session deletion when a tab is temporarily unreachable:** When Farhelm temporarily loses
   contact with a shell tab (for instance, on an overloaded machine), it keeps trying in the background and usually
   reconnects within a minute. If you try to close that tab in the meantime, Farhelm refuses and advises deleting the
   whole session—without mentioning that waiting a minute and trying again often works, and without warning that
   deleting the session also ends the running agent. Should Farhelm leave this advice as it is, update the refusal
   wording (alone or together with question 5) so temporary failures advise waiting a moment and retrying, or fix the
   underlying close behavior as well?
4. **Main-tab hover tooltip when the recovery card stands in its place:** When an agent's terminal is lost while its
   shell tabs stay open, the recovery card now takes only the main tab's place so the shell tabs remain usable. Clicking
   the **Agent** tab shows the recovery card as expected, but hovering over it still shows the tooltip "Show the
   session's agent terminal" even though no agent terminal is there. Should Farhelm leave the tooltip as it is, or
   update it so hovering the main tab describes the recovery view whenever the recovery card is showing?
5. **Unreachable-tab refusals advising Restart in sessions without a Restart action:** When closing a tab that does not
   answer (or a tab started by a newer version of Farhelm), the refusal advises deleting the session while it is running
   and adds "(restart it first if it has ended)". This appears unconditionally—even in sessions that have no **Restart**
   action at all, such as plain shell sessions or agent sessions that cannot resume a conversation. Should Farhelm leave
   the wording as it is, or fix it (alone or together with question 3) so the message only mentions restarting when the
   session actually offers **Restart**?
6. **Anything else needed now that these tab-close changes have landed:** Considering everything that landed, does
   anything else need a fix or follow-up beyond questions 1 through 5?

## As the user

1. I click Close on a shell tab just as my connection drops; Farhelm's connection-lost notice warns that recent actions
   may or may not have gone through, so when I reconnect I check the tab strip to see whether the tab is still there. In
   a second case, I click Close on a shell tab whose shell finished a moment earlier: a red "Close tab: ..." error
   flashes under the tab strip before the tab vanishes, making me wonder whether something broke or stayed
   running—though if the tab stayed visible on an out-of-date tab list (for instance on a host with more than 500
   sessions, where older sessions drop off the live session list and stop getting tab-list updates), complete silence
   could make the Close button look broken.
2. My laptop or a remote host loses power right after I open a session or shell tab. After rebooting, Farhelm names a
   damaged internal file on disk and permanently refuses both closing the tab and deleting the session—even though
   nothing from before the reboot can still be running. Rebooting a shared remote machine again or deleting files inside
   Farhelm's own folders by hand is frustrating and risky; once Farhelm warns me clearly that an untracked shell might
   keep running, I want an in-app way to remove the stuck session.
3. My machine is bogged down by a heavy build and one side shell stops responding while my agent is deep into a task. I
   click Close on that side shell and confirm that its shell and programs should stop. Instead of closing it, Farhelm
   refuses and advises deleting the whole session—ending my working agent just to close one side shell—without even
   saying that Farhelm is already trying to reconnect and that waiting a moment usually works. If Farhelm already knows
   which program belongs to that tab, I expect it to close that tab; if it genuinely cannot tell, I want it to say
   whether waiting can help before mentioning session deletion as a last resort.
4. My agent's terminal is gone and I am working in a shell tab. I hover over the **Agent** tab—checking whether the
   agent is back or what clicking it will show—and read "Show the session's agent terminal". Clicking opens the recovery
   card instead. It is harmless, but for a moment I thought the agent had returned.
5. I have a plain shell session (or an agent session that cannot be restarted) whose main shell has ended, and an extra
   tab stops answering. I try to close that tab and Farhelm tells me to delete the session while it is running—"(restart
   it first if it has ended)". I search the menus for **Restart**, find nothing, and hit a dead end—and because the
   session has already ended, deleting it "while it's running" is impossible too.
6. Two problems show up directly in the close questions and failure notices these changes rely on. First, if I have
   three shell tabs, click Close on Terminal 2, and Terminal 1 finishes before I answer, the remaining tabs shift down
   to Terminal 1 and Terminal 2—yet the open question still says "Close Terminal 2?", and confirming it ends the shell
   now labeled Terminal 1 instead of the one currently labeled Terminal 2. Second, when a tab close fails and posts one
   of the new sticky window notices (or appears in the failure summary after clicking Stop on a session), it identifies
   the tab by a 36-character random ID I have never seen, uses technical jargon ("reaped"), and never says whether
   Farhelm keeps retrying cleanup on its own or whether I need to close the tab again.

## Decision

1. **Failed tab-close behavior after a dropped connection or on an already-gone tab — tentative:** Recommendation (two
   of three members): keep Farhelm's usual connection-lost notice when a disconnect interrupts a tab close, and plan a
   small follow-up to silence already-gone tab-close refusals under the tab strip as originally approved so an
   already-closed tab produces neither a window notice nor a brief red error line (one of the two members also suggests
   removing the stale tab from the strip right away when the host reports that the tab is already gone, so a visible tab
   never answers with silence). Posting a separate failed-close notice on disconnect was turned down by all three
   members because a dropped connection leaves the outcome genuinely unknown and an accepted close can still finish on
   the host, so claiming failure would mislead while the general connection-lost notice already warns that recent
   actions may or may not have gone through. One member dissents in favor of keeping the brief under-strip refusal while
   an already-gone tab remains visible—for example on a host with more than 500 sessions, where an older open session
   has dropped off the live list and stopped getting tab-list updates—so clicking Close on a stale visible tab explains
   why nothing happened instead of looking broken.
   - _Limits:_ After a lost connection during a tab close, Farhelm does not tell you specifically whether the close
     failed or whether background programs from that shell might still be running, so you have to check the tab strip
     after reconnecting (avoidable by keeping pending close outcomes on the host and reporting them after reconnect,
     though the host's answer is necessarily missing at the moment of disconnect; small because a failed close and a
     disconnect must coincide, and Farhelm normally keeps cleaning up on its own). If the follow-up only hides the
     under-strip message without removing the tab from the strip, clicking Close on an already-gone tab in a stale
     session that stopped getting tab-list updates stays silent while the tab remains listed (avoidable by removing the
     tab from the strip when the host reports it is already gone, as after a confirmed close; small because an open
     session outside the 500-session limit whose tab disappears elsewhere is rare).
2. **Preventing and recovering from sessions stuck with a damaged tab record — confident:** Do both. Ship prevention
   first—writing saved session and tab records reliably to disk before starting their shells, and automatically ignoring
   damaged records known to predate a host reboot—and add an explicit in-app force-delete override for sessions stuck
   with a damaged tab record after a clear warning that an untracked shell may keep running. The override should clean
   up everything Farhelm can safely identify, never guess which unidentified program to stop (so it never risks stopping
   an unrelated program), and share its "warn clearly, ask once more, then delete" step with other stuck sessions that
   currently refuse deletion (such as sessions that have ended with an unresponsive tab). Leaving users to remove
   internal files by hand or stopping at prevention alone was turned down because prevention does not rescue sessions
   that are already damaged, damage that happens during the current boot (with no reboot afterward), downgrading to an
   older version of Farhelm that cannot read a newer version's saved files, or hosts where Farhelm cannot confirm a
   reboot—and asking someone to reboot a shared remote machine or edit internal folders by hand leaves them stuck even
   after they understand the risk.
   - _Limits:_ If you force-delete a session whose tab record became unreadable during the current boot (without a
     reboot), a shell behind that record—or a background program that detached from the shell outside Farhelm's
     tracking—may keep running untracked and need to be stopped separately (necessary because the unreadable record is
     what identified that tab's terminal, and the warning states this explicitly). You still cannot force-close only the
     single damaged tab while keeping the rest of the session running (avoidable by adding a tab-level force-close
     override; small once reliable saves, reboot recovery, and session force-delete are in place, since remaining damage
     should be rare and the dead tab does not stop the agent).
3. **Close refusal advising session deletion when a tab is temporarily unreachable — confident:** Fix the underlying
   close behavior wherever Farhelm already knows the tab's terminal: let **Close** end an unresponsive tab directly
   whenever Farhelm can still verify which running terminal belongs to that tab, using the same safety checks that
   **Delete** already uses so it stops only that tab's terminal and never an unrelated program that later reused the
   same operating-system process ID. For the remaining cases where Farhelm cannot verify which terminal belongs to the
   tab, combine this with question 5 in one wording follow-up: when the loss of contact may pass, tell the user that
   Farhelm keeps trying to reconnect and advise waiting a moment before trying to close the tab again, reserving
   session-delete advice for lasting failures where it can actually help while warning that deleting the session ends
   the agent too. Limiting the fix to wording alone was turned down because you have already confirmed that you want
   that side shell stopped, and forcing you to wait or delete a working agent session when Farhelm already knows which
   terminal to stop is an avoidable refusal. Automatically closing the tab later once contact returns was also turned
   down because you might resume working in that shell before contact comes back.
   - _Limits:_ When Farhelm cannot verify which running terminal belongs to an unresponsive tab (for example, a tab that
     never answered after Farhelm restarted), **Close** must still refuse rather than risk ending an unrelated program
     that later reused the same operating-system process ID (necessary). On macOS, where the operating system does not
     keep all of a tab's background programs grouped together the way Linux does, a background program that detached
     from an unresponsive shell outside Farhelm's tracking can still survive closing that tab—the same limit **Delete**
     already has (necessary). In the remaining refused cases where contact may return, you have to click **Close** again
     once the tab reconnects, with no separate "reconnected" alert (requiring a second click is necessary so Farhelm
     does not kill work you resumed; omitting a separate reconnection alert is avoidable and small because retrying
     after a moment is easy). The wording follow-up can land right away without waiting if changing **Close** takes
     longer.
4. **Main-tab hover tooltip when the recovery card stands in its place — confident:** Fix the hover tooltip in a small
   follow-up (with a wording review) so that whenever the recovery card stands in the main tab's place, hovering that
   tab describes the recovery view rather than a missing terminal—without promising **Restart**, since the card
   sometimes offers only **Replace**. Apply the fix in both the tab strip and the all-tabs menu, and across all three
   session types (regular agent sessions, sessions using the experimental agent view, and plain shell sessions). Leaving
   the mismatch as is was turned down because a false tooltip right when you are checking whether your agent is back
   misleads you and erodes trust in the interface.
   - _Limits:_ None.
5. **Unreachable-tab refusals advising Restart in sessions without a Restart action — confident:** Fix this in the same
   small wording follow-up as question 3 so unreachable-tab refusals check whether the session actually offers
   **Restart** (covering not only plain shell sessions, but also custom commands and agent sessions that cannot resume a
   conversation), never advise restarting when **Restart** is unavailable, and do not advise deleting the session "while
   it's running" if a non-restartable session has already ended. Apply the same corrected advice when clicking Stop on a
   session reports failed tab closes, and suggest using a newer version of Farhelm when the tab was started by a newer
   version. Leaving the inaccurate advice as is was turned down because sending users hunting for a button that does not
   exist turns an error into a dead end.
   - _Limits:_ If a non-restartable session has already ended and has an unreachable tab whose running terminal Farhelm
     cannot verify (for instance, after a Farhelm restart or from a newer version), **Close** still cannot safely end
     that tab and the session remains stuck until the tab answers, its shell exits, or an explicit force-delete override
     is available (avoiding an unsafe guess is necessary; leaving no in-app way to abandon the stuck session is
     avoidable by extending question 2's warned force-delete override, and is otherwise rare once question 3 handles
     unresponsive tabs whose terminal Farhelm can verify). If question 3 were narrowed to wording alone, ended
     non-restartable sessions with unresponsive tabs whose terminal Farhelm can verify would also stay stuck (avoidable,
     resolved by question 3).
6. **Anything else needed now that these tab-close changes have landed — confident:** Pull two connected, already-queued
   follow-ups into the work right after these changes (combining the wording part with questions 3, 4, and 5):
   - Give each shell tab a stable number for its lifetime (surviving restarts) so closing an earlier tab never shifts
     the numbers of later tabs—and until stable numbering lands, immediately withdraw any open close question whose
     tab's displayed number changes so confirming "Close Terminal 2?" can never end the shell now labeled Terminal 1.
   - Replace raw 36-character internal tab IDs and technical jargon ("reaped") in failed-close messages, Stop failure
     summaries, and the new sticky window notices with the tab's familiar stable name, plain language, and a clear
     statement of whether Farhelm keeps retrying cleanup automatically or whether you need to close the tab again.

   Leaving these to ordinary later triage was turned down because the landed changes put those raw internal IDs into
   sticky window notices that users now actually read, and left open the closely related confirmation bug where an
   earlier tab exiting makes an open close question name a different live shell—and showing human tab names in sticky
   window notices only stays clear when tab numbers do not shift out from under them. (One member also notes that the
   disabled **New terminal** tooltip beside a non-restartable session's recovery card—which says "until this session is
   running again" when only **Replace** applies—can be updated easily alongside question 4.)
   - _Limits:_ Closing Terminal 1 leaves a gap in numbering (Terminal 2, Terminal 3) rather than renumbering surviving
     tabs (necessary to keep tab names consistent across live tabs, open questions, and notices; small). During the
     interim fix before stable numbering lands, an open close question whose tab renumbers is closed and has to be
     reopened (necessary to prevent ending the wrong shell; small). A sticky window notice for a failed close that
     Farhelm keeps retrying automatically stays until dismissed even if a later retry succeeds (avoidable by withdrawing
     the notice on success; small once the message says plainly that Farhelm keeps trying). Tabs opened by an older
     version of Farhelm before stable numbers existed keep the old renumbering behavior until replaced (necessary for
     compatibility; small).

## Why

1. On dropped connections, a missing reply leaves the close outcome genuinely unknown—an accepted close can still finish
   on the host after the disconnect—so keeping the generic connection-lost notice (`R-2N7QS`, consistent with
   `2026-12-24-no-silent-failures.md`) avoids claiming failure without proof and keeps behavior uniform across actions.
   For already-gone (404) refusals, the tab, session, or host is already gone and no cleanup was left unconfirmed.
   Checking `crates/gui/farhelm-gui/src/terminal/set.rs` showed the brief red line under the tab strip remained only
   because `operations.settle` stores every refusal by default (and an older unit test happened to mock a failure with
   status 404); silencing it takes one `operations.forget` call in the existing 404 branch, restoring the originally
   approved `R-W9PAV` promise and matching `2026-12-24-screen-catches-up.md` against false-alarm red errors for
   already-closed tabs. Member A noted that hiding the stale tab from the strip on 404 (as after a confirmed close) also
   avoids silent clicks on a stale strip, whereas Member B judged keeping the brief refusal better for the edge case of
   an open session outside a host's 500-session listing cap whose tab list no longer refreshes.
2. Preventing power-loss damage comes first because `host_tabs.rs`, `host_launch.rs`, and direct agent launches
   currently publish launch records via non-flushing `write_private_file`, and no process from before a host reboot can
   still be running once startup detects a boot change
   (`review_feedback_queue/power-loss-makes-session-undeletable.md`). However, prevention alone does not rescue
   already-damaged sessions, mid-boot corruption, same-boot downgrades to older releases, or hosts without boot-id
   detection—where rebooting a shared remote machine or hand-deleting internal files is unreasonable and contradicts the
   maintainer's ruling in `2026-12-23-delete-session-with-hung-tab.md`. Tying the explicit warned force-delete override
   to the shared mechanism also needed by `review_feedback_queue/hung-exited-chat-session-undeletable.md` and other
   `R-1P2ZG` wedged states makes the cost worthwhile: during the override, Delete cleans up everything it can safely
   identify via scopes and session/tab markers, unlinks the unreadable record without guessing an unverified PID, and
   warns clearly that an untracked shell may survive.
3. Advising users to delete their entire session—and destroy a running agent—just because a side shell is momentarily
   unreachable violates safe defaults and `2026-12-24-messages-tell-the-truth.md` (and contradicts the tab pane itself,
   which already uses `Unavailability::may_pass()` to say Farhelm keeps trying). More fundamentally, inspecting
   `host_tabs.rs` and `host_launch.rs` showed that when a live tab stops answering, `tab.host.adopted_process()` still
   holds the verified terminal-host process identity, and `end_launch_host` plus marker/scope sweeps (`reap_tab_tree`)
   already tear it down safely—the same safeguards Delete uses under `UnreadTabs::EndAdopted` and Close already uses on
   retry (`end_failed`). Because the user has already consented to stopping that tab and its programs, refusing a Close
   that has a verified process identity (rather than restricting only automatic background reap `only_if_dead`) is an
   avoidable restriction left open by `2026-12-23-delete-session-with-hung-tab.md`. Updating Close (and its `R-KW9AD`
   rule, with dedicated tests) fixes the root cause for live unresponsive tabs, while bundling the
   `unreadable_tab_way_out` / `close_host_tab_under_claim` wording fix with Q5 covers startup placeholders, unverified
   tabs, and Stop reports immediately using `Unavailability::may_pass()`.
4. In `crates/gui/farhelm-gui/src/terminal/set.rs`, a single helper (`main_tab_words`) supplies the main-tab tooltip for
   both the tab strip and the all-tabs menu, and both callers already have `holds_card()` on hand. Passing `holds_card`
   into `main_tab_words` fixes all three session kinds—regular agents, experimental agents, and plain shells—in roughly
   five lines plus tests, honoring `2026-12-24-messages-tell-the-truth.md` in a spot where users actively check whether
   their agent has returned.
5. `unreadable_tab_way_out` in `crates/farhelm-supervisor/src/service/core/host_tabs.rs` appends
   `"(restart it first if it has ended)"` unconditionally, and `close_host_tab_under_claim` already receives
   `entry: &Arc<SessionEntry>`, where `session_restart_offer(entry).can_restart()` (already used in `terminals.rs`)
   tells whether Restart is genuinely offered. Using that check—rather than special-casing plain shells—covers plain
   shells, custom commands, and non-resumable agent sessions alike, omits `"while it's running"` when a non-restartable
   session has already ended, covers Stop reports, and can note using a newer Farhelm build for `UnreadableTag` tabs,
   all inside the same helper as Q3.
6. Both Q6 items directly finish what `tab-closes-ask-and-report` shipped and are already tracked in the review queue
   (`review_feedback_queue/shell-tabs-renumber-when-one-closes.md`,
   `review_feedback_queue/close-question-names-renumbered-tab.md`, and
   `review_feedback_queue/failed-tab-close-names-internal-id.md`). PR 4 (`#6340`) promoted failed-close errors into
   sticky top-of-window banners where users now actually read raw 36-character UUIDs and `"reaped"` jargon (and Stop
   prints the UUID twice), while PR 2 (`#6338`) withdrew close questions when their own tab disappeared but left open
   the twin consent bug—already demonstrated by an existing test—where an earlier tab exiting shifts tab labels under an
   open `"Close Terminal 2?"` question so confirming it ends the shell now labeled `Terminal 1`. Storing a stable
   per-tab number for the session fixes both together (and keeps human tab names in sticky notices from colliding with
   newly shifted live tabs), with withdrawing renumbered close questions as a small interim safeguard if stable
   numbering lands second. The remaining minor leftovers—the disabled **New terminal** tooltip beside a non-restartable
   session's recovery card in `set.rs` (easy to check alongside Q4) and a rare `settle_tab` `NoAnswer` startup-settling
   quirk in `host_tabs.rs`—do not warrant separate follow-ups, and Mac `Cmd+W` behavior beside the recovery card only
   lacks a physical-Mac check with no sign of a fault.

## Where the members differed

- **Q1:** All three agreed from round 1 on keeping the generic connection-lost notice, and differed only on the brief
  under-strip refusal for already-gone tabs. In round 1, A and C chose Option A (keep both changes as landed) while B
  chose Option B (silence already-gone refusals under the tab strip too, citing `2026-12-24-screen-catches-up.md`). In
  round 2, the positions flipped: A and C moved confidently from A to B—C after checking that the under-strip line was
  an accidental holdover cleared by one `operations.forget` call, and A suggesting also removing the stale tab from the
  strip right away on an already-gone reply so a visible tab never answers with silence—while B moved confidently from B
  to A, persuaded by C's round-1 point that an open session outside a host's 500-session listing limit stops getting
  tab-list updates and needs an explanation rather than a silent button while a stale tab stays visible. That
  500-session stale-strip case is the best argument against the majority recommendation. Result: 2–1 tentative for
  Option B.
- **Q2:** All three chose Option C in round 1 (both prevention/reboot recovery and an in-app force-delete override),
  with A and C confident and B unsure whether the override paid for its complexity once prevention and reboot recovery
  land. In round 2, B raised confidence to confident after weighing already-damaged sessions, hosts without boot-id
  detection, shared remote machines that cannot be rebooted, and A's point that
  `hung-exited-chat-session-undeletable.md` needs the same warned-override mechanism anyway (and A adopted C's note
  about the small remaining single-tab limit). The best argument against the override is that if prevention plus reboot
  recovery covers almost every real case and no shared override is built for other wedged states, stopping at Option B
  would be simpler. Result: unanimous confident decision for Option C.
- **Q3 (chair correction on script comparison):** In round 1, B and C chose Option C (bundle the
  temporary-unreachability wording fix with Q5) while A chose `other` (also let Close end an unresponsive tab directly
  whenever Farhelm already knows its verified process identity, using wording C for the remaining unverified cases). In
  round 2, both B and C verified the cleanup code (`adopted_process`, `end_launch_host`, `reap_tab_tree`, and Delete's
  safeguards) and moved confidently from C to `other`, converging on the exact same root-cause fix plus bundled wording
  follow-up. Because the script never treats `other` votes as agreement, it printed
  `no majority (compare the other answers yourself)`; the chair corrected Q3 to `confident` because all three members
  converged with confidence on the same behavior and wording plan, with no avoidable limit that matters. The best
  argument against changing Close's behavior is that temporary unreachability usually clears on its own and changing
  Close reverses a written refusal rule (`R-KW9AD`), so the wording fix can ship immediately if the Close change takes
  longer. Result: unanimous confident decision (chair-corrected from the script's `no majority`).
- **Q4:** Agreed from the start — all three chose Option B with confidence and no limits in round 1, noting the same
  helper serves both the tab strip and the all-tabs menu across regular agent, experimental agent, and plain shell
  sessions. Settled in round 1.
- **Q5:** Agreed from the start — all three chose Option B with confidence in round 1, agreeing to combine it with Q3
  and to check actual session restartability rather than only whether a session is a plain shell. Settled in round 1.
- **Q6:** In round 1, C chose Option A (nothing else beyond Q1–Q5, leaving pre-existing findings to ordinary triage), A
  chose Option B for `failed-tab-close-names-internal-id.md` (raw UUIDs and `"reaped"` jargon now surfaced in sticky
  window notices), and B chose Option B for both that finding and the renumbering consent bug
  (`close-question-names-renumbered-tab.md` and `shell-tabs-renumber-when-one-closes.md`). In round 2, A and C checked
  the renumbering bug and the queued findings and converged confidently with B on pulling those exact two connected
  items into the follow-up work (leaving the minor disabled **New terminal** tooltip to check alongside Q4 and ignoring
  the rare startup-settling quirk). The best argument against pulling them in now is that both predate this plan and
  stable numbering across restarts costs more than the wording pass—which is why withdrawing renumbered close questions
  can land first as a small interim guard. Result: unanimous confident decision for Option B.

## Members' answers

### Q1: A, first answer

#### As the user

I close a shell tab just as the connection drops. A notice says the connection was lost and that anything I did right
before "may or may not have gone through". I look at the strip: if the tab is still there, I close it again. That's
enough for me.

In the other case, the tab ended a moment before I pressed close. A red line may flash under the strip and go when the
tab goes. I'd barely notice.

#### Decision

Keep both changes as they landed. A lost connection gives one honest notice, and a close that came too late may briefly
say so under the strip.

#### Why

The connection notice is true, and it covers everything I did just before. A separate failed-close notice would claim
something the window doesn't know, because the answer never arrived.

I checked the second case. A window notice is never posted for a tab that was already gone. The line under the strip
belongs to the listed tab and disappears with it. Hiding it would mean that pressing close on a visible tab does nothing
and says nothing, which is worse than a short message.

#### What the user would still run into

- **After a lost connection, I'm not told that something the shell started may still run.** This is avoidable: Farhelm
  could remember the result and report it after reconnecting. It's small, because it takes a failed close and a dropped
  connection in the same moment, and Farhelm usually keeps cleaning up by itself.
- **A brief red line for a tab that is already going.** This is avoidable by hiding it, but small and harmless.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I press close on a shell tab whose shell ended a moment ago. A red "Close tab" error appears, then the tab goes. I
wanted the tab gone and it is gone, so why was that an error? If the connection drops instead, the general notice tells
me to check, and that's enough.

#### Decision

Keep the general connection-lost notice. When a close is refused because the tab is already gone, show no error and take
the tab off the strip at once, as after a successful close.

#### Why

I got what I asked for, so a red error is a false alarm. The maintainer already agreed to remove almost the same one: a
red error for a tab that did close.

Members A and C feared that silence would look like a broken button on a strip that is out of date. Removing the tab
answers that. The app already hides a tab once its close is confirmed, so this looks like a few lines.

The connection-lost notice stays because it's true and covers everything I had just done.

#### What the user would still run into

- **After a lost connection, I'm not told specifically that something the shell started may still run.** This is
  avoidable by keeping the result and reporting it after reconnecting. It's small, because it takes a failed close and a
  dropped connection at the same moment, and Farhelm usually keeps cleaning up by itself.

#### Doubts

The same "not found" answer also comes when the session or its host is gone. The whole session is then leaving the list,
so hiding the tab should be harmless, but I haven't tested it.

#### What changed

I moved from A to B. B's precedent fits better than I had allowed. My objection was to silence on a visible tab, and
removing the tab avoids it.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I close a shell tab just as its last command finishes. The tab disappears, but a red error flashes up saying it couldn't
be closed. I'd wonder whether I'd left something running.

If I lose my connection while closing a tab, I'd want to know whether the close went through. A warning that my last
actions might not have gone through would tell me to check when I reconnect.

#### Decision

Keep the usual connection-lost warning. Suppress the close refusal when the tab, session or host is already gone,
including under the tab strip.

#### Why

A lost reply doesn't establish that the close failed. Farhelm can finish an accepted close after the connection breaks.
The existing warning explicitly says recent actions may or may not have gone through.

An already-gone refusal is different. Farhelm knows the close didn't start, and there's no unfinished cleanup from that
attempt to report. The maintainer also agreed to fix temporary false alarms in `2026-12-24-screen-catches-up.md`,
specifically including a red error for a tab that closed successfully.

The window notice already distinguishes these refusals. Apply the same distinction to the line under the strip.

#### What the user would still run into

After a disconnect, a missing tab doesn't prove every background program ended. The missing answer makes certainty
impossible at that point. Farhelm could name the interrupted close separately, but that would require retaining pending
actions across connection resets. The existing warning covers the uncertainty, and the break has to coincide with the
close.

Removing a host still leaves its programs running, as removing a host normally does.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I close a shell just as it finishes. A red message flashes up and disappears with the tab. I'd briefly wonder whether
something went wrong.

But if the tab stays on screen after I press Close, I'd want an explanation. Otherwise I'd keep pressing it, wondering
whether the button works.

If the connection breaks during a close, the existing warning tells me that my last action might not have gone through.

#### Decision

Accept both changes as landed. Keep the generic connection-lost warning and allow an already-gone refusal under the
strip while the tab remains visible. Neither needs a separate window notice.

#### Why

Farhelm can complete an accepted close after losing the connection. Reporting failure would be misleading.

The refusal under the strip serves a purpose when the display is stale. An open session can fall outside its host's
500-session listing limit, leaving Farhelm without an updated tab list. Suppressing the refusal could leave a visible,
apparently functional Close button that does nothing indefinitely.

#### What the user would still run into

A brief red message can appear for a tab that's already disappearing. Suppressing it is easy, but doing so without
losing useful feedback would require distinguishing a delayed update from one that might never arrive. The message
disappears with the tab.

A disconnect can conceal a cleanup failure. Retaining individual results across reconnects would address that, but it
requires both events to coincide, and Farhelm ordinarily retries cleanup.

#### Doubts

None.

#### What changed

C's example of a session missing from a capped listing changed my mind. The earlier decision about false alarms still
matters, but a refusal explaining an apparently ineffective click is useful while the tab remains visible.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

If my connection drops right as I click Close on a shell tab, Farhelm already tells me the connection was lost. When it
reconnects, I look at the tab strip to see whether the tab is still there. I would not expect a separate warning just
for that close when every other action works the same way.

If I click Close on a tab whose shell just exited or that another window already closed, I mostly care that it
disappears without leaving a sticky notification I have to dismiss. A brief line under the strip that vanishes with the
tab is barely noticeable, and if the tab strip has not refreshed yet, seeing "already closed" explains why the tab is
still sitting there.

#### Decision

Accept both rule changes as landed. Keep dropped-connection handling uniform across actions, and allow the brief
under-the-strip refusal while an already-gone tab is still listed without posting a window notice.

#### Why

A dropped connection leaves the outcome genuinely unknown; a per-action notice could only repeat what the generic
connection-lost notice already says, breaking uniformity (`R-2N7QS`) and prior precedent
(`2026-12-24-no-silent-failures.md`). If the tab actually ended with unconfirmed cleanup, the supervisor hides it and
retries automatically anyway.

Silencing 404s under the strip is a one-line `operations.forget` call in `terminal/set.rs`, so cost is not the blocker.
The real tradeoff is that a 404 only appears under the strip when the reply beats the list update—a brief, self-clearing
blip—or when the strip has no live row (such as a capped session), where silence would look like a broken button.
Keeping no window notice avoids lingering noise.

#### What the user would still run into

- After a lost connection during a close, you only see the generic connection-lost notice and must check the strip once
  reconnected. This is necessary because the reply never arrived.
- In a tight race where an already-gone reply beats the tab list update, a red "Close tab: ..." line can flash under the
  strip for a moment before vanishing with the tab. Removing it takes one `operations.forget` call, at the cost of
  silence on a stale strip; it is small because it clears itself and leaves no window notice.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

If my connection drops right as I click Close on a shell tab, Farhelm already tells me the connection was lost and that
recent actions may or may not have gone through. When it reconnects, I look at the tab strip to see whether the tab is
still there.

If I click Close on a tab whose shell just exited or that another window already closed, I wanted that tab gone, and it
is gone. Seeing a red error flash under the tab strip claiming the close failed—even briefly—makes me wonder if
something broke or stayed running.

#### Decision

Accept the connection-lost rule as landed, and plan a small follow-up to silence already-gone tab close refusals under
the tab strip as originally approved, so they produce neither a window notice nor a brief red error line.

#### Why

A dropped connection leaves the outcome genuinely unknown, so the generic connection-lost notice (`R-2N7QS`) is honest
and uniform across actions.

By contrast, an already-gone (404) reply means the tab, session, or host is already gone and no cleanup was left
unconfirmed. Checking `terminal/set.rs` shows the under-strip line remained only because `operations.settle` stores
every refusal by default and an older unit test happened to mock a failure with status 404. Clearing it takes one
`operations.forget` call in the existing 404 branch, matches the originally approved rule text, and honors
`2026-12-24-screen-catches-up.md` against false-alarm red errors for already-closed tabs.

#### What the user would still run into

- After a lost connection during a close, you only see the generic connection-lost notice until reconnection. This is
  necessary because the reply never arrived.
- If a session was capped out of the list so its strip never refreshes, closing an already-gone tab clears without a
  message while the stale tab stays listed. Treating 404 like a confirmed close would avoid that; it is small because an
  open capped session whose tab vanishes elsewhere is rare.

#### Doubts

None.

#### What changed

Changed from A to B. Member B's citation of `2026-12-24-screen-catches-up.md` and checking how `operations.settle`
stores 404s convinced me that keeping the red flash was an accidental holdover rather than a good tradeoff; silencing it
is a one-line fix that restores the approved promise.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

My laptop dies right after I open a shell tab. When it's back, that session can't be closed or deleted. Farhelm explains
the problem clearly, names a file deep in its own folders, and still refuses. Rebooting doesn't help. I'd be annoyed
every time I saw that row, and I'd hesitate to delete an internal file by hand, especially on a remote machine.

#### Decision

Do both. A power loss should no longer cause this, and a reboot should clear it. If a record is damaged anyway, Delete
warns that a shell it can't find may keep running, and goes ahead if I agree.

#### Why

Prevention comes first and matters most. These records aren't flushed to disk today, and nothing they name can still run
after a reboot. The queued finding already describes that fix.

Prevention alone still leaves a session that refuses me after I've been told the risk. The maintainer called exactly
that infuriating. The fear of losing track of a shell is also weaker than it sounds: a tab's processes carry its session
and tab marks, and its terminal process says which tab it serves. Delete can look for those and end them without the
damaged file.

The recovery shouldn't be built only for this case. The queued finding `hung-exited-chat-session-undeletable.md` needs
the same "ask once more, then delete" step, so one mechanism should serve both. Prevention shouldn't wait for it.

#### What the user would still run into

- **A shell might survive such a Delete if Farhelm can't find it.** This is necessary, because the record that
  identified it is unreadable. The warning says so.

#### Doubts

Once prevention lands, damage should be very rare, so someone could reasonably stop there. That a power loss really
leaves a damaged file is likely, but nobody has tested it.

Option: C Confidence: confident Limits: necessary

### Q2: A, final answer

#### As the user

Power fails right after I open a shell tab. Later, Farhelm names a damaged internal file and refuses to delete the
session. I understand the risk and I want the session gone. I don't want to dig through internal folders on a remote
machine, or reboot it while other agents are working there.

#### Decision

Do both. Prevent the damage, let a reboot clear it, and let me delete the session anyway after a warning that a shell
may keep running.

#### Why

Prevention and reboot recovery fix the only likely cause, so they should come first.

B asks whether the override is still worth it after that. For damaged records alone, it would be a close call. But
another queued finding, `hung-exited-chat-session-undeletable.md`, needs the same step: say what Farhelm can't confirm,
ask once more, then delete. Built once for both, the extra cost for damaged records should be modest.

Without it, the remaining advice is to reboot a shared machine or remove an internal file by hand. The maintainer
objected to exactly that kind of refusal after a clear warning.

The override must not guess. It ends what Farhelm can identify, drops the damaged record, and says what may be left.

#### What the user would still run into

- **A shell that Farhelm can't find may keep running.** This is necessary, because the record that identified it is
  unreadable.
- **I can't remove only the damaged tab and keep the session.** This is avoidable by offering the same override on the
  tab. It's small, because damage should be very rare after prevention, and the dead tab doesn't stop the agent.

#### Doubts

Nobody has tested that a power loss really damages the file. If the shared step is never built for the other finding, B
becomes a reasonable choice.

#### What changed

My decision is the same. B's doubt made me tie the override more firmly to the shared step. C pointed out the single-tab
limit, which I had missed.

Option: C Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

My computer loses power just after I open a shell. When I come back, Farhelm shows an unusable tab. I can't close it,
and I can't delete the session either. Rebooting again doesn't help.

Being told which internal file is damaged explains the problem, but I'd be reluctant to remove it myself, particularly
on a remote machine where other sessions are still working.

#### Decision

Prevent this damage and automatically disregard records known to predate a host reboot. For remaining damaged records,
offer an explicit way to delete the session after warning that Farhelm may leave a shell and its programs running.

#### Why

A reboot already ended the old processes. There is no reason to leave those sessions stuck. The launch records for
terminals, shell tabs and directly integrated agents all use publication without a disk flush. Fix that shared cause
while preserving protection against overwriting an existing record.

Prevention alone leaves users with existing damage dependent on another reboot or manual repair. Rebooting a shared
remote machine is a particularly unreasonable recovery step.

The maintainer's decision about hung tabs supports honoring informed consent. Keep ordinary Delete safe. The exceptional
choice should allow abandoning the damaged record, never guessing which unidentified process to kill. It should preserve
the usual protections for everything else in the session.

#### What the user would still run into

If Farhelm cannot establish that the host rebooted or identify the shell, it cannot guarantee cleanup. Someone choosing
the override could need to stop a surviving program separately. That risk must be explicit.

#### Doubts

The power-loss mechanism is plausible but unverified. If reliable reboot recovery covers every realistic source of
damage on a healthy filesystem, the exceptional deletion path may cost more than it buys.

Option: C Confidence: unsure Limits: necessary

### Q2: B, final answer

#### As the user

After a power failure, I find a session that Farhelm refuses to delete. I install an update that prevents this problem
in future, but the broken session is still there. Rebooting a remote machine would interrupt other work, and I'm
reluctant to remove files from Farhelm's own directories.

I'd want a way to remove the session after understanding what Farhelm might leave running.

#### Decision

Prevent damage to saved records and disregard records proven to predate a reboot. Also offer an explicitly warned Delete
when a damaged record still prevents ordinary deletion.

#### Why

Prevention doesn't rescue everyone already affected. An older Farhelm may have recorded the reboot before the fix
arrived. Some hosts supply no usable boot identifier. In either case, another restart of Farhelm provides no new
evidence.

A's related finding, `hung-exited-chat-session-undeletable.md`, makes a shared way to ask for additional consent
worthwhile. The underlying actions differ. A hung process Farhelm can identify can be ended. A damaged record may leave
no reliable identification.

The override should clean up everything Farhelm can safely identify, preserve unrelated safeguards and explicitly
distinguish abandoning an unidentified process from successfully stopping it.

#### What the user would still run into

An unidentified shell could survive deletion. Without trustworthy evidence of its identity, Farhelm cannot safely
guarantee otherwise.

A damaged tab alone could still require abandoning the session to remove it immediately. A separate option to forget
just that tab would address this. Once durable writes and reboot recovery are in place, this should chiefly affect
existing damage or unusual compatibility failures.

#### Doubts

None about providing recovery. The suspected power-loss mechanism remains untested.

#### What changed

The existing-damage case and the other blocked Delete cases convinced me the recovery work pays for itself. I would
share the confirmation mechanism while keeping the distinct risks explicit.

Option: C Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

My laptop loses power right after I open a session or a shell tab. I reboot, open Farhelm, and try to close the tab or
delete the broken session. Farhelm names an internal file on disk and refuses both—permanently, even after a reboot when
nothing from before the crash can still be running. Telling me to go delete an internal file by hand just to get rid of
a dead session is infuriating. Even if a record somehow gets damaged without a reboot, once Farhelm warns me that an
untracked shell might stay running, I should be able to delete the session anyway and get unstuck.

#### Decision

Plan a follow-up that both prevents the problem and provides an in-app way out: flush saved terminal records safely
before starting processes, ignore pre-reboot records after a reboot, and offer an explicit in-app force-delete override
after warning the user that an untracked process may remain running.

#### Why

Flushing both tab and agent records (`host_tabs.rs` and `host_launch.rs` currently use non-flushing
`write_private_file`) and discarding pre-reboot records when startup detects a boot change fixes the root cause for
power losses—no pre-reboot process can survive a reboot.

Prevention alone still leaves users wedged after a same-boot downgrade to an older build, a host without boot-id
detection, or mid-boot corruption. Letting the user override Delete after an explicit warning does not risk killing the
wrong process: Farhelm simply unlinks the unreadable record, runs its normal cleanup for everything it can identify, and
removes the session—matching what manual deletion already does, without forcing users into internal directories. This
follows the maintainer's ruling in `2026-12-23-delete-session-with-hung-tab.md`.

#### What the user would still run into

- If you force-delete a session whose record became unreadable within the same boot, a shell behind that record may keep
  running untracked. This is necessary because the file naming its socket cannot be read, though session-level cleanup
  still catches marked processes.
- You still cannot force-close only the single damaged tab while keeping the rest of the session. Adding a single-tab
  force-close would remove that; it is small once power-loss corruption is fixed and session force-delete unsticks the
  user.

#### Doubts

Force-delete adds a new override path to Delete, so it is worth checking whether it can share a pattern with other
`R-1P2ZG` undeletable states rather than being a one-off.

Option: C Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

My machine loses power right after I open a session or shell tab. After rebooting, Farhelm names an internal file on
disk and permanently refuses to close the tab or delete the session—even though nothing from before the reboot can still
be running. Rebooting again does not help, and on a shared remote host rebooting or hand-deleting internal files is
unreasonable. Once Farhelm warns me clearly that an untracked shell might survive, I should be able to force-delete the
session in-app and get unstuck.

#### Decision

Plan a follow-up that does both: ship prevention first (flush saved terminal records safely before starting processes
and ignore pre-reboot records after a reboot), and add an explicit in-app force-delete override after a clear warning
that an untracked shell may remain running, shared with other wedged-session states.

#### Why

Flushing launch records (in `host_tabs.rs`, `host_launch.rs`, and direct agents) and clearing pre-reboot records when
startup detects a boot change fixes the main root cause and should land without waiting for UI override work.

Prevention alone still leaves users stuck after a same-boot downgrade to an older release (which cannot decode newer
record formats), on hosts without boot-id detection, or on remote machines that cannot be rebooted. Member B's concern
about complexity for a rare case is answered by Member A's pointer to `hung-exited-chat-session-undeletable.md`: several
other `R-1P2ZG` wedged states need the exact same "warn clearly, ask once more, then override Delete" flow, so one
shared mechanism serves them all. During that override, Delete can still clean up processes it identifies via
session/tab markers and scopes before removing the unreadable record—without ever guessing an unverified PID.

#### What the user would still run into

- If you force-delete a session with a mid-boot damaged record, a shell that detached or lost its markers could survive
  untracked. This is necessary because the file naming its socket cannot be read, and the warning makes that explicit.
- You still cannot force-close only the single damaged tab while keeping the session running. Adding a tab-level
  force-close would remove that; it is small once prevention, reboot recovery, and session force-delete exist.

#### Doubts

None.

#### What changed

Held Option C with confidence. Member A's point that `hung-exited-chat-session-undeletable.md` needs the same override
mechanism answers Member B's complexity doubt, and prevention should ship first without waiting for the override.

Option: C Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

My machine is overloaded and a side shell stops responding. I close it and confirm that its shell and programs should
stop. Farhelm refuses and suggests deleting the session, where my agent is halfway through its work. I only wanted the
side shell gone. At the least I'd want to hear "try again in a minute". Really, I'd want the close to work.

#### Decision

Closing an unresponsive tab should end it whenever Farhelm knows which process belongs to it. Where it doesn't know, the
message says whether waiting can help. It mentions deleting the session last, and says that this ends the agent too.

#### Why

I've already agreed to stop whatever runs in the tab, so not knowing whether the shell is still running is no reason to
refuse. The maintainer accepted that argument for Delete on 2026-12-23. That decision left closing a single tab open
because nobody had asked about it.

Farhelm can already do this. Delete ends such a tab's process, and a second close after a failed one goes ahead even
when the tab can't be read. It looks like a modest extension, not new machinery.

The wording fix in C is still needed for the remaining cases, and it shouldn't wait if the close takes longer. Farhelm
already distinguishes problems that can pass from lasting ones.

#### What the user would still run into

- **Close still refuses when Farhelm can't tell which process is the tab's.** This is necessary, because it could end
  the wrong program.

#### Doubts

I read the code but ran nothing. On a Mac, a program that detached itself from the shell might survive, as it can today
when Delete ends a hung tab. If the maintainer wants only a message change, C is right.

Option: other Confidence: confident Limits: necessary

### Q3: A, final answer

#### As the user

A side shell hangs while my agent works. I press close and confirm that its shell and programs should stop. If Farhelm
says "try again in a minute", that's better than "delete the session". But if the tab never recovers, I'm still choosing
between a dead tab and my working agent.

#### Decision

Closing an unresponsive tab should end it whenever Farhelm knows which process belongs to it. In the remaining cases,
use C's message: Farhelm keeps trying, so try again in a moment. Deleting the session comes last, with a warning that it
ends the agent too.

#### Why

C's wording is right and should be done now. Alone, it leaves people with a lasting hang where they are today.

The reason for refusing is that Farhelm can't tell whether the shell is still running. I've just agreed to end it either
way. The maintainer accepted that argument for Delete, and Delete already ends such a tab's process safely. A repeated
close after a failed one also goes ahead on an unreadable tab.

B warns against acting later on an old request, because I may have gone back to typing. I agree, but this acts
immediately on my click, with nothing queued.

#### What the user would still run into

- **Close still refuses when Farhelm can't tell which process is the tab's.** This is necessary, because it could end
  the wrong program.

#### Doubts

I read the code but ran nothing. This reverses a written rule that such a close is refused, so it needs its own tests.
The wording fix shouldn't wait for it.

#### What changed

Nothing in my decision. The best argument against it is that contact usually returns by itself. That makes the problem
uncommon, but C's answer itself accepts that a permanently hung tab costs the whole session. Farhelm can already avoid
that.

Option: other Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

I'm running an agent and a build in a side shell. The machine is overloaded, and when I try to close the shell, Farhelm
suggests deleting the session. I'd assume that's the only way to get rid of the tab. I might interrupt hours of agent
work unnecessarily.

I'd much rather wait a little if Farhelm is already trying to reconnect.

#### Decision

Combine this with Q5. For temporary problems, say that Farhelm keeps trying to reconnect and that I should try closing
the tab again in a moment. Reserve advice about deleting the session for cases where it could actually help, and explain
what else it ends.

#### Why

The least disruptive next step belongs first. A separate Delete confirmation doesn't make destructive advice good
advice.

Farhelm already distinguishes connection problems that can clear from ones that won't clear on their own. It uses that
distinction when someone tries to view the terminal. Use it for Close as well, including when Farhelm doesn't know
enough about the shell to recommend Delete.

Stop also reports failed tab closes through this same path. It should give the same useful advice.

#### What the user would still run into

Reconnecting can take longer than a minute or never succeed. A minute is the usual upper interval between attempts, not
a recovery deadline.

The user still has to close the tab again. That's desirable because they may have resumed working in the shell by the
time contact returns. Automatically acting on an earlier refusal could destroy that work.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

A build has overloaded my machine and one shell stops responding. I press Close and confirm that I want its programs
stopped. My agent and two other shells are doing useful work.

If Farhelm can safely end that one shell, I'd expect it to do so. Waiting for it to become responsive just so I can end
it seems unnecessary.

#### Decision

Let Close end an unresponsive tab when Farhelm can safely identify its process and clean up that tab alone. Otherwise
apply the wording fix alongside Q5, explaining whether waiting can help and reserving session deletion for an applicable
last resort.

#### Why

The user has already authorized ending that shell. The maintainer accepted the same reasoning for Delete in the December
23 hung-tab decision, which explicitly left individual Close open for consideration.

Delete already retains the identity of a previously connected terminal process and checks the shell's original process
identity before cleanup. Close can use those protections.

This requires more than removing the refusal. The first cleanup step currently refuses an unreadable terminal too. Use
Delete's verified process checks there, while keeping cleanup confined to the selected tab. A process merely answering
at the same address is insufficient evidence.

#### What the user would still run into

If Farhelm cannot establish which process belongs to the tab, Close must refuse. Ending an unrelated program would be
worse.

Where reconnection is possible, the user must try Close again. A refused close shouldn't unexpectedly kill a shell
they've resumed using.

#### Doubts

None about the direction. The wording correction should proceed independently if changing Close takes longer.

#### What changed

A persuaded me that waiting is an unnecessary restriction when Farhelm already has trustworthy process identities. I
checked the cleanup paths and found the relevant safeguards can be reused.

Option: other Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

My machine is momentarily bogged down by a heavy build. I try to close an extra shell tab while my agent is deep into a
task. Farhelm cannot reach that tab for a few seconds, refuses the close, and tells me that deleting the session may end
it—without mentioning that Farhelm is already reconnecting and that waiting a minute usually fixes it. If I take Farhelm
at its word, I wipe out my whole working agent just to close a side shell. Worse, if I click into that tab, the pane
itself says Farhelm keeps trying, directly contradicting the red error right above it.

#### Decision

Combine this with Q5 into one small follow-up for unreachable-tab close refusals: when the loss of contact is temporary,
tell the user that Farhelm keeps trying to reconnect and advise waiting a moment before trying to close it again,
reserving session-delete advice for lasting failures (or clearly as a last resort that also ends the agent) and never
suggesting actions the session lacks.

#### Why

A message that pushes users toward destroying a live agent when waiting 30 seconds would solve the problem violates
reliability, safe defaults, and `2026-12-24-messages-tell-the-truth.md`.

Both Q3 and Q5 live in the same ~30-line helper (`unreadable_tab_way_out` and its caller `close_host_tab_under_claim` in
`host_tabs.rs`), and `Unavailability::may_pass()` already distinguishes temporary failures from lasting ones—the attach
refusal in `handlers.rs` already uses it. Combining them avoids editing and reviewing the same message twice.

#### What the user would still run into

- After waiting for the tab to reconnect, you have to click Close again, with no alert when contact returns. Not
  auto-closing a live shell is necessary so Farhelm does not kill a tab you went back to typing in; having no
  "reconnected" cue is avoidable by surfacing recovery status, and small since retrying after a moment is easy.
- If a tab stays permanently unreachable, deleting the whole session is still required to end it from the app. Adding
  single-tab force-close would avoid that; it is small here because temporary unreachability usually recovers on its
  own.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

My machine is overloaded and a side shell tab stops responding while my agent is deep in a task. I click Close on that
tab and confirm that its shell and programs should stop. Instead of closing it, Farhelm refuses and suggests deleting
the whole session—ending my working agent just to remove a side shell. If Farhelm already knows which terminal belongs
to that tab, it should just close it. Only when it genuinely cannot identify the tab should it refuse, telling me first
to wait a moment if it is still reconnecting, and suggesting Delete only as a last resort while noting it ends the agent
too.

#### Decision

Let a user's Close end an unresponsive tab directly whenever Farhelm already holds the tab's verified process identity.
For the remaining cases where Farhelm cannot identify the process, combine this with Q5 in one wording follow-up: advise
waiting a moment and retrying when the problem can pass, reserve session-delete advice for lasting failures while noting
it ends the agent too, and never suggest actions the session lacks.

#### Why

Checking `host_tabs.rs` and `host_launch.rs` confirms Member A's analysis: when a live tab loses contact,
`tab.host.adopted_process()` still holds the verified host process identity, and `end_launch_host` plus marker/scope
sweeps already terminate it safely—the same mechanism Delete uses under `UnreadTabs::EndAdopted` and Close already uses
on retry (`end_failed`). The user has already consented to stopping the tab and everything inside it; only the automatic
background reap (`only_if_dead`) needs proof that the shell exited first.

Fixing Close addresses the root cause instead of merely polishing an avoidable refusal. Keeping the wording fix (bundled
with Q5) still covers startup placeholders and other unverified cases, as well as Stop's tab-close report, using
`Unavailability::may_pass()` just as attach refusals do.

#### What the user would still run into

- When Farhelm has no verified process identity for the tab (such as a tab that never answered after a supervisor
  restart), Close must still refuse so it never signals an unrelated program. This is necessary.
- On macOS (without Linux scopes), closing an unresponsive tab cannot query its hung terminal for the live shell PID, so
  a program that detached and scrubbed its markers could survive. This is necessary and matches Delete's existing
  boundary (`R-SQN98`).

#### Doubts

Changing Close's refusal behavior requires updating `R-KW9AD`; if the maintainer wants only a wording change first, the
wording part can land immediately without waiting.

#### What changed

Changed from C to `other` (agreeing with Member A). Verifying `end_launch_host` and `reap_tab_tree` in the code
confirmed that Farhelm already has the verified-process teardown machinery, making a wording-only fix settle for an
avoidable refusal.

Option: other Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

My agent's terminal is gone and I'm working in a shell tab. I hover over **Agent** to see what's there and read "Show
the session's agent terminal". I click and get a card saying that terminal is missing. I'd shrug, but for a second I'd
have thought the agent was back.

#### Decision

Fix the hover text. While the recovery card stands there, it should say that the tab shows what happened and how to
continue.

#### Why

It's a false statement in a place where I'm already trying to work out what went wrong. The maintainer chose to fix all
such messages, including minor ones. This plan introduced the mismatch, and Farhelm already knows when the card is
there, so the fix is a few lines.

Two details for whoever does it:

- The same words appear in the list of all tabs, so both places should change.
- Sessions in Farhelm's own agent view and plain shell sessions have their own versions of this text, which would be
  wrong in the same way.

The new text shouldn't promise Restart, since the card sometimes offers only Replace. It can go into the same small
wording follow-up as Q3, Q5 and Q6.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

My agent has disappeared, but I'm still working in a shell tab. I hover over Agent and Farhelm offers to show me the
agent terminal. I'd briefly think it had come back. Clicking reveals the recovery options instead.

It's a small disappointment, and the click itself is harmless. I'd still prefer the help to tell me what's actually
there.

#### Decision

Change the tooltip to describe the recovery options while they're showing. Do this in the tab strip and the list of all
tabs, including for shell sessions and experimental agents.

#### Why

The distinction is useful precisely when I'm working in another tab and can't see the recovery card. The help can tell
me whether my agent is available again without interrupting what I'm doing.

Both places already get their wording from the same function. The app also already knows when the recovery card occupies
the main tab. This is a small change with no new behavior to maintain.

The maintainer agreed to correct misleading hints even when their immediate consequences are minor.

#### What the user would still run into

None. The main tab can keep its familiar name, and the ordinary help should return when the terminal or agent view
returns.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: C, first answer

#### As the user

My agent's terminal was lost, while my shell tabs stayed open. I am working in a shell tab and hover over the **Agent**
tab—maybe checking whether the agent is back or what clicking it will show. The tooltip says "Show the session's agent
terminal," even though no agent terminal exists and clicking it opens the recovery card instead. It is a small slip, but
inaccurate labels make me trust the interface less.

#### Decision

Fix the hover tooltip in a small follow-up (with a wording review) so that whenever the recovery card stands in the main
tab's place, hovering that tab describes the recovery view rather than a missing terminal.

#### Why

This directly matches the maintainer's ruling in `2026-12-24-messages-tell-the-truth.md` to fix even small untrue labels
and hints.

In `crates/gui/farhelm-gui/src/terminal/set.rs`, a single helper (`main_tab_words`) supplies the tooltip for both the
tab strip and the all-tabs menu, and both callers already have `holds_card()` right at hand. Passing `holds_card` into
`main_tab_words` fixes all three session kinds that currently lie when the recovery card is shown—regular agents ("agent
terminal"), experimental agents ("agent view (experimental)"), and plain shells ("session's shell")—in roughly five
lines of code plus a test.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q5: A, first answer

#### As the user

I have a plain shell session whose main shell has ended, and an extra tab that hangs. I try to close the tab and I'm
told to restart the session first. There is no Restart. I look through the menus, find nothing, and conclude that I'm
missing something or that Farhelm is broken.

#### Decision

Mention restarting only when this session can be restarted. Otherwise say what does work, or say plainly that nothing in
the app can end the tab until it responds. Do it together with Q3.

#### Why

Advice I can't follow is worse than none, because I spend time looking for a button that doesn't exist. The maintainer
has already decided that such advice gets corrected.

It affects more than plain shells. Restart is offered only when Farhelm can resume the agent's conversation, so custom
commands and agents that ended before reporting a conversation get the same impossible advice. Checking for "plain
shell" would therefore be the wrong fix. The message should depend on whether this session offers Restart, which Farhelm
already knows.

Removing the words alone would leave some people with no way out: the session has ended, can't restart, and its Delete
refuses because of the hung tab. My answer to Q3 fixes that, because closing the tab would work and the session could
then be deleted.

#### What the user would still run into

- **With Q3 done, I'm stuck only when Farhelm can't tell which process is the tab's.** This is necessary, because it
  could end the wrong program. If Q3 becomes only a wording change, the dead end above stays, and it would be avoidable.

#### Doubts

None about the wording.

Option: B Confidence: confident Limits: necessary

### Q5: B, first answer

#### As the user

I have a plain shell session whose main shell has finished. A remaining tab won't close. Farhelm tells me to restart the
session first, so I look through the menus and recovery options for Restart. It isn't there.

I'd want to know whether there's a way to finish cleaning up this session, especially if following the advice means
launching another program just to delete it.

#### Decision

Only suggest Restart when the session actually offers it and restarting could make Delete work. Otherwise explain the
applicable recovery options or say plainly why Farhelm can't currently remove the tab.

#### Why

The advice is less universal than the brief suggests. A tab whose process Farhelm still knows can often be ended by a
confirmed Delete even after the agent has finished. The running-session workaround matters for some tabs Farhelm
couldn't reconnect to after its own restart.

The app already determines whether Restart is offered. Use that decision when presenting the advice, including after
Stop. Checking only whether the session is a shell would miss other sessions without a usable Restart.

For a tab from a newer Farhelm, using a version that understands it is also worth suggesting when that is the known
cause.

#### What the user would still run into

An ended, non-restartable session can remain stuck if Farhelm cannot establish which process belongs to the tab.
Avoiding an unsafe guess is necessary. Leaving the user with no way to abandon that tab is avoidable. I would extend
Q2's explicitly warned recovery choice to this case too.

#### Doubts

None about correcting the advice. The wider recovery choice shares Q2's tradeoff.

Option: B Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

I am using a plain shell session, or an agent session that cannot be restarted. A tab stops answering, I try to close
it, and Farhelm tells me to delete the session while it is running—adding "(restart it first if it has ended)." I look
for a Restart button that does not exist. Worse, if my session has already ended (for instance, right after I stopped
it), even telling me to delete it "while it's running" is impossible to follow.

#### Decision

Fix this in the same small wording follow-up as Q3 so unreachable-tab refusals only mention restarting when the session
actually supports Restart, and do not advise deleting the session "while it's running" if a non-restartable session has
already ended.

#### Why

Wrong recovery instructions turn an error into a dead end, and `2026-12-24-messages-tell-the-truth.md` requires advice
to be actionable in the situation shown.

`close_host_tab_under_claim` in `host_tabs.rs` already receives `entry: &Arc<SessionEntry>`, and the supervisor already
computes whether a session can restart via `session_restart_offer(entry).can_restart()` (used in `terminals.rs` for
missing-terminal messages). That covers not only plain shell sessions, but also uncaptured or non-resumable agent
sessions. Checking both restartability and whether the session is currently running ensures we omit "(restart it first
if it has ended)" when Restart is absent, and omit the impossible "while it's running" advice altogether when a
non-restartable session has already ended.

#### What the user would still run into

- If a non-restartable session has already ended and has a tab whose host never answers after a Farhelm restart (or
  carries a newer release's tag), the message will now be honest, but the session still cannot be deleted from inside
  the app until the host process ends or the tab answers. Extending Delete's override to cover un-adopted known-peer
  tabs once the user confirms would remove this; it is small because it requires a supervisor restart, a permanently
  non-answering or newer-build tab, and an already-ended non-restartable session at the same time.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I close a tab and it disappears. Then a notice appears: "Problem closing a terminal tab in my session: terminal tab", a
long code, "'s terminal has ended but survivors of its shell could not be confirmed reaped". It stays until I dismiss
it. I don't know which tab it means, what "reaped" means, or whether I need to do something. In fact I don't, because
Farhelm keeps trying by itself.

#### Decision

One more thing needs a follow-up: the text of failed closes. It should name the tab as I saw it, use plain words, and
say whether Farhelm keeps trying or I should close the tab again.

#### Why

This plan's main promise was that a failed close tells me about it. It now does, in a notice that stays on screen, but
the words are still the internal ones. Before this plan, few people saw them in the usual failure, because they vanished
with the tab.

The queued finding `failed-tab-close-names-internal-id.md` already covers this and says that this plan didn't fix it.
Nothing new needs to be filed. It should be done together with Q3, Q4 and Q5, because they change neighboring messages
and need one wording review.

I found nothing else that needs work. The other leftovers in the report are rare or already queued.

#### What the user would still run into

- **The notice stays after Farhelm has finished cleaning up.** This is avoidable by withdrawing it on success. It's
  small if the text says that Farhelm keeps trying, since I can dismiss it and move on.

#### Doubts

Nothing was tried on a real Mac or with a real screen reader. A quick Mac check of Cmd+W beside the recovery card would
be sensible, but I see no sign of a fault.

Option: B Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I'm asked "Close Terminal 2?". Before I answer, Terminal 1 finishes and the tabs renumber. The question still says
Terminal 2, but confirming it ends the shell now called Terminal 1.

More often, I leave a database console in Terminal 3 and later find it's called Terminal 2. And when a close fails, the
notice names a long code I've never seen.

#### Decision

Follow up on both. A tab keeps its number for as long as it's open. Close questions and failure messages use that name,
in plain words, and say whether Farhelm keeps trying or I should close the tab again.

#### Why

The names are the shared cause. A question or a lasting notice that says "Terminal 2" is only reliable if Terminal 2
stays the same tab.

This plan touched both places. It made close questions go away with their own tab but not when their name moves to
another one, and it put the failure text into a notice that stays on screen. Ending the wrong shell can lose work, so I
wouldn't leave this at the back of a long queue.

Until numbers are stable, a question whose tab gets a new number should simply close. That looks small and can go first.

All three findings are already queued, so this is about doing them together and soon. The **New terminal** help that C
noticed can be corrected along with Q4.

#### What the user would still run into

- **Gaps in the numbering after a tab closes.** This is necessary if names are to stay the same.
- **A failure notice stays after Farhelm has finished cleaning up.** This is avoidable by withdrawing it on success.
  It's small, because the text will say that Farhelm keeps trying, and I can dismiss it.

#### Doubts

Stable numbers have to survive restarts, so they cost more than the other two parts. If that's too much now, closing the
outdated question matters most.

#### What changed

B found the renumbering problem, which I had missed. I checked it: an existing test shows the question keeping its old
name and then closing the renumbered tab. C is right that these findings are older than this plan, but the risk of
ending the wrong shell justifies moving them up.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I have three shell tabs. I ask to close Terminal 2. Before I answer, Terminal 1 finishes and disappears. The question
still says “Close Terminal 2?” but confirming it ends the shell now labelled Terminal 1. The one currently labelled
Terminal 2 keeps running.

If a close fails instead, I might get a warning naming a long identifier I've never seen. With several shells, I can't
tell which one needs attention.

#### Decision

Follow up on both problems. Keep each tab's number stable for its lifetime, use that familiar name in close questions
and failure reports, and say whether Farhelm will retry cleanup or I need to try closing again.

#### Why

The first problem can cost someone their work. The landed change dismisses a question when its target disappears, but an
earlier tab disappearing can still make the question name another live shell. An existing test explicitly demonstrates
this. It conflicts with the promise that destructive consent covers what the question says when answered.

Stable names address both problems. Until they are available, withdraw a question whose displayed name has become
misleading. Never transfer it to the shell that inherited the number.

The existing queue already covers this work in `close-question-names-renumbered-tab.md`,
`shell-tabs-renumber-when-one-closes.md` and `failed-tab-close-names-internal-id.md`. Prioritize those together. Include
the new window notices and Stop's report.

#### What the user would still run into

Closing Terminal 1 could leave Terminal 2 and Terminal 3 with a gap in the numbering. That's a small price for keeping
names recognizable. Consecutive numbering would require renaming surviving tabs.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

I ask to close Terminal 2. Terminal 1 finishes while I'm reading the question. The tabs renumber, and confirming “Close
Terminal 2?” now ends the shell labelled Terminal 1.

Another time, a shell disappears and a warning names a long code I've never seen. I can't tell which shell it means or
whether I need to do anything.

#### Decision

Prioritize the three queued findings about misleading close questions, changing tab numbers and unintelligible failure
reports. Keep tab numbers stable across closes and restarts, and explain failed closes using the familiar tab name,
plain language and the next step.

#### Why

The confirmation still targets the shell originally selected, but its words can authorize ending a different shell on
the current display. An existing test demonstrates exactly that. The consequences justify fixing it promptly.

Stable numbering addresses the underlying ambiguity. Until it's available, withdraw a question whose name has become
misleading.

The new persistent notices also make `failed-tab-close-names-internal-id.md` directly relevant to this plan. Include it
alongside the wording work. Distinguish automatic cleanup retries from failures requiring another Close, including in
Stop's report.

Use the existing queue entries. There is no need to file duplicates or delay the wording fixes until numbering is
complete.

#### What the user would still run into

Closing a tab can leave gaps in the numbering. That's a minor consequence of retaining recognizable names. An occasional
close question may need reopening during the interim fix.

#### Doubts

None.

#### What changed

A strengthened the case for pulling the failure wording forward. C's argument for ordinary triage would persuade me for
unrelated pre-existing issues, but these directly affect the confirmations and reports this plan was intended to make
reliable.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

With this plan landed, double-clicking a tab's close button asks once, close questions disappear when their tab exits,
refusal messages wrap and work with screen readers, refusals whose tab disappears turn into window notices, New terminal
no longer races a YOLO question, reconnected agent terminals update the list immediately, and shell tabs remain usable
beside the recovery card. Walking through those flows, every real rough edge I would notice is already captured by
Q1–Q5.

#### Decision

Nothing else needs to happen beyond the follow-ups chosen in Q1–Q5.

#### Why

Inspecting all eight landed commits (`#6337`–`#6344`), the plan, and the landing report confirms the core behaviors and
their edge cases (including Cmd+W protection beside the recovery card and the dictation interactions fixed at landing)
are in place and well tested.

The two tiny leftovers outside Q1–Q5 do not warrant their own follow-up:

- A pre-existing startup-settle path (`settle_tab`'s `NoAnswer` in `host_tabs.rs`) wraps a bad answer as `Unidentified`,
  omitting Delete advice; it takes a rare failure during a supervisor restart and Delete still works if tried.
- Beside a recovery card for a non-restartable session, New terminal's disabled tooltip says "until this session is
  running again" even though only Replace applies; the recovery card right below explains Replace (and it can trivially
  be checked if Q4 touches `set.rs`).

#### What the user would still run into

- In the rare case that a tab host fails to answer usefully during startup settling, closing it still gives no Delete
  advice even though Delete can end it. Mapping that failure to a retryable/advised reason instead of `Unidentified`
  would remove it; it is small because it requires an unlucky failure during a supervisor restart and does not block
  Delete.
- Hovering disabled New terminal beside a non-restartable session's recovery card says "until this session is running
  again" when only Replace works. Adjusting that tooltip alongside Q4 would remove it; it is small because the card
  beside it explains Replace.

#### Doubts

Mac Cmd+W behavior beside the recovery card was validated through Linux tests with Mac shortcuts enabled rather than on
a physical Mac, though the shortcut logic itself is platform-independent once bound.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

I have three shell tabs. I click Close on Terminal 2 and see "Close Terminal 2?". Before I confirm, Terminal 1 exits
silently and disappears, shifting the remaining tabs to Terminal 1 and Terminal 2—so the dialog still says "Close
Terminal 2?" even though confirming it ends the tab now labeled Terminal 1.

And if a tab close fails and leaves one of the new sticky window notices, it names the tab by a 36-character random ID I
have never seen, uses jargon like "reaped," and never tells me whether Farhelm keeps retrying cleanup or whether I need
to close it again.

#### Decision

Pull two connected, already-queued follow-ups into the work after this plan (combined cleanly with Q3–Q5's wording
pass):

1. Give each shell tab a stable number for its life (`shell-tabs-renumber-when-one-closes.md`), which also stops an open
   close question from naming the wrong live tab after an earlier tab exits (`close-question-names-renumbered-tab.md`).
2. Replace raw internal tab IDs and jargon in failed-close messages, Stop reports, and the new window notices with the
   tab's stable name, plain words, and whether Farhelm keeps retrying or the user must try again
   (`failed-tab-close-names-internal-id.md`).

#### Why

Both directly finish what `tab-closes-ask-and-report` shipped. PR 4 promoted failed-close errors into sticky
top-of-window banners where users now actually read the raw UUIDs and "reaped" wording (and Stop even prints the UUID
twice). And showing human tab names in those notices would immediately collide with surviving tabs if positions still
renumbered—closing Terminal 1 would leave a sticky notice about "Terminal 1" while another shell just took over that
label.

Meanwhile, PR 2 withdrew close questions when their own tab disappeared, but left open the twin consent bug
(`close-question-names-renumbered-tab.md`) when an earlier tab disappears and shifts the labels. Assigning each tab a
stable number for the session (stored with the tab so it survives restarts) fixes all three findings at the root.

#### What the user would still run into

- Closing Terminal 1 leaves a gap in numbering (Terminal 2, Terminal 3) rather than shifting surviving tabs down. This
  is necessary to keep tab names stable across live tabs, open questions, and notices.
- A window notice for a failed close that Farhelm is retrying automatically stays until dismissed even if the retry
  later succeeds. Withdrawing it on success would avoid that; it is small once the message clearly states Farhelm keeps
  trying.
- Tabs opened by an older build before stable numbers existed fall back until replaced. This is necessary for
  compatibility.

#### Doubts

None.

#### What changed

Changed from A to B. Reading `failed-tab-close-names-internal-id.md`, `shell-tabs-renumber-when-one-closes.md`, and
`close-question-names-renumbered-tab.md` convinced me that Members A and B are right: PR 4 exposed the raw UUID/jargon
messages in sticky banners, and fixing them cleanly requires stable tab numbers, which also closes the remaining
renumbering consent bug beside PR 2.

Option: B Confidence: confident Limits: small
