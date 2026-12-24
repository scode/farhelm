# Goal: the session launcher offers New sandbox before setup, links to its setup, and saves environments as templates

You are the executing agent. This file is self-contained: you have none of the planning conversation. It is run under
`plans/.agents/executing.md`, "Executing one plan", whose steps govern claiming, pushing, blocking, delivering and
closing. Where this file cites an instruction file, follow that file as it stands when you run.

## The checkout

The goal runs inside a checkout of the project, which is the GitHub repository `scode/farhelm`. The checkout is the
nearest Git worktree or jj workspace containing your working directory (the innermost one; a `.git` file counts). Your
first action is to confirm that one of its remotes points at that repository. If none does, stop before the resume
protocol, write nothing (the log included), and say that the goal has to be started from a checkout of the project. Do
not try an enclosing checkout instead. Every project path below is relative to that checkout's root.

Read the state of `main`, bookmarks and PRs when you start. Line numbers are left out on purpose; find the named
functions.

## The goal

Three things in the session launcher get in the way of someone using Tensorlake sandboxes.

1. **New sandbox is invisible until a Tensorlake API key is saved.** A user who has not been to Settings → Tensorlake
   never learns that the launcher can start a session in a sandbox. List it always, and say what setup is missing once
   it is chosen.
2. **A key-registration command block sits in the launcher for good.** While New sandbox is chosen and Farhelm's SSH key
   exists, the launcher shows two sentences and a long `tl sbx ssh keys add` command with a Copy button, on every
   launch, even years after the key was registered. It pushes the Agent section down. Settings → Tensorlake already
   holds the same command. Replace the block with one short line and a button that opens that page.
3. **Save as template is missing for a new environment.** The launcher footer offers it for ordinary launches only, so a
   user who has set up a sandbox launch has to build it again by hand in the Templates dialog. Offer it, and save the
   recipe and the place, never a disposable host.

This plan is Wave 3's launcher half of the linked effort. The other half, `sandbox-template-places`, runs after it.

### Acceptance criteria

New sandbox before setup:

- Once the hosts have arrived, the Host menu's New environment group always lists **New sandbox**: with no API key, with
  no recipes, while the account is being read and after that read failed. Before the hosts arrive, the menu still shows
  only "Loading hosts…" (R-BN12N). **New container** keeps its current rule.
- Once the account has been read and has no API key, or no readable SSH key, the row carries the tag **needs setup**, in
  its text and its accessible name, as New container carries "experimental". There is no tag while the account is being
  read, after that read failed, or for a missing snapshot.
- Choosing it keeps the draft. Recipes stay disabled with the reasons they have today, Launch stays unavailable, and no
  request that bills or creates anything is sent.

The setup line:

- With New sandbox chosen, the launcher shows at most one setup line, with a button **Open Settings → Tensorlake**,
  whether or not a recipe is chosen. The first of these that applies decides the words:
  1. The account could not be read: the read's own reason.
  2. The API key, or a readable SSH key, is missing: the words a recipe's refusal gives for it today.
  3. No recipe has a built snapshot: a reminder to register the key, which says where the command is and that Farhelm
     cannot check whether it was run.
- The first two use the launcher's yellow warning color, as other failures and refusals there do. The reminder uses
  ordinary text.
- Nothing shows while the account is being read. The registration reminder waits until the recipe catalog has been read,
  so a catalog that is loading or unreadable never brings it back for someone who has a snapshot.
- Once every local prerequisite is there and some recipe has a built snapshot, no setup line shows.
- A launch or build refused for an unregistered key still says "Tensorlake refused Farhelm's SSH key. Register it once
  with the command in Settings → Tensorlake, then try again."
- The button opens Settings on Tensorlake with the draft kept. Closing Settings returns focus to where it was before
  Settings opened, which is the button only if it held focus then (R-DK175, R-JAXZF). It also rereads the account, so a
  key saved there takes effect without reopening the launcher. If the reread removes the button while it has focus,
  focus moves to the closest remaining control in the launcher (R-KR9GC).
- The launcher no longer shows or copies the registration command. Settings → Tensorlake does, unchanged.
- New container shows no setup line.

Save as template:

- The footer offers **Save as template** for a new sandbox and for a new container, in the place and state it has for an
  ordinary launch. Replace with, and a launch on a host that an environment owns, still do not offer it.
- The checklist's **Host** row names the environment as the launcher's footer does, such as "web-dev sandbox" or
  "web-dev container on buildbox". Checked, the template stores the recipe and place. Unchecked, it stores neither.
