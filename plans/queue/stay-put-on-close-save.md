# Leave Settings where the user moved during a closing Save

## Settled request

- **Leave Settings where the user moved during a closing Save.** For every reason closing can stop, preserve the new
  page, search, focus and text. Show a failure even during search. Reveal the affected page directly if the user waited.
  Reconcile R-MBG7X and R-4ZHP5 with R-V4P1S and R-8E0C9. Cover refused-close-save-pulls-user-back.md. From plan
  `settings-pages-keep-edits`.

## Implementation and acceptance

In `crates/gui/farhelm-gui/src/settings/editing.rs`, separate deciding whether to save or close from deciding what to
reveal. Use the close question's Save press, updated by Close or Escape asking again while that Save runs
(`SaveLoop::close` and `focus::has_moved_on`). A later form's dispatch is not a fresh press.

Carry that distinction through successful editor completions too. In the recipe and credential editors guard the return
to New recipe and Add. In `custom_agents.rs` guard the switch to the newly saved agent. The editor can finish its own
save without redirecting the person who moved on. Test an earlier write still outstanding when the user focuses empty
Search, a later successful editor save and another draft keeping Settings open. Check that a successful Add still clears
its saved draft but stays on Add if the user returned there, even behind search, when an existing registration fails
next. Guard the key question’s initial focus too. Check focus before the final refusal too. Keep the independent marks
for a page Save and a close waiting on work already out. A file choice that takes back a close must not leave its
remaining saves free to navigate just because `take_back_close` cleared the mark.

Check before any page, editor, search, scroll or focus change. Cover `advance_loop` skipping a changed draft or meeting
a form held by Test or Clear, `edit_finished` (local refusal, failed start, joined save, helm refusal or a key
question), and `finish_loop` and `finish_close` (including missed deliveries and unseen exports). With no intervening
input, show the affected page directly, including the right editor or overview and the existing scroll target. Keep the
immediate handling of conflicting keys and already open key questions. Never displace newer work, questions or layers.
If an editor legitimately goes away, leave recovery to the coordinator.

After moving on, leave the current page, search results and query, keyboard focus, caret and new text alone. Keep the
actual reason, question or missed-host list where it belongs. In `crates/gui/farhelm-gui/src/settings.rs`, use the
existing dialog frame for a compact accessible explanation of what failed or needs attention and which page to visit,
even when search hides that section or an editor has its own footer notices. Distinguish a saved credential with missed
deliveries from a failed save. Don't copy secrets. Clear obsolete explanations when addressed, superseded or reset. Keep
the existing unseen-refusal protection for a failure with no remaining draft and the independent export visibility
check. A dot alone cannot explain failure. No window notice or new asynchronous flow.

Keep sending only approved versions, skipping clean or changed drafts, stopping at the first failure and retaining prior
successes. Preserve successful close when nothing holds it, even if the person clicked elsewhere. Keep existing
precedence when multiple things hold it open. A later explicit close can reveal an unseen failure.

Extend the in-process Settings tests with controlled replies. Pair the existing waited-for refusal with navigation and
typing in another field, a search excluding the failed page, and a click that leaves focus unchanged. Verify the painted
and accessible explanation, actual focus and continued typing, retained reason on return, and writes sent. Exercise a
changed later draft, Test or Clear, key question, missed hosts, unseen export and repeated close press. Include input
before a later save starts, a superseding file choice and a successful close control case. Preserve existing page Save,
waiting close, newer layer and discarded-draft cases. Update affected rules' `enforced_by` references.

In the same PR remove the covered TODO and, following `review_feedback_queue/AGENTS.md`,
`review_feedback_queue/refused-close-save-pulls-user-back.md` and its index line. Leave ordinary page Save visibility
and separate scrolling findings alone.

## Execution

First verify that the checkout the executing session runs in is Farhelm. Check the nearest Git worktree (including a
.git file) or jj workspace for root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never fall back to an enclosing checkout.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/stay-put-on-close-save` with `cargo xtask records path plan/stay-put-on-close-save` and invoke `agent-resumeable`
on the absolute path of its `log.md`. Start fresh only if absent. Otherwise read it all, reconcile against VCS, open PRs
and Decisions per step 7 and resume. Keep handoff material in the record per `plans/.agents/outside-files.md`, "Files
outside the repository".

Immediately after the resume protocol, before delegating, start your own memory and disk watchdog. Resolve
`scripts/watchdog` beside the installed `scode-build-goal` skill with `realpath`. Follow its “Resource watchdog”
instructions in full, including session verification, reconciling old handles, observer before sampler, fallback, alerts
and cleanup. Put `farhelm-plan-stay-put-on-close-save-watchdog.json` in the parent directory of the executing checkout,
outside the record. Sample every 60 seconds with default thresholds on the checkout, home, system temporary directory,
status directory, session scratch and any additional worktree or build filesystem. Log handles, paths and delivery state
through handoffs. Check before each launch and at boundaries. Pause launches on shortage or monitoring failure until
remedied and checked. Stop owned monitors at close.

Use no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`, or delegate any work to a weaker model or lower effort than your own. Consider bounded parallel
work at your own model and effort when useful, with separate worktrees or jj workspaces for writers. You own integration
and the PRs. The PR gate and the checks in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt (resume check,
Blocked and report cold reads, spec compliance, user-facing text and landing checks). Use native agents or
`scode-harness-shellout` for unavailable models where allowed.

