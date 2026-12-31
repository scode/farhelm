# Leftovers from showing filled setups and tab changes before launching

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of show-setup-before-launch
- Commit: 6f9eeb97b4edaed58d427e797ed1a08e5be6ccb7
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-31

## The question

After making the launcher ignore a separate Enter press or Launch click begun before a filled recent setup or switched
tab appears on screen, two questions remained:

- **Q1 (Truncated Custom permission label on recent rows):** On a recent-setup row in the launcher's side Recent list
  and in the compact search dropdown shown in a narrow window, "Permissions: Custom" sits at the end of a single
  truncated details line (unlike YOLO, which wraps as a red badge on the first line), so an ordinary model and effort or
  command wrapper prefix can cut it off. Should Farhelm keep a visible red Custom permission indicator on recent-setup
  rows, or leave them as is?
- **Q2 (Anything else — same-tab permission Undo):** When picking a template or recent setup raises permissions, Farhelm
  shows a permission warning with an Undo button that restores your earlier form. Clicking Undo when it switches between
  the Agent and Command tabs now ignores an Enter press or Launch click until the restored tab appears on screen,
  whereas Undo that stays on the same tab does not. Should same-tab Undo also require the restored form to appear first,
  or stay as is?

## As the user

- **Q1:** I open New and scan the Recent list to choose between two setups in the same folder: one using Guarded
  permissions and one using my own Custom permission flags. Because the model name and effort fill the grey details
  line, "Permissions: Custom" is cut off with an ellipsis, so the two rows look alike until I hover, highlight, or click
  them—whereas a YOLO row stands out right away with a red badge.
- **Q2:** After clicking a recent setup, picking one from search, or switching tabs via search or permission Undo, a
  separate Enter or Launch click begun before the updated form appears is ignored until the screen updates. Highlighting
  a recent setup with the arrow keys while the search box is empty still launches in one Enter press. Clicking Undo on a
  permission warning that stays on the same tab restores my earlier form right away without ignoring an immediate Enter
  press.

## Decision

- **Q1 — Confident:** Show a wrapping red "Permissions: Custom" badge on recent-setup rows in the side column where
  YOLO's badge appears, and in the compact narrow-window search dropdown show Custom in red while keeping long model and
  effort details from pushing the permission label out of view.
  - _Limits:_ Reading the exact custom flags still requires hovering, keyboard highlighting, or filling the form, and a
    wrapping badge can make a row taller (both necessary on compact rows). Safer permission modes (such as Guarded,
    Approve, Smart approve, or Chat) can still truncate behind long details (avoidable, small because they don't raise
    risk and appear on hover or fill).
- **Q2 — Tentative:** Leave everything else as is, keeping same-tab Undo on a permission warning without ignoring an
  immediate Enter press before the restored form appears (2-to-1 majority: the alternative was requiring the restored
  form to appear after every Undo, even on the same tab).
  - _Limits:_ After a same-tab Undo on a permission warning, an immediate Enter or Launch click fired before the screen
    updates can launch the restored form before it appears on screen (avoidable by guarding every Undo; judged small by
    the majority because it requires pressing within a single screen refresh and restores the safer form the user was
    just viewing, though Undo can still restore a different agent or first message).

## Why

- **Q1:** Farhelm treats Custom permission flags in the same high-risk tier as YOLO because the flags are unchecked, and
  the launcher footer beside Launch already displays `Permissions: Custom` in red. In the 250 px side column, even an
  ordinary model and effort cuts off `Permissions: Custom` at the end of the single details line, and in `recent_lines`
  (`launcher/view/search.rs`) `summary_before_permissions` has no `min_w_0().truncate()`, so long models can push the
  `.flex_none()` permission word out of the narrow popover. Extending `permission_presentation` (`launcher/recents.rs`)
  and `recent_lines` adds no new state and makes scanning consistent with YOLO.
- **Q2:** Commit `9ac6409b6` covers every requested path (`take_recent`, tab-changing `take_search_row` and
  `undo_escalation`, and `hook_question::wait_for_frame`), while explicitly excluding same-tab Undo. A and C conclude
  that reopening `#7499` for a sub-frame press after restoring a safer same-tab draft isn't worth the churn; B argues
  removing the `self.draft.tab != banner.escalation.undo.tab` check in `undo_escalation` is simpler and guards against
  an unexpected restored agent or first message.

