### What this was about

A template fills the session launcher with what it says, and a template shortcut starts a template. A code review found
eleven cases where that wasn't true: a template did something else, got stuck, or a message said something untrue. All
eleven were triaged as fixes on 2026-12-24. Eight follow from your answers. The other three (the home folder, the
numbered names and the failed Undo) were recorded without asking you, because an existing rule already required the
right behavior.

### Things you should know

- **Home folder.** A template that puts a new sandbox or container in its home folder now replaces a GitHub repository
  you chose before it. Before, launching cloned the repository instead.
- **Permission warning.** Applying several templates in one go now shows the red banner when they end on the agent you
  started with but with a more dangerous permission. The planner chose this warning over keeping your permission, so
  that templates still act like the same edits by hand. As you decided while this was planned, the banner also appears
  when an earlier one of the templates chose that permission itself. The banner reads, for example, "Permissions
  changed: Approve → YOLO - an earlier template switched agents or changed permissions." A quick launch that never shows
  the launcher has no banner, as before.
- **Numbered names.** When a second template brings another name for a new checkout, that name starts without a number.
  Before, it kept the first name's number, so you could get `docs-3` while `docs` was free.
- **Completed names.** A template name completed with Tab starts exactly that template. If it is gone when you press
  Enter, nothing starts and the launcher says which template is missing. Before, another template whose name began with
  the same text could start. That was a deliberate choice, which the triage decision overturned.
- **Interrupted renames.** When renaming a template stops partway, pressing Save again finishes it. This works only in
  the editor that started the rename. One left half done earlier still has to be cleaned up by hand. If an agent changes
  the new copy meanwhile, Save overwrites that change, as it does for any template you are editing.
- **Quick launch row.** The quick switcher's row starts the template it names, even if an agent moved the ⚡
  quick-launch mark to another template just before you pressed it. Before, the other template started.
- **Help and messages.** The help in Templates now says that a number key belongs to one template, and that a marked
  template that can't start by itself opens the launcher. A failed Undo of a deletion always says why. Turning off the
  command that runs after each new checkout (the post-clone command) for all hosts no longer says "for this host". When
  one shortcut of several has no template assigned, the launcher now says only that, because a missing template has its
  own sentence. Holding Enter in Save as template sends one save.
- **One finding stays queued, narrowed.** The one about the post-clone message had a second part, added after your
  decision: the checkout command and the app use different names for the same settings, and the command doesn't say that
  new checkouts are refused while no folder is set. It still waits for triage.
- **Rules changed beyond the plan's list.** The executor made these changes; none was put to you. One rule says when a
  permission counts as chosen on purpose. It now follows the sentence you approved for templates applied together
  (R-TBNWK). The banner's rule now also says that Undo goes back to before all the templates. It gives the banner's
  reason as "an earlier template switched agents or changed permissions" instead of the words you approved, "applying
  them did not keep it". The landing monitor's answer to this plan's block allowed that, as long as the meaning stays
  (R-2456G). The rule about interrupted renames is narrower than planned: the new name counts as the editor's own until
  that editor closes or saves the template under a name other than the old one (R-Y3VFW).

### Open questions and possible follow-ups

Nothing here needs a decision before you approve. The plan doesn't cover any of it, and most of it is older than this
work.

- **A second, less exact reason beside the banner.** When templates return to the first agent, the launcher's note about
  changed settings can still say that the previous mode isn't available, next to the banner's true reason. Left over
  because rewording that note affects every agent switch.
- **A name shown as taken.** If you typed a checkout name that is taken, and a template then brings the same text as a
  name that may be numbered, the launcher keeps showing the conflict until something else changes. Left over because it
  needs a change to how names are checked, outside the agreed fix.
- **The banner ignores a permission set after the last agent switch.** Say the launcher is on Goose with Approve, and
  you apply three templates in one go: Codex, Goose, and one that sets only Approve. The banner then says that Approve
  changed to YOLO, although the form ends on Approve. In the other direction it can name a milder permission than the
  form ends on. The rules ask for this comparison. The wording you approved on 2026-12-24 counts a permission set after
  the last agent switch as chosen on purpose (R-5RZZ4). It is older than this work, but it can now also happen when the
  templates end on the first agent. It was found by reading the code; no test covers it. Left over because changing what
  the banner compares needs your decision.
- **An interrupted rename saved under a third name** leaves the extra copy behind, possibly with the ⚡ mark and the
  number key, which then start the copy instead of the template you saved. Left over because it takes a failure in the
  middle of a rename and a change of mind. No template is lost, and you can delete the copy and set the shortcuts again.

### The PRs

- #6292: a home-folder template replaces a chosen repository.
- #6293: the permission banner for templates applied together.
- #6294: numbering restarts for another name.
- #6295: a completed name starts exactly that template.
- #6296: Save finishes an interrupted rename.
- #6297: the failed Undo, the two help texts and the held Enter.
- #6298: the Quick launch row starts what it names.
- #6299: the post-clone message for all hosts.

### Checks

Run after moving the stack onto the main of 2026-12-25 and rewording the sentences. After the GUI tests, only the list
of reference pictures and the line breaks of one Markdown file changed:

- The GUI's and the wire protocol's whole test suites and the helm's checkout command tests
  (`cargo nextest run -p farhelm-gui -p farhelm-proto -p farhelm-helm -E <filter>`, run
  fb4ce6b5-a418-49e6-9d54-57992e85e800): 6004 passed. The filter leaves out the rest of the helm's tests. Clippy was
  clean for the same three crates.
