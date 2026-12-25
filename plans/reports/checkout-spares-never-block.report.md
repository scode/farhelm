## What this was about

Seven findings from code reviews. Six are about the checkout Farhelm keeps ready for each repository, so that the next
session on a GitHub checkout starts faster (**Keep a checkout ready for faster launches**, on by default). One is about
a session that could vanish from the list. As far as is known, nobody has run into any of them.

You settled them on 2026-12-24: whatever Farhelm does to be faster falls back to the slower way when it fails, the
remaining gaps where something of yours is lost are closed, and every untrue message gets the smallest correction.

Some words used below: a ready checkout is a full checkout of one repository that waits in a hidden folder for the next
session. The setting's help calls it a "cached clone". An old copy is a ready checkout that Farhelm no longer needs, for
example an unfinished one, or one in a checkout folder you no longer use. Farhelm deletes a repository's old copies in
the background after each launch that checks out that repository. Only two kinds wait until the host's supervisor
starts: a ready checkout that a launch turned down, and one that nobody has used for 30 days.

What could go wrong, and what happens now:

- **A moved tag made the launch fail.** Some repositories move a tag such as "nightly" to each new build. If that
  happened after the ready checkout was prepared, the session failed at the clone step. Now it starts, and its checkout
  has the tag where the repository has it now.
- **A signature setting made the launch fail.** If your Git is set to refuse unsigned merges (`merge.verifySignatures`),
  any unsigned new commit made the ready checkout unusable, and the session failed. Now Farhelm leaves that setting out
  when it brings the ready checkout up to date. An ordinary clone doesn't apply it either.
- **A file that a Git hook had changed made the launch fail,** when the new commits touch the same file. Now Farhelm
  asks Git beforehand whether the update would overwrite such files. If so, it makes an ordinary clone, which takes
  longer but works. If not, the ready checkout is still used, with the hook's files in it.
- **An old checkout folder that was gone stopped ready checkouts.** After you changed the checkout folder and removed
  the old one, unplugged its drive, or deleted the hidden folder that holds the ready checkouts, Farhelm stopped
  preparing new ones for the affected repositories. Sessions started slower and nothing said why. Now it logs the failed
  cleanup and prepares the next one anyway.
- **An old copy that can't be deleted did the same.** One example is a copy with very deeply nested folders, another one
  with write-protected folders. Now Farhelm deletes the other old copies, prepares the next checkout, and tries the
  stuck copy again at the next cleanup.
- **A session that had run could vanish from the list.** An agent can repeat the `farhelm agent` command that created a
  session, with the same `--idempotency-key`, and gets the same session back. The loss needed two things: Farhelm had
  failed to save that the session had started, and it refused the repeat because something no longer matched, such as
  the folder. Then it removed the session, with its title and settings. Your project files were not touched. Now Farhelm
  keeps a session that shows any sign of having run.
- **The help of the setting was wrong.** It said that after turning ready checkouts off, any cached clone goes the next
  time you create a checkout on that host. In fact, each repository's clone goes after you next check that repository
  out there, or after 30 days unused (for a host that runs for months, see the leftovers). Now the help says so.

## Things you should know

- **Copies that can't be deleted can add up, as you accepted.** Before, the first one that a cleanup failed on also
  stopped new ready checkouts, which kept their number small. Now a repository that produces such copies can leave more
  of them behind over time, without a limit. Each one is a full checkout, so a big repository can take up a lot of disk
  space. They are in the hidden `.farhelm-spares` folder inside the checkout folder, and the supervisor's log names each
  one that a cleanup couldn't delete.
- **A session that ran can still be removed by a refused repeat, in one rarer case.** That is when Farhelm has no record
  at all that it ran, for example because the machine rebooted right after the launch. Its title and settings are lost
  then. Farhelm can't tell such a session from one that never started, and those still have to go, since nothing else
  would ever remove them from the list. The rule you approved names this gap.
- **The check for changed files costs a little time on every launch from a ready checkout.** It took about half a second
  for a repository with 60,000 files, and up to 2.5 seconds with 200,000, on a heavily loaded machine (measured when the
  plan was written). If it takes more than ten seconds, Farhelm makes an ordinary clone.
- **The check can run a Git filter you have configured,** such as Git LFS, at launch and before the checkout is in its
  final folder. Git does that to compare a changed file.
