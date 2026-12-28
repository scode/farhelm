# What should Enter select for a search for “farhelm”?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of rank-usable-launcher-results
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should a recent setup win solely because its agent’s name ends in “(Farhelm)”? Does anything else need changing?

## As the user

I want the built-in agent. Enter can instead choose yesterday’s folder and change my launch settings.

## Decision

**Search priority (confident)** Prefer the agent over suffix-only matches in both fixed and editable folders. Preserve
stronger matches, recency order and explicit recent searches. Highlight the first usable genuine match when recent
setups win. It may sit below a weaker match and a real folder match can still change destination.

**Other changes (confident)** Keep the rest. A disabled result can still need an arrow key to skip, a minor avoidable
inconvenience.

## Why

A name ending alone says nothing about the desired destination. Reordering history would cost familiarity when the
highlight already identifies the action.

## Where the members differed

The members agreed on priority. B moved from a broader plan to the same focused correction once it was clear that
ordering and selection can differ. All agreed on the rest.

## Members' answers

### Q3: A, first answer

#### As the user

I use Codex (Farhelm) and want it for a new session. Typing "codex" picks the ordinary Codex, so I type "farhelm" and
press Enter. None of my folders has that name. Farhelm instead fills in an old setup, including its unrelated folder and
model, just because it used a "(Farhelm)" agent. I'd be surprised, and I might launch in the wrong folder if I pressed
Enter again quickly. If a folder or repository were called "farhelm", I'd expect that first.

#### Decision

Yes, the agent should come first when past setups match only through the "(Farhelm)" in their agent's name. Those setups
stay in the list below it. A usable setup whose folder, repository, model or custom agent matches still comes first.

#### Why

- **It fits the original purpose.** Folders and setups were moved ahead for people looking for one "with that name". A
  setup in `/work/api` doesn't have that name.
- **The same words should count the same way.** Farhelm already treats the parentheses as a weak match for an agent.
  They shouldn't become a strong match when they appear in a past setup.
- **It respects the settled request.** "Keep usable matching recent setups ahead" still holds for setups that match in
  their own right.
- **It's a contained fix.** It needs one check in the launcher's search ordering, used for both ordinary launches and
  new sandboxes or containers. If strong and weak setups are mixed, Enter should pick the first usable strong one
  without reordering the list. The search rule and tests need updating too.

#### What the user would still run into

- **With two "(Farhelm)" agents, Enter picks the first, which may not be mine.** Nothing fundamental requires that.
  Remembering the last one used would remove it, but both are visible and one arrow key apart.
- **Repeating my last "(Farhelm)" setup this way takes extra arrow presses.** That is a choice between two uses.
  `recent:farhelm` still goes straight to setups.

#### Doubts

Some people may type "farhelm" to repeat their last such setup. The maintainer's wording could also be read as covering
every match, so this narrows it.

Option: B Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I type "farhelm" and press Enter. If one of my past setups really is in a `farhelm` folder, I want that one highlighted,
even if I've used other setups more. If past setups match only because they used Codex (Farhelm), I want the agent. I
don't need the list itself to rearrange, as long as the highlight is on the right row.

#### Decision

A past setup should take Enter ahead of the agent only if I can use it and it matches by something other than the
"(Farhelm)" ending.

- **Folder can be changed:** a matching folder stays first. Next come recent setups if one qualifies, then agents. If no
  setup qualifies, agents come before recent setups.
- **Folder is fixed:** recent setups come first if one qualifies, then agents, then the unavailable folders. If none
  qualifies, agents come first.
- **Both kinds of setup match:** keep the setups in their usual order. When that group comes first, Enter picks the
  first one that qualifies.

#### Why

- **One test decides both things.** It says whether the group moves ahead and which setup Enter picks, so the two can't
  disagree.
- **The usual order is worth keeping.** Setups are sorted by how often and how recently I used them. The launcher
  already skips old container setups for Enter without moving them, and scrolls to the highlighted row.
- **The settled request still holds.** Setups that match in their own right stay ahead.
- **The cost is small.** It changes the launcher's search ordering, its written rule and its tests. `recent:` searches
  stay as they are.

#### What the user would still run into

- **The highlight may start partway down the list.** Reordering would avoid that but break the usual order. The
  highlighted row is scrolled into view, so it shouldn't bother most people.
