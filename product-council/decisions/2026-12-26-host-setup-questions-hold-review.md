# Follow-ups after keeping host prompts and actions steady during changes

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of host-setup-questions-hold
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Host setup, update, uninstall, and removal flows now keep open confirmation prompts and SSH sign-in dialogs intact
instead of closing them when host state updates, disable conflicting host actions while a session is launching, and post
window notices when a host action cannot start or does not finish after you switch away. Three follow-up questions came
out of reviewing these changes:

1. **Launch-refusal line in Hosts (and its window notice) staying up after the blocking launch finishes:** If a host
   command cannot start because a session is launching, Farhelm shows a red refusal line at the top of Hosts saying the
   command cannot start while a session is launching (and posts a window notice pointing to Hosts if Hosts is closed).
   Even after the session launch finishes and the host command is free to run again, that red line stays visible in
   Hosts with no close button (opening Hosts clears only the window notice, not the red line itself). Should Farhelm
   leave it as it is, leave it unscheduled for later, or clear the refusal line and its notice automatically as soon as
   the blocking launch finishes?
2. **Cancelling an SSH sign-in prompt during Uninstall posting a "didn't finish" notice:** If you choose **Uninstall**
   on a host from the sidebar while Hosts is closed and then press **Cancel** on the SSH sign-in prompt, Farhelm still
   posts a window notice saying an action on that host did not finish and directing you to Hosts for details — treating
   a deliberate cancellation like a failed sign-in. (Cancelling the same prompt during **Update** or **Re-run** —
   re-running host setup — also puts a warning mark on the host.) Should Farhelm leave this as it is, or distinguish a
   deliberate user cancellation from a failed sign-in so cancelling stops quietly?
3. **Anything else needed after these changes:** Beyond those two questions, does anything else in these host prompt,
   menu, launch-blocking, and notice changes need a fix, follow-up, or decision?

## As the user

1. I confirm a host setup or removal just as a session starts launching. If I have Hosts open, a red line tells me the
   command cannot start while a session is launching — and minutes later, long after the launch has ended, that red line
   is still stuck at the top of Hosts claiming a session is launching, with no way to dismiss it. On the other hand, if
   Hosts was closed during a two-second launch and the window notice disappeared the instant the launch ended, I would
   never learn my command did not start and would assume the host was being set up or removed.
2. With Hosts closed, I choose **Uninstall** (or **Update** or **Re-run** for host setup) from a host's sidebar menu,
   get asked for an SSH password or security key, realize I picked the wrong host or do not have my key handy, and press
   **Cancel**. A window notice immediately pops up saying an action on that host didn't finish and telling me to open
   Hosts for details — making me worry that uninstall started and failed halfway, and for Update or Re-run leaving a
   warning mark on the host.
3. I check the online "Approve agent requests" guide before approving an agent's request to add a host, and it twice
   tells me to click **Open add dialog** — a button that does not exist because the app calls it **Review host…**.
   Separately, I remove a host over a slow SSH connection and switch back to my sessions; after 20 seconds a window
   notice tells me an action on that host "didn't finish", making me think the removal failed and tempting me to retry
   even though Hosts knows removal is still running. And when I choose **Uninstall** or **Re-run** from the sidebar
   while Hosts is closed, nothing in the sidebar shows that Farhelm is checking the host before asking me to confirm.

## Decision

1. **Launch-refusal line in Hosts (and its window notice) staying up after the blocking launch finishes — confident:**
   Plan a follow-up with a two-case rule rather than plain auto-clearing. Once the blocking session launch finishes,
   clear the red launch-refusal line in Hosts immediately if you have already seen it (because Hosts was open when it
   happened, because you opened Hosts while the launch was still running, or because you dismissed the window notice).
   If you have not seen the refusal yet because Hosts stayed closed until the launch ended, keep the window notice and
   the Hosts line alive — switching the Hosts line to past tense (saying the command did not start because a session was
   launching and you can try again) — until you dismiss the notice or open and close Hosts. Apply this to both host
   setup/update refusals and host removal refusals while leaving unrelated refusals (such as a host's address changing
   while you were confirming) untouched. Plain auto-clearing was turned down because a brief launch ending right after
   you moved on would withdraw an unseen notice and turn a refused command into a silent failure. Automatically queueing
   the host command to run after the launch ends was turned down because running a host setup, update, or removal
   minutes later without fresh confirmation could surprise you.
   - _Limits:_ You still have to choose the host command again after the launch ends (avoidable by queueing the command
     or keeping the confirmation prompt open where possible, turned down to avoid acting later without fresh review;
     small, because most host commands are already disabled while a session is launching).
