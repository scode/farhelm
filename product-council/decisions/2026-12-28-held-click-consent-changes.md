# Should releasing a held click be ignored when Restart, Replace, Stop, or Save again changes?

- Outcome: confident
- Reserved: yes, releasing a held click can stop live work, delete a reopenable conversation, close a shell tab, or
  overwrite a saved custom agent without fresh consent
- Asked by: triage of trailing-click-begun-restart-authorize-stop.md, trailing-replace-accept-held-click-began.md,
  trailing-held-stop-acquire-consent-close.md, trailing-held-save-again-overwrite-newly.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

A mouse click has two halves: the button goes down, then comes back up a moment later (or longer if you pause
mid-click). In four places where a button acts immediately without another confirmation dialog, what the button does or
warns about can change while the mouse button is still held down:

- In "Restart with…", you press down on Restart for an idle or waiting session; before you let go, the agent starts
  background work, changing the button to "Stop and restart" with a warning that live work will be stopped.
- In "Replace with…", you press down on Replace for an ended session with no warning; before you let go, Restart becomes
  available, the session starts running, or a terminal tab appears, adding a warning that replacing will drop the link
  to reopen that conversation or end live work.
- In the session header (with "Skip session confirmations" turned on), you press down on Stop while no terminal tabs are
  listed; before you let go, a late terminal tab appears in the tab strip.
- In Settings under Custom agents, you press down on "Save again" to restore a deleted custom agent; before you let go,
  another client registers a different custom agent under the same ID, changing the button to Save.

Today, in all four places, releasing the mouse button acts on the button's new meaning instead of ignoring the click
(unlike confirmation dialogs and regular Settings pages, which already ignore a click held across a change).

The choices were:

- ignore held clicks across changes in all four places;
- fix only the launcher and session-header buttons, leaving Custom agents alone;
- accept release-time clicks on these buttons in Farhelm's written rules;
- do nothing.

## As the user

I click Restart on an idle session. In the tenth of a second before I let go of the mouse button, the agent starts
working and the button changes to "Stop and restart". I never read the new warning, yet releasing the click stops live
work I did not mean to interrupt. Or I click Stop with confirmations off right as a delayed terminal tab appears, and
letting go closes the new shell. I expect a click to act on what was on screen when I pressed down, or to do nothing so
I can read the change and click again.

## Decision

Ignore a mouse click in all four places whenever the button's warning, target, or consequence changed after the mouse
button went down. The user sees the updated button and can click again with a fresh press.

What remains: a click caught mid-press by a state change—or a click where someone deliberately holds the mouse button
down while watching the state update—is ignored and has to be repeated. This limit is necessary (not avoidable) because
Farhelm cannot tell a deliberate wait from an ordinary click caught mid-press. It is small, and unrelated screen updates
that do not change what the button does leave the click alone.

Leaving Custom agents out was turned down because it uses the same existing check as the other three places and saves
almost nothing while leaving an inconsistent gap beside other Settings pages. Accepting release-time clicks in Farhelm's
written rules was turned down because a click begun before a warning appeared should not count as agreeing to that
warning.

## Why

An ordinary click lasts around a tenth of a second, so users do not have to hold the button down deliberately to hit
this. Repeating an ignored click costs almost nothing, whereas acting on an unseen warning stops live work, drops a
reopenable conversation, closes a shell tab, or silently overwrites a saved custom agent. The maintainer already ruled
on 2026-12-23 (`2026-12-23-switch-changes-while-pressed.md`) that users should not have to watch for mid-click races
unless the fix is exceedingly complex, and on 2026-12-24 (`2026-12-24-stray-clicks-and-keys.md`) to ignore stray input
everywhere unless consequences are tiny and complexity is high.

The change is small (roughly 60 to 120 lines with tests) and reuses existing machinery. Regular Settings pages
(`settings/editing.rs`) and approval cards already require `shown_before_press(cx)`, while these four sites
(`launcher/view.rs`, `session_pane/header.rs`, and `settings/custom_agents.rs`) already capture `ActionFrame` snapshots
and call `.shown()` instead. In `launcher/view.rs`, `source` consent must be checked separately from button `available`
state, because mouse-down can itself commit a typed model name and enable Launch; gating availability on
`shown_before_press` would break ordinary first clicks after typing a model.

## Where the members differed