- The row starts checked after the user picked the environment, its recipe or its container host, or took a recent setup
  or a template that sets it, also when that is what the launcher already showed. It starts unchecked when Clone, or New
  opened beside an environment session, filled it in.
- Picking or leaving an environment never makes an ordinary host start checked. Only picking a host does, as today.
- No Folder row is offered for a new environment, whose folder is always its home. A GitHub repository is offered and
  starts checked, as today.
- With no recipe chosen, no environment is saved, and the panel says why in the line it uses for a host it cannot save.
- Applying the saved template in New selects the same recipe and place. Quick launch bindings and the Templates editor
  handle it as they handle one made in the editor.

## Decisions already made

The request, verbatim from `TODO.md`, "Plan follow-ups":

> **Wave 3: session launcher polish.** Remove the permanent `tl sbx ssh keys add` registration command block from the
> session launcher in favor of a Settings/setup link (preserving the registration-failure remedy), restore
> `Save as template` in the launcher footer for sandbox launches saving `(recipe, place)`, and surface Tensorlake
> sandboxes in the session launcher before setup is complete. From plan `recipe-maintenance`.

The maintainer selected this entry for planning without further instructions.

Settled with the maintainer on 2026-12-23:

- The registration reminder and its button show until the first snapshot is built, that is, until some recipe has a
  built snapshot. The alternatives were to keep the button after that, or to keep the reminder too. The maintainer
  confirmed R-DHHS2's new summary and detail word for word, as "Must change" has them.
- The plan's work needs no release note.

Constraints from the repository and the effort:

- `AGENTS.md`, "Code rules", and R-48XTJ, R-0GR9Q, R-H9ZJQ: provider behavior goes through exhaustive methods. No
  provider comparison, `matches!` over providers or wildcard arm in shared code.
- R-C2J4H: the desktop app's provider wording lives in `crates/gui/farhelm-gui/src/environment_ui.rs`. No other file
  gains the words "sandbox", "container" or "Tensorlake" in user-visible text.
- R-8N38Y, R-X40DV: nothing here builds a snapshot or launches by itself.
- R-0NTQR: a failed launch reaches the launcher as text. Do not parse it to recognize the key refusal, and add no setup
  button for failed launches: the refusal's own words are the remedy, and a button after every failure would offer
  Tensorlake setup as the cure for a full account or a failed clone.
- The effort keeps for later: Settings tabs and the setup wizard, Tensorlake leaving Experimental, Add host's SSH-key
  warning, credentials, and offering only the agents a recipe installs. Build none of them.

Planner's proposals, which you may change with a logged DECISION if the acceptance criteria still hold:

- New sandbox gets the "needs setup" tag, so that a user who never set up Tensorlake can tell before choosing it.
- A snapshot build connects to Tensorlake over SSH with Farhelm's key, so a built snapshot shows that the key was
  registered when it was built. That is why the reminder can stop there without a stored "I registered it" flag. It
  proves nothing about a key created since, or about another account whose API key was saved since. Those cases are met
  by the refused launch's words.
- Containers get Save as template too. The request names sandboxes, but one condition withholds both, and keeping
  containers out would need a provider branch.
- Reuse the template checklist's Host field. `Field::Host` in `templates/fields.rs` already counts and removes a
  template's environment, since a placement replaces a host. No new field.
- The setup line shows `LaunchAvailability::check()`'s remedy as it is. Those words already stand beside each recipe,
  and a second wording of the same fact would sit on the same screen. New text, both suggestions:
  - the reminder: "Register Farhelm's SSH key with Tensorlake if you haven't yet. The command is in Settings, and
    Farhelm can't check whether it was run."
  - the button's help: "Set up the API key and SSH key for Tensorlake sandboxes. Your draft stays here."
- The checklist's line with no recipe chosen, suggested as "Choose a recipe to save this environment in the template.",
  names no provider, so it stays in the save panel beside the line it replaces.

## Implementation outline

Two PRs. Line numbers are left out on purpose; find the named functions.

### PR 1, `01-save-environment-template` (a `feat`)

1. In `launcher/view/save.rs`, `save_template_button` drops its condition on `draft.target`. The other two conditions
   stay.
