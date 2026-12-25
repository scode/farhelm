# Settings pages keep edits and stale messages go away

Messages in Settings go away once what they describe is over, and say only what is true. A refused save no longer pulls
you back to its page while you are doing something else, and Discard always takes a form out of what is being saved.

## Goal

Paths below are relative to `crates/gui/farhelm-gui/src/` unless they start with another top-level directory.

- The footer of the Notifications page says which of its cards save right away and which wait for Save. No page's footer
  says that a switch saves right away when it waits for Save.
- The Checkouts page no longer says that changes from the command line or an agent show there right away.
- While a credential is being deleted, its form says "Deleting…", on screen and to assistive technology. While it is
  being saved, it says "Saving…" as today.
- After a refused save of the file types or of the voice preamble, Discard removes the error together with the text it
  was about, and the "another change was already saving" line too. A refused Checkouts value keeps its reason, as today.
- After a done save followed by a new edit, Discard does not bring back the "Saved" line on the ntfy form, the file
  types field or a checkout field, in Settings and in a host's settings.
- When you choose Save on the question about unsaved changes and then discard a draft before its turn, that draft is not
  sent, the other drafts are still saved, and Settings then closes.
- Discard on a custom agent does nothing while that agent's save or deletion is out.
- When a page's Save is refused after you clicked or typed something else, Settings stays on the page you are on, keeps
  your search and leaves focus and typed text alone. The error is on its own page when you go there. When the refused
  form keeps no unsaved edit (today a Checkouts field) and its page is not on screen, the page's row in the list is
  marked until you see the page, and closing Settings before that shows the page instead; the next Close closes. A page
  covered by search results is not on screen. When you did nothing since pressing Save, the refusal is shown as today.
- The message about two different Tensorlake keys is shown only while the two typed keys differ.
- The result of a key Test, Save or Clear disappears from a Tensorlake key form when the saved key is changed from the
  other form.
- After a configuration import, no error remains from an earlier refused change to a shared setting that saves at once:
  a switch, the idle timeout, Appearance or the link choice.

## Outcomes

- `settings-footer-claims-switches-save.md` (`fix code`): reword the footer note, or give Notifications its own note.
  About 10 lines. PR 1.
- `checkouts-page-claims-live-updates.md` (`fix code`): drop the label from the Checkouts page. The entry names reading
  the values again when the page is shown as a larger shape; it is not asked for. About 15 lines. PR 1.
- `credential-delete-says-saving.md` (`fix code`): say "Deleting…" while the deletion is out. About 12 lines. PR 1.
- `discard-keeps-failed-save-error.md` (`fix code`): give the file types and voice preamble forms a user Discard that
  also clears the refusal and the busy line; do not do it in the shared draft for everyone, because checkout fields keep
  their reason (R-8YPQ2). About 45 lines. PR 2.
- `discard-revives-saved-line.md` (`fix code`): clear the saved mark in the Discard of the ntfy form, the file types
  form and the checkout field. About 45 lines. PR 2.
- `discard-not-withdrawn-from-close-save.md` (`fix code`): skip a form with nothing left to save when its turn comes, or
  count a discard as an edit that withdraws the approval. About 50 lines. PR 3.
- `trailing-custom-agent-discard-while-busy.md` (`fix code`): make Discard do nothing while a save or deletion is out,
  like the page's other actions, with a test. About 30 lines. PR 4.
- `refused-page-save-steals-page-and-focus.md` (`fix code`): note the press that started a page's save and do not jump
  when the user has done something since. The error stays on its page. Marking the page in the list is optional. About
  70 lines. PR 5.
- `key-conflict-message-outlives-conflict.md` (`fix code`): draw the message only while the two typed keys still differ,
  and extend the existing close test. About 15 lines. PR 7.
- `key-form-keeps-outcome-of-replaced-key.md` (`fix code`): remember the count of saved keys with each result and hide
  the result when it changes; a form's own save records the count after its own change. About 45 lines. Size gate: if
  the diff goes over about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the
  changelog fragment), execution blocks and brings the item back to the maintainer. The gate counts this outcome's lines
  alone. PR 6.
- `trailing-config-replaced-stale-refusals.md` (`fix code`): reset the four kinds of drafts in the function that handles
  an import. Leave out the import counter for late reads. About 30 lines. PR 8.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer decided:

- Every message that says something untrue gets the smallest correction that makes it true (footer, Checkouts label,
  "Deleting…").
- A message is tied to what it is about and goes away with it (refusals, "Saved", the key conflict, import leftovers).
  An earlier decision says the same for a result about a replaced key: close or invalidate it.
- Your last choice wins, and focus and typed text stay where they are (Discard during a closing save, a refused page
  save).
