# What should a held click be allowed to stop?

- Outcome: tentative
- Reserved: yes, ending work without a fresh click
- Asked by: landed-plan review of held-click-consent-changes
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should a change during a click on marked sessions require another press? What about a single Replace when a message
finishes saving during the click?

## As the user

I hold Stop on marked sessions. A terminal opens in one. Releasing can end that terminal too. Separately, I hold Replace
with routine confirmations off. Saving finishes, so releasing can end the session without the question I would have seen
earlier.

## Decision

Marked sessions (confident). Change — The marked bar and menu can act on changes during a click. Require a fresh click
if the action, targets, availability or consequences change, including the first terminal opening. Cover Stop, Delete,
Restart/Replace and environment actions. Even a changed title may cost a click. Address the queued Stop finding here.

Single Replace (tentative). Leave as landed — no follow-up. With routine confirmations skipped, a queued message
finishing its save while you hold Replace can remove the last reason to ask. Releasing may end active work immediately.
Leave the existing finding in triage. After agreeing to close open tabs, another tab can still close too.

## Why

An extra terminal increases what Stop ends. A completed save reduces what Replace puts at risk. Comparing what was shown
at press time is already possible for the marked controls.

## Where the members differed

All backed the marked-session guard. B favored a fresh press whenever a question would disappear. C joined B then
returned to A’s view because a newly saved message no longer needs protection.

## Members' answers

### Q3: A, first answer

#### As the user

I've marked several sessions, turned confirmations off, and press Stop. While my finger is down, a terminal I just
opened in one of them appears. I let go and it closes too. That would be rare, since a click is brief. But the same Stop
button on a single session now protects me, and I couldn't guess why marking two sessions changes that.

#### Decision

Ignore a click on the marked-session buttons if the action, its targets or its consequences changed while the button was
held. The user clicks again on what is now shown.

#### Why

The maintainer already chose this for Restart, Replace, Stop and Save again. On stray clicks generally, they wrote that
fixing is correct in principle unless the consequences are tiny and the fix is very complex. Here the fix is simple. The
marked bar and its menu already record what was shown, and the stricter check used for single sessions already exists.
It means switching a handful of buttons to that check, plus tests, with no new state.

Harm is limited today because most changes still lead to a question. The gap is mainly Stop with confirmations off.

This is already in the review queue as `marked-stop-first-tab.md`, for marked Stop and its sibling buttons. Do it there
and remove the entry, not as a new plan.

#### What the user would still run into

- A click is occasionally ignored because one marked session's status changed during it. This isn't fundamental.
  Comparing only consequences would avoid it, but one extra click is minor.
- If a session already showed an open tab, another that opens mid-click still closes. The maintainer accepted that rule.

#### Doubts

With many busy agents marked, ignored clicks could become noticeable. If so, narrow the comparison.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I mark several sessions and press Stop. A terminal I asked to open earlier finally appears in one of them while my mouse
button is down. I release, and Farhelm closes that terminal too.

I turned off confirmation questions to speed up actions I choose. I didn't expect that to extend my click to a terminal
that wasn't there when I pressed.

#### Decision

Ignore a held click when the marked action, its targets, availability or what it can stop or delete changes. Apply this
to both the marked bar and its menu, including actions on the sessions' environments.

#### Why

An update appearing just before release gives me no meaningful opportunity to reconsider. The same Stop already protects
the first terminal when invoked on an individual session.

The marked controls already capture their targets, warnings and availability. They check whether those were displayed by
release, and can use the existing check for display before the press instead. The later session-list changes didn't
close this gap. The first-terminal case is now also recorded in the feedback queue.

Both Delete all controls in Trash already follow the stronger rule. There's little reason for marked sessions to behave
differently.

#### What the user would still run into

A change affecting just one marked session can require repeating the whole click. Even a harmless title change may do it
because the confirmation includes titles. Comparing only consequential changes would require more detailed comparisons
for each action.

Once I've agreed to close a session's open terminals, another terminal can still join them before the operation
finishes. That existing choice remains reasonable.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I have Skip session confirmations turned on, mark several sessions in the sidebar, and press the mouse button down on
Stop, Delete, Restart/Replace, or an environment action in the marked bar or context menu. Before I release, one of
those sessions opens a terminal tab, starts working, or changes state, or a disabled bulk button becomes available. For
a single session—and for Delete all in Trash—Farhelm ignores that release and makes me click again. For a bulk action
hitting multiple sessions at once, acting on the changed state without a fresh click is even riskier and inconsistent.

#### Decision

Ignore a held click on any bulk lifecycle or environment button for marked sessions if its action, targets, or
availability changed after mouse-down, requiring a fresh click once the new state is on screen.

#### Why

Bulk actions carry a larger blast radius than single-session actions, and a user should not have to watch for mid-click
changes when the fix is tiny.

