# What is left to do after raising the tunnel connection cap?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of localhost-tunnel-cap
- Commit: 90e39036849b454319f1f45a09af1f333d07e955
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Outbound tunnels and the Mac app's localhost tunnels now each allow up to 256 concurrent connections per host, bursts of
refused outbound connections no longer disconnect the host, and on macOS both the desktop app and Farhelm on remote Macs
now raise their open-file limit to 10,240 at startup (which new terminals and agents inherit). Three questions came out
of reviewing what landed:

1. **Untested macOS open-file limit.** The macOS open-file limit code has never run on a real Mac or been built inside
   the full Mac app. Leave verification to a quick manual check on the next Mac build, run a focused pre-release Mac
   load check, or add automated macOS verification?
2. **Idle timeout for hanging connections.** Hanging tunnel connections still keep their slot indefinitely. Leave
   tunnels without an idle timeout, or plan one?
3. **Anything else in the report.** Does anything else in this plan's report or landing notes need action?

## As the user

1. I update Farhelm on my Mac and open a busy local web app through localhost tunnels, or run an agent with outbound
   tunnels on a remote Mac. I expect Farhelm to raise its limit cleanly so tunnels and new terminals do not fail early.
2. I leave a dev server page with live reload open over lunch, or an agent holds a quiet database connection. If Farhelm
   cut idle connections, everyday development tools would break randomly.
3. With 256 connections per host per direction and burst refusals handled, my terminals stay connected under normal
   tunnel use.

## Decision

1. **Untested macOS open-file limit (confident): do a quick manual check on the next Mac build before release**
   (alongside other pre-release Mac checks), confirming the startup log line and running `ulimit -n` in a fresh shell
   locally and on a remote Mac to prove macOS raised the limit and new sessions inherit it, with no separate plan or
   load test. Holding 256 real connections open was turned down because the limit math and per-host connection counting
   are already covered by automated tests and checking the startup log plus shell limit proves macOS accepted the
   increase. Already-running sessions keep their old limit and a lower OS hard limit still caps the increase (both
   necessary).
2. **Idle timeout for hanging connections (confident): keep tunneled connections without an idle timeout** unless users
   actually hit the 256-connection cap from stuck connections. Adding an idle timeout would break legitimate quiet
   connections such as live reload or streaming dashboards. A genuinely stuck connection keeps its slot until closed or
   reconnected (necessary at the raw TCP layer), and hitting the cap logs once without an in-app notice (avoidable,
   small).
3. **Anything else (tentative — recommend doing nothing else):** two members conclude nothing else needs action, noting
   that a remaining edge case where an extreme burst of 256 simultaneous tunnel refusals could still briefly disconnect
   a healthy host requires an implausible network-timing coincidence and recovers automatically on reconnect. The third
   member (`unsure`) suggests a small non-blocking follow-up to close that timing gap because a reconnect drops active
   localhost tunnels. Leaving the Linux desktop app's 1024 open-file limit alone (avoidable, small since it requires
   roughly four simultaneously saturated hosts) and no UI notice at 256 connections (avoidable, small) remain
   acceptable.

## Why

- On Q1, `open_files.rs` is a small `getrlimit`/`setrlimit(RLIMIT_NOFILE, 10240)` wrapper that fails gracefully with a
  warning, and the release workflow compiles the full Mac app on macOS. Pairing a 1-minute manual check (starting from a
  low limit) with the pre-release Mac Git check ensures it isn't forgotten without maintaining macOS CI for one startup
  call.
- On Q2, Farhelm carries arbitrary TCP traffic and cannot tell a hung connection from a quiet one waiting for events.
- On Q3, in `TcpTunnelAccepted::drop`, sending the refusal to `writer_tx` and dropping the `tcp_tunnel_refusals` permit
  happen back-to-back synchronously without an intermediate await, making the race practically unreachable, though
  reordering (`reserve()`, drop permit, send) is local enough that Member B stayed unsure about leaving it.

