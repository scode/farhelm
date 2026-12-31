# How much switcher work should follow the launcher plans?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of user-experience-tweaks
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should we wait for all the launcher work, address filters alone, or add other changes to sessions and terminals?

## As the user

I filter to Waiting on one host. The quick switcher doesn’t mark the open session. I choose a running session on that
host and lose both filters.

## Decision

Quick switcher (tentative). Change — Finish the three queued launcher plans (validation, search and lists, form and
confirmation wording) and add one plan now. Mark the open session separately from the highlighted result and clear only
filters hiding a pick. Preserve order and initial selection, so Enter may still open the current session. A pick can
change Waiting status. Defer Restart menus, new terminal output cues, chat and terminal history search and folder
completion. Choosing Continue on its own requests only the filter fix. To include the marker, choose Continue and write
“also mark the open session” in the effort’s text field.

## Why

Marking the current session helps even without filters. These two changes share a workflow and don’t depend on the
launcher. Wider changes to Restart and terminal navigation need separate decisions.

## Where the members differed

A dropped a broader batch. B added the marker. C initially wanted to wait, then agreed both changes together justify
planning. A and C still saw value in absorbing the 43 reports first.

## Members' answers

### A, first answer

#### As the user

I run a dozen agents on several hosts. I filter the list to one host and open the quick switcher to go back to the
session I just left. The first row is often the one already open, and nothing says so, so Enter does nothing visible. If
I pick a session on another host, my status filter can vanish too.

After a reboot I right-click an ended session. The menu offers Replace, which starts a fresh conversation, but no
Restart, so I could think the old conversation is gone.

I also scroll up to read an error. When I look back, the terminal is still and nothing says the agent has written more.
I'd meet all three in ordinary weeks.

#### Decision

Finish the three launcher plans unchanged, and plan two small independent improvements in one sitting. Then stop until
the maintainer has reviewed what landed.

1. **Getting back to a session.**
   - The switcher marks the open session and, with nothing typed, starts on another one.
   - Picking a session clears only the filters hiding it.
   - The row menu offers Restart for ended sessions, or shows it greyed with the reason.
   - Marking a running session among ended ones greys Restart/Replace with the reason instead of hiding it.
2. **Scrolled-back terminals.** Show "New output below" when more has arrived, with a click and a key to jump to the
   end.

#### Why

- **The gaps are real.** I confirmed in the code that:
  - switcher rows aren't told which session is open;
  - a hidden pick resets both filters;
  - the row menu omits Restart;
  - the terminal offers only page keys and a scrollbar that hides itself.
- **The pieces mostly exist.** New sessions already clear only the filters hiding them, and Restart availability is
  already worked out for every row. The terminal already knows when it is scrolled back.
- **Cost.** The first plan is small to medium and changes written rules on filters, the row menu and marked sessions.
  The second is small, but needs a key that doesn't take one from terminal programs. Neither should need a protocol
  change.
- **Why not more.** About 40 plans landed in two days and their reports are still being reviewed. The other findings are
  unverified, and some may already be fixed. Remove resolved entries from the index as part of this sitting.

#### What the user would still run into

- Terminal history and agent conversations can't be searched. Nothing fundamental requires this. A typical user would be
  bothered, but search needs its own design.
- A long task that just finished can sort below sessions idle for hours. This is avoidable and noticeable. The order is
  deliberate, so changing it is a separate decision.
- Folder doesn't complete new paths while typing. This is avoidable, but the maintainer deferred it, and Browse helps.

#### Doubts

The maintainer may want to absorb the large batch before adding anything, which makes A sensible. Starting the switcher
on another session changes a keyboard habit. The row menu's missing Restart is a written rule with no reason that I
found, so the maintainer should approve reversing it. I read the code but didn't run the app.

Option: B Confidence: unsure Limits: avoidable

### A, final answer

#### As the user

I keep the list filtered to Waiting sessions on one host. I open the quick switcher and see several similar titles.
Nothing shows which one I'm already in, so I press Enter and end up where I started. Then I pick a running session on
the same host. The list drops both filters, although only Waiting was in the way, and I have to choose my host again.

These are small annoyances, but I'd meet the first one often.

#### Decision

Keep the effort open and finish the three launcher plans unchanged. Add one small switcher plan now that marks the open
session and clears only the filters hiding the session I pick. The search order and the first selected result stay as
they are.

Everything else waits until the maintainer has reviewed the landed work. Restart in the session menus should be
considered first then.

#### Why

