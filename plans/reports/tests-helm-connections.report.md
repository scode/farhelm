## What this was about

Twelve findings in the review queue about tests of the app's connection to its helm and of the helm's connections to
hosts. In each, a protection could have broken without a test noticing. On 2026-12-24 you gave one answer for all 189
findings of this kind: repair the tests that have an obvious fix and guard real behavior, and drop the rest. This plan
covers twelve of those to repair, and all twelve are done. Farhelm itself does not change, and there is no release note.

A test now fails if one of these stops being true:

- **Sending files.** The app never follows a redirect while it sends a file, so it can't take another server's answer
  for its helm's. An uploaded file's name reaches the host as the user wrote it, also with an accented letter.
- **Exporting a configuration.** If the export can't be put in place, you get the error, what was there stays as it was,
  and no partial file with possible credentials is left in the folder.
- **The app against a real helm.** A configuration can be exported, inspected and imported again. The lists of SSH
  sign-in questions, finished SSH sign-ins and custom agents arrive readable. They are empty in this test, and other
  tests check their entries. If someone adds a list to the live updates, the test that compares them stops compiling
  until the list is named there.
- **SSH sign-in.** The app can read every field of a sign-in question and of a finished sign-in, and the finished one is
  filed under its own attempt.
- **Tunnels.** An agent's request to open a web page through a tunnel, already approved, is refused if the host has
  reconnected since. No tunnel appears and no browser opens.
- **Hosts left alone.** A host that was removed or set aside is not contacted again, and after Farhelm shuts down no
  host is. A stopped container is started automatically only once each time it stops, and one whose setup isn't finished
  is not started at all.
- **"Sign-in needed".** A leftover mark on a host that isn't waiting for sign-in goes away at the next connection
  attempt, without a press of Retry.
- **Phone alerts.** A session that needed you only for an instant sends none.
- **Creating a session from an agent** gets the long wait that allows a sandbox to be built.
- **The app's own terminal tests** run against a stand-in for the terminal connection, which now reports the end of old
  output once per attachment, as the real one does.

One finding was about a rule. It said that a host's state and its connection are always read together, and named a test
as its whole protection. That test can't see every way to break it. The rule now says which part rests on review, as the
triage outcome asked.

## Things you should know

- **Each repaired test was seen to fail.** I took away the protection it guards, watched the test fail, and restored the
  code. No repaired test found a fault in Farhelm itself.
- **The test of the state and connection pair still can't catch every fault,** and the rule now says so. The triage
  outcome that followed from your answer asks for that, instead of a test that would catch the fault only sometimes.
- **The configuration test covers one launch template,** exported and imported without credentials, on a helm without
  other hosts. Bundles with credentials and hosts are covered only by the tests on each side alone, as planned.
- **Two rule files gained a reference the plan did not list.** The rule that answers to SSH sign-in questions are never
  logged (`R-9AFPY`) already covered the app's connection to its helm, but the rule files for the two ends of that
  connection didn't list it. Now they do, so whoever changes that code is shown the rule. The rule itself is unchanged.
- **The finished sign-in is checked without a real one.** The test helm can't finish an SSH sign-in, so the test gives a
  made-up result to the code that prepares the list for the app. The plan chose this over building a sign-in service for
  the test.
- **Following a redirect would do something else than the plan said.** The plan feared that the file and the sign-in
  secret would go to the other server. From reading the network libraries, neither would. The app would take that
  server's answer for its helm's, and could report an upload as done that never was. The test's description says that.
- **Tests that a host is not contacted, or a container not started, used to check too early.** They now wait long enough
  for a wrong attempt to happen. That includes the test for a container whose setup isn't finished, which the plan
  covered only in general terms.

## Open questions and possible follow-ups

Nothing here blocks approval, and all twelve findings are settled.

- **No rule says that the app follows no redirects when it sends files.** The code does this, and now a test guards it.
  Farhelm's other clients that handle secrets have such a rule. I left it out because a new rule about which servers the
  app trusts needs your approval, and the plan did not ask for one.