- Stray input is ignored for a custom agent's Discard, following the council's opinion.
- A checkout field keeps its reason after a refused save, so the shared draft code does not clear refusals for everyone.
- No import counter for reads that answer late.
- On 2026-12-24, on the planning questions page of this plan: the new wording of R-1PRZX, as quoted under "Spec
  compliance".

The planner chose:

- Notifications gets its own footer note; the shared note stays. The shared note is true on the other pages, and
  changing it would change almost every reference picture of Settings.
- Proposed words: "Sounds and announcements save right away. Blocked agents and ntfy alerts wait for Save." They name
  the cards, because the switches look alike. The user-facing text review may improve them, as long as they stay true.
- Closing skips a clean draft, rather than counting a discard as an edit. It is one condition in one place, covers every
  kind of form, and needs no new meaning for the edit counter.
- A page whose Save was refused after you moved on is marked in the section list when the refused form keeps no draft,
  which today means Checkouts. The other forms keep their draft and so their unsaved-changes dot. The outcome makes a
  mark optional and assumes that the refused edit is kept, but a refused Checkouts value is dropped (R-8YPQ2): without
  the mark, Settings could close without ever saying that the folder or command was not saved (R-0GZCQ).
- Closing Settings while that mark is still there shows the marked page instead of closing. A search that does not match
  the page takes its row out of the list, and a short window can leave the row out of view, so the mark alone does not
  keep R-0GZCQ. The check does not depend on whether the row is visible, which keeps it to one condition.
- The key conflict message is computed from the two drafts when drawn. If you make the keys differ again after such a
  close attempt, it comes back, which is true then.
- The count of saved keys is recorded when a result arrives, not when it was asked for. Today the results arrive in
  order. A plan that lets Test run beside other commands (`host-commands-do-not-wait`) holds both forms meanwhile, so no
  key changes under a Test from Settings.

## Implementation outline

New tests also go into the `enforced_by` lists of the rules they prove. Each PR corrects every comment in the files it
touches that describes the old lifetime of a message.

### PR 1, `01-true-words`

- `settings.rs`: where `FOOTER_NOTE` is drawn, choose a second constant when the Notifications section is shown. The
  existing conditions (no unsaved changes, not a custom agent) stay. Test in `settings/tests.rs`: Notifications shows
  its note, another page shows the shared one.
- `settings/frame.rs`, `Section::has_live_choices`: move `Checkouts` to the arm that returns false. Test in
  `settings/tests.rs`: the scope line (`settings-page-scope`) of Checkouts carries no such help, and that of Sessions
  does. The sentence is the line's accessible description, not its value, so the existing helper
  `accessible_help_contains` does not see it; read the description, or hover as `session_pane/header_tests.rs` does.
- `settings/credentials/editor.rs`, `footer`: the `credential-saving` line and its accessible name say "Deleting…" when
  `deleting` is set, "Saving…" otherwise. The element ID stays. Extend
  `settings/credential_tests.rs::back_and_cancel_wait_for_a_save_or_delete`.
- Not built: reading the Checkouts values again when the page is shown.
- The Notifications footer changes its reference pictures; `.agents/validation.md` says how to update them.
- Rules: R-2743Q, R-8BSR6, R-84MEN, R-FN3SH, R-EPBN2, R-XJ4F9, R-A39SS, R-C4076, R-R6TZG, R-PEX44, R-A0269.

### PR 2, `02-discard-clears-lines`

- `drafts.rs`: add a method on `DraftInput` that only clears the draft's refusal. `DraftInput::discard` stays as it is,
  since `CheckoutField::save_answered` uses it to drop a refused edit and keep the reason (R-8YPQ2). Correct the docs
  that say a refusal stays until the next save, there, in `settings/ntfy.rs` and in the module docs of
  `settings/file_types.rs`.
- `FileTypes::discard` (`settings/file_types.rs`) and `Preamble::discard` (`settings/voice.rs`) call it after the
  existing discard and reset `refused`.
- `NtfyAlerts::discard` (`settings/ntfy.rs`), `FileTypes::discard` and `CheckoutField::discard`
  (`settings/checkout_field.rs`) set `saved` to false. Host settings use the same `CheckoutField::discard`
  (`hosts/settings.rs`) and get the fix with it.
- Tests: press Discard at the end of
  `settings/file_types_tests.rs::a_refused_save_keeps_the_draft_and_shows_the_helms_words` and
  `::a_save_while_another_preference_save_is_out_says_so`, and of
  `settings/voice_tests.rs::a_failed_preamble_save_keeps_the_draft`, and assert that the line is gone. For "Saved":
  save, edit, Discard, and assert that the line is not drawn, once per form (for ntfy, extend
  `settings/tests.rs::discarding_an_ntfy_clear_unlocks_the_token_field`).
- Rules: R-66G6T, R-ZAXXN, R-68T9A, R-8YPQ2, R-67WK1, R-QDXYX, R-VJ0D4, R-MQYRV.

