# Follow-ups after Mac app update fixes for settings, warnings, retries, and announcements

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of app-updates-keep-choices
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes to Mac app updates made turning off automatic updates stop an in-progress background update before each
small step that checks a release and before starting the installer. They also fixed update warnings that wrongly claimed
only automatic updates were paused, made a manual update check tell you when a running app has been moved out of the
Applications folder inside your home folder, cleared outdated reinstall warnings when no newer release exists, kept a
manual update check run during another installation from delaying automatic retries by a day, and added spoken
screen-reader announcements for update checks. Seven follow-up questions came out of reviewing these changes:

1. **Turning off automatic updates after the installer has already started downloading the new app:** Turning off
   automatic updates now stops a background update before each small step that checks the release and before launching
   the installer. Once the installer itself has started, however, it downloads the full new app — the longest part of an
   update — and finishes installing it so Farhelm is not left half-installed. On a slow connection, turning off
   automatic updates during that download can still leave a new update waiting for the next restart. Should Farhelm
   leave this boundary as it is, or plan a follow-up to cancel an already-started background update before any installed
   files are replaced (either by downloading inside the app or by adding a cancellation check before replacing files)?
2. **Hidden "Update ready" screen-reader announcement repeating later in the day:** After you check for updates on a Mac
   and an update is waiting for a restart, Farhelm keeps a hidden "Update ready" screen-reader announcement active for
   up to a day (or indefinitely if automatic updates are off, until you check again or restart), even though those words
   are not shown on screen. Whenever the top of the sidebar is redrawn — such as after reconnecting or resizing the
   window between narrow and wide layouts — screen readers can hear "Update ready" repeated, and navigating the sidebar
   encounters a duplicate invisible item beside the visible version button. Should Farhelm leave this as it is, or plan
   a follow-up to clear the hidden announcement shortly after each requested check while keeping the visible update
   indicator in the sidebar?
3. **Update-check screen-reader announcements not manually heard in VoiceOver on a real Mac:** Automated tests verify
   that Farhelm exposes the expected spoken status text, waits for other speech to finish instead of interrupting,
   clears dismissed messages, and announces each new check separately for screen readers. However, this is the first
   time Farhelm has used a hidden spoken announcement for screen readers, and nobody has listened to it in macOS's
   VoiceOver screen reader on a real Mac yet. Should Farhelm accept the automated test coverage as is, or add a manual
   VoiceOver spot-check on a real Mac during the next release?
4. **A moved Mac app still silently stops updating after you quit and reopen it:** A manual update check now tells you
   if you moved Farhelm out of the Applications folder inside your home folder while the app was running. However, if
   you move Farhelm to another folder (such as the main Applications folder), quit it, and reopen it from there — or
   move it while closed — Farhelm still silently disables updates and hides every update control, and running the
   installer again leaves a second copy of Farhelm on your Mac. This issue is already recorded as high priority for
   later review. Should Farhelm leave it as it is, leave it waiting on the general list of issues to review later, or
   promote it to a planned follow-up now?
5. **Setting the Mac's clock backwards during another install stops minute-by-minute retries, and two written rules
   disagree:** When another Farhelm installation is running, automatic update checks normally retry every minute until
   that installation finishes. Farhelm decides whether a daily automatic check is due by comparing the current time
   against when it last checked. Because these recent changes stopped clearing that saved check time when another
   installation is running, setting the Mac's clock backwards past the previous check time during another installation
   now stops minute-by-minute retries and waits up to a day instead. In addition, two of Farhelm's written product rules
   now contradict each other: one describes leaving the previous check time untouched when another installation is
   running, while the other still states that automatic checks keep retrying quietly for as long as another installation
   runs. Should Farhelm leave both alone, leave the behavior alone and add a clock-change exception to the stricter
   written rule, or plan a small follow-up so automatic retries continue every minute regardless of clock movement and
   both written rules agree?
6. **Internal Mac release test could mistake a skipped-install log message for a fresh install:** This affects only
   Farhelm's internal release-testing process and has no direct effect on Farhelm users. Before shipping a Mac release,
   a short automated release test triggers an in-app update and checks the updater's log for a phrase proving that the
   old app's updater installed the new release. A log message reworded by these recent changes — written when an older
   update is already waiting for a restart and an even newer release is out — now contains that same short phrase, so
   the phrase check alone could mistake a skipped install for a fresh install if a newer release were present. Should
   Farhelm leave the release test as it is, or plan a small follow-up to match only the full fresh-install completion
   message and add a test rejecting the skipped-install message?
7. **Anything else needed after these recent Mac app update changes:** Beyond items 1 through 6, does anything else in
   these recent changes need a fix, follow-up, or decision — including three minor issues already recorded for later
   review (the version hover tip still mentioning highlighting new versions while automatic updates are off or paused; a
   manual check clicked in the split second a stopping background check finishes needing a second click; and an older
   warning that a new release could not be verified remaining visible alongside a warning that a waiting update was
   pulled by its publishers, when both already tell you to reinstall manually) and Settings or website wording about
   already-started installers?

## As the user

1. I open Farhelm on my Mac and go to Settings to turn off automatic updates because I want to stay on my current
   version for a while or avoid a large download. Nothing on screen shows whether a background update is running. If
   Farhelm had already launched the installer moments earlier — including right after I opened the app on a day a new
   release came out — that download finishes silently, the version number turns red later, and my next restart puts me
   on the version I meant to avoid. It does not interrupt my running sessions or force a restart, and no further
   automatic updates run afterwards.
2. I use macOS's VoiceOver screen reader, run Check for updates, hear "Update ready", and decide to restart later. Hours
   later I resize the window between narrow and wide layouts or recover from a brief disconnect, and VoiceOver speaks
   "Update ready" again, making me wonder whether another update just arrived. When I move through the sidebar with
   VoiceOver, I also meet "Update ready" twice: once on the version button and once on an invisible item beside it that
   does nothing.
3. I use VoiceOver on a Mac and choose Check for updates. I expect to hear "Checking..." followed by the result, such as
   "Up to date" or "Check failed". If a macOS quirk kept VoiceOver silent, I would hear nothing — the same as before
   these changes — and could still move to the version button in the sidebar to read the status. Nothing breaks and no
   work is lost.
4. I install Farhelm on my Mac and notice it lives in an Applications folder inside my home folder. Doing normal Mac
   tidying, I drag it into the main Applications folder alongside my other apps. Next time I open Farhelm, everything
   appears to work normally, except every update control has quietly vanished. Months later I am still on an old version
   without security fixes, and if I run the installer again I end up with two copies of Farhelm on my Mac and no clear
   hint about which one opens.
5. I would almost never run into this on its own: my Mac's clock would have to jump backwards at the exact moment
   another Farhelm installation is running, and even then an automatic update would only arrive up to a day late. Even
   so, keeping Farhelm's written product rules consistent matters so future changes do not break update behavior.
6. I never see this directly. I only rely on Farhelm's release tests proving that in-app updates actually worked before
   a new release ships to me. As a maintainer running a Mac release test, I want the check that proves Farhelm's updater
   performed the install to accept only a message confirming a fresh install finished, not a message saying an install
   was skipped.
7. After these fixes — and assuming the follow-ups above go forward — Mac app updates honor my settings, give truthful
   warnings, warn me if I moved the app, clear outdated reinstall notices, keep retrying after another install finishes,
   and speak check results to screen readers. The few rough edges left are small: hovering over the version while
   automatic updates are off still mentions highlighting when a new version is ready (while also explaining how to check
   by hand), clicking Check for updates in the exact split second a stopped background check finishes may need a second
   click, and an older warning that a release could not be verified can sit next to a warning that a waiting update was
   withdrawn when both already tell me to reinstall by hand. None of these loses work or leaves me stuck.

## Decision

1. **Turning off automatic updates after the installer has already started downloading the new app — tentative
   (recommendation):** Leave this boundary as it is. Turning off automatic updates stops every background update whose
   installer has not started yet, while an installer that has already started finishes safely without forcing a restart
   and no later automatic updates run. Two of the three council members recommend leaving it as is; the third leans
   toward adding a cancellation check after the installer downloads the update files and before it replaces any
   installed files, though with doubts about the extra complexity. Moving the app download into the desktop app itself,
   or adding cancellation to the separate installer, was turned down by the majority because coordinating cancellation
   with an independent installer that keeps running after Farhelm quits — while still allowing a manual update check to
   proceed and staying compatible across different Farhelm versions — adds fragile complexity to the part of updating
   that must never break, and a pre-replacement check would still finish downloading the new app before discarding it.
   - _Limits:_ If you turn off automatic updates during the window while an invisible background installer is
     downloading the new app, that one update still finishes preparing and waits for your next restart (avoidable by
     adding a cancellation check before files are replaced or by moving the download into the app; small in the
     majority's view because it requires flipping a rarely touched setting during a short silent download window, causes
     no data loss, and never repeats — though one council member noted that opening Farhelm to change the setting can
     itself trigger the background check). Once the installer has started replacing installed files, stopping it halfway
     would risk leaving Farhelm broken without a full rollback mechanism (necessary without rollback support).
