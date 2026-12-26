# Follow-ups after making session status and activity follow the agent

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of status-follows-the-agent
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes made session status, activity ages, alerts, and warnings track actual agent work more closely: ignoring
window-resize redraws on plain terminals, updating built-in Antigravity (Farhelm) activity times from real work instead
of background restarts, tightening warnings when an agent does not tell Farhelm which conversation to resume on Restart,
making Uninstall refuse while Farhelm is still checking an exited Antigravity (Farhelm) session, silencing stale startup
sounds from remote hosts, fixing late mute expiry and Claude questions that wrap across lines in narrow terminals,
sending phone alerts one at a time, preserving **Mark unread** across restarts, improving failed-deletion hover text,
and showing when notifications were sent. Six follow-up questions came out of reviewing what landed:

1. **Ending post-resize activity suppression early on user input:** To stop terminal redraws after a window resize from
   falsely counting as agent work, Farhelm ignores terminal output for a few seconds after any resize (about four
   seconds on a quiet host, and longer on a host with many live sessions) for plain shells and terminal agents that
   Farhelm watches for screen changes (such as Grok, Pi, Goose, and Cursor). Because clicking to open a session can
   resize its terminal to fit the window, a quick command or prompt typed right after opening an idle session can go
   unnoticed by activity tracking—the session stays idle, its age does not update, and it does not move up the session
   list. Should Farhelm keep ignoring output for that brief window after any resize, end the ignore window immediately
   when you type or paste into the terminal while keeping resize-only redraws ignored, or also try to shorten the ignore
   window when you do not type?
2. **Restarting ended sessions marking them active "just now" and unread:** When you restart an ended Antigravity
   (Farhelm) session—for example, restarting several old sessions after a reboot—the agent's startup messages still
   count as fresh activity. The session jumps to "just now", turns unread with a blue dot, and can play the
   turn-finished sound even though the agent only started up and reloaded its old conversation. Terminal agents have the
   same problem. Should Farhelm leave restart startup messages counting as activity, fix both Antigravity (Farhelm) and
   terminal sessions together in one follow-up so startup and history reload preserve previous age and read state
   without playing a turn-finished sound, or fix Antigravity (Farhelm) sessions now and leave terminal sessions for
   later?
3. **Antigravity (Farhelm) agent dying mid-turn while the host's service was away:** If an Antigravity (Farhelm) agent
   dies in the middle of a turn while its host's Farhelm service is away or restarting, Farhelm dates the session's last
   activity from the moment the service comes back and reads the exit, so the ended session shows "just now" even if it
   died hours earlier. (If the agent dies while the service is already running, the older time stays; by contrast, work
   that actually finishes while the service is away counts from when Farhelm reads the finish so the session's activity
   time moves forward and the reply still turns unread.) Should Farhelm leave this as it is to match finished-while-away
   work, or keep the timestamp of the agent's last recorded work instead of jumping to "just now"?
4. **Stale startup chime when a remote host's service only just started:** Starting the desktop app now silences status
   sounds for what a remote host's first session list brings, preventing stale chimes for events that happened while the
   app was closed. However, in the rare case where the remote host's Farhelm service itself only just started at the
   same moment, its first list does not yet know every session's status, so the real statuses arriving shortly after can
   still play one stale chime. Should Farhelm leave this rare startup timing overlap as it is, or carry a "still
   settling" indicator from the remote host's service to the desktop app so startup sounds wait until initial session
   statuses are known?
5. **Refusals calling an Antigravity (Farhelm) session's process an "agent host":** When Farhelm temporarily cannot
   reach the background process behind an Antigravity (Farhelm) session, **Stop**, **Restart**, **Replace**, **Delete**,
   and bulk **Restart** all say that the "agent host cannot be read right now". Everywhere else in Farhelm, "host" means
   a computer or remote machine, so calling a session's agent process an "agent host" can mislead users into thinking
   their machine connection broke. Should Farhelm leave the "agent host" wording as it is, or change it across all five
   actions (and neighboring Antigravity messages with the same wording) to refer to the session's agent process or
   Farhelm's inability to tell whether the agent is running?
6. **Anything else needed now that these changes have landed:** Considering everything that landed beyond questions 1–5,
   does anything else need a fix or follow-up?

## As the user

1. I click an idle shell (or a Grok, Pi, Goose, or Cursor session) that I last used hours ago, immediately type a short
   command like `git status` and press Enter, read the output, and switch to another session. Later, when I look for
   that session under Recently active, it is still down near the bottom showing its old age—and because opening a
   session only resizes its terminal when the window size changed, it feels flaky. Merely opening or resizing a session
   without typing should stay quiet, but once I type or paste into it, output from my own command should count right
   away.
2. After a reboot, I select eight or ten old sessions—both Antigravity (Farhelm) and terminal agents—and restart them so
   they are ready when I need them. None of them are doing new work; they are only starting up and reloading yesterday's
   conversations. Yet they flash running, jump to "just now", turn unread with a blue dot, and play the turn-finished
   chime. I open them one by one and find nothing new, my real unread sessions are buried in false dots, and the ages
   that told me which session I used last are wiped out.
3. I come back to an overnight Antigravity (Farhelm) job after its host's Farhelm service was down or restarted for a
   while, and the row says Exited with an age of "just now". That makes it look as if the agent ran until the moment I
   returned, or as if reconnecting killed it, when the last evidence of work was actually hours earlier. Seeing the time
   of the last recorded work tells me straight away to look further back.
4. I open the Farhelm desktop app in the morning right as a remote machine's Farhelm service happens to have just
   restarted, and a few seconds later I hear one chime. A session on that server really is waiting for me (or finished,
   if I enabled that sound), just since last night while the app was closed. Nothing on screen is wrong, several late
   changes still make at most one sound, and I would much rather hear one late chime than risk extra startup-suppression
   state accidentally silencing a real new question.
5. I press **Stop** or **Restart** on an Antigravity (Farhelm) session and get an error saying its "agent host cannot be
   read right now". Because "host" means a computer everywhere else in Farhelm, I open Hosts and check my network
   connection even though the machine and its other sessions are fine. I want the message to tell me plainly that
   Farhelm cannot reach this session's agent process (or cannot yet tell whether it is running), what did not happen,
   and to try again shortly.
6. I open an Antigravity (Farhelm) session I last used yesterday and send it a new prompt. The session immediately moves
   to the top of my Recently active list and shows Running, yet its age still says "1d" right beside Running—not only
   while the model thinks, but often for up to a full minute even after it starts replying, because Farhelm normally
   refreshes displayed activity times at most once a minute once a session is already running. Worse, an existing bug
   with that one-minute update interval means that whenever an answer finishes within a minute of the last recorded
   activity time—such as on a quick follow-up prompt, or right after a prompt if sending it updates the activity
   time—switching away can leave the reply without its blue unread dot. Separately, in a Codex or Muse session, I can
   still see a warning that the agent should have told Farhelm which conversation to resume on Restart when I only ran a
   slash command (such as checking status) or pressed Enter while work was already underway.

## Decision

1. **Ending post-resize activity suppression early on user input — confident:** Fix this in a small follow-up so real
   keyboard or paste input sent to a session (ignoring clicks, mouse movements, or simply focusing the pane) ends the
   post-resize ignore window immediately—even if you type the very instant after opening or resizing the session—while
   keeping the short wait for resize-only redraws unchanged when you do not type. Also trying to shorten that passive
   wait was turned down because a session that is already running stays marked running across a resize anyway, and plain
   terminals give no signal when a redraw finishes, so waiting less time risks bringing back false "running" flashes on
   resize.
   - _Limits:_ Spontaneous output from a background job with no user input that starts and finishes within the brief
     post-resize wait (about four seconds on a quiet host, and longer on a host with many live sessions) can still be
     tracked late or missed in the session list (necessary: in a plain terminal, a program redrawing after a resize
     looks identical to ordinary output without user input).