### PR 3, `03-discard-during-close-save`

- `settings/editing.rs`, `advance_loop`: after the next approved draft is found, continue with the following one when
  its state is `EditState::Clean`, before `permits` is asked. A draft that is saving is not clean and is still joined. A
  credential or custom agent whose deletion is out counts as clean and is skipped; `finish_loop` then leaves Settings
  open, as it does today when other work is out at the end of a closing save. It does not close by itself when that work
  settles. The same goes for a clean key or ntfy form whose Test or Clear is out, which stops the loop today. The loop
  sends nothing for a skipped draft and shows no page for it.
- Test in `settings/tests.rs`: with drafts in ntfy, a checkout field and a custom agent, press Close, then Save; while
  the ntfy save is out, open Checkouts and press Discard; answer the ntfy save. No checkout save is sent, the custom
  agent's is sent next, and Settings closes after it.
- The outcome's file types case (the default list stored as if chosen) cannot happen on main: the file types form is
  always first in the loop and is sent at once. The same condition covers it should the order change; no test is written
  for it.
- Rule text: R-7HPJ6 (see "Must change").
- Rules: R-7HPJ6, R-MBG7X, R-4ZHP5, R-NS0X3, R-NR1D5, R-4EZSC, R-0SXH8, R-56SP9, R-T2QB1, R-2805S.

### PR 4, `04-custom-agent-discard`

- `settings/custom_agents.rs`, `discard_shown`: also require that the agent is not busy, as Save and Delete do.
- Test in `settings/tests.rs`: Save and Discard in one update without a redraw (`test_support::click_before_redraw`);
  the typed values stay, and the page is clean after the reply.
- Rules: R-2JC9M, R-G9KB0, R-DT3YT.

### PR 5, `05-refused-save-stays-put`

- `settings/editing.rs`: `SaveLoop` also holds the `Mark` of a page Save's press, taken in `save_page`. One helper, used
  by both places that call `reveal_edit_failure` (`edit_finished` and the `holds_save` branch of `advance_loop`), skips
  the reveal when the loop came from a page Save and `focus::has_moved_on` says yes for that mark.
- Where the reveal is skipped, the refused form is clean afterwards and its page is not on screen (another section is
  selected, or search results cover it: a search leaves `SettingsDialog::shown` as it is), the dialog remembers the
  refusal (`CloseRefusal`, which names the section and the form) in one field. `settings/frame.rs` draws a small mark in
  the section's row, in the red that error lines use, adds "save failed" to the row's accessible name, as it does for
  unsaved changes, and says it in the row's hover help, for example "A save on this page failed. Open it to see why."
  Drawing the page forgets the mark, however it came back (its row, a search result, or clearing the search), and so
  does `configuration_replaced`. Today only a Checkouts field ends up clean after a refusal.
- `SettingsDialog::ask_to_close`: once nothing is out, and before it looks for unsaved edits, a remembered refusal is
  shown as `close_settled` shows one (the search cleared, the page opened, scrolled to the refused field), and Settings
  stays open. Drawing the page forgets the mark, so the next Close closes, or asks about unsaved edits as today.
- `close_settled` still runs afterwards. A Close or Escape pressed while the page save was out waits with its own mark
  and still shows the refusal that stopped it. Saves started from the close question behave as today.
- Not built: a mark for forms that keep their draft, which have the unsaved-changes dot, or for refused switches.
- Tests in `settings/tests.rs`: save a Checkouts value from the footer, open Notifications, type in the topic field,
  refuse the save. The page, the focus and the typed text stay; the Checkouts row carries the mark; opening Checkouts
  shows the error and removes the mark. With a search that Checkouts matches typed after the press, the search, focus
  and page stay and the row is marked; opening a result on another page keeps the mark, and clearing the search instead
  shows the error and removes it. With no input since the press, the refusal is revealed as today and no mark is drawn.
  With Close pressed meanwhile, the refusal is shown. With an unsaved post-clone command beside the refused folder, the
  row carries the mark as well as the dot. With a search that Checkouts does not match, Close after the refusal shows
  Checkouts with the error in view and the search cleared, and a second Close closes Settings; with an unsaved edit on
  another page, the second Close asks about it.
- Correct the docs in `settings/editing.rs` that say a refused save always shows its page (the module docs, `SaveLoop`,
  `advance_loop`, `edit_finished`).
- Rule text: a new rule and R-NS0X3 (see "Must change").
- Rules: R-V4P1S, R-8E0C9, R-51X61, R-1AA63, R-DJG9G, R-P7CB7, R-0GZCQ, R-8YPQ2, R-EV4ZQ, R-FCTN5, R-NR1D5, R-75NAZ,
  R-R6TZG, R-4J7VJ, R-X1F3D, R-JTDBW, R-MBG7X, R-NS0X3, R-7HPJ6.

### PR 6, `06-key-outcome`

