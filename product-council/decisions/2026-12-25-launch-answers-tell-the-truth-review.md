# Follow-ups after making session launch confirmations and outcomes tell the truth

- Outcome: tentative
- Reserved: yes, Q1 touches permission-free launch approval boundaries
- Asked by: landed-plan review of launch-answers-tell-the-truth
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

A recent batch of twelve launcher fixes updated how Farhelm handles typed model names, unfinished launch setups, managed
repository checkouts (fresh checkout folders Farhelm creates and tracks for a session), uncertain launch outcomes,
"Restart with" (restarting an existing session with a new model or settings), and one-click quick launches started
without opening the form. Reviewing those changes raised eight follow-up questions:

1. **Permanent permission-free approval switching checkout folders (reserved for the maintainer):** When Farhelm asks
   you to confirm starting an agent without permission checks into a managed checkout, the checkout folder it will use
   is shown in the form behind the question (the question text itself names the host). If the host reconnects while the
   question is open and refreshes the form to a different available checkout folder, choosing "Start, and don't ask
   again on this host" launches into the new folder instead of refusing — whereas "Start YOLO session anyway" and "Start
   guarded session instead" both refuse when the checkout folder changes. Should Farhelm hold "Start, and don't ask
   again on this host" to the original checkout folder too, or keep launching into whatever folder the form switched to?
2. **Lost host answer during "Restart with":** When you use "Restart with" and the connection to the host drops before
   the 20-second reply timeout finishes (a silent 20-second timeout already reports uncertainty, while an earlier drop
   does not), Farhelm still says "Restart error." — or, if you switched away, posts a notification saying the session
   did not start — even though the host may already have restarted the agent. New, Clone, and "Replace with" (creating a
   replacement session and removing the old one) were updated to report uncertain outcomes truthfully. Should Farhelm
   leave "Restart with" as is, wait for normal backlog triage, or schedule a follow-up fix now to report the uncertain
   outcome accurately?
3. **No waiting status while a queued launch looks up its checkout folder:** When you confirm a launch into a managed
   checkout while Farhelm still needs to look up the checkout folder — such as after choosing "Start guarded session
   instead" (which needs a fresh lookup) or after a reconnect — Farhelm queues the launch while waiting up to 20 seconds
   for the host to return the folder. During that wait, the launcher shows only its ordinary folder-lookup text with
   nothing saying a launch is queued, so the form looks idle — and editing any field cancels the queued launch. Should
   Farhelm leave the display as is, wait for normal backlog triage, or schedule a follow-up fix now to show a clear
   waiting status near Launch?
4. **Failed cleanup after an unconfirmed launch into a new sandbox or container:** When launching into a new disposable
   sandbox or container, if the host's answer to the launch is lost and Farhelm's immediate attempt to delete that new
   environment also fails, the error message still begins with "Not launched." even though an agent may be running
   inside the leftover environment (the rest of the message reports the cleanup failure and sends you to Hosts). Should
   Farhelm leave the message as is, or schedule a follow-up so it stops claiming "Not launched." and says the session
   may have started alongside the cleanup failure?
5. **Controls shifting under a mouse click in "Restart with":** In the "Restart with" dialog, typing a model name and
   clicking another control directly (without pressing Enter first) accepts the model and inserts or removes the
   "Changed" marker under the Model field while the mouse button is going down, shifting controls below it slightly out
   from under the pointer so the click misses. Farhelm already keeps a disappearing model-error message right below the
   Model field from shifting controls during a click, but not the "Changed" marker right above that error message.
   Should Farhelm leave this as is, or hold that marker's layout steady while a mouse click is in progress?
6. **Two rare quirks when clicking an already-selected control during a checkout-folder wait:** While a launch is
   waiting for its checkout folder, clicking a control that is already selected has two narrow quirks: (a) if a saved
   custom agent was edited outside the launcher during those seconds, the cancellation message blames "because you
   changed the setup" even though the launch would have been refused either way; (b) clicking an already-chosen Grok
   Build or Antigravity agent during that wait suppresses the optional "Restart setup" prompt (which offers to configure
   restart support) once if the waiting launch is later canceled or fails, though clicking the agent again or opening
   Settings still offers it. Should Farhelm leave both quirks alone, or fix one or both?
7. **Host-unavailable launch refusal naming no next step:** If the host disconnects while a launch waits for its
   checkout folder, the refusal says only "Not launched. The host became unavailable before the session could launch." —
   the same wording used when a host disconnects while waking from sleep or while checking restart support — without
   suggesting a next step such as checking Hosts or trying again once connected. Should Farhelm leave this wording as
   is, or add a brief next step?
8. **Anything else needed after these changes:** Beyond those seven questions, does anything else in these launcher
   changes need a fix, follow-up, or decision?

## As the user

1. I choose a managed checkout folder and press Launch to start an agent without permission checks. Farhelm asks me to
   confirm while the checkout folder sits in the form behind the question. While I read the prompt, the host briefly
   reconnects and the form refreshes to a different available checkout folder. I decide I trust this host and click
   "Start, and don't ask again on this host" expecting the launch I just asked for — not an unsupervised agent starting
   in a different folder I never reviewed.
2. I use "Restart with" to switch an existing session to a different model, and my connection to the host drops before
   the host answers. Farhelm tells me "Restart error." — or, if I already switched to another session, notifies me that
   the session did not start. I take that at face value and restart the session again once the host returns, potentially
   interrupting an agent that had already restarted and started working.
3. I answer "Start guarded session instead" on a slow host. The question disappears and the form looks just as it did
   while I was still filling it out, showing only the normal folder-lookup text. For up to 20 seconds I cannot tell
   whether my answer counted. Thinking it did not, I tweak a setting and inadvertently cancel a launch I did not know
   was waiting.
4. I launch an agent with an initial prompt into a new cloud sandbox or container, and my connection drops. The drop
   both loses the host's launch reply and makes Farhelm's immediate cleanup attempt fail. Farhelm's error opens with
   "Not launched." and then mentions the leftover sandbox. Trusting the opening sentence, I assume nothing is running,
   launch a duplicate session, or delete the sandbox without checking whether an agent was working inside.
5. In "Restart with", I type a new model name and immediately click Effort, Permissions, or Restart (in a narrow window
   where the dialog sizes itself to its contents) without pressing Enter first. As my mouse button goes down, Farhelm
   accepts the model, inserts the "Changed" line below the Model field, and slides the control I was aiming at down by
   one line. My click misses: at best I click again; if I am moving fast, I may not notice and restart with the old
   Effort or Permission setting.
6. While a launch is waiting briefly for its checkout folder, I click a control that is already selected. If someone
   edited my saved custom agent outside this window in those exact seconds, Farhelm cancels the launch (which it had to
   do anyway) but says I changed the setup. Or, if I am launching Grok Build or Antigravity without restart support set
   up and the waiting launch is later canceled or fails, the optional offer to configure restart support is skipped once
   until I click the agent again or open Settings.
7. While a launch is waiting for its checkout folder, the host disconnects. Farhelm returns me to the launcher with my
   settings intact and says: "Not launched. The host became unavailable before the session could launch." I see that
   nothing started and can check the host's status in the form, though Farhelm does not spell out whether it stopped
   waiting or expects me to press Launch again once connected.
