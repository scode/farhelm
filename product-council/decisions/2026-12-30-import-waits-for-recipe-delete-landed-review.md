# Should a restored recipe inherit a deletion warning?

- Outcome: confident
- Reserved: yes, misleading advice could cause deletion
- Asked by: landed-plan review of import-waits-for-recipe-delete
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

When import restores a recipe with the same name, should old results be cleared? Should import wait automatically for an
earlier deletion?

## As the user

A slow deletion tells me to delete the recipe again if it stays listed. After importing a backup I see that warning on
my restored recipe. Following it could delete the copy I just restored.

## Decision

Restored recipes (confident). Change — Previous errors can tell you to delete a restored recipe again. Clear settled
recipe messages in Settings and New sandbox when import succeeds or may have succeeded. Keep them on cancellation or
definite refusal. An uncertain import can lose a useful error, but retrying can show it again. Close the existing
finding with this fix.

Retrying import (confident). Leave as landed — no follow-up. Wait for the deletion reply and try Import again. Cleanup
may still require another attempt. Automatically resuming could overwrite settings after you moved on.

## Why

Import already resets Settings if replacement might have happened. Clearing old messages then avoids tracking individual
recipe lifetimes. Retrying import explicitly prevents a surprise replacement later.

## Where the members differed

Different option letters obscured agreement on clearing old messages. C dropped extra checks on every list change since
ordinary recipe creation already replaces the old result. All favored explicit retry.

## Members' answers

### Q1: A, first answer

#### As the user

I delete `build`, whose images sit on a slow machine. After 20 seconds Farhelm says the cleanup is carrying on, and to
delete `build` again if it is still listed later. Later I import my saved settings, which bring `build` back. The fresh
recipe now carries a red message saying its deletion is carrying on and suggesting I delete it again. I would worry that
the import failed or that my recipe is about to vanish. This is unusual, but the message is false and its advice is bad.

#### Decision

When an import replaces the recipes, Farhelm should drop messages left from the old ones. Imported recipes start clean.

#### Why

- **Harm:** nothing is lost by itself, and Delete still asks first. But the message points me at deleting a good recipe.
- **Cost:** this needs neither lifetime tracking (B) nor a planned investigation (C). A successful import already resets
  the Settings pages and clears an old automatic-update failure at the same point. Recipe messages belong in that
  cleanup.
- **Safety:** the helm refuses the import until cleanup finishes, so a message from before the import can't describe an
  imported recipe.
- **Already recorded:** the review queue holds this as `imported-recipe-old-warning.md` with the same fix. The later
  container settings work didn't change it.

#### What the user would still run into

If a second Farhelm window recreates or imports the recipe, the first window can keep the old message until the next
build or save there. Nothing fundamental requires this. Removing it means watching the recipe list for the whole app
session. A typical user wouldn't meet it.

#### Doubts

It is rare enough that leaving it would also be defensible. I read the code but did not run it.

Option: other Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I delete `build`, its cleanup drags on, and Farhelm says the deletion is carrying on and that I should delete it again
if it is still listed. Later I import my saved settings, which bring `build` back. The restored recipe shows that same
message. I would think it is about to disappear, or follow the advice and delete it.

#### Decision

When an import replaces my configuration, or may have, Farhelm drops all earlier recipe messages. If the import is
cancelled or definitely refused, the messages stay.

#### Why

- **Import reset alone is enough.** The helm refuses an import until cleanup finishes, so an earlier message can't
  describe an imported recipe.
- **Uncertain outcome: clear.** Farhelm already resets the Settings pages in that case and tells me to review my
  settings. Losing an old message is better than advice to delete a good recipe.
- **No separate list update.** Clearing messages whenever a recipe leaves the list only adds the case where another
  window recreates it. It also wouldn't replace the import reset, because a refused build's message can survive when the
  same name exists before and after the import.
- **Cost:** a small addition where import already clears an old automatic-update failure. Tests should cover a replaced,
  an uncertain and a refused import. The fix should also remove the queue entry `imported-recipe-old-warning.md`.

#### What the user would still run into

- If another Farhelm window recreates the recipe, this window can keep the old message until the next build or save.
  Clearing on list updates would remove that. It needs two windows and a slow deletion, so few would meet it.
- After an uncertain import, a still-relevant message may be gone. Trying the action again brings the reason back.

#### Doubts

None.

#### What changed

Only the letter. My decision was already to scope the message without tracking, and B's wording allows that. C's list
update is sound, but it covers a case too rare to need now.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I delete a recipe so I can restore my configuration from a backup. Cleanup takes a while, but eventually the recipe
disappears and the import succeeds. When I check the restored recipe, Farhelm tells me deletion is continuing and
suggests deleting it again if it's still listed.

I'd wonder whether my restored recipe was about to disappear. Following Farhelm's advice could actually delete it.

#### Decision

Clear the previous recipe's deletion result when an import replaces the configuration. Keep it when the import is
cancelled or definitely refused.

#### Why

The message gives potentially destructive advice about the wrong recipe. The confirmation before another Delete helps,
but Farhelm itself has given me a reason to confirm.

