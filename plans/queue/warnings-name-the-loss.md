# Warnings name the full consequence

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning. It schedules
triage outcomes recorded in `TRIAGE_OUTCOMES.md`, which the maintainer decided on 2026-12-24.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/warnings-name-the-loss` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/warnings-name-the-loss/` pull requests. If it does not exist, this
is a fresh start.

Before the first change, read what the "Executing triage outcomes" section of `review_feedback_queue/AGENTS.md` lists.
For each finding, read its ledger entry and its feedback file. The code has moved since the triage: confirm each problem
still exists before fixing it, and put a problem that is already gone in the report instead of inventing work.

## How to work

- The maintainer requires that no part of your own work goes to a weaker model or a lower effort than your own. Do not
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, stop it: this
  file is the maintainer's instruction to do so. Sub-agents at your own model and effort are fine, and worth considering
  where they finish the work sooner at the same quality. Agents that could conflict can work in separate worktrees or jj
  workspaces, and you merge the results. You own the stack and every pull request. Launch a model you cannot reach
  natively through `scode-harness-shellout`.
- The reviews this file and the plans flow require are not delegation of your work and are exempt from that rule: the
  review gate, the scope reassessment (at your own model and effort), and the sub-agents `plans/AGENTS.md`, "Sub-agents
  this file requires", lists, the spec-compliance review among them.
- Build a linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open pull requests when
  resuming, never on another plan's. One draft pull request per triage outcome, as
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", requires, with the bookmarks given
  under "Pull requests". When a pull request turns out wrong, restructure it instead of stacking a correction on top.
  Never mark one ready, and never merge.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Log design decisions that could have gone another way in the working log as they happen, labelled DECISION.

### Resource watchdog

Right after the resume protocol and before any delegation, start the watchdog that ships with the `scode-build-goal`
skill: `scripts/watchdog` next to that skill's `SKILL.md`, with symlinks resolved. Follow the skill's "Resource
watchdog" item for arming, proving, acting on and stopping it. Write no watchdog of your own.

- Status file: `farhelm-plan-warnings-name-the-loss-watchdog.json` in the parent directory of the executing checkout
  (`plans/.agents/outside-files.md`, "Files outside the repository").
- Watched paths: the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch directory,
  and any build directory you later create on another filesystem. Interval 60 seconds, default alert levels.
- Run `watchdog check` before every launch of a delegate or a large build, and at natural boundaries. A shortage means:
  stop launching, free what this run owns, and resume once the check passes.

### Scope reassessment

Before you build something substantially different from the outline below (a new subsystem, persistent state or a
compatibility layer it does not name, or a second copy of an existing mechanism), have a fresh-context sub-agent review
the departure. Give it this file, the outcomes, the current diff, what you want to change and why, and the simpler
alternative you ruled out, with this charter:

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

Do the same when a component keeps needing corrections after repeated reviews, before another round of repairs.

### Review gate

Before you finish a pull request, one fresh-context agent reviews its changes. The maintainer requires Opus at high
effort for it. Give the reviewer the checkout's root, the commit range, the file its findings go to, this file's goal
and acceptance criteria, and this charter in full. When tests or fixtures changed, include the whole text of
`.agents/test-authoring.md`.

> Review the changes of one pull request in the range you are given. Look for general correctness (bugs, unhandled
> cases, broken invariants, behavior that departs from the goal's acceptance criteria), design (whether the shape of the
> change fits the codebase and the goal, and whether a simpler shape would do) and idiomatic code for the languages
> involved. For changed tests, also apply the checklist included in this prompt. Report findings to the named file, most
> severe first, each with the file, the quoted code, what is wrong and the smallest fix. Say so when you find nothing.
> Edit nothing and touch no version control state.

Address the findings before moving on. Then run the spec-compliance review on every pull request that needs one, as
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, describe.

### When something is unclear

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, no turn that ends waiting for a reply. Decide a fork that stays within the agreed scope yourself and
log it. If a decision only the maintainer can make is missing (a real change of scope, a weakened guarantee, dropped
behavior, or a rule change that needs them and that this file does not list), finish what does not depend on it, then
block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes. Things worth knowing and possible
follow-ups go in the report as statements.

## Goal

Four of Farhelm's questions leave out part of what they do, or can push it out of view. After this plan each one says
it:

- Deleting a session in a sandbox or container always shows the whole warning, however long the session's title is
  (`long-title-hides-sandbox-delete-warning.md`).
