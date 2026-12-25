### What this was about

Some pages in Settings, and a few related places, did not show the current state. While a container recipe was being
prepared, its row could still show the old problem. A credential you added while a recipe was open for editing was not
on offer when you came back. A message about a failed cleanup stayed after the item was gone. With compact rows on, a
session whose sandbox or container could not be deleted still said that the host was being deleted. And a click or key
press on Build snapshot could start a paid rebuild you had not chosen, if the button changed just before the press. On
2026-12-24 you decided to fix all ten findings behind this. Everything you decided is now done: nine in this plan, and
one that an earlier plan had already fixed. Three findings have a second part that nobody has decided; see below.

### Things you should know

**Paid snapshot builds**

- Build snapshot, Rebuild snapshot and Retry now act only once the screen has shown that button for that recipe. This
  holds in Settings → Recipes and in the New sandbox form. A press that comes too early is dropped, not repeated later.
- When a recipe is added, removed or moved, or its build button changes, all the build buttons in that list ignore
  presses until the next screen refresh, a fraction of a second. That includes a recipe without a build button, because
  the buttons below it move when it comes or goes. The plan spoke only of the buttons; a reviewer found this case.
- One gap stays. If only other text in a row changes, such as a warning that appears, the build buttons below move by a
  line and are not held back. A click at that very moment could then land on a paid build you did not mean. This was so
  before. The spec-compliance review found it by reading the code, and nobody reproduced it. I left it because you
  accepted on 2026-10-10 that input in the fraction of a second before the screen updates can act this way (R-5NHH8).
- One existing test was meant to stay as it is, but got one line that shows the button before the click. It pressed a
  button that had never been on screen, which is now refused on purpose.

**Recipes and containers**

- A recipe changed to a base that only runs in containers still says that the base or packages changed since the
  snapshot was built. It no longer tells you to rebuild a snapshot that can't be rebuilt.
- While a container recipe is being prepared, the host's line in Settings and the launcher's note say "Preparing…"
  first. If the host can't be used, the reason follows. An outdated image or an earlier failure is left out until the
  work ends.
- A container you deleted can no longer come back when an older list answers late. An earlier plan had already fixed
  this in #6449, so this plan only added a test for a related case: a host check that fails after the deletion still
  shows its reason.
- The message about a failed or slow deletion goes once a later list no longer has the item. For sandboxes, the list
  that Farhelm reads by itself right after a deletion fails or takes too long doesn't count, so that you can read the
  message. The cost: after a slow deletion that has just finished, the message can stay until you press Refresh. If a
  sandbox appears in or leaves Hosts just after that, Farhelm reads the list once more by itself, and the message can
  then go sooner.

**Three findings stay in the review queue, cut down to what nobody has decided**

A later review had added a second problem to each of these after your decision. The part you decided is fixed. I kept
the rest as a finding for a later triage:

- After a recipe is changed to a container base, its old snapshot stays in the Tensorlake account, where, by Farhelm's
  own texts, its storage is billed. Only deleting the recipe, or changing back and paying for another build, removes it.
- When deleting a leftover container takes longer than 20 seconds and then succeeds, the container stays listed until
  you press Refresh.
- After a sandbox or container failed to delete, the card over its open session is still headed "Session unavailable —
  host being deleted".

### Open questions and possible follow-ups

- The three remaining findings above wait for triage. I left them because each needs a decision about what Farhelm
  should do, and your decisions don't cover them.
- Nobody has tried this in the running app. Everything was checked with automated tests of the app's screens against a
  simulated helm. Real sandboxes would cost money, and the timing cases can't be produced by hand reliably.

### The PRs

- #6683: a paid snapshot build starts only from a button that was on screen.
- #6684: no advice to rebuild a snapshot that can't be rebuilt. Also an internal tidy-up of how the app writes the build
  request, with no visible effect.
- #6685: "1 CPU" instead of "1 CPUs" in the launcher's recipe list and a host's details.
- #6686: a running preparation shows first, in Settings and in the launcher.
- #6687: an open recipe editor offers credentials added meanwhile.
- #6688: keyboard focus stays on a leftover container's Delete while it runs. Also a test that a host check that fails
  after a deletion still shows its reason.