2. **Restarting ended sessions marking them active "just now" and unread — confident:** Fix both Antigravity (Farhelm)
   and terminal sessions together in one follow-up so restarting an ended session and reloading its old conversation
   preserves its previous age and read state and does not play a turn-finished sound, while a prompt supplied at launch,
   typed right away, or genuine new work and questions still count immediately. Fixing Antigravity (Farhelm) alone first
   was turned down because terminal sessions have the exact same problem in the same post-reboot bulk restart workflow,
   and changing only how Antigravity updates its activity time would still leave the spurious turn-finished chime when
   startup finishes.
   - _Limits:_ For terminal agents whose screens Farhelm can only watch for changes, deciding when startup has settled
     relies on the screen going still, so a slow startup with a long pause could still count once, or a custom command
     that immediately begins autonomous work without a prompt Farhelm knows about could be noticed only after the screen
     first settles (necessary for plain terminals where Farhelm cannot distinguish startup drawing from unprompted work;
     small because few users hit it often and real prompts or questions still count immediately).
3. **Antigravity (Farhelm) agent dying mid-turn while the host's service was away — confident:** Fix this in a small
   follow-up so an Antigravity (Farhelm) agent that dies mid-turn while its host's Farhelm service is away keeps the
   timestamp of its last recorded work rather than jumping to "just now", while continuing to show the exit status and
   any available explanation. Recording exact timestamps on every piece of agent output during an outage was turned down
   as disproportionate work for a rare outage-plus-crash coincidence.
   - _Limits:_ If the agent continued working during the outage before crashing, the displayed age reflects the last
     work recorded before the service went away rather than the exact moment it died (avoidable in principle by
     recording timestamps alongside every piece of agent output while the host's service is away; small because the
     host's service is usually away only briefly, an agent rarely dies in that gap, and the older timestamp is honest
     rather than claiming work after death).
4. **Stale startup chime when a remote host's service only just started — confident:** Leave this rare startup timing
   overlap as it is, accepting an occasional single stale chime when the desktop app and a remote host's Farhelm service
   start at the same moment. Passing extra per-session "still settling" state from the remote host's service to the
   desktop app's notification sounds—or adding a fixed startup silence delay—was turned down because it adds complexity
   across components for a rare, harmless chime and risks a worse failure: silencing genuine new alerts.
   - _Limits:_ Starting the desktop app during the few seconds a remote host's Farhelm service is also starting (for
     example, right after an automatic update restarts that service)—or in the brief instant where a remote host
     connects right as the desktop app is loading its initial screen—can still play one stale chime for a session that
     changed while the app was closed (avoidable by carrying per-session settling status through to the desktop app;
     small because it requires rare timing overlap, points to a real session state, plays at most one chime, and is
     unlikely to bother a typical user).
5. **Refusals calling an Antigravity (Farhelm) session's process an "agent host" — confident:** Fix this in a small
   wording follow-up across all five actions—and neighboring user-visible Antigravity messages that misuse "host" the
   same way—so refusals and warnings refer to the session's agent process or Farhelm not being able to tell whether the
   agent is running, instead of calling it a "host", while keeping clear statements of what did not happen, when to
   retry, and any specific recovery advice.
   - _Limits:_ A remote machine whose Farhelm service has not been updated yet keeps showing the old wording until
     updated (necessary because the message text comes from that machine's service). Wording alone also does not add a
     way to force-delete a genuinely hung process where retries never succeed, which is a separate problem (necessary
     for a wording-only fix; small for ordinary transient retries). Similar "terminal host" wording on terminal sessions
     remains until updated separately (avoidable by changing terminal messages at the same time; small).
6. **Anything else needed beyond questions 1–5 — tentative:** Unanimous recommendation (all three council members
   confident): do one small follow-up to update an Antigravity (Farhelm) session's activity time as soon as a newly sent
   prompt actually starts a turn (not when a prompt is merely queued behind an active turn), so a newly running session
   does not sit at the top of the list showing an old age; and leave updating the Uninstall documentation (to mention
   that Uninstall now refuses while Farhelm is still checking an exited Antigravity session) to the next documentation
   update. Two scope points remain open where the three members differed:
   - _Pairing with the existing quick-answer unread bug:_ One member specifically recommends fixing—either first or in
     the same change—the existing bug where an answer finishing within a minute of a recorded activity time fails to
     turn the session unread, warning that updating the session's activity time when a turn starts would otherwise make
     quick answers miss their unread dot more often; the other two members did not address that pairing in their
     proposals.
   - _Codex and Muse missing-conversation warning wording (2–1 against):_ One member also recommends making the Codex
     and Muse warning that the agent should have told Farhelm which conversation to resume conditional on having sent a
     prompt (matching the softer wording used when running Antigravity inside a terminal); the other two members turned
     this down because a fresh Codex or Muse launch without a prompt does not trigger the warning and softening the
     wording would weaken a real warning about a broken agent integration for a rare corner case.
   - _Limits:_ If updating the activity time when a turn starts lands without also fixing the existing one-minute
     quick-answer unread bug, answers that finish within a minute of a prompt can fail to mark the session unread
     (avoidable by fixing that unread bug first or together with the turn-start change; one member treats that pairing
     as important so the fix does not make quick answers worse). Leaving the Codex and Muse warning wording firm can
     still produce an overly definite warning in the rare case of a non-prompt command or Enter pressed during
     already-running work (avoidable by hedging the wording; small according to the 2–1 majority because it is rare and
     hedging weakens a real warning). Other minor edges remain from what landed: an agent thinking silently for a long
     time shows its displayed age counting up (for example, 1m, 2m, 5m) while marked Running (avoidable by refreshing
     the age during silence; small because the row already says Running), a phone alert can be lost if the host
     disconnects while another alert is being sent (avoidable by remembering pending alerts across reconnects; small and
     rare), a very short first turn can briefly delay a missing-conversation warning (necessary when Farhelm checks
     screens periodically; small), and Uninstall documentation lags until the next documentation update (avoidable by
     editing documentation now; small because the refusal message already explains what to do).

## Why

1. Keyboard-driven users routinely open a session and type within a fraction of a second, and clicking a session whose
   terminal is at a different size triggers an attach-time resize. Because the supervisor samples at most 16 terminals
   per 2-second tick (`TICKER_INTERVAL = 2s`, `RESIZE_BASELINE_SAMPLES = 2` in
   `crates/farhelm-supervisor/src/service/ticker.rs`), two suppressed samples can exceed 4 seconds on busy hosts (about
   12 seconds with 40 live sessions), long enough to hide a real command—and `scripts/gui-e2e-smoke.py` hit this during
   landing and had to loop typing lines as a workaround. In `ActivitySample::note_size`, resizes are currently noticed
   only when the ticker polls `terminal.size()`, so simply clearing `resize_baselines` on input would miss keystrokes
   sent before the next tick. Recording the resize on `ActivitySample` when `terminal.resize()` runs (in `handle_attach`
   and `handle_resize`) and clearing `resize_baselines` on non-empty `GridInput::Key`, `Text`, or `Paste` (ignoring
   `Focus` and `Mouse`) in `connection.rs` is a small, clean fix that lets `scripts/gui-e2e-smoke.py` drop its
   workaround loop. Shortening `RESIZE_BASELINE_SAMPLES` below 2 (Option C) is unwarranted: an already-working agent
   already stays `Running` across resizes (`observe_screen` leaves `self.reading` intact without incrementing
   `unchanged_streak`) with 60-second-quantized ages (`ACTIVITY_STAMP_QUANTUM`), and plain terminals have no
   redraw-complete signal after `SIGWINCH`, so fewer samples risk reintroducing false resize activity.
2. Bulk-restarting sessions after a reboot is routine, and wiping out ages while flooding the list with false blue dots
   and chimes destroys the distinction between old and new work right when users need it. Both Antigravity (Farhelm) and
   terminal sessions have the same user-visible bug and are already tracked together in
   `review_feedback_queue/restart-startup-marks-session-unread.md`. Fixing Antigravity alone now (Option C) by removing
   `Doing::starting` from `line_dates_activity` in `crates/farhelm-supervisor/src/direct_agent/runtime.rs` would leave
   side-by-side terminal sessions behaving inconsistently and would not even stop the spurious chime for Antigravity,
   because `sounds/rules.rs` plays `Sound::TurnFinished` on every `Running -> Idle` transition (including startup
   settling into `Ready`). Solving activity dating (`R-R1Z4Y`) and first-settle sound suppression once for both kinds—
   while still letting a launch-time prompt or immediate user input count immediately—is cleaner and avoids revisiting
   the same rules twice.
3. The analogy to work that finished while the supervisor was away does not hold. The maintainer's 2026-12-24 ruling
   accepted dating finished-while-away work to "now" for one reason: a finished turn leaves the session `Idle`, which
   shows a blue unread dot (`Live::IdleUnseen`) that the user would otherwise miss. A mid-turn death leaves the session
   `Exited` or `Error`, and ended rows never show an unread dot (`session_list/status.rs` returns `None` from `live()`,
   and `seen::offered` rejects non-live rows). Meanwhile, live exits and questions asked while away already keep the
   older timestamp. Deleting the four special-case lines in `Core::end_driver`
   (`crates/farhelm-supervisor/src/direct_agent/runtime.rs`) removes complexity, matches live exits and the runtime's
   own `TurnFinished { finished_at_ms: None }`, and updates only `R-R1Z4Y` and one test. Adding timestamps to the stable
   agent-host journal format to capture mid-outage work before death would cost far more than this rare case justifies.
4. Normally a remote supervisor runs independently of the desktop app, so hitting this requires the app to open during
   the remote supervisor's brief startup window (or right after a protocol-changing self-update restarts it) while a
   session also has an unannounced state change for an enabled sound (`TurnFinished` is off by default). The worst
   effect is one late chime pointing at a real waiting or finished session. Closing it requires carrying per-session
   provisional freshness from the supervisor through the helm's UI snapshot (which currently substitutes the previous
   status before the desktop sees the row) into `crates/gui/farhelm-gui/src/sounds/owner.rs` (`R-J5VZS`)—new cross-layer
   state where a mistake could silence a real waiting chime, which is a worse failure. A fixed startup delay would be
   worse for the same reason, and a similar narrow race already exists when a host's first list lands mid-snapshot.