2. **Cancelling an SSH sign-in prompt during Uninstall posting a "didn't finish" notice — confident:** Plan a follow-up
   so Farhelm distinguishes a deliberate user-cancelled SSH sign-in from a failed or expired sign-in across
   **Uninstall**, **Update**, and **Re-run** (re-running host setup) together. When you press **Cancel** on an SSH
   sign-in prompt that starts **Uninstall**, **Update**, or **Re-run** (before any host change has been confirmed or
   begun) and Farhelm confirms the sign-in ended without connecting, the request stops quietly with no failure notice,
   no red error line under the host, and no warning mark. Failed sign-ins, expired prompts, lost connections where
   Farhelm cannot confirm cancellation took effect, and cancellations after you have already confirmed a host change
   that may have partly run continue to be reported. Fixing Uninstall alone was turned down because the same SSH sign-in
   prompt causes the exact same false failure on Update and Re-run, which happens more often on hosts that ask for a
   security code each time.
   - _Limits:_ If the connection drops before Farhelm can confirm your cancellation took effect, or if a sign-in is
     cancelled after you already confirmed a host change that may have partly run, Farhelm still reports an error
     (necessary, because pressing Cancel alone cannot guarantee nothing happened; small). If you cancel an automatic
     update that Farhelm started on its own, the sign-in prompt can still reappear after a reconnect until a separate
     decision about when to ask again is settled (avoidable separately; small for the user-started actions covered
     here).
3. **Anything else — tentative (recommendation):** Take two follow-ups and leave the rest alone or to already-planned
   work. First (all three members agreed), fix — or make sure the next documentation update fixes — both occurrences of
   the wrong button name in the "Approve agent requests" guide (**Open add dialog** → **Review host…**), which is not
   yet tracked for the next documentation update. Second (2–1 majority), update the window notice posted when you move
   on from a slow SSH host removal (past 20 seconds) so it says the removal is still running rather than using the
   generic "didn't finish" wording, without promising that it will succeed. Do not add a duplicate follow-up for failed
   or uncertain host uninstalls going unnoticed while Hosts is closed, because that fix is already planned separately.
   Leave the remaining items alone or for later: showing **Checking host** in the sidebar while Uninstall or Re-run
   prepares its confirmation prompt (one member favored scheduling that work now, while the other two left it for later
   or worried it could look like work had already started before confirmation); forgetting a failed uninstall's error
   status in Hosts when the app restarts (previously accepted); and two narrow launch-blocking edge cases (an
   already-open Re-run confirmation dialog staying clickable during a launch, and when a session launch starts in
   another window or is started by an agent, clicking a conflicting host command in this window refuses with a message
   instead of greying out the menu item beforehand).
   - _Limits:_ Until the separately planned fix lands, when a host uninstall started while Hosts is closed fails, the
     "Uninstalling" indicator disappears from the sidebar with no window notice telling you it failed (avoidable,
     already planned separately; small here only because it is already planned and the host remains in the list with its
     error shown inside Hosts). While Farhelm checks a host before asking you to confirm Uninstall or Re-run, the
     sidebar shows no activity indicator while waiting for the host to reply (avoidable by adding a "Checking host"
     status; small, because if you turn to something else and the check fails or times out before you confirm, Farhelm
     now posts a notice explaining what happened). An already-open Re-run confirmation dialog does not grey its button
     during a launch, and when a session launch starts in another window or is started by an agent, clicking a
     conflicting host command in this window refuses with a message instead of greying out the menu item beforehand
     (avoidable; small, because both are rare and the refusal is reported).

## Why

