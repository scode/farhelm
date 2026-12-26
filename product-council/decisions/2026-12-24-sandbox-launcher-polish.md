# What is left to do after polishing the sandbox launcher?

- Outcome: tentative
- Reserved: yes, Q1 changes a focus rule the maintainer settled in the approved plan
- Asked by: landed-plan review of sandbox-launcher-polish
- Commit: 90e39036849b454319f1f45a09af1f333d07e955
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-26)

## The question

The New session launcher now always lists New sandbox before setup, replaces the permanent SSH-key command block with a
single setup line and button to Settings → Tensorlake, and restores Save as template for new sandboxes and containers.
Three questions came out of reviewing what landed:

1. **Keyboard focus when the setup line disappears.** If you open Settings from the setup line with the keyboard, finish
   setup so both keys exist and a recipe has a built snapshot, and close Settings, the setup line vanishes and keyboard
   focus moves to the closest remaining control—which can be "Build snapshot" (where Enter bills immediately without
   asking) or a control where Enter launches. Leave focus moving to the closest control, plan a follow-up, or fix it
   now?
2. **Broadened keyboard-focus rule.** To keep Enter from launching a billed sandbox right after a snapshot build
   finishes, this change broadened the app's general keyboard-focus rule without asking first so background updates—not
   only user actions—may pick a safe remaining control inside the same dialog when the focused control disappears. Keep
   the broadened rule, or revert it and find another fix?
3. **Anything else in the report.** Beyond Q1, Q2, and the upcoming Settings/onboarding work for the disposable
   environments effort, does anything else in this plan's report need action?

## As the user

1. I open Settings → Tensorlake from New sandbox with the keyboard, save my keys and build a snapshot, and press Escape.
   When I press Enter again before looking, I do not want to accidentally start paying to build a snapshot for another
   recipe I never chose.
2. I start a snapshot build with the keyboard and wait. When it finishes and its button disappears, I want my next Enter
   to be harmless instead of starting a paid sandbox.
3. I can discover New sandbox before setup, follow the link to Settings, and save a sandbox or container setup as a
   template cleanly.

## Decision

1. **Keyboard focus when the setup line disappears (tentative — recommend fixing now once approved):** all three members
   agree that when closing Settings removes the focused setup button (or a similar Settings button inside a launcher
   error message), keyboard focus should move to a safe non-billing control (such as Open Settings → Recipes, kept
   visible for that return) instead of Build snapshot or Launch. Two members favor fixing both disappearing launcher
   Settings buttons immediately in one small PR once the maintainer approves overriding the plan's rule; the third
   favors a small plan to define one consistent rule across the launcher, including Restart with… where no Recipes
   button exists. Having to Tab to Launch afterward and an extra Enter reopening Settings are small harmless tradeoffs
   (avoidable only by picking another safe target, which trades away consistency).
2. **Broadened keyboard-focus rule (confident): keep the broadened rule and behavior as landed.** Relying solely on
   which control happens to sit closest on screen whenever a background update removes a button is fragile whenever a
   billed or destructive control sits nearby. Focus stays in the dialog and never steals focus from a surviving control.
   Needing extra keys to reach the newly built recipe is a small tradeoff.
3. **Anything else (confident): nothing else needs to happen for this plan.** Keep the pre-existing bug where a saved
   container template can still send a recipe's credentials to a replacement machine after the user adopts a changed
   host identity in its existing high-priority backlog entry rather than attaching a duplicate follow-up here. Not
   noticing a rotated SSH key until launch fails is necessary (Tensorlake has no API to query registered keys), and
   repeating the missing-key remedy on both the setup line and disabled recipe rows is small.

## Why

- On Q1, the existing test (`the_setup_button_leads_to_settings_and_gives_focus_back`) literally drops focus on Build
  snapshot, which bills immediately with no confirmation dialog. The launcher already has `focus::recover_in_layer_to`
  and `layers::return_instead_to` from `#6083`, and the sibling button from `settings-links-at-control` (`open_fix`)
  shares the same risk.
