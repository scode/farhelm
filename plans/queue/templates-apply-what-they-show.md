# Templates apply and launch what they show

A template fills the session launcher with what it says, and a template shortcut starts the template it named. Renames
that stopped halfway can be finished, and the help and messages around templates say what really happens.

## Goal

- After a template puts the home folder of a new sandbox or container in the launcher, that folder is the destination,
  also when a GitHub repository was chosen before it.
- When several templates applied in one go leave the agent and come back to it with a more dangerous permission, the red
  permission banner appears, names both permissions, and gives a true reason. Undo restores the form from before the
  templates.
- When a second template brings a different base name for a new checkout, the name starts without a number and gets one
  only if it is taken itself.
- A template name completed with Tab starts exactly that template on Enter. If it is gone, the whole sequence is refused
  and says so.
- Pressing Save again finishes a template rename that stopped partway, and a shortcut key left over under the new name
  no longer makes the rename fail.
- When Undo of a template deletion fails, the reason is on screen, whatever the editor said before.
- The help for a template that is marked for quick launch but incomplete says that the shortcut opens the session
  launcher with it applied. The help for number keys and the quick-launch mark says that each belongs to one template,
  and says separately what an agent template and a command template need.
- Holding Enter in Save as template sends one save, not one per key repeat.
- The switcher's Quick launch row starts the template it names, even if the mark moved just before the press.
- Turning off the post-clone command for all hosts says that it is off for hosts without their own command.

## Outcomes

All are `fix code`. The rule edits below follow from them.

- `home-folder-template-keeps-old-repository.md` (PR 1): when a template's folder applies in a new environment, switch
  the destination to Folder the way the form's own control does. Test it with a repository chosen first. Size gate: over
  about 100 lines (code, tests and docs, without the triage bookkeeping and the changelog fragment) blocks.
- `stacked-templates-raise-permission-unwarned.md` (PR 2): judge the batch even when it ends on the agent it began with,
  and word the banner for that case. The entry's alternative is to keep a permission the final agent supports.
- `second-base-name-inherits-number.md` (PR 3): restart the numbering whenever the base name's text changes, with a test
  that applies two templates in turn. Size gate: over about 100 lines, counted the same way, blocks.
- `completed-name-launches-longer-named-template.md` (PR 4): a name completed with Tab matches exactly at Enter and is
  refused when it is gone. This overturns a deliberate, tested choice.
- `interrupted-template-rename-cannot-resume.md` (PR 5): drop the new name's stale key when moving the old name's key,
  and let Save continue a rename whose new name it already stored instead of refusing it as taken.
- `refused-template-undo-hidden-by-old-message.md` (PR 6): clear the editor's status when Undo starts, and test that
  order. Size gate: over about 100 lines, counted the same way, blocks.
- `incomplete-marked-template-help-promises-launch.md` (PR 6): add a marked-but-incomplete case to both help texts,
  saying it opens New to be completed. Best done together with the next one.
- `trailing-template-shortcut-help-drops-uniqueness.md` (PR 6): put "Only one template can hold each key." back in the
  key's help, or drop uniqueness from R-MMHY4 for keys. The wording needs the user-facing text review.
- `held-enter-shows-template-name-error.md` (PR 6): ignore held repeats of Enter in this field, as the other forms do.
- `quick-launch-row-starts-other-template.md` (PR 7): the row starts the template it names, through the by-name path the
  Cmd+J list uses. Needs a sentence in R-TD05W.
- `global-post-clone-clear-says-this-host.md` (PR 8): choose the words from the scope, for example "disables the hook
  for hosts without their own command" for all machines, with a test.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer decided:

- Fix the cases where Farhelm would act wrongly or leave the user stuck. The unwarned permission is one of them.
- Correct every message that says something untrue, each with the smallest correction that makes it true.
- Refuse to save what can never work, or remove the limit, unless that is extremely complex.
- Ignore stray input as the council proposed. That covers the completed name, the held Enter and the Quick launch row.

The planner chose:

- Warn, rather than keep the permission (PR 2). It is the entry's first choice, and keeping the permission would make a
  template differ from the same edits by hand (R-VBXRE).
- The banner reads "Permissions changed: Approve → YOLO - applying these templates together didn't keep Approve." It is
  true both when a switch dropped the permission and when a template on the way chose the new one. The usual ending,
  "Goose doesn't support Approve", would be false here. It is just as false when the templates end on another agent that
  offers the earlier permission (Goose on Approve, then Codex and OMP), so the new ending is used whenever the final
  agent offers it. That needs no more code than covering the return alone.
- Applying the same base name again keeps its place in the numbering (PR 3), because its text did not change.
- A completed name is an exact-name reference like the one a number key holds (PR 4), so its refusal reuses "Template …
  is no longer available". Inside the launcher a missing key or ⚡ template gets that sentence too, instead of "A
  shortcut in this sequence isn't assigned or its template is missing". The sentence names what is gone and is true for
  all three, and a second kind of refusal would only keep the vaguer words. Unknown and ambiguous typed words are still
  reported first, as today.
- A rename is resumed only in the editor that started it, for the new name that editor stored (PR 5). Nothing is saved
  for later sessions, since the outcome asks only that Save can continue.
- The new name counts as the editor's own after the first step, so Save writes the draft over it even if an agent has
  changed it since. That is the accepted last-write-wins rule (R-RDBA3, R-TSDZ2).
