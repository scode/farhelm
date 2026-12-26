# What is left to do after adding Settings links beside messages?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of settings-links-at-control
- Commit: 90e39036849b454319f1f45a09af1f333d07e955
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Nine messages in the desktop app now have a button that opens Settings or Host settings directly at the control the
message names, keeping any session launcher draft intact. Six questions came out of reviewing what landed:

1. **Closing Settings after the unavailable recipe setup details warning.** Opening Settings from that warning's button
   with the keyboard and pressing Escape clears the warning and its button unconditionally, so keyboard focus moves to
   the closest remaining control—which can be Launch, where pressing Enter again could start a billed sandbox. Leave
   focus moving to the closest control, plan a follow-up, or fix it now?
2. **Re-registering a deleted custom agent.** The new button opens Add custom agent, which suggests an ID from whatever
   display name you type and leaves "Supports session resumption" off, without telling you the exact ID the old session
   needs. Leave it, plan a follow-up, or fix it now?
3. **Changed host identity wording for sandboxes and containers.** Sandboxes and containers rightly get no button to
   open Host settings because their address cannot be edited, yet their changed-identity message still advises either
   choosing Adopt or editing the SSH destination in Host settings. Leave it, plan a follow-up, or fix it now?
4. **Sign in hover help in the Hosts panel.** Unlike Update and the new Open Host settings button, the Sign in button's
   hover help can cover the next host row below it. Leave it, plan a follow-up, or fix it now?
5. **Broken screenshot-review tool check.** Farhelm's developers have an internal tool that photographs screens of the
   current desktop app to compare them side by side with the older browser-based app, using a hand-maintained list of
   screens to capture. One automated test for that tool already fails with 93 missing screens, stopping the tool from
   running and blinding the test to new mistakes. Leave it, plan a cleanup, or fix it now?
6. **Anything else in the report.** Does anything else raised by the report or landing notes need action?

## As the user

1. I press Launch for a sandbox, get an unavailable-details error, press Enter on Open Settings → Recipes, look around,
   and press Escape. If I press Enter again expecting to reopen Settings, I do not want Farhelm to start a paid sandbox.
2. I deleted a custom agent months ago and follow the new button from Restart with… to register it again. Because
   Settings covers the message and the form suggests an ID from the display name I type, I can save a new entry with the
   wrong permanent ID and find Restart with… still broken.
3. A sandbox reports a changed host identity and tells me to edit its SSH destination in Host settings—a field that does
   not exist for sandboxes—leaving me confused during a trust decision.
4. While scanning hosts in the sidebar that need attention, hovering Sign in hides the host right below it.
5. As a user I never see the internal screenshot comparison tool, though broken checks hide review regressions.
6. On a Mac, when I open Add host for a Tensorlake sandbox, click its upgraded Open Settings → Tensorlake button, save
   my API key, and press Escape, Add host still tells me to save a key with no way to refresh.

## Decision

1. **Launcher focus after closing Settings (confident): fix it now.** When closing Settings removes a sandbox refusal's
   Settings button while it held keyboard focus, send focus to the launcher's own Open Settings → Recipes button
   (keeping it visible for that return if needed) instead of Launch. Leave focus untouched if the user clicked with the
   mouse without moving focus there. A user ready to retry has to move deliberately to Launch; that is necessary so one
   Enter key cannot both stay safe and launch.
2. **Deleted custom agent ID and resumption (confident): plan a small follow-up.** Name the required ID wherever Restart
   with… explains the deletion—including the greyed Restart menu entry—and carry that ID into Add custom agent (as a
   visible reminder or default suggestion that does not trigger a "Discard unsaved changes?" prompt if the user leaves
   without typing, and never overwrites an existing draft) while keeping "Supports session resumption" an explicit
   choice and stating that sessions started from the Agent tab require it (unlike Command-tab sessions, which keep their
   own resume command). Naming the ID only in the message was turned down because Settings covers the launcher while
   typing, and pre-checking resumption was turned down because Farhelm cannot know whether the replacement command
   supports it. Users still re-enter the display name and command (necessary after deletion), and an old ID now reserved
   by a built-in agent cannot be reused (avoidable only by changing built-in naming, small).
3. **Changed host identity wording for managed hosts (confident): fix it now.** Wherever Farhelm cannot edit a host's
   SSH destination (sandboxes and containers), name only Adopt without advising the user to edit an SSH destination, and
   stop claiming that Adopt clears host-specific saved credentials and outbound tunnels that come from recipes rather
   than Host settings. Some rare errors worded by the helm still mention fixing the destination (avoidable by tailoring
   those helm errors to the kind of host, small).
4. **Sign in hover help placement (confident): fix it now.** Show Sign in hover help beside the sidebar in both the
   Hosts panel and the sidebar attention list, while keeping it below the button on the unreachable-session card in the
   main pane. The help briefly overlaps a sliver of the main pane while hovering (avoidable only by reserving permanent
   space, small).
5. **Broken screenshot-review tool check (confident): plan a cleanup.** Ask the maintainer first whether the
   side-by-side comparison page against the older browser-based app is still used: if not, retire that comparison page,
   its hand-maintained screen list, and its test while keeping the shared image-cropping helpers used by documentation
   screenshots; if it is still used, stop listing every reference screenshot by hand, repair the 15 screens whose
   capture steps wait for outdated text, and verify a real run. No user-visible limits.
6. **Anything else (confident): fix the macOS Add host refresh bug now.** Make Add host re-read the Tensorlake account
   whenever Settings closes regardless of keyboard focus, resolving the existing backlog entry, and spot-check the new
   buttons on a real Mac during normal Mac testing. Rare refusal messages worded by the helm stay without buttons
   (avoidable by having the helm identify which setting they refer to, small), and if you typed a checkout folder inside
   the launcher and then saved a default checkout folder in Settings instead, letting the newly saved Settings folder
   replace the unsaved field is expected.

## Why

- On Q1, the launcher already keeps an Open Settings → Recipes button and redirects focus there via `row_went` and
  `layers::return_instead_to` / `focus::recover_in_layer_to` when a snapshot build finishes. Reusing that exact pattern
  prevents a surprise billed launch after pressing Escape from Settings without risking draft loss on Cancel or Reset.
- On Q2, `restart_with_reason_from_catalog` shares `CustomRegistration::restart_refusal`, so fixing the shared refusal
  covers the greyed Restart menu item too. Keeping resumption unchecked respects that Command-tab launches carry their
  own resume command and Farhelm cannot verify support on a replacement binary. Because carrying the ID into Add custom
  agent without marking a clean form dirty reverses an out-of-scope note in the original plan, it fits a small plan.
- On Q3, `hosts/identity/phase.rs` already computes `HostKind::of(host).edits_destination()` right above `remedy()`, so
  branching the wording for managed-address hosts is tiny and fixes a misleading security warning directly.