2. In `launcher/draft.rs`, add a mark for a hand-picked environment, separate from `host_chosen`. `choose_runs_on`,
   `choose_placement`, `choose_recipe` and `choose_container_host` set it when they are given an environment, before any
   return for "already chosen". `Launcher::pick_environment` in `launcher/view/placement.rs` returns before it reaches
   the draft when the environment is already shown; it has to set the mark too, and still keep the draft's recipe, place
   and any refusal on show. `seed_target` does not set it. The mark is only read while an environment is chosen. A draft
   is seeded only when it opens, and every later way into an environment sets the mark, so leaving one needs no
   clearing. `host_chosen` keeps its meaning and its one writer. One shared flag was considered and rejected: an
   ordinary recent setup calls `choose_placement` with no environment and never `choose_host`, so the flag would check a
   host nobody picked, and clearing it there would forget a host the user did pick before trying an environment.
3. In `templates/save.rs`, `Candidate::from_draft` copies the snapshot's `target` (`snapshot` in `templates/apply.rs`
   already returns it) when its recipe is not empty, and leaves out a folder destination while a target is set. The Host
   check reads the new mark while the draft has an environment, and `host_chosen` otherwise.
4. `open_save_panel` in `launcher/view/save.rs` passes `launch_target_label` (`environment_ui.rs`) as the panel's
   `host_label` when the draft has an environment; the panel already takes that type. In `templates/save_panel.rs`, the
   "isn't set up or verified yet" line is drawn whenever the template has no host, which is true for every environment.
   Test `Field::Host.is_set` instead, and use the no-recipe words when the draft has an environment.
5. Spec edits for R-KCWCF, R-MRGZF, R-VB8K5, R-0ZDVS and R-GESSP, with the history entry, and a changelog fragment.
6. Comments that quote or describe what this changes. Replace a quotation with the rule ID and its local consequence:
   `save_template_button` in `launcher/view/save.rs`; `host_chosen` in `launcher/draft.rs`; the module docs of
   `templates/save.rs` and `from_draft`'s docs; the module docs of `templates/save_panel.rs`; the comments in
   `templates/save_tests.rs` that quote R-VB8K5 and R-KCWCF; `docs/gpui/parity/templates-and-quick-launch.md`.

### PR 2, `02-sandbox-setup-line` (a `feat`)

1. In `environment_ui.rs`, `launch_place` returns the Tensorlake account's place always, and the Host menu offers it
   once the hosts have arrived. `launch_offer_tag` takes the account and gives "needs setup" when it was read and its
   `check()` is refused. Ask `Account::Read` for that, not `Launcher::build_account`, which also reports a failed read
   as refused. `LaunchAvailability` loses `available` and `register_command` and gains nothing.
2. Replace `registration_note` with an exhaustive provider method that answers only what is new: the registration
   reminder, the button's label and its help, or nothing for a container. The launcher takes the other words from the
   account: the read's reason, or `check()`'s remedy. Host text keeps its isolation, as in a recipe's refusal.
3. In `launcher/view/placement.rs`, draw the line where the block was, but above the snapshot builds, since it is the
   earlier step. Its words stay exposed to assistive technology, as the block's were (R-R6TZG). A failed account read
   and a missing prerequisite use the launcher's warning color, as the same words do beside a recipe's build button
   (R-QXVGM); the registration reminder keeps the block's ordinary text color. The button copies the existing **Open
   Settings → Recipes** button in `launcher/view/recipe_build.rs`: `settings::open_at(Section::Tensorlake, ...)` with
   its own focus handle and `Mark`, which already follows the focus rules. The reread on Settings closing exists there
   and needs no second observer. "Any snapshot built" is asked of a catalog that has been read: `placement_inputs` turns
   a loading or unreadable one into an empty list, which would read as "none built".
4. Spec edits for R-DHHS2, R-428V4, R-HMWNP and R-W2PMD, with R-DHHS2's history entry, a changelog fragment, and removal
   of the `TODO.md` entry quoted above.
5. Comments, as in PR 1: in `environment_ui.rs` the module docs, `read_launch_availability`, `launch_place`,
   `recipe_refusal` and `template_place`'s remark on the launcher's rule; in `launcher/view/placement.rs` the module
   docs and `read_account`; the module docs of `launcher/destination_rows.rs`; `launcher/sandbox_view_tests.rs`;
   `launcher/environment_tests.rs`; and `docs/gpui/parity/launcher.md`, which describes the note and names old tests in
   several places. Also `PlacementMode::Launch` in `launcher/destination_rows.rs`; `Account` in `launcher/request.rs`,
   which says it supplies the registration note; `tensorlake_refusal` in `environment_ui.rs`, whose remark on the menu
   entry now holds for a missing API key too; and the registration-note wait in `goldens/launcher.rs`. That code waits
   for the node `launcher-registration-words`, which goes away, so it needs another signal that the account has been
   read.

### Tests

Extend the nearest existing tests rather than adding parallel ones:

- `launcher/sandbox_view_tests.rs`: `the_registration_note_shows_and_copies_the_command` becomes a table over the setup
  states: a failed account read with no recipes, each missing key, the reminder, a catalog that is loading and one that
  is unreadable, and nothing once a snapshot exists. Include an SSH key with no API key saved: the line asks for the API
  key. Check the color too: warning for the failed read and the missing keys, ordinary for the reminder.
  `new_sandbox_is_hidden_without_an_api_key` is reversed.
  `entering_new_sandbox_chooses_the_first_built_recipe_and_names_the_missing_key` expects the line.
  `a_new_environment_without_a_recipe_is_named_without_one` still sees it with no recipe.
- `launcher/environment_tests.rs`: `the_registration_note_needs_a_readable_key` follows the new method.
- `launcher/environment_view_tests.rs`: `new_environments_without_a_usable_place_are_hidden` splits by provider: New
  sandbox stays listed in every account state, with its tag only after a read, and New container still hides.
  `the_environment_group_is_hidden_when_only_existing_hosts_remain` is reversed or folded into the split.
- `launcher/view_tests.rs`: `an_open_host_menu_gets_its_first_highlight_when_hosts_arrive` passes unchanged. It is what
  keeps New sandbox out of the menu before the hosts arrive.
- `launcher/recipe_build_tests.rs`: `a_blocked_build_leads_to_settings_and_notices_the_fix` is the model for opening
  Settings and noticing a saved key. Check focus twice: with the button focused by keyboard, and after a click that left
  focus in the command field.
- `templates/save_tests.rs`: `a_launch_into_a_new_environment_offers_no_save_as_template` is reversed;
  `an_environments_host_offers_no_save_as_template` stays. Cover unchecking, no recipe, a GitHub repository, a
  container, a round trip through applying the saved template, and these starting states:
  - picked by hand, taken from a recent setup, and set by a template: checked;
  - seeded by Clone, and by New beside an environment session: unchecked;
  - seeded, then the same environment picked again in the Host menu: checked;
  - seeded, then a recent setup equal to the seed taken: checked;
  - picked or seeded, then an ordinary recent setup taken: the prefilled host is unchecked;
  - a host picked, then an environment, then an ordinary recent setup: the host is still checked, as today.
- GUI goldens: `launcher-new-sandbox-builds` and `launcher-new-sandbox-checkout` change. Add a scene for New sandbox
  before setup. Run `scripts/check-gui-goldens.py --update` in full and `scripts/gui-goldens.py publish`, which update
  `crates/gui/farhelm-gui/tests/goldens.txt`.

Leave the docs website's pages alone. The start-a-session page says the menu offers New sandbox "When you have sandbox
or container recipes set up", which stops being true for sandboxes. A pointer to that sentence in
`website/docs-notes.d/` is worth leaving. The settings page describes the command in Settings, which stays.

### Scope reassessment

This is a small GUI change. A stored setup or registration flag, a new wire field, a typed launch failure, an inline
setup form in the launcher, a new template field, or a change to the helm's behavior would be a substantial departure.
Before implementing one, run a fresh-context review at your own model and effort. Give it the request, the decisions,
this outline, the current diff and the proposed departure (what changed, why it is necessary, which simpler alternative
was ruled out), a private findings file, and this charter:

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

Repeated corrective reviews of the same component also call for this before another round of repairs. A close
reuse-versus-duplication call within the agreed scope is yours to make after the review; log it as a DECISION.
Sub-agents you give work to stay inside this outline: an unapproved mechanism is left unimplemented and reported back.

## Resume protocol

After the checkout check, and once you hold the plan's claim, invoke the `agent-resumeable` skill with the plan's
working log: `log.md` in the directory that `cargo xtask records path plan/sandbox-launcher-polish` prints
(`plans/.agents/outside-files.md`, "Files outside the repository"). If the log exists, read all of it, compare it with
the open PRs and the repository, and continue from where the work stands. If it does not, this is a fresh start. Nothing
is logged beside the checkout.

## Execution mode

No-workhorse mode, the default for plans. Send no unit of your own decomposition to a weaker model or a lower effort
than your own. Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already
active when you start, stop it for this goal. Sub-agents at your own model and effort are allowed when they would finish
the work sooner at the same quality. If concurrent agents could conflict, give them separate jj workspaces and merge the
results yourself. You own the stack and the PR.