## Where the members differed

- **Q1:** In Round 1, A chose to leave it as landed (safeguards already show permissions before launch), B chose a
  direct fix, and C chose a follow-up plan. In Round 2, A moved to C (accepting that the footer already marks Custom in
  red and `Permissions: Custom` avoids confusion with custom agents), C moved to C, and B moved to B because the narrow
  popover also needed layout attention. In Round 3, all three agreed on the exact visual design (`Permissions: Custom`
  wrapping red badge in the side column, and non-clipping red Custom in the narrow popover), differing only on process:
  B and C chose Option C (direct fix) while A chose Option B (small follow-up plan, citing the rule that new UI behavior
  goes through planning). The script reported `majority` on option letters, which the chair corrected to `confident`
  because all three agreed on what Farhelm should do and are confident in it.
- **Q2:** In Round 1 and Round 2, A and C held Option A (leave same-tab Undo as landed) while B held Option C (make
  every Undo wait). Nobody moved in Round 2, so Q2 settled as tentative (2-to-1 for Option A). Best argument against
  leaving it: Undo restores the entire previous draft including agent, first message, and wrapper, and removing the tab
  check simplifies the code.

## Members' answers

### Q1: A, first answer

#### As the user

I open New and scan the Recent list for a setup I use often. Two rows have the same agent and folder. One uses my own
permission flags, and the other is Guarded. The small grey details line runs out before it says which is which.

I'd be mildly annoyed. If I click a row, the form fills and a red `Permissions: Custom` label sits beside Launch. If I
arrow to it, my exact flags appear below the list. Either way I find out before anything starts.

#### Decision

Leave it as landed. The list can cut off the word "Custom", but Farhelm shows the custom permissions before you can
launch.

#### Why

The row helps you find a setup, and both ways of launching from it already show the permissions. The keyboard view gives
the actual flags, which say more than "Custom" would.

The brief needs two corrections:

- **Wide list:** the cutoff doesn't need unusually long details. The column is 250 px with 12 px text, so by my estimate
  an ordinary model name plus an effort can fill the line.
- **Narrow popover:** it already puts permissions before the wrapper and keeps that word from shrinking, so a long
  wrapper there isn't the cause.

A red chip like YOLO's would take only a few lines. It would also put a permanent danger mark on setups whose flags may
be restrictive, for people who chose them deliberately. That isn't worth a follow-up without a complaint.

#### What the user would still run into

Similar rows can look the same until you hover, highlight or click one. Nothing fundamental requires this. A chip or an
earlier position for permissions would remove it. Typical users don't use custom flags, and those who do lose a moment,
not work or safety.

#### Doubts

Farhelm treats Custom as seriously as YOLO, yet only YOLO gets a chip. Someone who values that consistency could
reasonably choose the small direct fix. I estimated the text width from the code and didn't see it on screen.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I scan the Recent list for one of two setups with the same agent, model and folder. One uses my own permission flags.
YOLO rows stand out in red, but this one doesn't, because the grey line runs out before it says "Custom". I can
highlight or click a row to check, but I'd like to see it while scanning.

#### Decision

Plan a small follow-up. Recent setups with custom permissions get a red `Permissions: Custom` badge on the first line in
the side column. In the narrow search list the same words appear in red and stay visible however long the model name is.

#### Why

An ordinary model and effort can fill the line, so people who use custom flags would see this often. Farhelm already
shows those words in red beside Launch, so the list would match.

It should be planned because it isn't an obvious correction. It changes how rows look in two layouts, no written rule
currently says the list must do this, and the maintainer hasn't ruled on it. The project's review rules send short
changes that need a product choice through planning, even when the council says to fix them now.

Keep the plan to one small change covering both lists, with a layout test for each. Test long model names, long wrappers
and the selected row. It needs no new state or launch behavior.

#### What the user would still run into

- Two Custom setups with different flags still need highlighting or hovering to tell apart. That is necessary, because
  arbitrary flags can't fit on a compact row.
- Some rows grow taller. That is the cost of not cutting the badge off, as with YOLO.
- Other permission names can still be cut off in the side column. Badges for them would remove this but add clutter, and
  few people would mind.
- The cutoff stays until the plan lands. Meanwhile, the permissions still appear before anything launches.

#### Doubts

The change is small enough that planning may cost more effort than the edit. If the maintainer approves the design while
reviewing this, doing it directly would also be reasonable.