5. In Farhelm, "host" means a computer; calling a session's helper process (`crates/agent-host`) an "agent host" leaks
   an internal architecture name right when an action fails, sending users to check their machine connection and
   contradicting the 2026-12-24 decision (`product-council/decisions/2026-12-24-messages-tell-the-truth.md`). All five
   actions share `retrying_host_refusal_for` in `crates/farhelm-supervisor/src/service/core/direct_agents.rs` (including
   the unsafe-socket-folder arm right below it), and `review_feedback_queue/agent-host-wording-blames-machine.md`
   already tracks neighboring direct-agent messages with the same bug (chat warnings such as "The connection to the
   agent's host was lost", permanent refusals where one message uses "host" for both the process and the computer, and
   teardown errors in `direct_agents.rs` and `session_hosts.rs`). Fixing them together is a small wording change with
   quoted-string test updates, and phrasing it around Farhelm not being able to reach the session's agent process or
   tell whether it is running yet avoids falsely blaming a connection when Farhelm is reconnecting or catching up.
6. Verifying `crates/farhelm-supervisor/src/direct_agent/runtime.rs` and `ticker.rs` confirmed that `Core::on_input`
   starts an immediately dispatched Antigravity turn without updating `last_activity_ms`, unlike queued prompts released
   during recovery (which `#6375` already dates via `before.open.turn != after.open.turn`). In `direct_agents_pass`
   (`ticker.rs:1315-1340`), if a 2-second tick lands while the model is thinking before its first line,
   `Idle -> Running` fires `publish_held_activity` while `last_activity_ms` is still yesterday; when the first token
   arrives moments later, `status_changed` is already false, so the new timestamp waits up to 60 seconds
   (`ACTIVITY_STAMP_QUANTUM`) for the fleet flush. Updating `last_activity_ms` on turn start in `Core::on_input` is
   about 3 lines alongside Q3 under `R-R1Z4Y`. However, Member A flagged a real coupling with
   `review_feedback_queue/quick-answer-never-marked-unread.md`: because Farhelm ignores activity less than a minute
   newer than the last published timestamp, publishing `last_activity_ms` at turn start means any answer finishing
   within 60 seconds of that prompt can fail to mark the session unread unless that finding is fixed first or in the
   same change. On the other items raised: Uninstall docs are already fed by
   `releasing/changelog.d/uninstall-waits-for-unread-agent.md` and updated contracts read automatically by the next
   regular docs refresh (`website/docs-notes.d/README.md`); on Codex and Muse, the 2–1 majority judged that fresh
   launches without a prompt do not enter anchored `Working`, so softening the missing-conversation warning weakens a
   real broken-hook warning for a near-impossible edge case; and the remaining report leftovers (rare lost phone alert
   on disconnect while queued, silent-thinking age, edited-screen narrow Claude test under `R-554ZY`, and pre-existing
   queued findings) need no new follow-up.

## Where the members differed

