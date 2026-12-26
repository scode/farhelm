# Follow-ups after making container cleanup leave nothing behind

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of containers-leave-nothing-behind
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes cleaned up container host management so dead or moved container hosts no longer get stuck in Farhelm: you
can now forget a dead container host, edit a container host's address (including signing in over SSH while Farhelm
verifies it is the same machine), have Uninstall refuse when containers or recipe images still live on that host, have
stopped containers that should be running start automatically over Podman without waiting for the host's Farhelm service
to connect, and get clearer errors when a new container fails to start. Seven follow-up questions came out of reviewing
these changes:

1. **Stopping automatic startup on a container whose deletion failed after stopping it:** Deleting the last session in a
   container automatically marks that container for deletion and removes it; if Podman stops the container and then
   fails to remove it, Hosts shows the container as failing to delete with a Retry button. Because stopped containers
   that are meant to be running now start automatically as soon as a background Podman check sees them stopped—without
   checking whether the container is marked for deletion—the next status check can start that container right back up
   and make Retry answer that it is busy. Should Farhelm leave this as it is, skip automatic startup whenever a
   container is marked for deletion (including after a failed deletion or a Farhelm restart), or stop checking on and
   reconnecting to that container in the background altogether once deletion begins?
2. **Dropping misleading "use Resume" advice when a new container exits immediately:** When a newly launched container
   fails because its own startup program exits right away without Podman reporting an error, Farhelm says the container
   exited and advises you to use Resume if it was stopped or paused—then immediately deletes the failed container,
   leaving nothing to resume. Should Farhelm leave the error wording as it is, or drop the "use Resume" advice when
   launching a new container fails and report only the container's state?
3. **Contradictory recipe host status line after an interrupted build:** Building a container recipe on a host runs in
   two stages: building the software image, then finishing its setup (preparation, such as installing tools inside the
   image). If Farhelm stops or restarts during that second stage, the software image already exists even though setup
   never finished, yet the host's status line under the recipe shows "Not built; builds on first launch" alongside a
   build timestamp—and editing the recipe adds "Changed since this image was built; rebuild to apply", contradicting
   "Not built" on the same line. Should Farhelm leave this wording as it is, or fix the status line so an interrupted
   build reports incomplete preparation instead of "Not built"?
4. **Blocking new container launches or recipe builds while Uninstall is running:** Uninstall checks for containers and
   recipe images before previewing the uninstall and again when you confirm, refusing before changing anything on the
   server. However, if a new container or recipe build starts in the brief window while Uninstall is already removing
   Farhelm from that server, Uninstall finishes removing Farhelm and then refuses to drop the host from your Hosts list
   until that container or recipe image is cleaned up. Should Farhelm leave this brief timing window as an accepted gap
   (matching the existing gap for ordinary sessions started during Uninstall), or refuse new containers and recipe
   builds on that host while Uninstall is running?
