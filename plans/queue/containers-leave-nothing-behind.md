# Containers and their images can be cleaned up

You can always get rid of containers, images and container hosts Farhelm knows about, even when the machine is gone or
has moved. Farhelm also stops giving wrong or missing answers about containers that did not start, lists it could not
read, and recipes that changed since their image was built.

## Goal

- A container that was created but did not start shows Podman's own reason in the failed launch, not advice to use
  Resume.
- One image save that Farhelm cannot confirm no longer keeps the recipe's other unused images on the host. The
  unconfirmed save is still tracked and still reported.
- A stopped container is started automatically once, and offers Resume after a failed start, whenever its container
  host's Podman answered. Whether Farhelm itself is connected there no longer matters.
- An automatic start refused because another operation holds the host is tried again at a later check. It does not use
  up the one automatic start.
- Removing a container host that Farhelm cannot reach, or where it cannot confirm the recorded machine and account,
  offers **Forget this host**. Remove itself still answers at once. The question names the containers and recipe images
  Farhelm will stop tracking. Confirming it removes them all from Farhelm in one step, or changes nothing.
- A container host's address can be changed while containers, leftovers or recipe images refer to it. Farhelm accepts
  the new address after confirming the same machine and account, asking for sign-in in the app if needed, and otherwise
  says why it refuses.
- Uninstalling Farhelm from a host that still holds tracked containers or recipe images is refused when the uninstall is
  planned, and again at confirmation, with the same message as Remove and before anything on the host changes. A host
  shown as broken still offers Remove.
- A recipe's line for an unavailable container host says why the host is unavailable, also beside an old-image or
  failure text, and does not promise that the next launch renews the image.
- When the leftover containers list cannot be read, the error names the host that failed.
- The leftover containers list never says "None found" when it did not ask one of the container hosts. It names every
  host it did not ask.
- After a container recipe's base or packages change, the host line and the launcher say so until the image is rebuilt,
  also when the image is old.
- An image Farhelm built, or one built from it, is refused as a recipe base.

## Outcomes

- `container-start-failure-reason-discarded.md` (`fix code`), PR 1. Keep the run's error and show it when the container
  is not running, in place of the Resume advice. Assert the injected reason in the existing launch-failure test.
- `unreachable-host-hides-all-leftover-containers.md` (`fix code`), PR 1. Name the failing host in the error.
- `recipe-accepts-farhelm-software-image-base.md` (`fix spec+code`), PR 1. Refuse any base carrying Farhelm's artifact
  label, and say so in R-APDPJ.
- `stuck-image-tag-blocks-image-cleanup.md` (`fix code`), PR 2. On an absent tag, keep it, go on with the remaining
  images, and report the unconfirmed save after the loop. Test with an unused image after the stuck tag. Collecting
  other per-image errors is optional. Size gate: if the diff exceeds about 100 lines (code, tests and docs, not counting
  the ledger, the queue removal and the changelog fragment), execution blocks and returns to the maintainer.
- `leftover-containers-falsely-none-found.md` (`fix code`), PR 3. Report which hosts were not asked and show that
  instead of "None found".
- `trailing-stale-unavailable-place-promises-renewal.md` (`fix code`), PR 4. In the helm, drop the "next launch" half
  when the place is unavailable. In the app, show the unavailable reason in the row beside the old-image or failure
  text. Update the test that pins the old line.
- `container-recipe-ready-after-edit.md` (`fix spec+code`), PR 5. Compare each host image's recorded base and packages
  with the recipe, send that as a typed fact, and show "changed since this image was built; rebuild to apply" on the
  host line and in the launcher. The rule states the behavior (R-1Q83D, R-NKEZ1).
- `stopped-container-waits-for-host-farhelm.md` (`fix spec+code`), PR 6. Allow the automatic start and Resume whenever
  the container host's Podman answered, which the Stopped answer already shows. Align the two rules (R-JXX48, R-3B3G0)
  and the waiting text.
- `container-auto-start-spent-on-busy-host.md` (`fix code`), PR 7. On a busy refusal, clear the used mark so the next
  check tries again.
- `uninstall-ignores-containers-until-last-step.md` (`fix spec+code`), PR 8. Ask the same question when planning
  Uninstall and again at confirmation, and refuse with the existing message before anything changes. Add one clause to
  R-S6JK2.
- `gone-container-host-cannot-be-removed.md` (`fix spec+code`), PRs 9 and 10. PR 9: let the user change a container
  host's address while containers, leftovers or recipe images refer to it, accepted once the same machine and account is
  confirmed, otherwise refused with the reason. This reverses the refusal in R-S6JK2. PR 10: an explicit, strongly
  worded "Forget this host" choice that appears when the host can't be reached or is a different machine, names the
  containers and images Farhelm stops tracking, and drops the environment rows, recipe records and place claim in one
  transaction. The rules (R-S6JK2, R-KWVGX, R-HMJBJ) state the behavior. The ledger entry moves in PR 10.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### By the maintainer (2026-12-24)

- Adding, updating, removing and resuming a host work from the host's real state and never leave the user stuck: "Fix
  all, and let a container host's address change". This includes a clearly worded "Forget this host" for a machine that
  is gone, which also drops Farhelm's record of the containers and images there. A new address is accepted once Farhelm
  has confirmed the same machine and account. The size of the address change was not worked out.
- An action that fails says so where the user is looking: "Fix them all". The only reason not to would be rarity and
  consequence weighed against extreme complexity.
- Every message that says something untrue, or gives advice that can't work, is corrected: "Fix them all", each with the
  smallest correction that makes it true.
- One slow, failed or oversized thing is kept from breaking everything around it: "Fix all". For the leftovers list the
  outcome chose naming the failing host, not a result per host.
- The stuck image tag was recorded without asking, because the spec already states the behavior. Its size gate stands.

### By the planner

- **The Stopped state loses its "waiting for the container host" flag.** An unanswered status check already shows the
  container as unreachable, so Stopped always means Podman just answered. Once the gate is gone the flag can only be
  false, and keeping it would leave dead branches in the helm and the app.
- **Every container host the list did not ask is named, whatever the reason.** Any exception would let "None found"
  cover a host that may hold a leftover: one removed and added again while offline, or one whose Podman no longer works.
  The cost is that a host without Podman is always named there; the host checks above the list say why.
- **Hosts that were not asked are named, not asked on the spot, and the list is not reread by itself.** The outcome
  chose reporting. Right after Farhelm starts, the list may name hosts until Refresh.
- **One "changed since this image was built" fact covers base and packages.** Only one sentence is shown.
- **The changed recipe stays launchable from the old image.** The outcome asks for a warning, and R-W34RE and R-8T4SM
  keep the old image in use until a rebuild.
- **An address change that needs the machine confirmed refuses at once while another operation holds the host.**
  Waiting, as other address changes do, could end in a refusal nobody sees.
- **A new address that asks for sign-in shows its question in the app.** A new address usually has an unknown host key,
  so without this most changes would fail and send the user to a terminal, against R-AXJCJ.
- **Until that sign-in is answered, the typed address counts as unsaved.** Closing Host settings asks as for any typed
  address, and discarding it ends the sign-in, as closing Add host does. Holding the dialog open instead could last
  minutes.
- **Forget is reached through Remove.** Remove is where the user is stuck today. A separate menu entry would need the
  host's condition before anyone asked, and would tempt people whose machine is merely off.
- **Remove refuses at once, and a separate request then checks whether Forget applies.** R-09A25 wants Remove to answer
  promptly, and a dead host can take the whole check.
- **Farhelm checks the host freshly before offering Forget, and again when it is confirmed.** A cached state could offer
  it for a machine that is back.
- **Forget contacts nothing for cleanup.** If the machine returns, its containers and images are still on it. The
  question says so.
- **Agents get no Forget.** The outcome describes a question to the user, and an agent's host removal does not cover
  hosts that hold containers today either.
- **The Tailscale switch stays refused while containers refer to a host.** The outcome names only the address.
- **The host outcome takes two PRs.** Both halves are large, work without each other, and carry their own rule text. PR
  9 comes first because PR 10 reuses its identity check.

### By the maintainer, on the planning page (2026-12-24)

- **Forget is offered also when the machine may still be running**: "Yes in both cases, and say what Farhelm found". It
  covers a refused sign-in or host key, a host that needs a password Farhelm did not ask for, and a machine whose
  identity can't be confirmed. The question shows what Farhelm found, says that the machine may still be running, and
  says to sign in first if possible. This widens the outcome's "when the host can't be reached or is a different
  machine".
- **Forgotten containers keep the credentials Farhelm gave them**: "Accept it and say so in the question".
- **A failed sign-in for a container host's new address shows SSH's own error text**: "Yes, as for the other sign-ins".
  It appears on screen and in what the user copies, never in logs, saved data or replies to agents. This extends the
  approval of 2026-12-19, which covered host connections, Add host, Setup, Update and Uninstall.
- **The rule texts under "Must change", "Approved wording", are approved as shown.**
- **No release note is needed.**

## Implementation outline

Helm paths below are under `crates/farhelm-helm/src/`, app paths under `crates/gui/farhelm-gui/src/`. Every PR that
changes a rule the maintainer confirmed also adds a dated line that names the outcome (R-SMCM7, R-F64VS): in
`spec-lore/HISTORY.md` for product rules, and in the module's own history under `spec-lore/` for module rules. Names of
hosts, containers and recipes, and reasons from SSH or Podman, are drawn as host text (R-07RYQ, R-BN9KY).

### PR 1: Podman errors and recipe bases

- **Start failure.** `create()` in `environment/podman.rs` drops the run's error when inspection still finds the
  container (`(Err(_), Some(info)) => info`), then fails with "use Resume if it was stopped or paused". Keep the error.
  If the container is not running, fail with that reason, passed through `shown_failure`, plus the container's state. If
  it is running, log the error and go on as now. The Resume wording stays only for a container with no run error.
  Rollback is unchanged, and the shown text still leads with "Not launched." Extend
  `normal_launch_rolls_back_prepare_create_proxy_attach_and_session_failures` in
  `provisioning/session_launch_failure_tests.rs` to assert the injected reason for `session-run`. It only checks "Not
  launched." today. Binding: R-0GZCQ, R-PZCF1, R-Q0BDK.