- **Q1:** In round 1, A and C chose Option B (end suppression on user input while keeping the passive two-sample settle
  window; A initially proposed Enter/paste only while C proposed any keyboard or paste input), and B chose Option C
  (also investigate shortening the passive settle window so an already-working agent's output is not hidden). In round
  2, B moved confidently to Option B once A and C showed that already-working sessions already stay `Running` across
  resizes and shrinking the two-sample settle window without a redraw-complete signal risks reintroducing false resize
  activity; A broadened its trigger from Enter-only to any typing or paste (matching B and C) and agreed with C that the
  remaining spontaneous-output gap is necessary. Best argument against B: spontaneous output from a previously idle
  background job starting right after a resize can still be missed for two samples (longer than 4 seconds on hosts with
  more than 16 live sessions). Result: unanimous confident decision for Option B.
- **Q2:** All three members agreed confidently on Option B in round 1 with no debate needed, all noting that the
  follow-up must also suppress the spurious `Running -> Idle` turn-finished chime on startup and still count launch-time
  or immediate user prompts immediately. Best argument against doing both together: Antigravity exposes its startup
  phase directly while terminal startup requires screen-settle heuristics, so an Antigravity-only change would be
  smaller, but splitting them leaves side-by-side sessions inconsistent and still needs the shared sound fix.
- **Q3:** In round 1, B and C chose Option B (keep the last recorded work timestamp) while A chose Option A (leave as
  is, arguing both timestamps can be wrong in opposite directions and A stays consistent with the 2026-12-24
  finished-while-away ruling). In round 2, A moved confidently to Option B after verifying C's point that ended rows
  never show an unread dot—removing the reason the finished-while-away exception exists—and concluding that "last
  recorded work" is at least a true observation of work while "just now" only records when Farhelm looked. Best argument
  against B: if the agent kept working during a long outage before dying, the saved timestamp is older than its real
  last work. Result: unanimous confident decision for Option B.
- **Q4:** All three members agreed confidently on Option A in round 1 with no debate needed. Best argument against A: A
  noted that automatic remote-host updates restarting the supervisor can make simultaneous startup less rare than pure
  coincidence and that only the final hop from helm to desktop lacks the provisional marker, yet still judged one late
  chime after some updates too small to justify risking regressions in the sound rules.
- **Q5:** All three members agreed confidently on Option B in round 1 with no debate needed. Within Option B, A pointed
  to `review_feedback_queue/agent-host-wording-blames-machine.md` and urged fixing neighboring user-visible Antigravity
  messages that misuse "host" in the same change (a gap C also noted), while B suggested wording around Farhelm not
  being able to tell whether the agent is running yet rather than assuming a connection failure. No member argued for
  keeping "agent host".
- **Q6 (chair correction on script comparison):** In round 1, A and C chose Option A (nothing else needed beyond Q1–Q5,
  with A noting `quick-answer-never-marked-unread.md` as an older nearby finding to triage separately), while B chose
  Option B for three items: (1) date an immediately dispatched Antigravity turn when it starts, (2) make the Codex and
  Muse missing-conversation warning conditional on having sent a prompt, and (3) include the Uninstall check in the next
  docs refresh. In round 2, B withdrew item (3) once A and C confirmed the changelog draft already feeds the regular
  docs refresh, and A and C both moved to Option B on item (1), so the script reported unanimous confident agreement on
  Option B. The chair corrected Q6 to `tentative` because the three members differed on two scope points inside Option
  B: (1) A and C rejected softening the Codex and Muse missing-conversation warning wording, which B still recommended
  (2–1 against); and (2) A specifically paired dating turn-start with fixing
  `review_feedback_queue/quick-answer-never-marked-unread.md` first or in the same change so answers finishing within a
  minute of a prompt still turn unread, whereas B and C did not make that pairing part of their proposal.

## Members' answers

### Q1: A, first answer

#### As the user

I click a shell I last used this morning, type `git status`, read the output and go elsewhere. The row still says "5h"
and hasn't moved up under Recently active. When I look for the shell I just used, it isn't where I expect. It works on
other days, because opening a session only matters here when its terminal has to change size. I'd find that flaky,
though nothing is lost. I'd want my own command to count, always.

#### Decision

Choose B, as a small follow-up. Pressing Enter in a session, including by paste, makes what follows count as work, even
right after opening or resizing it. Redraws alone still count for nothing.

#### Why

What I typed is clear evidence that the change on screen isn't just a redraw. The wait is also longer than the question
says. It is two looks at that session, not four seconds. A host looks at 16 sessions every two seconds, so with 40 live
ones it can take about 12 seconds, enough to hide a real short answer.

The fix is cheap, because Farhelm already recognizes a submitted line at the point where input is delivered. Two details
matter:

- The Enter must be remembered until the next look, because it can arrive before Farhelm notices the new size.
- Focus and mouse signals must not count. Opening a session can send those by itself.

C's extra tuning isn't needed. The rule and the app check changed for this should be updated too.

#### What the user would still run into

Output that I didn't cause, such as one log line in the seconds after a resize, can still be missed. It can't be told
reliably from a redraw. A typical user wouldn't notice.

#### Doubts

The rules accept partial activity tracking for these agents, so leaving it is defensible. But this is new, and shells
are affected too.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I open an old shell, type a command and press Enter. The output appears, but the row keeps yesterday's age and stays far
down the list. I'd want my own typing to count at once, as it does at any other moment. I'd also want merely opening the
session not to count.

#### Decision

Choose B, as a small follow-up. As soon as I type or paste into a session, what follows counts as work, even right after
it was opened or resized. The waiting period for redraws alone stays as it is.

#### Why

All three of us agree on the fix. The open point is whether to shorten the waiting period too, and I wouldn't:

- **It has a reason.** The first look after a resize can still catch the old screen or a half-drawn one, so Farhelm sets
  two aside. Fewer looks could bring back the false "running" that this plan fixed.
- **It costs little once typing counts.** An agent already shown as running stays running through a resize. Only output
  that nobody asked for, starting in those few seconds, shows late or is missed.

The typing must be remembered until Farhelm's next look, because it can arrive before Farhelm notices the new size. The
app check should go back to typing one line.

#### What the user would still run into

Output that I didn't cause, starting within a few seconds of a resize, can show late, or not at all if it also ends
then. On a host with many sessions this lasts longer. A plain terminal gives no reliable way to tell such output from a
redraw.

#### Doubts

None.

#### What changed

- I had suggested that only Enter should count. The others' "any typing or paste" is better, because typing counts at
  other times too, and some programs act on a single key.
- Member B's best argument was that a working agent can produce output without input. The code already keeps such an
  agent running, so that doesn't justify C.
- I now call the limit necessary, for the reason Member C gives.

Option: B Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I switch to an old shell, press Up and Enter to repeat a command, and switch back to another session. Later I look for
that shell among my recently active sessions. It's still down near the bottom, showing yesterday's age. I saw the
command run. Why would I have to wait before typing it?

#### Decision

Count output following deliberate terminal input immediately. Also shorten the period in which a resize alone can hide
genuine work, while keeping an idle session quiet when I merely open it.

#### Why

Typing immediately after switching sessions is ordinary keyboard use. The automated check reproduced exactly that.
Repeating the command until it counts is a particularly poor substitute for testing the behavior users want.

Four seconds isn't an upper bound. The supervisor samples at most 16 terminals per tick, so the two ignored samples can
cover considerably longer on a busy host.

The fix needs to remember input even when it arrives before the sampler first notices the resize. Focus reports and
automatic terminal replies shouldn't qualify. Input should allow subsequent output to count without itself declaring the
agent busy.

I'd also investigate ending the settling period sooner once the redraw is complete. An agent already working can produce
genuine output without further input.

#### What the user would still run into

A program can redraw and produce new output at the same time. With only the resulting screen to observe, Farhelm
sometimes can't distinguish them. A command that leaves the sampled screen unchanged can still go unnoticed.

#### Doubts

How much the settling period can safely shrink needs measurement. The input fix is worthwhile independently.

Option: C Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

I open a shell I last used this morning, run `git status`, and switch away. Later I look for it under Recently active.
It still says five hours ago and hasn't moved. I saw the command run. I shouldn't have to wait before typing just
because the window changed size.

#### Decision

End resize suppression as soon as I type or paste into the terminal. Count subsequent output normally. Keep the existing
redraw protection when I merely open or resize a session.

#### Why

Opening a session and immediately typing is routine. The automated check reproduced the problem, and the delay can
exceed four seconds on hosts with more than 16 live terminals.

Remember the order of resize and input even when both happen before the next sample. Exclude automatic focus and mouse
reports. Restore the automated check that expects one command to move an idle session up the list.

Shortening the settling period without input would trade missed activity for more false activity. We have evidence for
fixing the former after deliberate input, but little evidence for choosing a better general duration.

#### What the user would still run into

A background job that produces its only output during the settling period can still go unnoticed. A terminal redraw and
genuine output can look identical. Shortening the period could reduce this risk, but the job would have to finish its
visible work just as I resize or open its session. I'd leave that tradeoff alone.

#### Doubts

None.

#### What changed

A and C persuaded me that tuning the settling period is a separate problem without a demonstrated improvement. The input
fix addresses the ordinary failure directly.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I click an idle shell or a Goose, Pi, Grok, or Cursor session in my list—maybe one I haven't opened since resizing my
window or opening the app—and immediately type a quick command or prompt and hit Enter. The command runs right in front
of me, yet the session stays Idle, its age stays hours old, and it doesn't move up the activity list. If I quickly
switch to another session after firing that command, I lose track of it at the bottom of the list or think nothing
happened. Just opening or resizing a session without typing shouldn't look like work, but once I actually type into it,
output from my command should count immediately.

#### Decision

Fix this in a small follow-up so real keyboard or paste input sent to a session ends the post-resize suppression
immediately, allowing commands typed right after opening or resizing a session to count as activity while resize-only
redraws stay ignored.

#### Why

Keyboard-driven users routinely open a session and type within a fraction of a second, and clicking a newly created or
differently sized session triggers an attach-time resize. Two 2-second samples (longer when more than 16 sessions share
the sampling budget) is far too long to swallow real work; Farhelm's own real-app smoke test hit this on its first try.

One implementation detail matters: `ActivitySample::note_size` currently runs only when the ticker polls
`terminal.size()`, up to two or more seconds later. Simply clearing `resize_baselines` on input would miss keystrokes
sent before the next tick, which would then see the new size and re-arm suppression. Recording the resize on
`ActivitySample` when `terminal.resize()` runs (in `handle_attach` and `handle_resize`) and clearing `resize_baselines`
on non-empty `GridInput::Key`, `Text`, or `Paste` (ignoring `Focus` and `Mouse`) in `connection.rs` is a small, clean
fix—and lets `scripts/gui-e2e-smoke.py` drop its workaround loop.

#### What the user would still run into

Spontaneous output from a background job with no user input within about 4 seconds of a resize (longer on busy hosts)
can still be delayed or missed if it finishes inside two samples. This is necessary: in a plain terminal, a program's
`SIGWINCH` redraw is ordinary terminal output, indistinguishable from spontaneous output without user input.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: C, final answer

#### As the user

I click an idle shell or a Goose, Pi, Grok, or Cursor session in my list—maybe one I haven't opened since resizing my
window or opening the app—and immediately type a quick command or prompt and hit Enter. The command runs right in front
of me, yet the session stays Idle, its age stays hours old, and it doesn't move up the activity list. Just opening or
resizing a session without typing shouldn't look like work, but once I actually type into it, output from my command
should count immediately.

#### Decision

Fix this in a small follow-up so real keyboard or paste input sent to a session ends the post-resize suppression
immediately, allowing commands typed right after opening or resizing a session to count as activity while resize-only
redraws stay ignored. Do not add extra tuning to shorten the passive resize settle window.

#### Why

Keyboard-driven users routinely open a session and type right away, and clicking a newly created or differently sized
session triggers an attach-time resize; with more than 16 live sessions, two suppressed samples can span far more than 4
seconds. Recording the resize on `ActivitySample` when `terminal.resize()` runs (in `handle_attach` and `handle_resize`)
and clearing `resize_baselines` on non-empty `GridInput::Key`, `Text`, or `Paste` (ignoring `Focus` and `Mouse`) in
`connection.rs` fixes this cleanly and lets `scripts/gui-e2e-smoke.py` drop its workaround loop.

Member B's extra scope in Option C does not hold up against the code and terminal mechanics. First, an agent that is
_already working_ already stays `Running` across a resize (`observe_screen` leaves `self.reading` in place and does not
increment `unchanged_streak`), and its activity stamp is quantized to 60 seconds (`ACTIVITY_STAMP_QUANTUM`), so two
suppressed samples are invisible while working. Second, plain terminals provide no "redraw complete" signal after
`SIGWINCH`; shrinking `RESIZE_BASELINE_SAMPLES` below 2 risks reintroducing false Running flashes whenever a tick lands
between `resize()` and the program's redraw.

#### What the user would still run into

Spontaneous output from a background job with no user input within two samples of a resize can still be delayed or
missed if it finishes inside that window. This is necessary: in a plain terminal, a program's `SIGWINCH` redraw is
ordinary terminal output, indistinguishable from spontaneous output without user input.

#### Doubts

None.

#### What changed

Held Option B. Member B's argument for also shortening the passive settle window—that an already-working agent produces
output without further input—doesn't apply in practice because working sessions already remain Running across resizes
with 60-second-quantized ages, and shrinking the 2-sample settle window without a redraw-complete signal risks bringing
back false resize activity.

Option: B Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

My machine rebooted overnight. I mark eight old sessions and restart them. A little later many are blue, as if there
were answers to read, and all say they were active just now. I open them one by one and find nothing new. I also can't
see any more which one I used last. I'd be annoyed, and I'd trust the blue mark less.

#### Decision

Choose B. Starting up and reloading an old conversation changes neither the age nor the unread mark, and plays no
finished sound. This holds for Antigravity (Farhelm) and terminal agents alike. Work that a restart really begins still
counts.

#### Why

Restarting several sessions after a reboot is ordinary use, and the false marks come in bulk. The unread mark is the
main sign that an agent has something for me, and the lost ages can't be recovered.

The plan's own goal was that a restart of Farhelm shouldn't look like activity. A restart of the agent is the same thing
to a user. Fixing only Antigravity (C) would make two sessions side by side behave differently for no reason I could
guess.

The open finding already describes a workable fix: count nothing in a restarted session until it has first settled,
unless the restart carried a prompt.

#### What the user would still run into

For agents whose screens Farhelm can't read, "settled" is a guess from the screen being still. A slow start with a long
pause could still count once. Removing that would need screen recognition for each of those agents. Few users would hit
it often.

#### Doubts

If I type a prompt before the agent has settled, that must count as work. The fix should treat my Enter as the end of
startup, like Q1.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

After a reboot I restart a dozen sessions. I expect to pick up where I left off. Instead, several turn blue, their ages
all look alike, and I hear the finished sound. I open them looking for replies and find the same conversations I read
yesterday. The one session with an actual new reply is harder to find.

#### Decision

Fix both kinds of session together. Restarting and reloading history should preserve the previous activity time and read
state, and shouldn't play a finished sound. New work and genuine questions should count immediately.

#### Why

Restart is an especially bad time to destroy the distinction between old and new work. People restart several sessions
together precisely when they need help remembering where they were.

The existing review finding covers both cases. Antigravity exposes its startup phase directly. Terminal startup is
harder to recognize, but that warrants different detection behind the same user-facing rule.

The finished sound needs separate attention. It follows a transition from Running to Idle, independently of whether the
activity time changed. Preserving the timestamp alone won't fix it.

I wouldn't simply ignore everything until the first idle screen. A prompt sent immediately after restarting, including
one supplied at launch, must still count.

#### What the user would still run into

Some terminal agents can resume work automatically while displaying what looks like ordinary startup output. Without any
distinguishing signal from the agent, Farhelm may occasionally classify that incorrectly. A real question should still
get its waiting mark and alert whenever Farhelm recognizes it.

#### Doubts

None about the desired behavior. The terminal cases need examples covering immediate input and automatic continuation.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

After a reboot, I restart several old sessions—both Antigravity (Farhelm) and terminal agents—so they are ready when I
need them. None of them are doing new work; they are just starting up and reloading their old conversations. Yet every
one of them flashes Running, then turns unread with a blue dot, jumps to "just now", and plays the turn-finished chime.
Now my real unread sessions are buried in false badges, and the ages that told me which session I last used are wiped
out.

#### Decision

Plan one follow-up (triaging the existing review finding) to fix both Antigravity (Farhelm) and terminal sessions
together so restarting an ended session and reloading its history does not reset its age, mark it unread, or play a
turn-finished chime.

#### Why

Restarting old sessions after a reboot is a routine bulk workflow, so leaving this broken (Option A) creates noisy false
unreads and chimes whenever users recover from a restart.

Fixing Antigravity alone now (Option C) is incomplete in two ways. First, terminal sessions have the exact same
user-visible bug in the exact same workflow, and both are already tracked together in
`review_feedback_queue/restart-startup-marks-session-unread.md`; fixing the pattern once keeps `R-R1Z4Y` and behavior
consistent across agents. Second, removing `Doing::starting` from `line_dates_activity` in `direct_agent/runtime.rs`
alone wouldn't even stop the spurious chime for Antigravity, because `sounds/rules.rs` plays `Sound::TurnFinished` on
every `Running -> Idle` transition, including startup settling into `Ready`. Solving activity dating and first-settle
sounds together for both session kinds is cleaner and avoids revisiting the same rules twice.

#### What the user would still run into

Once the follow-up lands, a terminal session launched with a custom command that immediately starts autonomous work
without Farhelm knowing a prompt was passed could delay noticing that work until the screen first settles. That is
necessary for unstructured terminals, where Farhelm cannot tell startup drawing from unprompted work.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

I can barely construct this. An Antigravity (Farhelm) agent is working, Farhelm's service on that host is away, and the
agent dies in that gap. I come back to "Exited" and "just now". Usually the service is away only for the moments of an
update or restart, so "just now" is about right. After a long outage I might think the agent died a minute ago. The row
still correctly says that it ended.

#### Decision

Choose A. Leave it as it is.

#### Why

It takes two unlikely things at once, and the harm is a misleading age on a session that is correctly shown as ended.

B isn't clearly more truthful. The saved time comes from before the service went away. If the agent worked for another
hour and then died, B would show an age that is an hour too old. So both choices can be wrong, in opposite directions.

A also follows what the maintainer decided for work that finished in the same gap. Treating an agent that finished and
one that died differently would be harder to explain.

#### What the user would still run into

After a long outage, the age can be too recent. Nothing fundamental requires that. Removing it would mean having the
process that keeps the agent running record times, and passing them on. The plan put that at about twice the work of
this fix. A typical user wouldn't run into it, because the service is rarely away for long and the agent would have to
die in exactly that time.

#### Doubts

If those times are ever recorded for another reason, this case and finished work should both use them.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I come back to an overnight job and it says "Exited" and "just now". I'd think that it worked until this minute, or that
my coming back killed it. An older time would tell me to look further back.

#### Decision

Choose B. An Antigravity (Farhelm) agent that died in the middle of its work while Farhelm's service was away keeps the
time of its last recorded work.

#### Why

The exception for finished work exists so that an unread answer gets its blue mark. A session that has ended never shows
that mark, so "just now" gains the user nothing here.

B is also the more consistent rule. An agent that dies while Farhelm is watching already keeps its older time. So do a
question asked while the service was away and work still going on when it returns. Finished work would be the only
exception, with a reason the user can see.

The fix removes a few lines and adds no new state. The written rule and one test that expects the present behavior must
change with it.

#### What the user would still run into

If the agent went on working during the outage, the age is older than its real last work. Removing that would need the
process that runs the agent to record times, which isn't worth it for this case. A typical user wouldn't meet it,
because the service is usually away only briefly and the agent would have to die in that time.

#### Doubts

The case is rare, so this has low priority.

#### What changed

I chose A because both times can be wrong and because of the decision about finished work. I checked Member C's point
about the unread mark, and it is correct: ended sessions show none, so that decision's reason doesn't apply. My other
argument was weaker than I thought. "Last recorded work" may be old, but it is true, while "just now" describes when
Farhelm looked.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I come back to an overnight job and find that the agent exited. Its age says “just now.” I assume it was working until I
got back, perhaps even that reconnecting caused it to die. In fact, the last evidence of work might be hours old. That
matters when I'm trying to establish what happened.

#### Decision

Keep the last recorded activity time when Farhelm discovers that an agent died mid-turn. Keep showing the exit and any
available explanation.

#### Why

The maintainer's earlier decision protects a completed reply from going unnoticed. There's a material difference here.
An exited session displays an ended-state icon rather than the blue unread dot an idle session would get. Dating the
exit as fresh activity doesn't buy the same visible reminder.

An exit observed live already leaves the activity time alone. Moving the supervisor's return a moment earlier or later
shouldn't change the apparent work history by hours.

The runtime already distinguishes a replayed exit from a live one and a completed turn from a turn cut short by process
death. This is a narrow change. Keep the existing treatment of actual completion and newly dispatched prompts.

#### What the user would still run into

The saved time can predate work the agent did while the supervisor was away. Existing records don't contain the missing
times. Future runs could do better if the process recording the output also recorded when it arrived. That extra work
seems disproportionate to the combination of a supervisor outage and an agent dying mid-turn.

#### Doubts

An interrupted turn can leave useful partial output. I'd reconsider if changing the age were the only effective way
users learned of it.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I return to an overnight job after its host's Farhelm service has been down. The session says Exited and “just now.” I
think the agent worked until I came back, or perhaps that reconnecting caused it to die. I'd rather see when Farhelm
last knew it was working.

#### Decision

Keep the last recorded work time when Farhelm discovers that an Antigravity agent died mid-turn. Continue showing the
exit and any available explanation.

#### Why

The maintainer accepted an inaccurate age for work completed during an outage so the finished reply would turn unread.
An exited session can't show that blue unread dot. Giving it a fresh age loses useful information without providing the
same benefit.

The runtime already distinguishes a completed turn from one cut short by the process ending. An exit observed live
preserves the previous activity time. Applying that rule to a recovered exit also removes a special case.

#### What the user would still run into

The saved time can be too old if the agent continued working during the outage. Recording timestamps alongside the
agent's output would improve that for future runs. I wouldn't change the recording format solely for a substantial
outage during which an agent also dies mid-turn.

#### Doubts

None.

#### What changed

A's strongest point is that both timestamps can be wrong. I agree, but only one represents an observation of actual
work. C also confirmed that the ended row gets no visible unread reminder. That removes the principal reason for using
the recovery time.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

An Antigravity (Farhelm) agent was working on a turn when its host's service restarted or went down for a while, and the
agent crashed mid-turn during that outage. When Farhelm comes back hours later and reads the exit, the ended session
says it was active "just now", even though it actually died hours ago. Because the session has ended, there is no unread
dot to gain from faking a fresh timestamp—showing "just now" is just misleading when I'm scanning my session list to see
what happened recently.

#### Decision

Fix this in a small follow-up so an Antigravity (Farhelm) agent that died mid-turn while its host's service was away
keeps the timestamp of its last recorded work instead of jumping to "just now".

#### Why

Checking the code shows the analogy to "work finished while away" does not hold. The 2026-12-24 ruling accepted dating
finished-while-away work to "now" for one reason: a finished turn leaves the session `Idle`, and `Idle` rows show an
unread dot (`Live::IdleUnseen`), which the user would otherwise miss. A mid-turn crash leaves the session `Exited` or
`Error`, and ended rows never show an unread dot (`session_list/status.rs` returns `None` from `live()` for ended
statuses, and `seen::offered` rejects non-live rows).

So the four lines in `Core::end_driver` (`direct_agent/runtime.rs`) buy zero unread visibility while fabricating a "just
now" age—even contradicting the runtime's own `TurnFinished { finished_at_ms: None }` for replayed exits. Removing them
simplifies the code and makes replayed exits match live exits.

#### What the user would still run into

If the agent produced output during the outage before dying, its shown age reflects the last work recorded before the
service went away rather than the moment it died. That is avoidable in principle by adding timestamps to the agent
host's journal records, but changing the stable agent-host binary and wire contract for a rare outage-crash case isn't
worth the complexity, and the older timestamp is still honest and small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

An Antigravity (Farhelm) agent was working on a turn when its host's service restarted or went down for a while, and the
agent crashed mid-turn during that outage. When Farhelm comes back hours later and reads the exit, the ended session
says it was active "just now", making it look like the agent died the moment I reconnected rather than hours ago.
Because the session has ended, there is no unread dot to gain from faking a fresh timestamp—showing the last recorded
work time is far more honest when I'm figuring out what happened.

#### Decision

Fix this in a small follow-up so an Antigravity (Farhelm) agent that died mid-turn while its host's service was away
keeps the timestamp of its last recorded work instead of jumping to "just now".

#### Why

Member A's strongest points are that this is rare, that the saved time can also be too old if the agent kept working
before dying, and that it matches finished-while-away work. None justifies keeping the current behavior once we check
the code:

1. **The analogy to finished work doesn't hold.** The 2026-12-24 ruling dated finished-while-away turns to "now" for one
   reason: a finished turn leaves the session `Idle`, which shows a blue unread dot (`Live::IdleUnseen`). In the same
   ruling, a question asked while away kept the older time because `Waiting` already alerts the user. Likewise, a
   mid-turn death leaves the session `Exited` or `Error`, which never shows an unread dot (`session_list/status.rs`
   returns `None` from `live()`, and `seen::offered` rejects non-live rows).
2. **Keeping the last recorded time is strictly more honest.** An older time never claims activity _after_ the agent
   died, and for short restarts both times are seconds apart anyway.
3. **The fix removes complexity.** Deleting the four special-case lines in `Core::end_driver`
   (`direct_agent/runtime.rs`) makes replayed exits match live exits and `TurnFinished { finished_at_ms: None }`,
   satisfying Principle 8's exception for extremely simple fixes.

#### What the user would still run into

If the agent produced output during the outage before dying, its shown age reflects the last work recorded before the
service went away rather than the exact moment it died. Adding timestamps to agent-host journal records could avoid this
in principle, but changing the stable agent-host binary and wire contract for a rare outage-crash case isn't worth the
complexity, and the older timestamp is honest and small.

#### Doubts

None.

#### What changed

Held Option B. Answered Member A's arguments on rarity, consistency with finished work, and timestamp accuracy: ended
rows have no unread dot to justify a fabricated "just now", live exits already keep the saved time, and the fix
literally deletes special-case code.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I open Farhelm in the morning and hear one chime. A session on my server really is waiting for me, but it has been since
last night. I'd glance at the list, see the red dot and get on with it. I doubt I'd notice that the chime was late.
Several late changes seen together still make only one sound.

#### Decision

Choose A. Leave it.

#### Why

The chime is old news, but it isn't false. It points at a session that is waiting, or, if I turned that sound on, one
that has finished. Turn finished is off by default.

It may be less rare than the question suggests. Farhelm updates remote hosts by itself, which restarts their service.
When an update changes how the app and host talk to each other, the first list the app gets could come from a service
that has only just started. I inferred that from the rules and didn't test it. Even so, it would be about one chime
after some updates.

The fix may also be smaller than described. The host already tells the main Farhelm process that a status isn't known
yet, and only the last step to the window lacks it. It would still add another "not known yet" state to the sound rules,
and a mistake there could silence a chime I need. That is the worse failure.

#### What the user would still run into

An occasional late chime at startup. Nothing fundamental requires it. Removing it means passing that marker on to the
window and keeping such sessions silent until their status is known. A typical user wouldn't be bothered.

#### Doubts

If people report a chime after every update, it is worth doing.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I open Farhelm and hear the waiting sound. I look for a new question and discover one that was already waiting when I
last checked the remote machine. It's distracting, but the question is real and I can answer it. I'd be more bothered if
a new question went silent because another session on that machine was slow to come back.

#### Decision

Keep the current startup suppression. Leave the occasional stale sound when the remote supervisor has just started.

#### Why

Normally the remote supervisor runs independently of the desktop app. This requires it to be gathering its initial
evidence when the app opens, and a recovered status must differ from the cached one in a way that produces an enabled
sound.

There's also a cost to waiting longer. Different sessions become reliable at different times. One unresponsive agent
shouldn't silence the rest of its host. The helm already knows when a supervisor supplies a provisional status, but it
substitutes the previous status before the desktop sees the row. A thorough fix would preserve that distinction through
to the sound rules for each session.

That's considerable additional state to prevent an occasional misleading cue. A fixed startup delay would be worse
because it would also silence genuine changes.

#### What the user would still run into

An old waiting or finished sound can play on startup. A similar race exists if a host's first list arrives while the
helm is assembling the desktop update. Removing both would require carrying the freshness of each status with the update
that supplies it. Neither affects the underlying session.

#### Doubts

I'd revisit this if a common deployment starts remote supervisors whenever the desktop connects.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I open the Farhelm desktop app and expect it to start quietly without chiming for work that finished while the app was
closed. Suppose at the exact same moment I launch the app, a remote machine's Farhelm service also happens to have just
restarted, and one of its sessions had changed state while the app was closed. A few seconds later, once that remote
service finishes checking its sessions, I hear one stale chime. Nothing is broken, no status on screen is wrong, and I
would almost never hit this timing coincidence.

#### Decision

Leave this rare startup race as it is, accepting an occasional single stale chime when the desktop app and a remote
host's service start at the exact same moment.

#### Why

This requires two independent events to coincide within a few seconds: starting the desktop app right as a remote host's
supervisor is itself still in its initial startup window, while a session on that host also has an unannounced state
change from while the app was closed. The worst consequence is a single harmless chime.

Closing it requires carrying a new provisional-list or settling marker from the remote supervisor through the helm's UI
channel to the desktop app—new cross-layer state and wire surface for a tiny edge case. Meanwhile, an analogous narrow
race already exists when a host's first list lands between the helm's session and host reads. Under our principles,
investing cross-component complexity in a rare two-things-at-once race with a trivial consequence is not worth it.

#### What the user would still run into

Starting the desktop app during the few seconds a remote host's service is also starting can still play one stale chime
(as can the narrow window where a host's first list lands mid-snapshot). Carrying a settling marker from supervisor
through helm to the app would remove the supervisor-startup case, so it is avoidable, but a typical user would rarely
encounter it or be bothered.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I press Stop on an Antigravity session and read that its "agent host cannot be read right now". In Farhelm a host is a
computer, so I check my connection and the Hosts list. Everything there is fine. I've lost some minutes and still don't
know what is wrong. I'd want to read that Farhelm can't reach this session's agent, that nothing was stopped, and that I
should try again shortly.

#### Decision

Choose B, but for every message a user can see that uses "host" this way, not only the one sentence. For example:
"Farhelm can't reach this session's agent process right now, so nothing was stopped; try again shortly."

#### Why

The maintainer already agreed that messages which mislead should be corrected, including one thing called by two names.
The advice here is right, but the word sends people to the wrong place just when something isn't working.

The question says this isn't tracked, but it is. The review queue has `agent-host-wording-blames-machine.md`, which
covers more:

- warnings in the chat, such as "The connection to the agent's host was lost"
- the refusals for an agent process that Farhelm can't use at all, one of which uses "host" for both the process and the
  computer

Changing only the shared sentence would leave the same confusion next door. This is wording, with some tests that quote
it. That finding should be settled by the same change.

#### What the user would still run into

None from the decision itself. A host that hasn't been updated yet keeps its old words until it is, because the text
comes from there.

#### Doubts

Similar findings exist for terminal sessions ("terminal host"). They should use the same words, but needn't hold this
up.

Option: B Confidence: confident Limits: necessary

### Q5: B, first answer

#### As the user

I restart several marked sessions. One fails because its “agent host cannot be read.” The other sessions on that host
are fine. I open Hosts to investigate the connection, but there's nothing there to fix. I want to know which session
failed, whether anything happened to it, and what to try next.

#### Decision

Change all five actions to say that Farhelm can't currently tell whether the session's agent is running. State what
didn't happen to that session and when to retry.

#### Why

“Host” already has a useful meaning in Farhelm. Reusing it for another thing sends the user to the wrong place.

I'd be slightly more precise than the proposed example. Farhelm can be reconnecting, catching up, or unable to restore
the information it needs even when the process answers. “Farhelm can't tell whether this session's agent is running yet”
covers those cases without diagnosing a connection failure.

The actions share the wording. Keep the specific instructions when there's a known folder problem, and keep the
distinction between an individual refusal and a batch in which other sessions may have restarted. This follows the
maintainer's decision to make messages truthful with the smallest useful correction.

#### What the user would still run into

A genuinely hung process can make repeated retries useless. The separate review finding about being unable to delete
such a session deserves its own resolution. Wording alone can't provide the missing recovery action. That situation
requires a persistent failure, so it shouldn't affect ordinary retries.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I click Stop, Restart, Replace, Delete, or bulk Restart on an Antigravity (Farhelm) session while Farhelm temporarily
can't reach that session's background process. The error tells me that the session's "agent host cannot be read right
now". Everywhere else in Farhelm, "host" means a computer—my laptop or a remote server—so reading "agent host" makes me
think my remote machine disconnected, when the machine is fine and only that one session's agent process isn't
answering.

#### Decision

Fix this in a small wording follow-up across all five actions so the refusal refers to the session's agent process (for
example, "Farhelm can't reach this session's agent process") instead of "agent host".

#### Why

In Farhelm, "host" is an established user-facing word for a machine. Calling a session's helper process an "agent host"
leaks an internal architecture name (`crates/agent-host`) in a misleading way right when something has gone wrong, which
is when users read messages closely. Even this plan's own changelog fragment
(`releasing/changelog.d/uninstall-waits-for-unread-agent.md`) already described the message as "its agent process can't
be reached right now", showing how unnatural the current wording is.

All five actions share one helper (`retrying_host_refusal_for` in
`crates/farhelm-supervisor/src/service/core/direct_agents.rs`), so fixing it—including the unsafe-socket-folder arm
right below it in the same function—is a tiny, low-risk wording change consistent with the 2026-12-24 decision that
messages should tell the truth plainly.

#### What the user would still run into

Other, much rarer direct-agent failure messages (such as permanent refusals when a process was started by a newer
Farhelm, or teardown errors in `direct_agents.rs` and `session_hosts.rs`) also still say "agent host". Replacing them in
the same small wording sweep would avoid that; left alone, it is avoidable but small because those failures are far
rarer than transient retrying refusals.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I went through what I'd meet after this plan: opening and resizing sessions, restarting the app, muting, marking unread,
changing models, deleting, uninstalling. Apart from Q1 to Q5, I found one new thing that might stop me. Uninstall can
refuse over a session that shows as exited. The message explains that Farhelm is still checking, says to wait and try
again, and says to reboot if it keeps happening. That is enough for me to get on.

#### Decision

Choose A. Nothing else needs to happen because of this plan.

#### Why

I looked at the report's other leftovers, and none needs new work:

- **The docs page on Uninstall is incomplete.** The next docs refresh reads the changelog drafts, and this change has
  one that explains it. A separate note would be optional.
- **An agent that thinks silently shows as running with an old age.** Both are true, and it was so before.
- **A phone alert can be lost if the connection drops while it is queued.** That needs a drop at just the wrong moment,
  and the session still shows as waiting in the app.
- **The missing-conversation warning can still follow a mere command in an Antigravity terminal session.** Farhelm can't
  tell there, and the warning now says so.

One nearby problem matters more than these, but it is older and already queued: an answer that finishes within a minute
of the last recorded activity may never be marked unread (`quick-answer-never-marked-unread.md`). It should be triaged
on its own, and fits well beside Q2.

#### What the user would still run into

The rare lost phone alert above. Removing it would mean remembering queued alerts across a reconnect. A typical user is
unlikely to meet it.

#### Doubts

The narrow Claude question was tested only with an edited screen, not a real one. I read the code and report and ran
nothing.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I send a prompt to an Antigravity (Farhelm) session I last used yesterday. It turns to Running, but the age can still
say "1d", sometimes for up to about a minute. I'd find that odd. What would bother me more: I send a short prompt,
switch away, and the answer arrives 45 seconds later without ever being marked unread.

#### Decision

Choose B, for one follow-up with two parts that belong together. A prompt that starts work sets the age at once, and an
answer that finishes within a minute of that still turns the session unread.

#### Why

Member B's first item is real. A prompt sent to an idle agent doesn't move the age until the agent writes something, and
that can then wait for an update that goes out once a minute.

But fixing only that would do harm. Farhelm ignores activity less than a minute newer than the time it last published.
If the prompt sets that time, any answer finished within the next minute would never be marked unread. Today many of
those are. The existing finding `quick-answer-never-marked-unread.md` describes this flaw and must be fixed first or in
the same change.

I wouldn't do Member B's other items:

- **Codex and Muse warning:** a false one now needs work that isn't due to a prompt, which is rare. Softer words would
  weaken the warning when it is right.
- **Uninstall docs:** the next refresh already reads the changelog draft about it.

#### What the user would still run into

- An agent that thinks for long without writing shows an age that grows while it runs. Removing that would mean
  refreshing the age during silence. It is harmless, because the row says Running.
- A phone alert can be lost if the connection drops while it is queued. That is rare, and removing it would mean
  remembering alerts across a reconnect.

#### Doubts

I read this in the code and didn't run it. Both parts are older than this plan, so they could also be handled when that
finding is triaged.

#### What changed

I had chosen A and mentioned the unread problem only in passing. Checking Member B's first item showed me that it is an
everyday case, and that its obvious fix would make the unread problem worse.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I send a new prompt to an Antigravity session I last used yesterday. It says Running, but its age still says yesterday
while the agent thinks. Elsewhere, I can get a warning that Codex or Muse should already have reported a conversation
when I've only used a command. Both make me wonder whether my session is working properly.

#### Decision

Date a new Antigravity turn when it starts, even before the first reply. Make the Codex and Muse warning conditional on
having sent a prompt, and include the extra Uninstall check in the next documentation refresh.

#### Why

Farhelm already knows when it starts a turn. An immediately dispatched prompt records that time but doesn't advance
activity until the agent writes. A queued prompt released by recovered output does advance it. Apply the same rule to
both, excluding prompts still queued. There's no need to keep refreshing the age during silence.

The warning now waits for recognizable work, which is useful. But the code explicitly accepts work already underway when
Enter was pressed. That doesn't prove a prompt was sent. Reuse the conditional wording already adopted for Antigravity
while retaining the relevant troubleshooting advice.

The host-management and uninstall guides should explain why even a session showing Exited can temporarily prevent
removal. Keep the safeguard itself.

#### What the user would still run into

A short turn can escape screen sampling, delaying a missing-report warning. A phone alert can disappear if its host
disconnects while another alert is being sent. Removing that latter gap would require remembering pending waits across
reconnects and checking them again. Given the overlapping events required, I'd leave it.

#### Doubts

The age correction predates this plan, but it belongs with the same activity rule and is inexpensive to address.

Option: B Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

I send a prompt to an Antigravity session I last used yesterday. The conversation shows how long the new turn has been
running, but the sidebar still says yesterday. Separately, I can get a warning that Codex or Muse should already have
reported a conversation even though I've only used a command. Both make me wonder whether Farhelm understood what
happened.

#### Decision

Date an Antigravity turn when it starts, including one sent immediately. Make the Codex and Muse missing-conversation
warning conditional on having sent a prompt. Leave the Uninstall documentation to the usual refresh.

#### Why

Farhelm already records when a turn starts. It advances activity when recovered output releases a queued prompt, but an
immediately dispatched prompt waits for the agent's next line. Use the known start time in both cases. A prompt still
queued shouldn't count, and silent thinking needs no recurring updates.

The Codex and Muse warning accepts work already underway when Enter was pressed, or work caused by a command. Neither
establishes that a prompt was sent. Keep the improved timing and use the conditional wording already adopted for
Antigravity, retaining the appropriate troubleshooting advice.

#### What the user would still run into

A very short first turn can escape detection and delay the warning. A phone alert can disappear if the host disconnects
while another alert is being sent. More frequent sampling and preserving pending alerts across reconnects could reduce
these gaps. Neither merits separate work here.

#### Doubts

None.

#### What changed

A and C established that the changelog already gives the documentation refresh what it needs. I withdraw that separate
follow-up. The other two corrections remain worthwhile because Farhelm already has the turn's start time and already has
wording that acknowledges uncertainty.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

Looking across all eleven fixes that landed in `status-follows-the-agent`—failed deletion hover text, wrapped Claude
questions, resize redraws, Antigravity activity dating, silent-hook warnings, Uninstall waiting for unchecked agents,
late mute expiry, one-at-a-time phone alerts, Mark unread surviving restarts, quiet remote startup sounds, and
notification sent times—every user-facing issue that needs action is already covered by Q1–Q5 or already tracked for
separate triage.

#### Decision

Nothing else needs to happen beyond Q1–Q5.

#### Why

Reviewing all eleven commits and the landing report turns up no unaddressed regression or missing follow-up outside
Q1–Q5:

- The two extra defensive adjustments added during execution—still allowing Uninstall over exits recorded before a
  reboot (PR 6) and marking an open muted session seen as output arrives so it doesn't turn unread when its mute expires
  (PR 7)—both prevent real user-facing bugs cleanly.
- The managing-hosts docs page doesn't yet mention Uninstall waiting for unchecked exited Antigravity sessions, but PR 6
  already added `releasing/changelog.d/uninstall-waits-for-unread-agent.md` and updated the contracts, which the regular
  docs refresh reads automatically (`website/docs-notes.d/README.md`).
- The narrow Claude question fix (PR 2) uses edited screens without a narrow live capture yet; that is a documented gap
  (`R-554ZY`) better checked opportunistically in future capture runs than as a standalone follow-up.
- Related broader questions—such as whether a timed mute expiring should hide work done during the mute, or how to
  delete a hung exited session—are pre-existing design items already tracked in `review_feedback_queue/`.

#### What the user would still run into

Minor documented edges remain from the eleven fixes (such as a missed phone alert if a host disconnects while queued
behind a slow send, a brief silent-hook warning delay on a 1-second first turn, or the managing-hosts docs waiting for
the next docs refresh). The docs lag is avoidable by editing docs now, and the others are small or necessary; none is
worth blocking or opening a separate follow-up.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

I open an Antigravity (Farhelm) session I last used yesterday and send it a new prompt. The session immediately jumps to
the top of my Recently active list and shows Running, yet its age still says "1d" right beside Running—not just while
the model thinks, but often for up to a full minute even after it starts replying. Seeing a session actively running at
the top of my list with yesterday's age looks clearly broken.

#### Decision

Do one small follow-up beyond Q1–Q5: update an Antigravity (Farhelm) session's activity time as soon as a newly sent
prompt actually starts a turn (not when a prompt is merely queued behind an active turn), so a running session doesn't
sit at the top of the list showing an old age. Leave the Codex/Muse warning wording and Uninstall documentation handling
as they are.

#### Why

Checking the code confirmed Member B's first item is worse than it looked. In `direct_agent/runtime.rs`,
`Core::on_input` starts the turn without updating `last_activity_ms`, unlike queued prompts released during recovery
(which `#6375` already dates via `before.open.turn != after.open.turn`). Worse, in `ticker.rs:1315-1340`
(`direct_agents_pass`), if a 2-second tick lands while the model is thinking before its first line, `Idle -> Running`
fires `publish_held_activity` while `last_activity_ms` is still yesterday; when the first token arrives moments later,
`status_changed` is already false, so the new timestamp waits up to 60 seconds (`ACTIVITY_STAMP_QUANTUM`) for the fleet
flush. Calling the same turn-start dating check in `Core::on_input` is ~3 lines and fits right alongside Q3 in the same
file and rule (`R-R1Z4Y`).

Member B's other two items do not need work:

- **Codex/Muse warning wording:** On a fresh launch without a prompt, Codex and Muse do not enter anchored `Working`
  until a prompt is sent; hedging their wording would weaken a real broken-hook warning for a near-impossible corner
  case.
- **Uninstall docs:** PR 6 already added `releasing/changelog.d/uninstall-waits-for-unread-agent.md` and updated the
  contracts, which the regular docs refresh reads automatically (`website/docs-notes.d/README.md`).

#### What the user would still run into

Minor documented edges from the eleven fixes remain: a rare lost phone alert if a host disconnects while queued behind a
slow send, a brief silent-hook warning delay on a sub-2-second first turn, narrow Claude questions tested with edited
screens until a narrow capture runs, and the managing-hosts docs waiting for the next scheduled docs refresh. All are
small or necessary.

#### Doubts

None.

#### What changed

Changed from Option A to Option B for Member B's first item (dating an immediately dispatched Antigravity turn when it
starts). Verifying `direct_agent/runtime.rs` and `ticker.rs` showed that missing this causes a newly Running session to
display yesterday's age for up to a full 60-second flush window on ordinary prompts, and the fix is ~3 lines in the same
place as Q3. Rejected Member B's other two items on Codex/Muse wording and Uninstall docs.

Option: B Confidence: confident Limits: small