All three chose Option A confidently in the first round, so there was no debate. Members A and B noted that the Custom
agents case is the least likely in ordinary use (since the helm serves one desktop UI at a time), which is the best
argument for leaving that fourth case out, but all three agreed the shared one-line check is too cheap to keep an
inconsistent exception.

## Members' answers

### A, first answer

#### As the user

I press Stop or Restart on a session, and in the tenth of a second before the button comes up, a warning appears or the
label changes. I would almost never see this. If I did, I would have agreed to something I never read: a working agent
stopped, a conversation I could have reopened deleted, or a shell closed. I'd want that click to do nothing.

#### Decision

In all four places, ignore a click if the button's meaning or its warning changed while the mouse button was down. The
user sees the new state and can click again.

#### Why

The maintainer settled this on 2026-12-23: users shouldn't have to watch for this kind of race, and only exceeding
complexity would excuse leaving it. This isn't complex. The same Launch button already applies this check to its other
warnings, and only the check on the old session was left looser. Settings pages have it too.

Save again is the least harmful case, but it is the same one-word change. Leaving it out would create an exception for
no benefit.

In the launcher, pressing the mouse button can itself apply a typed model name and make the button available. The
warning must therefore be checked separately from availability, or ordinary first clicks would be lost.

#### What the user would still run into

A click is occasionally ignored because the agent finished or started work during it, and has to be repeated. This is
necessary: Farhelm can't tell which state the user meant. The header already disregards changes that don't affect what
the button does.

#### Doubts

If the launcher check isn't separated from availability, normal clicks after typing a model would fail. That needs a
test.

Option: A Confidence: confident Limits: necessary

### B, first answer

#### As the user

I click Restart because the agent is idle. Between pressing the mouse button and releasing it, the agent starts working
and the button changes to Stop and restart. I probably won't even see the change before I've clicked it.

I'd be equally surprised if clicking to restore a deleted custom agent overwrote a different one. I expect the click to
do what I aimed at, or nothing if that choice has gone away.

#### Decision

Ignore the click in all four cases. Require a fresh press after the target, warning or consequence changes.

#### Why

An ordinary click is enough to encounter this. Deliberately holding the button down isn't necessary. The cost of missing
one click is negligible beside losing work or overwriting a saved command.

Farhelm already distinguishes an action shown before a press from one shown only before release. Use that distinction
consistently. In the launcher, keep the warning separate from whether the button is enabled, since clicking can itself
finish entering a model and enable the action.

The custom agent example is less convincing in ordinary use because the helm accepts one desktop UI at a time. But the
editor does handle registrations disappearing and returning, and protecting that transition uses the same existing
mechanism.

#### What the user would still run into

They'll occasionally have to click again. Fresh consent requires another deliberate action when the consequences have
changed. Unrelated screen updates should leave the click alone.

#### Doubts

I couldn't establish an ordinary route for a second writer to recreate the custom agent during that click. The safeguard
is simple enough to include anyway.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

I click **Restart**, **Replace**, **Stop**, or **Save again** based on what is on screen. Between pressing the mouse
button down and letting go a tenth of a second later—or while pausing briefly mid-click—the state updates: the agent
starts working, a terminal tab appears, Restart becomes available, or another client saves a different custom agent
under the same ID. Letting go of a click I started before the warning existed stops live work, closes a shell tab, drops
a Restart link, or silently overwrites someone else's custom agent. I expect releasing that click to do nothing so I can
read the updated button and click again.

#### Decision

Ignore a mouse click in all four places whenever the button's warning or meaning changed after the mouse button went
down, requiring a fresh click on the updated button.

#### Why

Clicks must act on what was on screen when the user decided to click. The maintainer has already ruled that users should
not have to watch for mid-click races unless the fix is exceedingly complex.

Here the fix is small (~60–120 lines total) and reuses existing machinery. Regular Settings pages and approval cards
already call `shown_before_press(cx)`, while these four sites already capture `ActionFrame` snapshots and simply call
`.shown()` instead. In `launcher/view.rs`, separating `available` from `source` consent lets model-field commits on
mouse-down keep working while guarding the warning. Dropping Custom agents (Option B) saves only ~15–30 lines while
leaving an inconsistent gap beside `settings/editing.rs`.

#### What the user would still run into

If you intentionally hold the mouse button down while watching a state change and expect letting go to act on the new
button, you must click once more. This is necessary because Farhelm cannot distinguish deliberate waiting from a click
caught mid-press.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary
