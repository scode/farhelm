# Report: deletes spare what you use

## What this was about

Three deletes in Farhelm could take something nobody chose to delete:

- **Emptying the trash.** Farhelm keeps deleted checkouts in a hidden trash folder next to your checkouts. You could set
  a host's checkout folder to a path inside that trash. New checkouts were then made there, and deleting the old
  checkout for good took them along, unpushed work included.
- **Tidying up ready checkouts.** Farhelm keeps a ready-made clone of a repository in another hidden folder, so that the
  next launch is fast. A checkout folder inside such a clone was accepted too. Farhelm throws the clone away by itself
  once it no longer needs it, and every checkout made inside went with it, unpushed work included, without a question.
- **Deleting a Tensorlake sandbox.** This also deleted every snapshot of the sandbox, including one that a recipe uses
  as its base. The recipe then failed at its next rebuild.

At triage on 2026-12-24 you chose to close all three with the smallest fix each: refuse checkout folders inside
Farhelm's own hidden folders, and keep a snapshot that a recipe uses, although it still costs money.

Both fixes are in. The launcher's preview and the launch itself refuse a checkout folder in or below the trash (its
older folder name included) or the ready checkouts. That also holds when the path gets there through a symlink, when its
last part doesn't exist yet, and whatever the case of the folder's name. The message says that the folder belongs to
Farhelm and which two settings to change. Nothing is created on disk. A folder that merely contains a trash works as
before.

Deleting a sandbox host, the last session of a session sandbox, or an entry under "Sandboxes not on this helm" now keeps
any snapshot that a recipe on this helm uses as its base, and deletes the rest. The delete then counts as finished. If
Farhelm can't read its recipes, it deletes no snapshot, keeps the entry listed with the reason, and deleting again once
it can read them finishes.

## Things you should know

- **The setting is still accepted; the launch is refused.** Only the host can tell where a path really leads, so you
  learn of a bad checkout folder at the launcher's preview, not when you save the setting.
- **Checkouts that already sit in a hidden folder are not protected.** They keep working, but permanently deleting the
  trashed checkout around them still takes them along. Farhelm's own cleanup of a ready checkout does the same, without
  asking. You picked the refusal as the whole fix, so the plan left this out.
- **A kept snapshot keeps costing money, and Farhelm doesn't show it.** Once the sandbox is deleted, nothing in Farhelm
  lists the snapshot or says that one was kept. When the recipe no longer needs it, you have to delete it at Tensorlake.
  You accepted the cost at triage. The plan left out a list of kept snapshots, and naming the snapshot in the question.
- **The snapshot loss was found by reading the code, not seen at Tensorlake.** Farhelm deletes the snapshots that
  Tensorlake reports as taken from the sandbox. Nobody has checked that Tensorlake reports this for a snapshot you made
  yourself. If it doesn't, those snapshots were never deleted, and this fix changes nothing for them. I didn't check it
  either, because the tests use a stand-in instead of a real account.
- **Only this helm's recipes count.** Farhelm can't see recipes on another helm, so a base that only another helm's
  recipe uses is still deleted. The question for "Sandboxes not on this helm" therefore says "a recipe on this helm",
  which departs from the plan's text ("a recipe"): that list shows other helms' sandboxes, where the shorter words would
  have promised too much. The other delete questions are about this helm's own sandboxes and say just "a recipe".
- **One unreadable recipe holds up every sandbox host delete, and that is new.** It happens when the running version of
  Farhelm can't read a stored recipe, for example because a newer version wrote it. Farhelm then can't rule out that the
  recipe uses one of the snapshots. The sandbox is still terminated, but its snapshots stay and keep costing money, and
  the host stays listed with a message that names the recipe. Farhelm can't delete such a recipe either, so the way out
  is a version that can read it. The plan asks for this, because a snapshot deleted on a guess can't be brought back. An
  entry under "Sandboxes not on this helm" is refused before anything is touched, as it already was.
- **A recipe saved in the middle of a delete is not protected.** Farhelm reads the recipes once, just before it deletes
  the snapshots one by one. A recipe that picks one of them as its base while that is going on can still lose it. That
  is usually a matter of seconds, but it can take minutes for a sandbox with many snapshots. This was the planner's
  choice, not yours: closing the gap would need a lock between saving recipes and deleting sandboxes. The rules now
  state the gap for both kinds of delete.
