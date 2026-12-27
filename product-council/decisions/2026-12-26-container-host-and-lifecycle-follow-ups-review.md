# Follow-ups after container host identity, deletion guard, and interrupted build status fixes

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of container-host-and-lifecycle-follow-ups
- Commit: 398e2d8fad79cf03cc71de12d9cae3a0c767234f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent updates made several fixes for container hosts, container deletion, and recipe builds:

- Container templates are disabled (staying listed until you pick a host again) whenever importing settings drops an SSH
  host that points to this same computer, or whenever a host check finds a different machine or account at the address
  of a container host that has not yet been verified with a Farhelm identity. That host's recent setups and last-used
  selection are cleared too, and the Adopt dialog (used to accept a changed host) warns that templates are disabled and
  recent setups are cleared.
- Template summaries and container labels show real host names (or "on an unavailable host") instead of internal host
  numbers.
- Containers marked for deletion no longer start automatically and refuse Suspend and Resume, while retrying deletion
  and checking status keep working. Newly created containers that exit on launch no longer advise using Resume.
- Settings → Recipes and the launcher report interrupted builds, incomplete preparation, and interrupted rebuilds
  instead of "Not built".
- The "Forget this host" help text points to Host settings when Farhelm can verify a new address, and busy-host errors
  drop internal host numbers.

Six follow-up questions came up afterward:

1. **Stopping Farhelm while rebuilding an externally deleted container recipe image can falsely say "New sessions use
   the previous image":** Each built container recipe uses two images on the host: a base software image and a prepared
   image built on top of it. Suppose both are on record in Farhelm, someone deletes one or both images directly from the
   host outside Farhelm, a session launch notices the image is missing and starts rebuilding it, and Farhelm stops
   before the rebuild finishes. Because Farhelm still has the old image on record, Settings → Recipes and the launcher
   can say "Rebuild interrupted. New sessions use the previous image" even though that previous image is gone (the next
   launch still checks the host and rebuilds it cleanly). Should Farhelm leave this as is for good, set it aside for
   later review, or make a small follow-up change so Farhelm clears any missing image from its record as soon as a
   launch confirms it is gone, before starting the replacement build?
2. **Stopping Farhelm during post-failure cleanup (or right as a retry starts) can lose a container recipe's build
   failure message:** When a container recipe build fails, Farhelm cleans up temporary build containers and old images
   first and saves the failure message only afterward. Starting a retry also clears the previous failure message before
   recording that the new attempt has started. If Farhelm stops or crashes during cleanup (or in the brief moment right
   after starting a retry), the failure message is lost and the recipe shows "Build interrupted", "Preparation
   incomplete", or "Not built" until you run the build again. Should Farhelm leave this as is for good, set it aside for
   later review, or make a small follow-up change to save the failure message before cleanup (appending any cleanup
   error if cleanup also fails, and optionally keeping the old failure until a retry records its start)?
3. **Pre-upgrade between-stage interruptions can still show "Not built", and interrupted container builds do not show
   when they stopped:** Two small gaps remain in how interrupted container builds are shown. First, if a build was
   interrupted between building the software image and preparing it under an older version of Farhelm (which kept no
   record across that handoff), Farhelm still shows "Not built" until the next build or cleanup rather than guessing
   from leftover images (which can also come from a failed recipe Delete). Second, interrupted container builds do not
   show a timestamp saying when they stopped (the question originally compared this with Tensorlake snapshot builds,
   though all three council members verified that Tensorlake does not display an interruption timestamp either). Should
   Farhelm leave both as they are for good, or leave the pre-upgrade case alone and add a timestamp to interrupted
   container builds?
4. **Three older host errors still use the internal word "probe" (and one still exposes an internal host number):**
   Three older host error messages still use the internal word "probe", which appears nowhere in the app:
   - When a Tensorlake host changes or disappears ("probe again") — already planned for a separate, unscheduled pass
     over host error wording.
   - When a host's Tailscale setting changes mid-check ("host N changed its Tailscale setting; probe it again") — the
     host number is already planned for that wording pass, while the word "probe" is not.
   - When re-adding an SSH host with a different Tailscale setting than its existing entry ("Change the Tailscale mode
     for this host in Host settings, then probe it again.") — not yet included in that wording pass.

   Should Farhelm leave these messages as they are for good, add the two missing Tailscale "probe" messages to that
   later wording pass so all three wait together, or fix all three directly now in a small follow-up?
5. **The launcher's combined container label still joins recipe name, app words, and host name into one piece of text:**
   Template summaries now isolate the text direction of recipe names and host names from Farhelm's own English words
   (such as "container on") so right-to-left characters in a host name cannot disturb surrounding text or display
   inconsistently. However, the launcher's combined container label (such as "web container on buildbox" in the launcher
   footer, launch progress indicator, recent setups, Save as template panel, and session list) still joins the recipe
   name, Farhelm's own words, and the host name into a single piece of text, even though the separate formatting already
   exists for template summaries. Should Farhelm leave the label as is for good, set it aside for later review, or fix
   it in a small follow-up to use that separate formatting everywhere the combined label is shown?
6. **Anything else needed after these container host, deletion, and build status updates:** Beyond items 1 through 5,
   does anything else in these updates need a fix, follow-up, or decision?

## As the user

1. I clean up unused container images on my host to free disk space, removing an image Farhelm had built for a recipe.
   Later I start a container session; Farhelm sees the image is missing and starts rebuilding it, and I quit Farhelm
   before the long build finishes. The next morning Settings → Recipes and the launcher say "Rebuild interrupted. New
   sessions use the previous image." Taking Farhelm at its word, I launch a session expecting a quick start with the old
   image and instead wait through a full rebuild because that previous image was already gone.
2. A container recipe build runs for several minutes and fails — perhaps because the host lost connectivity or a package
   could not be installed. Farhelm is still cleaning up temporary build containers over the network (which can hang
   waiting on a broken connection) when I quit or Farhelm restarts. When I come back to see what went wrong, Farhelm
   says only "Build interrupted", "Preparation incomplete", or "Not built", so I run the whole build again just to hit
   the same error and learn why it failed. Similarly, if I click Retry and Farhelm stops in the split second before the
   new build records its start, the previous failure message is already gone.
3. After upgrading Farhelm, I open Settings → Recipes and see "Not built" for a container build that was interrupted
   between building and preparing on the older version; I start a build and it runs fine. On a newly interrupted
   container build, I see "Build interrupted" without a timestamp — what I actually want to know is whether the recipe
   is ready to use and, when Farhelm blocks retries for up to 15 minutes because it cannot tell whether old build work
   is still running on the host, when I can try again.
4. I try to add an SSH host with Tailscale turned on, forgetting that I already added that same server earlier without
   Tailscale. Farhelm refuses with "Change the Tailscale mode for this host in Host settings, then probe it again."
   Because nothing in the app is called "probe", I change the Tailscale setting in Host settings and repeat Add host —
   the action I was just trying — only for Farhelm to refuse a second time because the host is already listed. In rarer
   timing overlaps when a host's Tailscale setting changes mid-check or a Tensorlake host changes or disappears, Farhelm
   tells me to "probe it again" or refers to the server as an opaque "host 3".
5. I give one of my container hosts a right-to-left name (such as Hebrew or Arabic) that includes digits or punctuation,
   then open the launcher and pick a container recipe on that host. In Hosts and Templates, the host name's text
   direction is kept isolated from Farhelm's own English words so it displays the same way everywhere (looking identical
   for ordinary left-to-right names). In the launcher footer ("new web container on …"), launch progress indicator,
   recent setups, Save as template panel, and session list, Farhelm joins the host name directly onto its English words,
   raising the concern that mixed-direction names starting with digits or punctuation could display differently there
   than in Hosts and Templates.
6. Day to day, container hosts, Adopt warnings, deletion guards, failed-launch advice, interrupted build statuses, and
   busy-host errors all behave clearly and safely. One narrow concern remains: suppose I leave a template editor open,
   leave a launcher setup filled out, or undo deleting a template while its container host turns out to be a different
   machine and Farhelm disables its templates. If I then save, rename the template from that open editor, or save that
   launcher setup as a template, Farhelm restores the old host on the template — and keeps its quick-launch shortcut
   pointing at it — without asking me to pick a host again.

## Decision

