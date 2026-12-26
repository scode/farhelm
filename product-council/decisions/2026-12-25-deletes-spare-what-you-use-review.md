# Follow-ups after making deletes spare recipe snapshots and checkouts in hidden folders

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of deletes-spare-what-you-use
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes closed three ways a delete in Farhelm could remove work you did not mean to lose: emptying the trash
could delete a checkout placed inside Farhelm's hidden trash folder; tidying up Farhelm's hidden folder of ready-made
repository clones (kept to speed up launches) could delete a checkout placed inside one; and deleting a Tensorlake
sandbox deleted every snapshot of that sandbox, even one a recipe used as its base. Farhelm now refuses new checkout
folders inside either hidden folder when starting a session, and deleting a Tensorlake sandbox now keeps any snapshot
that a recipe on this helm uses as its base. Reviewing those changes raised six follow-up questions:

1. **Recipe saved while a sandbox is already being deleted:** When Farhelm deletes a Tensorlake sandbox, it reads this
   helm's saved recipes once and then deletes the sandbox's other snapshots one by one. If you save a new or edited
   recipe based on one of those snapshots while deletion is already running—a window that normally takes seconds, but
   can take minutes when a sandbox has many snapshots—Farhelm does not notice and still deletes that snapshot. Should
   Farhelm leave that window as it is, re-check saved recipes right before deleting each snapshot, or coordinate sandbox
   deletion with recipe saves so a snapshot is spared if the recipe is saved first and the save is refused with an
   explanation once Farhelm has already started deleting that snapshot?
2. **Unreadable stored recipe blocking unrelated sandbox deletes and launches:** To avoid deleting a snapshot a recipe
   needs, Farhelm now refuses to finish deleting a Tensorlake sandbox if it cannot read its stored recipes (for example
   after going back from a newer version of Farhelm). Right now Farhelm reads every saved recipe in full even when the
   sandbox being deleted has no snapshots at all, and even when an operation only needs recipe names or recipe settings
   rather than past build records. As a result, a single unreadable recipe leaves every deleted Tensorlake sandbox stuck
   in **Hosts** after the sandbox itself has been shut down, breaks listing and deleting leftovers under **Sandboxes not
   on this helm**, and can even block ordinary agent launches. Should Farhelm leave this check as it is, skip reading
   recipes only when a sandbox has no snapshots, or also change each operation to read only the parts of saved recipes
   it actually needs while still refusing to delete actual snapshots when a recipe's settings cannot be checked?
3. **Temporary build-sandbox cleanup sparing user-taken recipe-base snapshots:** Deleting an ordinary Tensorlake sandbox
   now keeps snapshots used as recipe bases on this helm. When Farhelm automatically cleans up a temporary sandbox it
   created while building or preparing a recipe, however, it only spares snapshots Farhelm itself built for a recipe,
   not snapshots a recipe uses as its base. If you manually took a snapshot of a build sandbox (or picked up an
   unrecorded snapshot left behind after an interrupted build) and saved a recipe based on it, build cleanup still
   deletes that snapshot. Should temporary build-sandbox cleanup stay as it is, or also spare any snapshot used as a
   recipe base on this helm?
4. **Checking against a live Tensorlake account whether a named image can depend on a snapshot:** Farhelm's snapshot
   protection checks recipes based directly on a snapshot ID, not recipes based on a named Tensorlake image. Farhelm
   also finds a sandbox's snapshots by asking Tensorlake which snapshots came from that sandbox after stopping it.
   Nobody has tested against a real Tensorlake account whether deleting a snapshot breaks creating a new sandbox from a
   named image registered from that snapshot (or causes Tensorlake to refuse the deletion), nor verified that a snapshot
   you took manually still reports its source sandbox after the sandbox stops (if it does not, Farhelm would not have
   been deleting manual snapshots in the first place). Should Farhelm leave this unverified until a problem shows up, or
   run a one-off cheap check against a live Tensorlake account and change Farhelm only if a real gap turns up?
5. **Saying "a recipe on this helm" in every sandbox delete confirmation:** Because Farhelm can only see recipes saved
   on the helm where you run the delete, deleting a Tensorlake sandbox still deletes snapshots used only by a recipe on
   another computer's helm. Under **Sandboxes not on this helm**, the delete confirmation already says "except any
   snapshot that a recipe on this helm uses as its base", while the other sandbox delete confirmations and the note
   shown before creating a new Tensorlake sandbox (which warns that deleting the sandbox later removes its snapshots)
   say only "a recipe". Should Farhelm keep the shorter phrasing there, add "on this helm" across those prompts now, or
   bundle that wording fix with a separate open issue about warning before deleting another computer's live sandbox?
6. **Anything else beyond items 1–5:** Looking at everything shipped for both the hidden-folder checkout refusal and
   Tensorlake snapshot protection, does anything else need a fix or follow-up?

## As the user

1. I start deleting a Tensorlake sandbox that has accumulated many snapshots, so cleanup runs in the background for a
   minute or two. While that runs, I open **Recipes** and save a recipe using one of those snapshots as its base.
   Farhelm confirms the save, and moments later its own cleanup deletes that snapshot anyway, so the recipe fails the
   next time I rebuild it. I expect Farhelm either to spare a snapshot it accepted in a recipe before deleting it, or to
   tell me right away when I click Save that deletion is already underway.
2. I tried a newer version of Farhelm, saved a recipe, and went back to an older version that cannot read that recipe.
   Now I delete an unrelated Tensorlake sandbox that has zero snapshots. Farhelm shuts down the sandbox, then refuses to
   finish removing it and leaves the dead host stuck in **Hosts** because of a recipe I was not touching—and listing or
   deleting leftovers under **Sandboxes not on this helm** (and even starting unrelated agent sessions) fails because of
   that same unreadable recipe. If there are no snapshots to protect, I expect the delete to finish.
3. A recipe build is interrupted (or I snapshot a running build sandbox in Tensorlake), I grab the snapshot's ID, and I
   save a new recipe based on it. Farhelm accepts the recipe without complaint. Later, when Farhelm retries the original
   build or cleans up that temporary build sandbox in the background without asking, it quietly deletes my snapshot and
   breaks the recipe I just saved.
4. I customize a sandbox, snapshot it, register that snapshot under a memorable image name in Tensorlake, and base a
   recipe on that image name. Later I delete the old sandbox, trusting Farhelm's promise that snapshots a recipe uses
   are kept. If Tensorlake ties that image to the snapshot, my recipe stops building—and right now nobody has even
   confirmed on a real Tensorlake account how named images or manual snapshots behave when a sandbox is deleted.
5. I use Farhelm on both a desktop and a laptop with the same Tensorlake project. On my desktop I save a recipe based on
   a snapshot of a sandbox I originally created from my laptop. Back on the laptop, I delete that sandbox. The
   confirmation promises to keep any snapshot that "a recipe uses as its base". I have such a recipe, so I confirm—and
   Farhelm deletes the snapshot and breaks my desktop's recipe. Had it said "a recipe on this helm", I would have known
   to stop.
6. After these changes, checkout folders inside Farhelm's hidden trash or ready-clone folders are refused cleanly with
   instructions on which settings to change, and deleting a sandbox keeps snapshots used as recipe bases on this helm.
   Still, a sandbox I delete to stop paying for it disappears from **Hosts** without reminding me in the delete prompt
   that any kept snapshot stays on my Tensorlake bill, checkouts placed inside those hidden folders before this update
   are not retroactively guarded, and the documentation pages on managing hosts and Tensorlake sandboxes still say all
   snapshots are deleted until the next documentation update.

## Decision

1. **Recipe saved while a sandbox is already being deleted — tentative:** Recommendation (two of three members):
   coordinate sandbox snapshot deletion with recipe saves on this helm across every way Farhelm deletes a sandbox
   (deleting a sandbox from **Hosts**, deleting a leftover under **Sandboxes not on this helm**, and automatic cleanup
   of temporary build sandboxes). If a recipe is saved before Farhelm starts deleting a given snapshot, Farhelm spares
   that snapshot; if Farhelm has already started deleting it, Farhelm refuses the save with an explanation and keeps
   your edits intact, without blocking unrelated recipe saves. Leaving the single upfront recipe read as it is was
   turned down by all three members because destroying a snapshot after confirming a recipe save for it loses work
   quietly. One member recommends only re-checking saved recipes right before deleting each snapshot, without tracking
   which snapshot is currently being deleted, because that extra coordination only covers the brief moment a single
   snapshot is being deleted and does not catch a recipe saved right after deletion finishes.
   - _Limits:_ Once Farhelm has already sent a delete request for a snapshot to Tensorlake—including when a request
     times out without a clear reply—Farhelm cannot rescue that snapshot and has to refuse the conflicting save instead
     (necessary: deletion at Tensorlake cannot be undone once accepted). A recipe saved on another computer's helm is
     not visible here, so its base snapshot can still be deleted (necessary: separate helms do not share saved recipes).
     Saving a recipe with a snapshot ID _after_ deletion has already finished still succeeds at save time and fails at
     build time (avoidable by checking every saved snapshot ID with Tensorlake when you save, but small here because the
     snapshot was already gone and validating against Tensorlake on save is a separate feature).