## Where the members differed

- **Q2:** All three agreed from the start to add no idle timeout.
- **Q1:** Member B initially wanted a focused pre-release check holding 256 real connections open; in round 2 B joined A
  and C on checking the startup log and `ulimit -n` before release alongside the Git check.
- **Q3:** Members A and C held Option A throughout; Member B remained `unsure` on Option B (a small follow-up to reorder
  permit release ahead of publishing a refusal).

## Members' answers

### Q1: A, first answer

#### As the user

I'm on a Mac with a busy page open through a tunnel, or an agent whose program opens many connections. If the higher
limit didn't take effect, a few connections might fail once I had a couple of hundred open. I'd rarely get there. I'd
care much more if the app didn't start, and any Mac build would show that at once.

#### Decision

Do a quick check on the next Mac build that contains this. Look for the log line, then run `ulimit -n` in a new shell on
the Mac and on a remote Mac. No separate plan is needed.

#### Why

- **The change is small and fails safely.** If macOS refuses the new limit, Farhelm logs a warning and starts with the
  old one.
- **A compile error can't reach users unnoticed.** The release has to build the Mac app, so it would stop there.
- **The logic is covered.** The calculation has tests, the new file compiled for macOS, and I found nothing wrong
  reading it.
- **Automated Mac testing isn't worth it.** It would be a lot of machinery for one startup call.

Do this in the same sitting as the Git check in Q4. Once it passes, remove the sentence in the release-note draft that
says this was never checked on a real Mac.

#### What the user would still run into

Sessions already running keep the old limit until they restart. That is necessary, because a running program's limit is
its own and Farhelm can't change it from outside.

#### Doubts

The check could be forgotten. The harm would then be small.

Option: A Confidence: confident Limits: necessary

### Q1: A, final answer

#### As the user

I update Farhelm on my Mac and keep working. If the higher limit didn't take effect, I'd notice only with a couple of
hundred connections open at once, when new ones or a new terminal might fail. If the app itself were broken on a Mac,
any Mac build would show it at once.

#### Decision

Do a quick manual check in the same Mac session as the private-clone check already agreed in Q4, so it happens before
the next release. Look for the log line on the Mac and on a remote Mac, and run `ulimit -n` in a new shell on each. No
separate plan and no load test.

#### Why

- **A failure isn't completely silent.** Farhelm logs a warning if macOS refuses the new limit, and `ulimit -n` shows
  the limit that sessions really got.
- **The check covers startup order.** A new shell gets its limit from the Farhelm that started it, so a high number
  there shows that the raise came first.
- **Holding 256 real connections adds little.** The tests already cover the counting, and the limit is then a number we
  can read. Setting up that load is the expensive part of B's proposal.

#### What the user would still run into

Sessions already running keep the old limit until they restart. That is necessary, because Farhelm can't change the
limit of a running program from outside.

#### Doubts

A user's shell startup file can set its own limit and make `ulimit -n` misleading. The log line is the stronger
evidence, so check both.

#### What changed

I kept A but tied it to a time. B is right that "the next Mac build" could slip past the release, and a check nobody
does is worth nothing. Q4 already needs a Mac before the release, so doing both together removes that risk. B's load
test didn't persuade me.

Option: A Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I open a development server through Farhelm on my Mac. A page with lots of requests starts failing, and opening another
terminal might fail too. I'd expect the advertised connection limit to be usable without changing my Mac's settings. I
care considerably more about unrelated work continuing than about getting exactly 256 connections.

#### Decision

Run a focused check on a real Mac before release. Use the full app, verify the higher limit locally and on a remote Mac,
and exercise a busy tunnel while another session remains usable.

#### Why

The Mac is where the desktop localhost feature actually runs. The tests establish the limit calculation and connection
accounting, but neither establishes that macOS accepts the increase or that the shipped app starts everything in the
right order.

