# Report: removed credentials stay removed

## What this was about

When you remove a GitHub token from a host, or stop using an API endpoint token there, it should be gone from that host.
In rare cases it stayed behind, and new sessions could still get it, or a copy of it sat in Farhelm's folder on the
host. Farhelm showed nothing wrong. Reviews had found five ways this could happen, and at triage on 2026-12-24 you
decided to close all of them:

- **Failed GitHub setup.** On a sandbox or container, the token file arrived but the `gh` setup after it failed.
  Choosing None afterwards left the token there, because Farhelm still thought no token had been delivered.
- **Lost reply.** On a sandbox or container, the file was written but the connection dropped before Farhelm heard so. If
  you then went back to the earlier choice, None included, Farhelm thought the host already matched it and sent nothing.
- **Write cut off halfway.** Farhelm writes a credential through a temporary copy. An interrupted write left that copy,
  and removing the credential later deleted only the file itself.
- **Restart right after a take-over.** Taking a host over from another Farhelm has to replace or remove the credentials
  that one left there. Farhelm remembered that only in memory, so quitting or crashing at that moment lost it.
- **Crash after a repeated removal.** On an ordinary SSH host, a removal that found the file already gone reported
  success without making the removal durable, so a crash of that machine could bring the file back.

On the planning page you also adopted a one-time check: after the update, Farhelm checks each sandbox and container once
and removes credentials that were already left behind.

All five gaps are closed for new deliveries and removals, and the one-time check is in. Old copies on ordinary SSH hosts
are the exception described below.

## Things you should know

- **None of this has run against a real sandbox, container or SSH host.** The tests use real files and stand-ins for the
  connection. The full suites were skipped because they would mostly repeat that, so the one-time check first meets a
  real sandbox after you update.
- **The one-time check happens at each sandbox's or container's next connection.** It writes or removes both credential
  files to match the current choices. It never starts or resumes a sandbox, so a suspended one is checked when you next
  use it.
- **On ordinary SSH hosts, a copy left by an earlier release can stay after this update.** It goes with the next
  delivery or removal of that credential. If you had already removed the credential there, nothing more is sent, so the
  copy stays until you choose one again and Farhelm delivers or removes it. The check you adopted covers sandboxes and
  containers only, so this was out of scope. Revoking such a token where it was issued makes a leftover copy useless.
- **`gh`'s Git setup runs once more on sandboxes and containers where a GitHub token is chosen.** That replaces a
  github.com credential helper you set there by hand since. It can also happen after an interrupted delivery. The plan
  accepted this, because avoiding it would need extra bookkeeping.
- **A take-over is not attempted when Farhelm cannot save the note that cleanup is due.** Going ahead would bring the
  gap back. Your confirmation is kept, and the next attempt, such as Retry, uses it.
- **If you edit a host after confirming a take-over but before it was sent, you may have to confirm again.** Nothing was
  sent to the host in that case, so it was left as it is.
- **Two things came out of the reviews, not the plan.** After a first connection's lost reply, setup could overwrite the
  file that gives new sessions their API credentials and drop the Codex ones; that is fixed in #6149. And the cleanup
  command for sandboxes and containers reported success when it could not look for copies at all; it now counts as
  failed.
- **One host notice is gone.** "Couldn’t finish removing previous credentials. Farhelm will try again on reconnect."
  described the in-memory retry this work replaces. If a delivery after a take-over fails now, a sandbox, container or
  SSH host shows the ordinary delivery warning. For this machine's own host, where Farhelm only removes files, a failure
  is only logged, as before. Either way the next connection tries again.
- **When you remove a credential and a leftover copy cannot be removed, you see the same warning as for the file
  itself.** On ordinary SSH hosts, the log there says that it was a copy. When a credential is written to a sandbox or
  container instead, a failed cleanup of old copies is only logged, and the next write or removal of that credential
  tries again.
- **A Farhelm on an SSH host that has not been updated does not remove the copies.** It still removes the credential
  file itself. Copies go with the next delivery or removal of that credential after the host is updated.