2. **Hidden "Update ready" screen-reader announcement repeating later in the day — confident:** Plan a follow-up to
   clear the hidden "Update ready" announcement after about five seconds for each update check you request (matching how
   "Up to date" already clears), while keeping the visible update indicator and its spoken update-ready label on the
   version button until the update is no longer waiting. A later manual check still triggers a fresh announcement even
   if the same update is waiting. Leaving it as it is was turned down because reusing the existing five-second expiry is
   inexpensive, removes a lingering invisible duplicate item from sidebar navigation, and stops unrelated window resizes
   or reconnects hours later from sounding like a new update. Tracking whether VoiceOver actually finished speaking
   before clearing the text was turned down as unnecessary extra machinery for a five-second window.
   - _Limits:_ Reconnecting or switching between narrow and wide layouts during those five seconds can still repeat
     "Update ready" once (avoidable by tracking announcement delivery or keeping the hidden announcement from
     re-triggering across layout switches; small, because the window is only a few seconds). A visible "Check failed"
     notice can also repeat on a layout switch or reconnect until you dismiss it (avoidable in the same way; small,
     because it is an unresolved error shown on screen and dismissing it stops repeats).
3. **Update-check screen-reader announcements not manually heard in VoiceOver on a real Mac — confident:** Accept the
   automated test coverage and leave this as it is, without adding a manual VoiceOver check to the release process.
   Adding a manual VoiceOver check on a real Mac was turned down because manual release checks are reserved for
   high-risk changes without automated verification, whereas here the automated tests verify the spoken messages and
   per-check behavior, the worst-case failure is silent fallback to the readable version button (matching prior
   behavior), and screen-reader support is maintained on a best-effort basis when fixes are low-cost.
   - _Limits:_ Until someone exercises this with VoiceOver on a real Mac, a macOS or VoiceOver quirk — such as VoiceOver
     dropping a fast progress message or combining back-to-back announcements — could go unnoticed (avoidable by testing
     manually with VoiceOver on a real Mac; small, because the update result stays readable on the version button and
     any real-world quirk can be fixed if reported).
4. **A moved Mac app still silently stops updating after you quit and reopen it — confident:** Promote this to a planned
   follow-up now so that a released Mac copy of Farhelm opened outside the Applications folder inside your home folder
   shows a visible warning explaining that updates cannot run from that location and how to move it back (keeping
   development builds quiet, distinguishing a moved app from a second copy when the expected folder already holds
   Farhelm, and having the installer also explain to leave the app where it is installed). Leaving it as it is or
   leaving it waiting on the general list of issues to review later was turned down because moving an app to the main
   Applications folder is routine Mac housekeeping, silently losing updates and security fixes indefinitely breaks
   Farhelm's rule against silent failures, and the recent change only caught the much rarer half of the problem (moving
   the app while open and checking before quitting). Supporting automatic updates from arbitrary folders was turned down
   because updating inside the main Applications folder can require administrator permissions and complicates how
   installation and command-line links locate the app.
   - _Limits:_ Farhelm will still only self-update from the Applications folder inside your home folder, so anyone who
     moved it must move it back and reopen it to regain updates (avoidable in principle by redesigning installation and
     updating to work from arbitrary folders, including folders needing administrator privileges; small, because once
     Farhelm clearly explains the situation, moving the app back is a quick one-time step).
5. **Setting the Mac's clock backwards during another install stops minute-by-minute retries, and two written rules
   disagree — confident:** Plan a small follow-up so automatic update checks keep retrying every minute while another
   Farhelm installation is running regardless of clock movement, while a manual check run during another installation
   continues to leave the automatic schedule untouched, and bring both written rules into agreement. Leaving the two
   rules contradicting each other was turned down because inconsistent product rules must be resolved. Leaving the
   behavior alone and adding a clock-rollback exception to the stricter written rule was turned down because the fix is
   tiny and avoids keeping an obscure clock exception in the written rules.
   - _Limits:_ None beyond the normal one-minute wait between retries while another installation is running (necessary).
6. **Internal Mac release test could mistake a skipped-install log message for a fresh install — confident:** Plan a
   small follow-up to tighten the Mac release test's log check so it accepts only the full completion message confirming
   that the updater installed the tested release, and add a test confirming that the skipped-install message is
   rejected. Leaving the check as it is was turned down because although the current release test turns automatic
   updates off (testing a manual in-app update) and separately checks which version ended up installed, the version
   check only proves what is installed — not that the updater performed the install — and matching the full completion
   line (which has never changed across shipped versions) is a tiny change that keeps the test sound if it later
   expands.
   - _Limits:_ None for users. If Farhelm deliberately rewords that completion message in a future release, the release
     test will need to be updated alongside it (necessary, and failing loudly on a deliberate wording change is better
     than accepting an ambiguous line).
7. **Anything else needed after these recent Mac app update changes — confident:** Nothing further is needed beyond
   items 1 through 6. Leave the three minor issues already recorded for later review to be handled in their normal turn,
   let the next routine documentation refresh update the website wording, and keep the short Settings description under
   the automatic-updates switch plain rather than adding caveats about an already-started installer. Promoting those
   three minor issues ahead of normal review was turned down because none of them loses work or leaves the user stuck,
   unlike the silent loss of updates in item 4.
   - _Limits:_ Until normal later review and the next documentation refresh reach them, hovering over the version still
     mentions highlighting new versions when automatic updates are off or paused, a manual check clicked in the split
     second a stopped background check finishes may need a second click, an older verification warning can sit alongside
     a withdrawn-update warning, and the website omits that an already-started installer finishes (all avoidable by
     fixing those recorded items and updating the website; small, because each is minor, rare, or easily worked around).

## Why

1. On user impact, hitting the started-installer window requires turning off automatic updates during the brief silent
   period after the installer has already launched on a release day; nothing breaks, sessions stay untouched, no restart
   is forced, and no further automatic updates run afterwards. Technically, `crates/farhelm-desktop/src/updater.rs`
   delegates downloading, verifying, and unpacking the release archives to the verified target
   `packaging/installer/install.sh` so shipped updaters stay small and version-agnostic across packaging changes
   (`R-92E25`), and the installer runs detached (`R-6F174`). Moving archive downloads into `updater.rs` would duplicate
   `install.sh`'s asset layout into a permanent interface. Checking for cancellation inside `install.sh` before file
   replacement avoids that duplication, but `desktop-client.json` stores only the automatic-updates toggle and cannot
   distinguish a later manual check joining the run or an app quit mid-download; coordinating a separate durable
   cancellation signal across different app and installer releases adds fragile failure modes to the updater contract
   while still finishing the full archive download before discarding it. `R-0HWDW` and the changelog already state the
   boundary truthfully. Member B's counterpoint is that opening Farhelm to flip the setting itself triggers a background
   check, making the overlap less independent than pure chance.
2. Repeats happen when the sidebar header remounts — on reconnects or when switching between `Sidebar` and
   `MainView::floating_header` across the narrow/wide threshold — not on every frame redraw. Even so, keeping
   `"Update ready"` active in `LiveRegion` (`crates/gui/farhelm-gui/src/update_readout/view.rs`) for up to 24 hours (or
   indefinitely with automatic updates off) causes unexpected late announcements and leaves a lingering zero-sized
   duplicate status element beside the version button, whose accessible name already announces the waiting update and
   restart advice. `VersionReadout` survives disconnects and layout switches and already expires `"Up to date"` after
   five seconds via `InlineFeedback` and `ticker::after`. Extending that five-second per-request expiry to
   `"Update ready"` (covering both ready outcomes while still announcing fresh manual checks) is very cheap and matches
   the 2026-12-24 ruling (`product-council/decisions/2026-12-24-keyboard-and-screen-readers.md`) to fix low-cost
   screen-reader issues.
3. The worst-case failure if macOS swallows a live announcement is silent fallback to the version button, matching prior
   behavior, with zero visual or data risk. Code inspection verifies the chain end to end:
   `gpui_component::live_region::LiveRegion` sets `Role::Status`, `Live::Polite`, label, and value; `vendor/gpui` emits
   that node into `TreeUpdate`; `accesskit_consumer::common_filter` retains zero-sized `Role::Status` nodes because the
   parent does not clip children; and `accesskit_macos` posts `NSAccessibilityAnnouncementRequestedNotification` on add
   or change. `update_answers_are_announced_per_request` verifies the spoken strings, dismissal, and per-request
   identity (Member B noted the isolated test supplies `Role::Status` itself, which could optionally be tightened
   later). This falls well short of the extraordinary risk required to schedule a manual check under Principle 15.
4. Moving a Mac app from `~/Applications` to `/Applications` is routine housekeeping, and silently ending updates
   indefinitely (including security fixes) directly violates the 2026-12-24 no-silent-failures ruling
   (`product-council/decisions/2026-12-24-no-silent-failures.md`). Commit `9629c53cf` caught only the rarer half of the
   same user action — moving a running app and checking before quitting — leaving reopen completely silent.
   `active_bundle` in `crates/farhelm-desktop/src/updater.rs` already has the running executable path, version, and
   `Contents/Versions/` check needed to distinguish a moved release bundle from dev builds and Linux, and
   `review_feedback_queue/moved-app-stops-updating-silently.md` (`high` bucket) already describes the cause and fix.
   Promoting that finding now (rather than creating a duplicate) closes the gap cleanly.