2. **Unreadable stored recipe blocking unrelated sandbox deletes and launches — tentative:** Recommendation (two of
   three members): skip reading recipes whenever Tensorlake's snapshot list shows that the sandbox being deleted has no
   snapshots, and change each part of Farhelm to read only the pieces of a saved recipe it actually needs (only recipe
   names when recognizing build sandboxes or starting sessions, and only recipe settings rather than past build records
   when checking snapshot bases). Keep refusing to delete snapshots—and keep the host listed—when a sandbox actually has
   snapshots and any saved recipe's settings cannot be read. Leaving the unconditional recipe check as it is, or fixing
   only the zero-snapshot check and leftover listing without fixing the other places in Farhelm that read whole recipes
   unnecessarily, was turned down by all three members because an unreadable recipe build record still blocks unrelated
   sandbox deletes and ordinary agent launches. One member agrees with skipping zero-snapshot checks and reading only
   what each action needs, but also wants Farhelm to scan an unreadable recipe's stored text for each snapshot's ID when
   a sandbox _does_ have snapshots, keeping matches and deleting the rest; the two-member majority turned that down as
   unsafe for an irreversible delete because a damaged recipe or a newer Farhelm version could store the reference
   differently and omit that exact ID, destroying a recipe's base on a guess.
   - _Limits:_ Under the majority recommendation, if a sandbox genuinely has snapshots (which can only be checked after
     the sandbox stops, since a sandbox that is still suspending may still be writing a snapshot) and any saved recipe's
     settings cannot be read, Farhelm still leaves those snapshots and keeps the host listed until a version of Farhelm
     that can read the recipe runs (necessary according to the majority, because Farhelm cannot rule out that the
     unreadable recipe uses one of those snapshots; the dissenting member considers this avoidable via text scanning for
     snapshot IDs). If Tensorlake cannot return the snapshot list or Farhelm cannot read its local storage at all,
     cleanup still waits (necessary). The unreadable recipe itself stays unusable until a compatible version runs
     (necessary).
3. **Temporary build-sandbox cleanup sparing user-taken recipe-base snapshots — confident:** Fix this in a small
   follow-up so automatic cleanup of Farhelm's temporary build and preparation sandboxes also spares any snapshot that a
   recipe on this helm uses as its base, following the same rule as deleting any other Tensorlake sandbox. Continue
   refusing recipes that try to use snapshots Farhelm itself built and manages for a recipe. Leaving build-sandbox
   cleanup outside the rule was turned down because Farhelm accepts manual or unrecorded snapshots in recipes and build
   cleanup runs automatically without asking; allowing recipes to base directly on snapshots Farhelm itself built for
   another recipe was turned down because Farhelm would have to track shared ownership across rebuilds and recipe
   deletes, and the refusal already explains that you can take your own snapshot instead.
   - _Limits:_ Kept snapshots continue to incur Tensorlake storage charges until you remove them at Tensorlake
     (necessary: keeping the snapshot is the point, and Tensorlake bills for storage). A snapshot used only by a recipe
     on another computer's helm is still deleted (necessary: separate helms cannot see each other's recipes). You still
     cannot base a recipe directly on snapshots Farhelm itself built for another recipe (avoidable, but small: the
     refusal explains why and you can make your own snapshot).
4. **Checking against a live Tensorlake account whether a named image can depend on a snapshot — confident:** Run a
   one-off, low-cost check against a live Tensorlake account using throwaway resources to test two things: whether
   deleting a snapshot breaks creating a fresh sandbox from a named image registered from that snapshot (or causes
   Tensorlake to refuse deleting the snapshot), and whether manually taken snapshots still report their source sandbox
   after the sandbox stops. Open a follow-up change only if the check confirms that images break, a Tensorlake refusal
   leaves sandbox deletion stuck, or manual snapshots behave differently than expected. Leaving this unverified was
   turned down because notes from an earlier manual test against Tensorlake describe an image as pointing to its
   snapshot and Farhelm's automated tests used a simulated Tensorlake service rather than a real account; committing up
   front to protecting image-backed snapshots before running the check was turned down because each possible live result
   calls for a different fix (or none at all), and an unnecessary extra lookup during every delete would add another way
   deletes can fail and keep billed snapshots for no reason.
   - _Limits:_ Until the check runs, a recipe based on a named image could still lose its ability to rebuild if
     Tensorlake ties images to snapshots (necessary until checked, and the check itself settles it). Tensorlake is an
     external service that can change behavior later or keep image-to-snapshot links hidden from its interface
     (necessary: third-party service limit).
5. **Saying "a recipe on this helm" in every sandbox delete confirmation — confident:** Add "on this helm" to every
   remaining Tensorlake sandbox delete confirmation (deleting a sandbox host, deleting the last session in a sandbox,
   and bulk deletion) and to the note shown before creating a new sandbox, matching the wording already used under
   **Sandboxes not on this helm**. Make this small wording fix directly without waiting for the separate open issue
   about warning before deleting another computer's live sandbox. Keeping "a recipe" on this helm's own sandboxes was
   turned down because a multi-helm user can base a recipe on computer B on a snapshot of a sandbox created on computer
   A, making the confirmation false at an irreversible prompt. Bundling it with the live-sandbox warning was turned down
   because the two warnings appear in different dialogs and answer different questions (which snapshots survive versus
   whose running sessions you might destroy), so bundling only delays a three-word correction behind an undecided
   separate issue.
   - _Limits:_ Deleting a sandbox on one computer still deletes snapshots used only by a recipe on another computer's
     helm, though the confirmation now says so plainly (necessary: separate helms do not share saved recipes). There is
     no **Keep all snapshots** choice in the delete dialog for that two-computer case (avoidable, but small: once the
     warning is accurate, you can cancel and delete the sandbox from the helm that holds the recipe—or save the recipe
     here first—whereas adding a keep-all option complicates every delete prompt and risks leaving forgotten billed
     snapshots behind).
6. **Anything else beyond items 1–5 — tentative:** Recommendation (two of three members): nothing else needs a fix or
   follow-up beyond items 1–5. Keeping checkout-path refusal as the whole fix for folders inside Farhelm's hidden trash
   or ready-clone folders, leaving kept snapshots unlisted in delete prompts, and leaving the two outdated documentation
   pages to the regular documentation update all match what was previously decided. One member (unsure) recommends
   adding a short sentence about continuing snapshot storage charges to the delete confirmations alongside item 5's
   wording fix, while agreeing not to list individual snapshots in the prompt, not to add protection for checkouts
   placed inside hidden folders before this update, and to leave documentation pages to the regular documentation
   update. Listing every kept snapshot and recipe in the delete dialog was turned down by all three by the end because
   it would require asking Tensorlake for snapshots before showing the delete prompt and goes beyond what the maintainer
   previously chose; adding retroactive protection for checkouts placed inside hidden folders before this update was
   turned down because reaching that state requires manually entering a hidden Farhelm path and Farhelm already refuses
   to permanently delete a trashed checkout if an active session still uses another checkout inside it.
   - _Limits:_ Kept snapshots continue billing at Tensorlake without a billing sentence in the delete confirmation or a
     list of kept snapshots in Farhelm (avoidable; small according to the majority because few users base recipes on
     manual snapshots, the recipe shows the snapshot ID, the release note mentions the cost, and omitting dialog
     listings was previously chosen, while the dissenting member treats omitting a short billing sentence as an
     avoidable limit worth closing alongside item 5). A checkout already placed inside Farhelm's hidden trash or
     ready-clone folders before this update can still be lost if the outer folder is cleaned up when no session uses it
     (avoidable, and serious if it happens, but treated as small by the majority because reaching that state requires
     manually configuring a hidden path and was explicitly left out before). The documentation pages on managing hosts
     and Tensorlake sandboxes still say all snapshots are deleted until the next documentation update (avoidable, but
     small: temporary, and the older text errs toward caution while the in-app prompts are accurate).

## Why

1. **Mid-delete recipe saves:** Accepting a recipe save and then letting Farhelm's own running cleanup destroy its base
   snapshot is silent data loss, which matches the maintainer's 2026-12-24 ruling to close rare data-loss gaps. Unlike a
   save made _after_ deletion finishes (where the snapshot is already gone), here the snapshot still exists when Farhelm
   confirms the save. In the implementation, `delete_binding` and `snapshots_to_delete` in
   `crates/farhelm-helm/src/tensorlake/hosts.rs` (shared with `orphans.rs`, and `build.rs` once Q3 lands) read
   `tensorlake_recipe_rows()` once before looping through snapshot deletions. The majority judged that adding a small
   in-memory reservation set shared between the per-snapshot deletion loop (claiming a snapshot right after re-checking
   recipes and releasing via a drop guard, with no lock held across network calls and careful handling of timed-out
   deletes) and `create_tensorlake_recipe` / `update_tensorlake_recipe` in `recipes.rs` (right next to
   `refuse_owned_snapshot`) is small enough to close the whole mid-delete race without blocking unrelated saves. The
   minority judged re-checking recipes inside the loop to be enough because the remaining per-request race window is
   brief and post-delete stale IDs remain a separate problem.
2. **Unreadable stored recipes:** One broken recipe should stay contained (the maintainer's 2026-12-24 containment
   ruling). Checking whether a sandbox has any snapshots in `snapshots_to_delete` before reading recipes unblocks
   snapshot-less host deletes, but `tensorlake_recipe_rows()` currently decodes both `spec_json` and `state_json` for
   every caller even when most callers discard one or both columns: `orphans.rs::known_sandboxes` and
   `agent_requests.rs` need only recipe names, `hosts.rs` needs only `spec_json` (so an unreadable `state_json` should
   not block even a sandbox _with_ snapshots), and `podman.rs` and `key_check.rs` discard `spec_json`. Column-scoped
   reads fix the whole pattern cheaply without redesigning catalog error handling. When a sandbox does have snapshots
   and a recipe's `spec_json` is unreadable, the majority kept fail-closed refusal because searching raw text for a
   snapshot ID risks destroying a recipe's base if a row is truncated or a future format stores references differently.
3. **Build-sandbox cleanup:** Once Farhelm allows saving a recipe based on a snapshot of a temporary build sandbox
   (including an unrecorded builder snapshot left after a crash, `R-6982A`), silently deleting that snapshot during
   automatic rebuild or retry cleanup breaks user work with no prompt to warn them. `recorded_tensorlake_snapshots()` in
   `crates/farhelm-helm/src/tensorlake/build.rs` already queries `tensorlake_recipe_rows()` and discards the recipe
   definition with `_`, so sharing the recipe-base extraction helper with `snapshots_to_delete` adds roughly ten lines,
   no extra database queries, and one consistent protection rule across every Tensorlake snapshot sweep.
