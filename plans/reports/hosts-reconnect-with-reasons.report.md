# Lost connections come back, and refusals keep their reason

## What this was about

The review queue held ten findings about connections that drop and come back:

- **Another Farhelm's host was updated by itself.** A host can run a version that this Farhelm can't talk to. Farhelm
  then updated it automatically, even when another Farhelm managed the host. That one was locked out until it was
  updated too.
- **The reconnect card gave no reason.** When a host refused to open a session's terminal, the card said only that it
  would reconnect once the connection is back.
- **Every short drop became a long one.** After an agent in the Farhelm interface had lost its connection a few times,
  each later drop showed it as unknown for up to ten seconds, and messages were refused, even when it had been fine for
  hours in between.
- **A long error line was dropped.** When such an agent failed with one very long error line, the error showed an older
  line or no reason.
- **An upload failed during Restart.** A file dropped on a session's terminal tab while its agent was being restarted
  was refused with "no such session".
- **A paste could run line by line.** Right after a supervisor restart, a terminal took your typing before Farhelm knew
  how the program wanted a paste.
- **A terminal could stay without new text.** When output was lost because there was too much of it, and the loss cut a
  control sequence in half, the text after it stayed invisible.
- **The wrong side was told to upgrade.** An older supervisor that found a newer database said that the database needed
  upgrading.
- **A background session came back late.** Opening a session that was reconnecting in the background could take up to 30
  seconds to show it, although its host was back.
- **An agent's command hung on a dead connection.** When the computer running Farhelm lost its connection to a remote
  SSH host and Farhelm was closed later, a `farhelm agent` command on that host could hang for up to about 40 minutes.

On 2026-12-24 you decided to fix all ten. You also approved the rule texts that needed your approval, that your own
**Update** keeps working on a host that another Farhelm manages, and that hosts already in use keep updating by
themselves when this release first starts.

All ten are fixed as you decided. The finding about the reconnect card stays in the queue in a shorter form, for
problems that later reviews added to it (see the open questions).

## Things you should know

- **Farhelm now remembers who manages each host.** Farhelm updates a host on an incompatible version by itself only if
  it has connected to that host with the current settings, knows of no other Farhelm that has taken it over since, and
  doesn't see a different installation answering there. The record survives a restart. Changing a host's address,
  importing it or accepting a different installation there clears it. A host whose record was cleared, or that you just
  added, then waits for your click on **Update** if it runs an incompatible version.
- **Your own Update still works on a host that another Farhelm manages if the host runs an older, incompatible
  version**, Update all included. As before, the other Farhelm then can't connect until it runs a matching version too.
  On a compatible version, Update stays refused while Hosts shows **Take over**. Hosts and the button's hover now name
  the other Farhelm by its four-character tag.
- **Two gaps remain around existing hosts, both accepted at planning.** A host that another Farhelm took over before
  this release can still be updated by itself once, because nothing on this computer says so. And an SSH host that this
  Farhelm last reached before v0.47.0 may wait for one click on **Update**, because older versions left no sign of such
  a connection.
- **Hosts report another owner across versions only once they run this release.** Until then, Farhelm goes by what it
  remembers from its own connections.
- **SSH connections now end after about two minutes without a sign of life.** A `farhelm agent` command that goes to a
  dead connection now waits for at most about that long instead of up to 40 minutes, but it still isn't refused at once.
  Hosts with outbound tunnels already had this limit. It also applies when the computer running Farhelm sleeps for
  longer than that: an agent's request still waiting for your approval ends then. A request that would have changed
  something, such as creating a session, reports that its outcome is unknown.
- **A host older than 0.36.0 doesn't know that limit.** Farhelm doesn't stay connected to such a host anyway, and still
  shows that it needs an update.
- **A terminal waits up to three seconds after a supervisor restart** before it takes keys and pastes, and only while it
  is catching up. The wait is that short because the app gives an attempt up after five seconds without an answer. A
  terminal that needs longer opens anyway, and a paste can then still go in line by line.
- **After lost output, some stray characters can show.** If the lost part ends inside a control sequence, the rest of
  that sequence appears as text. Before, the text after it could be missing instead.