- On Q2, allowing pushed/background updates to supply a safe fallback target when the focused control vanishes fixes the
  root pattern without dead placeholder buttons or layout hacks.
- On Q3, `container-template-follows-host-to-new-machine.md` predates this plan, spans `farhelm-proto`, `farhelm-helm`,
  and `farhelm-gui`, and is already tracked at highest priority in `review_feedback_queue/`.

## Where the members differed

- **Q2:** All three agreed from the start to keep the broadened rule.
- **Q1:** In round 1, A favored a small plan while B and C favored fixing now. In round 2, A moved to C (one small PR
  covering both disappearing sandbox Settings buttons) while C moved to B (a small plan to unify `open_setup` and
  `open_fix`, including Restart with). All three agree completely on the behavior.
- **Q3:** Member B initially favored attaching a follow-up for the container host-replacement credential issue because
  Save as template makes container templates easier to create; in round 2 B joined A and C in keeping it in its existing
  highest-priority review-queue item to avoid duplicate tracking.

## Members' answers

### Q1: A, first answer

#### As the user

I'm setting up Tensorlake by keyboard. I press Open Settings → Tensorlake in the launcher, save my keys, build a recipe
and press Escape. The line I came from disappears and focus jumps to a nearby control. If I press Enter out of habit, I
might start a paid build. I'd rather find out where I am first.

#### Decision

Plan a small follow-up. When a setup button disappears after I return from Settings, focus goes to Open Settings →
Recipes, which stays visible for this. The same applies to the Settings button in the message after a refused launch.

#### Why

- **First-time users can hit this.** The report says they usually won't. But from the code, the launcher rereads the
  keys only after Settings closes. Someone who does the whole setup in one visit returns to the button just before it
  vanishes.
- **The harm is limited.** It takes a stray Enter, and a new sandbox normally asks first. Build snapshot doesn't ask.
- **The fix is cheap.** Finished builds already work this way.
- **A sibling case exists.** The `settings-links-at-control` report describes the same jump, possibly onto Launch, from
  its new button. One rule should cover both, which is why I prefer a small plan to an instant patch.

#### What the user would still run into

Focus lands on a button that reopens Settings, so I must Tab to continue. Nothing fundamental requires that, but it's
harmless and few would mind.

#### Doubts

I read the code and didn't run it. The situation is uncommon, so leaving it would be defensible.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I finish setup by keyboard and press Escape. The button I came from disappears and focus jumps to a nearby control. If I
press Enter before looking, I might start a paid build I never chose. I'd rather land on something harmless.

#### Decision

Fix it now in one small PR, once the maintainer approves. When a setup button disappears after I return from Settings,
focus goes to Open Settings → Recipes, which stays visible for this. The Settings button in a refused launch's message
gets the same treatment.

#### Why

- **The unwanted jump is certain.** An existing test expects focus to land on Build snapshot, which starts paid work
  without asking.
- **The needed parts exist.** Finished builds already move focus this way, and the general focus rule already allows it.
  What changes is what the approved plan said about this button.
- **Use one target everywhere.** C suggests falling back to the Folder / Managed checkout switch when the Recipes button
  is hidden. Keeping that button visible is simpler, and pressing Enter on it does no harm.
- **Focus moves only if the button I was on disappears.** If I've moved elsewhere, it stays put.

#### What the user would still run into

I need to Tab to reach Launch, and an extra Enter reopens Settings. Nothing fundamental requires this exact landing
spot, but few would mind.

#### Doubts

This is uncommon. It needs an existing snapshot by the time setup finishes, plus a stray Enter.

#### What changed

I moved from B to C. I wanted a plan so that one rule would cover both buttons, but one small PR can do that. With the
target agreed, little is left to plan.

Option: C Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I open New sandbox, follow the setup button to Settings, save the missing key and come back. I press Enter again,
expecting to reopen Settings or continue setting up the sandbox. Instead, I might start paying to build a snapshot for a
recipe I wasn't planning to use.

I would care even if the charge were small. I hadn't chosen to build anything.

#### Decision