4. **Live Tensorlake check on named images and user snapshots:** Everything in `#6166` ran only against a fake
   Tensorlake API. Tensorlake's docs show that an existing snapshot can be registered as a named image, and
   `lore/2026-11-03-tensorlake-sandbox-hosts-design.md` describes an image as "only a pointer to its snapshot"—but that
   experiment only tested that _existing_ sandboxes survived snapshot deletion, not whether creating a _new_ sandbox
   from the image works, whether Tensorlake refuses deleting a snapshot referenced by an image (which would wedge
   sandbox cleanup), or whether Tensorlake's REST API even exposes image-to-snapshot links under an API key. A
   five-minute check costing pennies on a real account answers both the image question and whether user-taken snapshots
   carry `sandbox_id` in `GET /snapshots`, avoiding speculative code and an unnecessary per-delete lookup if images are
   independent.
5. **"On this helm" wording:** Saying "a recipe" when only this helm's recipes are checked is untrue for multi-helm
   users at an irreversible prompt, conflicting with the 2026-12-24 rulings that messages tell the truth and delete
   questions show what you agree to. `settings/tensorlake_sandboxes.rs` already says `"a recipe on this helm"`. Adding
   those three words to the four remaining strings in `crates/gui/farhelm-gui/src/environment_ui.rs` and the matching
   pre-creation note in `crates/farhelm-helm/src/environment/mod.rs` (plus updated reference pictures) is tiny and
   independent of `review_feedback_queue/delete-question-hides-other-computers-sandbox.md`, which targets the leftover
   dialog in `settings/tensorlake_sandboxes.rs` and an untriaged question about ending another computer's live sessions.
6. **Anything else:** Inspecting commits `2ed2a85ff`, `47f6ffe10`, and `76422b73b` and their specs turned up no further
   behavioral bugs. In the 2026-12-24 triage records (`TRIAGE_OUTCOMES_ARCHIVE.md`) and maintainer review of
   `product-council/decisions/2026-12-24-rare-secret-and-data-gaps.md`, the maintainer explicitly scoped the fixes to
   refusing new nested checkout roots (without retroactive cleanup guards) and keeping recipe-base snapshots without
   listing kept snapshots/recipes/costs in the delete dialog (noting the council's additions were not part of the chosen
   triage option). User-facing docs (`manage-hosts.mdx` and `tensorlake-sandboxes.md`) are deliberately fenced off from
   code plans under `website/AGENTS.md` and updated during docs refreshes from `CONTRACT/` and `releasing/changelog.d/`,
   both of which already carry the full behavior and billing caveat. The remaining test-log slot leak in
   `procs.rs::sleeper::command` is minor internal test hygiene invisible to users.

## Where the members differed

1. **Q1 (mid-delete recipe save race):** In Round 1, Member A picked Option A (leave as-is: the user already confirmed
   deleting the sandbox, re-checking is timing-dependent, and a lock adds interaction without fixing a save right after
   delete finishes), while Members B and C picked Option C (coordinate saves and deletion with a per-snapshot
   reservation). In Round 2, Member A moved from A to B (re-check stored recipes right before deleting each snapshot,
   across all cleanup paths, without adding a reservation), persuaded that destroying a snapshot after accepting a
   recipe for it differs from a post-delete save. Members B and C held Option C, producing a 2–1 tentative
   recommendation. The strongest argument against the majority recommendation is Member A's: the reservation adds shared
   state only to catch a save during the brief individual delete request, while a save one second after deletion
   finishes still succeeds and fails later at build time unless saves check Tensorlake directly.
2. **Q2 (unreadable stored recipe blocking snapshot-less sandbox delete — chair correction):** In Round 1, the three
   members split three ways: Member A picked `other` (scan raw text of unreadable recipes for snapshot IDs and read
   names only for leftover sandboxes), Member B picked Option B (skip recipe reads when zero snapshots and read names
   only in `orphans.rs`), and Member C picked Option C (skip when zero snapshots, add column-scoped reads across all
   `tensorlake_recipe_rows()` callers, and keep failing closed on snapshots when a recipe's `spec_json` is unreadable).
   In Round 2, all three entered Option C with `confident` and `necessary`: Member B joined Member C after seeing the
   same over-broad decoding across sibling callers (including unreadable `state_json` blocking deletes in `hosts.rs`),
   and Member A moved from `other` to Option C after confirming the failure also breaks `agent_requests.rs`—but Member A
   explicitly kept raw-text ID scanning of unreadable recipes for sandboxes _with_ snapshots, which Members B and C both
   explicitly rejected as unsafe for irreversible deletion. **Chair correction to the script's comparison:** because the
   script compares option letters only, it reported Q2 as `agreed, all confident`. On substance the members split 2–1 on
   how to handle an unreadable recipe definition when a sandbox has snapshots, so the chair corrected Q2's outcome to
   `tentative`. The strongest argument against the majority recommendation is Member A's: because suspending sandboxes
   creates snapshots, many real sandboxes have snapshots and stay stuck under fail-closed handling whenever a single
   recipe definition is unreadable.
3. **Q3 (build-sandbox cleanup sparing recipe-base snapshots):** All three members agreed unanimously on Option B with
   confidence and no avoidable limit that matters in Round 1, so Q3 was settled without a second round. The only note of
   caution was Member A's observation that manually snapshotting a temporary build sandbox is rare enough to bundle with
   Q2 rather than treat as a heavy standalone project (though all three noted the fix is roughly ten lines and also
   covers unrecorded snapshots left after an interrupted build).
4. **Q4 (checking whether a Tensorlake image can depend on a snapshot):** In Round 1, Member A picked `other`
   (`unsure`), recommending protecting snapshots referenced by named images as well (starting with a quick live test and
   stopping if the image does not break), while Members B and C picked Option B (one-off live check first, follow-up
   only if confirmed; Member B initially marked `Limits: avoidable` for the unanswered risk). In Round 2, Member A moved
   to Option B (`confident`, `necessary`) after the chair verified that the November 3 note tested only _existing_
   sandboxes surviving deletion and Member B noted that Tensorlake might refuse deletion rather than breaking the image;
   Member B withdrew `Limits: avoidable`, agreeing that running the check resolves the unknown. That produced a
   unanimous, confident decision. The strongest argument against stopping at a check is Member A's note that manual
   checks requiring a live account risk being put off indefinitely unless tracked.
5. **Q5 ("a recipe" vs "a recipe on this helm" wording):** All three members agreed from Round 1 on adding "on this
   helm" everywhere. In Round 1, Members A and B picked Option B (fix now separately, with Member B flagging the lack of
   a **Keep all snapshots** option as `avoidable`), while Member C picked Option C (bundle with
   `delete-question-hides-other-computers-sandbox.md`). In Round 2, Member C moved from C to B (recognizing the other
   finding is untriaged and affects a separate dialog that already says "a recipe on this helm"), and Member B
   downgraded the missing **Keep all snapshots** option from `avoidable` to `small`, yielding a unanimous, confident
   decision. The strongest argument against the decision is Member C's Round 1 preference for a single pass over all
   multi-helm delete dialogs, paired with Member B's point that a multi-helm user still has to cancel and work around
   the lack of a keep-all toggle.
6. **Q6 (anything else beyond Q1–Q5):** In Round 1, Members A and C picked Option A (nothing else; both `confident`,
   `small`), while Member B picked Option B (`unsure`, `small`), asking to name kept snapshots, recipes, and continuing
   storage cost in the delete question, report what was kept, update the two docs pages, and protect pre-existing nested
   checkouts. In Round 2, Members A and C held Option A, pointing to the 2026-12-24 triage records and
   `website/AGENTS.md` docs boundary, while Member B (`unsure`, `avoidable`) narrowed its recommendation to adding a
   single short sentence about continuing snapshot storage charges alongside Q5's wording change. That left a 2–1
   tentative recommendation. The strongest argument against the majority recommendation is Member B's narrowed point:
   accepting storage costs at triage does not mean leaving users silent about them in the delete prompt, release notes
   are easy to miss, and one sentence alongside Q5 is cheap.

## Members' answers

### Q1: A, first answer

#### As the user

I saved a snapshot of a sandbox, then deleted the sandbox. The question said its snapshots would go, except any that a
recipe uses. A few seconds later I save a recipe based on that snapshot, and its first build fails.

I'd be annoyed. But the same happens if I save the recipe a minute after the delete finishes, and there I'd see it as my
mistake: no recipe used the snapshot when I agreed to delete it.

#### Decision

Leave it. A recipe that exists when the snapshots start being deleted protects its base; one saved later doesn't.

#### Why

The user confirmed deleting these snapshots, so this isn't an unasked-for loss.

Checking again before each snapshot would be cheap, but would only make the outcome depend on timing: the recipe is
saved in time for the tenth snapshot, not the first. A lock would be dependable only while the delete runs, and it adds
a new interaction between saving and deleting. Neither helps the far likelier case of saving the recipe just afterwards.

The case is also narrow. A snapshot of a working Farhelm sandbox is refused as a base unless Farhelm was first removed
from it.

#### What the user would still run into

- A recipe saved during the delete can lose its base, and the save doesn't say so. The first build reports it. Nothing
  fundamental requires this, but it needs a save within seconds of confirming the opposite. A typical user wouldn't meet
  it. Removing it would take a lock, or a check with Tensorlake when saving.

#### Doubts

Checking again is only a few lines, so a sensible person could add it as cheap insurance for sandboxes with many
snapshots.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I delete a sandbox with many snapshots, and the cleanup runs for a minute or two. Meanwhile I save a recipe based on one
of them. Farhelm accepts it, then deletes the base a minute later. I'd be right to say that Farhelm knew I wanted that
snapshot before it deleted it.

#### Decision

Before deleting each snapshot, Farhelm checks again whether a recipe uses it, and keeps it if one does. This covers
every delete of a sandbox, including Farhelm's own cleanup.

#### Why

A recipe that is already saved is the clearest sign that the snapshot is still wanted. The check is a quick local read,
and moving it inside the loop is a few lines.

