# Follow-ups after requiring a Linux systemd user manager

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of require-systemd-linux
- Commit: b13e90639aa833865f2b3c8af45a1d47fcafc23c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm on Linux now refuses to start a new session, restart a session, or open a terminal tab when the account's
systemd user manager is missing or unresponsive, rather than silently falling back to a process scan. Five follow-up
questions came out of reviewing what landed:

1. **Remaining Linux process scan:** Now that every new Linux session runs in a systemd scope, should Farhelm keep the
   older process scan for now and decide its future together with macOS cleanup promises, leave it forever, or remove it
   now?
2. **Actions waiting behind a silent host check:** When a Linux host's user manager stops answering, trying to start a
   new session waits up to 15 seconds while other session actions on that host (such as Restart or Delete) wait behind
   it. Should Farhelm keep that queueing or change it?
3. **Deleting pre-reboot sessions when systemd is broken:** If a Linux host reboots and its user manager is broken
   afterwards, sessions from before the reboot cannot be deleted until systemd works again, even though the reboot ended
   their processes. Should Farhelm keep refusing Delete there or allow it?
4. **Automated release check for the test-only scope-off switch:** Development builds contain a switch that turns scopes
   off for automated tests, while shipped builds leave it out. Should release checks automatically verify that shipped
   builds do not contain that switch, or rely on how releases are built and code review?
5. **Anything else needed now that this has landed:** Does anything else in what landed need a fix or follow-up?

## As the user

1. After updating Farhelm while older sessions are still running, stopping or deleting them should still end every
   background process they started without touching unrelated programs.
2. On a Linux host whose systemd user manager has hung, open terminals, session lists, and other hosts keep working,
   while trying to start, restart, or delete sessions on that broken host may wait up to 15 seconds before reporting the
   failure.
3. On a remote Linux host that Farhelm set up, Farhelm itself is started by systemd, so if systemd is broken after a
   reboot the host is simply offline; only a manually started or local-desktop setup could reach a pre-reboot session
   while systemd is broken, and nothing can launch there until systemd is fixed anyway.
4. No ordinary user would ever see a release check or set an internal testing variable; the only concern is a broken
   release quietly weakening process cleanup if someone also happened to set that variable.
5. On a completely healthy Linux machine, starting a first session can hang for 15 seconds and falsely report that the
   systemd user manager did not answer in time. Because a timed-out check pauses Delete on that host for one minute to
   avoid retrying a silent manager, trying to delete an old session during the next minute is also refused—even though
   the machine is fine and retrying works.

## Decision

1. **Remaining Linux process scan — confident:** Keep the current Linux process scan for now and keep the planned
   follow-up to decide when to retire it alongside what process cleanup promises on macOS.
   - _Limits:_ A program that deliberately moves itself out of a session's group can still survive Stop or Delete
     (necessary without stricter confinement; small). A very narrow process-number reuse window remains while the
     fallback scan exists (avoidable by retiring the scan once older unscoped sessions age out; small).
   - _Why not remove it now:_ Removing it immediately would weaken cleanup for sessions started before this update.
2. **Actions waiting behind a silent host check — confident:** Leave the current queueing as it is.
   - _Limits:_ Starting several new sessions at once on a host with a silent user manager makes later refusals wait
     sequentially for up to 15 seconds each, and each timeout restarts the one-minute pause before Delete will retry
     (avoidable by sharing one check across waiting requests or running the check without holding up other session
     actions; small because it happens only on an already broken host where Restart and Delete would refuse anyway).
3. **Deleting pre-reboot sessions when systemd is broken — confident:** Leave the refusal in place until the user
   manager works again.
   - _Limits:_ Pre-reboot interrupted sessions stay in the list until systemd is fixed on that host (avoidable by
     tracking whether every launch and terminal tab in a session predates the reboot; small because normal setups cannot
     reach this state and this gap was already accepted earlier).
4. **Automated release check for the test-only scope-off switch — tentative:** Leave release checks as they are and rely
   on how release builds omit the switch rather than adding a release-signing check for it.
   - _Limits:_ A future build-configuration mistake that left the switch in a shipped release would not be caught
     automatically before signing (avoidable by adding an automated check to release verification; small because
     triggering it also requires a user to set an internal test variable).
   - _Why not add a check now:_ Adding one-off checks to release signing adds maintenance and a new way to stall a
     release for a scenario with no realistic user impact.
5. **Anything else — confident:** Fix the race in Farhelm's systemd availability check now, before the stable release,
   so a working Linux host is never falsely reported as unresponsive for 15 seconds.
   - _Limits:_ If a host's user manager dies after working earlier, new sessions still show a launch error after
     creation rather than refusing upfront (avoidable by rechecking systemd before every new session; small). If the
     manager dies in the brief moment between a check and a Restart or new tab, the session can still stop or the tab
     close (necessary). Overly technical Delete error messages and outdated user docs remain tracked separately
     (avoidable, small).

## Why

1. On Linux, scoped sessions already skip the machine-wide scan once systemd confirms the scope emptied, so users pay no
   everyday cost. Removing `service/sweep.rs` behavior on Linux before older sessions age out would hurt upgraders and
   prematurely split code shared with macOS.