5. On user impact alone, hitting a backwards clock jump during a concurrent install is rare and delays an update by at
   most a day. However, commit `fc1e1c41e` (PR #6397) stopped clearing `last_check` on busy checks for both manual and
   automatic runs, which introduced a contradiction between `R-HYJF9` in
   `crates/farhelm-desktop/src/updater/INTERNALS.md` and `R-ZM85R` in `SHARED/updater-installer.md`. Per the 2026-12-24
   wrong-written-rules ruling (`product-council/decisions/2026-12-24-wrong-written-rules.md`), contradicting rules must
   be reconciled. Restoring `last_check = None` on busy automatic checks alone (while leaving busy manual checks from
   modifying `last_check`, as Members A and B noted) — or tracking a small `retry_busy: bool` flag on `Engine` (as
   Member C suggested) — takes only a few lines plus a clock-rollback test, fixes the regression cleanly, and avoids
   adding a clock-rollback caveat to `R-ZM85R`.
6. In today's short Mac release trial (`releasing/mac-vm-test/trial_guest.py`), `automatic_updates` is forced off
   through `pending` and `require_versions` separately verifies the installed app, marker, and CLI versions, so the
   reworded hold-back log line (`"updater: {baseline} is installed and waits for a restart; not installing {latest}"` at
   `crates/farhelm-desktop/src/updater.rs:1210`) cannot cause a false pass as the trial is currently built. However,
   `require_versions` proves what is installed, not that the updater performed the install; line 187's substring check
   `f'updater: {tag} is installed'` is the sole check proving updater installation, and commit `fc1e1c41e` made that
   substring match a skipped-install line too. Git history confirms the fresh-install completion line
   (`"updater: {latest} is installed; a restart finishes the update"`, line 1268) has been unchanged since `#1600`, and
   `test_trial_guest.py` and `test_guest_operations.py` already use it. Tightening the match to the full completion line
   and adding a negative test for the hold-back line takes roughly five lines, works across all historical releases, and
   keeps the check sound under the 2026-12-24 maintainer-tools ruling
   (`product-council/decisions/2026-12-24-faults-in-maintainer-tools.md`).
7. Reviewing commits `fc1e1c41e`, `9629c53cf`, `e9a52270f`, and `f39e15f1c` against
   `plans/queue/app-updates-keep-choices.md` and `plans/reports/app-updates-keep-choices.report.md` shows the six scoped
   fixes landed cleanly with matching tests, changelog fragments, and updated rules. The three remaining minor findings
   (`review_feedback_queue/version-hover-promises-updates-while-off.md`,
   `review_feedback_queue/reinstall-warning-outlives-withdrawn-update.md`, and
   `review_feedback_queue/update-check-unanswered-as-run-stops.md`) are already tracked in the `other` bucket for
   ordinary triage and cause no data loss or dead end. Website wording updates in the regular docs refresh from
   `releasing/changelog.d/automatic-updates-off-stops-download.md`, and keeping Settings' one-line `HELP_OFF` plain in
   `crates/gui/farhelm-gui/src/settings/app.rs` avoids adding lawyerly caveats to a short toggle subtitle (Principle
   17).

## Where the members differed

- **Q1:** In round 1, Members A and C confidently chose Option A (leave as is), while Member B confidently chose Option
  B (add a final cancellation check in `scripts/install.sh` before file replacement). In round 2, A and C held Option A
  (confident), arguing that adding durable cross-process, cross-release cancellation state to the detached installer
  contract is too much fragility for a brief silent window and still finishes downloading the archive before discarding
  it. Member B stayed on Option B but dropped its confidence to `unsure`; its strongest argument against leaving it as
  is is that opening Farhelm to turn off automatic updates triggers a background check, making the overlap less
  coincidental than pure chance. Result: 2-1 tentative recommendation for Option A.
- **Q2:** In round 1, Member A confidently chose Option A (leave as is, noting that repeats occur only on header
  remounts — reconnects and narrow/wide layout switches — rather than ordinary redraws), while Members B and C
  confidently chose Option B (short ~5-second expiry per check). In round 2, Member A switched to Option B (confident)
  after B and C pointed out that the version button already carries the update-ready label and that leaving the hidden
  element active leaves a useless duplicate item in sidebar screen-reader navigation all day. Result: unanimous and
  confident for Option B.
- **Q3:** All three members agreed unanimously and confidently on Option A from round 1; no debate round was needed.
- **Q4:** All three members agreed unanimously and confidently on Option C from round 1; no debate round was needed.
- **Q5:** All three members agreed unanimously and confidently from round 1 on the same product decision — keep
  automatic busy-install retries running every minute regardless of clock rollback while leaving busy manual checks from
  changing the schedule, and bring both written rules into agreement — so no debate round was needed. Correction to the
  council script's comparison: the script reported a majority rather than unanimous agreement because Member B wrote
  `Option: other` instead of `Option: C`, solely because B (like A, who picked C) preferred restoring
  `last_check = None` on busy automatic checks rather than adding a separate tracking flag as C suggested. In substance
  all three agreed confidently on the exact same product decision.
- **Q6:** In round 1, Member A confidently chose Option A (leave the trial script as is, noting that automatic updates
  are off in the current trial and installed versions are checked separately), while Members B and C confidently chose
  Option B (tighten the log check to the full fresh-install completion line and add a test rejecting the skipped-install
  line). In round 2, Member A switched to Option B (confident) after recognizing that the version check only proves what
  is installed rather than who installed it, and that C's git-history check confirmed the completion line has never
  changed since the updater was added (`#1600`), eliminating compatibility risk with older releases. Result: unanimous
  and confident for Option B.
- **Q7:** In round 1, Members A and C confidently chose Option A (nothing further beyond Q1–Q6), while Member B
  confidently chose Option B (promoting the three already-queued findings on unanswered manual checks, stale reinstall
  warnings on withdrawn updates, and version-hover, Settings, and website wording). In round 2, Member B switched to
  Option A (confident), persuaded that the existing queue preserves those minor fixes for ordinary triage and that
  website wording belongs in the normal docs refresh. Result: unanimous and confident for Option A.

## Members' answers

### Q1: A, first answer

#### As the user

I'm in Settings and turn off automatic updates. Farhelm happens to be downloading a new version at that moment, and
nothing on screen says so. Later the version number turns red because an update is ready, and my next start uses it. I
might think "I just turned that off", but it's a genuine release, it happens once, and it never happens again. For this
to happen, I must flip a switch I touch perhaps once ever during the few minutes per release when a download runs.

#### Decision

Leave it. Turning the switch off stops everything that hasn't reached the installer, and an installer that has started
finishes.

#### Why

The user loses nothing, and the setting holds from then on. The written rule and the changelog entry both describe this
correctly.

The brief's reason for leaving it is weaker than it sounds. The installer downloads and checks everything in a temporary
folder before it changes the installed app, so cancelling during the download wouldn't leave Farhelm half-installed. The
danger starts only afterwards.

A safe cancel would therefore need a reliable signal between the app and the installer about which phase it's in. That
is a subtle new interaction in the part that must never break, for a very small gain.

#### What the user would still run into

An update can still arrive once after switching updates off mid-download. Nothing fundamental requires it. Removing it
would take that cancel signal, or moving the download into the app. A typical user wouldn't meet it, because it needs a
one-time action during a short window.

#### Doubts

Someone on a metered connection might flip the switch precisely to stop a download. But Farhelm doesn't show background
downloads, so they'd hardly know to.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I turn off automatic updates because I want to stay on this version for a while. Settings now says Farhelm only installs
updates when I check manually or run the installer. If a silent download was already running, the version turns red
later and my next start moves me to the new version. I'd be puzzled once. It can't happen again, and it takes flipping a
switch I touch perhaps once, during the minutes per release when a download is running.

#### Decision

Leave it. Turning the switch off stops everything that hasn't reached the installer, and an installer that has started
finishes.

#### Why

B is right that the download is the longer part and that a safe stopping point exists before any installed file changes.
So this is a question of cost, not of possibility.

The cost is a new agreement between the app and an installer that runs on its own and keeps running after the app quits.
The app has to leave a "stop" message that outlives it. It has to withdraw that message if I then ask for a check
myself. A reopened Farhelm, which knows nothing about the earlier download, would have to find it too. The app and
installer also come from different releases, so both sides must keep honoring this. Those are subtle states in the part
that must never break, for a one-time surprise few people will meet.

#### What the user would still run into

One update can still arrive after updates are switched off during its download. Nothing fundamental requires it.
Removing it would take the stop message described above. A typical user wouldn't meet it.

#### Doubts

If downloads often take many minutes, or Farhelm starts showing them, more people would meet this and B would become the
better choice.

#### What changed

Nothing in the decision. B's strongest point is that the switch's promise doesn't cover most of the download. That's
true, but it's a mismatch in one short window, and B's own doubt about coordinating across releases is the reason I'd
leave it.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I launch Farhelm and turn off automatic updates because I want to stay on the current version for a while. Settings
tells me Farhelm will now install updates only when I ask. Nothing suggests an update is already underway. A few minutes
later, the version turns red. Quitting and reopening Farhelm puts me on the version I meant to avoid.

#### Decision

Plan a follow-up so turning off automatic updates prevents a background update from being installed while its files are
still downloading. Once Farhelm has begun replacing installed files, let it finish safely.

#### Why

The distinction between downloading the installer and downloading the app is invisible to me. It also puts most of the
download outside the protection I thought the switch gave me.

The installer in `scripts/install.sh` already downloads, verifies and unpacks both archives before handing them to the
program that changes the installation. That gives us a natural place for a final cancellation check. I would preserve
that division of work and the existing verification machinery.

The cancellation needs to survive quitting the app, and a check I explicitly requested should still proceed. Both matter
more than immediately interrupting a network transfer.

#### What the user would still run into

A transfer already underway might finish before Farhelm discards it. Stopping it sooner would require interruptible
downloads. That matters on metered connections, but requires switching the setting during a background download.

An installation already changing files finishes. Undoing it would require a safe rollback mechanism. Settings should
explain this boundary.

#### Doubts

The additional coordination between the app and an independently running installer deserves care, particularly across
releases.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I've been away for a week and want to stay on my current Farhelm version while I finish a project. I open Farhelm and go
straight to Settings to turn off automatic updates. Nothing suggests an update is underway. Later the version turns red,
and the next time I open Farhelm I'm running the release I wanted to avoid.

#### Decision

Let turning off automatic updates prevent a background update from being installed while its archives are downloading.
Once replacement of installed files begins, let it finish safely.

#### Why

The timing isn't entirely coincidental. Opening Farhelm to change this setting also triggers a background check. Someone
returning after a release has a reasonable chance of doing both together.

The installer already stages both archives before changing installed files. It could check for cancellation at that
boundary without the app needing to know which phase the installer has reached or sending a signal that might interrupt
replacement.

That still requires an optional cancellation mechanism that survives quitting the app, respects explicit requests and
remains compatible with older updaters. I think honoring the choice through the longest part of the update warrants that
cost.

#### What the user would still run into

A transfer underway might finish before the installer discards it. Interruptible downloads would eliminate that
remaining bandwidth cost. An installation already replacing files would finish, since reversing it safely would require
rollback support. Settings should explain the boundary.

#### Doubts

The frequency of this situation is unknown, and maintaining cancellation across releases is a legitimate cost.

#### What changed

The other members strengthened the case against moving downloads into the app. I still favor a final cancellation check
because startup makes the two events less independent than their rarity argument assumes.

Option: B Confidence: unsure Limits: small

### Q1: C, first answer

#### As the user

I'm using Farhelm on my Mac and open Settings to turn off automatic updates—maybe because I'm on a slow or metered
connection, or I want to stay on my current version for a while. Nothing on screen shows whether a background update is
happening. If Farhelm had already started downloading the new app seconds earlier, I might later notice the red
update-ready badge appear anyway and wonder why my toggle didn't take effect. Even then, Farhelm wouldn't force me to
restart or interrupt my sessions, and no further automatic updates would happen.

#### Decision

Leave it as it is. Turning off automatic updates stops any background update whose installer has not started yet, while
an installer that has already started finishes safely without forcing a restart.

#### Why

Hitting this requires a narrow coincidence: turning off automatic updates during the brief silent window after the
release's installer has already launched on a day a new release shipped. Even then, the consequence is small—one
already-started release finishes staging safely, sessions stay untouched, and no later automatic checks run.

Stopping the archive download inside `install.sh` would add real inherent complexity. `updater.rs` delegates downloading
and unpacking the tarballs to the verified target `install.sh` so shipped updaters stay small and version-agnostic
across future packaging changes (`R-92E25`). Moving archive downloads into `updater.rs` would duplicate `install.sh`'s
asset table and create a new permanent updater–installer contract, while adding cross-process cancellation to a detached
installer (`R-6F174`) introduces fragile signal/state coordination to avoid aborting `farhelm internal install`
mid-update. The written rule (`R-0HWDW`), install guide, and changelog already describe the real boundary truthfully.

#### What the user would still run into

If you turn off automatic updates during the brief window while an invisible background installer is downloading the new
app binary, that one download finishes and leaves the update waiting for restart. Nothing fundamental requires this—a
cancellation check before file replacement could avoid it—but a typical user is unlikely to hit that coincidence or be
meaningfully harmed by it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I open Settings on my Mac and turn off automatic updates because I want to stay on my current version for a while or
save bandwidth. Nothing on screen shows whether a background update is running. If Farhelm had already launched the
installer seconds earlier, that update finishes staging in the background and the version turns red later, waiting for
my next restart. It doesn't force a restart or interrupt my sessions, and no further automatic updates run.

#### Decision

Leave it as it is. Turning off automatic updates stops any background update whose installer has not started yet, while
an installer that has already started finishes safely without forcing a restart.

#### Why

Hitting this requires flipping a rarely touched setting during the brief silent window after `install.sh` has started on
a release day. Even then, nothing breaks, sessions keep running, and the setting holds from then on.

Member B's proposal—adding a final cancellation check in `scripts/install.sh` before file replacement—avoids moving
archive downloads into `updater.rs`, but still adds fragile cross-process, cross-release coordination on a permanent
interface (`R-92E25`, `R-6F174`). Because `desktop-client.json` only stores the automatic-updates toggle and not whether
the user later joined the run with a manual check, `install.sh` cannot simply read the setting file; the app would have
to pass and maintain a separate cancellation signal that remains correct if the app quits mid-download or if an older
app runs a newer installer. Even then, as Member B notes, the archive download itself would already have finished before
being discarded, so metered bandwidth isn't saved either. That complexity isn't worth a rare one-time coincidence
already documented truthfully in `R-0HWDW`, the install guide, and the changelog.

#### What the user would still run into

If you switch off automatic updates during the brief window while an invisible background installer is downloading the
new app, that one update finishes staging and waits for restart. This is avoidable in principle with a pre-replacement
cancellation signal, but a typical user won't hit that timing coincidence or be harmed by it.

#### Doubts

None.

#### What changed

Held Option A. Member B's suggestion to check inside `scripts/install.sh` before file replacement is cleaner than
downloading archives in the app, but it still requires a new cross-process signal (the settings file alone cannot
distinguish a user-joined check or an app quit) and still finishes the large download, which is not worth adding
complexity to the detached installer contract for a rare, harmless window.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I use VoiceOver and check for updates. I hear "Update ready" and decide to restart later. Hours later I make the window
much narrower, or the app reconnects, and I hear "Update ready" again. It's two words, it's still true, and it waits for
other speech to finish. I'd shrug. I'd care if it happened whenever I switched sessions or typed, but it doesn't.

#### Decision

Leave it. An occasional true reminder that an update is waiting is acceptable.

#### Why

The words repeat only when the top of the sidebar disappears and comes back, or moves. That means a reconnection, or
crossing the width where the window switches to its narrow layout. Ordinary redraws don't repeat them, because the
announcement fires only for a new item or changed text. The brief's "whenever the sidebar header redraws" makes it sound
more frequent than it is.

The maintainer called screen reader support "a little bit more best-effort" and worth fixing when it isn't costly. This
fix is cheap: give the hidden words the five-second life that "Up to date" already has. It would still need its own
state, a test and a rule change, for a rare and harmless repeat. If someone is changing this readout anyway, it's a
reasonable thing to include.

#### What the user would still run into

A repeated "Update ready" after a reconnection or a switch between narrow and wide layout. Nothing fundamental requires
it, and the short expiry would remove it. A typical screen reader user would rarely hear it and wouldn't be much
bothered.

#### Doubts

If the connection drops repeatedly, the words would repeat each time. That user has a bigger problem, though.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I use VoiceOver, check for updates, hear "Update ready", and decide to restart tonight. Hours later I narrow the window
and hear "Update ready" again. I might wonder whether another update arrived. When I move through the sidebar, I also
meet "Update ready" twice: once on the version button, and once on an invisible item beside it that does nothing.

#### Decision

Say "Update ready" once per check I ask for, then clear the hidden words after about five seconds. The version button
keeps saying that an update is ready until it no longer is.

#### Why

The announcement answers my check, so it's useful once. After that it only repeats or gets in the way.

Nothing is lost by clearing it. I checked the version button, and its spoken name already says "update ready" along with
the version and what to do.

The fix is small and copies something that exists, because "Up to date" already disappears after five seconds. That
timer also survives reconnecting and changing layouts. The maintainer's standard for screen readers was best effort, but
fix it when it isn't costly, and this isn't costly.

#### What the user would still run into

Reconnecting or changing layout within those five seconds can still repeat the words. Nothing fundamental requires it.
Removing it would take remembering what was already announced. Few people would notice.

"Check failed" can also repeat until it's dismissed. That is a visible message about something still unresolved, and
dismissing it stops the repeats.

#### Doubts

Nobody has heard how often VoiceOver really repeats this.

#### What changed

I chose to leave it before. I had weighed only the rare repeats. C pointed out that the invisible item also stays in the
way of someone browsing the sidebar all day, and B that the button already carries the same information. Together they
make the lingering words useless as well as occasionally noisy, and I had already said the fix was cheap.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I ask Farhelm to check for updates, hear “Update ready,” and decide to restart after finishing my work. Later I resize
the window or reconnect to my helm and hear the same announcement again. I wonder whether another update arrived or
whether something has changed about the one I already knew about.

#### Decision

Give “Update ready” a short announcement lifetime for each check I request. Keep the update indicator and its accessible
name available until the update stops being ready.

#### Why

An answer to my check is useful once. Rebuilding part of the window is unrelated to that check.

The version control already identifies itself to screen readers as having an update ready and includes the restart
advice. Clearing the separate announcement therefore leaves the information available to someone returning to the
sidebar.

The existing five-second expiry for “Up to date” is a good model. The readout survives disconnections and layout
changes, so it can remember that the announcement expired. The expiry needs to cover both successful outcomes that mean
an update is waiting, and a new request must get its own announcement even when the version hasn't changed.

#### What the user would still run into

Reconnecting or changing layouts within those few seconds could still repeat the announcement. Eliminating that
possibility would require tracking announcement delivery or keeping its accessibility element stable across layout
changes. The brief overlap makes it a small nuisance.

Someone returning later can still discover the update through the version control.

#### Doubts

The exact circumstances in which VoiceOver repeats the words haven't been observed. An ordinary redraw alone doesn't
establish that it will.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I check for updates, hear “Update ready” and decide to restart later. Hours later I rearrange my windows and hear the
same announcement. I wonder whether another update arrived. I'd prefer to hear the answer when I ask and be able to find
it again when I choose.

#### Decision

Expire the hidden “Update ready” announcement after about five seconds per requested check. Keep the visible update
indicator and its accessible name until the update stops being ready.

#### Why

The same answer should be announced again when I ask again. Changing window layouts or reconnecting to my helm has no
bearing on whether I requested an update.

The readout already survives these transitions and manages a five-second expiry for “Up to date.” Extending that
mechanism to the readiness announcement is inexpensive. The update button independently identifies itself as having an
update ready, so expiring the announcement preserves access to the information.

This also removes a redundant item from screen-reader navigation for the rest of the day.

#### What the user would still run into

Reconnecting or crossing the layout threshold during those five seconds could repeat the announcement. Avoiding that
would require tracking delivery or preserving the accessibility element across those transitions. The short overlap
makes it a small nuisance.

#### Doubts

The actual frequency of repeated speech in VoiceOver remains unknown.

#### What changed

Member A correctly distinguishes ordinary redraws from the header disappearing and returning. That reduces the expected
frequency. I still favor expiry because the answer can otherwise linger indefinitely with automatic updates off, and the
existing timer provides an inexpensive remedy.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I use VoiceOver on my Mac while working in Farhelm. I run a manual update check and hear "Update ready," which is
helpful once. Then I keep working for the rest of the day—resizing my window between narrow and wide layouts or
recovering from a brief disconnect. Each time the sidebar header redraws, VoiceOver interrupts what I'm doing to
announce "Update ready" again, even though nothing changed and the red update indicator is already sitting in the
sidebar if I want to check it.

#### Decision

Plan a follow-up to clear the hidden "Update ready" announcement after it has been announced once (for example after a
few seconds, like "Up to date"), while keeping the visible update indicator in the sidebar.

#### Why

A stale hidden announcement that lingers for up to a day—or indefinitely with automatic updates off—turns a helpful
one-time confirmation into recurring audio clutter whenever the window reconnects or crosses the narrow/wide header
threshold. It also leaves a hidden zero-sized "Update ready" element sitting in the header for screen-reader navigation
all day beside the red update button that already announces the waiting update.

The fix is small and fits an existing mechanism. `VersionReadout` already expires `"Up to date"` after five seconds via
`InlineFeedback` and `ticker::after`, and `accesskit_macos` triggers `NSAccessibilityAnnouncementRequestedNotification`
on `node_added` whenever the live region is re-mounted in a new parent (`MainView::floating_header` vs. `Sidebar`) or
after disconnect. Expiring the hidden `"Update ready"` announcement on the same short timer (or clearing it once
announced for that `notice_id`) keeps per-request re-announcement intact for a new manual check while eliminating
all-day repeats.

#### What the user would still run into

If the window reconnects or resizes during the brief few-second window before the announcement clears—or while an
undismissed "Check failed" notice remains visibly shown—a screen reader can still hear that status once more. Avoiding
even that would require tracking already-announced text per request across remounts, which is avoidable, but a typical
user would rarely notice a short-window repeat or a repeat of a visible, dismissible error.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I use VoiceOver on my Mac, run Check for updates, and hear "Update ready." I decide to restart later. Hours later I
resize my window across the narrow/wide threshold or recover from a brief disconnect, and VoiceOver announces "Update
ready" again—making me wonder whether another update just arrived or something changed, even though the red update
indicator is already sitting in the sidebar.

#### Decision

Plan a follow-up to give the hidden "Update ready" announcement a short lifetime per check (such as a few seconds, like
"Up to date"), while keeping the visible update indicator and its accessible label in the sidebar.

#### Why

Member A is right that the brief overstated the trigger: repeats happen when the sidebar header remounts (reconnections
or switching between narrow and wide layouts), not on every frame redraw. Even so, leaving `"Update ready"` active in
the live region for up to 24 hours—or indefinitely with automatic updates off—causes two avoidable annoyances:
unexpected repeat announcements later in the day when the user wasn't checking for updates, and a lingering duplicate
zero-sized `"Update ready"` node sitting in the accessibility tree beside the red update button all day.

The maintainer's 2026-12-24 guidance on screen readers was "best-effort, but since it seems like this is not costly, we
should fix it." Here the fix is very cheap: `VersionReadout` already survives disconnects and layout switches and
already expires `"Up to date"` after five seconds through `InlineFeedback` and `ticker::after`. Giving `"Update ready"`
the same short per-request lifetime eliminates all-day repeats and the lingering ghost node while keeping fresh
announcements for any later manual check.

#### What the user would still run into

A reconnect or narrow/wide layout switch inside those few seconds—or while an undismissed "Check failed" notice stays
visibly shown—can still repeat the announcement once. Avoiding that completely would require tracking announcement
delivery across remounts, which is avoidable, and small given the brief window and the dismissible visible error.

#### Doubts

None.

#### What changed

Held Option B. I adopted Member A's factual precision that repeats occur on header remounts (reconnects and narrow/wide
switches) rather than ordinary redraws, and Member B's point that a late repeat sounds like a new event. Because the fix
reuses `InlineFeedback`'s existing five-second expiry at very low cost, it fits the maintainer's bar for low-cost
screen-reader fixes.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I use VoiceOver and choose Check for updates. I expect to hear "Checking…" and then the answer. If the announcement
didn't work, I'd hear nothing, as before this change, and would have to move to the version number to find out. That's
annoying, but nothing breaks and nothing is lost.