The increase is deliberately best effort. A failure leaves Farhelm running, so an ordinary launch could appear
successful while the problem remains. Start with a low limit, check the startup log and a fresh shell, and hold 256 real
connections open. That also covers a gap in the Linux tests.

This can share the next Mac build with other release checks. I wouldn't maintain dedicated automation for this one
startup operation.

#### What the user would still run into

A system-imposed hard limit can prevent the increase. Farhelm cannot override that on its own. Existing sessions retain
their original limits, which avoids disturbing running work. A reused older supervisor may need restarting before new
sessions benefit.

#### Doubts

None.

Option: B\
Confidence: confident\
Limits: necessary

### Q1: B, final answer

#### As the user

I open a busy development server through Farhelm on my Mac. I'd expect it to handle the advertised number of connections
without requiring me to change system settings. I'd be particularly concerned if running out of open files also
prevented me from opening another terminal.

#### Decision

Check the higher limit manually on the next Mac build, alongside the Git check before release. Verify the startup log
and `ulimit -n` in fresh shells on both the local and a remote Mac. No separate plan is needed.

#### Why

The existing tests establish the connection accounting and the calculation of the new limit. The remaining question is
whether macOS accepts the increase and new sessions inherit it.

The proposed manual check answers both directly. Start with a low limit so the increase actually gets exercised. An
already high limit explains an absent log line but doesn't demonstrate that the increase works.

The release build itself covers compilation of the complete app. Once the limit increase has been observed, opening 256
real connections would provide little additional evidence about the Mac-specific change.

#### What the user would still run into

Existing sessions retain their original limits. A system-imposed hard limit can also prevent Farhelm from reaching its
target. Farhelm cannot override either from outside those processes in ordinary operation.

#### Doubts

None.

#### What changed

A and C persuaded me that I was combining two verification questions unnecessarily. The manual check directly
establishes the missing Mac behavior, and the connection accounting already has independent coverage. I withdraw the
request for a dedicated load check.

Option: A Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I update Farhelm on my Mac and open a couple of busy local dev apps through localhost tunnels, or run an agent on a
remote Mac with outbound tunnels. I expect Farhelm to start normally and handle lots of tunnel connections without
mysteriously failing because it ran out of open files, and I expect new terminals on my Mac to behave sensibly. If the
change broke Mac builds or quietly failed to raise the limit on macOS, I wouldn't know until tunnels started failing
under load.

#### Decision

Verify the Mac open-file limit manually on the maintainer's next Mac build (checking the startup log line and
`ulimit -n` in a new shell on the Mac and a remote Mac), with no separate plan or CI job.

#### Why

For the user, the main risks are that macOS rejects the limit call (leaving the app stuck at 256 descriptors so 256
tunnel connections still fail) or that the full Mac app fails to build. Both are caught cheaply before users see a
release: the release workflow already compiles the full Mac app and CLI on macOS, and checking the startup log plus
`ulimit -n` takes under a minute on the next Mac build or RC.

In the code, `open_files.rs` is ~50 lines of standard `getrlimit`/`setrlimit(RLIMIT_NOFILE, 10240)` matching macOS's
documented `OPEN_MAX`, already compiled for `aarch64-apple-darwin` standalone, and best-effort on failure so it cannot
break startup. Adding a dedicated plan or macOS CI job just to verify one static syscall adds ongoing cost for a
one-time OS check.

#### What the user would still run into

Until someone checks a real Mac build, a macOS-specific rejection of the limit call would go unnoticed, and nothing in
automated CI guards against a future regression on macOS. Neither is fundamental—a dedicated Mac smoke step or macOS CI
check would remove it—but once verified once on a Mac, this tiny wrapper is unlikely to regress or bother a typical
user.

#### Doubts

If a release were cut without anyone checking the log and `ulimit -n` on a Mac first, a silent `setrlimit` failure would
leave Mac users capped at 256 descriptors despite the higher tunnel limit.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I update Farhelm on my Mac and open a busy local web app through localhost tunnels, or run an agent on a remote Mac with
outbound tunnels. I expect Farhelm to start normally and handle lots of tunnel connections without running out of open
files, and I expect new terminals on my Mac to behave sensibly. Because raising the limit fails silently if macOS
rejects it, I wouldn't know it failed until tunnels started dropping under load.

