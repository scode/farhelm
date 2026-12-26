# What should happen next for the disposable environments and Tensorlake v1 effort?

- Outcome: confident
- Reserved: yes, only the maintainer starts, pauses, changes direction, or finishes an effort
- Asked by: landed-plan review of disposable-environments-and-tensorlake-v1
- Commit: 90e39036849b454319f1f45a09af1f333d07e955
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Both session-launcher improvements for disposable environments (polishing New sandbox discovery and Save as template,
and unifying how Tensorlake accounts and container hosts are handled in templates and defaults) have now landed, leaving
no planned work in flight. Should the effort continue into the Settings and onboarding phase by capturing two focused
follow-up tasks (self-contained Settings and Add host cleanups, and the Settings → Tensorlake layout, tabs, and setup
wizard), capture only the small cleanups first, capture the remaining v1 work including exiting Experimental and recipe
credential setup together now, or pause, reconsider, or finish here?

## As the user

I discover New sandbox in the launcher, save my Tensorlake API key, create and register Farhelm's SSH key, and come
back—only to see an empty Recipe dropdown with no link to create a recipe, while the setup line still tells me to
register my key. Meanwhile Settings → Tensorlake is crowded, Settings → Credentials shows a duplicate API key form, and
Add host still warns about creating an SSH key even when one already exists. I want those onboarding rough edges fixed
before Tensorlake drops its Experimental label.

## Decision

Recommend continuing into the Settings and onboarding phase by capturing two focused tasks to plan next:

1. **Self-contained cleanups now:** remove the duplicate Tensorlake API key form from Settings → Credentials (leaving a
   pointer to where the key lives), stop Add host from warning about SSH-key creation when a key already exists, and
   link from New sandbox's empty Recipe menu to Settings → Recipes when both keys exist.
2. **Settings → Tensorlake layout, tabs, and guided setup wizard:** settle tabs vs. wizard vs. both at planning time.

Defer exiting Experimental (after a full run against a real Tensorlake account) and simplifying how recipes wire an
agent's API endpoint through an outbound tunnel to a local proxy or load balancer until Settings and the recipe editor
settle. Pulling recipe credential setup or exiting Experimental forward was turned down to avoid designing the recipe
editor twice and promising v1 readiness before a real account run; capturing only the small cleanups was turned down
because it adds an extra planning round.

SSH-key registration stays external (necessary because Tensorlake provides no API to verify registered keys). Setting up
a recipe's API endpoint and matching tunnel by hand remains until that later step (avoidable in principle, small
temporarily because it is done once per recipe in an explicitly experimental feature and is already staged next).

## Why

Wave 3 finished the launcher foundation, so Wave 4 is the natural next checkpoint. Moving the empty-Recipe-menu link
into the first TODO closes a concrete first-time dead end right away using the existing Recipes Settings jump without
depending on the tabs-vs-wizard layout choice. Capturing the second TODO commits to no design yet—it puts the layout
choice squarely at the start of the next planning sitting.

## Where the members differed

All three members agreed on Option A from the start. In round 1, Member A suggested moving the empty-Recipe-menu link
into the first TODO, and Member B marked manual endpoint-and-tunnel pairing as an avoidable limit. In round 2, B and C
adopted A's placement of the empty-Recipe-menu link, and B agreed that manual pairing is a small temporary sequencing
tradeoff while Tensorlake remains experimental and Wave 5 is staged next.

## Members' answers

### A, first answer

#### As the user

I want to try a sandbox. I save an API key, create an SSH key, run a command elsewhere, make a recipe, build it and come
back. It works, but I have to discover the order myself. With both keys saved and no recipe, the launcher offers an
empty Recipe menu and tells me to register my key. Nothing says I need a recipe.

#### Decision

Continue with two TODOs:

1. **Clear fixes now:** the duplicate API key form, the needless SSH key warning, and a way from the empty Recipe menu
   to Settings → Recipes. I'd move that last one here from the wizard work.
2. **Settings → Tensorlake layout and guided setup:** its planning starts with the maintainer choosing tabs, a wizard or
   both.

Leaving Experimental and easier credentials wait.

#### Why

- **Scattered setup is the largest remaining obstacle** for new users, and the launcher now sends them to that page.
- **The empty menu is a dead end** on the normal first-time path. Its fix is small and useful whatever the layout
  becomes.
- **Capturing the layout work commits to no design.** The choice is an ordinary planning question.
- **Leaving Experimental is a promise.** It should follow a complete run with a real account.
- **Credentials depend on the recipe editor's layout.**

When the duplicate form goes, Credentials should still point to where the key now lives.

#### What the user would still run into

Until this lands, setup stays scattered, and connecting an agent's endpoint takes manual steps. Nothing fundamental
requires either, but both are planned work in a feature marked experimental.

#### Doubts

The maintainer may want to discuss the layout before anything is captured, which is option B.