#### What changed

I moved from C to B, on process only. I had treated "small and no new state" as enough for a direct fix. I then checked
the project's rule, which limits direct fixes to obvious mismatches with settled behavior, typos and equally clear
one-line changes. This is a new visible behavior in two layouts, so it doesn't qualify. C's best argument is that the
wording and mechanism already exist. That makes the plan short, but it doesn't settle the product choice for the
maintainer.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I sometimes run Codex in the same folder with different permissions. Two recent setups show the same agent, folder and
model, followed by an ellipsis. I want to pick the Guarded one. I can arrow through them and inspect the flags below the
list, but I’d expect the one with custom permissions to stand out just as YOLO does.

#### Decision

Give Custom the same visible red treatment as YOLO on recent setups. Keep the exact flags available below the
highlighted row and preserve direct Enter.

#### Why

The existing safeguards give me a chance to catch a mistake. They still make me inspect individual rows to tell which
setup needs that scrutiny. Farhelm treats Custom as YOLO because it cannot establish what the flags allow.

The brief overstates the narrow popover problem. It already gives the permission word separate, nonshrinking space. The
side column puts Custom at the end of the truncated line.

This is a small direct fix. Both layouts already use the same permission helper to decide whether to emphasize YOLO.
Include Custom in that decision, retaining its own name. The side column already has a wrapping chip and handles its
contrast when selected.

#### What the user would still run into

A chip can make a row taller. Two Custom setups still require inspecting their flags to distinguish them. Showing every
flag inline would make the list much harder to scan, and the highlighted details already support paging.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I use the same agent and folder with two different permission setups. The model and effort fill the details line, and I
can't tell which setup uses my custom flags. I can arrow through the rows to find out, but I'd expect to recognize the
permission difference as readily as I recognize YOLO.

#### Decision

Fix this directly. Show a wrapping red `Permissions: Custom` badge beside the agent name in the side column, and keep
Custom visible in red in narrow search results.

#### Why

Farhelm already treats Custom permissions as seriously as YOLO because it cannot establish what the flags allow. The red
label beside Launch establishes both the wording and the emphasis.

The side column already supports wrapping badges. The narrow popover needs its model and effort details to yield space
to the permission label. Neither change introduces new state or interaction rules.

Include layout tests that check the visible permission text in both views with long details, including highlighted rows.

#### What the user would still run into

A badge can make a row taller. Two Custom setups with different flags still require inspecting the flags individually.
Showing every flag inline would make the list harder to scan.

Other permission names can still truncate in the side column. Giving every mode a badge would add clutter for little
benefit.

#### Doubts

None.

#### What changed

I switched from B to C. I previously gave too much weight to choosing wording and checking layouts as reasons for a
separate plan. A's point that the existing footer wording resolves the ambiguity is persuasive. The narrow layout
correction and both layout tests belong in the same direct fix. There is no remaining design decision that warrants a
planning cycle.

Option: C Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I open New session and scan the Recent list in the side column to pick between two setups in the same folder: one with
normal permissions and one with Custom permission flags. Because I use a named model and effort or a wrapper command,
the details line cuts off with `…` before `Permissions: Custom` appears. A YOLO setup stands out immediately with a red
badge next to the agent name, so my normal and Custom rows look identical until I hover, arrow-highlight, or click them.

#### Decision

Plan a small follow-up to show a wrapping red indicator for Custom permissions on recent-setup rows—matching how YOLO is
shown—so long wrapper, model, or effort details never cut it off, in both the side column and the narrow search popover.

#### Why

Farhelm classifies Custom permissions in the same high-risk tier as YOLO because custom flags are unchecked, and the
launcher footer already highlights both in red. In the 250 px side column, even an ordinary model and effort or a short
wrapper truncates `Permissions: Custom` off the single details line.

Existing safeguards prevent blind launches—keyboard highlighting pins the scrollable flags box, and clicking or
searching now waits for the filled form—so this is a scannability and consistency gap rather than a blind-launch hole.
Still, anyone combining Custom flags with a model or wrapper hits it constantly, and the fix adds zero new state:
`permission_presentation` in `recents.rs` can treat Custom like YOLO for `recent_choice`'s wrapping title row, and
`recent_lines` in `search.rs` can let model details shrink so neither YOLO nor Custom clips in the narrow popover.
Planning a small follow-up (rather than a direct edit) gives room to choose an unambiguous label beside custom agent
names (e.g. `Permissions: Custom` vs `Custom`) and update layout tests and goldens.