- On Q4, `sign_in::Action` is shared across Hosts, attention rows, and the unavailable session card; setting sidebar
  placement for sidebar callers and `.help_below()` on the card aligns it with neighboring buttons in a few lines.
- On Q5, all 93 mismatches are newer goldens in `goldens.txt` missing from `docs/gpui/screenshot-scenes.json` (plus 15
  scenes waiting for obsolete text), and `scripts/gui-screenshot-batch.py` refuses to run at all until resolved while
  sharing helpers with `docs_shots.py`.
- On Q6, `hosts/add/tensorlake.rs` still re-reads the account only on `on_focus` of its Settings button, breaking the
  button this plan just upgraded to `Link::TensorlakeKey` on macOS. Switching it to observe `settings::Closings` is
  roughly 15 lines and closes `review_feedback_queue/mac-saved-key-not-noticed-in-add-host.md`.

## Where the members differed

- **Q3 and Q4:** All three members agreed from the start to fix both immediately.
- **Q1:** Member C initially favored leaving focus on the closest control because other refusals also disappear when
  fixed and nearby controls have their own Enter actions. In round 2, C joined A and B after noting that this warning
  clears unconditionally even on an unchanged Escape and that `recipe_build.rs` already provides a safe Recipes button.
- **Q2:** Member C initially favored an immediate message-only fix because pre-filling the Add form marks it dirty;
  Member A initially wanted resumption pre-checked. In round 2, all three converged on a small planned follow-up that
  names the ID everywhere, carries it cleanly into Add custom agent without dirtying an untouched form, and leaves
  resumption unchecked.
- **Q5:** Member C initially marked `other` (`unsure`) pending the maintainer's keep-vs-retire answer; in round 2 all
  three converged on Option B (plan a cleanup that starts with that question and preserves shared cropping helpers).
- **Q6:** Member A initially favored leaving the macOS Add host bug in the review queue; in round 2 A joined B and C to
  fix it now because it breaks the exact button this plan just upgraded on macOS. B also suggested keeping an abandoned
  unsaved checkout folder visible after saving one in Settings, which A and C rejected.

## Members' answers

### Q1: A, first answer

#### As the user

I press Launch for a new sandbox and I'm told that the recipe's setup details are unavailable. I press Enter on "Open
Settings → Recipes", look around and press Escape. The message is gone, and the highlight now sits on Launch. If I press
Enter to go back to Settings, I press Launch instead. Usually I'm asked first. If I've turned that question off, I may
get a sandbox I pay for.

#### Decision

Fix it now. After Settings closes, the highlight goes to the launcher's own "Open Settings → Recipes" button, which is
shown for this if it isn't there already. Enter then reopens Settings and never launches.

#### Why

A key I pressed for something else shouldn't spend money. Farhelm already promises this next door: when a snapshot build
finishes and its button disappears, even behind Settings, the highlight goes to that same button "so that pressing Enter
once more cannot start a sandbox". This is the same problem, and the code for moving the highlight exists.

The follow-up mustn't pick just any nearby control. Enter also launches from most launcher fields, including closed
lists like Recipe, so moving there would fix nothing.

An actual unwanted launch needs several unlikely things at once. The fix is still worth it because it is small and
follows a settled rule.

#### What the user would still run into

None. The message still disappears without a recheck, and the next Launch repeats it if it still holds.

#### Doubts

The problem was found by reading code, and nobody has tried it. A test should reproduce it first.

Option: C Confidence: confident Limits: none

### Q1: A, final answer

#### As the user

My sandbox launch is refused, and I press Enter on "Open Settings → Recipes". I look around and press Escape. The
message is gone and the highlight is on Launch. I press Enter to go back to Settings, and may start a sandbox I pay for.

#### Decision

Fix it now. When the button disappears while Settings is open, the highlight goes to the launcher's own "Open Settings →
Recipes" button, which is kept visible for this. The same goes for every sandbox or recipe refusal that has a Settings
button.

#### Why

I didn't choose Launch. The highlight moved there because the thing I was using disappeared. Turning off the question
meant that I trust my own press of Launch, not that any Enter may spend money.

Farhelm already has this rule for a finished snapshot build, including one that finishes behind Settings, and the pieces
to reuse exist. It avoids Cancel, Reset and the fields where Enter launches. It takes a few lines to keep the button
visible when no recipe lacks a snapshot.

#### What the user would still run into

If I'm ready to retry, I have to move to Launch or press its shortcut, because Enter reopens Settings. That is
necessary: one key can't both be safe here and launch.

#### Doubts

Nobody has reproduced the problem yet. A test should do that first.

#### What changed

My choice is the same, but it now covers more. C is right that fixing any other refusal also lands on Launch. To me that
is a reason to treat them all alike, not to leave this one. After a successful fix, Launch is ready to go, so a stray
Enter is more likely to start something. C's other strong point, that the nearby controls are unsafe too, rules out
those controls but not the Recipes button.

Option: C Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I tried to start a sandbox, got an error and opened Recipes with Enter. I looked around, pressed Escape, and pressed
Enter again expecting to get back to the recipe. Starting a paid sandbox would surprise me, even though I normally skip
the confirmation.

#### Decision

Fix this now. When the Settings button disappears while it has keyboard focus, return focus to a safe Recipes button
that keeps my draft intact.

#### Why

Turning off confirmation means I want a deliberate Launch to work immediately. It says nothing about where I expect
focus after inspecting an error.

The dangerous sequence requires several things to coincide. The details must arrive, creation without confirmation must
already have been authorized, and I must press Enter afresh. Holding Enter cannot launch.

But Farhelm already solves almost exactly this problem. When a snapshot build finishes and its button disappears, the
launcher keeps an Open Settings → Recipes button available and directs focus there, including when another dialog is
open. Reuse that behavior for disappearing sandbox repair buttons. Several seemingly harmless launcher fields also
launch on Enter, and Cancel or Reset could cost me my draft.

#### What the user would still run into

Someone ready to retry has to move deliberately to Launch. That is a reasonable consequence of keeping Enter safe here.
Preserve existing focus when I clicked without moving it.

#### Doubts

I couldn't establish which window sizes actually put Launch closest. The existing solution makes that uncertainty a poor
reason to leave the risk.

Option: C Confidence: confident Limits: none

### Q1: B, final answer

#### As the user

I tried to start a sandbox, got an error and opened Recipes with Enter. I looked around without changing anything,
pressed Escape, then pressed Enter to have another look. Starting a paid sandbox would surprise me, even though I
normally skip confirmation.

#### Decision

Fix this now. When a sandbox repair button disappears while it has keyboard focus, return focus to the corresponding
Settings button in the launcher, keeping that button available if necessary.

#### Why

Opting out of confirmation means I want a deliberate Launch to work immediately. It doesn't mean I want closing Settings
to put Launch under my finger.