- Put the key sentence back, rather than drop uniqueness from R-MMHY4 (PR 6). The finding also reports the mark's help
  and the eligibility hint. Both get their missing words in the same change, since the finding is removed as a whole.
- The Quick launch row behaves as today unless the mark changed after the row was drawn (PR 7). So a mark on a missing
  template still opens Templates, and unreadable shortcuts are still refused, as
  `the_quick_launch_row_keeps_the_last_mark_and_refuses_while_the_bindings_are_unreadable` pins. Always starting the
  drawn name would be shorter but would change both. A row that offered "Mark a template" never launches a template
  marked since.
- The held Enter fix shares PR 6 although it is in another file of the same dialogs, because it is about 15 lines. The
  Quick launch row has its own PR: other code, and its own rule text.

The maintainer answered on 2026-12-24:

- Question (PR 2): when templates applied together leave an agent and come back to it, should the red banner also appear
  if one of them chose the more dangerous permission itself? Choice: "Yes, show the banner". Batches that end on another
  agent are judged that way today.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-2456G,
  R-5RZZ4, R-T0FGA, R-RJXBB, R-NX9XK.

## Implementation outline

Paths are under `crates/gui/farhelm-gui/src/` unless they start with `crates/`.

### PR 1: home folder

In `replay` (`templates/apply.rs`), call `draft.choose_destination(DestinationKind::Folder)` just before
`draft.edit_folder(..)`. Without an environment the result is what `edit_folder` alone gives. With one, `edit_folder`
does nothing and the first call clears the checkout, as the form's control does. Replace with and Restart with hold
their destination in both methods. Rules: R-GGHZ4, R-VBXRE, R-DSP39, R-P14BV, R-GMYWK.

Do not change `edit_folder`, whose environment check also protects the hand-edited field.

Tests in `templates/apply_tests.rs`: a repository chosen by hand, then a template with a container and the home folder,
ends on Folder with no checkout; the same with the repository set by an earlier template of one batch; and a template
that names only the environment keeps the repository, which guards against clearing too much.

### PR 2: permission warning

`escalation_since` (`launcher/draft.rs`) returns nothing when both drafts have the same agent. Drop that check, and say
in its docs that callers ask only after the agent type changed. Its two callers know that: `switch_agent`, which calls
it always today, then calls it only when its `switched_agent` is true, and `apply` (`templates/apply.rs`) remembers
whether any step changed the agent type and calls it only then. `Applied::switched_agent` cannot serve for that, since
it also counts a changed custom registration. Hand edits, and batches that never change the agent type, are judged as
today.

A shell in the middle does not matter: Goose, Bash, Goose is judged by its two ends, as Goose, Bash, Codex is today.

`Escalation::message` picks the new sentence when the banner's agent offers the earlier permission
(`LaunchHarness::offers_permission`), so no field is added. A switch by hand never does that: it drops only a permission
the new agent lacks, or a default that the new agent then has too. The rest of the banner, its Undo included, is reused.
Update the docs of `escalation_since`, `apply`, `message` and `launcher/view/escalation.rs`, which quotes R-2456G.
Rules: R-4XYRN, R-2456G, R-5RZZ4, R-T0FGA, R-TBNWK, R-T7TEN.

Not built: a new kind of banner, or a check on each template of a batch.

Tests in `templates/apply_tests.rs`: Goose on Approve, then a Codex template and a Goose template in one batch, gives an
escalation from Approve to YOLO with the new sentence and an Undo to the first draft; Codex, Claude, Codex without a
permission change gives none; a last template that names the permission itself gives none; Goose on Approve, then Codex
and OMP, gives one to Guarded with the new sentence; and Goose on Approve, then Codex with YOLO and Goose, gives one.

### PR 3: numbering

In `edit_name` (`launcher/draft.rs`), reset the checkout's `naming` when the new text differs from the held name, or
when the held name was still untouched. The second case covers a Clone whose numbered base was `<title>-clone`: a
template naming it `<title>` is a new base although the text is equal. Hand typing goes through the same method and is
exact anyway (R-DAS1X). Say in the docs of `edit_name` and of `Checkout`'s `naming` why the numbering restarts, and
correct the docs of `CheckoutNameSequence` (`crates/farhelm-proto/src/github_checkout.rs`): the caller starts a fresh
sequence when the host, the repository or the base name changes. That file gets no code change. The view already asks
for a new preview when the checkout's name changes. Rules: R-YT3JS, R-M7QSN, R-YVWZJ.

Tests in `templates/apply_tests.rs`: with a repository chosen, apply base `review`, advance it to `review-3`, then apply
base `docs`: the name is `docs`. Applying `review` again instead keeps `review-3`. In `launcher/checkout_tests.rs`: the
Clone case above.

### PR 4: completed name

In `templates/sequence.rs`, add `Entry::Completed(String)`, which `tab` queues instead of `Entry::Word`. In `enter`, the
second loop, which already matches a key's bound name exactly and refuses a missing one with `Refusal::Missing`, takes
it with the completed name as the bound name. `view` shows it as a name, and `reads_bindings` says no. The new entry
kind makes the compiler point at every other match. `Refusal::launcher_sentence` returns `sentence()` for `Missing`, so
the launcher names what is gone. Correct the docs of `Entry`, `Chip`, `Refusal::UnknownWord`, `Refusal::Missing`,
`launcher_sentence` and `enter`. Rules: R-S2VJ4, R-6TN6J, R-NRR41, R-RJXBB, R-NX9XK, R-G97KT, R-S4VRW, R-0GZCQ.