- `settings/tensorlake_key.rs`: keep the account's `key_saves` count with each `outcome`, and let `outcome` return
  nothing when the count has changed. The Done branches of Save and Clear record their outcome after
  `TensorlakeAccount::key_saved` has counted the change; Test and refusals record the count at that moment. The field
  docs of `outcome` and `key_saves` say that a result is hidden once the count moves on.
- Tests in `settings/tensorlake_tests.rs`: Test in the Tensorlake page's form, then Save in the Credentials form, and
  return: no `tensorlake-key-outcome`. The same with Clear. A form's own "API key saved" and "API key cleared" are still
  shown.
- `settings/tensorlake/CONTRACT.md`: add `"crates/gui/farhelm-gui/src/settings/credentials"` to `depends`, and
  `"crates/gui/farhelm-gui/src/settings/tensorlake"` to `depends` in `settings/credentials/CONTRACT.md`. Each module
  uses the other (`credentials::storage_warning`, `tensorlake_key::TensorlakeKey`), and `scripts/spec-for check` reports
  both as undeclared. Skip an entry that is there by then.
- Rule text: R-6Z0H7 (see "Must change").
- Rules: R-6Z0H7, R-1TKV9, R-YX7JW, R-DHQA5, R-PWD01, R-17MA0, R-KJ5VF.

### PR 7, `07-key-conflict`

- `settings.rs`: draw `settings-key-conflict` only while `key_conflict` is set and `keys_disagree`
  (`settings/editing.rs`, made visible to its parent module) says so. Extend
  `settings/tensorlake_tests.rs::closing_with_two_different_key_drafts_never_chooses_one` by emptying one field.
- The picture scene `settings-credentials-key-conflict` (`goldens/settings.rs`, staged by `stage_settled_key_conflict`
  in `settings/editing.rs`) sets the flag with one typed key, so the message would vanish from it. Load the Tensorlake
  page's form there too and type a different key. The picture may gain that page's unsaved-changes dot.
- Rules: R-MBG7X, R-NS0X3, R-R6TZG.

### PR 8, `08-import-clears-refusals`

- `settings.rs`, `configuration_replaced`: load the switch drafts, the idle timeout, Appearance and the link choice
  anew, with the same starting values the dialog's constructor uses. They follow the pushed preferences when next drawn,
  as they do after opening Settings. This drops no save, because an import is refused while a preference save is out
  (R-818J3). Correct the function's doc comment, which says these need no reset, and the module docs of `settings.rs`
  ("Saving a choice"), which say the failure line stays until the next save starts.
- Not built: the import counter for late reads. The App page's automatic-updates switch is a setting of this device, not
  part of an import, and stays; its what's-new switch is a shared preference and is reset with the other switches.
- Test in `settings/transfer_tests.rs`, beside `a_successful_import_makes_other_sections_read_again`: refuse a switch
  (**Skip session confirmations**), the idle timeout, Appearance and the link choice, import, and visit the pages: no
  failure lines, and the imported values are shown.
- Rule text: R-YBFYG and R-1PRZX (see "Must change").
- Rules: R-YBFYG, R-1PRZX, R-5YFKT, R-818J3, R-GP73S, R-MX3GK, R-CC2S1.

Uncertain: which reference pictures change beyond Notifications and the key conflict; the comparison run tells.

## PR stack

Rule files are under `crates/gui/farhelm-gui/src/settings/` unless they start with `CONTRACT/`.

| # | Bookmark                       | Findings                                                                                                      | Rough size | Rule files edited                                                                              |
| - | ------------------------------ | ------------------------------------------------------------------------------------------------------------- | ---------- | ---------------------------------------------------------------------------------------------- |
| 1 | `01-true-words`                | `settings-footer-claims-switches-save`, `checkouts-page-claims-live-updates`, `credential-delete-says-saving` | 40         | none                                                                                           |
| 2 | `02-discard-clears-lines`      | `discard-keeps-failed-save-error`, `discard-revives-saved-line`                                               | 90         | none                                                                                           |
| 3 | `03-discard-during-close-save` | `discard-not-withdrawn-from-close-save`                                                                       | 50         | `CONTRACT/settings-and-preferences.md`                                                         |
| 4 | `04-custom-agent-discard`      | `trailing-custom-agent-discard-while-busy`                                                                    | 30         | none                                                                                           |
| 5 | `05-refused-save-stays-put`    | `refused-page-save-steals-page-and-focus`                                                                     | 120        | `INTERNALS.md`, `CONTRACT/settings-and-preferences.md`                                         |
| 6 | `06-key-outcome`               | `key-form-keeps-outcome-of-replaced-key`                                                                      | 45         | `tensorlake/INTERNALS.md`, manifests of `tensorlake/CONTRACT.md` and `credentials/CONTRACT.md` |
| 7 | `07-key-conflict`              | `key-conflict-message-outlives-conflict`                                                                      | 15         | none                                                                                           |
| 8 | `08-import-clears-refusals`    | `trailing-config-replaced-stale-refusals`                                                                     | 30         | `INTERNALS.md`, `CONTRACT/destructive-consent.md`                                              |