An unexpected charge requires several things to coincide. But Farhelm already handles almost exactly this situation when
a snapshot build finishes. It keeps Open Settings → Recipes available and directs focus there, even when Settings covers
the launcher.

Use that approach for disappearing sandbox repair buttons generally. Returning to a field that also launches on Enter
would accomplish nothing. Cancel and Reset risk losing the draft.

#### What the user would still run into

The error about unavailable details still disappears without a recheck. The next deliberate Launch repeats it if
necessary. Keeping the Settings button available means I can also go straight back to investigate.

#### Doubts

The reported focus destination hasn't been reproduced interactively. Verify it with a keyboard test.

#### What changed

C persuaded me that the rule should cover the other sandbox repair buttons too. The existing snapshot behavior answers
the strongest objection about finding a harmless destination. There's no need to invent one or sacrifice the draft.

Option: C Confidence: confident Limits: none

### Q1: C, first answer

#### As the user

I'm starting a new sandbox in the session launcher, press Launch, and get told that recipe setup details are
unavailable, with a button to open Settings → Recipes. I navigate to that button with the keyboard, press Enter, check
Settings, and press Escape to come back. The warning and its button are gone, and keyboard focus sits on Launch with the
focus ring visible. If I intentionally turned off sandbox creation confirmation earlier and the details happened to
arrive meanwhile, pressing Enter again right away would start the sandbox I was already trying to launch. Otherwise it
either asks me to confirm creation first or repeats the warning.

#### Decision

Leave the current focus behavior as it is: when the warning button disappears after closing Settings, focus moves to the
closest remaining control just as it does everywhere else in Farhelm.

#### Why

Landing on Launch only risks an unexpected billed launch when six things line up at once: unavailable setup details,
keyboard navigation to the alert button, creation confirmation previously turned off, details arriving while Settings
was open, closing with Escape, and pressing a fresh Enter right after without noticing the focus ring (held keys are
already suppressed on close). By default, pressing Launch still opens the confirmation prompt starting on Cancel.

Special-casing only this refusal would also be inconsistent: fixing any other launcher refusal in Settings (a missing
key, invalid size, or small disk) removes the exact same button and lands focus in the exact same place. Unlike a
background snapshot build disappearing unprompted (`recipe_build.rs`), here the user just pressed Escape from Settings.
Moreover, the launcher has no clearly safer footer neighbor: Enter on Cancel discards the draft, Enter on Reset choices
clears selections, and Enter in text fields or on the dialog itself also launches.

#### What the user would still run into

If a user disabled creation confirmation, opened Settings from this button via keyboard, closed Settings, and
immediately pressed Enter without checking the visible focus ring, Farhelm could create the sandbox without asking if
details arrived meanwhile. Nothing fundamental requires this—`layers::return_instead_to` could steer focus to a
non-launching control like Cancel or Save as template—but every alternative brings its own stray-Enter risk, and the
scenario is narrow enough not to bother a typical user.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I'm starting a new sandbox in the session launcher, press Launch, and get told that recipe setup details are
unavailable, with a button to open Settings → Recipes. I navigate to that button with the keyboard, press Enter, look
around Settings without changing anything, and press Escape to come back. Because the message and its button vanish
unconditionally, focus jumps to Launch. If I press Enter expecting to reopen Settings—and I had creation confirmation
turned off while details arrived meanwhile—I start a billed sandbox by surprise.

#### Decision

Fix this immediately in a small PR: when closing Settings removes this refusal button while it had keyboard focus, move
focus to the launcher's own "Open Settings → Recipes" button (keeping it shown for that return if no build rows are
showing), leaving focus untouched when the user clicked without moving focus there.

#### Why

