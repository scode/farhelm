## What this was about

Eleven findings from code reviews, none from a user, about containers and the machines that hold them. In each one
Farhelm either left you stuck, hid why something failed, or said something that wasn't true. You settled ten of them on
2026-12-24, with "Fix all, and let a container host's address change", "Fix them all" and "Fix all". The eleventh, the
image save, was recorded without asking you, because the spec already required the new behavior. All eleven are fixed:

- **A container host whose machine is gone could never be removed.** Its containers and recipe images blocked Remove,
  and Farhelm could not delete them because the machine was gone. That also blocked deleting its recipes and importing a
  configuration. Now Remove still refuses at once, Farhelm then checks the machine, and if it can't confirm that it is
  the recorded one, it asks whether to **Forget this host**. Forgetting drops the host, its containers and Farhelm's
  record of its images in one step, or nothing at all.
- **A container host's address could not change while it held anything.** It can now, once Farhelm has confirmed that
  the new address reaches the same machine and account. If SSH needs a password or a host key accepted, the question
  shows in the app.
- **Uninstall found out about containers only at its last step,** with Farhelm already gone from the host. It now
  refuses before it changes anything there.
- **A stopped container waited for Farhelm to be connected on its host** before it was started again, though starting it
  only needs Podman. It now starts, and offers Resume, as soon as that host's Podman answers.
- **That one automatic start was used up when the container's host was busy,** and the container stayed stopped. Now it
  is tried again at a later check.
- **A container that was created but did not start** showed advice to use Resume. It now shows Podman's reason.
- **One image save that Farhelm could not confirm** kept every other unused image of the recipe on the host. The others
  are now cleaned up.
- **"None found" in Settings → Containers** could cover hosts that Farhelm had not asked. The list now names them as not
  checked. If reading the list fails, the error names the host.
- **A recipe's line for an unavailable host** promised a renewal at the next launch. It now says why the host is
  unavailable.
- **An edited container recipe looked ready.** The host's line and the launcher now say "Changed since this image was
  built; rebuild to apply".
- **An image Farhelm built was accepted as a recipe's base,** and Farhelm could later delete it. It is now refused, and
  so is an image you built on top of one. A recipe that already uses such a base goes on working from its built images
  until its next Rebuild, which is refused.

## Things you should know

- **Forget is offered only after Remove was refused,** and only when a fresh check, which takes up to 10 seconds, could
  not confirm the machine. The question says which of three things Farhelm found: no answer, a refused sign-in or host
  key, or something that answered but could not be confirmed as the recorded machine and account. It lists the
  containers and recipes, starts on Cancel, and shows even with **Remove hosts without asking** on. On confirmation
  Farhelm checks once more. If the recorded machine answers by then, if what the question listed has changed, or if
  other work is running there, nothing is forgotten. Something that answers but still can't be confirmed as that machine
  does not stop it.
- **Forget can hit a machine that is only switched off or out of reach.** Its containers' sessions then leave Farhelm
  for good, and adding the host again does not bring them back. If the machine is running, agents in those containers go
  on, with the credentials Farhelm gave them. You accepted both in planning, and the question says so.
- **Often nothing more appears after Remove's refusal.** That is so if the recorded machine answers, if the check fails,
  or if you press a key or click anything while it runs. Farhelm does not say which. The refusal stays on screen. It
  ends with "If that machine is gone, Farhelm may be able to forget this host with everything recorded there. It is
  checking now. If it does not ask you about that, choose Remove again."
- **Where Forget differs from the plan's outline.** While the check runs, the host does not show as busy, because that
  would have cleared the refusal and blocked a second Remove. A machine that accepts the sign-in but opens no session
  counts as "could not be confirmed". Farhelm also refuses to forget a host while one of the listed recipes is being
  deleted. There is no reference picture of the question, because adding one means publishing an image; tests check its
  words and layout.
- **A host that Farhelm has no recorded machine for** can't change its address while containers or images refer to it,
  because there is nothing to compare the new address with. Farhelm records the machine when it checks a host for
  Podman. Such a host can be forgotten only while it does not answer or refuses the sign-in.
- **For a host that containers or images refer to, a new address is refused at once while other work, such as a setup or
  update, runs there.** For other hosts the change waits, as before. The plan chose the refusal, because one after a
  long wait would reach nobody.
- **Escape in the sign-in question under the address cancels only that question** and keeps the typed address, as in Add
  host. My first version closed the field and lost the address; a spec reviewer found it.