- **The rule about "Sign-in needed" names the test for a leftover mark, but doesn't say that such a mark is cleared**
  (`R-MX1T3`). The code does it. I left the rule alone: the gap is older than this work, and none of these PRs touches
  its file.

## The PRs

- [#6553](https://github.com/scode/farhelm/pull/6553/changes): redirects, and exports that can't be put in place.
- [#6554](https://github.com/scode/farhelm/pull/6554/changes): the stand-in for the terminal connection.
- [#6555](https://github.com/scode/farhelm/pull/6555/changes): the app against a real helm.
- [#6556](https://github.com/scode/farhelm/pull/6556/changes): hosts and containers left alone, the sign-in mark, and
  the rule about a host's state and connection.
- [#6557](https://github.com/scode/farhelm/pull/6557/changes): a tunnel request after the host reconnected.
- [#6558](https://github.com/scode/farhelm/pull/6558/changes): SSH sign-in in the live updates.
- [#6559](https://github.com/scode/farhelm/pull/6559/changes): an uploaded file's name.
- [#6560](https://github.com/scode/farhelm/pull/6560/changes): the phone alert test.
- [#6561](https://github.com/scode/farhelm/pull/6561/changes): the wait for an ordinary create.

## Checks run, reused and skipped

Run, and passed:

- All tests of the app's client, the shared types, the desktop app and its terminal grid, and the helm's tests of host
  connections, tunnels, the app's connection, uploads and phone alerts: 6,843 passed,
  `cargo nextest run -p farhelm-helm-client -p farhelm-proto -p farhelm-helm -p farhelm-gui -p farhelm-grid-model` with
  a filter for the helm (recorder run `55a61a1f-2967-47a0-9d89-bc4cb39f71eb`). Afterwards only comments, links in the
  triage archive and the two rule references changed, so I did not repeat it.
- `cargo clippy -p farhelm-helm-client -p farhelm-helm -p farhelm-proto --all-targets -- -D warnings`.
- `cargo check --tests` on those three packages for every PR by itself. The last PR is the finished stack.
- `cargo fmt --all --check`, `scripts/check-test-sleeps.py`, `scripts/spec-for check`, `scripts/check-agents-md.py` and
  the changelog check, on the final code.

Failed on purpose, with the protections taken away (recorder runs `a60c4beb-1df1-48d5-bd19-8ef950f4b41c` and
`6fc337e0-2fdf-40c5-ab33-ff2abd9af420`): every repaired test, at the check meant to catch the fault, with one exception.
The phone alert test noticed it one check later, because the alert is sent in the background. The old version of that
test passed with the same fault (`a9978139-9eb4-444b-9d50-50751d5b8b56`). After these runs only comments in the tests
changed.

Three of these tests failed their check and then ran into the five-minute time limit instead of ending. The two against
a real helm hung only because of another fault I had put in at the same time. Without it, they fail the same check and
end at once. The upload test does the same whenever its check of the name fails, because its pretend host is then gone
and the request keeps waiting. It did that before this work too. I left it, because it only delays the report of a real
failure.

Skipped:

- The comparison of the app's pictures, because nothing it draws changed.
- The other test suites and the installer, because no code outside tests changed.
- The review of on-screen wording, because no text in the app changed.

## The review gate's outcome

- **Code review** (a fresh Opus reviewer at high effort for each PR): no blocking finding, and everything it raised is
  fixed. The ones that mattered:
  - The phone alert test looked for the alert before the moment it would be sent. It now looks after that.
  - The test that compares the live updates accepted a list that had arrived unreadable. It no longer does.
- **Spec-compliance review:** the PRs that edit a rule file and the whole stack were reviewed. The review of the whole
  stack asked for the two references named above and for one comment to cite a rule instead of repeating it. Both are
  fixed, and a second review of just those changes was clean. The three planned rule edits are as the plan approved
  them.