- **An agent in the Farhelm interface that is kept in the background still takes up to 30 seconds to reconnect while it
  stays hidden.** Farhelm keeps one connected there when a message to it is still on its way, for example, and that
  message waits as long. Only opening the session is faster. That is the fix you decided on. The finding also described
  a fuller one that watches the hosts of hidden sessions, so that the message goes out without opening the session. I
  didn't build it, because your decision didn't ask for it. It needs a second watcher over hidden sessions, so I
  recommend it only if the 30 seconds bother you.
- **The reconnect card shows only the last attempt's reason**, since an older one could be untrue by then.
- **The advice for a host on an older, incompatible version is shorter.** It used to say that you can update that host
  "or this helm". Updating the helm can't help there, so only the host is named now.
- None of this is proposed as a highlight of the release notes. The PRs have the usual draft changelog entries.

## Open questions and possible follow-ups

None of these needs an answer now.

- **The reconnect card still has two gaps.** Both were added to the finding after you triaged it, so your decision
  doesn't cover them. The shortened finding is in the queue (`reconnect-card-hides-host-refusal-reason.md`).
  - _Typing can be lost without a word._ When a terminal that was already open is cut off, the host can say that some of
    what you just typed may be lost. The app receives that text but doesn't show it. Showing it is a small change in the
    app. The alternative is to leave it, and a line you typed can then be missing without a hint. I recommend triaging
    this part first.
  - _The card can promise a reconnect that never comes._ Some reasons don't pass by themselves, for example when the
    program holding the terminal speaks a version that the host's Farhelm can't. The card now gives the reason, but
    still says that it will reconnect automatically, and doesn't say what would help. One option is to leave it, since
    the reason is there to read. The other is different words for lasting reasons, which changes a rule and the messages
    between Farhelm and its hosts. I recommend deciding this after the first part.
- **One kind of long error line is still left out**: one of more than 4 KiB that starts with at least 512 blank
  characters. It was so before. Left over because no agent is known to print one. Showing it would mean looking further
  into such a line for its first visible text. I recommend leaving it.

## The PRs

Each builds on the one before.