2. Releasing `working_copy_operations` around `ScopeManager::require()` inside `create_session_admitted` would add
   lock-reacquisition complexity to a concurrency-sensitive path just to return refusals sooner on an already hung host;
   terminals, status updates, Stop, Rename, and other hosts already stay responsive.
3. Normal provisioned Linux hosts run the supervisor under the systemd user manager, so a broken manager makes the host
   unreachable anyway. Exempting pre-reboot sessions in `prepare_teardown` would require proving no newer tab or launch
   occurred after reboot. Moreover, `rebooted-session-refused-without-manager.md` was already dropped in `#6162` (the
   brief mistakenly cited `power-loss-makes-session-undeletable.md`, which is a separate bug).
4. `FARHELM_TEST_NO_SCOPES` is compiled out under `#[cfg(debug_assertions)]`, matching `FARHELM_TEST_HOOK_BUDGET_MS`
   beside it, and an end-to-end test already checks optimized builds ignore it. Putting a single-variable grep into
   `.github/workflows/sign-sums.yml` adds publish-time gate complexity for a fault that requires both a broken guard and
   a user setting a `FARHELM_TEST_*` variable.
5. `FLAKES.md` and `TODO.md` (`## Deflake`, 2026-12-25) established a real race in `probe_once`
   (`crates/farhelm-supervisor/src/scope.rs`): sending `SIGKILL` as soon as `LoadState` is no longer `not-found` can
   happen before systemd places the probe process into the scope (82 of 100 misses in a tight-loop repro on systemd 255
   vs. 0 of 100 when waiting for `ActiveState=active`). Before this plan, a miss fell back silently; now it refuses a
   healthy Linux host's first launch after 15 seconds and triggers the 60-second Delete cooldown. The fix is small and
   should not sit unplanned while a stable release approaches.

## Where the members differed

- **Q1, Q2, and Q3:** All three members agreed unanimously and confidently from the first round.
- **Q4:** First round split three ways—A chose leaving it (A), B chose a follow-up check in release verification (B),
  and C chose adding a check to `sign-sums.yml` now (C). In debate round 2, C moved to A after weighing the lack of a
  realistic user scenario against publish-time gate complexity, while B stayed unsure on B—the best argument against A
  being that inspecting the already-extracted release binaries is cheap and catches build-profile regressions that
  source review can miss.
- **Q5:** In round 1, B and C both independently found the `probe_once` race in `FLAKES.md` and chose fixing it now (C),
  while A had missed that entry and chose nothing else needed (A). In debate round 2, A verified the code and moved to
  C, making the recommendation unanimous.

## Members' answers

### Q1: A, first answer

#### As the user

I stop or delete a session on a Linux server and expect everything it started to be gone. I can't see which mechanism
did the work. I'd care if a background server survived, or if Farhelm ended something that wasn't the session's. After
an update I may also have weeks-old sessions still open, and deleting those should still clean up properly.

#### Decision

Keep the current cleanup for now, and keep the note to decide its future together with what cleanup promises on a Mac.
Nothing changes for the user.

#### Why

Removing the scan now would hurt people with sessions started by an earlier release, because the scan is their whole
cleanup. Those sessions can stay open for a long time.

There is also little to gain. Macs need the same code, so removing it on Linux adds a difference between platforms and
deletes little. An ordinary Stop already skips the scan once systemd confirms that everything ended.

I wouldn't drop the question. The scan carries a small accepted risk of mistaking a reused process number for the
session's own, and that acceptance was explicitly interim. The maintainer also approved keeping this as its own entry on
2026-12-23, and nothing has changed since.

#### What the user would still run into

- **A program that deliberately moves itself out of the session's group can survive Stop or Delete.** Preventing this
  would take a stricter kind of confinement that Farhelm doesn't promise. A typical user wouldn't meet it.
- **The process-number mix-up remains possible in a very short window.** It is avoidable, by removing the scan once old
  sessions are gone. Few people would ever hit it.

#### Doubts

The entry could sit for a long time, because the Mac question is hard. If it does, the part for old sessions could be
retired separately after several releases.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I upgrade Farhelm while an agent is running a development server. Later I stop the session and start another one on the
same port. I expect that to work, regardless of which version started the first session. I also expect Farhelm to leave
unrelated programs alone.

#### Decision

Keep the existing cleanup for now. Decide when to retire it on Linux alongside the decision about what Stop and Delete
should promise on macOS.

#### Why

An upgrade shouldn't weaken cleanup for sessions already running. An old agent can also have newer terminal tabs, so
deciding which cleanup is needed for the entire session takes care.

The current implementation already avoids scanning the machine when it can establish that every relevant scope was
active and has been emptied. It retains the scan when that evidence is incomplete, including when a scope disappeared
before cleanup began.

That makes immediate removal less attractive. Keeping the scan forever also has costs, including a small window in which
a reused process number could lead Farhelm to signal the wrong program. The shared cleanup machinery deserves a
deliberate review.

#### What the user would still run into

A program that moves itself into a separate systemd group can survive Stop. Catching it consistently would require
stronger containment or more extensive tracking. Ordinary background servers stay in their session's group, so I
wouldn't pay that cost.

Older sessions can also leave behind detached programs that Farhelm can no longer identify. Once that identifying
information is gone, Farhelm cannot safely determine which programs belong to the session.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