1. **Stopping Farhelm while rebuilding an externally deleted container recipe image can falsely say "New sessions use
   the previous image" — confident:** Make a small follow-up change so that as soon as a session launch confirms a
   recorded container image is missing from the host — covering both the base software image and the prepared image
   built on top of it — Farhelm stops counting the image pair as usable and clears the missing image from its record
   (while still keeping track of any remaining image so it can be reused or cleaned up as needed) before starting the
   replacement build. If Farhelm then stops mid-build, Settings → Recipes and the launcher report "Build interrupted" or
   "Preparation incomplete" instead of falsely promising that new sessions use a missing previous image. Leaving this as
   is or setting it aside for later review was turned down because the launch has already confirmed the image is gone,
   promising a missing image is plainly false rather than merely imprecise, and updating the existing record at that
   point is small and needs no new kind of saved data.
   - _Limits:_ Before any launch checks the host, Settings still treats an externally deleted image as ready, and an
     image can always be deleted externally after Farhelm last checked (necessary, because Settings reads local records
     rather than checking every host on display, and cannot prevent external cleanup afterward). If someone deletes an
     image externally, starts a manual Rebuild rather than a launch, and stops Farhelm mid-rebuild, Farhelm has not
     checked image existence first and could still claim new sessions use the previous image (avoidable by checking
     whether the old images still exist at the start of manual Rebuild; small, because it takes external deletion plus
     an interrupted manual Rebuild).
2. **Stopping Farhelm during post-failure cleanup (or right as a retry starts) can lose a container recipe's build
   failure message — confident:** Make a small follow-up change (which can be combined with item 1) to save the
   container recipe's build failure message as soon as the build fails, before running post-failure cleanup, and append
   any cleanup error afterward if cleanup also fails — without losing the original build error. Leaving this as is or
   setting it aside for later review was turned down because cleanup over an unreachable host is slowest right when
   builds fail and users are most likely to quit, silently losing a fresh failure message wastes another long build, and
   saving the failure before cleanup is a small local change. Delaying the clearing of a previous failure message when a
   user clicks Retry (until the retry records its start or finds an existing usable image) — and applying the same
   save-before-cleanup order to Tensorlake snapshot builds — are left as small optional additions in the same follow-up
   rather than required parts, because a user who clicks Retry has already had a chance to read the old error.
   - _Limits:_ A crash before Farhelm receives or saves the build failure still leaves only an interrupted-build status
     (necessary, because Farhelm cannot record a failure it has not yet received). Stopping Farhelm in the brief moment
     after starting a retry and before the new attempt records its start can still lose the previous failure message
     unless the follow-up also delays clearing that message (avoidable by clearing the previous failure only once the
     retry records its start or finds an existing usable image; small, because the user has already seen the old failure
     and asked to retry). An attempt that fails before any build starts (for example, when a prerequisite check fails)
     can still lose its error message across a restart (avoidable by saving those errors separately; small, because
     retrying hits the same check immediately without expensive build work). Tensorlake snapshot builds also clean up
     before saving a failure unless updated alongside containers (avoidable by applying the same order there; small).
3. **Pre-upgrade between-stage interruptions can still show "Not built", and interrupted container builds do not show
   when they stopped — confident:** Leave both as they are for good: do not guess interrupted state from leftover
   pre-upgrade images, and do not add an interruption timestamp to interrupted container builds. Note a factual
   correction to the original question: all three council members verified that interrupted Tensorlake snapshot builds
   do not display an interruption timestamp either — Settings says only that the last snapshot build stopped when
   Farhelm stopped, ignoring the start time it keeps internally. Adding a timestamp to container builds was turned down
   because there is no user-visible inconsistency with Tensorlake to fix, the exact time a crashed process stopped
   cannot be known, showing when a build started adds little value, and telling users what they actually need — when a
   retry will be allowed during the post-interruption wait while Farhelm cannot tell whether old build work is still
   running on the host — is already planned as a separate fix. Guessing pre-upgrade interruptions from leftover images
   was turned down because leftover images can also come from a failed recipe Delete, so guessing risks replacing a
   temporary "Not built" label with a false interruption notice.
   - _Limits:_ A container build interrupted between building and preparing under an older version of Farhelm still
     shows "Not built" until the next build or cleanup (necessary, because the older version kept no record
     distinguishing it from a failed Delete). Interrupted container builds cannot show the exact time a crash happened
     (necessary), and do not show when the interrupted build started (avoidable by recording and displaying the build
     start time; small, because Tensorlake omits it too and typical users care about whether the recipe is usable and
     when they can retry, not when the old attempt began).
4. **Three older host errors still use the internal word "probe" (and one still exposes an internal host number) —
   confident:** Fix all three error messages now in a small follow-up so none of them wait for the separate, unscheduled
   pass over host error wording. When someone tries to add an SSH host that is already listed, Farhelm should check for
   an existing host first — regardless of the Tailscale setting — so it immediately says the host is already added,
   names the existing host, and (when the Tailscale settings differ) directs the user to Host settings to change its
   Tailscale setting. Rewrite the other two messages (when a host's Tailscale setting changes mid-check, and when a
   Tensorlake host changes or disappears) to drop "probe" and internal host numbers and name the concrete control or
   action the user can actually see and take (such as restarting host setup with the current Tailscale setting, or
   checking Hosts for the remaining Tensorlake entry before trying again). Leaving the three messages as is or deferring
   the missing Tailscale wording to the later wording pass was turned down because the re-add message is a dead end —
   following its advice and repeating Add host fails with a duplicate-host error — and once a small follow-up fixes that
   dead end, fixing the two adjacent one-line wording errors alongside it is cheap.
   - _Limits:_ None from these three messages. Other older host error messages that still use internal words or host
     numbers remain for the separate wording pass (avoidable by fixing every host error message now; small here because
     those other messages have no dead-end advice and are already planned for that pass).