1. Reading `hosts/status.rs` (`opened`) and `hosts/setup.rs` (`PanelLines`) revealed a gap the brief understated:
   opening Hosts withdraws the window notice but does not clear `setup::PanelLines` or `remove::PanelLines`, so the red
   present-tense refusal line stays stuck indefinitely until a matching command runs, Add host opens, or the connection
   resets. At the same time, plain Option C (auto-clearing both line and notice when the launch ends) can erase an
   unseen window notice after a short launch, turning a refused command back into a silent failure. The two-case rule
   honors both prior rulings — a message goes away with what it is about (`settings-pages-keep-edits`, 2026-12-24), and
   dropped actions are still reported when the user moved on — at modest cost: tag launch-refusal lines in both
   `setup.rs` and `remove.rs` (leaving `ADDRESS_CHANGED` and `Busy` untouched), clear them on launch end once seen, and
   otherwise switch the Hosts line to past tense on launch end until the notice is dismissed or Hosts closes. (Host
   settings has a separate stale launch-refusal line already tracked in
   `review_feedback_queue/launch-refusal-misworded-for-saves.md`.)
2. Cancelling an SSH password or touch prompt is ordinary deliberate input, not a failure, and reporting it as "didn't
   finish" causes false alarms about partial uninstalls and trains users to ignore real notices. In `ssh_sign_in.rs`,
   the helm already knows the user clicked Cancel (`QUESTION_CANCELLED`), then flattens it into
   `SshSignInOutcome::Failed { reason }` (`farhelm-proto/src/ui_channel.rs`), which `hosts/setup_sign_in.rs` hands to
   `uninstall.rs`, `update.rs`, and `setup.rs` alike (driving the existing queued finding
   `declined-update-sign-in-reported-failed.md`). Adding a `Cancelled` variant to `SshSignInOutcome` (rather than
   guessing from SSH error text or adding Uninstall-only GUI state) fixes Uninstall, Update, and Re-run in one place
   while keeping real failures, timeouts, uncertain disconnects, and post-confirmation cancellations reported. `R-1AZV3`
   should be narrowed accordingly so it covers refusals and unfinished commands rather than deliberate cancellations.
3. In `website/src/content/docs/docs/using/approve-agent-requests.md` (lines 113–114), **Open add dialog** still appears
   twice with no note in `website/docs-notes.d/`, no `TODO.md` entry, and no queue item, so the next docs refresh would
   miss it unless fixed or recorded. On the slow-removal notice, landing `host-setup-questions-hold` extended the
   generic `"An action on <host> didn't finish. Open Hosts for details."` notice to SSH removals continuing past 20
   seconds even though the app already distinguishes that continuing state and Hosts displays the accurate continuing
   text; giving that branch its own accurate wording (without promising success) is small and keeps notices truthful.
   Meanwhile, `TODO.md` (line 539, from `host-updates-land-safely`) already tracks
   `"Surface failed host uninstalls outside the Hosts panel"` for both failed and unknown outcomes, so no duplicate
   entry is needed. Showing sidebar progress during pre-confirmation checks is already queued in
   `review_feedback_queue/uninstall-check-invisible-outside-hosts.md`, and forgetting failed uninstall progress on app
   restart was already accepted by the maintainer.

## Where the members differed

- **Q6:** All three members converged on the same two-case design from round 1: clear the live launch-refusal line in
  Hosts once the blocking launch finishes if it has already been seen, while keeping an unseen refusal and its window
  notice alive (switching the Hosts line to past tense once the launch ends) until dismissed or Hosts closes. All three
  recorded `Option: other` with `confident` and no avoidable limit that matters. Because the script compares option
  letters only and never treats `other` as agreement, it reported no majority; this record corrects that to unanimous
  and **confident** because all three members independently reached the same decision. (The best argument for plain
  Option C is slight simplicity now that most host controls are disabled during a launch, though preserving unseen
  refusal notices prevents silent failures for only a few extra lines.)
- **Q7:** All three members agreed unanimously and confidently on Option B from round 1, and all three independently
  broadened the fix beyond Uninstall to cover Update and Re-run through the shared sign-in path.