- **Failing host.** In `leftovers()` (`environment/podman.rs`), add the host's display name as context to each
  `list_owned` error before `try_join_all`. `listing()` already shows the whole chain. An offline host can also reach
  the 20-second reply first, so keep the set of hosts that have not answered yet and name them in that reply. Delete's
  late reply concerns the one host the user picked and keeps its text. Tests: two places, one failing, and the reply
  names that one; `a_leftover_listing_answers_at_the_reply_bound_when_its_host_stalls` also asserts the stalled host's
  name.
- **Base refusal.** `pull_base` in `environment/podman/build.rs` refuses only the label value `prepared`. Refuse any
  `farhelm.artifact` label, with a message that fits all cases: "this image was built by Farhelm, or from an image
  Farhelm built, and cannot be a recipe base; choose its original base instead". Podman passes labels on, so an image
  the user built on top of a Farhelm image is refused too. Farhelm's own images reach a build as `HelperBase::Built`,
  which skips `pull_base`. Extend `projected_image_inspection_keeps_the_checkpoint_base_refusal` with `software`,
  `managed-base` and an unlabelled image that passes.

### PR 2: Cleanup continues past a stuck tag

`retire_images_unlocked` in `environment/podman/build.rs` returns `UnconfirmedImageCapture` at the first absent tag.
Remember that tag, keep it in `retired_images`, continue the loop, then save `absent_capture` and return the same error
after the loop. Other errors still return at once: collecting them is optional and not needed here. The confirmed recipe
deletion's handling of an absent tag stays (R-FXS85). Add a test beside the stuck-tag tests in
`environment/podman/tests.rs` with an unused image after the tag. The image is removed, the tag stays, and the error is
reported. Measure the diff against the 100-line gate before opening the PR.

### PR 3: Leftover hosts that were not asked

`leftovers()` asks places whose Podman was seen working, plus places that rows or recipes refer to. Collect the
remaining rows that can host environments (`can_host_environments`), whatever their check says: `runtime_observed` is
false for an unfinished check, a failed one and a host without Podman alike. Change the reply of
`GET /api/container-orphans` from a list to an object with the containers and the hosts not asked. The route has one
client, in the same build (R-T9M0P). In `settings/containers.rs`, show "Not checked: <hosts>" with the rows, or in place
of "None found". Refresh and the host checks above the list stay the way to retry.

The comments on `leftovers()` and `listing()` that explain why a partial list is refused need the new behavior. In
`settings/containers/CONTRACT.md` of the app, add `implements_rules = ["R-07RYQ"]` and the missing dependency on
`crates/gui/farhelm-gui/src/store`.

Tests: a host whose check has not finished, one whose check got no answer and one without usable Podman are each
reported and not asked, with or without a recorded machine; a host that a row or recipe refers to is asked and not
reported; the app does not say "None found" when a host was not asked. Fixtures in `settings/containers_tests.rs` and
`goldens/settings.rs` change shape.

### PR 4: Unavailable places say why

In `place_view` (`environment/build.rs`), add the "next launch" half of the freshness text only when
`unavailable_reason` is none. The failure text already does this. In `image_line` (`settings/recipes/places.rs`), show
`unavailable_reason` beside the state's own reason; today `place.reason.or(place.unavailable_reason)` hides it. Do not
show a sentence twice when both are equal. Update `an_unavailable_place_explains_its_disabled_rebuild` in
`settings/recipe_place_tests.rs`, keeping its check of the hover help, and add a helm test for a stale image at an
unavailable place. The unavailable and changed-recipe `place_view` checks in `environment/podman/failure_tests.rs` are
the model. Binding: R-S3PE0, R-JGP9G, R-Y8CT1, R-7Y32C.

### PR 5: Changed since this image was built

`BuiltImage` (`environment/recipes.rs`) already records `base` and `packages`. Pass the recipe's packages into
`place_view` beside its base (called by `creation_view`, `environment/recipes.rs` and tests), and compare both with the
recorded image. Compare packages the way the Tensorlake comparison does, so order alone is no change. The fact is set
only when the recipe's base can run in containers: otherwise a rebuild cannot apply it. Turn the unit variant
`RecipePlaceDetails::Podman` in `crates/farhelm-proto/src/environment.rs` into one with a boolean. No stored data
changes.

The app's one wording home (`environment_ui.rs`, R-C2J4H) gets "Changed since this image was built; rebuild to apply",
and "Changed since this image was built" alone where Rebuild is disabled (R-S3PE0): at an unavailable place and while
work on the recipe runs there.

- Host line (`image_line` in `settings/recipes/places.rs`): append it as one more segment, as the step and the pending
  cleanup already are.
- Launcher (`place_note` in `launcher/view/placement.rs`): show it with "Ready on <host>" and with the old-image or
  failure text. The helm merges those two into one reason, so the app cannot tell them apart without guessing from words
  (R-4NHYT). An unavailable reason or running work replaces it.

The recipe stays ready and launchable. Do not add an automatic rebuild or a launch refusal.

Tests: base changed, packages changed, packages reordered, nothing changed; changed and older than 24 hours, on the host
line and in the launcher; a failed rebuild with a changed recipe; changed to a base containers cannot run; changed at an
unavailable host and during a rebuild, both without the advice to rebuild.

### PR 6: Start when Podman answers

In the Stopped arm of `manager.rs`, remove the `place_connected` condition from the automatic start and from the
published state. Remove `waiting_for_place` from `HostPhase::Stopped` in `crates/farhelm-proto/src/ui_channel.rs` and
from its users: `hosts.rs`, `sessions.rs`, `stopped_refusal` in `environment/mod.rs`, and in the app
`environment_ui.rs`, `hosts/identity/phase.rs`, `hosts/offers.rs`, `hosts/lifecycle.rs`, `launcher/launch/wake_state.rs`
and `session_list/environment.rs`. Their waiting texts and the golden for the waiting state in `goldens/hosts.rs` go
too, and many tests name the flag. `ProviderKind::on_stopped` keeps deciding between one automatic start and manual
Resume. Refusals of the command route itself (a moved or unverified machine) stay, because they arrive as unanswered
status (R-8HYVR). Rewrite the comments that explain the gate in `manager.rs` and on `stopped_refusal`.

Rewrite `stopped_container_waits_for_its_place_connection_before_starting` to require exactly one start while the
container host's supervisor is disconnected, plus Resume after a failed start. Keep
`stopped_autostart_is_owned_once_and_retains_failure_across_unanswered_reads`. R-3B3G0 and R-JXX48 both name the first
test in `enforced_by`, and R-JXX48 also names `stopped_sandbox_needs_manual_resume_without_waiting_for_a_place`; follow
any new names. Do not touch how unreachable hosts are shown.

### PR 7: A busy host does not use up the start

`StoppedEpisode.attempted` in `manager.rs` is reset only by Connected or Suspended. When the start task ends with the
typed `HostBusy` error (`environment/lifecycle.rs`), clear `attempted` and store no failure, so the next ordinary status
check tries again. Match the type, not the text. Add no timer. Any other failure still uses the attempt. Test: hold the
provisioning lock through one check, release it, and see exactly one start; a real start failure is still not repeated.

### PR 8: Uninstall asks about containers first

`uninstall_plan` in `provisioning/service.rs` runs at planning and again under the lock at confirmation (R-3ZEX9). Ask
for remaining containers and recipe images there:

- for a connected host, right after `probe_target_for_row`, before the session check and any sign-in. The local host is
  refused before that point, as today;
- for a host that is not connected, after the `unusable_host` refusals. Those keep their Remove offer (R-RZVT2), which
  is the way to Forget for a reinstalled machine.

`check_ssh_tailscale_edit` in `store.rs` already asks this question without writing. Rename it for both uses and let it
return an optional reason, so a reason becomes `ProvisioningRequestError::Refused` and a store failure stays an error.
Convert the Tailscale caller. The check at the final forget stays, since a container can appear in between.

`referenced_place_reason` in `store/podman.rs` says "clean up those recipes on this host before removing or retargeting
it", which does not fit Uninstall. Shorten it to "clean up those recipes on this host first".

Tests: planning is refused with the same text as Remove; a container registered between planning and confirmation
refuses the confirmation, with no command sent; a host with a changed identity that holds containers still gets the
refusal that offers Remove.

### PR 9: A container host's new address

Today `change_ssh_destination` in `store.rs` calls `refuse_referenced_place` and otherwise deletes the claim. The new
path, for a host that containers, leftovers or recipe images refer to:

1. The early `check_ssh_destination` in `set_destination` (`hosts.rs`) still refuses malformed and duplicate addresses,
   but no longer refuses for these references.
2. Take the provisioning lock without waiting and answer busy when it is held (`provision_lock_or_busy`), as Remove and
   the Tailscale switch do. Every refusal then reaches the user (R-MBSGY).
3. If the new address needs a sign-in, use the setup sign-in of Add and Uninstall planning
   (`provisioning/setup_sign_in.rs`), described below: answer 202 with the pending attempt, show the question under the
   address field, and let the app repeat the save once after it succeeds (R-V13MW, R-X5NMP, R-MQHGT). Host key checking
   stays as strict as it is.
4. Run the existing nonce check (`observe` in `environment/podman_probe.rs`) with a no-op command over the new address
   and the host's Tailscale setting, bound to the stored claim. No Podman command is needed. It returns one small typed
   result: confirmed, not confirmed, or no answer with the reason. PR 10 uses the same one. Its result is never cached
   as a check of the place, since the address is not saved yet (R-A7PQ3).
5. When confirmed, the write proceeds. The transaction rechecks that the claim is still the one that was confirmed
   (`has_podman_place_claim` compares row and claim already), keeps the claim, and drops only the cached check result.
6. Anything else, or a host with no stored claim, refuses with its own reason, and nothing changes.

"Not confirmed" covers another machine, another account and a machine that lacks what the check needs. The guard cannot
tell these apart, so the message says Farhelm could not confirm the recorded machine and account. Do not add a second
probe.

**The sign-in.** The setup sign-in cannot be used as it is. An attempt tied to a host fails when its address is not the
stored one, and a draft's attempt survives the host's removal. So:

- The attempt belongs to the host entry and carries the unsaved address and the stored address seen at the start. Its
  task compares the entry and that stored address with the row. Both addresses are part of what two attempts must share,
  so it never joins a check of the stored address (R-B4PFN). Removing the host cancels it, as it does the host's other
  checks (R-RKE1Q, R-RF83A).