Fix this now. When the focused setup button disappears, move focus to **Open Settings → Recipes**, keeping that button
available. Give disappearing Settings buttons in sandbox launch errors the same treatment.

#### Why

The existing test actually expects focus to land on Build snapshot after the missing key is supplied. That button starts
billed work directly. The ordinary sandbox creation confirmation offers no protection against it.

An accidental launch is also possible, although skipping its confirmation requires the setting to have been enabled when
the launcher opened and still be enabled at launch.

Farhelm already handles a disappearing build button safely. Use that approach here, including when the account refresh
arrives after Settings closes. Preserve focus if the user has already moved to another field. Check the next Enter
explicitly, with and without an outstanding build.

#### What the user would still run into

Someone ready to launch may have to move focus first. That is a small inconvenience at the end of setup. Removing it by
making Enter launch immediately would bring back the risk. An extra Enter can reopen Settings, which Escape closes
without losing the draft.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I open Tensorlake settings from New sandbox, finish setting up my keys and build a snapshot. I return to the launcher
and press Enter again before noticing where focus landed. I could start paying for a snapshot of an entirely different
recipe.

I expect finishing setup to leave me somewhere I can safely review my choices.

#### Decision

Fix this immediately in a small follow-up PR once the maintainer approves the change. When either the setup button or a
sandbox launch error's Settings button disappears while holding focus, send focus to **Open Settings → Recipes**,
keeping it visible for that purpose.

#### Why

A snapshot build starts billing without confirmation. Even someone who kept every default safety setting can incur that
charge.

The existing focus handling for completed builds supplies the mechanism for both cases. Cover disappearance while
Settings is open and after the launcher refreshes its account information. Preserve focus when the user has moved
elsewhere.

I prefer Recipes over the destination switch because it gives every disappearing sandbox setup control the same
predictable destination, and Enter there preserves the draft.

#### What the user would still run into

Someone ready to launch must move focus first. An extra Enter might reopen Settings. Both are minor inconveniences
during setup. A different safe destination could avoid reopening Settings, at the expense of consistency.

#### Doubts

None.

#### What changed

A makes a good case for covering both disappearing Settings buttons together. I already wanted that scope, and C's
account of the existing focus mechanism reinforces my view that one immediate PR can handle it. A separate planning
round adds little once the maintainer settles the rule.

Option: C Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

In New session → New sandbox, I haven't finished Tensorlake setup yet, so I tab to "Open Settings → Tensorlake" and
press Enter. I finish setup in Settings so both keys are in place and a recipe has a built snapshot, then press Escape
to return to the launcher. The setup line disappears. Because my hand is on the keyboard, if I press Enter—before
noticing where focus jumped—I definitely don't want Farhelm to immediately start a billed snapshot build for some other
unbuilt recipe without asking, or trigger Launch.

#### Decision

Fix this immediately in a small follow-up PR (once the maintainer approves changing the settled rule) so that when
closing Settings removes the setup line while its button held focus, keyboard focus moves to a safe non-billing
control—such as **Open Settings → Recipes** when it is shown, or the **Folder / Managed checkout** switch
otherwise—rather than to the closest remaining control.

#### Why

Landing on **Build snapshot** is worse than landing on Launch after a finished build: pressing Enter on Build snapshot
starts a billed build immediately with no confirmation prompt, and the current test
(`the_setup_button_leads_to_settings_and_gives_focus_back`) literally lands focus there. When every recipe is built,
focus lands on Recipe, Name, or the Agent/Command tabs—all of which submit Launch on Enter (billing immediately if
confirmation is off).

The exact mechanism needed (`focus::recover_in_layer_to` for the post-close `reread_account` reply, plus
`layers::return_instead_to` when a snapshot finishes building while Settings is open and no unbuilt row existed before)
already landed in `#6083`. Extending it to `open_setup` is small and self-contained, so a direct follow-up PR avoids
planning overhead.

#### What the user would still run into

Right after closing Settings, there is a brief moment before the account re-read answers while "Open Settings →
Tensorlake" is still on screen; pressing Enter in that instant simply reopens Settings (harmless, and fundamental until
the helm answers). Needing a Tab or two to reach Launch afterward is the intended safety boundary.