Tests in `templates/sequence_tests.rs`: `a_completed_name_is_matched_again_at_enter` pins the old choice. Rewrite it as
`a_completed_name_is_exact_at_enter`: gone means `Missing`, also when `old project 2` exists, and still there means
applied. Add that an unknown typed word later in the same sequence is still reported first, and that the launcher names
a missing completed name (`key_refusals_choose_a_hint_and_a_launcher_sentence` pins the old words for `Missing`). Update
the entries that the Tab tests there and in `templates/armed_tests.rs` expect, and the test's name in
`docs/gpui/parity/templates-and-quick-launch.md`.

### PR 5: interrupted rename

- Keys: in `rename_from` (`templates/editor.rs`), when `bindings.key_of(&old)` is a key, write
  `bindings.keys_with(&new, Some(key))`, which the key menu already uses. It frees any key the new name holds and moves
  the old one. When the old name holds none, change nothing. Delete `keys_renamed` (`templates/shortcuts.rs`), which had
  no other caller: its map could name one template twice, and the helm refuses that (R-W02KS).
- `Editor` (`templates/editor.rs`): remember the new name once the rename's first step has succeeded (in `settled`), and
  forget it in `finish_save`. `refusal` leaves that name out of the names it passes to `name_refusal`, so only the taken
  check changes, and only for that name. Save then runs the same four steps again. `rename_from` already skips a mark or
  key that has moved.
- `save`: when the store no longer holds the old template (an agent deleted it meanwhile), send a plain save under the
  new name instead of a rename. The rename's last step would otherwise be refused as not found on every retry.

Point R-NE523's `enforced_by` and line 64 of `docs/gpui/parity/templates-and-quick-launch.md` at the editor's rename
test, since both name the test that goes with `keys_renamed`.

Not built: saved progress across dialogs, a repair of renames interrupted earlier, or a new helm request that renames in
one step. Rules: R-Y3VFW, R-NE523, R-ERVXQ, R-RDBA3, R-TSDZ2.

Tests: `a_rename_moves_only_the_old_names_key` goes with `keys_renamed`; the editor's rename test already pins that
another template's key stays. In `templates/editor_tests.rs`: a rename to a name with a stale key writes a map with only
the old name's key for it; after a refused key move, Save sends the new name, the key and the deletion, and the editor
then holds the new name; after a rename whose old template is gone, Save sends one write and no deletion; and after a
stopped rename, a third name that belongs to another template is still refused.

### PR 6: four small fixes in the template dialogs

- Undo (`templates/dialog.rs`): in `restore`, after the check for a write in flight, clear the open editor's status
  through a small `Editor` method. Say so in the docs of `Editor`'s `status`. Test in `templates/leave_tests.rs`: an
  editor showing a refused save, then a refused Undo, shows "Can't restore …". Rules: R-0GZCQ, R-F116A, R-95N90.
- Help texts (`bolt_help` and `key_help` in `templates/shortcuts.rs`, `quick_state` in `templates/editor.rs`). Judge the
  marked cases of `quick_state` on the stored template, as its mark is. Proposed words, subject to the user-facing text
  review:
  - Marked and incomplete, on the mark: "{chord} opens the session launcher with this template applied, since it can't
    launch on its own. Only one template can be marked ⚡. Click to turn off."
  - Marked and incomplete, in the editor: "⚡ Marked for quick launch, but it can't launch on its own yet. {chord} opens
    the session launcher with it applied."
  - Not marked and incomplete, on the mark: "Can't mark for quick launch yet. An agent template needs a built-in or
    registered custom agent, a command template a command. {chord} uses the template that is marked ⚡. Only one
    template can be marked."
  - Not marked and incomplete, in the editor: "Can't be used for quick launch yet. An agent template needs a built-in or
    registered custom agent, a command template a command."
  - Every number key help: "Only one template can hold each key." before its last sentence.

  Extend the help tests in `templates/shortcuts_tests.rs` and
  `the_quick_launch_line_says_whether_the_template_holds_the_mark` in `templates/editor_tests.rs`. Rules: R-MMHY4,
  R-4FH5Z, R-W7W3F.
- Held Enter (`templates/save_panel.rs`): match `TextInputEvent::Submitted { held: false, .. }`. Test in
  `templates/save_tests.rs`: with a refused name, a fresh Enter and its repeats leave one refusal and send nothing, and
  with a good name whose save the helm refuses, the repeats send no second save. Rules: R-THAAP, R-9K1CK, R-TJPYT.

### PR 7: Quick launch row

In `templates/rows.rs` and `session_list/quick_switcher.rs`, the switcher takes the marked name when it draws the row,
uses it for the label, and hands it to `quick_launch_from_switcher` on a click or Enter:

- If it is still the current mark, or both are none, dispatch the mark as today.
- If a name was drawn and the mark has changed or was cleared, dispatch `Reference::Name(drawn)` with
  `Origin::Switcher`.
- If no name was drawn but one is marked now, open Templates with the mark hint through `dispatch::refused`, after
  `dispatch::refused_unavailable`, which `dispatch` also asks first (R-RTA1T).

Correct the docs in `quick_switcher.rs` (the module's and `pick_quick_launch`'s) and in `rows.rs` that call this the ⚡
chord's own path. Rules: R-TD05W, R-DMFYA, R-G9KB0, R-DT3YT, R-K4BPH, R-FW585, R-NRZS2.