- **Q8:** All three members answered `Option: B` in both rounds, so the script's letter comparison reported unanimous
  agreement, which this record corrects to **tentative** because the members' Option B scopes split. In round 1, all
  three agreed that `website/src/content/docs/docs/using/approve-agent-requests.md` still names **Open add dialog**
  instead of **Review host…** without any tracking note, while A and C noted that failed uninstalls outside Hosts are
  already tracked in `TODO.md` and B additionally proposed reporting failed/uncertain uninstalls, showing **Checking
  host** in the sidebar during pre-confirmation checks, rewording the moved-on notice for a >20-second SSH removal to
  say it is still running, and revisiting restart persistence of failed uninstalls. After the round-2 factual check
  confirmed `TODO.md` line 539 already covers failed and uncertain uninstalls, B withdrew that duplicate item and
  stopped pushing to reopen restart persistence here, A moved to adopt B's slow-removal notice rewording while leaving
  the pre-confirmation sidebar check in its existing review queue item, B kept both the slow-removal notice and
  scheduling **Checking host** in the sidebar, and C opposed both extra UI items (arguing the generic "didn't finish"
  notice is truthful and pre-confirmation sidebar activity could look like work already started before confirmation).
  That leaves unanimous agreement on fixing/recording both occurrences of **Open add dialog** → **Review host…**, 2–1 (A
  and B vs. C) for rewording the slow SSH removal notice, and 1–2 (B vs. A and C) on scheduling **Checking host** in the
  sidebar.

## Members' answers

### Q6: A, first answer

#### As the user

I confirm setting up a new machine just as a session starts launching, then turn to something else. Farhelm posts a
notice that setup didn't start. Later I open Hosts and read in red that it "can't start while a session is launching".
Nothing is launching, so I wonder what's stuck. But if the notice had vanished when the launch ended, I'd believe the
machine was being set up. That would be worse.

#### Decision

Once the launch is over, remove the message if I've already seen it. If I haven't, keep it and its notice until I have,
worded so it stays true: "didn't start because a session was launching. Try again."

#### Why

The brief says opening Hosts clears the line. The code clears only the notice. The red line stays until a matching
command starts, Add host opens or the connection resets, so it can sit there for hours.

C fixes the false words but can erase the only sign that my command never ran. The maintainer decided both that a
message goes away with what it is about, and that dropped actions are reported when I've moved on. This message is about
my command, which is still undone after the launch ends.

The cost is modest: past-tense wording, plus clearing at the end of the launch once the message was seen. The same rule
should cover Remove's separate line and the similar stale lines in Host settings, which are already queued.

#### What the user would still run into

I have to choose the command again. Farhelm could queue it, but running a host change minutes later could surprise me. A
typical user would rarely meet this, since these commands are now greyed during a launch.

#### Doubts

If tracking "seen" proves awkward, the truthful past-tense wording alone fixes most of it.

Option: other Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I try to set up a host while a sandbox is starting. Later I'm working in the sandbox, but Hosts still says a session is
launching. I wonder whether another launch is stuck. If I was looking elsewhere when setup was refused, I also need to
know that it never happened.

#### Decision

Clear the live warning as soon as the launch stops blocking the command. If I haven't seen the refusal yet, keep a
notice that says the command didn't start and I can try again, with the same explanation in Hosts until I acknowledge it
or retry.

#### Why

Two facts have different lifetimes. The wait is over, but my command still didn't run. Removing both messages
immediately can make a refusal invisible if the launch finishes just after my press. Keeping both unchanged gives me
false advice.

Opening Hosts currently withdraws the notice, but the red line can remain. Some of the same places also hold refusals
caused by an address change or other work. Farhelm needs to distinguish the reason and retire the particular launch's
warning when that wait ends. Merely hiding it whenever no launch is running risks bringing it back during the next
launch.

#### What the user would still run into

I have to choose the command again. Automatically replaying a removal or setup after I've moved on could act on
circumstances I haven't reviewed. Keeping the original question open where possible would save a few presses. The
remaining inconvenience is small because most commands are already disabled during launch, leaving mainly questions that
were open beforehand.

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

A session is starting, and a host command I triggered cannot start because of it. If I have Hosts open, a red line tells
me the command cannot start while a session is launching and to try again once it finishes. Moments later the launch
ends—yet the red line stays stuck at the top of Hosts with no way to dismiss it, still claiming a session is launching,
even after I close and reopen Hosts. On the other hand, if Hosts was closed when my command was refused during a quick
two-second launch, I do not want the window notice to vanish two seconds later before I see it, leaving me thinking my
setup or removal actually started.