- The same question says that the checkout is deleted permanently and doesn't go to Trash
  (`environment-delete-discards-checkout.md`).
- Importing a configuration says that it also replaces folder trust, what agents may do without asking, and the commands
  run in new checkouts (`import-question-omits-trust-and-commands.md`).
- Uninstalling Farhelm from a host it can't connect to says that sessions there couldn't be checked, and that any still
  running will end (`offline-uninstall-ends-surviving-sessions.md`).

## Acceptance criteria

Long titles (`long-title-hides-sandbox-delete-warning.md`):

- With a session title of 20,000 characters in the smallest window, the Delete question of a sandbox or container
  session shows its whole warning, Cancel and the deleting answer. This holds for the Delete of one session and for the
  Delete of the whole sandbox or container.
- The question still names the sandbox or container and quotes the title. That line gives up the height and scrolls,
  with the wheel and with Page Up, Page Down, Home and End from the answers, to its last character.

Skipping Trash (`environment-delete-discards-checkout.md`):

- The Delete question of a session in a connected sandbox or container says that its checkout is deleted permanently,
  not moved to Trash, unless another session uses it. It still says what happens to processes and tabs, and what goes if
  this is the last session.
- The same words stand in that session's row of the bulk Delete question.
- Ordinary sessions' Delete questions don't change.

Import (`import-question-omits-trust-and-commands.md`):

- The import question says in one fixed sentence that the import also replaces folder trust, what agents on imported SSH
  hosts may do without asking, and the commands run in new checkouts. It says so for every file, for a matching and for
  a different version, and in what a screen reader reads.

Uninstall without a connection (`offline-uninstall-ends-surviving-sessions.md`):

- When a host isn't connected and Farhelm agrees to continue an uninstall there, the confirmation warns, before the
  steps, that Farhelm couldn't check the host for sessions and that any still running will end. The copied plan text
  says it too.
- On a connected host, where sessions were checked, the warning isn't there. The same holds for setup and update plans.
- The refusal for a host that isn't connected while its supervisor still runs says that stopping the supervisor may end
  its sessions, and that the uninstall ends any still running. It no longer says that stopping always ends them.
- The warning works for Linux and Mac hosts. Uninstall is still offered where it is today.

## Settled decisions

### The maintainer's

- All four findings share one decision of 2026-12-24, "Always show it or say so": "One rule for all 11: approvals mark
  hidden text (“N more lines”), and warnings name the full consequence." The other seven findings are in other plans.
- Per finding: "Never shrink Farhelm's own warning"; "Add “permanently, not to Trash”"; "One fixed sentence saying so";
  "Say that sessions couldn't be checked and any still running will end".

### Binding repository constraints

- An anchored question's own words are always whole, and only a line naming a host value scrolls
  (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, R-66F7N).
- An answer covers only what the question said (`CONTRACT/destructive-consent.md`, R-MSEN9).
- An environment session's Delete is never skipped (same file, R-KZ5JW).
- The words per provider live in one exhaustive place (`AGENTS.md`, "Code rules"), today
  `crates/gui/farhelm-gui/src/environment_ui.rs`.
- The helm writes the text of a host plan, so the app can't promise a different run
  (`crates/farhelm-helm/src/provisioning/plan.rs`, `ProvisioningAction::step`).

### The planner's

- **The environment's name moves from the warning's line to the title's line.** The warning shrinks today only because
  it shares a line with a host value. One line then holds both host values, the name first so that a long title can't
  push it out of sight. The question's keys scroll the first host-value line only, and with one such line they reach all
  of it. The prompt code needs no change.
- **The import sentence is fixed and unconditional.** That is what was decided. Import replaces these settings whatever
  the file holds, so the sentence is true of every file. It says "imported SSH hosts" because this machine keeps its own
  permissions.
- **The uninstall warning is a note of its own, not a step's explanation.** It is a consequence the user consents to, so
  it gets the amber look of the note that says what is kept, and stands above the steps.
- **Uninstall warns and goes on; it doesn't refuse.** The decision says "say". Leftover files make detecting live
  sessions unreliable, and refusing could leave the host impossible to finish.
- **Whether sessions were checked is part of the frozen plan.** Confirming plans again and requires the same plan, so a
  host whose state changed in between refuses as it does today instead of running under other words.
