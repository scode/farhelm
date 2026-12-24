## What this was about

Farhelm carries two kinds of tunnel. An **outbound tunnel** starts on a session's host: a program there connects to a
port, and the helm dials the destination for it. A **localhost tunnel** starts in the Mac app, the only app that has
them: your browser connects to `127.0.0.1`, and the helm carries the connection to the session's host.

Outbound tunnels could carry 64 connections at once per host. Localhost tunnels had no limit at all. You asked for the
two to be consistent, and for at least 256. You also approved that sessions on a Mac inherit the higher open-file limit
that this needs.

## Things you should know

- **Both kinds now carry up to 256 connections at once per host.** All of a host's sessions share the number, but each
  kind has its own count, so a busy program on a host can't lock you out of a page you just opened, or the reverse. One
  host's connections never use up another's.
- **At the limit, a new connection is closed at once and the app shows nothing.** In the browser it looks like any other
  failed request, and a program on a host sees its connection closed. Connections that are already open keep working,
  the tunnel stays listed, and a new connection works again as soon as one ends.
- **The helm's log says so the first time it refuses a connection**, naming the host and the limit. That is one line per
  kind each time a host connects, never with a URL. If the limit is reached again later, before the host reconnects,
  there is no second line. The plan asked for this for localhost tunnels. I added the same line for outbound tunnels,
  because only the host's own log mentioned those. A host usually closes an extra outbound connection itself, before the
  helm sees it. Then the line is in the host's log and not in the helm's.
- **A burst of refused outbound connections no longer disconnects the host.** The helm refuses an outbound connection
  when all 256 places are taken or its tunnel is just being closed. Until now, if so much was waiting to go to the host
  that the refusal didn't fit, the helm dropped its whole connection to the host. Every terminal there was cut off until
  Farhelm reconnected. Refusals now wait for room, up to 256 of them. A host that causes more is still disconnected.
  That can't happen with a host that works correctly, because it counts each connection against its own 256 until the
  helm has answered. The problem was found by reading the code. Tests with a full queue cover the fix, but nobody has
  seen the problem on a real host.
- **On a Mac, the app and Farhelm on a remote Mac raise their own open-file limit to 10240 when they start**, or to the
  most the system allows if that is less. macOS usually starts programs with 256, which can't hold 256 tunneled
  connections. New terminals and agents inherit the higher limit, as you approved. Sessions that are already running
  keep the old one. So does a Farhelm that is still running an older version, and the sessions it starts, until it
  restarts on the new one. The app takes care of that for the one it started itself, by replacing it after an update.
- **The Mac part has not been run on a Mac**, because this ran on Linux. The new code for it compiles for macOS on its
  own, but I haven't built the whole app for a Mac. See the first follow-up.
- **On Linux nothing changes about open files, but the new number makes the limit easier to reach.** The usual limit of
  1024 is enough for one host's side of its tunnels. The helm holds the outbound connections of every host, so about
  four hosts with full outbound tunnels at once could use it up. At 64 connections per host it took about sixteen. New
  connections and files would then fail to open until some of the tunneled connections end. The plan chose to leave
  Linux alone and accepted this for the Linux desktop app, which is what the written rule names as a known gap. A helm
  run on its own on Linux is in the same position. I left it the same way, because the plan's decision covers Linux as a
  whole. I recommend no change until someone reaches the limit.
- **A connection that hangs keeps its place.** If a server accepts a connection and then neither answers nor closes it,
  and the browser or program has not closed it either, it counts against the 256 until one of them does. There is no
  idle timeout. That was already so for outbound tunnels and now holds for localhost tunnels too.
- **The version that the helm and hosts must share stays at 115.** The two sides have to agree on the number, so
  changing it needs a new version once 115 has been released. No release contains 115 as of 2026-12-24. If you run
  unreleased builds, a helm and a host can both say 115 and have different limits. The lower one then applies, and with
  an older helm a burst can still disconnect the host, so update both. The agent that lands this must fetch tags and
  check again, whatever else it skips. If a release tag contains the commit that set the version to 115 (`a3453aaa1`),
  #6078 must raise it before it merges.

## Open questions and possible follow-ups

- **Check the Mac part when you next run a build with this on a Mac.** Left over because it needs a Mac.
  - The app's log should have a line about raising the open-file limit, with the old and the new number. So should the
    log of Farhelm on a remote Mac. The Farhelm that the app itself starts on the same Mac logs nothing, because it
    inherits the higher limit.
  - `ulimit -n` in a new shell session should print the higher number, on the Mac itself and on a remote Mac, once
    Farhelm there has restarted on the new version.
  - If the old number in the log is already far above 256, nothing is wrong. The change is then just not needed there.
