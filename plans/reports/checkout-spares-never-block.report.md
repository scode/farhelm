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

### Landing

#### What else landed

Seven plans landed together in this round. `approval-cards-tell-everything` (#6280, #6291, #6300, #6306, #6319 and
#6321), `bulk-actions-cover-what-you-see` (#6308 to #6315, #6317 and #6318), `tab-closes-ask-and-report` (#6337 to
#6344), `templates-apply-what-they-show` (#6292 to #6299), `agents-start-behind-wrappers` (#6358 to #6367) and
`status-follows-the-agent` (#6372 to #6375 and #6377 to #6383) came before this one.

None of the other six changes how ready checkouts work. `agents-start-behind-wrappers` can now record a conversation for
a session that has no terminal, also when Farhelm never saved that its start succeeded. Farhelm takes that as a sign
that the session ran, so a refused repeat keeps it, as this plan wants.

Main had also gained work since this plan was built, and I read it against this plan. It doesn't conflict: the chat view
and its messages (#6246, #6248, #6252, #6269, #6271, #6275, #6278 and #6279), permission requests of Antigravity
(Farhelm) sessions (#6247, #6249 to #6251, #6270, #6272 and #6276), files sent, downloaded and dropped (#6281 to #6290),
containers (#6234 to #6243, and #6307), the template editor (#6302 to #6305) and a record of a flaky test (#6385). All
else was bookkeeping of plans.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no broken rule, no bug, and nothing that needs a decision from you.

On their advice I corrected two open review findings, which described what this plan has fixed as still open or planned
(#6332). They stay open. One of them is worth knowing: when Farhelm can't prepare a ready checkout at all, it also
doesn't tidy up its hidden copy of the repository, which can then keep growing
(`failed-preparation-skips-cache-cleanup.md`). The report doesn't mention it. This plan left it because it is a separate
finding that you haven't triaged. Four more reviewers then read the fixes of the whole round, these corrections
included, and found no broken rule.

No words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's two follow-ups still stand, with the reasons given in the report. So does its first point for you to
know: copies that can't be deleted can add up.

From the landing's reviewers. I left all of these alone:

- **Each launch that turns down a ready checkout leaves a full copy until the supervisor restarts.** The report says so
  too. A reviewer sees a small way to delete that copy right after the launch. I left it because it would change a rule
  (R-2RM31) and needs a test of its own.
- **One small change has no test.** When only the cleanup of old copies fails, the log no longer also says that
  preparing the next checkout failed. (The report's "written to the log twice per launch" is something else: there are
  two cleanups, and each logs its own failure.) If the wrong line came back, it would mislead only someone reading the
  log. I left it because nothing else depends on it.
- **A very long refusal under the ready checkout setting could push its own first line out of view** in a small window.
  Nobody measured it, and it was so before.

#### Checks

Checks run now, on the seven plans of this round together. What lands is the content of commit 1959c969. Merging gives
the commits new ids. "The fixes" below are the landing's own, which the notes of these plans describe. The lints and
unit tests ran with all of them, on commit b0ec903a. After that only these changed: the index of the review findings,
two of the findings, two changelog entries, a comment, and one test of the real app. So those results still count.

On the test worker (Linux on arm64):

- On b0ec903a: `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- On b0ec903a: the desktop app's unit tests, `cargo nextest run --locked -p farhelm-gui --lib`; 5744 passed, and the 19
  others are ignored by design (run f2445cf4-c4ba-42f2-b0cd-85e412b41bf2).
- On b0ec903a: the unit tests of the helm, the supervisor (the part of Farhelm on each host), the `farhelm` command and
  the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`;
  5925 passed, and the 15 others are ignored by design (run 30e51b9f-54b9-4581-81b9-0e629397392f).
- The first try of these, with the fixes still in progress, failed in the first lint because of two unused imports,
  which I removed. The unit tests passed in that try too: 5740 of the app (run ebef9e19-128a-400e-a8e6-d7cf59783ef6) and
  5924 others (run 95cb2898-04f1-4b5f-98c2-20f4a81383b7).
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on commit c2b9d779,
  which has the app's final code. The second, which starts, updates and ends the app, passed (run
  b74d5649-a020-4dfe-ae7a-5cbf6f349bb6). Of the first, 47 of 49 steps passed, the step that pastes is always skipped on
  Linux, and one failed (run d3d8df34-c9ff-407c-8378-7d40079af935). That is the step about the list's order, which the
  notes of `status-follows-the-agent` explain. With the step corrected, on 1959c969, 48 of 49 steps passed, all but the
  one that pastes (run 99f6d508-4cf5-4531-b14d-12db22cd01e2).

On a rented cloud machine (Linux on x86_64):

- On commit 699923bd, before the fixes: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 660 passed, and the 114
  others are ignored by design or left out by that selection (run 931ae0c7-e110-44a6-a485-f9a6312eafea). One of the 660
  checked nothing, because it needs zsh and the machine had none. I didn't repeat them after the fixes, which change the
  desktop app and how one kind of session dates its activity. The unit tests above cover both.
- On b0ec903a: the test that builds a real container image and runs containers with a real Podman,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`; it passed (run
  679a3969-bbd0-4ef7-a6ae-66cbdd8386dc). So did the helm's 12 tests about forgetting a host (run
  759aa804-9393-40ac-8a25-c87a7f2858f1).
- With all the fixes: the five new tests of the landing and one older test beside them passed (run
  f1437e70-4d77-44aa-91c9-adab8b3c8f0b). Then I took out each fix by itself, and the test for it failed as it should:
  the age after lost output (run 35b55256-b2f5-4577-a2ed-49bd48e5570d), the banner about permissions (run
  274dff36-1604-46a1-99ce-bf43def3feae), the reason in a kept recording's notice (run
  ae5f1e99-b7d1-427b-b7c4-2f3e96b7ff98), and Send beside the recovery card (run 99b8a31e-6a75-4bd9-9b72-7f695bf85f4f).
  The fifth new test covers a case that already worked.
- While I fitted the plans to main, a compile check failed on a test that used a state main had dropped. I fixed the
  test.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on c2b9d779; nothing differs from the plans' own
  new pictures (run 41cfb169-3129-4adc-8970-adfce33f5440).
- These passed on 1959c969: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) names only `TRIAGE_OUTCOMES_ARCHIVE.md` among the changed files, which fails on
  main too.

Skipped:

- Anything on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real `sudo`, a real memory shortage and a real sleeping computer, for the plans about them. Tests imitate these.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- On-demand CI. Landing does not require it.