Tests in `templates/rows_tests.rs`: draw `go`, move the mark, act: `go` starts; draw `go`, clear the mark, act: `go`
starts; draw none, mark `go`, act: Templates opens and nothing starts. Add one click test through the switcher in
`session_list/quick_switcher/tests.rs`.

A row redrawn while the mouse button is down acts on the name shown at release. R-5NHH8 accepts that, and the switcher's
other rows do the same.

### PR 8: post-clone message

In the `SetPostClone` arm of `crates/farhelm-helm/src/checkout_config.rs`, choose the words for an empty command by
`host`. With a host they stay as they are. Without one: "set post-clone command to empty (disables the hook for hosts
without their own command)". Test both beside the module's other tests. Rules: R-6ZYVA, R-QCSJ1, R-TA02J.

### Uncertain

- All eleven findings were confirmed by reading the code on main. None was reproduced.
- PR 2's banner shows only where the launcher is open. A quick launch out of sight has no banner for any switch today,
  and this plan does not change that.

## PR stack

| PR | Bookmark            | Findings                                        | Size | Rule files                                                                                            |
| -- | ------------------- | ----------------------------------------------- | ---- | ----------------------------------------------------------------------------------------------------- |
| 1  | `home-folder`       | `home-folder-template-keeps-old-repository`     | ~40  | none                                                                                                  |
| 2  | `permission-banner` | `stacked-templates-raise-permission-unwarned`   | ~70  | `CONTRACT/launch-agent-options.md`, `launcher/launch/INTERNALS.md`, `templates/INTERNALS.md`, history |
| 3  | `base-name-number`  | `second-base-name-inherits-number`              | ~50  | `CONTRACT/checkouts.md`                                                                               |
| 4  | `completed-name`    | `completed-name-launches-longer-named-template` | ~60  | `CONTRACT/templates-quick-launch.md`, `templates/INTERNALS.md`, history                               |
| 5  | `resume-rename`     | `interrupted-template-rename-cannot-resume`     | ~120 | `templates/CONTRACT.md`, `CONTRACT/templates-quick-launch.md`                                         |
| 6  | `dialog-fixes`      | the Undo, two help and held Enter findings      | ~110 | none                                                                                                  |
| 7  | `quick-launch-row`  | `quick-launch-row-starts-other-template`        | ~60  | `templates/CONTRACT.md`, `CONTRACT/desktop-chrome-and-ui.md`                                          |
| 8  | `post-clone-words`  | `global-post-clone-clear-says-this-host`        | ~20  | none                                                                                                  |

## Dependencies

None. These queued plans edit the same places, and either order works. The executor starts from the text then on main
and keeps the other plan's words:

- `folders-stay-with-their-machine`: the destination lines of `replay` and `choose_destination` (PR 1).
- `launch-answers-tell-the-truth`: `templates/dispatch.rs`, `session_list/quick_switcher.rs` and neighboring rules of
  `templates/INTERNALS.md`. It makes the Quick launch row bring back a waiting New form. That comes before anything PR 7
  does with the drawn name.
- `sandbox-launcher-polish` and `approvals-show-hidden-text`: `launcher/draft.rs`, `templates/save_panel.rs` and
  `templates/editor.rs`.