- **It's settled and small.** I checked both behaviors in the current code, and landed reports recommend both changes.
  Only the filter change alters a written rule. New sessions already clear just the filters hiding them. The switcher
  must also keep using the list's fresher information.
- **It doesn't depend on the launcher plans.** They mostly concern other screens.
- **Restart can wait.** Adding it to the row menu reverses a written rule. Greying it for mixed selections is a product
  choice that a landed report already raises, so the maintainer will meet it during review.

#### What the user would still run into

- An ended session's menu lacks Restart, and one running session among those marked hides Restart/Replace without a
  reason. Both are avoidable and would bother a typical user after a reboot. Fixing them means changing two written
  rules.
- A scrolled-back terminal doesn't say that new output has arrived. This is avoidable and bothersome. It needs a marker
  that doesn't cover the agent's input, and a suitable key.
- Conversations and terminal history can't be searched. This is avoidable and bothersome, but needs its own design.
- Enter can still return me to the open session, now visibly marked. This is avoidable but small.
- Folder doesn't complete new paths while typing. This is avoidable, but the maintainer deferred it.

#### Doubts

C's option is close. Waiting would cost the user little, and one later sitting could cover the switcher and Restart
together. The maintainer could easily prefer that.

#### What changed

I dropped the Restart changes. I had argued that waiting could lead someone to throw away a conversation after a reboot.
I checked, and Replace's own question says that it discards the conversation. The missing Restart is still a nuisance,
but the user is warned before losing anything.

C's best argument is that a small sitting now means another one later. I still favor the switcher plan because both
parts are verified and the review is unlikely to change them. That isn't true of the rest.

Option: B Confidence: unsure Limits: avoidable

### B, first answer

#### As the user

I’m working through Waiting sessions on one host. I use the quick switcher to check a running session on that same host.
Suddenly the sidebar shows every session on every host. I have to pick my host again. If I’d opened a new running
session there instead, Farhelm would have kept it.

I’d expect the switcher to keep as much of my list as it can.

#### Decision

Keep the effort open and continue the three launcher plans. Plan one small follow-up so the quick switcher clears only
the filters hiding the session I open. Leave folder completion while typing and the remaining findings for later.

#### Why

This saves repeated work for someone moving between sessions while managing several hosts. It also works the other way
round. Picking a waiting session elsewhere should keep Waiting.

The launcher already makes that comparison. Share it, but preserve the switcher’s use of fresher sidebar information
when available. The cost is changing the explicit reset-both rule and testing both directions, stale results and refused
changes. No new preference, saved state or extra request is needed.

#### What the user would still run into

A session can leave Waiting as soon as I open it because visiting clears an agent’s blocked mark. It stays open. Keeping
its row would mean making an exception to the filter, which would make the list less useful for finding outstanding
requests.

A status change while I’m searching can also leave the switcher out of date. Refreshing before opening would cost
another request on every jump. That seems disproportionate for a short search.

#### Doubts

None.

Option: B\
Confidence: confident\
Limits: small

### B, final answer

#### As the user

I’m working through Waiting sessions on one host. I open the quick switcher and see three similarly named sessions. I’d
like to know which one I’m already in before pressing Enter. When I pick a running session on that host, I’d expect the
list to keep showing just that host.

#### Decision

Keep the effort open and finish the three launcher plans. Add one switcher plan now. Mark the open session distinctly
from the highlighted result and clear only filters hiding an accepted pick. Preserve ordering and initial selection.

Wait for review of the landed batch before adding Restart menu changes or other work. Keep folder completion while
typing deferred.

#### Why

The marker helps even without filters. Together these changes make switching more predictable and justify one planning
sitting.

The filter change needs a revised rule and tests covering stale switcher results, fresher sidebar information and
refusals. The marker needs space and layout checks. Neither requires new saved state.

Restart deserves separate consideration. Opening an interrupted session already offers Restart when it can resume.
Adding it to the row menu and explaining unavailable bulk actions involve different decisions about what actions to
present.

#### What the user would still run into

Enter can still return me to the open session, now visibly marked. Skipping it would change established keyboard
behavior.

A status change during search can leave the switcher out of date. Another read before every pick seems excessive.
Opening a blocked session can itself clear its Waiting status.

Restart remains harder to discover from the list. Opening the session or unmarking running sessions provides a
workaround.

#### Doubts

None.

#### What changed

I checked A’s reboot example. The recovery card already offers Restart, which reduces the urgency of changing the menu.
C’s planning-cost argument supports limiting this sitting to the two verified switcher improvements.

Option: B Confidence: confident Limits: small

### C, first answer

#### As the user