- The question also shows on the host's attention row, like any host question (R-9ZQ3Y, R-KJ5VF), and names the new
  address there. The popover does not open by itself while the field shows the question: Host settings is open over it,
  and R-17698 says where this question appears, as R-Q2R2Z does for Add host. That is a narrow case of its own
  (R-765KA), so R-RRYM6 keeps its text, and **Answer** still opens the popover. An answer or Cancel in either place
  settles both.
- While the question waits, the typed address is unsaved and no save is out. A close asks as for any typed address.
  Discarding, cancelling the field or editing the address ends the sign-in, so only the address the sign-in was for is
  ever saved (R-G9KB0); the route that cancels an Add draft's attempt by id accepts this kind too. If the sign-in
  succeeds while the close question is open, the repeated save waits for that answer: Keep editing sends it, Discard
  drops it (R-2805S). Switching sections keeps the field and its question (R-48RSY, R-VJ0D4).
- A cancelled or failed sign-in saves nothing, keeps the typed address, and leaves the host's connection as it was. A
  failed one shows SSH's own error text in the app, bounded and escaped as for the other sign-ins, and that text stays
  out of logs, saved data and agent replies (R-9AFPY, R-9242Z).
- The repeated save is checked in full again. The app first checks for a launch in flight, which may have started since.
  If there is one, it sends nothing, keeps the typed address and says so, as a first Save does (R-9XYC5).
- The form (`sign_in_form.rs`) gets a third user; update its module doc and the claim's reason in `hosts/CONTRACT.md`.

**Time.** Give the sign-in's preparation (up to 15 seconds today) and the check one shared limit of about 10 seconds, so
their refusals arrive inside the 20-second reply. If the write or the reconnect after them outlasts it, the reply says
that the machine was confirmed and that the hosts list will show whether the address changed. It never says that the
change waits for a setup or update (R-MBSGY). Waiting for the user's answer is not part of either. The work runs on a
task the helm owns, as today (R-S6GA7). A host without such references keeps today's path, including the claim's
removal. `set_ssh_tailscale` keeps refusing.

`CONTAINER_PLACE_UNVERIFIED` tells the user to "Restore the original destination, then try again." Change that to "Enter
or restore an address that reaches the original machine and account, then try again." Update the docs on
`set_destination` and `refuse_referenced_place`.

Tests: same machine accepted with claim and rows intact; an unknown host key asks and is accepted after the answer; a
cancelled question changes nothing; an unconfirmed machine, silence and a missing claim are each refused with the
reason; a held lock answers busy; a claim that changes between the check and the write is refused; a stalled preparation
ends in a refusal. For the question: removing the host closes it and saves nothing (Remove works only once the
references are gone, so the test clears them while the question waits); a launch started meanwhile stops the repeated
save; switching sections keeps it; discarding or editing the address ends it and saves nothing later; a sign-in that
succeeds under the close question saves only after Keep editing; the question shows in both places and an answer in
either settles both, and no popover opens by itself; a step stalled after the check gets the reply about the hosts list;
where SSH cannot ask because the setup connection's socket path is too long, the refusal names the state directory
(R-Q7XMP); a failed sign-in logs no text that SSH printed after the question (R-9AFPY). Split the retarget half out of
`place_removal_and_retarget_name_all_referring_containers`, and update
`recipe_artifacts_keep_their_place_reachable_until_cleanup`, which asserts the old refusal too. R-S6JK2, R-CGHWG and
R-67PGC name these tests.

Uncertain: a setup sign-in leaves the setup connection signed in, so the check has to run over that one. The size of
this PR is a guess.

### PR 10: Forget this host

**Offer.** Remove's refusal for containers or recipe images answers at once, as today, and carries a typed marker
(R-09A25). The app then asks a separate route whether Forget applies. The refusal itself says, from the start and
wherever it is shown, that Farhelm is checking whether the host can be forgotten and that choosing Remove again can
offer that. Nothing in the Remove question changes afterwards, since it cannot be reworded (R-BW9DK, R-CYFE7). An
agent's refused removal does not carry the sentence (R-GF2M4). That route runs PR 9's identity check, without prompts,
against the current address and answers within the reply bound:

- the recorded machine answers: no offer, and Remove's refusal stands, because cleanup can work;
- anything else: an offer with what the check found (no answer, sign-in or host key refused with SSH's reason, or
  another or unconfirmed machine) and the lists of containers and of recipes with images or helpers there;
- a host with no stored claim is offered Forget when it gives no answer or refuses the sign-in or the host key, and not
  when it answers.

The check asks no question, so it has no SSH text from after one to show.

Only the user's Remove leads here. The agent's removal shares `remove_registered_host_locked` and runs no check
(R-N4JZD, R-H3RQE).

**Lists.** `referenced_place_reason` stops at the first kind of reference. Split it into a function that returns the
containers and the recipes, and one that renders today's sentence from them. Forget uses the lists.

**Question.** `hosts/remove.rs` shows **Forget this host**, a centered question built with the existing prompt, over the
Remove question, which stays open with its refusal (R-TRBNN). Its body names the host's full destination, as the Remove
question does (R-E05H7), and its header and answers stay pinned unless the window is too short for them (R-45V35). It
lists the containers and recipes in a part that scrolls by keyboard: each container by its exact resource name beside
its Hosts label (R-3YMM2), so that it can be found on the machine later, and each recipe by its name (R-3PHWN). It says
what the check found, and that the machine may only be switched off or, when it refused the sign-in or could not be
identified, may still be running. After a refused sign-in it says to sign in first if possible, also when Farhelm did
not ask. It says that the sessions leave Farhelm and that adding the host again will not bring them back, that nothing
is deleted on the machine, that credentials Farhelm gave those containers stay there, also in use by agents still
running, so the user can revoke them where they came from, and that Farhelm will no longer clean up its images there. It
starts on Cancel and is asked even when "Remove hosts without asking" is on.

It opens only if the user has not moved on since pressing Remove (R-V4P1S, R-8E0C9). The path without a Remove question
drops that mark today and has to carry it. If the user has moved on, nothing opens; the refusal already says how to get
there. Cancel returns to the Remove question, and a successful Forget closes both. The text goes through the user-facing
text review.

**Confirm.** A new route sends the lists that were shown. The app sends it as work that changes the host registry, so it
excludes launches and imports like Remove does (R-0762X, R-XTSRJ). The check and the confirmation both travel on the
unordered lane (R-YYTPX) under the host's own key, unlike Remove, so that a machine that does not answer delays no
command for another host (R-AHFM9, R-17MA0). On a task the helm owns (R-S6GA7, R-CWTPV), the helm first takes the
provisioning locks of the host and each container on it, without waiting (any busy one refuses). It refuses while a
recipe job runs there, and repeats the identity check while it holds only those locks, which already keep the address
from changing. Then it takes the Tailscale destination, the tunnel gate, the cache-write locks and the place-claim
publication lock, in R-DRTZS's order, and writes. The tunnel gate is shared by every host, so nothing remote runs under
it (R-AHFM9, R-CZJE4).

**Write.** One new store entry point, in one transaction with full sync. It reads the containers and recipes itself and
changes nothing unless they, and the claim, are the ones the question showed (R-MSEN9). It deletes the container rows
and removes the place from every recipe's `state_json`. Then it runs the same private tail as `remove_host_row`: the
reference check, the delete, and `session_groups::prune_empty`. The claim goes with the host row by cascade. Container
rows do not (R-CGHWG). `remove_host_row` keeps demanding a `Destroyed` proof. Do not build a fake proof for Forget.

**After.** Under the locks, call `forget_deleted_host_locked` for each removed host, drop the cached place check as
import does, and call `close_removed_host_locked` for each, which closes the host's localhost tunnels and forgets its
seal record (R-05VEM, R-9WKD8). A container whose Delete failed is sealed, which is a likely way to get here. Then
release every lock but the provisioning and Tailscale destination locks, and only then retire the Tailscale routes
(`cleanup_tailscale_route`), as import does (R-DRTZS): that waits for SSH processes to exit. A recipe job that finishes
late cannot bring the state back, because `edit_at` needs the place's row. Recipe deletion and configuration import then
work again with no change.

**Refusals.** A changed list, a machine that answers again, a busy container and a running recipe job are each refused
with their own words inside the open question, which does not reword itself (R-CYFE7, R-GYPW2). For a changed list it
says to cancel and choose Remove again. `CONTAINER_PLACE_UNVERIFIED` gains: "If that machine is gone, remove the host to
forget it." The local host cannot be removed (R-FMHRZ), so it does not get that sentence.

**Uninstall.** PR 8's refusal tells the user to clean up on the host first, which cannot work when the machine is gone.
For a host that is not connected, add the same sentence and return the refusal as
`ProvisioningRequestError::RemoveInstead`, which already makes the dialog offer Remove. A connected host gets neither.

Tests in the helm: Remove's refusal runs no command on the host; offered for silence, a refused sign-in and an
unconfirmed machine, not for the recorded machine; a host that comes back before the confirmation refuses; a container
registered between the check and the write refuses and changes nothing; a busy container refuses; a failure inside the
transaction leaves everything; afterwards no row, recipe record, claim or empty group remains, other places' recipe
state is intact, and the recipe can be deleted; a sealed container with an open tunnel leaves neither; while the
confirmation's check stalls, or an SSH process is slow to exit afterwards, pinning a session on another host completes;
a place check publishing meanwhile leaves no cached result; a host with no claim that answers gets no offer, and one
that starts to answer before the confirmation refuses it; an unconnected host's Uninstall refusal offers Remove and a
connected one's does not; an agent's refused removal carries no offer. In the app: the refusal inside the open Remove
question mentions Forget; the question starts on Cancel, names the containers, the recipes and a long destination in
full, says what the check found and that credentials stay there, and is asked with "Remove hosts without asking" on; a
late offer opens nothing once the user moved on, with and without the Remove question, or once the host was removed and
added again (R-R1GH5); Cancel returns to Remove; a refused Forget stays open with its reason; while either Forget
request is out, a command for another host is sent and answered.

The new reply shapes live in `crates/farhelm-proto/src/environment.rs` (R-5MTN3). If the routes go in `hosts.rs`, add
R-MSEN9 to `implements_rules` in `manager/CONTRACT.md`.

Not built: Forget for a host that answers as the recorded machine, Forget for a single container, cleanup when a machine
returns, an agent command.

