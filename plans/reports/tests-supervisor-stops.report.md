## What this was about

Twelve findings in the review queue about tests of what a Farhelm host does when you stop or delete a session, when its
supervisor (the program that runs your sessions) starts, when you upload a file, and when it reads an agent's report
about its conversation. Eleven said that a test could miss the very mistake it is named after. One said that a test was
missing. On 2026-12-24 you decided to repair the tests that have an obvious fix and guard real behavior.

All twelve are settled. **Nothing changes in how Farhelm behaves.** None of the repaired tests found a fault.

A test now fails if:

- **Uploads:** Farhelm accepts more of a file than was announced, or Delete doesn't wait until the session's uploads
  have stopped.
- **Failed Delete:** a Delete that fails halfway gives up the session's retry key, the ID that lets a repeated create
  find the same session.
- **Refused archive:** Delete removes Claude's trust in a folder that Farhelm couldn't archive and left in place.
- **Reused process number:** Stop or Delete kills another program that now has the process number of a dead terminal.
- **Supervisor start:** a start ends a launch that is still in progress, for a session in its database.
- **Mac app:** a new session gets the path of one Farhelm version instead of the path that survives updates.
- **Reading a program's command line:** Farhelm gets it wrong, or on Linux accepts one that is too long or cut off.
- **Agent reports:** Farhelm reads a report over the size limit, or a field of the report file is renamed without a new
  format version.
- **Resizing:** Farhelm sends the scrollback again at every step of a window drag instead of once at the end.
- **Mouse:** the state built for the app names the wrong mouse mode, or always "off". This is the test that was missing.

Two parts needed no work, because `main` already had it:

- **Attachments of a session Farhelm no longer knows.** The finding was about a test that claimed Farhelm deletes such a
  folder. You decided against deleting it: a start keeps it and logs it. An earlier plan changed the behavior and
  settled the finding (#6181).
- **Uploads that are still being saved** count against the limit of eight. An earlier plan repaired that test (#6474). I
  checked that it fails when a slot is freed too early.

## Things you should know

- **I put each mistake in on purpose, watched the test fail, and restored the code**, also for the upload test repaired
  earlier. After my first repair, three tests could still miss a mistake: the window drag, the wait of Delete for
  uploads, and command lines that are too long on Linux. The code reviews found that. I fixed all three and repeated the
  check.
- **One small edit outside the tests:** reading a program's command line on Linux is split into two functions, so that a
  test can give it exact bytes. The result is the same.
- **I corrected a comment that was wrong before this plan.** Next to Delete's last step it said that a retry with a
  deleted session's key is refused. In fact it creates a new session, as the rules say.
- **The mouse test covers the state that Farhelm builds, not its journey to the app.** See the first point under the
  follow-ups.

## Open questions and possible follow-ups

None for you to decide. Two things are left:

- **No test covers mouse modes across a whole reconnect.** The triage outcome for this finding leaves it out. A small
  test program for it exists, unused. The outcome allowed removing or keeping it, and the plan kept it, because removing
  it would delete much more than the new test adds.
- **The tool that lists the rules a change must respect misses some.** Four rules about Delete and supervisor starts
  apply to these tests, and the tool didn't list them for the reviewers, because they are written down in parts of the
  code that these tests only use indirectly. The plan named all four, so they were checked. A reviewer suggests that the
  tool also list every rule that names a changed test. I left it because it changes a development tool that this plan
  doesn't touch.

## The PRs

- [#6677](https://github.com/scode/farhelm/pull/6677/changes): the upload tests.
- [#6678](https://github.com/scode/farhelm/pull/6678/changes): what Delete, Stop and a supervisor start leave alone.
- [#6679](https://github.com/scode/farhelm/pull/6679/changes): the Mac app's path, command lines and agent reports.
- [#6680](https://github.com/scode/farhelm/pull/6680/changes): resizing and mouse modes.

## Checks run, reused and skipped

Run on the finished stack, and passed:

- The supervisor's unit tests: 2508 passed, `cargo nextest run -p farhelm-supervisor --lib` (recorder run
  `6bf4b814-cff7-4133-91ad-5eb680f5cf31`). 12 others never run by default.
- The end-to-end tests of uploads: 38 passed, `cargo nextest run -p farhelm --test e2e -E 'test(attachment_uploads)'`
  (recorder run `621ad3c1-77d7-4ac7-8331-c9f84b940b9b`).
- `cargo clippy -p farhelm-supervisor -p farhelm --all-targets -- -D warnings`, `cargo fmt --all --check` and
  `scripts/spec-for check`.

After these, only the PR links in the triage archive changed.

Run just before, and still valid because only the wrong comment and those links changed since: `cargo check --tests` of
the first three PRs by themselves, `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`, and `dprint check`,
which reports seven files that are unformatted on `main` already.

**The deliberate mistakes** all made their tests fail in the end:

- Before the code reviews: recorder runs `80e6befa-9ab0-45cf-b48e-1c1f3eba2343`, `9ed62696-ad8f-4ba4-ac2a-bb5d492b05bd`,
  `e1ebbd0f-dc5a-4312-8da2-01fc0a37c905`, `6dace63e-6ae0-4c06-ba86-9562006bc1c7`, `e7e612fe-94fb-489c-b1e5-97294ad061ca`
  and `40f0dd71-f81e-4a48-9173-e05de34ecdde`. In these runs two mistakes went unnoticed at first: sending the scrollback
  again without waiting for the drag to pause, and a Delete that waits for only one of a session's uploads.
- After the reviews' fixes, for the tests whose checks had changed: `3bdc166e-9a2b-4f67-a4ab-0de6b9eb1a51` and
  `212f4d99-964f-4ed4-b396-c0710b27cd54`. These include the two that went unnoticed and the three from the reviews.

**One failure without a deliberate mistake:** my first version of the test about the announced size (recorder run
`25ca9e57-8bb6-40dd-bf64-d1186f63ec3e`). It sent the whole file at once, which Farhelm rightly takes as one piece. The
test now sends the second part after the first is acknowledged.

Skipped: the tests of the desktop app and the browser, because nothing they build on changed. Any run on a Mac, because
this work ran on Linux. The test of the Mac app's path runs on Linux too, and passed. The stricter test of reading a
live command line has not yet run against the separate code that does this on a Mac.

## The review gate's outcome

- **Code review** (a fresh Opus reviewer at high effort for each PR): no fault in Farhelm. Of 15 findings, three were
  about tests that could still miss a mistake, as described above. I fixed those and the rest, mostly comments that
  claimed too much. One was only a reminder to add the PR links.
- **Spec-compliance review:** the PRs that edit rule files, and the whole stack, were reviewed clean. The only edits are
  to the lists of tests that three rules name. Afterwards I corrected the wrong comment described above, without another
  review, because only that comment changed and the rules already settle what it should say.
- **User-facing text review:** skipped, because no wording in the app changed.
