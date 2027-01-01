# What should follow the latest five User experience tweaks plans?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of user-experience-tweaks
- Commit: f92ccd8a264e355ddea86e6223422c88cef75862
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

With all five plans in the latest User experience tweaks wave landed and nothing else scheduled, about 79 rough edges
from the earlier UX audit (not yet rechecked against current Farhelm) remain across 20 areas of the app, plus one
whole-line text-selection note that is now resolved. Should we continue with the 9 remaining Launcher rough edges,
reconsider the direction and pick a different area to discuss next, leave the effort open with nothing scheduled, pause
it, or finish it?

## As the user

After three rounds of launcher polish, starting a new session feels solid, while returning to existing sessions still
trips me up day to day. After a host reboots, I right-click an ended session to resume yesterday's conversation and see
Replace (which starts a fresh conversation) with no Restart. I mark several sessions to restart them together, and
because one marked session is still running, Restart/Replace disappears without telling me why. I open the quick
switcher to jump back to my previous session and nothing marks the session I already have open, so Enter can leave me
right where I started.

## Decision

**Tentative:** Keep the effort open, skip the 9 remaining Launcher rough edges for now, and revisit the next area with
the maintainer by bringing one bounded **Sessions and window controls** proposal to discuss (scheduling nothing yet):

1. Offer **Restart** in an ended or interrupted session's right-click menu, with a reason when unavailable.
2. Keep **Restart/Replace** visible but disabled (explaining which running session to unmark) when a running marked
   session blocks it.