#### Decision

Accept the automated tests and don't schedule a manual VoiceOver check.

#### Why

The worst outcome is the old silence, so this is nowhere near the extraordinary risk that would justify a manual check.
The principle against recommending manual tests fits exactly.

I also read the libraries involved. The component's documentation describes this use: a zero-size region that announces
without showing anything. The Mac accessibility library requests a spoken announcement when such an item appears with
text or its text changes. I found nothing there that skips an item for having no size. The tests check that the item is
there with the right words and the polite setting. What remains untested is the last step, between that library and
macOS.

#### What the user would still run into

None known. If VoiceOver turned out to stay silent, the result would still be readable at the version number, and it
would be an ordinary bug to fix when reported.

#### Doubts

I read the code and heard nothing. Something specific to macOS could still swallow the announcement.

Option: A Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I select Check for updates from the keyboard and keep listening. I want to hear whether Farhelm is working, whether it
found anything and whether I need to do something. Having to hunt through the sidebar after each check would make the
feature considerably less useful.

#### Decision

Accept the automated coverage without adding a VoiceOver spot-check to the release procedure.

#### Why

The tests exercise the announcement text, polite delivery setting, dismissal, repeated requests and the distinction
between requested and background updates. They also exercise the rendered window. The GUI framework passes accessibility
elements through to the Mac accessibility adapter, including elements with zero-sized bounds.

