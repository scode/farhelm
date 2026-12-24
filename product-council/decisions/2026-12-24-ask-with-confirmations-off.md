# With confirmations turned off, should Farhelm still ask before the most damaging actions?

- Outcome: confident
- Reserved: yes, it narrows what a setting the maintainer asked for skips
- Asked by: triage of the review feedback queue's highest-priority findings, 2026-12-24
- Commit: c755f4a1f0471669c576790a45e0dabbacaa4531
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

"Skip session confirmations" is off by default. When you turn it on, Stop, Replace and similar actions happen at once.
Delete already asks anyway when a session has open terminal tabs. Four other cases don't ask:

- You mark several finished sessions and press Restart/Replace. Restart continues a session and keeps its terminal tabs.
  Sessions that can't continue are replaced with new ones instead, and a build or server running in their tabs is
  killed.
- A session's agent is gone but a terminal tab still runs. Farhelm covers the session with a card offering to restart or
  replace it. The card hides the tabs, and its Replace kills them.
- On a Mac you type exit in your last terminal tab and press Cmd+W out of habit. The tab is already gone, so Cmd+W
  deletes the whole session and ends its agent.
- In Settings, Delete sits beside Cancel. One wrong click erases a saved token that Farhelm never shows again. This one
  never asks, whatever the setting.

The choices were to keep all four as they are (A), to ask only for Replace with open tabs (B), or to ask in all four
(C).

## As the user

I turned confirmations off because I'm tired of being asked about things I can see. Then I type exit, press Cmd+W, and
my session disappears with its agent still working. Or my build dies because I replaced a finished session, and nothing
on screen mentioned it. I never asked for that.

## Decision

Ask in all four cases.

- **Replace** asks before it closes open terminal tabs, wherever you press it. Replacing several sessions at once asks
  one question for all of them. That also applies with confirmations on, where today sessions with open tabs are left
  out and you have to replace each by itself.
- **Cmd+W** asks before deleting the session when a tab closed a moment ago.
- **Deleting a credential** names it and asks, starting on Cancel.

The help text of "Skip session confirmations" mentions the Replace exception.

What you would still run into:

- If you close a tab and really do want to delete the session next, you confirm once more. If you press Cmd+W by mistake
  some time after the tab closed, the session is still deleted at once. Both are unavoidable, because Farhelm can't know
  which you meant.
- Stop still closes tabs without asking when confirmations are off. Asking there too would avoid it. But Stop's own menu
  line says that it closes the tabs, so few people should be surprised, while Replace doesn't mention them.
- The card still doesn't show the open tabs until you press Replace. It could, but you are now asked before losing them.

## Why

The setting should skip questions about what you can see and meant. In the Replace and Cmd+W cases you either can't see
what will end or were aiming at something else. Restart keeps terminal tabs and Replace destroys them, and in a mixed
batch Farhelm picks which one each session gets. Delete already asks for the same reason. The credential case has
nothing to do with the setting, and deleting a recipe already asks.

It is about 350 lines and reuses existing questions.

## Where the members differed

They agreed from the start. In the debate the chair told them about a decision from 2026-12-12, where extra protection
against a double-tapped Cmd+W was mentioned and not added. None of them thought it settled this, because it was about a
misleading test description and didn't consider a tab that closes by itself. A and C think the maintainer may still
prefer that Cmd+W always acts at once.

A took over B's idea of one question for a whole batch. They differ on how long Cmd+W stays careful: A says until you do
something else, and B and C prefer a short time.

## Members' answers

### A, first answer

#### As the user

I turned confirmations off because I'm tired of being asked about things I can see. I type `exit` in my last shell tab
and press Cmd+W, as I do in any terminal. My whole session disappears, with its agent still working. I never asked for
that. Likewise, I press Replace on a finished session and my dev server dies, though nothing on screen mentioned an open
tab. And in Settings I hit Delete instead of Cancel, and a token is gone that I can't view again.

#### Decision

Ask in all four cases.

- **Replace:** it asks whenever terminal tabs are open, wherever I press it. A bulk Replace asks once for the whole
  batch.