#### What the user would still run into

- Safer explicit permissions (Approve, Smart approve, Chat) can still truncate behind long details. Nothing fundamental
  requires this, though badging them would clutter safe rows; typical users won't mind since they don't raise risk and
  appear on hover or fill.
- Reading the exact custom flags still requires hovering, highlighting, or filling the form—necessary because arbitrary
  flags can't fit on a compact row.
- A wrapping badge can add a second line to the row title—necessary to avoid clipping in a narrow column, matching YOLO
  and Experimental.

#### Doubts

Because blind launches are already prevented by the pinned flags box and the filled-form wait, leaving this alone until
users report it is also defensible.

Option: B Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I open New session and scan the Recent list in the side column to pick between two setups in the same folder: one with
normal permissions and one with Custom permission flags. Because I use an ordinary model and effort or a wrapper
command, the details line cuts off with `…` before `Permissions: Custom` appears. A YOLO setup stands out immediately
with a red badge next to the agent name, so my normal and Custom rows look identical until I hover, arrow-highlight, or
click them.

#### Decision

Make this a small direct fix: show a wrapping red `Permissions: Custom` badge on recent-setup rows in the side column
where YOLO's badge sits, and in the narrow search popover show Custom in red while keeping long model details from
pushing the permission label off the row.

#### Why

Farhelm treats Custom permissions as the same high-risk tier as YOLO because custom flags are unchecked, and the
launcher footer already uses the red `Permissions: Custom` label beside Launch. In the 250 px side column, even an
ordinary model and effort cuts off `Permissions: Custom` on the single details line, so anyone using Custom flags hits
this every time they scan the list.

This does not need a separate planning-queue cycle: the scope and wording are already settled and it adds zero new state
or interaction logic. `permission_presentation` (`recents.rs`) can include `LaunchPermission::Custom` so `recent_choice`
(`start.rs`) renders `Permissions: Custom` in its existing wrapping red chip (with selected-row contrast already
handled). In `recent_lines` (`search.rs`), wrapping `summary_before_permissions` in `min_w_0().truncate()` and keeping
`· Permissions:` together with the permission word in the `.flex_none()` child keeps long models from clipping either
the label or the permission word. Adding layout tests for both views completes the fix directly in one tiny PR.

#### What the user would still run into

- Safer explicit permissions (Approve, Smart approve, Chat) can still truncate behind long details. Nothing fundamental
  requires this, though badging them would clutter safe rows; typical users won't mind since they don't raise risk and
  appear on hover or fill.
- Reading the exact custom flags still requires hovering, keyboard highlighting, or filling the form—necessary because
  arbitrary flags can't fit on a compact row.
- A wrapping chip can occasionally add a second line to the row title—necessary to avoid clipping in a 250 px column,
  matching YOLO and Experimental.

#### Doubts

Because the pinned flags box and filled-form wait already prevent blind launches, leaving this alone until a user
reports it remains defensible, though the direct fix is cheap enough to be worthwhile.

#### What changed

I hold Option C. Member B's two reasons for preferring a plan—fixing narrow-popover truncation and picking unambiguous
wording—are both already straightforward inside a direct PR: `Permissions: Custom` is the exact wording already
established beside Launch, and keeping ` · Permissions: <word>` non-shrinking beside a truncating
`summary_before_permissions` in `recent_lines` is a ~5-line layout fix verified by two focused layout tests. Queueing a
full plan for a ~15-line display tweak with no state or architectural choices is unnecessary overhead.

Option: C Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I click a recent setup and press Enter straight away. If I'm too quick, nothing starts. I see the filled form and press
Enter again. When I arrow to a recent setup in the empty search field, one Enter still launches it.

I might briefly wonder whether my first Enter registered, but the form is in front of me and Launch is ready.

#### Decision

Nothing else needs to happen. Leave the rest as landed.

#### Why

The change does what was asked: you see what will run before a separate press can start it. The quick keyboard path
still works.

The code matches the report. Filling a recent setup, changing tabs through search, and using Undo across tabs all
require a new press. The conversation tracking question's "Launch without" button waits too. The release note already
explains pressing again.

