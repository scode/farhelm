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