- **An ordinary clone after such a check may ask for your Git credentials a second time,** because the update from
  GitHub has already asked once. The same was already true when a ready checkout had to be turned down for another
  reason, such as a branch that was rewritten on GitHub.
- **Ready checkouts that were turned down can add up until the host's supervisor starts again,** one full checkout for
  each such launch, as before. This can now happen more often for a repository whose hooks change files that new commits
  also touch. The next start of the supervisor deletes them.
- **A file that Git ignores can still be replaced by the update,** when new commits start to track it. That was already
  so, and an ordinary clone would have the new file too.
- **A failed cleanup is written to the log twice per launch,** because Farhelm cleans up before and after it prepares
  the next checkout. The plan accepts that.

### Rules that changed

Every product rule that changed was listed in the plan. You approved the wording of four with it: the signature setting
(R-N5ZT0), copies that can't be deleted (R-RAE6N, R-MYDGV), and what a refused repeat may remove (R-DS43B). The others
follow from your decisions:

- The update of a ready checkout moves tags (R-E3XBD).
- Files the update would overwrite lead to an ordinary clone. The check for them takes at most ten seconds and can run a
  Git filter of yours (R-WM8AM, R-KTMR7, R-9ZF76, R-N2WX2, R-JZFWY).
- When you delete the hidden folder of the ready checkouts, Farhelm creates and uses a new one. When it can't clean up a
  folder, it remembers the folder and tries again later (R-9D0NT, R-VNXNX, R-9D6XX).
- When an agent's repeat is refused but the session is kept, because it ran, the agent gets an internal error. It quotes
  the reason for the refusal and says that the same `--idempotency-key` can still be used. Farhelm already answered like
  this for a session that had been restarted in the meantime. A session that had run without a restart is the new case
  (R-1F0W7).
- The help of the setting says when each cached clone is deleted (R-A4C2C).

One sentence differs from the plan's text. Git can be set to start a helper program that watches for changed files
(`core.fsmonitor`). The plan said that no such program runs in the ready checkout before its content moves to the
session's folder. In fact the update from GitHub, which comes before the new check, can start one, as it always could.
Only the check itself doesn't, and the rule now says that (R-WM8AM). Nothing changes for you, so I decided this myself.

## Open questions and possible follow-ups

Nothing here blocks your approval. Two leftovers:

- **The docs page about starting a session is slightly off in two places.** It says that unused copies are cleaned up
  after 30 days, which doesn't hold for copies that can't be deleted. It also says that Git filters run at launch only
  for incoming updates, while the new check can run one too. Code PRs may not edit docs pages, so I left it. Leaving the
  page as it is costs two small inaccuracies in rare cases. Correcting it costs a few words. I recommend correcting it
  at the next docs refresh, since that needs no work of its own. PR 7 leaves a note for whoever does that refresh.
- **The help says "after 30 days unused", but Farhelm looks for unused clones only when the host's supervisor starts.**
  On a host that runs for months, a clone can stay longer and take up disk space. This was so before, and your decision
  kept the 30 days in the help, so I left it. The options are to leave it, to say it in the help, which makes a long
  text longer, or to have Farhelm look regularly, which is a small change of its own. A finding that the app never
  mentions a second hidden copy of each repository is still in the review queue
  (`hidden-repository-cache-never-disclosed.md`), and it proposes the regular look for both. I recommend deciding this
  together with that finding.

## The PRs

Each builds on the one before.