On Linux, when I stop, restart, or delete a session, I want every background server or child process it started to end
cleanly. If I just updated Farhelm while an older session was still running from before systemd scopes were required, I
still expect Stop and Delete to clean up that older session's processes until I restart or close it. Otherwise, I never
see how cleanup works underneath unless it is slow or misses something it promised to end.

#### Decision

Keep the current Linux process scan as it is for now, and keep the follow-up entry to decide what stays on Linux
together with what process cleanup promises on macOS.

#### Why

For ordinary scoped sessions on Linux, Farhelm already skips the machine-wide scan whenever the scope is observed live
and confirmed gone, so users do not pay its cost in the common case. Removing the terminal-process walk right now
(Option C) would break cleanup for sessions and tabs that users already had running before updating, before this
breaking change has even shipped in a stable release. And Linux and macOS share one portable `service/sweep.rs`
implementation; carving out Linux-only behavior before deciding macOS's cleanup promises would split shared code
prematurely. Leaving the question open as a planned follow-up (Option B) lets older unscoped Linux sessions age out
first and lets one decision settle both platforms cleanly.

#### What the user would still run into

Until that follow-up lands, Linux still has a narrow process-ID reuse window when the fallback scan runs (for older
unscoped sessions or already-gone scopes), and a process that deliberately moved out of its scope is still caught only
when the scope had already gone before cleanup. Nothing fundamental requires keeping this on Linux forever, so it is
avoidable by retiring the Linux scan later, but a typical user is unlikely to notice or be bothered meanwhile.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

One of my servers is in bad shape and systemd there has stopped answering. I start a session and it hangs for 15
seconds, then tells me what is wrong. Meanwhile I try to delete or restart another session on that server, and that
waits too. I'd be annoyed with the server, but I can still type in my running sessions, and my other hosts work
normally.

#### Decision

Leave it. On a host whose systemd doesn't answer, starting, restarting and deleting sessions may wait for each other for
up to 15 seconds per check.

#### Why

The actions that wait would mostly fail anyway. On such a host Restart is refused, and so is Delete, so letting them
past the queue would only deliver the refusal sooner. In the code, the shared queue covers creating, restarting and
deleting. Renaming doesn't use it.

The product rules already accept that these actions queue on one host, and say not to add finer locking just to avoid
it. That ordering also stops two actions from colliding over the same folder. Changing it would add subtle risk for a
rare, already broken host.

This also fits the council's decision that slow work on one host never holds up another. It doesn't here.

#### What the user would still run into

- **Several new sessions started at once on such a host each wait their turn**, so the last refusal could take a minute
  or so. This is avoidable, by letting the waiting requests share one answer. A typical user wouldn't be bothered,
  because nothing can start there until systemd is fixed.

#### Doubts

If a healthy but very busy machine often took many seconds to answer, this would matter more. Once a check succeeds it
isn't repeated for new sessions, so I expect that to be rare.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I try to start an agent on a remote machine. Nothing happens, so I try restarting another session there. I'd be annoyed
if I had to wait half a minute to find out that both attempts failed. I'd be considerably more concerned if I couldn't
work in my existing terminals meanwhile.

#### Decision

Keep the current queueing on a host whose systemd user manager genuinely isn't answering. Fix the separate problem that
can make a healthy manager appear unresponsive, described in Q5.

#### Why

Restart and Delete themselves need the manager. Letting them proceed concurrently would usually get me an earlier
refusal on a broken host. Existing terminals, status updates, the session list and other hosts remain usable.

The 15 seconds is a limit per check, not a limit on the whole queue. That's a real drawback. But moving the check
outside the shared lock requires preserving the ordering that prevents duplicate launches, starting in an environment
being deleted, and races over checkout ownership.

Farhelm already explicitly accepts queueing between management operations on one host. I don't see enough benefit here
to change that decision.

#### What the user would still run into

Several launch attempts can accumulate substantial delays, and each new timeout can extend the minute during which
Delete refuses to try again. Sharing one check across those requests would reduce this. It requires both a genuinely
unresponsive manager and overlapping management requests on that host. Once the false timeouts are fixed, I expect that
combination to be uncommon.

#### Doubts

I'd reconsider if ordinary batch launches frequently encountered this on otherwise working hosts.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I am working on a Linux host whose system service manager has stopped answering. I try to start a new session and it
spins for up to 15 seconds before telling me the host is broken. While it waits, my open terminals, session list, live
statuses, and all my other hosts keep working. If I also click Delete or Restart on another session on that same broken
host, it waits behind that check before also refusing; if I click New Session twice out of impatience, the second try
waits another 15 seconds.

#### Decision

Leave the current queueing behavior as it is and drop the question.

#### Why

This happens only on a host whose systemd user manager is silently hung—a missing or broken manager fails immediately,
and a healthy host caches its usable answer once so later launches never wait. On a silently hung host, Delete and
Restart cannot succeed anyway while systemd is unresponsive, and terminals, statuses, session lists, Stop, Rename, and
every other host stay responsive. Avoiding the queue would mean releasing and re-acquiring the host-wide directory
admission lock (`working_copy_operations`) around `ScopeManager::require()` inside `create_session_admitted` (and
re-checking reservations and seal state afterward) so replays still answer without probing. Adding a
lock-drop/re-acquire loop to the supervisor's most concurrency-sensitive path is real inherent complexity for a rare
failure mode on an already-broken host.