In `session_list/marking.rs`, all six destructive marked-bar and marked-menu handlers (`Stop`, `Delete`,
`Restart/Replace`, and `EnvControl` for `Stop and suspend`, `Suspend`, and `Resume`) already capture their full targets,
guards, exclusions, confirmation flags, and availability in `ActionFrame` (`DrawnAction`, `DrawnStart`,
`DrawnEnvAction`), and none of those types include noisy fields like activity timestamps. Switching their `.shown()`
calls to `.shown_before_press(cx)`—the exact helper single-session controls and Trash Delete all already use—is about
five lines plus focused tests, while preserving keyboard Enter and Space activation.

#### What the user would still run into

- If a marked session's status, tabs, or eligibility changes mid-click, you must click once more after seeing the
  updated state. That is fundamental to refusing to act on a state that changed after mouse-down.
- If a marked session changes a non-safety detail such as its title mid-click, that also drops the click and costs one
  extra click. Comparing only safety-relevant fields would avoid it, so it is avoidable and small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I hold Restart on an idle agent, it starts working, and I let go. Nothing happens, the button now says Stop and restart,
and I decide again. That is what I'd want. Typing a model name and clicking Restart still takes one click, and keyboard
use is unchanged.

#### Decision

No other work beyond the marked-session change in Q3. The single-session protection does what was asked.

#### Why

All four reported cases landed, along with the matching buttons in the header, menus and recovery cards. Both Delete all
buttons in Trash now have the same protection.

The remaining Hosts buttons are already in the review queue, according to the landing report, so they'll get their own
decision. Opening another follow-up here would duplicate that.

#### What the user would still run into

- An unrelated change to the session, such as another launch finishing, can make a held click do nothing. It costs one
  more click. Avoiding it would need a separate check for every button, which isn't worth it.
- Some Hosts buttons still act on a change that appears mid-click. For example, Remove can skip its question if an
  earlier "don't ask again" is saved during the click. This isn't fundamental. The stricter check would remove it, but
  it needs a coincidence within one click.
- A second tab opening while Replace is held closes with the first. The question already covered closing tabs.

#### Doubts

I relied on the landing report for the Hosts entries being queued and didn't confirm each one.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I've turned confirmations off, sent a message to a working agent, and pressed Replace. The message finishes saving
before I let go, and the session is replaced. I pressed Replace and got Replace. If Farhelm ignored my click instead,
I'd see the same button and the same queue, and wonder whether it was broken.

#### Decision

Don't act on the queued finding in this review. If the only reason to ask goes away during the click, Replace may go
ahead.

#### Why

In the other held-click cases, a second click is useful because something on screen changed and the user can read it.
Here all three of us agree that nothing visible changes. A second click would replace the session with no question and
no new information. It adds a step without adding consent.

B and C say the working agent still deserves protection. But skipping confirmations already lets Replace end a working
agent with no open tabs. The question existed only because an unconfirmed message might be lost, and that is no longer
true.

If the maintainer does want the press-time question honored, Farhelm should show that question on release, not drop the
click.

#### What the user would still run into

- Rarely, Replace proceeds where a slightly faster click would have asked. Remembering at the press that a question was
  due would remove this. It is a modest change, but a typical user wouldn't notice the difference.
- The limits already covered remain: an occasional extra click after an unrelated session change, some Hosts buttons
  still using the older check, and a second tab closing with the first.

#### Doubts

The written rule says a skipped confirmation relies on what the screen showed at the press. Read strictly, that supports
B and C. The maintainer may prefer the rule without exceptions.

#### What changed

My decision didn't, but my confidence did. The strongest argument against me is consistency with the written rule, and
two members find it persuasive. What keeps me here is that their remedy shows the user nothing new.

Option: A Confidence: unsure Limits: small

### Q4: B, first answer

#### As the user

I queue a follow-up message to a working agent, then press Replace while Farhelm is still saving the message. I've
turned off ordinary confirmations, but I expect Farhelm to ask before replacing a session with text it might otherwise
lose.

The message finishes saving while I hold the button. Releasing immediately replaces the session and ends the work. The
queued message can look exactly the same throughout.

#### Decision

Require a fresh click if saving a message removes the reason that Replace would have asked for confirmation. Apply this
to the session header, row menu and recovery card.

#### Why

This is another way a held click can acquire permission to do more. The message has become safe, but the original
working session can now be ended without the question the initial press would have produced.

The single-session controls already check their displayed session information against the start of the press. Plain
Replace still decides whether local text requires a question at activation. The existing queue tests establish that this
can change independently of the displayed session.

Include that decision in the existing comparison and retain the final check for newly endangered text. This is a modest
correction, already represented in the feedback queue.

#### What the user would still run into

Occasionally a completed save would cost another click. Removing that would mean allowing the question to disappear
during the press.

I'd leave the occasional rejected click after an unrelated availability change alone. Separating every button's
dependencies costs more than that inconvenience warrants. I'd also retain the existing agreement to close all open tabs
once tab loss has been disclosed.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I've turned off routine confirmations. I queue a follow-up message to a working agent and press Replace while Farhelm is
saving it. The save finishes before I release. The button and queue look exactly the same, but Replace now proceeds
immediately.

I probably wouldn't notice the change in behavior unless I was counting on the extra question. If I was, I'd have lost
the opportunity to reconsider ending the session.

#### Decision

