# Maintain saved recipes

## What this was about

Looking after a saved recipe had three dead ends. A recipe's name can never change, so whatever you typed first stayed.
Deleting a recipe that hosts use was refused with only a count, and you had to work out which hosts those were. And if
you made a recipe's disk smaller than its built snapshot, new sandboxes stopped working until the snapshot was rebuilt,
but nothing said so when you saved. The recipe could even still read as ready.

You decided on an editable label beside the fixed name, on showing the known hosts before Delete and every host when it
is refused, and on saving first with the rebuild as a separate step, so that Save never spends money. This plan does
that.

- **Labels.** A recipe has an optional label of up to 64 characters. It shows beside the name in Settings → Recipes and
  wherever you choose a recipe: Add host, New sandbox, New container and the template editor. Labels can repeat, and
  clearing the field removes one. Hosts, templates, commands and approvals still use only the name. Labels are included
  in Export & import.
- **Deleting.** A recipe's page lists the hosts that use it, including suspended ones and those a session owns, and says
  to delete them in Hosts. If Delete is refused, the message names every host that blocked it, even ones the page did
  not list yet.
- **Smaller disks.** The editor shows both sizes before you save and says what follows. After the save, the recipe's row
  says it isn't ready and why, next to the existing Rebuild snapshot button, whose help now says that it bills. Add
  host, New sandbox and quick launch shortcuts refuse such a recipe with the same reason. The old snapshot stays until a
  rebuild succeeds, so making the disk larger again also works.

## Things you should know

- The host list on a recipe's page comes from what the app already knows, so it can be a few moments behind. It never
  disables Delete. The helm checks again and decides.
- The helm checks for hosts when Delete starts, and again just before the recipe goes. Nothing new can be created from a
  recipe while it is being deleted, so the second check is a safeguard I don't expect anyone to hit. If it did refuse,
  the recipe would stay but its snapshots and images would already be gone, so it would need a new, billed build. It
  worked that way before this plan too. If the cleanup had also taken more than 20 seconds, you would see the hosts only
  on pressing Delete again.
- Add host used to accept a recipe whose disk was too small, register the host and then fail its setup. The helm now
  refuses at Continue, before anything is created, and checks again at Create in case the snapshot has grown since.
  Running setup again on an existing host skips the new check, because that host keeps the disk it was made with.
  Setup's own check still applies.
- While a rebuild for the smaller disk is running, new sandboxes from that recipe are still refused. They work once it
  succeeds. If it fails, the old snapshot and the refusal both stay.
- In the session launcher, the reason beside an unavailable recipe or container host can quote a host's own output. It
  is now drawn so that right-to-left text in it cannot reorder the words around it. Screen readers get the same words.
- Two findings that were waiting in the review feedback queue are fixed and removed from it. Both were about code this
  plan changed. One was Add host's missing refusal, described above. The other was that Add host's hover help drew the
  recipe's name without the protection against reordered text. Nobody could have noticed that one, because recipe names
  allow only plain letters, digits and hyphens.
- No real sandbox was built or launched, since the plan excludes provider spending. The tests use a fake helm and a fake
  Tensorlake.

## Open questions and possible follow-ups

- **A right-to-left host name can still jumble a line in the template editor's Host list.** That list lacks the
  protection described above. It was like this before the plan, and I left it because nothing in the plan touches that
  list.
- **The Tensorlake docs page does not mention any of this.** Code plans may not edit docs pages, so labels, the host
  list and the disk note wait for the next docs refresh.
- **The screenshot comparison tool's own test fails.** It expects every reference screenshot to be on a list, and 51 are
  missing. They were missing before this plan, whose own scenes are listed. Until they are added, the tool that lays our
  screenshots beside the old app's refuses to run. I left it because the entries come from earlier work, mostly the
  direct-agent and voice screens.

What this step taught us about the wider effort, bringing disposable environments and Tensorlake to v1:

- **Tracking whether a recipe is ready separately for Tensorlake and for each container host** held up again. A disk
  that is too small is one more reason a recipe can't be used on Tensorlake, separate from whether its snapshot is out
  of date, and container hosts are unaffected.
- **Creating and launching** now give the same answer everywhere when a recipe's disk is too small. Add host was the
  exception this plan found: it builds a missing snapshot itself, which New sandbox does not, but it never replaces one,
  so it needs the same refusal.
- **Which agents a recipe has** is still open. The launcher offers every agent, whatever the recipe installs. Nothing
  here answers that, and installing a missing agent still needs your decision on trust and cost.

This was the last planned piece of Wave 2, the part of the effort about recipes and creating sandboxes. One idea in that
wave still has no plan: offering only the agents a recipe actually has. I suggest planning Wave 3, the launcher polish,
on its own next, as separate plans for the launcher's layout and for how templates choose where to run. I would not add
Wave 4, the Settings rework and setup wizard, to that sitting. This plan and the previous one both added notes to
Settings → Recipes and New sandbox, and it is worth using them for a while before reworking Settings around them. I see
no reason to stop or change direction.