- `trust-stays-with-its-machine`: other parts of `crates/farhelm-helm/src/checkout_config.rs`.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/templates-apply-what-they-show`: after claiming the plan, find its directory with
`cargo xtask records path plan/templates-apply-what-they-show`, then invoke the `agent-resumeable` skill with that
file's absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/templates-apply-what-they-show/<nn>-<short-name>`.
Never mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by
stacking a correction on top.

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
`farhelm-plan-templates-apply-what-they-show-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-VBXRE, R-DSP39, R-GGHZ4, R-P14BV, R-01R5P: templates apply as hand edits, in order, all or nothing.
- R-GMYWK, R-G5A4N, R-43XN2: a new environment's folder is its home, and a template naming another folder is refused.
- R-4XYRN, R-TBNWK, R-T7TEN, R-VBMRS, R-V6FWR, R-188T6, R-R7J8W: when and what the banner compares, its Undo and its
  motion. R-4XYRN already describes the fixed behavior; PR 2 adds its test to `enforced_by`.
- R-8RFZD, R-05AM3: what an agent switch clears. PR 2 warns and does not keep the permission.
- R-CPPQK, R-RQJD1, R-JCMPE, R-94924: choosing Folder leaves the checkout, and a held destination never changes.
- R-YT3JS, R-DAS1X, R-YVWZJ, R-PM10G: base, fixed, typed and Clone names, numbered as agent launches are.
- R-P0EZP, R-B5FWY, R-G97KT, R-H3AH3, R-BK6BT, R-S4VRW, R-QR5S8, R-KP0KP: how typed words and keys resolve, and where a
  refusal shows.
- R-6TN6J: a missing exact name is refused. It covers a completed name as it stands; PR 4 adds its test to
  `enforced_by`.
- R-W02KS, R-1PGRT, R-NE523, R-ERVXQ, R-87X6Q, R-FG5PA, R-KG4WS: one key per template in one map, and the mark and key
  follow a rename.
- R-RDBA3, R-TSDZ2, R-THAAP, R-TZWDV, R-MDN9D, R-6XCCZ, R-ZMCGP: last write wins for the template being edited, and a
  taken name is never overwritten.
- R-0GZCQ, R-F116A, R-95N90: failures are shown, and Undo's own limits.
- R-MMHY4, R-W7W3F, R-4FH5Z, R-X712X: what the help explains, what may be marked, and what an incomplete mark does.
- R-9K1CK, R-TJPYT: held keys.
- R-4W7XQ, R-MH24P, R-AZKKN, R-M72RW, R-48XTJ, R-JF35D, R-CNYS2, R-3AJV4, R-ZN25R, R-8J3MK, R-MFVYP, R-TY8RF, R-8WRYM,
  R-KQ634: default permissions, the shared fold, eligibility, no branch per agent, preview refresh, and whole-map writes
  stay as they are.
- R-K4BPH, R-FW585, R-RTA1T, R-NRZS2, R-KJ5VF, R-SETXJ, R-G9KB0, R-DT3YT, R-5NHH8: the Quick launch row and acting on
  what was shown. The ⚡ chord itself keeps reading the mark fresh.
- R-6ZYVA, R-QCSJ1, R-TA02J, R-BBSA6: what an empty post-clone command means, and what the command does.

### Must change

- **R-2456G**, `CONTRACT/launch-agent-options.md`, detail, PR 2. Follows from the outcome ("word the banner for that
  case"). The maintainer approved its exact words on 2026-12-24. The summary stays. Add PR 2's new test to
  `enforced_by`.
  - Current: "When an agent switch automatically makes the shown permission more dangerous, a red banner slides down
    across the top of the launcher, naming both modes and explaining that the new agent does not support the previous
    mode."
  - Proposed: "When an agent switch automatically makes the shown permission more dangerous, a red banner slides down
    across the top of the launcher, naming both modes and explaining that the new agent does not support the previous
    mode. When templates applied together end on an agent that does support the previous mode, the first agent included,
    the banner says instead that applying them did not keep it."
- **R-5RZZ4**, `CONTRACT/launch-agent-options.md`, PR 2. The maintainer decided this and approved the text on
  2026-12-24.
  - Current summary: "Danger order is chat/approve, then smart approve/Guarded, then YOLO/custom; only a move to a later
    group triggers the banner, never a direct permission choice (first-agent rule in detail)."
  - Proposed summary: "Danger order is chat/approve, then smart approve/Guarded, then YOLO/custom; only a move to a
    later group triggers the banner, never a direct permission choice (first-agent and template-batch rules in detail)."
  - Current detail: "Chat and approve are safest, then smart approve and Guarded, then YOLO and custom flags. Only a
    move to a later group triggers the banner, and choosing a permission directly never does. Choosing the first agent
    triggers it only when a permission was explicitly chosen before that agent; a displayed default or a remembered
    permission alone does not."
  - Proposed detail: "Chat and approve are safest, then smart approve and Guarded, then YOLO and custom flags. Only a
    move to a later group triggers the banner, and choosing a permission directly never does. When templates applied
    together switch agents, only a permission set by the template that makes the last switch, or by a later one, counts
    as chosen directly; one an earlier template set can raise the banner. Choosing the first agent triggers it only when
    a permission was explicitly chosen before that agent; a displayed default or a remembered permission alone does
    not." Add the test of that case to `enforced_by`.
- **R-4XYRN**, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, `enforced_by` only, PR 2. Add the new test. The text
  stays.
- **R-T0FGA**, `crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md`, PR 2. Follows from the outcome: the batch is
  judged by its two ends.
  - Current summary: "Switching to or from a shell makes no escalation comparison."
  - Proposed summary: "Switching to or from a shell makes no escalation comparison; a template batch compares only the
    agents it starts and ends on (R-4XYRN)."
  - Current detail: "Why: a shell has no permission mode."
  - Proposed detail: "Why: a shell has no permission mode. A shell that a template batch passes through does not matter,
    since only the agents before the batch and after its last switch are compared (R-4XYRN)."
- **R-M7QSN**, `CONTRACT/checkouts.md`, detail, PR 3. Follows from the outcome. The summary stays.
  - Current: "A lost-race base-name launch obtains a new preview and may advance to a later candidate."
  - Proposed: "A lost-race base-name launch obtains a new preview and may advance to a later candidate. When a template
    changes the base name's text, the search starts over from the new base." Add PR 3's new test to `enforced_by`.
- **R-NRR41**, `CONTRACT/templates-quick-launch.md`, PR 4. Follows from the outcome.
  - Current summary: "Tab queues the full template name when the advisory catalog is available and the word uniquely
    identifies one (an exact match beats prefixes); otherwise Tab does nothing."
  - Proposed summary: "Tab queues the full template name when the advisory catalog is available and the word uniquely
    identifies one (an exact match beats prefixes); otherwise Tab does nothing. At Enter a completed name matches only a
    template with exactly that name."
  - Current detail: "Tab also does nothing while the advisory catalog (R-RJXBB) is loading or unavailable, or when the
    word is empty, unknown or ambiguous. Tab can queue an existing name containing spaces as one entry."
  - Proposed detail: "Tab also does nothing while the advisory catalog (R-RJXBB) is loading or unavailable, or when the
    word is empty, unknown or ambiguous. Tab can queue an existing name containing spaces as one entry. If no template
    has exactly the completed name at Enter, the whole sequence is refused and no other template stands in for it." Add
    `sequence_tests.rs::a_completed_name_is_exact_at_enter` to `enforced_by`.
- **R-RJXBB**, same file, PR 4. Follows from the outcome, which overturns this choice for completed names.
  - Current summary: "While a word is typed, up to five matching names from the current template list show below the
    pill (exact first), follow template changes live, and never decide what Enter launches."
  - Proposed summary: "While a word is typed, up to five matching names from the current template list show below the
    pill (exact first), follow template changes live, and never decide what Enter launches unless Tab completes one
    (R-NRR41)."
  - Current detail, last sentence: "Candidates and Tab are advisory: they never gate Enter or decide what Enter
    launches."
  - Proposed: "Candidates are advisory: they never gate Enter or decide what Enter launches. Only a name completed with
    Tab is fixed (R-NRR41)."
- **R-S2VJ4**, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, PR 4. Follows from the outcome.
  - Current summary: "Typed sequence references stay apart from exact-name references, and every typed word resolves
    before any binding, so an unknown or ambiguous word wins over an unbound key."
  - Proposed summary: "Typed sequence words stay apart from exact-name references, which include a name completed with
    Tab, and every typed word resolves before any of those or any binding, so an unknown or ambiguous word wins over an
    unbound key."
  - Current detail: "Typed references keep the entered word, or Tab's full name, apart from exact-name references, and
    every typed word is resolved before any binding, so an unknown or ambiguous word wins over an unbound key."
  - Proposed detail: "Typed references keep the entered word apart from exact-name references. A name completed with Tab
    is an exact-name reference. Every typed word is resolved before any exact name or binding, so an unknown or
    ambiguous word wins over a missing completed name and over an unbound key."
- **R-NX9XK**, same file, summary, PR 4. Follows from the outcome. The detail stays.
  - Current: "The sequence pill's candidates and Tab read the store's template names on every draw, have none while the
    templates collection is unavailable, and never decide what Enter launches."
  - Proposed: "The sequence pill's candidates and Tab read the store's template names on every draw and have none while
    the templates collection is unavailable; the candidates never decide what Enter launches, and a name Tab completed
    is matched exactly at Enter (R-S2VJ4)."
- **R-Y3VFW**, `crates/gui/farhelm-gui/src/templates/CONTRACT.md`, PR 5. Follows from the outcome.
  - Current summary: "A template rename saves the new name before deleting the old one (a failure between leaves both);
    saving onto another template's name is refused, never overwriting."
  - Proposed summary: "A template rename saves the new name before deleting the old one (a failure between leaves both,
    and Save in the same editor finishes the rename); saving onto another template's name is refused, never
    overwriting."
  - Current detail: "A rename saves the new name before deleting the old one, so a failure in between leaves both.
    Saving under a name another template already has is refused in the panel rather than overwriting that template."
  - Proposed detail: "A rename saves the new name before deleting the old one, so a failure in between leaves both.
    While that editor stays open, the name it stored counts as its own: Save writes it again and goes on with the
    rename, or only writes it when the old template is gone. A number key the new name still held from an earlier
    template is freed when the old name's key moves to it. Saving under a name another template already has is refused
    in the panel rather than overwriting that template." Add PR 5's new tests to `enforced_by`.
- **R-TD05W**, same file, PR 7. Follows from the outcome, which names it.
  - Current summary: "The switcher's Quick launch row dispatches the ⚡ chord; a Cmd+J pick dispatches the picked name
    afresh, so a template deleted meanwhile opens New with "Template … is no longer available"."
  - Proposed summary: "The switcher's Quick launch row dispatches the ⚡ chord while the mark is as drawn; if it has
    changed or been cleared, the row starts the template it named, or opens Templates if it named none. A Cmd+J pick
    dispatches the picked name afresh, so a template deleted meanwhile opens New with "Template … is no longer
    available"."
  - Current detail: "The Quick launch row is the ⚡ chord's dispatch with the switcher origin, and a Cmd+J pick is the
    dispatch of the picked name with the list origin (`rows::launch_from_list`), resolved afresh like any name, so a
    template deleted between a frame and the press opens New with "Template … is no longer available"."
  - Proposed detail: "The Quick launch row is the ⚡ chord's dispatch with the switcher origin while the mark is the one
    the row drew. If the mark has changed or been cleared since, the row dispatches the name it drew, and a row that
    offered "Mark a template" opens Templates. A Cmd+J pick is the dispatch of the picked name with the list origin
    (`rows::launch_from_list`). A name is resolved afresh, so a template deleted between a frame and the press opens New
    with "Template … is no longer available"." Add PR 7's new tests to `enforced_by`.
- **R-NE523**, `CONTRACT/templates-quick-launch.md`, `enforced_by` only, PR 5. Replace
  `a_rename_moves_only_the_old_names_key` with
  `test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_rename_saves_moves_the_mark_and_key_then_deletes_the_old_name`.
- **R-DMFYA**, `CONTRACT/desktop-chrome-and-ui.md`, detail, PR 7. Follows from the outcome ("Have the row start the
  template it names"). The summary stays.
  - Current: "When no template is marked for quick launch, the row opens Templates to mark one."
  - Proposed: "When the row names no template, it opens Templates to mark one. If the mark moves or is cleared after the
    row was drawn, the row starts the template it named (R-G9KB0)."
- **History**, in `spec-lore/HISTORY.md` for the `CONTRACT/` rules and in
  `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md`, "Decisions", for the module's. Each cites its own rules.
  - PR 2: "2026-12-24 (R-2456G, R-5RZZ4 / R-4XYRN): the maintainer decided that templates applied together are judged
    for the permission banner also when they end on the agent they began with, and also when an earlier one of them
    chose the more dangerous permission itself; source: triage outcome `stacked-templates-raise-permission-unwarned.md`
    and the maintainer's answer while it was planned."
  - PR 4: "2026-12-24 (R-NRR41, R-RJXBB / R-S2VJ4, R-6TN6J, R-NX9XK): a template name completed with Tab matches only
    exactly at Enter and is refused when it is gone. Until then it was matched again like a typed word, on purpose, so
    it could start a longer-named template; source: triage outcome `completed-name-launches-longer-named-template.md`."

### Concerns

Triggers in root `INTERNALS.md`:

- R-3BX7G, supervisor wire: no. Nothing sent to or read from a supervisor changes.
- R-6D400, terminal and agent host wire: no. Neither host is touched.
- R-RDJKN, release site and web: no.
- R-ZM4W8, persisted state: no. Templates, the mark and the key map keep their form and meaning. The map only stops
  naming a template twice, which the helm refused anyway.
- R-QMPWJ, running sessions: no. Only what a new launch is filled with changes.
- R-C5698, installer and updater layout: no.

Checklist:

- What an older or newer component sees: no. The same requests go to the helm, and one command line message changes its
  words.
- What survives a restart, or what a running session needs after an update: no. The name an editor remembers for a
  rename lives only while it is open.
- Installer, updater, Mac bundle or release site: no.
- The command line agents are taught, or what an agent sees: no. PR 8 changes one confirmation line of the operator's
  `farhelm helm checkout-config`. No command, flag or agent verb changes.
- Outbound connection, credentials, trust or a destructive action: no new one. PR 2 adds a permission warning. PR 5 runs
  the rename's existing deletion again, only after the new name is stored.
- A branch per agent or provider outside the mapped places: no. PR 2 compares whether the agent changed, never which
  agent it is.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 990ccb).
>
> ### In short
>
> The work is finished: eight draft pull requests, with passing tests and every other review done. One required step is
> left, the review of the new wording in the app. It has to run on Gemini 4 Neon through Antigravity, and Antigravity is
> signed out on the machine this plan ran on. The repository's rules allow no other model for it.
>
> ### What the plan is about
>
> A template fills the session launcher with what it says, and a template shortcut starts a template. In eleven cases
> found by a code review, templates did something else, got stuck, or said something untrue, or a message about a host
> setting did. For example, applying several templates in one go could raise an agent's permission without the red
> warning, and a rename that stopped partway could not be finished. You decided during triage on 2026-12-24 that all
> eleven are fixed.
>
> ### The question
>
> How should the wording get its review? The options:
>
> 1. **The landing monitor runs the review on its own machine and puts the findings in the answer** (recommended). It
>    did this for earlier plans, because it was signed in there. The range is
>    `ba75af6ef1e67a4dabc4b3ca51869f7a5c2b14a1..a2221cdaf6ab913597c5471bba395134d1a3060e`. If the monitor is still
>    signed in, nobody has to do anything. Nothing is waived. The cost is one more pass through the queue.
> 2. **Sign in to Antigravity on the machine that ran this plan, and send the plan back.** Start `agy` there without
>    arguments and follow the sign-in. Any executor can pick the plan up again, so each machine that runs one needs it.
>    Later plans that change app text then won't stop there for this reason.
> 3. **Judge the wording yourself, from the list below, and waive the review for this plan.** There are only a few
>    sentences. The risk is help text that stays clumsy. Name any change you want in your answer.
>
> ### The new wording
>
> "⌘P" is the quick-launch shortcut on macOS. On Linux the app shows "Ctrl+Shift+P" instead.
>
> In the session launcher:
>
> - The red banner, when several templates applied together end on a more dangerous permission although the final agent
>   supports the earlier one: "Permissions changed: Approve → YOLO - applying these templates together didn't keep
>   Approve." The names vary. The other form, "… - Codex doesn't support Approve.", is unchanged.
> - When a shortcut, or a name completed with Tab, belongs to a template that no longer exists: "Template old project is
>   no longer available". The app already used this sentence elsewhere.
> - When you pick several templates in one quick-launch sequence and one of the keys, or ⚡, has no template: "A
>   shortcut in this sequence isn't assigned". Before, it went on "or its template is missing", which the sentence above
>   now covers.
>
> In Templates, the help on the ⚡ mark:
>
> - On a template that is marked but can't start by itself: "⌘P opens the session launcher with this template applied,
>   since it can't launch on its own. Only one template can be marked ⚡. Click to turn off."
> - On one that isn't marked and can't be: "Can't mark for quick launch yet. An agent template needs a built-in or
>   registered custom agent, a command template a command. ⌘P uses the template that is marked ⚡. Only one template can
>   be marked."
>
> In Templates, the help on a number key now has "Only one template can hold each key." after the part that says what
> the key does. For example: "Starts this template right away without opening the session launcher. Only one template
> can hold each key. Click to give this template a number key."
>
> In the template editor, the line about quick launch:
>
> - On a marked template that can't start by itself: "⚡ Marked for quick launch, but it can't launch on its own yet. ⌘P
>   opens the session launcher with it applied."
> - On an unmarked one that can't be marked yet: "Can't be used for quick launch yet. An agent template needs a built-in
>   or registered custom agent, a command template a command."
>
> On the command line, after the command that runs in every new checkout has been set to nothing for all hosts:
>
> - "global: set post-clone command to empty (disables the hook for hosts without their own command)". Before, it said
>   "for this host", which was wrong.
>
> ### Where the work stands
>
> - [#6292](https://github.com/scode/farhelm/pull/6292/changes): a template that puts a new sandbox or container in its
>   home folder replaces a repository chosen before.
> - [#6293](https://github.com/scode/farhelm/pull/6293/changes): templates applied together that raise the permission
>   show the red banner.
> - [#6294](https://github.com/scode/farhelm/pull/6294/changes): a second template's name for a new checkout starts
>   without a number.
> - [#6295](https://github.com/scode/farhelm/pull/6295/changes): a template name completed with Tab starts exactly that
>   template, or is refused.
> - [#6296](https://github.com/scode/farhelm/pull/6296/changes): Save finishes a template rename that stopped partway.
> - [#6297](https://github.com/scode/farhelm/pull/6297/changes): four small fixes in Templates: a failed Undo says why,
>   the two help texts, and holding Enter in Save as template.
> - [#6298](https://github.com/scode/farhelm/pull/6298/changes): the switcher's Quick launch row starts the template it
>   names.
> - [#6299](https://github.com/scode/farhelm/pull/6299/changes): the message for a post-clone command turned off on all
>   hosts.
>
> After the review, the next executor applies its findings, updates the tests, pictures and rules that quote the
> wording, writes the report and delivers.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`ba75af6e..a2221cda`, #6292 to #6299). Its findings follow in full. Treat them like the findings of a review you ran
yourself: take what is right, keep the meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- The first finding is about the red banner, which warns about a more dangerous permission, so its reason must be true.
  Before you take the proposed words, check in the code that every way to reach this form of the banner really comes
  from an earlier template that switched agents or changed permissions. If one doesn't, keep the finding's point (say
  why the permission changed instead of repeating that it did) in words that are true. That needs no new review.
- The third finding builds on the second, since both sentences stand in the same help text. Read the whole help text
  once more after both changes. The shortcut's name on each system and the ⚡ mark must stay right.
- The fourth finding drops "yet" only for a template that is already marked. The line for one that isn't marked keeps
  it.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Location**: `crates/gui/farhelm-gui/src/launcher/draft.rs:391` — Session launcher -> Permission-escalation red
   banner (`Escalation::message`)
   - **Before**: `Permissions changed: {before} → {after} - applying these templates together didn't keep {before}.`
   - **After**: `Permissions changed: {before} → {after} - an earlier template switched agents or changed permissions.`
   - **Why**: Circular, stiff spec-echoed phrasing (`"applying these templates together didn't keep {before}"` repeats
     that `{before}` was lost without explaining why when the final agent supports `{before}`); naming that an earlier
     template switched agents or changed permissions gives the actual cause across every reachable case while keeping
     `{before} → {after}` aligned with the unchanged sibling (`spec: R-2456G`).

