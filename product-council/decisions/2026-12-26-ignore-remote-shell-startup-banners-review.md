# Follow-ups after skipping remote shell startup greetings

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of ignore-remote-shell-startup-banners
- Commit: 398e2d8fad79cf03cc71de12d9cae3a0c767234f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes made Farhelm skip up to 64 KiB of ordinary text printed by a remote host's shell startup files (such as
login greetings) before Farhelm's command runs across host setup, updates, uninstall, container checks, and session
connections. When startup text still breaks communication — by exceeding 64 KiB, exiting early, hanging a session
connection, or printing after Farhelm's command starts — Farhelm now explains what happened, advises silencing startup
output for non-interactive SSH commands, and quotes a short excerpt inside the app while keeping host output out of logs
and replies sent to AI agents. Container hosts that answer with only startup text now count as having answered rather
than unreachable, so Farhelm withholds **Forget this host** instead of treating the machine as gone. Four follow-up
questions came out of reviewing these changes:

1. **Short session-connection error claiming SSH could not connect or log in after the host already printed a
   greeting:** When Farhelm opens a session connection to a host whose shell startup files print a greeting and SSH then
   exits with its transport error status (exit status 255 — which occurs both when an SSH connection drops after login
   and when a startup script itself exits with status 255), the short error on the host card, in logs, and in refusals
   sent to AI agents still says that SSH could not connect or log in — even though login had succeeded and the full
   failure report in the Hosts screen opens with what the host printed. Should Farhelm leave the wording as it is for
   good, qualify the short message truthfully when the host already printed output while keeping SSH's failure first, or
   report startup-text advice ahead of SSH's failure (reversing the earlier decision to put SSH connection and login
   failures first because status 255 usually means SSH could not connect or log in)?
2. **Narrow race when a startup greeting crosses 64 KiB at the exact moment SSH fails:** Farhelm stops reading
   immediately if a remote shell prints more than 64 KiB of startup text so a runaway startup script cannot stall
   connections or consume unbounded memory. In the narrow moment where a host crosses 64 KiB and SSH fails at the exact
   same instant, Farhelm stops on the 64 KiB limit without waiting for SSH to exit, so the error can blame the overly
   long startup greeting instead of the SSH failure. Should Farhelm keep stopping immediately at 64 KiB for good, or
   wait briefly for SSH's exit status so a simultaneous SSH failure wins the error message?
