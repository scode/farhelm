# One slow host or command does not hold up others

## What this was about

The review queue held nine problems in which one slow, silent or oversized thing broke or blocked what was around it, or
in which Farhelm called something finished, refused or healthy without knowing that.

- **Actions stuck behind another action.** The desktop app sends most of your actions to Farhelm one at a time. While
  Farhelm waited for a slow host, up to 20 seconds, a new filter above the session list did nothing visible, and actions
  on other hosts waited too. A browser that hung while it opened a tunneled page held everything up without a limit, and
  after 30 seconds the app dropped its connection to Farhelm.
- **Connections and uploads that broke.** Starting a session in a new checkout with one to two megabytes of text in its
  options dropped the connection to that host, with every terminal open there. An upload that arrived in many short
  pieces could fail. A terminal opened over a slow connection that was busy with an upload was given up after 5 seconds,
  again and again.
- **Lists and messages that said something untrue.** A session you stopped stayed listed as running for up to 30
  seconds, and a closed tab stayed too. Deleting a sandbox or container that took longer than 20 seconds was shown as
  refused, although it carried on. When Farhelm threw away a refresh of a host's sessions, because something changed
  meanwhile, it still treated that host as freshly checked. Rarely, marking a session as read could then hide work you
  had not seen, and Suspend could skip its question about running sessions.

On 2026-12-24 you decided to fix all of them, each untrue message with the smallest correction that makes it true, and
to fall back to the slower way where a faster one fails. All nine are fixed, with the limits below.

## Things you should know

- **Filters now go ahead of everything else.** Checking, updating or uninstalling a host, listing and deleting leftover
  sandboxes and containers in Settings, and testing a Tensorlake key no longer make other actions wait in line either.
- **Launch, Clone, Restart and Replace stay unavailable, on every host, while any host is being checked, updated,
  uninstalled, added or removed**, with the reason shown, as before.
- **A slow host can still hold up some actions on other hosts**, for up to 20 seconds each. Launch and what the launcher
  reads from a host, Restart, Replace, renames, tabs, tunnels, adding or removing a host, the list's sort order and
  saving settings are still sent one at a time. So are small actions such as pinning, muting, Mark read and answering an
  agent's request. Moving those was not part of this plan. The entry in `TODO.md` is narrowed to the main ones that
  remain.
- **The 10 seconds for a hanging browser cover pages opened through a tunnel.** An agent's request to open an ordinary
  link still waits for the browser without a limit, but holds up only itself. Left out because the problem you decided
  to fix was about tunneled pages, which held up your other actions.
- **Update all asks four hosts at a time** and marks the others as updating while they wait. Always update saves your
  choice only after every host has given a first answer, so the automatic updates it turns on can't get ahead of the
  updates you asked for. If you quit before that, the choice isn't saved.
- **A stopped session first shows as ended with an unknown exit code.** The code and the "stopped by user" note follow
  when Farhelm next reads that host's sessions. After Stop and suspend, that can be when you resume the environment. A
  session shown as failed or unknown keeps that status until then.
- **A terminal whose host accepts it but then sends nothing is retried after 30 seconds, not 5.** That is the price of
  waiting longer on slow connections.
- **Three messages are worded anew**, after the plan's wording review, which the landing monitor ran and which is
  described at the end of this report:
  - when a browser hangs while it opens a tunneled page: "The default browser didn't open the link within 10 seconds.
    Timing out doesn't close the tunnel, and the page may still appear."
  - when something you start or send is too large for the connection to the host: "Farhelm didn't send this request
    because it's too large for the connection to the host". It has no final period on purpose, because some places add a
    sentence after it. In the launcher it follows "Not launched."
  - when removing a host takes longer than 20 seconds: "Removing this host didn't finish within 20 seconds. It's still
    in progress, and Hosts will show the result." An SSH host's row shows this alone. The same words can still appear in
    Settings, under Containers, when you delete a leftover container there, where they speak of a host although you
    deleted a container. That is an older problem and is already in the review queue
    (`leftover-container-delete-speaks-of-host`).
- **The app and hosts on different versions go on working together**: nothing changed in what the parts of Farhelm say
  to each other. The fix for uploads takes effect on a host once Farhelm there is updated.

## Open questions and possible follow-ups

None of these needs an answer now.