Those are meaningful checks of the parts Farhelm controls. One detail in the brief overstates them. The isolated test
supplies the status role itself, so that assertion could be strengthened.

The remaining uncertainty concerns actual speech. This is a new convenience for accessing information that remains
available elsewhere, and the maintainer has explicitly accepted best-effort screen-reader support. It falls well short
of the risk that would justify adding a manual release check.

#### What the user would still run into

VoiceOver might omit an announcement or combine rapid progress changes. A user could still inspect the version control
for the result. Automated coverage of the Mac accessibility events would narrow that uncertainty, although it couldn't
establish exactly what every listener hears.

#### Doubts

No actual VoiceOver result was available. I would reconsider if users reported missing results or if Farhelm started
relying on these announcements as the only way to learn something important.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

If I use VoiceOver on a Mac and choose Check for updates, I expect to hear "Checking…," then the result such as "Up to
date" or "Check failed." I don't care how Farhelm tests that, only that VoiceOver actually speaks it and nothing visual
breaks.

#### Decision

Accept the automated accessibility-node test coverage and leave this as is, without scheduling a manual VoiceOver pass.

#### Why

Farhelm's principles reserve manual verification for extraordinarily risky changes that lack automated coverage, and the
maintainer has noted that screen-reader support is best-effort when low-cost. This change has low blast radius—it cannot
affect sessions, data, or visuals (visual screenshot goldens are verified unchanged)—and has direct automated coverage.

