# Leftovers from disabling marked Restart/Replace when sessions are already starting

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of disable-starting-marked-restart
- Commit: f92ccd8a264e355ddea86e6223422c88cef75862
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

After disabling Restart/Replace in both the marked-session bar and the combined right-click menu whenever every eligible
marked session is already starting, two questions remained:

- **Q1 (Keyboard focus after starting from the menu vs. the bar):** When starting marked sessions needs no confirmation
  dialog, activating Restart/Replace from the marked-session bar moves keyboard focus to the marked count ("N marked"),
  whereas activating it from the combined marked menu opened with Shift+F10 closes the menu and returns focus to
  whatever opened the menu (usually a session row). Should Farhelm change either destination, clarify the written rule
  now, or leave it as landed?
- **Q2 (Anything else):** Does anything else from this marked Restart/Replace change need attention?

## As the user

- **Q1:** I mark several ended sessions with the keyboard, keep focus on one of their rows, press Shift+F10, and choose
  Restart/Replace. The menu closes and I am right back on that session row so I can keep moving down the list, open a
  session, or press Escape to clear marks. If I instead tabbed up to the Restart/Replace button on the marked bar and
  pressed Enter, that button immediately becomes disabled and disappears once a session starts running, so moving focus
  to the marked count keeps my keyboard place nearby.
- **Q2:** Both the marked bar and the combined right-click menu now grey out Restart/Replace with a clear explanation
  while all eligible marked sessions are already starting, update an open menu in place, re-enable if one fails or I
  mark another free session, and no longer show a Claude resume warning for an already-starting Claude session.

## Decision

- **Q1 — Confident:** Leave as landed, with no follow-up; keep starting from the Shift+F10 combined menu returning focus
  to its opener and starting from the marked bar moving focus to the marked count (narrowing the written rule wording
  only when that rule is next edited).
  - _Limits:_ If a Replace that runs without a confirmation dialog removes the row that opened the Shift+F10 menu, focus
    falls back to the main view rather than choosing a neighboring row. This is avoidable (by picking an adjacent row)
    and small because the original row is gone, the marked bar itself disappears once the batch finishes, and returning
    to the main view is predictable. Making Shift+F10 jump to the marked count was turned down because it pulls keyboard
    users away from the row they were working on, and opening a standalone PR solely to narrow the rule wording was
    turned down as unnecessary churn.
- **Q2 — Confident:** Nothing else needs to happen; leave the rest as landed.
  - _Limits:_ None beyond Q1 (if a marked session becomes running, Restart/Replace still hides when running and ended
    sessions are marked together, which is separate).

## Why

- **Q1 (Q4 in the shared brief):** Returning focus to the menu's opener matches every other unasked action in the
  combined marked menu (`R-DK175`) and keeps keyboard users on their row, whereas `bulk_start` hands focus to
  `count_focus` only when the bar's `START_ID` button held focus because that button disables and vanishes. Narrowing
  `R-E517W` to say "from the marked bar" can wait until nearby work touches that rule, with this record documenting the
  intent.