The later container and sandbox changes improve deletion diagnostics and progress without addressing this problem.

There's a simpler solution than tracking individual recipe lifetimes. Import already resets Settings and clears some
earlier failures when the configuration was or may have been replaced. Clear settled recipe failures from the shared
operation store there too. Ordinary recipe creation already replaces the previous result under that name. An unanswered
recipe Delete already prevents import.

#### What the user would still run into

An import whose outcome is uncertain could clear a useful old message even if the original recipe survived. Preserving
it accurately would require establishing which configuration survived. This is small because it requires both an earlier
deletion problem and an uncertain import, and the user can still inspect the recipe.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I delete a recipe, wait for it to disappear, then import my backup. The restored recipe carries a warning that deletion
is continuing and suggests deleting it again.

I'd worry that my restored recipe was about to disappear. Following Farhelm's own advice could lead me to delete it.

#### Decision

Clear settled recipe messages whenever an import succeeds or may have replaced the configuration. Keep them after
cancellation or definite refusal. No separate change to recipe list updates is needed.

#### Why

The same old message appears in Settings and New sandbox. Clearing the shared record when the configuration is replaced
fixes both.

This fits the existing treatment of other Settings failures, including when an import might have committed before its
reply was lost. A definite refusal leaves the original configuration intact.

Ordinary recipe creation already clears the previous result under that name. The desktop app supports one active UI, and
I found no ordinary route for another window to recreate recipes underneath it. Watching every list update or assigning
permanent recipe identities would solve no additional demonstrated problem.

The queued finding identifies the same import fix.

#### What the user would still run into

An uncertain import that actually changed nothing can clear a useful earlier error. Retaining it reliably would require
establishing whether the configuration survived. This is small because both an earlier recipe failure and an uncertain
import are required.

#### Doubts

None.

#### What changed

I agree with A's narrower scope. C's list cleanup is straightforward, but ordinary creation already clears the message.
I'm choosing `other` to distinguish the import reset from lifetime tracking.

Option: other Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I delete a recipe whose cleanup takes a while, so Farhelm tells me deletion is carrying on and to delete it again if it
fails. Once cleanup finishes, I import a configuration file that happens to define a new recipe with the same name. When
I open Settings or New sandbox, my brand-new imported recipe carries a red warning saying deletion is still carrying on
and suggesting I delete it again. I would worry my imported recipe is being destroyed or broken.

#### Decision

Clear old recipe error and deletion messages whenever a configuration import replaces settings and whenever a refreshed
recipe list shows the recipe is gone, without adding recipe-lifetime tracking.

#### Why

A red warning on a freshly imported recipe telling you to delete it again is actively misleading in both Settings and
the launcher, and any earlier build refusal survives import the same way. At the same time, Option B's lifetime tracking
is unnecessary complexity.

`SettingsDialog::configuration_replaced` (`settings.rs`) already resets every other section's failure lines on import,
and only misses `Key::Recipe(_)` entries because they live in `Operations::failures`. Likewise,
`Operations::retain_removals` (`operations.rs`, called from `hosts/status.rs`) already drops host removal banners once a
successful registry push omits that host. Mirroring that pattern—clearing settled `Key::Recipe(_)` failures on
`configuration_replaced` and when an `Available` recipe push omits the name—takes roughly 15–20 lines, adds no new state
or wire fields, and closes `review_feedback_queue/imported-recipe-old-warning.md`.

#### What the user would still run into

