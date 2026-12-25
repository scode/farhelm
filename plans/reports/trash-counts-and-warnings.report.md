### What this was about

While a host was removing a large folder, Trash was hard to use and partly wrong. Its Delete and Retry buttons switched
off on every host every few seconds, and keyboard focus jumped away from the button you were on. The Trash button's help
named only one of the hosts that were freeing space, could cut off the sentence that some checkouts couldn't be deleted,
and called a check failed that was only still running. A warning about a delete that got no answer stayed until you
restarted Farhelm. Delete all sent checkouts again that were already being removed, which could leave an error message
that nothing cleared.

On 2026-12-24 you decided to fix five of the six findings, as part of broader answers: messages go away once they are no
longer true, untrue messages are corrected, failures are shown where you look, and everything works by keyboard. The
sixth, the help that named only one host, was recorded without asking you, because an existing rule already required the
fix. All six are fixed as recorded.

### Things you should know

**What changes for someone using Trash**

- **Other hosts' buttons stay usable during a removal.** The buttons of the host that is being checked, and Delete all
  for all hosts, still wait for its answer. Every checkout's own Delete and Retry still pause for a moment when rows
  really move, because they act without asking and a click could hit the wrong row. The Delete all buttons ask first, so
  they don't pause.
- **Focus stays put.** A button that has keyboard focus keeps it while it is unavailable. This includes a Delete you
  have just pressed, until its checkout leaves the list.
- **The layout changed slightly.** A host's count and size are now on their own line under its name, and each checkout's
  size has a fixed place and stays visible during a check. Otherwise a changing size could move a row under your
  pointer.
- **The Trash button's help** names every host that is freeing space, and starts with checkouts that couldn't be
  deleted, so a long list of hosts can't cut that off. While Farhelm waits for a host's first answer it says "checking
  hosts", or how many checkouts it has "found so far (still checking hosts)". A host with more than 10,000 items is no
  longer called unchecked, because its count is known.
- **The warning about an unconfirmed delete goes away** once the host's Trash no longer lists the checkouts. As you
  accepted: if the answer that got lost said that the host had left the folder on disk and stopped tracking it, nothing
  says so any more. A host's refusal to delete a checkout stays, if Farhelm received it. On a host whose Farhelm is too
  old to report removals in progress, the warning stays as before, because that host's list proves nothing.
- **Delete all leaves out checkouts that are already being removed**, also in the question's count and size. A host's
  question now closes as soon as nothing it named is listed any more.

**One change reaches beyond Trash.** When nothing in a dialog's text can take focus, the text itself does, so that you
can scroll it with the keyboard. Until now, focus left it as soon as a button in that text became available. With this
plan's change, that would have put focus on a Delete in Trash that asks nothing, and the next Space of someone scrolling
would have deleted that checkout for good. A test showed it before anything was delivered. Focus now stays on the text
until you leave it, in every dialog. The rule on scrolling dialogs now says so (R-KNSJK). It wasn't on this plan's list
of rule changes. I made it without asking, because you already decided that only the user moves focus (R-1AA63). If you
want it only in Trash, that is a small follow-up.