A and B refuted both of my Round 1 objections. First, unlike the other launcher refusals (which stay visible and keep
focus on their button if you press Escape without fixing anything), "Recipe setup details are unavailable" disappears
unconditionally on any Settings close, making an accidental second Enter much more plausible. Second, the launcher
already has a safe non-billing landing control right next door: `recipe_build.rs` already uses `row_went`, its
`open_settings` handle ("Open Settings → Recipes"), and `focus::recover_in_layer_to` specifically so disappearing build
rows never drop focus onto Launch or a launching field. Reusing that exact pattern in `Launcher::settings_closed` (only
when `open_fix` actually held focus, so mouse clicks on macOS don't inject an unexpected button) is tiny and keeps Enter
safe without risking a discarded draft on Cancel.

#### What the user would still run into

If the user did fix the recipe in Settings, they must move deliberately from "Open Settings → Recipes" back to Launch to
retry. Also, fixing one of the other sandbox refusals in Settings (such as an invalid size or small disk) still removes
its alert button and falls back to the closest control; that is avoidable with the same pattern, though much less
surprising after deliberately fixing the blocker.

#### Doubts

None.

#### What changed

Changed from A to C. Members A and B showed both that message 5 is uniquely hazardous (it destroys its own button even
on an unchanged Escape) and that `recipe_build.rs` already provides a safe "Open Settings → Recipes" landing control
whose Enter never launches or discards the draft.

Option: C Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I deleted a custom agent, and now I want "Restart with…" on an old session. Farhelm says to register it again and opens
the form. I type the name, save and return, and it still says that the agent was deleted. I have no idea that the ID had
to match. If I get that right, I'm next told to turn on resumption.

#### Decision

Plan a small follow-up. The message names the ID and says that session resumption must be on. When I come from its
button and haven't started another agent in the form, the form already has that ID filled in and resumption turned on. I
check it, add the name and command, and save.

#### Why

The new button leads people straight into this trap, and Farhelm knows the answer. Naming the ID only in the message is
the minimum, but Settings covers the message, so I'd have to memorize it.

The plan ruled out filling in the ID, so the maintainer should see that this reverses it. I think it's justified:
nothing is saved until I press Save, and the form already keeps an ID that was chosen deliberately. It touches the
message, the link and the form, so it deserves a plan rather than a quick patch.

It isn't urgent. Deleting an agent and then wanting "Restart with…" is uncommon, and plain Restart can still work from
the session's saved command.

#### What the user would still run into

I have to enter the name and command again. That is necessary, because I deleted the registration that held them. If I
had already started another agent in the form, I'd copy the ID from the message myself. That is needed to protect what I
typed.

#### Doubts

The maintainer may prefer only the wording. That would still be a clear improvement.

Option: B Confidence: confident Limits: necessary

### Q2: A, final answer

#### As the user

I deleted a custom agent and now want "Restart with…" on an old session. I'm told to register it again. I type its name,
save, and nothing has changed, because the ID had to match and can't be edited afterwards.

#### Decision

Plan one small follow-up. Every message about the deleted agent names the ID, including the one on the greyed Restart
menu entry. "Add custom agent", opened from the message's button, already has that ID filled in, and leaving without
typing anything doesn't ask about unsaved changes. Resumption stays my choice, and Farhelm says when this session needs
it.

#### Why

**Message only, or also the form?** Settings covers the message while I fill in the form, so the message alone makes me
memorize an ID. That is worse than it needs to be, since Farhelm knows the ID.

**Does filling it in cause a needless question?** As the form works today, yes: any ID counts as an unsaved change. The
follow-up should treat the filled-in ID as the form's starting point. If that proves awkward, a line in the form that
names the ID is a good second choice.

**Resumption:** Farhelm can't know whether the program supports it, so it shouldn't tick the box for me.

This is older behavior and uncommon, so it can wait for a plan. Doing the wording now and the form later would mean two
rounds for one problem.

#### What the user would still run into

- I enter the name and command again. That is necessary, because I deleted them.
- If I had already started another agent in the form, I copy the ID myself. That protects what I typed.
- If the old ID has since become reserved for a built-in agent, I can't use it again. Nothing but Farhelm's own naming
  requires that, but it is very rare, and the message can say so.

#### Doubts

The approved plan ruled out filling in the ID, so the maintainer should confirm this.

#### What changed

I no longer want resumption turned on in advance. B is right that Farhelm would be claiming something it doesn't know,
and that sessions started from a command need only the ID. B also noticed the greyed menu entry, where many people will
meet this without any button. C's point about unsaved changes is correct and changes how the ID should be filled in, but
not whether it should be.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I deleted an agent registration months ago. Now I want to restart an old conversation with different settings. I
remember the program and its display name. I have no reason to expect that recreating those could leave Restart with…
unavailable because I chose a different ID.

#### Decision

Plan a follow-up that names the exact required ID wherever Restart with… explains the deletion, including the disabled
menu entry. Carry that ID into Add custom agent and explain when Supports session resumption is required.

#### Why

The ID becomes fixed on saving. Discovering the mistake afterwards means doing the registration again. The session list
can already show the old ID, but nothing tells me that this is the value I must reproduce.

The usual agent-launch case can be refused before the editor even opens. Putting guidance solely behind its new button
misses that case.

There is also a distinction the brief overlooks. An agent launch needs the resumption capability. A Command launch
naming the registration uses its own resume command and checks that the registration exists. Giving both the same
checkbox instructions would be misleading.

Keep the capability an explicit choice. Farhelm cannot know whether the replacement executable really supports it.

#### What the user would still run into

An old ID that subsequently became reserved cannot be registered anew. Explain that directly and point to ordinary
Restart when available. Supporting recreation would require resolving conflicts with built-in agent names. This affects
registrations predating such a name change that were subsequently deleted.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I want to restart an old conversation with different settings. I follow the instruction to register the deleted agent
again. Settings covers the message, and the form suggests an ID from the display name I type. I'd reasonably assume that
suggestion works. After saving, I discover the ID is permanent and the session still won't restart.

#### Decision

Plan a small follow-up. Name the required ID wherever Restart with… explains the deletion, including the disabled menu
entry. On the linked Add custom agent page, show that ID and use it as the suggestion when I type the name. Leave
Supports session resumption an explicit choice and explain when it's required.

#### Why

The form already suggests an ID as I type. Using the known ID for this particular entry point avoids transcription
mistakes without making an untouched form look edited. Preserve any deliberate edits.

An Agent launch requires resumption support. A Command launch naming the registration supplies its own resume command.
Automatically enabling resumption would declare a capability that the replacement program might lack.

#### What the user would still run into

An old ID subsequently reserved for a built-in agent cannot be registered again. Explain that before sending me to the
form. Supporting that case would require resolving the naming conflict. It affects registrations predating such a
reservation that were later deleted.

#### Doubts

None.

#### What changed

C identified a real problem with prefilling an otherwise untouched form. Deferring the suggestion until the user types
removes it. A's observation that Settings covers the message convinced me that wording alone still leaves unnecessary
work.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I try to use "Restart with…" on an older session whose custom agent I deleted earlier. Farhelm refuses and gives me an
"Open Settings → Custom agents" button. I click it, expecting to fix the problem, and land on an empty "Add custom
agent" form. I type a display name, save, and come back—and Restart still refuses with the exact same error, because I
didn't know the exact internal ID the old session requires (and once saved, an agent's ID cannot be edited). Even if I
guessed the ID right, nothing reminded me to turn on "Supports session resumption", forcing a second trip back into
Settings.

#### Decision

Fix this immediately in a small PR: in both deleted-agent restart refusals, name the exact custom agent ID required to
re-register it, and for Agent-tab restarts also state that "Supports session resumption" must be turned on.

#### Why

Now that the refusal puts a button straight to "Add custom agent" in front of the user, omitting the required ID turns
that shortcut into a trap—and because saved custom agent IDs are immutable, a wrong guess forces deleting and recreating
the entry.

The launcher already holds the exact ID at both refusal sites (`custom_registration.rs` for Agent-tab restarts, which
also require resumption, and `request.rs` for Command-tab restarts, which carry their own resume command and only need
the matching ID). Including the ID in the message is a tiny, self-contained change with no new state, whereas prefilling
the ID field in Settings would immediately mark the Add form dirty and trigger the "Discard unsaved changes?" prompt if
the user just pressed Escape.

#### What the user would still run into

Because Settings opens over the launcher, the refusal message is covered while filling in the Add custom agent form, so
the user must remember or copy the ID first (up to 32 ASCII characters). Showing a non-editable reminder banner inside
Add custom agent without dirtying the draft would remove that step, but for a short ID and a niche recovery flow it is a
small inconvenience.

#### Doubts

A sensible person could argue for showing the needed ID right inside the Add custom agent page as well, since Settings
covers the launcher while you type.

Option: C Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I deleted a custom agent earlier and now want to use "Restart with…" on an older session that ran it. Usually I hit the
refusal right in the Restart menu, where "Restart with…" is greyed out, or in the dialog if it was already open. Neither
place tells me the exact ID the session requires. If I follow the new "Open Settings → Custom agents" button, Settings
opens over the launcher and hides the refusal message, leaving me to guess the ID—and once saved, a custom agent's ID
cannot be changed. For an Agent-tab session, I also need "Supports session resumption" enabled, whereas a Command-tab
session carries its own resume command and only needs the matching ID.

#### Decision

Plan a small follow-up that names the required ID everywhere a deleted custom agent blocks "Restart with…" (including
the greyed Restart menu item), explains that "Supports session resumption" is required only for Agent-tab restarts while
keeping that checkbox an explicit user choice, and carries the ID into "Add custom agent" (either as a non-dirtying
baseline when the form is empty or as a visible reminder banner) without overwriting an existing draft.

#### Why

Member B's check of `launcher/entry.rs` shows `restart_with_reason_from_catalog` reuses
`CustomRegistration::restart_refusal`, so fixing the shared refusal fixes the greyed menu entry too, and distinguishes
Agent-tab launches (`custom_registration.rs`, which require `supports_resumption`) from Command-tab launches
(`request.rs`, which keep their own resume command). Keeping resumption unchecked by default is right because Farhelm
cannot know whether the replacement command supports `--resume <id>`, and pre-checking it would mislead Command-tab
users.

