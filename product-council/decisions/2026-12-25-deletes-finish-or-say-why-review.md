# Follow-ups after making Delete finish or say why

- Outcome: tentative
- Reserved: yes, Q1 recommends reversing the maintainer's 2026-12-24 ruling to keep refusing Delete over an
  unreconnectable hung tab after a supervisor restart
- Asked by: landed-plan review of deletes-finish-or-say-why
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes made deleting a session finish reliably or explain clearly why it could not: ending frozen shell tabs
whose running program Farhelm still tracks, moving discarded checkouts aside for background removal, reporting late
failures of Delete and Replace (replacing a session with a fresh one) in the Notifications bell, keeping notices about
left-behind checkout folders on screen until dismissed, letting a confirmed Delete finish right away instead of waiting
up to 30 minutes for an agent's pending sandbox launch, and cleaning up stray terminal-session agents after a failed
start even on systems without Linux's systemd service manager. Seven follow-up questions came out of reviewing what
landed:

1. **Delete refusal over a frozen terminal tab after a supervisor restart:** After Farhelm's supervisor service (the
   background manager on a host) restarts, if a session's agent has already ended and a frozen shell tab could not be
   reconnected, Farhelm refuses to delete the session and tells you to "Check the session and try again"—advice that can
   never succeed. Trying to close that tab instead tells you a workaround that does work when Farhelm still knows which
   running program holds the tab's connection: restart the agent and delete the session while it runs. (When deleting an
   ended session, Farhelm verifies that nothing in the session restarted behind your back; restarting the agent and
   confirming Delete while it runs skips that check, allowing Farhelm to end the frozen tab using the connection it
   already knows.) Should Farhelm leave Delete's refusal message as it is, update Delete's refusal to name that
   restart-then-delete workaround when applicable, or let a confirmed Delete end a known frozen tab and remove the
   session directly (which would reopen the maintainer's 2026-12-24 decision to keep refusing)?
2. **Late failures of Stop, Restart, Rename, and session creation in the Notifications bell:** When Delete or Replace
   takes longer than 20 seconds, Farhelm tells you it is still running and later posts any failure in the Notifications
   bell so you see it after moving on. Stop, Restart, Rename, and starting a new session share the same 20-second wait,
   but if they fail afterwards—or cannot be confirmed because the connection dropped—the failure goes only to logs and
   never reaches the bell, and the "still being carried out" message on the session can stay stuck. (Separate work
   already waiting to land covers only a late Stop's unclosed-tab notice, not general late failures of these four
   actions.) Should Farhelm leave late failures of these four actions in logs only, report all four in the Notifications
   bell, or report only Stop, Restart, and session creation while leaving Rename in logs?
3. **Left-behind checkout folder notices surviving connection resets:** When Delete or Replace cannot move a session's
   checkout folder into Checkout Trash at all, Farhelm leaves the folder on disk outside Checkout Trash and shows an
   inline notice banner naming the exact folder paths so you can inspect or clean them up. If the app's connection to
   the helm (Farhelm's coordinator) resets—such as after your laptop sleeps, a brief disconnect, or a helm update—or if
   you close and reopen Farhelm, unread notices from an ordinary, timely Delete vanish with nowhere else in the app
   naming those leftover folders. (Late Deletes and agent-requested Deletes already save these notices in the
   Notifications bell.) Should Farhelm accept that connection resets clear these notices, keep unread notices in the
   banner across connection resets, or save every left-behind checkout notice in a durable place such as the
   Notifications bell or Checkout Trash?
4. **Agent-requested sandbox or container launch failing after the asking session is deleted:** When you approve an
   agent's request to start a new session in a sandbox or container and then delete the asking session, Delete now
   finishes right away while the new environment keeps starting in the background. If that background launch later
   fails—with nobody left waiting for the answer (because the asking session was deleted or replaced, its request
   connection dropped, or the 30-minute wait ran out)—and Farhelm removes the failed environment during cleanup, neither
   the asking session nor a failed entry in Hosts (where Farhelm lists sandboxes and containers) remains. The failure
   reason then appears only in logs and nowhere in the app. (When cleanup itself fails, the failed entry stays in Hosts
   with the error and a Retry button.) Should Farhelm leave removed-environment failures in logs only, post a notice in
   the Notifications bell whenever an approved background launch fails with no waiting requester and no failed entry
   remaining in Hosts, or keep cleanly removed failed sandboxes listed in Hosts until dismissed?
5. **Testing non-systemd failed-start terminal-agent cleanup on a real Mac:** When starting a terminal session (a
   session that runs its agent in a terminal) fails after its agent has already launched, Farhelm now ends that stray
   agent even on systems without Linux's systemd service manager. This matters most on macOS, which has no systemd, and
   there is no new visible feature here beyond that cleanup—only a question of verification, because the fix was
   verified on Linux with systemd disabled rather than on a real Mac. Should Farhelm leave verification as it is, run a
   targeted manual check on a real Mac before the next release, or add an automated macOS test covering this
   failed-start cleanup path directly?
6. **Showing the real failure reason in Checkout Trash when moving a discarded checkout aside fails:** When deleting a
   session inside a sandbox or container that stays around, Farhelm first moves its discarded checkout into Checkout
   Trash so the session can disappear right away, then immediately tries to move it into a separate area to delete it in
   the background. If that second move fails (for example because of permissions or a locked file), the folder is
   already listed in Checkout Trash, and Checkout Trash—as well as any trash notice shown in the Notifications
   bell—later displays a generic message saying "background removal is unavailable; retry to try freeing this folder
   again" rather than what actually went wrong. Should Farhelm leave that generic message in place, or record and
   display the actual failure reason in Checkout Trash (and Notifications made from it)?
7. **Anything else needed now that these Delete changes have landed:** Considering everything that landed, does anything
   else need a fix or follow-up beyond questions 1 through 6? (An untrue Replace bell message claiming "both sessions
   still exist" after the old session was already deleted is already fixed in separate work waiting to land.)

## As the user

1. I am cleaning up finished sessions. One has a frozen shell tab, and Farhelm's supervisor on that host restarted at
   some point since. I confirm Delete, including closing open tabs, and Farhelm refuses with "Check the session and try
   again." There is nothing useful to check, and retrying fails the same way every time. Restarting an agent whose work
   is done just so Delete will let me remove the session would never occur to me, and if the session cannot restart
   (such as a plain shell session), I am stuck.
2. My laptop switches Wi-Fi or a remote host is slow. I press Stop, Restart, Rename, or start a new session, and after
   20 seconds Farhelm says the request is still being carried out and the session list will show the result. I switch to
   other work. If Stop fails after that, the agent keeps running while I assume it stopped. If Restart or starting a new
   session fails, I wait for a session that never appears with no idea why. Even on Rename, after tidying a batch of
   sessions, I should not have to remember which ones I renamed and inspect each one.
3. I delete a batch of finished sessions before stepping away from my desk. Farhelm cannot move several checkouts into
   Checkout Trash on that host and shows a banner listing the exact folders left on disk. My laptop sleeps, the app
   reconnects, or I quit and reopen Farhelm. When I come back, the sessions are gone, the banner is gone, those folders
   are not in Checkout Trash, and nothing in the app tells me where the leftover folders are or that they are still
   using disk space.
4. An agent asks to start a new session in a sandbox (possibly a billed cloud sandbox). I approve the request, then
   delete the asking session because its work is finished. Farhelm deletes the asking session immediately and continues
   setting up the sandbox in the background. Later, setup fails—say because of a quota limit or a credential problem—and
   Farhelm removes the failed sandbox cleanly. Everything vanishes from the app, leaving me wondering whether the launch
   never happened, why it failed, or whether something is still costing money.
5. I start a terminal session on my Mac and the launch fails. I assume nothing is running and try again. If the first
   agent survived invisibly in the background, two agents could edit the same files with no session to stop the first
   one from. I care that cleanup works reliably on macOS, not which test runner checked it—though hitting this in
   practice requires a rare failure right after the agent starts combined with an agent that stays alive even after its
   terminal closes.
6. I delete a session inside a sandbox or container that stays around. Its checkout reaches Checkout Trash, but the step
   that moves it aside for background removal hits a permissions error or a locked file. Hours later I open Checkout
   Trash—or see a trash notice in the Notifications bell—and read "background removal is unavailable; retry to try
   freeing this folder again." That makes it sound like Farhelm's background remover is broken, so I press Retry blindly
   instead of seeing what is wrong with that folder.
7. Several rough edges show up in what landed. First, when I delete a session inside a slow sandbox or container, after
   20 seconds the spinner disappears and the session row goes back to looking completely normal and usable—nothing tells
   me Delete is still running or that Notifications will report a failure, so I might click Delete again or keep working
   in a session that is about to vanish. Second, when I delete a whole sandbox or container and it takes more than 20
   seconds, a late refusal can make the host snap back to looking completely ordinary with the reason only in logs,
   leaving me unsure whether I am still paying for it. Third, two help pages still describe older container-cleanup
   warnings and do not mention late Delete and Replace notices in Notifications. Separately, if a side shell tab freezes
   indefinitely (rather than just losing contact for a moment) while my agent is busy, closing that tab refuses and
   tells me to delete the entire session rather than just ending the frozen tab.

## Decision

1. **Delete refusal over a frozen terminal tab after a supervisor restart — tentative (reserved for the maintainer):**
   Recommendation (two of the three council members, both unsure): when you confirm Delete covering open tabs, the
   session's agent is confirmed ended, and Farhelm knows which running program holds the frozen tab's connection (the
   same evidence the restart-then-delete workaround already uses), end that tab and delete the session directly instead
   of requiring you to restart an ended agent first. When Farhelm cannot identify the program or the tab's stored
   details are damaged, keep refusing, explain why honestly, and drop "Check the session and try again." Because this
   reopens the maintainer's 2026-12-24 ruling to keep refusing Delete after a supervisor restart, both majority members
   agree on a fallback if the maintainer keeps the refusal: update Delete's refusal to name the restart-then-delete
   workaround only when Farhelm knows the tab's program and the session supports Restart, and give an honest refusal
   without suggesting a retry otherwise. The third council member (confident) favors keeping the refusal with that
   corrected wording, arguing that confirming Delete on a running session gives broader permission than confirming
   Delete on an ended one, and that knowing which program currently holds a saved connection still does not prove it is
   the original tab rather than a different program that reused that connection after the restart.
   - _Limits:_ If Farhelm cannot tell which program holds the frozen tab or the tab's stored details are damaged, Delete
     still refuses (necessary, because guessing could end someone else's program). Even when Delete ends a known frozen
     tab, background programs started by that tab that ignore terminal closure and cannot be traced back to the session
     may survive because the frozen tab stopped answering before reporting them (necessary, matching what the
     restart-then-delete workaround already does). If the maintainer chooses the fallback refusal wording instead,
     restarting a finished agent solely to delete a session remains awkward and sessions that cannot restart remain
     stuck until the tab recovers or is ended on the host (avoidable by adopting the majority recommendation; small
     according to the dissenting member because it requires a frozen tab coinciding with a failed reconnection after a
     supervisor restart).
2. **Late failures of Stop, Restart, Rename, and session creation in the Notifications bell — confident:** Plan a
   follow-up so every late failure and unconfirmed outcome of Stop, Restart, Rename, and session creation appears in the
   Notifications bell (naming the action, host, intended session, and reason, and distinguishing a known failure from an
   outcome Farhelm cannot confirm), update their 20-second timeout messages to point to Notifications, and clear any
   stale "still being carried out" line on the session once the outcome is settled. Leaving Rename in logs only was
   turned down because including it costs almost nothing once the shared notification path is wired up and spares you
   from checking renamed sessions by hand.
   - _Limits:_ If the connection drops after a request is sent, Farhelm can only report that it could not confirm
     whether the action happened and tell you what to check before retrying (necessary, because the host never
     answered). Several simultaneous failures after a network drop can fill the bell with multiple entries (necessary to
     avoid silent failures). Opening or closing a terminal tab uses the same 20-second wait and is outside these four
     actions, so it would still log late failures unless also folded into that follow-up (avoidable and small).
3. **Left-behind checkout folder notices surviving connection resets — confident:** Plan a follow-up to save every
   left-behind checkout notice from Delete and Replace in the Notifications bell—whether the reply was timely, late, or
   requested by an agent—recording the host, leftover folder path, and reason, while keeping the inline session-list
   banner for immediate visibility and avoiding duplicate entries for the same outcome. Dismissing the inline banner
   must never delete the saved copy in Notifications; two members also recommend having Dismiss on the banner mark the
   matching bell entry read so it stays in history without re-alerting, while the third treats keeping the saved copy
   intact as the essential part. Preserving only the window's banner across connection resets was turned down because
   closing the app, restarting the computer, or switching devices would still lose the leftover paths; putting them in
   Checkout Trash was turned down because these folders never reached Checkout Trash, so Farhelm no longer manages them
   and cannot restore or remove them from there.
   - _Limits:_ If the connection to the host is lost during Delete before the host answers, Farhelm may never learn that
     a folder was left behind (necessary, because the host's answer never arrived). After a connection reset or app
     restart, the inline banner clears and you find the leftover paths under the Notifications bell instead (avoidable
     by also repopulating the inline banner from unread bell notices; small because the bell badge draws attention to
     unread notices). You see both the immediate banner and the saved bell entry (avoidable by having banner Dismiss
     mark the bell entry read; small). Removing the host itself still clears its notices (expected once the host is
     gone).
4. **Agent-requested sandbox or container launch failing after the asking session is deleted — confident:** Plan a
   follow-up to post a notice in the Notifications bell whenever an approved background sandbox or container launch
   fails, no requester is still waiting for the answer (whether because the asking session was deleted or replaced, its
   request connection dropped, or the 30-minute wait expired), and cleanup removed the environment so no failed entry
   remains in Hosts—naming the sandbox setup (recipe), where it was being launched, why it failed, and that the
   environment was removed. Keeping cleanly removed sandboxes listed in Hosts was turned down because a leftover row in
   Hosts is an important warning that cleanup failed and a real environment may still exist and be billing.
   - _Limits:_ If cleanup itself fails, the failed environment stays in Hosts rather than disappearing, so it continues
     to require attention there (necessary, because a real resource may still exist). If Farhelm itself quits or crashes
     mid-launch, it cannot post a failure notice and any leftover sandbox must be found in Hosts or Settings (where
     unattached sandboxes can also be viewed) (avoidable for clean quits by reporting interrupted launches on next
     start, necessary for crashes; small because it requires quitting during those few minutes).
5. **Testing non-systemd failed-start terminal-agent cleanup on a real Mac — confident:** Leave verification as it is,
   relying on the Linux tests run with systemd disabled rather than scheduling a manual pre-release check on a real Mac
   or building a new automated macOS test suite for this fix. A manual Mac check was turned down because reproducing a
   mid-launch failure after an agent starts—with an agent that stays alive after its terminal closes and does not match
   Farhelm's normal session cleanup—cannot practically be done by hand without deliberately inducing a failure
   mid-launch; a dedicated automated macOS test was turned down because the fix changed only shared cleanup logic that
   runs the same way on Linux and macOS around existing macOS cleanup operations that are already used and tested on
   macOS, while porting the Linux-only test setup just for this case is disproportionate work.
   - _Limits:_ An undiscovered Mac-only interaction in this specific failed-start sequence could go undetected because
     the new failed-start cleanup tests have not run directly on macOS (avoidable by porting the Linux-only test setup
     to macOS; small because no macOS-specific code changed, the underlying macOS cleanup operations are unchanged and
     exercised daily by ordinary Stop and Delete, and hitting a stray agent requires a rare combination of a mid-launch
     failure and an agent that stays alive after its terminal closes and escapes normal cleanup).
6. **Showing the real failure reason in Checkout Trash when moving a discarded checkout aside fails — confident:** Fix
   this in a small follow-up so that when Delete fails to move a discarded checkout aside for background removal,
   Checkout Trash—and any trash notice made from it in the Notifications bell—records and displays the actual failure
   reason instead of the generic "background removal is unavailable" message, updating that reason if a later Retry
   fails. Leaving the generic message in place was turned down because it makes Farhelm's background remover look
   broken, reaches the persistent Notifications bell long after Delete's initial notice is gone, and is cheap to fix
   using existing error reporting.
   - _Limits:_ When the operating system provides only a broad explanation such as "permission denied," Farhelm cannot
     always say which permission or external program caused it, and a trash entry whose failure was never recorded (for
     example, one left over from an earlier run) still falls back to the generic message (both necessary, because
     Farhelm has no more specific cause to report).
7. **Anything else needed now that these Delete changes have landed — tentative (unanimous on three items, split on
   extras):**
   - _Unanimous follow-ups (all three council members confident):_ (1) Display the 20-second "Delete is still running;
     Notifications will say why" message on slow sandbox and container session Deletes (including bulk deletion) instead
     of discarding it and quietly returning the session row to normal; (2) report late failures of deleting a whole
     sandbox or whole container in Notifications (or keep the failure visible in Hosts) instead of letting the host snap
     back to looking ordinary with the reason only in logs; and (3) leave a reminder note for the next
     user-documentation refresh covering the two help pages that are now behind what landed.
   - _Split on extras (two of three vs. one):_ Two members also recommend letting Close end a lasting frozen shell tab
     directly when Farhelm knows which running program belongs to it (while advising you to wait briefly on short
     disconnects) so you do not have to delete a whole session with a working agent just to clear one frozen tab; the
     third member leaves that as a separate product decision best settled alongside question 1.
   - _Single-member extras (one of three vs. two):_ One member also recommends (a) investigating failed terminal starts
     where the newly launched terminal never responds to Farhelm at all—so Farhelm cannot tell whether the agent exited
     or kept running—by warning when cleanup is uncertain, trying to learn the agent's process earlier, and tightening
     the draft release note so it does not overstate what cleanup guarantees there; and (b) fixing a slightly misleading
     message when a sandbox returns a garbled reply during an action (which says the sandbox ended before answering,
     though it still says Farhelm cannot confirm what happened and shows the real error). The other two members leave
     both out as pre-existing or minor.
   - _Already tracked elsewhere (unanimous):_ A separate open question about confirmed Delete of a failed session that
     still has an unresponsive frozen tab belongs with question 1, and no duplicate work is needed for the untrue
     Replace bell message already fixed in pending work.
   - _Limits:_ Even with the unanimous items fixed, a slow sandbox can still take minutes to finish deleting
     (necessary). If closing a frozen tab directly is deferred, you still cannot close a lasting frozen shell tab on its
     own while your agent keeps running (avoidable by letting Close end a frozen tab whose running program Farhelm still
     knows; two members treat it as worth fixing alongside this work while one treats it as small and best decided with
     question 1). If the single member's extras are left untouched, a failed start whose new terminal never responds on
     macOS still cannot verify or end an unreported agent (necessary without systemd, though warning when cleanup is
     uncertain is avoidable; two members treat the gap as pre-existing and accepted while one wants it investigated),
     and a garbled reply from a sandbox still carries a slightly imprecise "ended before it answered" wording alongside
     "cannot tell" and the real error (avoidable and small).

## Why

1. Telling a user to "Check the session and try again" when retry can never succeed wastes their time and contradicts
   the council's 2026-12-24 ruling (`2026-12-24-messages-tell-the-truth.md`). Checking
   `crates/farhelm-supervisor/src/service/session_hosts.rs` and `handlers.rs` (`prepare_session_delete`) showed that
   wherever the restart-then-delete workaround succeeds, it ends the exact same process using the exact same verified
   socket-peer identity (`terminate_verified` against `--socket <recorded_socket>`): restarting the agent adds no
   evidence about the tab, and only switches the UI guard to `Unconditional` so `untold()` is skipped. Today `untold()`
   cannot tell a tab record from an agent record only because `session_hosts.rs` drops the `LaunchFileOf::Tab` vs. agent
   distinction from the filename when building `RecordedHost::Unreadable`. Preserving that distinction lets confirmed
   Delete finish cleanly when the agent is confirmed ended and the peer is known—matching confirmed Delete of a
   failed-launch session and avoiding leaving unrestartable sessions (such as plain shell sessions) stuck—while still
   refusing unreadable agent records, damaged tab records, and unknown-peer processes. Member B's counterargument is
   that restarting still changes what the user authorizes, a replacement process can occupy a recorded socket, and the
   maintainer's 2026-12-24 "No, keep refusing" ruling explicitly covered both the refusal and the workaround; if the
   maintainer keeps that ruling, reusing the `peer`-known and `can_restart` checks from `unreadable_tab_way_out`
   (`host_tabs.rs`) and `unproven_end_stop_refusal` (`direct_agents.rs`) fixes `handlers.rs` cleanly without offering
   impossible restart advice.
2. Silent late failures violate the maintainer's 2026-12-24 no-silent-failures ruling
   (`2026-12-24-no-silent-failures.md`), and happen naturally whenever an SSH link dies silently (keepalive detection
   takes about 45 seconds against the 20-second reply bound) or a chat Restart hits its own 20-second start deadline.
   The shared machinery (`await_reply_or_expiry`, `record_late_problem`, `LateAction`, and `rail_notices.rs`) already
   exists for Delete and Replace, and pending plan `replies-match-session-changes` already extends `LateAction` for late
   Stop unclosed-tab notices. Creation needs extra care because there may be no session ID yet, while including Rename
   adds negligible cost once the other actions are wired up. The review queue already tracks this in
   `late-restart-launch-failure-only-logged.md` (covering launch, Stop, Restart, Rename, and terminal tabs via
   `await_host_reply`) and `timed-out-action-line-never-settles.md` (retiring the stale timeout line); Member A noted
   that related Suspend, Resume, and whole-sandbox findings can be planned together under one rule for slow actions.
3. Because Farhelm stops managing a checkout once it cannot be moved to Trash, the left-behind notice is the user's only
   record of where those folders sit on disk. Under `CONTRACT/sessions-delete.md` (`R-74JV4`), sleep counts as a
   connection reset, and quitting/reopening the app or switching clients also drops window-scoped banners—so preserving
   only the window banner (Option B) leaves clear ways to lose paths. Checkout Trash is the wrong home because
   unarchived folders are not tracked in the supervisor's trash registry. By contrast, the Notifications bell
   (`HelmStore::record_late_delete` in SQLite) already persists these exact notices across resets and restarts for late
   and agent-requested Deletes; unifying timely Deletes (including Replace and bulk Delete) onto `HelmStore` removes the
   timely-vs-late split cleanly and addresses `review_feedback_queue/delete-notice-band-drops-left-behind-paths.md`.
4. Deleting the asking session now ends `ENVIRONMENT_LAUNCH_WAIT` early (`crates/farhelm-helm/src/agent_requests.rs`,
   `state.approvals.launch_wait_ended(&asker)`), while the approved launch continues in the background. Although the
   helm briefly keeps up to 16 removed-host launch failures in memory for a waiting launcher window, an agent-requested
   launch has no launcher window and Hosts renders only registered hosts. In `finish_session_launch`
   (`tensorlake_add.rs`), the helm already knows when an agent-requested launch fails, `launch.result.send(...)` returns
   `Err` because no waiter remains, and cleanup succeeded. Writing a `HelmStore` bell notice there covers deleted
   sessions, replaced sessions, dropped relays, and 30-minute timeouts alike, while preserving Hosts' clear safety
   signal that a leftover row means cleanup failed and a real environment may still be billing.
5. Inspecting commit `299c19462` (#6212) and `.github/workflows/ci.yml` showed it changed zero macOS-specific code: only
   platform-independent orchestration in `end_host_tagged_for`, `host_restart.rs`, and `core.rs` calling the existing
   `pin_child` before shutting down a failed host and passing its `ProcessRoot` into the existing `reap_process_tree`.
   Every macOS primitive underneath (`LOCAL_PEERPID`, `sysctl`/`KERN_PROC_PID` identity reading, `KERN_PROC_ALL` tree
   sweeping, `ps`/argv/environ reading, and verified `SIGTERM`) is unchanged, exercised daily by ordinary macOS
   adoption, Stop, and Delete, and covered by the existing `uninstall-macos` CI job's `hosts::` and `terminal_host_*`
   tests. The new Linux tests with `ScopeManager::disabled()` already test the changed non-systemd orchestration.
   Meanwhile, manual verification (Option B) is impractical without fault hooks to force a mid-launch failure with a
   SIGHUP-ignoring, marker-stripping agent, and Option C requires porting Linux-only `/proc` test fixtures in
   `failed_creates.rs` for minimal incremental risk.
6. Hitting the generic fallback requires moving a checkout to Trash to succeed and the immediate second move aside for
   background removal to fail (on a deleted session in a sandbox or container that stays), and Delete's initial notice
   already prints the error (with Trash Retry also replacing the vague message if it fails again). Even so,
   `crates/farhelm-supervisor/src/service/trash_remover.rs` synthesizes
   `"background removal is unavailable; retry to try freeing this folder again"` whenever no per-checkout failure was
   recorded, and that misleading text propagates into persistent Notifications bell trash notices long after Delete's
   banner is gone. In `teardown.rs`, `resume_journaled` already returns each `(id, error)` right before `retirement`
   drops, and `trash_remover.failed(id, &error)` is already called by startup recovery (`trash_remover.rs`) and Trash
   Retry (`core.rs`), making the fix roughly ten lines with no new mechanism.
7. Three concrete gaps were confirmed in what landed, plus two contested extras:
   - **Slow environment-session Delete (`slow-environment-session-delete-goes-quiet.md`):** Commit `97fc94008` (#6216)
     rewrote `environment_session_delete_carries_on` (`sessions/sandbox.rs`) specifically to tell users that Delete is
     still running and Notifications will report failures, but `environment_delete.rs` (`settle`) immediately calls
     `operations.forget()` on `CARRIES_ON` (504), throwing that message away for up to four minutes.
   - **Late whole-environment Delete failures (`late-whole-environment-delete-failure-only-logged.md`):** Tensorlake's
     30-second termination wait outlasts the 20-second reply bound, so an unsealed late refusal drops the 504 and leaves
     a potentially still-billed sandbox looking normal with the reason only in the log; this pairs naturally with Q2.
   - **Docs reminder note:** `website/src/content/docs/docs/using/session-list.mdx` still says the row bell appears for
     "container cleanup" failure rather than an unconfirmed container stop, and neither it nor `stop-restart-resume.mdx`
     mentions late Delete/Replace failures going to Notifications. Per `website/AGENTS.md`, leaving a pointer note in
     `website/docs-notes.d/` flags both for the next dedicated docs refresh at near-zero cost.
   - **Closing a known-process hung tab directly (`unreadable-tab-close-advises-session-delete.md`):** Commit
     `1d57729f8` (#6213) taught Delete to end a known-process hung tab while Close still refuses and advises deleting
     the whole session; Members B and C recommend fixing Close here (reusing the retained process identity and advising
     waiting on brief disconnects), while Member A withdrew it in round 2 as a separate product decision best settled
     with Q1.
   - **Never-answering failed-start terminals and corrupt-reply preamble:** Member B wanted to investigate failed starts
     where a new terminal never answers at all (so cleanup cannot tell whether an agent exited), tighten the draft
     release note, and fix an imprecise "ended before it answered" preamble when a sandbox returns a corrupt reply
     frame. Members A and C left both out because a never-answering terminal on macOS has no readable child PID without
     systemd (an accepted pre-existing limit) and the corrupt-frame message still reports "cannot tell" plus the real
     error.
   - All three agree `failed-chat-delete-ends-unreadable-tab.md` should be settled with Q1, and that the untrue Replace
     bell message is already covered by `[complete]` plan `replies-match-session-changes`.

## Where the members differed

- **Q1:** In round 1, B and C chose Option B (confident: update Delete's refusal wording to name restart-then-delete
  when the process is known and Restart is offered, respecting the maintainer's 2026-12-24 ruling), while A chose Option
  C (unsure: let confirmed Delete end a known-process hung tab directly because the restart workaround ends the same
  process on the same evidence). In round 2, C verified A's finding in `session_hosts.rs` (`LaunchFileOf::Tab` vs. agent
  is dropped when building `RecordedHost::Unreadable`) and moved from B (`confident`) to C (`unsure`); A held C
  (`unsure`) and adopted C's check that fallback restart advice must depend on whether the session can restart. B agreed
  that restarting adds no new evidence about the tab, but held confidently to Option B because restarting changes what
  the user authorizes, a replacement process can occupy a recorded socket, and the maintainer's 2026-12-24 ruling
  already covered both the refusal and the workaround. Both A and C agree on Option B as fallback if the maintainer
  keeps the refusal. Result: 2–1 tentative (and reserved) for Option C.
- **Q2:** Unanimous confident agreement on Option B in round 1; no debate needed. (A also noted the related Suspend,
  Resume, and whole-sandbox review-queue findings, and C noted terminal-tab open/close shares the same 20-second bound.)
- **Q3:** Unanimous confident agreement on Option C in round 1; no debate needed. (A and C favored having Dismiss on the
  inline banner mark the bell notice read so it stays in history without re-alerting, while B noted dismissing the
  banner should never erase the only saved copy.)
- **Q4:** Unanimous confident agreement on Option B in round 1; no debate needed.
- **Q5:** In round 1, A and C chose Option A (confident: leave verification as it is) while B chose Option C (confident:
  add a targeted automated macOS test because Linux tests with systemd disabled do not exercise macOS process
  inspection). In round 2, B moved confidently from C to A after A and C confirmed commit `299c19462` changed only
  platform-independent orchestration around unchanged macOS primitives already tested in the macOS CI job and exercised
  by ordinary Stop and Delete. Result: unanimous confident decision for Option A.
- **Q6:** In round 1, B and C chose Option B (confident: record and display the real error via `trash_remover.failed`)
  while A chose Option A (confident: leave as is because Delete's immediate notice already gives the reason, the
  two-step failure is rare, and Retry replaces the vague text). In round 2, A moved confidently from A to B after C
  pointed out that the generic `"background removal is unavailable"` text also reaches Notifications long after Delete's
  notice is gone, and the fix is only a few lines reusing an existing helper (while correcting B and C that Retry does
  replace the vague text if it fails again). Result: unanimous confident decision for Option B.
- **Q7 (chair correction on script comparison):** All three members picked Option B in both rounds, so the script
  reported unanimous confident agreement on Option B. The chair corrected Q7 to `tentative` because the three members
  agreed unanimously only on a subset of items and split on the extras. In round 1, A (unsure) raised letting Close end
  a known-process hung tab directly plus a docs reminder note; B (confident) raised late whole-environment Delete
  failures, never-answering failed-start terminals, a corrupt-reply-frame preamble, docs refresh, and reconciling
  failed-chat deletion with an unreadable tab; C (confident) raised the desktop app discarding PR 9's 20-second "still
  running" message on slow sandbox/container session Deletes plus updating the two outdated docs pages. In round 2, all
  three converged confidently on three items—(1) showing the 20-second "still running" message on slow sandbox/container
  session Deletes, (2) reporting late whole-sandbox and whole-container Delete failures in Notifications or Hosts, and
  (3) leaving a docs-refresh reminder note for the two outdated help pages—while splitting on the extras: 2–1 (B and C
  vs. A) also pulled in letting Close end a known-process hung tab directly here (A dropped it in round 2 as a separate
  product decision best settled with Q1), and 1–2 (B alone vs. A and C) kept investigating never-answering failed-start
  terminals and fixing the corrupt-reply-frame preamble.

## Members' answers

### Q1: A, first answer

#### As the user

I'm clearing out finished sessions. One has a frozen shell tab, and Farhelm restarted at some point since. I confirm
Delete, including the open tabs, and it refuses with "Check the session and try again". Nothing I check helps. I'd never
think to restart an agent I'm done with, and some sessions can't restart.

#### Decision

When Farhelm knows which program is behind the hung tab, the Delete I confirmed should end it and remove the session.
When it doesn't, it should keep refusing, say so, and stop telling me to try again.

#### Why

The refusal rests on Farhelm not knowing which process is the tab's. The code shows two cases:

- **Process known:** Farhelm can often still see which process holds the tab's connection. The restart workaround works
  only then, and it ends that same process on the same evidence. Deleting a session whose launch failed already does
  this too.
- **Process unknown:** Delete refuses even while the agent runs, so B's advice would fail here.

So wherever B's advice is true, Farhelm could simply finish the Delete. The check that the agent hasn't started again
stays. If this is declined, do B, but only for the known case.

#### What the user would still run into

- **Unknown process:** Delete still refuses. This is necessary, because guessing could end someone else's program.
- **Damaged tab record:** Delete still refuses, for the same reason.

#### Doubts

This reverses the maintainer's "No, keep refusing" of 2026-12-24. They should decide, knowing that the workaround ends
the same process. I read the code and ran nothing. The case is rare.

Option: C Confidence: unsure Limits: necessary

### Q1: A, final answer

#### As the user

I'm clearing out finished sessions, and one has a frozen shell tab. I agree to close everything in it. Delete refuses
and tells me to try again, which never works. Telling me to restart the agent first gets me out, but it's an odd chore.
If the session can't restart, I'm still stuck.

#### Decision

When Farhelm knows which program is behind the hung tab, the Delete I confirmed should end it and remove the session.
When it doesn't, it should refuse, say why, and stop telling me to try again.

If the maintainer keeps the refusal, do B. Name the restart only when the program is known and the session can restart.

#### Why

- **The refusal doesn't prevent a guess.** After the restart, Delete ends the same process, found from the same record.
  The restart adds no knowledge, only work.
- **Farhelm already does this in a similar case.** A confirmed Delete of a session whose agent failed ends such tabs.
- **B leaves some people stuck.** Sessions that can't restart have no way out.
- **C still protects what matters.** Delete must keep checking that the agent hasn't started again, and that the
  question mentioned the tabs.

#### What the user would still run into

- **Unknown program or damaged record:** Delete still refuses. This is necessary, because guessing could end someone
  else's program.

#### Doubts

The maintainer said "No, keep refusing" on 2026-12-24. The rule text approved that day mentions that Delete works while
the agent runs, so they may have weighed this already. Only they should reverse it. I read the code and ran nothing.

#### What changed

My choice didn't change, but I adopted C's point that restart advice must depend on whether the session can restart. The
strongest argument against me is the recent ruling, which is why I stay unsure. Its stated reason is that Farhelm must
not guess, and that doesn't apply when the process is known.

Option: C Confidence: unsure Limits: necessary

### Q1: B, first answer

#### As the user

I'm clearing out finished sessions. One has a frozen shell tab. I agree to close everything in it, and Delete tells me
to check the session and try again. I look at the tab, find it still frozen, and get the same refusal. Restarting an
agent whose work is finished would never occur to me.

#### Decision

Explain in the Delete refusal that I can try restarting the agent and deleting the session while it runs. Give that
advice only when Farhelm knows enough about the tab for that workaround to apply.

#### Why

The maintainer explicitly chose to keep refusing when Farhelm cannot establish which process belongs to the tab. That
rules out guessing and leaves a strong case for explaining the recovery that already exists.

Close distinguishes a known process that stopped answering from an unknown process, a damaged record or a terminal
belonging to another session. Delete needs the same distinction. Its current refusal combines several situations that
need different advice. Share the judgment between the two actions so their advice stays consistent.

#### What the user would still run into

Restarting an otherwise finished agent is awkward, and a session that cannot restart can remain stuck. Removing that
inconvenience would require a safe way to establish ownership across supervisor restarts or an explicit recovery
operation with different consequences.

It takes both a hung tab and a supervisor restart that failed to reconnect to it. Most users will never need the
workaround. Refusing to end an unidentified process remains necessary.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I'm deleting a finished session with a frozen shell tab. I've already agreed to close everything in it. Farhelm refuses
and tells me to check the session and try again. There's nothing useful to check, and I would never think to restart an
agent I no longer need.

#### Decision

Keep the refusal, but explain that I can restart the agent and delete the session while it runs when that workaround is
available. Otherwise explain what prevents deletion without suggesting a pointless retry.

#### Why

Restarting gives Farhelm no better evidence about the frozen tab. It does change what the user authorizes. A Delete
showing an ended agent must establish that it won't end a newly running agent. A Delete showing a running agent has
broader permission.

Knowing which process currently serves a recorded connection also falls short of establishing that it belongs to the
original tab. A replacement process can occupy the same location.

The maintainer approved wording explicitly covering both the refusal after restart and the workaround when the process
is known. That makes the distinction deliberate.

#### What the user would still run into

Restarting solely to delete is awkward. A session that cannot restart may remain stuck until the terminal recovers or
someone intervenes on the host. Removing this inconvenience would require stronger evidence of ownership or
reconsidering the authorization policy. It takes a hung tab coinciding with a failed reconnection after restart, so the
inconvenience should be uncommon.

#### Doubts

None.

#### What changed

A persuaded me that the workaround adds no evidence about the tab itself. The approved wording already acknowledges that
it works, however, and the difference in authorization still matters.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

A session's agent has finished, and after Farhelm restarted on that host, one of its shell tabs froze. I try to delete
the session to clean it up. Farhelm refuses and tells me to "Check the session and try again." There is nothing to
check, and trying again fails with the exact same error every time. Only if I happen to try closing the frozen tab does
Farhelm tell me what actually works: restart the agent and delete the session while it is running. I want Delete itself
to tell me the real way out, not send me in a loop.

#### Decision

Fix Delete's refusal message for an unreconnectable hung tab in a small follow-up so it names the real way
out—restarting the agent and deleting the session while it runs—when the hung process is known and Restart is available,
matching Close's advice instead of telling the user to try again.

#### Why

Giving advice that cannot work wastes the user's time and erodes trust, matching the council's 2026-12-24 ruling that
untrue or impossible advice should be corrected. The maintainer already ruled on 2026-12-24 to keep refusing guarded
Deletes over an unreconnectable hung tab after a supervisor restart rather than guessing which process to end, so Option
C would revisit a freshly settled safety decision.

The fix is small and local to `handlers.rs` (`prepare_session_delete`) and `session_hosts.rs` (`untold`): stop appending
`"Check the session and try again."` to every unreadable-host refusal, and reuse the same `peer`-known and `can_restart`
checks that `unreadable_tab_way_out` (`host_tabs.rs`) and `unproven_end_stop_refusal` (`direct_agents.rs`) already use
so unrestartable sessions are not given impossible restart advice either.

#### What the user would still run into

The user still has to restart an ended agent just to delete the session—and if the session cannot restart (such as a
shell session), they must end the hung process on the machine. This is avoidable by adding a second confirmation that
authorizes ending an unidentified hung process (as proposed separately in `hung-exited-chat-session-undeletable.md`),
but small here: it requires a wedged terminal process coinciding with a supervisor restart while the agent is ended, and
the refusal itself was explicitly kept by the maintainer.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

A session's agent has finished, and after Farhelm restarted on that host, one of its shell tabs froze. I confirm
Delete—including closing open tabs—and Farhelm refuses with "Check the session and try again." Trying again never works.
Telling me to restart an ended agent just so I can delete the session is baffling, and if the session cannot be
restarted (such as a shell session), I am completely stuck.

#### Decision

When a confirmed Delete covers open tabs, the agent is confirmed ended, and Farhelm knows which process holds the hung
tab's connection, end that tab and delete the session directly instead of requiring a restart-then-delete workaround.
Keep refusing when the process is unknown or the tab record is damaged, and replace "Check the session and try again"
with an honest refusal.

#### Why

Member A's code check is decisive: wherever the restart-then-delete workaround works, it ends the exact same process
using the exact same verified socket-peer identity (`terminate_verified` against `--socket <recorded_socket>`).
Restarting the agent adds zero proof about which process belongs to the tab—it only switches the UI's guard to
`Unconditional` so `untold()` is skipped. The only reason `untold()` cannot tell a tab record from an agent record today
is that `session_hosts.rs` drops the `LaunchFileOf::Tab` vs. agent distinction from the filename when building
`RecordedHost::Unreadable`.

Preserving that distinction lets confirmed Delete finish cleanly whenever the peer is known, while still refusing
unreadable agent records, damaged tab records, and unknown-peer processes. Where Delete must still refuse, it should
stop telling users to try again.

#### What the user would still run into

- **Unknown process or damaged tab record:** Delete still refuses. This is necessary because Farhelm cannot safely
  verify which process to end.
- **Unmarked descendants that ignore hangup:** Without an `Info` reply, Farhelm has no pinned child root (necessary),
  matching what the restart workaround already does.

#### Doubts

This reopens the maintainer's 2026-12-24 "No, keep refusing" ruling, which was made under the assumption that Farhelm
couldn't identify the tab's process after a restart. The maintainer should confirm with this fact in view; if they still
want to keep refusing, fall back to Option B (naming the workaround only when the peer is known and Restart is offered,
and dropping "try again" elsewhere).

#### What changed

Changed from B (`confident`) to C (`unsure`) after verifying Member A's observation in `session_hosts.rs`: the restart
workaround ends the exact same process on the exact same evidence, and the tab launch record already identifies the
socket as a tab's rather than the agent's.

Option: C Confidence: unsure Limits: necessary

### Q2: A, first answer

#### As the user

My laptop changes networks and I press Stop on a remote session. After 20 seconds Farhelm says the request is still
being carried out and the list will show the result. I move on. If it fails, the agent keeps working and I believe it
stopped. Or I wait for a session that never appears.

#### Decision

Every action that outlasts the 20-second wait and then fails, or can't be confirmed, should say so in Notifications with
the session's name and the reason. The "still being carried out" line on the session should clear once the outcome is
known.

#### Why

Farhelm promised a result and then stayed silent, which the maintainer called a basic principle to avoid. The mechanism
exists for Delete and Replace, so extending it is routine. Leaving out Rename would need a special exception and save
almost nothing.

The brief misses that this is already in the review queue: `late-restart-launch-failure-only-logged.md` covers launch,
Stop, Restart, Rename and terminal tabs, and `timed-out-action-line-never-settles.md` covers the stale line. Similar
findings cover Suspend, Resume and deleting a whole sandbox. A late Suspend failure can leave a sandbox billing. Plan
them together, so there is one rule for all slow actions.

#### What the user would still run into

- **Lost connection:** Farhelm can sometimes only say that it doesn't know whether the action happened. This is
  necessary, because the host never answered.

#### Doubts

Several failures at once after a network drop could fill the bell. That is still better than silence.

Option: B Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I press Stop on a remote session, wait a while, and switch to another session when Farhelm says the request is still
going. If Stop fails, I need to know that the agent may still be working. If a new session fails to start, I need to
know when to stop waiting for it.

Even Rename matters. After getting through a batch of sessions, I shouldn't have to remember which ones I renamed and
check each one.

#### Decision

Report late failures of all four actions in Notifications. Identify the action, host and intended session, explain what
went wrong, and distinguish a known failure from an outcome Farhelm cannot confirm.

#### Why

The session list can show that something changed, but an unchanged row tells me neither whether Farhelm is still trying
nor why it failed. A failed launch may have no row at all.

All four actions use the same 20-second wait. Delete and Replace already demonstrate how to retain a late result.
Creation needs special handling because there may be no session ID yet. Rename adds little complexity once the other
actions are covered.

The timeout message should also point to Notifications, and a known outcome should retire any matching message that
still says the action is running. The review queue already identifies both problems.

#### What the user would still run into

If the connection disappears after a request was sent, Farhelm may genuinely be unable to establish what happened. It
should say so and tell me what to check before repeating the action.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

My laptop switches Wi-Fi or a remote host is slow. I click Stop on a running agent—or Restart, Create, or Rename—and
after 20 seconds Farhelm tells me the host hasn't answered yet and the session list will show the result. I move on to
another session. Twenty-five seconds later the connection drops or the action fails. Farhelm says nothing. I walk away
thinking an agent was stopped while it keeps running, or wait for a new session that will never appear with no idea why.

#### Decision

Plan a follow-up so late failures—and unconfirmed outcomes—of Stop, Restart, Rename, and session creation all appear in
the Notifications bell, naming the session and why the action failed or could not be confirmed, and update their
20-second timeout messages to point there.

#### Why

Silent failure on Stop can leave an agent working unsupervised, and on Restart or Create leaves the user with no row or
no reason why nothing started. This happens naturally whenever an SSH link dies silently (keepalive detection takes ~45
seconds while the reply bound is 20 seconds) or when a chat Restart hits its own 20-second start deadline. The
maintainer's 2026-12-24 no-silent-failures ruling applies directly.

Including Rename (Option B over C) costs almost nothing once the shared machinery is wired up: `await_reply_or_expiry`,
`record_late_problem`, `LateAction`, and `rail_notices.rs` already exist for Delete and Replace (and
`replies-match-session-changes` already extends `LateAction` for Stop). Wiring all four routes avoids an arbitrary
exception and fixes the pattern once.

#### What the user would still run into

- When a connection drops after a request was sent, Farhelm can only say it could not confirm the outcome; this is
  necessary because the host never answered.
- Opening or closing a terminal tab uses the same 20-second bound (`await_host_reply`) and would still log late failures
  only unless included; avoidable and small, though easy to fold in.
- The stale red timeout line staying on the session row after a late success is a separate existing issue
  (`timed-out-action-line-never-settles.md`).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I delete a batch of finished sessions before lunch. Farhelm couldn't move some checkouts to the trash and lists the
folders it left. I close the laptop. When I'm back the list is gone, and I have gigabytes in folders I can't name. I'd
want that list to wait for me.

#### Decision

Save every left-behind folder notice in Notifications as well as showing it in the session list. Dismissing it in the
list should also mark it read in the bell.

#### Why

This is more common than the brief suggests. The written rules count a machine that slept as a connection reset.
Farhelm's server part also runs inside the app, so quitting the app loses the notices too. B, if done only in the
window, would still lose them on quit.

The bell is saved on disk. It already keeps these same notices when a Delete is slow or an agent asked for it, so only
the ordinary, quick Delete loses them. Extending that is a small change.

Checkout Trash is the wrong place, because Farhelm no longer manages these folders and couldn't restore or remove them
from there.

#### What the user would still run into

- **Connection to the host lost during the Delete:** Farhelm may not learn that a folder was left. This is necessary,
  because the host's answer never arrived.

#### Doubts

A large batch could add many entries to the bell. Grouping them would be nice but isn't required.

Option: C Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

I delete several sessions before leaving for lunch. Something is wrong with the trash folder on the remote machine, so
several checkouts stay where they were. Farhelm reconnects while I'm away.

When I come back, the sessions are gone and Trash doesn't contain those folders. I might never realize that the folders
are still taking up space, or know where to find changes I expected to recover from Trash.

#### Decision

Keep the immediate notices in the session list and save each left-behind checkout's host, path and reason in
Notifications. Make that history available after reconnecting or reopening Farhelm, until I clear it.

#### Why

Preserving the window's notice band across a reconnect would solve only one way of losing the information. Closing the
window or switching computers would still leave me without the paths.

The helm already saves this kind of notice for late and agent-requested Deletes. Extend that to timely results,
including Replace and bulk Delete. Avoid duplicate entries for the same outcome.

Notifications is the appropriate home because Farhelm has stopped managing these folders. Putting them in Checkout Trash
could imply that Trash can recover or remove them. The temporary count of sessions remaining in a sandbox can stay
temporary.

#### What the user would still run into

I'll see the immediate explanation and also have a record in Notifications. That's a small duplication. It could be
reduced by sharing acknowledgement between the two places, but dismissing the band should never inadvertently erase the
only saved copy.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I delete one or several sessions whose checkout folders Farhelm couldn't move to the trash. Farhelm shows a banner
naming the exact folders left on disk so I can inspect or clean them up. Before I finish copying those paths, my laptop
sleeps, the helm updates, or the window reconnects—or I close and reopen Farhelm. When it comes back, the banner is gone
and nowhere in the app tells me where those leftover folders are.

#### Decision

Plan a follow-up to persist every left-behind checkout notice from Delete and Replace in the Notifications bell—whether
the reply was timely, late, or agent-requested—while keeping the inline band for immediate visibility and having Dismiss
in the band mark those bell notices read so they stay in history without re-alerting.

#### Why

The entire reason a left-behind notice exists is that Farhelm has stopped managing those folders on disk, so the notice
is the user's only pointer to them—often several at once when a host's trash directory is full or unwritable.

Preserving the inline band in window memory across connection resets (Option B) fixes only one symptom: closing the app,
restarting the computer, accidentally clicking Dismiss, or opening another client still loses the paths permanently.
Checkout Trash is not the right home because unarchived checkouts were released from Farhelm's management and are not
tracked in the supervisor's trash registry. By contrast, the Notifications bell (`HelmStore::record_late_delete` in
SQLite) already persists this exact notice for late and agent-requested Deletes across resets and restarts. Unifying
timely Deletes onto the same helm store puts durable information where it belongs and eliminates the timely-vs-late
split.

#### What the user would still run into

- After a connection reset or app restart, the inline band clears and the user finds the paths under the unread
  Notifications bell instead. This is avoidable by also rehydrating the inline band from unread notices, but small
  because the bell badge draws attention to unread notices.
- Removing the host itself still clears its notices, which is expected once the host is gone.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

My agent asks to start a session in a new sandbox. I allow it, then delete the asking session because its work is done.
I expect the new session in the sidebar. Setup fails, the sandbox is removed, and nothing ever appears. I'd wonder
whether I misremembered, or whether something is still costing money.

#### Decision

If a sandbox or container launch I allowed fails and the asking agent is no longer waiting for the answer, Notifications
should say that it didn't launch, why, and that the sandbox was removed.

#### Why

I approved something that may cost money, and Farhelm now lets me delete the asker while it is being set up. A clear "it
didn't launch" is the least I'd expect.

The code confirms the gap. Farhelm keeps the failure briefly in memory, but I found no screen that shows it once the
host entry is gone.

The rule should be "nobody is waiting for the answer", not "the session was deleted". The same silence follows when the
30-minute wait runs out or the agent's connection drops.

C would fill Hosts with entries for sandboxes that no longer exist. If the sandbox couldn't be removed, its entry
already stays there with the failure.

#### What the user would still run into

- **Farhelm quits during setup:** the launch is interrupted and no failure notice comes. Any leftover sandbox can still
  be found in Hosts or Settings. This is avoidable by reporting interrupted launches at the next start. It is small,
  because it needs a quit within those minutes.

#### Doubts

It is uncommon. The cost is modest, but it needs a new kind of notice.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I approve an agent's request to launch another session in a sandbox. The original session is finished, so I delete it
while the new one is starting. Later, neither the new session nor its sandbox appears.

I approved that work independently. Deleting the original session didn't mean I stopped caring whether the new one
started. I want to know whether to wait, correct something or launch it again.

#### Decision

Put the failure reason in Notifications when an approved background launch loses its requester and leaves no failed host
to inspect. Apply the same rule to containers and to launches that outlive their original wait for other reasons.

#### Why

The helm actually retains up to sixteen failed launches whose hosts were removed, until it restarts. The launcher's
waiting window can read that information. Hosts renders registered hosts, though, and an agent's request has no waiting
launcher window. Keeping the failure internally doesn't give this user somewhere to read it.

The launch already knows why it failed and whether cleanup succeeded. Save a notice at that point, independently of the
removed host and session. Include the recipe and destination so the user can recognize the request.

Keeping removed machines listed in Hosts would confuse the distinction between a failed launch and a machine that still
exists and may require cleanup.

#### What the user would still run into

If cleanup itself fails, the remaining host still requires attention in Hosts. That's necessary because a real resource
may still exist. The failure and available recovery action should remain visible there.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

An agent asks to start a new session in a sandbox. I approve the request (possibly a billed cloud sandbox), then decide
I no longer need the asking session and delete it. Farhelm deletes the asking session right away and keeps setting up
the sandbox in the background. While it sets up, I can see it in Hosts and the sidebar. Then the launch fails—say
because of a quota limit or an unregistered SSH key—and Farhelm cleans up the failed sandbox and removes it. It simply
vanishes from the app, with nothing anywhere telling me it failed or why.

#### Decision

Plan a follow-up to post a notice in the Notifications bell whenever an agent-requested sandbox or container launch
fails, no waiting agent receives the error (because the asking session was deleted, replaced, or timed out), and cleanup
removed the environment so no failed host entry remains.

#### Why

The user explicitly approved creating that environment, and Farhelm promised the launch would carry on after Delete.
Letting a failure vanish into the log breaks the no-silent-failures principle and hides actionable setup errors (broken
credentials, quota limits, bad recipe config).

Option C—keeping cleanly deleted sandboxes as rows in Hosts—would blur an important safety signal: today, a leftover
session-owned host row in Hosts means cleanup failed and a real sandbox may still exist and be billing. Option B
preserves that clear distinction while giving the failure a visible home. In `finish_session_launch`
(`tensorlake_add.rs`), the helm already knows when an agent-requested launch fails, `launch.result.send(...)` returns
`Err` because no waiter remains, and `cleanup` succeeded—making a bell notice via `HelmStore` straightforward and
automatically covering deleted sessions, replaced sessions, dropped relays, and 30-minute timeouts alike.

#### What the user would still run into

If the helm process itself crashes mid-launch, it cannot write a bell notice; this is necessary, and any leftover
sandbox stays findable in Hosts or under unattached sandboxes.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

I start a session on my Mac and it fails. I assume nothing is running. If the agent survived, it could keep editing
files with no session to stop it from. I would care, but I'd have no way to notice. I can't picture meeting this in
practice, because it takes an unusual failure and an unusual agent together.

#### Decision

Leave it as it is. Don't hold a release or build a Mac test for this one case.

#### Why

- **It is narrow.** The start must fail after the agent is already running, and that agent must both hide Farhelm's
  markers and ignore its terminal closing.
- **The Mac-specific parts are shared.** The fix finds the agent's process and hands it to the same cleanup that Stop
  and Delete use on every Mac. An existing Mac test job covers finding the process, though it runs only on request.
- **B isn't practical.** A person can't trigger this failure by hand. It needs a deliberately broken start.
- **C costs more than it sounds.** The new tests are built for Linux only, so running them on a Mac means porting their
  test setup.

If someone later brings those tests to the Mac for wider reasons, this case should come along.

#### What the user would still run into

- **An undiscovered Mac-only fault** could leave an agent running after a failed start. Removing that doubt takes the
  test port. It is small, because it needs the rare combination above plus a fault that ordinary Stop doesn't show.

#### Doubts

The harm would be real and invisible, so a more cautious person could reasonably want C.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I start a session on my Mac and it fails. If the agent survived, it could keep changing files where I can't see it. I'd
care a lot about that, but I can't picture meeting it. It takes an unusual failure and an unusual agent together.

#### Decision

Leave it as it is. Don't hold a release or build a Mac test just for this case.

#### Why

The fix finds the agent's process and passes it to the cleanup that Stop and Delete already use on Macs. The parts that
behave differently on a Mac are therefore not new. What is new is when they are called, and the Linux tests with systemd
turned off check that.

The agent must also both hide Farhelm's markers and ignore its terminal closing. Porting the Linux-only test setup is a
lot of work for the small doubt that remains. If those tests are ever brought to the Mac, this case should come along.

#### What the user would still run into

- **An undiscovered Mac-only fault** could leave an agent running after a failed start. Removing that doubt takes the
  test port. It is small, because it needs the rare combination above plus a fault that ordinary Stop and Delete don't
  show.

#### Doubts

The harm would be serious and invisible, so B's caution is reasonable.

#### What changed

Nothing. B is right that the Linux tests don't exercise how a Mac identifies processes. That would decide it if this fix
had introduced that code, but it reuses it. B's other worry, a terminal that never answers, is a different gap that this
test wouldn't close.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I start an agent on my Mac. Farhelm says the launch failed, so I try again. If the first agent is still running, I could
have two agents changing the same files, with only one of them visible in Farhelm.

I wouldn't know which tests ran. I'd care very much about that outcome.

#### Decision

Add a targeted automated macOS check for failed creation and Restart after the terminal agent has begun running. Run it
on macOS before the next release.

#### Why

The Linux tests exercise the intended cleanup decision, but the new failed-create test module is explicitly Linux-only.
Its fixtures depend on Linux process information and a Linux test program. Turning off systemd doesn't exercise macOS's
process identification, enumeration or environment access.

The existing macOS workflow already runs real terminal-host tests. Its failed-spawn check uses a program that never
starts, which misses precisely the condition at issue here.

A controlled test should establish that the agent started, survives a terminal hangup and cannot be found by its usual
markers. Force the subsequent startup failure and verify that the agent and its child have ended. A manual check would
be difficult to reproduce reliably at that particular point.

#### What the user would still run into

None from this testing decision. The separate limitation when the terminal never answers at all is addressed in Q7.

#### Doubts

A portable fixture will take more work than adding an existing test to the macOS selection. The consequence of a missed
cleanup justifies that work.

Option: C Confidence: confident Limits: none

### Q5: B, final answer

#### As the user

I start an agent on my Mac, receive a failure message and try again. If the first agent survived, two agents might now
be changing the same files. I'd care considerably about that, even if I couldn't see the first one.

#### Decision

Leave the existing verification in place. Don't require a separate Mac check before release or commission a macOS test
specifically for this fix.

#### Why

The relevant question is how much additional confidence that test would buy.

The change uses existing process identification and cleanup operations in a new sequence. Those operations already serve
ordinary terminal adoption, Stop and Delete on macOS. The new Linux tests disable systemd and exercise the changed
sequence, including an agent that ignores terminal closure and hides its identifying markers.

A Mac-only regression remains possible, but it would have to escape the shared cleanup behavior and affect this
particular failure sequence. Reproducing it manually requires deliberately failing a launch after the agent starts. The
automated fixtures depend on Linux process information and Linux-only test machinery.

If those fixtures become portable for broader reasons, include these cases.

#### What the user would still run into

A Mac-specific interaction could go undetected. Closing that coverage gap requires a portable failed-launch fixture. The
incremental risk is small because the relevant platform-specific operations are unchanged and the failure requires an
unusual combination of launch failure and surviving agent behavior.

#### Doubts

None about the priority of this particular test.

#### What changed

I changed from C to A. I initially gave too much weight to the difference between Linux and macOS process inspection. A
and C made the stronger case by distinguishing the already-established platform operations from the newly changed
sequence that the Linux tests actually exercise.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I use Farhelm on a Mac. If starting a terminal session fails after the agent has already begun running, I expect Farhelm
to clean up that stray agent process instead of leaving it running in the background with no session attached. I care
that this works reliably on macOS, not which test runner verified it.

#### Decision

Leave the verification as it is, relying on the Linux tests run with systemd disabled rather than scheduling a manual
check or building a new macOS test suite for this fix.

#### Why

Checking the landed change (`299c19462`) shows it touched no macOS-specific code at all. It only changed
platform-independent orchestration in `end_host_tagged_for`, `host_restart.rs`, and `core.rs` to call the
already-existing `pin_child` before shutting down the failed host and pass that `ProcessRoot` to the already-existing
`reap_process_tree`. Every macOS-specific primitive underneath (`LOCAL_PEERPID`, `sysctl` process identity reading, and
`KERN_PROC_ALL` tree sweeping) is unchanged and already exercised on every normal macOS session adoption, Stop, and
Delete. Running the tests on Linux with `ScopeManager::disabled()` exercises the exact non-systemd code path this fix
added.

Option B (a manual check on a real Mac) is awkward and artificial because naturally triggering a mid-launch adoption or
database confirmation failure after the host starts with a SIGHUP-ignoring, marker-stripping agent is not something you
can click through without fault hooks. Option C would require porting Linux-only `/proc` test fixtures in
`failed_creates.rs` and adding a macOS supervisor CI job for very low incremental risk.

#### What the user would still run into

None directly; the only limit is that the new failed-start rollback tests themselves have not executed on macOS. That is
avoidable by porting the Linux-only test fixtures and adding a macOS CI job, but small given that no platform-specific
macOS code changed.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I use Farhelm on a Mac. If starting a terminal session fails after the agent has begun running, I expect Farhelm to
clean up that stray process rather than leave an untracked agent editing files in the background. I care that cleanup
works on macOS, not which test suite checked the wiring.

#### Decision

Leave the verification as it is, relying on the Linux tests run with systemd disabled rather than scheduling a manual
check or building a new macOS test harness for this fix.

#### Why

Checking commit `299c19462` and `.github/workflows/ci.yml` answers Member B's concern: the fix touched zero
macOS-specific code—only platform-independent orchestration in `end_host_tagged_for`, `host_restart.rs`, and `core.rs`
that passes `pin_child`'s `ProcessRoot` into `reap_process_tree`. Every macOS-specific primitive underneath
(`LOCAL_PEERPID`, `KERN_PROC_PID` process identity, `ps`/argv/environ reading, verified `SIGTERM`, and `pin_child`) is
unchanged, exercised daily by ordinary macOS Stop and Delete, and already covered by the existing `uninstall-macos` CI
job's `hosts::` and `terminal_host_*` tests.

Running the new tests on Linux with `ScopeManager::disabled()` exercises the exact non-systemd orchestration added here.
Meanwhile, `failed_creates.rs` is Linux-only because its fixtures read `/proc` and use a Linux test harness. Porting
those fixtures to macOS solely to re-verify cross-platform wiring for a rare double-fault (failed start after host ready
plus a marker-stripping, SIGHUP-ignoring agent) is disproportionate cost for minimal incremental risk. Manual
verification (Option B) is impractical without fault hooks.

#### What the user would still run into

None directly; the only limit is that the new failed-start rollback tests themselves have not executed on macOS. That is
avoidable by porting the Linux-only `/proc` test fixtures to macOS, but small because no macOS-specific code changed.

#### Doubts

A cautious person could still prefer Option C given the seriousness of an invisible stray agent, though the shared macOS
primitives are already tested and in daily use.

#### What changed

Held Option A. Checked `.github/workflows/ci.yml` against Member B's argument and confirmed the macOS job already tests
`hosts::`, `pin_child`, `LOCAL_PEERPID`, and verified signalling on macOS, while `#6212` changed only cross-platform
orchestration.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I delete one of several sessions in a sandbox, and its checkout should be thrown away. If that goes wrong, Farhelm tells
me at once, with the reason. Later I might open Checkout Trash and see "background removal is unavailable; retry". I'd
press Retry. I can barely picture getting there.

#### Decision

Leave it as it is.

#### Why

The brief overstates the problem in two ways:

- **The reason is already shown.** The Delete's own notice says that the checkout couldn't be moved out of the way, and
  why. Pressing Retry in Trash replaces the vague text with the real reason if it fails again.
- **It is rarer than described.** If the first move to the trash fails, the folder never appears in Trash, and the
  notice names it. The vague text needs that move to succeed and a second step, moments later, to fail. It affects only
  sessions deleted from a sandbox or container that stays.

The message is vague but not false, and its advice is the right next step. The fix looks like a few lines, so whoever
next works on this code should pass the reason along. It doesn't deserve its own plan.

#### What the user would still run into

- **A vague reason in Trash until Retry is pressed.** Removing it means recording the known reason when the step fails.
  It is small, because a typical user won't meet it and has already been told the reason.

#### Doubts

The maintainer has often chosen to fix every unclear message, and this fix is cheap. B would be reasonable too.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I open Checkout Trash or the bell and read that background removal is unavailable. It sounds as if Farhelm's cleanup is
broken, when the real problem is one folder's permissions. I may have seen the reason when I deleted the session, but
that could be days ago. I'd want it here.

#### Decision

Show the actual reason in Checkout Trash, and in the notification made from it, when a discarded checkout can't be moved
aside.

#### Why

Delete already has the reason for each folder, and Trash already has a way to record it. Startup and Retry both use
that. Only Delete leaves it out, so the fix is a few lines with no new behavior to reason about.

The case is still rare. The first move must succeed and a second step right after it must fail. But a very simple fix is
worth making even for a rare problem.

#### What the user would still run into

- **A broad reason,** such as "permission denied", without naming what caused it. This is necessary when the operating
  system says no more than that.

#### Doubts

None.

#### What changed

I moved from A to B. C pointed out that the vague text also reaches Notifications, and the code confirms it. So the user
can meet it without opening Trash, long after the Delete's own message is gone. I had also called the fix a few lines
myself, which argues for doing it.

One correction to B and C: Retry doesn't leave the user stuck with the vague text. If it fails again, the real reason
appears.

Option: B Confidence: confident Limits: necessary

### Q6: B, first answer

#### As the user

I open Checkout Trash to free disk space. One folder says background removal is unavailable. I press Retry and get
nowhere. I don't know whether to wait for Farhelm, fix permissions or investigate the folder on the host.

I may have seen an explanation when I deleted the session, but that could have been hours ago.

#### Decision

Show the actual reason the folder couldn't be moved alongside Retry in Checkout Trash. Update the reason when another
attempt fails, and keep the generic explanation for cases where Farhelm genuinely has no more information.

#### Why

Delete already receives the individual checkout IDs and their move errors. It includes those errors in its immediate
notice, then discards the association between each checkout and its failure.

The background remover already records failures by checkout, translates permission errors into useful advice, and
supplies the reason that Trash displays. Startup recovery uses that facility too. Recording the initial failure through
the same mechanism is a small, well-contained improvement.

The reason belongs where the user decides what to do next. Having it in an earlier notification is helpful but
insufficient.

#### What the user would still run into

The operating system may give only a broad explanation such as permission denied. Farhelm cannot always know which
permission or external condition caused the failure.

Restarting the supervisor retries outstanding removals, so the reason may change or disappear if the problem has
cleared. That is the useful behavior for a display of the current failure.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q6: B, final answer

#### As the user

I open Checkout Trash because I want to free disk space. One folder says background removal is unavailable. I don't know
whether Farhelm has stopped working or whether I need to fix something about that folder.

I might have seen the original explanation during Delete, but that could have been hours ago.

#### Decision

Show the actual reason the folder couldn't be moved beside Retry in Checkout Trash. Update it when another attempt
fails.

#### Why

A is correct about the narrow circumstances. The checkout must first reach Trash successfully, then encounter trouble
during the separate move that prepares it for removal. Delete already explains that failure, and Retry can recover the
reason.

The remaining issue is unusually cheap to fix. The failed move already returns the checkout ID and error together.
Startup recovery and Retry already pass failures to the same helper that supplies Trash with its explanation. Delete can
do likewise before releasing its existing protection against premature failure reports.

This also keeps the explanation consistent between the initial notice, Trash and Notifications. A user shouldn't need to
attempt removal again just to recover information Farhelm already had.

#### What the user would still run into

None for a failed move whose cause Farhelm received. A generic explanation remains appropriate when Farhelm genuinely
has no recorded failure to report.

#### Doubts

None.

#### What changed

A narrowed my assessment of the frequency and consequences. That makes this suitable for a small follow-up alongside
related work, without a dedicated project. The existing helper makes leaving the inconsistency harder to justify.

Option: B Confidence: confident Limits: none

### Q6: C, first answer

#### As the user

I delete a session in an environment whose checkout is supposed to be discarded in the background. Moving that folder
aside fails because of a permissions error or a locked file. Later I open Checkout Trash (or see a trash notice in the
Notifications bell) and read "background removal is unavailable; retry to try freeing this folder again." That makes it
sound like Farhelm's background remover is broken or turned off, so I click Retry blindly and hit the same failure
instead of seeing what is actually wrong with the folder.

#### Decision

Fix this in a small follow-up so that when Delete fails to move a discarded checkout aside for background removal,
Checkout Trash records and displays the actual failure reason instead of the generic "background removal is unavailable"
message.

#### Why

When something fails on disk, the real error is what tells the user how to fix it (such as checking permissions or
closing a program holding the folder). Saying "background removal is unavailable" is misleading when the remover is
running fine and the move itself hit a concrete OS error.

In `teardown.rs`, `resume_journaled` already returns every `(id, error)` failure right before `retirement` is dropped,
and `trash_remover.failed(id, &error)` already exists and is already called by both startup recovery
(`trash_remover.rs`) and Trash Retry (`core.rs`). Only Delete's teardown path omitted the call, causing the next
listing's `annotate` to synthesize the generic fallback (which then propagates into Notifications too). Forwarding those
errors (plus `enqueue` / task errors) to `trash_remover.failed` is roughly a ten-line fix with no new complexity.

#### What the user would still run into

None. Only a genuinely untracked record with no recorded attempt would still fall back to the generic message, which is
necessary when no failure was ever observed.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q6: C, final answer

#### As the user

I delete a session in an environment whose checkout is supposed to be removed in the background, and moving that folder
aside fails (for example, due to permissions or a locked file). Later, when I open Checkout Trash—or see a trash notice
in the Notifications bell—it says "background removal is unavailable; retry to try freeing this folder again." That
makes it sound like Farhelm's background remover is broken, so I press Retry blindly instead of seeing what is wrong
with the folder.

#### Decision

Fix this in a small follow-up so that when Delete fails to move a discarded checkout aside, Checkout Trash records and
shows the real failure reason instead of the generic "background removal is unavailable" message.

#### Why

Member A's point that Delete's immediate notice already mentions the error doesn't solve the problem: the user may have
dismissed that notice or deleted the session hours earlier, and once `annotate` synthesizes
`"background removal is unavailable"`, that misleading text also propagates into persistent Notifications bell trash
notices. Making someone press Retry just to discover an OS error Farhelm already had in hand wastes time and
misdiagnoses the fault.

In `teardown.rs`, `resume_journaled` already returns each `(id, error)` right before `retirement` drops, and
`trash_remover.failed(id, &error)` already exists and is already called by both startup recovery
(`trash_remover.rs:370`) and Trash Retry (`core.rs:6370`). Forwarding Delete's failures to the same method is roughly
ten lines of code—it doesn't need its own big plan, just a small follow-up PR or inclusion alongside related
trash/delete cleanup.

#### What the user would still run into

None for this case. Only genuinely untracked records with no observed failure still fall back to the generic message,
which is necessary when Farhelm has no failure to report.

#### Doubts

None.

#### What changed

Held Option B. Member A's arguments (rarity and the immediate Delete notice) don't outweigh fixing a roughly ten-line
omission that reuses an existing helper and stops a misleading message from reaching both Checkout Trash and the
Notifications bell.

Option: B Confidence: confident Limits: none

### Q7: A, first answer

#### As the user

My agent is busy and a side shell freezes. I close that tab, agree to end what's in it, and Farhelm refuses. Its advice
is to delete the whole session, with the agent that's still working. I'd be annoyed: I want the frozen tab gone and my
agent left alone.

#### Decision

Yes, one more thing. Closing a hung tab should end just that tab when Farhelm knows which program belongs to it, without
touching the session or its agent.

#### Why

This plan taught Delete to end a hung tab when Farhelm knows its process. Closing the tab still refuses, although
Farhelm knows the same process and I gave the same permission. The council's 2026-12-23 decision left this open because
it wasn't part of that question, and I found no later decision or plan.

A queued finding, `unreadable-tab-close-advises-session-delete.md`, covers only the wording. It notes that contact often
returns within a minute, so the refusal should first say to wait and try again. A lasting hang should then be closable.
Take this up with that finding and Q1, since all three are about the same stuck tab.

The two slightly outdated docs pages can wait for the next docs refresh, but I found no reminder note for them. Someone
should leave one. The other leftovers in the report can stay.

#### What the user would still run into

- **A tab whose program Farhelm can't identify** still can't be closed. This is necessary, because ending the wrong
  program would be worse.

#### Doubts

I didn't work out the cost of ending one tab while the agent runs. How often tabs hang is unknown.

Option: B Confidence: unsure Limits: necessary

### Q7: A, final answer

#### As the user

I delete one session in a slow sandbox. After 20 seconds the progress mark disappears and the session looks normal
again. I'd think my click was lost and go back to work in it, and then it could vanish while I type.

#### Decision

Yes, two follow-ups and a note:

1. Keep showing that a slow Delete of a sandbox or container session is still running.
2. Report late failures of deleting a whole sandbox or container in Notifications.
3. Leave a reminder note for the next docs refresh about the two outdated pages.

#### Why

- **Slow sandbox Delete (C's item):** I confirmed it. This plan rewrote the message to say that the Delete may still
  happen and that Notifications will explain a failure. The app throws that message away. It is queued as
  `slow-environment-session-delete-goes-quiet.md`.
- **Whole-sandbox Delete (B's item):** I agree. A sandbox I believe is gone may still be there, with the reason only in
  a log. It is queued too, and belongs in the same work as Q2.
- **Docs:** the reminder note is allowed and costs almost nothing.

The rest needs no follow-up from this plan:

- **Terminal that never answers:** this gap is older than the plan, and the rules accept it.
- **Unusable answer from a sandbox:** the wording is slightly off, but the result shown is right.
- **Failed chat with an unreadable tab:** it is already queued, and should be settled with Q1.

#### What the user would still run into

- **A frozen tab can't be closed on its own,** even when Farhelm knows its program. Removing this takes a new decision,
  best made with Q1. It is small, because tabs rarely hang for long and the agent keeps working beside it.
- **A slow sandbox can take minutes to answer.** This is necessary.

#### Doubts

I didn't check how often sandbox Deletes pass 20 seconds.

#### What changed

C's item is a better answer than mine. It is more likely to happen, and it leaves this plan's own message unseen. B's
whole-sandbox item belongs here because the settled Q2 doesn't name it. I no longer list closing a hung tab as a
follow-up from this plan. The plan deliberately left it out, and it needs its own decision.

Option: B Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I delete a whole sandbox, get told to watch Hosts for the result, and come back to a perfectly ordinary-looking sandbox.
Was the deletion refused? Is it still pending? Am I still paying for it?

I'd also be concerned if Farhelm said a launch failed and silently left an agent running on my Mac without any session
from which to stop it.

#### Decision

Follow up on late failures of whole-sandbox and whole-container deletion, and on failed starts where Farhelm never
managed to check the agent. Correct the remaining misleading messages and documentation alongside those changes.

#### Why

Whole-environment deletion has a separately queued gap. An early refusal arriving after 20 seconds can return the host
to its ordinary appearance with the reason only in the log. Give it the same notification treatment as session deletion.

For failed starts, the cleanup currently treats a terminal that never answered like one whose agent was known to have
exited. Without a process identity or readable marker, cleanup can then appear successful. Investigate retaining
reliable identity earlier and warn when cleanup is uncertain. The draft release note overstates what's guaranteed.

Also correct the message that blames a disconnected environment when it actually returned an unusable answer. Refresh
the two documentation pages and reconcile the queued disagreement about confirmed deletion of a failed chat with an
unreadable tab. The pending Replace correction needs no duplicate work.

#### What the user would still run into

An agent already beyond safe identification may require manual intervention. Farhelm cannot safely guess which process
to end.

#### Doubts

I couldn't establish how often the never-answering terminal leaves a surviving agent, or how cheaply Farhelm could
prevent it. The potential consequence warrants investigation.

Option: B Confidence: confident Limits: necessary

### Q7: B, final answer

#### As the user

I delete a session in a slow sandbox. Its progress indicator disappears, and the session looks usable again. I might
resume working in a session that's about to disappear.

Separately, if a shell tab freezes while my agent is working, I want to close that tab without sacrificing the agent.

#### Decision

Keep slow session deletions visibly pending and report late whole-environment deletion failures. Let Close end a hung
tab whose original process Farhelm still tracks, and warn when a failed launch may have left an agent running unchecked.

#### Why

C identified the clearest omission. The desktop app discards the helm's 20-second explanation. Keep a neutral message
visible until the outcome is known, including for bulk deletion. Whole-environment failures that leave an
ordinary-looking host also warrant the existing queued follow-up.

A's Close proposal makes sense for a previously identified tab. Reuse its retained process identity and restrict cleanup
to that tab. Resolve the queued failed-chat deletion disagreement alongside this work.

When a new terminal never answers, distinguish inability to check the agent from evidence that it ended. Investigate
acquiring its identity earlier. Correct the misleading connection-loss explanation for an unusable reply alongside the
timeout work.

Leave a reminder for the next dedicated docs refresh covering container warnings and late notifications.

#### What the user would still run into

Farhelm cannot safely terminate an unidentified process. Earlier identification could reduce that gap, but a process
that escapes identification may still need manual intervention.

#### Doubts

The cost of obtaining reliable identity before the first terminal reply remains uncertain.

#### What changed

I added C's missing progress message and A's narrowly scoped Close proposal. Both address ordinary user expectations
that the landed changes leave unmet. I retain the other follow-ups, with the documentation changes reserved for the docs
refresh.

Option: B Confidence: confident Limits: necessary

### Q7: C, first answer

#### As the user

I delete a session running inside a slow sandbox or container. After 20 seconds, the spinner simply disappears and the
session row goes back to looking completely normal and clickable—nothing tells me Delete is still running or that
Notifications will report a failure. Thinking my click did nothing, I click Delete again or keep working in a session
that may vanish mid-sentence. Separately, if I read the help docs on the session list or Stop/Restart/Delete, they still
describe the old container-cleanup bell behavior and don't mention late Delete or Replace failures appearing in
Notifications.

#### Decision

Plan two follow-ups beyond Q1–Q6: (1) make the desktop app display the 20-second "Delete is still running; Notifications
will say why" message on a slow sandbox or container session Delete instead of discarding it and restoring the row
quietly; and (2) update the two user docs pages now behind what landed in the next docs refresh.

#### Why

Commit `97fc94008` rewrote `environment_session_delete_carries_on` (`sessions/sandbox.rs`) specifically to tell users
that a slow environment-session Delete is still running and to watch Notifications for late failures—but
`environment_delete.rs` (`settle`) immediately calls `operations.forget()` on `CARRIES_ON` (504), throwing that message
away and dropping all visual progress for up to four minutes (`slow-environment-session-delete-goes-quiet.md`). Showing
it as a neutral in-progress line on the row and header (like Stop and suspend already does) completes what PR 9
promised.

Separately, `website/src/content/docs/docs/using/session-list.mdx` still says the row bell appears for "container
cleanup" failure rather than an unconfirmed container stop, and neither it nor `stop-restart-resume.mdx` mentions late
Delete/Replace failures going to Notifications. (If Q3 is planned, adding host and session names to stacked Delete
notices—`delete-notice-omits-host-or-session.md`—also pairs naturally there.)

#### What the user would still run into

Minor report leftovers remain intentionally untouched: an imprecise preamble ("ended before it answered") if a sandbox
sends a corrupt reply frame (where "cannot tell" and the real error still appear), and a double-fault failed-start
rollback message that already warns something may still run. Both are avoidable but small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

I delete a session in a slow sandbox or container, and after 20 seconds the spinner disappears and the row looks
completely untouched—I never see the message saying Delete is still running or that Notifications will report failures.
Or I delete a whole sandbox, wait past 20 seconds, and see it snap back to looking ordinary with no failure shown,
leaving me unsure whether I am still paying for it. Separately, if a side shell tab freezes while my agent is busy,
closing that tab refuses and tells me to delete the entire session.

#### Decision

Follow up on three user-facing gaps tied to this work, plus a docs reminder note: (1) show the 20-second "still running"
notice on slow sandbox/container session Deletes instead of discarding it; (2) report late failures of whole-sandbox and
whole-container Deletes in Notifications or Hosts instead of silently snapping back to normal; (3) let Close end a
lasting hung tab directly when Farhelm knows its process (and advise waiting on brief disconnects); and (4) add a
docs-refresh pointer note for the two outdated help pages.

#### Why

- **Slow environment-session Delete (`slow-environment-session-delete-goes-quiet.md`):** PR 9 rewrote
  `environment_session_delete_carries_on()` to tell users Delete is still running and Notifications will say if it
  fails, yet `environment_delete.rs` calls `operations.forget()` on 504 and throws that message away.
- **Late whole-environment Delete failures (`late-whole-environment-delete-failure-only-logged.md`):** Member B is
  right—Tensorlake's 30-second termination wait outlasts the 20-second reply bound, so an unsealed failure drops the 504
  and leaves a potentially still-billed sandbox looking normal with the reason only in the log.
- **Closing a hung tab directly:** Member A is right—PR 6 taught Delete to end a known-process hung tab, leaving Close
  refusing and advising users to destroy a working agent just to clear one frozen shell tab
  (`unreadable-tab-close-advises-session-delete.md` also notes brief disconnects should advise waiting first).
- **Docs note:** Per `website/AGENTS.md`, leave a `website/docs-notes.d/` note for `session-list.mdx` and
  `stop-restart-resume.mdx`.

Skipping Member B's other items: a never-answering terminal on Mac has no readable child PID (fundamental without
systemd), the corrupt-reply preamble still reports "cannot tell" plus the real error, and
`failed-chat-delete-ends-unreadable-tab.md` is already queued and aligns with Q1.

#### What the user would still run into

Minor leftovers remain intentionally untouched: an imprecise preamble if a sandbox sends a corrupt reply frame (where
the real error and uncertainty are still shown), and a failed start whose terminal never answered at all on macOS
(necessary: Farhelm cannot learn an unreported child PID).

#### Doubts

None.

#### What changed

Kept Option B and adopted Member B's whole-environment late-failure item (verified in
`late-whole-environment-delete-failure-only-logged.md`: Tensorlake's 30 s wait guarantees hitting the 20 s bound),
Member A's hung-tab Close item, and Member A's `website/docs-notes.d/` pointer-note mechanism per `website/AGENTS.md`;
rejected Member B's never-answering-terminal and corrupt-frame-preamble follow-ups as fundamental/too minor.

Option: B Confidence: confident Limits: small