- **Setup after a take-over that did not go through could briefly leave a sandbox or container without its Codex API
  credentials.** Codex sessions started there before the next connection would lack them; that connection restores them.
  Two reviewers noticed this from reading the code and nobody reproduced it. It was left because it repairs itself, and
  avoiding it would mean changing how the plan records that cleanup is due.
- **One extra review item left the queue.** An earlier review had noted that the shared description of the credential
  files did not list the code that installs them on sandboxes and containers. The copies pull request adds it, so its
  queue entry is gone too.

## Open questions and possible follow-ups

- **The message for a take-over that was not attempted could say more.** If Farhelm cannot save the cleanup note, the
  host shows a general "could not read or record the host's credential delivery state". It does not say that the
  take-over was not attempted or that Retry uses the same confirmation. Left over because new in-app wording needs the
  wording review, whose tool is signed out on the machine this ran on, and the behavior itself is safe.

## The pull requests

- #6136: a repeated removal on an ordinary SSH host is made durable before it reports success.
- #6137: a GitHub token is removed even after its `gh` setup failed.
- #6149: credentials are sent again when a delivery's reply was lost.
- #6158: removals also delete leftover temporary copies, and the one-time check after the update.
- #6159: cleanup after a take-over is recorded before the take-over, so a restart cannot lose it.

## Checks

Run for this work, on this Linux machine:

- #6136: the supervisor's credential file tests, 18 passed (run `fc8fd3e7-0c2d-45a4-8691-1f33025f910e`,
  `cargo nextest run -p farhelm-supervisor --lib`, `service::credential_files::`).
- #6137: the credential delivery tests, 72 passed (run `a29b1efb-3d58-4fac-abcf-b1873a9aa580`,
  `cargo nextest run -p farhelm-helm --lib`, `provisioning::credential_delivery::`).
- #6149 and #6158: the shared file, credential file, delivery and database upgrade tests of the common, supervisor and
  helm crates, 260 passed and 1 failed (run `a200242d-7162-48f9-bff6-5c101975b05c`). The failure was in the new test of
  the one-time check: its helper expected a file that test does not create. Fixed, and it passed in the next run.
- #6158 and #6159: the delivery, database upgrade, leftover copy, take-over, connection and credential file tests of the
  helm and supervisor crates, 375 passed and 1 failed (run `b7bb1252-63c5-4aa6-92c8-f1db9da5de16`). The failing test
  still expected a message this work had first added and then dropped; the behavior was right. Corrected, and rerun with
  the other credential file tests: 21 passed (run `a195f7c2-b120-4ddc-9f78-76de273c1a9b`).
- The cleanup command for sandboxes and containers was also run directly in a shell. It reported failure with a missing
  `grep`, an interrupted `grep`, a folder it cannot list and a folder it cannot delete from, and success in the ordinary
  case and when there was no folder. This was a manual check, so it has no run id.
- Formatting of the changed files, the changelog format, the check for unexplained delays in tests, and the rule
  consistency check all pass.

Reused: the shared file tests from the third run, since that code did not change afterwards. After the final rerun
started, only ledger entries changed, which no test reads.

Skipped:

- Tests against a real sandbox, container or SSH host. The changed steps are covered with real files and stand-ins for
  the connection, and the full suites would mostly repeat that.
- The window's own tests, the installer and the website: nothing there changed.

## Review outcome

