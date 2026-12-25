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