#### What the user would still run into

On a host whose user manager is silent, Delete, Restart, Checkout Trash removal, or a second New Session on that same
host queues behind an in-flight create check for up to 15 seconds (and multiple clicks stack sequentially instead of
sharing one probe). Removing this is avoidable by probing outside `working_copy_operations`, but a typical user will
rarely hit a silently hung user manager and those actions on that host would fail anyway.

#### Doubts

A sandbox or container Delete has a 30-second admission wait (`SEAL_DELETE_ADMISSION_WAIT`), so two queued silent
creates could make it report "busy" instead of a systemd error; both refuse safely and keep the session, so this still
doesn't justify the lock churn.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

My Linux server reboots and its systemd user manager is broken afterwards. I'd like to clear out the interrupted
sessions, and Delete refuses. That is irritating, since a reboot obviously ended them.

I struggle to make this realistic, though. On a server Farhelm set up, Farhelm itself is started by that same systemd
manager. If the manager is broken after the reboot, the host is simply offline in my list. I'd have to be starting
Farhelm by hand, or running the Linux desktop app from a build.

#### Decision

Leave it. Fixing systemd on the machine makes the sessions deletable again, and Delete's message says what to check.

#### Why

The brief is out of date. The finding is no longer in the review queue: the maintainer dropped it on 2026-12-24, among
90 rare and harmless glitches. The file the brief cites, `power-loss-makes-session-undeletable.md`, describes a
different problem.

The fix would be small, because Farhelm already records that a reboot ended these sessions. But nobody has shown a
supported setup that gets here, nothing is lost, and the host can't start sessions until it is repaired anyway. I see no
new fact that justifies reopening a decision made a day ago.

#### What the user would still run into

- **Interrupted sessions stay in the list until systemd works again.** Nothing fundamental requires this. Removing it
  means trusting the recorded reboot when deleting. A typical user wouldn't run into it, for the reason above.

#### Doubts

The maintainer has said that being refused a Delete is infuriating, and this is such a refusal. A supported setup that
loses systemd across a reboot would change my answer.

The cited power-loss problem deserves its own attention. It can make a session permanently undeletable on a healthy
host, and it is still open in the queue.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

My Linux machine rebooted. Farhelm shows an interrupted session that I'm finished with, but Delete says it can't check
for programs still running. I know the reboot ended them. I'd find that frustrating, particularly if I was cleaning up
before retiring the machine.

#### Decision

Leave the refusal in place. Keep the session until the user manager works again and Delete can complete its checks.

#### Why

The manager already has to work to use this host for new sessions. On an ordinarily provisioned remote Linux host, it
also starts the supervisor itself. The situation requires a reboot, a broken manager afterwards, and a supervisor that's
nevertheless reachable.

Farhelm does record that an agent's launch predates a reboot. That alone doesn't establish whether the session has
acquired newer terminal tabs or other processes since. A safe exception needs to account for all of those across
subsequent supervisor restarts.

The maintainer also discarded this specific finding on December 24. The power-loss finding cited in the brief concerns a
different problem, damaged records that can prevent deletion even after systemd recovers. That deserves separate
consideration.

#### What the user would still run into

Delete remains blocked until the manager recovers, even when nothing has run since the reboot. Reopening Farhelm won't
help. Farhelm could remove this limitation by tracking enough evidence to establish that every possible launch and tab
predates the reboot. Given the circumstances required to encounter it and the existing recovery route, I wouldn't add
that machinery.

#### Doubts

I'd reconsider if a supported installation routinely left the supervisor reachable without its user manager after
reboot.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

After a Linux machine reboots, every process from before the reboot is dead. If I somehow had Farhelm connected to that
host while its systemd user manager was broken after the reboot, I could not start or restart any session there anyway
until I fixed the user manager. Being told I also have to fix the user manager before deleting an old pre-reboot session
would be a minor annoyance, though no work is lost and deleting works as soon as the host is fixed.

#### Decision

Leave this as it is: keep requiring a working systemd user manager to delete a Linux session with a recorded scope, even
after a reboot.

#### Why

In a normal Linux setup, Farhelm's supervisor itself runs as a systemd user service, so if the user manager is broken
after a reboot the supervisor is not even running. Reaching this state requires a manually started or local-desktop
supervisor on a machine whose user manager worked before reboot and broke after, and even then nothing can run on that
host until the user manager is repaired. Tracking per-launch boot provenance to carve out a reboot bypass in
`prepare_teardown` adds state and weakens a simple fail-closed cleanup rule for a scenario no supported setup has been
shown to hit. Note also that the brief cited `review_feedback_queue/power-loss-makes-session-undeletable.md`, which is a
different bug about unflushed launch records; the actual finding (`rebooted-session-refused-without-manager.md`) was
already discarded in triage on 2026-12-24 (`#6162`).

#### What the user would still run into