- **Code review**, one per pull request by a separate Opus agent at high effort: no open findings. The larger ones were
  an old test that still expected the earlier behavior (#6149) and the cleanup command reporting success when it could
  not look for copies (#6158). The later rewording of two failure messages and its test were not reviewed again by that
  agent; the rule review below covered the code change.
- **Rule compliance review**: each pull request was reviewed, and then the whole stack by three reviewers. Two found
  nothing to fix. The third found three things, all in #6158: the outdated test message above, a history entry in the
  wrong file, and the extra queue item. They were corrected locally, and nothing in them needed another review. No rule
  change went beyond what you decided, apart from small wording additions that match the code.
- **Wording review**: not run. The work removes one host notice and adds no new wording: two failures that first had new
  messages now use messages Farhelm already had. The review tool is signed out on this machine, which is also why the
  clearer take-over message is left as a follow-up.

### Landing

#### What else landed

This plan landed last in its round, right after `drop-settled-findings` (#6162), which only takes settled findings out
of the review queue, and `warn-sessions-end-at-logout` (#6138, #6155), which warns when a Linux host may end your
sessions at logout. That one changes the same setup code, but not the parts that write or remove credentials.

Main had gained more since this plan was built: Farhelm's questions no longer take held keys and double-clicks as
answers (#6120 to #6129), long chats draw only the rows near the view (#6118, #6119, #6130 and #6134), pasted text loses
hidden control characters (#6141), a settings flag is refused among Claude's custom permission flags (#6142), proxy
passwords stay hidden in container errors (#6143), approval cards show or announce everything you allow (#6150 to
#6153), and questions name what you would lose (#6144, #6145, #6146 and #6148). The rest were records: of decisions and
the council's opinions (#6132, #6135 and #6167), and of 15 newly queued plans and six new findings (#6161). The
reviewers read all of this together with the plan and found no place where one change upsets another. The rebase met
conflicts only in the lists of findings and decisions, where I kept both sides.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no bug that has to be fixed and nothing that needs a decision from you.

They asked for one correction, in the list of review decisions. The report mentions one extra review item that this plan
settles: a description that didn't list the code that installs credential files on sandboxes and containers. While the
plan was being built, you decided that it should be corrected. The plan does that, but the list of decisions still
showed it as waiting. It is now in the archive, marked as done (#6158).

Another reviewer then checked this by reading and found it correct.

#### What changed in the report

- The report's test results are from before the rebase. The results below are from after it.
- The report says that none of this has run against a real container. A run at landing now covers part of that: Farhelm
  set up a real container, delivered an API credential to it, paused and resumed it, and deleted it, and all of that
  still works. It didn't try the cases that this plan fixes.
- The report says that a Farhelm on an SSH host that has not been updated removes the credential file but not the
  copies. That can only happen with a development build. An SSH host on a published version gets no credential changes
  at all until it is updated.
- The report says that your confirmation of a take-over is kept when the take-over isn't attempted. That is true until
  Farhelm restarts; then it asks again, as before this plan.

#### Leftovers

From the landing's reviewers. I left all three alone:

- **If you stop using API credentials on a sandbox or container and a leftover copy of them can't be deleted, a change
  to the GitHub token there has to wait too.** A GitHub token that you removed then stays on that host until the copy
  can be deleted. Farhelm shows its usual warning and tries again at each connection. Before this plan, such a copy held
  nothing up, because nothing looked for it. I left it because it needs a file that Farhelm can't delete in its own
  folder, which is very unlikely, the warning shows it, and Farhelm already stopped at the first failed step before this
  plan.
- **A write that Farhelm gave up on can still finish on the host after a later removal,** on a sandbox or container, and
  leave the credential there. That was so before the plan, the written rules accept it, and the plan left it out.
- **Two cases have less test coverage than before.** One is a take-over that gives up by itself while it waits for
  another delivery to finish. The other is a delivery after a take-over where one of the two files fails, on an ordinary
  SSH host. The old tests went away with the retry that this plan removes. For the first case, a test still covers
  interrupting the wait with Retry, but not the wait running out by itself. The second uses code that a test for
  sandboxes and containers still covers. I left both because the reviewers found no bug there and asked for no new
  tests.

The executor's points still stand, with the reasons in the report. The ones to know about: a copy left by an earlier
release can stay on an ordinary SSH host; setup after a failed take-over can briefly leave a sandbox or container
without its Codex API credentials; and the message for a take-over that wasn't attempted could say more. For the last
one the report says that the wording review couldn't run on the executor's machine. It does run on mine, but new wording
is more than a landing fix, so I left it for a follow-up.

#### Checks

Checks run now, on the three plans of this round together. What lands is the content of commit ada01d46. Merging gives
the commits new ids on main, which has meanwhile gained planning documents and a change to seven entries in the list of
review decisions (#6174). The tests ran on two earlier commits. Commit bea98222 has all three plans without the
landing's fixes. Commit 07aa4ed1 adds them, except for the last finding that left the review queue, so it differs from
ada01d46 only in the lists of findings and decisions.

On the test worker (Linux on arm64):

- All unit tests of the helm, `cargo nextest run --locked -p farhelm-helm --lib`, on commit 07aa4ed1; 2393 passed, and
  the 2 others are ignored by design (run df01325a-87b3-4c7b-8e27-eb9fe9ec5041). Three of the 2393 (two host setups and
  the end of a running session's process during an uninstall) skipped themselves, because the program they need wasn't
  where they look for it.
- `cargo clippy --locked --workspace --all-targets -- -D warnings`, on commit 07aa4ed1, and
  `cargo clippy --locked -p farhelm --bins -- -D warnings`, on commit bea98222; both passed.
- These ran on commit bea98222. They still count, because the landing's only change to the code is how long one step of
  a host's setup may take:
  - the unit tests of the helm, the supervisor, the `farhelm` command and the code they share,
    `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm --lib --bins`;
    5336 passed, with the same three skipping themselves, and the 15 others are ignored by design (run
    6736a24b-8f89-4c03-9b2b-16191e5bb50a);
  - the unit tests of the desktop app and of the terminal's data model,
    `cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib`; 5381 passed, and the 19 others are ignored
    by design (run dc4077a0-d5e9-4186-9755-3cc2e9ba1540);
  - 192 end-to-end tests of listings, agents' requests, new sessions, uploads, chat sessions, starting and stopping,
    duplicate hosts and old container sessions,
    `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(agent_listing_real_stack|agent_relay|host_creates|direct_agents|direct_viewer|session_lifecycle|structured_launches|merged_hosts|containerized_sessions)::/)'`;
    all passed. One of them skipped the part that needs zsh (run 9160c6be-f941-46c6-a0a4-f7b534ee9ffd);
  - the test with a real container, `cargo nextest run -p farhelm --test e2e -E 'test(/^podman_environments::/)'`;
    passed (run 57a03b19-bc38-41c4-9d6c-814a6f9f6646). It sets one up, delivers an API credential, uses it, pauses and
    resumes it, and deletes it;
  - the tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
    e53ae7c4-2e1a-450a-9e58-13733ab24b55).

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on commit bea98222; all matched (run
  1cf222d1-6e53-40bb-bbc6-6eaeb9e44fd6). They still count, because the landing's fixes change nothing on screen.
- `python3 -B scripts/test-gui-agent.py`, which tests a development tool that no plan here changes, passed on commit
  07aa4ed1 and then failed once on commit ada01d46, when the machine was very busy. I didn't keep that run's output, so
  I can't say which of its tests failed. It then passed six times in a row on the same commit (the last run is
  bdaffdcf-f05b-4c4e-b9f1-35d0e16617ad).
- These passed on commit ada01d46: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check` and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) passed on the plans' documents, except the archive of triage decisions, which
  fails on main too.

Skipped:

- A real setup of an ordinary host, although `warn-sessions-end-at-logout` changes one step of it. The two tests that do
  one skipped themselves on the test worker, because the built program wasn't where they look for it. They would not
  have tried the changed step, which they replace with a stand-in. Unit tests cover that step with a stand-in for the
  system's own tool.
- Turning the setting on that keeps sessions running after logout, on a real account, and watching sessions end without
  it. That would change a machine's login settings.
- A real Tensorlake sandbox, because it costs money.
- A take-over of a real SSH host. No test does that, and unit tests with a stand-in for the connection cover the changed
  steps.
- The real app, driven from outside. The new warning is covered by unit tests and reference pictures.
- The rest of the end-to-end tests. The plans don't change what they cover.
- Anything on a Mac, because none was available.
- On-demand CI. Landing does not require it.