#### Decision

Plan a follow-up so launch-refusal lines in Hosts clear automatically once the blocking launch ends whenever Hosts is
open (or once the user dismisses the notice), while keeping an unseen window notice alive until the user dismisses it or
opens Hosts—where a line viewed after the launch ended says in past tense that the command did not start because a
session was launching and clears once Hosts closes.

#### Why

Checking the code reveals two facts the brief misses. First, opening Hosts (`hosts/status.rs::opened`) withdraws the
window notice but does **not** clear `setup::PanelLines` or `remove::PanelLines`, so under Option A the red line
claiming a session is launching stays stuck indefinitely with no close button. Second, plain Option C auto-withdraws an
unseen window notice the instant a short launch finishes—turning a refused command (such as confirming an open Re-run
question during a brief launch) back into a silent failure. Handling both cases is still small: tag launch-refusal lines
in both `setup.rs` and `remove.rs` (keeping non-launch lines like `ADDRESS_CHANGED` and `Busy` untouched), clear them on
launch end when no unseen notice is waiting, and otherwise switch the line to past tense once the launch ends and clear
it when Hosts closes or the notice is dismissed. That honors both the maintainer's "goes away with what it is about"
ruling and "don't fail silently."

#### What the user would still run into

None.

#### Doubts

A sensible person could prefer plain Option C as slightly simpler, since PR 5 already greys out most controls during a
launch, making an unseen short-launch refusal rare. However, preserving unseen failure notices costs only a few lines
and avoids a genuine silent failure. (Host settings has a separate stale launch-refusal line already tracked in
`review_feedback_queue/launch-refusal-misworded-for-saves.md`.)

Option: other Confidence: confident Limits: none

### Q7: A, first answer

#### As the user

I choose Uninstall from the sidebar, Farhelm asks for a code, and I don't have my phone, so I press Cancel. Then a
notice says that an action on that host "didn't finish" and sends me to Hosts for details. I know it didn't finish,
because I stopped it. I'd wonder whether something else went wrong, or whether the uninstall had partly run.

#### Decision

Cancelling a sign-in yourself quietly ends what it was for, with no failure notice, red message or warning mark. Do this
for Uninstall, Update and Re-run together. A failed or expired sign-in is still reported.

#### Why

Cancel is an answer, not a failure. Reporting it as one teaches me to ignore notices that matter.

This isn't only about Uninstall. A queued finding, `declined-update-sign-in-reported-failed.md`, describes the same
fault for Update and Re-run, where cancelling also leaves a warning on the host. Hosts that ask for a code each time
make this ordinary for some people. Fixing only Uninstall would leave the more common case.

The cost is low. The app sends the cancel itself, and these commands share one waiting step, so that step can remember
that I cancelled. It should stay quiet only when the sign-in really ended without connecting.

#### What the user would still run into

If I cancel an update that Farhelm started by itself, the question can come back after a reconnect. Nothing fundamental
requires that, and it can bother people whose hosts need codes. It is a separate queued finding about when to ask again,
and this decision doesn't make it worse. For the action in this question, nothing is left.

#### Doubts

For updates Farhelm starts itself, the failure is recorded in another part of the program, so that case may need a
separate step.

Option: B Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I choose Uninstall, get an SSH prompt and realize I picked the wrong host. I press Cancel. A notice now tells me
something didn't finish and sends me to Hosts. I open it because I'm worried that Farhelm started removing something
before I cancelled.

#### Decision

A deliberate, accepted cancellation of the sign-in before uninstall confirmation should end the request quietly. Keep
reporting failed sign-ins, expired prompts and uncertain outcomes.

#### Why

Cancel did what I asked. At this point Farhelm was checking the host to prepare the question, and I hadn't authorized
removal. The failure notice creates uncertainty about an operation that never started.

The sign-in form knows which question I cancelled. The planning continuation currently receives only success or a
failure reason. Carrying the cancellation through that shared path is worth doing, including for user-initiated Update
and Re-run where the same distinction matters. Avoid guessing from the wording of an SSH error.

Narrow the written notice rule accordingly. A refusal or dropped command still needs reporting.

#### What the user would still run into