- **Short hints keep their general wording.** The hint on Delete sandbox and the progress lines still say "its
  snapshots" without the exception. The plan chose this, because the question that follows states it.
- **Another plan changes the same question.** The plan `warnings-name-the-loss` rewords the first sentences of the
  question for deleting one session; this one changes only its last sentence. Whichever lands second has to keep both
  changes, in the question, in its rule (R-CGF1W) and in the pictures that the app's tests compare against. The landing
  monitor does that, so you don't need to do anything.

## Open questions and possible follow-ups

- **Two docs pages are out of date.** The pages on managing hosts and on Tensorlake sandboxes still say that all of a
  sandbox's snapshots are deleted. Code plans don't edit docs pages, so this is left for the next docs refresh.

No question needs a decision from you.

## The PRs

- #6164: refuse a checkout folder inside the trash or the ready checkouts.
- #6165: tests that a checkout folder inside a ready checkout is refused, whether you launch that checkout's own
  repository or another one. #6164 already refuses it, so the app itself doesn't change here.
- #6166: keep a recipe's base when deleting its sandbox, and say so in the delete questions and in the note shown before
  a sandbox is created.

## Checks run, reused and skipped

Lints and tests ran on a rented Linux machine. The app's reference pictures were rendered on the development machine.

**Run on the final code:**

- `cargo clippy --locked -p farhelm-helm -p farhelm-supervisor -p farhelm-gui --all-targets -- -D warnings`: clean.
- `cargo nextest run --locked -p farhelm-helm --lib` for sandboxes, recipes, hosts and setting up hosts: 906 passed (run
  `9f3cf942-8d93-4c17-a96c-c43d5d27b132`). Three of them, which install Farhelm on a host or uninstall it, skipped
  themselves because no built Farhelm was there. This work doesn't touch installing.
- `cargo nextest run --locked -p farhelm-gui` for sandboxes, hosts and the launcher: 1,262 passed (run
  `ecc5dc1a-0181-4a39-8eb2-69e049020a58`).
- `cargo nextest run --locked -p farhelm-supervisor --lib` for checkouts and the trash: 168 passed (run
  `9c5f3088-4c59-446c-9594-bf29a3c87cd0`).
- `python3 scripts/check-gui-goldens.py --update`: of all the app's reference pictures, only the question for deleting a
  session in a sandbox changed, in light and dark (run `ce0c18d4-67aa-4630-8dbe-d90272d13d91`). Both were looked at and
  published.
- `cargo fmt --check`, `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format` and
  `python -B scripts/check-test-sleeps.py`: all pass.

**Reused from earlier versions of these PRs.** After these runs only message texts, comments, rule texts and the tests
for them changed:

- All helm unit tests: 2,371 passed (run `27f83664-d838-4ce8-a13c-87db4b5068df`).
- The end-to-end tests for checkouts and ready checkouts: 21 passed (run `08d0c4a7-ad9f-416b-9634-acfbfd16ce64`).
- All supervisor unit tests: 2,307 passed and one failed (run `45c5558d-5515-4bd4-8314-6ad1f594fad1`). The failing test
  expected the older wording of the refusal for a checkout folder in the trash. It now expects the new one, and has
  passed in every run since.

**Skipped:**

- A real Tensorlake account, because the tests use a stand-in for its service.
- macOS, because nothing here depends on the system.
- The full workspace tests, because the changes stay within the parts tested above.
- CI, because it runs only on request.

## Reviews

- **Code review:** each PR had one independent review by Opus at high effort. None found a bug in how the changes
  behave. #6164 had four small findings about comments and wording and #6165 none. #6166 had one medium finding, the
  promise about other helms' recipes described above, and five small ones. All were fixed.
- **Rules review:** #6164 and #6166 were each reviewed before they were pushed, then the whole stack. The findings were
  about the wording of rules and comments and about bookkeeping, never about behavior. All were fixed, and a follow-up
  review of the fixes came out clean. After it, only bookkeeping changed: which reference pictures the tests use, and
  the PR numbers in the triage record.