#### Doubts

If the maintainer wants to bundle all launcher focus polish with Wave 4, Option B works too; picking between keeping
**Open Settings → Recipes** visible vs. focusing the existing destination switch is a minor implementation call.

Option: C Confidence: confident Limits: necessary

### Q1: C, final answer

#### As the user

I'm setting up Tensorlake by keyboard in New session → New sandbox. I press "Open Settings → Tensorlake", save my keys,
build a snapshot, and press Escape to return to the launcher. The setup line disappears and focus jumps to a nearby
control—such as "Build snapshot" for another unbuilt recipe, or a control where Enter submits Launch. If I press Enter
out of habit, I can accidentally start a billed build without even being asked.

#### Decision

Plan a small follow-up so that whenever a Settings button in the launcher disappears after closing Settings while it
held focus—both New sandbox's setup button and the Settings buttons inside launch-refusal messages—keyboard focus moves
to a safe non-billing control (such as **Open Settings → Recipes** in New sandbox, or an existing safe control like the
destination switch or Cancel in Restart with where Recipes does not apply).

#### Why

Landing on **Build snapshot** triggers a billed build immediately with no confirmation prompt, and the current test
(`the_setup_button_leads_to_settings_and_gives_focus_back`) puts focus directly there. Meanwhile,
`settings-links-at-control` (`#6093`) just added `open_fix` in `launcher/view.rs`, and its own landing notes report the
exact same jump onto Launch when closing Settings removes that refusal button—and `open_fix` also appears in **Restart
with**, where **Open Settings → Recipes** does not exist.

Because both buttons share the same root pattern in `launcher/view.rs` and `placement.rs` (using
`focus::recover_in_layer_to` for post-close re-reads and `layers::return_instead_to` for behind-Settings removals),
settling one consistent launcher-wide rule and spec wording in a small focused plan beats patching `open_setup` alone.

#### What the user would still run into

Between closing Settings and the account re-read finishing, "Open Settings → Tensorlake" briefly remains on screen and
pressing Enter just reopens Settings (harmless, necessary until the helm answers). Once it disappears, landing on a safe
control means pressing Tab once or twice to reach Launch—the intended protection.

#### Doubts

If the maintainer wants to keep the fix strictly to New sandbox's setup line and fix `open_fix` separately, Option C is
still straightforward.

#### What changed

Changed from Option C to Option B (and `Limits` from `necessary` to `small`). Member A's finding from
`settings-links-at-control.report.md`—that the sibling refusal button (`open_fix`, including in Restart with) has the
exact same focus jump—convinced me that a small plan defining one consistent rule across disappearing launcher Settings
buttons is better than an immediate single-case patch.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I press Enter on Build snapshot and wait a few minutes. The build finishes, its button vanishes, and I press Enter
again. I don't want that to create a paid sandbox. I'd accept focus sitting on a harmless button in the same dialog.

#### Decision

Keep it. When something finishes in the background and takes away the control I was on, Farhelm may put focus on a
chosen safe control in the same dialog.

#### Why

- **It protects the user from an action they didn't choose.** The closest control was one where Enter launches.
- **The rule stays narrow.** It applies only if my focused control is gone. If I've moved on, my focus stays where I put
  it, and it never leaves the dialog.
- **It isn't a new idea.** A user's own action could already name a safe control. A finished build has the same need.
- **Reverting would need another special mechanism** for the same danger.

The executor should have asked before changing a confirmed rule, but they reported it clearly and the result is right.

#### What the user would still run into

After a build, focus isn't on the recipe that just became available, so choosing it takes a few extra keys. Nothing
fundamental requires that. It's a small cost, and a line on screen says what to do next.

#### Doubts

The wording could be stretched later to move focus for convenience. Reviewers should expect a reason such as avoiding an
unwanted launch.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I start a snapshot build with the keyboard. While it runs, I might keep working on the launch form, open Settings, or
leave the window alone. When it finishes, I want to keep typing wherever I was. If I was still on the build button, I
want the next Enter to be harmless.