#### Decision

Do a quick manual check on the maintainer's next Mac build—in the same pre-release sitting as the Git check from
Q4—verifying the startup log line and `ulimit -n` in a new shell locally and on a remote Mac, with no separate plan.
Once it passes, remove the "not checked on a real Mac" line from the changelog draft.

#### Why

We all agree macOS CI isn't worth the cost for one startup call, and that the check should happen before release.
Pairing it with Q4's pre-release Mac check eliminates the risk of forgetting it without adding a dedicated plan.

I wouldn't add Member B's 256-real-connections manual load test. The only macOS-specific behavior is `open_files.rs`
calling `setrlimit(RLIMIT_NOFILE, 10240)` before the helm and supervisor start. Seeing the startup log report the old
and new limits and `ulimit -n` print 10,240 in a fresh shell directly proves macOS accepted the call and children
inherit 40× the connection cap. The 256-slot accounting is platform-independent Rust already covered by tests, and the
release workflow compiles the full Mac app on macOS before anything ships.

#### What the user would still run into

Already-running sessions keep their old limit until restarted, and a lower system hard limit caps the increase—both
fundamental OS constraints. Nothing in CI catches a future macOS regression (avoidable with macOS CI, but unlikely to
bother typical users for a tiny static wrapper).

#### Doubts

None.

#### What changed

I kept Option A, adopting Member A's suggestion to pair the check with Q4 before release and clean up the changelog
draft afterward. Member B's strongest point—that a best-effort failure stays silent—is already answered by checking the
startup log and `ulimit -n` before release; holding 256 real connections open adds manual setup without testing anything
more about macOS's limit increase.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I have a dev server's page open through a tunnel, with live reload waiting quietly. Or an agent holds a database
connection that sits idle for an hour. I expect both to keep working. If Farhelm cut them, I'd see random breakage and
blame my own server.

To run out of places, I'd need 256 connections open to one host at once. Closing a tab or stopping a program frees its
connections, so I can't picture an ordinary day where I get there.

#### Decision

Add no idle timeout. Quiet connections stay open for as long as both ends want them.

#### Why

A timeout would trade a problem nobody has reported for one people would notice. It would break the quiet connections
that developers use all the time. A setting for it would be one more thing to understand, with no good default.

The harm at the limit is contained. Open connections keep working, other hosts aren't affected, and the two kinds of
tunnel are counted separately. Reconnecting the host clears everything.

If someone does hit the limit, look first at detecting connections whose other end has vanished. That can free dead ones
without cutting quiet ones. I saw no such check in the tunnel code.

#### What the user would still run into

- **A hung connection keeps its place until one side closes it.** This is mostly necessary, since Farhelm can't tell a
  hung connection from a patient one.
- **At the limit, new connections fail and only the log says why.** Nothing fundamental requires that. A notice in the
  app would remove it. A typical user won't reach 256 connections, so they wouldn't be bothered.

#### Doubts

A program that leaks connections could fill the limit. It would sooner or later fail without Farhelm too.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I leave a development page open over lunch. Nothing happens on it until I save another change. I'd expect the page to
update when I return. A connection that quietly died while I was away could leave me looking at stale results without
realizing it.

#### Decision

Keep both kinds of tunnel free of idle timeouts. Revisit this if users encounter exhausted connection limits from
hanging connections.

#### Why

Silence is normal for a connection waiting for an event. Farhelm carries arbitrary TCP traffic and cannot tell whether
either application still expects something to happen.

A timeout would introduce a new failure for ordinary use. Making it configurable would also make users responsible for
guessing how long every application they tunnel can legitimately stay quiet.