- **After an address change Farhelm tries at once to reconnect the containers on that host** that are not connected. The
  plan didn't ask for it. Without it they could stay unreachable for 45 seconds or more.
- **Uninstall has one gap left.** A container that is registered after the last check, in the moments while the
  uninstall runs, still makes the run fail at its last step, with Farhelm already gone. The host then stays listed
  without Farhelm, and Uninstall is refused until that container is cleaned up. To close the gap, Farhelm would have to
  refuse new containers during an uninstall. The plan kept the check at the last step for this case and did not discuss
  refusing new containers. I left it so and added the gap to the rule (R-3ZEX9).
- **"None found" never appears in the leftover list while any of your hosts has no working Podman and nothing recorded
  on it.** That host is always named under "Not checked". On a Mac this is always so, because the Mac itself has no
  Podman that Farhelm could ask. The plan accepted that for hosts without Podman. Right after Farhelm starts, the list
  can also name hosts that show as ready above it, until you press Refresh. I also made it name hosts that you added, or
  gave a new address, after the list was read.
- **Farhelm notes the unconfirmed image save as soon as it meets it,** and reports it after it has cleaned up the other
  images. The plan had both at the end. If a later image had then failed, the note would have been lost, and with it the
  question that lets you delete the recipe anyway.
- **In the launcher, "Preparing" now comes before an old image's reason.** Settings → Recipes still shows them the other
  way around. You already decided to fix that (`recipe-line-hides-running-preparation.md`, still pending), and this work
  did only the launcher's half, because its own rule needed it.
- **I also settled a twelfth finding.** The rule that lists which actions may answer "started" and finish later left out
  uninstall and most sign-ins. This work had to edit that sentence and would have made it more wrong. You had decided on
  2026-12-24 to correct it, so #6242 does (`trailing-r-jc44e-omits-uninstall-and-ssh-202-handoffs.md`). No behavior
  changes.
- **I removed an entry from "Plan decisions to revisit" in `TODO.md`:** "Revisit leaving a container host stuck when its
  Tailscale name differs from the saved one". While landing `trust-stays-with-its-machine`, the landing monitor decided
  for you that renaming the machine in Tailscale is an acceptable way out, and noted it there for you to look at again.
  With #6242 you can save the name that Tailscale uses instead. A host that Farhelm has no recorded machine for stays
  stuck, as described above. Turning a host's Tailscale setting on or off is still refused while containers or images
  refer to it.
- **Rules that differ from what you approved.** Four approved texts changed. "None found" now says which hosts count as
  asked (R-TV9YX). The error for an unreadable list names only the first of several failing hosts, so you find the next
  one after fixing it (R-DNXMR). The sign-in question under an address says what Escape does (R-VJ0D4). Forget also
  refuses while a listed recipe is being deleted (R-6MRBP). Two routine changes on the plan's list have other words than
  it planned: which hosts are asked for leftovers (R-ABRRK), and when an address change answers that the host is busy
  (R-MBSGY).
- **Rules I changed that are not on the plan's list:** the uninstall gap (R-3ZEX9), the order of uninstall's checks
  (R-YWXCQ), when Farhelm starts a fresh round of connection attempts (R-DG7E9), that Forget, like Remove, can go ahead
  while a sign-in is waiting (R-7G71N), and that "started" can also mean that a sign-in is waiting for you (R-JXQ38). I
  also shortened the details of two rules, because the file they are in was over its size limit, taking out only what
  their summaries already say (R-JC44E, R-T9M0P).
- **I didn't try any of the fixed cases against a real container host.** What is said here about them comes from tests
  with a scripted Podman and SSH, and from reading the code. The repository's own test with a real Podman passes on the
  code as delivered. It shows that the ordinary life of a container still works, with Podman on the same machine as
  Farhelm: create, the automatic start after a stop, Delete and image cleanup. It covers none of the cases fixed here,
  such as a start while Farhelm is not connected on the host, a container that fails to start, Forget, the address
  change or Uninstall.

## Open questions and possible follow-ups

Nothing here blocks approval. None of these has a TODO entry or a finding of its own unless it says so.