- All reference pictures: the comparison (run aa850ba3-1322-44ba-95f3-6e01bf7b6eeb) failed on eight, as expected: four
  editor views in light and dark. They were replaced (run 9e9ea463-3588-4a19-adad-f2186897f2ce). Only the two lines of
  the reworded help sentence differ from the pictures made before the wording review.
- The desktop app's own tests, at the final commits (run 26c49908-e1e0-4bbd-8423-13f8c4e1c321): 193 passed.
- The checks for formatting, test delays, changelog drafts and spec files pass.

Reused: none.

Skipped: the helm's other tests, the supervisor and the installer, because no behavior changes there; anything on macOS,
because none of the changed code is specific to it.

### Review gate

- **Code:** every PR had an independent review, and all findings were settled. Three changed what you see: the editor's
  quick-launch line now judges the template as it is stored now; the new name of an interrupted rename is kept when you
  save under the old name in between; and the launcher's sentence for an unassigned shortcut among several no longer
  mentions a missing template.
- **Rules:** the five PRs that change rules were each reviewed. Wording was corrected in three; the other two were
  clean. The review of the whole stack was clean. After the move and the new sentences, a narrower review covered what
  had changed since then: it was clean too.
- **Wording:** the app's new sentences need a review by one particular model. The machine that ran this plan was signed
  out of the service for it, so the plan blocked. The landing monitor answered the block on your behalf: it ran the
  review on its own machine, with the required model, and passed on five findings. All five were taken as proposed: the
  banner's reason, three help sentences in Templates, and the editor's line for a marked template that can't start by
  itself.

### Landing

#### What else landed

Seven plans landed together in this round. `approval-cards-tell-everything` (#6280, #6291, #6300, #6306, #6319 and
#6321), `bulk-actions-cover-what-you-see` (#6308 to #6315, #6317 and #6318) and `tab-closes-ask-and-report` (#6337 to
#6344) came before this one. `agents-start-behind-wrappers` (#6358 to #6367), `status-follows-the-agent` (#6372 to #6375
and #6377 to #6383) and `checkout-spares-never-block` (#6326 to #6332) come after it.

Two of the other six touch templates. Since `approval-cards-tell-everything`, an agent that changes a template's resume
command must also answer the YOLO question. Since `agents-start-behind-wrappers`, a template whose Custom permission
flags hold one of three options that Farhelm passes itself is refused until you remove it. Neither changes what this
plan does.

Main had also gained work since this plan was built, and I read it against this plan. The template editor had changed
(#6302 to #6305): it refuses templates that can never start, and names with a slash. This plan's repeated Save goes
through the same checks, so both hold. The rest doesn't conflict with this plan: the chat view and its messages (#6246,
#6248, #6252, #6269, #6271, #6275, #6278 and #6279), files sent, downloaded and dropped (#6281 to #6290), containers
(#6234 to #6243, and #6307), permission requests of Antigravity (Farhelm) sessions (#6247, #6249 to #6251, #6270, #6272
and #6276), export and import of settings (#6263 to #6267) and a record of a flaky test (#6385). All else was
bookkeeping of plans.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. Nothing needs a decision from you. One found a fault from the code and the rules alone.
Another first passed the plan, then read the report's third follow-up, checked it, and came to the same view:

- **A false warning about permissions.** This is the case in the report's third follow-up: you apply templates for
  Codex, for Goose, and one that sets only Approve, and the banner says "Approve → YOLO" although the form ends on
  Approve. The executor left it for you to decide. I fixed it, because the wording you approved on 2026-12-24 already
  settles it: a permission that a later template sets counts as chosen on purpose, and then there is no banner
  (R-5RZZ4). The narrower rule about the banner now says the same (R-4XYRN). A new test fails without the fix (#6293).

The third reviewer read about the case in the report too, and saw it as a decision for you. If you prefer the banner
there, that is a follow-up.

I also corrected three open review findings that described what this plan has fixed as still planned (#6299). They stay
open. Two changelog entries were unclear or claimed slightly too much (#6296 and #6297).

Four more reviewers then read the fixes of the whole round without having seen the first reviews. They found no bug in
the code and no broken rule. Three of them noted a small consequence of the fix, which is under "Leftovers".

No words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- The third follow-up, "The banner ignores a permission set after the last agent switch", is settled as described above.
- "Rules changed beyond the plan's list": the rule about when the banner shows (R-4XYRN) now belongs in that list too.
- "A failed Undo of a deletion always says why": it does whenever the deletion's Undo was sent and refused. If Farhelm
  can't even start the Undo, it still says nothing. That is hard to reach and was so before, so I left it.
- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's other three follow-ups still stand, with the reasons given in the report. About the last one, an
interrupted rename saved under a third name, a reviewer confirmed in the code that the ⚡ mark can stay on the extra
copy.

From the landing's reviewers. I left all of these alone:

- **A rename that fails at its last step doesn't say that the new name was saved.** If only the removal of the old
  template is refused, you see just the reason for that. It was so before, and triage left it out of this plan. Pressing
  Save again now finishes the rename.

- **No banner when a later template sets the permission back to the agent's default, and that default is YOLO.** You
  apply a template for Codex, then one for Goose, then one that only says "use the default". The form ends on YOLO, and
  no banner warns you. It comes with the fix above, because such a template sets the permission too. A template that
  itself switches the agent was already treated that way. I left it because it follows the approved wording.
- **Enter on the Quick launch row can start a template you haven't seen named.** That takes an agent that moves the ⚡
  mark in the instant before you press Enter. A click always starts the template shown. I left it because the rule
  accepts that instant (R-5NHH8).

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