- **Fallback.** If the whole warning and one line of the title don't fit the question's height cap at its narrowest,
  shorten the session question's wording, still saying that processes stop and tabs close. The whole-sandbox and
  whole-container warnings keep their words. Don't raise the cap and don't let the warning scroll.

## Implementation outline

Paths below that don't start with `crates/` are relative to `crates/gui/farhelm-gui/src/`; a bare `provisioning/plan.rs`
is in `crates/farhelm-helm/src/`.

**Delete question.** `Asked::consequence` in `crates/gui/farhelm-gui/src/session_list/environment_delete.rs` builds one
`HostSentence` from the warning and `EnvironmentUi`'s `resource_label`. A `HostSentence` becomes a `Line::Sentence`,
which `prompt.rs` lets shrink. Instead, `question` in `session_list/delete.rs` adds `lane_consequence()` as a plain line
(`Line::App`) and builds the title's sentence with the environment's name in front, for example:
`Sandbox my-box, session "fix login"`. Without a name the line is just the quoted title, as now. Rework `resource_label`
to give this wording; `Asked::consequence` goes. Update the module docs of both files, which describe the old order.

**Trash wording.** `session_delete_consequence` in `environment_ui.rs`, for both providers. Suggested text before the
sentence that starts "If this is the last session": "Delete this session and its checkout? The checkout is deleted
permanently, not moved to Trash, unless another session uses it. Running processes will stop and terminal tabs will
close." Leave the last sentence as it then stands: another plan adds to it, and to R-CGF1W, that snapshots a recipe uses
as its base are kept, and that exception has to survive whichever plan lands second. The bulk question uses the same
function. The warning of the whole-sandbox Delete already says "permanently remove the entire sandbox" and stays.

**Import.** `REPLACES_ALL` in `crates/gui/farhelm-gui/src/settings/transfer.rs` is the banner both versions of the
question draw. Add the sentence there, before "This cannot be undone." Suggested text: "It also replaces folder trust,
what agents on imported SSH hosts may do without asking, and the commands run in new checkouts." What backs it:
`crates/farhelm-helm/src/store/config_bundle.rs`, `CHECKOUT_UPDATE`, `CHECKOUT_HOST_INSERT` and `SSH_HOST_INSERT`.

**Uninstall.** In `crates/farhelm-helm/src/provisioning/`:

- `UninstallFacts` and `ProvisioningPlan` carry whether sessions were checked. `uninstall_plan` in `service.rs` sets it
  from whether it had a connection (`client`); every other plan counts as nothing to warn about.
- `ProvisioningPlan::steps` fills a new optional text on `PlanSteps` (`crates/farhelm-proto/src/provisioning.rs`), and
  `confirmation` prints it after the lead line. Suggested text: "Farhelm couldn't check this host for running sessions.
  Any still running there will end."
- The Linux refusal in `uninstall_plan` that names `systemctl --user stop` says "which ends its sessions". That is true
  only once an earlier uninstall attempt has reloaded systemd without the unit file. Suggested end: "Reconnect the host,
  then choose uninstall again. If you can't, stop it there (systemctl --user stop …) and choose uninstall again.
  Stopping it may end its sessions, and the uninstall ends any that are still running."
- Its doc comment, which says "nothing here covers that route", cites R-C8FF5 instead.

`PlanBody` in `crates/gui/farhelm-gui/src/hosts/setup.rs` draws the new text above the steps with the look of its `kept`
note, so make that note's drawing a small helper used twice. Give the note an accessible name like the import question's
lines have.

New persistent state: none. The one new field travels only between the helm and the desktop app it is built with, and is
left out of the message when absent, like `ProvisioningView::outcome_unknown`.

Out of scope: listing what a particular import file turns on; detecting live sessions on a host without a connection;
the prompt's height cap; the ordinary Delete question; other questions of the shared decision; docs pages.

Size: text changes, one line rebuilt in the Delete question, and one optional field from the uninstall plan to its
dialog.

## Pull requests

1. **`plan/warnings-name-the-loss/01-keep-delete-warning-whole`**, `fix(gui): keep a sandbox delete warning in view`
   - Finding: `long-title-hides-sandbox-delete-warning.md`.
   - Does: the warning on its own plain line, the environment's name with the title.
   - Rules: none. R-66F7N becomes true for this question as written.
   - Tests: in `session_list/environment_delete_tests.rs`, both lanes and both providers with a 20,000-character title
     in the smallest window: warning painted whole, both answers inside the window, End from the answer reaches the
     title's end. Model it on `a_huge_title_leaves_the_delete_questions_words_and_answers_whole` in `menu_tests.rs`.
     Update the tests that pin the joined line, such as
     `a_connected_sandboxs_delete_asks_its_farhelm_and_says_what_stays`.
   - Also: changelog fragment (`fixed`), goldens (`environment-delete-confirmation`), the user-facing text review.