Checking the implementation end to end confirms the macOS path matches AccessKit's contract:
`gpui_component::live_region::LiveRegion` writes `Role::Status`, `Live::Polite`, `label`, and `value`; `vendor/gpui`
emits that node into `TreeUpdate`; `accesskit_consumer::common_filter` includes `Role::Status` even at zero size because
the parent does not clip children; and `accesskit_macos` posts `NSAccessibilityAnnouncementRequestedNotification`
directly on the window when `node.value()` is added or changes. `update_answers_are_announced_per_request` verifies
every status string, dismissal, per-request node identity, and clipping from visible text.

#### What the user would still run into

Until someone exercises this with VoiceOver on a real Mac, a macOS or VoiceOver quirk—such as VoiceOver coalescing a
medium-priority announcement during another focus event, or awkward cursor navigation over a zero-sized hidden status
node—could go unnoticed. Removing that uncertainty takes testing with VoiceOver on a Mac (avoidable), but given the
verified AccessKit path and best-effort scope, typical users are unlikely to be bothered.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I install Farhelm and find it in an Applications folder inside my home folder, which looks odd. I drag it to the normal
Applications folder, as I would with any Mac app. It opens and works. Months later I'm on an old version without
security fixes. Nothing told me, and Check for updates is simply gone. If I run the installer again, I have two
Farhelms. I'd be angry, because I did something ordinary.

#### Decision

Plan the fix now. A release copy opened from the wrong place shows a visible warning that it can't update itself, why,
and how to move it back. The installer also says to leave the app where it is, and points out a moved copy where it can
recognize one.

#### Why

The step is ordinary, the loss is silent and lasts indefinitely, and it includes security fixes. The maintainer called
not failing silently "pretty much a basic principle". Only rarity against extreme complexity excuses it, and neither
applies here.

The landed change helps only until the app is quit, so most people who move the app will never see its message. The
queued finding already describes the cause and a fix, so more triage would add little. The follow-up should settle that
finding, not duplicate it.

#### What the user would still run into

Farhelm would still have to live in the home folder's Applications to update itself. Nothing fundamental requires that.
Removing it would take an installer and updater that work wherever the app is, including folders that may need an
administrator. Once the app explains itself, moving it back is a one-time nuisance.

#### Doubts

How many people move the app is a guess. The warning must not appear in development builds or on Linux.

Option: C Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I move Farhelm into the Mac's usual Applications folder alongside my other apps. It opens normally, so I assume
everything still works. Months later I discover I'm missing releases and can't find Check for updates. Following the
installation instructions again leaves me with two copies, and I don't know which one the Dock opens.

#### Decision

Promote this now. A released Mac app opened from the wrong folder should visibly explain that it cannot update there and
how to return it to the Applications folder inside my home folder.

#### Why

Moving an app into Applications is ordinary Mac housekeeping. The consequence here is indefinite loss of updates,
including potential security fixes, without any warning.

The new message helps only while the original process is running and someone asks for a check. The much more durable
problem begins on reopening.

Farhelm already recognizes a release bundle and checks its location. It should preserve the reason that updating is
unavailable and show it on the version readout. Genuine development builds should remain quiet. The warning should also
distinguish a move from opening a second copy when the expected location is already occupied.

The existing queue item identifies the right problem. I would promote that item rather than create another.

#### What the user would still run into

Someone who wants Farhelm in a different folder must move it back and reopen it to regain updates. Supporting arbitrary
locations would require changing how installation, command-line links and subsequent updates find the same copy. A clear
one-time remedy is reasonable.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I install Farhelm on my Mac and later tidy up Finder by dragging it from my personal Applications folder into the main
`/Applications` folder, which is where almost all my Mac apps live. Next time I open Farhelm, everything seems to work
normally—except every update button and setting has quietly disappeared. Farhelm never checks for updates again, never
warns me about security fixes or withdrawn releases, and never tells me why. If I eventually run the installer again to
get a newer version, I end up with two separate copies of Farhelm on my Mac.

#### Decision

Promote this to a planned follow-up now so that a release build of Farhelm opened outside `~/Applications` warns the
user that updates stopped and explains how to move it back.

#### Why

Silently disabling updates forever after one of the most routine actions on macOS directly breaks the principle against
silent failures and the maintainer's 2026-12-24 ruling on them. Worse, this plan just fixed the smaller half of the same
user action—warning when you move a running app and check before quitting—while leaving the far more common case (moving
the app while closed, or quitting and reopening it) completely silent. Fixing one case while leaving the adjacent one
silent is the exact pattern to avoid.

Leaving it in the general review queue delays a known `high`-bucket issue that the landing review already singled out as
the most important leftover. The code change is modest and clear: `active_bundle` in `updater.rs` already has the
running executable path, version, and `Contents/Versions/` check needed to distinguish a moved release bundle from a dev
build or Linux build, so surfacing a warning on the version readout (plus noting the fixed folder in `install.sh`'s
output) closes the whole gap cleanly.

#### What the user would still run into

Farhelm still will not self-update from `/Applications` or another folder; the user still has to move it back to
`~/Applications` once warned. Supporting in-place updates from arbitrary folders is avoidable in principle (though
`/Applications` often requires elevated privileges), and moving the app back once after a clear explanation is small.

#### Doubts

Whether to also have the installer detect an existing copy in `/Applications` belongs in the follow-up's planning rather
than blocking promotion here.

Option: C Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I can't come up with a realistic situation. My Mac's clock would have to jump backwards while another Farhelm install is
running, and stay behind long enough to matter. Even then, my update arrives up to a day late and I'd never know.

#### Decision

Restore the earlier behavior, so automatic checks keep retrying every minute until the other install finishes, whatever
the clock does. The user's own check still leaves the schedule alone.

#### Why

On user impact alone I'd leave this. But the two written rules contradict each other, and the maintainer wants such
conflicts resolved, so something has to be edited either way.

This plan introduced the problem. Before it, an automatic check that found another install running cleared the time of
the last check, which kept it due. The plan removed that for every check, although only the user's own checks needed the
change. Putting it back for automatic checks takes about two lines and needs no new tracking, so the follow-up is
smaller than option C suggests.

One sentence in the stricter-sounding clock rule then changes to say that only the user's check leaves the time as it
was. The alternative is to write a strange clock exception into the rules and keep it there. When the fix is this
simple, the plain promise is better: retries continue until the install is done.

It isn't urgent and can travel with other updater work, such as Q4.

#### What the user would still run into

None.

#### Doubts

Revising only the rule is also defensible, since no user would notice the difference. I read the code but didn't run the
change against the tests.

Option: C Confidence: confident Limits: none

### Q5: B, first answer

#### As the user

I run the installer while Farhelm is open. I expect Farhelm to try again soon if it happens to check at the same time. I
can't think of an ordinary situation where I'd notice that correcting the Mac's clock also changed that retry schedule.

#### Decision

Keep automatic retries going while another installation is busy, regardless of clock corrections. A busy check I request
should leave the existing automatic schedule alone.

#### Why

The consequences are modest and the combination of events is unusual. I would accept a written exception if fixing it
required a more complicated scheduler.

There is a simpler answer than the proposed separate retry tracking. Before this change, an automatic check that found
the installer busy cleared the last-check time, making the next wake due regardless of the clock. Restore that behavior
for automatic checks only. For a busy manual check, retain the existing value exactly as the landed change does.

That covers both cases the plan cares about. A manual check cannot cancel ongoing retries or start unnecessary ones
after a completed daily check. It also removes the clock regression without another piece of state.

Update the scheduling rule to describe those two cases, and cover a clock correction in the existing retry tests.

#### What the user would still run into

None beyond the ordinary wait for the other installation to finish and the next scheduled retry.

#### Doubts

The cited decision about rare harmless glitches is absent from this checkout. The previous implementation and the
maintainer's decision about inconsistent written rules are available and sufficient here.

Option: other Confidence: confident Limits: none

### Q5: C, first answer

#### As the user

I'm using Farhelm while another Farhelm install happens to be running, and at the same time my Mac's clock steps
backwards past when Farhelm last checked for updates. Instead of retrying a minute later once the other install
finishes, Farhelm stops retrying and waits up to a day to check again. Most users would never notice this exact
coincidence, though keeping Farhelm's written rules consistent matters so future changes don't break update behavior.

#### Decision

Plan a follow-up to track busy-install retries separately from the wall-clock last-check time, so automatic retries
continue every minute regardless of clock movement and both written rules hold without caveats.

#### Why

Leaving two written rules contradicting each other (`R-HYJF9` vs. `R-ZM85R`) is ruled out by the maintainer's 2026-12-24
decision to always bring specs and code back into consistency. Between revising `R-ZM85R` to add a clock-step exception
(Option A) and fixing the code (Option C), fixing the code is cleaner and cheaper in inherent complexity.