The two kinds of tunnel have independent limits per host. Failed outbound connection attempts already have a deadline,
and a host disconnect ends its relays. The remaining problem requires enough established connections to accumulate and
stay unfinished to exhaust one of those limits.

#### What the user would still run into

A stuck connection can occupy a place indefinitely. Even one end finishing its transmission can legitimately leave the
other end waiting to reply. If enough accumulate, new requests fail with little explanation outside the logs.

A user can close a localhost tunnel or reconnect the host, disrupting other connections in the process. Showing
connection counts and offering more selective cleanup could improve recovery. I wouldn't build that without evidence of
accumulation in practice.

#### Doubts

A server that consistently mishandles connection shutdown could exhaust the limit through ordinary repeated use.

Option: A\
Confidence: confident\
Limits: small

### Q2: C, first answer

#### As the user

I use Farhelm's localhost tunnels to view a web app I'm building—with Vite hot reload, a Jupyter notebook, or a
dashboard streaming updates—and outbound tunnels for agents talking to local services or APIs. Those connections
routinely sit quiet for long stretches while I read code or wait for a slow response. If Farhelm started cutting idle
connections, my live reload and long-running requests would randomly break. I'd rarely expect 256 completely hung
connections on a single host.

#### Decision

Keep tunneled connections without an idle timeout unless real users actually hit the 256-connection cap because of
hanging connections.

#### Why

Reliability comes first: cutting quiet connections breaks real, everyday workflows (WebSockets, SSE, slow HTTP
responses, idle connection pools), and users would rightly blame Farhelm. With 256 separate slots per host for each
tunnel kind, ordinary browsers and tools are far below the cap, and closing a tab, program, or tunnel already frees its
slots.

Adding a timeout—fixed or configurable—creates new failure modes and settings for a problem nobody has observed even
when outbound tunnels were capped at 64.

#### What the user would still run into

If a buggy server and client together accumulate 256 connections that neither side ever closes, new connections on that
host's tunnel kind will be closed immediately until existing ones close, the tunnel is closed, or the host reconnects.
Something fundamental requires this tradeoff: at the raw TCP layer, Farhelm has no way to distinguish a hung connection
from a legitimately quiet long-lived one.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

I use tunnels to look at pages and let agents reach services. After this change more connections fit, and a burst no
longer cuts off my terminals. I wouldn't notice anything else.

The one remaining bad case is on the Linux app. If about four hosts each filled their outbound tunnels at the same
moment, the app could run out of open files, and unrelated things would start failing. I can't describe a normal day
where that happens.

#### Decision

Nothing else needs to happen.

#### Why

I looked at the three remaining points in the report:

- **Linux open files.** This needs roughly a thousand simultaneous connections across several hosts. It is rare, and it
  recovers when connections end. If it ever happens, the Mac fix can probably be extended to Linux. Doing that now would
  also change the limit for sessions started on that Linux machine, for no known benefit.
- **A host can still be disconnected by an extreme burst of refusals.** It takes 256 waiting refusals plus unlucky
  timing, and Farhelm reconnects afterwards. Before this work, a much smaller burst could do it.
- **The version shared by the app and hosts.** The landing found that a release candidate already used 115 and raised it
  to 116, so this is settled.

#### What the user would still run into

The Linux limit is avoidable by raising the limit there too. A typical user wouldn't meet it, because it needs several
hosts at full tunnel capacity together.

#### Doubts

Someone running many hosts with connection-heavy agents on the Linux app could get there sooner than I expect. The
symptom would be confusing.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

A busy service on my host reconnects over and over while I work in several terminals there. I'd accept its own requests
failing. Losing every terminal on that host for a moment would annoy me, but I can't describe a real day where this
remaining case causes it.

#### Decision

Leave it alone. Nothing else needs to happen.

#### Why

I read the code for the race that B wants to fix. B is right that the order is technically wrong: the refusal goes into
the outgoing queue just before its place is given back. But no waiting happens between those two steps. They run one
after the other in the same piece of work.