- **For the landing: `trust-stays-with-its-machine` landed after this work started and says the opposite of #6242.** It
  made Farhelm add, when it refuses a new address for a Tailscale host with containers, that renaming the machine in
  Tailscale makes the host reachable again. The product rule R-S6JK2 and its changelog entry
  (`tailscale-assigned-names.md`) also say that the address can't be corrected. With #6242 it can, once Farhelm has
  confirmed the machine. When the two are put together, that advice should stay only where the change is still refused,
  and the rule and the entry need the same correction. I left this to the landing, because these PRs are not moved onto
  a newer main before delivery. Git may not show all of this as a conflict. Two more rules (R-7D4YH and R-HMJBJ) were
  changed on main too and need both plans' words, as the plan says.
- **A container whose own start program exits at once still gets the wrong advice.** Podman reports no error there, so
  Farhelm says "the container is exited; use Resume if it was stopped or paused", and then removes the container. That
  is older than this work, and the plan kept those words. A one-line fix would drop the advice. If you want it, it needs
  a TODO entry.
- **A recipe's host line can contradict itself in one rare case:** Farhelm was stopped halfway through a build, and the
  recipe was edited after that. The line then says "Not built; builds on first launch" and also "Changed since this
  image was built; rebuild to apply". The first half was already wrong there. I left it, because it takes both events.
- **Containers can still appear during an uninstall,** as described above. I left that because closing it needs your
  decision: launches on that host would wait or fail while the uninstall runs. I'd leave it.
- **A click in a host's or session's menu can do nothing.** Farhelm ignores a click on something that it has not shown
  yet; that is a rule (R-G9KB0). But for Remove and Re-run in a host's menu it compares everything it knows about the
  host. So a click is also ignored when something changed that the menu doesn't show, in the last few hundredths of a
  second before it: for example when an unreachable host starts its next connection attempt. The menu stays open, and a
  second click works. The end-to-end test ran into this. Stop, Replace, Delete and Clone in a session's menu have the
  same check, over everything known about the session; no failure there is recorded. This is older than this work (#4849
  for the host menu). I changed only the test, because comparing just what the menu shows is a change of its own. If you
  want it, it needs a TODO entry.
- **One internal rule was already untrue before this work** and still is. It says that only Retry starts a host's
  connection again after Farhelm's own code for it crashed (R-2K0SM). In fact Resume, setup and any change to the list
  of hosts do that too. A spec reviewer noticed it. The behavior is fine; only the sentence is wrong. I left it because
  it is not among the rules you approved for changing, and this work neither caused it nor relies on it.
- **Some pages of the user docs are now out of date,** such as the ones that say a container host can't be retargeted. I
  left a note for the next docs refresh (`website/docs-notes.d/container-host-changes.md`), because work like this may
  not edit those pages.

## The PRs