- **Cmd+W:** it asks if the last thing that happened was a tab going away, whether the tab exited or I closed it. Once I
  type or click something else, it acts at once again.
- **Credentials:** deleting one asks the same way deleting a recipe does.

#### Why

The setting should skip questions about what I can see and meant. In the Replace and Cmd+W cases, I either can't see
what I'm ending or was aiming at something else.

The maintainer has already made Delete ask when tabs are open, and extended that to bulk Delete this week. Part of the
reason was that Cmd+W is easily misdirected. Replace ends the same tabs, so it should follow the same rule.

The credential case has nothing to do with the setting. Recipes and custom agents already ask, and a lost token is
harder to recover. About 350 lines is reasonable for this.

#### What the user would still run into

- Stop still closes open tabs without asking when the setting is on. Nothing fundamental requires that, and removing it
  would mean applying the same rule to Stop. But Stop's menu line says it closes terminal tabs, and the maintainer kept
  bulk Stop following the setting, so few people should be surprised.
- With the setting off, bulk Replace skips sessions with open tabs and points to their own Replace, instead of asking
  once. The same bulk question could be used there too. It's a small inconvenience and nothing is lost.

#### Doubts

On 2026-12-12 the maintainer accepted a recommendation that left out an extra pause after Cmd+W closes a tab. That item
was mainly about a misleading test description, and it didn't consider a tab that exits by itself. The maintainer may
still prefer that Cmd+W always acts at once.

Option: C Confidence: confident Limits: small

### A, final answer

#### As the user

I turned confirmations off because I'm tired of being asked about things I can see. Then I type `exit` in my last shell
tab, press Cmd+W out of habit, and my session disappears with its agent still working. Or I replace a few finished
sessions and my dev server dies, though nothing mentioned it. Or I hit Delete instead of Cancel in Settings, and a token
I can't view again is gone.

#### Decision

Ask in all four cases.

- **Replace:** it asks whenever terminal tabs are open, wherever I press it, and says that they will close. A bulk
  Replace asks once and lists the affected sessions. It works the same with the setting off, instead of skipping those
  sessions.
- **Cmd+W:** it asks if a tab has just gone away, whether it exited or I closed it, until I type or click something
  else.
- **Credentials:** deleting one asks by name and starts on Cancel.

The setting's help text should mention the Replace exception.

#### Why

The setting should skip questions about what I can see and meant. The recovery card hides the tabs, and Cmd+W changes
meaning by itself. The maintainer already made Delete ask when tabs are open, and extended that to bulk Delete this
week. Replace ends the same tabs.

The December ruling doesn't change this. It corrected a misleading test description and treated extra protection as
optional. It covered a double-tapped Cmd+W, not a shell that exits. The reason recorded for Delete's rule is that a key
meant for a tab shouldn't end the session, and that applies to both.

Credentials have nothing to do with the setting, and recipes already ask.

#### What the user would still run into

- Closing a tab and then deliberately deleting the session costs one extra Enter. This is necessary, because Farhelm
  can't know which I meant.
- If I type or click first, a mistaken Cmd+W still deletes at once. This is necessary for the same reason.
- Stop still closes tabs without asking when the setting is on. Stop could follow the same rule, but its menu line says
  it closes tabs, so few people would be surprised.

#### Doubts

The maintainer may prefer that Cmd+W always acts at once, at least after a tab I closed myself. Using one bulk question
with the setting off as well goes slightly beyond the estimate.

#### What changed

My choice is the same. The December ruling didn't move me, because it never considered a shell that exits by itself.

B's point about one question for the whole batch did change something. I had accepted that bulk Replace skips these
sessions when the setting is off. That would be backwards: people who want confirmations would get a refusal, while
people who turned them off would get a question.

I kept "until I type or click something else" over a short timer, because a timer would run out if I looked away.

Option: C Confidence: confident Limits: small

### B, first answer

#### As the user

I turned confirmations off because I frequently stop and replace agents. After several agents finish, I mark their
sessions and choose Restart/Replace. I'd expect my build to keep running in its separate terminal tab, just as it does
when I restart an agent individually.