The report's only other follow-up is website wording, which has its own workflow. The test failures it mentions were
setup mistakes in the new tests, since corrected. The landing checks passed.

#### What the user would still run into

A press made before the form appears is ignored without a message. Some wait is necessary, because Farhelm can't treat a
press as agreement to something not yet shown. A message isn't necessary, but the newly filled form already shows what
happened, and the gap is normally too short for most people to notice.

#### Doubts

On a very slow machine, an ignored Enter could feel like a dropped key. I relied on the recorded test results and didn't
run anything.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I switch agents, see the permission warning and click Undo. The form goes back to what I had a moment ago, and I press
Enter to launch it. I clicked Undo because I wanted that earlier setup. By the time I reach for Enter, it is normally
back on screen.

#### Decision

Leave the rest as landed. Undo that stays on the same tab doesn't need an extra wait.

#### Why

Undo on the same tab returns to a form the user recently had in front of them, with lower permissions than the one they
are rejecting. Launching it is what they would expect. Undo across tabs is different, because it can switch between
running an agent and running a command.

Pressing Enter before the restored form appears would need an unusually slow redraw. Even then, Farhelm launches the
setup the user asked to restore. The plan considered this case and deliberately left it out. Nothing since suggests that
people run into it.

#### What the user would still run into

- After Undo on the same tab, a very fast Enter could launch before the restored form is drawn. Nothing fundamental
  requires this. Removing it would take a small change to make every Undo wait, plus the same wait for an open
  conversation tracking question. A typical user wouldn't notice or be bothered.
- After a recent fill or tab change, a press made too soon is ignored and must be repeated. That is necessary, because
  the user hasn't yet seen what would run.

#### Doubts

Undo restores the whole form, including the first message, so someone who forgot what they had before could be surprised
during a long stall. Making every Undo wait would also be a simpler rule. If someone is already changing this code, that
would be reasonable to include.

#### What changed

My answer didn't change. B is right that Undo can bring back the agent, message and wrapper together, and that the fix
is small. But B's example needs an Enter before the next redraw, and what launches is the earlier setup the user just
asked for. That is too unlikely and too mild to reopen a choice the plan made on purpose.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I have a first message ready in Codex. I try a template that changes the agent and message, see the permission warning,
click Undo and immediately press Enter. I’d want to see which agent and message came back before anything goes out. I
wouldn’t expect that protection to depend on whether I visited the Command tab in between.

#### Decision

Extend the existing wait to every Undo on a permission warning, including when I stay on the same tab. Leave the other
launch behavior as landed.

#### Why

Undo restores the whole earlier form. Even on the Agent tab throughout, it can replace the agent, first message and
wrapper together. The warning describes the permission change. It doesn’t tell me everything that will come back.

The plan deliberately excluded same-tab Undo. I’d remove that distinction. The existing check already handles early
Enter, clicks begun before the change appeared and clicks released afterward. Applying it unconditionally on Undo
removes a special case. Any surviving conversation tracking question should observe the same wait as it does after a
recent fill.

Direct Enter on a visibly highlighted recent remains useful. There the user has already selected the setup that Enter
will launch.

#### What the user would still run into

Someone pressing Enter immediately after Undo may have to press again. Queuing that press would defeat the point of
seeing the restored form first. No extra confirmation or timed delay is needed.

#### Doubts

Someone deliberately undoing a switch may know exactly what will return. The cost to them is limited to presses begun
before the restored form appears.

Option: C Confidence: confident Limits: necessary

### Q2: B, final answer

#### As the user

I try a template that changes my agent and first message. The permission warning appears, so I click Undo and
immediately press Enter. I want to see which agent and message I'm about to send. Whether I visited the Command tab
along the way shouldn't matter.

#### Decision

Require the restored form to appear before accepting a separate launch after every permission Undo. Leave the other
behavior as landed.

#### Why

The earlier draft generally has safer permissions. That tells me nothing about whether its first message is the one I
intend to send or whether it uses the agent I expect. Undo restores the entire draft, and the warning describes the
permission change.

The existing presentation check can cover every Undo by removing the tab comparison. Reuse the recent-fill safeguard for
a conversation tracking question that survives the restoration. This needs no additional confirmation, timer or
remembered user action.

The report's other follow-up belongs to the website refresh.

#### What the user would still run into

Someone who already knows exactly what Undo restores may have to press Enter again if they're exceptionally quick.
Accepting that earlier press would defeat the opportunity to see the restored setup before launching.

