# Follow-ups after improving desktop app startup, error messages, and Mac session behavior

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of app-starts-and-explains
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes improved how the Farhelm desktop app starts and reports errors: it keeps checking while a slow background
service finishes starting, quotes the service's error and log location when startup fails, reassures you that your
sessions are still running if Farhelm stops unexpectedly, opens the window when another Farhelm manages this computer so
you can use Take over, spares the Mac background service when you stop a session the app was opened from, adds missing
open-source license notices for agent logos, and defaults Mac sessions without a language setting to US English with
UTF-8. Five follow-up questions came out of reviewing these changes:

1. **Startup advice when an incompatible background service was set up over SSH:** When the desktop app cannot open
   because an incompatible version of Farhelm's background service is running on this computer, the startup alert
   advises stopping it if you started it by hand, or otherwise rebooting the computer — which also ends every running
   session. If another Farhelm set this computer up as a remote host over SSH, rebooting does not reliably clear that
   service (on Linux it restarts automatically on boot, and on a Mac whether logging back in reloads it is unverified).
   Simply telling a Mac user to update or uninstall this computer from the other Farhelm also fails: once the desktop
   app is installed on a Mac, another Farhelm refuses remote Update and Uninstall over SSH and points the user back to
   the desktop app. Should Farhelm leave the startup alert as it is, reword it for remote-SSH services, or open the app
   window with this computer marked incompatible and give accurate non-reboot recovery steps?
2. **Adding this same computer over SSH and choosing Take over there:** If another Farhelm manages this computer and you
   open the desktop app here, add this same computer back into Farhelm by its SSH address, and click Take over on that
   SSH entry, the built-in entry for this computer becomes marked as a duplicate. On the next launch, the desktop app
   hangs for 30 seconds and fails with a generic timeout instead of opening the window — locking you out of remote hosts
   and out of the Hosts screen where you would remove the extra SSH entry. Should Farhelm leave this lockout as it is,
   open the app window (or fail fast with a clear explanation) when the built-in entry is marked as a duplicate, or make
   the built-in entry always win over a self-SSH entry?
3. **Naming the other Farhelm during a version-mismatch startup refusal:** When an incompatible background service
   blocks startup and another Farhelm manages this computer, the background service now reports which other Farhelm
   manages it (as a short identifier), yet the startup alert ignores that owner and shows only the generic
   stop-or-reboot message. Should Farhelm leave the startup alert as it is, or include the other Farhelm's identifier
   whenever it is known and explain what to do?
4. **Mac-only fixes tested only on Linux so far:** Two Mac-focused fixes — sparing the Mac background service when
   stopping a session the desktop app was opened from, and defaulting Mac sessions without a language setting to US
   English with UTF-8 — have automated background-service unit tests that ran on Linux. Supporting checks already passed
   on cloud-hosted Macs (confirming without Farhelm on two Mac versions that apps opened from the Dock and Mac
   background jobs really start without a language setting, and running a desktop-side unit test confirming that a newly
   started background service does not inherit the originating session's markers), while neither fix has run end-to-end
   inside the real Mac desktop app or a remote Mac's background service because the project's dedicated test Mac was
   offline. Should Farhelm accept the existing automated unit-test coverage, plan a follow-up to run automated checks on
   a cloud-hosted Mac, or request a one-time manual test pass on a real Mac?
5. **Anything else needed after these changes:** Beyond those four questions, does anything else in these changes need a
   fix, follow-up, or decision — including whether the written product rule and draft release note saying the app opens
   and offers Take over while another Farhelm manages this computer need their own follow-up to qualify incompatible
   versions?

## As the user

1. My laptop's Farhelm set up my Mac mini (or Linux workstation) as a remote host over SSH. Later I sit down at that
   computer and open the Farhelm desktop app, which happens to be on a different version. The app refuses to open at all
   — cutting me off from my other hosts too — and tells me to reboot, which would kill my running agents. On Linux, the
   old remote service comes right back after the reboot anyway; on a Mac, if I try to update or uninstall it from my
   laptop instead, my laptop refuses because the desktop app is installed and tells me to update from the app that won't
   open. I want access to my other hosts right away, a clear explanation of which side is older, and steps to stop the
   old service without rebooting.
2. Another Farhelm has been managing my computer. I open the desktop app here, add this computer by its familiar SSH
   address, and click Take over on that SSH entry. Everything seems fine until I quit and reopen Farhelm: the app waits
   30 seconds and quits with a generic timeout on every launch. I cannot even open Hosts to delete the extra SSH entry,
   so I am locked out of every host until I repair internal app data by hand.
3. I open Farhelm on a computer managed by another Farhelm on a different version. The startup alert suggests that
   Farhelm started the background service itself or that I started it by hand, and tells me to reboot — even though
   Farhelm already knows which other Farhelm manages this computer. Seeing that identifier would tell me at once why the
   service is there and keep me from cutting off the other machine or rebooting for nothing.
4. On my Mac, I open the Farhelm desktop app from inside a Farhelm session, stop that session, and expect my other
   sessions to stay manageable. I also expect file names with accents or Japanese characters in Mac sessions to display
   cleanly instead of turning into question marks. I care that both work reliably on a Mac, not which machine ran the
   tests.
5. Beyond the incompatible-version startup handling, the duplicate self-SSH lockout, and the Mac test coverage above, I
   open the app and everything works as promised: slow starts wait patiently, startup failures show the actual error and
   log location, unexpected stops tell me my sessions are still running, the app opens when another Farhelm manages this
   computer, open-source license notices for agent logos appear, and Mac sessions handle UTF-8 text. If I read that the
   app opens and offers Take over when another Farhelm manages this computer, I would want the incompatible-version
   exception to stay accurate once item 1 settles what happens there.

## Decision

1. **Startup advice when an incompatible background service was set up over SSH — tentative (recommendation):** Plan one
   follow-up (combined with item 3) to open the app window with this computer marked as incompatible instead of blocking
   the whole app, name the other Farhelm when known, explain which side needs updating, and give accurate
   platform-specific steps for stopping an older background service without rebooting — never advising a reboot or
   sending a Mac user to remote Update or Uninstall actions that the other Farhelm refuses once the desktop app is
   installed. Leaving the current reboot alert was turned down because it destroys running sessions and fails to clear a
   Linux remote service; simply rewording the refusal alert to advise remote Update or Uninstall was turned down because
   it creates a dead-end loop on macOS, and refusing to open cuts off unrelated remote hosts even though the Hosts
   screen inside the window already knows how to display an incompatible local host. Tentative because two members
   marked themselves unsure about widening startup to open the window instead of stopping at a smaller accurate refusal
   alert, and because the exact local-stop steps for a leftover Mac remote service still need checking on a Mac.
   - _Limits:_ Local sessions on this computer remain unavailable until the versions agree (necessary: incompatible
     versions cannot talk to each other). Stopping an older independently installed service locally may still require
     running a command in a terminal until Farhelm offers to replace it (avoidable by building guided replacement of
     another Farhelm's service with ownership verification and explicit consent, turned down for this uncommon
     transition because stopping the service leaves running sessions alive and automatic replacement would overturn the
     ownership safeguard; small).
2. **Adding this same computer over SSH and choosing Take over there — confident:** Plan a follow-up (combinable with
   items 1 and 3) to open the app window when the built-in entry for this computer is marked as a duplicate — matching
   how the app opens when another Farhelm manages this computer — so Hosts shows which entry already reaches this
   computer and lets you remove the extra SSH entry and click Retry instead of hitting a 30-second lockout. Leaving the
   lockout alone was turned down because the user reached it through normal in-app controls and cannot reach Hosts to
   undo it; making the built-in entry automatically displace the SSH entry was turned down to avoid complex priority and
   settings-merge rules that override an explicit Take over choice.
   - _Limits:_ Until you remove the extra SSH entry and click Retry in Hosts, the built-in entry stays marked as a
     duplicate and this computer stays connected through the SSH entry (avoidable by automatically transferring
     ownership and settings back to the built-in entry; small, because the setup is rare, Hosts already explains the
     two-click fix on screen, and no work is lost).
3. **Naming the other Farhelm during a version-mismatch startup refusal — confident:** Plan a follow-up (combined with
   item 1) to show the other Farhelm's short identifier whenever one is reported during a version mismatch, explain
   which side needs updating and that changing versions can disconnect that other Farhelm, and pair it with item 1's
   accurate non-reboot recovery advice (showing it in Hosts when the window opens, or in the alert if the narrower
   fallback is chosen). Leaving the identifier out was turned down because Farhelm already has it and currently suggests
   wrong explanations instead.
   - _Limits:_ An older incompatible background service may not report who manages it, and a fresh installation may have
     no earlier record of that owner, leaving Farhelm unable to name anyone (necessary, because the fact is
     unavailable). The other Farhelm is shown by its short four-character identifier rather than a computer name, which
     may require checking the other installation (avoidable by collecting and exchanging hostnames between
     installations; small, because this overlap is uncommon and matches what Hosts already displays).
4. **Mac-only fixes tested only on Linux so far — tentative (recommendation):** Accept the existing automated unit-test
   coverage and move on without scheduling a dedicated Mac-testing follow-up or a manual verification pass (2–1). A
   one-time manual test on a real Mac was turned down under the principle against recommending manual tests for narrow,
   unit-tested fixes; building a dedicated end-to-end Mac harness was turned down as disproportionate to the small logic
   changes. Tentative because one member favored adding the two existing background-service unit tests (for session
   stopping and default language) to the existing automated Mac test suite.
   - _Limits:_ Neither fix has run end-to-end inside the real Mac desktop app or a remote Mac's background service,
     leaving some residual uncertainty about an unexpected Mac-only interaction (avoidable by running the existing
     background-service unit tests in the automated Mac test suite or adding a full Mac integration check; small,
     because the changed logic is narrow, the desktop-side test confirming that a newly started background service does
     not inherit the originating session's markers already passed on a cloud-hosted Mac, and the missing-language cause
     was confirmed on two Mac versions).
5. **Anything else needed — confident:** Nothing else needs to happen beyond items 1 through 4. Aligning the written
   product rule and draft release note about opening the app and offering Take over when another Farhelm manages this
   computer belongs inside item 1's follow-up rather than a separate plan, so both are updated once after
   version-mismatch startup behavior is settled.
   - _Limits:_ On a Mac, Farhelm defaults sessions without a language setting to US English rather than reading the
     Mac's regional setting, and shell startup files that set a language only when none is already set will keep
     Farhelm's US English default (avoidable by looking up the system region; small, because UTF-8 works, explicit shell
     startup choices still override it, and the release note explains the effect on sorting and dates). If a release
     ships before item 1 lands, its final release note should clarify that the app still refuses to open — and cannot
     take over — when versions are incompatible (avoidable by editing the draft note now; small, because draft release
     notes are edited before each release anyway).