Option: A Confidence: confident Limits: small

### A, final answer

#### As the user

I save my API key, create and register my SSH key, and return to New sandbox. The Recipe menu is empty, and the line
still tells me to register my key. I might think registration failed, when what I need is a recipe.

#### Decision

Continue with two TODOs:

1. **Clear fixes:** remove the duplicate API key form, leaving a pointer to where the key now lives. Drop the needless
   SSH key warning. When there are no recipes, say so in the launcher and link to Settings → Recipes.
2. **Settings → Tensorlake layout and guided setup:** planning starts with the maintainer choosing tabs, a wizard or
   both.

Leaving Experimental waits for a complete run with a real account. Easier credentials wait for the recipe editor to
settle.

#### Why

- **The empty menu belongs in the first TODO.** It's on the normal first-time path, its fix is clear, and it's useful
  whatever layout is chosen. A wizard could later open from the same place.
- **The second TODO commits to no design.** It only puts the choice in front of the maintainer.
- **Credentials depend on the recipe editor.** Improving them first risks doing the work twice.

#### What the user would still run into

- Registering the SSH key stays a manual step outside Farhelm. This is necessary with what Tensorlake offers.
- Connecting an agent's endpoint through a tunnel stays manual for now. Nothing fundamental requires that. I call it
  small because it's done once per recipe and then reused, it works today, and its improvement is already planned in a
  feature marked experimental.

#### Doubts

The maintainer may prefer to discuss the layout before anything is captured.

#### What changed

My choice is the same. B noticed that the registration reminder stays on screen beside the empty menu, which strengthens
the case for fixing it in the first TODO. I still call the credentials limit small, because this decision schedules that
work and doesn't accept the friction for good.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I discover New sandbox, save the API key, create the SSH key and register it. Back in the launcher, Recipe says “Choose
a recipe,” but there's nothing to choose. The registration reminder is still there. I might reasonably conclude that
registration failed.

I want a clear route to my first working sandbox, and I want to be able to leave halfway through and pick up where I
stopped.

#### Decision

Continue with the two focused Wave 4 TODOs in A. Make the route from an empty Recipe menu to creating a recipe an
explicit requirement. Decide the Settings layout and guided setup together, then judge readiness to leave Experimental
after a real Tensorlake run.

#### Why

The first-launch problem is concrete enough to plan now. The layout is still open. A separate top-level Tensorlake tab
deserves scrutiny because recipes and credentials are shared with containers.

The smaller changes can proceed independently. Keep one API key editor, with a clear route from Credentials, and
suppress the key-creation warning when Farhelm knows the key exists.

Build the guided setup around saved progress, with an explicit choice before billed work. Try it from a clean account,
interrupt it, return, launch, suspend and delete before removing Experimental. Wave 5 depends on how the recipe editor
ends up working.

#### What the user would still run into

Registration remains external because the available API key cannot list registered SSH keys. Users reaching an API
endpoint through a tunnel must still pair the settings manually. That is avoidable friction for a normal sandbox use
case. Wave 5 should remove it once the editor settles.

#### Doubts

None about the next planning step.

Option: A Confidence: confident Limits: avoidable

### B, final answer

#### As the user

I've saved both keys and registered the SSH key. New sandbox still tells me to choose a recipe, but there are none to
choose. I want a button that takes me straight to creating one.

Later, when I set up my agent's API connection, I want to understand how its address relates to the tunnel I've
configured.

#### Decision

Continue with two focused TODOs. Put the empty-recipe link alongside removing the duplicate API key form and the
redundant SSH-key warning in the first. Use the second for the Settings layout and guided setup. Keep leaving
Experimental and simplifying credential pairing for subsequent decisions.

#### Why

The empty menu blocks an ordinary first launch. A link to Recipes is useful regardless of the eventual Settings layout,
so it can ship with the other straightforward fixes.

The larger design should let people resume setup from saved progress and make billed steps explicit. A real Tensorlake
run should precede removing Experimental.

The endpoint and tunnel controls belong to the recipe editor. Settling that editor first avoids redesigning the same
interaction twice.

#### What the user would still run into

SSH-key registration remains external because Farhelm cannot verify it through the available API.

Users connecting through a tunnel must still coordinate their endpoint and tunnel settings themselves. Wave 5 can remove
that friction. It affects configuring or changing such a recipe, while subsequent launches reuse it. I consider that a
small temporary limit given the sequencing.

#### Doubts

None.

#### What changed

A persuaded me to move the empty-menu link forward. On pairing, I previously gave too much weight to its importance for
eventual v1 readiness and too little to the fact that it is setup work reused across launches. That distinction
justifies the temporary limit.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

Wave 3 made sandboxes easy to discover in the launcher and save as templates, but clicking **Open Settings →
Tensorlake** still lands me on a crowded page where the SSH key card sits below the fold, Settings → Credentials still
duplicates the Tensorlake API key form, Add host still warns about creating an SSH key even when one already exists, and
if I have both keys set up with no recipes yet, New sandbox shows an empty Recipe menu with no link to Settings →
Recipes. I want those onboarding rough edges cleaned up next.