The reservation adds little on top. It only matters for a save that lands during the single request deleting that very
snapshot. The snapshot is lost either way; the reservation only changes when the user hears about it. A save just after
that request finishes would still be accepted, unless Farhelm also remembered deleted snapshots. That is shared state
between saving and deleting, for a moment that normally lasts under a second.

#### What the user would still run into

- A recipe saved while its own snapshot is being deleted, or afterwards, is accepted, and its first build fails. The
  snapshot can't be saved by then, which is necessary. The missing warning isn't, but a typical user wouldn't meet it.
  Removing it would take asking Tensorlake on every save whether the snapshot exists, which would cover far more than a
  reservation.

#### Doubts

If the maintainer wants no gap at all, the reservation is workable and moderately small.

#### What changed

I moved from A to B. I had said that checking again only makes the outcome depend on timing. B and C are right that
destroying a snapshot after accepting a recipe for it is different from deleting it before the recipe exists. Their
argument supports checking again, but not the extra reservation.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I’ve copied a snapshot ID from Tensorlake. While Farhelm is deleting the sandbox it came from, I finish setting up a
recipe with that ID. Save succeeds. I discover weeks later that the recipe can't be rebuilt because Farhelm deleted its
base. By then my only copy of that setup may be gone.

#### Decision

Coordinate recipe saves and snapshot deletion on this helm. If the save wins, keep the snapshot. If deletion has already
claimed it, refuse the save, explain why and leave my edits intact.

#### Why

The order in which I finish two related tasks shouldn't decide whether Farhelm silently destroys my work. The maintainer
already agreed to close rare gaps with precisely that consequence.

Checking again before each deletion narrows the window but leaves the same failure possible. Recipe creation and edits
already check whether Farhelm owns a snapshot before accepting it. Extend that protection to snapshots reserved for
deletion, including cleanup of leftovers and temporary build sandboxes. Unrelated saves should remain available
throughout.

#### What the user would still run into

Once Tensorlake has accepted an irreversible deletion, Farhelm cannot promise to rescue that snapshot. It should
distinguish deletion in progress from deletion confirmed, including when a request times out. A failed deletion should
allow a later save once the snapshot is known to be safe.

#### Doubts

The reservation needs careful handling after a lost reply or helm restart. Simply waiting for deletion to finish and
then accepting the supplied ID would recreate the problem.

Option: C Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

I start deleting a sandbox with many snapshots. While cleanup runs, I finish saving a recipe using one of them. Farhelm
accepts it, then deletes the snapshot. I might discover the damage weeks later, when I next rebuild.

I'd expect Farhelm to tell me immediately if I'm too late to save that recipe.

#### Decision

Coordinate recipe saves and snapshot deletion. Keep a snapshot if its recipe is saved before deletion claims it.
Otherwise refuse the conflicting save with an explanation and preserve the draft.

#### Why

The confirmation promises an exception for recipe bases. It gives me no reason to expect that exception to stop applying
halfway through cleanup.

A reservation for each snapshot lets unrelated saves proceed without waiting for Tensorlake. Checking again without
reserving the snapshot still permits a successful save immediately before an irreversible deletion.

The reservation must also handle uncertain outcomes. A timeout doesn't establish that Tensorlake abandoned the deletion.

#### What the user would still run into

Once Tensorlake has accepted deletion, Farhelm cannot guarantee recovery. A snapshot ID pasted after completed deletion
can still refer to something that no longer exists. Detecting that requires checking the ID against Tensorlake when
saving, a separate improvement.

#### Doubts

None.

#### What changed

A identifies a genuine distinction between saving during cleanup and saving afterwards. I still favor coordination
because Farhelm knows about its own ongoing deletion and can prevent a conflicting save. The existence of a separate
stale-ID problem doesn't justify silently accepting this one.

Option: C Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I start deleting a Tensorlake sandbox that has built up many snapshots, so cleanup runs in the background for a minute
or two. While it is deleting, I open Recipes and save a recipe using one of those snapshots as its base. Farhelm says
the recipe is saved, and moments later Farhelm itself deletes that snapshot, silently breaking the recipe I just
created. I would expect Farhelm either to spare the snapshot or to tell me right away that it is already being deleted.

#### Decision

Coordinate sandbox deletion with recipe saves so a snapshot cannot be silently deleted after a recipe using it is saved.
While Farhelm is deleting a sandbox's snapshots, it spares any snapshot saved before its turn and refuses a recipe save
that targets a snapshot whose deletion is already underway.

#### Why

A user losing a snapshot after Farhelm confirmed the recipe save is silent data loss, and rarity does not excuse losing
work (matching the 2026-12-24 rare-gaps decision). Re-checking recipes before each snapshot delete without coordination
shrinks the window but still leaves a race during each `delete_snapshot` request. A small in-memory reservation shared
between `snapshots_to_delete` (in `hosts.rs` / `orphans.rs`, and `build.rs` if Q3 is taken) and recipe writes
(`create_tensorlake_recipe` / `update_tensorlake_recipe` in `recipes.rs`, right beside `refuse_owned_snapshot`) closes
the window completely without holding any lock across network calls: check recipes and reserve each snapshot ID just
before deleting it, releasing via a drop guard afterward.

#### What the user would still run into

- A recipe saved on another computer's helm is not visible to this helm, so its base snapshot can still be deleted.
  Necessary: separate helms do not share recipe storage.
- Saving a recipe for a snapshot whose deletion request is already in flight is refused with a clear message instead of
  succeeding. Necessary: once sent, a vendor delete cannot be undone.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q1: C, final answer

#### As the user

I start deleting a Tensorlake sandbox that has built up many snapshots, so cleanup runs in the background for a minute
or two. While it is deleting, I open Recipes and save a recipe using one of those snapshots as its base. Farhelm
confirms the recipe is saved, and moments later Farhelm itself deletes that snapshot, silently breaking the recipe I
just created. I would expect Farhelm either to spare the snapshot or to refuse the save right away and tell me it is
already being deleted.

#### Decision

Coordinate sandbox deletion with recipe saves on this helm. If a recipe is saved before a snapshot's turn to be deleted,
spare the snapshot; if deletion has already claimed it, refuse the save with an explanation and keep the user's edits
intact.

#### Why

A user losing a snapshot after Farhelm confirmed saving the recipe is silent data loss, matching the 2026-12-24
rare-gaps ruling. Unlike saving a recipe _after_ deletion has already finished—where the snapshot is already gone—here
the snapshot still exists when Farhelm accepts the save, and Farhelm's own active cleanup then destroys it. Extending
`refuse_owned_snapshot` in `recipes.rs` with a small in-memory reservation set claimed and dropped via a guard per
snapshot in `snapshots_to_delete` (shared by `hosts.rs`, `orphans.rs`, and `build.rs`) closes the window completely
without holding any lock across network calls or blocking unrelated saves.

#### What the user would still run into

- A recipe saved on another computer's helm cannot be seen during deletion here, so its base snapshot can still be
  deleted. Necessary: separate helms do not share recipe storage.
- Once a snapshot's delete request is already in flight at Tensorlake, a recipe save targeting it is refused rather than
  rescuing it, and an ambiguous timed-out delete cannot prove the snapshot survived. Necessary: vendor delete cannot be
  undone once sent.

#### Doubts

None.

#### What changed

Held Option C. Member A's best point—that the user already confirmed deleting the sandbox and that a save right _after_
delete finishes still fails at build time—did not persuade me: mid-delete is different because the snapshot still exists
when Farhelm confirms the save, and Farhelm itself then destroys it. Extending the existing `refuse_owned_snapshot`
check with an in-memory reservation is small and clean.

Option: C Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

I tried a newer Farhelm, saved a recipe, and went back to the older version. Now I delete an unrelated sandbox. It is
shut down, but its host stays in my list with a message about a recipe I wasn't touching. Every other sandbox does the
same, and Farhelm can't delete that recipe either. I'd want my delete to finish.

#### Decision

An unreadable recipe shouldn't block a delete unless it might use one of that sandbox's snapshots. Farhelm keeps any
snapshot whose ID appears in the unreadable recipe and deletes the rest.

#### Why

Option B helps less than it seems. Suspending a sandbox leaves snapshots, so many sandboxes that have been used for a
while have some, and those would stay stuck.

Farhelm doesn't need to understand a recipe to protect its base. The base is stored as a plain ID in the recipe's text,
so searching that text is enough. If the ID isn't there, the recipe doesn't name that snapshot. This is a small change
in the one place both kinds of delete already share, and it needs none of C's rework of how recipes are read.

The list of leftover sandboxes has the same problem and needs only recipe names, which are stored separately. It should
read just those.

This is rare, because going back to an older version isn't supported. I'd do it because it is simple and follows the
agreed rule that one failure stays contained.

#### What the user would still run into

- If Farhelm can't read its database at all, deletes still wait. Necessary: nothing can then be checked.
- The unreadable recipe itself stays unusable until a version that understands it runs. Necessary: this version doesn't
  know what it means.

#### Doubts

A future version could refer to a base without its ID. That format change would have to keep the ID visible.

Option: other Confidence: confident Limits: necessary

### Q2: A, final answer

#### As the user

I went back to an older Farhelm, which can't read one of my recipes. I delete an unrelated sandbox. It shuts down but
stays in my list, with a message about a recipe I wasn't touching. I'd want the delete to finish, whether or not that
sandbox had snapshots.

#### Decision

An unreadable recipe only holds up what it could really affect. Sandboxes without snapshots are deleted normally. For
the others, Farhelm keeps any snapshot whose ID appears in the unreadable recipe, and deletes the rest. Features that
need only recipe names keep working.

#### Why

Skipping the check when there are no snapshots is right but not enough. Suspending leaves snapshots, so many used
sandboxes would still be stuck.

B and C call that necessary, but it isn't. A recipe stores its base as a plain ID, so Farhelm can look for that ID in
the recipe's text without understanding the rest.