If another client deletes and recreates a recipe with the same name between two catalog pushes while the desktop app
stays connected (so the app never sees it absent and didn't run an import), an old error line could still appear on the
replacement. Nothing fundamental requires this—a helm-assigned recipe ID would prevent it—but that coincidence is
vanishingly rare and harmless.

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I delete a recipe whose cleanup takes a while, so Farhelm tells me deletion is carrying on and to delete it again if it
is still listed later. Once cleanup finishes, I import a configuration file containing a new recipe with the same name.
Seeing a red warning on my freshly imported recipe telling me deletion is underway and to delete it again is alarming
and points me toward deleting a good recipe.

#### Decision

Clear old settled recipe errors and deletion messages whenever a configuration import replaces settings, including when
the import's outcome is uncertain, and leave them alone if the import is cancelled or definitely refused. Don't add a
separate recipe-list watcher or recipe-lifetime tracking.

#### Why

Import reset alone is sufficient:

- **Where to clear:** `SettingsDialog::configuration_replaced` (`settings.rs`) already drops every other section's
  failure lines on import and is called whenever `may_have_replaced(&result)` is true—covering both confirmed imports
  and uncertain outcomes while leaving cancelled and definitely refused imports untouched. Clearing settled
  `Key::Recipe(_)` entries from `Operations::failures` there takes a few lines and matches
  `review_feedback_queue/imported-recipe-old-warning.md`.
- **Uncertain outcome:** clearing on `may_have_replaced` is right because Farhelm already resets every other Settings
  failure line and tells the user to review current settings; keeping an old "delete it again" line would actively
  mislead.
- **No list-update watcher:** there is no app-session observer watching `Collection::Recipes`, and creating a recipe in
  Settings already clears `OpKey::recipe(name)` on `Operations::start`. A session-wide watcher would only cover another
  window or CLI recreating the same name after a slow deletion, which doesn't justify new plumbing.

#### What the user would still run into

- If another Farhelm window or CLI recreates a recipe with the same name after a slow deletion finishes, this window can
  show the old message until the next build or save. Avoidable (needs a session-wide recipe-list observer or recipe
  IDs), but rare.
- An uncertain import that actually failed could drop a still-relevant recipe error. Avoidable only by knowing whether
  the import committed, and small because the user is already told to review current settings.

#### Doubts

None.

#### What changed

Dropped my round-1 proposal to also prune recipe failures on every `Available` recipe catalog push after verifying no
app-session `Collection::Recipes` observer exists and agreeing with Members A and B that clearing in
`configuration_replaced` alone is cleaner. Kept `Option: other` because we clear on import reset rather than tracking
recipe lifetimes.

Option: other Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I delete a recipe, then try to import settings. Farhelm tells me a recipe is being deleted and to try again when it
finishes. I wait and press Import again. That is clear, and my imported recipe is safe.

#### Decision

No other work beyond the message cleanup in Q1.

#### Why

- **The protection works where it matters.** Farhelm checks when I press Import and again when I confirm. The check
  survives closing and reopening Settings.
- **Retrying by hand is right.** An import replaces my configuration, so it shouldn't start later by surprise.
- **The related gap is already recorded.** Settings can show a leftover sandbox as still cleaning up after I reopen it.
  That is a different operation with its own entry in the review queue, and the report found no sign that it endangers
  an import.

#### What the user would still run into

- A pending recipe deletion blocks the import even if the file holds unrelated recipes. Nothing fundamental requires
  this, but the wait for an answer is normally about 20 seconds at most and the message explains it. Few people would be
  bothered.
- If cleanup runs longer, the import is still refused until it finishes. That is necessary, since replacing a recipe
  during its cleanup is the danger being avoided.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I'm moving my configuration to another machine. Farhelm tells me to delete some existing recipes before importing. I
start deleting them, close Settings, then reopen it to try the import again.

I'd expect Farhelm to tell me if I'm too early. I wouldn't want it to remember my import request and replace my settings
later without another chance to check.

#### Decision

Keep the landed protection and explicit retry. Beyond Q1, this recipe deletion change needs no further work.

#### Why

The app checks both before choosing a file and when confirming replacement. Closing Settings doesn't lose the
outstanding recipe deletion. Once the helm answers, its own checks still prevent replacement during actual recipe
cleanup.

The import itself is now modal, which addresses the maintainer's earlier concern about letting other Settings actions
overlap a transfer.

Deleting a leftover sandbox or container is a separate issue. The later progress indicators still belong to the open
Settings dialog. I also found an existing, separate report about importing a recipe whose base snapshot is undergoing
leftover cleanup. Keep both findings in their existing review process.

#### What the user would still run into

An unrelated recipe deletion can delay choosing the import file. Checking the file first could avoid that initial wait,
but import replaces the entire recipe catalog anyway. The extra attempt is a small inconvenience.

After a slow deletion answers, choosing a file can still reveal that cleanup hasn't finished. Avoiding that would
require checking the helm before opening the picker. Inspection already explains the blocker.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I delete a recipe and immediately try to import settings before the helm has answered. Farhelm refuses, explains that a
recipe is being deleted, and tells me to wait and try again—even if I closed and reopened Settings in between. Once the
helm answers, importing works (or waits cleanly if cleanup is still running), and my imported recipe isn't wiped out by
the earlier deletion.

#### Decision

Do no other work for this plan beyond clearing stale recipe messages in Q1.

#### Why

PR #7217 closed the deletion race cleanly using `Work::DeleteRecipe` on the ordered lane, checked at both the Import
button press and confirmation via `transfer_refusal`, while keeping Export & import modal from the press so a new Delete
cannot sneak in during the file picker. Recipe builds stay on `Work::Save` so they don't block picking a file.

Checked later `container-and-sandbox-settings-ux` (#7458, #7459, #7461): its changes to per-row leftover `"Deleting…"`
progress and recipe failure messages preserve `delete_active()` and don't interact adversely with `Work::DeleteRecipe`.
The report's other leftovers—leftover sandbox/container deletes across reopening Settings and docs updates—are already
tracked separately (`trailing-reopened-settings-delete-guard.md` and the docs flow).

#### What the user would still run into

- Any unanswered recipe deletion blocks picking an import file, even if the file doesn't contain that recipe name. This
  is necessary before choosing the file because Farhelm doesn't know what the file contains yet, and waiting for the
  reply is brief.
- Requests sent straight to the helm over HTTP bypass the app's refusal. Nothing fundamental requires that, though
  guarding it would need a helm-side change; typical desktop users won't hit it.

#### Doubts

None.

Option: A Confidence: confident Limits: small