For the race to matter, all of this must happen in that gap:

1. The refusal travels to the host.
2. The host frees a place and accepts another connection.
3. News of that connection travels back and is processed.

That is a full network round trip fitting between two adjacent steps. The computer would have to pause Farhelm at
exactly that point, while the other 255 refusal places were also taken.

If it ever happened, Farhelm would reconnect and the sessions would survive. B's fix looks small, but it would change
delicate ordering code that was just reviewed, for something nobody is likely to see. If someone is working in that code
anyway, they could make the change then.

#### What the user would still run into

- **An extreme burst could still disconnect a host briefly.** This is avoidable with B's reordering, but a typical user
  won't meet it, for the reasons above.
- **On the Linux app, about four hosts with full outbound tunnels could use up its open files.** Raising the limit there
  would remove this. It needs several exceptionally busy hosts at once.
- **The app shows nothing when a host reaches 256 connections.** A notice would fix that, but normal use stays far below
  the limit.

#### Doubts

None.

#### What changed

My option didn't change. B's argument made me check the timing in the code, and the gap is even smaller than the landing
note suggests.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I run a busy service on a remote host while working in several terminals there. If the service reconnects repeatedly, I
can understand its requests failing. I'd be surprised to see every terminal on that host disconnect at the same time.

#### Decision

Plan a small follow-up to close the remaining possibility of a burst disconnecting a correctly behaving host. It needn't
hold up release.

#### Why

The landing review found a real ordering problem. The helm can make a refusal available to send while still counting it
against the limit of 256 waiting refusals. A host that receives it and immediately accepts another connection can
consequently appear to have exceeded its allowance.

The timing is extremely tight, but the fix looks local. Reserve space in the outgoing queue, release the waiting-refusal
allowance, then publish the refusal. That preserves a bound on waiting work and makes it impossible for the host to act
on an answer before the corresponding allowance returns. Keep the protection against genuinely excessive requests.

The protocol mismatch was addressed at landing. I see no reason for another version change.

#### What the user would still run into

On the Linux desktop, roughly four hosts simultaneously filling their outbound tunnels could exhaust the app's usual
open-file allowance and affect unrelated work. Raising the desktop process's limit or reserving capacity for other
operations could mitigate that. Linux currently requires running the desktop app from a build, and the workload requires
several exceptionally busy hosts. I'd leave that accepted limitation alone for now.

#### Doubts

The remaining disconnect may be too difficult to encounter to justify even a small change. My recommendation depends on
keeping the correction local.

Option: B\
Confidence: unsure\
Limits: small

### Q3: B, final answer

#### As the user

An agent is running a connection-heavy service on a remote host while I'm working in another terminal and viewing a
development page there. I'd understand new requests failing under excessive load. I wouldn't expect my terminal and the
unrelated page to disconnect along with them.

#### Decision

Plan a small follow-up to prevent a correctly behaving host from being disconnected by a burst of tunnel refusals. It
needn't delay release.

#### Why

The remaining race requires extreme saturation and unfortunate timing. But the reason it exists appears straightforward
to remove.

The helm can publish a refusal before releasing its place among the 256 waiting refusals. Reserve space in the outgoing
queue first, release that place, then publish the refusal. This keeps waiting work bounded while ensuring that a host
acting immediately on an answer cannot be mistaken for one exceeding its allowance.

The Linux open-file limit and the protocol version don't warrant further work.

#### What the user would still run into

The Linux desktop app could exhaust its usual open-file allowance with roughly four fully occupied hosts. Raising that
allowance could mitigate this, but the required simultaneous load makes it unlikely in ordinary use.

At the connection cap, users still see failed requests without an explanation in the app. A notice could improve
diagnosis, though reaching the cap should be unusual.

#### Doubts

I'd leave the race alone if correcting the ordering required substantially more machinery than the local change
described above.

#### What changed