8. Three other rough edges turn up in daily use:
   - I type `"sonn"` into the Model field, watch the suggestion list narrow to the Sonnet model I want, and click Launch
     (or press Enter). Instead of choosing the matching model or asking me to clarify, Farhelm starts a session with a
     model literally named `"sonn"` — and if I press Down first to pick from the narrowed list, selection lands on the
     "Harness default" option (the agent's built-in default model) ahead of the filtered match.
   - I launch an agent into a new sandbox or container, the host reply is lost, and Farhelm succeeds in deleting the
     sandbox afterward. Farhelm tells me "Not launched." even though the agent may have started and taken external
     actions before the environment was deleted.
   - I start a slow "Replace with" and switch to another session. After the 20-second timeout passes — even when the new
     session has already appeared in the session list while removing the old one is still finishing — the notification
     tells me the host did not confirm the session started instead of saying the replacement is still in progress.

## Decision

1. **Permanent permission-free approval switching checkout folders — confident (reserved for the maintainer):** Hold
   "Start, and don't ask again on this host" to the original checkout folder as well, so all three confirmation answers
   refuse if the checkout folder changed while the question was open (keeping the existing exception when waking a
   sleeping host, where no folder exists until the host wakes and the form says so). Check the original checkout folder
   both before saving the permanent host setting and again before launching: if the folder already changed when you
   click, save nothing, start nothing, and ask you to review before launching again; if it changes while the host
   setting is being saved, report clearly that the host setting was saved and let you review the new folder before
   launching. Keeping the current behavior of launching into the new folder was turned down because trusting a host for
   future launches is the broadest approval of the three and should not have the loosest check on where this agent
   starts. (Note: the question text itself names the host while the surrounding form shows the checkout folder, making a
   silent switch behind the prompt easy to miss.)
   - _Limits:_ After a folder change, you have to press Launch one more time (necessary: only you can approve launching
     into a different folder; small). Waking a sleeping host can still pick a different folder after waking (necessary:
     no folder exists before the host wakes, and the form states that; small). If the folder changes while saving the
     host setting, that setting remains saved even though the launch is refused (necessary: the save already completed
     on the host, and Farhelm reports both outcomes separately; small).
2. **Lost host answer during "Restart with" — confident:** Schedule a follow-up fix so that when the host's answer to
   "Restart with" is lost after the restart request was sent, both the launcher and any notification shown after you
   switched to another session say that the agent may already have restarted and to check the session once the host is
   back — matching New, Clone, and "Replace with". Keep definite refusals definite, and check during the follow-up
   whether plain Restart benefits from the same wording when its connection drops after sending. Leaving "Restart
   error." in place or waiting for ordinary backlog triage was turned down because saying the session did not start
   misstates what Farhelm knows and can lead you to interrupt an already-restarted agent.
   - _Limits:_ You still have to check the session yourself once the host reconnects (necessary: only the host knows
     whether it restarted the agent, and it cannot be reached; small).
3. **No waiting status while a queued launch looks up its checkout folder — confident:** Schedule a follow-up fix to
   show a visible waiting status near Launch whenever a launch is queued behind a checkout-folder lookup (for example,
   saying that the session will start once the checkout folder is known, announced to screen readers, without shifting
   controls on a fast lookup, and clearing as soon as the launch starts or is canceled). Keep the current behavior where
   pressing Launch again stays attached to the waiting launch instead of starting a second one or canceling it. Leaving
   the form looking idle or waiting for ordinary backlog triage was turned down because an unacknowledged waiting launch
   invites edits that silently cancel what you just asked to start.
   - _Limits:_ Editing the form or closing the launcher still cancels the waiting launch (necessary: Farhelm should not
     start a setup different from what you approved, and it explains why; small). You still wait for the host to supply
     the checkout folder (necessary; small). One-click quick launches started without the launcher form open still have
     their own separate silent wait (avoidable, tracked separately; small here because it is a different flow).
4. **Failed cleanup after an unconfirmed launch into a new sandbox or container — confident:** Schedule a follow-up fix
   so that when a launch into a new disposable sandbox or container loses its host reply and cleanup also fails, both
   the launcher error and any notification shown after you switched to another session stop claiming "Not launched."
   Instead, state that the session may have started alongside the cleanup failure and keep the instruction to check
   Hosts before deleting the environment or launching again — without claiming the environment is definitely still
   running (since cleanup can also fail after the machine is gone). Keep "Not launched." only for definite refusals.
   Leaving "Not launched." was turned down because a single connection drop or provider outage can cause both failures
   together, and the opening sentence is what users act on.
   - _Limits:_ You still have to check Hosts once the host or provider is reachable to see whether an agent started or
     which parts of cleanup finished (necessary: both the launch reply and cleanup failed; small).
5. **Controls shifting under a mouse click in "Restart with" — confident:** Schedule a follow-up fix to hold the
   "Changed" marker under the Model field steady while a mouse click outside the Model field is in progress in "Restart
   with" — applying the typed model immediately and updating the marker's layout only on mouse release, in both
   directions (appearing and disappearing). Leaving this unfixed was turned down because typing a model and clicking
   Effort, Permissions, or Restart is an ordinary sequence, and Farhelm already keeps the model-error line directly
   below it from shifting controls during a click. Freezing the entire dialog layout during clicks was turned down as
   disproportionate complexity.
   - _Limits:_ Switching to a model that changes other rows — such as clearing an unsupported Effort choice or changing
     how controls wrap — can still shift controls below (partly necessary because an unsupported choice cannot be
     honored, and avoidable for wrapping only by freezing the whole form; small, because "Restart with" keeps the agent
     type fixed and hits this far less often than the "Changed" marker).
6. **Two rare quirks when clicking an already-selected control during a checkout-folder wait — tentative
   (recommendation):** Recommend leaving both quirks as they are for good. Neither loses work, launches the wrong setup,
   or blocks any feature, and both require an unlikely coincidence during a short wait (even rarer once item 3 shows a
   waiting status). Trying to tell external custom-agent edits apart from your own edits, or remembering a suppressed
   optional restart-setup prompt across a canceled or failed launch, was turned down as unjustified complexity for
   negligible benefit. Rewording the shared cancellation line to a neutral "because the setup changed" (proposed by one
   member) was turned down by the majority because it makes the everyday case — where you genuinely edited the form
   during a wait — sound as if something changed behind your back.
   - _Limits:_ In the rare coincidence where a saved custom agent changes outside the launcher during a checkout wait
     and you click an already-selected control, the cancellation message blames your edit instead of an outside change
     (avoidable by using neutral wording or distinguishing outside edits from your own; small, because the timing is
     very rare and reviewing the setup before launching again is still the right action). Clicking an already-selected
     Grok Build or Antigravity agent during a checkout wait that is later canceled or fails skips the optional "Restart
     setup" offer once (avoidable by remembering the suppressed offer; small, because clicking the agent again or
     opening Settings still offers it).
7. **Host-unavailable launch refusal naming no next step — tentative (recommendation):** Recommend leaving "Not
   launched. The host became unavailable before the session could launch." as it is for good. Opening with "Not
   launched." and returning you to the launcher form with your settings intact and Launch ready already makes clear that
   nothing started and Farhelm is not retrying automatically, while the host's own status in the form shows whether it
   is reconnecting, asleep, or needs attention in Hosts. Appending a fixed next step such as "Try again when it's
   connected." (proposed by one member) was turned down by the majority because the right recovery varies by cause and
   the existing sentence does not leave users stuck.
   - _Limits:_ The message does not explicitly state that Farhelm will not retry automatically or tell you to press
     Launch again once connected (avoidable by adding a short sentence; small, because "Not launched." and the returned
     form already convey that).
8. **Anything else needed after these changes — tentative (recommendation):** Recommend following up on three remaining
   items (tentative because one member remained unsure whether the already-tracked model-fragment issue needs special
   scheduling beyond normal backlog triage, and members split 2-1 on the third item):
   - **Typed model fragments:** Prioritize the already-tracked typed-model-fragment issue so that when typed text in the
     Model field matches listed models without matching a listed model's exact name, clicking Launch, pressing Enter, or
     leaving the field stops and asks you to pick a match or explicitly confirm the text as a custom model name (and
     pressing Down lands on the filtered match rather than "Harness default"), instead of silently launching with a
     literal fragment like `"sonn"`.
   - **Successful cleanup after an unconfirmed sandbox or container launch:** Fix this alongside item 4 so that when a
     launch into a new sandbox or container loses its host reply and Farhelm deletes the environment afterward, the
     message stops claiming "Not launched." and instead says the host did not confirm the launch before Farhelm removed
     the environment — so you know the agent may have started briefly before deletion.
   - **Slow "Replace with" notification after switching away (recommended by two of three members):** Update the
     notification shown after you switch away from a slow "Replace with" that passes its 20-second timeout so it says
     the replacement is still in progress and to check the session list before retrying, rather than showing the generic
     lost-launch notification even when the new session has already appeared. Leave the remaining minor leftovers from
     these changes alone (switching apps while typing a model and a silent close when choosing "Launch without" were
     already fixed separately, and outdated launcher documentation pages can wait for the next routine documentation
     update).
   - _Limits:_ Intentionally entering a custom model name that happens to match listed models requires explicitly
     confirming it (necessary: Farhelm cannot guess whether a fragment is a filter or a custom name; small). After an
     unconfirmed sandbox or container is deleted, Farhelm cannot tell you whether the agent took any action before
     deletion (necessary: the reply was lost and the environment is gone; small). A slow replacement's final outcome
     stays unknown while it is still running (necessary; small). If the slow-replacement notification change is skipped,
     switching away from a slow replacement can still show the generic lost-launch notification while the new session is
     already in the list (avoidable because Farhelm already knows the replacement is continuing; small if you check the
     session list as told, though misleading when the replacement is already visible).

## Why

1. **Q1:** Permanent host approval (`"Start, and don't ask again on this host"`) is the broadest consent of the three
   YOLO answers and should not enforce a looser check than the single-launch answers. Members A and B also caught a
   factual error in the brief: the YOLO prompt text names the host, while the checkout folder is shown in the form
   behind the prompt, making a background reconnect switch easier to miss. Commit `f6e74377d` (`#6717`) already made
   every answer to plain Replace's YOLO prompt check what was shown before and after saving; in
   `crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs`, `current` already checks before saving and
   `submit_or_wait_for_preview` runs after saving. Adding `ask.asked_checkout()` to both checks (while keeping the
   sleeping-host wake exception where no folder existed yet) reuses the existing `stale_launcher_answer` messaging —
   reporting a saved host setting separately when the folder shifts during the save round-trip — with minimal code.
2. **Q2:** `"Restart error."` and `Notice::LaunchNotStarted` violate the maintainer's 2026-12-24 truth ruling
   (`product-council/decisions/2026-12-24-messages-tell-the-truth.md`). A silent 20-second timeout during Restart with
   already uses truthful uncertain wording; only a faster connection drop reports an error, a distinction no user could
   guess. `crates/farhelm-helm/src/sessions.rs` (`do_restart_session_named`, `CreateUnanswered`), `lib.rs`
   (`http_error`), and `crates/gui/farhelm-gui/src/launcher/launch.rs` (`settle`) already implement the exact pattern
   for New, Clone, and Replace with, scoped strictly to after the restart request is sent (keeping pre-send failures
   definite), alongside updating `CONTRACT/session-creation.md` (`R-Q8HQG`) and `crates/SHARED/agent-relay.md`
   (`R-9972H`). Fixing the restart route also lets the follow-up check whether plain Restart should share the wording.
   There is no open design question left for ordinary triage.