C's wider point is also right. Several places read whole recipes and use only part. One is the ordinary path for a
session that an agent asks for, which fails on an unreadable recipe even when no sandbox is involved. Reading only what
each place needs is simple work.

#### What the user would still run into

- If Farhelm can't read its database at all, deletes that involve snapshots wait. Necessary: nothing can be checked.
- The unreadable recipe stays unusable in this version. Necessary: this version doesn't know what it means.

#### Doubts

A future recipe format would have to keep the snapshot's ID visible in its text.

#### What changed

I moved from my own option to C, because I confirmed that the same failure reaches agents' session requests. I keep the
ID search as the way to check an unreadable recipe. Without it, sandboxes with snapshots would stay stuck for no
fundamental reason.

Option: C Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I delete a fresh sandbox I no longer need. Farhelm terminates it but leaves it in Hosts, telling me to fix a recipe I
never used there. Tensorlake shows no snapshots to clean up. I'd expect the host to disappear.

#### Decision

Finish deletion whenever Tensorlake's successful listing shows no snapshots belonging to that sandbox. Keep the existing
protection when there is something to delete and Farhelm cannot establish whether a recipe needs it.

#### Why

There is no possible recipe-base loss from deleting zero snapshots. The check should depend on what this particular
sandbox leaves behind, even if the account contains thousands of other snapshots.

The shared cleanup code already has the listing. Filtering by source first is enough for recorded hosts. There is a
separate wrinkle under **Sandboxes not on this helm**. Farhelm checks recipe ownership before termination, using the
full recipes even though it needs only their names to recognize build sandboxes. Read names independently there,
preserving the ownership check. Neither change requires redesigning how the recipe catalog handles errors generally.

#### What the user would still run into

If Tensorlake cannot supply the listing, Farhelm cannot know that nothing remains. If a snapshot exists and an
unreadable recipe might use it, cleanup still has to wait until that question can be settled. Both failures should
explain what remains and how to retry.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q2: B, final answer

#### As the user

I delete an unused sandbox. It shuts down, but Farhelm leaves it in Hosts because it can't read an unrelated recipe.
Even the list of other sandboxes stops working.

I'd expect Farhelm to finish whatever it can safely finish and tell me which recipe actually needs attention.

#### Decision

Skip recipe checks when there are no snapshots to delete. More generally, let each operation read only the recipe
information it needs. Keep snapshots whenever Farhelm cannot establish whether a recipe depends on them.

#### Why

A sandbox with snapshots needn't get stuck merely because Farhelm can't understand an unrelated build record. The recipe
definition may still be perfectly readable. Recognizing which temporary sandboxes belong to this helm requires only
recipe names.

The same unnecessary coupling affects several other operations. Separate reads for names, definitions and build records
would address the recurring cause without teaching every caller how to recover from an unreadable recipe.

Searching unfamiliar stored text for an ID isn't reliable enough to authorize deletion. A later version could represent
the relationship differently. Absence of a literal match proves too little.

#### What the user would still run into

An unreadable definition can still prevent deletion of actual snapshots. If Farhelm cannot determine whether the
definition uses one, guessing risks destroying work. An unavailable database can likewise prevent ownership checks.

#### Doubts

None.

#### What changed

C persuaded me that my original fix stopped too early. The distinction between an unreadable definition and unreadable
build history matters even for ordinary sandboxes with snapshots. The repeated unnecessary reads make a shared
correction worthwhile.

Option: C Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

Suppose one of my recipes is unreadable—for instance, after moving back from a newer version of Farhelm. I try to delete
a Tensorlake sandbox that has no snapshots at all. Farhelm shuts the sandbox down, then refuses to finish removing it
because it could not read my recipes, leaving a dead sandbox stuck in my list even though there were zero snapshots to
protect. Worse, I hit the same block when deleting a snapshot-less sandbox under "Sandboxes not on this helm."

#### Decision

Skip reading recipes whenever a sandbox has no snapshots to delete, and fix recipe storage reads so one unreadable
recipe row does not break unrelated operations—while still refusing to delete actual snapshots whenever any recipe's
base cannot be checked.

#### Why

One broken recipe should stay contained (matching the 2026-12-24 containment decision). Checking for candidate snapshots
first in `snapshots_to_delete` alone is a few lines, but it leaves the same failure right next door:
`orphans.rs::known_sandboxes` and `agent_requests.rs` call `tensorlake_recipe_rows()` (decoding both `spec_json` and
`state_json`) just to read recipe names, so one unreadable row still blocks listing or deleting even a snapshot-less
leftover sandbox—and even ordinary agent launches. Likewise, `snapshots_to_delete` fails on an unreadable `state_json`
even when every recipe's `spec_json` is intact, while `podman.rs` and `key_check.rs` decode `spec_json` they never use.
Reading only the columns each caller needs, plus skipping the recipe read when a sandbox has no snapshots (in
`hosts.rs`, `orphans.rs`, and `build.rs`), fixes the root cause cleanly.

#### What the user would still run into

- If a sandbox genuinely has snapshots (which can only be settled after termination finishes, since a suspending sandbox
  may still be writing one) and a recipe's definition is unreadable, Farhelm still leaves those snapshots and keeps the
  host listed until recipes can be read again. Necessary: Farhelm cannot rule out that the unreadable recipe uses one of
  those snapshots as its base.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q2: C, final answer

#### As the user

Suppose one of my stored recipes is unreadable—for instance, after rolling back from a newer version of Farhelm. I
delete an unrelated Tensorlake sandbox that has no snapshots at all. Farhelm terminates it, then refuses to finish
removing it because it could not read my recipes, leaving a dead host stuck in my list even though there were zero
snapshots to protect. Deleting a snapshot-less leftover sandbox under "Sandboxes not on this helm" fails the same way.

#### Decision

Skip reading recipes whenever a sandbox has no snapshots to delete, and scope recipe storage reads so one unreadable
recipe row does not break unrelated sandbox deletes, leftover listing, or other healthy operations—while still refusing
to delete actual snapshots whenever any recipe's base cannot be checked.

#### Why

One broken recipe should stay contained (2026-12-24 containment decision). Checking for candidate snapshots first in
`snapshots_to_delete` and reading names only in `orphans.rs` (Option B) leaves the same failure pattern across sibling
callers: `hosts.rs` still fails on an unreadable `state_json` even when every recipe's `spec_json` (which holds `base`)
is readable; `agent_requests.rs` still calls `tensorlake_recipe_rows()` only for recipe names; `podman.rs` and
`key_check.rs` discard `spec_json`; and `build.rs` reads recipes before listing snapshots. Adding small column-scoped
queries (`name`, `spec_json`, `state_json`) fixes the root cause across all callers without redesigning catalog error
handling.

#### What the user would still run into

- If a sandbox genuinely has snapshots (known only after termination finishes, since a suspending sandbox may still be
  writing one) and any recipe's definition is unreadable, Farhelm still leaves those snapshots and keeps the host listed
  until recipes can be read again. Necessary: Farhelm cannot rule out that the unreadable recipe uses one of those
  snapshots as its base.

#### Doubts

None.

#### What changed

Held Option C. Member A's raw-text scan of unreadable recipes is unsafe for irreversible deletion: a truncated row or a
future format could omit the literal ID and cause Farhelm to destroy a live recipe's base on a guess. Member B's
narrower fix leaves the same over-broad `tensorlake_recipe_rows()` decoding bug in `hosts.rs` (for unreadable
`state_json`), `agent_requests.rs`, `podman.rs`, `key_check.rs`, and `build.rs`, whereas column-scoped reads fix the
whole pattern cheaply.

Option: C Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

I can't come up with a realistic situation. Build sandboxes are temporary machines that Farhelm makes and removes by
itself. I would have to find one in Tensorlake's dashboard, snapshot it, and save a recipe on that snapshot before
Farhelm cleaned up.

If I had done that, I'd expect the promise I read elsewhere to hold: a snapshot my recipe uses is kept.

#### Decision

Fix it. Farhelm's own cleanup never deletes a snapshot that a recipe on this helm uses as its base, whichever sandbox it
came from.

#### Why

The case is very rare, and I wouldn't spend much on it. But the fix is about as simple as one gets: build cleanup
already reads every recipe to collect the snapshots it must keep, so it only has to add each recipe's base to that list.

It also gives one rule instead of two. "A recipe's base is kept" is easier to rely on than "kept, unless the sandbox was
one of Farhelm's own". This cleanup runs without asking, so the user has no question in which to notice the exception.
What would be lost is something they made.

It can't make Farhelm hoard its own snapshots, because it already refuses recipes based on a snapshot it built.

#### What the user would still run into

- The kept snapshot costs money at Tensorlake until the user deletes it there. Necessary: keeping it is the point, and
  Tensorlake charges for storage.

#### Doubts

It is close to not worth a separate change. It should go along with the fixes from Q2 and Q4, which touch the same rule.

Option: B Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

A build is interrupted. I find a useful snapshot in Tensorlake's list and use its ID in another recipe, just as the
recipe editor suggests. Later I retry the original build. I'd be surprised if that quietly destroyed the base I just
saved.

I doubt many people deliberately take snapshots of temporary build machines. Recovering something useful after a failed
build is easier to imagine.

#### Decision

Keep snapshots used as recipe bases on this helm when cleaning up temporary build and preparation sandboxes too.
Continue refusing to accept snapshots that Farhelm already manages as its own build outputs.

#### Why

Farhelm accepts a user's snapshot without requiring them to know what sort of sandbox produced it. Cleanup should honor
that choice everywhere.

The builder already reads every recipe and protects its recorded software and prepared snapshots. Including saved bases
in that check is inexpensive. It also closes a documented case where an interrupted build leaves an unrecorded snapshot
that another recipe can adopt before the next cleanup. Apply Q1's coordination here too.

#### What the user would still run into