5. **The launcher's combined container label still joins recipe name, app words, and host name into one piece of text —
   tentative:** Recommendation (two of three members): fix this in a small follow-up so the launcher footer, launch
   progress indicator, recent setups, Save as template panel, and the session list all reuse the separate formatting
   already used for template summaries — isolating host names' text direction from Farhelm's own words everywhere and
   retiring the single combined container label. All three members agreed that recipe names allow only lowercase English
   letters, digits, and hyphens, so right-to-left host names at the end do not scramble Farhelm's preceding English
   words as the original question worried. Neither side checked the rendering on screen inside Farhelm itself: the
   majority argued from standard text-direction rules that mixed-direction host names beginning with digits or
   punctuation (such as a number followed by a Hebrew word) can still display differently when joined onto English words
   than they do in Hosts and Templates, and that keeping two competing ways to format the same destination is
   inconsistent. The dissenting member tested hundreds of thousands of short mixed-direction host names in a standard
   text-direction checker using the launcher footer phrasing and saw zero differences — leaving it unresolved whether
   that check differs from Farhelm's own rendering or missed one of the other places in the app, and concluding that
   changing all five places in the app is not worth the work when leaving this label as an explicit exception appears to
   produce the same output.
   - _Limits:_ None once every place showing that combined container label separates host names from Farhelm's own
     words. If the maintainer instead accepts the minority view to leave the label as is as an explicit exception,
     mixed-direction host names beginning with digits or punctuation may display differently in the launcher and session
     list than in Hosts and Templates, and future changes that add words after the host name or allow non-English recipe
     names could reintroduce text scrambling (avoidable by adopting the majority's small follow-up; small in the
     minority member's view because their check found no display difference in the launcher footer).
6. **Anything else needed after these container host, deletion, and build status updates — tentative:** Recommendation
   (two of three members): nothing else needs to happen beyond the follow-ups chosen in items 1, 2, 4, and (if accepted)
   5. Previously, the maintainer accepted that saving or undoing a template that was opened or deleted before its host
   changed (or saving a launcher setup filled out before the host changed) can restore the old host on a disabled
   template without asking the user to pick a host again. Reopening that decision — prompted by noting that renaming a
   template from an open editor also carries its quick-launch shortcut along with that restored host — was turned down
   by the majority because renaming from an open editor already kept shortcuts before (just as an ordinary Save does),
   normal SSH host-key checks already block connecting to an unaccepted replacement machine unless the user explicitly
   accepted it (for instance through Adopt), and guarding Save, Rename, Undo, and Save as template against older drafts
   would add noticeable complexity for a narrow timing overlap the maintainer just accepted. The dissenting member
   argued that if a user adopted the replacement host for other reasons (or if SSH host keys are shared or unchecked), a
   restored quick-launch shortcut can launch straight onto that machine and deliver the recipe's credentials without
   showing the host first, warranting asking the maintainer to reconsider.
   - _Limits:_ Saving, renaming from an open editor, or undoing a template that was opened or deleted before its host
     changed and its templates were disabled (or saving an older launcher draft as a template) can restore the old host
     on that template along with its quick-launch shortcut without asking the user to pick a host again (avoidable by
     tracking whether a host choice was made before or after the host changed across Save, Rename, Undo, and Save as
     template; small in the majority's view because it requires leaving an editor open or using Undo across a host
     change and normal SSH key verification guards unaccepted hosts, though the dissenting member considers the
     credential risk worth reconsidering). If Farhelm stops in the split second right after a session launch
     automatically refreshes a recipe's prepared image, before removing the temporary container used to make it,
     Settings can still say "Rebuild interrupted. New sessions use the previous image" even though the new prepared
     image is already ready and new sessions use it immediately (avoidable by saving extra state to mark that step
     finished; small, because the window is a single container removal and new sessions work immediately). When an
     interrupted container build triggers up to a 15-minute retry wait because Farhelm cannot tell whether old build
     work is still running on the host, the error message still does not say when you can try again (already planned as
     a separate fix), and user guide updates wait for the next regular documentation update.

## Why

1. **Externally deleted image during interrupted launch rebuild:** Telling the user "New sessions use the previous
   image" after a launch already proved the image is gone contradicts `2026-12-24-messages-tell-the-truth.md`. Unlike
   the stale-image ambiguity accepted in Maintainer Default 10 of
   `plans/queue/container-host-and-lifecycle-follow-ups.md` (which stays factually true and would need a new stored
   field), this fix requires no schema or protocol change. In `crates/farhelm-helm/src/environment/podman/build.rs`,
   `fresh_image` and `software` already confirm absence via `podman image exists` (exit status 1; a connection error
   does not prove absence). Clearing the absent `prepared` and/or `image` record under `lock_podman_use` — while
   preserving cleanup ownership or moving a still-present `prepared` image into `retired_images` if only the software
   image disappeared — lets `RecipeBuilds::place_view` in `crates/farhelm-helm/src/environment/build.rs` naturally
   report "Build interrupted" or "Preparation incomplete" if Farhelm stops mid-rebuild.
2. **Saving container build failure before post-failure cleanup:** When a build fails because a remote host becomes
   unreachable, post-failure cleanup (`reconcile_helpers` and `retire_images` in
   `crates/farhelm-helm/src/environment/podman/build.rs`, lines 396–416) can block across multiple SSH calls for up to
   30 seconds each — the exact moment users are most likely to quit or restart Farhelm. Losing `last_failure` wastes
   another long build and cuts against `2026-12-24-no-silent-failures.md`. Contrary to the executor's concern about
   separate recovery machinery, `reconcile_helpers` and `retire_images` do not read `last_failure`, `place_view` already
   puts active builds ahead of `last_failure` and `last_failure` ahead of interrupted markers, and `cleanup_pending` is
   derived independently from helper and retired-image records. Persisting `last_failure` via `edit_existing` (plus the
   in-memory fallback when no place entry exists) before cleanup and updating it only if cleanup adds errors is a small
   local reorder in the same file as Q1. Deferring `state.last_failure = None` until a retry reserves its helper (or
   reuses an existing image) and applying the same save-before-sweep order in
   `crates/farhelm-helm/src/environment/tensorlake/build.rs` are small optional additions that keep retries and both
   providers aligned.
3. **Pre-upgrade between-stage state and interrupted-build timestamps:** Guessing interrupted state from leftover images
   on pre-upgrade builds risks misreporting a failed recipe Delete as an interrupted build for a temporary upgrade state
   that self-heals on the next build or cleanup. On timestamps, checking `crates/farhelm-helm/src/environment/build.rs`
   (`BuildView::Interrupted { started_at }` / `PrepareView::Interrupted { started_at }`) and the GUI
   (`settings/recipes.rs` and `settings/recipes/prepared.rs`, which ignore `started_at` via `{ .. }`) corrects the
   brief's premise: Tensorlake does not display an interruption timestamp either, showing only "The last snapshot build
   stopped when the helm stopped." Exact crash stop times are impossible to record, and the timing users actually need —
   when a 15-minute post-interruption retry wait expires — is already tracked in
   `review_feedback_queue/interrupted-container-work-blocks-retries.md`.
4. **Three "probe" / host-number error messages and Add-host check ordering:** Inspecting
   `crates/farhelm-helm/src/provisioning/service.rs` (lines 1273–1380) confirmed that the third message is a correctness
   bug, not merely stale wording: lines 1345–1353 check `row.tailscale != requested_mode` and return
   `"Change the Tailscale mode for this host in Host settings, then probe it again."` before line 1378
   (`self.store.check_new_entry(destination, entry)`) checks for an already-added destination. Following that advice and
   re-submitting Add host hits a duplicate-host refusal. That violates `2026-12-24-messages-tell-the-truth.md` and
   `R-0GZCQ`, and `efforts/user-experience-tweaks.md` explicitly directs correctness bugs to be raised separately rather
   than filed into that unscheduled wording backlog. Fixing the check order in `provisioning/service.rs` alongside the
   two one-line wording fixes in `crates/farhelm-helm/src/store.rs` (`SshModeChanged(HostId)`, line 2764) and
   `crates/farhelm-helm/src/provisioning/tensorlake_add.rs` (line 1222) — naming concrete visible controls and narrowing
   `efforts/user-experience-tweaks/host-refusals-use-internal-words.md` and `host-refusals-number-hosts.md` — fixes all
   three cheaply while leaving sibling host-refusal wording tracked in the effort.
5. **Combined container label and host-text isolation (`R-N9C6S`):** All three members agreed the brief overstated half
   the premise: recipe names allow only lowercase ASCII letters, digits, and hyphens (`R-M101V`), and hidden bidi
   controls are already escaped. However, host aliases are free text. The majority (Members B and C) view retiring
   `launch_target_label` and `target_label` in `crates/gui/farhelm-gui/src/environment_ui.rs` across the four launcher
   callers (`launcher/view.rs` footer — which re-wraps the label in `HostText::from_host("new …")` — and progress pill,
   `launcher/view/save.rs`, `launcher/recents.rs`) plus `session_list/environment.rs` and `session_pane/details.rs` as a
   small, mechanical follow-up that reuses the `target_runs` / `target_sentence` / `launch_target_runs` helpers added in
   #6795, enforces `R-N9C6S` consistently (matching prior `fix code` rulings such as
   `trailing-voice-host-text-drops-bidi-isolation.md` for `"Microphone: {label}"`), and prevents Unicode bidi rule W7
   from resolving leading digits or punctuation in mixed-direction host names (such as `"1 שרת"` or `"(שרת)"`) against
   the preceding English `"on "`. Member A tested ~579,000 short mixed-direction host names with a standard bidi library
   in the `"new web container on …"` footer and found no visual difference, concluding that adding a narrow exception to
   `R-N9C6S` is cheaper than updating seven call sites across launcher, session list, quick switcher, and Rename for no
   visible change.