#### Decision

Keep the broadened rule. A background change that removes the focused control may choose a safe place for focus within
the same dialog. Leave every surviving focused control alone.

#### Why

The closest control depends on the window layout and which other recipes need building. Those details have no bearing on
whether I want to spend money.

The landed rule gives the code handling the disappearing control a way to supply a better destination. The focus
coordinator still decides whether a move is needed. A dialog covering the launcher keeps its own focus, and a surviving
field gets focus back when that dialog closes.

That distinction matters. Giving background work general permission to move focus would be disruptive. Choosing where
focus goes when its previous destination no longer exists is useful throughout the app.

#### What the user would still run into

A fresh key or click between the update and the next redraw can cancel the safe destination even if focus hasn't moved.
The coordinator then uses the closest control. This takes unusually precise timing and another press to activate it, but
the consequence can still be a charge. I would cover this in Q1's fix by retaining the safe destination while the same
disappearing button still holds focus.

#### Doubts

None about keeping the rule.

Option: A Confidence: confident Limits: none

### Q2: C, first answer

#### As the user

I click or press Enter on "Build snapshot" for an unbuilt recipe in New sandbox and wait—or pop into Settings while it
builds. When the build finishes, that button disappears. If I press Enter just then, I should not accidentally launch a
billed sandbox just because another control happened to sit nearest on screen.

#### Decision

Keep the broadened keyboard-focus rule and the landed behavior as they are.

#### Why

Relying purely on pixel proximity ("closest remaining control") breaks whenever a billed or destructive action sits near
a vanishing control—removing the Copy button was enough to make Launch the closest neighbor. Allowing a pushed or
background update to name a safe recovery control inside the same dialog fixes the root pattern cleanly:

- It never steals focus from a control that is still on screen.
- Focus never leaves the dialog, the preference expires after one frame (or when a covering layer closes), and any fresh
  user input overrides it.
- Alternatives like keeping a dead placeholder button or rearranging layout to manipulate pixel distance are fragile
  hacks. This same mechanism also directly enables Q1.

#### What the user would still run into

After the last build row finishes, **Open Settings → Recipes** stays visible so focus has a safe landing spot, and a
user who wants to select the newly built recipe has to Tab away from it. Keeping the extra button is avoidable (for
example, by targeting an existing safe control like the destination switch), but it is small and harmless.

#### Doubts

The rule text currently says "pushed update", whereas Q1's account re-read is a background read reply; broadening that
phrase slightly to cover background updates if Q1 lands would keep the wording exact.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I choose New sandbox, see what setup is missing, fix it and launch. Later I save that setup as a template. If I replace
my key and forget to register it, my next launch fails and tells me how to register it. That's good enough.

#### Decision

Nothing else needs to happen for this plan beyond Q1, Q2 and the effort work in Q4.

#### Why

I went through the remaining points:

- **No reminder after replacing a key or switching accounts.** Farhelm can't ask Tensorlake whether a key is registered,
  and the refused launch gives the remedy.
- **The same words can show twice** while a key is missing. That's repetitive, but only during setup.
- **The outdated docs sentence** already has a note waiting for the next docs refresh.
- **Whether a saved template keeps the recipe** follows whether I picked it myself, and the checklist shows it before
  saving.
- **No run against a real Tensorlake account.** This plan didn't change building or launching. A real run belongs before
  Tensorlake leaves Experimental.

#### What the user would still run into

- An unregistered replacement key is discovered only when a launch or build fails. This is necessary, because Tensorlake
  offers no way to check.
- Repeated words during setup, and one outdated docs sentence until the refresh. Neither is required, but neither would
  bother a typical user much.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I save a container setup as a template. Much later I replace the machine behind that host and accept the new one in
Farhelm. I'd want Farhelm to check with me before the template sends my recipe's credentials there. That matters, but
it's a problem with how templates remember a host, not with the new Save button.

#### Decision