If the cancellation couldn't be delivered or the connection disappeared before Farhelm could establish what happened, I
might still see an error. That's appropriate because my press alone doesn't establish that the request was cancelled. A
sign-in cancelled after I confirmed an operation could also leave real work unfinished, which Farhelm must report.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q7: C, first answer

#### As the user

With the Hosts panel closed, I open a host's menu from the sidebar and choose **Uninstall** (or **Update** or
**Re-run**). Farhelm asks for my SSH password or security key, and I change my mind and click **Cancel**. Instead of
stopping quietly, Farhelm pops up a window notice saying an action on that host did not finish and telling me to open
Hosts for details—making me worry that Uninstall started and failed halfway. (And for Update or Re-run, cancelling the
prompt puts a warning badge on the host and adds "Setup or update needs attention" to the attention list.)

#### Decision

Plan a follow-up so Farhelm distinguishes a user-cancelled SSH sign-in from a failed one at the sign-in outcome itself,
so cancelling the prompt stops cleanly without posting a failure notice, raising a host warning mark, or recording an
error under the host's row.

#### Why

Cancelling an SSH password or touch prompt is ordinary, deliberate user input, not a failure. Checking the code shows
the helm already knows when the user clicked Cancel (`QUESTION_CANCELLED` in `ssh_sign_in.rs`), then discards that fact
by packing it into `SshSignInOutcome::Failed { reason }` (`farhelm-proto/src/ui_channel.rs`). Because
`hosts/setup_sign_in.rs` feeds that same `Err` to all three callers (`uninstall.rs`, `update.rs`, and `setup.rs`), the
report was wrong that this needs one-off GUI state just for Uninstall: adding a `Cancelled` variant to
`SshSignInOutcome` fixes the cause in one place for Uninstall, Update, and Re-run alike, while keeping real failures and
timeouts reported as before. `R-1AZV3` covers refusals and commands that didn't start or finish in time, not deliberate
cancellations.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q8: A, first answer

#### As the user

An agent asks to add a host, and I check the online guide before approving. It tells me to click **Open add dialog**,
but the app only shows **Review host…**. I'd guess they are the same, but this is a permission decision, where I want
the words to match.

The larger surprise would be an uninstall that starts, fails and simply disappears from the sidebar, leaving me to think
Farhelm is gone from that machine.

#### Decision

Correct the button's name in the guide, or at least leave a note so the next docs refresh does. The failed uninstall
also needs its notice, but that follow-up is already on the to-do list.

#### Why

The report expects the next docs refresh to fix the button name, but I found no docs note, to-do entry or queued finding
that records it. It could easily be missed. The fix is one short edit in
`website/src/content/docs/docs/using/approve-agent-requests.md`, where the old name appears twice.

The failed uninstall matters more, but "Surface failed host uninstalls outside the Hosts panel" in TODO.md already
covers it, including an unknown outcome. It needs no second entry.

I found nothing else that needs action. The unrelated test failure seen during landing is recorded, and commands waiting
only for launches from this window is how the app has always worked.

#### What the user would still run into

Until that to-do item is done, a failed uninstall is easy to miss when Hosts is closed. Nothing fundamental requires it.
It is uncommon, the host stays listed, and Hosts shows the failure. The work is already planned.

#### Doubts

I read the report and the main code paths, not every line of all seven commits.

Option: B Confidence: confident Limits: small

### Q8: A, final answer

#### As the user

I remove a host over a slow connection and go back to my sessions. A notice says that an action on that host "didn't
finish". I'd think the removal failed and might try again, although it's still running.

Separately, the online guide tells me to click **Open add dialog** for an agent's request, but the app says **Review
host…**. I'd want those words to match when I'm giving permission.

#### Decision

Do two things: correct the button name in the guide, or record it for the next docs refresh, and make the slow-removal
notice say that the removal is still running.

#### Why

Neither is recorded anywhere I could find. The notice is a side effect of this change: landing it extended the general
"didn't finish" notice to slow removals. The app already recognizes this case separately, and Hosts keeps the correct
explanation. Only the notice gets it wrong. Different wording for that one case is a small fix, and it follows the
maintainer's decision to correct every untrue message.

B's other items need no new follow-up:

- **Failed or uncertain uninstalls** are already in TODO.md.
- **No sign while Farhelm checks a host** is a fair complaint, but it is already queued as
  `uninstall-check-invisible-outside-hosts.md`.
