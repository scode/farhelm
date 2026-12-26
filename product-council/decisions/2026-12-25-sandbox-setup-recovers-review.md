# Follow-ups after making sandbox setup recoverable and keeping keyboard focus in Settings lists

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of sandbox-setup-recovers
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Tensorlake sandbox setup now recovers across restarts, suspended sandboxes, dropped connections, and slow cleanups, and
refreshing the lists of leftover sandboxes and containers in Settings now keeps keyboard focus on the chosen item (or
moves it to Refresh when the item disappears). Four follow-up questions came out of reviewing what landed:

1. **Keyboard focus when the "keep sessions running" button disappears in Settings → Containers:** On a Linux container
   host that warns sessions may end at logout, clicking the button to keep sessions running makes that button vanish
   once the host updates. Because nothing tells Settings where to send keyboard focus next, focus falls onto the closest
   remaining control—which can be a leftover container's Delete button (Delete still asks before removing anything) or
   the next host's button to change its logout setting immediately. Should Farhelm leave this focus fallback as it is,
   or move keyboard focus to Refresh when the button disappears?
2. **Keyboard focus while deleting a leftover container in Settings → Containers:** When you confirm Delete on a
   leftover container, all Delete buttons and Refresh are disabled while deletion runs (which can take up to 20
   seconds), so focus cannot land on another Delete button, but keyboard focus jumps away to another working Settings
   control instead of staying on the row and moving to Refresh afterward the way leftover Tensorlake sandboxes do.
   Should Farhelm leave this as it is, or keep focus on the row while deletion runs and move it to Refresh once the
   container disappears?
3. **Missing cause when a sandbox setup check fails with no output:** When Tensorlake sandbox setup connects over SSH
   and a remote check exits with an error without printing anything, the error message names only the step it was
   running, with no exit status or explanation. Should Farhelm leave this until someone hits it, or include the exit
   status or signal when a remote setup check fails silently?
4. **Anything else needed now that this has landed:** Does anything else in what landed need a follow-up or fix?

## As the user

1. I am in Settings → Containers using the keyboard, enabling the setting that keeps sessions running after logout on a
   Linux container host. I press Enter on the button and wait a moment; the host updates and the button disappears. If I
   press Enter again, I want that press to be harmless—not an unexpected Delete confirmation on a leftover container,
   and certainly not immediately changing the logout setting on another machine.
2. I am clearing out several leftover containers in Settings → Containers from the keyboard. I press Delete and confirm.
   While deletion runs, keyboard focus jumps out of the list to an unrelated Settings control. If the host refuses the
   deletion, I have to hunt my way back to that row to retry, even though the leftover Tensorlake sandbox list next to
   it holds my place.