I'd also be surprised if closing a shell just after typing `exit` deleted the entire session. My preference about
session confirmations has nothing to do with deleting saved credentials.

#### Decision

Ask in all four cases. Show which replacements will close tabs in one bulk question, ask before Cmd+W deletes a session
immediately after its shell tab disappears, and confirm credential deletion by name with Cancel selected.

#### Why

Restart preserves tabs. Replace destroys them. In a mixed batch, Farhelm decides which happens to each session. The
recovery card actually hides the tabs at risk. Both are good reasons to extend Delete's existing exception to Replace
everywhere and update the setting's explanation.

Today, with confirmations enabled, bulk Restart/Replace leaves risky replacements for individual handling. One question
covering the batch would preserve the convenience of doing them together.

Cmd+W changes meaning automatically. Protect that transition without making every deliberate session deletion ask again.

An unused credential can still be valuable. Farhelm cannot show it again, and asking before deletion follows the
precedent set by recipes.

#### What the user would still run into

Someone intentionally closing a shell and immediately deleting its session gets one extra question. End that precaution
after a brief interval or deliberate interaction with the newly shown session. Farhelm cannot know which target the user
intended from the shortcut alone.

#### Doubts

The setting explicitly promises quick replacement. I'd preserve that everywhere no terminal tabs are at risk.

Option: C Confidence: confident Limits: necessary

### B, final answer

#### As the user

I type `exit` and press Cmd+W to finish closing a shell. My running agent disappears instead. I would have had to notice
the shell disappearing and change my mind about pressing the shortcut almost instantaneously.

Similarly, restarting several finished agents shouldn't unexpectedly kill builds running in their separate tabs.

#### Decision

Ask in all four cases. Confirm replacements that close tabs wherever they're initiated, once per batch, and confirm
credential deletion by name. Ask before Cmd+W deletes a session immediately after its displayed shell tab disappears,
however it closed.

#### Why

The earlier Cmd+W decision established that the existing behavior matched the rules. It didn't consider the user
pressing the shortcut for the first time just as a shell exits. Presenting the main terminal for one frame gives the
user no meaningful opportunity to reconsider.

Replace deserves the same exception as Delete because both destroy tabs. Restart preserves them, and Farhelm chooses
between those operations in a batch. Use the same bulk question with either setting.

Credential deletion is independent of session preferences. An unused token may still be valuable and impossible to
retrieve.

#### What the user would still run into

An intentional immediate session deletion takes an extra confirmation. A sufficiently late reflex press can still delete
the session. Farhelm cannot distinguish that press from deliberate deletion. Extending the precaution until another
interaction would cover more cases but could produce a surprising question after a long absence.

Stop still closes tabs without asking when skipping is enabled. Its help explicitly describes that consequence.
Extending confirmation to Stop would largely defeat the setting for that action.

#### Doubts

None.

#### What changed

I retain C. The December decision corrected an inaccurate test description. The shell exiting independently makes a
stronger case for protection than the double-tap example considered then.

Option: C Confidence: confident Limits: small

### C, first answer

#### As the user

I turned on "Skip session confirmations" to avoid repetitive prompts while managing sessions, knowing Delete still asks
when terminal tabs are open. If I select finished sessions and click Restart/Replace, or click Replace on a recovery
card that hides open shell tabs completely, I don't expect running dev servers or shells to be killed unasked. On a Mac,
typing `exit` in my last shell tab and pressing Cmd+W out of habit shouldn't wipe out my running agent session. And in
Settings, one slip on Delete right beside Cancel shouldn't erase a saved token that Farhelm can never show me again.

#### Decision

Ask in all four cases. Make Replace (row, header, recovery card, and bulk) ask when terminal tabs are open just as
Delete does, make Cmd+W ask once right after a shown tab vanishes, and make credential Delete ask in place starting on
Cancel. Update the setting's help text to note Replace with open tabs.

#### Why

Turning off confirmations should still honor what the screen showed and protect against killing hidden or unintended
targets. Recovery-card Replace hides the tabs it kills; bulk Restart/Replace acts on finished sessions where live shell
tabs are easy to miss; and a reflex Cmd+W right after a tab exits hits the exact hazard that made Delete always ask
about open tabs (`R-PAD9D`). Credential Delete isn't even controlled by the setting—its sibling editors in Settings
(recipes and custom agents) already confirm in the same footer, and write-only tokens cannot be recovered. All four
changes are modest (~350 lines) and reuse existing prompt patterns.