**For the landing: another plan changed the same question.** Since `tests-gui-hosts-and-settings` landed on 2026-12-25
(#6508), the question of Delete all for all hosts also closes by itself. This stack was built before that and has its
own version of the same check. The landing should keep this plan's version, which also ignores a host's answer that
reports a problem with the whole host, because such an answer may list only part of the trash.

**Other rule changes outside the plan's list** change no rule's meaning. Seven more rules now name tests added here. The
rules of the helm's trash notices now also say that they depend on the host's trash list, so that a later change to that
list brings them up for review. The file with the trash rules got an exception to the size limit, because it is now just
over it.

### Open questions and possible follow-ups

Your decisions covered the main point of each finding. The smaller points below came with the same findings, or came up
in review. The first six stay in the review queue for triage. They need your decision because they change what the app
does or says. The last one is not in the queue: it is a rare case that I recommend accepting.

- **After a deleted checkout leaves the list, focus doesn't go to the next checkout.** It goes to the closest available
  button, which may be a host's Delete all, so clearing many checkouts by keyboard stays slow. I recommend moving it to
  the next checkout's button, but only if a held or repeated Enter can't act there, because that button deletes without
  asking.
- **A host's total still changes to "Measuring…" and back during each check.** I recommend keeping the last total. The
  total for all hosts also says "partial" during each check, which is a separate queued finding
  (`trash-total-turns-partial-while-reading.md`). Each check also measures folder sizes, which can add up to two
  seconds, although it only has to learn whether the removal is done. Leaving that out makes checks faster, but sizes
  then stay as old as the opening of Trash. I recommend that only if the checks feel slow.
- **A focused button that is waiting looks available, and nothing says why it does nothing.** Either its help says that
  the host is being checked, or it gets a look of its own, which would also change the red buttons of other questions
  while they are busy. I recommend the help text, as the smaller change. This point and the two above are one queue item
  (`trash-recheck-disables-buttons-and-moves-focus.md`).
- **Trash opened before the first answers says "0 checkouts",** as if it were empty. Only the Trash button's own words
  were decided and fixed (`trash-reading-shown-as-failed-check.md`). I recommend the button's new words there too.
- **The warning about an unconfirmed delete says "Rechecking Trash" also when nothing is being read, and doesn't name
  the checkout** (`trash-delete-warning-never-clears.md`). The notifications panel can also show a host's earlier
  refusal in red under an entry that it calls resolved. I recommend saying "Rechecking" only during a read, naming the
  folder, and leaving the old refusal out of the panel.
- **The Trash button's help says "Some checkouts could not be deleted" also when the answer never came.** This plan
  moves that sentence to the front but doesn't change it. The finding is queued without a decision
  (`unconfirmed-trash-delete-called-failed.md`). I recommend a sentence of its own for that case.
- **The warning about an unconfirmed delete can go too early in one rare case.** If the connection to a host drops in
  the middle of a delete, the host's next list can miss a checkout for a moment while its removal starts. The warning
  then goes although the folder is still on disk. The removal goes on, and if it fails, the checkout is listed again
  with the reason. The review found this by reading the code. The cause is in how the host builds its list, which this
  plan was not to change. This is not the case you accepted on 2026-12-24, and the rule on the warning (R-77RVK) doesn't
  mention it. I recommend accepting it too, because the removal goes on and a failure is still shown. The alternative is
  a fix on the host's side, as a separate change.

### The PRs

- [#6671](https://github.com/scode/farhelm/pull/6671/changes): the Trash button's help names every host that is freeing
  space, and says first what couldn't be deleted.
- [#6672](https://github.com/scode/farhelm/pull/6672/changes): a check that is still running is no longer called a
  failure.
- [#6673](https://github.com/scode/farhelm/pull/6673/changes): the warning about an unconfirmed delete goes once the
  checkouts are gone.
- [#6674](https://github.com/scode/farhelm/pull/6674/changes): Delete all leaves out what is already being removed.
- [#6681](https://github.com/scode/farhelm/pull/6681/changes): checks during a removal leave buttons and focus alone,
  and a dialog's text keeps focus while you scroll it.

### Checks

Run now:

- **The desktop app's whole test suite and its lints**, on a rented Linux machine, with all five changes: 5,916 tests
  passed, 19 are skipped by default, and the lints are clean (`cargo nextest run -p farhelm-gui`,
  `cargo clippy -p farhelm-gui --all-targets`; run 35b35781-0a28-437f-a143-2fb4eb2b7bbc). After that run, only a
  comment, three texts with the tests that quote them, one line in a rule file and the PR links in the triage archive
  changed. Trash's own 80 tests and the lints then ran again and passed (run 4d14a4b3-ff2f-41d5-854f-4fc1da12e135).
- **Trash's own tests and the same lints after the first, third and fourth change**, on the same machine (the same
  commands, limited to the app's tests of Trash and of its entries in the notifications panel; runs
  2bcc8f7b-a98e-418a-a634-029db9ab2f97, cc573ef1-6b87-45b4-8749-8f6854a5380d, 950fdd86-3c8f-4d89-9835-5b337ec32c8b). All
  passed. The run after the third change covered the second one too.
- **The app's reference pictures**, on the development machine (`scripts/check-gui-goldens.py --update`, before the last
  small changes to help texts, which no picture shows): all were rendered again. Only the eight pictures of the Trash
  dialog changed, from the new place of the counts and sizes. I looked at them, and they are updated in #6681.
- **Formatting, rule files, instruction files, fixed waits in tests and release-note fragments**: clean on the final
  version. The triage archive is left out of the formatting check, because it already fails it on main.

One earlier run failed, and the failure was real: it led to the focus change described above (run
9796d782-9446-49a0-8c35-2efceaae5b1d). It is fixed.

Reused: none.

Skipped:

- **The tests of the helm, the supervisor and the installer**, because no code of theirs changed.
- **A try in the running app with a real host.** The tests play the host's answers, including lost and late ones,
  through the same code the app runs.
- **A run on macOS.** The one difference that matters here is that a click there doesn't move keyboard focus to a
  button. A test applies that behavior on Linux.

### The review gate

- **Code review:** a separate reviewer read each change. All findings are settled. The last change was reviewed a second
  time after its focus fix. That review found that focus couldn't return to the dialog's text after a cancelled question
  on macOS, which is fixed and tested.
- **Review against the product's written rules, for each change:** the reviews of the second and third change were
  clean. The others led to small corrections: wording, comments, one test that now measures real letter widths, and the
  updated pictures.
- **The same review of all five together:** clean. Afterwards I made one comment more exact and checked that myself. The
  review also noticed that the rules of the helm's trash notices didn't declare what they depend on. I added that line,
  and a further review of everything changed since found nothing to fix. I corrected one queued note after it.
- **Wording review:** three fixes, all applied. With nothing found yet, the Trash button now says "checking hosts", not
  "0 trashed checkouts found so far (still checking hosts)". The help of both Delete all buttons says in a sentence of
  its own that it skips checkouts already being removed.
