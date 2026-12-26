# Follow-ups after stopping host commands from waiting behind slow hosts

- Outcome: tentative
- Reserved: yes, Q1 and Q2 concern unapproved accepted gaps added to written rules for Update all and slow SSH host
  removal
- Asked by: landed-plan review of host-commands-do-not-wait
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes moved session-list filters, host update checks, host updates, host uninstalls, lists of leftover
containers in Settings, and cloud key checks off a single shared queue so a slow host no longer stalls unrelated
actions. They also capped browser opening for tunneled pages at 10 seconds, refused oversized host requests without
dropping the connection, raised the initial terminal wait over busy uplinks to 30 seconds, fixed receiving uploads split
into many small pieces, stopped outdated host refreshes from marking a host healthy, recorded session Stop and tab
changes before replying, and closed the confirmation dialog when a slow host removal carries on in the background. Five
follow-up questions came out of reviewing what landed:

1. **Update all timing out healthy hosts when four hosts stall mid-check:** When you press "Update all", Farhelm checks
   up to four hosts at once. If a host takes longer than 20 seconds to answer, Farhelm tells the app that host timed out
   and moves on to the next host, yet the stalled check keeps holding one of the four checking spots in the background
   until it finishes on its own. If four hosts hang partway through checking at the same time, every remaining healthy
   host waits for a free spot inside its own 20-second limit and times out unchecked — and because those timed-out
   checks stay queued behind the stuck ones, pressing "Update all" again right away can time out again until the backlog
   clears. An exception allowing this was added to the written product rules without prior maintainer approval. Should
   Farhelm accept this exception as written, or plan a follow-up so stalled or timed-out checks stop holding or waiting
   on checking spots and cannot starve remaining healthy hosts or retries (and remove the unapproved exception)?
2. **Late failure of removing a plain SSH host leaving the row stuck saying removal is still in progress:** When
   removing a plain SSH host takes longer than 20 seconds, Farhelm closes the confirmation dialog and leaves a note on
   the host's row (currently styled in error red) saying removal is still in progress and Hosts will show the result. If
   that background removal then fails (for example because of a local storage or lock error), nothing updates the row:
   the reason goes only to Farhelm's log, and the row stays stuck saying removal is still in progress until you take
   another action on that host or restart Farhelm. An exception allowing this was added to the written product rules
   without prior maintainer approval. Should Farhelm accept this exception as written, or plan a follow-up — paired with
   already-planned work for late sandbox and container deletion failures — so a late plain SSH host removal failure
   clears the stale in-progress note and reports the error on the host row or in Notifications (and remove the
   unapproved exception)?
3. **Slow "Forget this host" on a dead container host staying open with a contradictory refusal:** Recent changes fixed
   slow host removals so that after 20 seconds the confirmation dialog closes and the host row shows an in-progress note
   rather than a refusal. Confirming "Forget this host" on a dead container host (after an ordinary removal refuses
   because the host is unreachable) was left out: if forgetting takes longer than 20 seconds, the confirmation dialog
   stays open and says "Couldn't forget this host" even while the rest of the message says forgetting carries on —
   repeating the same misleading refusal. Should Farhelm leave "Forget this host" as it is, or plan a small follow-up
   giving it the same slow-progress behavior as host removal (closing the dialog after 20 seconds, showing a neutral
   in-progress note on the host row with matching wording, and sharing the late-failure reporting from item 2)?
4. **Session Restart finishing right before a late Stop completes briefly showing the session as ended:** If a session
   Stop and a session Restart ever overlap on the same session — for example, a Stop that outlasted 20 seconds or an
   approved request from an agent to stop the session finishes just after a Restart starts the session again — the
   session list could briefly show the newly restarted session as ended (or hide newly opened tabs) until the next host
   refresh (up to 30 seconds later) corrects it. Should Farhelm leave this as it is, or plan a small follow-up so a
   completing Stop only marks a session as ended if no newer launch has replaced it?
5. **Anything else needed after these changes landed:** Beyond items 1 through 4, does anything else in these changes
   need a fix, follow-up, or decision? Specifically, one council member flagged that when you have automatic host
   updates turned off and press "Always update" (which updates your hosts now and turns automatic host updates back on),
   Farhelm waits until every host's initial update check — and any unrelated single-host update check already in
   progress — has answered before saving that preference, so automatic updates do not jump ahead of the updates you just
   asked for. Because that pending save lives only in the open app window, closing Farhelm or losing the app window's
   connection to Farhelm's background helm (for example after laptop sleep or a brief disconnect) while even one host is
   slow discards the "Always update" choice without saving it.

## As the user

1. I have more than four remote hosts and press Update all. Four hosts on a bad connection answer briefly and then hang
   partway through checking. After 20 seconds Farhelm says those four timed out, and I expect it to move on and check my
   healthy hosts. Instead, healthy machines I can reach fine also report timing out, sending me off to investigate
   healthy machines. If I press Update all again right away, some can time out a second time while the earlier stuck
   checks and queued retries drain.
2. I remove an old plain SSH host. It takes unusually long, so the confirmation closes and the row says removal is still
   in progress and Hosts will show the result. I return to my sessions. Much later, the host is still listed with the
   same "in progress" message. I cannot tell whether to keep waiting, retry, or investigate an error, and I hesitate to
   try again while Farhelm insists it is already running.
3. A machine that held several of my containers has died for good. Ordinary removal refuses because the machine cannot
   be reached, so I read the warning about losing those sessions' records and confirm Forget this host. After 20
   seconds, the dialog stays open and tells me "Couldn't forget this host", followed by text saying forgetting carries
   on and Hosts will show the result. I do not know whether it failed or is still running, whether pressing Confirm
   again will cause trouble, or whether pressing Cancel still drops my records.
4. I stop a session and restart it right away, or an approved request from an agent to stop the session overlaps my
   Restart. In theory, the newly restarted session could briefly appear as ended in the session list (or hide newly
   opened tabs) and then flip back to running on the next refresh within about 30 seconds. If I happened to glance at
   the list in those seconds, I might wonder whether it crashed, or open it and see it running fine.
5. While one host is slow, session filters, host checks, updates, uninstalls, and Settings lists stay responsive, and
   other known leftovers — such as starting, restarting, or renaming a session on another host still waiting behind a
   slow host — are already tracked separately. However, if I had previously turned automatic host updates off, press
   "Always update", and close Farhelm (or hit a brief app-window disconnect) while one host is still slow to check,
   automatic updates remain off next time I open Farhelm and "Always update" shows up again, with no hint that I had to
   keep the app open until every host answered.

## Decision