3. **Q3:** After committing to a launch via `"Start guarded session instead"` (or a YOLO answer waiting on a reconnect),
   showing only the ordinary `"Resolving checkout folder…"` text makes the form look idle for up to 20 seconds while any
   form edit silently cancels the armed launch. The launcher already tracks the queued state in `self.checkout.armed`
   (`checkout_launch_waits()` in `crates/gui/farhelm-gui/src/launcher/view/checkout.rs`), so drawing a waiting status
   near Launch (replacing or sitting cleanly in place of the lookup line without layout shift, announced to screen
   readers) adds no new state and keeps pressing Launch again idempotent. Member B also noted the same convention fits
   the similar Restart-setup check wait (tracked separately).
4. **Q4:** The brief framed the lost launch answer and failed cleanup as two independent failures, but all three members
   pointed out that a single network drop, provider outage, or hung container daemon naturally causes both at once —
   especially for cloud sandboxes. Leading with `"Not launched."` contradicts the risk that an agent is running inside a
   surviving, billed environment. In `crates/farhelm-helm/src/provisioning/tensorlake_add.rs` (lines 1400–1445), the
   launch error already carries `CreateUnanswered`, so updating `launch_left_behind` in
   `crates/farhelm-helm/src/environment/mod.rs` (and avoiding `Notice::LaunchNotStarted` in `run_failed`) is a small,
   contained fix that preserves `"Not launched."` for definite refusals.
5. **Q5:** Typing a model in `"Restart with"` and clicking Effort, Permissions, or Restart (in a narrow content-sized
   window) is a normal workflow, and the form's own response to the mouse press shifts the target away before mouse-up.
   `crates/gui/farhelm-gui/src/launcher/view/model_field.rs` already maintains `shown_at_press` and
   `model_release_watch` specifically to hold the model-error line steady during a click;
   `changed_marker(Changed::Model)` sits one line above it. Extending `shown_at_press` to hold that marker in both
   directions is tiny, adds no new state model, and makes adjacent lines behave consistently without trying to freeze
   the whole form.
6. **Q6:** Both checkout-wait quirks require an unlikely combination of coincidences during a short wait — even rarer
   once Q3 makes the wait visible — and neither loses work, starts the wrong setup, or blocks access to any feature.
   Tracking external versus local custom-agent edits in `choose_custom_agent` or carrying deferred hook prompts across
   dropped `Armed` waits adds subtle state to code that has already needed repeated repairs. While Member B proposed a
   zero-state wording change on the first quirk (`LAUNCH_CANCELED` from `"because you changed the setup"` to neutral
   `"because the setup changed. Review it before launching again."`), Members A and C concluded that weakening the
   99.99% normal user-edit message to sound like an unprompted change is a net loss, and C verified that
   `hook_question.rs` already uses `StaleAnswer::Setup` rather than `LAUNCH_CANCELED` for automatic folder changes.
7. **Q7:** `HOST_LOST` (`"Not launched. The host became unavailable before the session could launch."`) is short,
   accurate, and shared across checkout waits, host wakes, and Restart-setup waits. The `"Not launched."` lead and the
   returned form with Launch ready already show that Farhelm stopped waiting rather than retrying automatically, and the
   launcher shows the host's live status. Because recovery varies (automatic reconnect, waking a sleeping host, or
   inspecting Hosts), appending a generic instruction adds churn without preventing real user confusion.
8. **Q8:** Checking the landed commits and review queue surfaced three concrete follow-ups beyond Q1–Q7:
   - `review_feedback_queue/model-filter-enter-stores-fragment.md` (`high`) was amplified by `#6322` (`5bcc2d181`): in
     New and Clone, typing `"sonn"` and clicking Launch now sends literal `"sonn"` immediately on that click, and
     `model_options` places `HarnessDefault` at row 0 ahead of filtered matches. No plan covers it yet.
   - In `tensorlake_add.rs:1422`, the `Ok(())` successful-cleanup arm right above Q4's `Err(cleanup)` arm produces a
     self-contradictory `"Not launched. The host didn't confirm the launch: …"` (`session_launch_failure_tests.rs:681`),
     hiding that an agent could have acted before deletion; fixing it alongside Q4 uses the same `CreateUnanswered` flag
     in a few lines.
   - In `sessions.rs:5989`, `replace_session` already sends `HelmMarker::ReplaceReplyBound` on a 20-second deadline, but
     `launcher/launch.rs:1245` ignores it when posting `Notice::LaunchMayStillStart` for a moved-on user. Other items in
     the report need no action: `"Launch without"` and app-switch model-field handling already landed in
     `launcher-finds-agents-and-models` (`#6707`, `#6704`), lagging docs pages wait for the routine docs refresh, and
     remaining test/queue notes are harmless.

## Where the members differed

- **Q1:** All three members agreed unanimously and confidently on Option A from round 1. Members A and B independently
  corrected the brief's description, noting that the YOLO question text names the host while the surrounding form shows
  the checkout folder.
- **Q2:** All three members agreed unanimously and confidently on Option C from round 1. Member A additionally noted
  that plain Restart shows the raw connection error after `"Restart:"` and suggested checking whether the same sentence
  helps there; Member C noted that handling it on the restart route covers plain Restart too.
- **Q3:** All three members agreed unanimously and confidently on Option C from round 1. Member A suggested replacing
  the existing lookup line in place so nothing shifts on a fast lookup, while Member B suggested using the same
  convention for the Restart-setup check wait and announcing the status to screen readers.
- **Q4:** All three members agreed unanimously and confidently on Option B from round 1, and all three independently
  noted that a single connection drop or provider outage can cause both the lost launch reply and the cleanup failure
  together. (In round 1 Member A initially remarked that `"Not launched."` could stay when cleanup succeeded, then
  reversed that view during the round-2 debate on Q8.)
- **Q5:** In round 1, Members B and C chose Option B while Member A chose Option A, arguing that other rows such as
  Effort can still move and that the lost-Launch-click case was already fixed. In round 2, Member A moved to Option B
  after noting that the launcher already holds the adjacent model-error line steady during clicks and that in a narrow
  content-sized window the `"● Changed"` line can move Restart too — making Option B unanimous and confident. The best
  argument against Option B is that accepting a model can still alter or wrap other rows in rarer cases and the
  suggestion popup sometimes covers controls directly below the field.
- **Q6:** In round 1, Members A and C chose Option A while Member B chose Option B on the first quirk only, proposing a
  zero-state wording tweak (`"because the setup changed. Review it before launching again."`) while leaving the missed
  optional Restart-setup offer alone. Nobody moved in round 2, leaving a 2-1 majority for Option A (tentative). The best
  argument for Option B is that a single neutral sentence fixes the inaccurate attribution with zero new state; Members
  A and C argued that making the everyday user-edit message sound as if something shifted behind the user's back is a
  worse tradeoff for an extraordinarily rare coincidence, and Member C verified that `hook_question.rs` already uses
  `StaleAnswer::Setup` rather than `LAUNCH_CANCELED` for automatic folder changes.
- **Q7:** In round 1, Members A and C chose Option A while Member B chose Option B
  (`"Check Hosts and try again when it's connected."`). In round 2, Member B dropped `"Check Hosts"` (proposing
  `"The host became unavailable before launch. Try again when it's connected."`) to clarify that Farhelm will not retry
  automatically the way it does during a host wake, while Members A and C held Option A because `"Not launched."` and
  the returned form already communicate that and recovery depends on why the host dropped. Remains 2-1 for Option A
  (tentative).