- **Q2 (Q5 in the shared brief):** Commit `fcc13f0ae` (#7529) reuses `StartTarget::already_starting` and
  `DrawnStart::unavailable` across both surfaces without adding state, excludes already-starting rows from
  `resumes_claude`, preserves held-click and pre-redraw guards, and passes all 126 targeted session-list tests plus
  wording review.

## Where the members differed

- **Q1 (Q4 in the shared brief):** All three members agreed on the product behavior from Round 1. In Round 1, A and C
  chose Option A (leave as landed), while B chose Option B solely to make a small direct spec clarification to `R-E517W`
  and add a regression test. In Round 2, B moved to Option A after weighing that the menu restoration path is already
  consistent across other actions and that the wording clarification can wait for nearby work. The best argument against
  leaving the rule untouched is that another automated review could flag `R-E517W`'s broader wording again before it is
  narrowed.
- **Q2 (Q5 in the shared brief):** All three members agreed unanimously and confidently from Round 1.

## Members' answers

### Q4: A, first answer

#### As the user

After a reboot I mark several ended sessions. With the keyboard on one of their rows, I press Shift+F10 and choose
Restart/Replace. The menu closes and I'm back on that row, watching it restart. That's what I'd expect, and it's useful
because I can carry on through the list from there. Being moved to the "3 marked" label at the top would be odd, since I
can't do anything on it.

#### Decision

Leave it. Starting from the menu returns me to where I was. Starting from the bar moves me to the marked count.

#### Why

The difference has a reason. The bar's button disappears once a restarted session is running, so focus must go somewhere
before that happens. The menu's opener is usually a row, which stays after a restart. Sending focus to the count would
be worse, because the bar also goes away when the batch finishes and focus would move again.

If focus was on the bar's own Restart/Replace button when the menu opened, the code still moves it to the count, so that
case is covered.

The written rule says any keyboard press that asks nothing moves to the count, which is broader than the behavior.
Adding "from the marked bar" would be a sensible correction the next time someone edits that rule. It doesn't need its
own work.

#### What the user would still run into

Focus lands in different places from the bar and the menu. If the row I came from is replaced without a question, it
disappears and focus moves to a default place such as the terminal. Going to the count wouldn't avoid that for long,
because the bar goes too. Nothing fundamental requires the difference, but a typical user wouldn't be bothered by it.

#### Doubts

Until the rule's wording is narrowed, another review may raise this again.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I mark several ended sessions, press Shift+F10 on one of their rows and choose Restart/Replace. I return to that row and
carry on down the list. If I press the button in the bar above the list instead, I land on the marked count, because
that button is about to disappear. Both make sense where they happen.

#### Decision

Leave it. The menu returns me to where I was, and the bar moves me to the marked count. No separate change is needed.

#### Why

We all agree on the behavior, so a change now would give the user nothing. What remains is one sentence in the written
rules that says "a keyboard press" where it means a press on the bar. Whoever next edits that rule should narrow it.
This decision can answer any review that raises the question before then.

A new test isn't needed for its own sake either. The menu already closes and returns focus through the same path as its
other actions, and the start code moves focus only when the bar's own button holds it.

#### What the user would still run into

If the row I came from is replaced without a question, it disappears and focus moves to a default place such as the
terminal. Nothing fundamental requires that. Avoiding it would mean choosing another row to focus, and that row would be
different work. A typical user wouldn't be bothered.

#### Doubts

Someone could follow the broad wording literally and "fix" the menu to jump to the count, which would be worse. If the
maintainer wants the sentence corrected now, it's harmless.

#### What changed

I didn't change my mind. Member B's best argument is that the wording will keep drawing review comments. That's a real
but small cost, and recording this decision covers most of it. Member C's point that other actions in the same menu also
return to the opener strengthens the case for the current behavior.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I’m working down the session list with the keyboard. I mark several ended sessions, open the menu beside the last one
with Shift+F10 and choose Restart/Replace. I expect to continue from that row.

If I instead tabbed to the Restart/Replace button above the list, I’d appreciate focus staying nearby when that button
disappears. Jumping from a row to the top of a long list would interrupt what I was doing.

#### Decision

Keep the current focus destinations and make a small direct clarification to the written rules. An immediate start from
Shift+F10 should return focus to the opener, while an immediate start from the focused bar button should move it to the
marked count. Confirming a dialog should still move focus to the count.

#### Why

The count solves a specific problem on the bar. Restart/Replace disappears as soon as a marked session is listed as
running. The row that opened a menu usually remains useful.

The menu already restores focus before dispatch. `bulk_start` moves focus only when the bar button itself holds it. That
distinction serves keyboard users, but the broad wording of R-E517W obscures it. Narrow that wording and add a focused
regression test alongside the existing Shift+F10 coverage.

#### What the user would still run into

If the opener disappears through replacement, focus may return to the main view. Keeping a nearby row focused would
require choosing a substitute. That seems a small benefit given that the original row is gone and another row represents
different work.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I mark several ended sessions with the keyboard and open their combined menu from the last row. After starting them, I
want to continue working from that row.

If I started them from the bar instead, the marked count is a sensible place for focus to rest while the button I just
used becomes unavailable and disappears.

#### Decision

Leave the behavior as landed. Clarify the written rule the next time it is edited, without scheduling a separate change.

#### Why

The two starting points serve different keyboard workflows. Returning to the menu’s opener preserves my place in the
list. Moving to the count from the bar prevents focus from disappearing with the button.

The broader wording of R-E517W should eventually specify that the immediate handoff applies when the bar’s
Restart/Replace button holds focus. The existing menu restoration rule and implementation already give the preferred
behavior. A separate PR and regression test solely to resolve this wording ambiguity offer little immediate benefit.

#### What the user would still run into

If a replacement removes the original row, focus can fall back to the main view. Choosing a neighboring row instead
would require an additional focus policy and could leave the keyboard on an unrelated session. This seems a small
inconvenience, and the count itself may disappear when the batch finishes.

#### Doubts

Another review might flag the same ambiguity before the wording is clarified.

#### What changed

A’s observation that the marked count can itself disappear strengthens the case for preserving the row. C’s comparison
with other menu actions also makes the existing behavior easier to understand. I now think the documentation correction
can wait for nearby work.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I am navigating the session list with the keyboard. I mark several ended sessions, keep focus on one of those marked
rows, press Shift+F10 to open the combined marked menu, and choose **Restart/Replace** when no confirmation dialog is
needed. The menu closes. I expect my focus to return right to the session row I opened the menu from so I can keep
moving through the list, open a session, or press Escape to clear marks. By contrast, if I tabbed up to the
**Restart/Replace** button on the marked-session bar and pressed Enter, that button immediately becomes disabled (and
disappears once a session starts running), so moving focus to the `"N marked"` label keeps me in the bar instead of
leaving focus nowhere.

#### Decision

Leave as landed — keep closing the Shift+F10 combined menu returning focus to the control that opened it, and keep the
marked bar's Restart/Replace button moving focus to the marked count, with no follow-up.

#### Why

Returning focus to the menu's opener is better for keyboard users and consistent with the rest of the combined marked
menu. When Shift+F10 opens the menu from a marked session row, that row stays visible and interactive after restarting
(ended sessions only appear under the All filter), so staying on the row lets the user continue navigating instead of
jumping away to a non-tab-stop `"N marked"` label (`COUNT_ID`). Every other unasked action in the Shift+F10 combined
menu—Resume (`bulk_environment.rs` checks `environment_focused`), unasked Stop/Delete (`bulk_lifecycle`), and metadata
actions (`marking.rs`)—already leaves focus on the menu's opener (`R-DK175`), and right-clicking a marked row from a
terminal also relies on `close_marked_menu` returning focus to the terminal. Only the bar's own `START_ID` button needs
the handoff to `count_focus` because that button itself disables and vanishes. Clarifying `R-E517W`'s phrasing to
explicitly say "on the bar" does not warrant a standalone change.

#### What the user would still run into

None. Returning focus to the row that opened the Shift+F10 menu is the expected behavior when no dialog was needed (and
if a confirmation dialog _is_ shown and confirmed, moving focus to the marked count matches every other confirmed bulk
dialog).

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q4: C, final answer

#### As the user

I am working through the session list with the keyboard. I mark several ended sessions, keep focus on a marked row,
press Shift+F10, and choose **Restart/Replace** when no confirmation dialog is needed. The menu closes and focus returns
to that session row so I can keep moving through the list, open a session, or clear marks. If I instead tabbed to the
**Restart/Replace** button on the marked bar and pressed Enter, focus moves to the `"N marked"` count because that bar
button immediately disables and soon disappears.

#### Decision

Leave as landed with no follow-up — keep starting from the Shift+F10 combined menu returning focus to its opener, and
keep starting from the marked bar moving focus to the marked count.

#### Why

All three members agree the current product behavior is right. Returning focus to the row on Shift+F10 lets keyboard
users stay in the list and matches every other unasked action in the combined marked menu (`R-DK175`), while the marked
bar's `START_ID` button moves focus to `count_focus` only because that button itself disables and vanishes.

Opening a standalone PR purely to narrow `R-E517W` by adding "from the marked bar" and adding a regression test changes
nothing for users. Under Principles 8 and 18, general spec summaries don't need dedicated cleanup PRs for every
exception; this council decision already records the intent, and whoever next edits `R-E517W` or the marked menu can
tighten the wording in passing.

#### What the user would still run into

If an unasked Replace removes the row that opened the Shift+F10 menu (for instance with confirmations skipped), focus
falls back to the main view instead of staying on a neighboring row. Nothing fundamental requires that—Farhelm could
pick an adjacent row—so it is avoidable, but small because moving to `"N marked"` would also drop focus once the batch
clears the bar, and returning to the terminal is predictable when the row is gone.

#### Doubts

None.

#### What changed

Nothing changed my mind on Option A (though I updated `Limits` from `none` to `small` to account for the unasked-Replace
row-disappearance case Members A and B noted). Member B's best argument—that narrowing `R-E517W` now prevents another
review from flagging it—isn't strong enough to justify a dedicated PR with zero user-visible change when the decision is
already recorded and the wording can be tightened the next time that rule is touched.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I mark several ended sessions and press Restart/Replace. While they're all restarting or waiting, the button is dimmed
and says why, in both the bar and the right-click menu. If one fails, or I mark another session that can start, it works
again. That answers the question I'd have had when a second press did nothing.

#### Decision

Nothing else needs to happen.

#### Why

The bar and the menu use the same check and the same explanation, so they can't disagree. The explanation stays accurate
when some marked sessions can't start for other reasons, because it speaks only about "the marked sessions that can
start". If some are free and some are already starting, a press starts only the free ones. It also no longer shows a
Claude resume warning for a session that was already starting.

Tests cover queued restarts and replacements, mixed selections, re-enabling after a refusal in both places, and a second
press before the screen updates. The rules and release note were updated, and the to-do entry was removed.

#### What the user would still run into

None beyond the focus difference in Q4.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q5: B, first answer

#### As the user

After rebooting a host, I mark several ended sessions and start them together. I want to know whether Farhelm accepted
the request, especially while some sessions are waiting their turn.

If one fails or I mark another eligible session, I want to start it without disturbing the others. I also want the menu
I already have open to show what I can do now.

#### Decision

Leave the rest of the change as landed. No additional follow-up is needed.

#### Why

The marked bar and combined menu use the same availability decision and explanation. Both distinguish sessions already
starting from sessions that are unavailable for other reasons. A newly eligible session enables another press, and the
existing dispatch checks prevent that press from duplicating earlier work.

Removing the Claude resume warning when the only affected Claude session is already starting is also appropriate. The
warning should explain the consequences of the action currently available.

The added tests cover queued restarts and replacements, mixed unavailable sessions, refusal followed by re-enablement in
an open menu, and a second click before redraw. The implementation retains the existing confirmation and held-click
safeguards.

#### What the user would still run into

If a marked session becomes running, Restart/Replace can disappear altogether. That is the existing rule for a selection
containing a running session. The user can unmark that session to act on the others. Allowing partial starts in that
situation would change which sessions a bulk action targets and deserves a separate product decision if users find it
troublesome.

#### Doubts

None about the landed availability change.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

After pressing **Restart/Replace** for marked sessions, both the marked-session bar and the combined right-click /
Shift+F10 menu immediately disable **Restart/Replace** and explain that the sessions that can start are already
restarting, being replaced, or waiting their turn—even if other marked sessions are unavailable for unrelated reasons
like a suspended host or retired container. An open combined menu updates in place, the control re-enables as soon as a
start fails or I mark another free session, and an already-starting Claude session no longer triggers a Claude resume
warning when a second press only restarts another free session.

#### Decision

Nothing else needs to happen — leave the rest of `disable-starting-marked-restart` as landed.

#### Why

Commit `fcc13f0ae` is minimal, reuses `StartTarget::already_starting` and `DrawnStart::unavailable` across both surfaces
without adding new state, keeps host-change wait precedence and the held-click guard (`start_frame`) intact, preserves
the pre-redraw live silent-skip guard in `bulk_start`, and excludes already-starting rows from `resumes_claude`
(matching `discards_work`). `CONTRACT/session-list.md`, `TODO.md`, `releasing/changelog.d/marked-start.md`,
`spec-lore/HISTORY.md`, and the 126 targeted session-list tests (including live open-menu updates, queued replacements,
mixed unavailable rows, and pre-redraw double presses) are all in order, and the new wording passed user-facing text
review.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none