- **App wording review** (Gemini 4 Neon at high effort): five fixes, all taken. Two delete questions now put the
  exception last, which differs from the plan's word order ("… will be permanently deleted, except any snapshot that a
  recipe uses as its base"). The refusal keeps "belongs to Farhelm", which the reviewer wanted to drop, because the plan
  asks for it.

### Landing

#### What else landed

This plan landed last in its round, after `chat-answers-match-the-screen` (#6168 to #6173) and
`failed-restart-keeps-conversation` (#6140, #6154 and #6163), which are both about Farhelm's chat view. Neither meets
this plan's work.

Main had gained more since this plan was built. One change met this plan: `warnings-name-the-loss` (#6144, #6145, #6146
and #6148), which the report announces, landed first and reworded the question for deleting a session in a sandbox. I
kept both changes. For a session in a Tensorlake sandbox, the question now reads: "Delete this session and its checkout?
The checkout is deleted permanently (not moved to Trash) unless another session uses it. Running processes will stop and
terminal tabs will close. If this is the last session in the sandbox, the entire sandbox, its files, and its snapshots
will be permanently deleted, except any snapshot that a recipe uses as its base." The rule for that question (R-CGF1W)
says the same.

The other changes on main don't affect this plan: chats that draw only the rows near the view (#6118, #6119, #6130 and
#6134), pasted text without hidden control characters (#6141), a refused settings flag (#6142), hidden proxy passwords
(#6143), approvals that show hidden text (#6150 to #6153), a warning when a Linux host may end your sessions at logout
(#6138 and #6155), and removed credentials that stay removed (#6136, #6137, #6149, #6158 and #6159). The rest were
records of decisions, plans and review findings (#6161, #6162, #6167 and #6174).

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found nothing that needs a decision from you, and one thing to fix: the reference
pictures of the merged question were out of date. I rendered them again (#6166). The whole question fits in both.

The merged question got a wording review of its own (Gemini 4 Neon at high effort). It had no objection to the question.
It asked for a small change to two error messages, which say that no snapshot was deleted because Farhelm couldn't check
the recipes: the cause now stands in parentheses instead of after a colon, because each message already follows another
colon. I took both (#6166).

I also fixed a weakness in the test setup that the tests at landing ran into. One test about ready checkouts failed,
although the code did what it should. Some tests of launches start copies of the test program that never give back their
place for a test log. There are 128 places, and once they were all taken, a test that reads its own log could only fail.
Those copies no longer take a place (#6165). Only tests changed.

Three more reviewers then read all of the landing's fixes and found no broken rule. One of them noticed that one of the
two error messages could end with two periods, when a sandbox can't be removed after a failed launch. I fixed that too,
along with my own comment on the test setup, which said slightly too much. I checked these last two edits myself.

#### What changed in the report

- "Another plan changes the same question" is settled, as described above.
- The report's test results and its two reference pictures are from before the rebase. The results below are from after
  it.
- The report says that permanently deleting a trashed checkout still takes along the checkouts inside it. That is so
  unless a session still uses one of them: then Farhelm refuses to delete the trashed one.

#### Leftovers

From the landing's reviewers. I left all of these alone:

- **One unreadable recipe holds up the delete even of a sandbox that has no snapshots.** The report describes the
  general case. Two reviewers noted that it is wider than it needs to be. The sandbox is terminated, but its host stays
  listed until Farhelm can read the recipe and you delete it again. I left it because the plan and the written rule ask
  for exactly this, and it takes a recipe written by a newer version of Farhelm.
- **Most of the questions say "a recipe", although only this helm's recipes count.** The report explains why just one of
  them says "a recipe on this helm". I left it because the plan chose the text.
- **A snapshot that you took yourself of one of Farhelm's own build sandboxes is still deleted with that sandbox,** even
  if a recipe uses it. That was so before, and the plan left out building recipes.
- **Nobody knows whether a Tensorlake image can depend on a snapshot.** If one can, a recipe based on that image could
  still lose it. That was so before, and it can only be answered at Tensorlake.
- **A new checkout that was interrupted before the update, inside a trashed one, is finished after the update without
  the new refusal.** The rule says that the refusal covers new checkouts only. No test covers the check that stops it
  while the trashed checkout is being deleted. I left that because none did before, this plan doesn't change that check,
  and the case ends with the update.

The docs pages that the report names are still out of date, for the reason given there.

From the three reviewers of the landing's fixes: **one more test starts a copy of the test program that keeps its place
for a test log.** It did so before this plan. It takes one of the 128 places in each run, which does no harm by itself,
so I left it for a later cleanup.

#### Checks

Checks run now, on the three plans of this round together. What lands is the content of commit 74b3acc8. Merging gives
the commits new ids on main, which has meanwhile gained planning documents, review findings and triage decisions. The
tests ran on three commits. Commit bdc51389 has all three plans without the landing's fixes. Commit 48c4bdc9 adds them:
two error messages, two reference pictures, the setup of some tests and two drafts for the release notes. Commit
74b3acc8 only takes a period out of an error message, and out of the test that expects it, and corrects a comment.

On the test worker (Linux on arm64):

- The unit tests of the helm, the supervisor, the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm --lib --bins`,
  twice:
  - on commit bdc51389, 5365 passed and one failed (run 657b7a8d-91e0-40ec-a18d-8b5b7f2e3232). The failure is the one
    about ready checkouts and test logs that the landing fixed in `deletes-spare-what-you-use`;
  - on commit 48c4bdc9, all 5366 passed, and the 15 others are ignored by design (run
    28ed6910-f7f4-49b3-ae43-7551d47e37b0).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` on commits bdc51389 and 48c4bdc9, and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` on commit bdc51389; all passed.
- On commit 74b3acc8, the unit tests around its last changes,
  `cargo nextest run --locked -p farhelm-helm -p farhelm-supervisor --lib -E 'test(/^(tensorlake|launch|spare_checkouts)::/)'`;
  298 passed (run c7c4e64a-4302-45ec-bd4f-0f53183f3d03).
  `cargo clippy --locked -p farhelm-helm -p farhelm-supervisor --all-targets -- -D warnings` passed too.
- These ran on commit bdc51389. They still count, because the landing's fixes don't touch what they cover:
  - the unit tests of the desktop app and of the terminal's data model,
    `cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib`; 5391 passed, and the 19 others are ignored
    by design (run 2688a7c4-cf4f-4ddf-86b3-769998d62662);
  - the tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
    eff738ea-6554-49d0-ae89-212cdc602574);
  - 253 end-to-end tests of listings, agents' requests, new sessions, restarts, chat sessions, starting and stopping,
    duplicate hosts and checkouts,
    `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(agent_listing_real_stack|agent_relay|host_creates|host_restarts|host_relaunches|restart_with_resume|restart_under_concurrency|direct_agents|direct_viewer|session_lifecycle|structured_launches|merged_hosts|github_checkouts)::/)'`;
    all passed. One of them skipped the part that needs zsh (run 31fa1b36-22d3-40d4-a3ea-e832f4f4f259).

I also started one more run of the supervisor's tests on commit bdc51389 and stopped it, because the run on 48c4bdc9
replaced it.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py --update`, on commit bdc51389. Only the question
  for deleting a session in a sandbox had changed, in light and dark (run d4002957-633c-470a-9322-a4c35fbb9d68). I
  looked at both and published them.
- These passed on commit 74b3acc8, except the check of the desktop app's own lint rules (`check-gui-lints.py`), which
  ran on 48c4bdc9: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/test-gui-agent.py` and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) passed on the Markdown files that the plans change, except the archive of triage
  decisions, which fails on main too.

Skipped:

- Real Antigravity and Tensorlake accounts, because they cost money. The tests use stand-ins for both. For the chat
  sessions a real agent also can't be made to fail at a chosen moment.
- The real app, driven from outside. Unit tests cover the changed keys and clicks, and reference pictures the changed
  question.
- The three tests that install or uninstall a real Farhelm. They skipped themselves in both runs of the unit tests and
  count as passed there, because the built program wasn't where they look for it. The plans don't change installing or
  uninstalling.
- The rest of the end-to-end tests. The plans don't change what they cover.
- Anything on a Mac, because none was available.
- On-demand CI. Landing does not require it.