## Why

1. Option B in the brief had a fatal flaw on macOS: once `~/Applications/Farhelm.app` or `/Applications/Farhelm.app`
   exists, another Farhelm refuses both remote Update and Uninstall over SSH (`R-5SQ6A`), directing the user back to the
   desktop app that refuses to open. Meanwhile, rebooting does not clear an SSH-provisioned Linux systemd user service
   (`R-WYK2G`), and on macOS `R-6CS4N` states that reconnecting over SSH after a reboot does not reload the launchd job
   while screen-login auto-load is unverified — and rebooting destroys running sessions, whereas stopping the supervisor
   leaves sessions alive. Opening the window with the local host in `HostStateView::VersionSkew` (aligning with the
   queued finding `local-service-fault-hides-remote-hosts.md` and Q2) fixes the root problem: the embedded helm is
   already running when the mismatch is detected, remote hosts stay accessible, the in-app updater stays reachable when
   the app is the older side, and Hosts already renders `VersionSkew` with `other_manager`. Automatically replacing a
   foreign supervisor was rejected because it would overturn the ownership safeguard (`R-8TBZK`) without reliably
   establishing who installed it. Because opening the window widens an earlier startup-refusal rule (`R-93MYF`) and the
   exact macOS local-stop steps for a leftover SSH launchd job need verifying on a Mac, an accurate non-reboot refusal
   alert remains a defensible fallback for the maintainer to weigh.
2. Adding this computer over SSH and choosing Take over uses normal UI controls rather than hand-editing internal state,
   so Principle 10 does not excuse a permanent 30-second startup lockout (`await_local_supervisor_until` in
   `crates/farhelm-desktop/src/lib.rs`, where `local_supervisor_refusal` returns `None` for `HostStateView::Duplicate`).
   Code inspection showed the trigger is narrower than the brief implied: once the built-in local host has recorded the
   machine's identity, SSH registration rejects a second claim, so the lockout occurs only when another Farhelm owned
   the machine from the start and SSH registration claimed it first. Allowing `HostStateView::Duplicate` to open the
   window (matching `#6425`'s `OwnedElsewhere` path) is tiny and surfaces `duplicate_remedy` (`R-JWFRY` in
   `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`), which already instructs the user to remove the extra SSH entry
   and click Retry, avoiding Option C's complex priority and state-merge rules.
3. The data is already wired: `HostStateView::VersionSkew` (`crates/farhelm-proto/src/ui_channel.rs`) carries
   `other_manager: Option<String>` (a four-character helm tag, misnamed `other_owner` in the brief), populated from the
   skew handshake or remembered from `OwnedElsewhere` (`crates/farhelm-helm/src/manager.rs`). Currently
   `local_supervisor_refusal` discards it with `..` and blames either the app or a manual launch. Surfacing
   `other_manager` (control-escaped like `peer_build`), branching on which side is newer, and pairing it with Q1's
   accurate recovery steps is small and follows the maintainer's 2026-12-24 ruling
   (`2026-12-24-messages-tell-the-truth.md`). When `other_manager` is only known from an earlier connection, the wording
   should say who last managed the host, and making a Farhelm installation's own short tag easy to find helps users
   match it on the other machine.