This stall is a regression introduced by PR #6397: previously, a busy automatic check cleared `last_check` to `None`, so
it always retried on the next tick regardless of clock movement. Overloading `last_check: Option<SystemTime>` to encode
both "when the daily check ran" and "keep retrying a busy lock" is what created the clock-step hole. Adding a private
`retry_busy: bool` on `Engine` (set when a due/automatic check returns `Busy`, cleared on any non-busy result, and
checked in `automatic_due`) is roughly five lines plus a small test. It restores the cleaner behavior, removes the
regression, and avoids polluting `R-ZM85R` with an obscure clock-rollback exception.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q6: A, first answer

#### As the user

I never see this. I'd care only if a release whose updater was broken passed its trial and reached me. That can't
realistically happen through this log line.

#### Decision

Leave the trial script as it is.

#### Why

The false match is even less likely than the brief says. The reworded line is written only by an automatic check, and
the trial requires automatic updates to be off in the old app, stopping with an error if they aren't. So the line
shouldn't appear in this trial at all, whether or not a newer release exists.

The trial also checks separately that the installed app, its marker and its command-line tool are all the tested
version. A skipped install would fail there, whatever the log said.

The maintainer's standard for these tools is a seriousness filter: "Serious stuff gets fixed, minor stuff doesn't." A
check that passes wrongly would be serious, but this one can't in the trial as it's built. Matching a few more words of
the line would be a tiny change if someone is editing that check anyway. It doesn't deserve a plan.

#### What the user would still run into

None.

#### Doubts

If the trial is later changed to run with automatic updates on, the loose match could begin to matter. The separate
version check would still catch an update that wasn't installed.

Option: A Confidence: confident Limits: none

### Q6: A, final answer

#### As the user

I never see this. I rely on it indirectly: if the trial says that Farhelm updated itself to the tested release, I want
that to have happened.

#### Decision

Make the trial accept only the message that says an update was just installed, and add the skipped-install message as an
example it must reject.

#### Why

I still think this can't produce a wrong pass today. The skipped-install message comes only from automatic checks, and
the trial insists that automatic updates are off.

But the check has one job, which is to show that Farhelm's updater did the installing. The separate version check shows
what is installed, not who installed it. So the log line is the only evidence for that point, and since this plan its
accepted words fit two different events. The check is now sound only because of a setting enforced elsewhere in the
script.

The fix is about as small as a fix gets: a longer phrase and one more test example. I confirmed that the completion
message was added together with the updater and hasn't been reworded in the code since, so older releases in the trial
should still match. It doesn't need a plan of its own and can go along with the other updater follow-ups.

#### What the user would still run into

None.

#### Doubts

By the maintainer's "minor stuff doesn't get fixed" filter, leaving it is also defensible. If it needed more than a few
lines, I'd leave it.

#### What changed

I chose to leave it before, partly because I said the version check would catch a skipped install. That was incomplete,
because it can't tell an update by Farhelm from an install by hand. C's point that the completion message never changed
also removes the risk of breaking trials of older releases.

Option: B Confidence: confident Limits: none

### Q6: B, first answer

#### As the user

I wouldn't see this directly. As someone relying on a tested release, I'd want the release trial to distinguish Farhelm
successfully installing an update from Farhelm merely finding that someone already installed it.

#### Decision

Tighten the trial's evidence check to recognize the message confirming completion of the update. Include the
skipped-install message among the examples it must reject.

#### Why

The brief overstates the risk in the current trial. The skipped-install message comes from an automatic check, and the
trial requires automatic updates to be off before the old app launches and through the pending-update observation. It
also rejects a public default newer than the candidate during selection and independently checks that the installed
version, app and command-line tool agree.

I couldn't establish a valid current trial that would pass wrongly through this particular message.

Still, the check explicitly exists to establish that the updater performed the installation. Its accepted phrase now
means two different things. The actual completion message has a distinctive continuation, and the existing test already
supplies that complete message. Rejecting the other one is an exceptionally small improvement to a check whose purpose
is to catch misleading evidence.

#### What the user would still run into

None. The maintainer may have to update the check if the completion message changes deliberately. A failed trial in that
case is preferable to accepting ambiguous evidence.

#### Doubts

The trial exercises older releases, so the tightened match should accommodate any genuine completion wording those
supported versions use.

Option: B Confidence: confident Limits: none

### Q6: B, final answer

#### As the user

I wouldn't see this directly. As the maintainer reviewing a release trial, I'd want to know both that the new version is
installed and that the old app's updater successfully put it there. Those are different questions.

#### Decision

Tighten the release trial's log check to recognize the installation completion message. Add a test that rejects the
message about skipping installation.

#### Why

The current trial disables automatic updates, which should prevent the ambiguous message from appearing. It also
independently checks the installed version, app and command-line tool. I see no demonstrated false pass in the intended
trial today.

However, the independent version checks establish what's installed. They cannot establish which action installed it.
That's precisely why the trial also asks for evidence from the updater.

The completion message has stable wording, and the existing test already uses the complete phrase. Requiring that phrase
and checking the misleading example involves little additional maintenance. It keeps the evidence meaningful even if the
trial setup subsequently changes or stops behaving as intended.

#### What the user would still run into

None. A deliberate change to the completion message would require updating the trial alongside it.

#### Doubts

None.

#### What changed

Member A's strongest point is that the problematic message shouldn't appear in the current trial. I agree, which makes
this low priority. Member C's history check resolves my concern about compatibility with older releases. Given the small
cost, I still favor correcting the ambiguous check.

Option: B Confidence: confident Limits: none

### Q6: C, first answer

#### As the user

I never run Farhelm's internal release-testing scripts, so I wouldn't see this directly. I do rely on those checks to
prove that automatic updates actually work before a release ships to me. As the maintainer running a Mac release trial,
I want the check that proves the updater installed the tested release to pass only when the updater actually installed
it, not when it logged that it skipped an install.

#### Decision

Plan a follow-up to tighten the release trial script's log check so it matches only the fresh-install completion line.

#### Why

The maintainer's 2026-12-24 ruling on faults in maintainer tools sets a clear bar: fix tool faults that can falsify
results or let a check pass wrongly. Commit `fc1e1c41e` reworded the hold-back log line in `updater.rs` to
`"updater: {baseline} is installed and waits for a restart; not installing {latest}"`, which now matches
`trial_guest.py`'s substring check `f'updater: {tag} is installed'`—a check whose sole purpose is proving the updater
performed the install rather than a manual install or no-op.

Even though the short trial normally does not expose a release newer than the candidate, `trial_guest.py` also runs
historical paths and guards against operator mistakes. Checking git history shows the fresh-install line
`"updater: {latest} is installed; a restart finishes the update"` has been identical since the updater was first added
(`#1600`), and `test_trial_guest.py` and `test_guest_operations.py` already use that exact string. Tightening the match
to that full line and adding a negative test for the hold-back line is about five lines with zero risk to older
releases.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q6: C, final answer

#### As the user

I never run Farhelm's internal release-testing scripts, so I wouldn't see this directly. I do rely on release trials
proving that the updater actually installed the candidate release before it ships. As a maintainer running a Mac release
trial, I want the check that proves updater installation to accept only the fresh-install completion log line, not a
skipped-install line.

#### Decision

Plan a follow-up to tighten the release trial script's log check so it matches only the fresh-install completion line,
and add a test confirming the skipped-install line is rejected.

#### Why

Members A and B rightly checked `trial_guest.py` and established that in the current trial as built, `automatic_updates`
is forced off through `pending` (and `require_versions` checks the installed version separately), so the hold-back line
should not appear during today's short trial.

Even so, the specific check at `trial_guest.py:187` exists solely to prove that the updater—not a manual
install—performed the installation, and commit `fc1e1c41e` accidentally introduced a second log line containing its
exact substring (`f'updater: {tag} is installed'`) that means the opposite ("waits for a restart; not installing").
Checking git history resolves Member B's doubt about older releases:
`"updater: {latest} is installed; a restart finishes the update"` has been unchanged since the updater was first added
(`#1600`), and `test_trial_guest.py` and `test_guest_operations.py` already use that full line. Tightening the match to
that full phrase and adding a negative test is roughly five lines, works for every shipped release, and prevents a
future change to the trial (such as testing automatic updates) from silently accepting a skipped install.

#### What the user would still run into

None.

#### Doubts

None.

#### What changed

Held Option B. Member A's strongest argument—that automatic updates are currently forced off during the trial—is
factually right, so the immediate risk is low. I still favor Option B because the fix is ~5 lines, works across all
historical releases since `#1600`, removes a phrase collision introduced by this plan, and keeps the updater-evidence
check truthful on its own if the trial ever expands.

Option: B Confidence: confident Limits: none

### Q7: A, first answer

#### As the user

I check for updates, turn the automatic ones off, or read a warning about a stuck install. After this work, those mostly
behave and read as I'd expect. The remaining oddities I could meet are small. With automatic updates off, hovering over
the version still promises to highlight new versions. A check requested in the split second when a background check
stops can go unanswered, and asking again works.

#### Decision

Nothing further is needed beyond the answers above.

#### Why

I looked through the report, the commit descriptions and the main updater changes for anything not raised in Q1–Q6.
What's left is already recorded in the review queue:

- the hover text that promises updates while they're off
- the unanswered check
- the reinstall warning that stays after a waiting update is withdrawn

None of them loses anything or leaves the user stuck, so ordinary triage is the right place. This plan adds a few more
moments when the unanswered check can happen, but each is still a fraction of a second.