#### Decision

Continue into Wave 4 by capturing two focused TODOs to plan next: (1) removing the duplicate Tensorlake API key form in
Credentials and dropping Add host's redundant SSH-key creation warning, and (2) the Settings → Tensorlake layout, tabs,
and setup wizard (including an empty-recipes link in New sandbox). Keep exiting Experimental (with a real Tensorlake
run) and Wave 5 (recipe endpoint and tunnel pairing) in the brief until Settings settles.

#### Why

Both Wave 3 plans have landed, placing the effort squarely at the Wave 4 checkpoint. Capturing both TODOs keeps them as
separate focused plans while letting the maintainer settle the Settings layout, tabs, and wizard decisions at planning
time alongside the Credentials cleanup (which touches the same Settings code). Pulling in exiting Experimental or Wave 5
now (Option C) is premature before Settings and the recipe editor settle and before a real Tensorlake account run
verifies Waves 3–4. Capturing only the tiny cleanups (Option B) adds an extra round-trip and leaves the empty-recipes
dead end unqueued; pausing or finishing (Option D) leaves obvious onboarding friction and the Experimental label
unresolved.

#### What the user would still run into

Until Wave 4 lands, onboarding remains cluttered and empty-recipe launchers lack a Recipes link; until the following
steps land, Tensorlake stays marked Experimental (and unverified against a real account since Wave 3) and recipe
API-endpoint plus tunnel pairing stays manual. Sequencing is avoidable in principle, but waiting for Settings to settle
avoids reworking the recipe editor twice.

#### Doubts

If the maintainer wants a separate freeform design discussion on tabs vs. a wizard before putting Settings in the
planning queue, Option B is a clean alternative.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

Wave 3 made sandboxes easy to find in the launcher and save as templates, but first-time setup still hits real friction:
Settings → Tensorlake is crowded, Settings → Credentials duplicates the Tensorlake API key form, Add host warns about
creating an SSH key even when one already exists, and once both keys exist with no recipes yet, New sandbox shows an
empty Recipe menu with no way to jump to Settings → Recipes. I want those fixed next before Tensorlake leaves
Experimental.

#### Decision

Continue into Wave 4 by capturing two focused TODOs:

1. **Self-contained cleanups now:** remove the duplicate Tensorlake API key form from Settings → Credentials (leaving a
   pointer to Settings → Tensorlake), drop Add host's redundant SSH-key creation warning when a key exists, and add a
   route from an empty Recipe menu in New sandbox to Settings → Recipes.
2. **Settings → Tensorlake layout, tabs, and setup wizard:** settle tabs vs. wizard vs. both at planning time.

Keep exiting Experimental (with a real Tensorlake run) and Wave 5 (easier API-endpoint + tunnel credential pairing) in
the brief until Settings settles.

#### Why

All of Wave 3 has landed, so Wave 4 is the natural next step. Moving the empty-Recipe-menu link into TODO #1 is better
than tying it to TODO #2: it fixes an immediate dead end on the normal first-time path where the registration reminder
stays visible over an empty dropdown, and `settings::open_at(Section::Recipes, ...)` already exists, so it needs no
layout decision from TODO #2.

Keeping exiting Experimental (pending a real-account run) and Wave 5 in the brief avoids prematurely promising v1
stability or reworking the recipe editor twice before Settings settles. Because Tensorlake remains explicitly marked
Experimental during Wave 4 (principle 14) and manual API-endpoint + tunnel wiring works in the meantime while Wave 5 is
actively staged behind Wave 4, that temporary friction is a small, bounded sequencing tradeoff rather than an
unaddressed avoidable limit.

#### What the user would still run into

Until Wave 4 lands, Settings → Tensorlake remains cluttered; until exiting Experimental and Wave 5 land, Tensorlake
stays labeled Experimental (unverified on a real account since Wave 3) and pairing a recipe's API endpoint with a tunnel
stays manual. Sequencing Wave 5 behind Wave 4 is avoidable in principle, but avoids building the recipe-editor pairing
flow twice while the feature is still experimental.

#### Doubts

If the maintainer wants a separate freeform design discussion on tabs vs. wizard before queuing TODO #2, Option B
remains a clean alternative.

#### What changed

Held Option A and `Limits: small`, and adopted Member A's suggestion to move the empty-Recipe-menu link into TODO #1
since it is small, layout-independent, and closes a real first-time dead end immediately. On `Limits`, Member B's
strongest point is that manual endpoint + tunnel wiring affects a normal sandbox workflow; I kept `small` because
Tensorlake remains explicitly marked Experimental until after Wave 4 and Wave 5 is already staged next rather than
deferred indefinitely.

Option: A Confidence: confident Limits: small