The review gate and the scope reassessment are not units of your decomposition. Neither are the sub-agents that
`plans/AGENTS.md`, "Sub-agents this file requires", lists (the resume check, the cold reads, the spec-compliance review,
and the user-facing text review at the model that file fixes): they are exempt from this section. Launch a sub-agent
natively when the harness has the model, and through `scode-harness-shellout` otherwise.

## PR discipline

Use the `jjstack` skill. Two PRs are expected, with the bookmarks
`plan/sandbox-launcher-polish/01-save-environment-template` and `plan/sandbox-launcher-polish/02-sandbox-setup-line`.
Keep the stack linear if you find a reason to split further, with each spec edit in the PR whose code makes the old text
false and the `TODO.md` removal in the last code PR. Bookmarks are `plan/sandbox-launcher-polish/<nn>-<short-name>`.

The base is `main@origin`, or this plan's own open PRs on a resume; never another plan's PRs. Set it up as
`plans/.agents/executing.md`, "Executing one plan", step 6 says, and stay on it: no rebase onto a newer `main` during
the run or before delivery. PRs stay drafts. Never mark one ready and never merge. When a PR needs correcting, including
one from an earlier run of this plan, restructure it instead of adding a correction on top. Never edit `plans/`.

Commit and PR text follow `AGENTS.md`, "Conventional Commits". Do not edit pages under `website/src/content/docs/` or
anything under `scripts/docs-shots/`.

## Review gate

Before each PR is finished, have its changes reviewed by one fresh-context agent on **opus at high effort**. The
maintainer chose that reviewer for every PR of this plan, so it is an explicit demand for the model and effort. Its
prompt names the repository root, the commit range or bookmark, a findings file in your scratch directory, and carries
this charter in full, since the reviewer has no other context:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Include this file's acceptance criteria in the prompt. For test changes, also give it the full text of
`.agents/test-authoring.md`. Address what it finds before moving on. The spec-compliance review comes after this gate,
not before it.

## Validation

Choose checks per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and `.agents/validation.md`,
"Finishing work" plus the entries that apply. Expect the affected `farhelm-gui` tests through
`python3 scripts/record-test-run.py`, clippy and formatting, the test-sleep check, the GUI goldens,
`python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format` and
`python3 -B scripts/todo-picker.py check`. No helm behavior changes, so do not run the helm, installer or provisioning
suites. The change adds in-app wording, so run the user-facing text review once, at the end of the plan
(`.agents/user-facing-text-review.md`). The live-install fence in `AGENTS.md` applies throughout: look at the result in
tests and goldens, never in the installed app.

## Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's own watchdog, the
Deno script `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. Do not write another one.

- **Status file:** `farhelm-plan-sandbox-launcher-polish-watchdog.json` in the parent directory of the executing
  checkout, derived as that skill's "Placing the files" describes. It never goes in the record's directory.
- **Watched paths,** each passed as `--path`: the checkout root, the home directory, `/tmp`, the status file's
  directory, your scratch directory, and any worktree or build directory you later create on another filesystem (restart
  the sampler to add one). The interval is 60 seconds, with the script's default alert levels.
- **Claude Code:** run `watchdog observe --status <file>` under one Monitor and
  `watchdog sample --status <file> --path <dir>...` under a second, both at the maximum timeout. When either expires or
  restarts, stop the other, arm both again with the observer first, then run `check`. An expiry is routine; a monitor
  exit is a monitoring failure.
- **Codex:** arm `watchdog observe --status <file> --exit-on-event` and then the sampler as two runs of the
  `skillette-codex-wake-on-exit` mechanism, then run `check` and carry on. After each callback, acknowledge it and arm a
  fresh observer. After a `STALE`, also stop the hung sampler through its handle, act on any alert in its output, and
  arm a new one. A `codex exec` session uses the fallback.
- **Acting on it:** on `ALERT`, `WORSE`, or a `check` that reports a shortage, stop launching work, remove worktrees and
  build caches this run owns, wait for or stop the job most likely responsible, and resume once `check` passes. If
  nothing you own frees enough, log it as a blocker and keep launches paused. On `STALE`, `ERROR`, a monitor exit or a
  failing `check`, pause launches, stop a hung sampler before starting another so that two never write the same file,
  and resume once `check` passes. A sampler that dies again before writing a sample, or a source still unreadable after
  a restart, is logged as a blocker and retried at the next natural boundary. `RECOVERED` and `FRESH` need only a
  `check`. Run `watchdog check --status <file>` before every new workload and at natural boundaries.
- **Verification,** once per session before the real monitors, on throwaway status files in your scratch directory with
  `--interval 5`: a sampler with `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its
  status file is reported as an exit; a sampler with `--stall-after 2`, watched by an observer armed first, gives
  `STALE` within two intervals of the missed sample. Stop the throwaway runs.