- **Forgetting a failed uninstall after a restart** was accepted by the maintainer, and I see no new fact that reopens
  it.

#### What the user would still run into

Until the recorded work is done, a failed uninstall is easy to miss with Hosts closed, and checking a host shows nothing
in the sidebar for up to 20 seconds. Nothing fundamental requires either. The first is uncommon, and the second is a
short wait whose result now gets a notice.

#### Doubts

I didn't check what the user sees if a slow removal fails after the notice appears. The new wording shouldn't promise
that it will succeed.

#### What changed

B's point about slow removals changed my answer. I had missed that this change introduced a misleading notice. I agree
with C that the failed uninstall needs no second entry, but not that the slow-removal notice is fine as it is.

Option: B Confidence: confident Limits: small

### Q8: B, first answer

#### As the user

I uninstall Farhelm from a host in the sidebar and return to another session. “Uninstalling” disappears. I assume it's
finished. Later I discover the host is still listed and removal failed halfway through. I'd also be confused if a host
removal that was still running told me it didn't finish.

#### Decision

Report a failed or uncertain uninstall where I'm working, with a button to the host's remaining steps. Show when Farhelm
is checking a host for Uninstall or Re-run, and say when a slow removal is still running. Correct **Open add dialog** to
**Review host…** in the guide.

#### Why

The failed uninstall is the important omission. The app explicitly excludes uninstall from its setup and update
warnings, and a failed run withdraws the pending success notice without replacing it. The user can miss a consequential
failure despite Farhelm knowing about it. A failure should name Uninstall, and an unknown result should say that Farhelm
couldn't confirm the outcome.

The same distinction matters before confirmation. A slow check currently gives no sidebar feedback, and moving on can
mean having to request the plan again. For an SSH removal past 20 seconds, the app already knows the work continues. Its
notice should say so.

#### What the user would still run into

Loss of contact can make the outcome genuinely unknowable until reconnection. A full restart also forgets failed
uninstall progress today. Retaining the last unresolved outcome across restarts would preserve the warning and prevent
automatic updates from resuming prematurely. I'd include that follow-up because closing the app during a long operation
is ordinary.

#### Doubts

The maintainer previously accepted forgetting a failed uninstall on restart. I'd revisit that separately from the
immediate notice fix.

Option: B Confidence: confident Limits: necessary

### Q8: B, final answer

#### As the user

I choose Uninstall from the sidebar. Nothing happens, so I return to typing. Eventually I'm told to choose Uninstall
again. I do, and the same apparently unresponsive wait starts over.

On another host, I choose Remove and get a notice saying an action didn't finish. I assume it failed until I open Hosts
and learn that it's still running.

#### Decision

Show **Checking host** in the sidebar while Uninstall or Re-run prepares its question. Tell me when a slow removal is
continuing, and correct **Open add dialog** to **Review host…** in the approval guide.

#### Why

The new notice fixes the missing explanation after I move on. Showing the check while it happens would prevent some of
those abandoned attempts in the first place. This is already recorded in `uninstall-check-invisible-outside-hosts.md`.
I'd schedule that finding.

The slow removal is more directly part of this review. The app already distinguishes a removal that continues beyond its
reply deadline. Sending the same notice as a failed action discards precisely the information I need to decide whether
to retry.

#### What the user would still run into

Moving on during a check can still require choosing the command again. Retaining a reviewable plan would remove that
inconvenience, but the visible check and subsequent notice make it small. A failed uninstall can still be missed until
the separately scheduled fix lands.

#### Doubts

None.

#### What changed

A and C correctly identified the existing TODO covering failed and uncertain uninstalls. I withdraw that duplicate
recommendation and wouldn't reopen the accepted restart limitation here. I retain the two progress improvements because
neither is covered by that TODO, and the slow-removal notice was introduced by this landing.

Option: B Confidence: confident Limits: small

### Q8: C, first answer

#### As the user

Across the host questions, menus, launch holds, and notices landed in this plan, the app behaves cleanly aside from
Q6–Q7 and one already-known gap (a failed uninstall that started while Hosts is closed still vanishes quietly from the
sidebar, which is already tracked in `TODO.md` from `host-updates-land-safely`). However, if I read the documentation
page explaining how to approve an agent's Add host request, it tells me to click **Open add dialog**—a button that does
not exist, because the app calls it **Review host…**.