- [#6234](https://github.com/scode/farhelm/pull/6234/changes): a failed container start shows Podman's reason, a failed
  leftover list names the host, and an image Farhelm built is refused as a recipe's base.
- [#6235](https://github.com/scode/farhelm/pull/6235/changes): image cleanup goes on past a save that Farhelm could not
  confirm.
- [#6236](https://github.com/scode/farhelm/pull/6236/changes): the leftover list names the hosts it did not ask.
- [#6237](https://github.com/scode/farhelm/pull/6237/changes): a recipe's line says why its host is unavailable.
- [#6238](https://github.com/scode/farhelm/pull/6238/changes): an edited recipe says that its image is older.
- [#6239](https://github.com/scode/farhelm/pull/6239/changes): a stopped container starts as soon as Podman answers.
- [#6240](https://github.com/scode/farhelm/pull/6240/changes): the automatic start is tried again after the host was
  busy.
- [#6241](https://github.com/scode/farhelm/pull/6241/changes): uninstall asks about containers first.
- [#6242](https://github.com/scode/farhelm/pull/6242/changes): the address of a container host can change.
- [#6243](https://github.com/scode/farhelm/pull/6243/changes): Forget this host.
- [#6307](https://github.com/scode/farhelm/pull/6307/changes): the end-to-end test presses a host's menu item again when
  the app ignored the press. Tests only.

Each but the last settles its findings in the review queue and has a changelog entry. The finding about the gone machine
is closed by #6243; #6242 is the first half of it. #6239 also takes a test that it replaced out of another open finding
(`no-further-dial-tests-look-too-early.md`). The PRs were not moved onto a newer main during the work.

## Checks

Run now, on a rented Linux machine, through the test recorder.

- All unit tests of the desktop app's interface: 5367 of 5368 passed (run `70ce2217-df29-4efc-856c-cf16b58f1b5c`). The
  other pressed the wrong key in Forget's question; I fixed the test. After that I ran the tests of the hosts, settings
  and sign-in screens again, on the code as delivered: 787 of 787 passed (run `2eb4f826-6f70-4045-a7af-050750042098`).
  19 tests that only run on request were skipped.
- The helm's tests in the areas this work touches (containers, recipes, hosts, SSH, setup, session launches and lists,
  storage): 1466 tests, all passed (run `516d6971-c23c-4c0a-a924-30532c7a7194`).
- All tests of the protocol and of the app's connection to the helm: 525 tests passed and 1 was skipped (run
  `01654fab-6541-4166-976d-90dc902d7fb2`).
- The end-to-end test with a real Podman, `podman_environments`, on the code as delivered: its one test that runs by
  default passed (run `e38d52f4-5051-4b90-9e63-18074892855b`). Its variant over a real SSH connection only runs on
  request, on a machine set up for it, and was not run.
- The real app end to end, `python3 -B scripts/gui-e2e-smoke.py`: passed with the test as delivered (run
  `bd0b445c-eb4b-4968-8334-2f877b50e8cb`). One of its 49 steps, paste, is always skipped there, because the test desktop
  gives the app no clipboard.
- `cargo clippy --locked --all-targets -- -D warnings` on everything except the desktop package, outside the recorder:
  no errors. The same for the protocol, the helm and the app on the code of each PR alone: no errors. All of that covers
  the code as delivered: after the last run only one test of the app changed, and I ran the app's part again.

Run now, outside the recorder, so without run ids: `cargo fmt --all --check`, the test sleep check, the changelog format
check, `python3 scripts/check-agents-md.py` and `python3 -B scripts/spec-for check`. No errors.

Reused: the comparison of all the app's reference pictures, `python3 scripts/check-gui-goldens.py`, on this machine:
nothing that is still there looks different (run `7cc8436d-ef81-44f1-a39a-8e45b86e0dc5`). It ran before the wording
changes from the text review and before the fix to an SSH error's punctuation; none of the changed words is in a
reference picture. Two pictures, of the menu of a container waiting for its host, were removed because that state is
gone.

Earlier runs, all during this work:

- The container tests of #6234 alone: 129 of 129 passed (run `fb3b9ff5-1a7d-45f9-b63d-7396c9b2263f`).
- The helm's tests on a version without #6243: 1 of 1425 failed (run `73a5857f-cce8-4087-9275-cb7bb77b6d5e`). That was a
  fault in the new code: the internal error named under "Review gate". A reviewer found it at the same time.
- Two rounds of the unit tests before the last. Everything that failed was a new test, and the faults were in the tests,
  with one exception: one failure also showed me a doubled period in an SSH error, now fixed. The app: 10 of 5368 failed
  (run `02a26a42-1d88-4602-b736-875d6b5b1fd1`), then 1 (run `731da5fa-98b8-4d4b-b53e-31fd32454a3a`). The helm: 1 of 1466
  failed (run `e8e44ea0-e7cb-4ef0-a3d5-2594a7a7c067`), then 2 (run `2c9f96ff-59ae-44b1-98d4-d579989d1982`).
- The end-to-end run in those two rounds: it passed in the first (run `626d30a5-ab18-4b7c-96c5-3de376fac9b3`). In the
  second, and in a repeat after it, one of its 49 steps failed because a click in a host's menu opened no question:
  Remove the first time (run `d0d8712c-7822-431c-b6b3-488e8eb14f65`), Re-run the second time (run
  `06e991e1-16c9-4232-8c50-2600b5b46406`). I then repeated the two steps. Re-run failed once more (run
  `c10af6ee-d2d7-4306-85cc-0f6c2a25b650`), and then, with a log of the menu, Remove did (run
  `e9d39cf4-2e0b-4473-9779-5aabbe0de2e2`). The log shows that the app ignored that click because the made-up host's
  count of connection attempts had just gone up. A later log shows the same for Re-run. The version before this work has
  the same check and its hosts change as often. It passed the same steps, because no click happened to fall into such a
  moment (runs `15f1cb6b-1f3c-48bc-bc16-3adfcdc4b6de` and `d959467e-eb87-4658-a658-a5b02dcc29f9`). #6307 makes the test
  press again. With it, Re-run's step passed 170 of 170 and Remove's 25 of 25, with 6 ignored clicks that it pressed
  again (run `5ad0c007-175e-468b-8375-8593cfa0567e`). The details are in `FLAKES_ARCHIVE.md`.
- One helm run was stopped while it was being built, because the code had changed (run
  `1d4c16eb-e2e2-4aeb-b50a-ee8ecb8d1f1a`). Earlier lint runs found compile errors in new code, all fixed. One more lint
  run failed because the rented machine reused an outdated build of a library; it passed once that was rebuilt.

Not covered: nothing was tried on a Mac or over a real SSH connection, none of the fixed cases was tried with a real
Podman, and nobody looked at the running app. The end-to-end run uninstalls and removes hosts that hold no containers;
it touches none of the other new behavior. Forget's question has no reference picture.

Skipped: the other tests of the supervisor and the command line, because nothing in them changed, and the helm's 964
tests outside the areas above.

## Review gate

- **Code review** (Opus at high effort, fresh context): eleven reviewers, one per PR. The most serious findings were in
  #6242 and #6243. A new address was refused with an internal error instead of the reason when the recorded machine
  changed during the check, and the check before Forget crashed on a host that has no recorded machine and prints more
  than 64 KiB at login. Both are fixed. So are the others, except for two that I left as they are: the contradictory
  "Not built" line and which reason Settings → Recipes shows first, both described above. No code reviewer has read what
  came after: the fixes themselves, Escape in the sign-in question, the order in the launcher, the wording changes, and
  repairs of new tests. The fixes include new behavior: reconnecting containers at once after an address change, asking
  for containers a second time at the end of Uninstall's confirmation, and naming hosts added after the leftover list
  was read. Tests cover the new behavior. In #6307 the reviewer objected that a test that silently presses again could
  hide a real fault, so it now fails if the app ignores a click although nothing had changed. The same reviewer checked
  that rework. No one has reviewed the few comments I corrected after that.
- **Spec-compliance review**: reviewed, fixed, and the last review is clean. All reviewers were new to the work (Opus).
  #6235, #6237 and #6307 change no rule and had no review of their own. The other eight had 22 reviewers between them,
  because the reading was split up. Four more read what had changed after that in #6238 and #6239, four read the whole
  stack, and one read the changes since then, the new wording among them. They found two places where the app did not do
  what a rule says: Escape in the sign-in question threw away the typed address, and the launcher put an old image's
  reason before "Preparing". The other findings were rules or comments that didn't match the code. All of that is fixed,
  except the old sentence named above (R-2K0SM). Nothing needs your decision.
- **User-facing text review**: Gemini 4 Neon at high effort read the new words once and had 16 suggestions. I took
  twelve of them, some only in part: for example "timed out" instead of "no answer in time", "build containers" instead
  of "helpers", and Forget's question now says "Farhelm will remove this host…" instead of "The host leaves Farhelm". I
  left four. "Not checked:": the suggestion to say "refresh to check again" would be untrue for a host without Podman.
  "Changed since this image was built; rebuild to apply": the reviewer objected that the launcher has no Rebuild button
  (it is in Settings → Recipes), but these are your words. "host 2 is busy…" shows an internal number instead of the
  host's name, now also under the address field and in Forget's question. That and "Forget …: Not started: …" are older
  words that other actions share. The last spec reviewer checked that no rule depends on the old words, but no one has
  reviewed the wording again.

### Landing

#### What else landed

Five plans landed together in this round. `direct-approvals-show-the-action` (#6247, #6249 to #6251, #6270, #6272 and
#6276) came before this one. `files-arrive-whole` (#6281 to #6290), `template-editor-refuses-bad-values` (#6302 to
#6305) and `direct-transcript-reads-right` (#6246, #6248, #6252, #6269, #6271, #6275, #6278 and #6279) come after it.
None of them touches what this plan changes.

Main had gained more than 80 changes since this plan was built, and I read them against it. These met this plan:

- **Tailscale names** (#6157). This is the point the report left to the landing. Main told you, when it refused a new
  address for a Tailscale host with containers, to rename the machine back in Tailscale. With this plan the address can
  change, so that advice would have been wrong. It now appears only where the change is still refused: for a host whose
  machine Farhelm has never recorded. I corrected the product rule (R-S6JK2) and the changelog entry to say the same.
  All of this is in #6242.
- **Refusals about a host in use** (#6157 too). Main and this plan had both reworded them. They now use main's full
  sentences with this plan's words, for example "This host still has a container to delete first: ..." (#6241).
- **The list of leftover containers** (#6233). Main keeps focus on the row you chose, and this plan names the hosts that
  were not asked. Both are in the merged screen and rule (#6234 and #6236).
- **Deleting a saved credential** (#6256). Main and this plan each added a question to the same list of questions that
  always appear. Both are in it (#6243).
- **Containers whose setup never finished** (the sandbox setup work: #6190, #6194, #6207, #6218, #6233 and #6245). Main
  made Farhelm leave such a container alone, and this plan starts stopped containers in more cases. Both hold: Farhelm
  still never starts an unfinished container by itself.

The other changes don't conflict with this plan: chat input and permission answers, restarts, bulk actions and menus,
Delete and Stop, New session and templates, host updates, closing tabs, dictation, conversation history, export and
import, and tests and docs. The rest was bookkeeping of plans.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no broken rule and nothing that needs a decision from you. All four found the
same mistake, and it was mine:

- **Two refusals had a doubled full stop in the middle.** Main's sentences bring their own full stop, and this plan's
  text added another. You would have seen it when you remove a container host that is still in use, and when you
  uninstall from one that isn't connected. One test had expected the wrong text, so it didn't catch it. I corrected both
  refusals and that test, and made a second test fail if it happens again (#6243).

On their advice I also corrected two open review findings (#6238 and #6243) and one comment in the code. The plan had
settled part of one finding, and the other quoted words that it changed. Both stay open.

The merge changed on-screen messages, so I ran the wording review on them again. It had four suggestions, and I took two
of them. "Clean them up on this host first" is now "Clean them up first", because there is nothing on the host itself to
press (#6243). The refusal for a host whose machine was never recorded, with its advice about Tailscale, is worded more
plainly (#6242). I left the other two as they were: the text about forgetting after Remove, and the one after Uninstall.
The suggested words promised that you can forget the host, but Farhelm offers that only when its check can't confirm the
machine.

Two new reviewers read the correction of the full stops and found nothing wrong. No one has reviewed what I changed
after that: the new words of the two refusals, the comment, and the two open review findings.

#### What changed in the report

- The first follow-up, "For the landing", is done, as described above.
- The report says that a host without a recorded machine stays stuck. That is still so, but for a Tailscale host the
  refusal now also says that renaming the machine back in Tailscale can make it reachable.
- Its results "on the code as delivered" are from before the rebase onto a newer main. The results below are from after
  it.

#### Leftovers

The executor's other follow-ups still stand, with the reasons given in the report. So does its warning that none of the
fixed cases was tried against a real container host.

From the landing's reviewers. I left all of these alone:

- **A container you deleted can start again if the deletion failed.** If Podman stops the container but can't remove it,
  Farhelm's next check can start it again. The container still shows as being deleted, with Retry, and Retry answers
  that it is busy while that start runs. A reviewer found this in the code; nobody has seen it happen. Most of it was so
  before, but this plan makes it a little easier to reach, because a start no longer waits for the container's host to
  be connected. The fix looks small. I left it because it changes when containers start and needs a test of its own.
- **A host that answers, but has no working Podman and no recorded machine, can't be removed, moved or forgotten** while
  containers or recipe images refer to it. The way out is to get Podman working there again, so that Farhelm can record
  the machine and delete what is on it. I left it because the rule you approved says so (R-S6JK2).
- **One new test proves less than it says.** It should show that a late answer from Podman can't bring back a host you
  removed, but in the test that answer never arrives. I left it because the reviewer found no fault in the code.
- **Six open review findings still quote old words or call this plan "planned".** I left them because what they report
  is still true.

#### Checks

Checks run now, on the five plans of this round together. What lands is the content of commit c269710b. Merging gives
the commits new ids. The first full set of checks ran on commit d1b61f48, all five plans rebased onto the newest main.
After it, the landing made the small fixes that the notes of these plans describe: an empty box over the terminal while
a recording uploads, and two refusals with a doubled full stop in the middle. So I ran the lints and the unit tests that
these fixes touch again, on commit f6110a3f. After that only words changed: two refusals about container hosts with the
tests that quote them, a comment, and two open review findings. One test also got a check for doubled full stops. So I
ran the helm's unit tests once more, on c269710b. The end-to-end tests and the reference pictures from before the fixes
still count, because the fixes don't touch what they cover.

On the test worker (Linux on arm64):

- On f6110a3f, with the fixes: `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- On f6110a3f: the desktop app's unit tests, `cargo nextest run --locked -p farhelm-gui --lib`; 5623 passed, and the 19
  others are ignored by design (run c4cf9adc-0e7f-4bc8-9e2c-fe12e1a2237e).
- On commit 3e0188cf, which has all the fixes but not the last change of words: the two suites that drive the real app,
  `scripts/test-worker/test-worker.sh gui smoke lifecycle`. 48 of 49 steps of the first passed, and the step that pastes
  is always skipped on Linux (run 14c650ad-258d-470d-a5a3-c6f02d89a315). The second, which starts, updates and ends the
  app, passed (run afe72f47-6705-47b6-88c1-05a91eca3f37).
- On c269710b: the helm's unit tests, `cargo nextest run --locked -p farhelm-helm --lib`; 2496 passed, and the 2 others
  are ignored by design (run fce200f4-87f4-4ada-bc57-5f532db02903).
  `cargo clippy --locked -p farhelm-helm --all-targets -- -D warnings` passed too.
- On d1b61f48, before the fixes: the same lints passed, and so did
  `cargo clippy --locked -p farhelm --bins -- -D warnings`. The unit tests of the helm, the supervisor (the part of
  Farhelm on each host), the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`;
  5864 passed, and the 15 others are ignored by design (run 884a6a4d-c941-454d-bc5e-1e44f609e5d9).
- On d1b61f48: of the desktop app's unit tests, 5620 passed and 2 failed (run 93128958-bc5a-4785-a4b4-2758c75f952a).
  Both failed because of the empty box, which is described in the notes of `files-arrive-whole`. It is fixed, and both
  pass now.

On a rented cloud machine (Linux on x86_64):

- On d1b61f48: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 657 passed, and the 114
  others are ignored by design or left out by that selection (run c51aedd7-e5c6-4f95-8223-04b40e2a9f52). Two of the 657
  checked nothing. One needs zsh, and the machine had none. The other is about a warning when Podman fails to stop a
  container, and it skipped itself again on f6110a3f (run 2e1ff54c-1903-4c0d-9e6e-90a0293195bb). See the next point.
- **Why that test skipped itself.** Before Farhelm uses systemd, it starts a small throwaway unit, kills it and waits
  until it is gone. If the kill comes before systemd has put the process into the unit, nothing is killed. Farhelm then
  waits 15 seconds and decides that systemd didn't answer in time. I confirmed this on the test worker with a script
  that does the same steps: the unit survived 82 of 100 kills sent as soon as systemd listed it, and none of 100 sent
  once systemd called it active. For a user, a first session could be refused after 15 seconds, and work on the next
  try; I conclude that from the code and haven't seen it happen. It is in main already, and no plan of this round
  touches it. I left it out of these plans for that reason, and will record it in `FLAKES.md` and `TODO.md` after this
  round. On c269710b, on the test worker, the test did run: 5 of 5 times alone (the first is run
  43a40099-45f1-4309-b2b8-ac263a2440d2), and in 2 of 5 runs together with the three others of its group (runs
  ce85036b-99d0-4b85-bed4-2e7931e28250 and b4c0f39b-b2e6-40a2-9e8f-6c7ed12dffd6). It passed each time.
- On f6110a3f: the helm's unit tests; 2496 passed, and the 2 others are ignored by design (run
  a7ce361d-5bc5-41cf-964f-29707587408d).
- On c269710b: the test that builds a real container image and runs containers with a real Podman,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`; it passed (run
  a2060bae-c517-4b9b-a0db-c35398bea784). So did the helm's 12 tests about forgetting a host (run
  c3839803-85a1-4911-bcbf-46aae207fd73).
- Before the first full set, `cargo check --locked --workspace --all-targets` failed once, because a new test did not
  fit main's version of the code it calls. It passed once that was right.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on d1b61f48; nothing differs (run
  42a51bf5-e676-4218-b700-95d1df1e45a6).
- These passed on c269710b: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) passed on the files that the landing changed. In the whole repository, it names
  only files that fail on main too.

Skipped:

- Anything on a Mac, because none was available. That matters most for `files-arrive-whole`, whose download mark has
  never been tried on one.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- The new cases of `containers-leave-nothing-behind` on a real container host, such as a full disk or a removed host.
  The real Podman test covers the ordinary life of a container, not those.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the smoke test
  above drives the real app through its basic steps.
- On-demand CI. Landing does not require it.