1. [#6404](https://github.com/scode/farhelm/pull/6404/changes): an agent in the Farhelm interface reconnects quickly
   again after a connection that held, and the start of a very long error line is kept.
2. [#6405](https://github.com/scode/farhelm/pull/6405/changes): a file dropped on a session's terminal tab during
   Restart is uploaded.
3. [#6406](https://github.com/scode/farhelm/pull/6406/changes): an older supervisor says that the database is from a
   newer version.
4. [#6407](https://github.com/scode/farhelm/pull/6407/changes): text after lost terminal output shows again.
5. [#6408](https://github.com/scode/farhelm/pull/6408/changes): after a supervisor restart, a terminal catches up before
   it takes typing.
6. [#6409](https://github.com/scode/farhelm/pull/6409/changes): the reconnect card gives the last attempt's reason.
7. [#6410](https://github.com/scode/farhelm/pull/6410/changes): opening a session that was reconnecting in the
   background reconnects it at once.
8. [#6411](https://github.com/scode/farhelm/pull/6411/changes): every SSH connection ends after two minutes without a
   sign of life.
9. [#6412](https://github.com/scode/farhelm/pull/6412/changes): hosts that another Farhelm manages are left out of
   automatic updates, and Hosts names the other Farhelm.

## Checks run, reused and skipped

The tests and the linter ran on a rented Linux machine, the tests through the repository's recorder.

- **The final code, everything around terminals, sessions, hosts and connections:** 5,024 of 5,024 tests passed, and the
  linter was clean for these parts (`5200ebc9-c203-4db0-9313-b6c1436eea0c`; `cargo nextest run` with a filter over
  `farhelm-proto`, `farhelm-supervisor`, `farhelm-helm-client`, `farhelm-helm`, `farhelm-gui`, `farhelm` and
  `farhelm-desktop`; `cargo clippy --all-targets -- -D warnings` for the same).
- **The final code, the rest of what PRs 1 to 4 touch:** 1,040 of 1,040 tests passed about agents in the Farhelm
  interface, uploads, the supervisor's database and the terminal emulator, and the linter was clean for the supervisor
  and the emulator (`6e703c8e-67b3-4a6d-be71-cb1ee909e5b6`; `farhelm-supervisor` and `farhelm-terminal-emulator`).
- **The desktop app from end to end, on the final code:** 48 of 49 steps passed. One was skipped, as expected on Linux:
  pasting a large text, because the test's display server doesn't let the app own the clipboard
  (`4ab208ce-2e19-4e61-b32c-2cce69d5eb98`; `scripts/gui-e2e-smoke.py`). The run opens sessions, types into them, reopens
  a terminal and works with hosts. It covers none of the cases this plan changed; the tests above do.
- **The repository's own checks, locally:** rules, instructions, fixed waits in tests, changelog entries and formatting
  pass.

No earlier result was reused.

These earlier runs failed. In every case a test was wrong, not the app's code, and all are fixed:

- 2 of 2,435 (`8bb727e0-86ba-4293-8db4-88c8ed539fc3`): new tests of the reconnect card.
- Two runs in which no test ran, because new tests didn't compile (`406b6e2c-8326-45b5-932b-1df6d94bb04c`,
  `8246900c-cc3a-45f2-81fa-67ff60b76f29`).
- 10 of 5,023 (`695d68c8-d26c-4063-a517-56e398ed3a94`): older tests that expected the behavior from before PRs 8 and 9.
- 1 of 5,024 (`b29fbe4b-0c08-4d8a-9f64-4b6c52b333c0`): an older test that read a host's entry just before the new record
  of who manages it was written. I went through the tests that make the same comparison and fixed one more that could
  have failed that way.

Skipped:

- The rest of the test suite. The two selections above cover the areas these PRs change; the other tests cover code that
  they don't touch.
- Trying it against real hosts that run older releases, or with two computers that take a host from each other. That
  needs several machines with different releases of Farhelm, which this run didn't set up. The tests use simulated hosts
  that speak another version, report another owner or answer with another identity.
- Losing a real network connection for two minutes. The mechanism isn't new, so I didn't set up a machine whose network
  can be cut: that a silent connection ends was already tested for hosts with tunnels. The new tests check that the
  limit is passed on every SSH connection and what happens when a host refuses it.
- The installer and Mac tests, because the plan doesn't change the installer or anything specific to the Mac.
- The screenshot comparison, because no recorded scene shows the reconnect card with a reason or a host that another
  Farhelm manages.

## Review gate's outcome

- **Code review:** one fresh reviewer per PR, 24 findings in all, all fixed. One was serious: PR 9's change to automatic
  updates left four existing tests without a host that had connected before, so they could not pass. The rest were
  small, apart from one medium finding each in PRs 8 and 9.
- **Rules review of each PR:** done for every PR except PR 2, which changes no rule. The findings were wording and
  missing cross-references in the rules, and all are fixed. None needed your decision.
- **Rules review of the whole stack:** what you approved and what was built agree. It asked for two text fixes: a
  promise about later versions of the messages between Farhelm and its hosts left out one case, and one list of rules
  was missing an entry. Both are fixed, and a second review of these fixes was clean. Two of the 13 rules you approved
  ended up with different wording:
  - The security rule on updates (R-0AYHN) says that another owner is named "where Farhelm explains the version
    difference" instead of "in Hosts", because the same text also shows elsewhere.
  - The rule on the second connection attempt to a host older than 0.36.0 (R-6E396) now also says that this attempt
    never claims the host or takes it over.
- **One exception that the plan didn't have**, in the new rule on who manages a host (R-F3K7T): when an Update only
  fills in a program or state folder that the host's entry had left out, and the host answers, Farhelm still remembers
  that it manages the host. Otherwise one failed first update would have ended that host's automatic updates. The other
  differences from the plan's rule texts only make them more exact.
- **Review of the wording users see:** two findings. I took the first: the hover of **Update** now says "After the
  update, that Farhelm can only connect if it also runs protocol …". The second was about the text that explains a
  version difference. I took the part that was wrong (it told you that updating this helm would also help with an older
  host) and left the style of its older sentences alone, because this plan doesn't otherwise touch them. After these two
  text changes I reran the tests but not the code or rules reviews, because no rule changed.