6. **Anything else needed beyond Q1–Q5 (`R-TSDZ2` and quick-launch shortcuts):** Reviewing all four landed commits
   (`6d2d6ef98` / #6788, `09cc15160` / #6795, `7b5c8fcfe` / #6798, `a629153ab` / #6808) and interacting commits
   (`899e908af` / #6809, `17c8a9102` / #6793) turned up no new unaddressed bug. Member B proposed reopening `R-TSDZ2`
   (accepted in Maintainer Default 6 of `plans/queue/container-host-and-lifecycle-follow-ups.md`) because
   `atomic-template-rename` (#6809) moves quick-launch shortcuts on rename, potentially letting an unrelated rename of a
   stale open draft restore a revoked destination and later launch credentials there via shortcut. Members A and C
   verified from `899e908af` (`crates/gui/farhelm-gui/src/templates/editor.rs`) that rename did not introduce that
   behavior: before #6809, renaming already saved the loaded draft under the new name and moved its `⚡` mark and
   number-key shortcut (`R-ERVXQ`, `R-NE523`), and ordinary Save already kept its shortcut too. Guarding Save, Rename,
   Undo, and Save as template against stale destinations would require a new per-host revocation generation across
   drafts, undo state, and template write routes — complexity the maintainer explicitly declined — while standard SSH
   host-key verification already blocks connecting to an unaccepted replacement host (and Adopt means the user
   explicitly accepted it).

## Where the members differed

- **Q1, Q2, and Q3:** All three members agreed unanimously and confidently from round 1, with no debate needed (Q1:
  Option C; Q2: Option C; Q3: Option A). All three independently corrected the brief's premise on Q3 by verifying that
  Tensorlake snapshot builds do not display an interruption timestamp either. Within agreement on Q2, Members A and C
  noted Tensorlake snapshot builds share the same cleanup-before-save order, and Members B and C noted deferring the
  retry `last_failure` clear until retry start. The best arguments against Q1 and Q2 are that both need narrow quit or
  crash timings and recover cleanly on retry; the best argument against Q3 is that Farhelm already stores container
  build-start times so displaying a start timestamp would be a small addition if users wanted one.
- **Q4:** In round 1, Members A and B chose Option C (confident) after spotting the check-ordering dead end in
  `provisioning/service.rs`, while Member C chose Option B (confident) to record the two untracked Tailscale "probe"
  messages in `efforts/user-experience-tweaks/` alongside sibling host-refusal strings. In round 2, after the chair
  verified that lines 1345–1353 (`row.tailscale != requested_mode`) run before line 1378 (`check_new_entry`) and trap
  users in a duplicate-host refusal if they follow the advice, Member C moved from Option B to Option C (confident),
  reaching unanimous confidence on Option C. All three adopted Member C's point to name concrete UI actions rather than
  generic phrasing like "start the check again." The best argument against the decision is that fixing three messages
  ahead of the user-experience wording effort still leaves sibling host-refusal wording in `store.rs` and
  `provisioning/service.rs` for that effort.
- **Q5:** In round 1, Members B and C chose Option C (confident) to reuse separated runs across the launcher and
  remaining combined-label callers, while Member A chose Option A (confident) on the grounds that recipe names are
  lowercase ASCII and trailing host names cannot disturb preceding English words. In round 2, nobody changed sides (2–1
  tentative majority for Option C): Member B agreed English words may not reorder but held Option C for mixed-direction
  host-name consistency and `R-N9C6S`; Member C held Option C citing Unicode bidi rule W7 on leading digits or
  punctuation in mixed-direction host names (such as `"1 שרת"`) and prior `fix code` precedent on trailing host labels
  (`"Microphone: {label}"`); Member A held Option A (adding a proposal to document a narrow exception in `R-N9C6S`)
  after testing ~579,000 mixed-direction host names in a bidi library and finding no display difference in the launcher
  footer. The best argument against the majority recommendation is Member A's empirical test: touching seven call sites
  across launcher, session list, quick switcher, and Rename may produce no visible change when a one-sentence spec
  exception would align code and rules cheaply.
- **Q6:** In round 1, Members A and C chose Option A (confident: nothing else needed beyond Q1–Q5), while Member B chose
  Option B (unsure), proposing to ask the maintainer to reconsider the accepted `R-TSDZ2` exception for open template
  editors, Rename, and Undo because `atomic-template-rename` moves quick-launch shortcuts and could let an unrelated
  rename deliver future sessions and credentials to a replacement machine. In round 2, nobody changed sides (2–1
  tentative majority for Option A): Members A and C verified from `899e908af` that rename already carried shortcuts
  before atomic rename and ordinary Save already kept shortcuts, so nothing changed since Maintainer Default 6; Member B
  acknowledged rename follows the accepted Save rule rather than introducing a new hazard, but held Option B (unsure)
  because quick-launch shortcuts make credential delivery to an unselected machine concrete enough to warrant asking the
  maintainer. The best argument against the majority recommendation is Member B's security concern: if SSH host keys are
  reused across machines or host-key checking is turned off, a restored template's quick-launch shortcut can launch
  straight onto a replacement machine without showing the destination first.

## Members' answers

### Q1: A, first answer

#### As the user

My container host's disk filled up, so I ran Podman's cleanup, which also removed the image Farhelm had built. Later I
start a session and it sits there building. I quit Farhelm for the evening. The next day Settings says "Rebuild
interrupted. New sessions use the previous image." I expect a quick start and get a full build. I lose no work, but
Farhelm told me something it had already found to be false.

#### Decision

As soon as a launch finds the image gone, Farhelm stops counting it as usable. After an interruption it says "Build
interrupted" and doesn't promise a previous image.

#### Why

Cleaning up images is ordinary maintenance, not sabotage. Builds take minutes, so quitting during one is plausible. The
combination is still uncommon and the harm is small, so only a cheap fix is justified.

This one is cheap. The launch already asks Podman whether the image exists, and that is the moment to update the record.
No new stored field is needed, unlike the imprecision the maintainer accepted in the plan. That case was also only
vague, while this one is false. The maintainer has agreed to correct untrue messages with the smallest change that makes
them true.

The fix should cover both images Farhelm keeps: the software image and the prepared one made from it. If only one is
gone, the other must stay listed for cleanup.

#### What the user would still run into

- **Before any launch:** Settings can still call a deleted image ready, because Farhelm hasn't looked yet. Removing this
  means checking images whenever Settings opens. A typical user wouldn't be bothered, since the next launch rebuilds it.

#### Doubts

The case is rare. If the fix grew beyond a small change, leaving it would be fine.

Option: C Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I clean up unused images on my build server to free some space. Later I start a session, Farhelm starts rebuilding the
recipe, and I shut down my computer before it finishes. The next morning Farhelm tells me new sessions will use the
previous image. I expect a quick launch with the old packages. Instead I get another build, possibly with the changes I
made to the recipe since then.

#### Decision

When Farhelm discovers that an image is gone, remember that before starting its replacement. Settings and the launcher
should describe the unfinished work without promising that the previous image is available.

#### Why

Farhelm already knows something that matters to my next launch. Forgetting it makes both the readiness claim and
potentially the advice about applying recipe edits misleading.

The launch checks both the software image and the prepared image. Losing either rules out immediate reuse. Record
confirmed absence for the affected image, retaining ownership information for anything that still needs cleanup. A
failed connection proves nothing about absence.

The maintainer accepted ambiguity where the available records cannot distinguish two kinds of preparation. Here the
launch actually established what happened. That makes a small follow-up worthwhile.

#### What the user would still run into

An image can disappear after Farhelm last checked it. No check can guarantee that an external cleanup won't remove it
afterward. The next launch must still verify it.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I clean up disk space on my container host by pruning old container images, then later launch a new container session.
Farhelm starts rebuilding the missing image, and I quit or restart Farhelm before it finishes. When I reopen Farhelm and
check Settings → Recipes or the launcher, it tells me "Rebuild interrupted. New sessions use the previous image." I take
that at face value and launch a session expecting it to start right away, only to get stuck waiting for a full rebuild
(or a temporary retry refusal) because that previous image does not exist.

#### Decision

Plan a small follow-up so that when a launch discovers a recorded container image is missing from the host, Farhelm
clears that missing image record before starting the replacement build, so an interruption never claims the missing
image is still usable.

#### Why

Telling the user "New sessions use the previous image" when Farhelm already proved that image is gone contradicts the
settled rule that messages must tell the truth. Unlike the accepted stale-image case—which stays factually true and
would need a new stored field—this fix needs no new schema or stored field. In `podman/build.rs`, `fresh_image` and
`software` already confirm absence via `podman image exists` (exit status 1). Clearing the absent `prepared` record (and
`image`, retiring any still-present `prepared` image into `retired_images` if only the software image vanished) under
`lock_podman_use` keeps stored state aligned with reality. If Farhelm then stops mid-work, `place_view` naturally
reports "Preparation incomplete" or "Build interrupted."

#### What the user would still run into

- Before any launch checks the host, Settings still treats an externally deleted image as ready. This is necessary
  because Settings reads local state rather than probing every container host on display.
- If a user deletes an image externally and then runs a manual Rebuild (not a launch) and stops Farhelm mid-rebuild,
  Farhelm has not checked whether the old image existed and could still say new sessions use it. Avoidable by checking
  image existence at Rebuild start, but small: it takes external deletion plus a manual Rebuild interrupted mid-way.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

A container build runs for ten minutes and then fails, perhaps because the connection dropped. Farhelm still shows it as
building while it cleans up. I close Farhelm. When I return it says "Build interrupted", so I assume quitting caused it.
I start again, wait, and hit the same error. I'd be mildly annoyed that Farhelm knew the reason and lost it.

#### Decision

Save the reason a build failed as soon as it fails, then clean up. If cleanup also fails, add that to the message.

#### Why

The window is usually seconds. It is longer when the host has stopped answering, because each cleanup command can wait
up to 30 seconds. That is also when builds tend to fail and people give up.

The cost of losing the reason is another long build. The maintainer said failures should go unreported only when rarity
is weighed against extreme complexity. This isn't complex: write the reason first, then write it again if cleanup adds
something. The display already puts "building" ahead of an old failure, so nothing flickers. It also touches the same
code as Q1, so one small follow-up can cover both.

Tensorlake snapshot builds clean up before saving in the same way. The follow-up should change that order too, so both
kinds behave alike.

#### What the user would still run into

- **Stopping just after pressing Rebuild or Launch:** the old message is cleared before new work is recorded. Nothing
  fundamental requires this. Removing it means keeping the old failure until the new build has a record. The user has
  just had the chance to read that message, so few would care.

#### Doubts

Someone could reasonably call this too rare to touch. I'd agree if it needed its own plan.

Option: C Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I start a lengthy recipe build and leave it running. After restarting Farhelm, I want to know whether the build finished
and, if it failed, what to change. “Build interrupted” sends me straight back to trying the same build. Discovering
twenty minutes later that I misspelled a package name would be frustrating.

#### Decision

Save the original failure before cleanup, then add any cleanup problems without losing the original explanation. Keep
the previous failure until a retry has actually started.

#### Why

A known failure is often the most useful thing to bring back after a restart. Repeating the build costs time, and a
temporary problem might never produce the same explanation again.

Cleanup can involve several remote operations. Its duration is especially unpredictable when trouble reaching the host
caused the original failure. The vulnerable period therefore isn't necessarily short.

Farhelm already stores a bounded failure message for a recipe on a host. Write that message earlier and clear it
together with the durable start of the replacement attempt, or upon successful reuse. Keep the existing distinction
between a failed build and successful work with unfinished cleanup.

#### What the user would still run into

A crash before Farhelm receives or saves the failure can still leave only evidence of interruption. That is unavoidable.

A first attempt refused before any build starts can still lose its explanation across a restart. Persisting those
refusals separately would remove that limit. It's small because the refusal happens before the expensive work, and
trying again checks the prerequisite immediately.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I build or launch a container recipe and the build fails—for instance, because a package is missing or the remote
container host loses connectivity. Farhelm tries to clean up temporary build helpers over the network, which can stall
until SSH times out. If Farhelm stops or crashes during that cleanup, I reopen it to see why the build failed and find
only "Build interrupted," "Preparation incomplete," or "Not built." The real error message is gone, so I have to run the
whole build again just to find out what broke.

#### Decision

Plan a small follow-up to save the container build failure message before running post-failure cleanup, and append any
cleanup error afterwards if cleanup also fails, so stopping Farhelm during cleanup never loses the reason the build
failed.

#### Why

A build failing because a host dropped out is the exact moment post-failure cleanup is slowest and most likely to be
interrupted, making this a real silent loss of failure information. The executor's report overstates the complexity: in
`podman/build.rs::prepare_images`, `reconcile_helpers` and `retire_images` do not read `last_failure`, `place_view`
already lets `last_failure` take precedence over interrupted-build markers, and `cleanup_pending` is derived
independently from helper and retired-image records. Moving the `edit_existing` write (and in-memory fallback when no
place entry exists) ahead of cleanup—and updating it only if cleanup adds errors—is a small, local reorder with no new
recovery mechanism.

#### What the user would still run into

- Stopping Farhelm in the window right after starting a retry, before the new attempt reserves its helper, can still
  lose the previous failure because `prepare_images` clears `last_failure` up front. Avoidable in the same follow-up by
  deferring that clear until helper reservation or success; small on its own because the user already saw the old error
  and asked to retry.
- Tensorlake snapshot builds still run their bounded failure sweep before persisting `last_failure`
  (`tensorlake/build.rs`). Avoidable by applying the same write-before-sweep order there, and small.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I open Settings and see "Build interrupted". I want to know that it didn't finish and that I can start it again. When it
stopped hardly matters, because I probably remember quitting. As for the older interruptions, a recipe says "Not built",
I launch or press Rebuild, and it builds. I wouldn't notice anything wrong.

#### Decision

Leave both as they are.

#### Why

The older-version case disappears with the next build. "Not built" is also close to the truth, since no usable image
exists. Guessing from leftovers could mislabel a failed Delete.

The brief's reason for adding a time is mistaken. Tensorlake snapshot builds don't show one either. Settings says only
"The last snapshot build stopped when the helm stopped". The time Farhelm holds for those builds is when the build
started, not when it stopped, and the app doesn't display it. Adding a time to containers would therefore create a
difference between the two, not remove one.

A time would help in one place: after an interruption, retries can be refused for up to 15 minutes. What the user needs
there is when they can try again. That is already recorded in the review queue as
`interrupted-container-work-blocks-retries.md`, and it's the better fix.

#### What the user would still run into

- **No time on an interrupted build:** nothing fundamental prevents showing when it started. That takes one more field
  sent to the app. A typical user wouldn't miss it.
- **"Not built" after an old interruption:** this is necessary, because the older version kept no record of the build.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I upgrade Farhelm after a build stopped halfway through. Seeing “Not built” might make me wonder whether I started it,
but I still know I need to build it. For a more recent interruption, I'd mostly want to know whether I can use the
recipe and when I can try again.

#### Decision

Leave both cases alone. Keep the existing work on explaining when a retry becomes possible separate from this decision.

#### Why

An older build can leave exactly the evidence that an unsuccessful recipe deletion leaves. Guessing which operation
happened risks giving me another misleading explanation.

The comparison with Tensorlake is also mistaken. Its interrupted-build record contains the **start** time. Settings
ignores that time and says the snapshot build stopped when the helm stopped. It doesn't display a stop time.

Containers already record when individual build helpers started, sometimes resetting that time between stages. Those
times say neither when the whole operation began nor when it stopped. Adding a time just for apparent consistency buys
little.

The more useful timing information is the retry deadline when an uncertain operation blocks another attempt. The
feedback queue already covers that.

#### What the user would still run into

Farhelm cannot reliably reconstruct the missing history of an older build or the exact time a crashed process stopped.

It could record and display the beginning of future attempts. Omitting that convenience is small because it wouldn't
tell me when I could retry or whether my image was usable.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

Two things could happen: first, I upgrade Farhelm while a container build was interrupted in the brief gap between its
build and preparation stages on an older version, and the recipe says "Not built" until I build or clean up again.
Second, an interrupted container build says "Build interrupted" without a timestamp. In practice, neither bothers me:
the pre-upgrade state clears on the next build, and Tensorlake snapshot builds do not show a timestamp when interrupted
either—they just say "The last snapshot build stopped when the helm stopped."

#### Decision

Leave both as they are for good: do not guess interrupted state from leftover pre-upgrade images, and do not add an
interruption timestamp to container builds.

#### Why

Checking the GUI code corrects a premise in the brief: interrupted Tensorlake builds do not display a timestamp either.
`BuildView::Interrupted { started_at }` and `PrepareView::Interrupted { started_at }` carry `started_at` on the wire
(when the build started, not stopped), and both `settings/recipes.rs` and `settings/recipes/prepared.rs` ignore it
(`{ .. }`). There is no user-visible inconsistency between providers to fix. Knowing when a build stopped is also
impossible after a crash, and showing when it started adds little value beside "Build interrupted." For the pre-upgrade
between-stage case, guessing from leftover images risks misreporting a failed recipe Delete as an interrupted build, for
a temporary upgrade state that self-heals on the next build or cleanup.

#### What the user would still run into

- A build interrupted between stages on an older Farhelm version still reads "Not built" until the next build or
  cleanup. Necessary: the older version did not record the evidence needed to distinguish it from a failed Delete.
- Interrupted container builds do not show when the build started. Showing when it stopped after a crash is
  fundamentally impossible (necessary); showing when it started is avoidable (the helm already stores
  `build_started_at`/`prepare_started_at`, so it would only take a protocol field and UI formatting), but small—typical
  users would not miss it, especially when Tensorlake omits it too.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I add a host, tick **Tailscale**, and forget that I added the same machine months ago without it. Farhelm answers
"Change the Tailscale mode for this host in Host settings, then probe it again." I don't know what "probe" means. Worse,
if I follow the advice and add the host again, I'm told it is already added. What I needed to hear first was that I
already have this host, and its name.

#### Decision

Fix all three messages now, in a small follow-up. When you add a host that is already listed, Farhelm says so and names
the existing entry, whatever the Tailscale box says. The other two say what changed and which action to choose again,
without "probe" or a host number.

#### Why

I checked the third message, and it is more than a wording problem. The Tailscale check runs before the check for an
already listed host, so its advice leads to a second refusal. Swapping in another word for "probe" would leave that dead
end. The proper refusal already exists and names the host.

Option B would file this under wording. That effort is an open collection with no schedule, and its own brief says to
raise correctness problems separately. The other two messages are one-line changes, so they can go along, and their
parts of the effort's notes should be removed or narrowed. The maintainer has agreed that advice which can't work should
be corrected.

#### What the user would still run into

None from these three messages. Other internal words in host errors stay tracked in the effort.

#### Doubts

I read the order of the checks in the code and did not run it. The landing report says the third message appears
whichever way the settings differ. From the Add dialog I found it only when Tailscale is ticked and the existing entry
has it off.

Option: C Confidence: confident Limits: none

### Q4: A, final answer

#### As the user

I add a server with **Tailscale** ticked, forgetting that I added it months ago without it. Farhelm tells me to change a
setting and "probe it again". I change the setting, add the host again, and only then learn that I already have it. I
wanted to hear that first, with the name of the existing host.

#### Decision

Fix all three messages now, in a small follow-up. Adding a host that is already listed says so, names the entry, and
says its Tailscale setting is changed in Host settings. The other two say what changed and which action to choose again,
without "probe" or a host number.

#### Why

The re-add message gives advice that fails when followed. That comes from the order of two checks, so a wording cleanup
wouldn't fix it. The user experience effort has no schedule, and its brief says to raise correctness problems
separately.

The other two messages are single sentences and can go along. Their tracking notes should then be narrowed. Each message
should name a control the user can see, so the effort has nothing to redo.

#### What the user would still run into

None from these three messages. Similar wording in other host errors stays tracked in the effort.

#### Doubts

I read the order of the checks in the code and did not run it.

#### What changed

My answer is the same. C's best argument is that fixing three messages treats an instance and leaves the pattern. That
holds for the wording, and the effort still covers the rest of it. It doesn't hold for the re-add message, whose fault
is a dead end that the other messages don't share. I took B's point that the message should also say where to change the
Tailscale setting.

Option: C Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I try to add a server with Tailscale enabled and Farhelm tells me to change its settings and “probe it again.” I can
find Host settings. I can't find Probe. If I go back to Add host and try again, Farhelm can tell me the host is already
registered.

I'd want the first message to send me to the existing host and tell me what to do there.

#### Decision

Fix all three messages together in a small follow-up. Identify the host by its displayed name where needed and give
instructions that work for the particular operation that failed.

#### Why

The re-add case is more than unfamiliar terminology. The Tailscale mismatch is checked before the duplicate-entry check.
Changing the setting and repeating Add can therefore lead straight to a second refusal.

Tell me the host is already listed and where to change its Tailscale setting. For a setting that changed during setup,
explain that setup needs to start again with the current setting. For a changed or removed Tensorlake host, direct me
back to Hosts to check which entry remains before trying again.

The existing effort is a reasonable home for broader wording improvements. These three have a known cause and
straightforward remedies. I'd resolve them together and narrow the corresponding tracking notes.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q4: B, final answer

#### As the user

I try to add a server with Tailscale enabled, forgetting that I already added it without Tailscale. Farhelm tells me to
change the setting and “probe it again.” I change the setting, try Add host again, and get another refusal because the
server is already listed.

I'd have preferred to hear that immediately, with the name I gave the server.

#### Decision

Fix all three messages in a small follow-up. When Add host encounters an existing destination, identify the existing
entry regardless of its Tailscale setting. The other refusals should explain what changed and which action to take.

#### Why

The existing duplicate-host refusal already names the entry and directs me to it. The Tailscale check gets in its way.
Restoring that refusal for Add host resolves the underlying problem.

For the other two cases, use the actual action available in the circumstances. A removed Tensorlake host, for example,
may no longer have a setup action to repeat.

The broader wording effort can continue independently. Narrow its notes to reflect these fixes.

#### What the user would still run into

None from these three refusals.

#### Doubts

None.

#### What changed

C makes a good case against introducing another generic instruction like “start the check again.” I'd follow the
effort's proposed standard of naming concrete actions now. The existing advice that leads directly to another refusal
makes waiting for the broader cleanup difficult to justify.

A also clarified that the Add dialog explicitly sends the Tailscale choice only when enabled. That narrows the example
without changing the remedy.

Option: C Confidence: confident Limits: none

### Q4: C, first answer

#### As the user

I already have an SSH host set up in Hosts with Tailscale turned off, and I try to add that same host again with
Tailscale turned on (or hit a rare race when a Tensorlake host or Tailscale setting changes mid-check). Farhelm shows an
error saying "Change the Tailscale mode for this host in Host settings, then probe it again" or "host 3 changed its
Tailscale setting; probe it again." Nothing in the app is called "probe," and I have no idea what "host 3" means.

#### Decision

Add the two untracked Tailscale "probe" messages to the existing user-experience tweaks tracking note for internal words
in host errors, so all host-refusal wording fixes happen together consistently under that effort.

#### Why

These three messages belong to a larger set of sibling host-refusal errors already tracked together in
`efforts/user-experience-tweaks/host-refusals-use-internal-words.md` and `host-refusals-number-hosts.md`—including four
other `host {id}` errors right beside `SshModeChanged` in `store.rs` and other internal phrases in
`provisioning/service.rs` ("UPDATE planning", "ADD used it as-is", and even "Start the check again", which PR 4 just
introduced). Patching only these three strings in isolation fixes an instance instead of the pattern and risks inventing
temporary wording ("start the check again") that the UX effort already plans to replace with concrete control names.
Recording both untracked Tailscale "probe" strings (`store.rs:2764` and `provisioning/service.rs:1348`) ensures nothing
is lost when that cleanup runs.

#### What the user would still run into

- Until the user-experience tweaks effort runs, users hitting these three refusals—most plausibly re-adding an SSH host
  with the opposite Tailscale setting—still see "probe it again" or an internal host number. Avoidable by fixing these
  three strings right away, and small: the re-add message still clearly directs the user to Host settings, the other two
  require narrow races, and all three stay tracked for cleanup with their siblings.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I already have an SSH host registered in Hosts with Tailscale turned off, and I try to add that same host again with
Tailscale turned on (or hit a race when a Tensorlake host or Tailscale setting changes mid-check). Farhelm answers
"Change the Tailscale mode for this host in Host settings, then probe it again" or "host 3 changed its Tailscale
setting; probe it again." Nothing in the app is called "probe," "host 3" means nothing to me, and worse, if I follow the
Tailscale advice and try adding the host again, Farhelm refuses it because the host is already listed.

#### Decision

Fix all three errors now in a small follow-up: when adding a host that is already registered, say so first and name the
existing host regardless of the Tailscale toggle, and rewrite the other two messages without "probe" or internal host
numbers so each tells the user what to do in the app.

#### Why

Checking `provisioning/service.rs` confirms this is a correctness bug, not merely stale wording. Lines 1345–1353 check
`row.tailscale != requested_mode` before line 1378 (`check_new_entry`), sending users who try to re-add an existing SSH
host with a different Tailscale setting into a dead-end refusal. That violates the settled rule against advice that
cannot work (`2026-12-24-messages-tell-the-truth.md`), and the UX tweaks effort brief
(`efforts/user-experience-tweaks.md`) explicitly says to raise correctness issues separately rather than filing them
into the unscheduled tweaks list. Once this follow-up is open, fixing the other two one-line refusals (`store.rs:2764`
and `provisioning/tensorlake_add.rs:1222`) alongside it and narrowing their tracking notes in
`efforts/user-experience-tweaks/` is cheap and clean.

#### What the user would still run into

None from these three messages. Other host-refusal wording issues remain tracked in the user-experience tweaks effort.

#### Doubts

None.

#### What changed

Changed from Option B to Option C. Members A and B caught the check-ordering bug in `provisioning/service.rs:1345–1378`,
where the Tailscale mismatch runs before the duplicate-entry check and gives dead-end advice. Because
`efforts/user-experience-tweaks.md` explicitly excludes correctness bugs from that unscheduled backlog, fixing all three
now is the right call.

Option: C Confidence: confident Limits: none

### Q5: A, first answer

#### As the user

I can't come up with a realistic situation. If my host has a Hebrew or Arabic name, the launcher shows "web container
on", followed by that name. That is what I'd expect, and it would look the same after the proposed fix.

#### Decision

Leave the label as it is.

#### Why

The brief says right-to-left characters in a recipe name or host name can disturb Farhelm's words. I don't think either
can happen here:

- **Recipe names** allow only lowercase English letters, digits and hyphens, so they can't contain right-to-left text.
- **The host name** always comes last in the label, after English words. That fixes the direction as left to right, and
  nothing of Farhelm's follows the name inside the label.
- **Hidden direction-changing characters** are already shown spelled out.
- **The surrounding text** in the footer and progress indicator is already kept separate from the label.

The earlier rulings to fix this kind of problem covered text such as commands, where the order really could change. Here
the work would touch the footer, the progress indicator, recent setups and the save-as-template panel, with no visible
result.

The code does break the letter of a written rule that names and Farhelm's words are never joined into one text. If
someone changes this label for another reason, they should use the separated form then.

#### What the user would still run into

None.

#### Doubts

The maintainer likes code and written rules to agree, and might want this tidied for that reason alone. I worked out the
display from the text-direction rules and did not view it on screen. If recipe names ever allow other alphabets, or
words are added after the host name, this needs fixing.

Option: A Confidence: confident Limits: none

### Q5: A, final answer

#### As the user

My container host has a Hebrew name with a number in it. The launcher shows "new web container on", then the name. I'd
care if the words came out scrambled, but they don't. After the proposed fix I would see exactly the same thing.

#### Decision

Leave the label as it is in the app. Add a sentence to the written rule saying that this label may be treated as one
piece of text, and why.

#### Why

I tested the claim this time. Using a standard text-direction library, I compared the footer line as it is now with one
that keeps the names separate. I tried about 579,000 short host names mixing Hebrew, Arabic, digits, brackets, spaces
and punctuation, with "new" in front. None displayed differently.

The reason is simple. Recipe names are plain English letters, digits and hyphens, the host name comes last, and the
whole label is already kept apart from the text around it.

The proposed fix is also wider than it looks. The label feeds the footer, progress indicator, recent setups, Save as
template, session rows, the quick switcher and Rename. That is a lot to change for no visible result.

The mismatch with the written rule is real, and the maintainer wants rules and code to agree. They also said that either
side may change. Here the rule is the cheaper side.

#### What the user would still run into

None.

#### Doubts

My test used a library, not Farhelm's own drawing on Linux or a Mac. If words are ever added after the host name, or
recipe names allow other alphabets, the names must be separated then.

#### What changed

I now propose settling the mismatch with the rule, which I had only listed as a doubt. C says the host name can scramble
"new" and "container on". My test found no such case. B already says the words may not reorder, which leaves consistency
as the reason, and a sentence in the rule provides that.

Option: A Confidence: confident Limits: none

### Q5: B, first answer

#### As the user

I give my build server a Hebrew name that includes a number. I expect to recognize the same destination when I pick a
template, review the launcher, save the setup and see the launch progress. I shouldn't have to work out whether
punctuation or a number belongs to the host or the surrounding description.

#### Decision

Use the same separate treatment of names and Farhelm's own words throughout the launcher, including recent setups,
search results, Save as template and launch progress. Apply it wherever the same destination phrase is displayed.

#### Why

The brief overstates one part of the problem. Recipe names are restricted to lowercase ASCII letters, digits and
hyphens. Recipe display labels can use other scripts, but this phrase uses the name. Host aliases can genuinely contain
right-to-left text.

I wouldn't claim the English words necessarily reorder in today's particular phrase. Hidden control characters are
already escaped. The concrete problem is that the launcher discards the boundaries that make mixed-direction text
predictable.

Farhelm already has a way to construct this phrase with separate names. Carry those parts through to rendering,
including the footer's “new” prefix. The combined label also feeds recent setups and the template-saving panel. The
session list has another use of the same underlying combined phrase.

That is somewhat more work than changing two calls, but it removes a repeated exception to an established display rule.

#### What the user would still run into

None.

#### Doubts

None about the display rule. I couldn't establish the precise visual effect of each mixed-direction name from source
alone.

Option: C Confidence: confident Limits: none

### Q5: B, final answer

#### As the user

I give a server a Hebrew alias that includes a number or punctuation. I want to recognize that alias just as easily in
the launcher, recent setups and session list as I do in Hosts.

I wouldn't expect a simple Hebrew name at the end of “web container on” to scramble those English words. I'd care if
parts of the alias appeared in a different order depending on where I was looking.

#### Decision

Use the existing separate treatment of names and Farhelm's words throughout the launcher and session list. Retire the
combined display label.

#### Why

The strongest reason is consistency in how the host name itself is displayed. A mixed-direction alias beginning with
digits can be laid out differently depending on whether it shares the direction of an English sentence or gets its own
direction. Putting it last doesn't settle that.

Recipe names are restricted to lowercase ASCII letters, digits and hyphens. Hidden direction controls are already
escaped. Neither needs a new defense here.

The established display rule already resolves this question, and the template work supplied the shared description in
separate parts. Carrying those parts through recent setups, Save as template, progress and session summaries takes some
work, but eliminates two competing ways of displaying the same destination.

#### What the user would still run into

None.

#### Doubts

I haven't observed a particular mixed-direction alias rendered incorrectly in the app.

#### What changed

A persuaded me that the brief exaggerates the risk of rearranging Farhelm's English words. I still favor fixing this
because the host's own direction matters independently, and the shared formatter makes that a reasonable standard to
maintain.

Option: C Confidence: confident Limits: none

### Q5: C, first answer

#### As the user

I name one of my container hosts with right-to-left text (such as Hebrew or Arabic), then open the session launcher and
pick a container recipe on that host. In Templates and Hosts the destination reads cleanly, but in the launcher's footer
("new web container on …"), launch progress indicator, recent setups, Save as template panel, and session rows, the
host's right-to-left characters can scramble the order of Farhelm's own words ("new", "container on") around it.

#### Decision

Fix this in a small follow-up so the launcher footer, progress indicator, and the remaining sibling callers of the
combined container label reuse the existing separated-runs helper, keeping untrusted names isolated from Farhelm's own
prose everywhere.

#### Why

This is a direct violation of the settled host-text boundary rule (`R-N9C6S`: host text meets app words only through a
`HostSentence`), matching three prior `fix code` rulings. While recipe names themselves are restricted to lowercase
ASCII (`R-M101V`), container host names/aliases are free text and can hold right-to-left characters. The separated-runs
helper (`target_runs`, `target_sentence`, `launch_target_runs`) already exists in `environment_ui.rs` from #6795, so
migrating the remaining single-run callers is cheap and removes a trap. Checking all callers shows `launch_target_label`
is used in four launcher places—footer (`launcher/view.rs`, which even re-wraps it in `HostText::from_host("new …")`),
progress pill (`launcher/view.rs`), Save as template (`launcher/view/save.rs`), and recent setups
(`launcher/recents.rs`)—and `session_list/environment.rs` (`Environment::label`) still calls `target_label` directly for
session rows, headers, and menus. Retiring `target_label`/`launch_target_label` across all of them fixes the pattern
once.

#### What the user would still run into

None, once all callers of the combined label use separated runs.

#### Doubts

Retiring `session_list::Environment::label` alongside the four launcher callers makes the follow-up slightly broader
than the launcher footer and progress pill alone, though still small and mechanical.

Option: C Confidence: confident Limits: none

### Q5: C, final answer

#### As the user

I give my container build host a Hebrew or Arabic name that includes a number or punctuation, then open the session
launcher and pick a container recipe on that host. In Templates and Hosts the destination renders with the host name
cleanly isolated from Farhelm's words, but in the launcher footer ("new web container on …"), launch progress indicator,
recent setups, Save as template panel, and session rows, the host name is joined straight onto Farhelm's English words,
which can make leading numbers or punctuation in the host name render differently than everywhere else in the app.

#### Decision

Fix this in a small follow-up so the launcher footer, progress indicator, and all remaining places that build the same
combined container label reuse the existing separated-runs helper, keeping host names isolated from Farhelm's own words
everywhere.

#### Why

Member A is right that recipe names are lowercase ASCII (`R-M101V`), so only host names carry right-to-left text.
However, A's claim that a trailing host name can never change visually overlooks mixed-direction host names such as
`"1 שרת"` or `"(שרת)"`: without a left-to-right isolate after `"on "`, Unicode bidi rule W7 resolves leading digits
against the preceding strong LTR `"on"`, producing a different visual order than Templates and Hosts (which already
isolate the host name via `target_runs`). Direct precedent also cuts against leaving it: in
`trailing-voice-host-text-drops-bidi-isolation.md`, `"Microphone: {label}"` likewise put the host value last with
control characters escaped, and was still settled `fix code` under `R-N9C6S`. Since `target_runs`, `target_sentence`,
and `launch_target_runs` already exist from #6795, retiring `launch_target_label` and `target_label` across the four
launcher callers and `session_list/environment.rs` / `session_pane/details.rs` is mechanical and keeps code and spec
aligned.

#### What the user would still run into

None, once every caller of the combined container label uses separated runs.

#### Doubts

Retiring `target_label` in the session list and details bar alongside the four launcher callers slightly widens the
patch beyond the launcher footer and progress pill, though it stays small and mechanical.

#### What changed

Held Option C. Member A's argument rests on trailing host text having no visible bidi effect, which does not hold for
mixed-direction host names starting with digits or punctuation and conflicts with prior `R-N9C6S` rulings on trailing
host names (`"Microphone: {label}"`).

Option: C Confidence: confident Limits: none

### Q6: A, first answer

#### As the user

I use container hosts, delete a container, accept a changed machine, or come back after an interrupted build. The new
behavior makes sense in each case. Templates don't quietly start on another machine, a container being deleted stays
stopped, and messages name the host or say what to do. The roughest thing left is that a retry after an interrupted
build can be refused for up to 15 minutes, with an obscure message.

#### Decision

Nothing further is needed beyond the follow-ups in Q1, Q2 and Q4.

#### Why

I read the plan's report and the main code changes for deletion, build status, busy hosts and Forget this host. I found
no other fault worth new work. What remains is already covered:

- **The 15-minute refusal** is in the review queue, with a sensible fix: say when to try again, and don't start the wait
  for an interrupted download.
- **An open template editor, or Undo, bringing back a disabled host** was accepted by the maintainer. The rename case
  found at landing is the same exception.
- **Documentation** for disabled templates and cleared setups is covered by the release notes that the next docs refresh
  works from.
- **A successful renewal that looks like an interrupted rebuild** needs Farhelm to stop in the moment between saving the
  image and removing its helper. The image works, so this is rare and harmless.

#### What the user would still run into

- **The unexplained wait after an interrupted build:** the wait has a real reason, but the poor message doesn't. This
  plan neither caused nor worsened it, and it is already tracked, so I don't count it as a limit of this decision.

#### Doubts

I skimmed the template-disabling change and relied on the landing review for its details. Nothing was tested against a
real remote container host.

Option: A Confidence: confident Limits: none

### Q6: A, final answer

#### As the user

I have a template open for editing when Farhelm notices that its container host is now a different machine, and it
disables the template. I save my edit, and the template points at that host again. I'd be surprised if I noticed. But it
takes an open editor at the moment the machine changes, which I don't expect to meet.

#### Decision

Nothing further is needed beyond the follow-ups already chosen. The accepted exception for open editors and Undo stays
closed.

#### Why

B's case for reopening it is that the new rename extends the exception and carries the shortcut along. I checked the
earlier version. Rename already saved the open draft, old host included, under the new name and moved both shortcuts.
The new version does the same in one step. An ordinary Save, which the maintainer explicitly accepted, keeps the
shortcut too, because the name doesn't change. So nothing has been added since that decision.

The security concern deserves scrutiny, but the exposure is narrow. After Adopt, the user has already accepted the new
machine. Otherwise SSH normally refuses a known address whose host key has changed, so a stranger's machine wouldn't
usually be reached at all.

The fix would need Farhelm to track whether a host was chosen before or after the change, across Save, rename and Undo.
That is the kind of subtle state the maintainer declined.

#### What the user would still run into

- **A disabled template coming back:** saving, renaming or undoing from an older copy can restore the old host. Nothing
  fundamental requires this. Removing it takes the tracking described above. A typical user won't meet it, because the
  editor must be open, or the deletion made, before the change is noticed.

#### Doubts

If SSH host keys are reused between machines, or the user has turned off key checking, that protection is gone. The
maintainer may still want to know that shortcuts keep working on a restored template.

#### What changed

My answer is the same, but I now list this limit, which I had only mentioned as accepted. B's argument about credentials
is the strongest one. It would have persuaded me if the rename had made things worse, but it didn't.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I leave a container template open while deciding what to call it. Meanwhile the server behind its saved address changes
and Farhelm disables the template. I finish renaming it. Later I use its usual shortcut, expecting either my old setup
or a request to choose a host.

I would be alarmed to learn that changing the name had authorized the replacement machine to receive my work and the
recipe's credentials.

#### Decision

Reconsider the accepted exception for older template editors and Undo. Preserve the user's other edits, including a
rename, but keep a revoked container destination disabled until the user chooses a host again.

#### Why

The maintainer explicitly accepted Save and Undo restoring an old destination. The later rename change extends that
exception and moves the quick-launch shortcut with the renamed template. A subsequent launch can proceed without showing
the destination first.

I would reopen this narrow decision because it concerns which machine receives work and credentials. Ordinary concurrent
edits can retain their existing last-save-wins behavior.

Farhelm needs to distinguish a destination explicitly chosen after the host changed from one carried forward by an older
draft. That requires more than checking whether the template's name still exists. The same distinction should cover
saving an already-filled launcher draft as a template.

I found no additional follow-up needed for deletion guards, failed-launch advice, Forget or import handling. The
documentation refresh already has a route.

#### What the user would still run into

After reinstalling Farhelm on the same machine, I may still have to choose it again. Farhelm cannot reliably distinguish
that reinstall from replacement using the identity it lost.

#### Doubts

The maintainer deliberately accepted this overlap, and protecting Undo adds complexity. I'd ask for a fresh decision
given the shortcut behavior and the consequences of sending credentials elsewhere.

Option: B Confidence: unsure Limits: necessary

### Q6: B, final answer

#### As the user

I leave a container template open, then finish renaming it after Farhelm discovers that its server has changed. Later I
use my usual shortcut. I expect Farhelm to ask me to choose a host again.

I would be surprised that renaming the template could restore its destination and allow the replacement machine to
receive the recipe's credentials.

#### Decision

Ask the maintainer to reconsider the exception for saving, renaming or restoring an older template after its destination
was disabled. Keep the user's other edits and require a fresh host choice before that template can launch there.

#### Why

The maintainer explicitly accepted older drafts overwriting a disabled destination. The subsequent rename behavior
preserves the shortcut as well. A person can therefore restore the destination through an unrelated edit and
subsequently launch without reviewing it.

The existing rule works well for ordinary simultaneous edits. I would make a narrow exception for a host choice Farhelm
has revoked because the machine changed.

That requires distinguishing a new choice from a saved copy of an earlier one, including during Undo. It adds genuine
complexity. The possibility of delivering credentials to a machine the user never selected for this template warrants
reconsidering that cost.

I found no other untracked issue requiring a decision.

#### What the user would still run into

A reinstall on the same machine can still require selecting it again. Farhelm cannot reliably distinguish that reinstall
from replacement using the identity it lost.

#### Doubts

The maintainer may consider the existing exception acceptable even with the shortcut behavior.

#### What changed

A and C correctly point out that rename follows the accepted Save rule. It doesn't introduce a fundamentally different
hazard. I still favor reopening the decision because preserving the shortcut makes the consequences particularly clear,
and the harm could extend beyond an inconvenient misplaced session.

Option: B Confidence: unsure Limits: necessary

### Q6: C, first answer

#### As the user

Using Farhelm after these four changes landed: importing a config with this machine listed as an SSH host disables its
container templates; a container host without Farhelm that switches machine or account disables its templates and clears
its recent setups (even in an already-open launcher); Adopt warns about both; template summaries show live host names or
"on an unavailable host"; containers marked for deletion no longer auto-start or allow Suspend/Resume; failed newly
created containers no longer suggest Resume; interrupted builds are reported plainly; Forget this host points to Host
settings when verifiable; and busy errors drop internal host numbers. Beyond Q1–Q5, nothing feels broken or surprising.

#### Decision

Nothing else needs to happen beyond what Q1–Q5 already cover.

#### Why

Reviewing all four commits (`6d2d6ef98`, `09cc15160`, `7b5c8fcfe`, `a629153ab`), the report, and the interacting later
commits (`899e908af`, `17c8a9102`) turns up no unaddressed bugs or spec mismatches. The FULL-sync revocation and
`podman_place_claims` cascade in `store/podman.rs` are sound, `environment_history_reset` cleanly refreshes open
launchers without clobbering active drafts, deletion seal guards cover both scheduling and locked rechecks across
restarts, and the changelog fragments carry the details the next docs refresh needs. The other known
items—open-editor/rename/Undo overwriting disabled templates (`R-TSDZ2`), stale-image Rebuild reporting its stale
reason, and pre-existing `container host {place}` in recipe-delete errors—are already explicitly accepted or tracked in
`efforts/user-experience-tweaks/`.

#### What the user would still run into

- Stopping Farhelm in the narrow moment right after saving a lazy preparation renewal and before removing its temporary
  helper container can still label it "Rebuild interrupted. New sessions use the previous image," even though the new
  image is ready. Avoidable by adding a stored field, and small: the window is one container removal, and new sessions
  work immediately.
- Saving, renaming, or undoing a template opened before its host's templates were disabled can restore the old host
  (`R-TSDZ2`). Avoidable with concurrency checks, and small (already accepted).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

Using Farhelm after these four changes landed: importing a config with this machine listed as an SSH host disables its
container templates; a container host without Farhelm that switches machine or account disables its templates and clears
its recent setups (even in an open launcher); Adopt warns about both; template summaries show live host names or "on an
unavailable host"; containers marked for deletion no longer auto-start or allow Suspend/Resume; failed newly created
containers drop Resume advice; interrupted builds are reported plainly; Forget this host points to Host settings when
verifiable; and busy errors drop internal host numbers. Beyond Q1–Q5, nothing feels broken or surprising.

#### Decision

Nothing else needs to happen beyond what Q1–Q5 already cover.

#### Why

Reviewing all four commits, the report, and the interacting commits turns up no unaddressed bug. Member B proposes
reopening the maintainer-accepted `R-TSDZ2` exception (Maintainer Default 6, accepted today) because
`atomic-template-rename` (#6809) moves quick-launch shortcuts on rename. Checking
`git show 899e908af -- crates/gui/farhelm-gui/src/templates/editor.rs` shows that rename did not introduce that
behavior: before #6809, renaming a template already saved the loaded draft under the new name and moved its ⚡ mark and
number-key shortcut (`R-ERVXQ`, `R-NE523`), and an ordinary Save already kept its shortcut too. #6809 only made that
rename atomic in one transaction. Closing this race across Save, Rename, Undo, and Save-as-template would require a new
per-host revocation generation carried through drafts, undo state, and template write routes to guard a multi-step race
the maintainer just deliberately accepted.

#### What the user would still run into

- Stopping Farhelm in the narrow moment right after saving a lazy preparation renewal and before removing its helper
  container can still label it "Rebuild interrupted. New sessions use the previous image," even though the new image is
  ready. Avoidable with a new stored field, and small: the window is one container removal and new sessions work
  immediately.
- Saving, renaming, or undoing a template opened before its host's templates were disabled can restore the old host
  (`R-TSDZ2`). Avoidable with a new destination-revocation concurrency check, and small (requires an editor or Undo left
  open across a host change, and already accepted by the maintainer).

#### Doubts

None.

#### What changed

Held Option A. Checking `899e908af` showed that template renames already moved quick-launch shortcuts before the
atomic-rename change, so nothing new happened to justify reopening Maintainer Default 6 or adding a new concurrency
mechanism across drafts, Undo, and Save-as-template.

Option: A Confidence: confident Limits: small