If a user runs a standalone supervisor on a Linux host whose user manager breaks across a reboot, pre-reboot scoped
sessions stay undeletable until the user manager works again. Nothing fundamental requires this—the supervisor already
detects reboots via boot ID, so it is avoidable by clearing or boot-tagging pre-reboot scopes—but a typical user will
not encounter it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I can't come up with a realistic situation. I'd have to receive a release that was built wrongly and also have set an
obscure variable with "TEST" in its name to exactly `1`. Even then sessions would work, and only the cleanup of hidden
background programs would be weaker.

#### Decision

Leave it. Released versions don't contain the switch, and no extra release check is needed.

#### Why

The switch is compiled only into debug builds, and releases use the standard release settings, which leave it out. For
it to ship, someone would have to remove that condition or turn on debug checks for releases. Someone would then also
have to set the variable. That is two unlikely things, with a mild result, and Farhelm would log a warning.

An older test switch is kept out of releases in the same way, without a release check. Checking for this one name would
protect one instance and not the pattern.

A check would be cheap to write, but it would sit in the steps that run just before a release is signed. Every addition
there is one more thing that can block a release and must be maintained.

The council did choose to repair many weak tests, but because they guard things that matter to users. This one doesn't.

#### What the user would still run into

None.

#### Doubts

If test switches multiply, or one appears that weakens security or approvals, a single general check that no test switch
is in a release would be worth having.

Option: A Confidence: confident Limits: none

### Q4: A, final answer

#### As the user

I still can't find a realistic situation. A release would have to be built wrongly, and I would have to have set a
variable with "TEST" in its name to exactly `1`. Even then my sessions would run, and only the cleanup of well-hidden
background programs would be weaker.

#### Decision

Leave it. Released versions don't contain the switch, and releases need no extra check for it.

#### Why

If the switch ever slipped into a release, nothing would change for anyone who hadn't set the variable. The check
wouldn't protect users from a harmful release. It would stop a harmless one just before signing, after everything has
been built and tagged. The maintainer would then need a new release to clear it.

The existing checks in that step catch faults that hit everyone, such as a program that can't start on the host or one
built for the wrong machine. This one doesn't belong beside them.

I agree that the check is only a few lines. But it guards against someone removing a compiler condition that is
documented where it is used and in the rules, and I see no sign that this is likely.

#### What the user would still run into

None.

#### Doubts

The case for adding it is reasonable, because the cost is tiny and the code was deliberately written so that shipped
programs can be searched for the name. If the others prevail, I'd do it together with some other release work and not as
its own plan. I'd also cover every debug-only switch, not just this one.

#### What changed

My answer didn't. B showed that a test of the real behavior exists, which I had missed. It passes for a debug build and,
when run on an optimized build, requires the switch to be ignored. Both B and C agree that no shipped version honors the
switch and that ordinary users wouldn't set it. Their best argument is low cost, but that doesn't give the check
something worth protecting.

Option: A Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I wouldn't see this check. I'd care if an update let a forgotten testing setting quietly weaken Stop and Delete, leaving
a server running after Farhelm told me it had finished cleaning up.

#### Decision

Add an automated check that shipped Linux programs cannot honor the testing switch. Schedule it as a follow-up.

#### Why

The current protection is straightforward. The code that reads the switch is excluded from builds without debug
assertions, and the distribution profile inherits the release profile.

There's also more test coverage than the brief suggests. An existing end-to-end test starts real supervisors with the
switch set and unset. When compiled without debug assertions, it requires both launches to use scopes. I found no
routine release verification that exercises that version of the test.

The release workflow already extracts and inspects both Linux executables. Checking them for the switch's exact name
would be inexpensive and would catch an accidental change to the build settings or compilation guard. Keep the
behavioral test as well. A search for a name alone can't establish behavior.

There's no evidence that a shipped build currently honors the switch, so this needn't interrupt other work.

#### What the user would still run into

None.

#### Doubts

The switch requires a very specific setting that ordinary users are unlikely to have. I'd skip an expensive new testing
environment just for this. The existing release checks make a modest addition worthwhile.

Option: B Confidence: confident Limits: none

### Q4: B, final answer

#### As the user

I wouldn't notice the release check. I'd care if an update quietly weakened Stop and Delete and left background programs
running. I can't think of an ordinary reason I'd have the particular testing setting that would trigger this.

#### Decision

Add an automated check to release verification as a follow-up. There's no reason to interrupt current work for it.

#### Why

The compiler already excludes the switch from release builds. An existing end-to-end test also checks that an optimized
supervisor ignores it, although release verification doesn't run that test.

Member A makes a convincing case that the immediate risk is low. However, the cleanup guarantee matters, and verifying
what actually ships catches mistakes in build settings that reviewing the source can miss.

The release workflow already extracts both Linux executables for inspection. Checking for the switch's name there is
inexpensive and requires no additional machines or running services. Keep the behavioral test too, since searching for a
name alone cannot establish behavior.

I'd include the other debug-only switch under the same check if its exclusion is equally well established.

#### What the user would still run into

A mistake could go unnoticed until release verification, and separately distributed development builds wouldn't be
covered. Extending the same check to those builds would address that. The existing compiler guard and the unusual
setting required to trigger the problem make this a small residual risk.

#### Doubts

A reasonable maintainer could consider even this modest addition to release verification unnecessary.

#### What changed