Uncertain: whether the teardown can hold all these locks for several hosts at once. Import does so for all hosts.

## PR stack

Sizes are lines of code and tests. "EC" is `CONTRACT/environments-containers.md`; helm module files are under
`crates/farhelm-helm/src/`. H marks a line in `spec-lore/HISTORY.md`; "H +" adds one in the named modules' own history.

| #  | Bookmark                         | Findings                                                                                                                                   | Rough size           | Rule files edited                                                                                                                                                                                                                                                                                                                                                                                                |
| -- | -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ | -------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1  | `01-podman-errors-and-bases`     | `container-start-failure-reason-discarded`, `unreachable-host-hides-all-leftover-containers`, `recipe-accepts-farhelm-software-image-base` | 95                   | EC, H                                                                                                                                                                                                                                                                                                                                                                                                            |
| 2  | `02-stuck-tag-cleanup`           | `stuck-image-tag-blocks-image-cleanup`                                                                                                     | 50, gate at 100      | none                                                                                                                                                                                                                                                                                                                                                                                                             |
| 3  | `03-leftovers-not-checked`       | `leftover-containers-falsely-none-found`                                                                                                   | 80                   | EC, `environment/INTERNALS.md`, the app's `settings/containers/CONTRACT.md` (manifest), H                                                                                                                                                                                                                                                                                                                        |
| 4  | `04-unavailable-place-says-why`  | `trailing-stale-unavailable-place-promises-renewal`                                                                                        | 60                   | none                                                                                                                                                                                                                                                                                                                                                                                                             |
| 5  | `05-changed-since-built`         | `container-recipe-ready-after-edit`                                                                                                        | 120                  | `CONTRACT/environments-recipes.md`, `crates/farhelm-proto/CONTRACT.md`, H + `farhelm-proto`                                                                                                                                                                                                                                                                                                                      |
| 6  | `06-start-when-podman-answers`   | `stopped-container-waits-for-host-farhelm`                                                                                                 | 150                  | EC, `environment/CONTRACT.md`, `manager/CONTRACT.md`, H + `environment`                                                                                                                                                                                                                                                                                                                                          |
| 7  | `07-busy-start-retries`          | `container-auto-start-spent-on-busy-host`                                                                                                  | 55                   | EC, `environment/CONTRACT.md`, H + `environment`                                                                                                                                                                                                                                                                                                                                                                 |
| 8  | `08-uninstall-checks-containers` | `uninstall-ignores-containers-until-last-step`                                                                                             | 70                   | EC, `CONTRACT/hosts-provisioning.md`, H                                                                                                                                                                                                                                                                                                                                                                          |
| 9  | `09-container-host-address`      | `gone-container-host-cannot-be-removed` (address)                                                                                          | unknown, perhaps 400 | EC, `CONTRACT/hosts-connection.md`, `crates/farhelm-helm/CONTRACT.md`, `client/INTERNALS.md`, `environment/INTERNALS.md`, `manager/CONTRACT.md`, `provisioning/CONTRACT.md`, the app's `hosts/CONTRACT.md` and `hosts/INTERNALS.md`, H + `client`, `provisioning`, the app's `hosts`                                                                                                                             |
| 10 | `10-forget-gone-host`            | `gone-container-host-cannot-be-removed` (Forget)                                                                                           | 450                  | EC, `CONTRACT/hosts-connection.md`, `CONTRACT/hosts-provisioning.md`, `CONTRACT/host-operation-waits.md`, `CONTRACT/environments-credentials.md`, `CONTRACT/keyboard-focus.md`, `environment/CONTRACT.md`, `environment/INTERNALS.md`, `manager/CONTRACT.md` (manifest), `manager/INTERNALS.md`, `store/CONTRACT.md`, `store/INTERNALS.md`, `credentials/CONTRACT.md`, H + `environment`, `store`, `credentials` |

## Dependencies

None. Other plans edit some of the same functions (`uninstall_plan`, `image_line`) and rules, but none changes what
these fixes rely on. Whichever lands second rebases text.

Six queued plans edit rules that PR 10 also edits. They share only rule text with it, so neither side waits:

- `deletes-spare-what-you-use`: R-HMJBJ. It changes which Tensorlake snapshots a deletion keeps.
- `trust-stays-with-its-machine`: R-7D4YH. It adds saving folder trust to the list of writes at full sync.
- `removed-credentials-stay-removed`: R-42X20. It adds the removal of leftover copies and a one-time check at each
  container's next connection. A forgotten container has no such connection, so the gap stated here stays true.
- `always-ask-before-hidden-loss`: R-4PAGG (heading included) and R-YNKQ8. It adds deleting a saved credential.
- `replaced-key-keeps-sandboxes`: R-HMJBJ, R-SQ5AE, R-4PAGG and R-YNKQ8. It adds forgetting what no saved Tensorlake key
  can confirm.
- `warn-sessions-end-at-logout`: R-A7P8K. It adds turning lingering on.

For these seven rules (R-HMJBJ, R-7D4YH, R-42X20, R-4PAGG, R-YNKQ8, R-SQ5AE, R-A7P8K), start from the text then on main
and add only this plan's change, also where "Must change" gives a summary whole. If another plan has landed, keep its
wording. If it has not, do not add its wording. The approved texts include the wording of the first four plans, and not
that of the last two. Leaving the first four's wording out until their plans land changes nothing about Forget.

`replaced-key-keeps-sandboxes` also says in R-GYPW2 that a refused host removal which offers to forget the entry is
replaced by that question. It means a Tensorlake sandbox, as its R-TRBNN text says (R-ZSN74). Here the Remove question
stays open under **Forget this host**. If that sentence is on main and still says "a refused host removal", PR 10
narrows it in summary and detail to "a refused sandbox removal that offers to forget the entry (R-ZSN74)".

The closest call among the other triage plans is `recipes-and-containers-settings`, whose
`recipe-line-hides-running-preparation` changes the order of texts on the same host line as PRs 4 and 5. The outcome
`trailing-r-jc44e-omits-uninstall-and-ssh-202-handoffs.md` edits the same sentence of R-JC44E as PR 9; the second to
land merges the two lists.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/containers-leave-nothing-behind`: after claiming the plan, find its directory with
`cargo xtask records path plan/containers-leave-nothing-behind`, then invoke the `agent-resumeable` skill with that
file's absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/containers-leave-nothing-behind/<nn>-<short-name>`.
Never mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by
stacking a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-containers-leave-nothing-behind-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-CWJ7Q, R-EC0HD: a host refused for new containers stays usable for existing ones, and the reason is shown.
- R-31EF2, R-4H1R8, R-A4AXM: a container host is identified by machine and account; the check catches a moved address
  and is no defense against a hostile machine.
- R-A7PQ3, R-DZNEH: a check made on another connection is not kept, and the new-address check uses the host's Tailscale
  setting.
- R-M94MJ, R-PZCF1, R-3RFY3: identity is proved by the nonce digests; without the proof an answer counts as no answer.
- R-5AQEC, R-67PGC, R-96JHS, R-96VWX: container, image and leftover commands stay bound to the stored claim.
- R-8HYVR, R-S51VJ: an unverified machine leaves status unanswered; containers without a record keep the older check.
- R-FXS85, R-14XRN, R-JG8M4: unconfirmed tags are kept, image removal is never forced, and a failed rebuild keeps the
  previous images.
- R-Q0BDK, R-0NTQR: a shown command failure is masked and bounded.
- R-CNX5B, R-0YRVA, R-W34RE, R-8T4SM, R-99W16, R-TPV1Z: an edited recipe is neither stale nor blocked, and changes take
  effect with the next build.
- R-Y8CT1, R-R00XY, R-WVPRC, R-5MTN3: refusal, failure, freshness and the changed fact stay separate and typed.
- R-7Y32C, R-S3PE0, R-JGP9G, R-2D97P: a host line shows any reason it is unavailable; which lines appear, when Rebuild
  is disabled and what the launcher note says about readiness stay as they are.
- R-27AG8, R-ESEV3, R-MJRF6, R-0H0EZ, R-JPHQX, R-9Z36J, R-EQYJ5: start wording, launch on a stopped container, paused
  containers, and Stopped as its own state and attention row.
- R-A4G88, R-7K26T, R-VQZWW: only a busy host carries the "waiting can clear it" marker, and it records no outcome.
- R-DBW0W, R-9W3V3, R-TXBF3, R-G7968, R-7NVTN: leftovers are deleted only by explicit action, never at start.
- R-S1AE1, R-HH78C: failed cleanup stays visible for retry everywhere except on a forgotten host.
- R-3ZEX9, R-HGJ51, R-P5MAK, R-790N1, R-JB59X, R-SJSYW, R-D9RM5, R-C8FF5: Uninstall's other checks, plan and retry stay.
- R-F39XV, R-V1P6N, R-AJH9F, R-WWEPC: other registration edits may wait or answer busy; Forget takes no planning slot.
- R-BN33Z, R-NS3AP: host-dependent replies stay bounded, inside the reply watchdog.
- R-V0EFW, R-REZPK, R-K0SBY, R-9ZQ3Y, R-AXJCJ, R-1664T, R-AMC9A, R-1V053: SSH questions are shown in the app and take
  focus only while the user waits on them; no step needs a terminal.
- R-MQHGT, R-B4PFN, R-XERNH, R-NNKM3, R-9RGY3, R-7G71N: a sign-in question starts only from a reply that arrived, and
  attempts are shared only for the same entry and route.
- R-R1GH5, R-Q9DND: a late answer belongs to the entry it started from; hiding Hosts neither hides nor stops a Forget.
- R-FQ3VN: a new address on a Tailscale host is still checked against the keys Tailscale advertises.
- R-X2H20: an address that looks like an SSH option is refused before any check.
- R-569FE: a container host's address never moves without the machine and account check.
- R-S4PS3: a hostile host may waste time but never corrupts the helm's records.
- R-Q11V7, R-XJC7V, R-X654M, R-9TEP1: the check never offers Farhelm's Tensorlake key and is no new kind of connection.
- R-YJA56: the old address's shared SSH connections are released after the commit.
- R-Z06T2, R-ZHCRA, R-M7A94, R-YYFAZ: cached sessions, seen marks, pins and groups go with a removed host; an address
  change keeps seen marks and pins.
