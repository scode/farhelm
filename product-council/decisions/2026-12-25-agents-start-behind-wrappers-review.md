# Follow-ups after running agents behind wrappers

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of agents-start-behind-wrappers
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm landed a set of improvements for sessions whose agents start behind wrapper tools (such as `sudo`): tracking
running processes so Stop, Restart, Delete, and closing a tab no longer report success when a program running as another
user survives; asking Linux to avoid ending Farhelm's background service first under memory pressure; repairing damaged
add-on files for the Pi and OMP agents; refusing conflicting custom flags; and making conversation recovery and field
labels more accurate. Five follow-up questions came out of reviewing what landed:

1. **Verifying untested Mac process tracking, real `sudo` cleanup, and the Linux memory-pressure setting:** None of
   those three changes ran on a real Mac, with a real `sudo` or second user account (tests used simulated process lists
   on Linux), or on a real Linux host running Farhelm's background service before landing. Should Farhelm leave
   verification as is, run a targeted manual check on a real Mac and Linux host before the next release, or build
   automated macOS and multi-user Linux test infrastructure?
2. **Closing the terminal first on Linux when Delete fails because an agent runs under `sudo`:** On a Mac (and on Linux
   hosts that do not isolate each session's processes inside a system session group), Delete closes the session's
   terminal first—which normally makes a foreground `sudo` program exit so Delete succeeds—and fails only if another
   user's program still survives. On modern Linux hosts where sessions run inside a system session group, if an agent
   runs under `sudo` and the host cannot stop the group, Delete appears to refuse before closing the terminal (this case
   has not yet been tested on a real Linux host). Should Farhelm leave Linux Delete as is, check on a real Linux host
   and close the terminal first only when another user's process caused the group-stop failure, or always close
   terminals before failing Delete on any surviving process?
3. **Preserving an unconfirmed container-stop warning when Delete also fails:** If a Linux agent started a Podman
   container that Farhelm could not confirm stopped, and Delete also fails because a `sudo` program survived (or for
   another reason while deleting the session), the error shown to the user drops the warning about the container. Should
   Farhelm leave this as is or report both the failure and the unconfirmed container-stop warning?
4. **Matching the field name on invalid Goose and OpenCode entries in Restart with…:** In **Restart with…** (and when
   starting a new session), the Goose and OpenCode agents label their input field **Session ID**, and the empty-field
   prompt and the choices shown when resetting a session already match that label. Entering an invalid value, however,
   still refuses it as a "conversation ID". Should Farhelm leave that wording as is or use each agent's own field name
   in validation errors?
5. **Anything else needed now that this has landed:** Does anything else in what landed need a fix or follow-up?

## As the user

1. I use Farhelm on my Mac every day to stop, restart, and delete sessions and close tabs—mostly without `sudo` and
   occasionally with it. Every Mac session depends on the new Mac process-tracking path. If it has never been run on a
   real Mac, an operating-system quirk could break ordinary session cleanup or let a `sudo` development server keep
   running after Delete while a new agent works in the same folder. On Linux, I also want to know the updated background
   service starts cleanly instead of throwing errors on upgrade.
2. I run an agent through `sudo` on a modern Linux host and click Delete. On my Mac, Delete closes the terminal, the
   foreground `sudo` program exits, and Delete succeeds. On Linux, if the host cannot stop the session group because of
   `sudo`, Delete refuses while leaving the terminal open—sticking me with a technical error and forcing me to guess
   that I need to quit the agent manually. At the same time, if Delete failed only because Linux could not answer
   whether the session stopped or could not inspect running processes, I want my terminal left open rather than closed
   blindly.
3. I delete a Linux session where an agent started a Podman container and also left a `sudo` program running. Farhelm
   cannot confirm that the container stopped, then fails Delete over the `sudo` program without mentioning the
   container. I end the `sudo` program as instructed and retry Delete. Because the first Delete already ended the
   session processes Farhelm used to find the container, the retry cannot rediscover the container and succeeds cleanly
   with no warning, leaving me unaware that a container may still be running.
4. I paste a Goose or OpenCode ID into the field labeled **Session ID** in **Restart with…** and accidentally include a
   stray space. The error right underneath says "Conversation ID may contain only…", even though the label and
   empty-field prompt say "Session ID". I might pause and wonder whether Goose has a second kind of ID I should have
   copied instead.
5. Most of the remaining changes work as intended, leaving one edge case worth weighing. On a Mac, Stop or Restart fails
   and tells me to end a specific `sudo` program that my agent started before trying again. Later—after being
   interrupted, or after asking someone else to stop it—I click Restart again. Because the first attempt already ended
   the parent program that launched it, Farhelm can no longer tell on the second attempt that the surviving `sudo`
   program belonged to that session, so the second attempt succeeds even if that `sudo` program is still running—and
   could leave it modifying files alongside the new agent. On the other hand, if I deliberately started a background
   `sudo` program and want it to keep running while I restart or delete the session, blocking retries permanently would
   lock me out unless Farhelm also added an override.

## Decision

1. **Verifying Mac process tracking, real `sudo` cleanup, and the Linux background service — confident:** Run a targeted
   manual verification pass before the next stable release—exercising ordinary and real `sudo` Stop, Restart, Delete,
   and tab close on a real Mac (both a `sudo` program that exits when its terminal closes and one that survives it, plus
   checking that unrelated processes survive), and confirming on a real Linux host that the updated background service
   loads cleanly—and fix anything that breaks. In addition, include Farhelm's existing process-tracking and cleanup unit
   tests in the automated macOS checks so future changes to Mac process tracking are tested automatically. Building
   permanent privileged multi-user automated test infrastructure was turned down as disproportionate once a manual pass
   verifies real `sudo` behavior on the operating system and existing unit tests cover the Mac cleanup logic.
   - _Limits:_ Real `sudo` across two user accounts is still not retested automatically on every release (avoidable with
     privileged multi-user test runners; small once manual verification confirms operating-system behavior and unit
     tests cover the Mac cleanup logic). Linux can still choose to end Farhelm's background service during a memory
     shortage because the setting is only a hint to the operating system (necessary; deliberately triggering
     out-of-memory kills was not worth doing).
2. **Linux Delete closing the terminal for a `sudo` agent — confident:** Confirm on a real Linux host (alongside item 1)
   whether a program running under `sudo` (such as a `sudo`-wrapped agent) causes stopping a Linux session group to
   fail. If it does, have Delete close the session's terminal first only when another user's process is confirmed as the
   reason the group stayed alive (never when Linux cannot answer whether the session stopped or process inspection
   failed), then re-verify that both the surviving process and the session group are gone before deciding whether Delete
   succeeded or failed—and name the surviving process and how to end it if it still remains. If the host already handles
   this cleanly, change nothing. Unconditionally closing terminals before failing Delete whenever stopping the session
   fails was turned down because it would close a terminal the user still needs to inspect or retry from when the real
   fault is an unavailable Linux service manager or inspection error.
   - _Limits:_ A `sudo` program that ignores terminal close still makes Delete fail after the terminal closes, leaving
     the session in the session list with its terminal closed until the user ends the program manually (necessary,
     because Farhelm lacks permission to end another user's program). On Linux hosts that hide other users' processes,
     Farhelm cannot see that another user's program caused the group failure and still refuses before closing the
     terminal (necessary, because the host hides those processes). Stop and Restart still fail for a `sudo`-wrapped
     agent until the user quits it in its terminal (avoidable by closing the terminal on Stop and Restart too; small
     because few users run agents this way and quitting in the terminal works).
3. **Preserving an unconfirmed container-stop warning on failed Delete — confident:** Fix this so that whenever Delete
   fails after stopping the session's processes—whether because of a surviving `sudo` program, a terminal that would not
   close, or another failure while deleting the session—Farhelm preserves and reports any unconfirmed Podman
   container-stop warning alongside the failure, including the container details and instructions for checking it
   (matching Stop, Restart, and tab close).
   - _Limits:_ The user still has to check the container in Podman and end the surviving `sudo` program themselves
     (necessary, because Farhelm cannot force an unresponsive Podman or override operating-system process permissions).
4. **Matching each agent's field name in invalid-value errors — confident:** Fix this so validation errors use each
   agent's own field name—"session ID" for both Goose and OpenCode, "session file path" for Pi and OMP, and
   "conversation ID" for the remaining agents—drawn from one shared source so labels and validation errors match across
   **Restart with…**, new sessions, and the command line.
   - _Limits:_ None.
5. **Anything else after landing — tentative:** Recommendation: nothing else needs to happen beyond items 1–4; do not
   add cross-attempt tracking of surviving `sudo` programs. Saving and checking identified `sudo` survivors across
   retries and Farhelm restarts (favored by one unsure member) was turned down by the majority because maintaining a
   persistent list across restarts is complex and would leave users who intentionally keep a `sudo` background program
   running unable to delete or restart the session without a new "continue anyway" flow, for a case where Farhelm
   already refused once and named the running process.
   - _Limits:_
     - On macOS (or Linux sessions without a system session group), retrying Stop, Restart, or Delete without ending a
       `sudo` child that Farhelm named on the first attempt can falsely report success (avoidable by remembering
       identified survivors across retries plus an override option; judged small by the majority because hitting it
       requires a session without a system session group, a surviving `sudo` child rather than an agent started directly
       through `sudo`—which Farhelm still recognizes on retry until its background service restarts—and retrying after
       an explicit warning naming the process, while one member remained unsure and considered it worth revisiting).
     - Users of the OMP agent who turned off Farhelm's built-in agent instructions on a host still cannot pass OMP's own
       system-prompt append flag (avoidable by checking that host setting first; small because few users hit it,
       existing sessions still restart, and the refusal explains another way to pass instructions).
     - When a Grok Build 2.x session has already ended and its saved conversation files are missing, the tooltip still
       appends a note saying Restart stays unavailable until Farhelm confirms the saved conversation—even though an
       ended session with missing files will not be confirmed (avoidable with a minor wording edit; small because the
       preceding sentence clearly explains what happened and points to Replace).
     - When using the Linux desktop app with its own locally launched background service rather than a host background
       service managed by Linux, that local service does not receive the memory-pressure preference (avoidable by
       changing how the desktop app starts its local service; small because the preference is only a best-effort hint).

## Why

1. Every macOS session runs through `crates/farhelm-supervisor/src/procs.rs` (`#[cfg(target_os = "macos")] mod imp`) on
   ordinary Stop, Restart, Delete, and tab close—not just `sudo` sessions—and release candidate `v0.48.0-rc.14` already
   includes the change without recorded Mac runs. Linux mock tests cannot show what macOS exposes for other users'
   processes or how real foreground and detached `sudo` children react to terminal hangup, so a manual pass on a real
   Mac and a real systemd host (checking `ManagedOOMPreference=avoid` in
   `crates/farhelm-helm/units/farhelm-supervisor.service.in` loads cleanly without trying to induce real OOM kills) is
   needed before stable release. Meanwhile, `.github/dist-build-setup.yml` already builds and runs `farhelm-supervisor`
   unit tests on macOS, yet neither it nor `.github/workflows/ci.yml`'s `uninstall-macos` job runs `procs::` or
   `service::sweep::` tests even though `procs.rs` already has macOS-specific tests. Adding those filters is a small
   edit that permanently catches ordinary Mac regressions without the high maintenance cost of privileged multi-user CI
   runners.
2. In `crates/farhelm-supervisor/src/service/sweep.rs`, `reap_process_tree` falls back to a process sweep when a systemd
   scope fails to retire, sees `Err(OutOfReach)`, and flattens both errors into text—so `service/teardown.rs` aborts
   before `hosts.end(...)`. Checking real systemd behavior first (alongside item 1) settles whether `sudo` actually
   keeps a scope alive until PTY hangup. If confirmed, `reap_process_tree` already knows whether the user manager was
   usable, whether `kill_scope` left the unit alive, and whether `OutOfReach` was the sole sweep fault, so carrying
   `OutOfReach` through `hosts.end(...)` and re-verifying both the surviving process and scope retirement fixes the
   Mac/Linux gap cleanly without closing terminals when the user manager is broken or inspection failed.
3. Checking the code corrected the brief: `podman_notice` in `crates/farhelm-supervisor/src/service/teardown.rs` is
   about an unconfirmed Podman container _stop_ discovered via `conmon` inside the session's scope
   (`service/sweep/podman.rs`), not removing an already-stopped container. Because the first Delete kills the scope and
   `conmon` while the container workload can keep running outside it, retrying Delete after fixing the other error
   cannot rediscover the container and succeeds silently. Furthermore, `teardown.rs` already extracts `podman_notice`
   from `Reaped::from_result(&reaped)` (even on error) and drops it not only on `OutOfReach` but also on `HostShutdown`
   and later teardown errors (while other sweep errors show only a container count without IDs or instructions), and
   item 2 makes the `OutOfReach` Delete path reachable on ordinary current Linux sessions. Preserving `podman_notice`
   across failed Deletes is ~15 lines and matches Stop, Restart, and tab close.
4. Checking `crates/farhelm-proto/src/conversation.rs` and `launcher/request.rs::conversation_name` showed the mismatch
   affects both Goose and OpenCode: `launcher/request.rs` already calls both `"session ID"`, whereas
   `validate_launch_conversation` branches only on `named_conversation_is_file()` and passes `"conversation ID"` to
   `check_selector` for both. Moving the per-agent field name onto `LaunchHarness` in `farhelm-proto` (~20 lines) fixes
   both agents across **Restart with…**, new sessions, and CLI/helm validation from a single source of truth, matching
   the maintainer's 2026-12-24 ruling to fix mismatched messages with the smallest correction.
5. All twelve planned outcomes landed, the two spec-housekeeping items (`R-RJK57` and `R-KQHJK`) were already resolved
   on `main`, and the two docs notes are queued. On Member B's proposal to persist identified `OutOfReach` survivors
   (PID + start time) across retries and restarts: doing so durably requires new SQLite state, host boot-ID validation
   (start times are not comparable across reboots), per-session/per-tab pruning across all four verbs, and a new
   "continue anyway" path so users who intentionally keep a `sudo` background process are not permanently blocked from
   deleting or restarting a session. Because a `sudo`-wrapped agent root stays pinned and is still caught on retry while
   the supervisor stays up, and hitting the silent retry requires an unscoped session, a surviving `sudo` child, and
   retrying after an explicit refusal naming the PID, the majority judged that cost unwarranted for a limit already
   accepted in `R-VWAAM` and noted in the changelog.

## Where the members differed

- **Q1 (chair correction):** The script reported no majority after round 2 because Member A recorded Option `B` while
  Members B and C recorded `other`. Reading their answers shows all three agreed confidently on the exact same decision:
  a targeted pre-release manual verification pass on a real Mac (ordinary and real `sudo` Stop, Restart, Delete, and tab
  close) and a real Linux systemd host, plus adding the existing `procs::` and `service::sweep::` unit tests to the
  automated macOS checks, without building privileged multi-user CI infrastructure. In round 1, A and B had picked
  Option B (A noting the existing Mac tests as a cheap extra) while C picked `other` to include those existing Mac tests
  directly; in round 2, A and B both adopted adding the existing Mac tests alongside the manual pass. The best argument
  against stopping there is that real multi-user `sudo` behavior will not be automatically regression-tested on every
  release.
- **Q2:** All three members chose Option B from round 1, with Member B initially `unsure` because real systemd behavior
  with a `sudo` child has not been observed yet. In round 2, confirming that Option B's verify-first step resolves that
  uncertainty—and adopting B and C's narrower rule to close the terminal only when `OutOfReach` is confirmed as the
  cause rather than when the user manager is broken—brought all three to `confident` agreement on Option B. The best
  argument against touching it is that no user has reported hitting this on Linux yet, which the verify-first step tests
  before changing code.
- **Q3:** In round 1, Member A chose Option A (leave it, arguing the combination was nearly unreachable on current
  sessions) while Members B and C chose Option B (preserve the Podman notice). After verifying that `podman_notice` is
  about an unconfirmed container stop that cannot be rediscovered on retry once the first Delete kills `conmon`, that
  `teardown.rs` drops it across other post-reap failures too, and that Q2 makes the `sudo` path reachable on current
  Linux sessions, Member A moved to Option B in round 2, making it unanimous and `confident`. The best argument for
  leaving it is that two independent failures in the same Delete remain rare.
- **Q4:** All three members agreed unanimously and confidently on Option B from round 1, with B and C also spotting that
  the same mismatch affects OpenCode as well as Goose.
- **Q5:** In both rounds, Members A and C were `confident` on Option A (nothing else needed beyond Q1–Q4), while Member
  B stayed `unsure` on Option B (remembering already-identified `sudo` survivors across retries and restarts so a second
  attempt cannot falsely report success), leaving Q5 and the overall record `tentative`. The best argument against A and
  C's recommendation is B's point that a user need not have ignored the first warning—for example, they may retry after
  asking a host administrator to stop the process—and will trust Farhelm's second answer when it reports success.

## Members' answers

### Q1: A, first answer

#### As the user

I work on a Mac. Several times a day I stop, restart or delete a session, or close a tab, almost never with `sudo`
involved. If the new check misreads my Mac's processes, those everyday actions could fail or leave programs running. I
would care a lot. When I do use `sudo`, I want the message to be true and its advice to work.

#### Decision

Try it by hand on a real Mac before the stable release: ordinary Stop, Restart, Delete and tab close, then the same with
a `sudo` program that ends with its terminal and one that survives it. On a real Linux host, check that the background
service starts with the new setting.

#### Why

Every Mac session depends on this code, not only those using `sudo`. The way it reads each process is old, and its
layout is checked when it is built. What changed is that other users' processes are now included.

The release's Mac tests don't cover this cleanup. Release candidate v0.48.0-rc.14 already contains the change, so the
check is timely. A throwaway Mac virtual machine would do. Simulating a memory shortage isn't worth it, because the
setting is only a request.

A full multi-user test setup (C) costs too much for this. Running the existing cleanup tests in the on-demand Mac job
would be a cheap extra.

#### What the user would still run into

- **A later change could break this on a Mac unnoticed.** Nothing fundamental requires that. Automated Mac tests would
  remove it. A typical user is unlikely to be affected.
- **Linux may still end the service when memory runs out.** This is necessary, because the system makes that choice.

#### Doubts

Someone may already have used rc.14 on a Mac. I found no record of it.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I work on a Mac. Several times a day I stop, restart or delete a session, or close a tab, almost never with `sudo`
involved. If the new check misreads my Mac's processes, those everyday actions could fail or leave programs running.
When I do use `sudo`, I want the message to be true and its advice to work.

#### Decision

Try it by hand on a real Mac before the stable release: ordinary Stop, Restart, Delete and tab close, then the same with
a `sudo` program that ends with its terminal and one that survives it. On a real Linux host, check that the background
service starts with the new setting. Also run the existing tests of this cleanup in the automated Mac checks.

#### Why

Every Mac session depends on this code, not only those using `sudo`. A hand check answers what tests can't: what macOS
shows about other users' processes, and what ends when a terminal closes.

The existing tests answer a different question: whether a later change breaks ordinary cleanup on a Mac. They are
already written, and at least one is only for the Mac, yet the release doesn't run them there. Nobody has shown that
they all pass on a Mac, so a few may need adjusting. That work shouldn't delay the hand check or the release.

A permanent test setup with several users costs too much for this.

#### What the user would still run into

- **`sudo` cleanup itself isn't retested automatically.** This is avoidable with a multi-user test setup. A typical user
  is unlikely to be affected.
- **Linux may still end the service when memory runs out.** This is necessary, because the system makes that choice.

#### Doubts

Someone may already have tried release candidate v0.48.0-rc.14, which contains the change, on a Mac. I found no record
of it.

#### What changed

I had called the automated tests a cheap extra. C's point that Mac tests exist but the release never runs them persuaded
me to include them. C also says the code was never compiled on a Mac. I'd treat that as unproven, since rc.14 contains
it. I still choose B, because the hand check is what matters before release.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I run a development server through `sudo` on my Mac. I delete the session and start another one in the same folder. The
old server still owns the port, or worse, keeps writing files while the new agent works.

On a Linux host, I might have a dozen sessions open when one build exhausts memory. Losing every terminal at once would
be a serious interruption.

#### Decision

Verify both changes on real systems before the next release. Fix any discrepancies the verification uncovers.

#### Why

The Mac is the ordinary case for the new cleanup behavior. The Linux tests establish how Farhelm responds to simulated
permission failures, but cannot establish which processes macOS reveals or what actually happens when a terminal closes.

I'd exercise Stop, Restart, Delete and tab close with ordinary foreground commands and commands that survive hangup.
Check the actual processes afterwards, including an unrelated process that must survive. Repeat the relevant cases on
Linux.

For the Linux service, verify that a supported systemd installation loads the rendered unit and recognizes the
preference. Deliberately exhausting memory isn't necessary to establish that.

A targeted pass answers the immediate release question. Building permanent privileged test infrastructure can wait until
there's evidence that maintaining it would pay off.

#### What the user would still run into

Farhelm cannot forcibly stop programs it lacks permission to signal. Linux can still select the service under memory
pressure, and the preference doesn't cover every kind of memory shortage. These are limits of the operating system's
facilities.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

I stop, restart and delete sessions on my Mac every day. Even when I don't use `sudo`, I'd be frustrated if an update
broke those actions. When I do use `sudo`, I need to know whether the program actually stopped before I start another
one.

On Linux, losing every terminal because one build exhausted memory would be a serious interruption.

#### Decision

Verify ordinary and privileged cleanup on a real Mac before the next release, and check that the updated Linux service
loads cleanly. Include the existing process-tracking and cleanup tests in the automated Mac release checks as well.

#### Why

Every Mac session relies on this cleanup. The existing tests already exercise real child processes, compare process
identities across different ways of reading them, and account for macOS withholding some information.

The Mac release job already builds the supervisor's unit tests. Expanding its test selection is inexpensive. The manual
pass still needs real `sudo` programs that exit with their terminal and ones that survive it.

Building privileged multi-user test infrastructure or deliberately exhausting a machine's memory would add considerably
more complexity for less immediate benefit.

#### What the user would still run into

Linux can still choose to end the service under memory pressure. The preference cannot guarantee survival.

A future change specific to real `sudo` could escape automated testing. Preventing that would require privileged test
infrastructure. The manual checks and existing automated coverage make this a small residual risk.

#### Doubts

None.

#### What changed

A and C identified an inexpensive way to keep exercising the Mac implementation. I checked the release job and the
existing tests and would include that improvement alongside the manual pass.

Option: other Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I use Farhelm on my Mac. After updating, every time I stop, restart, delete a session, or close a tab, Farhelm runs new
Mac-specific code to check whether a program under `sudo` is still running. If that code has never even been run on a
Mac, a subtle platform quirk could break Delete or Stop for ordinary sessions, or fail to catch a surviving `sudo`
program. On Linux, I also want confidence that the new memory-pressure line in Farhelm's service file loads cleanly
instead of causing service warnings or errors on upgrade.

#### Decision

Do a targeted manual verification pass before the next release—testing real `sudo` Stop, Restart, Delete, and tab-close
cases on a Mac, and confirming the updated Linux service file loads cleanly on a real systemd host—and fix anything that
breaks. In addition, include Farhelm's existing process-table and cleanup unit tests in the automated macOS release
check so Mac process-tracking code stops shipping untested.

#### Why

Reliability comes first, and Farhelm's own history shows macOS process-table code (`procs.rs`) has real-hardware quirks
Linux mocks never catch. Right now, the macOS changes haven't even been compiled or run on a Mac, and neither
`.github/dist-build-setup.yml` nor `.github/workflows/ci.yml`'s macOS job runs `procs::` or `service::sweep::`
tests—even though `procs.rs` already has macOS-specific tests. Adding those existing tests to the macOS release gate is
a tiny filter change that fixes the pattern permanently. Meanwhile, building a privileged multi-user `sudo` CI harness
(Option C) is disproportionate when a short manual pass before release verifies real `sudo` and systemd behavior
directly.

#### What the user would still run into

- Real `sudo` across two user accounts still won't be tested automatically on every release; removing that requires
  privileged multi-user test runners, which is small once manual verification confirms the OS behavior and unit tests
  cover the logic.
- Whether `systemd-oomd` actually spares Farhelm under a real memory shortage isn't verified live
  (necessary/best-effort: it is a systemd hint that varies by distro, not a guarantee).

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I use Farhelm on my Mac every day to stop, restart, and delete sessions and close tabs, mostly without `sudo` and
occasionally with it. If new Mac-specific process-tracking code ships without ever having been run on a Mac, an OS quirk
could break everyday cleanup or misreport a surviving `sudo` program. On Linux, I also want assurance that the updated
service file loads cleanly on upgrade.

#### Decision

Run a targeted manual verification pass before the next stable release—exercising ordinary and real `sudo` Stop,
Restart, Delete, and tab-close flows on a Mac, and confirming the updated Linux service unit loads cleanly on a real
systemd host—and fix anything that breaks. In addition, add Farhelm's existing process-table and cleanup unit tests to
the automated macOS release gate and on-demand macOS check so Mac process-tracking code stops shipping untested.

#### Why

All three members agree on the pre-release manual pass and on skipping a privileged multi-user CI harness. Member A also
noted that release candidate v0.48.0-rc.14 already includes this change, making the check timely, and agreed that
running the existing cleanup tests on macOS is cheap. Because `.github/dist-build-setup.yml` already builds and runs
`farhelm-supervisor` unit tests on macOS, adding `procs::` and `service::sweep::` to its filter (and `ci.yml`'s
`uninstall-macos` job) is a ~5-line edit that removes an avoidable regression gap permanently.

#### What the user would still run into

- Real `sudo` across two user accounts still won't be tested automatically on every release; removing that requires
  privileged multi-user CI runners, which is small once manual verification confirms OS behavior and unit tests cover
  the logic.
- Linux can still end Farhelm's service under real memory pressure (necessary: `ManagedOOMPreference=avoid` is a systemd
  hint, not a guarantee).

#### Doubts

None.

#### What changed

Kept `other` and `confident`. Neither member argued against wiring the existing `procs`/`sweep` tests into the macOS
check (A endorsed it as a cheap extra), and doing so removes the avoidable regression limit A noted under Option B.
Added A's good point to verify ordinary non-`sudo` Mac cleanup alongside `sudo` in the manual pass.

Option: other Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I run my agent through `sudo` on a Linux host, perhaps as a separate user to limit what it can touch. I press Delete.
After a wait, I get a technical error about a "scope", and the session is still there with its agent running. Trying
again gives the same result. On my Mac, the same Delete just works. I'd have to guess that I must quit the agent first.

#### Decision

Delete should work the same on Linux as on a Mac: close the session's terminal, give the program a moment to end, and
fail only if something is still running. If it fails, the message should say that a program of another user is running
and how to end it. First confirm the problem on a real Linux host.

#### Why

`sudo` agents seem at least as likely on Linux, and nothing on screen explains the difference. The code confirms the
early refusal: only the "another user's process" result lets Delete go on to close the terminal, and a failed scope
never produces it.

A `sudo` command typed into a shell tab is probably fine already, because ending the shell normally hangs up what runs
in it. The case that matters is an agent started through `sudo` itself.

The fix can be small. Farhelm knows the scope's name, so it can close the terminal and check the scope again, and a
retry can still find it. That makes the broader redesign in C unnecessary.

#### What the user would still run into

- **A `sudo` program that survives its terminal still blocks Delete.** This is necessary, because Farhelm may not end
  another user's program.
- **Stop and Restart still fail for such an agent until I quit it in its terminal.** This is avoidable by having them
  close the terminal too, but few people run agents this way, and quitting the agent works.

#### Doubts

Nobody has observed this. Some systemd versions may be able to end such programs themselves, which is why the check
comes first.

Option: B Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I run my agent through `sudo` on a Linux host. I press Delete. After a wait, I get a technical error about a "scope",
and the session is still there with its agent running. Trying again gives the same result. On my Mac, the same Delete
just works. I'd have to guess that I must quit the agent first.

#### Decision

Check this on a real Linux host. If it happens, Delete should close the session's terminal when a program of another
user is what's left, give it a moment to end, and check everything again before reporting success or failure. If Delete
still fails, the message should name the program and say how to end it. If the check shows that Linux already handles
this, change nothing.

#### Why

Nothing on screen explains why Linux and the Mac differ. The code confirms that Delete refuses early once a scope
survives, whatever the reason.

"Verify first, then fix if confirmed" does resolve B's uncertainty. What's unknown is whether the problem occurs, not
what to do about it, and either result leads to a clear next step.

B and C are right that the terminal should close only when another user's program is known to be the cause. If Farhelm
merely can't reach the system's service manager, closing it would take away something useful for no gain.

#### What the user would still run into

- **A `sudo` program that survives its terminal still blocks Delete.** This is necessary, because Farhelm may not end
  another user's program.
- **On hosts that hide other users' processes, Delete may still refuse early.** This is necessary, because Farhelm can't
  see the cause.
- **Stop and Restart still fail for such an agent until I quit it in its terminal.** This is avoidable by having them
  close the terminal too, but few people run agents this way, and quitting the agent works.

#### Doubts

Nobody has observed the problem yet, but the decision covers both outcomes.

#### What changed

My choice is the same. I adopted B's and C's narrower condition for closing the terminal, and added the limit on hosts
that hide processes.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I start an agent through `sudo` on my Linux host. When I'm finished, I delete the session. Farhelm says it couldn't stop
everything, yet the terminal is still open. I have to work out how to end the agent myself before I can delete it.

I'd expect Delete to try closing the terminal if that could finish the job. I'd also want access to the terminal
preserved if Farhelm simply couldn't check what was running.

#### Decision

Check this case on a real Linux host. If a surviving privileged program prevents deletion, give closing its terminal a
chance to end it, then verify cleanup again before declaring success.

#### Why

The distinction matters because a failed attempt to signal a scope already counts as success if the scope subsequently
disappears. The outstanding question is whether a privileged program can keep it alive until terminal closure.

There are other reasons scope cleanup can fail, including an unavailable systemd manager. Closing terminals
indiscriminately would destroy useful access and remove evidence needed to retry cleanup.

I'd preserve the distinction between a known survivor and an inability to inspect the session. Where the former is
established, retain enough information to check both the surviving processes and every affected scope after closing the
terminal.

#### What the user would still run into

A program that survives terminal closure may require manual intervention. An unavailable system service can prevent
confirmation. Both are necessary limits. Delete can leave a listed session with a closed terminal when the attempted
cleanup fails.

#### Doubts

The code establishes the early refusal. Whether real `sudo` produces the relevant scope failure, and whether Farhelm can
reliably distinguish it from other failures, remains unverified.

Option: B Confidence: unsure Limits: necessary

### Q2: B, final answer

#### As the user

I run an agent through `sudo` on Linux. I confirm Delete, wait, and get an error about something called a scope. The
agent's terminal is still open. Trying again gives the same result.

I'd expect Farhelm to try closing the terminal if that could finish the job. If the host simply can't check what's
running, I'd want to keep access to the terminal.

#### Decision

Check this case on a real Linux host. If a surviving privileged program prevents deletion, close its terminal and verify
that both the program and the session's other processes are gone before deciding whether Delete succeeded.

#### Why

The current cleanup already treats a failed signal as harmless when the scope subsequently disappears. The relevant case
is a scope that stays alive because of a privileged program.

The code combines an unresolved scope and a surviving privileged process into an ordinary failure. Delete then refuses
before terminal closure. Preserve enough information to distinguish that situation from a broken system service or an
unrelated inspection failure.

Closing terminals on every cleanup error would unnecessarily destroy useful access and evidence needed for another
attempt.

#### What the user would still run into

A privileged program that survives terminal closure can leave the session listed without a terminal until somebody ends
the program. Farhelm lacks permission to end it.

A host that hides the relevant processes or cannot answer cleanup checks may still require intervention before deletion
can succeed.

#### Doubts

None about the conditional decision.

#### What changed

The chair's distinction resolves my uncertainty. Whether real systemd exhibits the problem determines whether a code
change is needed. Option B explicitly obtains that evidence before making the change.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I'm on Linux and have an agent or foreground command running under `sudo` inside a session. I click Delete and confirm.
On a Mac, Farhelm closes the terminal first, which hangs up the foreground `sudo` program so it exits and Delete
succeeds. On Linux, if the system can't stop the session's process group because of `sudo`, Delete refuses before
closing the terminal—leaving the terminal open and the session stuck until I stop the program by hand, for a reason I
could never guess.

#### Decision

Check on a real Linux host (alongside Q1) whether stopping a Linux session's process group fails when a program runs
under `sudo`. If it does, have Delete close the terminal first in that situation and re-confirm that both the `sudo`
program and the session's group are gone before deciding whether Delete failed.

#### Why

A session shouldn't be undeletable on Linux when the same Delete works on a Mac. Today, `sweep.rs` falls back to the
process sweep when a scope fails to retire, finds `OutOfReach`, and flattens both errors into text—so `teardown.rs`
aborts before `hosts.end(...)`. Option C (always closing terminals before failing on any surviving process) goes too
far: when a scope or sweep fails because the user manager is broken or an unrelated read errored, keeping the terminal
intact preserves the session and the sweep root for a retry. Carrying `OutOfReach` through host shutdown and
re-confirming both the process and scope fixes the exact mismatch without breaking unrelated failure paths.

#### What the user would still run into

- A `sudo` program that ignores terminal hangup still makes Delete fail after the terminal has closed, leaving the
  session listed without a terminal until the user ends it (necessary: Farhelm cannot signal another user's process).
- On Linux hosts that hide other users' processes (`hidepid`), Farhelm cannot tell `sudo` caused the failure, so Delete
  still refuses early (necessary: the host hides those processes).

#### Doubts

None; confirming real systemd behavior first is built into the decision.

Option: B Confidence: confident Limits: necessary

### Q2: C, final answer

#### As the user

I run an agent through `sudo` on a Linux host and click Delete. On a Mac, Delete closes the terminal first, which
usually hangs up the foreground `sudo` program so it exits and Delete succeeds. On Linux, if the system can't stop the
session's group because of `sudo`, Delete refuses while leaving the terminal open—leaving me stuck for a reason I could
never guess.

#### Decision

Confirm on a real Linux host (alongside Q1) whether a `sudo` child causes stopping a session's Linux group to fail. If
it does, have Delete close the session's terminal first in that case and re-confirm that both the `sudo` program and the
session's group are gone before failing Delete.

#### Why

Option B's "verify first, then fix if confirmed" directly resolves the uncertainty about real systemd behavior—which is
why I stay `confident`. Addressing Member B's concern about reliably distinguishing `sudo` from other scope failures: in
`sweep.rs`, `reap_process_tree` already knows whether the user manager was usable (`usable`), whether `kill_scope`
failed because the unit stayed alive, and whether the fallback sweep returned `Err(OutOfReach)` (meaning no other sweep
fault occurred). Only proceeding to `hosts.end(...)` when the manager answered, the scope stayed live, and `OutOfReach`
is the sole sweep survivor—then re-confirming both the process and scope retirement afterwards—keeps terminals intact
when the user manager is broken.

#### What the user would still run into

- A `sudo` program that ignores terminal hangup still fails Delete after the terminal has closed, leaving the session
  listed until the user ends it (necessary: Farhelm cannot signal another user's process).
- On `hidepid` Linux hosts, Farhelm cannot see the `sudo` process to know it caused the scope failure (necessary: the
  host hides those processes).

#### Doubts

None; confirming real systemd behavior first is part of the decision.

#### What changed

Kept Option B and `confident`. Answered the chair's question and Member B's reservation by confirming from `sweep.rs`
that Farhelm can distinguish an `OutOfReach`-blocked scope from an unavailable user manager, and that Option B's
verify-first step settles the real systemd question.

Option: B Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

I can barely construct this. My agent started Podman containers on a Linux host, and Podman failed to confirm that one
stopped. In the same session, a `sudo` program outlived its terminal. I delete the session and read only about the
`sudo` program. I end it, delete again, and never hear that a container may still be running. I'd be mildly annoyed if I
found it later.

#### Decision

Leave it. Delete still fails visibly and names the program that has to be ended.

#### Why

It needs two unrelated failures at once, and the setup is rarer still. Farhelm only does this container cleanup for
Linux sessions running in a systemd scope. The `sudo` message comes from the check used without one, or when something
escaped it. In practice, that means a session mixing old and new parts, left over from an earlier release.

The brief is slightly off in two ways. This concerns containers the agent started with Podman, not the session's own
container environment, whose failed removal is reported separately. Also, the warning isn't lost in the cleanup itself:
Delete has it and drops it when it returns the other error.

The fix would be short, but it still needs a test and a review for a case hardly anyone can reach. If Q2's work changes
this error anyway, including the warning there would be sensible.

#### What the user would still run into

- **The container warning is missing, and a retry probably won't show it.** Nothing fundamental requires this. Adding
  the warning to the error would remove it. A typical user won't meet it, because both failures must happen in an
  unusual session. No work is lost.

#### Doubts

If Q2 makes the `sudo` message common on current Linux sessions, the two could coincide more often. The warning should
then be included.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I delete a Linux session whose agent had started a container. Farhelm couldn't confirm that the container stopped, and
the Delete also failed for another reason, such as a surviving `sudo` program or a terminal that wouldn't close. I read
about that other reason, deal with it, and delete again. It succeeds. Later I find the container still running and
holding a port, and Farhelm never told me.

#### Decision

When a Delete fails and Farhelm also couldn't confirm that a container stopped, the error should say both, naming the
container and how to check it.

#### Why

The first Delete is the only chance to say it. By then Farhelm has ended the monitor that led it to the container, so a
retry finds nothing and succeeds without a word.

It isn't only about `sudo`. I checked the code: a terminal that won't close, or a later step that fails, loses the
warning the same way. Some other failures mention only how many containers were affected, without naming them. Stop,
Restart and tab close already keep this warning.

The fix is small. Delete already has the full text in hand and only needs to add it to its errors. One rule for every
failure after cleanup is also simpler than an exception for `sudo`.

#### What the user would still run into

- **I have to check the container myself.** This is necessary, because Podman didn't give Farhelm an answer.

#### Doubts

It is still rare. If the fix turned out to need more than passing the existing text along, I'd drop it.

#### What changed

I had chosen A because container trouble together with a surviving `sudo` program is nearly impossible today. C showed
that I had judged too narrow a case, since any later failure of Delete loses the warning. I had noted that a retry
probably wouldn't show it, but gave that too little weight. A silent, permanent loss with a very small fix is worth
correcting.

Option: B Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

My agent started a development container and a separate privileged command. Delete tells me to end the command manually.
I do that and try again. Later I discover the container is still running.

I'd want both warnings immediately, while I still know which work and host they belong to.

#### Decision

Report both problems when Farhelm cannot confirm that Podman stopped a container and another user's program survives
Delete. Preserve the container's identity and the instructions for checking it.

#### Why

The brief conflates stopping a container with removing it. The relevant warning concerns a potentially running
container. Failure to remove an already stopped container is handled separately.

The combination is unusual. Podman cleanup requires Linux scopes, while the privileged-process failure here requires a
separate process sweep. A session containing both scoped and older unscoped work can need both.

The cleanup code already carries Podman's report on errors. Delete can retrieve it, then lose it when checking the
surviving processes after terminal closure. The correction is to preserve that warning through the remaining failure
paths.

A retry is inadequate protection. Farhelm may already have ended the container monitor it used to discover the
container, so another Delete might never recover the warning.

#### What the user would still run into

The user may have to check Podman and end the privileged program separately. Farhelm cannot establish the container's
state when Podman won't answer, or override the host's process permissions.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

My Linux agent started a development container and a separate privileged command. Delete tells me to end the command
manually. I do that and delete again successfully.

If I later discover that the container is still running, I'd wonder why Farhelm never mentioned it when it knew there
was a problem.

#### Decision

Whenever Delete has learned that a Podman container might still be running, preserve that warning alongside any
subsequent failure. Include the container's identity and the instructions for checking it.

#### Why

The warning concerns a container whose stop could not be confirmed. A stopped container whose removal failed is a
separate case.

The first Delete can end the container monitor while the workload continues outside the session's scope. A retry then
has no monitor through which to rediscover the container. The user can follow Farhelm's instructions exactly and still
never receive the warning.

The cleanup result already carries the information, including on errors. Keep it available through the remaining steps
of Delete, including terminal shutdown and the final check for privileged survivors. Stop, Restart and tab close already
preserve this warning on failure.

#### What the user would still run into

The user may have to check Podman and end the privileged program separately. Farhelm cannot establish the container's
state when Podman won't answer or override the host's process permissions.

#### Doubts

None.

#### What changed

A makes a persuasive case that this combination is unusual. The permanent loss of the warning outweighs that argument,
particularly because the information is already available. C also identified other failure paths with the same problem.
I'd fix them together.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

I delete a Linux session where an agent started a container and also left a `sudo` program running. Farhelm tries to
stop the container, can't confirm it stopped, then sees the `sudo` program survive and tells me Delete failed because of
that program—saying nothing about the container. I end the `sudo` program and retry Delete. Delete now succeeds cleanly
with no warning, and I never learn that the container may still be running in the background.

#### Decision

Whenever a Delete fails after process cleanup has run—whether because of a surviving `sudo` program, a terminal that
wouldn't close, or another teardown error—report any unconfirmed container-stop warning alongside the failure so the
user is never left unaware of a possibly running container.

#### Why

The brief's rationale for Option A—that retrying Delete will catch the container again—does not hold. Here
`podman_notice` is about an unconfirmed container _stop_ (not removal) discovered via `conmon` inside the session's
scope (`service/sweep/podman.rs`). The first Delete kills the scope and `conmon`, while the container workload can keep
running outside it; on retry, the scope is gone, so Farhelm finds nothing and succeeds silently. Stop, Restart, and tab
close already preserve this warning on failure. In `teardown.rs`, `podman_notice` is already extracted from
`Reaped::from_result(&reaped)` (even on error) and then dropped on `OutOfReach`, `HostShutdown`, or later failure—while
other sweep errors print only a container count without IDs or cleanup instructions. Carrying `podman_notice` onto
failed Deletes is a ~15-line fix that closes the whole pattern.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q3: C, final answer

#### As the user

I delete a Linux session where an agent started a Podman container and also ran a `sudo` program that survives. Farhelm
can't confirm the container stopped, then fails Delete over the `sudo` program and says nothing about the container. I
end the `sudo` program and retry Delete; Delete succeeds cleanly with no warning, and I never learn the container may
still be running.

#### Decision

Preserve and report any unconfirmed Podman container-stop warning whenever Delete fails after process cleanup has
run—whether because of a surviving `sudo` program, a terminal that wouldn't close, or another teardown error—including
the container details and how to check it.

#### Why

Member A's strongest argument for leaving it is rarity: needing both a scoped Podman container and an unscoped `sudo`
survivor in one legacy session. Two facts defeat that. First, as A noted in Doubts, our unanimous Q2 decision makes the
`sudo` Delete path reachable on ordinary current Linux sessions, not just legacy mixed ones. Second, `teardown.rs`
already extracts `podman_notice` at line 683 and drops it not only on `OutOfReach` but also on `HostShutdown` or later
teardown failures (and prints only a container count without IDs or instructions on other sweep errors). Because the
first Delete already kills the scope and `conmon`, retrying Delete never rediscovers the container. Preserving an
already-computed notice across failed Deletes takes ~15 lines and matches Stop, Restart, and tab close.

#### What the user would still run into

The user still has to end the `sudo` process and check or remove the unconfirmed Podman container manually (necessary:
Farhelm cannot override OS process permissions or force an unresponsive Podman).

#### Doubts

None.

#### What changed

Kept Option B and `confident`; updated `Limits` from `none` to `necessary` to reflect Member B's accurate point about
OS/Podman boundaries. Member A's rarity argument didn't persuade me because Q2 opens this path on current Linux
sessions, `teardown.rs` drops `podman_notice` on other post-reap failures too, and keeping the already-extracted notice
is ~15 lines.

Option: B Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

I'm restarting a Goose session and paste its ID into the field called "Session ID", with a stray space or quote. The
message says "Conversation ID may contain only printable ASCII characters…". I'd probably work it out, since there is
one such field, but I might wonder whether Goose has a second kind of ID.

#### Decision

Use the name on the field: "Session ID may contain only…" for Goose, and likewise for any other agent whose field is
called "Session ID".

#### Why

Pasting something slightly wrong is ordinary, and the message appears right where I'm looking. This work already fixed
the same mismatch for an empty field, so leaving it for an invalid one looks like an oversight. The maintainer agreed on
2026-12-24 to correct messages that call one thing by two names.

The change is small. The check already knows which agent it is for, and only the word it passes on is wrong. The names
should come from one shared place, so that the label and all its messages can't drift apart again. What custom agents
report about themselves uses the same check and should keep saying "conversation ID". The new words need the usual
wording review.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I paste a Goose session ID into **Restart with…** and accidentally include a space. The message says my conversation ID
is invalid. The field says **Session ID**.

I'd probably work it out, but I might wonder whether Goose has two different identifiers and I've copied the wrong one.
This is precisely when I need the terminology to be consistent.

#### Decision

Use **session ID** in validation errors for both Goose and OpenCode. Use each agent's field name consistently wherever
Farhelm knows which agent I've chosen.

#### Why

The mismatch also affects OpenCode. Both agents already have the same field label, missing-value prompt and Reset
choices wording. The shared validator still treats every identifier that isn't a file as a conversation ID.

The existing validation routine already accepts the name to put in the error. Give the field label and validation
message one shared source for the agent's terminology. Keep the existing validation rules and retain the useful
distinction between a session file path and an identifier.

This is a small correction that prevents the same mismatch recurring when another agent is added. It also follows the
maintainer's decision to make messages accurate with the smallest useful change.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: C, first answer

#### As the user

I'm restarting a Goose session—or an OpenCode session—with **Restart with…** (or opening **More options** on a new
session). The input right in front of me is labeled **Session ID**. I mistype an entry with a space or leading dash, and
the error right beneath the field says "Conversation ID must not…" instead of "Session ID must not…". The missing-value
message and Reset choices already say "session ID", so the mismatch stands out immediately and looks sloppy.

#### Decision

Use each agent's own field name in invalid-value refusals—"session ID" for both Goose and OpenCode, "session file path"
for Pi and OMP, and "conversation ID" for the rest—across **Restart with…**, new sessions, and the command line, so
every error matches the label on screen.

#### Why

This matches the maintainer's 2026-12-24 ruling to fix mismatched messages with the smallest correction. Checking the
code shows the gap affects **both Goose and OpenCode**: `launcher/request.rs::conversation_name` already maps both to
`"session ID"`, whereas `farhelm-proto::conversation::validate_launch_conversation` branches only on
`named_conversation_is_file()` and falls back to `"conversation ID"` for both. Moving the per-agent field name onto
`LaunchHarness` in `farhelm-proto` (~20 lines) fixes both agents across every launcher mode and CLI/helm validation from
one source of truth so labels and errors cannot drift apart again.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q5: A, first answer

#### As the user

The remaining thing I might notice: Stop fails and tells me to end process 123, then try again. I skip the first part
and press Stop again. Now it succeeds, although the program still runs. I was told what to do, so I'd mostly blame
myself, but the second answer isn't true.

#### Decision

Nothing else needs to happen beyond Q1–Q4.

#### Why

I looked at the other limits in the report, and each is either explained to the user or rare:

- **Success on a second try:** the first message names the program and what to do, and the changelog says that a retry
  can report success. The written rule covers it too.
- **OMP's `--append-system-prompt` is refused even where Farhelm's own instructions are off:** a few people lose
  something that worked, but the message offers another way, and existing sessions still restart. The maintainer chose
  to refuse it.
- **Some damaged Pi and OMP add-on files aren't repaired:** this needs a power loss at a bad moment, and Farhelm now
  saves the file more safely.
- **Slow start after a crash with many tabs:** much better than before, and opening the app again works.

#### What the user would still run into

- **A second Stop, Restart or Delete can report success while the `sudo` program runs.** Nothing fundamental requires
  it. Farhelm could remember the programs it named and check them again. A typical user rarely has such a program and
  has just been told to end it.
- **OMP users with Farhelm's instructions turned off can't use that option.** It is avoidable by checking the host's
  settings first. Few people are affected.

#### Doubts

If the Mac check in Q1 shows that people naturally just press Stop again, remembering the named programs becomes worth
doing.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

Stop fails and tells me to end process 123, then try again. If I press Stop again without doing that, it succeeds
although the program still runs. That answer is misleading, but I was told what to do.

There is also the opposite case. I started something with `sudo` on purpose and want it to keep running. I still want to
delete or restart the session, and today a second try lets me.

#### Decision

Nothing else needs to happen beyond Q1–Q4. Farhelm shouldn't start remembering these programs across attempts.

#### Why

B is right that a program Farhelm has just named differs from one it never found, and that the second answer can be
false. But remembering such programs and refusing until they end has a cost B doesn't mention: a session could stay
impossible to delete or restart because of a program its user wants to keep. Avoiding that needs a "continue anyway"
choice, which makes this a new feature.

It would also need a saved record per session and tab that survives restarts of Farhelm, plus rules for clearing it.
That is a lot of subtle state for a case where the user has already been told which program is running. The maintainer
approved a rule that states this limit, and the changelog entry mentions it.

An agent that is itself started through `sudo` is still recognized on a retry while Farhelm's background service keeps
running. That covers the worst case, two agents working in the same folder.

#### What the user would still run into

- **A second Stop, Restart or Delete can report success while a `sudo` program runs.** It is avoidable with the record
  and choice described above. A typical user rarely has such a program, and the first message named it.
- **OMP users with Farhelm's instructions turned off can't use `--append-system-prompt`.** It is avoidable by checking
  the host's settings first. Few people are affected, and the message offers another way.

#### Doubts

If the Mac check in Q1 shows that people naturally just try again, a smaller step would be worth considering: let the
second try go through, but say that the program is still running.

#### What changed

B's argument made me look at this limit more closely, but not change my answer. Thinking it through turned up the
stronger reason against it: people who mean to keep the program running would be stuck.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

Restart tells me that a program my agent started through `sudo` is still running. I get interrupted, come back later,
and try Restart again. This time it works. I assume the old program has finished.

If it is still running alongside the new agent, Farhelm has given me a misleading answer about something it already knew
was there. I could have two programs changing the same files.

#### Decision

Follow up on retries. Remember privileged programs that Farhelm actually found surviving cleanup, and check them again
before reporting success or starting a replacement agent, including after reopening Farhelm.

#### Why

The approved plan explicitly accepts that a later attempt can lose track of a process whose parent has ended. I'd
revisit that particular limit.

There is a material difference between a detached program Farhelm never identified and one it just identified and told
me to end. The sweep already has the latter's process number and start time. Delete uses both to check again within the
same attempt.

Keeping that evidence across attempts requires additional durable state, associated with the correct session or tab and
host boot. Revalidate identities before relying on them, clear resolved entries, and never act on a recycled process
number alone. The extra complexity buys protection against a false success involving a known privileged survivor.

#### What the user would still run into

Programs that detached before Farhelm identified them, or that the operating system hides entirely, can still escape
detection. Without evidence tying them to the session, Farhelm cannot safely claim them. Ending a known privileged
survivor may still require the user.

#### Doubts

The maintainer approved the retry limitation, and durable tracking adds lifecycle complexity. I'd reconsider it because
an ordinary retry can defeat the first warning.

Option: B Confidence: unsure Limits: necessary

### Q5: B, final answer

#### As the user

Restart tells me to end a privileged program before trying again. I ask the person who manages that host to stop it.
Later I try Restart again and it succeeds. I assume they took care of it.

If the program is still running, I now have two pieces of software potentially changing the same files. I relied on
Farhelm's second answer to tell me whether it was safe to continue.

#### Decision

Follow up on retries. Remember privileged programs Farhelm actually found surviving cleanup and check them again before
reporting success or starting a replacement agent, including after reopening Farhelm.

#### Why

The plan explicitly accepts losing track of descendants after their parent exits. I'd revisit that decision for programs
Farhelm has already identified.

The sweep knows their process numbers and start times. Delete already uses that evidence to check them again within the
same attempt. Preserving it across attempts requires durable records tied to the correct session or tab and host boot.
Clear resolved entries and guard against reused process numbers.

That is real complexity, but it prevents a later action from silently contradicting an earlier warning about a known
privileged program.

#### What the user would still run into

Programs that detached before Farhelm identified them, or that the host hides entirely, can still escape detection.
Without evidence connecting them to the session, Farhelm cannot safely claim them. Ending a known privileged survivor
may still require manual intervention.

#### Doubts

The maintainer approved the retry limitation. The frequency of this particular failure may be too low to justify durable
tracking.

#### What changed

A's strongest argument is that the user already received instructions. But retrying is a reasonable way to check whether
the program has since ended. The user needn't have ignored the warning. C's observation that the implementation meets
the approved plan doesn't resolve that product concern.

Option: B Confidence: unsure Limits: necessary

### Q5: C, first answer

#### As the user

Everything else that landed works as promised: conversation reports after a reboot are picked up without spinning,
crashing with many tabs no longer stalls startup, damaged Pi/OMP add-on files repair themselves, Codex wrappers explain
why password prompts fail and stop hanging behind `sudo`, conflicting custom flags are refused with clear advice, and
old Grok / ended Grok Build 2.x messages tell the truth. Beyond Q1–Q4, I don't hit any broken behavior or missing
safeguard.

#### Decision

Nothing else needs to happen beyond Q1–Q4.

#### Why

Reviewing all ten landed commits, their changelogs, and the report shows all twelve planned outcomes were met, the two
accepted gaps are documented as the maintainer approved, the spec-housekeeping notes (`R-RJK57`, `R-KQHJK`) were already
resolved on `main`, and the two docs notes (`codex-wrapper-input.md`, `codex-omp-reserved-flags.md`) are queued for the
next docs refresh. The remaining items—OpenCode's matching validation label, other post-reap Delete paths dropping
`podman_notice`, and wiring existing `procs`/`sweep` unit tests into the macOS release gate—all belong naturally inside
Q4, Q3, and Q1 rather than separate follow-ups.

#### What the user would still run into

- On an ended Grok Build 2.x session whose records weren't found, the tooltip still appends _"Restart stays unavailable
  until Farhelm can confirm Grok's saved conversation"_, which reads slightly oddly once ended. Dropping that clause on
  ended sessions would be a few lines, but the preceding sentence already clearly explains what happened and points to
  Replace (small).
- The Linux desktop app's locally launched supervisor still doesn't get `ManagedOOMPreference=avoid`; changing how the
  desktop launches it isn't justified for an unverified best-effort hint (small).
- Remaining unscoped cleanup limits (detached `sudo` processes after their parent exits, `hidepid` hosts) are
  fundamental/accepted (necessary).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

Everything else in the plan landed cleanly and matches what was promised. One edge case remains: if Stop, Restart, or
Delete on a Mac fails and tells me to end a `sudo` child process (naming its PID) and try again, clicking the button a
second time without actually ending that process can now report success because its parent already died on the first
try.

#### Decision

Nothing else needs to happen beyond Q1–Q4.

#### Why

Member B raises a real distinction: a `sudo` child Farhelm just identified and told the user to end is different from a
detached process Farhelm never saw, because Farhelm's own first attempt killed the parent. However, fixing it durably
across app or supervisor restarts (as B proposes) requires a new SQLite table, host boot-ID validation (start times
aren't comparable across reboots), and per-session/per-tab pruning across Stop, Restart, Delete, and tab close. Even
in-memory-only tracking adds cross-verb state and still resets on restart. Meanwhile, hitting this requires three things
together: macOS (or legacy unscoped Linux), a `sudo` _child_ that outlives its parent and hangup (ordinary foreground
`sudo` ends with its shell, and a `sudo`-wrapped agent root stays pinned and _is_ found on retry), and retrying after an
explicit error naming the PID. That complexity isn't justified for a limit already accepted in `R-VWAAM` and noted in
the changelog.

#### What the user would still run into

- Retrying Stop, Restart, or Delete without ending a previously named `sudo` child can falsely report success (avoidable
  by persisting or caching identified survivors, small given the three conditions above and the explicit first warning).
- An ended Grok Build 2.x tooltip's _"until Farhelm can confirm"_ sentence and the desktop app's local Linux supervisor
  lacking `ManagedOOMPreference=avoid` remain minor (small).

#### Doubts

None.

#### What changed

Kept Option A, `confident`, and `Limits: small`, while adopting A and B's correction that losing track of an
already-identified `sudo` survivor on retry is avoidable (not necessary). Member B's best argument didn't change my
decision because durable boot-scoped tracking adds real state complexity for a rare triple-conjunction retry after an
explicit refusal naming the PID.

Option: A Confidence: confident Limits: small