1. **Update all timing out healthy hosts when four hosts stall mid-check — tentative (reserved for the maintainer):**
   Recommendation (all three council members agree on fixing it; two are confident, one is unsure): plan a follow-up so
   a host check that hits its 20-second reply limit stops holding or waiting on one of the four checking spots —
   ensuring stalled hosts during Update all cannot starve remaining healthy hosts or immediate retries — and remove the
   unapproved exception from the written rules. Accepting the exception as written was turned down because telling you a
   healthy host failed to answer when Farhelm never contacted it sends you after a false fault, breaks the promise that
   one slow host stays contained, and makes the suggested "press Update all again" recovery unreliable while expired
   checks remain queued ahead of the retry.
   - _Limits:_ Stalled or unreachable hosts themselves still take up to 20 seconds to time out and cannot be updated
     while unreachable, and healthy hosts still wait their turn within the four-at-a-time limit (necessary, because
     Farhelm cannot tell a silent host has stalled without waiting and keeps checking bounded). The unsure member noted
     that if freeing a spot cleanly without leaving unfinished background checks running on your machine turns out to
     require more than a small change, accepting the exception could be reconsidered given how rarely four hosts answer
     and then freeze at once.
2. **Late failure of removing a plain SSH host leaving the row stuck saying removal is still in progress — confident
   (reserved for the maintainer):** Plan a follow-up, paired with the already-planned fix for late sandbox and container
   deletion failures, so when a slow plain SSH host removal fails in the background, Farhelm clears the stale
   in-progress note on the row and reports the actual failure reason on the host row or in Notifications (matching
   completion to the specific removal attempt so an older failure cannot overwrite a newer action, and showing the
   in-progress note in a neutral color rather than error red), and remove the unapproved exception from the written
   rules. Accepting the exception as written was turned down because leaving an untrue "still in progress" message after
   promising "Hosts will show the result" conflicts with Farhelm's rules against silent failures and stale screens, and
   covering plain SSH hosts in the same removal path already planned for sandboxes and containers fixes the whole
   pattern for little extra work.
   - _Limits:_ While a slow removal is genuinely still running past 20 seconds, Farhelm can only show that it is in
     progress until the outcome is known (necessary). If Farhelm itself stops during the removal or loses access to its
     storage, it cannot save or show a failure notice afterward; on reopen, the host is either gone or still listed
     (necessary, because nothing was running or able to store the notice).
3. **Slow "Forget this host" on a dead container host staying open with a contradictory refusal — confident:** Plan a
   small follow-up giving Forget this host the same slow-progress behavior as host removal: when forgetting continues
   past 20 seconds, close the confirmation dialog (clearing any earlier refusal message on the host row from trying to
   remove that dead host normally), show a neutral in-progress note on the host row matching host removal's wording,
   keep genuine refusals (such as the host answering again or its container list changing) inside the dialog, and share
   item 2's late-failure reporting so a later refusal clears the note and explains why. Leaving it as it is was turned
   down because confirming Forget first checks the dead machine over the network for up to 10 seconds before local
   cleanup — making a 20-second overrun realistic on the exact unreachable hosts this action is for — and contradictory
   wording during a permanent record deletion is especially confusing when matching host removal is small work.
   - _Limits:_ Forgetting a dead machine can still take a while, and while it is genuinely still running past 20 seconds
     Farhelm can only show that forgetting is in progress until it finishes or refuses (necessary, because Farhelm must
     check whether the machine is truly unreachable and finish cleanup before knowing the result). Forgetting still
     cannot confirm that an unreachable machine is permanently destroyed and drops its records without cleaning up that
     machine, so the confirmation warning remains necessary.
4. **Session Restart finishing right before a late Stop completes briefly showing the session as ended — confident:**
   Leave this as it is rather than planning a follow-up (revisit only if it is ever observed in practice or if Farhelm
   later tracks each launch of a session separately). Planning the suggested guard was turned down because hitting this
   requires a vanishingly narrow sequence of delays that has never been observed, a simple guard ("skip marking ended if
   a newer launch happened since Stop started") would actually show the wrong status in the more plausible case where
   Restart ran first and the late Stop genuinely stopped the restarted session afterward, and distinguishing the two
   orders accurately requires changing how Farhelm communicates with the Farhelm service running on each host (plus
   staying compatible with hosts running older versions) — too much complexity for an unobserved, self-correcting brief
   display glitch where nothing is lost.
   - _Limits:_ In an exceptionally unlikely overlap between Stop and Restart on the same session, the session list could
     briefly show the restarted session as ended (or hide newly opened tabs) until the next successful host refresh,
     normally within 30 seconds (avoidable by tracking each launch of a session separately between Farhelm and each
     host's Farhelm service; small, because the host service handles Stop and Restart for one session one at a time,
     desktop controls block overlapping clicks while a command is pending, nobody has seen it happen, deleting the
     session checks whether it is actually still running before trusting an ended label, and the next refresh corrects
     it automatically).
5. **Anything else needed after these changes landed — tentative:** Recommendation (two of the three council members,
   both confident): nothing else beyond items 1 through 4 needs a separate follow-up. Leaving "Always update" so that
   quitting Farhelm or losing the app window's connection while a slow host is still checking drops the pending
   preference save was preferred over a new follow-up because automatic updates are on by default (making the button
   uncommon), quitting mid-check already dropped the choice before these changes (usually over a longer wait), no work
   is lost and nothing untrue stays on screen (Settings still shows automatic updates off and "Always update" reappears
   next time), and saving the choice right away without letting automatic updates race ahead of the requested updates
   requires new coordination between the desktop app, saved settings, and automatic update checks. The third council
   member (confident) dissented and recommended a follow-up so an accepted "Always update" choice survives closing and
   reopening Farhelm (while keeping requested updates ahead of automatic work and respecting any later change in
   Settings), arguing that remembering an explicit preference should not depend on the slowest host or on keeping the
   app open, and that it fits naturally alongside item 1's scheduling work.
   - _Limits:_ Quitting Farhelm or losing the app window's connection right after pressing "Always update" while a slow
     host (or an unrelated single-host update) has not yet answered drops that preference save (avoidable by tracking
     the pending preference inside Farhelm's background helm alongside automatic update checks; judged small by the
     two-member majority because automatic updates default to on, only one click is lost, and the setting reads
     truthfully on reopen, while judged worth fixing by the dissenting member because a single slow host or unrelated
     in-progress host update can lose an explicit choice without warning). An approved request from an agent to open a
     regular web link (not a tunneled page) still waits without the 10-second browser-opening limit if the operating
     system's browser opener hangs (avoidable by reusing the 10-second limit; small, because it holds up only that
     single request and does not block the app). Until items 2 and 3 adjust row styling, a slow plain SSH host removal's
     in-progress note renders in error red rather than a neutral color (avoidable and trivial to fix alongside items 2
     and 3; small). Remaining host actions — such as starting, restarting, or renaming a session on another host — can
     still wait behind a slow host for up to 20 seconds (avoidable; already tracked separately).

## Why