- **Fallback:** if neither mechanism exists or verification fails, log that, run the sampler as a plain background
  process, and rely on `check`. Do not poll the status file on a timer. Without `deno`, launches pause until it is
  installed.
- **Lifecycle:** log the monitor handles, status path, watched paths and mechanism, and include them in handoff notes.
  If the status file's heartbeat is still fresh at the start of a session, stop the earlier session's monitors through
  their logged handles, or else the `pid` in the file, before starting yours. Ignore callbacks from runs this session
  did not start. A resumed session runs `check` before its first launch. Stop your monitors when the plan closes.

## Decisions and the unattended fallback

Log major design decisions in the working log as you make them, labelled DECISION, with the alternatives, above all ones
that could reasonably have gone the other way.

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no optional question,
no offer of more work, no closing "should I also". Every fork is either yours to decide and log, or a block. Decide
routine implementation forks inside the agreed scope, and drop planner-invented machinery that the acceptance criteria
turn out not to need. Block, per `plans/.agents/executing.md`, "Executing one plan" (Blocking), when the remaining work
needs a material widening of scope, a weakened guarantee, a dropped acceptance criterion, or a rule change that needs
the maintainer and is not listed below. Finish independent authorized work first. A review finding or a log entry is not
authorization. Things worth knowing and possible follow-ups go into the report as statements.

If part of the request turns out to be done already on your base, keep its test, drop its code change, log it and say so
in the report. That is not a block.

## The effort