Require a fresh click when a message finishing its save removes the last reason plain Replace would have asked for
confirmation. Address the existing queued finding alongside the other held-click corrections.

#### Why

A is right that saving the message reduces risk and that Skip already permits replacing a working agent. This is a
weaker case than a new terminal appearing during Stop.

What tips it for me is the modest cost of keeping one consistent rule. If the press would have opened a question, a
background update shouldn't turn its release into immediate execution. The single-session controls already compare the
information governing the action. Include the need for a question and retain the live check for newly endangered text.

#### What the user would still run into

A save finishing during Replace can cost another click. Accepting the newly available immediate action would avoid that
inconvenience.

Unrelated session updates can also cancel clicks. More selective comparisons would reduce those interruptions. I'd
retain the existing agreement to close additional terminals after terminal loss has already been disclosed.

#### Doubts

The button doesn't promise a question, and the user explicitly chose to skip routine confirmations. I could reasonably
accept leaving this case alone.

#### What changed

A's argument lowers my confidence. The message is safer by release, and the action itself hasn't changed. I still favor
the inexpensive correction, but this is a genuine judgment call.

Option: B Confidence: unsure Limits: small

### Q4: C, first answer

#### As the user

I use single-session buttons and menus, recovery cards, Restart with…, Replace with…, and Custom agents settings. If
what a button will stop, delete, or overwrite changes while I hold the mouse button down—or if a refused Restart or
Replace becomes available mid-click—releasing does nothing and I click again after seeing the new state. Typing a model
name and clicking Restart or Replace directly still works in one click.

#### Decision

No other work beyond Q3 and the Hosts items already tracked in the review feedback queue.

#### Why

PRs 7260–7263 cover all four triaged surfaces plus full single-session parity across header, caret menus, row menus,
recovery cards, and unavailable cards, and both Trash Delete all buttons were already updated separately.

Checking the remaining `shown()` call sites shows nothing else that puts user work or consent at risk: single-entry
Delete in Trash only opens a confirmation question rather than deleting directly, and Settings Export is a
non-destructive save whose checkboxes only change on user input. Leaving the second-tab Replace case alone matches the
2026-12-28 late-changes decision that accepting open-tab loss covers another tab on that same session.

#### What the user would still run into

- In Replace with…, if a second terminal tab opens while you hold Replace after it already warned that open tabs will
  close, releasing closes both tabs. Checking exact tab counts would avoid it; it is avoidable and small, and matches
  our existing late-changes rule.
- On single-session header and menu buttons, an unrelated update on that session mid-hold can cancel the click and cost
  one extra click. Per-button snapshots would avoid it; avoidable and small.
- Settings Export still uses the older check on its checkboxes, which only change by user action and never discard data
  (avoidable and small).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I have Skip session confirmations turned on—meaning I've already asked Farhelm to let Replace end a working session
without asking when there are no open tabs. I queue a follow-up message to a working agent and click Replace. While my
mouse button is down, the queued message finishes saving, so nothing I typed is at risk of being lost anymore. The
button said Replace the whole time and never told me a confirmation was coming; letting go replaces the session, which
is what I clicked to do.

#### Decision

No other work beyond Q3; single-session Replace may proceed without asking when the only reason it would have asked—an
unsaved queued message—finishes saving before release.

#### Why

This is fundamentally different from the held-click hazards PRs 7260–7263 fixed (and Q3's marked sessions). In every one
of those, the action's risk or destructiveness grew worse mid-click (work started, a tab opened, a custom agent returned
and would be overwritten, or a warning appeared). Here, nothing got worse: Skip session confirmations already authorized
replacing a working tabless session, the queued message is safely saved before Replace runs, and the button's label and
disclosed loss never changed.

Meanwhile, the dangerous direction—new unsaved text becoming at risk during the click—is already blocked because
`session_list/replace.rs::begin` checks `drafts::replacement_loss` live at release and forces a confirmation. Expanding
`ActionFrame` across header, row menu, and recovery card just to eat a click whose only risk already cleared isn't
justified; `review_feedback_queue/trailing-skip-single-replace-send-screen.md` should be closed in triage with this
reasoning.

#### What the user would still run into

- In the rare millisecond window where a queued message finishes saving mid-click on Replace with confirmations skipped,
  Replace runs directly instead of asking. Freezing `replacement_loss` in `ActionFrame` would avoid it, but is avoidable
  and small because no unsaved text is lost and Skip already authorized replacing the session.
- A second tab opening while holding Replace with… still closes with the first; an unrelated session update on
  header/menu buttons can cost one extra click; Hosts items remain tracked separately in the queue; and non-destructive
  Settings Export keeps the older check. All are avoidable and small.

#### Doubts

Read literally, `R-CR7XB` ("with consent from the state shown by that render") could be cited for B, though its purpose
is preventing unconsented harm rather than blocking clicks that became safer.

#### What changed

Moved back from Option B to Option A (`confident`, `Limits: small`). Member A's counterargument persuaded me: Skip
confirmations already authorized ending the working session, the only mid-click change is a hidden save succeeding
(making Replace safer, not worse), and the dangerous direction is already vetoed live.

Option: A Confidence: confident Limits: small