The website's update page doesn't mention that a started installer finishes. The changelog entry says so, and the next
docs refresh reads it. The two fixes slightly over the size guideline, and the small wording differences the report
lists, need no action.

#### What the user would still run into

The three queued issues above. Nothing fundamental requires them, and each has a fix described in the queue. The hover
text is the one a typical user might meet, and it's mildly misleading at most, because the same hover also explains how
to check by hand.

#### Doubts

I read the code and ran nothing. A real update on a real Mac wasn't part of this work's testing either.

Option: A Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

I turn off automatic updates and then check for updates myself. Almost always I get an answer. If my click lands in the
instant when a background check is stopping, I see "Checking…" and then nothing, so I click again and it works. If I
hover over the version, it says it will highlight when a newer version is ready, which is a little misleading with
updates off. Neither costs me anything.

#### Decision

Nothing further is needed beyond the other answers. The remaining issues stay in the review queue for ordinary triage.

#### Why

B's three points are real, but all of them are recorded already, with causes and suggested fixes. The question is only
whether they should skip the line, and none is serious enough:

- **The unanswered check:** turning updates off and then checking sounds common, but a click while the background check
  is still working is handled properly. Only a click in the brief gap after it decides to stop is lost. This plan adds
  more such gaps, but each is still far below a second, and asking again works.
- **The stale reinstall warning:** it needs a release that can't be verified and also a withdrawn update waiting for a
  restart. That user is already being told to reinstall by hand.
- **The wording:** the version hover has its own queue entry. The website is updated in the regular docs refresh, which
  reads the changelog entry describing this. The sentence in Settings is wrong only in the short window from Q1.

Q4 is different, because there an ordinary action silently ends all updates.

#### What the user would still run into

The issues above, until triage reaches them. Nothing fundamental requires them. The hover text is the only one a typical
user might meet, and it also says how to check by hand.

#### Doubts

If someone is already changing the updater for Q4 and Q5, including the unanswered check would be sensible.

#### What changed

Nothing in the decision. B's best argument is that the new "stopped" result makes the unanswered check easy to fix.
That's a good reason to fix it when triage reaches it, not a reason to promote it.

Option: A Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I turn automatic updates off and immediately ask Farhelm to check for the version I want to install now. I briefly see
“Checking…” and then nothing. I can't tell whether it found an update, failed or ignored me.

I'd also be confused if Farhelm kept telling me it couldn't verify an update that was no longer available.

#### Decision

Follow up on the unanswered manual check and the stale reinstall warning when a waiting release is withdrawn. Correct
the update explanations in Settings, the version hover and the website to agree with the actual behavior.

#### Why

The first problem has a concrete cause. A manual request can join a background check after it has decided to stop but
before it finishes publishing its result. The new stopping points create more opportunities for this. The new `Stopped`
result also provides a straightforward opportunity to start the waiting user's check immediately.

The withdrawn-update case still returns before clearing an obsolete reinstall warning. Clear that warning when nothing
newer remains, while preserving the withdrawal warning and refusal to replace the withdrawn version.

The wording deserves another pass. Settings promises only manual installations when automatic updates are off. The
website makes a similarly broad promise. The version hover could simply explain that the indicator appears when a newer
version **has been installed**. That remains true regardless of who installed it.

Use the existing queue findings for these issues. The small departures from the plan's estimates and proposed wording
need no further decision.

#### What the user would still run into

A withdrawn waiting release still needs manual recovery. Automatic replacement requires establishing that the user's
local state will survive it, which deserves separate work.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q7: B, final answer

#### As the user

I could turn automatic updates off, immediately request a check and get no answer. Asking again would work. I could also
read a confusing explanation of when the version number highlights, or receive outdated reinstall advice beside a
warning that already tells me to reinstall.

#### Decision

Leave the three existing findings in ordinary review triage. Handle the website wording in the normal documentation
refresh and keep Settings consistent with whichever cancellation boundary is chosen in Q1.

#### Why

The unanswered check is worth fixing, especially since this work introduces additional opportunities for it. But the
request must arrive after the background check has decided to stop and before it publishes its result. The opportunity
is brief, and retrying works.

The stale reinstall warning requires both an earlier verification failure and a withdrawn waiting release. The
withdrawal independently requires manual recovery, so the stale explanation doesn't ordinarily change the necessary
action.

The version hover describes something that still happens after a manual installation. It could be clearer about who
initiates the update, but the setting itself is accessible and the ambiguity is already recorded.

None of these warrants moving ahead of ordinary triage. The small departures from the plan's estimates and proposed
wording also need no further decision.

#### What the user would still run into

The three queued problems remain until addressed. Their remedies are to retry a request caught by cancellation, clear
obsolete verification advice independently of withdrawal, and clarify the version hover. Each is avoidable, with limited
consequences under the circumstances above.

#### Doubts

None.

#### What changed

I previously treated identifying worthwhile fixes as sufficient reason to promote them. The other members persuaded me
that the existing queue already preserves those fixes and that their consequences don't justify accelerating them
through this review.

Option: A Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

With the six fixes from `app-updates-keep-choices` landed—and assuming the follow-ups in Q2, Q4, Q5, and Q6 are
handled—update warnings tell the truth, turning off automatic updates stops pre-installer fetches, moving a running app
produces a clear error on check, stale reinstall warnings clear, and busy user checks don't delay automatic retries.

#### Decision

Nothing else needs a fix, follow-up, or decision beyond Q1–Q6.

#### Why

Inspecting all four landed commits (`fc1e1c41e`, `9629c53cf`, `e9a52270f`, `f39e15f1c`), the plan, and the report shows
the six scoped fixes were implemented cleanly with matching tests, changelog fragments, and updated rules (including
`R-SEXFD` for `LiveRegion`).

The remaining leftovers noted in the report do not warrant promotion from this review:

- `version-hover-promises-updates-while-off.md` (the idle hover sentence appearing when automatic updates are off or
  inside paused warnings) is already queued for ordinary triage.
- `reinstall-warning-outlives-withdrawn-update.md` is already queued and requires both an unverifiable release and a
  withdrawn waiting update, where the user is already told to reinstall manually.
- `update-check-unanswered-as-run-stops.md` is already queued, requires winning a sub-millisecond window right as a
  stopped background check finishes, and retrying immediately works.
- Letting an already-in-flight request finish and report a real failure matches the plan and `R-68QRQ`.
- Updating the docs website for started installers is handled by the next normal docs refresh reading
  `automatic-updates-off-stops-download.md`.

#### What the user would still run into

Until ordinary triage and the next docs refresh pick them up, the version hover still mentions highlighting for new
versions when automatic updates are off or paused, a check clicked in the exact sub-millisecond a stopped background
check ends can go unanswered until clicked again, and the docs website omits that a started installer finishes. These
are avoidable, and small because each is minor or already tracked in the normal queue.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

With `app-updates-keep-choices` landed—and assuming the follow-ups from Q2, Q4, Q5, and Q6 go forward—update warnings
are truthful, turning off automatic updates stops pre-installer fetches, moving a running app produces a clear error on
check, stale reinstall warnings clear, and busy checks preserve retries. The remaining rough edges are minor: the
version hover still mentions highlighting for new versions when automatic updates are off or paused, and a manual check
clicked at the exact instant a stopped background check finishes can need a second click.

#### Decision

Nothing else needs a fix, follow-up, or decision beyond Q1–Q6.

#### Why

All four landed commits (`fc1e1c41e`, `9629c53cf`, `e9a52270f`, `f39e15f1c`) cleanly settle their scoped findings with
matching tests, changelog fragments, and updated rules.

Member B's proposed additions do not justify promoting work out of the existing queue:

- `update-check-unanswered-as-run-stops.md` and `reinstall-warning-outlives-withdrawn-update.md` are already in
  `review_feedback_queue/` (`other` bucket). One requires clicking Check inside a sub-millisecond race (and retrying
  works); the other requires both an unverifiable release and a withdrawn waiting update that already tells the user to
  reinstall manually. Unlike Q4's `high`-priority silent permanent loss of updates, these belong in ordinary triage.
- `version-hover-promises-updates-while-off.md` is likewise already queued for ordinary triage.
- Settings' one-line `HELP_OFF` ("Farhelm only installs updates when you check manually or run the installer yourself.")
  should stay plain under Principle 17 rather than adding lawyerly caveats about already-started installers.
- Website docs follow the normal docs refresh from `releasing/changelog.d/automatic-updates-off-stops-download.md`.

#### What the user would still run into

Until ordinary triage and the next docs refresh run, the version hover still mentions highlighting for new versions
while automatic updates are off or paused, a check clicked in a sub-millisecond stop race may need a second click, a
stale verification warning can sit beside a withdrawn-update warning, and the website omits that a started installer
finishes. All are avoidable and small.

#### Doubts

None.

#### What changed

Held Option A after reviewing Member B's four points and checking `crates/gui/farhelm-gui/src/settings/app.rs`. Three
are already tracked in `review_feedback_queue/` as minor `other`-bucket items and belong in ordinary triage, the website
updates via the normal docs refresh, and adding started-installer caveats to Settings' short toggle subtitle would
violate Principle 17.

Option: A Confidence: confident Limits: small