4. The two fixes are narrow and backed by direct unit tests: `snapshot_proc`
   (`crates/farhelm-supervisor/src/service/sweep.rs`) removes `std::process::id()` from its process `HashMap` before
   matching; `SpawnInputs::command` (`crates/farhelm-desktop/src/lib.rs`) strips session markers via
   `scrub_session_identity`, whose unit tests already ran and passed on GitHub-hosted macOS in the next landing round
   (run `51847653919`, noted in `tools-spec-lookup.report.md`); and `add_mac_language`
   (`crates/farhelm-supervisor/src/service/core/host_launch.rs`) inserts `LANG=en_US.UTF-8` into a `BTreeMap` when
   `LC_ALL`, `LC_CTYPE`, and `LANG` are absent or empty, after the missing-locale premise was verified on hosted macOS
   15.8.3 and 26.7.3. Principle 15 rules out Option C (manual testing). The majority (A and C) judged a separate
   follow-up plan (Option B) disproportionate because GitHub-hosted Macs cannot reach a remote Mac's `Background`
   launchd domain and building full launch-and-stop Mac integration machinery for one removed process-table entry is not
   worth its own plan, whereas Member B noted that `snapshot_proc`'s existing unit test exercises OS-specific process
   environment inspection (`macOS` vs. `Linux`) and could be added cheaply to the existing Mac CI test selection.
5. Reviewing the report and all seven landed commits (`b6c414498` through `e6d5d10df`) found no additional runtime bugs.
   The tension between `R-X4HJ6` (and the draft release note promising the app opens and offers Take over when another
   Farhelm manages this computer) and `R-QPEP8` / `R-93MYF` (version-mismatch refusal and unavailable takeover) will be
   directly affected by Q1's decision, so updating them in Q1's follow-up avoids rewriting both twice (and release-time
   curation rewrites `releasing/changelog.d/` fragments anyway). The macOS 26 zsh `en_US.UTF-8` vs. `C.UTF-8` choice was
   settled with evidence and documented in the draft release note, Linux session-stop behavior was accepted by the
   maintainer, and neighboring issues are already tracked in `review_feedback_queue/`.

## Where the members differed

- **Q1 (script comparison corrected):** The council script reported `no majority (compare the 'other' answers yourself)`
  because it only compares single option letters and never treats `other` as agreement. Reading the final answers shows
  all three members converged on the same direction in round 2: opening the app window with this computer marked
  incompatible, naming the other Farhelm when known, explaining which side needs updating, and giving accurate
  non-reboot recovery steps that account for `R-5SQ6A` on macOS. In round 1, A and B both chose `other` (`unsure`, with
  A marking `Limits: avoidable` and B marking `Limits: small`), while C chose Option B (`confident`, `necessary`). In
  round 2, C moved to `other` (`unsure`, `small`) after seeing the `R-5SQ6A` dead-end loop on macOS, A lowered `Limits`
  from `avoidable` to `small` after confirming that stopping the service preserves running sessions, and B moved to
  `confident`. Because A and C remained `unsure` on widening startup behavior to open the window versus a smaller
  accurate refusal alert fallback (and the exact macOS local-stop steps still need checking on a Mac), Q1 is
  **tentative**. The best argument against opening the window is that it broadens an earlier startup-refusal rule
  (`R-93MYF`) beyond a wording fix.
- **Q2:** All three members agreed unanimously and confidently on Option B from round 1 (all noting by code inspection
  that the trigger requires another Farhelm holding the machine before the local entry records its identity).