3. **Container-host connection drop right after Farhelm's command starts still offering "Forget this host":** For an
   older container host where Farhelm never recorded which machine and account it uses, Farhelm offers **Forget this
   host** (which drops Farhelm's records of the host, its containers, and its recipe images) only when the host does not
   answer at all — never when the host answers. If the host prints a startup greeting and drops before Farhelm's command
   starts, Farhelm now counts it as having answered and withholds **Forget this host**. However, if the remote shell
   gets past startup, starts Farhelm's command, and sends back Farhelm's per-command start confirmation, and the SSH
   connection then drops or stalls before the command finishes, Farhelm still treats the host as not answering and
   offers **Forget this host** (relying on a second check when you confirm Forget). Should Farhelm leave this as it is
   for good, or count the start confirmation as proof that the host answered so **Forget this host** is withheld on
   later drops and timeouts too?
4. **Anything else needed after these changes:** Beyond those three questions, does anything else in these changes need
   a fix, follow-up, or decision?

## As the user

1. I can sign in to my server normally from my terminal, and its shell startup script prints a welcome greeting. When
   Farhelm connects, the greeting prints and then the connection drops (or the startup script exits with status 255). On
   the host card, in logs, and in refusals sent to AI agents, Farhelm tells me "SSH could not connect or log in to the
   host." I start troubleshooting SSH keys and credentials — only to open the full failure report in the Hosts screen
   and see my server's welcome message quoted right at the top, proving login had already succeeded.
2. For this timing overlap to happen, my remote shell startup files would have to dump more than 64 KiB — dozens of
   pages of text — at every login, and SSH would have to fail at the exact millisecond Farhelm hits that cutoff. Even
   then, being told my host prints far too much text at login is true and something I have to fix before Farhelm can
   work there anyway.
3. I try to remove an older container host whose machine and account Farhelm never recorded, and the connection drops
   right after Farhelm's check starts running. Farhelm says the host did not answer and offers **Forget this host**,
   which would drop all of Farhelm's records of my containers and recipe images there. If a mere login greeting counts
   as the host answering, getting Farhelm's own command-start confirmation back is even stronger proof that the host is
   alive and should not steer me toward abandoning live containers.
4. Two more user-visible rough edges show up in the same area, plus one test-coverage gap with no visible bug today.
   First, if I run Setup, Update, or Uninstall on a host whose shell prints a greeting before SSH exits with status 255,
   Farhelm still tells me "SSH could not connect or log in" — and does not even show me what the host printed. Second,
   if I confirm **Forget this host** on an unreachable container host and during that confirmation check the host
   answers only with a broken greeting, hits an SSH session limit, or drops mid-command, Farhelm rightly refuses to
   forget it, but falsely tells me I can delete its containers and recipe images "as usual" — which fails on the same
   broken connection. Third, when a remote shell prints a greeting and hangs until a session connection times out,
   Farhelm already reports a timeout today rather than saying the shell exited; nothing is broken for the user right
   now, only missing test coverage that could let a future change break that message silently.

## Decision

1. **Short session-connection error after a greeting and SSH transport error — confident:** Keep reporting SSH's failure
   first, keep any more specific SSH error (such as an SSH session limit) ahead of generic status-255 wording, and
   whenever the host already printed output before SSH exited with status 255, update the short message so it tells the
   truth — saying that SSH exited with status 255 after the host sent output before Farhelm's command started, rather
   than claiming SSH could not connect or log in — while keeping the host's actual output private to the in-app report
   rather than logs or replies sent to AI agents. Apply this same truthful wording across direct host connections,
   container-host connections, and (paired with question 4) Setup, Update, and Uninstall checks. Leaving the message as
   it is was turned down because it sends users to debug keys and passwords when login already succeeded and directly
   contradicts the full report in the Hosts screen. Reporting startup-text advice ahead of SSH's failure was turned down
   because SSH's failure should still lead.
   - _Limits:_ Because SSH uses exit status 255 both for its own transport failures and when a remote command exits with
     status 255, Farhelm still cannot always tell whether the network dropped or a startup script exited with that code
     (necessary, imposed by how SSH reports exit statuses; SSH's own error text and the in-app output excerpt are still
     shown when available).
2. **Race when a startup greeting crosses 64 KiB at the exact moment SSH fails — confident:** Leave the immediate 64 KiB
   cutoff as it is for good, with no added wait for SSH to exit afterward (still using SSH's exit status when it is
   already available). Waiting briefly for SSH to exit after crossing 64 KiB was turned down because it would delay
   every runaway startup script and add extra timing behavior across multiple commands for a minuscule overlap window
   where the oversized-greeting error is already true and actionable.
   - _Limits:_ In the tiny timing window where a host prints more than 64 KiB of startup text and SSH fails at the exact
     same instant, Farhelm can report only the overly long startup output and leave the SSH failure to appear after the
     startup script is fixed (avoidable by waiting briefly for SSH to exit after stopping at 64 KiB; small, because both
     failures must coincide to the millisecond and the user has to silence a >64 KiB startup flood regardless).
3. **Container-host drop or stall after Farhelm's command starts — confident:** Fix this in a small follow-up so that
   once the remote host sends back Farhelm's per-command start confirmation, a later connection drop or timeout during
   that check counts as the host having answered, withholding **Forget this host** on unrecorded container hosts on both
   the initial check and the confirmation check. Leaving this alone because confirmation runs a second check was turned
   down because a flaky or broken host can fail the same way twice (or fail in two different ways that both qualify to
   allow forgetting), and ignoring Farhelm's own start confirmation is weaker than the login-greeting check Farhelm
   already performs while guarding a destructive action that drops container and recipe records.
   - _Limits:_ If a host accepts SSH login and a silent startup script disconnects before printing either a greeting or
     Farhelm's start confirmation, Farhelm still cannot tell that apart from SSH failing before login (necessary,
     because nothing observable arrives from the host). If a broken host repeatedly answers just enough to confirm the
     command started and then drops or hangs, the user has to repair SSH or the remote shell (or switch the machine off)
     before cleaning up or forgetting it (necessary for cleanup, and small for forgetting because a host that is truly
     gone gives no confirmation and still offers **Forget this host**).