Because Settings covers the launcher's refusal message, carrying the ID into Add custom agent avoids making users
memorize it—but doing so cleanly (without marking a clean form dirty so Escape triggers "Discard unsaved changes?",
without clobbering an in-progress draft, and reversing the original plan's explicit out-of-scope note) warrants a small
plan rather than a quick patch.

#### What the user would still run into

The user must still re-enter the display name and command (necessary, because the deleted registration is gone). If an
old ID has since become a reserved built-in name, it cannot be re-registered and Farhelm should say so directly
(necessary to avoid conflicting with built-in harnesses; plain Restart still works when a saved resume command exists).
An existing unsaved Add draft won't be overwritten (necessary to protect typed work).

#### Doubts

The maintainer may prefer a lighter non-editable reminder inside Add custom agent over pre-filling the ID field, which
the plan can settle cleanly.

#### What changed

Changed from C to B. Member B's check of the disabled Restart menu entry and the Agent-vs-Command resumption
distinction, plus A and B's point that Settings covers the launcher's message, convinced me a small planned follow-up
that carries the ID cleanly without dirtying the form is better than a message-only patch. I agree with B over A on
keeping "Supports session resumption" an explicit choice.

Option: B Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

One of my sandboxes says that it reports a different identity. I'm told to choose Adopt or fix its SSH destination in
Host settings. I open Host settings and there is no SSH destination. I wonder whether I'm in the wrong place. This
should be rare, but it comes when I'm already worried about the machine.

#### Decision

Fix the wording now. Where the SSH destination can't be edited, the message names only Adopt and what adopting does
there.

#### Why

Advice that can't be followed wastes my time when something is already wrong. Farhelm already knows which hosts have an
editable destination, because it uses that to decide who gets the new button. The text should use the same test, which
also covers this computer's own entry.

Fix the pattern in the same change. The messages for a host that doesn't report its identity, and for a duplicate host,
also suggest changing the SSH destination regardless of the kind of host. The Adopt text also warns about saved
credentials and outbound tunnels, which can't be set up in Host settings for sandboxes and containers. That part should
go if it doesn't apply to them.

It is a few sentences and a test, so a separate plan would cost more than the fix.

#### What the user would still run into

Some errors worded by the helm also say "adopt the new identity or fix the destination". Nothing fundamental requires
that. Removing it means that the helm takes the kind of host into account in that text. A typical user would rarely see
it, since it takes the same rare state plus an action that fails because of it, and Adopt is still named first.

#### Doubts

I couldn't establish how a sandbox would get into this state in ordinary use.

Option: C Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

A sandbox I recognize suddenly reports a different identity. I want to check whether it is still mine before accepting
it. Being told to change an address that I cannot find makes me wonder whether I've missed something. I might eventually
choose Adopt simply because it's the only instruction I can follow.

#### Decision

Fix the message now in both Hosts and the unavailable session view. For a sandbox or container, explain that Farhelm
manages the address and advise adopting only if I recognize and trust the replacement.

#### Why

The existing text gives impossible advice at a decision with real consequences. It also says that adoption clears saved
credentials. That needs qualification here. Ordinary SSH hosts have their own credential choices, while sandboxes and
containers get theirs from recipes. Adopting a replacement does not erase those recipe choices.

Keep the warning about permissions resetting and explain that the replacement can receive the recipe's credentials. Make
the Adopt menu's help agree.

Farhelm already knows which hosts allow destination edits. Use that distinction wherever it gives this advice, including
duplicate and unverified identity messages. Ordinary SSH hosts should retain the destination repair option.

#### What the user would still run into

If I don't recognize the replacement, I may have to investigate outside Farhelm before proceeding. A different identity
alone cannot tell Farhelm whether the replacement was intended. Leaving the connection blocked is appropriate.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

My sandbox or container reports a different host identity than the one Farhelm recorded. I open its details in the Hosts
panel or look at the card over an unreachable session. Farhelm warns that it won't connect until I adopt the new host or
fix the address, and tells me to choose Adopt from the host's menu or fix its SSH destination in Host settings. If I
hesitate to Adopt and go to Host settings to check the SSH destination, there is no SSH destination field there at
all—Farhelm gave me advice I cannot follow.

#### Decision

Fix this immediately in a small PR so hosts whose address Farhelm manages (sandboxes and containers) mention only Adopt
in both the explanation and remedy lines, without advising the user to fix an address or SSH destination—and without
claiming Adopt clears SSH-only credentials and tunnels.

#### Why

Telling a user to edit a setting that does not exist for that host wastes their time and undermines trust in the
warning, especially right when they are deciding whether to trust a changed host identity.

In `hosts/identity/phase.rs`, `fixed_in_settings(host)` already checks `HostKind::of(host).edits_destination()` right
above `remedy()`. Both `evidence()` ("adopt the new host or fix the address") and `remedy()` ("or fix its SSH
destination in Host settings", plus "clears its saved credentials and configured outbound tunnels") can branch on that
same host-kind information, since both `detail_lines` and `session_pane/unavailable.rs` already have the `HostView` in
hand. The fix is tiny and unambiguous, so planning overhead isn't warranted.

#### What the user would still run into

Two other rare host states (`IdentityUnverified` and `Duplicate`) still mention changing the SSH destination in
`remedy()`. Nothing fundamental requires keeping that wording for managed-address hosts—checking `edits_destination()`
in those two arms as well would remove it—though a typical sandbox or container user would rarely encounter either
state.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

Several of my hosts need me to sign in. I point at Sign in on one, and its help covers the host below, which I wanted to
read or click next. I move the mouse away and it's gone. It's a small annoyance, but the buttons next to it don't do
this.

#### Decision

Fix it now. In the Hosts panel, the help for Sign in appears beside the sidebar, like the help for Update.

#### Why

Farhelm's own rule already says that help for host rows and for the attention rows in the sidebar appears at the
sidebar's right edge. So this is a slip, not an open design question, and the fix is tiny.

One thing to watch: the same Sign in button also appears on the card over an unreachable session, where the rule wants
help below the button. The placement has to depend on where the button is drawn, and can't simply be changed for all of
them.

The same change should check the buttons in the attention rows, including their Sign in and Answer. From the code, their
help doesn't seem to ask for the sidebar's edge either, although the rule covers them.

#### What the user would still run into

None.

#### Doubts

I read the code and didn't see it on screen. The attention rows may get their placement in a way that I missed.

Option: C Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I have several hosts needing attention. I pause over Sign in to see what it does while reading down the list. Its help
hides the next host, so I move the pointer away to continue reading. It's a minor interruption that the neighboring
buttons avoid.

#### Decision

Fix it now. Show Sign in help beside the sidebar in Hosts and apply the same placement to the corresponding Sign in or
Answer action in the sidebar's attention list.

#### Why

I'm often comparing hosts when I hover over an action. Keeping the list readable is useful, and there's already a
consistent placement for these controls.

The actual sign-in question already opens beside its button. Its short hover help is a separate piece of UI and still
uses ordinary placement. The shared button also appears on an unavailable session's card, where the help belongs below
the action. Make placement depend on where the button appears.

This is small enough that scheduling a separate round of design work seems harder to justify than correcting it
directly. Check keyboard focus as well as pointer hover.

#### What the user would still run into

The help temporarily covers a little of the main pane. It disappears when I move away. Avoiding all overlap would
require reserving space or laying out the window again for transient help. Neither seems worthwhile when I'm reading the
sidebar.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

An SSH host needs sign-in, so I see a Sign in button in the Hosts panel (or Answer in the sidebar's attention list).
When I hover over it to see what it does, the tooltip drops right over the host row below it, blocking the next host
from view—unlike Update, Resume, Details, the menu button, and the new Open Host settings button right nearby, whose
hover help appears cleanly beside the sidebar.

#### Decision

Fix this immediately in a small PR so Sign in's hover help appears beside the sidebar in both the Hosts panel and the
attention list, while keeping it below the button on the unreachable-session card in the main pane.

#### Why

SSH sign-in is a common everyday interaction, and covering adjacent sidebar rows violates the existing sidebar rule
(`R-WN3S5`) that every neighboring control already follows.

Inspecting `sign_in.rs` shows `sign_in::action` is shared across three callers: the Hosts panel (`hosts.rs`), the
attention list (`session_list/attention.rs`), and the unreachable-session card (`session_pane/unavailable.rs`). Unlike
`hosts/update.rs`, `hosts/lifecycle.rs`, `hosts/settings.rs`, and the other buttons in `attention.rs`, `sign_in::Action`
omits `.ring_radius(...)` (which opts into beside-sidebar placement) and doesn't set `.help_below()` on the session card
(`R-RKT1Z`). Fixing the shared `sign_in::Action` placement for all three call sites is a few lines plus tests, fixes the
pattern rather than just one instance, and needs no planning overhead.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q5: A, first answer

#### As the user

I can't come up with a situation where someone using Farhelm would notice. This only concerns the people and agents who
build it.

#### Decision

Plan a cleanup that removes the cause: the review page should take its list of reference pictures from the place that
already records them, instead of from a second list kept by hand. If the maintainer no longer uses this page, remove the
page and its test instead.

#### Why

I compared the two lists. All 93 problems are the same: a reference picture exists but was never added to the second
list. No entry is wrong or outdated. Adding 93 entries by hand would pass the test today, and it would fail again after
the next forgotten picture.

The brief understates one thing. The tool refuses to run at all with an incomplete list, so the page itself is broken,
not only its test. That nobody seems to have fixed it suggests that it is hardly used. It was made to compare the new
desktop app with the old one, so it may have done its job. The separate check that compares every screen with its
reference picture works and passed for this plan.

The cleanup should also cover the queued finding that 15 scenes in the same file wait for text that the app no longer
shows. That makes it too much for a quick patch, and nothing is urgent.

#### What the user would still run into

None.

#### Doubts

I don't know whether the maintainer still uses the page. If not, removing it is the better outcome.

Option: B Confidence: confident Limits: none

### Q5: A, final answer

#### As the user

Nobody using Farhelm would notice. It affects only the people and agents who build it.

#### Decision

Plan a cleanup, and ask the maintainer one question when planning it: do you still use the page that compares the new
app with the old one?

- **If not,** remove the page, its list of screens and the tests that serve only them. Keep the picture-handling code
  that other tools share.
- **If so,** let the page find reference pictures by itself instead of from a list kept by hand, fix the 15 screens that
  wait for old wording, and run it once for real.

If there is no clear answer, do the second.

#### Why

All 93 problems are missing entries, mostly for screens that the old app never had. Adding them by hand would work until
the next forgotten one. The page refuses to run in this state, so it has been unusable without anyone fixing it, which
suggests that it is little used.

Removing the whole script would be a mistake. The tools for the docs screenshots, the README video and the reference
pictures load parts of it.

Either answer leads to a planned cleanup, so this is Option B. The question decides what the cleanup contains, not
whether it happens.

#### What the user would still run into

None.

#### Doubts

Only the maintainer knows whether the page is still used.

#### What changed

I kept B, but the recommendation is more concrete. C pointed out that other tools share parts of the script, and I
confirmed it. I agree with C's substance and disagree only that it needs `other`. I'd go further than B, because keeping
the hand-made list and checking it more often still leaves a second list to maintain.

Option: B Confidence: confident Limits: none

### Q5: B, first answer

#### As the user

As someone using Farhelm, I wouldn't encounter this directly. As someone reviewing a change to the interface, I'd want
to see the affected screens together. Today I couldn't even generate that review page.

#### Decision

Plan a dedicated cleanup that restores the screenshot batch, including its catalog check and the outdated instructions
for reaching screens. Make catalog omissions visible when new reference pictures are added.

#### Why

The brief understates the problem. I counted 395 distinct reference picture names in the manifest and 302 in the
catalog. All 93 differences are missing catalog entries. Both capture and page generation reject the catalog through the
same validation that fails the test.

Adding those entries gets past that refusal. It doesn't establish that the batch works. A separate review already
identified 15 scenes waiting for obsolete wording. I confirmed examples where the launcher and template editor now
display different text.

Repair the catalog without weakening its checks, reconcile those waits, and verify a real batch. The ordinary picture
comparisons passed independently, so there's no reason to hold up the Settings change.

#### What the user would still run into

A passing catalog check can't establish that every interaction still reaches the intended screen. A real capture
exercises those steps. Running that on every unrelated change would be disproportionate, but the inexpensive catalog
check belongs alongside changes to the picture manifest.

#### Doubts

I checked the committed lists and sample waits without running the tool. There may be additional capture failures once
the catalog loads.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I wouldn't encounter this in Farhelm. As someone reviewing interface changes, I'd want to know whether I can still
generate the comparison page. Currently I can't.

#### Decision

Plan a cleanup. First establish with the maintainer whether the old-app comparison page still serves a purpose. Retire
it if it doesn't. Otherwise, derive the picture inventory automatically and repair the obsolete capture instructions.

#### Why

All 93 discrepancies are pictures missing from the manually maintained catalog. The tool refuses both capture and page
generation when that catalog is incomplete. Hand-adding the entries would restore today's inventory while preserving the
reason it broke.

If the page stays, use the existing picture manifest as the inventory and keep hand-written titles and old-app
comparisons where they add information. Address the 15 scenes already flagged for obsolete text waits, then verify an
actual batch.

If the page goes, preserve the shared image and window-sizing helpers and their tests. Documentation screenshots, GUI
automation and other tooling use them. The independent check comparing the desktop app with its reference pictures
should remain either way.

#### What the user would still run into

None.

#### Doubts

I don't know whether the maintainer still uses the comparison page. That determines which cleanup to perform.

#### What changed

C identified an important dependency that retirement must preserve. I agree with asking about continued use first. This
still maps to B because the recommendation is to schedule a cleanup with that question as its first decision. Neither
outcome justifies leaving a required check permanently broken.

Option: B Confidence: confident Limits: none

### Q5: C, first answer

#### As the user

As someone using Farhelm, I never see this—it is purely an internal developer script and test for building visual
comparison pages.

#### Decision

Do not leave a validation test permanently failing, and do not blindly backfill 93 entries until the maintainer confirms
whether the old-app comparison batch is still used. Either retire the old-app comparison catalog check (keeping only the
image-cropping helpers and tests that docs screenshots rely on), or update the check in a small follow-up so new
non-parity goldens do not require manual mirroring in `screenshot-scenes.json` and stop drifting.

#### Why

Inspecting the 93 mismatches in `docs/gpui/screenshot-scenes.json` shows zero stale listings and 93 unlisted goldens in
`goldens.txt`: 88 `direct-agent-*` scenes, 3 voice scenes, `launch-progress`, and `launcher-new-sandbox-builds`. Almost
all of them are post-migration features that never existed in the old browser app.

Meanwhile, `test-gui-screenshot-batch.py` is listed in `.agents/run-all-tests.md` and `.agents/validation.md`, and
`scripts/gui-screenshot-batch.py`'s PNG-cropping helpers are shared with `docs_shots.py`. Leaving the test permanently
red trains agents to ignore failures and hides real breakage; mechanically hand-adding 93 JSON entries just guarantees
it drifts again on the next feature. Fixing the cause means either retiring the old-app parity batch or dropping its
requirement that every golden in `goldens.txt` be manually listed in `screenshot-scenes.json`.

#### What the user would still run into

None.

#### Doubts

Only the maintainer knows whether side-by-side comparison batches against the old app are still actively used or ready
to retire.

Option: other Confidence: unsure Limits: none

### Q5: C, final answer

#### As the user

As someone using Farhelm, I never see this—it only affects the internal review script and test that generate
side-by-side comparison pages against the old app.

#### Decision

Plan a small follow-up cleanup. First confirm with the maintainer whether the old-app comparison batch is still used: if
not, retire the comparison batch page, scene catalog, and catalog test (keeping only the image-cropping helpers and
tests that docs screenshots depend on). If it is still used, stop requiring every golden in `goldens.txt` to be manually
mirrored in `screenshot-scenes.json` (read goldens directly from the manifest and keep optional reference links only
where an old-app reference exists), repair the 15 stale scene text waits, and verify a real batch run.

#### Why

All three members verified the same root cause: `gui-screenshot-batch.py` refuses to run because 93 newer goldens (88
`direct-agent-*`, 3 voice, `launch-progress`, `launcher-new-sandbox-builds`—nearly all post-migration features that
never existed in the old app) aren't listed in `docs/gpui/screenshot-scenes.json`, and 15 app scenes also wait on
obsolete text. Leaving a test from `.agents/run-all-tests.md` permanently failing masks real breakage, while hand-adding
93 entries guarantees drift on the next feature. A dedicated cleanup plan addresses both the keep-vs-retire question and
the stale waits together without rushing an immediate patch.

#### What the user would still run into

None.

#### Doubts

Only the maintainer knows whether the old-app comparison batch is still actively used or ready to retire.

#### What changed

Changed from `other` (`unsure`) to `B` (`confident`). All three members converged on the same diagnosis and cleanup
scope; mapping to Option B cleanly queues the cleanup while putting the maintainer's keep-vs-retire decision first
before anyone edits 93 entries.

Option: B Confidence: confident Limits: none

### Q6: A, first answer

#### As the user

The buttons take me to the right setting and bring me back with my draft intact. On a Mac, I'd expect to press Escape
and keep typing where I was. If I type a checkout folder in the launcher and then save a different one in Settings, I
expect the saved one to count.

#### Decision

Nothing else needs to be planned. The next time the maintainer uses a Mac build, they should click a few of these
buttons, close with Escape and start typing.

#### Why

**Mac clicks:** tests imitate them and pass. If one failed, I'd have to click once before typing. That is worth a look,
not a plan.

**The typed folder:** the field goes away only when a folder has been set. It asks for the same setting that I just
saved in Settings, so my newer answer replaces the older one. If I open Settings for something else, the field stays.

**Add host still asking for a key on a Mac:** this is a real problem, and it's already in the review queue with high
priority. A second record wouldn't help.

**Messages worded by the helm:** they still say what to do. Buttons there would mean changing what the helm and the app
send each other, for little gain.

**Docs:** nothing on the pages became wrong, so the next refresh is soon enough.

#### What the user would still run into

- Messages worded by the helm have no button. Nothing fundamental requires that. Removing it means that the helm also
  tells the app which setting is meant. Most users can follow the words.
- The Add host problem on a Mac stays until its queued fix. It is older than this plan and not a result of this
  decision.

#### Doubts

Nobody has tried the buttons on a real Mac.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I'm on a Mac, adding my first Tensorlake sandbox. Add host says that I need an API key. I click its button, land right
on the key field, save and press Escape. Add host still says that I need a key. I'd think that saving had failed, and
clicking the button again wouldn't help.

#### Decision

Fix this now, from the entry that is already in the review queue, and remove that entry. Add host checks for the key
whenever Settings closes, however the button was pressed. Nothing else in the report needs work, apart from trying the
buttons once on a real Mac.

#### Why

This is the ordinary way to set up Tensorlake on a Mac, with nothing on screen that explains the way out. The plan's
promise was that a button takes you to the setting and Farhelm notices the fix. It improved this very button and kept
that promise in the launcher, but not here.

The fix is small and the launcher shows how. An existing test already goes through the Mac case but deliberately doesn't
check whether Add host looks for the key again. It should.

The typed checkout folder needs nothing. The field goes away only once a folder is set, and it asks for the same setting
that I just saved in Settings. I replaced my earlier answer myself, so keeping the old text around, as B suggests, would
add clutter for something I no longer want.

#### What the user would still run into

Messages worded by the helm still have no button. Nothing fundamental requires that. Removing it means that the helm
also tells the app which setting is meant. These messages are rare and say what to do.

#### Doubts

The bug was found by reading code, and nobody has tried it on a Mac.

#### What changed

I switched from A to B. I had said that a second record wouldn't help, which is true but beside the point. B and C are
right that the question is when to fix it. A first-time setup that appears broken on a Mac shouldn't wait for ordinary
triage when the fix is known, small and part of what this plan set out to do.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I'm adding my first Tensorlake sandbox on a Mac. I click the button asking for an API key, save the key and close
Settings. Add host still tells me to save one. I'd suspect the save failed. Switching host types and back would never
occur to me.

#### Decision

Fix the already-recorded Add host problem now. Refresh the form whenever Settings closes after following its link,
regardless of where keyboard focus returns. Include a check of the Mac click-and-Escape path.

#### Why

This defeats the purpose of taking me straight to the missing setting. The existing Mac-style test checks focus but
deliberately leaves the account refresh unchecked. The launcher already observes Settings closing independently of
focus. Add host should do likewise, without stealing focus if I've moved on.

For checkout folders, honor the explicitly saved default and refresh the preview. If a different unsaved path was typed
in the launcher, keep it available to copy until that launcher closes. There's no need to ask which default wins or to
save the draft automatically.

Leave documentation to its next refresh. For messages supplied by the helm or host, wait for a concrete need before
extending the protocol. Matching message text would be fragile.

#### What the user would still run into

Some remote errors still require navigating Settings manually. Removing that difference requires the sender to identify
the relevant control reliably. The common setup failures already have direct links.

#### Doubts

I couldn't verify native Mac behavior. The missing refresh follows from the code even when focus returns exactly as
intended.

Option: B Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

I'm adding my first Tensorlake sandbox on a Mac. I click the button asking for an API key, save the key and press
Escape. Add host still tells me to save one. I'd suspect the save failed. Nothing suggests switching host types or
reopening the dialog.

#### Decision

Fix the existing Add host finding now as a follow-up to this plan. Saving the key through its Settings button should let
me continue immediately, regardless of whether I used the mouse or keyboard.

#### Why

This breaks the ordinary first-use path through the very button the plan improved. Add host learns that Settings closed
only when its button regains focus. A Mac click normally leaves focus elsewhere. The launcher already observes Settings
closing independently of focus.

Use that same approach and extend the existing test to check that the account is read again and the form becomes usable.
Preserve focus if the user has moved on.

A real Mac spot-check remains worthwhile. The checkout folder explicitly saved in Settings should take effect, and the
documentation can wait for its next refresh.

#### What the user would still run into

Some messages supplied by the helm or a host still require navigating Settings manually. Adding reliable links would
require those messages to identify the relevant setting separately. The common local setup refusals already have
shortcuts.

#### Doubts

The Mac failure was established from source rather than observed on hardware.

#### What changed

A is correct that another queue entry would accomplish nothing. My recommendation is to prioritize and resolve the
existing entry. Its age doesn't make the broken setup path less confusing, and the launcher provides a straightforward
fix.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

On a Mac, I open Add host to add a Tensorlake sandbox, see that I need an API key, and click "Open Settings →
Tensorlake". Settings opens right on the API key field—great. I paste and save my key, then press Escape to return to
Add host. Add host still tells me to save a Tensorlake API key, with no button to refresh and no clue that I have to
reopen Add host or switch host kinds to continue.

#### Decision

Fix that macOS Add host bug immediately in a small PR so Add host re-reads the Tensorlake account whenever Settings
closes, regardless of whether clicking the button focused it. Nothing else in the report needs separate engineering work
beyond Q1–Q5 (at most a brief note in `website/docs-notes.d/` for the next docs refresh, and trying the new buttons on a
real Mac during normal Mac testing).

#### Why

`hosts/add/tensorlake.rs` only re-reads the Tensorlake account in `on_focus` for its Settings button. On macOS, clicking
a button does not focus it, so closing Settings returns focus elsewhere and the re-read never runs
(`review_feedback_queue/mac-saved-key-not-noticed-in-add-host.md`, already rated `high`). This plan just updated that
exact button to use `Link::TensorlakeKey` and already uses `settings::Closings` in the launcher to avoid relying on
focus. Switching Add host to observe `settings::Closings` is a ~15-line fix that repairs first-time Tensorlake setup on
Farhelm's primary desktop platform.

The report's other leftovers are fine as-is: clearing an unsaved inline checkout folder after the user explicitly saves
a folder in Settings is expected because Settings' saved value now applies; adding wire reason codes just for rare
helm-worded messages (currently only a race guard in `tensorlake_add.rs`) isn't worth the protocol complexity; and
simulated Mac click tests already pass on Linux until someone spot-checks a real Mac.

#### What the user would still run into

Nobody has physically clicked the new buttons and pressed Escape on a real Mac yet, so a real-macOS focus quirk could
remain undetected until tried on Mac hardware (avoidable by running on a Mac, small given the simulated Mac tests). Rare
helm-worded refusal messages also remain unlinked, which is small because the GUI catches the normal cases locally.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

On a Mac, I open Add host to add my first Tensorlake sandbox, see that I need an API key, and click "Open Settings →
Tensorlake". Settings opens right on the API key field. I save my key and press Escape, and Add host still tells me I
need to save a Tensorlake API key, with no refresh button and no hint that I have to switch host kinds or reopen Add
host to proceed.

#### Decision

Fix that macOS Add host bug immediately in a small PR (and remove its review-queue entry): make Add host re-read the
Tensorlake account whenever Settings closes, regardless of where focus returned, and verify it in the existing Mac-click
test. Do not add extra UI to keep an abandoned unsaved inline checkout folder once the user saves a folder in Settings;
leave docs updates to the next refresh, leave helm-worded messages without buttons, and spot-check the new buttons on a
real Mac during normal Mac testing.

#### Why

Member A's strongest argument is that `mac-saved-key-not-noticed-in-add-host.md` is already in `review_feedback_queue/`
as `high` and doesn't need a second record. Fixing it now doesn't duplicate the record—it resolves and deletes it
instead of letting a `high`-severity Mac onboarding bug sit behind thousands of lines of untriaged queue entries.
`settings-links-at-control` just upgraded that exact Add host button to `Link::TensorlakeKey` and already relies on
`settings::Closings` in the launcher so re-reads never depend on button focus. Switching `hosts/add/tensorlake.rs` from
`on_focus` to `settings::Closings` is roughly 15 lines and makes the button actually work end-to-end on macOS.

Unlike Member B, I wouldn't keep an abandoned unsaved checkout path visible after the user explicitly saves a different
default folder in Settings: the inline field only exists while no folder is configured, and the newly saved Settings
value is what applies.

#### What the user would still run into

Nobody has physically clicked the new buttons and pressed Escape on a real Mac yet (avoidable by spot-checking on Mac
hardware, small given the passing simulated Mac tests). Rare helm-worded refusal messages also remain unlinked, which is
small because the GUI catches the ordinary cases locally.

#### Doubts

None.

#### What changed

Held B. Member A's point about avoiding a duplicate queue record doesn't outweigh fixing a `high`-rated Mac onboarding
defect on the exact button this plan just touched, especially when the fix is ~15 lines using `settings::Closings` and
clears the existing queue entry. I also pushed back on Member B's suggestion to retain an abandoned unsaved checkout
path after saving a default in Settings.

Option: B Confidence: confident Limits: small