2. **`plan/warnings-name-the-loss/02-say-checkout-skips-trash`**, `fix(gui): say a sandbox delete skips the trash`
   - Finding: `environment-delete-discards-checkout.md`.
   - Does: the new wording for both providers.
   - Rules: R-CGF1W, R-3GKXF, R-FMMJV.
   - Tests: the exact line for a sandbox and a container in `environment_delete_tests.rs`, the bulk row in
     `bulk_tests.rs`, and PR 1's long-title test, now with the longer warning.
   - Also: changelog fragment (`fixed`), goldens, the user-facing text review.
3. **`plan/warnings-name-the-loss/03-import-names-trust`**, `fix(gui): say an import replaces trust and commands`
   - Finding: `import-question-omits-trust-and-commands.md`.
   - Does: the sentence.
   - Rules: R-D49ES.
   - Tests: in `settings/transfer_tests.rs`, the banner's accessible text names all three for a same-version file and
     for a mismatched one, and it can be scrolled into view by keyboard in a short window.
   - Also: changelog fragment (`fixed`), goldens (`settings-import-question`, `settings-import-clears-tunnels`), the
     user-facing text review.
4. **`plan/warnings-name-the-loss/04-warn-unchecked-uninstall`**, `fix: warn when an uninstall can't check for sessions`
   - Finding: `offline-uninstall-ends-surviving-sessions.md`.
   - Does: the plan's new text, the dialog's note and the corrected refusal.
   - Rules: R-C8FF5, R-SJSYW.
   - Tests: in `crates/farhelm-helm/src/provisioning.rs`, extend
     `an_unconnected_host_is_refused_unless_its_unit_file_is_gone`: the retry's steps and copied text carry the warning,
     and the refusal says that stopping may end sessions and that the uninstall ends the rest. A connected host's plan
     has none. In `provisioning/plan.rs`, a Mac plan with unchecked sessions has it. In
     `crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs`, the dialog shows it above the steps, by its accessible name,
     and shows nothing when the text is absent.
   - Also: changelog fragment (`fixed`), the user-facing text review.

## Done

Every pull request listed above exists as an open draft, holds its ledger and queue bookkeeping, and has passed its
review gate, and the latest `## Decisions` entry in this file, if there is one, is satisfied. Delivering the report is
your closing step, not part of the goal. Merging is not your job.

## Spec compliance

The planning review checked this plan against the module spec tree. `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, run the review again on the built work, and `.agents/spec-compliance-review.md`, "Repeating a review",
says when a pass has to be repeated. Each rule edit below belongs in the pull request named with it. A rule change that
needs the maintainer and is not listed here is a block. Verified local text and spec corrections do not restart ordinary
code review, scope reassessment or unaffected runtime checks.

Each pull request that settles or changes a rule below by the maintainer's decision also adds one dated entry to that
rule's `HISTORY.md` under `spec-lore/`: the rule IDs, what the maintainer decided and on which date, and the triage
outcome as the source. The date is 2026-12-24 unless this file gives another. Where the history already records a
confirmation or a choice this replaces, the entry says so (R-SMCM7, R-4DGJ9).

### Must honor

- R-66F7N (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): an anchored question's own words are whole; a line naming a
  host value scrolls, by wheel and by keys.
- R-W4PPP, R-R6TZG (`CONTRACT/keyboard-focus.md`): scrollable text is keyboard-reachable; warnings reach assistive
  technology.
- R-MSEN9 (`CONTRACT/destructive-consent.md`): an answer covers only what the question said.
- R-T55JR (same file): a destructive question names what is still running.
- R-KZ5JW (same file): an environment Delete always asks.
- R-HE8FA (`CONTRACT/environments-sandbox-sessions.md`), R-HKQQ0 (`CONTRACT/environments-containers.md`): what the
  whole-sandbox and whole-container warnings say; their words don't change.
- R-KDK57 (`CONTRACT/environments-sandbox-sessions.md`): the question says that processes stop and tabs close.
- R-0KDNY (`CONTRACT/environments-sandbox-sessions.md`), R-TCVAF (`CONTRACT/environments-containers.md`): deleting a
  whole sandbox or container destroys its checkouts.
- R-G6MD5 (`CONTRACT/agent-cli-environments.md`): an agent's Delete inside its own sandbox or container is an ordinary
  one, which uses the trash.
- R-313KE (`CONTRACT/environments-containers.md`): a container session's Delete follows R-CGF1W, so it gets the new
  words too.
- R-NZZMZ (`CONTRACT/environments-sandbox-sessions.md`), R-S3E58
  (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`): what the Delete does to the checkout. The new words
  describe it and change none of it.