A retained snapshot can incur storage charges. Farhelm should identify it as discussed in Q6. The user still cannot use
a recorded build output directly as another recipe's base. Supporting that would require tracking shared ownership
through rebuilds and recipe deletion. The existing refusal explains this, and users can make their own snapshot instead.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I take a snapshot of a running Tensorlake build sandbox (or pick up an unrecorded snapshot left behind after a crash)
and base a new recipe on it in Farhelm. Farhelm accepts and saves the recipe. Later, when Farhelm cleans up that
temporary build sandbox during a rebuild, retry, or recipe deletion, it quietly deletes my snapshot and breaks the
recipe I based on it.

#### Decision

Have recipe-build and preparation sandbox cleanup spare any snapshot that a recipe on this helm uses as its base,
following the same rule as deleting any other Tensorlake sandbox.

#### Why

Once Farhelm accepts a recipe using a snapshot as its base, silently deleting that snapshot breaks user work. Farhelm
already refuses recipes that target its own _recorded_ built, prepared, or retired snapshots (`refuse_owned_snapshot`),
so this only protects snapshots Farhelm allowed the user to save—including the known gap `R-6982A` where a crash leaves
an unrecorded builder snapshot. Best of all, `recorded_tensorlake_snapshots()` in
`crates/farhelm-helm/src/tensorlake/build.rs` already queries `tensorlake_recipe_rows()` and discards the recipe
definition with `_`. Sharing the recipe-base extraction helper with `snapshots_to_delete` adds roughly ten lines, zero
extra queries, and gives every Tensorlake snapshot sweep one consistent rule.

#### What the user would still run into

- A kept snapshot still costs money at Tensorlake until deleted there. Necessary: Tensorlake bills snapshot storage.
- A snapshot used only by a recipe on another computer's helm is still deleted. Necessary: this helm cannot see another
  helm's recipes.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

I set up a sandbox the way I like, snapshot it, and give the snapshot a name with Tensorlake's own command, so it
becomes an image. My recipe uses that image. Later I delete the old sandbox. The question says that a snapshot a recipe
uses is kept, so I feel safe. Then my recipe stops building and my setup is gone.

#### Decision

Don't stop at a check: protect these too. Deleting a sandbox should keep any snapshot that a named image in the
Tensorlake project points to, and the question should say so.

#### Why

Both facts are largely known already:

- **Images depend on snapshots.** The project's notes from live testing
  (`lore/2026-11-03-tensorlake-sandbox-hosts-design.md`) say that "an image is only a pointer to its snapshot".
  Tensorlake's documentation has a command that names an existing snapshot, and its image records carry a snapshot ID.
- **Snapshots you take yourself carry their source sandbox.** The project's Tensorlake test scripts already rely on this
  to clean up.

So this is probably the same loss the plan set out to fix, by a documented route. Naming a snapshot is a clear sign that
someone wants it.

The fix is one more lookup before deleting. If the lookup fails, Farhelm deletes no snapshot and lets the user retry.
The work should start with a quick live test that deleting the snapshot really breaks the image. If it doesn't, stop
there.

#### What the user would still run into

- Kept snapshots cost money. Necessary: Tensorlake charges for storage.
- If Tensorlake can't list images, the delete has to be retried. Necessary: guessing could destroy the image.

#### Doubts

The notes don't say outright that the image stops working once its snapshot is gone. I also didn't confirm which
Tensorlake request lists images, only that its own tools can.

Option: other Confidence: unsure Limits: necessary

### Q4: A, final answer

#### As the user

I snapshot a sandbox, give the snapshot a name with Tensorlake's own command, and base a recipe on that name. Later I
delete the sandbox. The question says that a snapshot a recipe uses is kept, so I expect my recipe to keep building.

#### Decision

Run the quick live check now. If deleting the snapshot breaks its image, keep any snapshot that a named image points to.
That follow-up shouldn't need another product decision.

#### Why

The check should answer one question: after a snapshot is registered as an image and then deleted, can a new sandbox
still start from the image? The three possible answers need different work:

- **The image breaks:** protect its snapshot.
- **Tensorlake refuses the deletion:** the sandbox's delete could get stuck, which needs its own fix.
- **The image still works:** nothing to do.

The dependency is likely. The project's notes from live testing call an image "only a pointer to its snapshot", and
Tensorlake's documentation shows a snapshot ID on image records. This isn't an ordinary independent image, as C
suggests.

The other half of the check is mostly answered. Tensorlake documents the source sandbox on every snapshot, and the
project's test scripts rely on it. Confirming it in the same run costs nothing.

#### What the user would still run into

- Until the check is done, a recipe based on a named image may lose its base. Necessary: nobody has the fact yet. If the
  image does break, leaving it unprotected would be avoidable.

#### Doubts

The check needs someone with a Tensorlake account, so it could be put off indefinitely. It should be tracked.

#### What changed

I moved from my own option to B. The chair's reading of the notes is right: they cover sandboxes that already existed,
not new ones. B's point that Tensorlake might refuse the deletion also means that the fix can't be chosen before the
check.

Option: B Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

I give a snapshot a memorable image name in Tensorlake and enter that name in my recipe. I expect to be able to rebuild
from it after deleting the original sandbox. I wouldn't know that entering the snapshot ID instead might have saved it.

#### Decision

Run a one-off check with disposable resources on an authorized Tensorlake account. Verify that a new sandbox can still
be created from the registered image after the underlying snapshot is deleted, and check how Tensorlake lists user-made
snapshots after termination.

#### Why