Farhelm just received a wave of everyday polish, while the launcher still has rough edges in validation, search, and
restart prompts. If I filter sessions by both host and status and jump in the quick switcher to a session matching one
filter, both filters clear—unlike launching a new session—which is a small, one-click annoyance. Bigger gaps remain
elsewhere: scrolled-back terminals give no sign of new output, folded work in agent chats is mouse-only, and an ended
session's menu omits Restart.

#### Decision

Keep the effort open and finish the three pending launcher plans without adding new work now. Leave the quick-switcher
filter mismatch and the remaining unverified findings to wait for reassessment after the maintainer reviews the landed
wave.

#### Why

Forty-three plans in this effort landed in two days and all await maintainer review, while three queued launcher plans
already cover 22 of 31 Launcher items (plus `transcript-text-selection` covering one chat item). Those 46 plans already
took the clear wording and small-control wins.

The remaining 79 unscheduled index items (78 beyond deferred folder completion) are unverified against `main`, overlap
active `direct-agent-experience` work, or need product-rule changes and new features. Aligning `picked_from_switcher`
(`R-N0X7F`) with `including_launch` only matters when both filters are active and needs a stale-snapshot fallback in
`pick_hidden`; it doesn't warrant a standalone plan now (principle 8).

#### What the user would still run into

- **Unscheduled gaps** (scrolled-back terminals hiding new output, mouse-only folded chat work, missing row-menu
  Restart, vanishing filtered rows, deferred folder completion): avoidable and plausibly bothersome. Removing them takes
  re-verifying the backlog and settling product-rule changes.
- **Quick switcher clearing a matching filter:** avoidable (updating `R-N0X7F` and `picked_from_switcher`), but small.

#### Doubts

Once the three launcher plans land, the maintainer may reasonably pause or finish the effort and let real usage drive
what comes next.

Option: A Confidence: confident Limits: avoidable

### C, final answer

#### As the user

Farhelm just received a wave of polish, while the launcher still has rough edges in validation, search, and restart
prompts. When I open the quick switcher among similarly named sessions, nothing marks the one I already have open, so
pressing Enter on the top row can feel like a no-op. If I've filtered by both host and status and jump to a session only
one filter hides, both filters clear—unlike launching a new session—making me set the matching filter again.

#### Decision

Keep the effort open, finish the three pending launcher plans, and add one small quick-switcher plan now: mark the open
session visibly (distinct from the highlight, keeping current order and initial selection) and clear only the filters
hiding an accepted pick. Leave row-menu Restart, marked-bar Restart/Replace, scrolled-back terminal cues, deferred
folder completion, and the rest of the backlog until the maintainer reviews the landed wave.

#### Why

Both switcher changes are verified in `quick_switcher.rs` and `filters.rs` after the switcher plans landed, directly
close follow-ups from those reports, and don't collide with the queued launcher or direct-agent plans.

Pairing them earns one small planning sitting: marking the open session reads `local_state::selected` with no new state
and keeps `R-4F4BY` keyboard habits intact, while `picked_from_switcher` shares `including_launch` (revising `R-N0X7F`,
with a fallback when `pick_hidden`'s live listing disagrees with the switcher's snapshot). Adding row-menu Restart
(`R-08Z5Q`) and mixed-mark Restart/Replace (`R-3V5KZ`) reverses deliberate lifecycle rules before 43 landed reports
(including three session-list plans) are reviewed, and the wider index remains unverified.

#### What the user would still run into

- **Unscheduled everyday friction** (ended sessions' menus omitting Restart while offering Replace, scrolled-back
  terminals hiding new output, mouse-only folded chat work, no terminal/chat search, deferred folder completion):
  avoidable and plausibly bothersome; removing them requires rechecking the backlog and settling product-rule changes
  after review.
- **Switcher starting on the now-marked open session, and briefly stale switcher status:** avoidable, small.

#### Doubts

With 43 UX reports unreviewed and five plans queued, waiting on everything (Option A) until the maintainer absorbs the
batch is also reasonable.

#### What changed

I moved from A to the narrowed B (the two switcher items only) with `unsure`. Pairing the verified, everyday
open-session marker with `picked_from_switcher` answers my objection that the filter tweak alone wasn't worth a planning
sitting, without altering `R-4F4BY` habits. I still leave out A's Restart changes (`R-08Z5Q`, `R-3V5KZ`) so lifecycle
rule reversals wait for maintainer review of the session-list wave, and I keep `Limits: avoidable` over B's `small`
because significant unscheduled friction remains across the effort.

Option: B Confidence: unsure Limits: avoidable