A and C make a convincing case that this is exceptionally unlikely. Their argument about recovery carries less weight
with me. Reconnecting the host restores terminal access, but existing localhost connections are lost and never replayed.
Given the apparent simplicity of removing the race, I still favor fixing it.

Option: B Confidence: unsure Limits: small

### Q3: C, first answer

#### As the user

I use outbound and localhost tunnels across my hosts on Mac or Linux. Everything works up to 256 concurrent connections
per host per direction; if something somehow hits that ceiling, new requests fail immediately while existing ones keep
working and the tunnel stays listed. Unless I'm pushing four Linux hosts simultaneously to 256 outbound connections
each, I wouldn't notice any of the remaining rough edges.

#### Decision

Do nothing else for `localhost-tunnel-cap` beyond Q1 and Q2.

#### Why

Every other leftover in the report and landing notes is either an intentional tradeoff or negligible in practice:

- Leaving Linux's open-file limit alone avoids raising the soft limit above 1024 for inherited child sessions (where
  legacy `select()`-based Linux programs can misbehave), and reaching 1024 requires roughly four hosts simultaneously
  saturating 256 outbound connections each inside the Linux desktop app.
- Showing no in-app notice at the 256-connection cap and logging once per host connection matches existing tunnel error
  handling and avoids UI churn for a limit normal usage shouldn't reach.
- The landing reviewer's 256-refusal timing window requires simultaneous cap saturation, queue saturation, and a tight
  race, and only triggers a normal reconnect.
- Protocol version 116 was already bumped properly at landing, and the spec file's size allowance has no user effect.

#### What the user would still run into

A Linux desktop user simultaneously saturating outbound tunnels across ~4 hosts could hit a 1024 open-file limit;
hitting 256 connections shows no UI warning and only logs once per host connection; and an extreme refusal burst could
theoretically trigger a reconnect. None of these is strictly fundamental—raising Linux's limit, adding a UI notice, or
re-logging periodically would remove them—but typical users are unlikely to run into or be bothered by them.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I use outbound and localhost tunnels across my hosts on Mac or Linux. Everything works up to 256 concurrent connections
per host per direction; if something hits that ceiling, new requests fail immediately while existing ones keep working.
Even under heavy tunnel bursts, my terminals stay connected.

#### Decision

Do nothing else for `localhost-tunnel-cap` beyond Q1 and Q2.

#### Why

Member B's proposed follow-up targets an ordering window in `TcpTunnelAccepted::drop` where a refusal is sent to
`writer_tx` just before the task drops its `tcp_tunnel_refusals` permit. In practice, triggering this with a correctly
behaving supervisor requires 256 simultaneous unadmitted refusals already parked on a stalled queue, AND a full network
round-trip—writer task to remote supervisor, accepting a new connection, and sending it back to the helm—beating a
single synchronous `drop()` right after `.await` resumes locally. Even if that ever happened, the worst consequence is a
normal host reconnect with no lost sessions or data.

Even a small fix (`writer_tx.reserve()`, drop permit, then send) means a new plan, PR, subtle concurrency test, and
review cycle for a near-impossible scenario with harmless fallout. That is what Principle 8 advises against. The
remaining items—Linux's 1024 open-file limit across ~4 simultaneously saturated hosts, no in-app notice at 256
connections, and the spec file's size allowance—remain acceptable.

#### What the user would still run into

A Linux desktop user saturating outbound tunnels across ~4 hosts simultaneously could hit a 1024 open-file limit;
hitting 256 connections shows no UI warning and logs once per host connection; and the extreme refusal-burst window
theoretically remains. All are avoidable in principle, but typical users are unlikely to hit or be bothered by any of
them.

#### Doubts

None.

#### What changed

Nothing changed; I hold Option A. Member B's best argument is that the fix looks local (`reserve`, release permit,
send), which is fair—but even a local follow-up isn't worth planning when triggering the race requires a full network
round-trip to beat a local `drop()` during a 256-refusal saturation and only causes a reconnect.

Option: A Confidence: confident Limits: small