Part of the premise is already settled. [Tensorlake's image documentation](https://docs.tensorlake.ai/sandboxes/images)
explicitly supports registering an existing snapshot as an image. Its
[SDK reference](https://docs.tensorlake.ai/sandboxes/sdk-reference) also identifies the source sandbox in snapshot
metadata.

Farhelm's November 3 design notes record a live experiment describing an image as a pointer to its snapshot. That
experiment established that **existing** sandboxes survived deletion. It doesn't establish that a fresh build works.

The remaining question warrants a small paid experiment. Check whether Tensorlake refuses deletion, preserves the image
independently or leaves it unusable. Each result calls for different behavior from Farhelm.

#### What the user would still run into

Until this is settled, a recipe using an image name may still lose its ability to rebuild. If confirmed, protect the
underlying snapshot wherever Farhelm deletes snapshots. A provider refusal that leaves cleanup stuck also merits a fix.

#### Doubts

I verified the documentation and historical evidence, without using a live account. The effect on a fresh build remains
unknown.

Option: B Confidence: confident Limits: avoidable

### Q4: B, final answer

#### As the user

I register a snapshot under an image name and use that name in my recipe. I expect the recipe to remain usable when I
delete the original sandbox. Whether an existing sandbox keeps running tells me little about whether I can make another
one tomorrow.

#### Decision

Run the one-off live check first. If deleting a snapshot breaks a registered image or prevents cleanup from finishing,
follow up by protecting those snapshots and explaining what remains.

#### Why

[Tensorlake's documentation](https://docs.tensorlake.ai/sandboxes/images) establishes that an existing snapshot can be
registered as an image. Farhelm's November experiment describes the image as a pointer. Neither establishes the result
of deleting the snapshot and subsequently creating a fresh sandbox from that image.

Test that sequence, including whether Tensorlake refuses deletion, and verify the source sandbox reported for a manually
created snapshot after termination.

If the image remains independently usable, another mandatory lookup during every deletion would introduce a failure mode
and potentially retain billed storage unnecessarily.

#### What the user would still run into

A live experiment establishes current behavior. Tensorlake can change it later. Farhelm cannot guarantee the future
behavior of another company's service.

#### Doubts

The outcome of the experiment remains unknown. I haven't used a live account.

#### What changed

A's proposed stopping condition makes our recommendations substantially the same. I withdraw my previous `avoidable`
classification. The unanswered factual question is precisely what the proposed check resolves. It isn't a limitation
that remains after carrying out the decision and addressing any confirmed dependency.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

If I have a recipe based on a Tensorlake image—or on a snapshot I took myself—and I delete a sandbox, I expect Farhelm
not to break my recipe silently, and I expect the snapshot protection Farhelm advertises to work on the real Tensorlake
service rather than only in tests.

#### Decision

Run a single cheap check against a live Tensorlake account to verify whether a Tensorlake image can depend on a sandbox
snapshot and whether user-taken snapshots report their source sandbox ID, opening a code follow-up only if a real gap
turns up.

#### Why

Everything in `#6166` was verified only against a fake Tensorlake API. A five-minute check costing pennies on a real
account settles two concrete unknowns with zero added code complexity: whether image-based recipes have a hidden
snapshot dependency that sandbox deletion could break, and whether user-taken snapshots actually carry `sandbox_id` in
`GET /snapshots` (confirming the protection just shipped works against real Tensorlake). If images are independent—as
OCI images normally are—and user snapshots behave as modeled, nothing further needs to be built.

#### What the user would still run into

- Tensorlake is a young external service that can change behavior without notice, and if an image can depend on a
  snapshot without Tensorlake exposing that relationship through its API, Farhelm cannot detect it. Necessary:
  third-party vendor limit.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: C, final answer

#### As the user

I snapshot a sandbox in Tensorlake, register that snapshot as a named image, and use that image in a recipe. Later I
delete the sandbox. I expect my recipe to keep working, and I expect Farhelm's new snapshot protection to actually work
against real Tensorlake—not just against a test fake.

#### Decision

Run a one-off cheap check against a live Tensorlake account to establish whether deleting a snapshot breaks fresh
sandbox creation from a named image (or is refused by Tensorlake) and how user-taken snapshots report their source
sandbox, opening a code follow-up only if a real gap exists.

#### Why

The November 3 design note confirms an image points to its snapshot and that _existing_ sandboxes survived snapshot
deletion, but not what happens to _new_ builds from that image—whether CAS refcounting keeps the image working, whether
Tensorlake refuses deleting the snapshot (which would wedge cleanup), or whether the image silently breaks. Nor has
anyone verified whether Tensorlake's REST API exposes an image-to-snapshot listing under an API key. Each outcome
requires a different fix (or none at all), so a five-minute paid check costing pennies should come before designing
code.

#### What the user would still run into

- If Tensorlake hides image-to-snapshot links from its API or changes its behavior without notice, Farhelm cannot detect
  the dependency. Necessary: third-party service limitation.

#### Doubts

None.

#### What changed

Held Option B and `Limits: necessary`. Member A's proposal already begins with "a quick live test... If it doesn't, stop
there," which is Option B—committing up front to a specific image-lookup design before checking whether Tensorlake
refcounts blocks, refuses the delete, or even exposes an image-listing endpoint is premature. Against Member B's
`Limits: avoidable`, the unknown is an external vendor fact nobody here has, and running the check is the decision
itself; once checked, only vendor limits remain.

Option: B Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

I use Farhelm on a desktop and a laptop with one Tensorlake project. My desktop has a recipe based on a snapshot of a
sandbox that I made from the laptop. On the laptop I delete that sandbox. The question says that any snapshot "a recipe
uses as its base" is kept. I have such a recipe, so I confirm, and the snapshot is deleted.

With "a recipe on this helm" I'd have had a chance to stop.

#### Decision

Say "a recipe on this helm" in every question about deleting a Tensorlake sandbox, and in the note shown before one is
created.

#### Why

This is the sentence people rely on when agreeing to something that can't be undone, and for someone with two computers
it is wrong. The maintainer agreed that messages tell the truth and that questions show what you agree to.

It costs three words in a handful of places, plus updated reference pictures. Settings already uses the phrase, so the
wording becomes consistent. Someone with one computer loses nothing.

I wouldn't wait for the finding about deleting another computer's live sandbox. That is a more serious problem in a
different question and needs its own warning. Tying the two together only delays this one.

If Q4's protection is built, both changes touch the same sentence and should be made together.

#### What the user would still run into

- A snapshot used only by a recipe on another computer is still deleted. Necessary: Farhelm on one computer can't see
  another's recipes, and Tensorlake doesn't know about recipes. The question would now say so.

#### Doubts

Some users may not know the word "helm", but Farhelm already uses it in Settings.

Option: B Confidence: confident Limits: necessary

### Q5: A, final answer

#### As the user

I use Farhelm on a desktop and a laptop with one Tensorlake project. My desktop has a recipe based on a snapshot of a
sandbox I made from the laptop. On the laptop, the delete question says that a snapshot "a recipe uses" is kept. I have
such a recipe, so I confirm, and the snapshot is gone.

#### Decision

Say "a recipe on this helm" in every question about deleting a Tensorlake sandbox, and in the note shown before one is
created. Do it now, separately from the warning about another computer's live sandbox.

#### Why

The sentence is untrue for people with two computers, at the moment they agree to something permanent. The fix is three
words in a few places, and Settings already uses them.

I wouldn't bundle it. The other finding is about ending someone's running sessions. It needs its own warning, is more
serious and hasn't been triaged. Neither fix depends on the other, and that dialog already has the right words here.

#### What the user would still run into

- A snapshot used only on another computer is still deleted. Necessary: Farhelm can't see that computer's recipes. The
  question now says so.
- There is no **Keep all snapshots** choice. This is avoidable but small. Once the question is accurate, nobody loses a
  snapshot without being told, and they can cancel. Saving a recipe on this computer with that snapshot as its base also
  protects it. Adding the choice would complicate every delete question for a rare need.

#### Doubts

None.

#### What changed

My decision is the same. C's case for one pass over all the dialogs is tidy, but it makes a three-word correction wait
for an undecided design. I now list B's missing choice as a limit, but a small one: it is a possible feature, not a
fault in the wording.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I use the same Tensorlake project from my desktop and laptop. I made a snapshot on the desktop and saved the recipe on
the laptop. The desktop tells me that snapshots used by a recipe are safe. I have exactly such a recipe, so I confirm.

The distinction matters even when I am deleting a sandbox I created on this computer.

#### Decision

Say “a recipe on this helm” in every sandbox deletion question and in the note before creation. Give the separate
warning about another computer's potentially live sandbox its own follow-up.

#### Why

Where the sandbox was created tells me nothing about where I saved the recipe. The wording already used in Settings is
short, accurate and suitable everywhere. Use it for individual sessions, whole sandboxes, bulk deletion and the matching
creation disclosures.

The other open finding concerns whose running sessions and files I might destroy. Correcting the recipe wording neither
depends on that work nor resolves it.

#### What the user would still run into

Farhelm cannot discover recipes on another independent helm from the information it has. Someone who needs a snapshot
only there still has to cancel deletion and arrange to preserve it.

That inconvenience and risk are avoidable. Offering **Keep all snapshots** with a storage-cost warning would let someone
remove a sandbox safely without first copying a recipe between computers. I'd consider that separately from this
immediate wording correction.

#### Doubts

I don't know how often people share a Tensorlake project across helms. The cost of qualifying the warning is negligible
either way.

Option: B Confidence: confident Limits: avoidable

### Q5: B, final answer

#### As the user

My laptop and desktop share a Tensorlake project. I delete a sandbox on the laptop, relying on the promise that a
recipe's base will survive. My desktop has the recipe. I need to know before confirming that the laptop cannot protect
it.

#### Decision

Add “on this helm” to every relevant confirmation and pre-creation disclosure now. Handle the warning about another
computer's potentially live sandbox separately.

#### Why

The two warnings answer different questions. One tells me which snapshots survive. The other tells me whose running work
I might destroy.

The dialog that needs the second warning already has the correct recipe wording. There is little shared work to gain by
bundling them, and no reason to delay either correction.

#### What the user would still run into

An independent helm cannot discover my other helm's recipes. If I proceed, snapshots used exclusively there are still
deleted.

To preserve one, I can cancel and save a recipe using it on the deleting helm first. A **Keep all snapshots** option
would save that inconvenience, at the cost of another choice and potentially retaining unwanted billed snapshots. The
inconvenience requires sharing a project across helms, using a snapshot exclusively on the other helm and wanting to
delete its source here.

#### Doubts

None.

#### What changed

I still think selective preservation across helms deserves consideration. I previously overstated its relevance to this
wording decision. Once the consequence is clear, the remaining avoidable inconvenience is arranging protection before
confirming. I wouldn't hold up the warning for a new retention feature.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I use Farhelm on both my laptop and my desktop with the same Tensorlake account. On my laptop I delete a sandbox, and
the confirmation says its snapshots will be removed "except any snapshot that a recipe uses as its base." Reading that,
I assume the recipe I created on my desktop from one of those snapshots is safe—so I confirm, and Farhelm deletes the
snapshot and breaks my desktop's recipe.

#### Decision

Plan one follow-up that updates all Tensorlake sandbox delete confirmations and the pre-creation note to say "a recipe
on this helm", alongside fixing the "Sandboxes not on this helm" delete dialog so it warns clearly when deleting another
computer's live sandbox.

#### Why

Saying "a recipe" when only this helm's recipes are checked is untrue for anyone running Farhelm on two computers,
violating the 2026-12-24 rulings that messages tell the truth and delete questions show everything you are agreeing to.
The "Sandboxes not on this helm" dialog already uses "a recipe on this helm"; adding those three words to the four
strings in `environment_ui.rs` and the matching disclosure in `environment/mod.rs` makes every dialog accurate at
negligible cost. Grouping this with the open `highest`-severity queue finding
(`delete-question-hides-other-computers-sandbox.md`) handles multi-helm boundaries across all sandbox delete dialogs in
one coherent pass rather than patching them piecemeal.

#### What the user would still run into

- Deleting a sandbox on one computer still deletes a snapshot used only by a recipe on another computer's helm, though
  the dialog now states that boundary plainly. Necessary: separate helms do not share recipe catalogs.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q5: C, final answer

#### As the user

I use Farhelm on both my laptop and my desktop with one Tensorlake account. My desktop has a recipe based on a snapshot
of a sandbox I created on my laptop. On my laptop I delete that sandbox, and the confirmation promises to spare any
snapshot "a recipe uses as its base." Trusting that, I confirm—and Farhelm deletes the snapshot and breaks my desktop's
recipe.

#### Decision

Update all Tensorlake sandbox delete confirmations and the pre-creation disclosure to say "a recipe on this helm",
matching the wording already used under "Sandboxes not on this helm", as a small direct follow-up.

#### Why

Saying "a recipe" when only this helm's recipes are checked is false for multi-helm users, violating the 2026-12-24
rulings that messages tell the truth and delete questions show everything you agree to. Updating the four strings in
`environment_ui.rs` and the matching disclosure in `environment/mod.rs` (plus reference pictures) is tiny and
independent of `delete-question-hides-other-computers-sandbox.md`, which affects a different dialog
(`settings/tensorlake_sandboxes.rs`, which already says "a recipe on this helm") and an untriaged problem about
destroying another computer's running agents.

#### What the user would still run into

- Deleting a sandbox from a computer that does not hold the recipe still deletes that snapshot, though the dialog now
  warns plainly. Necessary: separate helms do not share recipe catalogs.
- There is no "Keep all snapshots" override in the delete dialog for that two-computer case. Avoidable, but small: the
  dialog lets the user cancel safely, and deleting the sandbox from the other computer's helm (under "Sandboxes not on
  this helm") already spares that helm's recipe bases without adding a billing footgun to every user's delete
  confirmation.

#### Doubts

None.

#### What changed

Changed from Option C to Option B and from `Limits: necessary` to `Limits: small`. Members A and B rightly pointed out
that `delete-question-hides-other-computers-sandbox.md` touches a separate dialog and is still untriaged, so bundling
only delays a trivial three-word accuracy fix. I also weighed Member B's "Keep all snapshots" point and class it as
`small` rather than `avoidable`: cancelling and deleting from the helm that owns the recipe already avoids loss.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I delete a sandbox and my recipe keeps working. If I point my checkout folder into Farhelm's hidden trash, the launcher
refuses and tells me which settings to change. That is what I'd want.

Months later I might wonder about a small storage charge at Tensorlake for a snapshot that was kept for a recipe.

#### Decision

Nothing else beyond Q1 to Q5.

#### Why

I looked through what else the reports list:

- **Checkouts already inside a hidden folder aren't protected.** Getting there means having typed a hidden Farhelm path.
  The maintainer chose the refusal as the whole fix.
- **Farhelm doesn't show that it kept a snapshot, or its cost.** The council suggested naming both in the question. The
  maintainer's triage choice left that out, and the plan followed it. The release note draft mentions the cost.
- **The Tensorlake docs page still says all snapshots are deleted.** The next docs refresh reads the release note
  drafts, which describe the change, so it should be picked up.
- **An interrupted checkout from before the update, and one test helper that keeps a log slot.** Neither matters to a
  user.

A related problem is already in the review queue: a recipe based on a snapshot of a working Farhelm sandbox builds and
then never starts (`farhelm-snapshot-base-builds-then-fails.md`). Until that is fixed, few people benefit from the
protection added here, which may be worth weighing in its triage.

#### What the user would still run into

- A kept snapshot costs money without Farhelm saying so. Nothing fundamental requires the silence. Few people base
  recipes on their own snapshots, and the recipe still shows the snapshot's ID. Removing it would take a line in the
  delete question.
- The docs are out of date until the next refresh. This is brief, and errs toward caution.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I delete a sandbox and my recipe still builds. If I choose a checkout folder inside Farhelm's hidden trash, I'm told why
it's refused and what to change. Much later I might wonder about a small storage charge for a snapshot that was kept.

#### Decision

Nothing else beyond Q1 to Q5.

#### Why

B's points are real, but they have been decided or are already handled:

- **Naming the kept snapshot and its cost.** The council suggested it, and the maintainer agreed with the council's
  decision. But the same record says that the council's additions "were not part of that option" the maintainer chose in
  triage. The project's rule history also says that the questions leave these out.
- **Older checkouts inside hidden folders.** The maintainer chose the refusal as the whole fix. Getting there means
  having typed a hidden Farhelm path. Farhelm also refuses to permanently delete a trashed checkout while a session
  still uses one inside it.
- **Docs pages.** The docs refresh reads every change and release note draft since the last one, then checks every page.
  The draft for this change describes it fully.

#### What the user would still run into

- A kept snapshot costs money without Farhelm saying so. Avoidable but small: few people base recipes on their own
  snapshots, and the recipe shows the ID. Removing it would take a line in the delete question.
- An old checkout inside a hidden folder can still be deleted with the folder around it. Avoidable, and it would be lost
  work. I count it as small only because nobody gets there by ordinary use.
- The docs are out of date until the next refresh. Small, because they err toward caution.

#### Doubts

If the maintainer didn't mean to drop the cost notice, it would be a cheap addition.

#### What changed

Nothing. B's best argument is that the approved council decision included the notice, but the maintainer's note under
that decision addresses exactly this.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I delete a sandbox to stop paying for it. It disappears from Hosts, and nothing tells me that a snapshot remains on my
bill. Months later I change the recipe's base. I now have no reminder of which old snapshot I can clean up.

Separately, if Trash shows two checkouts, I expect deleting one to leave the other alone, even if I set up their folders
badly before upgrading.

#### Decision

Name the snapshots being kept, the recipes using them and the continuing storage cost in the deletion question. Report
what was actually kept, correct the two outdated documentation pages, and protect previously recorded nested checkouts
from automatic removal or reuse.

#### Why

The maintainer-approved December 24 council decision explicitly included naming the snapshot, recipe and cost. The
narrower triage entry omitted that part. The landed change follows the latter. Merely accepting continued charges
doesn't settle whether users should see them.

For checkouts, the new refusal is sound. It leaves an older checkout vulnerable even when Farhelm has a record
identifying it. Trash already reads those records. Spare cleanup and reuse would need an additional check. I'd leave
affected folders alone and explain how to recover the work, without attempting automatic relocation.

#### What the user would still run into

Storage can continue billing until the user removes an unwanted snapshot at Tensorlake. Automatic deletion after the
last recipe changes would risk destroying a snapshot the user made for other purposes. An old nested checkout may
require manual recovery. Automatically moving it safely would require updating its recorded location and any sessions
using it.

#### Doubts

The previous decision favored the checkout refusal alone. I can see leaving that choice intact given the unusual setup,
although the remaining consequence is permanent loss.

Option: B Confidence: unsure Limits: small

### Q6: B, final answer

#### As the user

I delete a sandbox partly to stop paying for it. Farhelm removes it from Hosts. The question mentioned an exception for
recipe snapshots, but I didn't realize those snapshots could keep costing money after the sandbox disappeared.

I'd want that explained before I confirm.

#### Decision

Add a short statement about continuing snapshot storage charges alongside Q5's wording correction. Leave the two
documentation pages to the regular docs refresh. I wouldn't commission another checkout cleanup project.

#### Why

The maintainer accepted the cost of keeping snapshots. That doesn't settle whether users should be told about it. The
reviewed council decision explicitly recommended disclosing the cost, and the release note is easy to miss.

A sentence in the existing questions is inexpensive. Naming every affected snapshot and recipe before confirmation would
require additional lookups and handling changes between confirmation and deletion. I would defer that larger addition.

For existing nested checkouts, the reviewed council record describes disagreement about retroactive protection. The
subsequent triage chose refusal of new unsafe roots. I see insufficient reason to reopen that decision given the
deliberate, unusual folder configuration required.

#### What the user would still run into

Users must identify and remove unwanted retained snapshots at Tensorlake. A retained-snapshot list would make that
easier.

Older nested checkouts can still be lost. Preventing that requires checking recorded paths before trash removal, spare
cleanup and spare reuse. The setup is exceptionally unusual, but the loss itself is serious.

#### Doubts

I remain less certain about leaving those older checkouts exposed.

#### What changed

A and C persuaded me to narrow the follow-up. The docs already have a refresh path, and the larger changes exceed the
specific triage choices. The inexpensive billing disclosure remains worthwhile.

Option: B Confidence: unsure Limits: avoidable

### Q6: C, first answer

#### As the user

Using Farhelm after `deletes-spare-what-you-use` landed, checkout folders inside Farhelm's hidden trash or
ready-checkout folders are refused cleanly before anything is created on disk, and deleting a Tensorlake sandbox spares
snapshots used as recipe bases on this helm. Beyond the items already raised in Q1–Q5, nothing else in what landed
causes a user-facing bug or surprise.

#### Decision

No additional fix or follow-up is needed beyond Q1–Q5.

#### Why

Inspecting all three landed commits (`2ed2a85ff`, `47f6ffe10`, `76422b73b`), their specs, and the report turns up no
further behavioral bugs. The remaining items noted in the report are already accounted for: the two out-of-date docs
pages (`manage-hosts.mdx` and `tensorlake-sandboxes.md`) wait for the dedicated docs refresh per `website/AGENTS.md`
(and `CONTRACT/` plus both changelog fragments already carry the full behavior and billing caveat); existing or
pre-update interrupted checkouts inside hidden folders and omitting kept-snapshot names/lists were explicit maintainer
scope choices at triage; and the remaining pre-existing test-log slot leak in `procs.rs::sleeper::command` is minor
internal test hygiene invisible to users.

#### What the user would still run into

- The user-facing docs pages still describe deleting all snapshots until the next docs refresh. Avoidable, but small:
  the in-app dialogs and changelog are already accurate, and regular code plans deliberately leave docs pages to the
  docs refresh.
- Kept snapshots continue billing and are not listed inside Farhelm, so users remove them at Tensorlake once no recipe
  needs them. Avoidable, but small (and explicitly accepted by the maintainer at triage).
- Checkouts already created inside Farhelm's hidden folders before this update get no retroactive guard. Avoidable, but
  small: requires an unusual pre-update setup and was explicitly accepted at triage.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

With `deletes-spare-what-you-use` landed, checkout folders inside Farhelm's hidden trash or ready-checkout folders are
refused cleanly before anything is created, and deleting a Tensorlake sandbox spares snapshots used as recipe bases on
this helm. Beyond Q1–Q5, nothing else in what landed causes an unexpected user-facing problem.

#### Decision

No additional fix or follow-up is needed beyond Q1–Q5.

#### Why

The three landed commits (`2ed2a85ff`, `47f6ffe10`, `76422b73b`) match their contracts and tests with no further bugs.
Every item Member B raises is already settled or handled elsewhere: in the 2026-12-24 triage outcomes
(`TRIAGE_OUTCOMES_ARCHIVE.md`) and maintainer review of `2026-12-24-rare-secret-and-data-gaps.md`, the maintainer
explicitly chose the smallest fix for each—omitting kept-snapshot/recipe/cost listings in delete dialogs (which would
also require live API snapshot lookups before showing a confirmation) and choosing the root refusal as the whole fix for
nested checkouts. User-facing docs under `website/src/content/docs/` are deliberately fenced off from code plans
(`website/AGENTS.md`) and updated during dedicated docs refreshes from `CONTRACT/` and `releasing/changelog.d/`, both of
which already carry the full behavior and billing caveat.

#### What the user would still run into

- Kept snapshots continue billing without being named in the delete dialog or listed in Farhelm. Avoidable, but small
  (and explicitly accepted by the maintainer at triage).
- The two docs pages say all snapshots are deleted until the next docs refresh. Avoidable, but small: in-app dialogs and
  the changelog are already accurate, and the docs wording errs toward caution.
- Checkouts already placed inside hidden folders before this update get no retroactive guard. Avoidable, but small:
  requires an unusual pre-update setup and was explicitly accepted at triage.

#### Doubts

None.

#### What changed

Held Option A. Member B's proposals to list kept snapshots/recipes/cost in delete dialogs, guard pre-existing nested
checkouts, and edit the docs pages re-open additions the maintainer explicitly declined in the 2026-12-24 triage records
or conflict with the docs-refresh boundary in `website/AGENTS.md`.

Option: A Confidence: confident Limits: small