Nothing more needs to happen for this plan. The problem B raises stays in the review queue's highest group, to be
decided there soon.

#### Why

- **It's older and broader than this plan.** The Templates editor could already make such a template. Recent setups and
  the remembered container host have related problems.
- **It's already recorded** with its cause, its limits and possible fixes. A follow-up here would duplicate that.
- **It needs its own decision:** whether templates should remember the machine, or whether accepting a new machine
  should disable them.
- **The path is narrow.** The old machine's containers and images must be gone, and the user must accept the new
  machine.

B is right that the new button makes such templates easier to create. Whoever triages the item should know that.

#### What the user would still run into

- An unregistered replacement key is discovered only when a launch or build fails. This is necessary, because Tensorlake
  offers no way to check.
- Until the queued item is fixed, a container template can follow a host to its accepted replacement. This is avoidable
  in principle, but rare for the reasons above.
- Some setup words appear twice. This is small.

#### Doubts

If queue items of this severity tend to wait a long time, B's wish to push it forward is reasonable.

#### What changed

My answer didn't change. B's point is a real security concern, but it's already tracked at the highest priority, and
this plan didn't cause it.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I save a container setup as a template so I can start the same work with a shortcut. Later I replace the machine behind
that host entry. I would expect Farhelm to make me choose the replacement before sending it the recipe's credentials,
just as it makes me reconsider other permissions for that machine.

#### Decision

Follow up now on the existing high-priority review item about container templates following a host to a replacement
machine. Include templates saved from the launcher, recent setups and the remembered container host in that work. No
other separate launcher follow-up is needed.

#### Why

The launcher report treats extending Save as template to containers as straightforward. The companion plan's landing
report identifies a consequential problem with that choice.

An ordinary host template remembers the installation. A container placement remembers only the host entry. Accepting a
replacement installation clears that host's own credential choices, but the saved container placement can still use the
replacement and deliver the recipe's credentials. The new save route creates precisely these placements.

This already has a review item, so there's no reason to file another. Address the shared placement problem before
encouraging more use of these shortcuts.

The registration reminder follows the maintainer's decision, and a refused key gets actionable instructions. The
outdated documentation sentence already has a refresh note.

#### What the user would still run into

After replacing a machine, users would have to choose it again for affected setups. Farhelm cannot infer that accepting
a replacement also authorizes sending it the old recipe's credentials. Keep the other saved choices intact.

#### Doubts

The replacement risk predates this launcher work, but the new save route makes it easier to encounter.

Option: B Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

I can discover New sandbox, follow the setup instructions and save my choices as a template. If I replace a container
host later, I also expect Farhelm to check before sending the replacement machine my recipe's credentials.

#### Decision

Close the launcher plan without another follow-up beyond Q1, Q2 and Q4. Keep the container-host replacement issue in its
existing highest-priority review queue item.

#### Why

The credential issue deserves prompt attention. It affects templates made through either editor, recent setups and the
remembered container host. Fixing it properly requires reconsidering how all those choices survive a machine
replacement.

The existing review item already identifies that wider problem. A second follow-up attached to the launcher's new save
button would give the same problem two owners without improving coverage.

The other launcher leftovers are adequately handled. The registration reminder follows the maintainer's choice, refused
keys get actionable instructions, and the outdated documentation sentence has a refresh note.

#### What the user would still run into

A replacement SSH key may need registering even though the reminder has disappeared. Farhelm cannot verify registration
through the available API. Repeated missing-key instructions during setup and the outdated documentation sentence are
minor, avoidable imperfections.

The separate credential risk remains serious until its queued fix lands. Closing this plan should leave that item's
priority intact.

#### Doubts

None.

#### What changed

I changed from B to A. The distinction that matters is whether this plan needs additional work commissioned. The chair
confirmed that the broader credential issue already has a dedicated high-priority route to resolution. My earlier answer
duplicated that responsibility.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

New sandbox now appears in the Host menu before setup with a clear "needs setup" tag, shows one short setup line linking
to Settings → Tensorlake instead of a permanent command block, and lets me save a sandbox or container launch as a
template. Once Q1, Q2, and Wave 4 (Q4) are handled, nothing else in this change gets in my way.

