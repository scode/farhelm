# Follow-ups after aligning written rules for hosts, sandboxes, the Mac app, and dictation

- Outcome: tentative
- Reserved: yes, Q2 concerned whether to narrow a maintainer-confirmed product promise on automatic-update isolation,
  though the council recommends keeping the promise intact in code
- Asked by: landed-plan review of rules-hosts-and-app
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work updated twenty-one written product rules (Farhelm's internal behavior specifications) across remote hosts,
cloud sandboxes, the Mac installer, desktop window placement, and Mac dictation so they match Farhelm's current behavior
without changing how the app runs, and added a written rule for the Linux title bar. Eight follow-up questions came out
of reviewing these changes:

1. **With Tailscale turned on for an SSH host, SSH settings using the `%h` host-name placeholder expand to the Tailscale
   IP address instead:** When Tailscale is enabled for an SSH host, Farhelm replaces the host's connection address with
   its Tailscale IP address while still passing the host's name so ordinary `Host` blocks keep matching. Farhelm already
   accepts that SSH `Match host` rules are skipped under that setup. The same mechanism causes SSH settings that use the
   `%h` placeholder for the host's name (such as a per-host SSH key or certificate path) to expand to the Tailscale IP
   address instead, which can make SSH sign-in fail even inside an ordinary `Host` block. Writing out an explicit path
   or switching to `%n` (the name as entered in Farhelm) avoids the problem. Should Farhelm accept and document this
   limitation alongside the `Match host` note, change how it connects over Tailscale so the host name stays intact
   (lifting both limits), or leave both the behavior and written rules as they are?
2. **Background automatic updates share the four-slot host-check limit with user-started host actions:** Once a
   background automatic host update starts running, it has its own separate capacity so it cannot starve host setups,
   manual updates, or uninstalls that you start yourself. However, every one of those actions starts with a host check,
   and all host checks—including automatic updates' checks and checks that resume automatically after you sign in to a
   host—share a single four-slot limit. Because waiting for a check slot counts against the twenty-second reply
   deadline, slow background checks can delay or time out a user-started host setup, manual update, or uninstall.
   Farhelm's written product rules currently promise that automatic updates cannot starve user-started setups, manual
   updates, or uninstalls without qualifying that host checks share the four-slot limit. Should Farhelm narrow the
   written rules to promise isolation only for the update runs themselves (narrowing a product promise the maintainer
   already confirmed), give automatic updates' host checks their own separate budget in the app so they never hold up
   user-started actions, or leave both the app and the written rules as they are?
3. **Custom Linux title bar and Mac title-bar dragging stop responding while a modal dialog is open:** On Linux desktops
   where Farhelm draws its own window title bar, opening any modal dialog causes the title bar to ignore dragging,
   double-clicking, minimize, maximize, and close clicks so the window appears stuck until the dialog is closed. On
   macOS, dragging the window by its title bar is similarly blocked while a dialog is open. Should Farhelm accept that
   the title bar stays unresponsive behind dialogs, wait until before a Linux release to decide, or fix it so the Linux
   title bar buttons and window dragging on both Linux and Mac keep working while a dialog is open (keeping the app
   controls behind the dialog blocked)?
4. **Mac uninstall misses an open app started with both a developer program override and a custom data folder:** On
   macOS, uninstalling Farhelm checks for running app instances so it does not remove the installed app while it is
   open. However, if a developer launches the installed Mac app from a terminal with both a developer setting pointing
   it at an alternate Farhelm program and a separate custom data folder, uninstall does not detect that running instance
   and removes the installed app while the window is still open. Uninstall still ends no sessions and deletes no user
   data, though how that open window behaves after its app files disappear has not been observed. Should Farhelm defer
   the decision, accept and document this developer-only limitation now (advising developers to quit first), or change
   the installed Mac app so it always registers itself as running even under that override?
5. **Outdated written rule still says a stalled microphone can keep a cloud sandbox billing indefinitely:** This has no
   visible effect on users today: Farhelm already stops a dictation recording after five seconds if the microphone stops
   delivering audio (distinct from a working microphone delivering silence during a normal pause in speaking), keeps any
   speech already recorded, and releases the cloud sandbox hold so normal idle sleep resumes. However, a written sandbox
   rule still states as an accepted limit that a microphone stalling mid-recording can keep a cloud sandbox awake and
   billing indefinitely. Should Farhelm defer updating the rule, update the written rule now to match the five-second
   cutoff already enforced in the app, or leave the written rule as it is?
6. **Maximizing the window within about one second of the very first launch is not remembered:** To avoid saving
   mid-animation window sizes while a window is zooming, Farhelm waits about one second before recording an ordinary
   unmaximized size. If you maximize the Farhelm window within that first second on the very first launch and quit
   without ever returning it to an ordinary size, Farhelm has no ordinary size recorded yet and does not remember to
   reopen maximized next time—and maximizing immediately again on subsequent launches repeats the same failure until you
   leave it unmaximized for more than a second once. Should Farhelm leave this as it is, or record the initial ordinary
   window size on first launch so immediate maximizing is remembered on every launch?
7. **Three Mac installer refusal messages still say "nothing was changed" after clearing leftovers:** When the Mac
   installer refuses to install because an unexpected symlink, file, or folder stands inside the installed Mac app,
   three refusal messages printed in Terminal—and the matching log message recorded when the updater checks the same
   installed app—still end with "nothing was changed." If an earlier install had been interrupted, the installer
   actually cleared temporary files from that interrupted run or restored the previous app it had set aside before
   printing that refusal (while touching no user data and installing nothing new). Should Farhelm leave the wording as
   it is, or change "nothing was changed" to "nothing was installed" in those three refusal messages and the matching
   updater log line?
8. **Anything else needed after aligning these written rules:** Beyond items 1 through 7, does anything else across
   these written-rule updates need a fix, follow-up, or decision?

## As the user

1. I keep a separate SSH key or certificate for each host using `%h` in my SSH settings to stand for the host's name.
   Connecting from a terminal works, and my settings use an ordinary `Host` block, so when I turn on Tailscale for that
   host in Farhelm and sign-in suddenly fails, I am puzzled: nothing tells me that Farhelm replaced the connection
   address with the Tailscale IP address. Most people do not build SSH key paths with `%h`; anyone who does finds out as
   soon as they turn Tailscale on, can turn it back off, and can switch to an explicit path or `%n` once they know why.
2. I open Farhelm right after an upgrade while several hosts need updating. Farhelm starts checking them in the
   background for automatic updates, and at the same time I press **Update all**, **Add host**, or **Uninstall** on a
   reachable host. Instead of starting promptly, my check sits waiting behind slow background checks—and because waiting
   for a free check slot counts against the twenty-second reply deadline, Farhelm can tell me my reachable host failed
   to answer and make me try again. Waiting behind other updates I started myself makes sense; having background
   maintenance make a healthy host time out is confusing and frustrating.
3. I open **New session**, **Add host**, **Settings**, or **Send feedback**, and then need to read a hostname, path, or
   error message from a window behind Farhelm. I grab the top of the Farhelm window to slide it aside, and nothing
   moves, so I have to close the dialog (risking losing what I typed), move the window, and reopen it. On Linux desktops
   where Farhelm draws its own title bar, Minimize, Maximize, and Close also ignore clicks while the dialog is open,
   making the app look frozen.
4. No ordinary Farhelm user would run into this. It takes a developer launching the installed Mac app from a terminal
   with both a developer setting pointing it at an alternate Farhelm program and a separate custom data folder, and then
   running uninstall from another terminal without quitting that window. Even then, uninstall ends no sessions and
   deletes no user data; if the open window misbehaved after its app files disappeared, the developer who ran both
   overrides and uninstall would know why and quit it.
5. I would never notice anything wrong today. If my microphone stops delivering audio while I dictate into a cloud
   sandbox session, Farhelm already stops after five seconds, tells me what happened, keeps what I said so far, and
   releases the sandbox hold so it can go back to sleep normally. I would only care if someone later trusted the
   outdated written rule and removed that five-second protection, letting a stalled microphone keep a sandbox billing
   indefinitely.
6. I like to maximize apps the moment they open (by habit, shortcut, or a window-manager rule). I open Farhelm for the
   first time, maximize it right away, work for hours, and quit. The next time I open Farhelm, it opens small again.
   Because Farhelm never saw an ordinary size for a full second, maximizing right away on the second and third launches
   repeats the exact same failure until I happen to leave it unmaximized for a second—something nothing in Farhelm tells
   me to do.
7. An earlier Mac install was interrupted, so I run the installer again in Terminal. It clears old temporary files or
   puts my previous app back in Applications, then refuses to install because an unexpected file or symlink is inside
   the app, and tells me "nothing was changed." When I am already recovering from an interrupted install and reading
   closely—especially if the old app just reappeared in Applications—being told nothing changed makes me doubt whether I
   can trust the installer's account of what happened, whereas "nothing was installed" is plain and accurate.
8. Nothing in how Farhelm runs changed with these rule updates, so I notice nothing new today. Two underlying safeguards
   already work in the app: if I press **Update** on a host that is not answering, and before installation begins the
   host comes back online running a compatible Farhelm that identifies itself as a different machine, Farhelm catches
   the wrong identity before installing and stops; and when an agent asks me to approve editing or removing a host and
   the host changes in Farhelm before that approval runs, renaming the host does not break an approved removal while
   pointing the host at a different machine blocks an approved edit. I would only be hurt if a future change quietly
   broke one of those safeguards because a written rule overstated the gap or an automated check did not cover those
   approval cases.

## Decision

1. **With Tailscale turned on for an SSH host, SSH settings using the `%h` host-name placeholder expand to the Tailscale
   IP address instead — confident:** Accept this limitation and document it alongside the existing `Match host` note in
   both Farhelm's written rules and the public documentation for Tailscale hosts, recommending an explicit key path
   first and noting `%n` (the name entered in Farhelm) as another workaround. Changing how Farhelm connects over
   Tailscale so SSH keeps the original host name (lifting both the `%h` and `Match host` limits) was turned down because
   it would require routing every Tailscale SSH connection through an extra helper command instead of connecting
   directly, adding risk and complexity to working connections for a rare SSH configuration pattern. Leaving the written
   rules silent was turned down because anyone who hits this after moving settings out of a `Match host` block needs an
   explanation they can find.
   - _Limits:_ Sign-in fails for a Tailscale-enabled host whose SSH settings build a key or certificate path using `%h`
     until the user switches to an explicit path or `%n`. This limit is avoidable—routing Tailscale connections through
     an extra helper command would leave the host name untouched—and small because few SSH configurations use `%h` for
     key or certificate paths, the failure happens immediately when Tailscale is turned on, and the workaround is
     permanent.
2. **Background automatic updates share the four-slot host-check limit with user-started host actions — confident:**
   Give automatic updates' host checks their own separate multi-slot budget—covering both the background scan (which
   checks one host at a time) and checks that resume automatically after you sign in to a host, so a slow scan check
   cannot stall resumed sign-in checks either—while keeping all four user-started check slots free. Narrowing the
   written product rules to exempt host checks from the isolation promise was turned down because waiting for a free
   check slot counts against the twenty-second reply deadline, and **Update all** launches four checks at once assuming
   those four slots are free; even a single slow background check can push a reachable host over the timeout and report
   a false failure right after an upgrade, while adding a separate check budget mirrors the separation automatic updates
   already have once running and keeps the confirmed product promise intact. Leaving the app and rules out of step was
   turned down because the promise would stay quietly broken.
   - _Limits:_ None from background automatic updates. Multiple host checks started by the user at the same time still
     share their own four-slot limit and can delay one another against slow hosts; this existing shared limit across
     multiple hosts is avoidable (by allowing more simultaneous checks or changing how queued checks are timed) and
     small, and is separate from automatic-update isolation.