- R-9WKD8, R-PKYN7, R-05VEM, R-D2FPQ: a removed host leaves no seal record or localhost tunnel.
- R-3YMM2, R-3PHWN: the Forget question shows exact container names, and recipes by name.
- R-SBZ3E: a refused Forget confirmation changes nothing and opens no new question. Remove's refusal is not a consent
  refusal, so the Forget offer after it is allowed.
- R-45V35, R-E05H7: the Forget question pins its header and answers, and its body names the host's full destination.
- R-XJVWX, R-GE1TY, R-GN80N, R-KX694, R-1DB87, R-D1FSJ, R-RRYM6: the address change's question also shows on the host's
  attention row, with its usual cues.
- R-G9KB0, R-QDXYX, R-KB711: only the address shown when Save was pressed is ever saved.
- R-H7FQC, R-KNKQM, R-4V6T5, R-VDHBP, R-J6JCW, R-S63TE: a confirmed address reconnects at once, keeps its name checks
  and marks, and a failed reconnect does not undo it.
- R-P7V2W: a recipe job's first write stays bound to the claim, which stops late work after a Forget.
- R-25TBR, R-B42MP: adoption and twin refusals still release only unused claims.
- R-ZC715, R-VZZNA: the removal code shared with agents keeps its checks and gains no Forget.
- R-97TAW, R-FECK4, R-MBRDM, R-2SENP: the helm owns an accepted Forget, and "accepted" is never shown as success.
- R-NNKM3, R-8R68W, R-VCJH0: sign-ins shared with updates behave as today.
- R-8E8F5: a successful uninstall still removes the host.
- R-JB20V, R-TK8NV: work goes on while Hosts is closed, and Hosts never opens by itself.
- R-1QVQG, R-R9RPJ, R-2CZJV, R-XNR62, R-52Y2H, R-KT45S: lists, terminals, the Stopped row, credential references and
  distrust of host replies stay as they are.
- R-KZRQX: the unconfirmed-save error still makes a recipe's Delete offer **Delete anyway**.
- R-8HR8Y: Farhelm's label makes an image Farhelm's.
- R-DJ6DB, R-CC2S1: a container host's reboot is followed by the automatic start; import works once Forget has removed
  what blocked it.
- R-PD32Z, R-EKE6Y: reading the leftovers schedules no check.
- R-K8WN2, R-DK175, R-2805S, R-KR9GC, R-W4PPP: empty clicks, focus return, closing and keyboard use in the question.
- R-CQFT2, R-CZ971, R-76Y51: credential references stay true, and a leaked credential is revoked with the vendor.
- R-6DKB4, R-R70J7, R-H3RQE: the check uses the user's SSH access, and SSH's error text stays out of agent replies.
- R-MSEN9, R-2SRFP, R-HXPNJ, R-Y3802, R-YPTV5, R-NYP2Z: a confirmation covers only what it showed; no switch skips
  Forget, and it adds no preference.
- R-V4P1S, R-8E0C9, R-DJG9G, R-35JH4: a late question opens only if the user has not moved on, on its harmless answer.
- R-CYFE7, R-45WFZ, R-BW9DK, R-GYPW2, R-TRBNN, R-X70QV, R-VMEW7: a question acts on its frozen content and shows a
  refusal inside.
- R-A06TZ, R-R6TZG: long lists scroll by keyboard, and consent and status text reach assistive technology.
- R-WNTDZ, R-RBT5F, R-DBKX9, R-9XYC5: a refused address change keeps the typed text, and a launch in flight refuses it,
  the repeated save included.
- R-GF2M4, R-KJ5VF: nothing an agent starts opens Forget, and every Remove control leads to it.
- R-07RYQ, R-RAYAX, R-BN9KY, R-4NHYT: names and reasons are untrusted text, and the app branches on types, not words.
- R-0762X, R-V608W, R-XTSRJ, R-818J3: Forget counts as a change of the host registry.
- R-0GZCQ: every failure shows a concrete, actionable error.
- R-5P8XB, R-W79B6, R-7J8AC: a gone host's sessions go by removing the host, and nothing else is lost.
- R-ZXC3S, R-4H358, R-N4JZD, R-H5QRN: an agent's host removal keeps its refusals.
- R-T9NMW, R-JM5AR, R-KNJ10, R-NEN0F, R-JWFRY, R-NQMYN: an address change keeps the host's settings and never merges
  hosts.
- R-CGHWG, R-CXHEN, R-25N6W: deleting a container host never silently deletes rows, and late recipe work restores none.
- R-VW8VG, R-74XK6, R-GNCXH, R-C17C9, R-DRTZS, R-3FF5Q: commit first, then teardown by ID; empty groups go; lock order;
  a feed update for every pushed change.
- R-EGJ9Q, R-YYTZ3, R-G6YCY: recipe cleanup and deletion wait for or cancel active work and keep ownership records.
- R-S6GA7, R-CWTPV: accepted work outlives its client.
- R-48XTJ, R-H9ZJQ, R-0GR9Q, R-C2J4H: no provider comparison in shared code; UI wording in the one module.
- R-CZJE4, R-AHFM9: one host's failure does not disrupt the others; nothing remote runs under a lock they need.
- R-T9M0P: the helm's HTTP API has one client, which is why reply shapes may change.
- R-17MA0, R-YYTPX, R-FECK4: the two Forget requests use the unordered lane; everything else keeps its lane.
- R-Q7XMP, R-G3SZD, R-W88EW, R-32GA6, R-SC3MG: where SSH cannot ask, the address change's refusal names the
  state-directory constraint; giving up the sign-in kills SSH first; the old address's Tailscale files are cleared as
  today.
- R-P734W: removing or forgetting a host does not wait for discovery or a place check that holds its SSH route lock.
- R-FMHRZ: the local row is never removed or retargeted, so Forget and its store entry refuse it.
- R-KHSX4, R-GR406: failed recipe cleanup keeps its records and names every provider with resources left.
- R-QS05Z, R-5PPA5: the seal finisher destroys a host at most once at a time; Forget holds the same lock and leaves it
  nothing to retry.
- R-448M9, R-PPPBX, R-TPNGF: the router already owns an accepted route's work, so no second whole-handler task is added.
  Only work that outlives a bounded reply gets its own task.
- R-7H8GC: the pending sign-in attempt carries the outcome of an address change that answers 202.
- R-JKZVP: Stopped still reads as not running after its waiting flag is gone.
- R-88QNM: a failed place check never creates an empty build record. If PR 10 also clears the build registry's failed
  checks for the place, as import does, the detail's list of what ends them names **Forget this host** (R-S6JK2).
- R-YFKMM, R-SJP4K, R-1PCRK: after an address change, container connections resolve the new route and share the
  container host's connection, which a container never closes.
- R-FNM4N: an address change ends the retained last failure.
- R-1AA63, R-9K1CK, R-RPNXY, R-FSJA7, R-1Q5TH: a late question or sign-in result moves no focus the user did not wait
  for, a held Enter answers nothing new, Escape on the Forget question closes only that question, and Tab and clicks
  stay in the top dialog.
- R-HJR7J, R-53Q3V, R-PT006, R-4S1GB, R-51X61: a refused Forget moves focus to Cancel only if the user has not moved on;
  a reset or the host's removal closes the question even mid-request; its body is built once from what it froze.
- R-T55JR: the Forget question says that agents there may still be running; nothing is stopped.
- R-SMCM7, R-F64VS, R-4DGJ9: changed confirmed rules are reconciled everywhere and recorded.

### Must change

#### Approved wording

The maintainer approved these texts as shown on 2026-12-24. Use them word for word. A summary is given whole. "Detail
adds" goes beside the detail that is there, "in place of" replaces the quoted text, and "[...]" stands for text that
stays as it is, and a whole sentence in square brackets is an instruction, not rule text. Where a rule changes in
several PRs, each PR's text is the state after that PR. The dated line in the history that the outline asks for names
this approval too. A different meaning needs the maintainer again.

- **R-APDPJ**, `CONTRACT/environments-containers.md`, PRs 1 and 10.
  - PR 1, summary: "Unused superseded Farhelm-built images are removed; recipe deletion removes owned images; user-owned
    bases stay; an image Farhelm built, or one built from it, cannot be a recipe base."
  - PR 1, detail, in place of "A user's base image is never deleted, and a checkpoint image Farhelm manages is refused
    as a recipe base.": "A user's base image is never deleted. Any image carrying Farhelm's artifact label is refused as
    a recipe base, including a user's image that inherited the label."
  - PR 10, summary: "Unused superseded Farhelm-built images are removed; recipe deletion removes owned images, except on
    a forgotten host (R-S6JK2); user-owned bases stay; an image Farhelm built, or one built from it, cannot be a recipe
    base."
  - PR 10, detail adds: "Images on a host the user forgot stay on that machine."
- **R-DNXMR**, `CONTRACT/environments-containers.md`, PRs 1 and 3.
  - PR 1, detail, in place of "**Settings → Containers** shows cached probe results per host and a refreshable
    **Containers not on this helm** list with confirmed Delete and retryable failure, following the sandbox-leftovers
    pattern.": "**Settings → Containers** shows cached probe results per host and a refreshable **Containers not on this
    helm** list with confirmed Delete and retryable failure, following the sandbox-leftovers pattern. When a container
    host cannot be listed, the error names it."
  - PR 3, summary: "Settings → Containers shows probe status per host and a refreshable **Containers not on this helm**
    list with confirmed Delete and retryable failure. The list names the container hosts it did not ask."
  - PR 3, detail adds: "It says that none were found only when it asked every container host. A host whose Podman has
    not been seen working, and that no container, recipe image or helper on record refers to, is not asked, so it is
    named."
- **R-TV9YX**, `CONTRACT/environments-containers.md`, PRs 1 and 3.
  - PR 1, summary: "The leftovers list asks every container host at once; a listing waiting over 20 seconds names the
    hosts that did not answer, and a Delete waiting that long says its host did not answer and carries on."
  - PR 1, detail, in place of "A listing or Delete that waits on a container host for more than 20 seconds says the host
    did not answer in time. Such a Delete carries on, and the list shows whether the container is gone when it is read
    again.": "A listing that waits for more than 20 seconds names the container hosts that did not answer in time. A
    Delete that waits that long says the host did not answer in time. Such a Delete carries on, and the list shows
    whether the container is gone when it is read again."
  - PR 3, summary: "The leftovers list asks at once every container host whose Podman was seen working or that a
    container, recipe image or helper on record refers to (R-DNXMR covers the rest); a listing waiting over 20 seconds
    names the hosts that did not answer, and a Delete waiting that long says its host did not answer and carries on."
  - PR 3, detail, in place of "The **Containers not on this helm** list asks every container host at once.": "The
    **Containers not on this helm** list asks at once every container host whose Podman was seen working or that a
    container, recipe image or helper on record refers to (R-DNXMR covers the rest)."