#### Decision

Nothing else from `sandbox-launcher-polish` needs a follow-up beyond Q1, Q2, and the Wave 4 work covered in Q4.

#### Why

Every other point in the report is either settled or already tracked:

- Stopping the key-registration reminder after a snapshot exists was explicitly decided with the maintainer, and refused
  launches still give the remedy.
- Including containers in Save as template follows the provider-neutral contract.
- The outdated start-a-session docs sentence is already queued in `website/docs-notes.d/`.
- Showing the missing-key remedy on both the setup line and each disabled recipe row was an intentional plan choice so
  each disabled Build button still explains itself.
- The empty-recipes link belongs in Wave 4 (Q4), and the unrelated skipped host-install tests mentioned in Checks are
  addressed under Q6, where the landing notes raise them as a leftover.

#### What the user would still run into

- Rotating Farhelm's SSH key or switching Tensorlake accounts after a snapshot already exists won't bring back the setup
  reminder; a refused launch still explains how to register the key. This is fundamental because Tensorlake has no API
  to check key registration.
- While a key is missing and unbuilt recipes exist, the same fix message appears on the setup line and under each
  unbuilt recipe. Avoidable with separate wording, but harmless and unlikely to bother users.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

New sandbox now appears in the Host menu before setup with a clear "needs setup" tag, replaces the permanent
key-registration command block with one short setup line linking to Settings → Tensorlake, and lets me save a sandbox or
container launch as a template. Once Q1, Q2, and Wave 4 (Q4) are handled, this launcher polish leaves no new loose ends.

#### Decision

Nothing else needs to happen as a follow-up to `sandbox-launcher-polish` beyond Q1, Q2, and Wave 4 (Q4). Leave the
pre-existing container host-replacement issue to its existing high-priority review-queue triage rather than attaching a
duplicate follow-up to this plan.

#### Why

Member B is right that `container-template-follows-host-to-new-machine.md` is a real credential-boundary issue, and
offering Save as template for containers makes creating container templates easier. However, it is pre-existing
(templates could already be created in the Templates editor, and recent setups and remembered container hosts already
had it), already tracked in the `highest` bucket of `review_feedback_queue/`, and already surfaced in
`sandbox-template-places.report.md`. Fixing it requires changing `Place::PodmanHost` identity tracking and host-adoption
cleanup across `farhelm-proto`, `farhelm-helm`, and `farhelm-gui` (`templates/apply.rs`)—well outside
`sandbox-launcher-polish`'s scope. Keeping it in `highest`-bucket review-queue triage ensures it gets proper cross-crate
design without duplicating tracking.

The other items in `sandbox-launcher-polish`'s report are settled or already tracked (the maintainer-confirmed reminder
rule, the queued docs note, and the deliberate repetition of the missing-key remedy beside disabled Build buttons).

#### What the user would still run into

- Replacing Farhelm's SSH key or switching Tensorlake accounts after a snapshot exists won't bring back the setup
  reminder; a refused launch still gives the remedy (fundamental, as Tensorlake cannot report registered keys).
- Repeating the missing-key remedy on both the setup line and unbuilt recipe rows is minor and harmless.
- Until the existing `highest`-bucket queue item is addressed, adopting an experimental container host onto a different
  machine after all old containers and images are gone leaves saved container templates pointing at that host entry;
  leaving it in `highest`-bucket triage rather than duplicating it here doesn't delay it.

#### Doubts

None.

#### What changed

Held Option A. Member B's strongest point is that adding Save as template for containers widens the path into a
`highest`-bucket credential bug, but because that bug is pre-existing, spans proto/helm adoption rather than launcher
UI, and is already tracked in `review_feedback_queue/`'s `highest` bucket (and noted in `sandbox-template-places`), it
belongs in normal high-priority queue triage rather than as a follow-up to `sandbox-launcher-polish`.

Option: A Confidence: confident Limits: small

## Maintainer review

Agreed on 2026-12-26 with no reason given.