Member C strengthened the case for checking the extracted executables. Member A strengthened the case against urgency.
The check is worthwhile, but nothing indicates that current builds are wrong.

Option: B Confidence: unsure Limits: small

### Q4: C, first answer

#### As the user

I never see release checks, and I would never turn on an internal test switch on purpose. What I care about is that a
shipped release cannot quietly carry a test-only backdoor that disables Linux process containment if a future build
setting or refactor goes wrong.

#### Decision

Add an automated check to release validation now so that every release verifies the shipped binaries do not contain the
debug-only scope-off switch before signing.

#### Why

A Rust unit test under `not(debug_assertions)` never runs in ordinary debug test runs, so today only code reading and
one past manual check verify that shipped builds omit `FARHELM_TEST_NO_SCOPES`. Meanwhile,
`.github/workflows/sign-sums.yml` already downloads and extracts every published binary right before signing to verify
version, `release-build=yes`, static linkage, and architecture, and `service/core.rs` was already written specifically
to omit the variable's name from its warning string so shipped binaries can be searched for it. Checking the extracted
binaries in `sign-sums.yml` for `FARHELM_TEST_NO_SCOPES` (and the sibling debug-only `FARHELM_TEST_HOOK_BUDGET_MS`
beside it) is roughly five lines of shell, adds zero product complexity, and turns a prose rule into a mechanical gate
without needing the overhead of a separate planned project.

#### What the user would still run into

A regression in the conditional compilation guard would be caught at release validation rather than on an ordinary PR,
and local devbuilds are not covered by the release workflow. Both are avoidable by adding a release-profile check to CI
or devbuild scripts, but small: release validation blocks signing before any bad binary ships to users.

#### Doubts

Because `#[cfg(debug_assertions)]` is already compiler-enforced and no ordinary user sets `FARHELM_TEST_NO_SCOPES=1`, a
reasonable person could also choose Option A to avoid touching release workflows.

Option: C Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I can't picture a realistic situation where this affects me. For anything to go wrong, a release would have to be built
wrongly so the debug-only switch leaked in, and I would also have to set an obscure environment variable with "TEST" in
its name to `1` on my own machine. Even then, sessions would still work—only cleanup of hidden background processes
would be weaker, with a warning logged.

#### Decision

Leave it as it is: rely on conditional compilation to keep the test switch out of shipped builds, and do not add a
release check for it.

#### Why

Excluding `FARHELM_TEST_NO_SCOPES` under `#[cfg(debug_assertions)]` is already compiler-enforced on `--release` and
`dist` builds, matching how the sibling `FARHELM_TEST_HOOK_BUDGET_MS` switch right beside it in
`crates/farhelm/src/main.rs` is guarded without a release-gate grep. Reaching a user requires two unlikely things
together—a broken guard or release profile plus the user setting a `FARHELM_TEST_*` variable—with mild impact.
Meanwhile, `.github/workflows/sign-sums.yml` runs at publish time after a GitHub release has already been created; its
existing checks (`release-build=yes`, static linkage, architecture) guard custom CI wiring that would break every user
on a platform if wrong. Adding a single-variable grep there adds release-gate maintenance and a new way to stall a tag
publish for a narrow, one-off check.

#### What the user would still run into

None today. A future change that removed the guard or enabled debug assertions in release builds would not be caught
automatically before signing, which is avoidable by checking in `sign-sums.yml` or a release-profile CI job, but small
because it still requires a user to set the test variable.

#### Doubts

If more debug-only test switches are added later—especially any touching security or approvals—a single general check
that no `FARHELM_TEST_*` switch appears in release builds would become worthwhile.

#### What changed

Changed from Option C to Option A. Member A's argument won me over: there is no realistic user scenario (it requires two
unlikely failures together with mild impact), `FARHELM_TEST_HOOK_BUDGET_MS` already relies on the same
`#[cfg(debug_assertions)]` guard without a release-gate check, and adding a single-variable check to `sign-sums.yml`
puts another maintenance point in the publish-time signing gate without solving a general pattern.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I update, and on a normal Linux server I notice nothing. If systemd there is broken, my next new session or Restart is
refused with a clear reason and a command to try, and my running agent is left alone. That is what I'd want.

The rougher moment is systemd failing after Farhelm has been running happily. Delete then refuses with a technical
sentence about "enumerating scopes", and doesn't tell me what to do.

#### Decision

Nothing new needs to be planned. The change does what was promised, and the leftovers worth doing are already recorded.

#### Why

The maintainer decided the main behavior, including the breaking change and the lack of an advance warning. The rough
edges I found are already covered:

- The technical cleanup messages, including that Delete message, are in the review queue as
  `cleanup-failures-speak-in-internals.md`.
- The outdated documentation pages have a note for the next docs refresh.
- One of the two weak cleanup tests is already in a plan.

Whoever fixes the messages should also cover Delete's "Try again in a minute". If systemd stays silent, that advice
repeats forever, while the refusal for a new session names the command to check.

#### What the user would still run into

- **If systemd dies after working earlier, each new session is created and shows an error**, and can't be deleted until
  systemd works. This is avoidable, by asking systemd once more before each new session, as Restart does. It is rare,
  and it clears up once the host is fixed.
- **Delete's advice is unhelpful on such a host** until the queued item is done. This is avoidable and equally rare.

