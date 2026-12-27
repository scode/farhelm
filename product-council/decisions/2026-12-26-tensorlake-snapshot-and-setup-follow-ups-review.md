# Follow-ups after Tensorlake snapshot cleanup and sandbox setup fixes

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of tensorlake-snapshot-and-setup-follow-ups
- Commit: 398e2d8fad79cf03cc71de12d9cae3a0c767234f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent updates tightened how Farhelm cleans up Tensorlake snapshots and handles unfinished sandbox and container setup:
snapshot deletions now take turns safely with recipe saves on this helm, automatic cleanup of temporary build and
preparation sandboxes spares any snapshot a recipe on this helm uses as its base, delete confirmations clarify "on this
helm", selecting a suspended unfinished sandbox in New session, Clone, or Replace with now points you to Hosts without
waking it, and silent setup command failures now show their exit code or signal alongside error output. Four follow-up
questions came up afterward:

1. **Unfinished hosts that are unreachable still show the generic "Choose a connected host" refusal:** When you select a
   suspended Tensorlake sandbox whose initial setup never finished in New session, Clone, or Replace with, Farhelm now
   explains that its setup never finished and directs you to Hosts to resume it and run setup again (without waking it).
   Farhelm also has container-specific advice directing you to Hosts to delete an unfinished container and start a new
   one (because Hosts cannot re-run setup on a container), in case an unfinished container ever reaches that launch
   check. However, Farhelm currently shows that unfinished-setup advice only when the host is in a stopped (for
   containers) or suspended (for sandboxes) state that the launcher would otherwise try to wake. When an unfinished host
   is reported as unreachable instead — most commonly a standalone Tensorlake sandbox whose first setup failed, and also
   an unfinished container if one were selected — selecting it still shows only the generic "Choose a connected host
   before launching" message. Should Farhelm leave this as is, show the unfinished-setup advice only for unreachable
   unfinished containers, or show unfinished-setup advice for both unreachable unfinished sandboxes and unreachable
   unfinished containers?
2. **A temporary build or preparation snapshot spared as a recipe base is no longer tracked by Farhelm:** Automatic
   cleanup of temporary Tensorlake build and preparation sandboxes now spares any snapshot that a recipe on this helm
   uses as its base, so your recipe is not broken. Reaching this state requires going into Tensorlake yourself, copying
   the ID of a temporary build or preparation snapshot that Farhelm has not saved as a recipe output, and pasting it
   into a recipe before automatic cleanup runs. Once that temporary sandbox finishes cleaning up and Farhelm forgets it,
   Farhelm treats the spared snapshot like any other Tensorlake snapshot ID you entered by hand: if you later switch the
   recipe to another base or delete the recipe, Farhelm will not delete the snapshot or remind you about it, so storage
   charges can continue in Tensorlake until you delete it yourself. Should Farhelm leave this as is, keep tracking
   spared temporary snapshots so it can surface them or warn you when no recipe uses them, or keep them untracked while
   explaining in the recipe editor that manually supplied snapshots stay in Tensorlake?
3. **Temporary build or preparation sandbox cleanup error does not name which saved recipe could not be read:** When
   automatic cleanup of a temporary Tensorlake build or preparation sandbox stops because one of your saved recipes on
   this helm cannot be read, the error shown to you says only that Farhelm could not check which snapshots its recipes
   use. It does not say which recipe is unreadable or point you to Settings → Recipes; only Farhelm's internal log
   records the recipe name. Should Farhelm leave the generic message as is, or safely name the unreadable recipe and
   point to Settings → Recipes (matching how deleting a sandbox in Hosts or under "Sandboxes not on this helm" reports
   unreadable recipes) while keeping internal storage details out of the message?
4. **Anything else needed after these Tensorlake snapshot cleanup and sandbox setup updates:** Beyond items 1 through 3,
   does anything else in these updates need a fix, follow-up, or decision?

## As the user

1. I add a Tensorlake sandbox in Hosts and its initial setup fails. Because the sandbox is not suspended, Hosts shows it
   as unreachable. Later I open New session and select that sandbox. Farhelm tells me "Choose a connected host before
   launching" (and shows "Unreachable, retrying"), leaving me unsure whether to wait, reconnect, or start over instead
   of telling me setup never finished and that I need to open Hosts to check it and finish setup. (In ordinary use,
   containers created for a session are not listed in New session, Clone creates a fresh container, and Replace with
   needs an existing session whose container already finished setup — so an unreachable standalone Tensorlake sandbox is
   the main real-world case, though keeping the delete-and-recreate advice working for an unreachable unfinished
   container as well avoids a gap if one ever reaches that check.)
2. I open the recipe editor, choose to base a recipe on my own Tensorlake snapshot, and follow the editor's hint to list
   snapshots in my Tensorlake account and paste in a snapshot ID — even one from a temporary Farhelm build or
   preparation sandbox before cleanup ran. I am glad Farhelm spares that snapshot instead of breaking my recipe. Months
   later, when I switch the recipe to another base or delete it, I know Farhelm automatically deletes snapshots it built
   for recipes, so I might wonder whether Farhelm will also delete the snapshot ID I supplied or whether storage charges
   will keep running in Tensorlake until I delete it myself.
3. I build, retry, or delete a recipe — or start a new sandbox from the launcher that triggers preparation — and cleanup
   of a temporary build or preparation sandbox fails with "Farhelm could not check which snapshots its recipes use." I
   have several recipes, and the broken one may not even be the one I am working on, so I have no idea which recipe
   needs attention or where to look while a temporary sandbox may still be incurring charges.
4. I delete old Tensorlake sandboxes, save recipes, and retry failed setups. My recipes keep their base snapshots,
   conflicting saves are refused with an explanation while keeping my edits, and failed setup commands show their exit
   status. Two narrow timing edge cases remain from choices made earlier:
   - While moving to a new machine, I delete an old Tensorlake sandbox under "Sandboxes not on this helm". Settings
     blocks importing a configuration while that Delete request is actively waiting, but if the deletion takes longer
     than expected and continues in the background after Settings' wait guard times out (or if I reopen Settings),
     importing is allowed again even though Farhelm's helm still remembers the snapshots it is deleting or recently
     deleted. If I then import a configuration file containing a recipe based on that sandbox's snapshot, the import
     succeeds and brings in a recipe whose base snapshot is being deleted or has just been deleted.
   - If I manually copy a snapshot ID from Tensorlake while another recipe's build is still finishing and about to
     record that snapshot as its own built output, Farhelm does not yet know that snapshot belongs to that other recipe;
     when that other recipe later rebuilds or is deleted, it can still replace or delete that snapshot out from under
     the recipe I pasted it into.