## PRs

- [#5917](https://github.com/scode/farhelm/pull/5917/changes) adds the editable recipe label.
- [#5920](https://github.com/scode/farhelm/pull/5920/changes) lists the hosts that keep a recipe from being deleted.
- [#5921](https://github.com/scode/farhelm/pull/5921/changes) explains a recipe disk too small for its snapshot.

## Checks run, reused and skipped

All test runs were recorded on Linux with at most four tests at a time and no retries. The final code is `5f0f0452`.

Run on the final code, or on code that differs from it only in comments:

- `cargo clippy --all-targets --locked -- -D warnings` and `cargo clippy -p farhelm --bins --locked -- -D warnings`
  passed.
- `python3 scripts/check-gui-goldens.py --update`, which draws every reference screenshot again: passed (run
  `b41653a5-83c0-446a-8504-1c80f08ada4e`). The stack adds three scenes and changes five, each in both themes. I looked
  at every new or changed picture.
- `cargo nextest run -p farhelm-proto -p farhelm-helm -p farhelm-gui --lib`, filtered to the recipe settings, launcher
  and Add host tests that show the words changed last: 236 passed (run `95c15f2a-1dfa-4fa3-ade5-dfefdd504f4b`).
- The same command, filtered to the helm's Add host tests: 49 passed (run `0b23afff-a542-46ae-b433-1ba5b2f26cdb`). I ran
  them again because the linter first refused one line in a new test there.
- `cargo fmt --check`, `dprint` on the changed Markdown, `python -B scripts/check-test-sleeps.py`,
  `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check` and `python3 scripts/check-agents-md.py` passed.
- `python3 -B scripts/test-gui-screenshot-batch.py` failed because 51 reference screenshots are missing from its list.
  All 51 were missing before this plan (see the follow-ups).

Reused:

- The same command, filtered to the protocol, the helm's recipes, snapshot builds, provisioning and HTTP contract, and
  the app's Settings, hosts and launcher: 3,187 passed at `58e60c05` (run `c1a53b0b-94c4-4598-9a99-ceafaf750f78`). After
  that run, four things changed: Add host's second check, how Add host draws its recipe help, which file holds the disk
  wording, and three pieces of wording.
- The same command, filtered to the tests around the first three of those changes: 421 passed (run
  `3ca69a32-d122-40aa-be03-f24a5293ec4a`). Only the three pieces of wording and the test line the linter refused changed
  afterward, and the runs on the final code cover them.

Eleven earlier recorded runs failed and are kept. All eleven came from mistakes in new or adapted tests, or from my
rebuilding during a run. None is a flaky test:

- Seven failed on mistakes in tests this plan was writing or adapting (runs `d3bc7b9c-89e1-4a47-a9d7-4320fa3e1eeb`,
  `12718e0a-7597-4221-a457-bd6a1a859903`, `67ba6a4b-e6cb-4b6e-8e14-915383b838d2`,
  `ec3d326b-9a06-4436-ba2b-b00273046447`, `4e1cffee-7def-4037-97b0-d286daffb093`, `f015c05a-7cbd-4fa9-8775-312eca8e69dd`
  and, for a screenshot scene, `46374c20-2b6c-4e5d-a63e-372c2d68ed64`).
- Three did not compile because of a mistake in a new test (runs `36733a38-b0db-4bb9-a1be-d1d29cce6b7e`,
  `2a0b82f8-81e2-4a9b-9143-5251d99c87a6` and `d222e91a-3c83-485b-8cfa-e09ed474eba6`).
- In one, 58 tests could not start because I rebuilt the test program while it was running. In the same run, one other
  test failed on a mistake in the test (run `f1f7b84f-7911-4cab-8312-b3ce848c58a1`).

I also stopped several runs myself when a fix made them pointless. They are not counted as evidence.

Skipped:

- The rest of the workspace and the end-to-end tests. The supervisor and its protocol did not change, and the app's
  handling of the new refusal is tested against the same reply file the helm is.
- A real Tensorlake sandbox, which the plan excludes because it costs money.
- A macOS run. Nothing here is specific to macOS, but nobody has looked at the new rows on a Mac.

## Review gate

- **Code review.** Opus 5.5 at high effort reviewed each PR, and every finding was fixed. The ones a user would have
  noticed: a pasted label with a line break was silently joined up instead of refused, and a delete refused after you
  closed Settings left raw data on the recipe's row instead of host names.
- **Spec review.** Each PR was reviewed, and the fixes to the label and delete PRs were reviewed again. The review of
  the disk PR found that Create did not check the snapshot's size again, which is now fixed. The review of the whole
  stack covered that fix and found one small thing, wording kept in the wrong file. I corrected that in the PR without
  another review, since the words and behavior did not change. The three wording fixes below were closed the same way,
  because no rule quotes them. Nothing needed a decision from you.
- **Wording review.** Gemini 4 Neon at high effort suggested three fixes, all applied: a refusal over a single host no
  longer says "hosts", the note that the host list can lag is plainer, and the disk refusal also names the free way out,
  a larger disk.

### Landing

#### What else landed

This was the only plan in its round. Since it branched, main had gained the folding of finished commands (#5915) and a
simpler header (#5916) and a moving activity line (#5918, #5919), all in the direct session pane, plus two planning
changes. None of it touches recipes, hosts or the launcher, and the landing found no interaction with this plan. The
rebase had one conflict, in the index of the review feedback queue, where both sides had removed entries. All the
removals stay.

#### The landing's reviews

The spec review ran again on the rebased stack, split between three reviewers. Two were clean. The third found one
missing entry in a module's list of the rules it carries out, fixed below. After the two fixes below, a fresh reviewer
checked them, and that review was clean. A separate review read the code against the plan and against what main had
gained. It found no bug that should hold the landing. The landing monitor also looked at the three new scenes and the
Delete question.

#### Fixes the landing made

- The two lists of hosts in the recipe editor, the one shown before Delete and the one shown after a refusal, are now
  announced as lists, so a screen reader can say how many hosts there are. The tests check this. Nothing looks
  different.
- The Settings module now declares the rule about the recipe row's readiness line, because the words for a disk that is
  too small live in one of its files. This only affects which rules a later reviewer is told to read.

#### Left for later

- **The advice for a disk that is too small can name a button that isn't there.** Add host, the session launcher and the
  recipe editor say to choose `Rebuild snapshot`. After a failed or interrupted rebuild that button reads `Retry`, and
  while a rebuild runs there is no button. The advice is still right about what to do. The landing monitor left it
  because new wording in the app needs its own wording review.
- **The session launcher tells you to go to Settings → Recipes for this problem but often has no button that takes you
  there.** The button appears only when the launcher is offering to build a snapshot for some recipe that has none yet.
  The spec asks for it only when a snapshot is missing, so offering it here too is a product choice, which is why the
  landing monitor left it.
- **A recipe whose disk is too small says so twice in its row.** One warning belongs to the snapshot and the next to
  readiness, and both name the same two sizes. The spec asks for both lines, so merging them is a product choice, and
  the landing monitor left it.
- **Add host can still register a host that then fails its setup in one rare case.** It happens if you make the disk
  smaller while a build for the larger disk is running, and then add a host before that build finishes. The new check
  compares the disk only with a snapshot that is already finished. If there is none yet, or the old one is small enough,
  it lets the host through, and setup then waits for the running build and fails because its snapshot is too large. To
  repair the host, keep the recipe at the smaller disk, rebuild its snapshot and run setup again. Making the recipe's
  disk larger does not help that host, because it keeps the size it was added with. The landing monitor left it because
  closing it means deciding what Add host should do while a build is running.
- **The screenshot comparison tool's own test still fails.** The executor counted 51 pictures missing from its list. It
  is 55 now, because the direct session work that landed since then added scenes. None of the 55 come from this plan.
  The landing monitor left them because the entries belong to earlier work.

The rest of the executor's report still stands.

#### Checks

Checks run now, on Linux. The first group ran on the plan's rebased code (commit 0c1bbfde), before the two small fixes
above.

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`: 4825 passed and 4 were skipped
  (run 599ae99f-008c-4dc9-9225-0144586226ab).
- The whole protocol, helm client and helm library suites,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-helm-client -p farhelm-helm --lib`: 2828 passed and 3 were
  skipped (run 69d82ea1-0068-4c76-91a4-489df308c82e). The skipped tests in both suites are ignored by design.
- `python3 scripts/check-gui-goldens.py` drew every scene of the app, and all matched the plan's pictures (run
  0a4ca0d0-5ea6-4221-966d-358edbf15654).

The second group ran on the code that landed (commit 34d62c8e).

- The Settings and Hosts tests of the desktop app: `cargo nextest run --locked -p farhelm-gui --lib`, filtered to those
  two areas: 723 passed (run 85ccb78b-2a6b-4836-a526-752a8d169cf4).
- `python3 scripts/check-gui-goldens.py --scene 'settings-recipe*'`: all the recipe scenes still match (run
  0c752ab8-4bca-4f02-a45f-effb7164a395).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py` and
  `dprint check` on the changed Markdown files passed.

`python3 -B scripts/test-gui-screenshot-batch.py` fails, as the report says and for the same reason. See "Left for
later".

Skipped:

- The supervisor and end-to-end tests. The plan does not change the supervisor or its protocol.
- A real Tensorlake sandbox, because it costs money and the plan excludes it.
- A macOS run, because the landing's checks run on Linux only. Nobody has looked at the new recipe rows on a Mac yet.
- On-demand CI. Landing does not require it.