5. **Menu clicks silently ignored on unrelated background updates:** To keep you from accidentally confirming an action
   that changed right under your pointer, Farhelm ignores a click in host menus, host action prompts, session menus, and
   the buttons at the top of an open session if the host or session changed after the menu or prompt opened. Today that
   check compares everything Farhelm knows about the host or session, including background details the control does not
   show (such as an unreachable host's connection-attempt count). As a result, clicking Remove or Re-run setup in a
   host's menu—or Stop, Replace, Delete, or Clone in a session's menu—can silently do nothing and leave the menu open
   until you click again (automated tests hit this 6 times in 195 runs on Remove and Re-run and only added a retry to
   the test). Should Farhelm keep comparing everything known about the host or session, or narrow the check so unrelated
   background updates do not drop clicks?
6. **Verifying the new and changed container-host flows against a real remote container host:** None of the new or
   changed container-host flows—Forget this host, changing a container host's address with SSH sign-in, Uninstall
   refusal, automatically starting a stopped container while its host's Farhelm service is disconnected, and failed
   container starts—was tested against a real remote container host; they ran only against simulated Podman and SSH
   replies, while the existing real-Podman test covers only ordinary local container use. Should Farhelm rely on those
   simulated tests and the local real-Podman test, run a focused manual verification pass against a real remote
   container host before the next release, or build automated end-to-end tests against a real remote machine for these
   flows?
7. **Anything else needed after these container-host changes:** Considering everything in these container-host changes
   (including whether any remaining prompt, wording, or newly added automated test needs follow-up), does anything else
   still need to be fixed?

## As the user

1. I delete the last session in a container, which starts deleting the container. Podman stops the container, then fails
   to remove it (for example because a disk is busy). Hosts shows the container as failing to delete and offers Retry. I
   expect it to stay stopped, yet moments later Farhelm starts it right back up on its own—and when I click Retry,
   Farhelm tells me it is busy because of that unwanted start.
2. I launch a new session from a recipe, and the container's own startup program exits right away. The launch fails and
   Farhelm deletes the failed container, yet the error tells me to use Resume if the container was stopped or paused. I
   open Hosts looking for the container to resume and find nothing there, wasting time chasing advice that cannot work.
3. Farhelm restarts or updates partway through setting up a recipe's container image on a host, after the software image
   was already built. When I check Settings → Recipes, that host's line says both "Not built; builds on first launch"
   and a build date—and if I edit the recipe (for instance adding a missing package), the same line adds "Changed since
   this image was built; rebuild to apply". I cannot tell whether an image exists or whether launching now will use the
   old image or my edit.
4. I choose Uninstall to retire a server. Farhelm checks for containers and recipe images before previewing the
   uninstall and again when I confirm, then starts removing Farhelm from the server. In those few seconds while
   Uninstall is actively running, an agent or another window starts a new container or recipe build on that same server.
   Uninstall removes Farhelm from the server and then refuses to drop the host from my Hosts list, naming the container
   or recipe images I have to clean up before I can finish removing the host from Farhelm.
5. A remote host is unreachable and retrying connections in the background, so I open its menu and click Remove (or I
   open a busy session's menu and click Stop or Delete). Nothing happens and the menu stays open looking unchanged. I
   wonder whether I missed, whether the app froze, or whether clicking Delete a second time is safe when confirmations
   are off.
6. My remote Linux container host dies, gets a new IP address and asks me to sign in over SSH, refuses Uninstall, or
   fails to start a container. These are recovery operations I reach for when something is already wrong, and Forget
   this host cannot be undone. I want someone to have tried them against a real remote machine with real OpenSSH and
   real Podman before they ship.
7. Several rough edges and retirement gaps remain. First, my server gets a new IP address, I try Remove, and **Forget
   this host** opens warning that my containers' sessions will leave Farhelm for good—without telling me that if the
   machine only moved, I can cancel and change its address in **Host settings** instead (when Farhelm already knows the
   machine's identity from an earlier connection and can verify the new address), inviting me to throw away live
   sessions unnecessarily. Second, if a host is busy while I edit its address or confirm Forget, Farhelm says "host 2 is
   busy with another operation", showing an internal number I have never seen anywhere in the app. Third, when I choose
   Remove on an unreachable container host, Farhelm starts checking in the background whether the server is truly gone
   so it can offer **Forget this host** and tells me to try Remove again; if the server answers or the check hits an
   error (so **Forget this host** never becomes available), nothing tells me how that check ended. Fourth, two separate
   retirement dead ends remain: retiring a working container host that shares a recipe with another machine has no way
   to remove recipe images from just that host without deleting the shared recipe everywhere, and uninstalling Podman
   from a server that still answers over SSH blocks removing its recipe images or the host until Podman is reinstalled.
   (On macOS, Settings → Containers also lists the local Mac as "Not checked: This Mac" instead of "None found".)

## Decision

1. **Stopping automatic startup on a container whose deletion failed after stopping it — tentative:** Recommendation
   (two of three members): skip automatic startup whenever a container is marked for deletion (whether deletion is in
   progress or failed, including after a Farhelm restart), rechecking right before starting so a start already underway
   when deletion begins cannot slip through, and refuse Suspend and Resume while the container is marked for deletion.
   Keep Retry available and keep Farhelm's background status checks running as they do today. Stopping Farhelm's
   background checks and reconnection attempts for that container once deletion begins (recommended by the third member)
   was turned down by the majority because it saves only occasional quiet background checks while a failed deletion
   waits for Retry, while complicating how Farhelm manages connections and retries across all hosts.
   - _Limits:_ If Podman fails before stopping the container, or keeps refusing to remove it, the container stays
     running or unremoved until Retry succeeds (necessary, because Farhelm cannot force Podman to succeed). If you click
     Delete directly on a container in Hosts—which returns the container to normal status on a failed delete instead of
     keeping it marked as deleting with a Retry button—and Podman stops the container before failing to remove it,
     automatic startup could run once (avoidable by remembering failed direct deletes too; small because that partial
     failure is rare, the container no longer claims to be deleting, and Delete can be clicked again).
2. **Dropping misleading "use Resume" advice when a new container exits immediately — confident:** Fix this in a small
   follow-up by dropping the "use Resume" advice whenever a newly created container is not running on launch, reporting
   only the container's observed state (for example, that it exited before becoming ready) alongside any more specific
   reason Podman gave, while keeping Resume advice when launching runs into an already-existing container from an
   earlier attempt that Farhelm keeps instead of deleting on failure.
   - _Limits:_ When Podman supplies no explanation, the error still does not say why the container exited, and the
     container is already deleted so you cannot inspect it afterward (avoidable by capturing extra startup logs or exit
     details before cleanup; small because Farhelm already tested running commands in that image while setting up the
     recipe so an immediate exit is rare, and extra logs still would not guarantee an explanation).
3. **Contradictory recipe host status line after an interrupted build — confident:** Fix the recipe's host status line
   in both Settings → Recipes and the new-session launcher so an interrupted build whose software image already exists
   reports incomplete preparation instead of "Not built", never contradicting build timestamps or edit notices, while
   keeping the rebuild notice when you edit the recipe.
   - _Limits:_ An interrupted build does not resume automatically when Farhelm restarts (pressing Rebuild or launching a
     session finishes it), and applying edits to an existing image still requires pressing Rebuild (avoidable by
     automatically resuming builds or rebuilding on edit; small because one click handles it and unasked or long
     rebuilds could surprise you).
4. **Blocking new container launches or recipe builds while Uninstall is running — tentative:** Recommendation (two of
   three members): leave this brief mid-uninstall timing window as an accepted gap, matching the existing accepted gap
   for ordinary sessions started while Uninstall is running. Uninstall keeps checking for containers and recipe images
   before previewing the uninstall and again when you confirm, before changing anything on the server. Refusing new
   containers and recipe builds on that host once Uninstall passes its final checks (recommended by the third member,
   who was unsure) was turned down by the majority because safely blocking both operations—including unwinding the block
   if Uninstall fails or Farhelm restarts—adds significant complexity for a few-second race between two contradictory
   actions on the same server, while nothing is lost or left behind today and container cleanup still works over SSH and
   Podman even after Farhelm is removed from the server.
   - _Limits:_ If a container or recipe build starts during the few seconds while Uninstall is actively removing Farhelm
     from that server, Uninstall finishes removing Farhelm and then refuses to drop the host from your Hosts list until
     that container or recipe image is cleaned up and you finish removing the host from Farhelm (avoidable by refusing
     new containers and recipe builds on that host during Uninstall; small according to the majority because the overlap
     is tiny and recoverable without data loss, though the dissenting member notes recovery is harder if a shared recipe
     left images behind while Farhelm still has no way to remove a shared recipe's images from just one host, see item
     7).
5. **Menu clicks silently ignored on unrelated background updates — confident:** Plan a follow-up to narrow the menu
   safety check across host menus, host action prompts, session menus, and the buttons at the top of an open session so
   unrelated background updates (such as connection-attempt counts or session activity updates) do not silently drop
   clicks, ignoring a click or keypress only when something affecting the item's target, wording, availability,
   confirmation, or consequences changed.
   - _Limits:_ A click or keypress that lands right after a detail that genuinely changes the item's target, wording,
     availability, confirmation, or consequences is still ignored until you see the updated control (necessary so a
     click never triggers an action you did not see on screen).
6. **Verifying the new and changed container-host flows against a real remote container host — confident:** Put a
   focused manual verification pass on the release checklist before the next stable release using a real, disposable
   remote container host with real SSH and Podman, covering Forget this host, changing a container host's address
   (including an actual SSH sign-in and a refused attempt to point to a different machine), Uninstall refusal
   (confirming the host installation remains intact), automatically starting a stopped container while its host's
   Farhelm service is disconnected, and failed container starts—checking both Farhelm across app restarts and what
   remains on the remote host—and plan code follow-ups with tests only for any failures found. Run the existing local
   real-Podman test over SSH in the same pass. Building automated end-to-end tests against a real remote host now was
   turned down because no reusable remote container test environment exists and automating interactive sign-in, vanished
   machines, and address changes is disproportionate before knowing whether anything fails against real OpenSSH and
   Podman.
   - _Limits:_ A later change could break one of these real-SSH or real-Podman interactions without an automated remote
     test catching it (avoidable by building an automated remote suite; small because simulated tests already guard
     Farhelm's logic, these flows are used rarely, and any failure found in the pass gets a test).
7. **Anything else needed after these container-host changes — tentative:** Recommendation (tentative because the
   members split on two extras and two members flagged an important remaining limit): all three members agree on
   planning one small follow-up with two items—(1) add a sentence inside the **Forget this host** question pointing to
   changing the host's address in **Host settings** if the machine only moved, whenever Farhelm recorded the machine's
   identity from an earlier connection and can verify a new address; and (2) tighten a new automated test meant to
   verify that a delayed Podman reply cannot bring back a forgotten host so it actually lets that reply arrive and
   proves it is dropped (this second item has no visible effect on the user). On the two splits: two of three members
   also include replacing the internal host-number wording ("host 2 is busy") with "This host is busy" in this
   follow-up, whereas the third member would leave it for separate follow-up covering busy-host messages across actions;
   and one member also recommends reporting how the background reachability check ended when Remove's refusal says
   Farhelm is checking and **Forget this host** does not become available afterward, whereas the other two leave that
   out (one noting it can be tracked separately since the silence was deliberate, the other noting Remove's refusal
   already tells you to choose Remove again). All three agree to leave per-host recipe image cleanup for retiring a
   working host, removing a reachable host whose Podman was uninstalled, and the macOS "Not checked: This Mac" line in
   Settings → Containers outside this follow-up (the first two for separate follow-up work, the last already accepted).
   - _Limits:_ **Avoidable limit that matters (flagged by two members):** Retiring a working container host that holds
     images for a recipe you also use on other hosts still has no way to remove recipe images from just that host
     without deleting the shared recipe everywhere (avoidable by adding per-host recipe image cleanup; matters because a
     typical container user sharing a recipe across hosts can hit it when retiring a machine; tracked separately). If
     Remove refuses while checking whether a host can be forgotten and **Forget this host** does not become available
     afterward, nothing reports whether the server answered or the check failed (avoidable by showing the check outcome
     separately; small according to the majority because you can choose Remove again). If you uninstall Podman from a
     machine that still answers over SSH, you cannot remove its recipe images or the host until Podman is repaired or
     reinstalled (avoidable by offering a confirmed way to forget those recipe images and the host entry; small because
     the step order is unusual and tracked separately). When Farhelm never recorded a machine's identity, changing its
     address cannot be verified and Forget will not suggest it (necessary). On macOS, Settings → Containers still lists
     "Not checked: This Mac" instead of "None found" (avoidable by excluding platforms that cannot host Linux
     containers; small and accepted when these changes were designed).

## Why

1. `ConnectionManager::sealed` in `crates/farhelm-helm/src/manager.rs` already records when deleting a container's last
   session closes it to new sessions, and restores that state across failed deletions and restarts. Checking
   `manager.is_sealed(row.id)` in `AttemptOutcome::Stopped` and rechecking under `host_provision_lock` in
   `environment/lifecycle.rs` (while also refusing `LifecycleOp::Suspend` and `LifecycleOp::Resume` on sealed hosts)
   eliminates both the unwanted automatic restart and Retry answering busy—including when a start was already scheduled
   before sealing. Parking `HostActor::run` itself (Option C, favored by Member B in round 2) only saves occasional
   background probes (~every 45 seconds) on a rare failed-delete host, which Members A and C judged not worth adding a
   parked lifecycle state to the connection loop shared with cloud sandboxes and revising `R-9WKD8`, `R-TYBE0`, and
   `R-DG7E9`.
2. In `crates/farhelm-helm/src/environment/podman.rs`, `create()` already tracks `created: bool`. When `created` is
   true, launch failure immediately rolls back and removes the container, so advising "use Resume" contradicts reality
   and violates the 2026-12-24 ruling (`2026-12-24-messages-tell-the-truth.md`)—even though #6234 fixed the neighboring
   Podman-error path and its changelog claimed the bad Resume advice was gone. Branching on `created` drops Resume for
   newly created containers while keeping it for already-existing retained containers (`created == false`) in a few
   lines plus a unit test.
3. Checking `crates/farhelm-helm/src/environment/build.rs` (`place_view`) and
   `crates/gui/farhelm-gui/src/settings/recipes/places.rs` (`image_line`) showed the contradiction does not even require
   two events: interrupting Farhelm during the multi-minute preparation step leaves `built_at` set and `prepared_at`
   empty, which already prints "Not built; builds on first launch" right next to "Built <time>" (and a recipe edit adds
   "Changed since this image was built; rebuild to apply"), and the next launch can reuse the old software image. The
   fault is already queued as `interrupted-container-build-says-not-built.md` and is not addressed by the separate
   `recipes-and-containers-settings` work (which only covers running preparation). Handling
   `built_at.is_some() && prepared_at.is_none()` explicitly in both Settings and the launcher follows
   `2026-12-24-messages-tell-the-truth.md` and matches cloud sandbox recipes.
4. Uninstall already checks before planning and again after sign-in/confirmation, and waits for an already-launching
   session. Because #6239 removed container dependence on the host's Farhelm supervisor, deleting a container registered
   mid-uninstall still works through Farhelm over SSH and Podman even after Farhelm has been removed from the host, and
   the final-step check prevents orphaning it (`R-3ZEX9`, mirroring `R-K8PV2`). Members A and C judged atomic
   cross-cutting exclusion across Uninstall, SQLite container registration, and recipe builds—including lock ordering
   and cleanup on failure or restart, where a stuck exclusion would break healthy hosts—disproportionate for a
   few-second coincidence. Member B stayed unsure on Option B because a launch using a recipe shared with another host
   can leave recipe images behind that currently have no per-host cleanup.
5. `crates/gui/farhelm-gui/src/hosts/menu.rs` (`ActionFrame<(HostView, ...)>`), `hosts/refusal.rs`,
   `session_list/menu.rs`, and `session_pane/header.rs` (sharing `Actionable`) compare the entire `HostView` or
   `SessionRow` instead of the fields that determine what clicking does, so background updates like connection-attempt
   counts or session activity timestamps silently drop clicks (hit 6 times in 195 smoke runs, where #6307 only added
   test retries). Narrowing the comparison key per action to identity, target, wording, availability, confirmation
   policy, and consequences preserves `R-G9KB0` while fixing the shared root cause across host and session controls.
6. #6242 (reusing a setup sign-in SSH connection for the machine-identity check) and #6243 (classifying non-interactive
   SSH failures for Forget) introduced new real-OpenSSH and real-Podman interactions that have never run against real
   binaries. Meanwhile, the chair confirmed no reusable remote multi-host container test environment exists in CI
   (`podman_environments`'s SSH variant is an opt-in localhost-only `#[ignore]` test covering ordinary lifecycle).
   Building multi-endpoint remote SSH/host-key/vanished-host test automation (Option C) before knowing whether anything
   fails is disproportionate, whereas one checklist-tracked pre-release manual pass on a disposable remote host verifies
   all five flows (plus the opt-in localhost-SSH test) and turns any real failure into a targeted fix and regression
   test.
7. Pointing to changing the host's address inside Forget was explicitly agreed in `2026-12-24-hosts-never-stuck.md` yet
   omitted across all branches of `crates/gui/farhelm-gui/src/hosts/forget.rs` (and must gate on having a recorded
   machine identity so it never gives impossible advice). `a_podman_check_in_flight_is_withdrawn_with_the_host` in
   `forget_host/tests.rs` never releases `stall_podman`, so it never exercises the late-arrival drop
   (`2026-12-24-tests-that-cannot-fail.md`). `provision_lock_or_busy` in `crates/farhelm-helm/src/hosts.rs:2058` formats
   `"host {host} is busy…"`, now newly exposed in Host settings and Forget (B and C fold that one-line wording fix into
   this follow-up; A leaves it in `busy-host-refusals-use-internal-number.md`). B's check-ended notice was turned down
   by A (the plan chose that silence on purpose; file separately if wanted) and C (extra UI complexity where Remove's
   refusal already tells you to choose Remove again). All three keep `no-per-host-recipe-image-cleanup.md` (flagged by A
   and B as an avoidable limit that matters for retiring a working host) and
   `uninstalled-podman-blocks-recipe-delete.md` in ordinary `review_feedback_queue/` triage, and leave macOS "Not
   checked: This Mac" and the queued docs refresh alone.

## Where the members differed

- **Q1:** In round 1, A and B chose Option B (skip automatic startup when sealed, keeping the connection loop running)
  while C chose Option C (park the connection actor once sealed). In round 2, B and C swapped sides: B moved to Option C
  after C distinguished discovering a lost-reply seal from polling forever once sealed, while C moved to Option B after
  A and B's round-1 arguments convinced it that rechecking under the host lock solves everything user-visible without
  disturbing `R-9WKD8`, `R-TYBE0`, and `R-DG7E9`. A held Option B across both rounds. Best argument against the
  majority: once a container is permanently sealed, continuing to probe it over SSH and Podman does wasted background
  work until Retry or Forget. Result: 2–1 tentative for Option B.
- **Q2:** All three members agreed unanimously and confidently on Option B in round 1 with no avoidable limit that
  matters (settled without debate).
- **Q3:** All three members agreed unanimously and confidently on Option B in round 1 with no avoidable limit that
  matters (settled without debate), all independently spotting that the contradiction occurs after an interrupted build
  even without a recipe edit and A noting it is already queued in `interrupted-container-build-says-not-built.md`.
- **Q4:** In round 1, A and C chose Option A (confident) while B chose Option B (confident). In round 2, A and C held
  confidently to Option A—with C noting that #6239 lets Farhelm clean up a mid-uninstall container over SSH and Podman
  even after Farhelm is removed from the host—while B stayed on Option B but lowered confidence to unsure, giving more
  weight to cross-cutting coordination cost while noting recovery is still awkward if a shared recipe leaves images
  behind without per-host cleanup. Best argument against the majority: both container registration and recipe builds are
  under Farhelm's control, and a shared recipe built mid-uninstall leaves images that currently cannot be removed from
  just that host. Result: 2–1 tentative for Option A.
- **Q5:** All three members agreed unanimously and confidently on Option B in round 1 with no avoidable limit that
  matters (settled without debate).
- **Q6:** In round 1, all three members chose Option B, with A and C confident and B unsure only on whether a reusable
  remote container test environment already existed to extend. In round 2, after the chair confirmed no reusable remote
  environment exists in CI (only the opt-in localhost-SSH `podman_environments` test), B raised confidence to confident,
  and A and C folded in B's practical checks (testing a refused different-machine address change, reopening Farhelm
  between steps, and inspecting what remains on the remote machine). Result: unanimous confident decision for Option B.
- **Q7 (chair correction on script comparison):** In round 1, A chose Option A (confident) while B and C chose Option B
  (confident), both catching the omitted address-change pointer in Forget and the incomplete late-Podman-reply test
  (plus C flagging `"host 2 is busy"`, and B flagging a check-ended notice and `no-per-host-recipe-image-cleanup.md`).
  In round 2, A moved to Option B so all three picked B with confidence, and A and B both flagged an avoidable limit
  that matters (`no-per-host-recipe-image-cleanup.md` blocking retirement of a working host with shared recipes). Even
  though the script saw unanimous Option B, the chair recorded Q7 as `tentative` both because of that flagged avoidable
  limit and because the members split on scope within Option B: all three agreed on adding the Forget address-change
  pointer (when Farhelm has a recorded identity) and tightening the in-flight Podman-check test while leaving per-host
  recipe image cleanup and uninstalled-Podman cleanup in ordinary triage; B and C (2–1) also included fixing
  `"host 2 is busy"` in this follow-up (A kept it in `busy-host-refusals-use-internal-number.md`); and only B (1–2) also
  recommended reporting how the reachability check ended when no Forget question opens. Best argument against leaving
  the check-ended notice out: Remove's initial refusal tells the user Farhelm is checking and to try Remove again, which
  can leave them unsure whether to wait or retry when nothing else opens.

## Members' answers

### Q1: A, first answer

#### As the user

I delete a container I'm finished with. Podman stops it but can't remove it, perhaps because the disk is busy. Hosts
says the deletion failed and offers Retry. I expect the container to stay stopped. If Farhelm starts it again, that is
the opposite of what I asked, and Retry answers "busy" with no reason I could guess.

#### Decision

Once I've asked for a container to be deleted, Farhelm never starts it by itself. It stays stopped until Retry removes
it.

#### Why

It's rare, and nobody has seen it happen. But Farhelm quietly undoes a confirmed Delete and then blocks the button meant
to finish it.

The fix is extremely simple. Farhelm already remembers which hosts are being deleted, and the automatic start can check
that. It should check again once it holds the host's lock, because a Delete can begin in between. One test is needed.

C costs more and could do harm. The connection loop is shared by all hosts, and Farhelm deliberately reconnects after a
failed deletion. Only the automatic start is wrong.

#### What the user would still run into

- **Retry can still fail for Podman's own reason.** This is necessary, because Farhelm can't make Podman succeed.
- **A failed Delete of a whole container that wasn't already marked for deletion returns it to normal.** It may then
  start again. This is avoidable by remembering that request too. It's small, because the host no longer claims to be
  deleting and I can delete it again.

#### Doubts

I read the code but didn't reproduce it.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I delete a container and Podman stops it but can't remove it. I want it to stay stopped until I press Retry. I can't see
whether Farhelm still checks on it in the background, and I wouldn't care.

#### Decision

Once a container is awaiting deletion, Farhelm never starts it by itself, including after a failed deletion or a restart
of Farhelm. Retry stays available. Farhelm goes on checking the host as it does now.

#### Why

B removes everything the user would notice, with one check in the automatic start. The check is repeated under the
host's lock, in case a deletion began in between.

C's extra gain is saving one background check about every 45 seconds, only while a failed deletion waits for Retry. For
that it changes a connection loop shared with cloud sandboxes, and a written rule that a failed deletion lets the host
reconnect. It also adds a parked state that Retry, address changes and restarts must all handle correctly.

#### What the user would still run into

- **Podman may keep refusing to remove the container.** This is necessary, because Farhelm can't force it.
- **Delete chosen directly in Hosts can fail halfway, and the container may then start again.** This is avoidable by
  remembering that request too. It's small, because the host no longer claims to be deleting and Delete works again. C
  has the same limit.

#### Doubts

Nobody has seen this happen; it comes from reading the code.

#### What changed

Nothing. C is right that the connection to such a host is of little further use. But that is wasted effort and not a
fault the user meets, so it doesn't justify the larger change.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I delete my last session in a container. Hosts says deletion failed and offers Retry. Meanwhile the container starts
running again, and Retry tells me it's busy. I would wonder whether Farhelm understood that I wanted the container gone.
I certainly wouldn't expect it to start consuming resources again.

#### Decision

Once Farhelm knows a container is awaiting deletion, never start it automatically, including after a failed deletion or
a restart of Farhelm. Keep Retry available.

#### Why

Automatic startup is useful after a reboot or an unexpected stop. Once I've asked Farhelm to destroy the container, it
works against my intention.

Farhelm already remembers that the last session's deletion closed the container to new sessions. It restores that
information before starting its connections after a restart. Use it to exclude automatic startup, including a start
already scheduled but still waiting to run. Check again under the lock shared with deletion.

The normal deletion path already holds the connection while it removes the container. Detaching the connection
altogether would add another lifecycle to manage, and connections are useful for discovering deletions whose original
replies were lost. I see no need for that larger change.

#### What the user would still run into

A failed deletion can leave a container running if Podman never managed to stop it. Farhelm cannot guarantee otherwise
when the machine is unreachable or refuses the operation. The failure and Retry need to remain visible.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

I delete the last session in a container. Hosts says deletion failed and offers Retry. I expect the container to stay
stopped. I also expect Farhelm to leave it alone until I retry, particularly if the other machine is difficult to reach.

#### Decision

Once Farhelm knows a container is permanently closed to new sessions and awaiting deletion, stop its background
connection and startup attempts. Keep the deletion failure and Retry available, including after reopening Farhelm.

#### Why

There is a useful distinction between discovering that a container needs deletion and continuing to contact it after
that has been established.

The connection is needed to discover a deletion whose original reply was lost. Once the seal is known, it is permanent.
Farhelm already records it across restarts, refuses to route sessions to the container and can finish deletion through
Podman independently.

Park the connection actor while retaining its registration. Also reject Suspend and Resume under the provisioning lock,
so an automatic start scheduled before deletion cannot slip through afterward. Keep the existing recovery behavior for
ordinary removal attempts that never established a seal.

#### What the user would still run into

A direct Delete from Hosts that fails without sealing the container can still return it to normal operation, including
automatic startup. Preventing that would require distinguishing a partially completed removal from a refusal that left
the container usable. The combination of a direct Delete and a partial Podman removal makes this a small gap.

#### Doubts

None.

#### What changed

C correctly distinguished discovering a seal from polling after discovering it. My earlier argument for keeping the
connection running applies only to the former. Parking a permanently unusable connection is worth the additional change.

Option: C Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I delete a container by deleting its last session. Deletion stops the container, then fails to remove it. Hosts shows
the container as failing to delete with a Retry button. Moments later Farhelm starts the container I just tried to
delete right back up behind my back, and when I press Retry it tells me the host is busy because of that unwanted start.
Once a container is marked for deletion, I want Farhelm to leave it stopped and never run background startups or
connection retries against it.

#### Decision

Stop or park a container's background connection and automatic-start loop as soon as deletion seals it, and keep it
parked across failed deletions and restarts until deletion finishes or the host is forgotten, while also refusing
Suspend and Resume on a sealed host. Keep ordinary unsealed deletions from Hosts able to reconnect if they fail before
removing a live container.

#### Why

Option B only patches automatic startup while leaving a sealed container's connection actor running its retry ladder and
polling Podman and SSH every minute forever, even though a sealed host can never accept sessions or be routed to again.
Fixing the cause in `HostActor::run` (parking when `manager.is_sealed(row.id)`, right alongside the existing `hold`
check, while keeping the handle in `actors` so `snapshots()` still reports `Deleting` with Retry) and rejecting
`LifecycleOp::Resume`/`Suspend` for sealed hosts in `environment/lifecycle.rs` is small, stops wasted background work,
and prevents any future background action from racing with a pending or failed deletion.

#### What the user would still run into

If you click Delete directly on a container in Hosts (which does not seal it first) and Podman stops the container then
fails to remove it, the host returns to normal status and automatic startup could run once. Avoiding that would mean
remembering an unsealed failed delete without bricking live containers on transient refusals; it is small because
`podman rm --force` rarely stops without removing, and Delete can be clicked again.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I delete a container by deleting its last session. Deletion stops the container, then fails to remove it. Hosts shows
the container as failing to delete with a Retry button. Moments later Farhelm starts the container right back up behind
my back, and when I press Retry it tells me the host is busy because of that unwanted start. Once a container is marked
for deletion, Farhelm should never start it automatically, including after a failed deletion or a restart.

#### Decision

Skip automatic startup whenever a container is awaiting deletion (pending or failed, including after a Farhelm restart),
and check again under the host's lock before starting so an already-scheduled start cannot slip in once deletion begins.
Keep Retry available.

#### Why

Both before and after a failed deletion, Farhelm already records that the container is sealed for deletion
(`ConnectionManager::sealed`). Checking `manager.is_sealed(row.id)` in `AttemptOutcome::Stopped` and again under
`host_provision_lock` in `environment/lifecycle.rs` (also refusing Suspend/Resume while sealed) prevents any unwanted
restart and stops Retry from answering busy—including when a start was spawned just before sealing. Parking the actor
loop itself (Option C) would add a separate actor lifecycle and require revising `R-9WKD8`, `R-TYBE0`, and `R-DG7E9` for
zero user-visible gain, only saving occasional idle probes on a rare failed-delete host.

#### What the user would still run into

If Podman fails before stopping the container, it remains running until Retry removes it (necessary). If you click
Delete directly on an unsealed container in Hosts and `podman rm --force` stops it then fails to remove it, the host
returns to normal status and automatic startup could run once (avoidable by tracking unsealed failed deletes, but small
because that failure mode is rare and Delete can be clicked again).

#### Doubts

None.

#### What changed

Changed from C to B. Members A and B convinced me that skipping automatic startup when sealed and rechecking under the
host lock solves the entire user problem cleanly, whereas parking the shared connection loop adds lifecycle complexity
and disturbs established hold/reconnect rules just to avoid rare idle probes.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I start a container session and it fails. The message says the container exited and tells me to use Resume. I look for
it, but Farhelm has already deleted it. I waste a few minutes and trust the next message less.

#### Decision

Fix it now. The error says that the container exited before it was ready, and doesn't mention Resume.

#### Why

You already agreed that advice which can't work gets corrected with the smallest accurate change. This plan fixed the
same message for the case where Podman gives a reason, and its changelog entry says the wrong Resume advice is gone.
This leaves one case where it isn't.

It's a change of words in one place. That code runs only while a new container is being created, so nobody loses useful
advice.

#### What the user would still run into

- **The message doesn't say why the container exited, and the container is gone, so I can't look.** This is avoidable by
  reading its exit code and last output before the cleanup. It's small, because Farhelm has already run something in
  that image while preparing it, so an immediate exit should be very rare. If the exit code is easy to get, include it.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I launch a session from a recipe I've just made. Farhelm tells me the container exited and suggests Resume. I go looking
for it in Hosts and find nothing. Now I have two problems to investigate, and one of them is entirely Farhelm's
invention.

#### Decision

Say “The container exited before it was ready” when that is what happened. Keep any more specific explanation Podman
supplied, and leave out Resume on a failed new launch.

#### Why

I need to know why my launch failed and whether there's anything left to deal with. Advice to resume a container that's
just been removed wastes my time.

The launch already distinguishes a failed Podman command from a successful command followed by finding a container that
isn't running. The latter can report the observed state accurately without guessing why it happened. Keep the wording
accurate for other observed states too, such as a paused container.

Cleanup already reports separately when it fails and leaves something behind. There's no need to predict its outcome in
the startup error.

This is exactly the sort of small correction covered by the maintainer's decision about messages that give impossible
advice.

#### What the user would still run into

Knowing that the container exited doesn't necessarily tell me why. If Podman supplied no explanation, Farhelm shouldn't
invent one. Capturing additional startup diagnostics before cleanup might help, but that is separate work and wouldn't
guarantee an explanation.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I launch a new container whose startup program exits right away. The launch fails and Farhelm deletes the failed
container, yet the error tells me to use Resume if the container was stopped or paused. I look for the container to
resume it and there is nothing there. I want Farhelm to tell me plainly that the container exited before becoming ready,
without advice that cannot work.

#### Decision

Drop the "use Resume" advice when a newly created container is not running on launch, reporting only its state (for
example, that it exited before becoming ready). Keep the Resume advice only when Farhelm finds an already-existing
container from an earlier attempt stopped or paused.

#### Why

This follows the 2026-12-24 ruling (`2026-12-24-messages-tell-the-truth.md`) to fix advice that cannot work with the
smallest accurate change. In `crates/farhelm-helm/src/environment/podman.rs`, `create()` already tracks `created: bool`.
When `created` is true, launch failure immediately rolls back and removes the container, so Resume is impossible. When
`created` is false, `create()` found an existing retained container that rollback does not delete, where Resume remains
valid. Branching on `created` is a few lines and a unit test with zero added complexity.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q3: A, first answer

#### As the user

I start a recipe build, and Farhelm restarts or updates before it finishes. I come back to see how it went and read "Not
built; builds on first launch". Nothing says my build was cut short. If I've edited the recipe since, the line also says
it "changed since this image was built", and I can't tell which half to believe.

#### Decision

Plan a small follow-up. The line says that the build was interrupted, and never says "Not built" next to words about a
built image.

#### Why

The brief misses two facts:

- **The main fault is already in the review queue.** It is `interrupted-container-build-says-not-built.md`, so this
  should be settled there and not recorded twice.
- **It doesn't take two events.** If Farhelm stops during the second stage of a build, the line reads "Not built…"
  followed by "Built" and a date, with no edit at all.

One interrupted build is ordinary enough to deserve a true explanation. Cloud sandbox recipes already say that their
build was interrupted, so containers should follow the same pattern. Fixing only the contradiction would leave the wrong
half in place.

#### What the user would still run into

- **An interrupted build doesn't continue by itself.** I press Rebuild or launch a session. This is avoidable by
  resuming builds at startup. It's small, because one click does it and an unasked build could surprise me.

#### Doubts

I took the one-event case from the code and didn't see it on screen.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

Farhelm stops while I'm getting a recipe ready. I reopen it, add a package I forgot, and look at the recipe. It tells me
both that the image hasn't been built and that I need to rebuild it.

I care which is true. If I launch now, will my new container have the package?

#### Decision

Distinguish an image that hasn't been built from one that's been built but still needs preparation. Show the distinction
in both Settings and the launcher, and keep the warning when applying my edits requires Rebuild.

#### Why

The contradiction matters because the next launch can actually use the old software image. The two events aren't
particularly independent either. Editing a recipe after an unsuccessful first attempt is a reasonable way to try to fix
it.

Farhelm saves the software image before it finishes preparing the installation. The next launch can reuse that image.
Both screens currently fall back to first-launch wording when the image isn't ready and there's no other explanation to
display. Settings can even put a build date beside “Not built”.

The information needed to distinguish those cases is already available. The separate work putting running preparation
first doesn't address this case, where nothing is running.

#### What the user would still run into

Applying an edit to an existing image still takes an explicit Rebuild. Automatically rebuilding would remove that step
but could impose a long wait and replace an image the user intended to keep using. The existing choice is reasonable
once the screen explains it.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

Farhelm is stopped or restarted partway through building a recipe's container image on a host—after the software image
finished, while preparation was still running. When I open Settings → Recipes, that host's line already contradicts
itself by showing "Not built; builds on first launch" right next to "Built <time>". If I then edit the recipe, it adds
"Changed since this image was built; rebuild to apply", directly contradicting "Not built" on the same line. I want the
line to say plainly that the build is incomplete rather than claiming it was never built.

#### Decision

Fix the recipe's host status line so an interrupted build whose software image already exists reports that preparation
is incomplete instead of "Not built", ensuring it never contradicts the build timestamp or the "Changed since this image
was built" notice.

#### Why

Checking `environment/build.rs` (`place_view`) and `settings/recipes/places.rs` (`image_line`) shows this does not even
require two rare events: interrupting Farhelm during the multi-minute preparation step leaves `built_at` set and
`prepared_at` empty, which already prints "Not built; builds on first launch · Built <time> · Cleanup pending" without
any recipe edit. Editing the recipe adds a second contradiction. Under the 2026-12-24 ruling
(`2026-12-24-messages-tell-the-truth.md`), untrue status text gets the smallest accurate correction. Handling
`built_at.is_some() && prepared_at.is_none()` explicitly is small and localized.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: A, first answer

#### As the user

I'm removing Farhelm from a server. To hit this, I'd have to start a new container on that same server in the short time
the uninstall runs. I can't picture doing that on purpose. An agent or a second window might, but that is hardly more
likely.

#### Decision

Leave it. Uninstall keeps checking before it changes anything, and the short gap while it runs stays.

#### Why

It takes two contradictory actions at almost the same moment, and nothing is lost. The host stays listed without
Farhelm, and Uninstall says which container to clean up. Deleting that container needs only Podman, so I can do it and
then finish.

The app already makes Uninstall wait while a session is launching. That covers the likelier order, where the launch
comes first.

Closing the gap means that container launches and recipe builds must respect an uninstall on another host entry,
including when it fails or Farhelm restarts. That adds a new state and a new way for launches to be refused. The same
gap is already accepted for ordinary sessions.

#### What the user would still run into

- **A container started during an uninstall makes its last step fail.** I have to delete the container and finish by
  hand. This is avoidable by refusing launches on that host during an uninstall. It's small, because it needs both
  actions within moments and has a clear way out.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I'm uninstalling Farhelm from a server, and in the same moments something starts a new container there. An agent's
request that I had approved is the most believable case. Uninstall then fails at its last step and names the container.
I'd be puzzled, but I'd delete it and finish.

#### Decision

Leave it as an accepted gap. Uninstall still checks when it is planned and again when I confirm.

#### Why

B is right that the result is awkward, and that both sides are under Farhelm's control. But it takes two contradictory
requests on one host within a short time. Nothing is lost, the host stays listed, and the message says what to clean up.
Deleting the container needs only Podman, so Farhelm being gone from the host doesn't block it.

Closing the gap means that container launches and recipe builds must both respect an uninstall. The exclusion has to
work whichever side starts first, and it has to end properly when an uninstall fails or Farhelm restarts. A mistake
there would refuse launches on a healthy host, which is worse than the rare problem it prevents.

#### What the user would still run into

- **A container or recipe build started during an uninstall makes its last step fail, and I finish by hand.** This is
  avoidable by refusing both during an uninstall. It's small, because the overlap is brief and unlikely, and the way out
  is clear.

#### Doubts

If somebody actually reports this, B's design is the right fix.

#### What changed

Nothing. B's best argument is that the ordinary-session gap is a poor reason to repeat it. I agree, and I rest my answer
on how rare and recoverable this is.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I'm retiring a machine. While Uninstall is running, an agent requests a container there, or I launch something from a
saved setup without noticing which host it uses. Farhelm accepts both operations. Then Uninstall fails, having already
removed Farhelm from the machine.

I'd much prefer one of those requests to be refused before either gets into trouble.

#### Decision

Once Uninstall passes its final checks, refuse new containers and recipe builds on that host until it finishes. Explain
the refusal immediately and leave other hosts available.

#### Why

The timing is unlikely, but the result is a particularly awkward recovery from an operation whose whole purpose is to
leave the machine clean.

The plan already checks for containers again after potentially lengthy sign-in. The remaining problem is that
registering a container doesn't participate in the exclusion that protects Uninstall. A recipe build can also acquire
its first resources there independently. Protect both ways of introducing a new dependency on the host.

Whichever operation gets there first should win. If a container or build gets there first, Uninstall should refuse
before removing anything. Keep the final removal check as a safeguard.

The accepted gap for ordinary sessions is a poor reason to reproduce this one. Container registration and recipe
ownership are both under Farhelm's control.

#### What the user would still run into

If Uninstall subsequently fails, someone whose launch was refused may need to launch again. Queuing the launch would
avoid that extra action, but could start work unexpectedly on a machine being retired. The overlap requires two
conflicting requests on the same host during removal.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I'm retiring a server when an agent starts a container there or a recipe build gets underway. Uninstall removes Farhelm
and then tells me it couldn't finish. I can still reach the server, but now I have to work out how to clean up the
resources that appeared during removal.

#### Decision

Refuse new containers and recipe builds on that host once Uninstall passes its final checks. If either gets there first,
refuse Uninstall before changing the machine.

#### Why

A and C make a good case that the overlap is unusual. They also correctly point out that the final check preserves the
host entry and the route to Podman.

Where I disagree is that recovery is necessarily straightforward. A launch can leave recipe images behind after its
container is deleted. Farhelm currently has no way to remove those images from just one host while retaining the recipe
elsewhere. A recipe shared with another machine can therefore turn this timing accident into a substantial cleanup
problem.

Closing the gap requires coordinating container registration and the first reservation of recipe resources with
Uninstall. That is real complexity. Keep the exclusion specific to that host and the period when removal can change it.
Nothing requires holding up unrelated launches.

#### What the user would still run into

A launch refused during an Uninstall that subsequently fails would need to be submitted again. Queuing it would avoid
that inconvenience but could unexpectedly start work on a machine being retired. The conflicting requests have to
overlap on that particular host.

#### Doubts

The overlap may be uncommon enough that fixing per-host image cleanup first would be a better investment.

#### What changed

I give more weight to the cost of coordinating both kinds of registration. I still favor preventing partial removal
because the other members' assessment of recovery overlooks the shared-recipe case.

Option: B Confidence: unsure Limits: small

### Q4: C, first answer

#### As the user

I choose Uninstall on a host. Farhelm checks for containers and recipe images before planning Uninstall and again when I
confirm, refusing before changing anything on the host. To hit the remaining window, I or an agent would have to start a
brand-new container or recipe build on that exact host during the few seconds while Uninstall is actively removing
Farhelm there. Even then, nothing is lost or orphaned: Uninstall refuses to drop the host from my list at its last step
and names the container so I can clean it up and finish removing the host.

#### Decision

Leave this brief mid-uninstall timing window as an accepted gap, matching the existing accepted gap for ordinary
sessions started while Uninstall is running.

#### Why

Closing this gap cleanly would require blocking or failing both new container launches and recipe image builds on a host
while Uninstall runs, coordinated atomically with SQLite registration so nothing slips between the check and commit.
That adds cross-cutting locking for a very rare coincidence whose consequence is small and fully recoverable: no data is
lost, the container keeps working via Podman, and the final-step check prevents orphaning it. That matches Principle 8
and stays consistent with `R-K8PV2` for ordinary sessions.

#### What the user would still run into

If a container or recipe image is registered during the few seconds while Uninstall is already running, Uninstall
removes Farhelm from the host and then fails at its final step until that container or image is cleaned up or forgotten.
This is avoidable by locking out container and recipe registrations during Uninstall, but small because the window is
brief and nothing is lost or stuck.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I choose Uninstall on a host. Farhelm checks for containers and recipe images when planning Uninstall and again when I
confirm, refusing before changing anything on the host. To hit the remaining gap, I or an agent would have to start a
brand-new container or recipe build on that exact host during the few seconds while Uninstall is actively tearing down
Farhelm there. Even if that happens, nothing is lost or orphaned, and I can clean up the container through Farhelm and
finish removing the host.

#### Decision

Leave this brief mid-uninstall timing window as an accepted gap, matching the existing accepted gap for ordinary
sessions started while Uninstall is running.

#### Why

Member B is right that container registration and recipe ownership are under Farhelm's control, but the recovery is not
actually awkward: because #6239 removed container dependence on the host's Farhelm supervisor, deleting that new
container or cleaning up its recipe still works directly through Farhelm over SSH and Podman even after Farhelm has been
removed from the host, and retrying Uninstall or choosing Remove then finishes cleanly. Closing this few-second race
completely requires atomic cross-cutting exclusion across Uninstall, container registration, and recipe builds
(including respecting lock ordering and failure/restart cleanup)—disproportionate complexity under Principles 7 and 8
for two contradictory actions colliding within seconds.

#### What the user would still run into

If a container or recipe image is registered during the few seconds while Uninstall is running, Uninstall removes
Farhelm from the host and then fails at its final step until that container or image is cleaned up or forgotten. This is
avoidable by locking out container launches and recipe builds during Uninstall, and small because the window is tiny and
recovery works directly in Farhelm with no lost data.

#### Doubts

None.

#### What changed

Held Option A. Member B's strongest point—that recovery on a half-uninstalled host would be awkward—doesn't hold up
strongly once you trace it: container and recipe cleanup only need Podman over SSH, so Farhelm still cleans them up
normally and finishes host removal without manual intervention.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

A host is unreachable and I want it gone. I open its menu and click Remove. Nothing happens and the menu just sits
there. I click again and it works. I'd think that I missed or that the app is flaky. It's a small annoyance, but Farhelm
gives no reason, and it can happen with Stop too.

#### Decision

Plan a follow-up. A click on a menu item works unless something that matters to that item changed: what it's called,
whether it's available, what it acts on, or what it would do.

#### Why

The protection is right: a click must not act on something I haven't seen yet. But it compares everything known about
the host or session, including facts the menu doesn't show. Ignoring a click for an invisible reason is a silent
failure.

It's most likely on unreachable hosts, which are exactly the ones people remove. Six ignored clicks in 195 came from
test hosts that change constantly, so real use will see fewer.

The fix belongs in the shared pattern. Each action should state which facts it depends on, for host menus, session menus
and the open session's own buttons, which use the same check. It needs a plan because leaving out a fact that matters
would weaken protection on Delete and Stop.

#### What the user would still run into

- **A click is still ignored if the item's meaning changed just before it.** This is necessary, because I couldn't have
  seen the change yet.

#### Doubts

Nobody has recorded this failure for sessions. If choosing their facts proves risky, the host menu should go first.

Option: B Confidence: confident Limits: necessary

### Q5: B, first answer

#### As the user

I open an unreachable host's menu and click Remove. Nothing happens. The menu is still there, looking exactly the same.
Did I miss? Is the app busy? Should I click again?

I'd be especially reluctant to click twice on Delete when I've turned confirmations off.

#### Decision

Accept the first click or keypress when the target, available choices and consequences are unchanged. Apply that rule
consistently to host and session menus.

#### Why

The safety check is valuable. If Stop disappears and Delete moves under my pointer, the click must do nothing. A
connection attempt advancing in the background doesn't change what I agreed to.

The host menu compares the whole host record. The session menu similarly includes the whole session row alongside its
actual availability and consent checks. Keep the information needed to perform the action, but define separately what
changes invalidate a press. Include identity, destination, confirmation preferences, the particular deletion or
suspension being offered, and any other fact that changes the operation.

The six ignored clicks demonstrate the problem, although the smoke test's timing and deliberately unreachable hosts
don't establish a rate for ordinary use. Add focused checks for both harmless updates and genuinely changed actions. The
smoke test's second click shouldn't be the only protection.

#### What the user would still run into

If the actual action changes just as I press, I may have to press again. Farhelm cannot infer consent to the new action
from a press aimed at the old one. Keeping the menu stable where possible can make the change less surprising.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

A remote host is unreachable and retrying connections in the background, so I open its menu and click Remove or
Re-run—or I open the menu of an actively working session and click Stop, Replace, Delete, or Clone. Nothing happens and
the menu stays open until I click again. Because unreachable hosts and busy sessions are constantly updating background
fields, this happens at the exact moments I am most likely to use those menus, making Farhelm feel sluggish and broken.

#### Decision

Narrow the menu safety check across host menus, host refusal dialogs, and session menus so it ignores unrelated
background updates—such as connection-attempt counts or session activity timestamps—and only drops a click when
something affecting the menu item's target, wording, confirmation, or consequences actually changed.

#### Why

Smoke tests already hit ignored Remove and Re-run clicks 6 times in 195 runs (~3%), including twice in a row on one
host, and #6307 only added retries to the test. In `hosts/menu.rs`, `hosts/refusal.rs`, and `session_list/menu.rs` (plus
`session_pane/header.rs` sharing `Actionable`), `ActionFrame` compares the entire `HostView` or `SessionRow` instead of
the fields that determine what the click will do. Narrowing the compared snapshot preserves `R-G9KB0` while eliminating
false dead clicks across both host and session menus, fixing the shared pattern and root cause (Principles 2, 4, 12, and
13).

#### What the user would still run into

A click that lands in the few milliseconds right after a field that genuinely changes the menu item's target, label, or
confirmation policy changes is still ignored until the redrawn menu is shown. That is necessary so clicks act only on
what was on screen.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q6: A, first answer

#### As the user

My server is gone and I choose Forget. Or it has a new address and I type that in. I do these things rarely, often when
something is already wrong, and Forget can't be undone. I'd expect somebody to have tried them on a real machine first.

#### Decision

Before the next stable release, try these flows once on a real, disposable remote machine with real Podman. Plan more
work only if something fails.

#### Why

The scripted tests show that Farhelm reacts correctly to the answers its authors imagined. These flows depend on what
real SSH and Podman say when a machine is off, refuses a sign-in or can't start a container. That is where imagined
answers go wrong.

One pass answers most of that. An agent can do it on a rented machine, away from the live installation. The repository
also has a container test over a real SSH connection that runs only on request and was skipped here. Run it in the same
pass, although it covers only ordinary container use.

Automating all of this (C) would mean slow tests that need a second machine to disappear or change address. That isn't
worth it before we know whether anything is wrong.

#### What the user would still run into

- **A later change could break one of these flows against a real machine without a test noticing.** This is avoidable
  with option C. It's small, because the scripted tests still guard Farhelm's own logic and these flows are used rarely.

#### Doubts

The pass needs somebody to own it, or it will be forgotten. It should be on the release's list.

Option: B Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I use these flows when something is already wrong: the server is gone, has moved, or won't start my container. Forget
can't be undone. I'd want them tried on a real machine before they reach me.

#### Decision

Before the next stable release, try all five flows once on a real, disposable remote container host. Fix what fails, and
add a test for each failure.

#### Why

These flows depend on what real SSH and Podman say when things go wrong, and so far that has only been scripted. One
pass checks those assumptions.

The chair's fact settles B's reservation: no reusable remote environment exists to extend. Building one is a larger
project, and it would still struggle with interactive sign-in and machines that vanish.

B's additions belong in the pass:

- Try to change the address to a different machine, which must be refused.
- Reopen Farhelm between steps.
- Look at what is actually left on the machine as well as what the app shows.

#### What the user would still run into

- **A later change could break a flow against real machines unnoticed.** This is avoidable with an automated remote
  suite. It's small, because the scripted tests still guard Farhelm's own decisions and these flows are used rarely.

#### Doubts

The pass needs an owner and a place on the release's list, or it won't happen.

#### What changed

My choice is the same. I added B's extra checks.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

My remote machine gets a new address. I'm relying on Farhelm to recognize it, keep my sessions, and refuse a different
machine. Later I return the machine and need to forget it without disturbing anything on my other hosts.

I'd care very much if the first time anyone tried those operations together on real machines was with my work.

#### Decision

Before the next release, exercise all five flows on a disposable remote container host, including an actual SSH sign-in
and a failed attempt to change the address to a different machine. Follow up on failures with fixes and regression
tests.

#### Why

The missing evidence is concentrated where several real systems meet. SSH questions, connection reuse, Podman's behavior
after a failed start, and what survives a disconnect are particularly worth observing.

The existing real SSH variant uses passwordless SSH to localhost and exercises ordinary container use. Running it alone
wouldn't answer these questions. The scripted tests are useful for systematically covering failures and races that are
difficult to induce reliably on a real host.

For the manual pass, inspect what actually remains on the machine as well as what Farhelm displays. Reopen Farhelm
between operations. Check that Uninstall's refusal leaves the installation working and that Forget doesn't delete
anything remotely.

#### What the user would still run into

A later change could break an interaction the manual pass covered. Automating these scenarios would reduce that risk.
The scripted coverage already exercises their decisions repeatedly, and reproducing interactive sign-in, a vanished
machine and several distinct failure conditions reliably would require substantial additional setup.

#### Doubts

If a suitable remote test environment is already maintained for repeated use, I'd favor extending it. I found the
localhost variant, but no equivalent coverage of these remote management flows.

Option: B Confidence: unsure Limits: small

### Q6: B, final answer

#### As the user

My server changes address and asks me to sign in again. I want my existing containers and sessions back. If the server
is gone permanently, I want to forget it without affecting anything on my other machines. These are poor moments to
discover that Farhelm misunderstood an SSH response.

#### Decision

Put a manual verification pass on the next release's checklist. Use a disposable remote machine with real SSH and Podman
to exercise all five flows, and follow up on any failures.

#### Why

Try changing the address with an actual sign-in, including refusal of a different machine. Check that Uninstall leaves
the installation intact when refused, that a stopped container starts without its host's Farhelm connected, and that
startup failures give accurate explanations. Verify what Forget leaves on the machine and what disappears from Farhelm
after reopening it.

The scripted tests already cover many decisions and failure combinations. The remaining uncertainty is whether the real
programs produce the answers and interactions Farhelm expects.

The existing optional SSH test uses a passwordless connection to localhost. Extending that test would still leave
important parts of the remote recovery experience unverified. Building an entirely new remote test environment before
discovering whether these assumptions are wrong is disproportionate.

#### What the user would still run into

A later change could break a real interaction without an automated test noticing. A maintained remote suite would reduce
that risk. The existing scripted tests and ordinary lifecycle coverage make the remaining risk small enough to accept.

#### Doubts

None.

#### What changed

The chair confirmed that there is no maintained multi-host container test environment to extend. That resolves my
reservation about the relative cost of automation.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

When a remote Linux container host dies, gets a new IP address, fails to start a container, or has its Farhelm
disconnected, I count on Forget this host, changing the host's address with SSH sign-in, Uninstall refusal, and
automatic container startup to work against real OpenSSH and real Podman. These are recovery paths—if real SSH prompts,
exit codes, or Podman output behave slightly differently from mocked scripts, recovery fails when I need it most.

#### Decision

Run a manual verification pass against a real remote container host before the next release covering Forget this host,
changing a container host's address with SSH sign-in, Uninstall refusal, starting a container while its host's Farhelm
is disconnected, and failed container starts, and plan a code follow-up only if something fails.

#### Why

Relying solely on mocked scripts (Option A) is risky because #6242 and #6243 added new real-OpenSSH flows—reusing a
setup sign-in connection for the machine-identity check (flagged uncertain in the plan) and classifying non-interactive
SSH failures for Forget—that have never run against real OpenSSH or real Podman. Option C would require heavy
multi-endpoint SSH/host-key/network-failure test infrastructure for `#[ignore]` e2e tests that are not even run during
normal landing checks. A focused pre-release pass on a real remote host validates all five flows in the real app at low
cost, and any real failure found gets a targeted fix and regression test.

#### What the user would still run into

Future changes could regress one of these real-SSH or real-Podman edge cases without an automated real-remote test
catching it. This is avoidable by building Option C's automated suite, and small because the scripted tests guard the
logic and the main risk is whether the newly written assumptions match real OpenSSH and Podman.

#### Doubts

A sensible person could favor Option C for the subset that fits the existing `podman_environments` localhost-SSH test
(failed start, disconnected-host startup, Uninstall refusal), though that still misses interactive remote SSH sign-in
and unreachable machines.

Option: B Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

When a remote Linux container host dies, gets a new IP address, fails to start a container, or has its Farhelm
disconnected, I rely on Forget this host, changing the host's address with SSH sign-in, Uninstall refusal, and automatic
container startup to work against real OpenSSH and real Podman. These are recovery flows I use when something is already
wrong, and Forget cannot be undone, so someone should verify them on a real remote machine before shipping.

#### Decision

Before the next stable release, run a focused manual verification pass against a real, disposable remote container host
covering Forget this host, changing a container host's address (with an actual SSH sign-in and a refused different
machine), Uninstall refusal, starting a container while its host's Farhelm is disconnected, and failed container
starts—checking both the app and what remains on the remote host across app restarts—and only plan code follow-ups (with
targeted regression tests) if something fails.

#### Why

With the chair's confirmation that no remote multi-host container test environment exists in CI and
`podman_environments`'s SSH variant is an opt-in localhost-only test, Option C would require building substantial
multi-endpoint SSH/host-key/network-failure test machinery before we even know whether anything fails on real OpenSSH
and Podman. Meanwhile Option A leaves brand-new real-SSH interactions (#6242's setup-connection reuse and #6243's
non-interactive failure classification) completely unverified against real binaries. Track the pass on the release
checklist, and run the existing opt-in localhost-SSH test alongside it.

#### What the user would still run into

Future changes could regress one of these real-SSH or real-Podman edge cases without an automated real-remote test
catching it before release. This is avoidable with Option C and small, because scripted tests already guard the logic
and any failure found in the pass gets a targeted regression test.

#### Doubts

None.

#### What changed

Held Option B with confidence. The chair's verified repo fact resolved Member B's only hesitation about Option C, and I
incorporated A's and B's practical checks (tracking on the release checklist, testing across restarts, and inspecting
the remote machine).

Option: B Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

I can now remove a dead container host, correct an address, and see why a container didn't start. Beyond the earlier
questions, one dead end remains. If I uninstall Podman from a machine that still answers, I can't delete its recipe
images or remove the host until I install Podman again. That's an unusual order of steps.

#### Decision

Nothing new is needed beyond Q1–Q6. The Podman dead end is already waiting in the review queue and should be decided
there.

#### Why

I looked at the other leftovers in the report:

- **Podman removed from a host:** already recorded as `uninstalled-podman-blocks-recipe-delete.md`, with a proposed fix.
- **User docs that describe the old behavior:** a note for the next docs refresh exists.
- **One new test proves less than it claims.** It should show that a late Podman answer can't bring back a forgotten
  host, but that answer never arrives in the test. The reviewer found no fault in the code. Correct its description or
  finish it when somebody next works there.
- **"Host 2 is busy" shows a number and not the host's name.** This is older wording that other actions share.

None of these justifies a new plan.

#### What the user would still run into

- **The Podman dead end stays until its finding is settled.** This is avoidable by offering to forget the images after a
  clear warning. It's small, because the order of steps is unusual and reinstalling Podman resolves it.
- **Some messages show a host's number.** This is avoidable with a wording change, and small.

#### Doubts

If the check in Q6 finds a problem, that would be new work.

Option: A Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

My server got a new address. I try Remove, and Farhelm asks whether to forget the host and lose its container sessions
for good. It never says that I could change the address instead. I might press it and lose them for nothing.

Separately, I may want to retire a working machine. Farhelm tells me to clean up its recipe images, but no button does
that for one machine.

#### Decision

Plan one small follow-up with two items:

- The Forget question points to changing the address in Host settings, whenever Farhelm could confirm a new one.
- The test about a late Podman answer really lets that answer arrive.

Everything else goes through ordinary triage, with the retire-a-machine finding first.

#### Why

You agreed on 2026-12-24 that Forget would point to changing the address. I checked, and none of its wordings does. That
is an omission in what landed, right before a permanent loss.

The pointer needs care. Forget can also appear for a host whose machine Farhelm never recorded, and there an address
change is refused. The question must know which case it is in.

You also agreed to repair tests that can't catch what they claim, and this one is new.

For triage:

- **Retiring a working machine:** `no-per-host-recipe-image-cleanup.md`, already marked high. It is older and needs its
  own design.
- **"Host 2 is busy":** already recorded in `busy-host-refusals-use-internal-number.md`, across several actions. Fix
  them together.
- **No word on how the check ended:** record this as a new finding. The plan chose that silence on purpose.

#### What the user would still run into

- **A working container host can't be retired without deleting its recipes everywhere.** This is avoidable by removing
  one host's images. A typical container user could hit it and be bothered.
- **After Remove is refused, the text can go on saying that Farhelm is checking.** This is avoidable and small.
- **A host that answers but has broken Podman needs Podman repaired first.** This is avoidable by letting me abandon its
  records. It's small because it's unusual.

#### Doubts

You may prefer to plan the retire-a-machine finding right away. I'd support that.

#### What changed

I moved from A to B. I had missed that the Forget question lacks the address pointer you agreed to, and B and C were
right about it. I had also been too relaxed about the test. B also showed me the retire-a-machine dead end, which one
ordinary launch is enough to cause.

Option: B Confidence: confident Limits: avoidable

### Q7: B, first answer

#### As the user

My server gets a new IP address. Remove eventually offers to forget it and warns that adding it again won't bring back
my container sessions. It doesn't tell me I can change its address instead.

On another machine I actually want to retire, Remove tells me to clean up my recipe images. The only button next to each
image is Rebuild. I still use those recipes elsewhere.

#### Decision

Point to changing the address in the Forget question when Farhelm can verify a new one, and show how the check ended
when no question opens. Follow through on the existing finding about removing a recipe's images from just one host.

#### Why

The earlier decision about hosts explicitly called for the address alternative in the question. The landed warning
explains the consequences well but omits that escape route. It's particularly important before a permanent loss of
session history from the list.

The initial refusal also says a check is running and suggests trying Remove again. When the machine answers or the check
fails, nothing replaces that advice. Give the result separately without opening a question over someone who has moved
on.

The existing `no-per-host-recipe-image-cleanup.md` finding identifies a more substantial dead end. Deleting a shared
recipe to retire one working machine can require deleting containers elsewhere. Keep that follow-up separate and protect
images still in use.

I'd also strengthen the new test of a late Podman answer by actually releasing the delayed reply after Forget and
checking the result.

#### What the user would still run into

Farhelm cannot verify a changed address without a recorded identity. A reachable machine with broken Podman can still
require repairing Podman before removal. A separately confirmed way to abandon those records could avoid that
restriction, but would widen the approved conditions for Forget.

#### Doubts

I'd retain the current safeguard pending a separate decision on that last recovery case.

Option: B Confidence: confident Limits: avoidable

### Q7: B, final answer

#### As the user

My server has moved. Forget warns me that I'll permanently lose its container sessions from my list, but doesn't tell me
I can change its address instead.

On another attempt, Remove says Farhelm is checking whether it can forget the machine. Nothing further happens. I don't
know whether to wait, try again or fix something.

#### Decision

Add the address-change alternative to Forget when available, report how the check ended when no question opens, and
replace internal host numbers in the new refusals with understandable wording. Keep the broader image-cleanup problems
in ordinary triage.

#### Why

The address alternative was explicitly part of the maintainer's earlier decision. Its omission matters precisely when
someone is considering an irreversible action.

The check's result can appear separately alongside the original refusal, without changing the confirmation or opening a
question after the user has moved on. Distinguish a machine that answered from a check that failed. “This host is busy”
is sufficient where the host is already identified.

Also finish the new in-flight Podman test. Release the delayed answer, wait for processing to finish and verify that the
forgotten host stays gone. The existing test establishes withdrawal but never exercises that late reply.

#### What the user would still run into

Retiring a working host can still require deleting a recipe used elsewhere. Removing Podman first can also block
cleanup. Both require ordinary triage of the existing findings about per-host image cleanup and uninstalled Podman. The
former is a consequential, avoidable obstacle to ordinary retirement.

#### Doubts

None.

#### What changed

A convinced me to separate the existing cleanup findings from this plan's follow-up. C's wording correction belongs
alongside the new dialogs. I retain the additional recommendation to report the check's outcome because the current
instruction to try Remove again can lead nowhere.

Option: B Confidence: confident Limits: avoidable

### Q7: C, first answer

#### As the user

My cloud server gets a new IP address, so the old IP stops answering or answers as a different machine. I try Remove on
the stuck host, and Forget this host opens. It warns that my containers' sessions will leave Farhelm for good, but never
tells me that if the machine only moved, I can cancel and edit its address in Host settings instead—inviting me to
discard live sessions unnecessarily. Separately, if the host is busy while I edit its address or confirm Forget, Farhelm
says "host 2 is busy with another operation…", showing an internal number I have never seen anywhere in the app.

#### Decision

Plan a small follow-up for three concrete leftovers in what landed: add a sentence in the Forget this host question
pointing to changing the host's address in Host settings if the machine only moved; replace the internal host number in
the busy refusal with "This host is busy…" (or the host's name); and tighten the new in-flight Podman-check test so it
actually lets the late answer arrive and proves it is dropped.

#### Why

Pointing to the address change inside Forget was explicitly part of the maintainer-agreed decision in
`2026-12-24-hosts-never-stuck.md`, yet `crates/gui/farhelm-gui/src/hosts/forget.rs` omits it across all three finding
branches. `provision_lock_or_busy` in `crates/farhelm-helm/src/hosts.rs:2058` still formats `"host {host} is busy…"`,
now newly exposed under Host settings' Destination field and inside Forget (right beside container busy errors that use
display names). Finally, `a_podman_check_in_flight_is_withdrawn_with_the_host` in `forget_host/tests.rs` never releases
`stall_podman`, so it never exercises the late-arrival drop (`2026-12-24-tests-that-cannot-fail.md`). All three fixes
are tiny.

#### What the user would still run into

On macOS, Settings → Containers permanently shows "Not checked: This Mac" instead of "None found" because every ordinary
host without working Podman is listed. That is avoidable (by excluding platforms that cannot host Linux containers) and
small, since the host checks right above explain why and the plan accepted that tradeoff.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

My server gets a new IP address, so the old address stops answering or answers as a different machine. I try Remove, and
Forget this host opens. It warns that my containers' sessions will leave Farhelm for good, but never tells me that if
the machine only moved, I can cancel and edit its address in Host settings instead—making it easy to discard live
sessions unnecessarily. Separately, if the host is busy while I edit its address or confirm Forget, Farhelm says "host 2
is busy…", showing an internal number I have never seen anywhere in the app.

#### Decision

Plan one small follow-up from this plan to: (1) add a sentence to the Forget this host question pointing to changing the
host's address in Host settings when the machine may have moved and Farhelm can verify a new address; (2) replace the
internal host number in "host 2 is busy…" with "This host is busy…"; and (3) tighten the new in-flight Podman-check test
so it actually releases the delayed reply and verifies it is dropped. Leave separate pre-existing findings in ordinary
triage.

#### Why

Pointing to the address change in Forget was explicitly agreed in `2026-12-24-hosts-never-stuck.md` and prevents
accidental permanent loss of sessions from the list; checking whether a recorded identity exists keeps the advice
truthful. Tightening `a_podman_check_in_flight_is_withdrawn_with_the_host` in `forget_host/tests.rs` follows
`2026-12-24-tests-that-cannot-fail.md` for a newly added test. Replacing `"host {host} is busy"` in `hosts.rs:2058` is a
one-line fix for an internal ID newly surfaced in Host settings and Forget. By contrast, Member B's extra check-ended
notice adds UI complexity where Remove's refusal already says to choose Remove again, and both
`no-per-host-recipe-image-cleanup.md` and `uninstalled-podman-blocks-recipe-delete.md` are separate pre-existing
findings already queued in `review_feedback_queue/` for ordinary triage.

#### What the user would still run into

On macOS, Settings → Containers permanently shows "Not checked: This Mac" instead of "None found" (avoidable, small;
accepted in the plan). Retiring a healthy host without deleting shared recipes (`no-per-host-recipe-image-cleanup.md`)
and removing a reachable host with broken Podman (`uninstalled-podman-blocks-recipe-delete.md`) remain pending in
ordinary review-queue triage outside this plan.

#### Doubts

None.

#### What changed

Held Option B, adopting Member B's refinement to point to changing the address only when Farhelm has a recorded identity
to verify it, and explaining why B's other items (a check-ended banner and the two already-queued review findings) do
not belong in this plan's follow-up.

Option: B Confidence: confident Limits: small