2. **Location**: `crates/gui/farhelm-gui/src/templates/shortcuts.rs:181` (also rendered at
   `crates/gui/farhelm-gui/src/templates/editor.rs:1280`) — Templates -> Template editor -> Quick-launch status line
   (unmarked, ineligible draft) and Template list row -> ⚡ quick-launch tooltip (`MARK_NEEDS`)
   - **Before**: `An agent template needs a built-in or registered custom agent, a command template a command.`
   - **After**: `An agent template needs a built-in or registered custom agent, and a command template needs a command.`
   - **Why**: Compressed spec phrasing — a comma splice with an elided verb produces the awkward `"template a command"`
     stutter instead of plain prose.

3. **Location**: `crates/gui/farhelm-gui/src/templates/shortcuts.rs:193` — Templates -> Template list row -> ⚡
   quick-launch button tooltip (`bolt_help`, unmarked and ineligible)
   - **Before**:
     `Can't mark for quick launch yet. {MARK_NEEDS} {chord} uses the template that is marked ⚡. Only one template can be marked.`
   - **After**:
     `Can't mark for quick launch yet. {MARK_NEEDS} Only one template can be marked ⚡ to launch with {chord}.`
   - **Why**: Four-sentence tooltip with wordy passive phrasing (`"{chord} uses the template that is marked ⚡"` with
     vague `"uses"` instead of launching) and a trailing sentence that drops `⚡` compared to every sibling
     (`"Only one template can be marked ⚡."`); combining the last two sentences keeps R-MMHY4's launching, uniqueness,
     and eligibility coverage in three crisp sentences.