The two fixes of PR 2 are about 45 lines each. They share a PR because both change `FileTypes::discard`, and the other
changes are the same line in its siblings.

## Dependencies

None. These plans share code or text with this one, and each works in either order. Whichever lands second keeps both
plans' words.

- `host-commands-do-not-wait`: makes both Tensorlake key forms busy during Save, Clear and Test in
  `settings/tensorlake_key.rs`, and may add the same line to the Tensorlake manifest.
- `template-editor-refuses-bad-values`: touches the loading lines of the Credentials page, and adds the same dependency
  on `settings/tensorlake` to its manifest.
- `replaced-key-keeps-sandboxes`: reworks the key form's Save, adds a question, and changes R-6Z0H7 and R-FCTN5. Its
  form is not clean while that question is open, so PR 3 does not skip it. Its Done branch must also record the outcome
  after the count.
- `always-ask-before-hidden-loss`: adds a question to the footer in `settings/credentials/editor.rs`, beside the line PR
  1 changes.
- `config-transfer-is-safe`: changes R-YBFYG and R-818J3 and leaves `configuration_replaced` alone.
- `host-settings-keep-edits`: works on a host's settings, which share `CheckoutField::discard` with PR 2.
- `checkout-spares-never-block`: changes help text in `settings/checkouts.rs`.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/settings-pages-keep-edits`: after claiming the plan, find its directory with
`cargo xtask records path plan/settings-pages-keep-edits`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/settings-pages-keep-edits/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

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

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-settings-pages-keep-edits-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

Route the review of PR 2 with `crates/gui/farhelm-gui/src/hosts/settings.rs` as an extra path: the listing for the
changed files does not name the hosts module, which uses `CheckoutField::discard`.

### Must honor

- R-2743Q: switches outside forms save at once; forms save with the footer's Save. Only words change.
- R-8BSR6, R-84MEN, R-FN3SH: Blocked agents and ntfy alerts are one form, saved only when asked, with refusals inline.
- R-EPBN2, R-XJ4F9: sound switches save at once as shared preferences.
- R-A39SS: pushed preferences still reach the open window live, and their pages keep the label. The checkout values are
  read, not pushed, so dropping the label there takes nothing away.
- R-C4076, R-ZHDR3: checkout values are compared with the base shown on save, and a stale save is refused.
- R-R6TZG: the footer note, "Deleting…", the key conflict message and the mark of a failed save reach assistive
  technology.
- R-PEX44, R-A0269, R-RW2E7: the credential editor waits for its answer, with progress above the footer.
- R-8YPQ2: a refused checkout value is dropped and its reason stays; `DraftInput::discard` is unchanged.
- R-66G6T: a refused file types save keeps the draft and shows the reason inline.
- R-68T9A, R-ZAXXN, R-9VCZC: a failed save is reported, never retried and never treated as saved; each editor's own rule
  says whether the text stays. The user's Discard may then take the reason away.
- R-67WK1, R-QDXYX, R-RBT5F: pushes never overwrite touched fields, through the one text binding, and nothing changes
  what the user is typing.
- R-VJ0D4, R-MQYRV: a host's Checkouts page keeps its Discard and Save behavior.
- R-MBG7X, R-4ZHP5, R-NS0X3: the close question, the order of its saves and where a refusal stops it stay as they are;
  an unseen refusal only comes before the question. Two different keys are never settled for the user.
- R-NR1D5, R-4EZSC: a close waits for work that is out, a refusal among it keeps Settings open on its page, and input
  meanwhile cancels that close. PR 5 changes only the page save's own reveal.
- R-0SXH8, R-56SP9, R-T2QB1: what keeps Settings open after a closing save.
- R-FCTN5, R-EV4ZQ, R-75NAZ: a refusal that stops a close is shown; drafts and outcome lines survive switching pages.
- R-2JC9M, R-G9KB0, R-DT3YT: footer buttons act only on what they were shown offering.
- R-V4P1S, R-8E0C9, R-51X61, R-1AA63: a later result moves no focus once the user has moved on, by the existing test.
- R-DJG9G, R-P7CB7: with no input since the press, a refusal is shown as today; switching apps is not input.
- R-KR9GC, R-2805S: focus stays in Settings, and no question closes that a rule does not already let a close or an
  import take away.
- R-0GZCQ: a refused save is surfaced, also when its form keeps no draft or a search hides its page's row, and Settings
  never closes as though it succeeded.
- R-KJ5VF, R-1TKV9, R-YX7JW: the two key forms behave the same and share the saved key's metadata, never drafts or
  outcomes.
- R-DHQA5, R-PWD01, R-QAZZH, R-RAVMJ, R-R2Y93: Test uses the saved key; the sandbox list's reset and the key's secrecy
  are unchanged.
- R-17MA0: Test and key saves answer in order, which the recorded count relies on.
- R-5YFKT, R-818J3, R-CC2S1: what an import replaces, and what refuses it.
- R-1PRZX, R-0CP42: a refused change of Skip session confirmations leaves the stored choice in force and says so.
- R-4J7VJ: the mark of a failed save has hover text.
- R-X1F3D: Escape in Search clears the query and brings the page back.
- R-JTDBW: an active search lists only matching sections. The mark adds no row to it.
- R-D49ES: the import question names every unsaved draft the import drops. The four kinds of draft PR 8 resets save at
  once and hold no unsaved input then.
- R-V4FJX, R-7P3DR: no notice outlives the dialog, and a saving Save stays busy, not disabled.
- R-87W6Z, R-CQFT2, R-JTP60: a credential's kept draft, its Delete limits and its missed hosts are unchanged.
- R-GP73S, R-MX3GK: a refused immediate choice reverts and says so, until an import resets it.

### Must change

These follow from their outcomes, except the close that shows an unseen refusal (the new rule and R-NS0X3), which
follows from R-0GZCQ. All but R-1PRZX are feature-level rules without a security meaning, and no guarantee gets weaker.
R-1PRZX stands in the part about consent, and the maintainer approved its exact wording on 2026-12-24. Only the lifetime
of an error line changes: which confirmations are skipped and when they come back stay as they are. Each gets its
history entry as the spec tree prescribes; R-1PRZX's records that approval (R-SMCM7).

**R-7HPJ6**, `CONTRACT/settings-and-preferences.md`, PR 3. Follows from "Skip a form with nothing left to save when its
turn comes".

- Current summary: "Settings close answers and page Saves apply only to the drafts present when they started; new or
  changed drafts stay in Settings for a fresh action."
- Proposed summary: "Settings close answers and page Saves apply only to the drafts present when they started; one with
  nothing left to save when its turn comes is skipped, and new or changed drafts stay in Settings for a fresh action."
- Current detail: "The close answers apply to the drafts listed when the question opened, and a page Save to the drafts
  it started with."
- Proposed detail: "The close answers apply to the drafts listed when the question opened, and a page Save to the drafts
  it started with. A listed draft the user discards before its turn is not sent and stops nothing: the other drafts are
  still saved, and a closing Save then closes Settings unless something else keeps it open."

**New rule**, `crates/gui/farhelm-gui/src/settings/INTERNALS.md`, "Footers and layout", after R-2JC9M, PR 5. Mint its ID
with `scripts/spec-for new-id`. Follows from "don't jump when the user has done something since. The error stays on its
page; optionally mark that page in the list."

- Current: none.
- Proposed summary: "A page Save refused after the user moved on changes no page, search or focus, unless a waiting
  close shows it (R-FCTN5). Its error waits on its own page. When the form kept no unsaved edit and the page is not on
  screen, the page's row in the section list is marked until the page is drawn, and a close asked before then shows the
  page instead of closing."
- Proposed heading: "A refused page Save does not pull the user back"
- Proposed detail: "Beyond R-V4P1S: moving on is judged from the press of that Save (R-8E0C9). With no input since, the
  refused form's page is shown. This rule covers page Saves only; which page a refusal that stops a close shows is in
  R-MBG7X and R-FCTN5. A form that keeps its refused draft has its unsaved-changes dot; a refused checkout value is
  dropped (R-8YPQ2) and leaves none, so without the mark and the stopped close Settings could close with the failure
  unseen (R-0GZCQ). The mark alone is not enough: a search lists only matching sections (R-JTDBW) and can hide it. The
  stopped close scrolls to the refusal like R-FCTN5, and comes before the question about unsaved edits; the next close
  goes on as usual. A page covered by search results is not on screen. Drawing the page takes the mark away, and so does
  an import."

**R-NS0X3**, `CONTRACT/settings-and-preferences.md`, PR 5. Follows from R-0GZCQ: "a dialog never closes as though a
failed operation succeeded". The product part has to say what the new rule does to this question.

- Current summary: "Closing Settings with unsaved changes asks once, naming the affected forms, with **Keep editing**,
  **Discard** and **Save** (page shown in detail)."
- Proposed summary: "Closing Settings with unsaved changes asks once, naming the affected forms, with **Keep editing**,
  **Discard** and **Save** (page shown, and a failed page Save that is shown first, in detail)."
- Current sentence of the detail: "After any outstanding work (R-NR1D5), closing with unsaved changes asks once."
- Proposed, in its place: "After any outstanding work (R-NR1D5), closing with unsaved changes asks once. One thing comes
  before the question: when a page's Save was refused after the user moved on, its form kept no unsaved edit and the
  page has not been on screen since, a close shows that page with its error instead of asking or closing. The next close
  goes on as usual."
- The rest of the detail stays.

**R-6Z0H7**, `crates/gui/farhelm-gui/src/settings/tensorlake/INTERNALS.md`, PR 6. Follows from "Remember the count of
saved keys with each result and hide the result when it changes." The text is main's; `replaced-key-keeps-sandboxes`
adds to the list of what the forms share, and its words stay. The edit also corrects a stale phrase: `TensorlakeAccount`
has no "test discovery revision", only counts of key changes and of answers, and a Test moves neither (R-R2Y93).

- Current summary: "Settings holds one Tensorlake account context for both key forms; the forms share only acknowledged
  metadata, discovery revisions and request serialization, never drafts or outcomes."
- Proposed summary: "Settings holds one Tensorlake account context for both key forms; the forms share only acknowledged
  metadata, counts of key changes and account answers, and request serialization, never drafts or outcomes, and a form
  stops showing an outcome once the other form changes the key."
- Current detail: "Beyond R-1TKV9: The Settings dialog owns one Tensorlake account context above both mounted panels
  (Credentials and Tensorlake; `crates/gui/farhelm-gui/src/settings/tensorlake_key.rs`). The key editors share only
  acknowledged metadata, key and test discovery revisions, and the serialization of key requests. Each editor's secret
  draft and its outcomes stay local to that editor."
- Proposed detail: "Beyond R-1TKV9: The Settings dialog owns one Tensorlake account context above both mounted panels
  (Credentials and Tensorlake; `crates/gui/farhelm-gui/src/settings/tensorlake_key.rs`). The key editors share only
  acknowledged metadata, the counts of key changes and of account answers, and the serialization of key requests. A Test
  moves neither count (R-R2Y93). Each editor's secret draft and its outcomes stay local to that editor. An outcome is
  shown only until the saved key changes: a done Save or Clear in the other form retires it."

**R-YBFYG**, `crates/gui/farhelm-gui/src/settings/INTERNALS.md`, PR 8. Follows from "Reset the four kinds of drafts in
the same function." The text is main's; `config-transfer-is-safe` changes other sentences of the rule, and its words
stay.

- Current summary: "The Export & import page owns its panel, export and inspection tasks; the operation store runs the
  import on the import key and owns its wait, so the key is freed when the request ends even if the page goes, and an
  import that may have committed resets every other lazily made section."
- Proposed summary: "The Export & import page owns its panel, export and inspection tasks; the operation store runs the
  import on the import key and owns its wait, so the key is freed when the request ends even if the page goes, and an
  import that may have committed resets every other lazily made section and the shared choices that save at once."
- Current sentence of the detail: "An import that succeeded, or whose answer leaves it unknown whether the helm
  committed it (a lost connection, a server error), drops the dialog's lazily made sections with their drafts, failure
  lines and refused presses (`SettingsDialog::configuration_replaced`) and closes the question; a refusal the helm gives
  before changing anything keeps them and the question."
- Proposed, in its place: "An import that succeeded, or whose answer leaves it unknown whether the helm committed it (a
  lost connection, a server error), drops the dialog's lazily made sections with their drafts, failure lines and refused
  presses (`SettingsDialog::configuration_replaced`) and closes the question; a refusal the helm gives before changing
  anything keeps them and the question. The same reset starts the drafts of the shared choices that save at once (the
  switches, idle auto-suspend, Appearance and the Terminal link choice) anew, so no failure line from before the import
  stays beside an imported value. This device's own App switch is not part of an import and stays."
- The rest of the detail stays.

**R-1PRZX**, `CONTRACT/destructive-consent.md`, PR 8. Follows from "Reset the four kinds of drafts in the same
function." and "A message is tied to what it is about and goes away with it." The summary stays.

- Current sentence of the detail: "The error stays until that switch's next save starts."
- Proposed, in its place: "The error stays until that switch's next save starts, or until a configuration import that
  may have replaced the choice (R-5YFKT)."

### Concerns

- R-3BX7G (supervisor wire): no, only the desktop app's settings dialogs change.
- R-6D400 (terminal and agent host wire): no, for the same reason.
- R-RDJKN (release site and web): no, nothing is fetched or sent there.
- R-ZM4W8 (persisted state): no, nothing stored changes in format, meaning or default.
- R-QMPWJ (running sessions): no, sessions are not involved.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no, the same requests are sent with the same bodies; none is sent for a
  discarded draft.
- What survives a restart or what a running session needs after an update: no, all state touched lives in the open
  dialog.
- Installer, updater, Mac bundle, release site: no.
- The CLI surface or an agent's terminal: no.
- Outbound connection, credential flow, trust decision, destructive action: no. The key forms change only when a result
  is shown, the credential form only the word it shows during a deletion, and the error beside Skip session
  confirmations now also ends with an import.
- Per-harness or per-provider branch in shared code: no.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim afbcc2).
>
> ### What is done
>
> This plan corrects messages in Settings that are untrue or stay too long, and stops Settings from pulling you back to
> a page while you are doing something else. It settles eleven review findings. Everything is built, tested and
> reviewed, in eight draft pull requests: [#6540](https://github.com/scode/farhelm/pull/6540/changes),
> [#6542](https://github.com/scode/farhelm/pull/6542/changes),
> [#6544](https://github.com/scode/farhelm/pull/6544/changes),
> [#6546](https://github.com/scode/farhelm/pull/6546/changes),
> [#6547](https://github.com/scode/farhelm/pull/6547/changes),
> [#6548](https://github.com/scode/farhelm/pull/6548/changes),
> [#6549](https://github.com/scode/farhelm/pull/6549/changes) and
> [#6550](https://github.com/scode/farhelm/pull/6550/changes).
>
> One step is left that this run can't do itself: the review of the wording.
>
> For your information, not questions, two things about the fix that hides an outdated key result:
>
> - It has 106 changed lines, 84 added and 22 removed. Its triage entry says to stop if it goes over about 100. I read
>   106 as about 100 and carried on.
> - It adds one rare case where Settings stays open without a reason. You start a Tensorlake key Test, save a key on the
>   other page while it runs, and press Close. If the Test then fails and the save succeeds, Settings stays open, but
>   the Test's error is already hidden because the key has changed. A fix would go well past the size limit. The plan
>   `host-commands-do-not-wait`, which has not landed yet, makes the case impossible.
>
> ### Question: how should the wording review be settled?
>
> Every plan that changes text a user sees gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account.
>
> These are the new or changed texts:
>
> - The footer of the Notifications page: "Sounds and announcements save right away. Blocked agents and ntfy alerts wait
>   for Save." It used to say "Switches save right away. Form changes wait for Save.", which isn't true for the switches
>   of Blocked agents and ntfy alerts.
> - "Deleting…" in a credential's form while the credential is being deleted. It used to say "Saving…".
> - A red "!" beside Checkouts in the list of Settings pages, when a folder or post-clone command could not be saved
>   after you had moved on, until you look at the page. Its help says "A save on this page failed. Open it to see why.",
>   and a screen reader hears "save failed" with the page's name.
>
> The Checkouts page also loses its remark that changes from the command line or an agent show there right away. That
> was untrue, and nothing replaces it.
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer** (recommended).
>    The range is `8387deba94bf161bece116c65ce1bf72042bfaaa..ea47813070e1538a094c086880588f67c1e29dc5`. Earlier plans
>    that stopped for this reason were settled this way, on the machine of the agent that lands the plans. The next
>    agent to take this plan applies the findings and delivers. It needs nothing from you while that machine is signed
>    in, and one sign-in to Antigravity otherwise.
> 2. **Accept the texts as they are, for this plan only.** The next agent delivers without the review, and the report
>    says so. The risk is small: there are three short texts, and the code and rule reviews found nothing untrue in
>    them.
>
> If no machine is signed in and that can't change soon, take the second.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`8387deba94..ea47813070`, #6540, #6542, #6544 and #6546 to #6550). Its findings follow in full. The list below says
which to take. Keep the meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- There is one finding. Take it. Applying it needs no second wording review.
- If the mark can only ever appear beside Checkouts today, a plain sentence that names Checkouts is enough.
- 106 changed lines for the fix that hides an outdated key result count as "about 100". Keep saying so in the report, as
  you do now.
- The rare case where Settings stays open without a reason can stay as it is. `host-commands-do-not-wait` is finished
  and waits to land, so keep the case in the report, with that plan as the one that ends it.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

- **Location**: `crates/gui/farhelm-gui/src/settings/frame.rs:411`
  (`Settings -> navigation sidebar -> row marked with !`)
  - **Before**: `"A save on this page failed. Open it to see why."`
  - **After**: `"A save on the {label} page failed. Open it to see why."` (for Checkouts:
    `"A save on the Checkouts page failed. Open it to see why."`; for `Section::CustomAgent`, compose with
    `HostSentence` like `Section::nav_help` in `crates/gui/farhelm-gui/src/settings/custom_agents.rs:67-76` so a custom
    agent's name stays escaped)
  - **Why**: Surface accuracy — this hover help sits on a closed page's row in the sidebar list while another page or
    search results are open beside it, so `"on this page"` clashes with `"Open it"` and with the footer's
    `"on this page"` (`crates/gui/farhelm-gui/src/settings/editing.rs:826,844`), which refers to the currently open
    page; naming the section matches `Section::nav_help` (`"Show {label} settings"`). No spec rule or changelog fragment
    quotes this tooltip verbatim.