### Scope and decisions

Treat the TODO above and subsequent Decisions as requirements. The outline is a proposed way to meet them. Before a
substantial departure or another round of repeated repairs, get a fresh-context scope review at your model and effort.
Reuse a suitable checkpoint. Supply the request, decisions, outline, current diff, proposed departure, why it is needed
and the simpler option ruled out. Use this charter.

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Have delegates leave unapproved mechanisms unbuilt and report the dependency, checks and incomplete work. Drop
unnecessary machinery. Decide routine forks, including close reuse calls within scope after review, and log
consequential choices and alternatives as DECISION when made. Never ask conversational questions or make offers. Put
information and possible follow-ups in the report. A scope expansion, weakened guarantee or omission without an agreed
fallback needs a decision. Continue independent work, then block under step 10 with the concrete tradeoff. Neither
review nor logging grants approval. Remove excluded work and its gates when a Decision narrows scope.

### Delivery

Aim for one small PR. Use `jjstack` for a linear stack on `main@origin` or this plan's own resumed PRs only. Keep the
step 6 base through delivery. Use `plan/stay-put-on-close-save/<nn>-<short-name>`. Restructure corrections into the
owning PR, including resumed PRs. Check the claim and push records before every bookmark push per step 9. Keep all PRs
drafts. Never mark ready or merge.

Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation", and step 8. Leave `plans/`
to the queue script and leave user docs and `scripts/docs-shots/` alone. Remove the covered `TODO.md` entry in the last
code PR. In the PR fixing an open `review_feedback_queue/` item, remove the file and index entry for complete coverage
or narrow both to the remainder per `review_feedback_queue/AGENTS.md`.

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Supply the
executing checkout root, range or bookmark, acceptance criteria, a private findings filename and, for tests or fixtures,
the full `.agents/test-authoring.md` verbatim. Give this charter. Review correctness, bugs, missed cases, broken
invariants, behavior against acceptance criteria, design fit, simpler options and language idioms. Write findings only
to the named file, most severe first, each with path, quoted code, failure and smallest fix. Make no other edits or VCS
changes. Resolve findings before proceeding.

The goal is met when the open draft PRs collectively satisfy the request and latest `## Decisions`, if any, and each has
passed its gate. Finish under steps 11 and 12, including the applicable wording review. Delivery of the report is a
closing step.

## Spec compliance

### Must honor

