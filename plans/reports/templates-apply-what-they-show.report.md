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