#### What the user would still run into

- On a Mac with confirmations skipped, an intentional Cmd+W immediately after a tab vanishes gets one extra
  confirmation, while a late reflex after that brief window still deletes unasked (necessary: Farhelm cannot tell a late
  tab-close reflex from an intentional session delete).
- Stop still closes open tabs unasked when confirmations are skipped, since open tabs are Stop's only confirmation and
  its help explicitly says it closes tabs (small).
- The recovery card still hides open tabs until Replace asks; noting open tabs on the card would be clearer, though
  asking prevents silent loss (small).

#### Doubts

Users who turn confirmations off specifically for fast bulk Replace or immediate Mac Cmd+W after `exit` could prefer
Option B, though the extra prompts only appear when tabs are open or just vanished.

Option: C Confidence: confident Limits: small

### C, final answer

#### As the user

I turned on "Skip session confirmations" to avoid repetitive prompts for actions I can see and meant. When I select
finished sessions and click Restart/Replace, I expect separate shell tabs running a dev server or build to stay safe—and
on a recovery card, those tabs aren't even shown. On a Mac, typing `exit` in my last shell tab and pressing Cmd+W out of
habit shouldn't wipe out my running agent session. In Settings, one misclick on Delete beside Cancel shouldn't destroy a
saved token Farhelm can never show again.

#### Decision

Ask in all four cases. Make Replace ask whenever terminal tabs are open (with one bulk question for marked
replacements), make Cmd+W ask once right after a shown tab vanishes (whether it exited or was closed) until a brief
pause or other interaction passes, and make credential Delete ask in place starting on Cancel. Update the setting's help
text.

#### Why

Restart preserves terminal tabs while Replace destroys them, and bulk Restart/Replace chooses between the two per
session; the recovery card hides those tabs outright. Extending Delete's open-tabs rule (`R-PAD9D`) to Replace
everywhere keeps one coherent standard. For Cmd+W, the 2026-12-12 decision (PR #5577) accepted a test-description
cleanup without considering a shell exiting on its own; guarding the brief moment after a tab vanishes stops reflex
Cmd+W from killing a live agent while leaving ordinary session deletes unprompted. Credential Delete isn't a session
confirmation at all and should match recipes and custom agents in Settings.

#### What the user would still run into

- An intentional Cmd+W right after a tab vanishes gets one extra confirmation, and a late reflex after that window still
  deletes unasked (necessary: Farhelm cannot distinguish intent).
- Stop still closes open tabs unasked when confirmations are skipped, since open tabs are Stop's only confirmation and
  its help says so (small).
- The recovery card still hides open tabs until Replace asks (small).

#### Doubts

Since the maintainer declined an extra post-close Cmd+W cooldown on 2026-12-12, they may prefer leaving Cmd+W unguarded
even after a tab exits.

#### What changed

Kept Option C, `confident`, and `Limits: small`. The 2026-12-12 ruling doesn't overturn Cmd+W because it only settled a
test docstring and never weighed a self-exiting shell. I adopted Member B's point that bulk Restart/Replace mixes
tab-preserving restarts with tab-killing replaces, and clarified using one bulk question and ending the Cmd+W guard
after a brief pause or deliberate interaction.

Option: C Confidence: confident Limits: small

## Maintainer review

> I agree here as a principle. Having said that, it's possible that through real-life use, one realizes that certain
> things are just too annoying and should still be honoring the setting to not ask for confirmation. As a basic
> principle, this is definitely correct. The concern is when you turn off confirmations. That's because you're saying,
> "I know what I'm doing, and you don't want to be bothered all the time." However, as long as the circumstances under
> which we still require confirmation are sufficiently rare, justified, not unreasonable, and not annoying, exceptions
> are acceptable.

In triage the maintainer chose to ask in all four cases. Asking one question for a whole batch while confirmations are
on was not part of the option they chose.