#### Doubts

Nothing was tried on a Mac or in a Tensorlake sandbox, and a broken systemd was only simulated. Mac behavior is meant to
be unchanged, and the ordinary pre-release checks should confirm that.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

My Linux server is healthy. I start my first session, wait 15 seconds, and Farhelm tells me that systemd didn't answer.
I run the command it suggests and everything looks fine. I try again and it works.

If I try to delete a session in the next minute instead, that is refused too. I'd waste time on my server and trust
Farhelm's messages less.

#### Decision

Fix Farhelm's systemd check now, so that it no longer reports a healthy host as unresponsive. The fix should be in
before version 0.48 becomes the stable release.

#### Why

I confirmed the fault in the code. Farhelm starts a small test program under systemd and ends it as soon as systemd
lists it. Systemd may not have taken charge of the program yet, so the attempt can miss, and Farhelm then waits until
its time runs out.

Until this change, that mistake was mostly invisible, because the session started anyway. Now it refuses the user's work
and blames their machine. The change is in the 0.48 release candidates but in no stable release, so fixing it now keeps
most users from ever meeting it.

Leaving it as an unplanned entry among flaky tests undersells it, because it is a product fault. The same mistake makes
systemd tests skip themselves while counting as passed, so it also hides problems.

The fix looks small: wait until systemd reports the test program as active before ending it. It should be tried in
Farhelm itself with several checks running at once, and it needs a changelog note. The `TODO.md` and `FLAKES.md` entries
should be closed with it.

#### What the user would still run into

- **If systemd dies after working earlier, each new session is created and shows an error**, and can't be deleted until
  systemd works. This is avoidable, by asking systemd again before each new session, as Restart does. It is rare and
  clears up once the host is fixed.
- **Some cleanup messages on such a host are too technical.** This is avoidable, equally rare, and already in the review
  queue.
- **If systemd dies just after the check, a Restart can leave the session stopped, or a new tab can close.** This is
  necessary, because no check can promise what happens a moment later.

#### Doubts

Nobody has reported this, and the 82 misses in 100 came from a separate script under load, so I don't know how often
users would hit it. The fix has also only been tried in that script.

#### What changed

I moved from A to C. B and C found a recorded fault that I had missed, and the source supports it. My first answer said
that a user on a normal Linux server would notice nothing, and that was wrong. I also said one of the two weak tests was
only planned, but both have been repaired.

I considered a follow-up (B), but a small fix for something this change made visible shouldn't wait behind other plans
while a stable release is approaching.

Option: C Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I start my first session on a working Linux host. Fifteen seconds later Farhelm tells me systemd didn't answer. I check
the host and everything looks fine. Trying again works. I'd waste time investigating the machine and lose confidence in
Farhelm's explanation.

#### Decision

Fix the false timeout on healthy Linux hosts now. Verify that starting several sessions together works and that the
automated checks actually exercise Linux cleanup.

#### Why

Evidence recorded on December 25 changes the assessment since landing. `FLAKES.md` documents failures on two machines
with working user managers. The same check runs in the product.

Farhelm creates a temporary systemd scope and tries to kill it as soon as systemd lists it. The process might not have
entered it yet. The kill succeeds without reaching anything, and Farhelm waits for the scope to disappear until it times
out.

In a separate experiment, 82 of 100 early kills missed. Waiting until the scope was active eliminated all 100 misses.
Those numbers establish the mechanism, not the frequency users encounter it.

Fix that ordering, retain the timeout, and verify the actual product check under concurrent load. The two weak cleanup
tests mentioned in the landing report have since been repaired. The user documentation corrections are already tracked.

#### What the user would still run into

A manager can genuinely fail after a successful check. Restart can then leave the session stopped, and a new tab can
disappear. The timing race is unavoidable. Explaining a disappearing tab better is possible, but the manager would have
to fail during the short interval around launch.

#### Doubts

The proposed timing fix has been demonstrated separately, not yet verified in Farhelm. No user report establishes how
often ordinary launches hit it.

Option: C Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I start my first session on a working Linux host. After 15 seconds Farhelm tells me systemd didn't answer. I check the
host and everything looks fine. Then I try deleting an old session and Farhelm tells me to wait another minute. I'd
reasonably conclude that something was wrong with my machine.

#### Decision

Fix the false timeout now, using the existing tracked issue. Make sure several simultaneous starts work on a healthy
host and that the cleanup tests actually run.

#### Why

This defect now prevents users from starting sessions. Previously the same failed check allowed the launch to proceed
with weaker cleanup.

The December 25 investigation established that Farhelm can try to kill its temporary test scope before systemd has moved
the process into it. The check then mistakes the surviving process for an unresponsive manager.

In a tight-loop experiment, 82 of 100 early kills missed, compared with none when waiting for the scope to become
active. That establishes the mechanism, not the frequency users experience it. The fix is narrow and addresses both a
product failure and misleading test results.

#### What the user would still run into

A manager that genuinely fails after earlier successes can leave a new session showing an error. An additional check
before every creation would reduce that risk at some cost on every launch. A failure immediately after checking remains
possible.

Delete's technical errors and repeated advice to retry after a minute could be clearer. Improve those through the
existing review item. The two outdated documentation pages can wait for the scheduled refresh.