- **R-1Q83D**, `CONTRACT/environments-recipes.md`, PR 5.
  - Summary: "The recipe row warns when the base or packages changed since the build. For a Tensorlake-capable base it
    also warns when the disk is now smaller than the snapshot's. Before saving a smaller disk than the built snapshot
    needs, show both sizes and explain that new sandboxes require a compatible snapshot or a larger disk. After save,
    offer the explicit billed rebuild or retry in the recipe list. Surface the mismatch before new creation, including
    shortcuts, and check again after joining a build. For containers, each host's line and the launcher warn when the
    base or packages changed since that host's image was built (exceptions in detail), and launches keep using that
    image until a rebuild."
  - Detail adds: "A container host's warning also shows beside an old-image or failure text. In the launcher an
    unavailable host or running work takes its place. It is left out where the base cannot run in containers, and does
    not suggest a rebuild while the host is unavailable or work on the recipe is running there."
- **R-3B3G0**, `CONTRACT/environments-containers.md`, PRs 6 and 7.
  - PR 6, summary: "When a container host's Podman reports a container Stopped (reboot, external stop, OOM kill), the
    helm attempts one automatic start, whether or not Farhelm is connected on that host."
  - PR 6, detail, in place of "Whenever the helm finds a container Stopped while connected to its container host, it
    attempts one automatic start.": "When a container host's Podman reports a container Stopped, the helm attempts one
    automatic start, whether or not Farhelm is connected on that host."
  - PR 7, summary: "When a container host's Podman reports a container Stopped (reboot, external stop, OOM kill), the
    helm attempts one automatic start, whether or not Farhelm is connected on that host. A start refused because the
    host is busy does not count."
  - PR 7, detail adds: "A start refused because another operation holds the host is not that attempt; the next status
    check tries again."
- **R-JXX48**, `crates/farhelm-helm/src/environment/CONTRACT.md`, PRs 6 and 7.
  - PR 6, summary: "From Stopped, ProviderKind::on_stopped permits one automatic start for Podman, whose Stopped answer
    shows that the container host can be used, and requires manual Resume for Tensorlake. A failed start shows its
    reason and offers Resume, with no timed retry. Suspended environments never auto-resume."
  - PR 6, detail, in place of "Podman's `AutoStartOnce` allows one attempt while the container host is connected
    (R-3B3G0). [...] `waiting_for_place` means the required place host is disconnected. A provider that needs no place
    host leaves it false even when it requires manual Resume, so the GUI can offer Resume.": "Podman's `AutoStartOnce`
    allows one attempt (R-3B3G0). [The `waiting_for_place` paragraph is removed.]"
  - PR 7, summary: "From Stopped, ProviderKind::on_stopped permits one automatic start for Podman, whose Stopped answer
    shows that the container host can be used, and requires manual Resume for Tensorlake. A start refused because
    another operation holds the host is not the attempt; the next status check tries again. A failed start shows its
    reason and offers Resume, with no timed retry. Suspended environments never auto-resume."
  - PR 7, detail, in place of "Repeated observations do not retry the start.": "Repeated observations do not retry a
    start that failed. A busy refusal (R-A4G88) started nothing, so it records no failure and the next status check
    tries again."
- **R-RZVT2**, `CONTRACT/hosts-provisioning.md`, PRs 8 and 10.
  - PR 8, summary: "Removing a host from the list never touches it and stays available whatever its layout, except while
    containers or recipe images refer to it (R-S6JK2); uninstall refusals point to it, except the one for those
    containers or images, and offer Remove for host states the list already shows as broken."
  - PR 8, detail adds: "The refusal for containers or recipe images names what to clean up instead, because Remove
    refuses for the same reason. A host in a broken state gets that state's refusal, with its Remove offer, even when it
    holds containers."
  - PR 10, summary: "Removing a host from the list never touches it and stays available whatever its layout, except
    while containers or recipe images refer to it (R-S6JK2); uninstall refusals point to it, except the one for those
    containers or images on a connected host, and offer Remove for host states the list already shows as broken and when
    that refusal is for a host that is not connected."
  - PR 10, detail, in place of "The refusal for containers or recipe images names what to clean up instead, because
    Remove refuses for the same reason.": "The refusal for containers or recipe images names what to clean up. For a
    host that is not connected it also offers Remove, which can lead to **Forget this host** (R-S6JK2)."
- **R-X4H7J**, `CONTRACT/hosts-provisioning.md`, PR 8.
  - Summary: "Uninstall refuses a disconnected host (offline retry: R-C8FF5), a supervisor running outside Farhelm's lib
    directory, and a lib directory that is a symbolic link (a link further up is not refused). It also refuses a host
    that containers or recipe images refer to (R-S6JK2)."
- **R-S6JK2**, `CONTRACT/environments-containers.md`, PRs 8, 9 and 10.
  - PR 8, summary: "While environment rows or recipe images or helpers reference a container host, it cannot be removed
    or retargeted and Farhelm cannot be uninstalled from it; the refusal names what to clean up."
  - PR 8, detail, in place of "A container host cannot be removed or retargeted while any environment row references it,
    including stopped environments and cleanup leftovers, or while recipe state records images or helpers there.": "A
    container host cannot be removed or retargeted, and Farhelm cannot be uninstalled from it, while any environment row
    references it, including stopped environments and cleanup leftovers, or while recipe state records images or helpers
    there. [...] Uninstall asks this when it is planned and again at confirmation, before anything on the host changes."
  - PR 9, summary: "While environment rows or recipe images or helpers reference a container host, it cannot be removed,
    Farhelm cannot be uninstalled from it and its Tailscale setting cannot change; the refusal names what to clean up.
    Its address can change only to one confirmed to reach the recorded machine and account."
  - PR 9, detail, in place of "A container host cannot be removed or retargeted, and Farhelm cannot be uninstalled from
    it, while any environment row references it, including stopped environments and cleanup leftovers, or while recipe
    state records images or helpers there.": "A container host cannot be removed, Farhelm cannot be uninstalled from it
    and its Tailscale setting cannot change, while any environment row references it, including stopped environments and
    cleanup leftovers, or while recipe state records images or helpers there. Its address can then change only to one
    confirmed to reach the recorded machine and account. [...] An address change that is not confirmed is refused with
    the reason and changes nothing. A host with no recorded machine and account cannot be confirmed, so its address
    change is refused."
  - PR 10, summary: "While environment rows or recipe images or helpers reference a container host, it cannot be
    removed, Farhelm cannot be uninstalled from it and its Tailscale setting cannot change; the refusal names what to
    clean up. Its address can change only to one confirmed to reach the recorded machine and account. When a fresh check
    gets no answer from the host, is refused the sign-in, or cannot confirm the machine and account recorded for it,
    Remove offers **Forget this host**."
  - PR 10, detail, in place of "Why: it keeps the route available for confirmed resource cleanup.": "The offer follows a
    fresh check that got no answer, was refused the sign-in or the host key, or could not confirm the recorded machine
    and account, which may mean another machine or one whose identity cannot be read. The check asks for no password, so
    a host that needs one counts as refusing the sign-in. A host with no recorded machine and account that does answer
    is not offered it. The question says which, and that the machine may still exist. It names the containers and the
    recipes with images or helpers there, starts on Cancel, and is asked even when **Remove hosts without asking** is
    on. The answer covers only what it named: Farhelm checks the host again and refuses if the list changed or the
    recorded machine answers. Forgetting contacts nothing for cleanup and drops all of Farhelm's records of the host,
    its containers and its images in one step, or none of them. An agent's host removal never offers or performs it.
    Why: it keeps the route available for confirmed resource cleanup. Forget is for a machine where that cleanup is no
    longer possible."
  - The outcome names this rule. PR 10's offer for a machine that may still be running is the answer of 2026-12-24
    above.
- **R-KWVGX**, `CONTRACT/environments-containers.md`, PRs 9 and 10.
  - PR 9, detail, in place of "If the container host's SSH destination now reaches another machine or account, the
    container and its sessions stay listed; the user restores the original destination and retries.": "If the container
    host's SSH destination now reaches another machine or account, the container and its sessions stay listed; the user
    enters an address that reaches the recorded machine and account, and retries."
  - PR 10, summary: "A container's row and cached sessions are forgotten only after confirmed absence, checked on a
    connection that verifies the recorded machine and account, or by a confirmed **Forget this host** (R-S6JK2)."
- **R-H69T6**, `CONTRACT/environments-containers.md`, PR 10.
  - Summary: "Podman claims that still hold containers, images or helpers stay in place for cleanup until a confirmed
    **Forget this host** drops them (R-S6JK2)."
  - Detail, in place of "A Podman claim that still holds containers, images or helpers is never released or transferred;
    it stays in place so those resources can be cleaned up.": "A Podman claim that still holds containers, images or
    helpers is never released or transferred, except that a confirmed **Forget this host** drops it (R-S6JK2); it stays
    in place so those resources can be cleaned up."
- **R-ZXKT0**, `CONTRACT/hosts-connection.md`, PR 9.
  - Summary: "An SSH entry's destination can be corrected without touching the host's identity or sessions (not for
    Tensorlake sandboxes; a container host in use only to the same machine and account, R-S6JK2)."
  - Detail adds: "While containers, leftovers or recipe images refer to a container host, a new destination is accepted
    only once it is confirmed to reach the recorded machine and account (R-S6JK2)."
- **R-G12EN**, `CONTRACT/hosts-connection.md`, PR 9.
  - Summary: "A host that still owns Podman resources has its SSH route protected from edits, except an address change
    confirmed to reach the same machine and account (R-S6JK2)."
  - Detail adds: "The Tailscale setting stays protected."
- **R-NJ35R**, `CONTRACT/hosts-connection.md`, PR 10.
  - Summary: "Removing a host from the registry merely forgets it, leaving its supervisor and sessions untouched;
    removing an environment host destroys its resource instead, except containers dropped by forgetting their container
    host (R-S6JK2)."
  - Detail adds: "Forgetting a container host removes its containers' entries without destroying anything on the machine
    (R-S6JK2). Adding the host again does not bring those sessions back; its containers can then only be deleted, from
    Settings → Containers."