- **When four hosts stop answering partway through their check, the next hosts of an Update all can time out without
  having been checked.** This is easier to hit than before, because four hosts are now asked at once and not one after
  another. Farhelm goes on with such a check after its 20 seconds, and the app can't see that. The draft release note
  says to press Update all again. So the plan's aim that Update all still checks every host, however many there are,
  does not hold in this case. The rule about Update all now names it as an accepted gap (R-WG0C4), which the plan's
  wording did not have, so say so if you don't accept it. Left over because closing it needs a change to how Farhelm
  counts those checks, which the plan rules out.
- **An SSH host whose removal fails after the 20 seconds goes on saying that the removal is still in progress**, until
  the next action on it or a restart of the app. The reason for the failure is only in Farhelm's log. Left over because
  such a host has no "being deleted" state, so this needs more than other words. The landing monitor, which answered
  this plan's blocked question on your behalf, said to leave it and to name it here. The rule about the Remove question
  now names it as an accepted gap too (R-TRBNN).
- **A sandbox or container whose deletion fails after the 20 seconds can go back to looking normal, with the reason only
  in Farhelm's log.** Hosts shows it as being deleted until then, and the question has already closed, so you could
  think it is gone while it still exists. One that Farhelm already knew was being deleted, for example after an earlier
  failed deletion, does show the reason with Retry. This holds for a deletion in Hosts and for one together with a
  session. Left over because it is older than this plan and the rules accept it (R-0Z07M, R-AJ1SR); the plan only
  changes how a slow deletion is reported. It is in the review queue
  (`late-whole-environment-delete-failure-only-logged`).
- **Forgetting a container host that is gone can still be shown as failed while it goes on.** When you confirm Forget
  this host and it takes longer than 20 seconds, the question says "Couldn't forget this host", followed by words that
  it carries on. This is the same mistake that this plan corrects for deletions. Left over because the finding you
  decided on covers only deleting. I found no queued plan that covers it.
- **In rare cases a message about a failed launch has two periods in a row ("..").** This needs a new sandbox or
  container whose launch failed with words that already end in a period, and whose removal failed as well. It is older
  than this plan. Left over because the words come from several places, and changing what users read there is outside
  the three corrections from the wording review, which is described at the end.
- **A test about a user's own tmux inside a session can fail by chance.** It failed once while I tested this plan, as
  described under the checks. Left over because fixing a test of something else is outside this plan. `TODO.md` now has
  an entry with the likely fix.

## The PRs