- **Q8:** In round 1, Member C chose Option A, Member A chose Option B (unsure) for the queued typed-model-fragment
  issue, and Member B chose Option B (confident) for the successful-cleanup `"Not launched."` wording and the slow
  Replace moved-on notification. (Note on the script's letter comparison: Members A and B both voted `B` in round 1 for
  completely different items.) In round 2, Member C moved from Option A to Option B after verifying all three points in
  the code, Member B adopted Member A's model-fragment point, and Member A adopted Member B's successful-cleanup point
  while remaining unsure whether the already-queued model-fragment item needs extra scheduling beyond normal triage —
  yielding a tentative unanimous Option B on items (1) and (2), and 2-1 (Members B and C) on item (3). The best argument
  against scheduling the model-fragment item here is that it is already tracked in the review queue; the best argument
  against changing the slow-Replace moved-on notice (Member A's view) is that the generic notice is imprecise rather
  than false and already tells the user to check the session list.

## Members' answers

### Q1: A, first answer

#### As the user

I start an agent without permission checks into a fresh checkout. Farhelm asks if I'm sure, with the folder shown in the
form beside the question. My laptop briefly loses the host, and the form quietly moves to another folder. I press
"Start, and don't ask again on this host".

I'd rarely notice the folder change. When I did, I'd expect all three answers to treat it the same way.

#### Decision

All three answers refuse if the checkout folder is no longer the one the question was asked about. If it has already
changed when I press, nothing is saved or started, and Farhelm says to review and launch again. If it changes while the
setting is being saved, Farhelm also says the setting was saved.

#### Why

This is the broadest consent of the three, so it shouldn't have the loosest check. The harm is small, because the new
folder is another fresh checkout of the same repository on the same host. The fix is also small.

- **Correction to the brief:** the question's text never names the folder; only the form does.
- **Precedent:** #6717 already made every answer to plain Replace's question check what was shown, with the permanent
  answer checking before and after saving.
- **Implementation:** this answer already checks twice, but against the latest form. Adding the original folder to that
  check reuses the existing messages.

#### What the user would still run into

- **One more press after a folder change.** Necessary: only I can agree to the new folder.
- **Waking a sleeping host may pick another folder.** Necessary: no folder is known before the host wakes, and the form
  says so.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I choose a checkout folder, press Launch and get a warning about running without permission checks. While I read it, the
host reconnects. I decide I trust this host and choose “Start, and don't ask again on this host.”

I expect the session I originally asked for to start. I wouldn't think to reread the folder behind the question before
answering.

#### Decision

Hold all three answers to the original checkout folder. If it changed, stop and let me review it. If the host setting
was already saved, say so explicitly.

Keep the exception for an answer that actually wakes a host after Farhelm showed that the folder would be chosen on
wake.

#### Why

Trusting a host for future launches and choosing where this particular agent starts are separate decisions.

The question actually names the host, with the folder shown in the surrounding form. That makes an unexpected change
easier to miss. The permanent answer already checks that the displayed launch stays current through saving. It should
also check the original folder before saving and before launching, using the protection the other answers already have.

This agrees with the maintainer's decision about questions showing what you agree to.

#### What the user would still run into

A changed folder requires another press because the original destination is unavailable. A successful host-setting
change can survive a subsequent refusal. Both actions were requested, and Farhelm should report their outcomes
separately.

#### Doubts

None. This is still the maintainer's reserved decision.

Option: A Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I launch a YOLO session into a new managed checkout, and Farhelm asks me to confirm while the form shows the checkout
folder it is about to create. While I am reading the question, the host reconnects and switches the form to a different
checkout folder. I click "Start, and don't ask again on this host" expecting the launch I was just asked about—not an
unsupervised YOLO agent starting in a different folder I never reviewed.

#### Decision

Pin the checkout folder for "Start, and don't ask again on this host" too, so all three confirmation answers refuse if
the checkout folder changed while the question was open (except when waking a sleeping host, where no folder existed
yet). Check the folder before saving the host setting as well as after; if the setting succeeds before the folder
changes, report that the setting was saved and let the user review before launching.

#### Why

YOLO confirmation is a safety boundary, and all three answers should enforce one rule (`R-JKVMN`,
`2026-12-24-questions-show-what-you-agree-to.md`, and `#6717`). When an inline YOLO prompt takes focus, users read its
buttons rather than re-scanning the Folder row for background reconnect updates. Checking the pinned `checkout_path` in
`current` before writing prevents saving a permanent host setting on an already-stale question, and passing
`ask.asked_checkout()` into `submit_or_wait_for_preview` closes any post-write race while `stale_launcher_answer`
already reports a saved setting. The change reuses existing checks with low complexity.

#### What the user would still run into

Waking a sleeping host still allocates the folder after waking (necessary: no folder exists until the host wakes, and
the form says so). If the folder changes during the network round-trip that saves the host setting, the setting stays
saved while the launch is refused (necessary: the write already completed on the host, and Farhelm reports both).

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

I change a session's model with "Restart with" and my connection drops. Farhelm says "Restart error." I assume nothing
happened and try again when the host is back. The agent may already have restarted and begun working, and a second
restart can interrupt it.

I'd want to be told that Farhelm doesn't know, and to look at the session first.

#### Decision

When the answer to "Restart with" is lost, Farhelm says the agent may already have restarted and to check the session
once the host is back. The notice shown if I've moved on says the same.

#### Why

"Restart error." states something Farhelm doesn't know. The maintainer already ruled that every untrue message gets the
smallest correction that makes it true, and New, Clone and "Replace with" now follow that.

A silent 20-second timeout during "Restart with" is already worded correctly. Only the faster connection drop is wrong,
a difference no user could guess.

The pattern exists from the launch fix, so this is mostly reuse plus two rule edits. It should apply only once the
restart itself was sent, because losing an earlier read means nothing restarted. There is nothing left for triage to
decide.

#### What the user would still run into

- **I have to check the session myself once the host is back.** Necessary: only the host knows whether it restarted the
  agent, and it can't be reached.

#### Doubts

Plain Restart shows the raw connection error after "Restart:". That isn't untrue, but the follow-up should check whether
the same sentence helps there.

Option: C Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I restart an agent with a different model, switch to another session and get a notification that the first session
didn't start. I would try again. If the agent actually restarted, I could interrupt it a second time.

I'd want to know that Farhelm lost contact and that I should check the existing session before doing anything else.

#### Decision

Schedule the follow-up. Say that the agent may already have restarted and to check the session once the host is back.
Give the same advice in the launcher and in notifications.

#### Why

A lost answer tells me nothing about whether the restart happened. The generic error is unhelpful, and the notification
can be outright false.

The helm already distinguishes requests that never went out from ones that went out without a usable answer. Apply that
distinction to the restart request itself, including an unusable reply. Keep definite refusals definite.

Restart deserves its own wording because I am looking for changes to an existing session. A new session appearing in the
list is not what I'm waiting for.

The written rules explicitly preserve today's behavior here. Change them alongside the fix. The maintainer's decision to
correct untrue messages provides enough direction to schedule it.

#### What the user would still run into

Until the host can be reached, Farhelm may have no way to establish whether the restart happened. An immediate
definitive answer is impossible in that case.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I use "Restart with" to restart a session with a new model or conversation, and the connection to the host drops before
the host answers. Farhelm says "Restart error."—or, if I switched to another session, posts a notice that the session
didn't start. I assume nothing happened and try restarting again, even though the host may already have restarted the
agent.

#### Decision

Plan a follow-up so a dropped host connection during "Restart with" reports that the host didn't confirm the restart,
the agent may already have restarted, and to check the session once the host is back—both in the launcher and in the
notification if the user moved on, matching New, Clone, and "Replace with".

#### Why

Saying "Restart error." or "Session didn't start." when the restart may have gone through violates the maintainer's
2026-12-24 ruling that every untrue message gets the smallest correction that makes it true. Deferring this to ordinary
triage adds another round-trip for a clear, high-priority untruth whose fix mirrors `CreateUnanswered` right next door
in `sessions.rs` (`do_restart_session_named`, `http_error`, `launch.rs`, plus `R-Q8HQG` and `R-9972H`). Handling it on
the restart route also makes plain Restart truthful when the connection drops after sending.

#### What the user would still run into

Farhelm still cannot tell whether the agent actually restarted until the host reconnects (necessary: the host's answer
was lost on the wire).

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

I answer "Start guarded session instead". The question closes and I'm looking at the form again, as if my answer did
nothing. On a fast host the session starts a moment later. On a slow one I wait up to 20 seconds, wonder whether my
press counted, and perhaps change something, which cancels the launch.

I'd want one line telling me it's on its way.

#### Decision

While a launch is waiting for its checkout folder, the form says so, for example "The session will start once the
checkout folder is known." This covers every answer or press that waits this way with the form open.

#### Why

The user pressed a button and got no acknowledgement, and the natural reaction can undo the press. Being told afterwards
that the launch was canceled is worse than knowing beforehand.

The cost is one line drawn from something the launcher already tracks. It should replace the existing "Resolving
checkout folder…" text rather than add a row, so nothing moves and a fast lookup causes no visible jump. A busy Launch
button isn't needed, since pressing Launch again now safely joins the waiting launch.

Sending this back to triage would cost about as much attention as deciding it.

#### What the user would still run into

- **Editing the form still cancels the waiting launch.** Necessary: Farhelm shouldn't start something other than what I
  agreed to, and it says why.
- **The wait itself.** Necessary: the host has to answer.

#### Doubts

A quick launch with no form open has a similar silent wait. It has its own queue item
(`checkout-quick-launch-shows-nothing.md`), and this doesn't fix it.

Option: C Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

I answer “Start guarded session instead.” The question disappears and the launcher looks much as it did before I pressed
Launch. It says it's resolving the checkout folder, which it also says while I'm still filling out the form.

I'd wonder whether my answer counted. I might change the name or model while waiting, inadvertently canceling the
launch.

#### Decision

Schedule a visible waiting status beside Launch. For example, “Launch queued. Checking the checkout folder. Editing the
setup cancels the launch.”

Keep the existing behavior when I press Launch again.

#### Why

The important information is that Farhelm intends to start an agent without another press. A folder lookup alone doesn't
tell me that.

The launcher already knows when it has accepted a launch and is waiting for the folder. Use that information for the
status and the button's help. Remove the status as soon as the launch goes out or is canceled, and make it available to
screen readers.

Use the same convention for the similar wait while Farhelm checks whether to offer Restart setup. That case already has
its own review finding. Its wording should allow for a question appearing before launch.

#### What the user would still run into

The host can take time to answer, and another session can take the intended folder. Farhelm needs the answer before
proceeding. An actual edit or closing the launcher still withdraws the queued launch, as it should.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

I try a YOLO launch into a managed checkout and choose "Start guarded session instead." The question closes, and for up
to 20 seconds on a slow host the launcher shows only the normal folder-lookup text with nothing indicating a launch is
queued. The form looks idle, so I wonder if my click worked and either press Launch again or edit a setting—unexpectedly
canceling a launch I didn't know was waiting.

#### Decision

Plan a follow-up to display a clear waiting status near Launch whenever a launch is queued behind a checkout folder
lookup, stating that the session will launch once the checkout folder is known.

#### Why

After the user clicks a button that commits to launching, an idle-looking form that secretly launches up to 20 seconds
later—and cancels on any edit—violates Principle 4. The launcher already tracks the queued state in `checkout.armed`, so
drawing one status line beside Launch whenever `checkout_launch_waits()` is true is small, introduces no new state, and
covers every visible preview wait (both "Start guarded session instead" and a YOLO answer waiting after a reconnect).
There is no open design question worth delaying to ordinary triage.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q4: A, first answer

#### As the user

I launch an agent into a new cloud sandbox with a first prompt, and my internet drops. Farhelm says "Not launched.",
then that cleaning up the sandbox failed. I believe the first part and launch again. Now two agents may be doing the
same work, one of them in a sandbox I'm paying for and think is empty.

#### Decision

When the launch answer was lost and the sandbox or container couldn't be removed, Farhelm says the session may have
started, and that the sandbox or container is still there. It keeps the directions to Hosts.

#### Why

The brief treats this as two independent failures, but one cause can produce both. For a cloud sandbox, losing my
internet connection loses the host's answer and also blocks the deletion request. That makes it an ordinary laptop
event, not a coincidence.

The first words are what people act on, and here they may be false. The rest of the message is about cleanup and never
says an agent may be running.

The fix is small. The launch error already carries a mark saying its answer was lost, and the cleanup-failure message
only needs to use it. One written rule and one test currently require "Not launched." and would change. When cleanup
succeeds, "Not launched." stays, because the session is gone.

#### What the user would still run into

- **I have to look for the session myself.** Necessary: Farhelm can't reach the sandbox to find out.

#### Doubts

I read this in the code and didn't reproduce a real network drop. For a local container the two failures are less
connected, so it's rarer there.

Option: B Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

I launch an agent in a new container with instructions to do some work. Farhelm says “Not launched” and tells me to
clear up a leftover container. I might delete it immediately and launch again.

If there could be an agent working inside, I'd want to inspect it first. The possibility changes what I do next.

#### Decision

Schedule the follow-up. Say that the session may have started, that cleanup failed, and that I should check Hosts before
deleting anything or launching again. Carry that uncertainty into notifications too.

#### Why

The two failures needn't be independent. Losing access to a remote machine can interrupt both the launch reply and the
attempt to remove its container.

The existing cleanup explanation is useful, but the opening sentence gives me a reason to disregard the possibility of
running work. The maintainer's decision about truthful messages applies directly.

The helm already marks a create that received no usable answer. Preserve that distinction through cleanup and through
the result sent to the launcher. Keep “Not launched” for known refusals.

Also avoid claiming the environment is definitely still running. Cleanup can fail after the machine is gone, for
instance while removing a snapshot.

#### What the user would still run into

Farhelm may be unable to establish whether the session started or which parts of cleanup completed until it can reach
the host or provider again. It cannot honestly promise more in the meantime.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I launch a session into a new disposable sandbox or container. The network or provider hiccups: the host's answer to the
launch is lost, and Farhelm's attempt to delete the newly created sandbox or container fails too. Farhelm's error begins
with "Not launched."—reassuring me that nothing is running—even though an agent may actually be running inside that
surviving, billed environment.

#### Decision

Plan a follow-up so that when a launch into a new sandbox or container loses its answer and cleanup also fails, the
error message (and any moved-on notice) states that the session may have started alongside the cleanup failure instead
of claiming "Not launched."

#### Why

These two failures are not independent coin flips: a network drop, provider outage, or hung container daemon naturally
causes both the lost launch reply and the immediate cleanup failure together. Claiming "Not launched." while an agent
may still be running in an uncleaned sandbox breaks the 2026-12-24 truth ruling and hides real risk. In
`tensorlake_add.rs`, `error` already carries `CreateUnanswered` from `create_in_session_sandbox`, so updating
`launch_left_behind` in `environment/mod.rs` (and avoiding `Notice::LaunchNotStarted` in `run_failed`) is a small,
contained fix.

#### What the user would still run into

Farhelm still cannot confirm whether the agent actually started inside the unreachable sandbox or container until the
user checks Hosts (necessary: both the launch reply and cleanup failed).

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

In "Restart with", I type a model name and, without pressing Enter, click a control further down. The model is accepted,
a "Changed" line appears under it, and the control slides down as I click. Nothing happens, so I click again.

I'd be mildly puzzled once. Usually I'd pick the model from the list or press Enter, and then nothing moves under my
click.

#### Decision

Leave it as it is.

#### Why

The consequence is one repeated click, and the control visibly stays unselected. It needs a particular sequence: typed
text not yet accepted, a model that wasn't already marked as changed, and a click straight onto a lower control. The
suggestion list floats over the space below the field while I type, so it often covers those controls.

Holding just that line still would be easy. It wouldn't fully solve the problem, because accepting a model can also
change other rows, such as the effort choices. Holding the whole form still during a click is more machinery than this
deserves. The case that mattered, a click on Launch being lost, is already handled.

#### What the user would still run into

- **An occasional click that has to be repeated.** Nothing fundamental requires it. Removing it means keeping the form's
  layout fixed until the mouse button is released. A typical user would rarely hit it and wouldn't be much bothered.

#### Doubts

Someone who clicks quickly might miss that their effort choice didn't register and restart with the old one. The form
does show the current choice.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

In "Restart with", I type a model name and, without pressing Enter, click a control further down, or Restart in a narrow
window. The form accepts the model, adds a "Changed" line under it, and slides my target away as I click. Nothing
happens. I might click again, or not notice and restart with the old effort or permission.

#### Decision

Keep the "Changed" line under the model from moving anything while the mouse button is down. The typed model still
applies at once, and the line appears or disappears on release.

#### Why

The form's own response to my click makes that click miss, so what I clicked on screen isn't what happens. No odd timing
is needed.

The launcher already makes this promise for the reason line drawn directly below, with tests saying a control being
clicked must not move. A user could never guess why one line behaves and its neighbor doesn't. Extending the existing
hold is small and adds no new kind of state. I'd stop there and not freeze the whole form.

#### What the user would still run into

- **Accepting a model can still change other rows, such as the effort choices.** Partly necessary, since a choice the
  new model lacks can't be honored. Removing the rest means holding the whole form still. A typical user would meet it
  less often than the "Changed" line and lose one click.

#### Doubts

The suggestion list covers some of the controls just below the field, so this happens less often than "every time".

#### What changed

I moved from A to B. My main argument was that other rows can move too, but that doesn't justify leaving the most common
cause.

I had also said the lost-Launch case was already handled. That holds for the reason line only. In a wide window the
launcher has a fixed height, so Restart stays put. In a narrow window it's sized to its content, so this line can move
Restart too.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

In Restart with, I type a new model and click the effort I want. The form marks the model as changed, the effort choices
move and my click doesn't take.

I might notice and click again. I might also assume the effort changed and restart with the previous choice. Typing a
model and then choosing an effort is an ordinary sequence.

#### Decision

Keep the model's changed marker from moving the controls during the click. Apply the typed model immediately and update
the marker's layout when I release the mouse.

#### Why

The form itself causes the movement in response to the very click it then misses. There is no unusual timing or external
failure required.

The newer model-field fix holds the previous error line and footer height during a press. The changed marker is drawn
separately and still follows the new model immediately. The same press and release handling can keep that marker stable
in both directions, including when I type the original model again.

I would keep this narrow. There is no need to freeze the whole dialog or accept a choice that has become invalid.

#### What the user would still run into

Some models support different effort choices. A choice the new model no longer supports cannot be honored. Farhelm
should explain any effort it clears and let me choose from the available ones.

#### Doubts

None. I found no evidence that the moving marker activates an unintended control. Losing the intended click is
sufficient reason to fix it.

Option: B Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

I type a model in Restart with and click Permissions. The model changes, a line appears beneath it, and my click misses.
I might notice and click again, or assume my permission choice registered and restart with the previous one.

#### Decision

Keep the model's “Changed” line steady until I release the mouse. Apply the model immediately.

#### Why

Typing a model and clicking another setting is ordinary use. Even if the suggestion list covers some controls, others
remain available.

The launcher already remembers which model error was visible when the press began and restores normal drawing on
release. Remembering whether the adjacent changed marker was visible uses that same mechanism. It also covers changing
back to the original model, when the marker disappears.

#### What the user would still run into

Changing models can alter the available effort choices, clear an incompatible effort and change how the controls wrap.
That can still move a target. Preventing every such movement would require preserving more of the previous layout while
checking that the chosen option remains valid.

This is a smaller problem because it requires a model change that also changes the layout of other choices.

#### Doubts

None.

#### What changed

I agree with A that holding the entire form steady would be excessive. But the Effort field's presence depends on the
agent type, which Restart with holds fixed. Its choices can change independently of the model marker. That complication
doesn't make the straightforward marker fix less worthwhile.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I open "Restart with," type a new model name, and click Effort, Permissions, or Restart directly. Accepting the typed
model inserts the "● Changed · was …" line under the Model field while my mouse button is going down, shifting the
control below it slightly under my pointer so my click misses and I have to click again.

#### Decision

Plan a follow-up to hold the "● Changed" model line steady in "Restart with" while a mouse click outside the model field
is in progress, so clicking another control does not miss its target.

#### Why

Typing a model and clicking Effort, Permissions, or Restart is an ordinary workflow in "Restart with," and having the
target jump away mid-click makes the UI feel broken. `model_field.rs` already maintains `shown_at_press` and
`model_release_watch` specifically to freeze the model-error line during a mouse press; `changed_marker(Changed::Model)`
is drawn on the line immediately above it. Extending `shown_at_press` to hold that marker's presence until mouse-up
reuses the exact same mechanism with minimal code and no new state interactions.

#### What the user would still run into

If switching models genuinely adds or removes a whole control row (such as between a model that offers Effort and one
that does not), controls below can still shift slightly. Avoiding that would require holding arbitrary unrelated rows'
heights across clicks, which is complex; typical users hit it far less often than the "● Changed" line, which appears on
every model change in "Restart with."

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I open "Restart with," type a new model name, and click Effort, Permissions, or Restart directly. Accepting the typed
model inserts the "● Changed · was …" line under the Model field while my mouse button is going down, shifting the
control below it out from under my pointer so my click misses. If I move quickly, I may not notice that my Effort or
Permission click didn't take and restart with the old choice.

#### Decision

Plan a follow-up to hold the "● Changed" model line steady in "Restart with" while a mouse click outside the model field
is in progress, updating its layout on release so clicking another control hits its target on the first try.

#### Why

Member A's strongest points—that the suggestion list often covers lower controls and that accepting a model can still
alter other rows—don't eliminate the common case. When typing a custom model ID or a narrow filter, the dropdown is
small or empty, leaving Effort, Permissions, Flags, and (in a narrow window) Restart directly exposed below Model; and
because "Restart with" fixes the agent type, changing models almost never adds or removes whole rows, whereas every
model edit toggles the "● Changed" line. `model_field.rs` already maintains `shown_at_press` and `model_release_watch`
specifically to freeze the model-error line during a click, and `changed_marker(Changed::Model)` sits one line above it.
Extending `shown_at_press` to hold that marker in both directions is tiny and prevents a real, ordinary misclick.

#### What the user would still run into

If switching models genuinely adds or removes an entire control row (for example, between a model that offers Effort and
one that does not), controls below can still shift. Holding arbitrary unrelated rows' heights across clicks would add
disproportionate complexity; typical users hit it far less often than the "● Changed" line.

#### Doubts

None.

#### What changed

Nothing changed; I held Option B. Member B reinforced that a missed click on Effort can silently leave the old choice
selected when restarting, and Member A's objections don't outweigh how cheap extending `shown_at_press` is for an
ordinary "Restart with" flow.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I can barely construct either case. For the first, I'd have to change a saved custom agent elsewhere during a short
folder lookup, then click something already selected. For the second, I'd have to click the already selected agent
during that lookup, and the launch would then have to be dropped.

In the first case I'd get a slightly wrong reason for a launch that couldn't go ahead anyway. In the second I'd miss one
offer to set up restarting.

#### Decision

Leave both as they are.

#### Why

Each needs two unlikely things within a wait that usually lasts moments. No work is lost and nothing unintended starts.

The wrong reason still leads to the right action: look at the setup and launch again. The missed offer is for something
optional that stays available in Settings, or by clicking the agent again.

Fixing them would add more special cases to code that decides whether a waiting launch survives a click. Two landing
fixes in that area already followed one another, the second repairing a gap opened by the first. That risk outweighs the
benefit.

#### What the user would still run into

- **A wrong reason for a canceled launch.** Not fundamental. Removing it means tracking who changed the custom agent. A
  typical user won't meet it.
- **One missed offer to set up restarting.** Not fundamental. Removing it means remembering the suppressed offer. A
  typical user won't meet it, and the setup stays available.

#### Doubts

The ruling that untrue messages get corrected would technically cover the first case. I think its rarity and
harmlessness win here. The cited "rare harmless glitches" decision wasn't in my copy, so I didn't rely on it.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

While a launch waits, I click something already selected, and Farhelm says I changed the setup when I didn't. For that
to happen, the setup must have changed by itself in the same short wait. I'd be briefly puzzled, look over the form, and
launch again.

Far more often I see this message because I did change something. Then "because you changed the setup" is exactly what I
need to know.

#### Decision

Leave both quirks as they are.

#### Why

The proposed wording is cheap, but it isn't free for the user. The same sentence appears after every real edit during a
wait. Replacing "you changed the setup" with "the setup changed" makes the common case vaguer, and suggests something
happened behind my back, to fix a case almost nobody will see.

Telling the two apart would keep both messages exact, but it needs extra tracking in code that has already needed
repeated repairs.

In the rare case the advice still works: launch again when ready. The missed setup offer is optional and easy to reach.

#### What the user would still run into

- **Rarely, a cancellation that wrongly blames me.** Not fundamental. Removing it means tracking who made the change. A
  typical user is unlikely to meet it.
- **Rarely, one missed offer to set up restarting.** Not fundamental. Removing it means remembering the offer after a
  dropped launch. It stays available in Settings or by clicking the agent again.

#### Doubts

The maintainer has ruled that untrue messages get corrected, and this one can be untrue.

#### What changed

My answer didn't change. Member B is right that a default folder settling by itself can also cause the wrong blame while
Farhelm checks for Restart setup, so there is more than one route. Each is still a brief coincidence that needs a click
changing nothing.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I click the permission that's already selected and Farhelm says I changed the setup. If someone changed my saved custom
agent elsewhere, I'd have no idea what I was supposed to check.

I'd be much less likely to notice a missing offer to set up Restart after an unsuccessful launch. I already chose that
agent, and I can still set up Restart later.

#### Decision

Fix the cancellation wording. Say “Launch canceled because the setup changed. Review it before launching again.” Leave
the occasional missing Restart setup offer alone.

#### Why

Farhelm can remove the false attribution without having to figure out who made the change. The same wording also works
when an automatic folder change is noticed during a click while Restart setup is being checked.

The setup offer has a different tradeoff. Suppressing it while a launch is waiting prevents the agent from starting
behind an unanswered question. Restoring it afterward would require remembering the selection across cancellation and
checking whether the offer still applies.

The cited rare-glitches council recommendation is marked unreviewed. I wouldn't treat it as a maintainer ruling.

#### What the user would still run into

The cancellation needn't identify the precise field that changed. Doing that would require comparing the old and new
settings in more detail.

The optional offer can still be missed after reselecting one of two agents during the wait and then losing that launch.
Selecting the agent again or opening Settings recovers it. That combination and the available alternatives make the
inconvenience small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

I click something already selected and Farhelm says I changed the setup. I'd wonder what I accidentally changed. If the
saved custom agent changed elsewhere, I'd want to review the setup before trying again.

I'd be less concerned about missing one optional offer to set up Restart.

#### Decision

Change the cancellation line to “Launch canceled because the setup changed. Review it before launching again.” Leave the
occasional missing Restart setup offer alone.

#### Why

The revised sentence works whether I edited the form or something changed elsewhere. It also covers the similar case
where Farhelm fills in a different default folder while checking Restart setup.

No additional comparison, tracking or change to launch behavior is needed. The maintainer's preference for the smallest
correction that makes a message true fits this case particularly well.

Restoring the optional offer would require remembering it through cancellation and checking that it still applies. I
wouldn't add that complexity.

#### What the user would still run into

The message doesn't identify the precise change. Doing so would require comparing settings in more detail.

The Restart offer can still be missed after reselecting one of two agents during a folder lookup that subsequently
fails. Selecting the agent again or opening Settings recovers it. Both inconveniences require unusual timing and neither
prevents launching.

#### Doubts

None.

#### What changed

A and C make a convincing case against adding more state to the waiting launch. Their objection doesn't apply to
changing one sentence. I still favor correcting the attribution and leaving the optional offer alone.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

While a launch waits briefly for its checkout folder, I click a control that is already selected. Even in that narrow
moment, two other things have to align: either a saved custom agent was edited outside the launcher in those exact
seconds (the launch is still stopped, only the cancellation line blames my setup change), or I am using Grok Build or
Antigravity without Restart setup and the waiting launch later drops, skipping an optional setup prompt once.

#### Decision

Leave both quirks as they are for good.

#### Why

Both require multiple rare coincidences at once—even rarer once Q3 shows that a launch is waiting—and neither loses
work, launches the wrong setup, or blocks any feature (the custom-agent launch is still canceled, and Restart setup
remains optional and reachable by clicking the agent again or via Settings). Fixing them would add store-versus-user
diff tracking in `choose_custom_agent` and deferred hook-prompt state across dropped `Armed` waits—extra subtle state
for negligible user benefit (Principles 7 and 8).

#### What the user would still run into

In those narrow timings, the cancellation line can attribute an external custom-agent edit to your setup change, or the
optional Restart-setup offer can be skipped once until you click the agent again or use Settings. Fixing them would
require extra diff and deferred-offer state; a typical user is unlikely to encounter either or be bothered.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

While a launch waits briefly for its checkout folder, I click a control that is already selected. Almost nobody does
that—especially once a waiting status line is shown—and even then, either a saved custom agent has to be edited outside
this window in those exact seconds (the launch is still stopped either way), or I have to be using Grok Build or
Antigravity without Restart setup and have the waiting launch drop afterward for an optional setup prompt to skip once.

#### Decision

Leave both quirks as they are for good.

#### Why

Member B's neutral wording tweak avoids code complexity, which is a smart angle, but it makes the 99.99% normal case
worse to cover a near-impossible three-way coincidence. When I edit a field during a wait and cancel my own launch,
"Launch canceled because you changed the setup. Launch again when you're ready." directly acknowledges my action;
changing it to "because the setup changed. Review it before launching again." sounds like something shifted behind my
back, and splits `LAUNCH_CANCELED` from `TEMPLATE_DROPPED` and `TEMPLATE_AND_LAUNCH_DROPPED` beside it. Checking
`hook_question.rs` also shows that automatic folder changes during Restart-setup checks already use
`StaleAnswer::Setup`, not `LAUNCH_CANCELED`, so this tweak wouldn't help there. Leaving both quirks alone avoids churn
and extra state in fragile checkout-wait code (Principles 7 and 8).

#### What the user would still run into

In those narrow timings, the cancellation line can blame your edit rather than an external custom-agent change, or the
optional Restart-setup offer can be skipped once until you click the agent again or open Settings. Avoiding both cleanly
requires extra diff and deferred-offer state; a typical user is very unlikely to meet either or be bothered.

#### Doubts

None.

#### What changed

Nothing changed; I held Option A. Member B's wording-only fix avoids state complexity, but it weakens clarity in the
everyday user-edit case for an extraordinarily rare coincidence, and the Restart-setup folder-change path it cited
already uses its own message.

Option: A Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

I'm waiting for a launch and the host goes offline. Farhelm says "Not launched. The host became unavailable before the
session could launch." I understand that. I'd check the host or my network, then launch again when it's back. My form is
still there with everything I entered.

#### Decision

Leave the wording as it is.

#### Why

The message says what happened, that nothing started, and why. The next step is obvious from the cause, and the choices
I made are kept, so nothing is lost by its brevity.

Advice would have to fit several situations that share this sentence. Some hosts reconnect by themselves, some need
waking and some need attention in Hosts. "Check Hosts" would often send me somewhere for no reason, and "Try again once
it reconnects" only repeats what I already know.

If a host stays unavailable for a reason that needs me, that explanation belongs with the host's own status.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q7: A, final answer

#### As the user

My launch was waiting and the host dropped. The launcher says "Not launched. The host became unavailable before the
session could launch." My form is still there with its Launch button. I take that to mean it's over, and that I launch
again once the host is back.

#### Decision

Leave the wording as it is.

#### Why

The strongest case for a change is that Farhelm sometimes waits for a host and continues by itself, so I might think it
still will. The message opens with "Not launched." and speaks of the launch in the past, which already answers that.
While Farhelm really is waiting for a host to wake, it shows progress instead.

Adding "Check Hosts and try again when it's connected" would be harmless and cheap. It would also tell me only what I'd
do anyway, and send me to Hosts even when the connection has already returned. I can't picture someone getting stuck
without it.

#### What the user would still run into

- **The message doesn't say outright that Farhelm won't retry.** Not fundamental. One more sentence would remove it. A
  typical user would understand from "Not launched." and wouldn't be bothered.

#### Doubts

Related messages about dropped launches do end with "launch again". If someone is editing this sentence for another
reason, matching them would be reasonable.

#### What changed

My answer didn't change. Member B's point about automatic waiting made me name a small limit where I had said "None",
but the existing first words cover it well enough.

Option: A Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I ask for a session on a remote host, and Farhelm tells me the host became unavailable before the session could launch.
I understand why it stopped. I don't know whether it will try again when the connection returns or whether I need to do
something.

I'd want a short answer to that, especially if the host has already reconnected by the time I read the message.

#### Decision

Add a next step to the shared message. For example, “The host became unavailable before the session could launch. Check
Hosts and try again when it's connected.”

#### Why

The existing message is accurate. Its omission matters because Farhelm sometimes waits for a host and continues
automatically, including when waking one. Here it has abandoned the launch.

The same message is used after a wake and while waiting for Restart setup. A short instruction works in all three
places. It doesn't assume that the connection is still down or that a particular repair will work.

Keep this wording confined to cases where Farhelm knows the session request hasn't gone out. Advice to retry means
something quite different after a lost launch answer.

#### What the user would still run into

The message cannot diagnose every reason a host became unavailable. Hosts is the appropriate place for the current
connection state and any more specific remedy. If the machine is unreachable, Farhelm may have no further information.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q7: B, final answer

#### As the user

The host disconnects while I'm waiting for a launch. Farhelm says nothing started. I can see whether the host is
connected, but I'm less sure whether Farhelm will carry on automatically when it comes back. Sometimes it does wait for
a host and continue.

#### Decision

Use “The host became unavailable before launch. Try again when it's connected.” Keep the existing indication that
nothing started.

#### Why

The useful information is that another press is required. The host's status tells me whether it's available now. It
doesn't tell me whether Farhelm still intends to launch my session.

The shorter wording works across the checkout, wake and Restart setup waits. It leaves diagnosis to the host's own
status and gives me a useful next step even if the connection has already recovered.

This advice belongs only where Farhelm knows the launch request never went out.

#### What the user would still run into

If the host stays disconnected, I may need to inspect its status to find out why. The launch message cannot reliably
diagnose every connection failure.

#### Doubts

The existing wording is understandable, and I expect most users would recover without help. The improvement is modest.

#### What changed

A and C persuaded me to drop “Check Hosts.” It would often send me away from a perfectly usable form unnecessarily. I
still favor saying to try again, because automatic reconnection and automatic continuation of a launch are different
things. The revised sentence conveys that distinction without materially lengthening the message.

Option: B Confidence: confident Limits: necessary

### Q7: C, first answer

#### As the user

While a launch is waiting for its checkout folder, the host disconnects. Farhelm refuses the launch and tells me: "Not
launched. The host became unavailable before the session could launch." I immediately know the host went offline, can
see its status in the form, and know to wait for it to reconnect or check Hosts before launching again.

#### Decision

Leave the host-unavailable launch message as it is for good.

#### Why

The wording is short, truthful, and consistent across checkout waits, host wakes, and hook-setup waits (`HOST_LOST`).
Unlike a failed checkout preview—where a user might not know that re-picking the repository retries it—a disconnected
host has an obvious recovery, and the launcher already shows the host's connection state. Scheduling a follow-up just to
append a generic "check Hosts or retry" clause adds churn without solving a real problem.

#### What the user would still run into

The message does not explicitly name Hosts or say to retry once reconnected. Appending a short phrase to `HOST_LOST` and
updating its tests would remove that, but a typical user already knows what a disconnected host means and would not be
stuck or bothered.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

While a launch waits for its checkout folder, the host disconnects. Farhelm returns me to the launcher with my settings
intact and shows: "Not launched. The host became unavailable before the session could launch." I immediately see that
nothing started, that Farhelm stopped waiting, and that the host dropped—so I wait for it to reconnect or check Hosts,
then press Launch again.

#### Decision

Leave the shared host-unavailable launch message as it is for good.

#### Why

Member B's strongest point is that Farhelm sometimes waits and continues automatically (such as during a host wake), so
users need to know it abandoned this launch. In practice, the alert already opens with "Not launched." and brings back
the launcher form with Launch ready and no waiting indicator, which makes abandonment clear. Meanwhile, adding "Check
Hosts and try again when it's connected." does not fit every case that shares `HOST_LOST`: hosts often reconnect by
themselves within seconds, or simply need waking from the launcher itself, so telling everyone to open Hosts can send
them on a detour. The host's own status in the form already carries any deeper diagnosis.

#### What the user would still run into

The message does not explicitly spell out "try again once connected" or point to Hosts. Appending a clause to
`HOST_LOST` and updating its tests would remove that, but a typical user already understands "Not launched. The host
became unavailable..." and would not be stuck or bothered.

#### Doubts

None.

#### What changed

Nothing changed; I held Option A. Member B's concern about users expecting an automatic retry is already answered on
screen by the "Not launched." lead and the returned form, while a fixed "Check Hosts" instruction misfires when the host
reconnects on its own or only needs waking.

Option: A Confidence: confident Limits: small

### Q8: A, first answer

#### As the user

I type "sonn" in the model field, see the list narrow to the model I want, and click Launch. That's how most pickers
work. Farhelm starts the session with a model literally called "sonn", and I have to work out why the agent complains or
doesn't answer.

#### Decision

One more thing needs attention: decide soon what Farhelm does when typed text matches models in the list but isn't a
model's name. It shouldn't silently launch with the fragment. I'd have it stop and ask me to pick a listed model or
confirm the text as a custom ID.

#### Why

This plan made the case easier to reach. Before, only pressing Enter turned a fragment into a model name. Now clicking
Launch or leaving the field does too. Using typed text is right in general, and the plan and report both disclosed this
consequence, but nobody has ruled on it.

It's still true in the current code. It's in the review queue as `model-filter-enter-stores-fragment.md`, suggested as
high priority, and I found no plan that covers it. It should be triaged ahead of the ordinary backlog.

Nothing else needs action:

- "Launch without" closing silently was fixed by #6707.
- The outdated docs pages wait for the next docs refresh.
- The missing test and the outdated quote in a queue item are harmless.

#### What the user would still run into

- **Confirming a custom model ID that happens to match listed models.** Necessary: Farhelm can't know which one I meant.

#### Doubts

The field shows the fragment before the session starts, and the item is already queued, so someone could reasonably say
nothing new is needed. I didn't check how each agent reacts to an unknown model.

Option: B Confidence: unsure Limits: necessary

### Q8: A, final answer

#### As the user

I type "sonn", see the list narrow to the model I want, and click Launch. The session starts with a model literally
named "sonn".

Separately, I launch an agent into a new sandbox and the connection drops. Farhelm deletes the sandbox and says "Not
launched." The agent may have worked for a short while first, perhaps pushing something, and I'd want to know before
repeating the task.

#### Decision

Two things need attention:

1. **Model fragments:** decide soon what happens when typed text matches listed models but names none of them. I'd have
   Farhelm stop and ask me to pick one or confirm a custom ID.
2. **Deleted sandbox or container:** when the launch answer was lost, say the agent may have run briefly before Farhelm
   removed it. Do this together with Q4.

#### Why

The first is easy to reach, and this plan widened it from pressing Enter to clicking Launch or leaving the field. It's
queued as high priority, but I found no plan covering it.

The second uses the same information as Q4, at the same place in the code. Fixing only the failed-cleanup half would
leave the other half claiming something Farhelm doesn't know. The written rules already admit an agent may have started
by then, so only the message lags.

The slow Replace notice needs nothing. It says the host didn't confirm the start and to check the session list first,
which is true and useful, and the launcher itself says Replace is still running.

#### What the user would still run into

- **Confirming a custom model ID that matches listed models.** Necessary: Farhelm can't know which I meant.
- **Not knowing what an agent did before its sandbox was deleted.** Necessary: the evidence went with it.

#### Doubts

The first item is already queued, so its normal triage may be enough. The second changes written rules that currently
require "Not launched."

#### What changed

Member B's sandbox case persuaded me. In Q4 I said "Not launched." could stay after a successful cleanup because the
session is gone, but being gone doesn't mean it never ran. Member B's Replace case didn't persuade me, because that
notice is general rather than untrue. Member C's list of settled items is right but doesn't address the model fragment.

Option: B Confidence: unsure Limits: necessary

### Q8: B, first answer

#### As the user

I launch an agent in a new sandbox with an initial instruction. Even if Farhelm successfully deletes the sandbox
afterward, I care whether the agent could have acted before it disappeared. I might otherwise repeat work it already did
elsewhere.

I also care whether a slow replacement has already started its new agent. I can see the new session in the list while a
notification tells me the host didn't confirm it started.

#### Decision

Correct two more messages. After an unconfirmed launch followed by successful cleanup, say the agent may have started
before Farhelm removed the environment. When a replacement takes too long, say the replacement is still in progress and
to check the session list before retrying.

#### Why

Successful cleanup establishes that the session cannot run there anymore. It cannot establish that the agent never ran.
The new environment test explicitly expects “Not launched” even in that case. Change that expectation and the
corresponding written rule.

Replace has one deadline covering both creating the replacement and removing the original. The host can confirm creation
before removal stalls. The launcher currently uses the generic lost-launch notification for that deadline, despite
receiving a separate indication that Replace is continuing.

Both corrections should cover notifications as well as the returned form.

The later launcher work already addressed switching apps while typing and the silent “Launch without” case. I see no
reason to reopen those or commission a separate docs pass.

#### What the user would still run into

A lost reply can leave past agent activity unknowable. The replacement's final outcome can also remain unknown while it
is running. Neither justifies guessing.

#### Doubts

None about the wording. Changing the existing policy of automatically destroying a new environment after an unconfirmed
launch would be a separate decision.

Option: B Confidence: confident Limits: necessary

### Q8: B, final answer

#### As the user

I type “sonn,” see the list narrow to Sonnet and click Launch. I'd be surprised to discover I had requested a model
literally named “sonn.”

I'd also care whether an agent might have acted before its sandbox was deleted, and whether a replacement agent has
already started while Farhelm finishes removing the original.

#### Decision

Take up the existing model-filter finding promptly. When partial text matches listed models, let me pick a match or
explicitly use the text as a custom ID.

Also correct the messages for successful cleanup after an unconfirmed launch and for a replacement still underway after
its deadline.

#### Why

Leaving the model field now accepts the same fragments as Enter. The plan disclosed this consequence, but the maintainer
hasn't settled the ambiguity. Preserve exact model names, recognized family names and deliberate custom IDs.

Successful cleanup proves the environment is gone. It cannot prove the agent never acted. The new test expects “Not
launched” in this case and should change.

Replace's deadline covers both creation and removal. The launcher already receives a marker distinguishing a continuing
Replace from a lost creation answer. Its notification should use that distinction.

#### What the user would still run into

An ambiguous custom ID requires an explicit choice because Farhelm cannot infer intent. Lost replies can leave past
agent activity unknown, and an unfinished replacement has no final result yet.

#### Doubts

The precise model-picker interaction deserves a product decision. I wouldn't assume every agent rejects an unfamiliar
model ID.

#### What changed

A identified a consequential ambiguity I overlooked. I agree it deserves attention now, especially because clicking
Launch reaches it. C's assessment of the other leftovers stands, but neither of the two additional messages accurately
describes everything Farhelm knows.

Option: B Confidence: confident Limits: necessary

### Q8: C, first answer

#### As the user

With the twelve original launcher issues fixed and the follow-ups from Q1–Q5 planned, typed models, waiting templates,
checkouts, Replace with, Restart with, and quick launches all behave honestly and predictably. Nothing else in this
batch looks likely to trip me up.

#### Decision

Nothing else needs to happen beyond the follow-ups decided in Q1–Q7.

#### Why

Inspecting the plan, report, and landed commits confirms every other loose end is already settled or does not justify a
follow-up: the "Launch without" race and app-switch typed-model discard already landed in
`launcher-finds-agents-and-models` (`#6707`, `#6704`); the post-review wording adjustments in `sessions.rs` and
`agent_requests.rs` read clearly and truthfully; the two lagging docs pages wait for the normal docs refresh; the stale
notice quote in `late-restart-launch-failure-only-logged.md` is only a queue note; the untested pre-create read-failure
half of Replace with is conservative and does not attach `CreateUnanswered`; and the Mac click-outside behavior has
automated test coverage simulating click-without-focus, so no manual Mac test is warranted (Principle 15).

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q8: C, final answer

#### As the user

I type `"sonn"` in the Model field, see the list narrow to the Sonnet model I want, and click Launch (or press Enter, or
press Down then Enter). Instead of picking the filtered model, Farhelm either starts a session with a nonexistent
literal model called `"sonn"` or picks `"Harness default"`. Separately, if a new sandbox launch loses its reply and
Farhelm deletes the sandbox, Farhelm contradicts itself with "Not launched. The host didn't confirm the launch…", hiding
that the agent may have started briefly before cleanup; and if a slow "Replace with" passes its timeout after I moved
on, the notification tells me the host didn't confirm the session started even while the new session is already in the
list and Replace is still finishing.

#### Decision

Plan follow-ups for three remaining items:

1. Triage and fix typed model filter fragments so typing part of a listed model name and pressing Enter, Tab, or Launch
   does not silently launch with a literal fragment (nor make Down land on "Harness default" ahead of the filtered
   match).
2. Fix the successful-cleanup message after an unconfirmed launch into a new sandbox or container so it stops claiming
   "Not launched." and says the host didn't confirm the launch before Farhelm removed the environment.
3. Update the moved-on notification for a slow "Replace with" that hits the reply deadline so it says the replacement is
   still in progress rather than using the generic lost-launch notice.

#### Why

Checking the repo confirmed all three points from Members A and B:

- `review_feedback_queue/model-filter-enter-stores-fragment.md` (`high`) is directly amplified by `#6322`: in New and
  Clone, typing `"sonn"` and clicking Launch sends `"sonn"` immediately on that click (contrary to the report's note
  that the field shows it before you press Launch), and `model_options` pins `HarnessDefault` at row 0.
- In `tensorlake_add.rs:1422`, the `Ok(())` cleanup arm right above Q4's `Err(cleanup)` arm produces
  `"Not launched. The host didn't confirm the launch: …"` (`session_launch_failure_tests.rs:681`)—a direct
  self-contradiction that hides possible brief agent activity before deletion and takes only a few lines alongside Q4.
- In `sessions.rs:5989`, `replace_session` already sends `HelmMarker::ReplaceReplyBound` on a 20-second deadline, but
  `launcher/launch.rs:1245` ignores it and posts `Notice::LaunchMayStillStart` when the user moved on.

#### What the user would still run into

For model filtering, intentionally entering a custom model ID that happens to match listed models requires explicitly
choosing the custom-ID option (necessary: Farhelm cannot guess whether a fragment is a filter or a literal ID). For lost
launch replies and slow replacements, Farhelm still cannot confirm unobserved agent activity before deletion or a
still-running replacement's final outcome until it completes (necessary).

#### Doubts

None.

#### What changed

Changed from Option A to Option B after verifying Members A's and B's findings in source. I had missed that `#6322` made
`model-filter-enter-stores-fragment.md` trigger on a direct Launch click in New and Clone, that the successful-cleanup
arm beside Q4 prints a self-contradictory `"Not launched. The host didn't confirm the launch…"`, and that
`launcher/launch.rs` ignores `HelmMarker::ReplaceReplyBound` for moved-on notifications.

Option: B Confidence: confident Limits: necessary