This is an ordinary code plan, so do not edit the effort brief. Leave its `Status:`, direction, existing decisions, the
`## Review of sandbox-launcher-polish` section and any new `TODO.md` entries to plan review. In the delivery report,
reassess the effort: what you learned, and whether the next wave (the Settings tabs and the setup wizard, which this
plan's button would then open) looks ready to plan, how much of it to take on at once, or whether to stop. Build nothing
from the brief that this file does not ask for.

## Done criterion

Every PR of the plan exists as an open draft and has passed its review gate, and the latest `## Decisions` entry in this
file, if there is one, is satisfied. Writing and delivering the report is your closing step under
`plans/.agents/executing.md`, not part of the goal. Merging is not yours.

## Effort

`efforts/disposable-environments-and-tensorlake-v1.md`

## Spec compliance

Reviewed at planning per `.agents/spec-compliance-review.md`. The execution-time review is the one
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 require. `.agents/spec-compliance-review.md`,
"Repeating a review", decides whether anything is reviewed again. Verified local text and spec corrections do not
restart the code review, scope reassessment or unaffected runtime checks. A rule change not listed here that needs the
maintainer is a block.

Confirmed by the maintainer: R-DHHS2's summary and detail, word for word. Every other change below follows from the
request or from R-DHHS2, and needed no question.

### Must honor

- R-5J4XP, R-HMWNP, R-0NTQR, R-0GZCQ: a refused key fails the launch with the registration remedy, a failed run's
  message is the whole text to show, and a failed read is shown.
- R-428V4, R-X40DV, R-8N38Y, R-B0KFE, R-BVTTT, R-VBYPY, R-GRJYD: what a sandbox launch needs, and that only a build's
  own button builds.
- R-BN12N, R-YYJ0Y, R-WZERZ, R-D5KC3, R-1H5PE, R-GHNGD: what the Host menu lists and when, and that only a pick changes
  the draft.
- R-CTE70, R-1FQYB, R-NHF77, R-H5QV0, R-NV79D: the billing and deletion notices and the creation question are unchanged.
- R-HD03Q, R-2D97P, R-JWW47, R-6E2MM, R-CPHK4: the launch action's name, New container's fields, the template editor's
  placement and what agents may do with templates are unchanged.
- R-43XN2, R-82KPV, R-YJGJ9, R-N5PTQ, R-G5A4N, R-GMYWK: a template holds a host or an environment, never both, and an
  environment's folder is its home.
- R-RHA5A, R-SM6K2, R-9Y3T0, R-WF938, R-QFTN1, R-Q6GC6, R-9E7MH: seeded and restored environments keep recipe and place
  together, and a missing one never becomes another.
- R-THAAP, R-XHRZ4, R-A646P, R-169ME, R-PQZPJ, R-7G3WV, R-B589R, R-DRAAD, R-E3M68, R-QYKWR: how the save panel reads,
  validates, saves and sits in the footer.
- R-P14BV, R-01R5P, R-SAH4H, R-VBXRE, R-94924: applying the saved template equals the hand edits.
- R-JAXZF, R-DK175, R-60DWB, R-KR9GC, R-7GS15, R-E3V4R: focus returns to where it was, stays in the launcher, and the
  button has its place in the Tab order.
- R-R6TZG, R-4J7VJ, R-NJES0, R-7KPFS, R-N9C6S, R-3PHWN, R-07RYQ, R-QXVGM: labels, help and roles, the helm's and the
  user's names as host text, and the launcher's message colors.
- R-C2J4H, R-48XTJ, R-0GR9Q, R-H9ZJQ: provider wording and behavior stay behind the provider boundary.
- R-ADKGZ, R-45WQF, R-E8CPJ: containers follow the sandbox contract, and an environment's host is no template
  destination.
- R-XJC7V, R-DMAPJ, R-KXZ37, R-DG6BQ: the launcher never creates the SSH key, and Settings keeps the key card and its
  command.
- R-F64VS, R-SMCM7, R-4DGJ9: how a confirmed deferral is reversed and recorded.

### Must change

**R-DHHS2** (`CONTRACT/environments-sandbox-sessions.md`), PR 2. Moving the command to Settings follows from the
request. The maintainer confirmed when the reminder stops, and the new summary and detail word for word, on 2026-12-23.
The new heading follows from them.

Heading: "The key registration note" becomes "The Tensorlake setup line".

Summary, current text:

> Once Farhelm's SSH key exists, New sandbox shows the copyable key-registration command and says Farhelm cannot check
> registration.

New text:

> New sandbox says in one line which Tensorlake setup is missing and links to Settings → Tensorlake, which holds the
> key-registration command. Farhelm cannot check registration, so once the API key and Farhelm's SSH key are there, the
> line says to register the SSH key until a recipe has a built snapshot.

Detail, current text:

> The note shows whether or not a recipe is chosen.

New text:

> The line shows whether or not a recipe is chosen. When the account could not be read, it gives that reason. Otherwise
> it names the first thing missing: the API key, then a readable SSH key, then registration. Nothing is called missing
> before the account has been read, and the registration reminder waits for the recipe catalog. A snapshot build
> connects with the key, so a built snapshot shows that the key was registered at that time, not that a key created
> since is, or that another Tensorlake account has it. A launch that Tensorlake refuses for its key names the remedy
> itself (R-HMWNP).

Point its `enforced_by` at the renamed setup-line test. Add at the top of "Maintainer-confirmed decisions" in
`spec-lore/HISTORY.md`:

> - 2026-12-23 (R-DHHS2): the maintainer chose to have the launcher remind the user to register Farhelm's SSH key only
>   until the first snapshot is built, and approved the rule's wording. Building a snapshot uses the key. After that, a
>   key created again or an API key from another Tensorlake account brings no reminder, and the refused launch names the
>   remedy. Keeping the Settings button after that, or the reminder as well, were the alternatives. Source: the planning
>   questions page of the `sandbox-launcher-polish` plan.

**R-428V4** and **R-HMWNP** (`crates/farhelm-helm/src/environment/CONTRACT.md`), details only. Follow from R-DHHS2.

Current text:

> Beyond R-DHHS2 (once Farhelm's SSH key exists, New sandbox shows the copyable registration command and says Farhelm
> cannot check registration): a present local key

> Beyond R-DHHS2 (New sandbox shows the copyable key-registration command): the same remedy

New text:

> Beyond R-DHHS2 (New sandbox links to Settings for registering Farhelm's SSH key, which Farhelm cannot check): a
> present local key

> Beyond R-DHHS2 (New sandbox links to Settings, which holds the key-registration command): the same remedy

**R-W2PMD** (`CONTRACT/launcher-flow.md`), PR 2. Follows from the request; the tag is a feature detail.

Summary, current text:

> The Host picker lists ordinary hosts under Existing host and a New environment group offering New container
> (experimental) and New sandbox wherever they have a usable place.

New text:

> The Host picker lists ordinary hosts under Existing host and a New environment group offering New container
> (experimental) wherever it has a usable place and, once the hosts have arrived, New sandbox whatever its setup, tagged
> "needs setup" once the account has been read and has no API key or no readable SSH key.

Detail, current sentence:

> Its **New environment** group offers **New container** (experimental) and **New sandbox** wherever they have a usable
> place.

New text:

> Its **New environment** group offers **New container** (experimental) wherever it has a usable place. It always offers
> **New sandbox**, so that a user can find it before setting up Tensorlake. The row is tagged **needs setup** once the
> account has been read and has no API key or no readable SSH key (R-DHHS2 says what the launcher then shows). A failed
> read and a missing snapshot give no tag. Before the hosts arrive the menu only says that they are loading (R-BN12N).

Its `enforced_by` names `new_environments_without_a_usable_place_are_hidden`, which this plan splits. Point it at both
halves.

**R-KCWCF** (`CONTRACT/environments-sandbox-sessions.md`), PR 1. Follows from the request, which asks for this reversal
by name. Remove the rule, summary ("Save as template from an environment launch is deferred.") and detail section both,
and add to `spec-lore/HISTORY.md`:

> - 2026-12-23 (R-KCWCF, R-MRGZF, R-VB8K5, R-0ZDVS): Save as template is offered for a new sandbox or container and
>   stores its recipe and place, never a host. R-KCWCF had deferred it, and the 2026-12-20 confirmation cited that rule
>   for grouped environment actions. The maintainer's TODO entry "Wave 3: session launcher polish" asked for it for
>   sandboxes. Planning extended it to containers, which follow the sandbox contract (R-ADKGZ). Source: planning of
>   `sandbox-launcher-polish`.

followed by `retired: R-KCWCF`.

**R-MRGZF** (`CONTRACT/templates.md`), PR 1. Follows from the request. The exception it gains was R-KCWCF's to state.

Summary, current text:

> New, Clone and Restart with offer "Save as template" (inline name and checklist); Replace with does not.

New text:

> New, Clone and Restart with offer "Save as template" (inline name and checklist); Replace with, and a launch on a host
> that a disposable environment owns, do not.

Detail, current text:

> The checklist captures the current tab's choices, host, destination and session name.

New text:

> The checklist captures the current tab's choices, host or new environment, destination and session name. A host that a
> disposable environment owns is not a place a later launch can go.

Add `an_environments_host_offers_no_save_as_template` to its `enforced_by`.

**R-VB8K5** (`CONTRACT/templates.md`), detail only, PR 1. Follows from the request.

Current sentences:

> host only after a hand pick; a folder only after typing or picking it;

> Remembered defaults and Clone's inherited host and folder are offered unchecked.

New text:

> host only after a hand pick (a template's host counts); a new environment's recipe and place only after the user
> picked the environment, its recipe or its container host, or took a recent setup or a template that sets them; a
> folder only after typing or picking it;

> Remembered defaults, Clone's inherited host, environment and folder, and the environment that New takes from an open
> environment session are offered unchecked. A new environment's folder is always its home, so it is not offered.

**R-0ZDVS** (`CONTRACT/templates.md`), PR 1. Follows from the request.

Summary, current text:

> A saved template contains exactly the checked fields plus always the active launch kind; a host without usable install
> identity is omitted.

New text:

> A saved template contains exactly the checked fields plus always the active launch kind; a new environment is stored
> as its recipe and place, never a host; a host without usable install identity is omitted.

Detail, current text:

> The omitted host comes with an explanation.

New text:

> The omitted host comes with an explanation, and so does an environment omitted because no recipe is chosen.

**R-GESSP** (`crates/gui/farhelm-gui/src/templates/INTERNALS.md`), detail only, PR 1. Follows from R-VB8K5.

Current text:

> whether the host was picked by hand, and whether the permission and the wrapper prefix were chosen rather than
> remembered.

New text:

> whether the host was picked by hand, whether the new environment was, and whether the permission and the wrapper
> prefix were chosen rather than remembered.

Add the new tests to the `enforced_by` of each rule they cover. PR 1 removes R-KCWCF's heading and PR 2 changes
R-DHHS2's, so run `python3 scripts/check-agents-md.py` in both.

### Planning checklist of concerns

- R-3BX7G (supervisor wire), R-6D400 (terminal and agent host wire), R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no change of shape. Templates already store a recipe and place, written until now by the
  Templates editor. Contract opened: `CONTRACT/templates.md`.
- R-QMPWJ (running sessions), R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no. The stored form is one that current releases read.
- What survives a restart: no.
- The CLI agents are taught, or what they see: no. Agents already meet templates that target an environment.
- An outbound connection, credential flow, trust decision or destructive action: no new one. The registration command
  leaves the launcher and stays in Settings. Contracts opened: `CONTRACT/environments-sandbox-sessions.md`,
  `crates/farhelm-helm/src/environment/CONTRACT.md`.
- Per-harness or per-provider branches: yes, provider wording and availability, all in exhaustive `ProviderUi` methods.
- Manifests: no new file, dependency or product part is expected.

## Release note

No release note needed.