## Decision

1. **Unfinished hosts that are unreachable still show the generic "Choose a connected host" refusal — confident:** Show
   the unfinished-setup refusal in New session, Clone, and Replace with for both unreachable unfinished sandboxes and
   unreachable unfinished containers — any non-connected sandbox or container whose setup never finished, excluding
   hosts that are currently being deleted, started, stopped, or otherwise mid-transition (not merely unreachable and
   retrying). For an unreachable unfinished sandbox, word the message without telling you to "resume it" (since Hosts
   does not offer Resume for an unreachable sandbox) and instead direct you to Hosts to check it and finish or re-run
   setup; keep the existing resume advice for suspended sandboxes and the delete-and-recreate advice for unfinished
   containers. Leaving this as is was turned down because "Choose a connected host before launching" leaves users
   guessing why an unfinished sandbox will not connect. Showing the advice only for unreachable containers was turned
   down because session containers are not normally selectable in New session, Clone, or Replace with, so fixing
   containers alone would miss the real-world common case: an unreachable standalone Tensorlake sandbox whose first
   setup failed.
   - _Limits:_ If Tensorlake suspended or deleted the sandbox after setup failed, Hosts may only know whether to offer
     Resume, Re-run setup, or Delete once you open Hosts or try setup again and Tensorlake answers under a valid
     Tensorlake key (checking unfinished sandboxes periodically could surface a suspension earlier, so that part is
     avoidable, though confirming remote state with Tensorlake is fundamentally necessary; small because it is at most
     one extra step inside Hosts).
2. **A temporary build or preparation snapshot spared as a recipe base is no longer tracked by Farhelm — tentative:**
   Recommendation (two of three council members): keep spared temporary snapshots untracked once their temporary sandbox
   finishes cleaning up, and add a short sentence beside **Snapshot ID** in the recipe editor noting that changing or
   deleting the recipe does not delete a manually supplied snapshot in Tensorlake, so storage charges continue until you
   delete it yourself (worded carefully so it does not promise that a snapshot copied from another recipe's in-progress
   build is safe from being replaced or deleted when that other recipe rebuilds or is deleted). All three council
   members turned down persistent tracking of spared temporary snapshots because it requires lasting ownership tracking,
   account checks, and cleanup UI for a rare manual step outside Farhelm, and because manually supplied snapshot IDs
   belong to the user. Two members preferred adding the short editor note over leaving the text unchanged because the
   editor already tells users how to list their Tensorlake snapshots right beside that field, so one plain sentence
   clarifies billing responsibility for every manually supplied snapshot at negligible cost. The third member recommends
   leaving the editor text as is because the field already describes it as a snapshot in your project and the recipe
   delete prompt only mentions deleting snapshots built for the recipe.
   - _Limits:_ Farhelm still will not delete a manually supplied or spared snapshot or remind you when you later change
     or delete the recipe, so storage charges continue until you remove it in Tensorlake yourself (avoidable by tracking
     spared snapshots or showing a reminder when changing or deleting a recipe; small because reaching a spared
     temporary snapshot requires deliberately copying its ID outside Farhelm, and manually supplied snapshots are
     user-managed).
3. **Temporary build or preparation sandbox cleanup error does not name which saved recipe could not be read —
   confident:** When automatic cleanup of a temporary build or preparation sandbox stops because a saved recipe cannot
   be read, safely name the unreadable recipe in the user-visible error and point you to Settings → Recipes — matching
   how deleting a sandbox in Hosts or under "Sandboxes not on this helm" already reports unreadable recipes — while
   keeping internal storage details in the log only and keeping the general error for other storage failures. Leaving
   the generic error as is was turned down because Farhelm already produces that safe recipe-naming message for the
   other sandbox-deletion paths, so reusing it here is a tiny fix that tells you which recipe is blocking cleanup.
   - _Limits:_ Knowing which recipe is unreadable does not repair it, and one unreadable recipe can prevent the full
     recipe list in Settings → Recipes from refreshing (though the error shown there also names the broken recipe);
     cleanup stays blocked until the unreadable recipe is repaired or removed (stopping cleanup is necessary so Farhelm
     does not delete a snapshot an unreadable recipe still needs; an in-app repair flow is avoidable and small because
     unreadable recipes are very rare). Also, when a recipe build itself succeeds and only its automatic cleanup fails
     afterward, that cleanup runs after the build finishes, so the recipe still shows "pending cleanup" with the failure
     details in the log rather than displaying the cleanup error directly on the recipe in Settings (avoidable by
     storing and showing full cleanup failure details on the recipe; small because it requires both an unreadable recipe
     and a post-build cleanup needing it).
4. **Anything else needed after these Tensorlake snapshot cleanup and sandbox setup updates — tentative:**
   Recommendation (two of three council members): nothing else needs to happen beyond items 1 through 3. Keep the two
   rare timing exceptions already chosen earlier (importing a configuration during a background deletion of a sandbox
   under "Sandboxes not on this helm", and manually pasting a snapshot ID while another recipe's build is still
   finishing it). The third member (unsure) recommends reopening the configuration-import exception so Farhelm checks
   incoming recipe bases against snapshot deletions it is currently running or remembers and warns or refuses before
   replacing your settings, noting that Settings' own wait guard ends if the deletion times out or Settings is reopened
   while cleanup keeps running. The majority turned that down because refusing an entire saved configuration file over a
   snapshot this helm already deleted leaves you with no in-app way to edit that file (potentially blocking all your
   hosts, templates, and agents), while blocking only timed-out deletions still running in the background covers a very
   narrow overlap whose consequence is just picking a new base for that recipe.
   - _Limits:_ Importing a configuration while a background sandbox deletion runs can bring in a recipe whose base
     snapshot disappears, and manually picking a snapshot while another recipe's build is still finishing can allow
     later replacement or deletion to remove it (both avoidable with extra coordination across imports, builds, and
     deletions; small because each requires a narrow overlap of rare actions, the recipe itself survives, and only its
     starting snapshot needs to be changed).