1. [#6326](https://github.com/scode/farhelm/pull/6326/changes): a tag that moved on GitHub no longer fails the launch.
2. [#6327](https://github.com/scode/farhelm/pull/6327/changes): a Git setting that refuses unsigned merges no longer
   fails the launch.
3. [#6328](https://github.com/scode/farhelm/pull/6328/changes): files that the update would overwrite lead to an
   ordinary clone.
4. [#6329](https://github.com/scode/farhelm/pull/6329/changes): an old checkout folder that is gone no longer stops
   ready checkouts.
5. [#6330](https://github.com/scode/farhelm/pull/6330/changes): an old copy that can't be deleted no longer stops ready
   checkouts.
6. [#6331](https://github.com/scode/farhelm/pull/6331/changes): a session that has run stays in the list when a repeat
   of its create is refused.
7. [#6332](https://github.com/scode/farhelm/pull/6332/changes): the help of the setting says when each cached clone is
   deleted.

## Checks

The tests and the linter ran on a rented Linux machine, the tests through the repository's recorder.

- **All seven PRs, every supervisor test that runs without special setup:** 2410 of 2410 passed, and the linter was
  clean (`08c26305-8a89-48f7-92b7-38267dc41427`; `cargo nextest run -p farhelm-supervisor`,
  `cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`). Another 12 are left out of every such run:
  measurements and tools that are run by hand, and pieces that other tests start themselves. After it, only one error
  text, comments and rule files of the supervisor changed.
- **PR 7 before its help was reworded, the tests of the Settings pages:** 519 of 519 passed, and the linter was clean
  for the whole app (`8c2bd24d-9cd5-494d-ab7a-ebc3e511b16e`; `cargo nextest run -p farhelm-gui -E 'test(settings)'`,
  `cargo clippy -p farhelm-gui --all-targets -- -D warnings`).
- **The final code, after two texts were reworded:** the supervisor tests about refused and repeated creates, 365 of 365
  (`3536fef3-c3a6-4cf2-93e9-06534bb6afb5`;
  `cargo nextest run -p farhelm-supervisor -E 'test(refus) + test(retry) + test(repeat)'`), and the tests of the
  Settings pages, 519 of 519 (`63a7341d-0a64-4335-aaa2-6885127ca715`). The linter was clean for both.
- **The app's reference screenshots:** a full run on the machine this plan ran on, after the help was reworded
  (`b358b0d3-1559-4ad5-beb4-db8132220147`; `scripts/check-gui-goldens.py --update`). Six pictures changed, as expected:
  the Checkouts page in three states, light and dark. I looked at them. Only the end of the help differs, and the help
  takes as many lines as before. The new pictures are published, and PR 7 refers to them.
- **The repository's own checks, locally:** rules, instructions, fixed waits in tests, changelog fragments and
  formatting pass.

An earlier run of the same supervisor tests, before the code review's findings were fixed, also passed: 2409 tests
(`423fb860-456f-46b0-b0c4-6a55da6c39e9`).

Two runs failed on the way. In both, the test was wrong, not the code, and both tests are fixed:

- 1 of 58 tests about ready checkouts, with PRs 1 to 3 (`eb337ceb-96ee-4a41-ae20-3e8afc905a63`). The new test blamed the
  check for changed files for a program that the update before it had started.
- 1 of 519 Settings tests, after the help was reworded (`05f9b8d8-9a35-41c8-bcb6-e765ef5e2c6f`). An existing test checks
  that the error under the switch is in view in the smallest window. It used a stand-in font with wider letters, in
  which the new help needs one more line than the old. It now uses the app's real font, as the repository's rules ask
  for such tests.

Skipped:

- **Tests on a Mac:** I had only Linux machines. None of the new code is specific to Linux or to the Mac.
- **Trying it by hand in the app:** each case needs a repository, a Git setting or a folder in a certain state. The
  automated tests set these up with real Git repositories, so I relied on them.
- **The tests of the helm and end to end:** nothing they cover changed. The app and the helm send the same requests as
  before.
- **The app's tests outside the Settings pages:** nothing else in the app changed.
- **Older versions of Git:** the check for changed files was tried with Git 2.43 only. With an older Git, Farhelm may
  turn down a ready checkout more often, and then makes an ordinary clone.

## Reviews

- **Code review:** one fresh reviewer per PR, 15 findings in all, 13 of them small, all fixed. One of the two bigger
  ones was a log message that no longer named the repository whose cleanup failed. The other was that PR 7 needed new
  reference screenshots.
- **Rules review of each PR:** PRs 1, 2, 3, 4, 5 and 7 needed nothing. For PR 6, one module's list of dependencies was
  missing an entry, so that later changes to a rule it relies on would not have been checked against it. I added it, and
  a second review was clean.
- **Rules review of the whole stack:** apart from the one sentence described above, what the plan promised and what was
  built agree. It asked for one thing: an entry in the spec's history that records your approval of leaving out the
  signature setting. I added it. A review of that edit was clean.
- **Review of the wording users see:** two suggestions, both taken. The end of the help now says "Each repository's
  cached clone is discarded after the next checkout of that repository on the same host, or after 30 days unused." The
  error an agent gets when its repeat is refused and Farhelm doesn't remove the session now has one text for all such
  cases: the session "already ran, or was restarted or deleted in the meantime". A last rules review of these two texts
  and the new pictures was clean. After it, only the font in the test named under Checks changed.