- R-4PAGG (`CONTRACT/keyboard-focus.md`): the import question starts on Cancel.
- R-YQD2C (`crates/farhelm-helm/src/store/CONTRACT.md`), R-CC2S1 (`CONTRACT/durability-and-upgrades.md`): what an import
  replaces, and that this machine keeps its own permission grants.
- R-X4H7J, R-D9RM5, R-7FTA7 (`CONTRACT/hosts-provisioning.md`): when a host that isn't connected is refused; the plan is
  shown whole before anything changes; Copy plan copies exactly the text shown, the warning included.
- R-7AFVB, R-P5MAK (`crates/farhelm-helm/src/provisioning/CONTRACT.md`): when an unconnected uninstall may continue.
- R-W9YGA, R-VFTYR (`crates/farhelm-helm/src/provisioning/INTERNALS.md`): the stop step ends all hosts' sessions, and
  only after the reload does stopping the unit end everything in it (R-VN3V4, `CONTRACT.md` beside it), so the refusal
  can say that stopping may end sessions, not that it does.
- R-48XTJ (`INTERNALS.md`): provider wording stays in the exhaustive per-provider place.

### Must change

- **R-CGF1W**, `CONTRACT/environments-sandbox-sessions.md`, PR 2. Governs destructive consent; confirmed by the
  maintainer: the outcome `environment-delete-discards-checkout.md` names this rule and the words ("Add “permanently,
  not to Trash”").
  - Current summary: "The sandbox session Delete confirmation states both outcomes (session only, or whole sandbox if
    last) and is never skipped."
  - New summary: "The sandbox session Delete confirmation states both outcomes (the session and its checkout,
    permanently and not to the trash, or the whole sandbox if last) and is never skipped."
  - Current detail, in part: "The confirmation says that the session and its checkout are deleted, and that if it is the
    last session in the sandbox, …"
  - New detail, in part: "The confirmation says that the session and its checkout are deleted, the checkout permanently
    and not to the trash unless another session uses it, and that if it is the last session in the sandbox, …" The rest
    of the sentence stays as it then stands, with "except any that a recipe uses as its base" if that is already there.
- **R-3GKXF**, `CONTRACT/checkouts-trash.md`, PR 2. Confirmed by the maintainer: the same outcome names this rule.
  - Current summary: "Trash delete (single or bulk) is the permanent-cleanup exception and removes only recorded
    archives whose opened root and directory match their ownership evidence."
  - New summary: "Trash delete (single or bulk) is the permanent-cleanup exception and removes only recorded archives
    whose opened root and directory match their ownership evidence; a user's Delete in a sandbox or container skips the
    trash."
  - Current detail: "A trash delete, whether an immediate single-checkout delete or a confirmed bulk delete, is the one
    path that permanently removes checkout content."
  - New detail: "A trash delete, whether an immediate single-checkout delete or a confirmed bulk delete, permanently
    removes checkout content. So does a user's Delete of a session in a sandbox or container: its checkout, unless
    another session uses it, skips the trash (`CONTRACT/environments-sandbox-sessions.md`, R-NZZMZ), and the
    confirmation says so (R-CGF1W). Deleting a whole sandbox or container destroys every checkout in it (R-0KDNY;
    `CONTRACT/environments-containers.md`, R-TCVAF). A Delete on an ordinary host, and an agent's Delete inside its own
    sandbox or container (`CONTRACT/agent-cli-environments.md`, R-G6MD5), use the trash."
- **R-FMMJV**, `CONTRACT/destructive-consent.md`, PR 2. Follows from the settled decision: bulk rows use the same words.
  - Current detail: "Rows of a sandbox or container the helm is connected to state both outcomes: the session and its
    checkout are deleted, and if it is the last session there, the sandbox or container and all its files go too. …"
  - New detail: "Rows of a sandbox or container the helm is connected to state both outcomes: the session and its
    checkout are deleted, the checkout permanently and not to the trash unless another session uses it, and if it is the
    last session there, the sandbox or container and all its files go too. …"