## Why

1. **Unreachable unfinished hosts:** All three members checked the launcher code and found that the brief had the common
   case backwards. Containers are always session-owned (`is_session_owned`), so `host_picker.rs` hides them in New
   session, `open_clone` creates a fresh container, and an unfinished container has no sessions for Replace with. By
   contrast, standalone Tensorlake sandboxes added via Add host are directly selectable in New session and normally sit
   in `Unreachable` after a failed first setup (`manager.rs::unfinished_outcome`, `R-EGQGR`).
   `LaunchDraft::host_refusal` in `crates/gui/farhelm-gui/src/launcher/request.rs` currently calls
   `ProviderUi::unfinished_wake_refusal` only when `wake_provider(host)` is `Some` (which requires
   `HostStateView::Suspended`), solely because the message hardcoded "resume it" — which would be false when Hosts
   offers Re-run setup instead of Resume (`2026-12-24-messages-tell-the-truth.md`). Passing whether the host is
   resumable into `ProviderUi` and skipping `Deleting`/`EnvironmentChanging` states takes only a few lines in
   `request.rs` and `environment_ui.rs` and fixes both unreachable standalone sandboxes and unreachable containers
   accurately.
2. **Spared temporary snapshots and recipe editor help text:** Any snapshot Farhelm already recorded as a recipe build
   output is refused as a recipe base (`R-9ANMT`), so hitting a spared temporary builder or preparer snapshot requires
   deliberately going into Tensorlake and copying an unrecorded temporary snapshot ID before cleanup runs. All three
   members agreed that persistent tracking (Option B) is disproportionate — adding stored ownership state, account
   checks, Forget flows, and delete/edit reminders for a rare manual step, unlike `2026-12-24-remember-sandbox-keys.md`
   where Farhelm falsely reported its own billing resources as deleted. However, checking
   `crates/gui/farhelm-gui/src/settings/recipes/editor.rs` (line 1113) showed that the **Snapshot ID** field already
   tells users how to list Tensorlake snapshots (`Run tl sbx checkpoint ls to list them.`). Two members judged that
   adding one plain sentence there explaining that changing or deleting the recipe does not delete manually supplied
   snapshots in Tensorlake helps every Snapshot ID user at negligible cost (while careful wording avoids promising that
   an in-progress build's output is safe from later deletion). The third member considered the existing field
   description ("A Tensorlake snapshot in your project") and delete confirmation ("snapshots and images built for this
   recipe") already clear enough without adding text read months before deletion.
3. **Naming unreadable recipes in build-sandbox cleanup:** Host deletion (`hosts.rs::sweep_sandbox_snapshots`) and
   leftover deletion (`orphans.rs`) already propagate `UnreadableRecipe` from `environment/recipes.rs`, which formats
   safely without SQLite or serde diagnostics
   (`Recipe "<name>" has a definition/build state this version of Farhelm cannot read`). Only
   `crates/farhelm-helm/src/tensorlake/build.rs::sweep_owned_sandbox_with_limit` discards that typed error and
   substitutes the generic `"Farhelm could not check which snapshots its recipes use"`, even though build cleanup errors
   surface directly on recipe rows, recipe deletion, and launch preparation. Downcasting `UnreadableRecipe` (as
   `list_recipes` already does) and keeping the generic fallback for other storage errors is roughly 5–10 lines with no
   new state, bringing all three cleanup paths into alignment (`R-0GZCQ`, `R-TD045`). Members A and B noted that one
   unreadable recipe can still keep Settings → Recipes from refreshing the full list (though its error names the
   recipe), so naming the recipe directly in the cleanup error is the most useful piece alongside pointing to Settings →
   Recipes.
4. **Nothing else needed beyond Q1–Q3:** Inspecting commits `3551b1691` (#6777), `95f7b4e62` (#6783), and `3909805a7`
   (#6802) and the plan report showed no other defects: `SnapshotDeletionClaims` coordinates concurrent attempts and
   settled-entry eviction cleanly, the docs note (`website/docs-notes.d/recipe-base-snapshot-survives-cleanup.md`) is
   filed, the two overlapping changelog fragments (`keep-recipe-base-snapshot.md` and `tensorlake-recipe-cleanup.md`)
   merge during normal release curation, and the 1-second test bound in
   `sandbox_setup_reports_command_status_and_stderr` has never flaked and matches an adjacent test. On the
   configuration-import overlap (D5 / `R-NEGBF`), Member B pointed out that Settings' `leftover_delete_active` guard
   ends after the 20-second timeout or when Settings reopens while cleanup continues in the background, and that
   `SnapshotDeletionClaims` already tracks active and recent deletions in memory. Members A and C rejected reopening D5
   because rejecting an immutable configuration archive over settled `Deleted`/`Uncertain` claims traps the user with no
   way to edit the bundle before importing (unlike the recipe editor), while blocking only timed-out in-flight deletions
   protects a narrow overlap where the recipe still imports and only needs a new base.

## Where the members differed

- **Q1:** All three members agreed unanimously and confidently on Option C from round 1, with no debate needed, and all
  three independently caught the same factual correction to the brief: standalone unfinished Tensorlake sandboxes
  sitting in `Unreachable` are the real-world common case (since session-owned containers are not listed in New session
  or Clone and have no sessions for Replace with), and unreachable sandboxes must be worded without "resume it" (e.g.,
  directing the user to Hosts to check it and finish or re-run setup).
- **Q2:** In round 1, Members A and C chose Option A (confident) while Member B chose `other` (confident): keep spared
  temporary snapshots untracked, but add a short sentence beside **Snapshot ID** in the recipe editor noting that
  changing or deleting the recipe won't delete manually supplied snapshots in Tensorlake. In round 2, Member C checked
  `editor.rs`, saw the existing `tl sbx checkpoint ls` help line, and moved from Option A to Member B's `other` proposal
  (confident), while Member A held Option A (confident). The best argument against the majority recommendation (Member
  A's view) is that the field already says "A Tensorlake snapshot in your project" and the recipe delete prompt already
  speaks only of snapshots built for the recipe, so extra text beside **Snapshot ID** is read months before deletion by
  everyone using the field (though Member A noted the sentence is cheap and harmless).
  - _Chair correction to the script's comparison:_ The script compares option letters only, so it saw `A=A`, `B=other`,
    `C=other` and reported no majority for Q2. Because Members B and C agreed on the exact same `other` proposal, Q2 is
    a 2–1 tentative majority for that proposal rather than a deadlock.
- **Q3:** All three members agreed unanimously and confidently on Option B from round 1, with no debate needed. Members
  A and B noted that one unreadable recipe can prevent the full recipe list in Settings → Recipes from refreshing, so
  naming the recipe directly in the error carries the main value alongside pointing to Settings → Recipes.
- **Q4:** In both rounds, Members A and C chose Option A (confident: nothing else needed beyond Q1–Q3), while Member B
  chose Option B (unsure) to ask the maintainer to revisit the accepted D5 / `R-NEGBF` exception for configuration
  imports overlapping leftover sandbox deletions. In round 2, Members A and C acknowledged Member B's point that
  Settings' `leftover_delete_active` guard ends after a 20-second timeout or Settings reopen while cleanup continues,
  and Member B acknowledged the trap of unconditionally refusing an entire import bundle over a completed deletion
  (suggesting a warning for completed deletions vs refusal for active ones), without changing votes. The best argument
  against the majority recommendation (Member B's view) is that migrating to a new machine naturally pairs cleaning up
  old sandboxes under "Sandboxes not on this helm" with importing a configuration, and the apparent Settings safeguard
  ends before background cleanup finishes even though the helm already tracks those deletions in memory.

## Members' answers

### Q1: A, first answer

#### As the user

I add a Tensorlake sandbox and its setup fails. The sandbox is still running, so Hosts shows it as unreachable. Later I
pick it in New session and read "Choose a connected host before launching". It also says "Unreachable, retrying", so I
might wait for something that never comes. I'd want to hear that setup never finished and that I can run it again in
Hosts.

I can't find a realistic way to do this with a container. New session doesn't list containers that belong to a session.
Clone makes a fresh container. Replace with needs a session that already exists in the container, and that means its
setup finished.

#### Decision

Whenever setup never finished and the host is unreachable, say so and point to Hosts. For an unreachable sandbox, say to
run setup again, not to resume it, because Hosts doesn't offer Resume there. Keep the delete advice for containers.

#### Why

The brief has the common case backwards: it is the sandbox, not the container. B would therefore fix almost nothing a
user can reach. The app already knows that setup is unfinished, so this is one more sentence and a small condition. The
current test keeps the generic message only because "resume it" would be wrong here, and separate wording solves that.

#### What the user would still run into

If Tensorlake has suspended the sandbox since the failure, Hosts may show Resume only after I try setup again. Farhelm
could avoid this by checking such sandboxes regularly. It costs one extra step in Hosts, so it wouldn't bother a typical
user.

#### Doubts

The message must also make sense while setup is being run again. "Open Hosts to check it or run setup again" would.

Option: C Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I added a sandbox, its setup failed, and I came back later to start a session. “Choose a connected host” leaves me
wondering whether I should wait, reconnect, or start over. I would want to know that setup never finished and where to
fix it.

#### Decision

Explain unfinished setup for both unreachable and suspended environments. Point to Hosts, mentioning Resume only for a
suspended sandbox and deletion and replacement for a container whose setup failed.

#### Why

The brief overstates the container case. Containers belong to sessions and are normally excluded from the host picker.
New and Clone generally create a fresh container. The test that exercises this refusal puts a container directly into a
launch draft.

The ordinary case worth fixing is an unreachable standalone sandbox. Farhelm already knows its installation is
unfinished, including after restarting. Whether it can wake the sandbox is a separate question.

The explanation must respect what Hosts knows. An unreachable sandbox might be running, missing altogether, or
inaccessible with the current key. Hosts already distinguishes those cases. For an unreachable sandbox, “Setup hasn't
finished. Open Hosts to see what this sandbox needs” would work without guessing.

#### What the user would still run into

Hosts may need to establish whether the sandbox still exists before offering the right recovery. That requires an answer
from Tensorlake under a suitable key.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I add a Tensorlake sandbox in Hosts and its setup fails partway through. Later I open New session and pick that sandbox
from the host list. Farhelm only tells me "Choose a connected host before launching," leaving me guessing why it isn't
connected instead of telling me setup never finished and I need to finish it in Hosts. If a container's setup failed,
I'd similarly want to know to delete it in Hosts and start a new one—though in practice, session containers aren't even
listed in New session or Clone.

#### Decision

Show the unfinished-setup explanation in New session, Clone, and Replace with whenever the selected non-connected
sandbox or container never finished setup, not only when it is suspended or stopped. For an unfinished sandbox that is
unreachable rather than suspended, direct the user to Hosts to check it and finish setup without telling them to resume
a sandbox that isn't suspended. Exclude hosts already being deleted or changing state so the message never contradicts
what Hosts offers.

#### Why

Checking the code reverses the brief's premise for Option B: containers are always session-owned (`is_session_owned`),
so `host_picker.rs` hides them in New session, `open_clone` creates a fresh container instead, and an unfinished
container has no sessions for Replace with. By contrast, standalone Tensorlake sandboxes added via Add host are directly
selectable in New session and normally sit in `Unreachable` after a failed first setup
(`manager.rs::unfinished_outcome`, `R-EGQGR`). Leaving unreachable sandboxes on the generic message misses the main
real-world case.

The only reason unreachable unfinished sandboxes were left out was that `ProviderUi::unfinished_wake_refusal` hardcoded
"resume it," which would be untrue when Hosts offers Re-run setup rather than Resume
(`2026-12-24-messages-tell-the-truth.md`). Passing whether the host is resumable into `ProviderUi` and skipping
`Deleting`/`EnvironmentChanging` states takes only a few lines in `request.rs` and `environment_ui.rs`.

#### What the user would still run into

None.

#### Doubts

If an unfinished standalone sandbox was also deleted outside Farhelm, Hosts asks you to delete it rather than re-run
setup; wording the non-suspended sandbox message as "Open Hosts to check it and finish setup" (or checking the gone
state) avoids giving advice that can't work.

Option: C Confidence: confident Limits: none

### Q2: A, first answer

#### As the user

I would have to open Tensorlake's own site, find a snapshot from one of Farhelm's temporary build machines, and paste
its ID into a recipe before Farhelm cleaned it up. I can't think of an ordinary reason to do that. If I did, I'd know I
had chosen a snapshot by hand. I'd be glad that Farhelm kept it, and I'd expect to look after it as I do any other
snapshot I picked myself.

#### Decision

Leave it. A snapshot you chose by hand as a recipe's base is yours to delete at Tensorlake.

#### Why

Keeping the snapshot protects the recipe, which matters more than a small storage charge. Tracking it would need a new
kind of record, a rule for when the last recipe stops using it, and a place to show it. That is a lot of machinery for a
case that takes a deliberate and unusual step.

The earlier decision about remembering sandbox keys is different. There, Farhelm lost track of things it had made in
ordinary use, and it wrongly called them deleted. Here the user took the snapshot over, and the written rules already
state the cost.

#### What the user would still run into

After I change or delete that recipe, the snapshot keeps costing money until I delete it at Tensorlake, and Farhelm
doesn't remind me. Nothing fundamental requires this. Removing it would take lasting tracking of kept snapshots. A
typical user wouldn't run into it, because no normal Farhelm step leads to picking such a snapshot. Nothing the user
made is lost.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I found a snapshot in my own Tensorlake account, copied its ID and gave it to a recipe. When I delete that recipe,
Farhelm asks about deleting the "snapshots and images built for this recipe". I didn't have this one built for the
recipe, so I'd expect it to stay. If I care about the storage cost, I'd look in Tensorlake, where I found it.

#### Decision

Leave it. A snapshot you chose by hand as a recipe's base is yours to delete at Tensorlake, and the recipe editor
doesn't need an extra note about it.

#### Why

All three of us agree that tracking these snapshots isn't worth it. For the note, I checked what the app says now. The
field already calls it "A Tensorlake snapshot in your project", and the delete question speaks only of what was built
for the recipe. Both are true and point the right way.

A note beside the field would be read when I pick a snapshot, months before it matters, by everyone who uses the field.
It would also need care, because a snapshot chosen while its build is still finishing can be deleted later.

#### What the user would still run into

After I change or delete the recipe, the snapshot keeps costing money until I delete it at Tensorlake, and Farhelm
doesn't remind me. This is avoidable with lasting tracking or a reminder. A typical user wouldn't be bothered, because
they supplied the snapshot themselves and nothing says it will be deleted.

#### Doubts

The note would be cheap and harmless. If the maintainer likes it, I wouldn't object.

#### What changed

Nothing. B's best argument is that the editor tells people how to list their snapshots, so choosing one by hand is
ordinary. I accept that. It also means that these people know the snapshot is their own. The confusion B fears would
come at deletion, and the question there is already accurate.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I found a snapshot in my Tensorlake account and used its ID in a recipe. Months later I delete that recipe. I know
Farhelm deletes the snapshots it builds for recipes, but I might reasonably wonder whether that includes the one I
supplied.

#### Decision

Keep manually supplied snapshots under the user's control. Explain beside **Snapshot ID** that changing or deleting the
recipe leaves that snapshot in Tensorlake, where storage charges can continue.

#### Why

The recipe editor actively tells people how to list their Tensorlake snapshots. It's reasonable for somebody to use that
advice, especially after an interrupted build.

The maintainer previously accepted keeping manually chosen bases without maintaining a separate list. That fits my
expectations. Farhelm cannot infer from deleting one recipe that I have finished using a snapshot elsewhere.

Remembering a special class of snapshots based on which temporary machine produced them adds another ownership
distinction, another record that must survive restarts, and questions about changing accounts. The distinction has
little meaning to someone who entered an ID.

A short explanation covers every manually supplied base, including this unusual case, at much lower cost.

#### What the user would still run into

I still need to remember to remove unwanted snapshots in Tensorlake. A reminder when changing or deleting a recipe would
help, but I would leave that out initially. The particular surprise here requires deliberately finding an unrecorded
temporary snapshot and saving it before cleanup.

#### Doubts

The warning must avoid promising that a snapshot still being built is safe from later deletion. Q4 covers that case.

Option: other Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I choose **Your snapshot** when creating a recipe. Farhelm tells me how to find the snapshot ID in Tensorlake. I paste
it in and eventually forget where it came from.

Months later, I delete the recipe. I'd appreciate knowing which storage charges I am still responsible for.

#### Decision

Leave manually supplied snapshots under the user's control. Add a short explanation beside **Snapshot ID** that changing
or deleting the recipe won't clean up its base and storage charges may continue.

#### Why

The editor already explains how to list snapshots in Tensorlake. Explaining who manages them belongs alongside that
advice.

This benefits everyone supplying a snapshot, including someone using a snapshot from an ordinary sandbox that Farhelm
subsequently deletes. It requires no new ownership records, account checks, or cleanup decisions.

The wording should describe responsibility for cleanup without promising that an unfinished build's output will remain
available indefinitely.

#### What the user would still run into

Farhelm wouldn't remind me when I stop using the snapshot. Adding a reminder when changing or deleting a recipe could
address that. The remaining surprise is small because users explicitly supply the ID and would have been told about
their responsibility when doing so.

#### Doubts

None.

#### What changed

A and C make a convincing distinction between losing track of a resource Farhelm manages and honoring a snapshot the
user has chosen to manage. That's why I wouldn't add tracking either.

Their rarity argument applies to temporary builder snapshots. The proposed explanation covers every manually supplied
snapshot, at the point where Farhelm already teaches users how to find one. I still think it's worthwhile.

Option: other Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

Normally Farhelm manages temporary build and preparation sandboxes behind the scenes and I never see their snapshots. To
hit this, I would have to go into Tensorlake myself while a temporary build or preparation sandbox was around, copy an
unrecorded snapshot ID from Tensorlake, and manually paste it as a recipe's base in Farhelm before cleanup ran. If I did
that, I would want Farhelm not to delete the snapshot out from under my recipe (which it now spares), and I would expect
to manage that snapshot in Tensorlake myself later—just like any other snapshot ID I paste in by hand.

#### Decision

Leave this as it is. Spared temporary builder or preparation snapshots remain untracked once their temporary sandbox is
cleaned up, matching how Farhelm treats other manually entered recipe base snapshots and snapshots spared when you
delete a sandbox host.

#### Why

Any snapshot Farhelm actually built and recorded for a recipe is already refused as a recipe base (`R-9ANMT`). Reaching
this state requires deliberately going outside Farhelm into Tensorlake to copy an unrecorded temporary snapshot ID and
pasting it into a recipe before automatic cleanup runs. Once spared, it is indistinguishable from a snapshot spared
during host or leftover deletion (`R-ZSN74`, `R-AGMPB`) or any external snapshot ID the user entered manually, none of
which Farhelm tracks or deletes later.

Tracking these spared snapshots would add persistent storage, key-association checks, Forget flows, and new UI warnings
for an extraordinarily rare case. Unlike `2026-12-24-remember-sandbox-keys.md`, Farhelm isn't falsely reporting a
billing resource as deleted; it is honoring a snapshot ID the user explicitly supplied, and `R-0JKHE` and the docs
refresh note already document the billing behavior.

#### What the user would still run into

A manually copied temporary builder or preparation snapshot that Farhelm spared as a recipe base keeps billing in
Tensorlake if you later edit or delete the recipe, until you delete it in Tensorlake yourself. Nothing fundamental
prevents Farhelm from recording spared snapshot IDs and warning or surfacing them in Settings, so this is avoidable, but
small: reaching it takes a rare manual step outside Farhelm and matches how every other manual or spared base snapshot
works.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I choose a Tensorlake snapshot as a recipe's base by pasting its ID into the recipe editor, following the editor's own
hint to list my snapshots. Months later I switch that recipe to another base or delete it. Knowing that Farhelm
automatically cleans up the snapshots it builds for recipes, I might reasonably wonder whether Farhelm also deletes the
snapshot I supplied—or whether it stays in Tensorlake costing money until I delete it myself.

#### Decision

Keep spared temporary snapshots untracked once their temporary sandbox is cleaned up, but add a short sentence beside
**Snapshot ID** in the recipe editor explaining that Farhelm doesn't delete snapshots you supply there when you change
or delete the recipe, so storage charges continue until you delete them in Tensorlake.

#### Why

Persistent tracking of spared temporary snapshots (Option B) isn't worth its complexity for a rare step that requires
manually copying an unrecorded temporary snapshot ID from Tensorlake before cleanup runs.

However, checking `crates/gui/farhelm-gui/src/settings/recipes/editor.rs` (line 1113) confirms Member B's point: the
**Snapshot ID** field's help text currently tells users how to list snapshots (`Run tl sbx checkpoint ls to list them.`)
without stating who manages or deletes them later. Adding one plain sentence there costs essentially nothing, clarifies
ownership and billing for _every_ manually supplied snapshot base (not just the rare temporary-builder case), and avoids
promising that an in-progress build's snapshot is immune from later deletion.

#### What the user would still run into

If I change or delete the recipe later, Farhelm won't remind me at that moment or delete the snapshot in Tensorlake, so
storage charges continue until I remove it myself. Tracking spared snapshots or warning on recipe edit/delete would
avoid this, so it is avoidable, but small: reaching the spared-builder case is rare, and manual base snapshots are
user-managed.

#### Doubts

None.

#### What changed

Changed from Option A to Member B's `other`. Checking `editor.rs` showed the Snapshot ID field already carries one-line
help pointing users to `tl sbx checkpoint ls`, so adding one sentence about who cleans up manually supplied snapshots
helps every Snapshot ID user at negligible cost while keeping Option B's tracking machinery out.

Option: other Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

A build or its cleanup fails, and I read that Farhelm could not check which snapshots its recipes use. I'm working on
one recipe, and the broken one may be another. I can't tell what to do. I'd want to read, for example, that recipe
"gpu-box" has a definition this version of Farhelm cannot read.

This should be very rare, because a saved recipe has to be damaged or unreadable to this version.

#### Decision

Name the unreadable recipe in the cleanup error, as Farhelm already does when you delete a sandbox from Hosts. Fix it
directly, without a separate plan.

#### Why

It's rare, but the fix is only a few lines. Farhelm already has a safe sentence that names the recipe and leaves out the
raw database details. Deleting a sandbox from Hosts uses that sentence, while build cleanup replaces it with a vague
one. Two similar cleanups should explain the same problem in the same way. Other storage failures can keep the general
message.

I wouldn't rely on "Settings → Recipes already flags it". One unreadable recipe makes the whole list fail to load,
although that error does name the recipe. Pointing there would add little, so the name is the useful part.

#### What the user would still run into

Knowing the name doesn't repair the recipe, and cleanup stays blocked until it can be read. Stopping is necessary,
because Farhelm can't know which snapshot an unreadable recipe depends on. An easy way to repair or remove such a recipe
is avoidable work, and a typical user would never need it.

#### Doubts

I didn't trace every screen where this error can appear.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

A build fails to clean up its temporary sandbox because Farhelm cannot check my recipes. I have several recipes and no
reason to suspect a different one is responsible. Meanwhile something may still be costing money.

I want to know which recipe needs attention and whether cleanup will be tried again.

#### Decision

Name the unreadable recipe when Farhelm knows it, direct me to Settings → Recipes, and explain that cleanup remains
unfinished.

#### Why

The brief slightly overstates what Settings provides. One unreadable recipe can prevent the entire list from refreshing.
The error identifies the offending recipe, but the rows on screen may be old.

Farhelm already distinguishes an unreadable recipe from other storage failures and has a safe description containing its
name and whether the problem concerns its definition or build record. The cleanup for ordinary sandbox deletion already
carries that information through.

Use the same distinction for build cleanup. Keep a general explanation for failures where Farhelm genuinely cannot
identify a recipe. There is no need to expose database diagnostics.

#### What the user would still run into

Knowing which recipe failed doesn't necessarily make it repairable in Settings. Farhelm cannot safely reconstruct a
missing record of paid resources from an unreadable one.

Some automatic cleanup failures after a successful build still appear only as pending cleanup, with details in the log.
Retaining those details for the recipe row would take additional work. The specific case requires both an unreadable
recipe and a cleanup that needs it.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I click Build snapshot, Retry, or Delete on a recipe—or launch a new sandbox that triggers preparation—and cleanup of a
temporary build sandbox fails with "Farhelm could not check which snapshots its recipes use." I have no idea which saved
recipe is broken or where to go to inspect it, especially if I triggered preparation from the launcher rather than
Settings → Recipes.

#### Decision

Update the build-sandbox cleanup error so that when a saved recipe cannot be read, the user-visible error names the
unreadable recipe and points to Settings → Recipes, while keeping raw database and parser details in the log only.

#### Why

Host deletion and leftover deletion already include the unreadable recipe's name in their user-visible error
(`hosts.rs::sweep_sandbox_snapshots`, `orphans.rs`), because `UnreadableRecipe` in `environment/recipes.rs` already
formats safely without serde or SQLite diagnostics
(`Recipe "<name>" has a definition/build state this version of Farhelm cannot read`). Only
`tensorlake/build.rs::sweep_owned_sandbox_with_limit` discards that error and substitutes a generic sentence, even
though its errors surface directly to users on recipe rows, recipe deletion, and launch preparation.

An unreadable recipe is rare, so a large investment wouldn't be justified. Here, however, downcasting `UnreadableRecipe`
(matching `list_recipes`) and keeping the generic fallback for other storage errors is roughly 5–10 lines with zero
added state or complexity, making all three cleanup paths consistent and actionable (`R-0GZCQ`, `R-TD045`).

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: A, first answer

#### As the user

I delete sandboxes, save recipes and retry failed setups. Recipes keep the snapshots they depend on. If I save at the
wrong moment, I'm told why it failed and my edits stay. Beyond the first three questions, I found nothing here that
would get in my way.

#### Decision

Nothing else needs to happen.

#### Why

I looked at what the report leaves open:

- **Importing a configuration while a leftover sandbox is being deleted:** this can bring in a recipe whose base is
  about to disappear. It needs two unusual things at the same moment, and the maintainer accepted it during planning.
- **Choosing a snapshot as a base while its own build is still finishing:** this is just as unlikely, and it was
  accepted too.
- **Two draft release notes that overlap:** they are edited together before a release anyway, and the report tells the
  editor to merge them.
- **A test with a one-second limit:** nobody has seen it fail. If it does, the normal process for unreliable tests
  covers it.
- **Documentation that says all snapshots are deleted:** a note for the next docs refresh already covers it.

#### What the user would still run into

In the two accepted cases, a recipe can lose its base and has to be given another one. Neither is fundamentally
necessary. Avoiding them would take coordination between imports, builds and deletions. A typical user wouldn't hit
either, because each needs a precise overlap of two rare actions. The recipe itself stays, and only its starting
snapshot is gone.

#### Doubts

I read the reports and the main code paths, not every line of the three changes.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I'm moving to a new machine. There I delete an old sandbox, and Farhelm says that the deletion is taking longer and
carries on. Then I import my configuration, and one recipe was based on a snapshot of that sandbox. The recipe arrives,
but its base is gone.

I'd be annoyed, but I deleted that sandbox myself. The delete question said that only snapshots used by recipes on this
helm are kept.

#### Decision

Nothing else needs to happen. Keep the exception for imports that the maintainer accepted.

#### Why

B is right that Settings stops blocking an import once the delete request times out, although the deletion can still be
running. But the proposed check wouldn't solve the user's problem:

- **The overlap isn't what breaks the recipe.** If the deletion had finished long before, or Farhelm had restarted
  since, the imported recipe would be just as broken. This helm couldn't know about a recipe that existed only on the
  other machine.
- **Refusing could be worse.** When an ordinary save is refused, I pick another base. I can't edit a configuration file
  that way. One recipe would block my hosts, templates and agents too, until I exported again from the old machine or
  restarted Farhelm to make it forget. The snapshot might be gone anyway.

The other leftovers are covered: the release notes get merged before a release, and the documentation has a note.

#### What the user would still run into

An imported recipe can have a base that was just deleted, and a snapshot chosen while its build is finishing can
disappear later. Neither is fundamentally necessary. The first would need a warning about missing bases at import, the
second coordination with builds. A typical user is unlikely to hit either: one needs a deleted sandbox whose snapshot is
a base on another machine, the other an unfinished build's snapshot picked by hand. The recipe itself stays and needs a
new base.

#### Doubts

If this turns out to happen, the better fix is to say after an import which recipes have a missing base, whenever it was
deleted.

#### What changed

B showed that the block in Settings can end before the deletion does, which I hadn't noticed. That makes the overlap a
little more likely than I assumed. My answer stays, because the refusal covers only one timing of the problem and could
hold up the whole import.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I'm moving my configuration to another machine and cleaning up old Tensorlake sandboxes. Farhelm tells me a deletion is
taking longer and will continue. I move on, import my configuration, and later discover that a recipe I brought across
cannot be rebuilt because its base disappeared.

#### Decision

Revisit the accepted exception for configuration imports. Refuse an import containing a snapshot base that this helm is
already deleting or remembers having deleted or possibly deleted, with the same explanation as an ordinary recipe save.

#### Why

This is a realistic sequence across the two plans. Settings prevents an import while its own Delete request is
outstanding, but that protection ends when the request times out or Settings is reopened. The helm can still be deleting
snapshots.

The new deletion records already answer precisely the question an import needs to ask. Check the incoming bases when
committing the configuration, in the same order against deletion as an ordinary save. There is no need to prevent
unrelated imports or wait for Tensorlake.

The maintainer explicitly accepted this exception. I would reconsider it because the apparent protection in Settings
ends before the underlying work does.

The speculative test timeout needs no action. Combine the overlapping release notes during curation and correct the
older claim that no snapshots can already have been deleted.

#### What the user would still run into

A snapshot chosen while a build completes can still become a managed output and disappear later. Preventing that
requires reconciling the new ownership with existing bases before publication or retirement. It requires manually
selecting an unfinished build's output, but can break a saved recipe.

#### Doubts

The frequency of either overlap is unknown. The maintainer may reasonably prefer to retain both exceptions.

Option: B Confidence: unsure Limits: avoidable

### Q4: B, final answer

#### As the user

I'm moving to another machine. I clean up an old Tensorlake sandbox and import my configuration. The import succeeds,
but a recipe I brought across can no longer be rebuilt because its starting snapshot was deleted.

I'd want Farhelm to tell me if it already knew that snapshot was disappearing.

#### Decision

Revisit the import exception. Check incoming recipe bases against snapshot deletions Farhelm knows about, and explain
any conflict before replacing the configuration.

#### Why

The two operations have a natural connection during migration. An old sandbox can appear under **Sandboxes not on this
helm** precisely because I'm using a new installation.

The Settings safeguard ends when the outstanding Delete request returns, even if cleanup continues. The helm already
remembers active and recent deletions separately from that request. Checking imported bases against those records would
reuse the protection ordinary recipe saves receive.

There is a real tradeoff. Refusing an entire import because one base is already gone could prevent recovery of unrelated
settings. I'd distinguish an active deletion from a completed one and consider a warning for the latter.

The documentation note, release-note curation and speculative test timeout need no additional work.

#### What the user would still run into

A manually selected snapshot that subsequently becomes a recorded build output can disappear on replacement. Preventing
that requires checking existing recipe bases when recording or retiring outputs. This requires deliberately selecting an
unfinished build's snapshot, so the exposure is small.

#### Doubts

The appropriate behavior for importing a configuration containing an already missing base deserves a maintainer
decision.

#### What changed

A and C correctly emphasize the accepted scope. I remain concerned because the operations needn't coincide precisely.
Farhelm remembers completed deletions too, and migration gives both actions a common purpose. Their argument does make
me less inclined to refuse the entire import unconditionally.

Option: B Confidence: unsure Limits: small

### Q4: C, first answer

#### As the user

Everything else in the Tensorlake snapshot cleanup and sandbox setup changes already works cleanly: recipe saves and
snapshot deletions take turns safely, unrelated reads survive a broken recipe record, confirmations clarify "on this
helm," and silent setup command failures now show their exit code or signal alongside error output. I wouldn't run into
any other unaddressed problem from this plan beyond Q1–Q3.

#### Decision

Nothing else needs a fix, follow-up, or decision beyond Q1–Q3.

#### Why

Inspecting the three landed commits (`3551b1691`, `95f7b4e62`, `3909805a7`) and the report's leftovers shows no
remaining defects:

- `SnapshotDeletionClaims` handles concurrent attempts, settled-entry eviction, and `Auth`/`Refused` vs
  `Conflict`/`Deleted` transitions cleanly; `sweep_sandbox_snapshots` formats only the top-level `anyhow` error without
  leaking SQLite diagnostics.
- The two remaining coordination gaps (configuration import overlapping leftover cleanup, and choosing a snapshot as a
  base while its build is still completing it) were already decided by the maintainer during planning (D5, D6) and
  written into `R-NEGBF` and `R-9ANMT`.
- The docs note (`recipe-base-snapshot-survives-cleanup.md`) is already filed for the docs refresh.
- The two overlapping draft changelog fragments (`keep-recipe-base-snapshot.md` and `tensorlake-recipe-cleanup.md`) will
  be merged during release curation as usual.
- The 1-second test bound in `sandbox_setup_reports_command_status_and_stderr` matches an existing test right below it
  (`an_ssh_wait_without_answers_ends_at_its_deadline`), has never flaked, and isn't worth widening production signatures
  for.

#### What the user would still run into

The two rare limits already accepted at planning remain: importing a configuration during a leftover sandbox cleanup can
bring in a recipe whose base is being deleted, and choosing a snapshot while its build is still finishing it can allow
later replacement or deletion to remove it. Both are avoidable with extra cross-path locking or tracking, but small and
already accepted.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I delete sandboxes, save recipes, and retry failed setups; recipes keep their base snapshots, and conflicting saves are
refused with an explanation while keeping my edits. Beyond Q1–Q3, I wouldn't run into an unaddressed problem from this
plan in ordinary use.

#### Decision

Nothing else needs a fix, follow-up, or decision beyond Q1–Q3. Keep the accepted exception that configuration import
does not coordinate with leftover sandbox cleanup.

#### Why

Member B's proposal to check `SnapshotDeletionClaims` during configuration import actually creates a worse user trap if
it checks settled claims (`Deleted` or `Uncertain`). Unlike the recipe editor—where a refused save lets you change one
field and save again—a configuration bundle is an immutable archive exported from another machine. Refusing an entire
import because a backup includes a recipe referencing a snapshot this helm deleted hours ago leaves the user with no
in-app way to edit the archive before importing; they would have to restart Farhelm just to clear in-memory claims.

Narrowing that check to only _in-flight_ deletions would avoid the settled-claim trap, but only covers a double-rare
overlap: Settings already blocks imports while a leftover delete is active (`leftover_delete_active`), so the overlap
requires a leftover deletion timing out past 20 seconds (or Settings reopening) at the exact moment you import a bundle
whose recipe depends on a snapshot from that very leftover sandbox you just chose to destroy. The consequence is
small—the recipe itself still imports and only needs a different base—and the maintainer already accepted this exception
(D5 / `R-NEGBF`).

#### What the user would still run into

The two rare limits already accepted at planning remain: importing a configuration during a background leftover cleanup
can import a recipe whose base is being deleted, and selecting a snapshot while its build is still finishing can let
later replacement or deletion remove it. Both are avoidable with extra cross-path coordination, but small.

#### Doubts

None.

#### What changed

Held Option A. Member B's strongest point is that Settings' own guard (`leftover_delete_active`) ends once a leftover
delete carries on past 20 seconds or Settings reopens, while `SnapshotDeletionClaims` already exists in memory. That
didn't change my mind because rejecting an immutable import bundle over settled in-memory claims traps users with no
edit path, and blocking only on timed-out in-flight leftover deletes is too narrow an overlap to overturn the
maintainer's D5 decision.

Option: A Confidence: confident Limits: small