- **With two "(Farhelm)" agents, Enter picks the first.** Farhelm could remember the last one used, but the other is one
  arrow key away.

#### Doubts

Someone could prefer qualifying setups at the top of their group. That would also be easy to do.

#### What changed

My decision is the same, now with order and Enter spelled out separately. I considered moving qualifying setups to the
top. B and C's case for keeping the order held up once I confirmed that the list scrolls to the highlight. I also now
apply the "can I use it" test when the folder can be changed, where today an old container setup can still take Enter.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I choose a new sandbox, type `farhelm` to find Codex (Farhelm), and press Enter. Yesterday I used that agent in a
billing project. Today the launcher replaces my sandbox with the billing project's host, folder and settings.

I haven't launched anything yet, but I have to notice the change and rebuild my choices. Yesterday's folder had nothing
to do with my search.

#### Decision

Put the agent ahead of recent setups matching solely through its parenthetical suffix. Keep genuinely matching usable
setups ahead, and keep every matching setup available through `recent:`.

#### Why

A past launch contributes no additional evidence of what I want when the only matching word comes from the very same
agent label. Restoring a whole setup has much broader consequences than selecting an agent.

Apply this distinction to ordinary launches and new environments alike. Preserve matching folders, repositories, models
and other independent matches. When a group contains both kinds of recent setup, highlight the first usable independent
match even if a suffix-only match appears earlier. Keep the existing group headings, history order and scoped searches.

This needs a small follow-up to distinguish why a setup matched and use that information consistently for ordering and
Enter. The earlier council recommendation reached the same conclusion, although its record has no maintainer review.

#### What the user would still run into

Both Codex and Antigravity can match `farhelm`. The first agent wins unless I narrow the search. Farhelm cannot infer
which I meant from that word alone.

A genuinely matching setup can still change the destination. Its visible label and the separate launch step make that
reasonable.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I choose a new sandbox, type `farhelm` to find Codex (Farhelm), and press Enter. Yesterday I used that agent in a
billing project. Today the launcher replaces my sandbox with that project's host, folder and settings.

If I also have a recent setup for an actual `farhelm` repository, I would expect that setup to be highlighted ahead of
yesterday's unrelated one.

#### Decision

In both editable and fixed folders, give the agent priority over setups matching solely through its parenthetical
suffix. Keep the existing order within Recent setups, but highlight the first usable genuine match when that group wins.

#### Why

A past launch contributes no additional evidence of my intent when its only matching word comes from the same agent
label.

In editable folders, retain matching folders first. In fixed folders, keep unavailable folders behind the agent. In
either case, promote the recent group above parenthetical agent matches only if a usable setup independently matches by
destination, model, custom agent or agent name outside parentheses. Preserve `recent:` searches.

The existing ranking and default-selection logic can implement this together. Update the search rule and cover mixed
results in both modes.

#### What the user would still run into

An unrelated setup can appear above the highlighted genuine match. Reordering would remove that discrepancy at the cost
of changing familiar history order. The highlight identifies what Enter takes.

A genuine match can still replace a new environment. Preferring agents over all setups there would prevent that, but the
matching destination is visible and launching requires another step.

#### Doubts

None.

#### What changed

I move from C to B. A and C convinced me that the existing distinction between group ordering and the highlighted row
already provides the mechanism needed. This warrants a contained correction now.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I am starting a new session—in a new sandbox or container, or in a project with no folder named "farhelm". Yesterday I
ran Codex (Farhelm) or Antigravity (Farhelm) in an unrelated project folder. Today I type "farhelm" in the launcher
search and press Enter expecting to pick one of those agents. Instead, Farhelm picks yesterday’s setup from that
unrelated folder—overwriting my folder, model, and permissions, or switching me away from my new sandbox—solely because
that past setup’s agent name ends in "(Farhelm)". Typing "claude" or "codex" never hijacks my destination like this.

#### Decision

Fix this now: a recent setup that matches an unlabelled search only through the parenthetical suffix of a built-in
agent’s name (such as "(Farhelm)") should not outrank or take Enter ahead of that agent, in either fixed-folder or
editable-folder launches. Keep setups that genuinely match by folder, repository, model, custom agent, or
non-parenthetical agent name ahead of the agent, and leave `recent:` searches unchanged.

#### Why