- [#6441](https://github.com/scode/farhelm/pull/6441/changes): a request too large for the connection to a host is
  refused, and the connection stays.
- [#6442](https://github.com/scode/farhelm/pull/6442/changes): opening a tunneled page waits at most 10 seconds for the
  browser.
- [#6443](https://github.com/scode/farhelm/pull/6443/changes): a host whose refresh was thrown away no longer counts as
  freshly checked.
- [#6444](https://github.com/scode/farhelm/pull/6444/changes): a terminal's first data may take up to 30 seconds to
  arrive.
- [#6445](https://github.com/scode/farhelm/pull/6445/changes): an upload in many short pieces completes.
- [#6446](https://github.com/scode/farhelm/pull/6446/changes): deleting a sandbox or container that takes long is no
  longer shown as refused.
- [#6447](https://github.com/scode/farhelm/pull/6447/changes): a stopped session and an opened or closed tab are listed
  correctly before Farhelm answers.
- [#6448](https://github.com/scode/farhelm/pull/6448/changes): filters above the session list no longer wait for other
  actions.
- [#6449](https://github.com/scode/farhelm/pull/6449/changes): checking, updating and uninstalling a host, and the
  sandbox and container lists in Settings, no longer hold up other hosts.
- [#6521](https://github.com/scode/farhelm/pull/6521/changes): records a test that failed once while this was tested, in
  `FLAKES.md` and `TODO.md`. It changes nothing in Farhelm.

## Checks run, reused and skipped

Two agents worked on this plan. The first built and reviewed the nine PRs and then had to stop for the wording review. I
took over, moved the PRs onto the current main, about 120 commits later, and changed the three messages. The conflicts
were in bookkeeping files and in one list of rules, where both sides' entries stay. I read what had landed meanwhile and
found nothing that conflicts with this plan.

Run on the moved PRs with the new messages:

- Tests, on a rented machine (`cargo nextest run --locked -p <crate>... -E '<selection>'`, run
  `b8590a00-493d-4d2b-93c3-6eff7b6eb571`): 9518 of 9519 passed. The selection is all tests of the app, of the connection
  library and of the message formats, the changed parts of the helm and the supervisor with what depends on them, and
  the end-to-end tests of uploads, tabs, terminals, Stop and the life of a session. After this run only comments,
  documentation and rule texts changed.
- The rest of the tests of the helm and the supervisor and all other end-to-end tests, on the final code (run
  `578fa807-484d-4236-95e5-741f70c8bde2`): 2754 of 2754 passed. One of them skipped itself, a check of sessions under
  zsh, because that machine has no zsh.
- The one failure of the first run is a flake in a test that this plan doesn't touch. The test starts a user's own tmux
  in a session and checks its setup a few milliseconds before tmux has finished it. Farhelm isn't at fault. The test
  passed when I repeated it: 30 of 30 times alone (batch `c4fcf2a6-fabb-4780-80c4-8a4a827350f2`), 8 of 8 with its module
  (`88308956-88b8-4917-8c5c-f728246de390`) and 5 of 5 with the other end-to-end tests of the selection
  (`4036e194-2753-47f0-98ba-00b24d6ae0c8`). #6521 records it.
- Lints of the six changed crates (`cargo clippy --locked -p <crate>... --all-targets -- -D warnings`): no warnings in
  the code.
- Each of #6441 to #6448 builds on its own, tests included (`cargo check --locked -p <crate>... --tests` at each PR).
  #6449 is the state that the tests and lints above ran on.
- The formatter (`cargo fmt --all -- --check`), the test sleep check (`scripts/check-test-sleeps.py`), the changelog
  format check (`releasing/check-changelog.py format`) and the spec tree check (`scripts/spec-for check`): no errors.

Reused from the first agent's work on the older main (the nine PRs with the code as it stood at `69e2ae030ec7`):

- The fixes were switched off once, to see their new tests fail. All do, except one that only guards that a Stop still
  succeeds when it can't be recorded. The fixes and those tests did not change since, apart from the words of the three
  messages.

Skipped:

- The tests of the crates that this plan doesn't touch: nothing they cover changed.
- Trying it by hand with a slow host, a hanging browser or a slow connection. The tests simulate each of them.
- The comparison of rendered pictures of the app. No picture shows the changed texts.

## Review gate's outcome

- The code reviews (a fresh Opus reviewer at high effort for each PR, before the move) found no departure from the plan.
  Their findings were about edge cases, tests and comments. All were fixed but one, which suggested the color of a
  refusal for the words on an SSH host's row; the first agent declined it because a removal that carries on is no
  refusal. After the move, another fresh Opus reviewer at high effort read the change to the three messages. It found no
  bug, only comments with a wrong or outdated reason and a test missing from a rule's list. All are fixed.
- The spec-compliance review of each PR found only text to correct, and all of it is corrected.
- The spec-compliance review of the whole stack ran again after the move, in full. It covered everything and found
  nothing that needs you. Its one finding was that the rule about the Remove question didn't mention the late failure on
  an SSH host's row. I added that. A second review of only that and the other late corrections found nothing to fix.
  Afterwards I took two of its optional suggestions, which make the same rule clearer, and checked them myself.
- The work changes some rules beyond the plan's list. None of these changes needed your approval, by the reviewers'
  reading: the two accepted gaps that this plan adds (Update all, and the late removal of an SSH host), the summary of
  the rule about Update all (R-WG0C4), the reason given in a rule about refreshing a host's sessions (R-PA1T9), and the
  waiting times for a terminal's first data (R-5JX22, R-FCWQN, R-48NJ4), which the plan asked for outside its list.
- The landing monitor ran the wording review while it answered this plan's blocked question. It had three findings, one
  for each message quoted above, and I took all three. The first also removes a claim that could be untrue: the old
  message said that the tunnel is open, but it may have been closed during the 10 seconds. The third had a note on where
  the words stand: the blocked question said that an SSH host's row shows them after "Couldn't remove this host:". It
  doesn't. The row shows them alone, and a test checks that.