3. Mark the currently open session in the quick switcher (discussing with the maintainer whether the switcher should
   keep its current starting row or start on another session, and whether to pair a small scrolled-back terminal "new
   output below" cue).

Also remove the now-resolved whole-line text-selection note from the UX tweaks list at the next edit.

- _Limits:_ Typing a repository and pressing Tab still leaves it unselected without a "Press Enter to choose" hint;
  scrolled-back terminals still have no new-output cue unless paired in discussion; status-filtered rows can still
  vanish under the pointer; approval cards still cannot be folded or jump to the asking session; container progress
  pills can still cover the agent prompt; and ~60+ other noted rough edges remain unaddressed. All are avoidable (via
  separate focused passes) and genuinely noticeable to typical users, which along with priority being a matter of
  maintainer taste keeps this recommendation tentative. Continuing straight into the 9 remaining Launcher rough edges
  was turned down because those items are a mixed bag requiring separate product decisions (explicit repository
  selection, folder auto-completion that was already set aside twice, and how the Launch button area is laid out) while
  session recovery hits daily work and currently steers users toward Replace.

## Why

- **Daily friction and risk:** Missing Restart in an ended session's right-click menu nudges users toward Replace (which
  discards the Farhelm session's link to the conversation), and silently hiding Restart/Replace when one marked session
  is still running leaves users guessing after a reboot. Farhelm already computes Restart availability and
  visited-session state, so the GUI cost is modest and avoids colliding with active `direct-agent-experience` work.
- **Why discussion before planning:** Offering Restart in the row menu (`R-08Z5Q`), showing disabled Restart/Replace
  when a running session is marked (`R-3V5KZ`), and changing switcher selection (`R-6HPXC`/`R-4F4BY`) each amend written
  product rules, so discussing the exact scope with the maintainer fits Option B.
- **Why skip the 9 Launcher items for now:** Folder completion was already deferred twice, Tab-selecting a repository
  changes an explicit selection rule (`R-9T3AG`/`R-R5P4D`), conversation-ID folder advice needs verification across
  agents, and the remaining search items are lower-impact fallbacks.

## Where the members differed

All three members chose Option B (`unsure`, `Limits: avoidable`) from Round 1, agreeing to skip the 9 remaining Launcher
items and focus next on returning to existing sessions, and to retire `transcript-selects-whole-lines-only.md`. In Round
1, A also proposed a terminal cue and a Repository Tab fix, B proposed only the two recovery items (row-menu Restart and
mixed-running Restart/Replace), and C proposed a broader 5-item Sessions batch. In Round 2, all three converged on the
3-item Sessions core (row-menu Restart, disabled Restart/Replace for mixed running marks, and marking the open session
in the quick switcher): A dropped the terminal cue and Repository Tab item, B added the quick-switcher mark (keeping
initial selection unchanged), and C dropped status-filter stability and signal wording while keeping the
scrolled-terminal cue as an optional paired item. All three remained `unsure` with `Limits: avoidable` because
prioritizing among remaining UX areas — or pausing after many UX plans — is genuinely the maintainer's call.

## Members' answers

### A, first answer

#### As the user

I have a dozen agents going and come back after lunch. One ended when its host rebooted, so I right-click it to pick up
where it left off. I see Replace, "Fresh conversation", but no Restart, and could easily think the conversation can't be
continued. I open the quick switcher to return to my previous session and may land on the one I'm already in. I scroll
up in a terminal, look away, and later can't tell whether the agent stopped or I'm reading old output.

I'd hit these on most days. I start sessions often too, but the launcher has just had three rounds of fixes, and most of
what's left there has a quick way round.

#### Decision

Keep the effort open and turn next to getting back to existing sessions, not the rest of the launcher. Propose one
planning sitting with three small, separate plans, and start nothing until the maintainer agrees:

1. **Session list and switcher:** offer Restart in the session's right-click menu, with a reason when it's unavailable.
   Mark the open session in the quick switcher and start on a different one. When a running session blocks
   Restart/Replace for marked sessions, say so.
2. **Terminal:** while scrolled back, show that newer output exists and give a click and a key to reach it.
3. **Repository field:** typing `acme/bar` and pressing Tab should either choose it or say "Press Enter to choose".

Recheck each finding first, and remove the resolved text-selection entry. Then reassess.

#### Why

- **These are everyday moments.** The missing Restart matters most, because it steers people towards giving up a
  conversation. Replace does ask first, which limits the harm.
- **They still appear in the code.** The menu still has no Restart, the switcher isn't told which session is open,
  marked Restart/Replace is still hidden, and I found no cue for new output. I read the code but didn't run it.
- **The cost looks modest.** Farhelm already works out whether Restart is available and why, and already knows when a
  terminal is scrolled back.
- **Finishing the launcher because it's nearly done is the wrong reason (A).** Several leftovers are rare or need their
  own design. Typed repositories are the exception, so I included them.
- **C and D leave cheap daily annoyances in place. E gives up on a useful list.**

#### What the user would still run into

- No search in terminal history or agent conversations. Nothing fundamental requires this, and typical users would
  notice. It needs its own design.
- A new container's progress box can cover the agent's input line. This is avoidable by moving or shrinking the box, and
  regular container users would be bothered. It's the next one I'd take.
- Launcher search can still offer to name a session "opus" when I meant the model. This is avoidable, but the row says
  what it will do.
- Sessions can still vanish from a filtered list as their status changes. This is avoidable, but needs more careful
  work.

#### Doubts

- Order is partly taste. Someone who launches far more often than they return to sessions could reasonably pick A.
- Restart in the menu, the switcher's starting row and choosing a repository on Tab all change written rules, so the
  maintainer must agree to them.
- The earlier council decision the brief cites isn't in this copy, so I couldn't read its reasoning.

Option: B Confidence: unsure Limits: avoidable

### A, final answer

#### As the user

A host rebooted overnight and took several agents with it. I right-click one to continue yesterday's conversation and
see Replace, "Fresh conversation", but no Restart. I mark the whole list to bring everything back, and Restart/Replace
isn't there because one marked session is still running. Nothing tells me that. Once I'm working again, I open the quick
switcher to go back to my previous session, press Enter, and may stay exactly where I was.

I'd care most about the first, because it steers me towards giving up a conversation I could have continued.

#### Decision

Keep the effort open and turn next to getting back to existing sessions. Bring the maintainer one small proposal, and
start nothing until they agree:

1. Offer Restart in the right-click menu of an ended or interrupted session, with the reason when it's unavailable.
2. When a running session blocks Restart/Replace for marked sessions, keep the button visible but disabled, and say
   which session to unmark.
3. Mark the open session in the quick switcher. Ask the maintainer whether it should also start on the previously
   visited session.

Recheck each finding before planning, remove the resolved text-selection entry, and reassess afterwards.

#### Why

- **It's one recognizable job:** finding and resuming my sessions. That makes it easy to approve, build and review.
- **The cost looks modest.** Farhelm already works out whether each session can restart and why not. The switcher mark
  is a small addition to the same plan.
- **The first two change written rules**, as would a new starting row in the switcher, so the maintainer should decide
  before planning.
- **The launcher leftovers fit together less well.** Several need their own product decisions.

#### What the user would still run into

- A scrolled-back terminal doesn't show that newer output exists. This is avoidable and would bother typical users. I'd
  look at it next, as a separate plan.
- Typing a repository and pressing Tab still leaves it unselected. This is avoidable with a "Press Enter to choose"
  hint.
- Rows can still vanish from a filtered list, closing an open question. This is avoidable, but needs Farhelm to keep
  showing sessions that no longer match.
- A new container's progress box can cover the agent's input line, and terminal history can't be searched. Both are
  avoidable with separate work.

#### Doubts

The order is partly taste. Someone who starts sessions more often than they return to them could prefer the launcher,
and pausing after so many usability plans would also be reasonable. I confirmed these gaps by reading the code, not by
running the app.

#### What changed

I still choose B, but I dropped the terminal cue and the repository field from the proposal. B's tighter focus on
recovery persuaded me that my first answer mixed three unrelated areas, which makes it harder to approve and review.

I kept the switcher mark, which B leaves out. It's cheap, and it belongs to the same job of getting back to a session. I
left out C's filtered-list fix because it's noticeably harder than the rest, and the killed-agent wording because it
explains an ending rather than helping someone resume.

I remain unsure because the effort's direction is the maintainer's call, and agreement among us doesn't settle a
question of priority.

Option: B Confidence: unsure Limits: avoidable

### B, first answer

#### As the user

One of my hosts rebooted overnight. I right-click an interrupted session to continue yesterday’s conversation. The menu
offers Replace, which starts a fresh conversation, but I can’t find Restart. I mark several sessions instead. If I
include one that’s still running, Restart/Replace disappears altogether. I want to recover my work without guessing
which sessions I need to open individually.

#### Decision

Keep the effort open. Discuss session recovery next, covering Restart in the individual session menu and an explanation
when a mixed selection prevents Restart/Replace. Schedule nothing yet.

#### Why

Both problems get in the way when someone is already recovering from an interruption. Farhelm knows whether each session
can restart and why it cannot. Reuse those decisions and the existing confirmations. Keep the bulk action disabled when
a running session prevents it, and identify what to unmark. Both changes need explicit approval because the current
rules specify the omissions.

The nine launcher reports make a less coherent batch. Repository selection is deliberately explicit, model searches
depend on the chosen agent, and the maintainer already deferred path completion. Improving guidance is worthwhile
without settling all three behaviors together.

Retire the resolved whole-line selection report and its index entry at the next housekeeping opportunity.

#### What the user would still run into

Typing a complete repository and pressing Tab still leaves it unselected. The refusal can be confusing. A visible
instruction to press Enter or pick a suggestion would help without changing selection behavior. The quick switcher also
still lacks an indication of the open session. Both are avoidable annoyances.

#### Doubts

Launcher guidance may benefit more people day to day. I give recovery priority because choosing Replace can cost someone
the ability to continue a conversation through Farhelm.

Option: B Confidence: unsure Limits: avoidable

### B, final answer

#### As the user

I’m switching between several agents working in the same project. The quick switcher doesn’t distinguish the session I
already have open. After a host reboot, I right-click an interrupted session and find Replace but no Restart. When I
mark several sessions, Restart/Replace disappears if one is still running. I want to find my place and continue my work
without guessing which actions are available.

#### Decision

Keep the effort open. Bring three related improvements to the maintainer for discussion, with nothing scheduled yet.

- Offer Restart in an ended or interrupted session’s menu, explaining when it’s unavailable.
- Keep Restart/Replace visible but disabled for mixed selections, identifying which sessions to unmark.
- Mark the open session in the quick switcher, preserving its existing ordering and initial selection.

#### Why

These changes make existing choices easier to understand without changing which work gets stopped or replaced. The first
two need approval to change the written rules. The switcher can identify the open session independently of how it ranks
results.

Retire the resolved whole-line selection finding at the next index edit.

#### What the user would still run into

Enter can still reopen the current session. Changing the default highlight would prevent that but could surprise users
expecting the first result.

Repository selection still needs clearer keyboard guidance. Scrolled-back terminals need a way to identify and reach
newer output. Both are worthwhile separate improvements. Keeping filtered rows stable needs a decision about when stale
rows should disappear.

#### Doubts

A terminal output cue could reasonably take priority over the switcher mark.

#### What changed

A and C persuaded me to include the switcher mark. It helps during ordinary navigation and requires no change to
selection behavior. I’d defer A’s other additions and C’s filter and exit-status proposals to keep this discussion
focused.

Option: B Confidence: unsure Limits: avoidable

### C, first answer

#### As the user

After three rounds of launcher fixes, starting a session feels solid, while everyday session management still trips me
up. Opening the quick switcher and pressing Enter drops me back into the session I already have open. Right-clicking an
ended session offers Replace (which discards the conversation) instead of Restart. Marking sessions after a reboot
silently hides Restart/Replace if one is still running. Under a status filter, rows jump under my pointer and open
delete prompts vanish. An out-of-memory kill reads "Exited (code unknown)". I want these daily session-list snags fixed
before chasing minor launcher search edge cases.

#### Decision

Keep the effort open, skip the remaining launcher items for now, and discuss **Sessions and window controls** as the
next focus area—starting with the quick switcher, row-menu Restart, marked-bar visibility, status-filter row stability,
and exit-signal wording. Drop the already-resolved transcript line-selection entry from the index when next editing it.

#### Why

All nine remaining Launcher findings still reproduce on `main`, and few are quick tweaks: typed path completion was
already deferred twice, moving the launch pill (`R-T05PQ`/`R-FQ0R9`) and Tab-selecting repositories
(`R-9T3AG`/`R-R5P4D`) need product decisions, conversation-ID folder advice needs live checks across agents, and the
search/recents items are lower-impact fallbacks.

**Sessions and window controls** (13 findings) hits every user daily and avoids colliding with active
`direct-agent-experience` work (unlike **Conversations and agent activity**). Because several fixes amend contract rules
(`R-08Z5Q`, `R-6HPXC`, `R-691HH`, `R-9G8S1`), discussing scope before planning fits best.

#### What the user would still run into

- **Approval cards covering up to 75% of the pane or dialogs without folding, and not linking to the asking session** —
  avoidable, bothersome; needs a 2-item **Requests and approvals** pass.
- **Scrolled-back terminals hiding new output with no jump-to-bottom key, plus slow trackpad/wheel scrolling** —
  avoidable, daily friction; needs a **Terminal and shell tabs** pass.
- **Remaining launcher and ~50+ other index items** (notably the launch pill covering the prompt during builds, and
  direct-agent copy/search) — avoidable; direct-agent items should wait for `direct-agent-experience`.

#### Doubts

After dozens of landed UX plans, leaving the effort idle or paused (Options C/D) while `direct-agent-experience` and
Near-term TODOs advance is also reasonable. Within Option B, **Requests and approvals** or **Terminal and shell tabs**
could reasonably go first.

Option: B Confidence: unsure Limits: avoidable

### C, final answer

#### As the user

I come back to a dozen sessions after a break. One ended after a host reboot, so I right-click it to resume; the menu
offers Replace (discarding the conversation) instead of Restart. I mark several sessions to restart them together, and
because one is still running, Restart/Replace disappears without a word. I open the quick switcher to return to my
previous session and Enter lands back on the one already open. Then I scroll up in a terminal, look away, and later
can't tell whether the agent stalled or new output arrived below. After three rounds of launcher polish, these everyday
snags matter far more than the remaining launcher edge cases.

#### Decision

Keep the effort open and propose one bounded discussion with the maintainer (scheduling nothing yet), covering two
small, independent plans:

1. **Session list and switcher:** add Restart to an ended session's right-click menu (with a reason when unavailable),
   show a disabled Restart/Replace with an explanation when a running marked session blocks it, and mark the open
   session in the quick switcher while starting selection on another session.
2. **Scrolled terminal cue:** while a terminal is scrolled back and new output has arrived, show a quiet cue with a
   click and shortcut to jump to the bottom.

Retire the resolved transcript line-selection entry from the index at the next edit.

#### Why

All nine remaining Launcher findings still reproduce on `main`, and the main ones are already deferred (path completion)
or need separate product/layout decisions (`R-T05PQ`/`R-FQ0R9`, `R-9T3AG`/`R-R5P4D`).

These four items fix daily session-return friction without colliding with active `direct-agent-experience` work. All
four are small, GUI-only, and reuse state Farhelm already computes (`SessionAvailability`, visited-session order,
`Viewport::is_following`). Because the session-list items amend explicit rules (`R-08Z5Q`, `R-3V5KZ`,
`R-6HPXC`/`R-4F4BY`), discussing this tight scope before planning fits Option B best.

#### What the user would still run into

- **Status-filtered rows vanishing under the pointer or confirmations, and signal kills showing "Exited (code
  unknown)"** — avoidable and bothersome, but heavier (filter-vs-delete tracking or cross-crate signal plumbing).