Agents matched only in parentheses are demoted so a genuine `farhelm` folder or setup wins (`R-EYQVX`). Letting a setup
in an unrelated folder beat the agent for the exact same `(Farhelm)` suffix defeats that purpose and breaks keyboard
flow in both new environments and ordinary launches for any user without a `farhelm` folder.

The correction is small and localized (~15–25 lines in `crates/gui/farhelm-gui/src/launcher/search.rs`, a brief update
to `R-EYQVX` in `CONTRACT/launcher-composer.md`, and focused tests): check whether a usable recent setup matches outside
a built-in agent’s trailing parentheses, require such a match before promoting `Recent setups` over `Agents` in both
modes, and reuse the existing retired-setup `default` skip to preselect the first qualifying row without reordering the
group or splitting headings.

#### What the user would still run into

- In a new sandbox or container, a usable setup in an actual `farhelm` folder or repository still ranks ahead of the
  agent and switches away from the new environment (avoidable by putting agents ahead of all recents in new
  environments; small because it matches the settled request and the row visibly names its folder and host).
- When a more frequent unrelated `(Farhelm)` setup precedes a genuinely matching `farhelm` setup, the unrelated row
  stays first in the group while Enter highlights the second (avoidable by reordering rows inside the group; small
  because Enter picks the right setup and recency order stays intact).
- In Restart with, both agent and folder are locked, so Enter still refuses and explains why (necessary).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I start a new session—either in a new sandbox or container, or in a normal project with no folder named "farhelm".
Yesterday I ran Codex (Farhelm) or Antigravity (Farhelm) in an unrelated folder. Today I type "farhelm" in launcher
search and press Enter expecting to pick that agent. Instead, Farhelm loads yesterday’s unrelated setup—overwriting my
folder, model, and permissions, or switching me off my new sandbox—only because its agent name ends in "(Farhelm)".

#### Decision

Fix this now for both fixed-folder and editable-folder launches. A recent setup matching an unlabelled search only
through a built-in agent’s parenthetical suffix (like "(Farhelm)") must not pull `Recent setups` ahead of `Agents` or
take Enter over the agent. Keep setups that genuinely match by folder, repository, model, custom agent, or
non-parenthetical agent name ahead of `Agents`, keep `Recent setups` in its existing recency order under one heading,
and when a group mixes both kinds, have Enter highlight the first usable genuine match instead of an earlier suffix-only
row. Leave `recent:` searches unchanged.

#### Why

Demoting parenthetical agent matches exists so genuine `farhelm` folders and setups win (`R-EYQVX`), not so an unrelated
setup wins via the exact same weak suffix.

Explicitly separating ordering from the Enter target across both modes:

- **Only suffix-only (or unusable) recents match:** In editable mode, order is `Folders` → `Agents` → `Recent setups`
  (Enter picks first folder, else first agent). In fixed-folder mode (new sandbox/container, or Replace/Restart), order
  is `Agents` → `Folders` (disabled) → `Recent setups` (Enter picks first agent; Restart still refuses held fields).
- **Mixed recents (e.g., an earlier suffix-only row followed by a usable genuine match):** Keep all matching rows in
  `Recent setups` in frequency/recency order under one heading. In editable mode, order is `Folders` → `Recent setups` →
  `Agents`; Enter picks the first folder if any, otherwise skips earlier suffix-only/retired rows to preselect the first
  usable genuine setup. In a new sandbox/container, order is `Recent setups` → `Agents` → `Folders` (disabled), and
  Enter likewise preselects the first usable genuine setup. (Exact shortcuts like shells or model families still keep
  Enter when they win.)

I keep Option B over C because `matches_only_in_parentheses` lives only in
`crates/gui/farhelm-gui/src/launcher/search.rs`. The fix is ~15–25 lines reusing the existing retired-setup `default`
skip, plus updating `R-EYQVX` and focused tests—no cross-path follow-up plan is needed.

#### What the user would still run into

- In a new sandbox or container, a usable setup in an actual `farhelm` folder or repository still takes Enter ahead of
  the agent and leaves the new environment (avoidable by putting agents ahead of all recents there; small because it
  follows the settled request and visibly labels its host and folder).
- In mixed recents, an earlier suffix-only row remains visibly above the highlighted genuine match (avoidable by
  reordering rows inside the group; small because Enter picks the right setup and history order stays stable).
- With multiple `(Farhelm)` agents, Enter picks the first until narrowed (avoidable by remembering last used; small).