- **R-MXNY1**, `CONTRACT/hosts-connection.md`, PR 10.
  - Detail, in place of "Exceptions: agent host edits and removals (R-N4JZD), a Tailscale host's Uninstall (R-HG9BC),
    and an ordinary SSH host's credential choices and outbound tunnels. Saving either checks the identity the user saw,
    and adopting a new identity resets both (R-NQMYN).": "Exceptions: agent host edits and removals (R-N4JZD), a
    Tailscale host's Uninstall (R-HG9BC), and an ordinary SSH host's credential choices and outbound tunnels. Saving
    either checks the identity the user saw, and adopting a new identity resets both (R-NQMYN). Forgetting a container
    host checks the recorded machine and account again at confirmation (R-S6JK2)."
- **R-X5NMP**, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 9.
  - Summary: "The GUI matches a setup attempt to its host or Add draft and repeats the same request once after a
    successful socket check: planning, or a container host's address change (R-S6JK2). The result grants no authority to
    provision or to change the address."
  - Detail, in place of "The GUI matches the setup attempt to the initiating host or Add draft and repeats the same
    planning request once the helm publishes a successful socket check. The result stays in memory for a short time and
    grants no authority to provision.": "The GUI matches the setup attempt to the initiating host or Add draft and
    repeats the same request, planning or a container host's address change (R-S6JK2), once the helm publishes a
    successful socket check. The result stays in memory for a short time and grants no authority to provision or to
    change the address. A repeated address change goes through every check again, the machine and account included."
  - The heading becomes "The GUI repeats the request once after sign-in".
- **R-RKE1Q**, `CONTRACT/hosts-connection.md`, PR 9.
  - Summary: "Remove works while a registered SSH host's Setup, Update, Uninstall or address-change check waits for a
    sign-in answer; removing closes the question and ends the check."
- **R-17698**, `CONTRACT/hosts-connection.md`, PR 9.
  - Summary: "Setup, Update and Uninstall can ask for the setup connection through the attention row; a container host's
    address change (R-S6JK2) asks there and under its Destination field, naming the new address; an expired setup
    connection can need another sign-in after confirming."
  - Detail adds: "Cancelling or failing the address change's sign-in saves nothing, keeps the typed address and leaves
    the host's current connection as it was."
- **R-48RSY**, `CONTRACT/hosts-connection.md`, PR 9.
  - Detail, in place of "a field whose save is out stays open until the save settles, and if the save is refused it
    stays open with what was typed and the refusal until the user corrects it on Connection.": "a field whose save is
    out stays open until the save settles, and if the save is refused it stays open with what was typed and the refusal
    until the user corrects it on Connection. A Destination field waiting for its sign-in question (R-17698) stays open
    too."
- **R-VJ0D4**, `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`, PR 9.
  - Detail, in place of "the folder's save out, and a Destination or Alias save out, hold them the same way.": "the
    folder's save out, and a Destination or Alias save out, hold them the same way. A Destination save that waits for
    its SSH sign-in is unsaved, not a save that is out: a close asks as for any typed address. Discarding, cancelling
    the field or editing the address ends the sign-in, so only the address the sign-in was for is ever saved. If the
    sign-in succeeds while the close question is open, the repeated save waits for the answer: Keep editing sends it,
    and Discard drops it."
- **R-9AFPY**, `CONTRACT/hosts-connection.md`, PR 9.
  - Detail, in place of "This applies to interactive SSH sign-in for both host connections and setup preflights (Add
    host, Setup, Update, and Uninstall); post-question SSH error text stays in local GUI display (and Copy where
    offered) only, never in logs, persistent state, or agent replies.": "This applies to interactive SSH sign-in for
    host connections, setup preflights (Add host, Setup, Update, and Uninstall) and a container host's address change
    (R-S6JK2); post-question SSH error text stays in local GUI display (and Copy where offered) only, never in logs,
    persistent state, or agent replies."
  - The maintainer extended the approval of 2026-12-19 to this sign-in on 2026-12-24.
- **R-9242Z**, `crates/farhelm-helm/src/client/INTERNALS.md`, PR 9.
  - Summary: "For a failed interactive SSH sign-in (host connections, Add host, Setup, Update, or Uninstall preflights,
    and a container host's address change (R-S6JK2)), show interactive SSH's error text and exit status in the local GUI
    (and Copy where offered) even after the first question. Use the same bounds and escaping as for other SSH errors.
    Keep post-question output out of logs (including automatic-update failure logs), persistent state, and agent
    replies."
  - The first paragraph of the detail repeats the summary today and gets the same new text.
  - The maintainer extended the approval of 2026-12-19 to this sign-in on 2026-12-24.
- **R-09A25**, `CONTRACT/host-operation-waits.md`, PR 10.
  - Summary: "Removing a host responds promptly whatever that host is doing, if only to refuse because it is busy.
    **Forget this host** (R-S6JK2) refuses a busy host as promptly, but otherwise first checks the machine, within the
    host reply bound."
  - Detail adds: "Remove's own refusal never waits for that check, which is a separate request."
- **R-N7GHQ**, `CONTRACT/host-operation-waits.md`, PR 10.
  - Summary: "Terminals, session status and the list, other hosts and host removal (R-R9RPJ, R-1QVQG, R-AHFM9, R-09A25)
    never wait on session-management operations, a host install or update, or other slow work (exceptions: R-NX4XQ, the
    machine check before **Forget this host** in R-09A25, and the fleet-wide provisioning concurrency limits in
    R-WWEPC)."
- **R-HMJBJ**, `crates/farhelm-helm/src/environment/CONTRACT.md`, PR 10.
  - Summary: "Destruction returns provider-confirmed cleanup evidence before the store forgets a resource row; a missing
    resource counts as destroyed. Forgetting a gone container host (R-S6JK2) is not destruction and claims no such
    evidence."
  - Detail, in place of "Beyond R-KWVGX (a container's row and cached sessions are forgotten only after confirmed
    absence): the evidence is the row-specific `Destroyed` proof the provider returns, and Tensorlake destruction also
    removes the sandbox's snapshots, except any that a recipe uses as its base (R-ZSN74).": "Beyond R-KWVGX: the
    evidence is the row-specific `Destroyed` proof the provider returns, and Tensorlake destruction also removes the
    sandbox's snapshots, except any that a recipe uses as its base (R-ZSN74)."
  - The outcome names this rule. The exception for a recipe's base snapshot is `deletes-spare-what-you-use`'s; leave it
    out while that plan has not landed ("Dependencies"). Keep what `replaced-key-keeps-sandboxes` has added.
- **R-SQ5AE**, `crates/farhelm-helm/src/store/INTERNALS.md`, PR 10.
  - Summary: "The store forgets a Tensorlake or Podman environment host row only when handed an `environment::Destroyed`
    proof for that row, or in the transaction that forgets a gone container host with everything recorded there
    (R-S6JK2), and refuses to retarget such a row."
  - Detail adds: "That transaction is a separate function and builds no proof."
  - If `replaced-key-keeps-sandboxes` has landed, keep its clause: "...proof for that row or the user's choice to forget
    a Tensorlake sandbox that no saved key can confirm (R-ZSN74), or in the transaction that forgets..."
- **R-5TAAM**, `crates/farhelm-helm/src/environment/INTERNALS.md`, PR 10.
  - Summary: "Recipe deletion cleans owned images at every place it still records before forgetting their records;
    forgetting a gone host has already dropped that place's."