#### Doubts

I expect the timing window to be short. The case for doing this rests on how little extra complexity it takes.

#### What changed

I still favor C. A and C correctly point out that the plan explicitly excluded same-tab Undo. That establishes that the
implementation fulfilled its scope. I would nevertheless remove the exception because a safer permission mode doesn't
make an unintended message harmless, and the simpler rule covers both cases.

Option: C Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

When I click a recent setup, pick one from search, or use search or permission Undo in a way that switches between Agent
and Command, an immediate Enter or Launch click waits until the updated form appears and succeeds on a fresh press.
Pressing Enter on a highlighted recent setup in the empty search field still launches directly.

#### Decision

Nothing else needs to happen beyond Q1; leave the rest of `show-setup-before-launch` as landed.

#### Why

Commit `9ac6409b6` cleanly covers every requested path—recent fills via click and search (`take_recent`), tab changes
from search (`take_search_row`) and permission Undo (`undo_escalation`), and an open conversation-tracking question's
"Launch without" action (`hook_question::wait_for_frame`)—while keeping direct Enter on a highlighted recent setup
intact. Specs, `TODO.md`, and the changelog fragment are updated, and landing verification passed 3,270 targeted tests
with no skips. The only other item noted in the report is updating the website docs at the next refresh, which is
already handled by the separate docs-refresh workflow and clearly covered by the updated spec and changelog fragment.

#### What the user would still run into

- An Enter or Launch click begun before the updated form appears is ignored and must be repeated—necessary to ensure the
  user sees what will run.
- Clicking Undo on the permission warning when it stays on the same tab does not wait for presentation before an
  immediate Launch press. Nothing fundamental requires this (bumping `launch_revision` unconditionally in
  `undo_escalation` would avoid it), but it restores a safer draft on the same tab and was explicitly excluded from this
  plan; a typical user won't run into or mind it.
- Website docs won't mention the post-fill wait until the next docs refresh—avoidable only by violating the
  separate-workflow rule, and small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

When I click a recent setup, pick one from search, or use search or permission Undo in a way that switches between Agent
and Command, an immediate Enter or Launch click waits until the updated form appears and succeeds on a fresh press.
Pressing Enter on a highlighted recent setup in the empty search field still launches directly.

#### Decision

Nothing else needs to happen beyond Q1; leave the rest of `show-setup-before-launch` as landed.

#### Why

Commit `9ac6409b6` cleanly covers every requested path—recent fills via click and search (`take_recent`), tab switches
from search (`take_search_row`) and permission Undo (`undo_escalation`), and a surviving conversation-tracking
question's "Launch without" action (`hook_question::wait_for_frame`)—while keeping direct Enter on a highlighted recent
setup intact. Specs, `TODO.md`, and the changelog fragment are updated, and landing verification passed 3,270 targeted
tests with no skips. Website wording updates belong to the separate docs-refresh workflow.

#### What the user would still run into

- An Enter or Launch click begun before the updated form appears is ignored and must be repeated—necessary so the user
  sees what will run.
- Clicking Undo on the permission warning when it stays on the same tab does not wait for presentation before an
  immediate Enter or Launch click (or a surviving tracking-question click). Nothing fundamental requires this—removing
  the tab check in `undo_escalation` and calling `wait_for_frame` would avoid it—but hitting it takes a sub-frame press
  right after Undo and only restores the safer draft the user was just viewing on that tab.
- Website docs won't mention the post-fill wait until the next docs refresh—small.

#### Doubts

None.

#### What changed

I hold Option A. Member B makes a real point: removing the `self.draft.tab != banner.escalation.undo.tab` guard in
`undo_escalation` is slightly simpler in code and also covers whole-draft fields like the first message, wrapper, and a
surviving tracking question on the same tab. Even so, hitting that gap requires pressing Enter or Launch inside a single
redraw frame right after clicking Undo, and the worst outcome is launching the safer same-tab draft the user was looking
at seconds earlier. Shipping another follow-up PR over `#7499` (itself a follow-up) for a sub-frame race with mild
consequences isn't worth the churn unless a user actually runs into it.

Option: A Confidence: confident Limits: small

## Maintainer review

Agreed without separate reasoning in the council box (on the plan picker, adopted the confident recommendation as a
direct fix rather than a separate plan).