#### Doubts

None.

#### What changed

I held Option B and clarified the exact row-ordering versus Enter-target split across both editable and fixed-folder
modes for mixed recents. Member B’s choice of Option C didn’t persuade me because no other search path uses
parenthetical demotion; this is a single-file fix in `launcher/search.rs` plus `R-EYQVX` and tests.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I'm replacing a session or starting a new sandbox, so I can't choose a folder. I type "farhelm" and press Enter. I now
get an agent I can use, not a folder that Farhelm refuses. Folders I can't use look disabled, and pressing Enter on one
tells me why. That's what I'd want.

#### Decision

Nothing else needs doing beyond Q3.

#### Why

- **The reported problem is fixed.** Unavailable folders and setups no longer take Enter ahead of a usable agent. Tests
  cover Replace, new sandboxes and containers, and wide and narrow windows.
- **Unavailable choices should stay visible.** Hiding them would leave me wondering where my folder went.
- **Old container setups are handled.** They keep their place in the list, but Enter skips to a usable match.
- **The three code style warnings don't affect users.** They were there before this change, and they don't justify a
  task of their own.

#### What the user would still run into

- **Clicking a disabled folder does nothing.** Its help and the Enter key explain why. Nothing fundamental prevents a
  click from explaining too, but disabled choices work this way across the launcher, and the folder already looks
  unavailable. A typical user wouldn't be bothered.
- **A new sandbox or container can't start in one of my saved folders.** That is fundamental, because those folders
  don't exist inside a new environment.

#### Doubts

I relied on the code, tests and report, and didn't try the launcher myself.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

When replacing a session, I want to choose another agent without changing where it runs. During Restart I expect to keep
the same conversation and agent. If I search specifically for folders in either case, I want to understand why I cannot
use one.

The new behavior meets those expectations. A disabled folder no longer gets in the way of choosing an available agent.

#### Decision

Keep the landed behavior apart from Q3. No additional launcher work is warranted by this report.

#### Why

The distinction between changing one folder and restoring a complete setup is useful. A new environment has a fixed
home, but I can still change my mind and restore a whole previous setup. Search fills the form without launching it.

The current implementation preserves the restrictions during Replace and Restart, explains keyboard refusals, and
removes misleading path-entry advice when the folder is fixed. The subsequent permission-warning change leaves the
ranking intact.

The three unrelated style warnings in the landing report have no demonstrated user consequence.

#### What the user would still run into

An old experimental container setup can still look selectable and explain that it supports Delete only when I try it.
Showing it disabled in both search and the Recent list would remove that surprise. It requires history from the retired
container feature, and selecting it leaves my draft untouched. I would leave that cosmetic improvement for the next
change to those rows.

A folder-only search can still return disabled choices. That makes the restriction discoverable without silently
redirecting an explicit folder search to an agent.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

In Replace with, Restart with, and new sandboxes or containers, launcher search now shows unavailable folder choices as
disabled, stops advising me to type a path when folders cannot change, and lets usable choices take Enter. Beyond the
"(Farhelm)" recent-setup match addressed in Q3, nothing else from this change gets in my way.

#### Decision

Nothing else needs to be done for this change beyond Q3; leave the rest as it stands.

#### Why

The executor’s sole open question is the parenthetical recent-setup match already handled in Q3. The only other item
noted in the landing report is three pre-existing Rust linter style warnings on `main` (`large_enum_variant`,
`err_expect` in `settings/recipes/draft_tests.rs`, and `cloned_ref_to_slice_refs` in tests). None was introduced by this
plan, none affects users or test validity, and none justifies a follow-up from this review. The landed ranking,
disabled-row rendering, click/keyboard refusal separation, and empty-message changes in `launcher/search.rs` and
`launcher/view/search.rs` are otherwise complete and well tested.

#### What the user would still run into

- In a fixed-folder mode on a connected host whose history loaded cleanly, a `folder:` query with no matches still says
  "No folder matches" rather than stating up front that folders cannot be changed (avoidable with a fixed-folder empty
  message; small because any matched row or typed path explains the restriction).
- In Replace with, searching a host’s name can still highlight that disabled host row (avoidable by skipping all
  disabled rows when preselecting; small because it is visibly disabled and one arrow key moves past it).

#### Doubts

None.

Option: A Confidence: confident Limits: small