- **An idle timeout for tunneled connections** would free the places of connections that hang. Left over because it is
  outside this plan, and because a timeout would also cut long quiet connections that are fine, such as a page waiting
  for updates. I recommend doing nothing unless you run into the limit without a reason you can see.

There are no open questions.

## PRs

- [#6076](https://github.com/scode/farhelm/pull/6076/changes): refusing a burst of outbound tunnel connections no longer
  disconnects the host.
- [#6077](https://github.com/scode/farhelm/pull/6077/changes): the open-file limit goes up on Macs.
- [#6078](https://github.com/scode/farhelm/pull/6078/changes): the limit for outbound tunnels goes from 64 to 256.
- [#6079](https://github.com/scode/farhelm/pull/6079/changes): localhost tunnels get the same limit, counted separately.
  The TODO entry is removed.

## Checks

Run on Linux and passed:

- The helm's tests of its connection to a host and of tunnels, the supervisor's tests of tunnels and of the open-file
  limit, and all tests of the messages the two exchange:
  `cargo nextest run -p farhelm-helm -p farhelm-supervisor -p farhelm-proto --lib --locked`, limited to those, 567
  passed (run `bb922f70-ad17-4756-82da-fdff2e2f3c9d`). The fixes from the code review were in before this run. The only
  edits after it started are to comments and to the written rules. The new tests check that:
  - a refusal waits while the helm's queue is full and is sent when there is room, and that a host going past what can
    wait is disconnected;
  - a localhost connection past the limit is closed without the host hearing of it, while an open one still carries
    data, and the place is usable again when a connection ends or is given up before the host answered;
  - filling one kind of tunnel leaves the other working;
  - the new open-file limit is worked out correctly and is never lower than the old one.
- The end-to-end tunnel tests, with a real helm and supervisor, `cargo nextest run -p farhelm --test e2e` limited to
  `tcp_relays`: 6 passed (run `d2bc31e3-e868-438a-bdae-f51e14dfed3a`). None carries 256 connections.
- `cargo clippy` with warnings as errors for the five changed crates (helm, supervisor, their messages, command line and
  desktop app).
- The new open-file code compiled and linted for macOS, as a small project of its own on Linux:
  `cargo clippy --target aarch64-apple-darwin`.
- `cargo fmt --check`, the test-sleep check, `scripts/spec-for check`, `scripts/check-agents-md.py`, the changelog
  format check and `scripts/todo-picker.py check`.

As the plan asked, the tests fill most of the 256 places directly and open only a few real connections. So no test has
carried 256 real connections at once. The number only sets the size of the counters.

Failed: none. I stopped two test runs early, because I had changed the code they were building (runs
`678a1c2a-45c7-499d-899d-2ad88f4aafde` and `e9e1848d-e941-4ea6-ac81-6634a30de74d`). Neither says anything about the
code.

Reused: none.

Skipped:

- Everything on a Mac, a build of the whole app for it included, because this machine runs Linux.
- The other tests of the helm and the supervisor, because they don't touch tunnels or the open-file limit.
- The desktop app's and the command line's own tests. Each gained only the call that raises the limit at startup, which
  does nothing on Linux.
- Tests of the app's screens and of the installer, because nothing in them changed.

## Review gate

- **Code review** (Opus, high effort, one per PR): no defects in the two PRs that set the connection limits (#6078 and
  #6079). For the PR about refusals (#6076) it found only small points: a warning that could also appear when a host
  simply disconnected, the host's name missing from it, and inexact comments. For the open-file PR (#6077) it found one
  new line that had landed under another line's comment. I fixed all of them.
- **Review against the written rules**: reviewed, then verified by further reviews of the later edits. The review of all
  four PRs together was clean, and so was the one of the last edits after it. The reviews asked for three kinds of
  correction, all made: the rule that a session behaves as if you had logged in over SSH now names the higher open-file
  limit on a Mac as an exception (R-06JRG), the Linux gap is written down, and the parts of the code that use the number
  now point to the rule that states it. None of the corrections needs a decision from you.
- **One rule sentence differs from the plan's text.** The plan's draft said that a Farhelm already running on the Mac,
  which the app reuses, "has raised its own" limit. That is false when the one it reuses is an older version that the
  app didn't start itself, so the rule says it "keeps the limit it has" (R-5EKAR).
- **One file of written rules, the desktop app's, is now slightly over its size limit** (20 KB). I recorded an exception
  instead of cutting rules this plan has nothing to do with. Splitting the file would be a separate piece of work, and I
  don't recommend it for this alone.
- **Review of the on-screen wording**: skipped, because no text in the app changed.

### Landing

#### The shared version went up to 116

The report says that the version the helm and hosts must share "stays at 115", because no release contained 115. That is
no longer true. `v0.48.0-rc.12` was tagged on the morning this landed, with 115 and the old limit of 64. The report
asked the landing to check for exactly this and to raise the version, so #6078 now raises it to 116.

For you this means:

- A helm with this change doesn't connect to a host that is still on 115 or older, `v0.48.0-rc.12` included, until
  Farhelm on that host is updated. That is the usual behavior after such a change.
- A helm or host with this change only connects to one that has the same limit. So the report's warning about builds
  that both say 115 matters only if you still run a build made from this plan's PRs before they landed.

The landing changed nothing else in the plan's code.

#### What else landed

This was the only plan in its round. While it was being built and waiting to land, main gained six other changes: the
wording of agent names (#6069), refusals of work overtaken by a configuration import (#6070), the advice after a refused
link click (#6071), the Guarded `/clear` when output is lost (#6072), the reason why a permission request can't be
answered yet (#6073) and the note about returned prompts (#6074). None of them touches how tunnels or connections to
hosts work. The nearest is the one about link clicks: it only words the refusal of a click, before any tunnel is opened.
The rebase had no conflicts.

#### The landing's review

Three reviewers shared the written rules between them and checked the rebased plan, version 116 included. They also read
its code and tests for bugs, and one of them looked for clashes with what else had landed. They found nothing to fix.
They worked by reading and ran no tests. Afterwards I only corrected how the history note and the description of #6078
refer to the release candidate: tagged, not shipped.

They looked hardest at two things. The first was whether one of the 256 connection places can stay taken after its
connection has ended. They found no way for that to happen. The second was the report's statement that refusals can't
disconnect a host that works correctly. That is almost, but not strictly, true. It could still happen if 256 refusals
were waiting at once, and the host received one and opened another connection before the helm had counted that refusal
as sent. The helm would then drop its connection to the host and reconnect, as it did before this plan at the first
refusal that didn't fit. The reviewer who found this judged it negligible, and I agree, so I left it.

#### Leftovers

- The executor's first follow-up still stands: the higher open-file limit has not been seen working on a Mac. The
  executor left it because it needs a Mac, and the landing had none either. The reviewers read that code and found no
  fault in it.
- The executor's second follow-up, an idle timeout that would free the places of connections that hang, also stands. The
  executor left it because it is outside this plan and would also cut long, quiet connections that are fine. It
  recommends doing nothing unless you reach the limit without a visible reason, and I agree.
- On Linux, about four hosts with full outbound tunnels at once could use up the app's open-file limit. The plan
  accepted that, and the executor left it for that reason. One correction to the report: it says "a helm run on its own
  on Linux" is in the same position, but the helm only runs inside the desktop app. So this affects only the Linux
  desktop app.

I left nothing else over.

#### Checks

Checks run now, on the rebased plan with version 116. The tests and `cargo clippy` ran on the test worker (Linux on
arm64), on commit c5dcbcbc, and those of the desktop app on f04a8df4. The two differ only in the wording of the note
about 116 in the spec history. The code that landed is the same, though its commits on main have other ids.

- All unit tests of the helm, the supervisor, the messages between them and the command line,
  `cargo nextest run --locked -p farhelm-helm -p farhelm-helm-client -p farhelm-supervisor -p farhelm-proto -p farhelm --lib --bins`;
  5307 passed, and the 15 others are ignored by design (run b9f4ca4e-9511-4d30-9c15-aa0c83f5c9d6). They include the
  plan's new tests and the one that pins the version at 116. Three of the 5307 skip themselves and check nothing:
  installing Farhelm on a host over SSH, installing it on the same machine, and uninstalling while a terminal is
  running. They did that before this plan too, and it changes neither installing nor uninstalling.
- The end-to-end tests with a real helm and supervisor that cover tunnels, connecting to hosts, the refusal of an older
  version, the life of sessions, direct agents and file transfers, `cargo nextest run --locked -p farhelm --test e2e`
  limited to those; 168 passed (run 86f7184e-e125-4044-b1ba-5182978ff179). One of them does nothing without zsh, which
  the test worker lacks. It has nothing to do with tunnels.
- The desktop app's own package, which now raises the limit at startup,
  `cargo nextest run --locked -p farhelm-desktop --lib --bins`; 188 passed (run bf621c53-58a8-464b-b575-3bfbcf5a3f5b).
  On Linux that step does nothing.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- These passed too, on the development machine: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py` and `dprint check` (Markdown formatting)
  on the documents that the plan changes.

Reused: the executor's check that the open-file code for Macs compiles. The rebase left that code unchanged.

Skipped:

- Everything on a Mac, because neither machine is one.
- A test with 256 real connections at once. As the report says, the number only sets the size of the counters.
- The app's screen tests and reference pictures, and the installer's tests. The plan changes nothing in them.
- On-demand CI. Landing does not require it.