- **R-7D4YH**, `crates/farhelm-helm/src/store/CONTRACT.md`, PR 10.
  - Detail, in place of "The writes are host removal, identity adoption, every save of an ordinary SSH host's credential
    choices or outbound tunnels (`save_host_tunnels`, including clearing them), all five host permission setters (host
    commands, managing sessions on the agent's own host, YOLO and both browser-link permissions), preference patches
    that set or clear tunnel consent, saving an agent's hook-setup consent (`set_agent_hook_setup`) or its automatic
    folder trust (`set_agent_trust`), the transaction that replaces the configuration from a bundle
    (`apply_config_bundle`, which can revoke every SSH host's grants and outbound tunnels, every credential and tunnel
    consent at once, R-YQD2C), and, though it revokes no trust, recording an environment seal
    (`remember_environment_seal`).": "The writes are host removal, forgetting a gone container host with everything
    recorded there (R-S6JK2), identity adoption, every save of an ordinary SSH host's credential choices or outbound
    tunnels (`save_host_tunnels`, including clearing them), all five host permission setters (host commands, managing
    sessions on the agent's own host, YOLO and both browser-link permissions), preference patches that set or clear
    tunnel consent, saving an agent's hook-setup consent (`set_agent_hook_setup`) or its automatic folder trust
    (`set_agent_trust`), the transaction that replaces the configuration from a bundle (`apply_config_bundle`, which can
    revoke every SSH host's grants and outbound tunnels, every credential and tunnel consent at once, R-YQD2C), and,
    though it revokes no trust, recording an environment seal (`remember_environment_seal`)."
  - The words on automatic folder trust (`set_agent_trust`) are `trust-stays-with-its-machine`'s; leave them out while
    that plan has not landed ("Dependencies").
- **New rule**, `crates/farhelm-helm/src/environment/INTERNALS.md`, "Podman places and claims", PR 10. The ID is minted
  at execution.
  - Summary: "Forgetting a gone container host takes host removal's locks for the host and each of its containers, and
    the place-claim publication lock, in R-DRTZS's order and without waiting for a provisioning lock. It checks the
    machine again before it takes the locks other hosts share, so a machine that does not answer holds up no other host.
    One full-sync transaction rechecks what the user was shown before it deletes anything."
  - Detail: "It refuses while a recipe job runs at that place. The transaction deletes the container rows, the place's
    entry in every recipe's state, the claim and the host row, and retires emptied groups (R-C17C9). It refuses if the
    containers, the recipes or the claim differ from those shown. Teardown is all of host removal's, for each deleted ID
    (R-74XK6, R-GNCXH), including closing its localhost tunnels and forgetting its seal record (R-9WKD8). Tailscale
    routes are retired last, after the shared locks are released, as R-DRTZS does."
- **R-42X20**, `CONTRACT/environments-credentials.md`, PR 10.
  - Summary: "Removing a credential from Farhelm is best effort: clearing it in a connected ordinary SSH host's settings
    pushes the removal within 20 s, while recipe edits and disconnected hosts reconcile Farhelm-managed credential files
    at their next connection. Removal includes copies an interrupted delivery left; after the update that added this,
    each sandbox and container is checked once. Containers dropped by **Forget this host** (R-S6JK2) keep theirs, and
    may never be reconciled (accepted)."
  - Detail adds: "Forgetting a container host (R-S6JK2) sends nothing to it. Its containers keep the credentials Farhelm
    delivered, and agents still running there keep using them until the container is deleted on that machine or the
    credentials are revoked with the vendor. If the machine may be in someone else's hands, revoke them (R-76Y51)."
  - The sentence on leftover copies and the one check is `removed-credentials-stay-removed`'s; leave it out while that
    plan has not landed ("Dependencies"). The accepted gap is the answer of 2026-12-24 above.
- **R-S8F1D**, `crates/farhelm-helm/src/credentials/CONTRACT.md`, PR 10.
  - Summary: "An ordinary SSH host Farhelm no longer reaches (removed; uninstalled, which keeps the data directory; or
    the old machine after the host's entry adopts another machine's identity) keeps the credential files Farhelm
    delivered in its supervisor's state directory until a helm connects that supervisor again and reconciles them
    (accepted). Containers dropped by **Forget this host** (R-S6JK2) keep theirs too, and no helm may ever reconcile
    them (accepted)."
  - Detail adds: "Forgetting a container host sends nothing to it, so its containers keep the credentials delivered to
    them. A user who does not trust whoever holds that machine revokes them with the vendor."
  - The accepted gap is the answer of 2026-12-24 above.
- **R-4PAGG**, `CONTRACT/keyboard-focus.md`, PR 10.
  - Heading: "Unexpected risk, disposable host or credential deletion, configuration import and Forget this host start
    on Cancel"
  - Summary: "Prompts that warn of an unexpected risk, and confirmations that irreversibly delete a disposable sandbox
    or container host or a saved credential, replace the active configuration through an import, or forget a container
    host with everything Farhelm tracks on it (**Forget this host**, R-S6JK2), start on Cancel."
  - Detail adds: "**Forget this host** starts on Cancel too: the machine may only be switched off (R-S6JK2)."
  - The words on a saved credential, in the heading too, are `always-ask-before-hidden-loss`'s; leave them out while
    that plan has not landed ("Dependencies").
- **R-YNKQ8**, `CONTRACT/keyboard-focus.md`, PR 10.
  - Summary: "The confirmations for session Stop, Delete, Replace and Restart, tab close, ordinary host removal and
    permanent trash deletion start on the confirming button, or on Cancel when it is disabled; host setup, uninstalling
    Farhelm from a host and creating a sandbox in Add host start on Cancel (R-DJG9G), as does deleting a disposable
    sandbox or container host or a saved credential, replacing the configuration through an import, or **Forget this
    host** (R-4PAGG)."
  - The words on a saved credential are `always-ask-before-hidden-loss`'s; leave them out while that plan has not landed
    ("Dependencies").

#### Routine changes

These follow from the outcome each PR carries and need no approval. Quoted current text is the part that changes.

- **R-ABRRK**, `crates/farhelm-helm/src/environment/INTERNALS.md`, PR 3.
  - Current: "Leftovers are found by Podman's label-filtered listing at usable cached places and at every place an
    environment row references."
  - Proposed: "Leftovers are found by Podman's label-filtered listing at usable cached places and at every place an
    environment row or a recipe's recorded images or helpers refer to; the reply names every other container host."
- **R-NKEZ1**, `crates/farhelm-proto/CONTRACT.md`, PR 5.
  - Current summary: "the snapshot view records the base and packages actually built so staleness compares both."
  - Summary adds: "a container place carries a typed fact that its image's base or packages differ from the recipe's,
    set only while the recipe's base can run in containers." Detail adds: "The container fact compares the recipe with
    what the host's image recorded when it was built; package order alone is no difference."
- **R-SKZ9H**, `crates/farhelm-helm/src/manager/CONTRACT.md`, PR 6.
  - Current detail: "In that state `ProviderKind::on_stopped` decides whether to attempt a start automatically. Only
    place availability determines `waiting_for_place` (R-JXX48)."
  - Proposed: "In that state `ProviderKind::on_stopped` decides whether to attempt a start automatically (R-JXX48)."
- **R-MBSGY**, `crates/farhelm-helm/src/manager/CONTRACT.md`, PR 9.
  - Current detail: "it waits for any setup or update running on that host (the host-operation-waits part) and lands
    when the run ends".
  - That bullet adds: "a container host that containers or recipe images refer to answers busy instead of waiting,
    because its new address must first be confirmed (R-S6JK2); if the reply still runs out of time after that check, it
    says that the hosts list will show whether the address changed, and a late refusal is logged".
- **R-V13MW**, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 9.
  - Current summary: "Add's discovery, setup planning and manual Update or Uninstall planning can answer with a pending
    attempt (HTTP 202)."
  - Proposed: "Add's discovery, setup planning, manual Update or Uninstall planning and a container host's address
    change (R-S6JK2) can answer with a pending attempt (HTTP 202)." The detail's list gains the same case.
- **R-RF83A**, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 9.
  - Current summary: "Closing Add before a question appears cancels its setup check by attempt id; removing a host
    cancels its detached setup, Update and Uninstall checks after the row deletion commits."
  - Proposed: "Closing Add before a question appears cancels its setup check by attempt id, and so does giving up a
    container host's address change (R-S6JK2) while its sign-in waits; removing a host cancels its detached setup,
    Update, Uninstall and address-change checks after the row deletion commits."
  - Heading: "Closing Add, giving up an address change or removing a host cancels its checks". In the detail, "Both
    paths drop" becomes "All three paths drop".
- **R-D7K2G**, `crates/gui/farhelm-gui/src/hosts/CONTRACT.md`, PR 9.
  - Current detail: "The form is shared by the attention popover and Add host"
  - Proposed: "The form is shared by the attention popover, Add host and the address field in Host settings".
- **R-JC44E**, `crates/farhelm-helm/CONTRACT.md`, PR 9.
  - Current summary: "Only provisioning, host update, recipe builds, environment session creates and Podman probe
    refreshes use the accepted form"
  - Summary adds after "Podman probe refreshes": ", and a container host's address change that needs a sign-in
    (R-V13MW),". Detail adds: "That address change answers 202 only to hand over the pending sign-in; nothing has been
    saved, and the repeated request gets a bounded reply."
- **R-PPSYS**, `crates/farhelm-helm/src/environment/INTERNALS.md`, PR 9.
  - Current summary ends: "so restoring the destination recovers." Current detail: "the container stays listed and the
    user restores the original destination and retries"
  - Summary's ending: "so a destination that reaches the recorded machine again recovers." Detail: "Beyond R-KWVGX: the
    lookups covered are those for an existing container or recipe artifact."
- **R-A7P8K**, `crates/farhelm-helm/src/environment/CONTRACT.md`, PR 10.
  - Current summary: "Settings → Containers' leftover listing and Delete, and removing a host whose removal deletes its
    machine, answer within the host reply bound; late outcomes show in the next list read or the hosts list (in
    detail)."
  - Proposed: "Settings → Containers' leftover listing and Delete, removing a host whose removal deletes its machine,
    and forgetting a gone container host with the check that offers it, answer within the host reply bound; late
    outcomes show in the next list read or the hosts list (in detail)." Detail adds: "Forgetting a container host
    (R-S6JK2) replies the same way: the host and its containers leave the hosts list once it finishes, or stay listed
    with the reason only in the helm's log if it fails late. The check that offers it changes nothing, so the user
    chooses Remove again." Keep what `warn-sessions-end-at-logout` has added about turning lingering on.
- **R-E8182**, `crates/farhelm-helm/src/manager/INTERNALS.md`, PR 10. Detail adds: "Forgetting a gone container host
  (R-S6JK2) deletes no machine, so it holds nothing first either: it stops the actors of the host and its containers by
  the committed IDs."
- **`enforced_by` lines** follow the tests: R-3B3G0 and R-JXX48 (PRs 6 and 7), R-S6JK2, R-CGHWG and R-67PGC (PR 9),
  R-V608W (PR 10, if Forget is its own kind of work and its test is renamed), and each changed rule gains the new test
  that proves it.

### Concerns

Root triggers:

- R-3BX7G (messages between helm and supervisor): no. Only replies from the helm to its own app change.
- R-6D400 (terminal and agent host wire): no. Nothing there is touched.
- R-RDJKN (release site and web): no. Nothing is fetched or published differently.
- R-ZM4W8 (persisted state): yes. No format changes, but Forget deletes host rows, recipe entries and claims, and PR 9
  lets a claim outlive an address change. Read the helm store's CONTRACT and parts `durability-and-upgrades` and
  `settings-and-preferences`.
- R-QMPWJ (running sessions): no. Forgotten sessions keep running if their machine does, and no launch record changes.
- R-C5698 (installer and updater layout): no. PR 8 refuses an uninstall earlier and changes no file the installer writes
  or uninstall reads.

Path-independent checklist:

- Does an older or newer component see the change? No. The app and the helm that serves it are the same build.
- Does it change what survives a restart, or reach a running session? Yes. Forget permanently removes records, and
  stopped containers start in more cases. Neither changes a stored format.
- Does it touch the installer, updater, Mac bundle or release site? No.
- Does it change the command line? No flag or command changes. An agent that addresses a session in a stopped container
  may read a different refusal sentence after PR 6.
- Does it change an outbound connection, credential flow, trust decision or destructive action? Yes. PR 9 contacts a new
  address and trusts it after the machine and account check. PR 10 adds a confirmed way to drop records without
  confirmed cleanup, and leaves delivered credentials behind. PR 9 shows SSH's error text in one more place. PR 6 starts
  containers in more cases. Read `CONTRACT/security.md`, `CONTRACT/destructive-consent.md`,
  `CONTRACT/environments-containers.md` and `crates/farhelm-helm/src/credentials/CONTRACT.md`.
- Does it branch per agent or provider? Yes, in existing homes only: `on_stopped`, the Podman provider,
  `RecipePlaceDetails` and `environment_ui.rs`. No new comparison in shared code.

## Release note

No release note needed.