#### Doubts

The proposed timing fix still needs verification in Farhelm itself.

#### What changed

Member A correctly points out that the remaining work is tracked. But an unplanned item provides no assurance of a
timely fix. The newly established failure on healthy hosts warrants advancing that existing item now. The two weak
cleanup tests have already been repaired.

Option: C Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I open Farhelm on a completely healthy Linux machine and start my first session. Instead of starting right away, it
hangs for 15 seconds and refuses with an error claiming my systemd user manager didn't answer in time, telling me to
debug it with `systemctl --user status`. Worse, if I try to delete an old session during the next minute, Farhelm
refuses that too and tells me to try again in a minute—even though nothing is wrong with my machine.

#### Decision

Fix the race in Farhelm's systemd availability check now, so it waits until its throwaway check scope is actually active
before killing it.

#### Why

`FLAKES.md` and `TODO.md` (2026-12-25) already established a real product race in `probe_once`
(`crates/farhelm-supervisor/src/scope.rs`): it sends `SIGKILL` as soon as `LoadState` is no longer `not-found`, which
can happen before systemd moves the probe process into the scope. In reproduction on systemd 255, 82 of 100 probes
missed the kill, left `sleep 30` running, and timed out after 15 seconds; waiting for `ActiveState=active` missed 0
of 100. Before `require-systemd-linux`, hitting this race fell back quietly; now it hangs for 15 seconds, falsely
refuses the user's first launch on a healthy Linux host, strands a `sleep 30` scope (using `exec sleep 30` would also
ensure drop kills it), and triggers the 60-second teardown cooldown. The fix is small and removes a reliability bug this
plan just made user-visible.

#### What the user would still run into

- If a host's systemd user manager dies after working earlier, a new session still fails after creation rather than
  upfront (avoidable by adding a live check on every create, deliberately skipped for launch speed; small).
- If the manager dies in the brief moment between Restart's or a tab's check and its start, the session can still stop
  or the tab close (necessary: external service state can change mid-action).
- Two user-docs pages await the next scheduled docs refresh via `website/docs-notes.d/` (avoidable, small).

#### Doubts

Mac behavior and a live Tensorlake sandbox launch were not run during landing; the Mac path is covered by shared
scopeless tests and will run in the release gate, and Tensorlake sandboxes already run systemd, so neither needs an
immediate fix unless a Mac run turns up a compile or runtime surprise.

Option: C Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I start my first session on a completely healthy Linux machine. Instead of starting right away, Farhelm hangs for 15
seconds and refuses with an error claiming my systemd user manager didn't answer in time, telling me to debug it with
`systemctl --user status`. Worse, if I try to delete an old session during the next minute, Farhelm refuses that too and
tells me to try again in a minute—even though nothing is wrong with my machine.

#### Decision

Fix the race in Farhelm's systemd availability check now so it waits until its temporary check scope is actually active
before stopping it, and verify the fix under concurrent launches.

#### Why

Before `require-systemd-linux`, hitting the race in `probe_once` (`crates/farhelm-supervisor/src/scope.rs`) fell back
silently to unscoped launches or skipped tests. Now it hangs for 15 seconds, falsely refuses a user's first launch on a
healthy Linux host, strands a `sleep 30` scope (using `exec sleep 30` also ensures drop reaps it if a probe genuinely
times out), and puts Delete and Stop into a 60-second refusal cooldown. `FLAKES.md` (2026-12-25) already proved the
cause on two machines: killing as soon as `LoadState` leaves `not-found` missed 82 of 100 probes in a tight loop while
`ActiveState` was still `inactive`, whereas waiting for `ActiveState=active` missed 0 of 100. Leaving a diagnosed
product reliability bug unplanned in `## Deflake` (Option A) or deferring it to a separate planned project (Option B)
makes no sense when the cause is established and the fix is small. Member A's other items—Delete's technical error text
(`cleanup-failures-speak-in-internals.md`) and two outdated doc pages (`website/docs-notes.d/`)—are already tracked, and
the two weak cleanup tests are already fixed on main.

#### What the user would still run into

- If a host's user manager dies after working earlier, a new session still shows a launch error after creation rather
  than refusing upfront (avoidable at per-launch check cost; small).
- If the manager dies in the brief moment between Restart's or a tab's check and its start, the session can still stop
  or the tab close (necessary: external service state can change mid-action).
- Delete's technical wording and repeating "Try again in a minute" on a dead manager remain until the queued message
  cleanup lands, and two user-docs pages await the next docs refresh (both avoidable, small).

#### Doubts

The `ActiveState=active` fix has been proven in a standalone script, not yet verified inside Farhelm under concurrent
load, and Mac and Tensorlake paths still await routine pre-release checks.

#### What changed

Held Option C. Member A's first answer did not address the `probe_once` race recorded on 2026-12-25, which
`require-systemd-linux` elevated from a silent fallback to a 15-second false refusal and 60-second Delete lockout on
healthy Linux hosts. Member B reinforced fixing it now and verifying under concurrent load; I also noted that the two
weak cleanup tests are now fixed on main and that Delete's technical messages remain covered by
`cleanup-failures-speak-in-internals.md`.

Option: C Confidence: confident Limits: small