- **Q3:** All three members agreed unanimously and confidently on Option B from round 1 (all correcting the brief's
  field name from `other_owner` to `other_manager`, a four-character helm tag, with B additionally noting that exposing
  the app's own tag makes it easier to match on the other machine).
- **Q4:** Split 2–1 across both rounds, making Q4 **tentative**. Members A and C held Option A (`confident`) in both
  rounds, while Member B held Option B (`confident`). During debate, B dropped its round-1 request for a full end-to-end
  launch-and-stop Mac scenario and narrowed its proposal to adding the existing `farhelm-supervisor` process-cleanup and
  language unit tests to the existing automated Mac test job, arguing that the process test inspects real OS process
  environments where macOS differs from Linux. A and C agreed that adding those existing tests would be cheap if someone
  touches the Mac job anyway, but maintained it does not justify its own follow-up plan.
- **Q5:** In round 1, A and C chose Option A (`confident`), while B chose Option B (`confident`) to align `R-X4HJ6` and
  the draft release note with `R-QPEP8` and incompatible-version startup refusal. In round 2, B moved to Option A
  (`confident`) after agreeing that Q1's follow-up will settle that exact behavior and update both in one pass, making
  Q5 unanimous and **confident**.

## Members' answers

### Q1: A, first answer

#### As the user

My laptop's Farhelm set up my Mac mini over SSH. Later I install the app on the mini. One day it won't open and tells me
to reboot, which also ends my agents. If the old service comes back, I've lost that work for nothing. I'd want to know
what is really in the way, a remedy that works, and access to my other machines meanwhile.

#### Decision

Plan one follow-up with Q3. When another Farhelm may have set up this computer, stop presenting a reboot as the fix.
Open the window with this computer marked unavailable, and show steps that work.

#### Why

B's advice fails on a Mac. The other Farhelm refuses both Update and Uninstall once the desktop app is installed there
(R-5SQ6A). Its refusal says to update from the app, which won't open.

The brief also overstates the Mac case. Farhelm's own rules say that reconnecting after a reboot doesn't start the
service, and that nobody has verified whether login does (R-6CS4N). On Linux the service does return.

The root problem is that one bad local service closes the whole app. A queued finding,
`local-service-fault-hides-remote-hosts.md`, already proposes opening the window, which can display this state. Better
wording alone would be the fallback.

#### What the user would still run into

This computer stays unusable in the app until the old service is removed, possibly by hand. Nothing fundamental requires
that: the app could offer to replace a service that Farhelm installed. Someone with this setup would be bothered.

#### Doubts

The exact steps need checking on a Mac. Opening the window is a larger change than new wording.

Option: other Confidence: unsure Limits: avoidable

### Q1: A, final answer

#### As the user

My laptop's Farhelm set up my Mac mini over SSH, and later I install the app there. One day it won't open and tells me
to reboot, which ends my agents. The error may then return. I'd want to reach my other machines and fix this one without
losing running work.

#### Decision

Open the window with this computer marked as incompatible. Say that another Farhelm may have set it up, and give steps
to stop and remove the old background service. Don't present a reboot as the fix.

#### Why

One bad local service shouldn't close off every remote machine, and the window can already show this state.

Rewording alone still leaves the whole app shut. It also needs the same recovery steps, because "update or uninstall it
from the other Farhelm" is refused on a Mac with the app installed.

Those steps can be much kinder than a reboot. Both the Linux and Mac services are set up so that stopping them leaves
agents and terminals running. The app could then start its own service. If the old service is the newer one, updating
this app is the answer.

If opening the window is judged too much, an accurate alert with these steps is the fallback.

#### What the user would still run into

This computer stays unusable in the app until they run those steps once. Nothing fundamental requires that, since the
app could offer to do it, with permission. I call it small because the setup is uncommon, the steps are on screen, and
running work should survive.

#### Doubts

The steps need checking on a Mac. The queued finding about opening the window hasn't been triaged, and the maintainer
may prefer the smaller change.

#### What changed

B's point that stopping the service needn't end sessions made me check, and the setup code supports it. That moves the
remaining limit from avoidable to small. C is right that the reboot advice is harmful, but C's replacement leads to a
refusal on a Mac.

Option: other Confidence: unsure Limits: small

### Q1: B, first answer

#### As the user

I set up a Mac as a host from my laptop. Later I install the app on that Mac, and it tells me to reboot. I have agents
running there. I'd be upset to lose their work, especially if the same error came back afterwards.

#### Decision

Open the window with this computer marked as needing a compatible version. Explain which side needs updating and how to
stop an older background service without rebooting, including the case where another Farhelm installed it.

#### Why

I should still have access to my other hosts. And restarting a supervisor normally leaves sessions running, whereas
rebooting ends their programs.

Neither proposed remedy works reliably. Linux starts the service again at boot or login. On a Mac, `RunAtLoad` starts a
job when loaded. Reconnecting over SSH after reboot doesn't load it, and loading at screen login is unverified
(R-6CS4N). More importantly, remote Update and Uninstall are refused once the desktop app is installed (R-5SQ6A).

Hosts already represents incompatible versions. Opening the window requires changing the startup rule and giving the
local row appropriate recovery advice. Leave the foreign service untouched.

#### What the user would still run into

Local sessions are unavailable until the versions agree. That incompatibility is real. Stopping an independently
installed service may require a terminal. Automating that safely would require establishing which service owns the
installation and obtaining permission to stop it. Few users install the desktop app over a remotely provisioned host
with incompatible versions.

#### Doubts

Opening the window broadens an earlier decision to refuse startup. A clear, accurate refusal would also be a defensible
smaller change.

Option: other Confidence: unsure Limits: small

### Q1: B, final answer

#### As the user

I set up my Mac mini as a host from my laptop. Later I install Farhelm on the mini. The app tells me to reboot, which
would end my running agents. Even if I leave those agents alone, I can't reach any of my other hosts from this window.
I'd want to keep working while I sort out the mini.

#### Decision

Open the window with this computer marked incompatible. Explain which version needs updating and give platform-specific
instructions for stopping an older service without rebooting. Combine this with Q3 and the existing finding about local
failures blocking remote hosts.

#### Why

Even an accurate refusal would leave unrelated hosts inaccessible. The helm is already running when it detects the
mismatch, and Hosts already displays incompatible versions.

The proposed remote remedy fails on Macs with the desktop app installed (R-5SQ6A). Linux restarts its service
automatically, while automatic loading at Mac screen login remains unverified. Neither warrants advising a reboot.

Replacing a foreign service automatically would also overturn the existing ownership safeguard (R-8TBZK). A short
identifier alone doesn't establish who launched it.

#### What the user would still run into

Someone switching an SSH-provisioned machine to desktop use across incompatible versions may need a terminal to stop its
old service. A guided replacement could avoid that, but would need to identify the installation reliably and explain the
consequences for its other manager. I'd accept clear instructions for this uncommon transition.

#### Doubts

The exact recovery instructions for a Mac need establishing.

#### What changed

The queued finding strengthens the case for opening the window. A is right that manual recovery is avoidable, but I
don't think this particular transition justifies building service replacement machinery.

Option: other Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I previously added my home Mac or Linux workstation as a remote host from my laptop's Farhelm. Later I sit down at that
computer and open the Farhelm desktop app, which happens to be on a different version. The app refuses to open and tells
me to stop the background service if I started it by hand, or otherwise reboot my computer—ending all programs in my
sessions. I reboot, lose my open work, reopen Farhelm, and hit the exact same error because the remote-SSH service
started right back up. I would want accurate advice that tells me this service may have been set up by another Farhelm
over SSH and to update or uninstall it from there instead of wasting a reboot.

#### Decision

Plan a follow-up (combined with Q3) so the startup refusal for an incompatible background service accounts for
remote-SSH services, advising you to update or uninstall this host from the other Farhelm (or update this app if that
service is newer) rather than promising a reboot will stop it.

#### Why

Giving advice that destroys open work and still fails to fix the problem violates our rule against misleading error
messages (confirmed in `2026-12-24-messages-tell-the-truth.md`). On Linux, the SSH-provisioned user service restarts
automatically on boot (`R-WYK2G`); on a remote Mac, `crates/farhelm-helm/src/provisioning/macos.rs` installs a
`LaunchAgents` plist with `RunAtLoad` and `KeepAlive` (even though login auto-load is unverified under `R-N565P`), and
rebooting is the wrong remedy either way. Updating the wording in `local_supervisor_refusal`
(`crates/farhelm-desktop/src/lib.rs`) is small, self-contained, and naturally combines with Q3.

#### What the user would still run into

If an older incompatible service does not report who owns it and the app has no record of starting it, Farhelm cannot
tell for sure whether it came from a crashed local launch, a manual run, or an older SSH setup, so the alert must list
those possibilities rather than naming one cause. That is necessary because neither the older service nor local state
carries the origin.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: C, final answer

#### As the user

My laptop's Farhelm set up my Mac mini over SSH. Later I install the Farhelm desktop app on the mini, and its version
does not match the background service still running from that SSH setup. Today the app refuses to open and tells me to
reboot, which would kill my open work and agents—and on Linux, or if the service starts again on a Mac, I hit the exact
same error afterwards. Even worse, on a Mac, once the desktop app is installed, my laptop's Farhelm refuses to update or
uninstall that host over SSH and points me back to the desktop app that won't open. I want access to my other hosts
meanwhile, a clear explanation of what is in the way, and recovery steps that actually work without rebooting.

#### Decision

Plan one follow-up with Q3: open the app window with this computer marked incompatible instead of closing the whole app,
name the other Farhelm when known, explain which side needs updating, and give accurate non-reboot steps for stopping an
older background service rather than advising a reboot or remote actions that are refused on a Mac.

#### Why

Members A and B caught a fatal flaw in Option B on macOS: once `~/Applications/Farhelm.app` or
`/Applications/Farhelm.app` exists, another Farhelm refuses both Update and Uninstall over SSH (`R-5SQ6A`), creating a
dead-end loop if the startup alert sends the user back there. Meanwhile, rebooting does not clear a Linux SSH service
(`R-WYK2G`), and on macOS `R-6CS4N` confirms SSH reconnection does not reload the job while screen-login auto-load is
unverified. Opening the window (aligning with `local-service-fault-hides-remote-hosts.md` and our Q2 decision) fixes the
root problem: remote hosts stay usable, the in-app updater stays reachable if this app is the older side, and Hosts
already renders `HostStateView::VersionSkew` with `other_manager`.

#### What the user would still run into

Local sessions remain unavailable until versions match, and stopping an older independently installed service locally
may still require a terminal step. Automating replacement of a foreign service safely would require ownership
verification and explicit consent, so it is avoidable, but small because remote hosts stay usable and this overlap is
rare.

#### Doubts

Opening the window broadens startup behavior beyond a wording fix, and the exact macOS local-stop steps for a leftover
SSH launchd job should be checked on a real Mac; a narrower accurate-wording refusal alert would also be a defensible
fallback.

#### What changed

Changed from Option B (`confident`, `necessary`) to `other` (`unsure`, `small`). Members A and B showed from `R-5SQ6A`
that Option B's advice loops on macOS, and convinced me that opening the window with this computer marked incompatible
solves both the remote-host lockout and the dead end. I kept `Limits: small` (with B) rather than `avoidable` (A)
because this version-skewed hybrid setup is uncommon and remote hosts stay reachable, while marking `unsure` so the
maintainer weighs the wider scope.

Option: other Confidence: unsure Limits: small

### Q2: A, first answer

#### As the user

I install the app on a computer that another Farhelm already manages. The app opens, but I add this machine by its SSH
address and press Take over there. It works. The next day Farhelm waits 30 seconds and refuses to open, and so does
every launch after that. I can't undo it, because the entry I need to remove is inside the window. I'd be stuck and
angry.

#### Decision

Open the window when this computer's own entry is marked as a duplicate. Hosts then says which entry to remove.

#### Why

Being locked out of the app, remote machines included, is far worse than the odd step that caused it. It isn't
self-sabotage either, since Farhelm offered that button.

The brief is too broad. If the app has ever connected to its own computer, the SSH entry becomes the duplicate and
nothing breaks. The lockout needs a computer that another Farhelm held from the start, so it is rare.

The fix is tiny. The startup check already opens the window for "managed by another Farhelm", and this state joins it,
plus a test. Hosts already has the right advice for this case: remove the other entry, then Retry. C would add rules
about which entry wins, for little gain. The fix fits in the same follow-up as Q1 and Q3.

#### What the user would still run into

This computer shows as Duplicate until they remove the SSH entry and press Retry. Nothing fundamental requires that, but
it is rare, explained on screen and loses nothing. Meanwhile its sessions work through the SSH entry.

#### Doubts

I confirmed this by reading the code, not by running it.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I've been managing this Mac from another computer. Now I'm setting up Farhelm here too. I add its familiar SSH address
and confirm Take over. Everything seems fine until I reopen the app, wait half a minute and get a timeout. I can't get
back to Hosts to undo what I did.

#### Decision

Open the window when the built-in host is a duplicate. Show which entry already reaches this computer and offer the
usual way to resolve it.

#### Why

This is an ordinary action through the app's own controls. Even if few people want this arrangement, Farhelm shouldn't
lock them out of every host for choosing it.

The trigger is narrower than the brief suggests. Once the local entry has recorded the machine's identity, SSH
registration rejects a second claim. But on first opening while another Farhelm owns the machine, the local entry can
still lack that claim. SSH registration can then get there first.

The duplicate waits for a user decision indefinitely. Hosts already knows how to explain it and offer Retry. Letting
that window open is cheaper and less surprising than inventing a priority rule that overrides the user's choice.

#### What the user would still run into

The built-in entry stays unavailable while the SSH entry holds the machine. The user can keep that arrangement or remove
the SSH entry and retry locally. Automatically transferring its settings and saved view state would require rules for
merging two entries. That seems excessive for someone deliberately using SSH to reach their own computer.

#### Doubts

I traced the registration and startup paths without reproducing the sequence. The startup decision should hold
regardless of how the duplicate arose.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

While another Farhelm manages this computer, I open the desktop app here—which now opens cleanly—and accidentally add
this same computer over SSH (for instance from a list of my machines) and click Take over on that SSH entry. While the
app stays open, Hosts shows the built-in entry for this computer as a duplicate. Later I quit and reopen Farhelm. Now
the app hangs for 30 seconds and exits with a generic timeout error. I cannot even open the window to delete the extra
SSH entry, so I am locked out of Farhelm until I delete its internal database by hand. I would expect the app to open
and show me the duplicate entry so I can remove the SSH copy and get back to work.

#### Decision

Plan a follow-up so the desktop app opens the window when the built-in entry for this computer is marked as a duplicate,
matching how it opens when another Farhelm manages this computer, letting you remove the extra SSH entry and retry right
in Hosts.

#### Why

Adding your own machine through normal UI controls is not hand-editing internal files, so Principle 10 does not excuse a
permanent 30-second startup lockout with no in-app recovery. Opening the window (rather than failing fast) is crucial
because the remedy lives inside Hosts. The GUI already implements complete duplicate guidance for the built-in local
entry (`duplicate_remedy` in `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, `R-JWFRY`), telling the user to
remove the SSH entry and click Retry, and config import already guards against a duplicate local host
(`crates/farhelm-helm/src/config_routes.rs`). Accepting `HostStateView::Duplicate` in `await_local_supervisor_until`
(and disclosing it in `hosts.rs` so it is immediately visible) is tiny and avoids the state-machine complexity of Option
C silently displacing an entry the user explicitly took over.

#### What the user would still run into

Until you remove the duplicate SSH entry and click Retry in Hosts, this computer remains connected through the SSH entry
rather than the built-in entry. Option C could eliminate that cleanup step, so it is avoidable, but removing the extra
entry takes two clicks once the window opens and avoids complex automatic-eviction rules.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

Farhelm won't open on my Mac mini and says that it may have started the service itself, or that I did. Neither is true:
my laptop's Farhelm did. If it named the laptop, I'd understand at once. Without that, I might reboot and end my agents
for nothing.

#### Decision

Name the other Farhelm whenever it is known, and explain what to do, as part of the follow-up in Q1.

#### Why

Farhelm already has the answer and leaves it out, while suggesting two wrong explanations. The name reaches the startup
check today, in a field called `other_manager` (the brief calls it `other_owner`), and the check ignores it. Using it is
cheap.

It is also the signal Q1 needs. When another manager is known, the reboot advice can give way to the right one. When
none is known, the current message remains reasonable.

The name alone isn't enough. The message must not send a Mac user to Update or Uninstall in the other Farhelm, because
both are refused while the app is installed. If the window opens as I suggest in Q1, Hosts can show the name there. The
name comes from another machine, so it needs the same cleaning as other outside text.

#### What the user would still run into

An older service may not report who manages it, and this app may never have learned it. The message then can't give a
name. That is necessary, because nobody has the fact.

#### Doubts

If Q1 is declined, this is still worth doing as a wording change.

Option: B Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

I have Farhelm on two laptops and a Mac I sometimes work at directly. If the Mac says its background service is
incompatible, I'd like to know which laptop has been managing it before I change anything that could cut off access from
there.

#### Decision

Show the other Farhelm's short identifier when known, explain that changing versions can disconnect it, and tell me
which side needs updating. Make that identifier easy to find in the other app too.

#### Why

This information can change what I do next. I may prefer to keep working from the other laptop until I can update both
installations.

The available value is a four-character helm tag, not a computer name. `HostStateView::VersionSkew` calls it
`other_manager`, and it can come from an earlier connection. Say who last managed the host when that is all Farhelm
knows. An owner also doesn't establish how the service was installed.

Use the same explanation in the startup message and Hosts, alongside Q1's recovery advice. The connection manager
already knows which side is newer.

#### What the user would still run into

An older service may report no owner, and a fresh installation may have no earlier observation. Farhelm cannot identify
an owner it has never learned about.

The short identifier may require checking another installation. Providing recognizable computer names would require
collecting and exchanging additional information. That seems excessive for this combination of multiple installations
and incompatible versions.

#### Doubts

A tag alone is of limited help if the user cannot look it up. I found it in ownership messages but couldn't find a
straightforward display of the current app's own tag.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I open Farhelm on a computer that another Farhelm (say, on my laptop) manages, and the two are on different versions.
The app refuses to open with a generic alert saying Farhelm may have started the background service itself or I may have
started it by hand, and advising me to reboot. Even though Farhelm already knows which other Farhelm manages this
computer, it never tells me—leaving me guessing where the service came from and tempted to reboot for nothing. I would
want the alert to name that other Farhelm and tell me what actually fixes it.

#### Decision

Plan a follow-up (combined with Q1) to show the other Farhelm's identifier in the startup refusal whenever one is
reported, and explain whether to update this app or update or uninstall this host from that other Farhelm instead of
advising a reboot.

#### Why

The hard work is already done: `HostStateView::VersionSkew` (`crates/farhelm-proto/src/ui_channel.rs`) already carries
`other_manager: Option<String>` (the brief misnamed it `other_owner`), populated from the skew handshake or remembered
from `OwnedElsewhere` (`crates/farhelm-helm/src/manager.rs`). `local_supervisor_refusal`
(`crates/farhelm-desktop/src/lib.rs`) currently discards it with `..` on the unspawned branch. Using it (control-escaped
like `peer_build`), branching on whether the running service is newer or older than this app, and omitting the reboot
advice when another Farhelm is known is roughly 30 lines with tests and directly follows the maintainer's ruling that
error messages should say what Farhelm actually knows.

#### What the user would still run into

The other Farhelm is identified by its short tag (the same identifier shown in Hosts), and older incompatible services
that predate owner reporting on version mismatch still fall back to the generic message from Q1. Both limits are
necessary because the tag is the only owner identifier the service holds and older services do not transmit it on skew.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

I open Farhelm from inside one of its own sessions, stop that session, and expect the others to keep working. Or I list
files with Japanese names and expect to read them. I'd care if either failed. I wouldn't care which machine the tests
ran on.

#### Decision

Accept the current coverage and move on.

#### Why

Both fixes are small, and their logic is the same on both systems. When stopping a session, the service now leaves
itself out of the list of processes to end, and a test covers exactly that. The language default is a simple rule,
tested with "this is a Mac" switched on. Its cause was confirmed on two real Macs.

There is also more Mac evidence than the brief says. When a later group of plans landed, the desktop app's tests passed
on a GitHub-hosted Mac (reported in `tools-spec-lookup.report.md`). By then they included the test that the app's
background service doesn't inherit a session's identity. The tests for stopping sessions and for the language default
weren't part of that run.

C is what principle 15 advises against, since this is neither extraordinarily risky nor untested. B isn't worth a plan
of its own. If someone extends the existing Mac test job anyway, these two tests would be cheap to add.

#### What the user would still run into

None known.

#### Doubts

The missing language was not confirmed for a Mac set up over SSH. If such a Mac already has a language set, the default
does nothing, so being wrong there is harmless.

Option: A Confidence: confident Limits: none

### Q4: A, final answer

#### As the user

I open Farhelm from inside one of its sessions, stop that session, and expect to keep managing the others. I also expect
to read Japanese file names. I care that both work, not where the tests ran.

#### Decision

Accept the current coverage and move on.

#### Why

B is right that losing control of every session would be serious, and that no test stops the session the app was opened
from. But the failure had a specific cause: the service found itself among the processes to end. The test gives the
service its own process as the target, in both ways it could be found, and checks that it is left out. That happens
before any matching, in code that is the same on Linux and Mac.

A full test would have to open the real app inside a session on a Mac, make sure it starts a new service, and then stop
the session. That is a lot of machinery for one removed entry. B also doubts that separate Mac test machinery would be
justified.

The language default is a simple rule, and its cause was confirmed on two real Macs.

If someone extends the Mac test job for another reason, adding the existing tests is cheap. It doesn't need a plan.

#### What the user would still run into

None known.

#### Doubts

An unexpected Mac-only interaction is possible, but nothing points to one.

#### What changed

Nothing. B's best argument is how bad a failure would be. That justifies the direct test we have, but not a full Mac
rehearsal of such a small fix.

Option: A Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I open Farhelm from a terminal in a session, then stop that session. I expect to keep managing everything else. On my
Mac I also expect to be able to read Japanese filenames whether I started a session locally or from another computer.

#### Decision

Add automated checks on a Mac when a suitable runner is available. Give priority to proving that stopping one session
leaves the others manageable. Don't hold the fixes for a manual check.

#### Why

Losing management of every session is serious enough to check the complete interaction once we can automate it. The
existing tests establish that the service loses the session's identifying variables and that the process search skips
itself. They never actually stop the originating session.

The language change has stronger evidence already. The tests cover missing, empty and explicitly chosen language
settings, and the hosted Macs established that the problem is real. A small check in a real session would establish that
the setting reaches the program. Include the remote Mac route when the existing SSH fixture runs.

For the first check, ensure the app actually starts the service, then verify an independent session remains manageable
after stopping the original one. Reusing an existing service would miss the fault entirely.

#### What the user would still run into

None from the testing decision. Until the Mac checks run, there is residual uncertainty about the fixes on their
intended platform.

#### Doubts

A separate Mac testing infrastructure just for these cases would be hard to justify. I'd extend the existing desktop and
remote Mac checks.

Option: B Confidence: confident Limits: none

### Q4: B, final answer

#### As the user

I stop the session I opened Farhelm from and expect my other agents to remain manageable. I also expect filenames with
accents to display correctly. I'd care about either failure, especially the first, regardless of where the tests ran.

#### Decision

Include the existing process-cleanup and language tests in the automated Mac job. Don't commission a separate end-to-end
testing project or a manual verification pass.

#### Why

The later Mac run covered the desktop command's removal of inherited session variables. It didn't cover the supervisor's
process search or language default.

The process test already creates real children and reads their identities and environments through the operating system.
That matters because macOS and Linux obtain this information differently, and macOS 26 already required changes to the
test children for their environments to remain visible.

The existing Mac workflow runs selected supervisor tests for precisely these kinds of platform differences. Extending
its selection is inexpensive. The language test adds little independent evidence but can travel with it.

#### What the user would still run into

Neither complete sequence would be exercised through the running desktop app or the remote Mac service. Closing that gap
would require arranging the actual launch relationships and remote environment. The narrower tests cover the decisions
that changed, making the remaining uncertainty small.

#### Doubts

None.

#### What changed

The later Mac results and the simplicity of the fixes convinced me that my earlier request for complete launch scenarios
was disproportionate. I still favor B because the existing process test exercises real platform behavior and can run in
an existing job.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

On my Mac, I want two things: if I open the Farhelm desktop app from inside a Farhelm session and later stop that
session, my local background service and other sessions should keep running; and new Mac sessions should handle accented
or non-ASCII file names cleanly instead of showing question marks. I care that both work reliably on macOS, not which
machine ran the tests.

#### Decision

Accept the existing automated unit-test coverage and leave these paths as they are, without adding a dedicated
Mac-runner follow-up or requesting a manual test pass.

#### Why

Both fixes are minimal, platform-independent logic with direct unit-test coverage: `snapshot_proc`
(`crates/farhelm-supervisor/src/service/sweep.rs`) removes `std::process::id()` from a `HashMap` before matching;
`SpawnInputs::command` (`crates/farhelm-desktop/src/lib.rs`) calls `scrub_session_identity` (`Command::env_remove`),
whose unit tests already passed on a GitHub-hosted Mac in the following landing round (run `51847653919`); and
`add_mac_language` (`crates/farhelm-supervisor/src/service/core/host_launch.rs`) inserts `LANG=en_US.UTF-8` into a
`BTreeMap` when `LC_ALL`, `LC_CTYPE`, and `LANG` are absent or empty. The only Mac-specific assumption—that apps opened
via `open` and launchd jobs lack locale variables and `en_US.UTF-8` fixes `ls`—was already verified on macOS 15.8.3 and
26.7.3. Principle 15 rules out Option C (manual testing) for low-risk, unit-tested changes, and building dedicated Mac
end-to-end harnesses just for these two paths (Option B) is disproportionate cost, especially since GitHub-hosted Macs
cannot even reach a remote Mac's `Background` launchd domain.

#### What the user would still run into

Neither fix has run end-to-end inside the real Mac desktop app or a remote Mac's background service domain, so an
unexpected macOS-specific interaction could go unnoticed until real use. That gap is avoidable once a test Mac or Mac
end-to-end suite runs them, and small given how simple and well-tested the underlying changes are.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

On my Mac, if I launch the Farhelm desktop app from inside a session and later stop that session, I expect my background
service and other sessions to keep working. I also expect accented or Japanese filenames in Mac sessions to display
properly instead of showing question marks. I care that both work reliably, not which test machine ran them.

#### Decision

Accept the existing automated unit-test coverage and leave these paths as they are, without scheduling a dedicated
Mac-runner follow-up or a manual verification pass.

#### Why

Both changes are minimal, platform-independent logic already backed by unit tests: `snapshot_proc`
(`crates/farhelm-supervisor/src/service/sweep.rs`) removes `std::process::id()` from a `HashMap` before matching;
`SpawnInputs::command` (`crates/farhelm-desktop/src/lib.rs`) strips session markers via `scrub_session_identity` (whose
unit tests also ran and passed on GitHub-hosted macOS in run `51847653919`); and `add_mac_language`
(`crates/farhelm-supervisor/src/service/core/host_launch.rs`) inserts `LANG=en_US.UTF-8` into a `BTreeMap` when language
variables are absent or empty, after its macOS premise was confirmed on macOS 15.8.3 and 26.7.3. Principle 15 rules out
manual testing (Option C). Adding a dedicated follow-up plan (Option B) to build a multi-process Mac integration
harness—while the project's test Mac is offline and GitHub-hosted Macs cannot even reach a remote Mac's `Background`
launchd domain—is disproportionate to the risk.

#### What the user would still run into

Neither path has been exercised end-to-end inside the real Mac desktop app or a remote Mac's background service domain.
That testing gap is avoidable once a test Mac or broader macOS suite runs `farhelm-supervisor` tests, and small given
how simple and well-tested the underlying changes are.

#### Doubts

None.

#### What changed

Held Option A, `confident`, and `Limits: small`. Member B's best argument is that losing management of all sessions is
severe enough to justify an end-to-end Mac check stopping the originating session. That didn't change my mind because
the entire macOS sweep change is one `HashMap::remove(&std::process::id())` line over an already-tested process-table
walk, `scrub_session_identity` already passed on macOS, and building new Mac end-to-end infrastructure just for these
two paths isn't worth a plan of its own.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I open the app, and it either works or tells me why not. Beyond the cases in Q1 to Q3, I can't think of a realistic
situation where these changes would leave me stuck.

#### Decision

Nothing else needs to happen.

#### Why

I read the report and the main code changes and found no further fault. The remaining items don't need action:

- **A rule that omits an exception.** One rule says the app opens while another Farhelm manages the computer, without
  mentioning incompatible versions. Another rule covers that, and principle 17 says not to list every exception. If Q1
  goes ahead, its plan will revisit both rules anyway.
- **US English for every Mac.** This was decided with the evidence in view, and the draft release note mentions the
  effect on sorting and dates. Startup files can still set another language.
- **Linux sessions.** Stopping the session that the app was opened from still ends the background service there. The
  maintainer accepted that.

Nearby problems are already queued separately: the alert that quotes the wrong end of a shell's error, and Mac sessions
inheriting variables from the terminal that opened the app. They need no second record.

#### What the user would still run into

On a Mac whose startup files set a language only when none is set, Farhelm's US English wins. Nothing fundamental
requires that, but few people would notice, and setting the language outright fixes it.

#### Doubts

I read the main changes, not every line of all seven commits.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I read that the app now opens while another Farhelm manages my Mac. Mine has an incompatible version, so it still
refuses. I'd be annoyed, but my real problem would be the refusal, which Q1 deals with.

#### Decision

Nothing needs to happen beyond Q1 to Q3. Their follow-up should correct the affected rule and draft release note as part
of its own work.

#### Why

B is right about the facts. The rule and the draft release note both say, without exception, that the app opens and
offers Take over. With incompatible versions it doesn't open, and taking over is impossible.

A separate follow-up would be the wrong order, though. If Q1 opens the window, the sentence about opening becomes true
and only Take over needs a qualifier. Rewriting both now could mean rewriting them twice.

If Q1 is declined, I'd leave the rule alone. Another rule already covers the exception, and principle 17 says not to
list every one. The release note gets edited before a release anyway, and half a sentence there would be enough.

#### What the user would still run into

On a Mac whose startup files set a language only when none is set, Farhelm's US English wins. Nothing fundamental
requires that, but few people would notice, and setting the language outright fixes it.

#### Doubts

If a release goes out before Q1 is done, its note should mention incompatible versions.

#### What changed

I had missed that the release note has the same gap as the rule. It belongs in Q1's work, so my answer stays the same.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I might read that Farhelm now opens even when another computer manages mine, then discover that I still can't take it
over because the versions differ. I also care if an update changes how my shell sorts filenames or displays dates.

#### Decision

Clarify the conditions for opening the app and taking over a host in the written rules and release notes. Keep the Mac
language default and its documented caveat. I found no additional runtime change to make.

#### Why

R-X4HJ6 promises both opening and Take over without qualification. R-QPEP8 explicitly says takeover is unavailable
across incompatible protocols. The current startup rule also refuses to open in that case. Align those statements with
the decision on Q1, including the release note. This is a small correction of the sort the maintainer already approved
for conflicting rules.

The language default fixes a demonstrated problem. It preserves explicit choices and lets startup files override it. The
evidence about one Mac's system zsh configuration doesn't justify detecting individual shell versions or adding a
regional preferences lookup.

The other changes cover their intended cases, including the bounded startup wait, the failed service's error and log
location, the unexpected shutdown message and the three additional artwork notices.

#### What the user would still run into

A shell that sets a language only when none exists may retain US English instead. This affects users relying on that
conditional default, particularly those who notice regional formatting. Matching their preferred region would require a
separate lookup and still wouldn't establish what their startup files intended. The release note explains the change.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

If Farhelm tells me I can take over this computer, I'd expect to find that action when I open Hosts. If I need to update
first, I'd want to know that. Beyond the startup and recovery cases already discussed, I see no further reason the
changes should leave me stuck.

#### Decision

No separate follow-up. Make the explanation of when Take over is available part of Q1's work, including the
corresponding written rule and release note.

#### Why

The distinction still matters. Opening the window and being able to take over the host are separate promises. Even with
the window open, incompatible versions prevent takeover (R-QPEP8).

Q1 will have to establish what happens during that exact mismatch. That's the natural place to clarify R-X4HJ6 and
ensure the release note describes the resulting behavior. A separate change risks describing an intermediate decision.

The language default preserves explicit settings, and the draft release note already explains the effect on sorting and
dates. I found no other outstanding issue requiring action.

#### What the user would still run into

A Mac shell that chooses its language only when none exists may retain Farhelm's US English default. Looking up the
system region could improve the default for some users, though it wouldn't recover every shell's intended choice.
Explicit language settings still work, and the effect is limited to users relying on a conditional default.

#### Doubts

None.

#### What changed

A and C persuaded me that I was counting part of Q1 twice. I still want the wording corrected when the startup behavior
is settled.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

Beyond the startup refusal wording (Q1, Q3), the self-SSH duplicate lockout (Q2), and the unrun Mac checks (Q4), the
landed changes cover everything I would expect: slow-starting local services no longer fail on a single early check,
startup crashes quote the actual error and log path, an unexpected stop says my sessions are still running, the app
opens when another Farhelm manages this computer, stopping a session spares the service on a Mac, Open-Source Notices
includes the missing agent mark licenses, and Mac sessions get UTF-8 text handling by default.

#### Decision

Take no further action beyond what Q1–Q4 decide.

#### Why

Reviewing the plan, report, and all seven commits (`b6c414498` through `e6d5d10df`) shows clean, well-tested
implementations matching the maintainer's triage decisions. Two minor items noted in the report do not warrant
follow-ups: (1) on macOS 26, zsh sessions without a user-set language get `en_US.UTF-8` instead of `/etc/zprofile`'s
`C.UTF-8`, which matches Apple Terminal's default, avoids broken non-ASCII filenames across macOS versions, and still
lets explicit user startup files win; (2) `R-X4HJ6` states that the app opens while another Farhelm manages this
computer without repeating `R-93MYF`'s version-skew refusal, which fits Principle 17 ("Describe the product plainly,
without every exception") and can be cross-referenced cheaply inside the Q1/Q3 follow-up if desired.

#### What the user would still run into

Mac sessions without a language setting default to US English UTF-8 rather than reading macOS System Settings' region,
and shell startup files that set a language only when none is set will keep `en_US.UTF-8`. Both are avoidable (by
looking up the system region) and small, since UTF-8 works and explicit startup files still override it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

Beyond the startup refusal wording and behavior in Q1 and Q3, the self-SSH duplicate lockout in Q2, and the unrun Mac
checks in Q4, these changes deliver everything I would expect: slow starts wait patiently, startup crashes explain why
and point to the log, unexpected stops reassure me that sessions keep running, the app opens when another Farhelm
manages this computer, stopping a session spares the Mac service, agent mark notices appear, and Mac sessions handle
UTF-8 filenames.

#### Decision

Take no further action beyond Q1–Q4.

#### Why

All seven landed commits (`b6c414498` through `e6d5d10df`) are clean, tested, and match the maintainer's triage
decisions. The tension Member B flags between `R-X4HJ6` (opening while another Farhelm manages this computer) and
`R-QPEP8` / incompatible-version startup refusal does not warrant its own follow-up plan: Principle 17 advises against
cluttering general statements with every exception, changelog fragments under `releasing/changelog.d/` are already
rewritten during release curation, and Q1's follow-up directly decides startup behavior on incompatible versions and
will align those rules as part of its own change. The macOS 26 zsh `en_US.UTF-8` vs `C.UTF-8` tradeoff is also already
settled and documented.

#### What the user would still run into

Mac sessions without a language setting default to US English UTF-8 rather than reading macOS System Settings' region,
and shell startup files that set a language only when none is set will keep `en_US.UTF-8`. Both are avoidable (by
looking up the system region) and small, since UTF-8 works and explicit startup files still win.

#### Doubts

None.

#### What changed

Held Option A, `confident`, and `Limits: small`. Member B's point about aligning `R-X4HJ6` and release notes with
`R-QPEP8` is valid in isolation, but it shouldn't spawn a separate follow-up plan when Q1 will directly settle and
update those exact rules (and release-note curation rewrites fragments before shipping).

Option: A Confidence: confident Limits: small