1. Telling the user a healthy host timed out when Farhelm never contacted it violates the maintainer's 2026-12-24 ruling
   (`2026-12-24-one-failure-stays-contained.md`) and this plan's own goal ("Update all and Always update still plan
   every host, also with more hosts than Farhelm checks at a time"). Verifying
   `crates/farhelm-helm/src/provisioning/service.rs` (`plan_update_owned`, lines 2093–2102) and
   `crates/gui/farhelm-gui/src/hosts/update.rs` (`start_all`, lines 22–28) showed the failure cascades worse than the
   brief stated: each check holds one of the four `plan_slots` permits inside a detached `run_owned` task across `probe`
   (15s) plus `inspect` (30s) — up to 45 seconds — while the helm counts slot-wait time against the 20-second `R-WWEPC`
   reply bound. When four checks cross 20 seconds, the GUI treats their 504 replies as first answers and sends hosts
   5–8; those block on `plan_slots.acquire()` inside their own detached tasks, time out unchecked at 20 seconds, and
   remain queued as zombie checks that claim slots later even though their confirmation IDs are already discarded,
   starving hosts 9+ and immediate manual retries. Member A noted that ordinary off/unreachable hosts usually fail
   `probe` within ~15–17s, so four hosts must answer first and then hang, and argued the fix can stay small by dropping
   expired slot waits before spawning and freeing a slot permit at 20s without risking unsafe subprocess cancellation.
   Members B and C emphasized keeping scheduling in the helm and reaping stuck SSH helper process groups
   (`ProxyCommand`) cleanly in `provisioning/backend.rs`. Once fixed, the unapproved accepted gap in `R-WG0C4`
   (`crates/gui/farhelm-gui/src/hosts/INTERNALS.md`) is removed.