4. **Location**: `crates/gui/farhelm-gui/src/templates/editor.rs:1259` — Templates -> Template editor -> Quick-launch
   status line (`Editor::quick_state`, marked template edited to be incomplete)
   - **Before**:
     `⚡ Marked for quick launch, but it can't launch on its own yet. {} opens the session launcher with it applied.`
   - **After**:
     `⚡ Marked for quick launch, but it can't launch on its own. {} opens the session launcher with it applied.`
   - **Why**: Surface accuracy and sibling consistency — a template only reaches this branch after it was already marked
     and then saved without an agent or command, so `"yet"` misreads as an unfinished new draft; dropping `"yet"`
     matches `bolt_help` (`"since it can't launch on its own"`) and `key_help` (`"Can't launch on its own."`).

5. **Location**: `crates/gui/farhelm-gui/src/templates/shortcuts.rs:247` — Templates -> Template list row ->
   Number-shortcut button tooltip (`key_help`)
   - **Before**: `{behavior} Only one template can hold each key. {state}`
   - **After**: `{behavior} Each key can only be assigned to one template. {state}`
   - **Why**: Internal spec jargon (`"hold"` a key, from the bindings spec) collides with the everyday keyboard meaning
     of holding a key down; `"assigned"` matches the Templates dialog hint (`"Assign a number shortcut..."`) and
     sequence refusal (`"isn't assigned"`) and remains accurate for retired-agent templates whose key cannot launch.