- **R-D49ES**, `CONTRACT/destructive-consent.md`, PR 3. Governs destructive consent and trust; confirmed by the
  maintainer: the outcome `import-question-omits-trust-and-commands.md` names this rule and the behavior ("One fixed
  sentence saying so").
  - Current summary, in part: "… warns that importing replaces active configuration, and authorizes only that exact
    inspected bundle SHA-256 digest."
  - New summary, in part: "… warns that importing replaces active configuration, including folder trust, what agents on
    imported SSH hosts may do without asking and the commands run in new checkouts, and authorizes only that exact
    inspected bundle SHA-256 digest."
  - Added detail, after the first paragraph: "The warning says in a fixed sentence, whatever the file holds, that the
    import also replaces folder trust, what agents on imported SSH hosts may do without asking, and the commands run in
    new checkouts. It doesn't list which of these the file turns on."
- **R-C8FF5**, `CONTRACT/hosts-provisioning.md`, PR 4. Governs destructive consent; confirmed by the maintainer: the
  outcome `offline-uninstall-ends-surviving-sessions.md` names this rule and the behavior.
  - Current summary: "A partly failed uninstall keeps the host listed and continues on retry; an offline retry needs the
    unit file or plist gone and the unit not running or the job not loaded."
  - New summary: the same, plus "The offline retry's confirmation says that sessions couldn't be checked and any still
    running will end."
  - Current reason: "Why: a running or startable supervisor may have sessions the retry cannot check."
  - Added detail: "Sessions can outlive a stopped supervisor, and without a connection Farhelm can't list them. The
    offline retry's confirmation therefore warns that the host couldn't be checked and that any session still running
    will end. It warns rather than refuses, because refusing could leave the host impossible to finish. A retry on a
    connected host checks its sessions as usual (R-SJSYW) and has no such warning."
- **R-SJSYW**, `CONTRACT/hosts-provisioning.md`, PR 4. Reconciled with R-C8FF5; the same outcome covers it.
  - Current summary: "Uninstall refuses, naming them, while the host has any session not ended (unknown counts) or open
    terminal tab, and checks again at confirmation (accepted gap in detail)."
  - New summary: the same, ending "(accepted gap in detail; an offline retry, which can't check, warns instead:
    R-C8FF5)."

### Concern answers

- R-3BX7G (helm and supervisor wire): no. The new optional text is in the helm's reply to its own desktop app
  (`crates/farhelm-proto/src/provisioning.rs`), not in the protocol with supervisors.
- R-6D400 (running hosts, snapshots): no.
- R-RDJKN (release site, feedback): no.
- R-ZM4W8 (persistence): no. Uninstall plans are kept in memory only.
- R-QMPWJ (running sessions): no change to what happens to them; the uninstall only says it.
- R-C5698 (installer, updater, uninstall): no. The steps an uninstall runs don't change.
- What an older or newer component sees: no. The app and its helm are built together; the field is left out when absent.
- What survives a restart: no.
- Installer, updater, Mac bundle or release site layout: no.
- Command line surface or what an agent sees: no.
- Outbound connection, credential flow, trust decision, destructive action: yes. It changes what four confirmations say,
  not what they do. Contracts: `CONTRACT/destructive-consent.md`, `CONTRACT/environments-sandbox-sessions.md` and
  `CONTRACT/hosts-provisioning.md`.
- Per-harness or per-provider branch: no new place; the provider words stay in `environment_ui.rs`.

### Routing

```
scripts/spec-for crates/gui/farhelm-gui/src/session_list/environment_delete.rs \
  crates/gui/farhelm-gui/src/session_list/delete.rs crates/gui/farhelm-gui/src/environment_ui.rs \
  crates/gui/farhelm-gui/src/settings/transfer.rs crates/farhelm-helm/src/provisioning/service.rs \
  crates/farhelm-helm/src/provisioning/plan.rs crates/farhelm-proto/src/provisioning.rs \
  crates/gui/farhelm-gui/src/hosts/setup.rs
scripts/spec-for --part destructive-consent
scripts/spec-for --part environments-sandbox-sessions
scripts/spec-for --part environments-containers
scripts/spec-for --part checkouts-trash
scripts/spec-for --part hosts-provisioning
scripts/spec-for --part agent-cli-environments
```

## Release note

No release note needed.