2. Leaving a frozen "removal is still in progress; Hosts will show the result" line after a late failure contradicts the
   maintainer's 2026-12-24 rulings (`2026-12-24-messages-tell-the-truth.md`, `2026-12-24-screen-catches-up.md`).
   Although plain SSH removal (`delete_registered_host` in `crates/farhelm-helm/src/hosts.rs`) can fail only on local
   work (`lock_tailscale_destination`, `host_write_lock`, `remove_host_row`), so taking over 20s and failing is very
   rare, `DELETE /api/hosts/{id}` is the exact same endpoint already queued in `TODO.md`
   (`late-whole-environment-delete-failure-only-logged.md`) for late sandbox/container delete failures. Covering plain
   SSH hosts in the same mechanism (tying completion to the removal attempt so an older failure cannot overwrite a newer
   action, and stopping `hosts.rs` from painting the neutral in-progress note in `palette.danger` red) removes a
   permanent user-inexplicable exception for little extra complexity and removes the unapproved accepted gap in
   `R-TRBNN` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`). (Member B noted that the Dec 25 deletion review cited in
   the brief is tentative and unreviewed, while the earlier Dec 24 reviewed decisions support this independently.)
3. Checking `crates/farhelm-helm/src/environment/forget_host.rs` (`forget_shown`) disproved Option A's premise that
   forgetting is purely local work: after confirmation it re-probes the remote host over SSH with a 10-second
   `ADDRESS_CHECK` timeout — routinely burning the full 10 seconds on the dead or blackholed machines this button exists
   for — before taking locks for the host and containers, writing SQLite, and retiring Tailscale SSH masters. Handling
   `CARRIES_ON` in `crates/gui/farhelm-gui/src/hosts/forget.rs` (clearing any underlying Remove refusal) and aligning
   the HTTP 504 message in `forget_host.rs` is a small mechanical match to `hosts/remove.rs`. Pairing it with Q2's
   late-failure reporting is essential because `forget_shown` has realistic late refusals (the host answering again or a
   container changing) that would otherwise leave the row stuck saying in progress.
4. Checking `crates/farhelm-helm/src/sessions.rs` (`do_stop_session`, `do_restart_session`), `manager.rs`
   (`edit_session`), and `farhelm-proto` shows why this is both vanishingly rare and surprisingly expensive to fix
   truthfully. The supervisor serializes Stop and Restart on one session under its lifecycle lock, and desktop controls
   exclude overlapping commands while one is pending. For a false ended label to appear, Stop must run first on the
   supervisor, yet its post-reply `record_change` in the helm must lose a scheduling race spanning Restart's entire
   round trip and `record_session`. Meanwhile, Option B's naive helm-side guard ("skip marking ended if a newer launch
   occurred since Stop started") breaks the more plausible concurrent case where Restart runs first on the supervisor
   and the late Stop genuinely stops the restarted session afterward. Distinguishing the two orders accurately requires
   adding launch-generation tracking across `SessionInfo` and `SessionStopOutcome` in the wire protocol plus
   legacy-supervisor fallback, which is disproportionate for an unobserved, self-correcting glitch where Delete already
   verifies actual running state.
5. Reviewing the plan, report, and all ten commits (`#6441`–`#6449`, `#6521`) confirms all nine targeted fixes landed
   and the other leftovers are already handled: remaining ordered host actions and late whole-environment delete
   failures are tracked in `TODO.md`, leftover-container wording is in `review_feedback_queue/`
   (`leftover-container-delete-speaks-of-host`), the double-period launch message was fixed by
   `replaced-key-keeps-sandboxes`, the tmux flake was logged in `#6521`, non-tunneled `open_url` in `browser.rs` blocks
   only itself, and `hosts.rs`'s `palette.danger` styling on a slow plain-SSH removal note can be fixed trivially with
   Q2/Q3. On the verified `hosts/update.rs` / `hosts/status.rs` pending save for **Always update**, Members A and C
   weighed three factors against a separate follow-up: automatic updates default to on and quitting mid-check already
   dropped the save before `#6449` (over a longer serial queue); nothing is lost beyond one click and the UI reads
   truthfully on reopen; and saving immediately without letting `automatic::scan` race the user's batch requires new
   helm-side coordination (a deferred-scan or host-handoff API parameter, or moving batch orchestration into the helm
   and revising `R-WG0C4`'s no-fleet-endpoint rule). Member B argued that losing an explicit preference on quit or
   connection reset due to a single slow host or unrelated individual Update is still worth a narrowly focused helm-side
   fix paired with Q1's scheduling work.

## Where the members differed

- **Q1:** In round 1, B and C chose Option B (`confident`), while A chose Option A (`unsure`), arguing four hosts
  stalling mid-check is rare and pressing Update all again recovers it, though noting it would take a small fix if
  releasing slots safely were simple. In round 2, after the chair verified that hosts 5–8 stay queued on `plan_slots` as
  expired tasks and starve hosts 9+ and immediate retries, A moved from Option A to Option B (`unsure`), favoring
  freeing the permit at 20 seconds and dropping expired slot waits without risky subprocess cancellation, while
  remaining unsure because it still believes B and C overstate the frequency and a complex fix would not be worth it. B
  and C held Option B (`confident`). Result: unanimous on Option B, **tentative** because A stayed unsure (and
  reserved).
- **Q2:** All three members agreed unanimously and confidently on Option B in round 1; no debate was needed. (Member B
  corrected the brief's citation of the unreviewed Dec 25 deletion record, and Member C noted the `palette.danger` red
  styling on the row to clean up alongside.)
- **Q3:** All three members agreed unanimously and confidently on Option B in round 1; no debate was needed. (All three
  independently corrected the brief's claim that forgetting is purely local work, citing the 10-second `ADDRESS_CHECK`
  re-probe, and emphasized pairing with Q2's late-failure path.)
- **Q4:** All three members agreed unanimously and confidently on Option A in round 1; no debate was needed.
- **Q5:** In round 1, A and C chose Option A (`confident`), while B chose Option B (`confident`) after spotting that
  **Always update** keeps its pending preference save only in GUI session memory (`hosts/status.rs`). In round 2, after
  the chair verified that behavior, A and C both acknowledged B's factual catch and added it to known limits, yet held
  Option A (`confident`) because it pre-existed this plan, automatic updates default to on, nothing is lost or misstated
  on reopen, and preventing `automatic::scan` races needs non-trivial cross-layer coordination (with A noting Q1's
  follow-up could check if an earlier save is cheap). B held Option B (`confident`), arguing a single slow host or
  unrelated Update should not silently drop an explicit preference on quit or reconnect. Result: 2–1 **tentative** for
  Option A.

## Members' answers

### Q1: A, first answer

#### As the user

I have more than four hosts and press Update all. Four of them answer Farhelm's first question and then freeze, for
example because the network drops at that moment. Some healthy hosts then say they didn't answer. I'd be annoyed, press
Update all again, and it would work. I'd rarely, if ever, see this.

#### Decision

Leave it as it is. Hosts that didn't get their turn say that nothing was changed and to try again, and pressing Update
all again checks them.

#### Why

The failure is visible, changes nothing, and is fixed by one press.

It is also rarer than the brief suggests. A host that is off or unreachable normally fails its first check within about
15 seconds, which frees its place before the limit. Farhelm also sends the next host only after an earlier one is
answered. So four hosts must each reply and then freeze during the same few seconds.

Cancelling a stalled check isn't a simple fix. Farhelm deliberately lets checks finish, because dropping one could leave
SSH helper programs running.

#### What the user would still run into

- **A healthy host can be reported as not answering when Farhelm never contacted it.** Nothing fundamental requires
  this. Removing it means freeing the place when the 20 seconds end, or not counting the wait for a place. A typical
  user wouldn't meet it.

#### Doubts

The plan promised that every host would be checked, and an earlier ruling said slow work on one host must never hold up
another. If releasing the place early proves to be a few lines, I'd take it. It would fit well with the queued problem
of hosts that always need more than 20 seconds.

Option: A Confidence: unsure Limits: small

### Q1: A, final answer

#### As the user

I have more than four hosts and press Update all. Four freeze partway through their check, and then hosts I can reach
perfectly well are reported as not answering. I'd start looking for a fault on healthy machines. If I press Update all
again at once, some may fail the same way. It would be rare, but the message would send me in the wrong direction.

#### Decision

Fix it, in a small way. Once Farhelm has told you that a check timed out, that check no longer takes a place from other
hosts. A host that Farhelm hasn't contacted yet is never reported as not answering. Remove the accepted gap from the
written rule once this is done.

#### Why

The user gets an untrue message about a healthy machine, and the plan's own goal was that every host gets checked.

The fix doesn't need the risky part, cancelling a running check. The check can finish and clean up in the background,
but free its place when the 20 seconds end. A request still waiting for a place when its time runs out has contacted
nothing, so it can simply be dropped. Starting its 20 seconds later wouldn't work, because the app itself gives up
after 30.

It remains rare. Hosts that are switched off or behind a dead VPN, as in member C's example, normally fail their first
check after about 15 to 17 seconds and free their place in time. The four have to answer first and then freeze. I'd
therefore keep the follow-up small.

#### What the user would still run into

- **A frozen host still takes 20 seconds to fail, and others may wait behind it.** This is necessary: Farhelm can't
  recognize a silent host any sooner.

#### Doubts

For a short time, more than four checks could be running. If that turns out to need more than a small change, the rarity
makes accepting the gap reasonable, and someone sensible could prefer that now.

#### What changed

I moved from A to B. In round 1 I said one more press fixes it. The chair's detail shows that is too generous: timed-out
requests stay in the queue and take places later. I had also said I'd accept a simple fix, and freeing the place without
cancelling the check looks like one. I still think members B and C overstate how often this happens, so I stay unsure.

Option: B Confidence: unsure Limits: necessary

### Q1: B, first answer

#### As the user

I update my hosts after installing a new Farhelm. Several are behind the same unreliable connection. I expect those
machines to have trouble, but I also get timeout messages for machines I can reach perfectly well. I'd probably start
investigating their connections before thinking to press Update all again.

#### Decision

Make Update all and Always update give every eligible host a real opportunity to update. A stalled check must eventually
make way for the remaining hosts.

#### Why

Four stalled hosts needn't be four independent accidents. Several machines can share a network interruption, and the
checks now start together. The timeout message also blames a host that Farhelm might never have contacted.

The four-check limit is sensible. Counting time spent waiting for an occupied slot against another host's opportunity to
answer is the problem. The maintainer's decision to contain failures supports fixing it.

Cancellation needs care. The helm deliberately owns probes until their SSH helpers have been cleaned up. Simply dropping
a timed-out task could leave processes behind. I'd put the responsibility for scheduling and safely ending checks in the
helm, where their actual completion is known.

Remove the accepted gap from the written rule once fixed.

#### What the user would still run into

Hosts can wait their turn, and an unreachable host can still fail its own check. Some waiting follows from finite
resources, and Farhelm cannot make an unreachable machine answer. Neither should require repeating the whole batch.

#### Doubts

None about the outcome. Safe cancellation may be more involved than changing when a check's deadline starts.

Option: B Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

I have eight hosts. Four share a connection that goes bad during an update. I expect those four to fail. When Farhelm
tells me the other four didn't answer either, I'd suspect a wider network problem. If I press Update all again and get
the same result, I'd start troubleshooting perfectly healthy machines.

#### Decision

Give every eligible host a real opportunity to update. A timed-out check must stop consuming capacity needed by
remaining hosts and subsequent retries.

#### Why

The failure is uncommon, but the proposed remedy of pressing Update all again is unreliable. The original checks can
still be running, and checks that timed out waiting for a place remain queued ahead of the retry. They can subsequently
occupy places even though their results can no longer start an update.

That makes the problem worse as the fleet grows. It also makes the timeout message misleading.

Keep the four-check limit. Cancel expired waits, and make the helm responsible for safely ending or scheduling
outstanding checks so they cannot starve subsequent ones. SSH helper cleanup must remain reliable.

Remove the accepted gap from the written rule once fixed.

#### What the user would still run into

A genuinely unreachable host can still take time to identify and fail its check. Healthy hosts may wait their turn
within the concurrency limit. Farhelm cannot determine immediately whether a silent machine will answer.

#### Doubts

None about the decision. The safe implementation deserves investigation.

#### What changed

Member A correctly points out that ordinary unreachable hosts usually fail before the deadline. That reduces the
likelihood. The verified behavior of expired requests remaining queued strengthens my original conclusion, though. Even
the suggested recovery can prolong the problem.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I have ten remote hosts and click **Update all**. Four hosts on an unreachable VPN or sleeping subnet hang partway
through checking. After 20 seconds, Farhelm tells me those four timed out, and I expect it to move on and check my six
healthy hosts. Instead, every single healthy host also times out unchecked, looking just as broken as the unreachable
ones. Worse, if I immediately click **Update all** again to retry my healthy hosts, it can time out again because the
earlier stuck checks are still hogging the slots.

#### Decision

Plan a follow-up to fix the root cause so a host check that hits its 20-second limit stops waiting for or holding a
checking slot, ensuring stalled hosts during **Update all** cannot starve remaining healthy hosts or subsequent retries,
and remove the unapproved accepted gap.

#### Why

One slow or dead subset of hosts should not break updates on healthy hosts—the maintainer's December 24 ruling ("one
failure stays contained") and this plan's own goal explicitly promise that.

Checking `provisioning/service.rs` (`plan_update_owned`) shows the failure is worse than the brief implies: a single
stalled check runs `probe` (15s) plus `inspect` (30s) inside a detached `run_owned` task, holding one of the four
`plan_slots` for up to 45 seconds. When the GUI treats the four 20-second timeouts as first answers and sends hosts 5–8,
those new requests block on `plan_slots.acquire()` inside their own detached tasks, time out unchecked at 20 seconds,
and remain queued as zombie checks that claim the slots later—starving hosts 9+ and even a manual retry. Unlike Add
host's `probe`, a timed-out Update plan is useless after 20 seconds because its confirmation ID is already discarded.
Cancelling timed-out slot waits immediately and bounding or cleanly cancelling read-only update checks (with
process-group reaping) at the 20-second bound fixes the cascade at its root with modest complexity.

#### What the user would still run into

The stalled hosts themselves still wait up to 20 seconds before timing out and cannot be updated while unreachable. That
is necessary because Farhelm cannot know a silent host has stalled without waiting for it.

#### Doubts

Reaping a stuck SSH helper cleanly on cancellation must still avoid orphaning subprocesses (`ProxyCommand`), so the
follow-up needs care in `provisioning/backend.rs`.

Option: B Confidence: confident Limits: necessary

### Q1: C, final answer

#### As the user

I have ten remote hosts and click **Update all**. Four hosts behind the same unreliable VPN or sleeping subnet hang
partway through checking. After 20 seconds, Farhelm tells me those four timed out, and I expect it to check my six
healthy hosts next. Instead, my healthy hosts also time out unchecked, making them look broken too. Worse, pressing
**Update all** again right away can time out again while the earlier stuck checks are still draining.

#### Decision

Plan a follow-up to fix the root cause so host checks that hit the 20-second limit stop waiting for or holding checking
slots, ensuring stalled hosts during **Update all** cannot starve remaining healthy hosts or immediate retries, and
remove the unapproved accepted gap.

#### Why

A shared network hiccup can stall four hosts together, and blaming healthy hosts that Farhelm never even contacted
breaks the maintainer's December 24 ruling ("one failure stays contained") and this plan's own goal.

The verified code in `provisioning/service.rs` (`plan_update_owned`) refutes Member A's claim that this is rare and
fixed by one retry. A check runs multiple bounded steps under one `plan_slots` permit (`probe` at 15s plus `inspect` at
30s) inside a detached `run_owned` task. Once four checks cross 20 seconds, the GUI treats their 504 replies as first
answers and sends hosts 5–8; those block on `plan_slots.acquire()` inside their own detached tasks, time out unchecked
at 20 seconds, and remain queued as zombie checks that claim slots later—starving hosts 9+ and immediate manual retries.

Safe cancellation does need care in `provisioning/backend.rs` so SSH helpers aren't orphaned, and Member B is right that
scheduling belongs in the helm where real completion is known. Cancelling timed-out slot waits before spawning is
immediately safe, and cleanly bounding or cancelling read-only update checks at 20 seconds fixes the cascade at its
root.

#### What the user would still run into

Stalled hosts themselves still take up to 20 seconds to time out and cannot be updated while unreachable. That is
necessary because Farhelm cannot know a silent host has stalled without waiting for it.

#### Doubts

None about fixing it; the follow-up needs care in `provisioning/backend.rs` to reap stuck SSH helper process groups
cleanly on cancellation.

#### What changed

Nothing changed; I hold Option B. Member A's strongest argument—that four hosts rarely stall past 20 seconds and one
retry fixes it—breaks down against the verified code: a `probe` plus `inspect` sequence can hold a slot up to 45
seconds, and timed-out requests for hosts 5+ stay queued on `plan_slots` as zombie tasks that can starve an immediate
retry too.

Option: B Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

I remove a server from my list. It takes unusually long, the question closes, and the row says the removal is still in
progress and Hosts will show the result. An hour later it says the same. I can't tell whether to wait, and the promised
result never comes.

#### Decision

Fix it. When a slow removal fails, the "in progress" message goes away, and Farhelm says that the host wasn't removed
and why.

#### Why

The message promises a result that Farhelm never delivers, and it stays until I act on that host or restart. That is
what the maintainer decided against for untrue messages and for screens that don't catch up.

By itself this is very rare: removing an ordinary host is mostly local work, so it needs both a long delay and a
failure. I wouldn't start a separate project for it. But a follow-up is already planned for sandbox and container
deletions that fail late, and those use the same request. Reporting the failure where the removal ends covers all of
them. Leaving out ordinary hosts would keep the same flaw for a reason no user could guess.

The accepted gap should then be removed from the written rule.

#### What the user would still run into

- **If Farhelm itself stops during the removal, no result is reported.** The host is then either still listed or gone,
  which answers the question. This is necessary, since nothing was running to report it.

#### Doubts

If the planned follow-up turns out to handle only sandboxes and containers, the extra work might not be worth it for
this case alone.

Option: B Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I remove an old SSH host, get told that removal is still running, and return to my sessions. Later the host is still
there with the same message. I have no way to tell whether I should wait, retry, or investigate a problem.

I'd be particularly reluctant to try again while Farhelm insists it's already doing the work.

#### Decision

Report a failed removal on the host's row and clear the progress message. If I've moved on, make the failure available
in Notifications.

#### Why

Farhelm knows the outcome and has explicitly told me where to find it. Leaving that promise unfulfilled indefinitely is
worse than an ordinary delay.

The uncommon part is exceeding 20 seconds during local removal and then failing. The consequence, once that happens,
persists without intervention. The maintainer has already agreed to correct stale displays and surface silent failures.

The existing work on late sandbox and container deletions is a good opportunity to cover this too. The mechanism should
associate completion with the particular removal attempt so an old failure cannot replace the result of a newer action.

One correction to the brief: the December 25 deletion review is marked tentative and unreviewed in the repository's
history. The follow-up is nevertheless recorded in TODO.md, and the earlier reviewed decisions support this
independently.

#### What the user would still run into

A genuinely slow removal can take time. If Farhelm itself loses access to its storage, it may be unable to preserve a
notification across a restart. It should still report whatever it knows while running.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I remove a plain SSH host and it takes longer than 20 seconds. Farhelm closes the confirmation dialog and puts a message
under the host's row saying removal is still in progress and **Hosts** will show the result. If that removal then fails
in the background, the row stays frozen saying "still in progress" indefinitely. Coming back minutes later, I have no
idea it failed and keep waiting or restart Farhelm to unstick it.

#### Decision

Plan a follow-up—paired with the already queued fix for late sandbox and container deletion failures—so a late failure
when removing a plain SSH host clears the stale in-progress message and reports the actual failure reason on the row or
in **Notifications**, and remove the unapproved accepted gap.

#### Why

The screen explicitly promises "Hosts will show the result", then leaves an untrue "still in progress" status forever
while burying the failure in logs. That cuts directly against the maintainer's December 24 rulings on silent failures,
untrue messages, and stale status labels.

Plain SSH host removal (`delete_registered_host`) can only fail before or at the registry delete
(`lock_tailscale_destination`, `host_write_lock`, `remove_host_row`), so taking over 20 seconds and then failing is
rare. On its own, building new machinery just for that might be questionable. However, `DELETE /api/hosts/{id}` is the
exact same endpoint already queued for a late-failure reporting fix in `TODO.md`
(`late-whole-environment-delete-failure-only-logged.md`). Covering plain SSH hosts in that same mechanism fixes the
pattern once for little extra complexity instead of keeping a permanent exception. That follow-up is also the natural
place to stop rendering the neutral in-progress notice in error red on the row (`hosts.rs` currently paints all
`operations.failure` entries in `palette.danger`).

#### What the user would still run into

While a slow removal is genuinely still running past 20 seconds, Farhelm can only show that it is in progress until it
finishes or fails. That is necessary because the outcome is not yet known.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

A container machine died, so I choose Forget this host. After 20 seconds I read "Couldn't forget this host", followed by
words saying it carries on. Did it fail or not? I'd probably press it again and get a "busy" refusal, or watch the host
vanish after being told it couldn't be forgotten.

#### Decision

Make it behave like removing a host. The question closes, the row says that forgetting is still in progress, and if it
fails later, Farhelm says so.

#### Why

The message contradicts itself, at a moment when I'm already dealing with a dead machine.

The brief calls this local work, which isn't quite right. After I confirm, Farhelm asks the machine once more, for up to
10 seconds, and a dead machine can use all of that. It may then wait for other work or for old SSH connections to close.
Passing 20 seconds is still uncommon, but half the time can be gone before the local work starts.

The fix is small, because host removal already has this behavior. It should ship with Q2's fix. Otherwise it would copy
the message that stays "in progress" after a late failure.

#### What the user would still run into

- **Forgetting a dead machine can still take a while.** This is necessary: Farhelm has to check that the machine is
  really gone before dropping its records.

#### Doubts

None about the direction. If it were done without Q2, it would swap one misleading message for another in the rare late
failure.

Option: B Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

A machine that held several containers is gone. I've read the warning about losing their sessions and deliberately
confirmed Forget this host. Farhelm says it couldn't do it, yet also says it's carrying on.

I'd hesitate to confirm again. I'd also worry that pressing Cancel might still let Farhelm discard everything I just
agreed to forget.

#### Decision

Close the confirmation when forgetting continues in the background, show progress in Hosts, and report any eventual
failure. Clear the earlier Remove refusal underneath the confirmation as well.

#### Why

This is a particularly bad place for contradictory wording. Forgetting can permanently remove session records, and the
user needs to know whether the decision has already been handed over.

The brief understates the work involved. Confirmation checks the remote machine again before forgetting anything. That
check has a ten-second limit, after which local coordination and storage work can still take time.

The app already distinguishes a continuing removal from a refusal. Apply that distinction to Forget, including the
eventual outcome recommended in Q2. Keep genuine refusals in the confirmation. A machine that answers again or a changed
list of affected containers is a valid reason to stop.

#### What the user would still run into

Farhelm cannot establish that an unreachable machine is permanently gone. Forgetting removes its records without
cleaning up that machine. The explicit warning and confirmation remain necessary.

A slow check can still mean waiting for an answer.

#### Doubts

None. The related late-failure handling matters because otherwise the new progress message could become another
permanently stale one.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

A rented server that held my containers is gone for good, so I click **Forget this host** and confirm. Because the
machine is dead and drops packets, the command takes more than 20 seconds. Instead of closing the dialog like host
removal does, the dialog stays open and says "Couldn't forget this host: forgetting the host did not finish within 20
seconds; it carries on, and the hosts list will show the result." The message contradicts itself ("Couldn't forget"
while saying it carries on) and leaves the confirm button open to click again.

#### Decision

Plan a small follow-up giving **Forget this host** the same slow-progress behavior as host removal: close the
confirmation dialog after 20 seconds, show a neutral in-progress note on the host row with wording matching host
removal, and share Q2's late-failure reporting so a later refusal clears the note and explains why.

#### Why

Option A's assumption that forgetting is purely local work is factually wrong. Checking `environment/forget_host.rs`
(`forget_shown`) shows it re-probes the remote machine over SSH with a 10-second timeout (`ADDRESS_CHECK`)—which
routinely burns the full 10 seconds on the dead or blackholed hosts this button exists for—then acquires locks for the
host and all its containers, writes SQLite, and retires Tailscale SSH masters. Crossing 20 seconds is therefore far more
plausible than a purely local operation.

Handling `CARRIES_ON` in `hosts/forget.rs` and updating the 504 wording in `forget_host.rs` is a tiny, mechanical match
to `hosts/remove.rs`. Pairing its late-failure path with Q2 is especially important here because `forget_shown` has
realistic late refusals (such as the host answering again or a container changing), which would otherwise leave the row
stuck saying "in progress".

#### What the user would still run into

While forgetting is genuinely still running past 20 seconds, Farhelm can only show that it is in progress until it
finishes or fails. That is necessary because the outcome is not yet known.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

I stop a session and restart it right away. In theory the list could call it ended for up to 30 seconds while the agent
is working. I'd open it, see it running, and move on. I can't describe a realistic way to make this happen.

#### Decision

Leave it as it is.

#### Why

The host handles Stop and Restart for one session strictly one after the other, so a Restart waits until the Stop is
finished. A Stop that takes longer than 20 seconds doesn't change that order.

For the wrong label to appear, Farhelm on my computer would have to receive the Stop's answer and then be held up before
noting it down. That delay would have to last while the host starts a whole new agent and reports back. These notes are
normally written in the order they arrive. Nobody has seen it happen, and the next refresh corrects it.

The fix would make every Stop compare which run it belonged to. That is another subtle condition for a problem that may
never occur.

#### What the user would still run into

- **In theory, a restarted session could be shown as ended for up to 30 seconds.** Nothing fundamental requires this.
  Removing it means tying each Stop to the run it stopped. A typical user wouldn't run into it.

#### Doubts

I judged this by reading the code, not by running it. I also didn't check whether deleting a session during those
seconds would ask a weaker question. If anyone ever sees the wrong label, it's worth fixing.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I can imagine asking an agent to stop a session and then restarting it myself. If the restarted agent appeared to have
ended immediately, I'd wonder whether it crashed and might try restarting again.

I wouldn't ordinarily issue both commands together. I'd normally wait for the first to finish.

#### Decision

Leave this alone for now. Reconsider if the incorrect status is observed or Farhelm gains a straightforward way to
distinguish successive runs of the same session.

#### Why

The overlap alone isn't enough. The supervisor holds the session's lifecycle lock through Stop, including sending its
reply. Restart has to acquire that same lock and start the replacement agent. The helm would then have to record the
later result before processing the earlier Stop result.

The ordinary desktop controls also exclude competing actions while a session command is pending. A timeout or a
separately approved agent action can get around that protection, but the additional ordering accident still has to
occur.

The proposed guard sounds simpler than it is. A restarted session retains its identity and can reuse exactly the same
launch settings. The Stop reply carries no run identifier. Comparing those existing details cannot reliably settle which
run stopped.

Delete also checks the actual running state when relying on an ended-session display.

#### What the user would still run into

An exceptionally unlucky overlap could temporarily show an ended session or hide newly opened tabs until a successful
refresh. Thirty seconds is the normal polling interval, not a guaranteed recovery deadline.

Avoiding this would require reliable ordering of recorded results or distinguishing successive runs. Given the
combination of circumstances and automatic correction, I would accept it.

#### Doubts

A demonstrated occurrence would change my assessment of the likelihood.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

Suppose I click **Stop** on a slow host, it takes more than 20 seconds so Farhelm stops waiting, and I immediately click
**Restart** (or an agent-approved Stop overlaps my Restart). My restarted session comes up running, briefly flips to
showing as ended, and within 30 seconds flips back to running on the next refresh. If I happened to see that brief
"ended" label, I might think my restart crashed and click Restart again—but hitting this requires a very narrow overlap
that nobody has observed.

#### Decision

Leave this as it is rather than adding a follow-up.

#### Why

Checking `sessions.rs` (`do_stop_session`, `do_restart_session`) and `farhelm-proto` shows why this is both vanishingly
rare and surprisingly tricky to fix truthfully. For a newly restarted session to be falsely marked ended, three things
must coincide: Stop and Restart must overlap on the same session; Stop must execute before Restart on the supervisor;
and despite Stop's reply leaving the supervisor before Restart even finishes spawning the new process, Stop's two-line
transition from `stop_session_guarded().await` to `record_change` in the helm must lose a scheduling race spanning
Restart's entire round trip and `record_session`.

Meanwhile, Option B's naive helm-side check ("skip marking ended if a newer launch recorded since Stop started") is
actually wrong in the more plausible concurrent case where Restart runs first on the supervisor and the late Stop
genuinely stops the restarted session afterward—it would leave a stopped session showing as running instead.
Distinguishing the two orders truthfully requires adding launch-generation tracking across `SessionInfo` and
`SessionStopOutcome` in the wire protocol plus legacy-supervisor fallback. That inherent complexity is not justified for
an unobserved, self-correcting display glitch where nothing is lost.

#### What the user would still run into

In an extremely narrow race between an overlapping Stop and Restart on the same session, the session list could briefly
show the session as ended until the next refresh (up to 30 seconds). Nothing fundamental requires this—tracking launch
generations across the supervisor protocol would prevent it—but a typical user is very unlikely to ever hit it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I filter the list, rename a session or work on one host while another is slow, and more of that now goes ahead. Some
actions still wait behind a slow host, such as starting or restarting a session, renaming, or answering an agent's
request. I'd notice that, but it is already on the list of work to do.

#### Decision

Nothing more is needed beyond Q1 to Q4.

#### Why

I went through the report's remaining points:

- **Actions that still wait for a slow host:** in the maintainer's to-do list, with a more detailed entry in the review
  queue.
- **Sandbox or container deletions that fail late:** already planned.
- **Deleting a leftover container in Settings speaks of removing a host:** in the review queue.
- **Two periods in a row in a failed launch message:** fixed by another plan that landed in the same round.
- **The test that failed once by chance:** recorded, with a likely fix.
- **An agent's request to open an ordinary link can wait without a limit for a hanging browser:** the report says it
  holds up only itself.
- **One new test would also pass without the change:** it still guards against a later mistake.

#### What the user would still run into

- **A slow host can still delay some actions on other hosts, for up to 20 seconds each.** Nothing fundamental requires
  this. It was outside this plan and is already recorded, so it needs no new decision here.

#### Doubts

The recorded waiting problem is the one users would feel most, so its priority matters more than anything in Q1 to Q4. I
read the plan's report and the code behind these questions, but not every line of all ten commits.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I had turned automatic host updates off. I now press Always update and quit within a few seconds, while a host is still
being checked. Next time, automatic updates are still off. I might be puzzled, but Settings shows the switch as off, and
the next time a host needs an update, the Always update button is there again. I'd press it once more. Most people would
never quit in those few seconds.

#### Decision

Nothing more is needed beyond Q1 to Q4.

#### Why

Member B describes the behavior correctly, but this plan didn't introduce it. Before, the choice was sent right away but
then waited in line behind every host's check, one host at a time. Closing the app threw away whatever was still in that
line. With four checks at once and nothing else waiting in the same line, the wait is now usually shorter.

The report also tells the maintainer plainly that quitting too early means the choice isn't saved.

Saving it earlier isn't free. Automatic updates could then start on a host before the update the user asked for.
Avoiding that means remembering a choice that isn't active yet, across restarts, and letting a later change in Settings
override it. That is a subtle extra state to save one repeated click.

The other leftovers are settled, already recorded, or too small to need a plan.

#### What the user would still run into

- **Quitting right after Always update can lose the choice.** Nothing fundamental requires this. Removing it takes the
  extra state described above. A typical user wouldn't run into it: automatic updates are on by default, and the wait is
  normally seconds. What is lost is one click, not work, and the switch shows the true setting.
- **A slow host can still delay some actions on other hosts.** This is avoidable too, and it is already in the to-do
  list and the review queue.

#### Doubts

With many slow hosts the wait can grow to a minute or more. If Q1's follow-up changes how these checks are scheduled,
whoever does it could see whether the choice can be saved earlier at little cost.

#### What changed

My answer didn't change. Member B's best argument is that remembering a choice shouldn't depend on the slowest host. I
agree with that as a principle. But the code shows that the choice already depended on it before this plan, usually for
longer, and the loss is small and visible.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I choose Always update because I want Farhelm to handle future updates for me. One host is slow. I close the app,
expecting that next time I open it the choice will still apply.

Instead, automatic updates remain off. The button told me what I was agreeing to, but nothing told me that I had to keep
the app open until every host had answered.

#### Decision

Make the Always update choice survive closing and reopening Farhelm once accepted. Keep the updates I requested ahead of
automatic work, and let a later change in Settings override my earlier choice.

#### Why

Remembering a preference shouldn't depend on the slowest machine in my fleet. This is a separate issue from whether
every host gets checked.

The new implementation keeps the pending save in the current UI session. Quitting or resetting that session discards it.
Even a single slow host creates a substantial opportunity to lose the choice.

There is a sound reason to avoid immediately starting automatic updates. They could take over hosts before the requested
updates reach them. Farhelm should separate remembering the choice from admitting automatic work, or have the helm own
both parts of the request.

The remaining delays for ordered actions and the late deletion failures already have follow-ups. The punctuation problem
was resolved at landing, and the tmux test failure was recorded. I found no further product decision needed there.

#### What the user would still run into

A preference that genuinely cannot be saved must still report failure. A machine that loses power before Farhelm records
the choice can interrupt it.

#### Doubts

The extra coordination may cost more than the immediate benefit, particularly since automatic updating defaults to on.
I'd still avoid silently losing an explicit choice.

Option: B Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

I choose Always update because I want future updates handled automatically. One machine is slow, so I close Farhelm and
get on with something else.

The next time an update comes along, Farhelm asks me again. I'd think it had forgotten my choice. I had no indication
that I needed to keep the app open until every machine had answered.

#### Decision

Make an accepted Always update choice survive closing and reopening Farhelm. Keep the requested updates ahead of
automatic work, and respect any subsequent change I make in Settings.

#### Why

A preference about future updates shouldn't depend on the availability of every machine being updated today.

The pending choice currently lives in the GUI session. It can disappear on a connection reset as well as when the user
quits. A single slow host is sufficient, and even an unrelated individual Update can delay the save.

The reason for waiting is valid. Enabling automatic work immediately could interfere with the updates the user just
requested. The helm should coordinate those two responsibilities so that remembering the preference doesn't depend on
the GUI remaining alive. This would fit naturally alongside Q1's scheduling work.

#### What the user would still run into

If Farhelm cannot save the preference, it must say so. An interruption before the choice reaches persistent storage can
still prevent it from being saved.

#### Doubts

The extra coordination has a cost. I would keep the change narrowly focused on preserving this choice and respecting
subsequent changes.

#### What changed

The others accounted for the report's remaining tracked issues, and I agree those need no duplicate follow-ups. Neither
addressed the loss of the pending preference. The chair's verification confirms it can happen independently of Q1, so
fixing the stalled checks alone won't resolve it.

Option: B Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

With Q1–Q4 addressed (and the already-tracked follow-ups in `TODO.md` and the review queue), all nine problems from this
plan work as expected: filters stay instant, host checks don't stall other hosts, oversized requests don't drop
connections, slow uploads and terminal attaches work cleanly, browser tunnel opens time out at 10 seconds, and stops and
tab changes appear right away.

#### Decision

Nothing else needs a new fix, follow-up, or decision beyond Q1–Q4.

#### Why

Reviewing the plan, its delivery and landing reports, and all ten commits (`#6441`–`#6449`, `#6521`) shows the remaining
known items are already settled or tracked: the double-period launch error was fixed by `replaced-key-keeps-sandboxes`,
the tmux test flake was logged in `#6521`, late whole-environment delete failures are queued in `TODO.md`,
leftover-container wording is in the review queue (`leftover-container-delete-speaks-of-host`), and the remaining
ordered host actions are narrowed in `TODO.md`. The extra rule edits beyond the plan's list (`R-5JX22`, `R-FCWQN`,
`R-48NJ4`, `R-7TRZ7`, and `R-WG0C4`'s summary) match the agreed behavior and the plan's Dependencies section.

Two small loose ends remain outside Q1–Q4, neither justifying a separate plan: `hosts.rs` currently paints a plain SSH
host's slow-removal note in error red (`palette.danger`), which is trivial to make neutral while implementing Q2/Q3; and
an agent's non-tunneled `open_url` (`browser.rs`) still waits on the OS opener without the 10-second limit, though
unlike tunneled opens from the GUI it does not block other actions.

#### What the user would still run into

- An agent's approved request to open a non-tunneled link still waits without a 10-second timeout if the OS browser
  hangs (avoidable by reusing `OPENER_LIMIT` in `browser.rs`, but rare and does not block the app).
- Until Q2/Q3 adjust row styling, a slow plain SSH host removal notice renders in error red (avoidable, small).
- Remaining ordered host actions (such as Launch, Rename, Restart, and tabs on a slow host) can still delay each other
  for up to 20 seconds; these are already tracked in `TODO.md`.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

With Q1–Q4 addressed and the already-tracked follow-ups in place, this plan's nine fixes work as intended: filters
respond immediately, host checks don't stall other hosts, oversized requests stay contained, slow uploads and attaches
work cleanly, tunnel opens time out at 10 seconds, and stops and tab changes appear right away. If I had previously
turned automatic updates off, clicked **Always update**, and immediately quit Farhelm while a host was slow to check,
automatic updates would stay off and **Always update** would still be waiting for me next time I open Farhelm.

#### Decision

Nothing else needs a new fix, follow-up, or decision beyond Q1–Q4.

#### Why

Member B raises a real edge case: keeping **Always update**'s preference save pending in GUI memory (`hosts/status.rs`)
until every host's first planning answer arrives means quitting Farhelm (or a UI session reset) mid-wait discards that
preference save.

Even so, this does not justify a separate follow-up under the council's complexity and rarity principles:

1. **Narrow trigger:** Automatic updates default to on, so this requires turning them off, later clicking the one-time
   **Always update** button, and quitting (or hitting a UI reset) during the planning wait while a host is slow. Before
   `#6449`, the save also waited behind those same slow hosts on the ordered channel and was dropped on quit too.
2. **Small, visible consequence:** No work is lost and no untrue state remains on screen—next time Farhelm opens,
   automatic updates still read off and **Always update** reappears. Similarly, the maintainer's December 24
   silent-failures ruling accepted quitting mid-action as a small limit.
3. **Non-trivial coordination cost:** Saving the preference immediately without letting `automatic::scan` race ahead of
   the user's batch requires new helm-side coordination (a deferred-scan or host-handoff parameter on
   `PUT /api/preferences`, or moving batch orchestration into the helm and changing `R-WG0C4`'s no-fleet-endpoint rule).

All other leftovers from the report are already tracked or settled; the minor red styling on a slow plain-SSH removal
row (`hosts.rs`) can naturally be made neutral alongside Q2/Q3.

#### What the user would still run into

- Quitting Farhelm or hitting a UI reset after clicking **Always update** while a slow host has not yet answered its
  check drops the preference save; fixing it requires helm-side coordination between preference saves and
  automatic-update admission, which isn't worth its complexity for a rare, harmless miss on a non-default one-time
  button (avoidable, small).
- An agent's approved non-tunneled link open still waits without the 10-second browser timeout, though it does not block
  the app (avoidable, small).
- Remaining ordered host actions (Launch, Rename, Restart, tabs) are already tracked in `TODO.md`.

#### Doubts

None.

#### What changed

Nothing changed; I hold Option A. Member B's catch about **Always update** losing its pending save on quit is factually
right, so I added it to the known limits, but it does not outweigh the cross-layer helm/API coordination required to
prevent automatic-update races when the trigger is rare, nothing is lost, and reopening Farhelm shows the button again
honestly.

Option: A Confidence: confident Limits: small