4. **Anything else needed after these changes — confident:** Fold three small items into the follow-up for questions 1
   and 3:
   - Apply the same truthful wording from question 1 — and show a short in-app excerpt of what the host printed for
     machines you connect to over SSH or Tailscale (disposable sandbox environments keep setup output hidden) — during
     Setup, Update, and Uninstall checks when the host prints a greeting and SSH then exits with status 255.
   - Fix the **Forget this host** confirmation refusal message so that when a host answers only with a broken greeting,
     an SSH session limit, or a mid-command drop rather than a clean check, Farhelm still says the host answered and
     nothing was forgotten, but advises repairing the connection or remote shell before cleaning up instead of falsely
     promising you can delete containers and recipe images "as usual" (keeping the "as usual" wording for hosts that
     answer cleanly).
   - Add an automated test that exercises the full session-connection timeout flow after a greeting and explicitly
     checks that the user-facing message reports a timeout rather than an exited shell while keeping the host's output
     private to the app. Leave everything else as it is, including the rule that SSH logins whose server forces a fixed
     command cannot connect (since Farhelm now wraps its remote command to skip startup greetings, which a
     forced-command login refuses to run). Extending startup-greeting advice to Setup, Update, Uninstall, and container
     commands that hang until they time out was turned down because it requires a startup script that prints and then
     hangs, and session connections to the same host already diagnose it.
   - _Limits:_ SSH logins whose server forces a fixed command cannot connect to Farhelm (necessary, because the server
     refuses to run Farhelm's command). Setup, Update, Uninstall, and container commands that time out after a greeting
     still show their ordinary timeout message rather than startup-greeting advice (avoidable by showing
     startup-greeting advice on command timeouts too; small, because a greeting-then-hang startup script is rare and
     session connections diagnose it). The website's SSH host help pages omit the forced-command limit until those help
     pages are next updated (avoidable by updating the website immediately; small, because the refusal message in the
     app already explains the cause and forced-command logins are rare).

## Why

1. Saying `"SSH could not connect or log in"` after the remote host has already sent stdout is factually false,
   contradicts `ConnectionFailure.detail` (which already leads with `ssh.stdout_lead()` in Hosts), and breaks the
   2026-12-24 truthful-messages ruling (`product-council/decisions/2026-12-24-messages-tell-the-truth.md`). OpenSSH
   returns exit status 255 both on SSH transport errors and when the remote command exits 255, so the message should
   report only what Farhelm observed ("after the host sent output") without guessing whether the network dropped or the
   shell exited. In `ssh_failure_detail` (`crates/farhelm-helm/src/manager.rs`), `startup` is already in scope right
   next to the `Some(255)` arms, so branching the direct and container-host strings when `startup.is_some()` preserves
   the maintainer's precedence order (`R-18MN3`, `R-V5KSH`), keeps more specific diagnostics like SSH session-limit
   errors intact, keeps host stdout out of logs and agent replies, and costs minimal code.
2. Crossing `SKIP_LIMIT` (64 KiB) in `crates/farhelm-helm/src/ssh/startup_banner.rs` is already an observed failure
   proving SSH logged in and the remote shell is flooding output past the agreed limit. `capture_child_with_status`
   (`crates/farhelm-helm/src/provisioning/backend.rs`) already checks for an available natural exit before killing the
   child, and session connections can collect an already-available exit without blocking. Adding an extra wait across
   `wait_for_capture`, `capture_transfer_child`, and `SshDiagnostics::settle` would stall every runaway startup script
   (such as an endless loop in `.bashrc`) and only shift a minuscule timing window where the oversized-greeting error is
   already true and must be fixed first anyway.
3. Receiving this check's unique per-invocation start marker is stronger proof that the host answered than receiving an
   unstructured startup greeting, yet `PodmanPlaces::identify` (`crates/farhelm-helm/src/environment/podman_probe.rs`)
   currently checks only `startup.failure(true).is_some()`, which turns `false` once the start marker matches, letting a
   subsequent drop or timeout fall through to `PlaceAnswer::NoAnswer`. That breaks `R-S6JK2`
   (`CONTRACT/environments-containers.md`) and leaves an arbitrary gap right beside the greeting fix made during landing
   of #6797. Distinguishing unmarked streams from matched markers on `StartupState`
   (`crates/farhelm-helm/src/ssh/startup_banner.rs`) and checking both `saw_marker()` and `failure(true).is_some()` in
   `PodmanPlaces::identify` (covering both drops and timeouts after the marker while preserving the separate identity
   proof for recorded hosts) is a tiny change that protects users from losing track of live containers and recipe
   images. Relying on the confirmation check alone is insufficient because a host can fail after starting commands
   repeatedly or hit two different eligible failures across the two checks.
4. All three items sit directly in files Q4 and Q6 already touch, so bundling them costs very little and closes concrete
   inconsistencies:
   - In `probe_ssh_failure` (`crates/farhelm-helm/src/provisioning/backend.rs`), `status == Some(255)` with
     `!stderr.command_started && !startup.matched()` still falls through to
     `"SSH could not connect or log in to the host (exit status 255)"` without an excerpt even when
     `startup.failure(false).is_some()`, leaving the exact Q4 bug alive in Setup, Update, and Uninstall.
   - In `forget_shown` (`crates/farhelm-helm/src/environment/forget_host.rs`), any `None` return from `gone(...)` —
     including `PlaceAnswer::SessionRefused(reason)` from a greeting, an SSH session limit, or Q6's post-marker drop —
     unconditionally promises `"You can delete its containers and recipe images as usual"`, even though `reason` is
     already available to advise repairing the connection or shell first while keeping `"as usual"` for clean answers.
   - In `crates/farhelm-helm/src/manager.rs`, `a_timeout_during_shell_startup_keeps_the_private_excerpt` calls
     `ssh.timeout_snapshot()` directly and compares against `StartupBannerError::Timeout.to_string()`, bypassing the
     manager's timeout branch and not independently pinning that a timeout is described as a timeout rather than an
     exit. Forced-command SSH logins were intentionally rejected at planning, are already documented in the draft
     release note, and are tracked for the website in `website/docs-notes.d/forced-ssh-command-cannot-connect.md`.

## Where the members differed

- **Q4, Q5, and Q6:** All three members agreed unanimously and confidently from round 1 on every one of these three
  questions (Q4: Option B; Q5: Option A; Q6: Option B), with only small or necessary limits. On Q4, both A and B also
  noted in round 1 that setup probes share the same untrue message and should change alongside session connections. On
  Q6, all three agreed that both drops and timeouts after Farhelm's start confirmation should count as the host having
  answered. The best arguments against were: on Q4, that the situation is uncommon and Hosts' full report already quotes
  the host's output; on Q5, that a short wait could catch a simultaneous SSH failure on the first attempt; on Q6, that a
  second check runs on confirmation and a broken host that repeatedly confirms and hangs could not be forgotten until
  turned off or repaired.
- **Q7:** In round 1, Member A picked Option A (nothing separate beyond Q4 and Q6, though noting setup probes and the
  timeout test inside Q4/Q7), while Members B and C both picked Option B for different items: B raised the misleading
  `"as usual"` cleanup promise in `forget_shown` and the timeout test's missing independent wording check, while C
  raised `probe_ssh_failure`'s missing truthful wording and app-side excerpt on Setup/Update/Uninstall and the timeout
  test bypassing the manager's timeout branch. In round 2, all three converged unanimously and confidently on Option B
  folding all three small items into the Q4/Q6 follow-up (with A noting items 1 and 3 travel with Q4 and item 2 with Q6,
  B listing items 2 and 3 explicitly alongside item 1 under Q4, and C listing all three explicitly so none gets
  dropped). The best argument against separate follow-up tracking for items 1 and 3 was that Q4 naturally touches the
  same code paths anyway, which all three resolved by keeping them folded into the Q4/Q6 follow-up rather than splitting
  separate projects.

## Members' answers

### Q4: A, first answer

#### As the user

My server prints a welcome text, then the connection drops. Or its startup file hops on to another machine, and that hop
fails. Farhelm says "SSH could not connect or log in to the host". I start checking keys and passwords, although those
worked. The full report in Hosts then shows text from the host right beside the claim that Farhelm never got in, which
is confusing.

#### Decision

Keep SSH's failure first, but say what happened: the host printed text, then SSH failed before Farhelm's command
started. Use the same wording when setting up a host.

#### Why

The current sentence sends me to the wrong place, and Farhelm already has the evidence that it is wrong. The
maintainer's rule is to correct untrue messages with the smallest change that makes them true.

This keeps the maintainer's order, since SSH's failure still leads and startup advice does not replace it. The short
message doesn't quote the host's text, so nothing private reaches logs or agents.

The cost is a wording branch and tests. Setup's connection check has the same sentence in the same situation, so both
should change together. The follow-up could also add the missing test the landing report mentions, for a connection that
hangs after a greeting.

#### What the user would still run into

Farhelm can't always say why the connection failed, whether from the network or a startup file. This is necessary,
because SSH reports both with the same status. SSH's own error text is still shown when there is any.

#### Doubts

It is uncommon. The wording should not claim more than "the host printed text", because that is all Farhelm observed.

Option: B Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

I can sign in to a server from my terminal. Farhelm says it couldn't log in, so I start checking credentials and SSH
settings. Eventually I open the full report and recognize the welcome message I get after signing in. I'd have
investigated the connection or the remote shell first if I'd known that.

#### Decision

Keep SSH failure first, but say “SSH exited with status 255 after the host sent output” when that's what Farhelm
observed. Preserve any more specific SSH session-limit explanation and keep the actual output in the private report.

#### Why

The short message directs troubleshooting and may be the only explanation an agent sees. It shouldn't assert that login
failed or that the network dropped.

[OpenSSH's exit-status documentation](https://man.openbsd.org/ssh.1#EXIT_STATUS) explains the ambiguity. SSH returns the
remote command's status or 255 on error. A remote shell can itself exit with 255.

The connection manager already distinguishes unexpected output and retains the exit status. Apply the correction to
direct and container-host connections, and to the setup probe, which makes the same claim when a greeting precedes
exit 255.

This preserves the maintainer's precedence decision.

#### What the user would still run into

Without a more specific SSH diagnostic, Farhelm cannot determine whether the connection broke or the remote shell exited
deliberately. The full report may help, but it cannot always settle that question.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I connect to a remote host whose shell startup files print a greeting, and then either the SSH connection drops or a
startup command exits with SSH's error status. On the host card, in logs, and in agent refusals, Farhelm tells me "SSH
could not connect or log in to the host." When I open the full failure report in Hosts, the very first line quotes the
greeting the host printed—directly contradicting the claim that SSH could not connect or log in. I would waste time
checking SSH keys and network reachability when login had already succeeded.

#### Decision

Keep reporting the SSH failure first, but when the host had already printed output before SSH exited with its transport
error status, word the short error truthfully (stating that the SSH connection ended after the host printed output)
instead of claiming SSH could not connect or log in.

#### Why

Saying "SSH could not connect or log in" after the remote host has already sent stdout is factually false and
contradicts the Hosts report's own leading excerpt. Option B satisfies both the maintainer's precedence choice (SSH
failure ahead of startup-file advice) and the truthful-messages standard. In `ssh_failure_detail`
(`crates/farhelm-helm/src/manager.rs`), `startup` is already in scope right next to the `Some(255)` arms, so branching
the two Direct/Nested SSH strings when `startup.is_some()` adds minimal code and zero new state, while keeping host
stdout out of logs and agent replies.

#### What the user would still run into

- Because SSH uses the same exit status (255) for its own transport errors and for a remote command that exits with
  status 255, Farhelm still cannot always tell whether the SSH connection dropped or a startup file exited with that
  code. This is necessary, imposed by OpenSSH's exit-code convention.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

I can't come up with a realistic situation. My server would have to print more than 64 KiB, which is many screens of
text, at every login, and the connection would have to fail in the same instant. I'd be told that the host prints too
much. That would be true, and I'd have to fix it before Farhelm could work there anyway.

#### Decision

Leave it as it is.

#### Why

The message is still correct and useful when this happens. A host that has printed that much has normally already let me
in, so this is a dropped connection and not a failed login. If the connection problem persists after I quiet the startup
file, the next attempt reports it.

It needs two unlikely things at the same moment, and the result is only a less complete explanation. Nothing is lost.

Setup and container checks already collect SSH's exit status after hitting the limit, so they can report SSH's failure
if SSH had already ended. Session connections don't wait for it. Adding a wait there would delay a clear error and add a
timing rule to maintain, for almost no benefit.

#### What the user would still run into

One attempt may mention only the long greeting and not the dropped connection. This is avoidable with a short wait, but
small: it needs a precise coincidence, and the advice given is needed anyway.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

A server prints pages of startup output and Farhelm stops trying to connect. I'd want it to stop promptly and tell me
what I need to change. If the connection also dropped, I'd still have to deal with that much output before Farhelm could
work normally.

#### Decision

Keep stopping immediately at the startup-output limit. Use an SSH failure status when it is already available, without
adding a wait for one.

#### Why

Crossing the limit is an observed failure in its own right. The message accurately explains why Farhelm stopped reading.

The capture code already checks for an available natural exit before killing the child, and the session connection can
also collect an available exit without waiting. The remaining case requires both unusually large startup output and an
SSH failure whose status becomes available just too late.

A grace period would delay every overflow, including runaway scripts that will never finish. It would move the timing
boundary without eliminating it.

#### What the user would still run into

Someone hitting both problems together may fix the startup script and discover a separate SSH failure on retry. Waiting
briefly might catch some of those failures earlier.

That inconvenience is small because the greeting alone exceeds the supported limit, both failures have to coincide, and
the user must address the excessive output anyway.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

For this race to happen, my remote shell startup files would have to dump more than 64 KiB of text—dozens of
pages—before Farhelm's command can even start, and SSH would have to fail at the exact millisecond the 64 KiB cutoff
triggers. Even if that happened, Farhelm telling me my host printed too much text during shell startup is completely
true and points to a broken shell setup I have to fix before Farhelm can connect anyway. Once I silence that flood, any
real SSH failure appears immediately.

#### Decision

Leave the immediate 64 KiB cutoff as it is, with no extra wait for SSH to exit afterward.

#### Why

To reach 64 KiB of remote stdout, SSH has already connected and logged in, and the remote shell is flooding output past
the agreed limit. Stopping immediately keeps runaway startup scripts (such as an endless loop in `.bashrc`) from
stalling connections or consuming memory. Waiting for SSH's exit after overflow (Option B) would add delay on every
runaway startup script and extra timer logic across three capture paths (`wait_for_capture`, `capture_transfer_child`,
and `SshDiagnostics::settle`) to handle an overlap window that is tiny and already produces a truthful, actionable
error.

#### What the user would still run into

- In the tiny timing window where a remote shell prints more than 64 KiB during startup and SSH fails at the exact same
  instant, Farhelm can report the oversized startup text rather than the SSH failure. Waiting briefly for SSH to exit
  after hitting 64 KiB would avoid this, at the cost of stalling on runaway startup scripts; this is avoidable, but
  small because the overlap is minuscule and >64 KiB of startup output is a real problem the user must fix regardless.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I choose Remove on a server that still has containers, and my Wi-Fi drops at that moment. Farhelm says the host doesn't
answer and offers to forget it. I'd probably know it was my Wi-Fi and cancel. If I went ahead, Farhelm would check
again. I'd hardly ever meet this, but I wouldn't want to lose track of containers on a server that had just answered.

#### Decision

Fix it in a small follow-up. Once the host has confirmed that Farhelm's check started, it counts as having answered,
whether the connection then drops or the check times out. **Forget this host** isn't offered for a host Farhelm has no
record of.

#### Why

Rarity alone would argue for leaving this. But the fix is extremely simple, and the result of a wrong answer is losing
track of containers.

Farhelm already treats a mere greeting as an answer, yet ignores the stronger proof that its own command started. The
check already holds that fact, so this should take about a line plus tests. A comment in the code deliberately leaves
out a stall after the greeting. That should change too, because the host answered there as well.

#### What the user would still run into

If the connection fails partway, Remove only refuses, and I have to try again. This is small: a host that is really gone
gives no confirmation, so **Forget this host** is still offered for it.

#### Doubts

A broken machine that always confirms and then hangs could not be forgotten while it stays that way. I consider that
very unlikely, and it stops once the machine is switched off.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I try to remove a container host whose connection has become unreliable. Farhelm offers to forget it and all the work it
tracks there. I'd take that offer seriously as evidence that the machine might be gone. If it actually answered
Farhelm's check, I'd want to know that before abandoning anything.

#### Decision

Once the host confirms that it has started processing the check, count it as having answered, even if the connection
subsequently drops or stalls. Without a recorded machine and account, withhold **Forget this host** on both the initial
check and confirmation.

#### Why

The start confirmation is stronger evidence of a response than the greeting Farhelm already accepts. It establishes no
machine identity, which is exactly why the distinction between answering and confirming matters.

The second check isn't sufficient protection. A host might consistently fail after launching commands. The two checks
can also fail differently, since confirmation accepts another eligible failure without requiring the original failure to
recur.

The existing reader state can distinguish a completed start marker from an unfinished greeting. Use that evidence on
marked SSH checks, including timeout and capture errors. Preserve the separate identity proof for recorded hosts.

#### What the user would still run into

A machine can answer while remaining unable to run cleanup commands. The user may need to repair SSH or the remote shell
first. Farhelm cannot establish from that partial reply whether the machine is the original one or whether cleanup can
succeed.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q6: C, first answer

#### As the user

I have a container host whose machine and account Farhelm never recorded. When I try to remove it, Farhelm checks
whether the host is unreachable before offering **Forget this host**, which drops all Farhelm's records of the host, its
containers, and its recipe images. If the host prints a greeting and disconnects before Farhelm's command starts,
Farhelm recognizes the host answered and withholds **Forget this host**. Yet if the host finishes startup, starts
Farhelm's command, and sends back Farhelm's start confirmation—and then the connection drops or stalls—Farhelm claims
the host did not answer and offers **Forget this host**. That is inconsistent and risks steering me into abandoning live
containers on a reachable host.

#### Decision

Treat seeing Farhelm's own per-command start confirmation as proof that the host answered, so a later connection drop or
timeout during that check withholds **Forget this host** on unrecorded container hosts.

#### Why

Receiving this check's unique start confirmation is even stronger proof that the host answered than receiving a shell
greeting. Leaving this gap creates an arbitrary inconsistency with the companion greeting fix already made during
landing, and weakens the guard around a destructive action that drops container and recipe records. The fix is tiny and
makes `StartupState` (`crates/farhelm-helm/src/ssh/startup_banner.rs`) cleaner: distinguish unmarked streams from
matched markers (instead of representing both as `None`), and check both `saw_marker()` and `failure(true).is_some()` in
`PodmanPlaces::identify` (`crates/farhelm-helm/src/environment/podman_probe.rs`), covering both drops and timeouts after
the marker.

#### What the user would still run into

- If a host accepts SSH login and a silent startup file disconnects before printing anything—neither a greeting nor
  Farhelm's start confirmation—Farhelm still cannot distinguish that from SSH failing before login. This is necessary
  because nothing observable arrives from the remote shell.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q7: A, first answer

#### As the user

My server greets me at login, and Farhelm now simply works with it. If a startup file really gets in the way, I'm told
what to change. Beyond the cases in Q4 to Q6, I found nothing in ordinary use that would surprise me.

#### Decision

Nothing else is needed beyond the follow-ups in Q4 and Q6.

#### Why

I went through the plan, the report and the main code paths.

- **Forced commands:** logins that force a fixed command can no longer connect. The maintainer accepted this, the error
  explains it, the draft release note says it, and a note for the help pages exists.
- **Missing test:** nothing would catch the message for a hang after a greeting changing from "timed out" to "ended".
  The product is right today. The test fits into the Q4 follow-up and isn't worth separate work.
- **Privacy:** the short errors that reach logs and agents use fixed text and don't quote the host. The quote is kept
  for the app.

#### What the user would still run into

- Logins with a forced command don't work. This is necessary, because such a server refuses to run what Farhelm sends.
- A setup or container command that times out after a greeting keeps its ordinary timeout message. This is avoidable by
  passing the greeting advice along, but small: it needs a startup file that prints and then hangs, and the session
  connection to the same host does explain it.

#### Doubts

Nobody tried a real host with noisy startup files. The tests use stand-ins, though they run real shells.

Option: A Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

I confirm **Forget this host** for a server that seemed dead. It comes back just far enough to print its greeting, then
hangs. Farhelm keeps my records, which is right, but says I can delete the containers and images "as usual". I try, and
that fails too. Now I doubt the first message as well.

#### Decision

Correct that one message so it is true every time: the host answered, so nothing was forgotten, and its containers and
images can be deleted once Farhelm can connect to it properly.

#### Why

I include **item 2 only**.

- **Item 2, Forget message: yes.** The sentence appears whenever the host answered at all, even if it can't run
  commands. This plan made a greeting count as an answer, and Q6 adds another such case, so more people could see the
  wrong advice. One reworded sentence covers every case, and it fits in the Q6 follow-up.
- **Item 1, setup, update and uninstall: already in Q4.** My Q4 answer covers setup's connection check, which has the
  same wrong sentence. That work should also show what the host printed there, as C asks, because the app already does
  so for other setup failures.
- **Item 3, missing test: no separate work.** The product is right today. The test belongs with the Q4 change to the
  same messages.

#### What the user would still run into

- A host that answers but can't run commands can't be cleaned up until it is repaired. This is necessary, because
  cleanup has to run there.
- If Farhelm has no record of that host, it can't be forgotten in the meantime either. That is avoidable by offering it
  anyway, but small: it risks losing track of containers that still exist, and the offer returns once the host stops
  answering.

#### Doubts

It is a rare moment. I include it because the fix is one sentence.

#### What changed

I moved from A to B because of B's point about the Forget message. I had checked when Farhelm offers to forget a host,
but not what it says when it refuses. C's items are right, but Q4 covers them.

Option: B Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I choose to forget an unreachable host. During confirmation it comes back just far enough to print its greeting, then
hangs. Farhelm keeps my records, which is what I'd want, but tells me I can delete the containers and images “as usual”.
I try, and the same broken connection prevents it.

#### Decision

Correct the explanation when confirmation refuses to forget a host that answered but couldn't complete the check. Also
cover the distinction between a hanging shell and one that exited in the connection error tests.

#### Why

`forget_shown` currently promises ordinary deletion whenever the second check rules out forgetting. The new greeting
tests exercise precisely the cases where that promise is unjustified. Say that the host answered, nothing was forgotten,
and the connection may need repair before cleanup. That correction also covers Q6.

The landing report's missing-test observation is narrower than it sounds. The existing timeout test checks the timeout
classification and compares the message against the same wording helper that produced it. It wouldn't catch that helper
describing a timeout as an exit. Add an independent assertion about the distinction while touching these diagnostics.

The forced-command compatibility change is already documented in the release fragment and queued for the website. I see
no reason to reopen it.

#### What the user would still run into

Farhelm cannot clean up a machine that won't accept commands. A login restricted to a fixed command also needs a
different SSH configuration because it bypasses the command Farhelm requests.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q7: B, final answer

#### As the user

I choose to forget an unreachable container host. During confirmation it comes back just far enough to print a greeting,
then hangs. Farhelm keeps my records but tells me I can delete the containers and images “as usual”. I try, and the same
broken connection prevents it.

I'd also expect Farhelm to distinguish a shell that stopped responding from one that exited.

#### Decision

Include **items 2 and 3** as explicit additional work. Correct the misleading cleanup advice and cover the complete
session timeout path with an automated test. Include item 1 under Q4, including the greeting excerpt for ordinary SSH
hosts in the app.

#### Why

The confirmation refusal in `forget_shown` treats any answer as sufficient evidence that deletion will work. A greeting
or command-start confirmation establishes only that the host answered. Say that nothing was forgotten and that the
connection may need repair before cleanup.

The existing timeout test verifies the reader's classification but bypasses the manager's deadline handling. A
regression there could restore the wrong diagnosis while the test continued passing. Exercise that path and
independently check that the public message describes a timeout while keeping the greeting private.

Both fit into the already planned follow-ups without separate projects.

#### What the user would still run into

Cleanup requires a working connection. Setup and container commands retain their ordinary timeout messages after a
greeting. Extending the more specific diagnosis to them would take additional work, with limited benefit because it
requires a greeting followed by a stall.

#### Doubts

None.

#### What changed

C clarified the missing coverage in the timeout test and the missing app-side excerpt in setup. A convinced me these
should travel with the existing fixes. The cleanup promise remains a distinct error that fixing Q6's eligibility check
alone would leave behind.

Option: B Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

I run Setup, Update, or Uninstall on a remote host whose shell startup files print a greeting and then SSH exits with
its transport error status before Farhelm's command starts. Just like the session-connection case in Q4, Farhelm tells
me "SSH could not connect or log in to the host (exit status 255)" even though login succeeded and the host already
printed text—and on setup/Update/Uninstall, it does not even show what the host printed.

#### Decision

Include two small items in the Q4/Q6 follow-up: apply the same truthful wording (and app-side stdout excerpt for
ordinary SSH hosts) to Setup, Update, and Uninstall probes when SSH exits with its transport error status after a
startup greeting, and add a regression test covering the full session-connection timeout path after a greeting.

#### Why

In `probe_ssh_failure` (`crates/farhelm-helm/src/provisioning/backend.rs`), SSH exit 255 already distinguishes a drop
after the start marker, but when a greeting arrived before the start marker (`startup.failure(false).is_some()`), it
still falls through to `"SSH could not connect or log in to the host (exit status 255)"` without qualifying the message
or attaching the excerpt. Fixing the same pattern in both session connections (Q4) and provisioning probes prevents the
same untrue message from surviving in setup, Update, and Uninstall. Separately, the landing report's fourth leftover
checks out: `a_timeout_during_shell_startup_keeps_the_private_excerpt` (`crates/farhelm-helm/src/manager.rs`) calls
`ssh.timeout_snapshot()` directly rather than exercising the manager's timeout branch, so adding a test for that branch
while touching `manager.rs` for Q4 is nearly free.

#### What the user would still run into

- Until the next docs refresh, the website's SSH host docs do not mention that SSH logins forcing a fixed command can no
  longer connect. Updating the docs immediately would avoid this, though a docs note already tracks it for the refresh;
  this is small because the refusal message explains the cause and forced-command Farhelm logins are rare.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

Two real inconsistencies remain outside Q4–Q6. First, if I run Setup, Update, or Uninstall on a host whose shell prints
a greeting before SSH exits with its transport error status, Farhelm still tells me "SSH could not connect or log
in"—and does not even show what the host printed. Second, if I try to confirm **Forget this host** on an unrecorded
container host and the host answers only with a broken greeting, an SSH session limit, or a mid-command drop, Farhelm
rightly refuses to forget it—but falsely tells me I can delete its containers and recipe images "as usual," which fails
on the same broken connection.

#### Decision

Include all three small items in the Q4/Q6 follow-up: (1) apply Q4's truthful wording and app-only stdout excerpt to
Setup, Update, and Uninstall probes after a greeting and SSH transport exit; (2) fix the **Forget this host**
confirmation refusal so it does not claim you can delete containers and images "as usual" when the check could not
finish; and (3) add a test covering the full session-connection timeout path after a greeting.

#### Why

All three touch files Q4 and Q6 already edit, so folding them in explicitly costs little and prevents gaps:

1. **Item 1 (`probe_ssh_failure` in `crates/farhelm-helm/src/provisioning/backend.rs`):** Q4's brief names only session
   connections (`manager.rs`), so leaving Item 1 implicit risks missing the exact same untrue
   `"SSH could not connect or log in"` message (and missing excerpt) during Setup, Update, and Uninstall.
2. **Item 2 (`forget_shown` in `crates/farhelm-helm/src/environment/forget_host.rs`):** When `gone()` returns `None`
   because of `PlaceAnswer::SessionRefused(reason)`—including greetings, session limits, and Q6's post-marker
   drops—`forget_shown` already has `reason` available and can tell the user to fix that connection or shell issue
   before deleting containers and images, keeping `"as usual"` for clean answers.
3. **Item 3 (timeout test in `crates/farhelm-helm/src/manager.rs`):**
   `a_timeout_during_shell_startup_keeps_the_private_excerpt` calls `ssh.timeout_snapshot()` directly and compares
   against `StartupBannerError::Timeout.to_string()`, so driving the manager's actual timeout branch with an explicit
   wording check pins the timeout-vs-ended distinction.

#### What the user would still run into

- SSH logins that force a fixed command still cannot connect (necessary, because the server never runs Farhelm's
  command).
- Setup, Update, uninstall, and container commands that time out after a greeting still show their ordinary timeout
  message (avoidable by forwarding startup advice on command timeouts, but small because a greeting-then-hang startup
  file is rare and session connections diagnose it).
- Website SSH host docs omit the forced-command limit until the next docs refresh (avoidable, small; tracked by
  `website/docs-notes.d/forced-ssh-command-cannot-connect.md`).

#### Doubts

None.

#### What changed

Held Option B and adopted Member B's Item 2 (`forget_shown` refusal wording on `PlaceAnswer::SessionRefused`), while
keeping Item 1 (`probe_ssh_failure`) and Item 3 (the manager timeout regression test, including B's point about
asserting the wording distinction independently) explicitly listed so none of the three gets dropped when Q4 and Q6 are
planned.

Option: B Confidence: confident Limits: small