3. **Custom Linux title bar and Mac title-bar dragging stop responding while a modal dialog is open — confident:** Fix
   this so the custom Linux title bar (dragging, double-clicking, and Minimize, Maximize, and Close) and Mac title-bar
   dragging keep working while a modal dialog is open, while keeping underlying app controls in the window blocked.
   Dragging, double-clicking, minimizing, and maximizing leave open dialogs and typed input intact, and Close performs
   the ordinary window-close action; when quick-dismiss popups such as the quick switcher or shortcut list are open,
   dragging or clicking the title bar moves or controls the window rather than dismissing them. Accepting an
   unresponsive title bar was turned down because needing to move Farhelm aside to read another window while filling in
   a dialog happens in everyday use on Mac today, and on Linux a dead title bar looks like a frozen app. Waiting until
   before a Linux release to decide was turned down because Mac users already run into blocked title-bar dragging today
   and the answer is clear now.
   - _Limits:_ None. App buttons and tabs behind the dialog remain blocked while a dialog is open, which is expected
     modal dialog behavior rather than a limit.
4. **Mac uninstall misses an open app started with both a developer program override and a custom data folder —
   confident:** Accept this developer-only limitation now and record it in the uninstall rules with advice for
   developers running the installed app that way to quit it before uninstalling. Changing the installed Mac app to
   always register itself as running even under that override was turned down because the override deliberately lets
   developers point the installed app at another build independently of its bundled program, and reversing it would
   complicate a developer-only tool for a scenario no ordinary user encounters. Deferring the decision was turned down
   because the facts are already clear.
   - _Limits:_ A developer who starts the installed Mac app with both a developer setting pointing it at an alternate
     Farhelm program and a separate custom data folder, and then runs uninstall from another terminal without quitting
     that window, will have the installed app removed while the window stays open (leaving sessions and user data
     intact, though how the open window behaves afterward has not been observed, and the developer may have to quit and
     reinstall). This limit is avoidable—the installed Mac app could always mark its own installation as in use—and
     small because no ordinary user ever sets both developer overrides.
5. **Outdated written rule still says a stalled microphone can keep a cloud sandbox billing indefinitely — confident:**
   Update the written sandbox rule now to match the five-second stalled-microphone cutoff already enforced in the app
   (including that already-recorded speech is kept, the sandbox hold is released so ordinary idle sleep resumes, and
   normal pauses in speaking are unaffected because a working microphone still delivers sound data). The app itself does
   not change. Leaving the rule outdated was turned down because an inaccurate written rule that claims indefinite
   billing is accepted risks someone later removing the five-second safeguard; deferring the update was turned down
   because the behavior is already verified and the correction is a few lines of text.
   - _Limits:_ None from the rule update. Speech the microphone never delivered cannot be recovered, and a working
     microphone that delivers silence keeps recording during a normal pause in speaking (both necessary).
6. **Maximizing the window within about one second of the very first launch is not remembered — confident:** Record the
   window's initial ordinary size on first launch (falling back to Farhelm's safe default size if the window opens
   already maximized) so that maximizing immediately—even within the first second—is remembered on every launch, while
   keeping the one-second delay that prevents saving mid-animation sizes during window zooming. When the user later
   unmaximizes, Farhelm restores to that ordinary default size until they choose another normal size. Leaving this as it
   is was turned down because the problem does not happen only once: until a window has stayed unmaximized for a full
   second, someone who habitually maximizes apps on open (or uses a window-manager rule) hits the exact same amnesia on
   every launch with no clue that waiting one second would fix it, whereas reusing Farhelm's existing initial and safe
   fallback size is a tiny change.
   - _Limits:_ None specific to immediate maximizing. When the user first unmaximizes a window that has never had a
     custom normal size, it restores to the ordinary default size, which is expected since no other size was ever chosen
     (existing rules for changed displays and unusable saved positions still apply).
7. **Three Mac installer refusal messages still say "nothing was changed" after clearing leftovers — confident:** Change
   "nothing was changed" to "nothing was installed" in the three Mac installer refusal messages and the matching updater
   log line, keeping the rest of each message's explanation and advice intact (and leaving other refusal messages that
   run before any cleanup untouched). Leaving the wording as it is was turned down because "nothing was changed" is
   untrue right after clearing temporary files or restoring a previous app from an interrupted install, while replacing
   one word in four places is trivial and accurate in every case.
   - _Limits:_ The refusal message does not list individual temporary files that were cleared or say explicitly whether
     a previous app was restored. This limit is avoidable—the installer could track and report each recovery step—and
     small because the user only needs accurate instructions on what to fix before retrying, and most refusals happen
     without a prior interrupted install.