#### Decision

Fix (or record a docs-refresh note for) the wrong button name in the "Approve agent requests" documentation page
(`Open add dialog` → `Review host…`), which the report noted as a follow-up but never tracked anywhere. No duplicate
follow-up is needed for failed uninstalls reported only in Hosts, because that is already tracked in `TODO.md`.

#### Why

Checking `website/src/content/docs/docs/using/approve-agent-requests.md` confirms line 114 still instructs users to
click **Open add dialog**, and checking `website/docs-notes.d/` and `TODO.md` confirms no note or task was created for
it—so the next docs refresh will miss it unless recorded or fixed. Everything else in commits `a502bdd53` through
`e188eec24` (including the two landing choices: dropping the unreachable confirmed-uninstall refusal dialog now that the
button greys, and posting the notice for slow SSH removals) checks out cleanly, and
`failed-uninstall-reported-only-in-hosts.md` is already in `TODO.md` (line 539).

#### What the user would still run into

- An open **Set up** confirmation dialog (for a registered host's Re-run) still leaves its button enabled during a
  launch rather than greying it like Uninstall's confirmation, and a session launch started in another window or by an
  agent still refuses when clicked rather than greying this window's menu. Both are avoidable (using the same
  `disabled_while` pattern or tracking helm-wide launches) and small, since hitting them is rare and the refusal is
  reported.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q8: C, final answer

#### As the user

Across the host questions, menus, launch holds, and notices in this plan, the app works reliably aside from Q6–Q7 and
one already-known gap (a failed host uninstall that vanishes quietly from the sidebar while Hosts is closed). However,
if I read the "Approve agent requests" guide before deciding whether to approve an agent's Add host request, it twice
tells me to click **Open add dialog**—a button that does not exist, because the app calls it **Review host…**.

#### Decision

Fix (or record a docs-refresh note for) both occurrences of **Open add dialog** → **Review host…** in the "Approve agent
requests" guide, which the report noted but left untracked. No other new follow-up is needed, because reporting failed
or uncertain host uninstalls outside Hosts is already tracked in `TODO.md`.

#### Why

Checking `website/src/content/docs/docs/using/approve-agent-requests.md` (lines 113–114) confirms **Open add dialog**
appears twice, with no note in `website/docs-notes.d/`, no `TODO.md` entry, and no queue item—so the next docs refresh
would miss it. Meanwhile, `TODO.md` (line 539) already tracks `"Surface failed host uninstalls outside the Hosts panel"`
for both failed and unknown outcomes. Member B's extra items do not justify new follow-ups: showing live sidebar
progress during pre-confirmation Uninstall or Re-run probes would look like work is already running before you confirm
(and moving on already posts a notice); `"An action on <host> didn't finish. Open Hosts for details."` is truthful for
a >20-second SSH removal and leads straight to the full status without adding another rare notice variant; and
persisting failed uninstall progress across restarts is outside this plan and was already accepted by the maintainer.

#### What the user would still run into

- Until the existing `TODO.md` item lands, a failed host uninstall while Hosts is closed still goes unannounced outside
  Hosts (small only because the follow-up is already queued).
- A >20-second SSH removal uses the general "didn't finish" notice rather than a removal-specific one, and
  pre-confirmation probes show no sidebar activity ring; both are avoidable with extra UI states, and small because they
  are rare and truthful.

#### Doubts

None.

#### What changed

Nothing changed my mind on the scope of Option B, though Member A's check sharpened one detail: **Open add dialog**
appears twice (not once) on lines 113–114 of `using/approve-agent-requests.md`. Member B's strongest additional
point—that failed uninstalls outside Hosts are a serious silent failure—is already tracked in `TODO.md` line 539
(including uncertain outcomes), so it needs no duplicate follow-up. Member B's other additions (sidebar feedback before
confirmation, a separate notice variant for >20-second SSH removals, and revisiting restart persistence of failed
uninstalls) add complexity or reopen settled maintainer choices for rare, low-harm cases.

Option: B Confidence: confident Limits: small