- #6689: the message about a failed or slow cleanup goes once the item is gone. For this, the helm's list of leftover
  containers now also gives the ID of each host, not only its name.
- #6690: compact rows say "Deleting…" or "Delete failed".

### Checks

The PRs were finished on an older `main`. I then moved them onto a newer one without changing any PR's own lines, and
ran these again on the final state, on Linux:

- `cargo nextest run --locked -p farhelm-gui -E 'test(session_list::) | test(settings::) | test(launcher::) | test(hosts::)'`:
  2522 of 2522 passed, run `70a90a96-4141-4061-a8bf-10b11aa0e338`.
- `cargo nextest run --locked -p farhelm-helm -E 'test(leftover)'`: 14 of 14 passed, run
  `fe57d09b-c84e-4fac-a601-35c515a7e97b`.
- `python3 scripts/check-gui-goldens.py`: the app's reference pictures all match, run
  `4838a152-515e-49c3-93c4-715d84d809ac`.
- `cargo clippy --locked -p farhelm-gui -p farhelm-proto -p farhelm-helm --all-targets -- -D warnings`: clean.
- `cargo fmt --all`, `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check` and
  `python3 releasing/check-changelog.py format`: no errors.

Run only before the move: with the new protection against early presses on the build buttons switched off, the six tests
written for it fail, as they should (runs `4924812c-2598-4d2c-b890-986eb6c19b3f`, `0c735126-b25a-4d1d-af30-cc9af26a7841`
and `2faa7bab-a9da-4170-a714-da363d524a77`). So does the focus test of #6688 without its fix (run
`7004fcad-af23-4924-9777-2ba78261090d`). The move changed neither the protection nor these tests.

Two runs before the move failed because of my own new tests. One did not compile, run
`bc9535e4-a6a7-430c-925d-7ec729a91699`. In the other, a test clicked beside the button, run
`6a35d904-26d6-4707-acb9-3e834890a656`. I corrected the tests, not the code.

Reused: only the runs with the protection switched off, for the reason given there.

Skipped, with the reason:

- The rest of the helm's tests and all of the supervisor's: only the list of leftover containers changed in the helm,
  and nothing in the supervisor. The type that carries the list is shared, and the app's and the helm's tests above
  cover both ends of it.
- The app's tests outside the sidebar, Settings, the launcher and Hosts: no behavior they cover changed.

### Reviews

- **Code review** (Opus, high effort), once per PR. It found no bug that a user would meet, apart from the case above
  where a recipe without a build button comes or goes, which is fixed. The rest were tests that proved less than they
  claimed, unclear comments and notes that pointed at removed findings. All of it is taken.
- **Spec-compliance review**, for each of the four PRs that changed a rule at that point, and then for the whole stack.
  The four were clean, with one remark that asked for no change: the gap described above under paid snapshot builds. The
  whole stack needed one correction, in #6688: the rule about leftover containers now also says that focus goes to
  Refresh when a finished Delete, not only a refresh, takes the container off the list (R-DNXMR). The plan did not list
  this edit. It follows the rule for leftover sandboxes and records what #6688 does. A limited second review of the
  correction was clean. I did not repeat the review after the move onto the newer `main`: the PRs' own lines are the
  same, and no rule they rely on changed there. A fresh agent checked the move itself and found no conflict with what
  `main` had gained.
- **User-facing text review.** Done, with no wording changed. The tool it needs is signed out on the machine where the
  PRs were built, so I blocked on it, and the landing monitor ran the review on its own machine (Gemini 4 Neon, high
  effort, over all eight PRs). It made one proposal: on a compact row, where a screen reader hears only the name of the
  row's clock icon, say "Deleting sandbox…" and "Sandbox delete failed", or the same with "container", instead of
  "Deleting…" and "Delete failed". The landing monitor decided on your behalf not to take it. The normal row and Hosts
  use the short words, so one state keeps one name, and the rules approved with this plan quote them (R-4S0RT, R-HH78C).
  The clock's help already says that it is the session's sandbox or container.