8. **Anything else needed after aligning these written rules — tentative:** Recommendation: make one small follow-up
   that corrects one remaining overstated sentence in the written rule for updating an unreachable host (all three
   members agreed: the rule still says a wrong machine can only be noticed at the very end of the update, even though
   Farhelm already checks identity and stops before installing if a compatible Farhelm answers during the check right
   before installation, so the sentence should apply only when identity still cannot be verified then) and adds two
   missing automated checks for agent host-approval safeguards—confirming that an approved removal still proceeds after
   the host is renamed, and that an approved edit is refused if the host is pointed at a different machine (two of three
   members recommended including these two checks alongside the wording fix, while the third recommended waiting until
   that area next changes). The app itself does not change. Leaving the overstated sentence uncorrected was turned down
   unanimously because it contradicts both the app and a related rule on an important safety check. Leaving the two
   checks out of this follow-up (the third member's view) was turned down by the majority because checking that an edit
   is refused after a destination change protects what your approval authorizes and both checks are cheap to add
   alongside the wording fix; conversely, adding those checks as a separate change on their own was turned down because
   they would not justify separate work without the wording correction. No other follow-up is needed.
   - _Limits:_ None from these follow-ups. The already-accepted limits when an unreachable host remains unidentifiable
     stay unchanged. If the two automated approval checks are deferred until that area next changes (as the third member
     prefers), a future change to agent host approvals has slightly less automated protection in the meantime (avoidable
     by adding them now; small because the app already enforces both safeguards and existing checks already cover the
     core approval logic and the opposite combinations—refusing removal after a destination change, and refusing edits
     after other displayed details change).

## Why

1. **Tailscale `%h` expansion:** Users whose SSH config templates key or certificate paths with `%h` hit sign-in failure
   as soon as Tailscale mode is turned on, because `crates/farhelm-helm/src/ssh/tailscale.rs` passes
   `-o HostName=<tailscale-ip>`. Member A verified with OpenSSH that `%h` expands to that passed IP while `%n` stays the
   entered name (so an explicit path is safer than `%n` when SSH config aliases a short name to a longer one, and
   proxy/ControlPath uses of `%h` are already overridden by Farhelm). Because OpenSSH has no separate connect-address
   option, keeping the original `HostName` for direct TUN-mode connections would require routing every Tailscale
   connection and shared master through a custom `ProxyCommand` helper subprocess. That connection-path risk and
   complexity is disproportionate for an uncommon SSH config pattern, especially given the maintainer's 2026-12-24
   acceptance of the same root cause for `Match host` (`R-4B4CD`). Recording `%h` alongside `Match host` in `R-4B4CD`
   and the pending Tailscale docs note under `website/docs-notes.d/` gives affected users a permanent workaround at
   negligible cost.
2. **Automatic updates sharing host-check slots:** In `crates/farhelm-helm/src/provisioning/service.rs`,
   `automatic_run_slots` already isolates running automatic updates from `run_slots`, while all planning checks share
   `plan_slots` (`MAX_CONCURRENT_PLANS` of 4). Member B verified in `crates/farhelm-helm/src/provisioning/http.rs` and
   `crates/gui/farhelm-gui/src/hosts/update.rs` that waiting for a planning slot counts against the 20-second
   `HOST_REPLY_BOUND`, and **Update all** paces itself to four concurrent planning requests assuming all four slots are
   available. Right after an upgrade—when automatic updates scan hosts and the user is most likely to click **Update
   all** or add a host—even a single slow background check (or resumed checks after automatic sign-ins settle) can push
   a user's fourth check past 20 seconds and falsely report a timeout on a healthy host. Adding a separate
   `automatic_plan_slots` semaphore in `service.rs` (sized so resumed post-sign-in checks do not expire behind a slow
   sequential scan, e.g., matching `MAX_CONCURRENT_PLANS`) and wiring the two call sites in `automatic.rs` takes roughly
   25 lines plus a test, keeping the maintainer-confirmed promise in `R-5PK8W`, `R-R4XDT`, and `R-WWEPC` intact instead
   of narrowing three rules.
3. **Title bar blocked behind modal dialogs:** Blocking window dragging behind modals is an everyday usability bug on
   macOS today (where the native traffic-light buttons already work behind dialogs, making the dead drag strip
   inconsistent) and makes the window appear hung on GNOME, whereas KDE's compositor title bar already keeps working. In
   `crates/gui/farhelm-gui/src/layers.rs`, modal veils cover the full window even though they already compute
   `linux_title_bar::bar_height(window)` to position dialogs below the Linux bar. Starting the veil below the bar on
   Linux (keeping its buttons non-focus-stealing) and handling drags on the top title-band strip of the veil on
   macOS—without activating underlying session controls or dismissing dismiss-on-outside-press dialogs such as the quick
   switcher or shortcut list—is a focused fix that also resolves the `open-question:` in `R-8DCBW` and clears
   `review_feedback_queue/open-dialog-freezes-window-bar.md`.
4. **macOS uninstall with dual developer overrides:** No ordinary Finder launch triggers this: a developer must set both
   `FARHELM_DESKTOP_FARHELM` (pointing outside the bundle) and an unrecognized custom data folder
   (`FARHELM_DESKTOP_STATE_DIR` / `XDG_STATE_HOME`), then run uninstall from another shell without quitting that window.
   In `crates/farhelm-desktop/src/bundle.rs`, `R-NZQBG` and its test deliberately skip holding the bundle version lock
   under `FARHELM_DESKTOP_FARHELM` so developers can swap in a custom `farhelm` binary even when the bundled binary is
   missing. Reversing `R-NZQBG` (or adding separate bundle-only lock tracking) adds complexity solely for a
   developer-only override where uninstall already instructs the operator to quit first, ends no sessions, deletes no
   user data, and leaves the external developer supervisor running. Recording the limitation in
   `CONTRACT/install-local.md` (`R-VXAVN` / `R-KRH2Q`) and clearing
   `review_feedback_queue/uninstall-misses-app-with-override.md` settles it cleanly.
5. **Outdated silent-microphone sandbox rule:** Members verified in `crates/farhelm-desktop/src/voice.rs` and
   `crates/gui/farhelm-gui/src/voice/controller.rs` that the Mac recorder already stops with
   `"The microphone stopped delivering audio."` after five seconds with no new audio buffers (distinct from a working
   microphone delivering silent samples during a speaking pause), keeps already-recorded speech, and immediately drops
   the capture so the sandbox wake hold ends and the ordinary idle timer resumes. Leaving the old "accepted indefinite
   billing" claim in `CONTRACT/environments-sandbox-sessions.md` (`R-AM9XZ`) contradicts the implementation and invites
   future regressions. Updating a few lines in `R-AM9XZ` and clearing
   `review_feedback_queue/rule-says-silent-microphone-unnoticed.md` follows the maintainer's 2026-12-24 ruling
   (`product-council/decisions/2026-12-24-wrong-written-rules.md`) at negligible cost.
6. **Immediate first-launch maximize forgotten:** In `crates/farhelm-desktop/src/window_state.rs`, `FrameKeeper::apply`
   skips saving window state whenever `self.normal` is still `None` after `LoadedWindowState::Missing`. Because quitting
   after an immediate maximize leaves the state file missing, the failure repeats on every subsequent launch for users
   who routinely maximize on open (or use window-manager rules) until they happen to leave the window unmaximized past
   the one-second `SETTLE` timer. `FrameKeeper::placement` already computes `safe_fallback(monitors, initial_size)` for
   unusable saved state, and `follow_frame` reports the opening frame before any zoom starts; seeding `self.normal` from
   the opening/safe-fallback frame (~5 lines plus a unit test) preserves the one-second macOS zoom-animation debounce
   and aligns with `R-PQG7D`.
7. **Mac installer "nothing was changed" refusal wording:** In `crates/farhelm-supervisor/src/installation/install.rs`,
   lines 325, 478, 502, and 510 run after leftover cleanup and set-aside app restoration, so "nothing was changed" can
   be literally false right when a user is recovering from an interrupted install (whereas line 257 runs before any
   cleanup and stays true). Changing four string literals to "nothing was installed" (plus any matching test assertions)
   requires zero new logic, is true in every case, and follows the maintainer's 2026-12-24 ruling
   (`product-council/decisions/2026-12-24-messages-tell-the-truth.md`).
8. **Remaining items after `rules-hosts-and-app`:** Checking all fourteen landed commits, the plan report, and the code
   confirmed that all 21 findings are settled, the three docs notes sit under `website/docs-notes.d/`, and the unrelated
   test flake (`github_checkout_dispatch_paths_preserve_authority_and_require_configuration`) is already recorded in
   `FLAKES.md`, `TODO.md`, and `deflake/known-flakes.txt`. However, Member B caught a genuine contradiction in the newly
   edited `R-0AYHN` (`crates/farhelm-helm/src/provisioning/CONTRACT.md`): it states unqualifiedly that only the end of
   the run can discover a wrong identity, whereas `ProvisioningService::revalidate`
   (`crates/farhelm-helm/src/provisioning/service.rs:3763–3783`) and `R-1NQV8` verify `expected_identity` before
   installation whenever a compatible supervisor answers during the final check. Qualifying that one sentence is a tiny
   correction of the exact kind this plan targeted. Separately, the report noted two missing complementary unit tests in
   `crates/farhelm-helm/src/agent_requests.rs` (allowing host removal after rename, and refusing host edit after
   retarget). Members A and C favored including both tests alongside the `R-0AYHN` wording fix using the existing
   `allow_with_a_gui_write_at_the_gate` helper because edit-after-retarget guards an approval trust boundary and both
   are cheap; Member B moved to let the two tests wait until that area next changes because the existing tests already
   cover the shared locking machinery and the reverse cases.

## Where the members differed

- **Q1 (`confident`, Option A):** All three members agreed confidently from round 1 to accept the `%h` limitation and
  document it alongside `Match host` with explicit-path and `%n` workarounds (A emphasized recommending an explicit path
  first since `%n` stays the entered alias).
- **Q2 (`confident`, Option B; reserved):** In round 1, A chose Option A (`unsure`, arguing the background scan uses at
  most one slot and narrowing the rules matched the December 24 adjustment), B chose Option B (`unsure`, pointing out
  that waiting for a planning slot counts against the 20-second reply deadline and **Update all** paces itself to four
  concurrent checks), and C chose Option B (`confident`, noting `automatic_plan_slots` is ~25 lines mirroring
  `automatic_run_slots`). In round 2, A moved to Option B (`confident`) after verifying the 20-second deadline
  interaction and realizing an upgrade makes background and manual checks coincide, and B became `confident` once C's
  separate multi-slot pool addressed post-sign-in expiry without adding complexity. The best argument against Option B
  is that the ordinary background scan alone uses only one slot and narrowing the written rules avoids a small extra
  concurrency budget for a rare timeout window.
- **Q3 (`confident`, Option C):** All three members agreed confidently from round 1 to fix both the custom Linux title
  bar and Mac title-bar dragging while modal dialogs are open, noting this already affects macOS users today and
  requires care so underlying controls stay inert and quick-dismiss overlays are not dismissed by drags.
- **Q4 (`confident`, Option B):** All three members chose Option B in round 1 (accept and document the dual
  developer-override limitation and clear the queue item), with A and C `confident` and B `unsure` because the open Mac
  app's behavior after its bundle disappears was unverified. In round 2, B became `confident` on Option B after weighing
  that the developer deliberately triggered all three conditions, uninstall already advises quitting first, and sessions
  and user data remain untouched; A and C adopted B's suggestion to note in the rule that developers should quit such an
  instance first. The best argument against Option B is that how the open Mac app behaves after its bundle is unlinked
  remains unverified.
- **Q5 (`confident`, Option B):** All three members agreed confidently from round 1 to update `R-AM9XZ` to match the
  app's five-second stalled-microphone cutoff and clear the queue item.
- **Q6 (`confident`, Option B):** In round 1, A chose Option A (`confident`, viewing it as a rare one-click quirk and
  worrying a fix would invent an ordinary size), while B and C chose Option B (`confident`, noting the bug repeats on
  every launch for habitual immediate maximizers and `FrameKeeper` already has the opening frame and `safe_fallback`).
  In round 2, A moved to Option B (`confident`), conceding that repeat amnesia hits users who care most and reusing the
  existing safe fallback requires no invented size. The best argument against Option B is that the harm per occurrence
  is only one click and nobody has reproduced it in a live run.
- **Q7 (`confident`, Option B):** All three members agreed confidently from round 1 to change "nothing was changed" to
  "nothing was installed" in the three refusal messages and the matching updater log line.
- **Q8 (`tentative`, Option B — sub-scope split 2–1):** Correction to the script's comparison: the script reported
  unanimous Option B in round 2 because all three members wrote `Option: B` (`confident`), whereas the three actually
  split 2-to-1 on scope. In round 1, A and C chose Option A (`confident`, letting the two complementary host-approval
  tests in `agent_requests.rs` wait for the next edit there) while B chose Option B (`confident`, flagging both the
  overstated sentence in `R-0AYHN` and the two missing approval tests). In round 2, A and C verified B's `revalidate`
  catch and moved to Option B (`confident`) including both the `R-0AYHN` fix and the two approval tests as part of the
  small follow-up (A noting the tests alone would not justify a follow-up, while C noted edit-after-retarget guards an
  approval trust boundary). Meanwhile, B held Option B (`confident`) for the `R-0AYHN` sentence fix but moved to let the
  two approval tests wait until `agent_requests.rs` next changes, persuaded by C's round-1 reasoning that existing tests
  already cover the shared locking machinery and reverse cases. Because all three agreed on correcting `R-0AYHN` while
  splitting 2-to-1 on whether to include the two tests now, Q8 is recorded as `tentative`. The best argument against
  bundling the two tests now is that the shared approval machinery is already tested and adding tests in an untouched
  file expands an otherwise tiny wording cleanup.

## Members' answers

### Q1: A, first answer

#### As the user

I turn on Tailscale for a host I already reach with SSH. My SSH settings pick the key by host name, such as
`~/.ssh/%h.key`. `ssh dev` works in a terminal, but Farhelm can't sign in. I'd be puzzled, because nothing tells me that
Farhelm swapped the name for an address. Few people write key paths this way. Those who do find out as soon as they
switch Tailscale on, can switch it off again, and can write the path out.

#### Decision

Accept it. State it next to the `Match host` limit, in the written rule and in the pending note for the public docs.
Recommend an explicit key path first. `%n` also works, but it means the name as entered in Farhelm.

#### Why

I checked with OpenSSH: when the address is passed this way, `%h` becomes the address and `%n` stays the entered name.
`%n` isn't an exact replacement if the SSH settings map a short name to a longer one, so the explicit path is the safer
advice.

`%h` is also common in proxy and connection-sharing settings, but Farhelm overrides those anyway. That leaves mostly key
and certificate paths. The maintainer accepted the `Match host` limit, which has the same cause. Lifting both means
changing how every Tailscale connection is made, a risk to working connections for a rare setup.

#### What the user would still run into

Sign-in fails for a host whose key path uses `%h` while Tailscale is on. Nothing fundamental requires it. Removing it
would mean leaving the host name alone and reaching the Tailscale address through a proxy command. A typical user
wouldn't meet it.

#### Doubts

Someone who does hit it may not find the cause without the docs. If more reports of this kind come in, fix the shared
cause.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I keep a separate SSH key for each machine, named after the machine. I can connect from Terminal, but when I enable
Tailscale in Farhelm, sign-in fails. My SSH settings still name the right machine. I would have little reason to suspect
that SSH is now looking for a key named after an IP address.

#### Decision

Accept the limitation and document it alongside the existing `Match host` limitation. Include the workaround in the
documentation for adding and managing Tailscale hosts.

#### Why

Someone who encounters this needs an explanation they can find. In particular, moving settings into a `Host` block fixes
the previously documented problem but can leave this one intact.

OpenSSH distinguishes the destination it connects to (`%h`) from the name originally supplied (`%n`). Farhelm
deliberately supplies the resolved Tailscale address as the former. Changing that would require another way to direct
SSH to the verified peer, including when Tailscale runs in userspace.

The maintainer already accepted the closely related `Match host` limitation. A specific workaround is available here
too.

#### What the user would still run into

People who combine Tailscale with SSH settings that construct paths from `%h` may have to change those settings. For
`IdentityFile`, `%n` preserves the entered name, or they can give the path explicitly.

This is avoidable by changing how Farhelm connects. It affects a narrower group than people using ordinary per-host SSH
settings, and the correction is permanent once made.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

Suppose I organize my SSH configuration with per-host key paths or settings that use `%h` to stand for the host's name.
When I turn on Tailscale mode for that host in Farhelm, signing in suddenly fails even though `ssh myhost` works in my
terminal and my configuration uses an ordinary `Host` block. I would be puzzled until I learned that Farhelm hands SSH
the Tailscale IP address instead of the host's name, and I could work around it by switching `%h` to `%n` or an explicit
path.

#### Decision

Accept that `%h` expands to the Tailscale IP address when Tailscale mode is on, and record this alongside the existing
`Match host` note in Farhelm's written rules (and the pending docs note) with the `%n` or explicit-path workaround.

#### Why

Most SSH configurations do not template key paths with `%h`, and users who write advanced SSH config tokens can switch
to `%n` or an explicit path once told. The maintainer already accepted the exact same root cause for `Match host` on
2026-12-24. Avoiding `-o HostName=<tailscale-ip>` in `crates/farhelm-helm/src/ssh/tailscale.rs` is not trivial: OpenSSH
has no separate connect-address option, so direct TUN-mode connections would have to be routed through a custom
`ProxyCommand` helper subprocess on every connection and shared master. That added process and connection-path
complexity is not worth it for a rare SSH config pattern. Leaving the written rule silent (Option C) would leave a known
discrepancy undocumented.

#### What the user would still run into

Users whose SSH config uses `%h` (or `Match host`) for a Tailscale-enabled host will see sign-in fail until they switch
to `%n` or an explicit path. Nothing strictly fundamental requires this—routing direct Tailscale connections through a
helper `ProxyCommand` would avoid overriding `HostName`—but the configuration pattern is uncommon and easy to adjust, so
a typical user will not run into it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I add a host or press Update while Farhelm updates other hosts in the background. Mine starts with a short check. To
notice a delay, I'd need several checks running at once, with one of the background ones stuck on a slow machine. I'd
then wait some seconds longer. I can hardly picture noticing.

#### Decision

Keep the behavior and make the promise exact: a background update never holds up the setups, updates and uninstalls you
start once they are running. The short check before each one shares four places with all other checks, and the
background scan uses at most one of them at a time.

#### Why

The brief makes this sound worse than it is. The background scan checks one host at a time, so alone it leaves three of
the four places free. The exception is an update that continues after a sign-in, which can add a check of its own.

The maintainer already settled the closest case on 2026-12-24. The claim that background updates never delay the check
for a new host was removed from the rule, and separate places for background checks were noted as the larger
alternative. The rule on shared limits already says that checks share four places.

Separate places (B) would be a modest change, but it would fix a delay almost nobody would see.

#### What the user would still run into

An occasional wait of some seconds before a check when all four places are taken. Nothing fundamental requires it.
Removing it would take separate places for background checks. A typical user wouldn't run into it.

#### Doubts

This narrows a promise the maintainer confirmed, so it's the maintainer's call. B is cheap enough that keeping the
promise whole would also be reasonable.

Option: A Confidence: unsure Limits: small

### Q2: A, final answer

#### As the user

I've just updated Farhelm, so several hosts need updating. Farhelm starts checking them in the background, and I press
Update all or add another host. That is exactly when both kinds of check meet. If one of my hosts then reports that its
check didn't finish in time, only because Farhelm was busy with its own checks, I'd think the host was broken.

#### Decision

Give background updates their own places for host checks, so that they never use up the ones my own actions need. This
includes checks that continue after a sign-in.

#### Why

The wait for a free place counts against the 20 seconds an action has to answer. Update all sends four checks at once
because there are four places. One background check breaks that calculation, and a single check can take 15 seconds, so
the result can be a failure instead of a short wait.

The change is small and copies the separation that background updates already have for the update itself. It keeps a
promise the maintainer confirmed.

Checks that continue after a sign-in must not queue behind the background scan, because the sign-in expires after about
a minute. One background place for everything would therefore be wrong. The rules should then say that checks are
separate too.

#### What the user would still run into

My own checks can still delay each other when I start many against slow hosts. That limit is already accepted and
separate from this decision. Nothing fundamental requires it, but removing it would mean more checks at once or a
different way of queuing. A typical user wouldn't be bothered.

#### Doubts

On 2026-12-24 the maintainer corrected a similar claim in the rules only, with separate places noted as the larger
alternative. The effect on the time limit wasn't mentioned there.

#### What changed

I moved from A to B. I had treated this as a wait of a few seconds. Member B pointed out that the wait counts against
the time limit, and the code confirms it. I had also missed that updating Farhelm makes the two kinds of check likely to
coincide.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I open Farhelm after an upgrade and several hosts need updating. While it works through them, I press Update all, or try
to set up another machine. I expect the work I requested to get a chance to start promptly. Getting a timeout for a
perfectly reachable machine because Farhelm was busy checking others would be particularly confusing.

#### Decision

Give automatic update checks their own bounded capacity. Keep the four places for checks I initiate available even while
automatic updates are busy.

#### Why

The important distinction is between waiting briefly and having to try again. The wait for a planning slot counts
against the user's 20-second reply deadline. Update all already limits itself to four outstanding initial requests
precisely because of that deadline.

The ordinary automatic scan checks one host at a time and releases its place before waiting for a sign-in answer.
However, successful sign-ins can each resume planning independently, alongside the scan. One automatic check can also
delay the fourth of four user requests.

The December decisions explicitly allowed shared checks. I would change that decision because the deadline makes
contention more consequential than the brief suggests. Separate capacity should cover resumed automatic checks too,
without making an answered sign-in expire behind another update.

#### What the user would still run into

Several user-started checks can still delay one another. Removing that limit would increase resource use or require
changing how Farhelm queues requests and reports their progress. That is a separate, already accepted limitation,
primarily affecting larger fleets with slow hosts.

#### Doubts

The ordinary scan alone cannot occupy all four places. The added capacity may have little practical benefit for most
installations, and preserving prompt progress after sign-in complicates a one-slot solution.

Option: B Confidence: unsure Limits: small

### Q2: B, final answer

#### As the user

I press Update all while Farhelm is already checking another machine in the background. One of my hosts takes much
longer than expected, or Farhelm tells me to try again even though that machine is reachable.

I'd understand waiting for other updates I requested. I'd be annoyed if a background check caused one of mine to time
out.

#### Decision

Give automatic update checks their own bounded capacity, including checks that resume after successful sign-in. Keep all
four places for user-started checks available.

#### Why

The ordinary background scan uses only one place, but Update all can request four checks at once. Waiting for a place
counts against the 20-second reply deadline. Successful automatic sign-ins can also resume several checks independently.

Separate capacity is straightforward because the two automatic planning paths are identifiable. Keep the ordinary scan
sequential and allow resumed checks the concurrency they have today. That avoids introducing a new reason for a
successful sign-in to expire.

The December decisions accepted shared checks. I think the modest additional resource cost is justified by protecting
interactive work from background delays.

#### What the user would still run into

User-started checks can still queue behind one another. That existing limit keeps the number of simultaneous checks
bounded. Removing the resulting timeout risk would require changing how queued requests are acknowledged or timed.

#### Doubts

None.

#### What changed

A is right that the ordinary scan alone cannot fill the four places. But a single background check can interfere with an
ordinary Update all, and the consequence can be a failed request. C's proposal addresses my concern about complexity,
provided the separate budget accommodates resumed sign-ins.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I have several remote hosts in Farhelm, and background automatic updates are enabled. While Farhelm is checking slow or
unreachable hosts in the background, I click Add host, Update, or Uninstall on another host. Instead of starting right
away, my action sits waiting for many seconds behind background checks I did not start. I expect background maintenance
to stay out of the way of actions I trigger myself.

#### Decision

Give background automatic updates their own separate host-check budget so automatic-update checks can never delay
user-started host setups, manual updates, or uninstalls.

#### Why

Farhelm already separates background automatic updates from user-started runs specifically so background maintenance
cannot hold up interactive work, and the maintainer confirmed that product promise. Sharing the four-slot check limit
still lets slow background probes—especially if multiple pending sign-ins settle together, or alongside several manual
updates—block user actions at the front door for tens of seconds. Fixing the code is very small and low-complexity:
adding an `automatic_plan_slots` semaphore in `crates/farhelm-helm/src/provisioning/service.rs` alongside `plan_slots`,
mirroring `automatic_run_slots`, and routing the two call sites in `automatic.rs` through it takes roughly 25 lines plus
a test. Narrowing three product rules (`R-5PK8W`, `R-R4XDT`, `R-WWEPC`) to carve out an implementation-driven exception
would weaken a confirmed promise just to save a tiny, clean change.

#### What the user would still run into

None. Multiple user-started host checks still share their own four-slot limit with each other, which is the intended
fleet-wide bound rather than interference from background updates.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q2: C, final answer

#### As the user

I open Farhelm after an upgrade and several hosts need updating. While Farhelm checks hosts in the background for
automatic updates, I click Update all, Add host, or Uninstall on a reachable host. Instead of starting promptly, my
check waits behind a slow background check—and if that wait pushes past Farhelm's 20-second reply timeout, Farhelm tells
me my healthy host failed to answer and makes me try again.

#### Decision

Give background automatic updates their own separate host-check budget so background checks—including those resuming
after sign-in—can never delay or time out user-started host setups, manual updates, or uninstalls.

#### Why

Member B's verification of `crates/farhelm-helm/src/provisioning/http.rs` and
`crates/gui/farhelm-gui/src/hosts/update.rs` makes the user impact clearer: planning waits count against the 20-second
`HOST_REPLY_BOUND`, and `Update all` paces itself to four in-flight planning requests assuming those four slots are
available. Even a single slow background check (or several resumed sign-in checks) can push the fourth user request over
20 seconds and falsely report a timeout on a healthy host. Meanwhile, adding a separate `automatic_plan_slots` semaphore
in `provisioning/service.rs` (sized so resumed sign-ins do not stall behind a slow scan, e.g. matching
`MAX_CONCURRENT_PLANS`) wired from the two call sites in `automatic.rs` is roughly 25 lines plus a test, mirroring
`automatic_run_slots`. Keeping the maintainer-confirmed promise intact in code is cleaner and safer than narrowing three
product rules (`R-5PK8W`, `R-R4XDT`, `R-WWEPC`) to preserve an avoidable contention bug.

#### What the user would still run into

None from background automatic updates. User-started checks still share their own four-slot bound with each other, which
is the existing accepted fleet-wide limit.

#### Doubts

None.

#### What changed

Held Option B with `confident`. Member B's finding about the 20-second reply bound and `Update all`'s four-slot pacing
answers Member A's argument that a single background scan slot is harmless, and using a small multi-slot automatic check
pool avoids Member B's concern about answered sign-ins expiring behind a slow scan.

Option: B Confidence: confident Limits: none

### Q3: A, first answer

#### As the user

I open New session or Add host, then need a path or an error message from a window behind Farhelm. I grab the top of the
window to move it aside, and nothing happens. On a Mac I'd find that odd, because other apps let me do it. On Linux
under GNOME, Minimize and Close don't respond either, so I'd think Farhelm had hung. I might close the dialog and lose
what I typed.

#### Decision

Make the title bar work while a dialog is open, on Mac and Linux: dragging, double-clicking, and the Linux buttons. The
app's own controls in that area stay blocked. Pressing the bar shouldn't close the quick switcher or the shortcut list
either.

#### Why

This happens in ordinary use, not in a rare combination. A dialog should block the page behind it, not the window
itself. On a Mac the red, yellow and green buttons already work then, so the current behavior isn't even consistent.

The cause is narrow: the dimming layer behind a dialog covers the whole window, including the bar. The rule itself marks
this as an open question, and leaving the finding in the queue would only postpone a clear answer. The Linux app isn't
officially supported yet, but Mac users have the problem today.

#### What the user would still run into

None.

#### Doubts

The Mac behavior was read from the code, not seen running. On a Mac the draggable area also holds the app's own
controls, so the fix must let only the empty background through.

Option: C Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I'm halfway through adding a host and need to read its address from a window behind Farhelm. I grab the top of Farhelm's
window and it won't move. Closing the dialog might mean starting over.

On Linux, even the visible minimize and maximize buttons do nothing. With the shortcut list open, trying to move the
window dismisses the list instead. I'd wonder whether the app had stopped responding.

#### Decision

Keep the window controls working while dialogs are open. Moving, minimizing, maximizing or restoring the window should
leave the dialog and my input intact. Close should perform the ordinary window-close action.

#### Why

A dialog prevents me from operating the page behind it. Moving the window doesn't interfere with the decision the dialog
is asking me to make.

This already matters on the Mac. Waiting for a Linux release would leave Mac users with the same problem in the
meantime.

The Linux bar is separate from the page. The Mac needs more care because its draggable background shares a row with
session controls. Only the window gestures should remain available there. The dialog must retain keyboard focus, and a
press intended for the window must never activate an underlying control or dismiss the dialog incidentally.

#### What the user would still run into

The Mac's session buttons and other page controls would remain unavailable while the dialog is open. That is the
intended effect of a modal dialog. The window background would still be draggable wherever exposed.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q3: C, first answer

#### As the user

I open Add host, New session, Settings, or Send feedback, then realize I need a path, hostname, or error message from a
window behind Farhelm. I grab the top of the Farhelm window to slide it out of the way, and nothing moves. I have to
dismiss the dialog—sometimes losing what I typed—move the window, and reopen it. On Linux desktops like GNOME where
Farhelm draws its own title bar, Minimize, Maximize, and Close also stop responding while any dialog is open, making the
whole window feel frozen.

#### Decision

Plan a follow-up so the custom Linux title bar (dragging, double-clicking, and Minimize/Maximize/Close) and macOS
title-bar dragging keep working while a modal dialog is open, while keeping app controls behind the dialog inert.

#### Why

This is an everyday annoyance on macOS today—not just a future Linux issue—and on GNOME it makes the window look hung
and behave worse than KDE, where the desktop's own title bar already keeps working behind dialogs. Waiting for later
triage leaves a real macOS usability bug unaddressed and leaves an open question sitting in the rules. In
`crates/gui/farhelm-gui/src/layers.rs`, dialog veils already compute `linux_title_bar::bar_height(window)` to position
dialogs below the bar; starting the veil below the bar on Linux (keeping buttons non-focus-stealing as they already are)
restores full window-bar behavior cleanly. On macOS, handling drags on the top title-band strip of the veil lets users
move the window while every underlying tab and button remains inert under the scrim.

#### What the user would still run into

None. Underlying app buttons and tabs in the macOS title band stay non-interactive while a modal dialog is open, which
is expected modal behavior.

#### Doubts

Care is needed with dismiss-on-outside-press dialogs (quick switcher, keyboard shortcuts) so dragging moves the window
without accidental dismissal and Linux title-bar clicks match KDE's native bar.

Option: C Confidence: confident Limits: none

### Q4: A, first answer

#### As the user

I can't come up with a realistic situation for someone who just uses Farhelm. It takes a developer who opens the
installed app from a terminal with two special settings, their own Farhelm program and their own data folder, and then
uninstalls Farhelm while that app is open. That developer chose both settings and typed the uninstall command. If the
open app then misbehaved, they would know why and quit it.

#### Decision

Accept this and say so in the uninstall rules, with the reason: it affects only an app started with development
settings, and uninstall ends no session and deletes no user data. Remove the item from the review queue.

#### Why

It needs two development settings plus an uninstall at the same moment, and the person did all three. The project's own
tool that sets both variables is for test runs with its own data folder.

Reading the code confirmed the gap. The app deliberately doesn't mark its version as in use when a developer supplies
another program, and an existing rule and test require that. Changing it would mean reversing a deliberate choice for
almost no benefit. Leaving the item in the queue only gets the same question asked again.

#### What the user would still run into

A developer could have an open app whose files are gone and would have to quit it. Nothing fundamental requires this.
Removing it would mean having an installed app always mark its version as in use. A typical user would never meet it.

#### Doubts

Nobody examined what the open app does once its files are gone. If it could lose a session or data, this should be
reopened.

Option: B Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I can't come up with a realistic situation for someone who just uses Farhelm. It takes a developer who starts the
installed app with their own Farhelm program and their own data folder, and then uninstalls Farhelm while that app is
open.

#### Decision

Accept this and record it in the uninstall rules: uninstall may not notice an app started this way, so quit it first.
Remove the item from the review queue.

#### Why

One person has to choose two development settings and then uninstall while that app runs. Uninstall already leaves
quitting the app to the user. It deletes no user data and ends no session.

The app deliberately doesn't mark its version as in use when a developer supplies another program, and a rule and a test
require that. Reversing this would serve almost nobody.

#### What the user would still run into

A developer could have an open app whose files are gone, and would have to quit it and reinstall. Nothing fundamental
requires this. Removing it would mean having an installed app always mark its version as in use. A typical user would
never meet it.

#### Doubts

Nobody has observed how the open app behaves once its files are gone. If it could lose a session or data, this should be
reopened.

#### What changed

Nothing in the decision. Member B's doubt is fair, and I share the gap in the facts. I stay confident because the
decision doesn't depend on the app surviving. Even if it crashed, a developer who had just uninstalled it would know
why, and uninstall leaves sessions and data alone. I took over B's advice to tell such a developer to quit the app
first.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I'm developing Farhelm and have launched the installed Mac app against my own build, using separate test data. Later I
uninstall the regular installation, forgetting that my test window came from it. I'd be surprised to find the app gone
while the window was still open.

I cannot see an ordinary Finder launch getting into this situation.

#### Decision

Accept and document this developer override limitation. Make clear that someone running the installed app this way must
quit it before uninstalling.

#### Why

This requires using the installed desktop program with a separately chosen supervisor program, selecting a data folder
uninstall doesn't check, and uninstalling while that combination is running.

The normal protection covers the version the app actually needs to start or restart its supervisor. A developer override
deliberately bypasses that choice, even allowing the developer to supply a replacement when the bundled program is
missing. Unconditionally requiring the bundled version again could defeat that use.

Uninstall already requires the operator to quit the app first. It retains user data, and I found no indication that it
stops the separately running developer supervisor or its sessions.

#### What the user would still run into

The developer can lose the installed app beneath the running window and need to reinstall it. Preventing that would
require protecting the running desktop bundle independently of the supervisor program selected for development, or
holding its own version when present.

Ordinary installations don't use both overrides.

#### Doubts

I couldn't establish how the running Mac app behaves once its bundle disappears. Evidence that this can lose unfinished
work would change my decision.

Option: B Confidence: unsure Limits: small

### Q4: B, final answer

#### As the user

I'm testing my own Farhelm build through the installed Mac app, using separate test data. I uninstall the regular
installation while that test window is still open. I'd be surprised that uninstall went ahead, although I know I was
supposed to quit the app first.

I cannot picture an ordinary user encountering this through Finder.

#### Decision

Accept the developer override limitation, document it in the uninstall rules and clear the review item.

#### Why

The developer must deliberately select another program, use a data folder outside the two uninstall checks, and leave
that particular app running during removal.

The version lock protects the program the desktop app might need to start again. The override deliberately lets
developers select their own program independently of the installed version, including when the bundled program is
missing.

Extending protection to the desktop bundle independently would be possible. I see little benefit given the narrow
circumstances, the explicit instruction to quit before uninstalling, and the absence of an identified path to deleting
user data or ending sessions.

#### What the user would still run into

That developer can have an open app whose bundle has disappeared and may need to quit and reinstall it. Protecting the
installed bundle independently of the selected supervisor would prevent this. Ordinary launches don't meet the
conditions.

#### Doubts

The running app's behavior after removal remains unverified. Evidence of lost work would reopen this decision.

#### What changed

I was too cautious about that uncertainty. A's strongest point is that the developer has explicitly requested removal
while leaving a specially configured instance open. The known protections for sessions and stored data make the
remaining uncertainty insufficient to justify changing the override's contract.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I cannot come up with a realistic situation where an ordinary Farhelm user runs into this. It only happens if a
developer launches the installed Mac app bundle with both an alternate developer binary override and a separate custom
data folder, then runs uninstall from a different terminal without quitting that app. Even then, uninstall deletes no
user data and ends no sessions.

#### Decision

Accept this developer-override limitation now, record it in the local uninstall rules, and clear the review-queue item.

#### Why

No ordinary user sets `FARHELM_DESKTOP_FARHELM` or pairs it with a custom data folder while uninstalling from another
shell. Even for a developer who does, no sessions end and no user data is deleted. Changing the app to hold its bundle
version lock under `FARHELM_DESKTOP_FARHELM` (Option C) would reverse `R-NZQBG` and its test, adding behavior
specifically for a developer override that was intentionally kept unlocked. Leaving the item in the review queue (Option
A) only creates another triage pass for an already clear-cut developer-only edge case.

#### What the user would still run into

A developer who launches the installed Mac app bundle with both `FARHELM_DESKTOP_FARHELM` pointing outside the bundle
and a custom data folder, then runs uninstall from another shell without quitting the app, will have the app bundle
removed while that instance is open (with no data or sessions lost). Removing this is avoidable—the app could always
lock its own bundle version—but typical users will never encounter it.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I cannot picture an ordinary Farhelm user hitting this. It takes a developer launching the installed Mac app bundle from
a terminal with both an alternate developer binary override and a separate custom data folder, then running uninstall
from another shell without quitting that window. Even then, uninstall keeps all user data and ends no sessions.

#### Decision

Accept this developer-override limitation now, document it in the local uninstall rules (noting the user must quit such
an instance before uninstalling), and clear the review-queue item.

#### Why

No ordinary launch sets `FARHELM_DESKTOP_FARHELM`, let alone pairs it with an unrecognized custom data folder while
uninstalling from another shell. As Member B noted, the override exists specifically so developers can bypass the
bundle's `farhelm` binary (even when the bundled binary is missing), and `R-NZQBG` intentionally leaves it unlocked.
Reversing `R-NZQBG` to protect a developer against uninstalling out from under their own dual-override test session adds
complexity for a non-user scenario where uninstall already leaves user data, sessions, and the external developer
supervisor intact.

#### What the user would still run into

A developer using both overrides who runs uninstall from another shell without quitting the app will have the installed
app bundle removed while that window stays open, requiring them to quit and reinstall. This is avoidable—an installed
bundle could always lock its own version when present—but typical users will never encounter it.

#### Doubts

None.

#### What changed

Held Option B with `confident`. Member B's reservation about how the open Mac app behaves after its bundle is unlinked
does not shake confidence: uninstall touches no user data, ends no sessions, and does not stop the external developer
supervisor, so the worst outcome for a developer who triggered all three steps is quitting a misbehaving window and
reinstalling.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I would never notice this. If my microphone goes silent while I dictate, Farhelm already tells me after about five
seconds and ends or pauses the recording. That is what I want. I'd only care if someone trusted the outdated rule and
removed that check, because a sandbox could then keep running at my cost.

#### Decision

Correct the written rule to match what the app does, and clear the queue item. The app doesn't change.

#### Why

I confirmed the check in the recorder: after five seconds without new audio it stops with "The microphone stopped
delivering audio." The rule still says that this can go on indefinitely and calls it accepted.

Agents treat these rules as binding, so an accepted limit that no longer exists invites someone to remove the protection
or plan around a gap that isn't there. The maintainer has already decided that wrong rules get corrected. This one
describes better behavior than the maintainer accepted, so no promise is weakened.

It's a few lines of text and can go in with the other small corrections from this review. Separate triage would cost
more than the fix.

#### What the user would still run into

None.

#### Doubts

The five-second check runs only on a Mac and has no automated test. That doesn't affect the correction. The new text
should also say that a pause in speaking isn't affected, because a working microphone keeps delivering sound data.

Option: B Confidence: confident Limits: none

### Q5: B, first answer

#### As the user

I dictate a long prompt into a session in a rented sandbox. My headset disconnects. I want Farhelm to tell me, keep what
it heard and let the sandbox go back to sleep normally.

I wouldn't notice the incorrect written rule today, but I would care if a later update removed that protection.

#### Decision

Correct the sandbox rule now and close the review item. Describe the five-second cutoff for a microphone that stops
delivering audio and the preservation of speech already recorded.

#### Why

The current Mac recorder checks for progress throughout recording. It distinguishes receiving no samples from receiving
samples containing silence. The latter is an ordinary pause in speaking.

The brief also understates the current behavior after failure. The recording controller keeps captured speech and
releases the sandbox hold. A kept recording does not keep the sandbox awake, including when the failure follows a
microphone switch.

The regular idle interval starts over when recording ends. Farhelm doesn't suspend the sandbox immediately or promise
that billing ends five seconds after the microphone fails.

This is exactly the kind of inaccurate rule the maintainer decided to correct. The correction is small and needs no
change to the app.

#### What the user would still run into

Speech the microphone never delivered cannot be recovered. A working microphone that delivers silence continues
recording, as it should when someone pauses to think.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

I do not see any problem today: if my microphone silently stops sending audio while I dictate, Farhelm already notices
after five seconds, stops recording, keeps what I said so far, and releases any cloud sandbox hold so it does not keep
billing. I would only be harmed later if someone trusted the outdated rule and removed that safeguard.

#### Decision

Plan a small follow-up to update the written sandbox rule to match the five-second stalled-microphone cutoff already
enforced by the app and clear the queue item.

#### Why

Checking `crates/farhelm-desktop/src/voice.rs` and `crates/gui/farhelm-gui/src/voice/controller.rs` confirms the app
already fails any recording after five seconds without new audio buffers, keeps any recorded speech, and immediately
drops the capture (releasing the sandbox hold). The maintainer's standing rule from `2026-12-24-wrong-written-rules.md`
is to always keep written rules consistent with intended behavior. Leaving a false "accepted indefinite billing" claim
in `CONTRACT/environments-sandbox-sessions.md` (`R-AM9XZ`) invites future regressions or wasted design work, and leaving
it in the review queue (Option A) defers a trivial, verified one-sentence rule fix.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q6: A, first answer

#### As the user

I open Farhelm for the first time and maximize it at once. I quit later without ever restoring it. Next time it opens at
its normal size, and I maximize it again. I might not even notice, and I'd hardly expect a brand-new app to have learned
my preference yet. It costs me one click.

#### Decision

Leave it as it is.

#### Why

The harm is one click, nothing is lost, and it takes maximizing within about a second of the first launch. Farhelm saves
the window's state only once it has seen an ordinary size to return to, which is a sensible rule. Any moment at an
ordinary size ends the problem for good.

The brief is slightly too narrow. If I maximize that quickly at every launch and never restore the window, it can happen
again, because nothing has been saved yet. That's still one click each time, and pausing for a second once fixes it.

A fix would be small, but it would have to invent an ordinary size the window never settled at. That isn't worth a
planned follow-up.

#### What the user would still run into

The window may open at its normal size after a first session that was maximized immediately. Nothing fundamental
requires it. Removing it would mean recording the default size at first launch. A typical user would rarely run into it
and wouldn't be bothered.

#### Doubts

This comes from reading the code. Nobody has reproduced it.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I maximize every app the moment it opens. I do that with Farhelm, work all day, and quit. Tomorrow it opens small again,
so I maximize it again, just as quickly. It never learns, and I conclude that Farhelm doesn't remember windows. Waiting
a second once would fix it, but nothing tells me that.

#### Decision

Remember that the window was maximized, even if that happened right after the first launch. When I later restore it, use
a safe ordinary size.

#### Why

The brief calls this a problem of the very first launch, but it repeats at every launch until the window has once stayed
at an ordinary size for about a second. The people it hits are the ones who always maximize, and they care most.

The harm is still only one click, so I'd leave it if the fix were complicated. It isn't. Farhelm already has a safe
ordinary size for when the saved one can't be used, and starting from that is a few lines and a test. It also matches
the existing rule that a window closed maximized reopens maximized.

#### What the user would still run into

None. The size I get when I first restore the window may differ a little from the default one, but I never chose a size,
so nothing of mine is lost.

#### Doubts

Nobody has reproduced this. It comes from reading the code.

#### What changed

I moved from A to B. I had already noticed that it can repeat, but gave that too little weight. I also said that a fix
would have to invent an ordinary size. That was a poor argument, because Farhelm already has a safe size for this
purpose.

Option: B Confidence: confident Limits: none

### Q6: B, first answer

#### As the user

I open Farhelm for the first time and immediately maximize it, as I usually do with a terminal. I work for hours and
quit. Tomorrow it opens small again.

If I habitually maximize it immediately, I might repeat this for several launches and conclude that Farhelm never
remembers my preference.

#### Decision

Remember an immediate first-launch maximize. When I restore the maximized window, give me the ordinary size Farhelm
would have opened with.

#### Why

The brief's description of this as a one-time problem is misleading. Until an ordinary frame has been saved, every
launch encounters the same condition. Even a long working session maximized doesn't fix it.

The window already reports its initial frame when Farhelm begins following it. The existing one-second delay is useful
for avoiding intermediate sizes during a Mac zoom animation. Keep that delay, but retain the initial ordinary frame as a
fallback before those intermediate reports can replace it. If the window starts maximized, use the safe default instead.

This is a small extension of the existing placement behavior. It also matches the maintainer's decision that closing
maximized should reopen maximized even when the old ordinary frame can't be reused.

#### What the user would still run into

None specific to immediate maximizing. The existing rules for changed displays and unusable saved settings still apply.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q6: B, final answer

#### As the user

I maximize Farhelm as soon as it opens, spend the day working in it and quit. The next morning it opens small again. I
maximize it immediately out of habit, and the same thing happens the following morning.

I'd conclude that Farhelm doesn't remember my window preference. It wouldn't occur to me that waiting a second before
maximizing would fix it.

#### Decision

Remember immediate maximizing from the first launch. Use the ordinary default size when I later restore the window,
until I've chosen another ordinary size.

#### Why

The problem can persist indefinitely for someone with a consistent habit or an automatic window arrangement. The first
launch never produces a saved ordinary frame, so subsequent launches start in exactly the same position.

Farhelm already knows how to choose a safe ordinary frame when a remembered one doesn't fit. Use that same fallback as
the initial ordinary frame when no record exists, without changing where the first window opens or how subsequent
movements settle.

This preserves the existing protection against saving intermediate sizes during a zoom animation. A focused automated
test can cover immediate maximizing followed by quitting and reopening.

#### What the user would still run into

None. The default is a reasonable restore size when the user has never established another one.

#### Doubts

None.

#### What changed

A correctly puts the inconvenience at one click per occurrence. But the user cannot discover the one-second workaround
from anything Farhelm shows. C's proposed use of the existing fallback also answers the objection that the app would
need to invent a new ordinary size. The small fix is worth making.

Option: B Confidence: confident Limits: none

### Q6: C, first answer

#### As the user

I open Farhelm for the first time, immediately maximize the window (or my window manager or shortcut maximizes it right
away), work in it, and quit. Next time I open Farhelm, it opens unmaximized again. Worse, if I immediately maximize it
again out of habit, Farhelm still saves nothing—so it keeps forgetting on every launch until I happen to leave it
unmaximized for more than a second.

#### Decision

Plan a small follow-up so Farhelm records its initial default window size on first launch, ensuring an immediate
maximize is remembered the next time Farhelm opens.

#### Why

This is not strictly a one-time quirk: because `FrameKeeper::apply` skips writing when `self.normal` is `None`, quitting
after an immediate maximize leaves the window-state file missing, so the same thing repeats on every subsequent launch
until the user leaves the window unmaximized past the one-second `SETTLE` timer. Users who routinely maximize apps on
open—or use macOS window managers or Linux compositor rules—can hit this repeatedly. The fix is trivial (~5 lines in
`FrameKeeper::placement` in `crates/farhelm-desktop/src/window_state.rs` to seed `self.normal` from the existing
`safe_fallback(monitors, initial_size)` when state is missing, plus one unit test), with zero added complexity.

#### What the user would still run into

None. If the user never unmaximizes during that first session and unmaximizes later, the window restores to the safe
default size, which is the natural fallback when no custom unmaximized size was ever chosen.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q6: C, final answer

#### As the user

I launch Farhelm for the first time and immediately maximize the window—by habit, shortcut, or window-manager rule—work
for hours, and quit. Next time Farhelm opens small again. Because nothing was saved on the first launch, maximizing
right away on the second and third launches repeats the exact same failure until I eventually pause unmaximized for more
than a second.

#### Decision

Plan a small follow-up so Farhelm records its initial ordinary window size on first launch, allowing an immediate
maximize to be remembered the next time Farhelm opens.

#### Why

This is not merely a one-time single-click quirk: until an ordinary frame is saved, every launch starts with missing
window state and drops an immediate maximize. Contrary to Member A's concern, fixing this does not invent an arbitrary
frame: `FrameKeeper::placement` in `crates/farhelm-desktop/src/window_state.rs` already computes
`safe_fallback(monitors, initial_size)` for unusable saved state, and `follow_frame` already reports the real opening
frame before any zoom begins. Seeding `self.normal` from the opening/safe-fallback frame (~5 lines plus a unit test)
preserves the one-second settle debounce for macOS zoom animations, adds zero inherent complexity, and aligns with the
maintainer's decision in `R-PQG7D` that a window closed maximized reopens maximized with a safe size behind it.

#### What the user would still run into

None. Restoring the window later uses the opening/safe default size, which is what anyone expects when they never chose
another unmaximized size.

#### Doubts

None.

#### What changed

Held Option B with `confident`. Member A's strongest objection—that a fix invents an ordinary size the window never
settled at—does not hold because Farhelm already has the window's opening frame and the exact safe fallback `R-PQG7D`
uses, while leaving the bug causes repeat amnesia on every launch for habitual immediate maximizers.

Option: B Confidence: confident Limits: none

### Q7: A, first answer

#### As the user

My last install was interrupted, so I run the installer again. It stops because something unexpected is inside
`Farhelm.app`, and it says "nothing was changed". In fact it had just cleared leftovers or put my old app back. I'd
mostly care about what to do next, and that advice is right. But if Farhelm had just reappeared in my Applications
folder, "nothing was changed" would confuse me at a moment when I'm reading closely.

#### Decision

Say "nothing was installed" in these three messages and in the matching log line.

#### Why

This is rare and harmless, so I wouldn't support a fix that needed new logic. It needs none: a few words change in four
places, and the new sentence is true in every case.

The maintainer approved correcting every untrue message with the smallest fix that makes it true, including rare ones
that appear after something else went wrong. Leaving this one would be an exception without a reason.

It should go in with the other small corrections from this review, not as a plan of its own. Other messages that say
"nothing was changed" shouldn't be swept along. The one about a volume that can't be locked, for example, appears before
anything is touched and is true.

#### What the user would still run into

The message doesn't mention that leftovers were cleared. Nothing fundamental requires that. An extra sentence could say
so, but it wouldn't change what the user does next, and a typical user wouldn't miss it.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

A previous installation was interrupted. I try again, and Terminal tells me something inside Farhelm.app is in the way
and that nothing changed. Yet the app that had disappeared is back in Applications.

I'd hesitate before following instructions to move or remove anything. I need to understand whether the installer
succeeded and whether I can trust its account of what happened.

#### Decision

Change the three refusals and the matching updater message to say “nothing was installed.” Keep the explanation of the
obstruction and what to do about it.

#### Why

The distinction matters most when someone is already recovering from an interrupted installation. That is exactly when
they are likely to inspect the files and rely on the refusal.

The installer clears its own leftovers and can put the previous app back before inspecting the bundle or comparing the
updater's expectation. All four messages occur before the new installation begins, so the narrower wording is accurate.

The combination of circumstances is uncommon, but the correction is exceptionally simple. It follows the maintainer's
earlier decision to make each misleading message true with the smallest suitable change.

#### What the user would still run into

The refusal won't list individual cleanup or recovery actions. Reporting those would require tracking what the recovery
step actually did. Most people encountering a refusal have no previous interrupted installation, and the revised wording
gives them the information needed to proceed.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

Suppose an earlier Mac install was interrupted and left staging files behind, and my `Farhelm.app` folder also has an
unexpected symlink or file inside it. When I run the installer in Terminal, it cleans up the old leftovers (or restores
a set-aside app) and then refuses to install, printing "nothing was changed." That statement is slightly untrue if I
noticed the leftovers disappeared or the app was put back, whereas "nothing was installed" is plain, reassuring, and
completely accurate.

#### Decision

Plan a small follow-up to change "nothing was changed" to "nothing was installed" in the three Mac installer refusal
messages and the matching updater log line.

#### Why

Even though hitting both an interrupted prior install and a malformed app bundle together is rare, "nothing was
installed" is strictly more accurate in every case (including when nothing was cleaned up) and matches the maintainer's
precedent in `2026-12-24-messages-tell-the-truth.md` to make inaccurate messages true with the smallest wording fix. In
`crates/farhelm-supervisor/src/installation/install.rs`, the only reason these four lines (325, 478, 502, 510; line 257
runs before leftover cleanup and stays true) were left untouched was that `rules-hosts-and-app` forbade any program text
changes. Changing four string literals and any matching test assertions has virtually zero cost or complexity.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q8: A, first answer

#### As the user

Nothing in the app changed with this work, so I'd notice nothing new. I looked for anything left over that could
surprise me and found no realistic situation beyond the ones already raised.

#### Decision

Nothing else needs to happen.

#### Why

I read the report, the list of files each change touched, and the main rule changes about stalled network drives,
updates of silent hosts, crashed connections and lost statuses. They match what the maintainer decided on 2026-12-24.

The report names one thing the brief doesn't raise. No test covers an agent's host removal that goes ahead after the
host was renamed, or an agent's edit that is refused because the host's address changed. The report says that the app
does both correctly. Adding those tests with the next change to that area, as the report recommends, is enough and needs
no plan.

The unreliable test found while landing is already recorded in the list of flaky tests and in the TODO list. The notes
for the public docs are waiting for the next docs refresh. The `%h` addition to one of them belongs to Q1.

#### What the user would still run into

None.

#### Doubts

I read the main rule changes, not every line of all fourteen commits, and I ran no tests. I didn't check the report's
claim about the two missing tests in depth. The copy I worked in lacks one past decision that the brief cites, on
accepted behavior, so I relied on the maintainer's recorded triage outcomes instead.

Option: A Confidence: confident Limits: none

### Q8: A, final answer

#### As the user

I'd notice nothing today. The app already does the right thing in both places. If I approve an agent's change to one
machine, it can't land on another. If a machine comes back during an Update and turns out to be a different one, Farhelm
stops before installing. I'd care only if a later change quietly broke one of these.

#### Decision

Correct the one sentence that is still wrong about when Update can recognize a different machine, and add the two
missing tests for approved host changes. The app stays as it is. Do this with the other small corrections from this
review, not as a plan of its own.

#### Why

The rule says that once an Update has started, only its end can reveal a wrong machine. The code disagrees: if a working
Farhelm answers at the final check before installation, its identity is compared with the expected one, and Update stops
if they differ. Another rule already says so. This plan was meant to remove exactly this kind of contradiction, and an
agent trusting the sentence could think the earlier check isn't needed.

Of the tests, the more important one checks that an agent's edit is refused after the host was pointed at another
machine. That protects what my approval covers. A very similar test already exists for removal, so both are cheap to
add.

#### What the user would still run into

None.

#### Doubts

The tests alone wouldn't justify a follow-up. The wrong sentence does, and the tests can go along with it.

#### What changed

I moved from A to B. In the first round I read this rule's new text without comparing it with the code. Member B did,
and the code confirms the point. I would correct this sentence for the same reason I gave in Q5.

Option: B Confidence: confident Limits: none

### Q8: B, first answer

#### As the user

I press Update for a host that isn't answering. Before Farhelm starts installing anything, the machine comes back online
and identifies itself as a different installation. I want Farhelm to stop before changing it.

Separately, if I approve an agent's request to change a host, I expect the approval to apply to the machine I saw.
Renaming it and pointing it at a different machine are very different actions.

#### Decision

Correct one remaining overstatement about when Update can recognize a different machine. Add automated coverage for the
two host approval cases identified in the report. Keep the existing app behavior.

#### Why

The landed correction to R-0AYHN describes the checks when a host remains silent, but still says only the end of the run
can discover a wrong identity. If a compatible supervisor answers during the final check, `revalidate` compares its
identity with the expected one before installation. R-1NQV8 already describes this distinction. Qualify the sentence
accordingly.

The existing approval tests cover removal after a destination change and editing after a displayed field changes. They
miss the complementary cases of successful removal after a rename and refused editing after a destination change. The
existing test helper can arrange both reliably. These are inexpensive protections against future changes to what an
approval authorizes.

The three documentation corrections already have notes for the next refresh. The unrelated intermittent test failure
from landing is recorded in `FLAKES.md`.

#### What the user would still run into

None from these corrections. The previously accepted limits on identifying a host that remains silent would stay
unchanged.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q8: B, final answer

#### As the user

I press Update for a machine that isn't answering. Before installation starts, it comes online and identifies itself as
a different Farhelm installation. I expect Farhelm to stop before changing it.

The app already does that when it has an identity to compare. I'd only notice the remaining problem if a future change
removed that protection.

#### Decision

Correct the remaining overstatement about when Update can detect a different installation. Keep the current behavior.
The two additional host approval tests can wait until that area next changes.

#### Why

R-0AYHN says that in both cases only the end of the run can find a wrong identity. That is too broad when the initial
check finds no supervisor or an incompatible one, but the final check gets a compatible answer.

`ProvisioningService::revalidate` compares that answer with the expected identity before installation. R-1NQV8
explicitly describes this. The correction should limit the end-of-run statement to cases where identity remains
unverifiable during the final check.

This is a small clarification about an important protection. It follows the maintainer's decision to correct inaccurate
written rules.

#### What the user would still run into

None from this correction. The previously accepted behavior when the host remains unidentifiable stays unchanged.

#### Doubts

None.

#### What changed

C persuaded me that the existing tests of competing host changes and the shared locking machinery make the two
complementary approval tests reasonable additions at the next opportunity. They don't warrant a separate follow-up now.

Neither answer addresses the case where a previously silent host gives a compatible answer during the final check. The
landing correction covers continued silence, leaving that distinction unclear.

Option: B Confidence: confident Limits: none

### Q8: C, first answer

#### As the user

Beyond the questions already raised in Q1–Q7, nothing in these landed changes leaves a user-visible problem or an
unresolved product choice. Everything in the plan was about aligning written rules with existing app behavior.

#### Decision

No further fix, follow-up, or decision is needed beyond Q1–Q7.

#### Why

Reviewing the plan, report, and all 14 landed commits shows that all 21 findings are settled (the 21st having already
landed in `#6242`), the three docs-writer notes are queued under `website/docs-notes.d/`, the unrelated test flake found
during landing (`github_checkout_dispatch_paths_preserve_authority_and_require_configuration`) was recorded in
`FLAKES.md`, `TODO.md`, and `deflake/known-flakes.txt`, and the landing adjustments (`R-0AYHN`, `R-4MQ7F`, `R-CZ0W6`,
`R-D30DP`) accurately match already-landed behavior. The only item in the report not covered by Q1–Q7 is two missing
unit tests for trivial comparison closures in `crates/farhelm-helm/src/agent_requests.rs` (allowing host removal after a
rename, and refusing host edit after a retarget). The underlying checked-lock machinery is already tested, so those two
cases can simply be added the next time agent host requests are touched rather than opening a standalone follow-up.
(Updating the pending Tailscale docs note to also mention `%h` naturally belongs inside Q1's follow-up.)

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q8: C, final answer

#### As the user

If I click Update on a host that wasn't answering, and before installation begins a compatible Farhelm on another
machine starts answering at that address, Farhelm should—and does—catch the wrong identity and stop before installing.
Separately, when I approve an agent's request to edit or remove a host, I expect renaming the host not to break a
removal, and pointing the host at another machine to block an edit—and I want automated tests to keep those approval
rules from regressing.

#### Decision

Plan a tiny follow-up to qualify one overstated sentence in the silent-host Update rule so it accurately reflects
pre-install identity revalidation when a compatible supervisor answers, and add the two complementary unit tests for
agent host edit/remove approvals.

#### Why

Checking `revalidate` in `crates/farhelm-helm/src/provisioning/service.rs:3763-3783` confirms Member B's catch: if a
compatible supervisor answers during the final check, Update compares `expected_identity` and refuses before installing
anything (`R-1NQV8` already says so). Yet the newly edited `R-0AYHN` in
`crates/farhelm-helm/src/provisioning/CONTRACT.md` still states unqualifiedly that "only the end of the run can find a
wrong identity." Fixing that clause aligns `R-0AYHN` with both `R-1NQV8` and the code, following the maintainer's rule
to keep specs consistent with implementation. In `crates/farhelm-helm/src/agent_requests.rs`, adding the two missing
complementary tests—refusing an agent host edit after retarget (an approval trust boundary) and allowing an agent host
removal after rename (the exact behavior PR 3 canonized)—is cheap using the existing
`allow_with_a_gui_write_at_the_gate` helper. Everything else from the plan (the 21 findings, docs notes, and landing
flake record) is already settled.

#### What the user would still run into

None.

#### Doubts

None.

#### What changed

Changed from Option A to Option B after verifying Member B's factual catch in `service.rs`: `R-0AYHN`'s unqualified
claim that only the end of the run can detect a wrong identity contradicts `revalidate` and `R-1NQV8` when a compatible
supervisor answers at confirmation. Also adopted Member B's point on the two cheap complementary approval tests, since
edit-after-retarget guards an approval trust boundary and remove-after-rename pins PR 3's rule.

Option: B Confidence: confident Limits: none