- R-0GZCQ requires a concrete, actionable failure and no apparent success.
- R-8E0C9 defines moving on, including clicks that change no focus and the exclusions in its detail.
- R-V4P1S forbids taking focus, opening a dialog or switching sessions after moving on.
- R-51X61 uses the focus coordinator and still permits closing the successful operation's own subject.
- R-DJG9G keeps a waited-for question's initial answer safe.
- R-KR9GC keeps recovery inside the active dialog.
- R-RW94D drops obsolete recovery preferences.
- R-RBT5F protects typing against refresh.
- R-R6TZG exposes the visible report to assistive technology.
- R-07RYQ keeps host text escaped.
- R-JTDBW keeps the filtered list limited to matches.
- R-4YYYY keeps header, footer and search fixed.
- R-EV4ZQ keeps drafts, outcomes, pending saves and edit marks across pages.
- R-2743Q keeps page actions and checkout write order.
- R-NR1D5 cancels a close waiting for earlier work on intervening input.
- R-4EZSC waits through the form's follow-up updates.
- R-7HPJ6 limits authority to the drafts and versions offered.
- R-56SP9 keeps Settings open for newer dialogs, menus, questions and specified work.
- R-T2QB1 preserves the exception for a form's own footer Delete question.
- R-2805S preserves newer layers and the existing Settings confirmation exceptions.
- R-5YFKT keeps failed exports visible until seen.
- R-818J3 preserves import exclusion and withdrawal of a pending close.
- R-87W6Z retains a refused credential draft and reason.
- R-JTP60 clears the saved editor and lists delivery failures on the overview.
- R-QAZZH keeps Tensorlake key confirmation and secrecy intact.
- R-V4FJX rules out a new round-trip workaround or a notice surviving Settings.
- R-9VCZC forbids automatic replay.
- R-HSMRA uses the fake ordered channel in deterministic GUI tests.
- R-895Y0 rejects obsolete moves.
- R-V4D20 uses the coordinator within the dialog.
- R-8GH0R keeps a drawn focus target at each step.
- R-4F46F leaves inline questions unfocused after moving on.
- R-2JEE1 keeps questions in the prompt.
- R-CYFE7 freezes what was offered.
- R-AMCX3 retains existing announcement scope.
- R-GN61V uses the common frame with its short-window fallback.
- R-A0269 preserves pinned editor notices.
- R-JT9J7 keeps results with their controls.
- R-X1F3D clears search before Escape closes.
- R-JAXZF returns focus on actual close.
- R-2JC9M binds footer actions to the presented page and versions.
- R-82HQS waits for ntfy operations.
- R-4ARKZ keeps pending cache clears distinct from ordinary waits.
- R-YBFYG resets superseded form state after possible replacement.
- R-ZAXXN preserves editor-specific failure behavior.
- R-68T9A keeps failures distinct from success.
- R-FN7TM suppresses superseded results.
- R-C4076 reloads refused checkout values.
- R-8YPQ2 governs checkout draft retention at execution. Leave that policy alone.
- R-PEX44 waits for the credential reply.
- R-4G1V6 preserves write-only credentials.
- R-1TKV9 keeps both key drafts independent.
- R-6Z0H7 retires obsolete key outcomes.
- R-H6N07 preserves the recipe Delete exception.
- R-VZESP preserves recipe footer visibility.
- R-FN3SH keeps ntfy refusals inline and tokens private.
- R-YAFDH keeps test results inline.
- R-8BSR6 and R-84MEN keep both cards on one form.
- R-M97AP avoids new window notices.
- R-J76YW drops dialog state on reset.
- R-9CBSD tests focus in an activated window.
- R-T7BJX renders before querying.
- R-VE9DD uses real text when layout determines the result.
- R-KJ5VF — both Close controls and Escape share the same closing state.
- R-BN9KY — preserve ordinary error evidence without copying secrets.
- R-J71VR, R-V4D20, R-895Y0 — only the coordinator moves focus and respects later input.
- R-FZ5CF, R-RW94D — no obsolete deferred moves or recovery preferences.
- R-4XB1H, R-XBPQ5, R-8GH0R — preserve reveal distance, active layer and drawn focus.
- R-KB711, R-6E7NY, R-KB8RG — only an Escape that asks to close renews the press.
- R-9B0KF, R-35JH4 — preserve newer layers and open none over later work.
- R-2JEE1, R-CYFE7, R-4F46F, R-930QX — keep the existing questions, authorized answers and visible action guards.
- R-JTDBW, R-2KR14, R-X1F3D — preserve matching, selection and clearing search first.
- R-V4FJX, R-32JTB — keep the wait and dialog-local result.
- R-C4076, R-ZAXXN, R-68T9A, R-QDXYX — retain each form's refusal and reload behavior.
- R-4NHYT, R-J76YW — use typed outcomes and forget dialog state on reset.
- R-8BSR6, R-84MEN, R-FN3SH, R-8FS5D — keep the single ntfy form's inline refusal and secrecy.
- R-FNTWK — clear a successful Add's starting value.
- R-4TX2C, R-T15QW — distinguish committed credentials from missed delivery.
- R-17MA0, R-6XCCZ — keep command order and push-before-reply assumptions.
- R-9BKQW — keep launcher fallback and Add prefill.
- R-EJJ1R — keep write guards.
- R-7P3DR — busy Save retains focus.
- R-NFHE1 — retain busy reason.
- R-TTVXZ — leave embedded Add host behavior intact.

### Must change

Make these replacements in the code PR. All follow directly from the settled TODO. Leave unrelated clauses and the
general focus rules unchanged.

In `CONTRACT/settings-and-preferences.md`, R-MBG7X, replace the summary ending “or a failed export nobody has seen keep
Settings open (details).” with “or a failed export nobody has seen keep Settings open. Whenever a saving close stops,
show the affected page directly if the user waited. After the user moved on, preserve page, search, focus and text and
show what failed even during search (precedence and other stops in detail).”

In its detail replace the passage from “The first failure” through “and a later close shows it.” Currently:

> The first failure keeps Settings open and shows the affected page with its error. A credential replacement that missed
> hosts while Settings was closing keeps it open on the Credentials overview, where those hosts are listed. Two
> different unsaved Tensorlake keys leave Settings open on Credentials with a message to save the desired key first. A
> Tensorlake key whose save has to ask first keeps Settings open on its page with that question. A failed export nobody
> has seen (R-5YFKT) keeps it open once the saves are done, and they stand. Settings then shows that failure, unless
> something else named here or in R-56SP9 keeps it open first, or the user moved on since the close was last asked for
> (R-V4P1S). The page, search and focus then stay as that leaves them, and a later close shows it.