- **Approval cards covering up to 75% of the pane or dialogs without folding, and not linking to the asking session** —
  avoidable; needs a small **Requests and approvals** pass.
- **Typed `owner/repo` + Tab leaving the repository unselected, and the launch pill covering the prompt** — avoidable;
  kept out so Launcher stays separate.
- **Remaining ~60+ index items** (history/conversation search, trackpad scroll speed, direct-agent copy) — avoidable;
  direct-agent items should wait for `direct-agent-experience`.

#### Doubts

After dozens of UX plans landed, leaving the effort idle or paused (Options C/D) while `direct-agent-experience`
advances is still reasonable. The 2026-12-30 council decision cited in the brief is absent from this checkout.

#### What changed

I narrowed my proposal to match A and B's tighter scope. I dropped status-filter row stability and exit-signal wording
because both add real state or cross-crate complexity (as A noted for filtered rows) and belong later. I kept
quick-switcher marking (with A over B) because it is tiny, lives in the same module, and hits keyboard users constantly.
I adopted A's scrolled-terminal cue because it is small, GUI-only, and completes the same returning-to-sessions loop,
while declining A's Repository Tab item—agreeing with B that explicit repository selection is a separate Launcher
contract decision that shouldn't dilute this pass.

Option: B Confidence: unsure Limits: avoidable