3. While setting up a Tensorlake sandbox, setup stops with a bare phrase naming only the step ("reaching the Tensorlake
   sandbox" or "preparing the sandbox's user manager") and no cause at all. I cannot tell whether SSH dropped, my image
   is broken, or Farhelm failed, and I have nothing concrete to search for or report.
4. My sandbox setup was interrupted, and when I reopen Farhelm the sandbox shows as Suspended. I pick it in New session
   because launching a session normally wakes a suspended sandbox. Instead of telling me that this sandbox's setup never
   finished and that I need to open Hosts to resume it and run setup again, Farhelm gives me a generic "Choose a
   connected host before launching" message—leaving me wondering why waiting for it to reconnect does not work.

## Decision

1. **Keyboard focus when the "keep sessions running" button disappears — confident:** Fix this in a small follow-up so
   that when enabling the logout setting removes the focused button in Settings → Containers, keyboard focus moves to
   the section's Refresh button (leaving focus alone if you have already moved elsewhere). Focusing the next host's
   button was turned down because a stray Enter would immediately change another machine's logout setting with no undo
   in Farhelm.
   - _Limits:_ Someone enabling this setting across several hosts needs extra Tabs from Refresh to reach the next host
     (avoidable by focusing the next host's button, turned down for safety; small). A second Enter on Refresh simply
     reloads the list (harmless; small). The identical button in New session is a separate dialog and is not changed by
     fixing Settings alone (avoidable in its own follow-up; small and outside this section's scope).
2. **Keyboard focus while deleting a leftover container — confident:** Fix this so confirming Delete keeps keyboard
   focus on that row's busy Delete button while deletion runs (ignoring extra presses), leaves it there if deletion
   fails so you can retry immediately, and moves focus to Refresh once the deleted row disappears—matching leftover
   Tensorlake sandboxes. No new plan is needed because this work is already implemented in a finished plan that is
   waiting to land.
   - _Limits:_ After a successful deletion, someone working through a long list has to navigate back from Refresh rather
     than landing beside the removed row (avoidable by adding a placeholder focus target beside the removed row or
     focusing the next Delete button, turned down for simplicity and safety against accidental deletion; small).
3. **Missing cause when a sandbox setup check fails with no output — confident:** Make a tiny fix (attached to other
   sandbox setup work rather than its own plan) so that whenever a remote sandbox setup command fails without printing
   anything—both the initial connection check and the preparation step after it—Farhelm includes how the command ended
   (its exit status or signal), while keeping any diagnostic text the sandbox did print.
   - _Limits:_ If a broken sandbox image exits with an error without printing anything, an exit status still cannot tell
     you why the command failed inside the sandbox (necessary, because the sandbox supplied no diagnosis and Farhelm
     should not invent one).
4. **Anything else — confident:** Do one small follow-up with two changes: (a) in New session, when you pick a suspended
   sandbox whose setup never finished, explain that its setup is unfinished and point you to Hosts to resume it and run
   setup again (still without automatically waking the sandbox or starting charges), instead of showing the generic
   "Choose a connected host before launching" message; and (b) tighten the automated check that ensures Farhelm never
   contacts Tensorlake using your saved API key about a sandbox it has no record of creating, so it also verifies
   retries rather than only the initial attempt. Leave the remaining minor notes from this review as they are (the
   documentation waits for the next regular refresh, and the previously accepted case where a sandbox is suspended while
   Farhelm stays open stays as decided).
   - _Limits:_ If first setup fails for a non-suspension reason and Tensorlake suspends the sandbox later while Farhelm
     stays open, Hosts offers Resume only after one failed rerun or a restart (avoidable only by periodically polling
     unfinished sandboxes while Farhelm stays open, which uses the saved API key more often; small and previously
     accepted). Opening a brand-new sandbox's menu in the split second before setup registers as running can briefly
     flash the option to run setup again, which simply refuses if clicked while setup is already running (avoidable by
     waiting to show the host until its running setup is recorded together with it; small). The Tensorlake documentation
     page still says launching a session wakes a suspended sandbox without noting the unfinished-setup exception, until
     the next regular documentation refresh (avoidable; small). None of these changes has been tried against a real
     Tensorlake account or a real Mac yet (avoidable by a live trial; small—no known defect).

## Why

1. A stray Enter after the button vanishes is riskier for the next container host's lingering button (which takes effect
   immediately with no undo in Farhelm) than for a leftover container's Delete button (which opens a confirmation
   focused on Cancel). In `crates/gui/farhelm-gui/src/settings/containers.rs`, `Containers` already owns a
   `choices::RefreshFocus` handle that only takes focus when the focused control disappeared; calling
   `refresh_focus.take_over(cx)` in `Containers::follow` when a host update clears the warning reuses PR 5's mechanism
   at tiny cost.
2. Container deletion can take up to 20 seconds, and jumping focus out of the list forces keyboard users to hunt back to
   the row on failure. Switching leftover Delete buttons and Refresh in `settings/containers.rs` from
   `.disabled(self.deleting)` to `.busy(self.deleting)` (matching `tensorlake_sandboxes.rs`, since `ask`, `delete`, and
   `refresh` already return early while `self.deleting` is true) and calling `refresh_focus.take_over(cx)` when the row
   is dropped locally is roughly 25 lines. Member A verified that
   `review_feedback_queue/container-delete-drops-keyboard-focus.md` is already triaged as `fix code` in
   `TRIAGE_OUTCOMES.md` and already built in `[complete]` plan `plans/queue/recipes-and-containers-settings.md` (PR 6),
   so no separate plan is needed.
3. Showing a bare step phrase looks like a swallowed error when setup fails. Checking the code showed the brief pointed
   partly at the wrong function: `check_copied_state` already uses `output.into_failure` and includes the exit status.
   The real empty-output gaps are in `wait_sandbox_ssh_within` and `prepare_sandbox` in
   `crates/farhelm-helm/src/provisioning/tensorlake_backend.rs`, which pass `output.stderr` directly to
   `BackendFailure::new` (and `ssh_error` in the same loop drops an earlier exit status when a final retry times out).
   Reusing `output.into_failure` there takes a few lines plus a test.
4. In `crates/gui/farhelm-gui/src/launcher/request.rs`, `host_refusal` already tests `setup_unfinished(host)` on the
   exact branch that refuses waking the sandbox, yet falls through to `"Choose a connected host before launching"`.
   Returning a specific refusal directing the user to Hosts completes the recovery path for anyone who starts in New
   session without relaxing the guard against starting billable charges. In `crates/farhelm-helm/src/manager.rs`,
   `an_unfinished_sandbox_is_asked_about_only_with_a_record_of_it` calls `retry_now` for the `"no create"` case and
   immediately reads the pre-retry `Unreachable` state without waiting for the retry or re-asserting that
   `sandboxes.checks()` stayed empty; tightening that test matters because it guards saved API key use
   (`R-QC2AG`/`R-37D2V`). The other report leftovers—docs refresh, the accepted `R-EGQGR` same-run suspension gap, brief
   menu flash, and timing-sensitive tests—do not warrant separate follow-ups, and the wrong sentence in
   `replaced-key-keeps-sandboxes` is already fixed on `main` (`56d98ef86`).

## Where the members differed

- **Q1:** All three members agreed unanimously and confidently on Option B from round 1.
- **Q2:** All three members agreed unanimously and confidently on Option B from round 1. Member A also noted that
  `container-delete-drops-keyboard-focus.md` is already triaged in `TRIAGE_OUTCOMES.md` and built in `[complete]` plan
  `recipes-and-containers-settings` (PR 6), rather than untriaged as the brief stated, so no new plan is needed.
- **Q3:** All three members agreed unanimously and confidently on Option B from round 1 (and all three independently
  found that `check_copied_state` already includes the exit status, pointing instead to `wait_sandbox_ssh_within` and
  `prepare_sandbox` in `tensorlake_backend.rs`).
- **Q4:** In round 1, A and C chose Option A (nothing else needed beyond Q1–Q3) while B chose Option B, raising the
  unhelpful New session refusal for unfinished suspended sandboxes and the weak `"no create"` retry test. In round 2,
  both A and C verified both points in the code and moved to Option B, making the decision unanimous and confident. The
  best argument against adding work was that the plan had deliberately kept the generic launcher refusal and reviewers
  had verified by inspection that the `"no create"` guard itself works.

## Members' answers

### Q1: A, first answer

#### As the user

I'm in Settings → Containers, tabbing around. A host warns that its sessions may end at logout, so I press Enter on
**Keep sessions running**. Nothing seems to happen for a moment, so I press Enter again. By then the button is gone, and
my second press lands on whatever was nearest. If that is a leftover's Delete, I get an unexpected question. If it is
the next host's identical button, I have just changed a setting on another machine. I'd want the second press to be
harmless.

#### Decision

When the button disappears, keyboard focus should go to Refresh. Do this as a small follow-up.

#### Why

- **The next host is the stronger reason, not Delete.** Delete still asks first, with focus on Cancel. The next host's
  button acts at once, and Farhelm has no way to turn the setting off again.
- **A second press is natural.** The button goes away only after Farhelm has checked the host again.
- **It is cheap.** This list already sends focus to Refresh when a leftover disappears. The same call can run when a
  pushed host update removes the warning, and it does nothing if the focused control is still there. It needs a test
  with two warning hosts.

The similar case in New session, where a second Enter can launch, has no Refresh to use. It belongs to the review of
`warn-sessions-end-at-logout`.

#### What the user would still run into

A second Enter refreshes the list. That is harmless, so I don't count it as a limit. None.

#### Doubts

This comes from reading the code. Nobody has reproduced it.

Option: B Confidence: confident Limits: none

### Q1: B, first answer

#### As the user

I’m going through my container hosts, making sure my agents will keep running when I log out. I turn on lingering for
one host. The warning disappears, which is what I wanted. I wouldn’t expect my next Enter to open a question about
permanently deleting a container, or to change the login settings of another machine.

#### Decision

Move focus to Refresh when the lingering button that held focus disappears. Leave focus alone if I’ve already moved
elsewhere.

#### Why

The confirmation makes an accidental deletion unlikely. The other host’s lingering button is more concerning because
pressing it makes a change immediately. Farhelm already decided that changing this setting should be the user’s choice
for each machine.

Refresh is a predictable destination that checks the hosts again and changes none of their settings. The existing focus
recovery for the leftover lists already supports this, including when another dialog temporarily holds focus.

Apply it when the host update removes the button, since that can happen independently of the reply to the original
click. Coordinate this with the other review of the same button.

#### What the user would still run into

Someone enabling lingering on several machines may need extra Tabs to reach the next one. Moving directly to the next
host would save those keystrokes but arm another change. This is occasional setup work, so I’d take the extra Tabs.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I open Settings → Containers and see a warning on one of my Linux hosts that sessions may end at logout, with a button
to keep sessions running. Working from the keyboard, I press Enter on it. A moment later the host updates and the button
vanishes. I expect focus to stay somewhere safe in that section, not quietly jump onto a leftover container's Delete
button below it—or worse, onto the next host's button to change login settings for another machine.

#### Decision

When enabling lingering in Settings → Containers makes that button disappear while it holds keyboard focus, move focus
to the section's Refresh button.

#### Why

A stray Enter or Space right after the button clears can either open a leftover container's Delete confirmation or
immediately enable account-wide lingering on the next container host—a change Farhelm has no button to undo. Refresh is
harmless and already the section's designated safe focus target.

The implementation cost is tiny: `settings/containers.rs` already owns a `choices::RefreshFocus` handle that only takes
focus when the previously focused control vanished, leaving focus alone if the user moved elsewhere while the request
ran. Calling `refresh_focus.take_over(cx)` in `Containers::follow` when a host stops warning reuses the exact mechanism
PR 5 built, with no new focus state.

#### What the user would still run into

- If two hosts need lingering, the user has to Tab from Refresh to reach the second host's button. That is a deliberate
  safety tradeoff, and tiny.
- The identical button in New session still falls back to the closest control, where a stray Enter can launch a session.
  That is a separate dialog tracked under `warn-sessions-end-at-logout`, not fixed by changing Settings alone.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I'm clearing out several leftover containers with the keyboard. I press Delete, confirm, and my place jumps to some
unrelated control in Settings. If the deletion is refused, I have to find the row again to retry. Nothing is lost, but
it's annoying each time, and the sandbox list next to it behaves properly.

#### Decision

Fix it as already planned: focus stays on that row's Delete while the deletion runs, then goes to Refresh once the row
is gone. No new plan is needed.

#### Why

The brief calls this finding untriaged, but it isn't. `TRIAGE_OUTCOMES.md` records it as `fix code`, under the
maintainer's "Fix them all" answer about keyboard use. It is scheduled as PR 6 of
`plans/queue/recipes-and-containers-settings.md`, whose goal states this behavior. I chose B because the behavior should
change, but a second plan would duplicate the work.

The fix is about 25 lines. Delete and Refresh are drawn as busy, which keeps focus, instead of disabled, which gives it
up. The sandbox list already does this. The part that moves focus to Refresh when the row goes away has already landed.

#### What the user would still run into

None once that plan lands. If the deletion is refused, focus is still on the row, ready for another try.

#### Doubts

None about the behavior. I didn't check when that plan will be executed.

Option: B Confidence: confident Limits: none

### Q2: B, first answer

#### As the user

I’m cleaning up several old containers. I find one, press Delete and confirm. While I wait, the keyboard jumps somewhere
else in Settings. If the host refuses the deletion, I have to find the same container again before I can retry.

I’d expect to stay where I was until the result gives me a reason to move.

#### Decision

Keep focus on the chosen container’s Delete while it’s busy, with further presses doing nothing. Keep it there on
failure and move it to Refresh when the container disappears, unless I’ve moved on.

#### Why

Waiting for a host can take 20 seconds. Keeping my place matters especially when the operation fails and the next
sensible action is to retry.

The sandbox list already behaves this way. Its busy buttons retain focus while rejecting activation. Containers can use
the same behavior and the same recovery destination. The successful deletion also needs to arrange that recovery when it
removes the row locally, before the follow-up listing returns.

This closes the gap in Q1 too, since Refresh must remain a possible focus destination during deletion.

#### What the user would still run into

After a successful deletion, someone working through a long list has to navigate back from Refresh. A non-actionable
focus destination beside the removed row could shorten that trip. I wouldn’t add one for an occasional cleanup list
where each remaining action permanently deletes something.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I am cleaning up leftover containers in Settings → Containers from the keyboard. I Tab to a container's Delete button,
press Enter, and confirm Delete. While the deletion runs—which can take up to 20 seconds—my keyboard focus jumps
completely out of the list to some unrelated control in Settings. If the deletion fails, I have to hunt my way back to
that row to retry; if it succeeds, I lose my place even though leftover Tensorlake sandboxes keep focus in place and
then land cleanly on Refresh.

#### Decision

Keep keyboard focus on the leftover container's Delete button (shown as busy) while deletion runs, keep it there if
deletion fails so you can retry immediately, and move focus to Refresh once the deleted row disappears, matching
Tensorlake leftover sandboxes.

#### Why

Farhelm is built for keyboard power users, and the two leftover lists in Settings should behave the same way. Leaving
focus on a busy button during an operation lets a user retry a refused delete with one Enter instead of navigating back
across Settings.

In `settings/containers.rs`, `ask`, `delete`, and `refresh` already return early while `self.deleting` is true, so
changing leftover Delete buttons and Refresh from `.disabled(self.deleting)` to `.busy(self.deleting)` matches
`tensorlake_sandboxes.rs` with almost no complexity. One important detail from the code: when Delete succeeds,
`containers.rs` immediately drops the row from `self.leftovers` before `read_leftovers` replies, without calling
`refresh_focus.take_over(cx)`. Adding that call there (matching `tensorlake_sandboxes.rs`) ensures focus moves to
Refresh instead of jumping to another container's Delete when the row vanishes.

#### What the user would still run into

None. Moving to Refresh after a successful Delete rather than onto the next container's Delete is intentional so a stray
key cannot start deleting the next container.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q3: A, first answer

#### As the user

I'm adding a sandbox and setup stops with only "preparing the sandbox's user manager". I can't tell whether the
connection dropped, my image is broken or Farhelm failed. I'd run setup again, and if it failed the same way I'd have
nothing to search for or report. It would be rare, but it would come when I'm already stuck.

#### Decision

When a setup command in the sandbox fails without printing anything, the message should also say how it ended, such as
"(exit status 255)". Make this a very small fix covering the connection test and the preparation step after it.

#### Why

- **The brief points partly at the wrong place.** The check for an existing Farhelm installation already shows the exit
  status, and a test covers it.
- **The two real gaps are nearby.** One is the connection test, when the sandbox was reached but the command failed.
  That command is just `true`, so a failure there is close to impossible.
- **The next step is the realistic case.** If the connection drops without a word while the sandbox is being prepared,
  the message gives no cause.
- **It is extremely simple.** A shared helper already adds the exit status to neighboring messages. Using it in both
  places is a few lines and a test, with no new wording. That meets the exception for rare, small problems.

It doesn't deserve a plan of its own. Attach it to other sandbox setup work.

#### What the user would still run into

An exit status says how the command ended, not why. That is fundamental: the sandbox gave no reason, and Farhelm
shouldn't invent one.

#### Doubts

Nobody has reported this, so leaving it would do little harm.

Option: B Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

Sandbox setup stops at “reaching the Tensorlake sandbox.” I don’t know whether Farhelm got through, whether I need to
register my SSH key, or whether something went wrong inside the sandbox. I’d want whatever evidence Farhelm has before I
try again or ask for help.

I can’t think of an ordinary reason for this particular test command to fail silently.

#### Decision

Say that SSH connected but the remote check failed, and include its exit status. Keep any diagnostic the host supplied.

#### Why

This is an unusually unlikely failure because the readiness check simply runs `true`. But explaining it is exceptionally
cheap.

The relevant code is the readiness wait in `provisioning/tensorlake_backend.rs`. It discards the status on this branch.
The later check for copied Farhelm state already uses a shared failure formatter that includes the status even with
empty output. Use that formatter here too.

I’d leave the existing distinction between an unreachable sandbox, a refused key and a failed remote command intact.
Each tells the user something different.

#### What the user would still run into

An exit status alone may not explain what went wrong inside the sandbox. If the remote command supplied no diagnosis,
Farhelm has no reliable way to infer one.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

I am setting up a Tensorlake sandbox. Farhelm connects over SSH, runs a readiness check, and setup fails—but the error
message shows only a bare phrase naming the step ("reaching the Tensorlake sandbox") with no exit status, no
explanation, and nothing saying the command failed without output. It looks like Farhelm swallowed the error or broke
mid-sentence, and I have no clue where to start debugging my image.

#### Decision

Whenever a sandbox setup remote check exits non-zero or is killed by a signal with empty output, include the exit status
or signal in a clear failure message instead of showing only the step name.

#### Why

Showing a bare fragment with no cause violates the principle against silent or opaque failures, and although nobody has
hit this yet, the fix is trivial.

Checking the code shows the brief cited the wrong function: `check_copied_state` already uses `output.into_failure`,
which appends `(exit status N)` or the signal. The silent-output gap is actually in `wait_sandbox_ssh_within`
(`crates/farhelm-helm/src/provisioning/tensorlake_backend.rs`, the `_ =>` arm when SSH connects and `true` fails) and in
the identical `_ =>` fallback of `prepare_sandbox` right below it—both pass `output.stderr` directly to
`BackendFailure::new`. Switching both to `output.into_failure` with clear context wording (and using `into_failure` for
`ssh_error` in the same loop so timed-out final retries keep the earlier exit status too) reuses an existing helper in a
few lines with zero added complexity.

#### What the user would still run into

- If a broken sandbox image exits non-zero without printing anything, Farhelm still cannot explain _why_ the remote
  command failed beyond its exit status or signal. That is necessary because the sandbox itself produced no diagnostic
  text.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

My sandbox setup was interrupted. I reopen Farhelm, see that setup hasn't finished, and can run it again, or resume the
sandbox first if it was suspended. That is what I'd want. I might briefly see "run setup again" flash up while adding a
new sandbox, but pressing it does nothing harmful.

#### Decision

Nothing else needs to happen beyond Q1–Q3.

#### Why

I went through the remaining leftovers in the report:

- **Unnoticed suspension:** if Tensorlake suspends an unfinished sandbox while Farhelm stays open, the first rerun fails
  and then Resume appears. The maintainer accepted this, and the user has a way out.
- **Setup rerun flashing up:** it corrects itself at once, and a press is refused.
- **Docs page:** it is slightly too broad about sessions waking a suspended sandbox. The changelog entry carries the
  exception for the next docs refresh.
- **Missing exit status after an earlier connection error:** the message still shows the host's own words, which are
  more useful.
- **Two tests that depend on timing and two that prove less than they say:** users see no effect. If the first two fail,
  the normal flaky-test process covers them.

#### What the user would still run into

- **One failed rerun before Resume appears**, in the suspension case above. Nothing fundamental requires it. Farhelm
  could ask Tensorlake periodically, but that uses the saved key in more situations. It takes a failed first setup
  followed by a suspension with the app still open, so a typical user is unlikely to meet it.
- **The brief flash.** It could be removed by publishing the host and its running setup together. Few people would
  notice it.

#### Doubts

Nothing was tried against real Tensorlake or on a Mac, so Resume followed by a rerun is unproven there. A real trial
would be useful, but it isn't a known defect.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

Setup of my sandbox was interrupted, and it was suspended while Farhelm was closed. I open New session, pick that
sandbox because launching normally wakes one, and can't launch: "Choose a connected host before launching". I want this
host, and nothing says that its setup never finished. I might wait for it to reconnect, which can't happen. I'd want one
sentence telling me where to go.

#### Decision

When the chosen sandbox's setup never finished, New session should say so and point to Hosts to resume it and run setup
again. It should still not wake the sandbox by itself. Nothing else needs its own follow-up.

#### Why

- **It completes this plan's purpose.** The way out now exists in Hosts, but someone who starts in New session isn't
  told about it. The docs also say that launching resumes a suspended sandbox, so trying this is reasonable.
- **It is extremely simple.** The launcher already checks for exactly this state in order to refuse. It only needs its
  own words there, and a test. The maintainer decided that the launch must not start charges, and that stays. Keeping
  the generic words was the planner's choice.

The weak test that B names is real, and the landing report lists it. It guards when the saved key is used, so strengthen
it in the same change. The reviewers found the code itself correct.

#### What the user would still run into

- **One failed rerun before Resume appears**, if a first setup fails and Tensorlake then suspends the sandbox while
  Farhelm stays open. More status checks could remove it. The maintainer accepted this, and it needs an unusual
  sequence.
- **The setup rerun can flash up while adding a sandbox.** It corrects itself at once, and few people would notice.

#### Doubts

Nobody has tried Resume followed by a rerun on a real sandbox.

#### What changed

B changed my mind. I had looked only at Hosts and missed the person who starts in New session. The code confirms that
the launcher knows the real reason and doesn't say it. C's reasons for leaving the other leftovers still hold.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I closed Farhelm during setup. When I come back, my sandbox is listed as suspended. I select it in New session because
that normally wakes a sandbox. Farhelm tells me to choose a connected host. I want to use this one, and I have no
indication that waiting for it to reconnect won’t help.

The documentation also tells me that launching will wake it.

#### Decision

Explain in the launcher that this sandbox’s setup is unfinished and direct me to Hosts to resume it and run setup again.
Correct the documentation at its next refresh and keep the protection against starting charges on launch.

#### Why

The plan deliberately retained the generic refusal. I’d revisit that choice. The launcher already knows why this
particular suspended host cannot take a launch, and its test explicitly expects the unhelpful message. Giving the actual
remedy completes the recovery path for someone who starts in New session.

I’d also strengthen the sandbox test that checks Farhelm never asks about a sandbox without a creation record. It can
read the previous failure immediately after requesting a retry. The container counterpart now waits through subsequent
checks. This is worth covering because it governs use of the saved API key.

The other plan wording issue is already fixed.

#### What the user would still run into

A first setup failure followed by an external suspension while Farhelm stays open can still cost one failed rerun before
Resume appears. Additional status checks could prevent that. The maintainer accepted this narrow sequence, and it now
has a way out.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I reopen Farhelm after an interrupted setup. My sandbox appears in New session as suspended. Starting a session normally
wakes it, but this time Farhelm tells me to choose a connected host. I have no reason to suspect that waiting for it to
reconnect won’t help.

I want to know how to get this particular sandbox working.

#### Decision

Tell me in the launcher that setup is unfinished and direct me to Hosts to resume the sandbox and run setup again. Keep
the protection against starting charges automatically.

#### Why

The launcher already knows what prevents this particular launch. The plan deliberately retained the generic refusal, but
giving the actual remedy is a small improvement to the recovery path the plan set out to provide.

I’d also strengthen the test that checks Farhelm never contacts Tensorlake about a sandbox without a creation record. It
can observe the previous failure immediately after requesting a retry. The equivalent container test now waits through
subsequent checks. This matters because the restriction governs use of the saved API key.

#### What the user would still run into

The previously accepted suspension gap can cost one failed rerun. Additional status checks would prevent it, at the cost
of using the saved key more often. The brief appearance of a premature rerun option could be prevented by publishing the
host and its setup progress together. Neither seems worth pursuing.

#### Doubts

None.

#### What changed

A and C make a good case for leaving the documentation correction to its regular refresh. Neither addresses the
misleading launcher refusal. Their point about flaky tests also doesn’t resolve a test that can pass without observing
the behavior it claims to cover.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

Setting up a sandbox now recovers cleanly across restarts, suspended sandboxes, dropped connections, and slow cleanups,
and my focus stays on the leftover I chose when lists refresh. Aside from the lingering and container-delete focus
details (Q1–Q2) and the empty-output SSH error (Q3), nothing else in these changes gets in my way during ordinary use.

#### Decision

Do not schedule any further follow-up for `sandbox-setup-recovers` beyond Q1–Q3.

#### Why

Reviewing all six landed commits (`d1417f5e9`, `c1841be2c`, `3a7e4269d`, `3311a5b19`, `9a9888750`, `d16f03cba`) and the
report shows the remaining leftovers do not warrant extra work:

- The wrong sentence in `replaced-key-keeps-sandboxes` is already fixed on `main` (`56d98ef86`), and `R-DNXMR` conflicts
  in sibling plans are reconciled at landing.
- The slightly broad sentence in the Tensorlake docs page is already recorded in the changelog for the next regular docs
  refresh, and general docs do not need every exception immediately.
- A brief flash of the setup rerun menu item while a brand-new sandbox is registered before its run is pushed
  self-corrects immediately and refuses harmlessly if clicked.
- The same-run suspension gap in `R-EGQGR` was explicitly accepted during planning and has an obvious recovery path (one
  rerun or a restart surfaces Resume).
- The `ssh_error` missing exit status when a final retry times out can be folded into Q3's touch in
  `wait_sandbox_ssh_within`, and isn't worth a separate follow-up.

#### What the user would still run into

- If first setup fails for a non-suspension reason and Tensorlake suspends the sandbox later in the same app run, Hosts
  shows Resume only after a rerun fails or Farhelm restarts (accepted gap, avoidable only by polling held hosts, small).
- Opening a brand-new sandbox's menu in the split second before setup registers as running can briefly show the setup
  rerun, which refuses harmlessly (small).
- The sandbox docs page stays slightly broad until the next docs refresh (small).

#### Doubts

None of these six PRs ran against a real Tensorlake account or a real Mac, and the two real-time SSH wait tests in
`tensorlake_backend.rs` use short wall-clock bounds (300 ms and 4 s) that could flake on a heavily loaded test machine.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

My sandbox setup was interrupted, and when I come back to Farhelm the sandbox shows as Suspended. I select it in New
session because launching normally wakes a suspended sandbox. Instead of telling me that this sandbox's setup never
finished and that I need to open Hosts to resume it and run setup again, Farhelm gives me a generic "Choose a connected
host before launching" message—leaving me wondering why this suspended sandbox won't wake like the others.

#### Decision

In New session, when you select a sandbox whose setup never finished, explain that its setup is unfinished and direct
you to Hosts to resume it and run setup again instead of showing the generic "choose a connected host" message. Also
tighten the test that guards against contacting Tensorlake for a sandbox Farhelm has no record of creating.

#### Why

Checking `crates/gui/farhelm-gui/src/launcher/request.rs` confirms Member B's point: `host_refusal` already tests
`setup_unfinished(host)` on the exact line that refuses waking it, yet falls through to
`"Choose a connected host before launching"`. Adding a specific refusal arm there takes a few lines, keeps the
protection against starting billable charges, and gives the user the actual remedy instead of a dead end.

Checking `an_unfinished_sandbox_is_asked_about_only_with_a_record_of_it` in `crates/farhelm-helm/src/manager.rs` also
confirms Member B's second point: for the `"no create"` case, the test calls `retry_now` and immediately reads the
pre-retry `Unreachable` state without waiting for the retry or re-asserting that `sandboxes.checks()` stayed empty.
Since that path enforces `R-QC2AG`/`R-37D2V` (never spending the saved API key to look up someone else's sandbox by
name), closing that gap in the test is cheap and worthwhile.

#### What the user would still run into

- If first setup fails for a non-suspension reason and Tensorlake suspends the sandbox later in the same app run, Hosts
  shows Resume only after one rerun fails or Farhelm restarts (accepted gap, avoidable only by polling held hosts,
  small).
- Opening a brand-new sandbox's menu in the split second before setup registers as running can briefly show the setup
  rerun, which refuses harmlessly (small).
- The sandbox docs page stays slightly broad until the next regular docs refresh (small).

#### Doubts

None of these PRs ran against a real Tensorlake account or a real Mac, and the two real-time SSH wait tests in
`tensorlake_backend.rs` use short wall-clock bounds (300 ms and 4 s) that could flake under heavy load.

#### What changed

Changed from Option A to Option B. Member B's two points held up on checking the code: `host_refusal` already knows
`setup_unfinished(host)` and hides the remedy behind a generic message, and the `"no create"` security test genuinely
skips verifying the retry. Member A's arguments still persuade me to leave the other minor leftovers (same-run
suspension gap, brief menu flash, docs refresh) alone.

Option: B Confidence: confident Limits: small