Replace with:

> The first failure stops the saves and keeps Settings open. Show the failed form with its error. A credential
> replacement that missed hosts keeps Settings open on the Credentials overview listing those hosts. Two different
> unsaved Tensorlake keys leave Settings open on Credentials with a message to save the desired key first. A Tensorlake
> key whose save has to ask first keeps Settings open on its page with that question. A failed export nobody has seen
> (R-5YFKT) keeps Settings open once the saves are done, and they stand. Show that failure unless something else keeps
> Settings open first (including R-56SP9), in which case a later close shows it.
>
> All these page changes apply only if the user waited. For every reason a saving close stops, including a changed draft
> or a form busy with Test or Clear, judge moving on from the question's Save or the latest Close or Escape asking again
> (R-8E0C9). If the user moved on, leave their page, search, focus and text alone (R-V4P1S). Keep the result on its own
> page and identify the problem and page in Settings even during search. A failed export still unseen waits for a later
> close.

In `CONTRACT/notifications-alerts.md`, R-75NAZ, replace the summary clause “An ntfy save refused while Settings is
closing keeps Settings open on the form with the reason” with “An ntfy refusal keeps its reason on the form. A close
still waiting for that save shows the form (R-NR1D5). If the closing Save sent or joined it, keep Settings open and show
the form if the user waited, otherwise report the failure in place even during search (R-MBG7X).” Keep the reopened read
in summary and detail, adjusting punctuation.

In `crates/gui/farhelm-gui/src/settings/INTERNALS.md`:

- R-4ZHP5 summary “a refusal keeps Settings open on the failed form.” becomes “a refusal stops the sequence and keeps
  Settings open. Reveal the affected form only if the user waited, otherwise report the problem in place even during
  search (R-MBG7X).” Detail “A refusal keeps Settings open and returns to the failed form.” becomes “A refusal stops the
  sequence and keeps Settings open. Apply R-MBG7X to every stop and skipped changed draft, including a form held by Test
  or Clear. Use the latest close press across the whole sequence.”
- R-FCTN5 summary “keeps Settings open on that page, scrolled to that refusal, that question or the missed-host lines”
  becomes “keeps Settings open. Show that page scrolled to that refusal, question or missed-host lines only if the user
  waited (R-NR1D5, R-MBG7X)”. Detail “Scroll to the refusal that stopped the close, even if the page already shows
  another error.” becomes “Only when the user waited, apply the following page and scroll choices. Scroll to the refusal
  that stopped the close, even if the page already shows another error.” Preserve the missed-host focus and latest-press
  clauses.

For an unseen refusal that leaves no unsaved difference, test the next Close while search hides the page. Reveal the
failure before asking or closing, one failure per Close. Keep the recipe Delete exception and the separate export paint
rule.

- R-NS0X3 in `CONTRACT/settings-and-preferences.md`. Replace “an unseen failed page Save or export” with “an unseen
  refused Save or failed export” and “One is a page's Save refused after the user moved on” with “One is a Save, from a
  page or the close question, refused after the user moved on”.
- R-6EQWQ in `crates/gui/farhelm-gui/src/settings/INTERNALS.md`. Keep the general clean-form summary. Replace “Drawing
  the page takes a refused page Save's mark away, and so does an import.” with “For a Save from either the page or the
  close question, drawing the page or importing a configuration takes the refusal mark away.” Preserve any updated
  checkout example.

### Concerns

All six root triggers and the additional checks are negative. R-3BX7G and R-6D400 leave wire versions, host processes,
replay and snapshots unchanged. R-ZM4W8 has no stored format, default or restart change. R-QMPWJ leaves prior launches,
conversations and session paths alone. R-RDJKN and R-C5698 leave site requests, installer, updater, bundle and release
layout alone. Only the open Settings dialog changes. No CLI or terminal change, outbound connection, credential flow,
trust or destructive action, harness or provider dispatch, or public API change. The Settings and Notifications
contracts above change presentation only. Keyboard focus, credential delivery, Tensorlake key consent and transfer
ordering keep their existing contracts.

Run the whole-stack spec review once at step 11 of `plans/.agents/executing.md`, "Executing one plan", from the step 6
base through the tip. Follow `.agents/spec-compliance-review.md`, "Repeating a review". Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected runtime checks. Block under step 10 for an
unlisted change needing the maintainer unless a Decision covers it.

## Release note

No release note now; ask during the release.
