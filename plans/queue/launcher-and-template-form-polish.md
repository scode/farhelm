# Polish the session launcher and Save as template

These are instructions for the session that executes this plan. Six related gaps in the session launcher and its
templates get fixed: hidden characters stay hidden in two fields, Save as template drops a safe approvals choice and can
store a folder with the wrong machine, a template can make approvals riskier without the red warning, the notice about
changed settings describes steps instead of the result, and a template's numbered name can stay stuck on "taken". The
work is four draft PRs in the desktop app (`crates/gui/farhelm-gui`). Nothing changes on the wire, in the database, in
the command line or in the installer.

NOTE: The module spec tree stays authoritative over this file (`plans/AGENTS.md`, opening NOTE). This plan changes only
the rules listed under "Must change". A `## Decisions` entry in this file, when there is one, wins over anything in the
body it contradicts.

## Goal and acceptance criteria

The goal is achieved when a linear stack of open draft PRs together makes all of this true:

1. **Hidden characters are visible while editing.** New session's name field and the conversation ID / session file
   field (in New, Clone, Replace with and Restart with) spell out invisible and direction-changing characters, such as
   `<U+200B>`, as the other launcher fields do. A value nobody edited is still sent byte for byte. A hidden character in
   the conversation field is still refused, with the same message as today, and is never sent to an agent.
2. **Save as template keeps a safe approvals choice.** Approvals stays ticked when the user switches to another agent
   with the same safe default (Guarded to Guarded). That holds for a level clicked by hand or set by a template, a
   template's reset to that default included, and for one restored by Clone or a recent setup. A passive default stays
   unticked, a switch that changes the shown level clears the tick, a non-default level that survives the switch stays
   ticked as today, and an agent's built-in YOLO default never crosses to another agent.
3. **Save as template refuses a folder from another machine.** When the host entry now names another installation than
   the one the form's folder came from, Host and Destination cannot be saved together. The panel says so before Save is
   pressed, and saving works once either is unticked, or after the user chooses the host or folder again and reopens the
   panel. A panel that is already open keeps the machine and folder it captured.
4. **The red banner covers template resets.** Whenever templates move approvals from a safer level to a riskier one
   through an agent's default, the red banner with **Undo** appears and gives a true reason. This includes one template
   that only resets approvals, and templates applied while the Command tab is open, which are compared with the level
   the Agent tab kept. Only a template that names the final level explicitly suppresses it.
5. **The changed-settings notice describes the result.** After templates apply, it is computed once from the form before
   and the form after. It explains each real net loss for the final agent and leaves out the permission sentence when
   the red banner already covers it.
6. **A numbered template name gets its number.** Applying a template base name over the same typed or fixed name
   re-checks the checkout and moves to a free name such as `docs-2`. Reapplying the base that is already numbered for
   the same host and repository keeps its number.

The specs, their `enforced_by` lines and the tests below land in the PR whose code needs them. The last PR removes the
six `TODO.md` entries.

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or
jj workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory); never try
an enclosing checkout after the nearest one fails. Your first action is to confirm that one of its remotes names
`scode/farhelm`, comparing host, owner and name (SSH and HTTPS URLs match, with or without `.git`). If none does, stop
before the resume protocol, write nothing, the log included, and report that the goal must be started from a checkout of
the project.

"The checkout" below always means the checkout the executing session runs in, and every project path is relative to its
root. This file records nothing about the checkout it was planned in. Read the current state yourself: source line
positions have moved since planning, so find code by name.

## Working log and resume

Right after the checkout check and the claim, find the plan's working log. It is the
`plan/launcher-and-template-form-polish` record: `cargo xtask records path plan/launcher-and-template-form-polish`
prints its directory, and `log.md` there is the log (`plans/.agents/outside-files.md`, "Files outside the repository").
Resolve that to the file's absolute path and invoke the `agent-resumeable` skill with it. Never keep a log beside the
checkout or inside it.

If `log.md` exists, an earlier session has started: read all of it and the record's `notes/`, cross-check both against
reality (the open `plan/launcher-and-template-form-polish/*` PRs, the bookmarks, the VCS state, the `## Decisions`
here), and resume where it left off rather than starting over. GitHub is authoritative for what was pushed. If it does
not exist, this is a fresh start. `plans/.agents/executing.md`, "Executing one plan", step 7, says what the "where this
stands" entry covers and requires the resume check.

Log major design decisions as they happen under a scannable `DECISION` label, with the alternatives considered, above
all those that could have gone another way. The maintainer revisits decisions from the log and the report, so one that
is not logged is a hidden one.

## Execution mode: no workhorse

The maintainer settled on no-workhorse mode. Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`
during this goal. If galaxy-brain is already active when the run starts, this is the maintainer's express instruction to
stop it.

No unit of your own decomposition goes to a weaker model or a lower effort than your own. Sub-agents at your own model
and effort are allowed when they would finish the work sooner without costing quality; that is your judgment, and with
four small PRs in overlapping files there may be little to gain. If concurrent agents could conflict, give them separate
worktrees or jj workspaces (in your scratch space, `AGENTS.md`, "Agent scratch space") and merge the results back
yourself. You own the stack and every PR. Give a delegate a bounded unit within the outline; an unapproved new mechanism
is outside its task, and it reports such a need instead of building it.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires", and are exempt from any rule here
against delegating work. None is routed through galaxy-brain:

- the resume check, on your own model (`plans/.agents/executing.md`, "Executing one plan", step 7);
- the cold read of a Blocked question and the cold read of the report, on your own model (steps 10 and 11);
- the spec-compliance review, on your own model, one reviewer per shard (steps 8 and 11);
- the final user-facing text review, once, on `gemini-4-neon` at `high` through Antigravity and never on a substitute
  (step 11 and `.agents/user-facing-text-review.md`). This plan changes in-app wording, so it is needed.

The review gate below keeps the model and effort it demands, and the scope reassessment review runs at your own model
and effort. Launch each natively, or through the `scode-harness-shellout` skill when its model is not available as a
native sub-agent.

## Resource watchdog

Before the first delegation or slow build of each session, start the resource watchdog and keep it running for the rest
of the run. This is mandatory. Unattended runs fan out builds and worktrees, and a full disk or an out-of-memory kill
ends a run with no other signal. Use the Deno script `scripts/watchdog` bundled with the `scode-build-goal` skill: find
that skill's directory at run time through your harness, resolve symlinks, and use the resolved path. Do not write a
watchdog of your own.

- **Status file.** `farhelm-plan-launcher-and-template-form-polish-watchdog.json` in the parent directory of the
  executing checkout, derived as `plans/.agents/outside-files.md`, "Files outside the repository", says. It never goes
  in the record's directory.
- **What it watches.** Memory, and disk through one `--path` each for the root of the executing checkout, the home
  directory, the system temporary directory, the directory holding the status file, your own scratch directory, and any
  worktree or build directory the run later creates on another filesystem (restart the sampler with it added). The
  interval is 60 seconds and the alert levels are the script's defaults. It reports a shortage once, again each time the
  resource loses another quarter, and once when it recovers.
- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and `watchdog sample --status <file>`
  with the `--path` arguments under a second Monitor, both at the maximum timeout (30 minutes). Every printed line is a
  notification. The observer reports `STALE` once the status file is two intervals old, which catches a sampler that
  hangs without exiting. Whenever either is re-armed or restarted, stop the other and arm both again, observer first,
  then run `check`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex.** Arm `watchdog observe --status <file> --exit-on-event` first and then the sampler, as two separate runs
  through the `skillette-codex-wake-on-exit` mechanism (load the `skillette` skill and follow that entry), then run
  `check` and keep working. The sampler never exits on purpose, so its run wakes the session only if it dies. The
  observer exits with status 10 and prints the event. On that callback, acknowledge it and arm a fresh observer. After a
  `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that run's `stdout.log`, and arm a
  new sampler. Then run `check` and act. Stop this session's own runs only through their handles. A `codex exec` session
  cannot receive these wake-ups and uses the fallback.
- **Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at natural boundaries. Do not poll the
  status file on a timer, do not lengthen the interval, and do not count a process-exit notification as delivering
  alerts from a sampler that is still running. Without `deno` there is no watchdog, which is a dead monitor: launches
  pause until it is installed.
- **Verification.** In each session, before the real monitors, prove the mechanism on new throwaway status files in your
  scratch directory with `--interval 5`, run the same way as the real ones: a sampler with `--synthetic-alert` delivers
  an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit; and a sampler with
  `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two intervals of the sample it
  missed. In Codex these callbacks arrive at turn ends. Stop the throwaway runs afterwards.
- **Acting on it.** Run `watchdog check --status <file>` before every new workload launch and at natural boundaries (a
  delegate returning, a PR finished, a handoff). A shortage (`ALERT`, `WORSE`, or `check` reporting a resource short) is
  an instruction to act: stop launching, remove finished worktrees and build caches this run owns, wait for or kill the
  delegate most likely responsible, and resume launches only once `check` passes. When nothing this run owns can free
  enough, log the shortage as a blocker and leave launches paused. A monitoring failure (`STALE`, `ERROR`, a monitor
  exit, or `check` failing on heartbeat age or an unreadable source) also pauses launches until monitoring is restored
  and `check` passes: restart the sampler, after stopping a hung one so that two never write the same file. A sampler
  that dies again before writing a sample, or a source still unreadable after a restart, is logged as a blocker and not
  retried before the next natural boundary. `RECOVERED` and `FRESH` need only that `check`.
- **Lifecycle.** Log the monitor handles, the status file, the watched paths and the delivery mechanism, and carry the
  watchdog's state in every handoff note. When the heartbeat is still fresh at the start of a session, an earlier
  session's monitors are running: stop them through the logged handles where that works, otherwise kill the `pid` the
  status file names, then start your own. Ignore callbacks from runs this session did not arm. A resumed session runs
  `check` before its first launch, because the sampler does not repeat an alert it already delivered. Stop your monitors
  when the plan closes.

## What the plan must deliver, by source

The four sources below are kept apart so that a reviewer can challenge this file's interpretation, not only check
compliance with it. When they conflict, the maintainer's decisions win over the TODO text, and both win over the
planner's choices.

### 1. The TODO entries, verbatim

All six are in `TODO.md`. The two plans they name have landed; they are only where the entries came from.

> - **Spell out hidden and direction-changing characters in New session's name field.** Match Clone, Replace with, New
>   session's folder field, and the template editor so invisible and direction-changing characters are spelled out while
>   editing New session's session name field while leaving an unedited name's original characters intact. Check whether
>   New session's conversation ID field should do the same unless there is a deliberate reason to keep it raw. From plan
>   `folders-stay-with-their-machine`.

> - **Keep Approvals ticked in Save as template across a same-default agent switch.** When the user chooses a safe
>   approvals level (such as Guarded) and switches to another agent that shares that same default and keeps it selected
>   on screen, keep Approvals ticked in Save as template instead of dropping the record of that choice. Keep passive
>   defaults unticked, clear the tick when switching agents changes the displayed level, and never carry an agent's
>   built-in YOLO default across agents. Decide during planning whether levels restored from Clone or Restart with
>   should also keep the tick across a same-default switch or only hand-clicked choices should. From plan
>   `folders-stay-with-their-machine`.

> - **Refuse saving a mismatched host and folder in Save as template after a machine change.** Apply the same
>   machine-change check as Launch when opening Save as template from a form whose folder belongs to a previous machine
>   (for example after a failed launch left the form open while the host was replaced), preventing the replacement host
>   and old folder from being saved together until the user re-chooses the host or folder or unticks one of them. Keep
>   an already-open Save as template panel anchored to the machine identity and folder it captured when it opened. From
>   plan `folders-stay-with-their-machine`.

> - **Show the red permission-escalation banner whenever a template resets permissions to a riskier agent default.**
>   Revisit the permission-escalation rule across template application so any net move from a safer permission mode to a
>   riskier one through an agent's default — including a single reset template without an agent switch — shows the red
>   warning banner with **Undo** and a clear reason explaining that a template reset permissions to that agent's
>   default. Suppress the red banner only when a template names the final permission mode explicitly. From plan
>   `templates-apply-what-they-show`.

> - **Compute the launcher's changed-settings notice from the net before-and-after form.** Instead of keeping leftover
>   notices from intermediate agent switches, compute the changed-settings notice from the net difference between the
>   form before templates are applied and the final form after. Explain each real net change (including cleared model or
>   effort settings lost during a round trip) accurately for the final agent, and omit the permission line when the red
>   banner already explains the permission change. From plan `templates-apply-what-they-show`.

> - **Switch to auto-numbering when a template supplies a numbered base name matching an existing exact name.** Whenever
>   a template changes a checkout name from a typed exact name or a fixed, non-numbered template name to an
>   auto-numbered base name, include the auto-numbered state in the preview check and switch into auto-numbering so an
>   existing name-taken conflict advances straight to a free numbered name (such as `docs-2`) even when the text did not
>   change. Keep the current number when reapplying the same already-numbered base. From plan
>   `templates-apply-what-they-show`.

### 2. The maintainer's decisions

Settled during planning. Do not reverse them silently.

- **Conversation ID / session file field.** Spell out hidden and direction-changing characters there too, in every
  launcher mode that shows it. Accepted cost: typing the literal text `<U+200B>` there turns into the hidden character,
  which is then refused as non-ASCII. It never reaches an agent. This changes R-YQCPT.
- **Restored approvals.** Approvals stays ticked across a same-default agent switch both for levels clicked by hand or
  set by a template and for levels restored from Clone or a recent setup. (Restart with holds its agent type, so no
  switch happens there.) This changes R-VB8K5.
- **The red banner.** Any template that resets permissions to a riskier agent default shows the red warning banner with
  **Undo**, with or without an agent switch. This changes R-2456G and R-5RZZ4.
- **Spec updates.** The maintainer authorized every spec update that follows from this plan, so all "Must change" edits
  are covered.
- **Process.** No-workhorse mode, an Opus reviewer at high effort for each PR, no highlight in the release notes, and no
  dependency on another plan.

### 3. Binding repository constraints

- The rules under "Must honor" below. The ones most likely to catch this work: R-8RFZD (what an agent switch does to the
  launch permission stays as it is), R-48XTJ (no branching on individual harnesses in shared code; also `AGENTS.md`,
  "Code rules"), R-QXVGM (launcher refusals and warnings are yellow, permission danger is red), R-6PA0Z (never call a
  shell an agent), R-RCSSY (each tab keeps its draft) and R-Q5V18 (what the conversation field accepts).
- `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Frozen material", "TODO.md and FLAKES.md" and "Tests and
  validation", with the files that last section names. Follow them as they stand when you run.
- `plans/AGENTS.md`, "Editing rules": the PRs never touch `plans/`, `website/src/content/docs/` or
  `scripts/docs-shots/`. No public custom-agent contract changes here, so the `custom-agent-contract.md` exception does
  not apply.

### 4. The planner's implementation choices

Everything under "Implementation outline" and in the PR descriptions that the first three sources do not demand is the
planner's proposal, with its reason beside it. You may replace one with something simpler that still meets the criteria
and the rules; log that as a DECISION. A substantial departure goes through "Scope reassessment" first.

## Implementation outline

No new subsystem and no new persisted state. Each fix extends the mechanism that already does the job. The expected size
is a few hundred lines besides tests, mostly in PR 3. `launcher/` and `templates/` are under
`crates/gui/farhelm-gui/src/`.

### Hidden characters

`Input::spelling` in `launcher/view/shown_text.rs` decides per field how a value is shown and how an edit is read back.
It returns `Spelling::Raw` only for New's name and for the conversation field. Both become
`Spelling::Editable { multiline: false }`, which reuses the existing pipeline and `components::spelling` with no new
helper. In `launcher/view.rs`, `Launcher::new` and `sync_fields` fill the conversation field from the draft directly, so
route both through `Input::Conversation.present(...)`. `Spelling::Raw`, `as_typed` and `Input::shown_through_text_rules`
(with its one guard in `view.rs`) then have no use and go away. `draft.conversation` keeps raw text, so
`draft.conversation_error()` keeps refusing what R-Q5V18 refuses.

### Approvals across an agent switch

`LaunchDraft::reconcile` in `launcher/draft.rs` clears `permissions_chosen` whenever the held permission equals the old
agent's default, even when the new agent has the same safe default. It also compares the stored value, and a template's
reset stores none while the form shows the agent's default. Judge the level the form shows instead, and widen only this
condition:

```rust
let held = self.agent.permissions;
// A template's reset holds no level of its own; the form then shows the agent's default.
let shown = held.or(previous.and_then(LaunchHarness::omitted_permission));
self.agent.permissions_chosen &= after.permissions == shown
    && previous.is_none_or(|agent| {
        shown.is_some()
            && (shown != agent.omitted_permission()
                || danger(shown) < danger(Some(LaunchPermission::Yolo)))
    });
```

Do not use `request_permission(held)` for `shown`: search can put Guarded on an old Cursor (R-6HS4Y), which that
function reads as YOLO, and a tick that is kept today would be lost. A passive default stays unticked because the mark
is only ever narrowed.

`danger` is the file's existing helper, so no permission tier is listed twice and no harness is named.
`permissions_chosen` stays one `bool`: since restored levels keep the tick too, nothing needs to tell a restored choice
from a clicked one. `reconcile_harness_selection` in `farhelm-proto` stays untouched, because it decides what launches
(R-8RFZD), while this mark only decides what Save as template ticks.

### A folder from another machine

Reuse `LaunchDraft::folder_moved`; do not write a second identity comparison. Add one helper,
`folder_installation_mismatched(&self, hosts)`, as
`self.checkout.is_none() && !self.holds(Field::Destination) && self.folder_moved(hosts)`. Two small corrections make it
exact:

- `choose_host` clears `folder_install` in two more cases: when the user switches to another host and the untouched
  folder is seeded again, and when the user picks the same host again while the folder default is pending. Today it
  clears it only for a touched folder. Without the first, a fresh hand pick would look like a mismatch. Without the
  second, choosing the host again would not end the refusal, as R-EJQPF promises, for as long as the new machine's
  history does not arrive. A settled untouched default keeps its installation when the same host is picked again, so a
  later retarget still decides it again (`a_default_from_a_retargeted_installation_is_decided_again`).
- `redecide_moved_default` keeps `folder_install` instead of clearing it, until `settle_folder_default` replaces the
  folder and its installation together. Today the old machine's folder stays in the form unbound while the new machine's
  history loads. The function still fires once per retarget, because `default_moved` needs a default that is not
  pending.

Asking `folder_default_waiting()` instead was considered and rejected: an ordinary hand switch also waits for history
and would be refused by mistake.

`Candidate::from_draft` in `templates/save.rs` records `folder_host_mismatch` when the panel opens, only when the
candidate offers both a host and a folder destination. That leaves out a deleted or unidentified host, which is already
omitted with its own explanation. The panel never re-reads live hosts or the draft while open, so it is already
anchored; a test pins that.

`SavePanel` in `templates/save_panel.rs` then does three things:

- `refusal` refuses while the candidate has the mismatch and the template about to be saved has both a host and a folder
  destination. It uses the existing `save-template-error` alert.
- `render` shows a line in `palette.warn` while the mismatch exists and both boxes are ticked, so the user sees the
  constraint before pressing Save. Do not use the muted `small_line` (R-QXVGM).
- `toggle` clears the panel's `error`. Without that, the refusal would stay on screen after the user unticked Host as it
  asked, and the planned R-E3M68 text would be false.

The panel is a snapshot, so choosing the host again in the form above does not change an open panel. The wording must
not promise that it does. For example: "This folder came from a different machine or Farhelm setup than the one this
host now connects to. Untick Host or Destination, or cancel, choose the host or folder again, and reopen Save as
template."

### The banner

`Escalation` in `launcher/draft.rs` guesses its reason from what the final agent supports. Give it an explicit
`EscalationReason`, with `escalation_since` defaulting to `Unsupported` and `templates::apply::apply` setting the
others:

| Reason             | Message                                                                                                 |
| ------------------ | ------------------------------------------------------------------------------------------------------- |
| `Unsupported`      | `Permissions changed: {before} → {after} - {harness} doesn't support {before}.`                         |
| `TemplateSequence` | `Permissions changed: {before} → {after} - an earlier template switched agents or changed permissions.` |
| `TemplateReset`    | `Permissions changed: {before} → {after} - a template reset permissions to {harness}'s default.`        |

`apply` today treats any `permissions` field as a direct choice, so an explicit reset (`Some(None)`) counts like a named
mode, and it judges nothing without an agent switch. Replace `last_switch` with an optional state holding the draft
snapshot, `was_reset` and `explicit_final`:

- A template that changes the agent type or registration takes a new snapshot. `Some(Some(_))` sets `explicit_final`,
  `Some(None)` sets `was_reset`, and an absent field sets neither.
- A template that keeps the agent: `Some(None)` takes a new snapshot with `was_reset` set and `explicit_final` cleared,
  whether or not anything came before it. `Some(Some(_))` sets `explicit_final` on an existing state. An absent field
  leaves the state alone.
- After the loop, unless `explicit_final`, call `escalation_since(&before)` on the snapshot. The reason is
  `TemplateReset` when `was_reset`, else `TemplateSequence` when the snapshot's agent offers the earlier permission,
  else `Unsupported`.
- A batch can start on the Command tab. The Agent tab keeps its permission meanwhile (R-RCSSY), so templates are
  compared with that kept permission. `escalation_since` returns nothing today when the draft before was on the Command
  tab; move that one check to the hand switch (`switch_agent`), which stays as it is
  (`a_switch_from_the_command_tab_raises_no_banner`, `a_model_row_from_the_command_tab_raises_no_banner`). Undo still
  restores the draft exactly as it was, its tab included.

Keep the snapshot rather than comparing the final draft: a later template that moves to the Command tab must not hide
the warning, which `a_later_edit_after_the_switch_keeps_the_switchs_banner` pins.

`Applied::switched_agent` keeps its meaning and must be tracked on its own. It is computed from `last_switch` today, and
deriving it from the new state would make a harmless reset take down a banner from an earlier action.

The banner's timer, motion, outline and Undo machinery in `launcher/view/escalation.rs` are reused as they are. Only
Undo's help changes: "Revert to your settings from before switching agents" is false for a reset. The two template
reasons need text that is true for one template and for several, such as "Revert to your settings from before the
templates were applied".

### The changed-settings notice

`replay` in `templates/apply.rs` overwrites the notice at every intermediate edit. That leaves a false "Permissions
switched to YOLO" under a template that names Approve, repeats the red banner's news, and loses the news of a model
cleared on the way out and back. Compute it once at the end of `apply` instead.

Do not write a second set of compatibility checks. Extract the pure step inside `LaunchDraft::reconcile`
(`reconcile_harness_selection` plus how an effort is treated while the model catalog is unread, including the
custom-effort case now in `replay`) into a private `reconciled_selection` in `draft.rs`. Run it once as a dry run from
the form before to the final agent; call its result `direct`.

Keep `reconciliation_notice` for a hand switch and add `template_batch_notice` beside it, sharing the sentence helpers.
Two entry points, because the contracts differ: a hand switch keeps its permission sentence beside the red banner, while
a template batch drops it, ignores fields a template cleared on purpose, and has round trips to explain.

`apply` tracks five facts for it:

- `touched_agent_controls`: some template edited the Agent tab's agent, custom agent, model, effort, permissions or
  flags. The wrapper prefix, the initial prompt, switching to the Command tab and Command-tab fields do not count.
- `explicitly_cleared_model` and `explicitly_cleared_effort`: the last Agent-tab template that touched that field
  cleared it.
- `explicit_or_reset_permission`: a template set or reset permissions at or after the last agent switch.
- `switched_through_shell`: an intermediate template switched to a shell.

When `touched_agent_controls` is false, `Applied::notice` is `None` and an existing notice stays. Otherwise it is
`Some(...)` for the form before against the final Agent draft, also when the batch ends on the Command tab, where the
notice waits with the Agent draft as it does after a hand tab switch. `Some(None)` clears a stale notice when nothing
was lost. The sentences:

- **Final agent is a shell:** the existing "Cleared agent choices. ..." sentence, under the same condition as a hand
  switch: the form before held a model, an effort or an explicit permission.
- **Model lost** (held before, gone after, not explicitly cleared): the existing "this agent doesn't support it" wording
  when `direct` has no model either or the final custom agent is another registration; otherwise "Cleared model because
  an earlier template switched agents."
- **Effort lost** (same conditions): the same two wordings, and between them, when the final model does not offer that
  effort, the existing model-effort wording (`EFFORT_CLEARED`, or the custom-model variant). One sentence covers model
  and effort when the reason is the same.
- **Permission changed:** nothing when the banner is raised, when `explicit_or_reset_permission` is set, or when the
  form before held only a passive permission (`!permissions_explicit`, as for a hand switch). Otherwise the existing
  "previous mode isn't available" sentence when the final agent does not offer the earlier level; else, when the result
  differs from `direct`, "Permissions switched to <level> (this agent's default) because an earlier template switched
  agents."; else nothing.

When a shell caused the loss on the way, the round-trip wording must not call it an agent (R-6PA0Z): "an earlier
template changed the selection" works for both. The per-step notice writes and the `cleared_custom_effort` workaround in
`replay` then go away.

### Numbered names

Two causes, both in the launcher. `PreviewKey` in `launcher/view/checkout.rs` leaves out whether the name is numbered,
so moving from exact `docs` to base `docs` looks like no change and the cached "taken" answer stays. Add
`numbered: bool` from `self.draft.numbered_base().is_some()`. `PreviewKey::renamed_from` then needs equal `numbered` on
both sides without any change to it, so a quick launch waiting out of sight still advances. And `LaunchDraft::edit_name`
keeps an old number when the text is the same. Its reset condition becomes:

```rust
!self.name.is_touched()
    || self.name_kind != Some(TemplateNameKind::Base)
    || *self.name.value() != text
```

It has to be read before `edit_name` clears `name_kind`, as the code is ordered now.

### No mockup

No item adds a component or layout, so there is none. The Save as template warning is one more line above the existing
alert. No GUI golden scene is expected to change. If one does, inspect it and update it per `plans/AGENTS.md`, "Trivial
fixes go in the work, not the report".

## The PR stack

Four draft PRs, bottom to top. Each carries its spec edits (numbered as under "Must change"), its tests, and its
changelog fragment work in `releasing/changelog.d/launcher-and-template-form-polish.md`: PR 1 adds the file and the
others extend it, per `AGENTS.md`, "Changelog fragments". Tests keep or gain the docstrings the surrounding tests have,
and comments that the change makes false are corrected in the same PR.

### PR 1: `plan/launcher-and-template-form-polish/01-spell-out-new-session-name`

Title: `fix(gui): spell out hidden characters in session name and ID`

Delivers criterion 1 as outlined under "Hidden characters", with spec change 1. Rewrite the module docs of
`launcher/view/shown_text.rs`, whose "Raw" bullet stops being true.

Tests (`launcher/view_tests.rs`, `launcher/entry_tests.rs`):

- New's name field spells out a pasted hidden character and one set by a template. Unedited, the raw name launches; an
  edit beside a spelling round-trips.
- The conversation field spells out a pasted hidden character in New, Clone, Replace with and Restart with, shows the
  existing ASCII refusal, and recovers once the spelling is deleted.
- Typing the literal `<U+200B>` in the conversation field becomes the character and is refused, and nothing is sent.

### PR 2: `plan/launcher-and-template-form-polish/02-save-as-template-guards`

Title: `fix(gui): keep approvals and refuse moved folders in templates`

Delivers criteria 2 and 3 as outlined under "Approvals across an agent switch" and "A folder from another machine", with
spec changes 2, 5, 6, 7, 8 and 9. Update the doc comments of `permissions_chosen`, `folder_install`, `choose_host` and
`redecide_moved_default` where they describe the old behavior, and the docstring of
`an_agent_switch_keeps_the_check_only_with_the_permission`, which says that a default is cleared even when the level
stays the same.

`toggle` clearing the error fixes half of `review_feedback_queue/save-as-template-refusal-outlives-fix.md` (the refusal
that outlives unticking a field; the one that outlives editing the name remains). Narrow that file and its `INDEX.md`
line to the remainder in this PR, per `review_feedback_queue/AGENTS.md`. If clearing it on a name edit too turns out to
be just as small and safe, do that and remove the item instead.
`review_feedback_queue/save-as-template-ignores-later-edits.md` stays as it is: the panel remains a snapshot by the
TODO's own demand.

Tests (`templates/save_tests.rs`, `launcher/draft_tests.rs`, `launcher/folder_default_tests.rs`):

- Codex with Guarded clicked, then Claude: ticked, also when New opened on a remembered YOLO. A Clone and a recent setup
  restored on Guarded keep the tick across the same switch. A passive default stays unticked. Codex on Guarded, then
  Goose on YOLO: cleared. A built-in YOLO default between Goose and Pi: cleared. Claude on an explicit YOLO, then Codex:
  still ticked. Codex reset to its default by a template, then Claude: still ticked; the same reset, then Goose:
  cleared. Goose reset the same way, then Pi: cleared. Extend `an_agent_switch_keeps_the_check_only_with_the_permission`
  where it fits.
- A folder from history, and one from a template that names its host, are refused together with a retargeted host. So is
  New's untouched default after `redecide_moved_default`, while the new history is pending.
- Switching hosts by hand with an untouched folder is no mismatch, and an omitted host shows no mismatch line.
- The line uses warning ink. Unticking Host or Destination removes the line and any refusal, and the rest saves.
  Choosing the host or a folder again and reopening the panel clears the mismatch. So does picking the same host again
  while New's untouched default is still pending after a retarget.
- A panel already open keeps its captured host identity and folder when the host is retargeted under it.

### PR 3: `plan/launcher-and-template-form-polish/03-template-escalation-and-net-notice`

Title: `fix(gui): warn on template approval resets and report net changes`

Delivers criteria 4 and 5 as outlined under "The banner" and "The changed-settings notice", with spec changes 3, 4, 10,
11 and 12. These two belong together: the notice has to know whether the banner was raised, and both rewrite the same
loop in `apply`. Replace the rule prose restated in the doc comments of `apply` and of `launcher/view/escalation.rs`
with rule IDs and the local mechanism, and correct the docs of `Applied::notice`, which describes the last agent edit's
notice, and of `escalation_since`, which says callers ask only after an agent change and describes the Command-tab check
that moves to the hand switch.

The net notice also fixes `review_feedback_queue/template-model-step-hides-cleared-effort.md`, where a template's model
step hides the message about a cleared effort. Remove that item and its `INDEX.md` entry in this PR, per
`review_feedback_queue/AGENTS.md`. `review_feedback_queue/stacked-template-drops-choice-unsaid.md` (launches that never
show the form) and `review_feedback_queue/command-tab-switch-raises-yolo-unwarned.md` (switches by hand) stay.

Tests for the banner (`templates/apply_tests.rs`, `launcher/escalation_tests.rs`), on Goose with Approve unless said
otherwise:

- One reset template raises the banner with the reset reason, and Undo restores Approve. So do Codex, Goose, reset;
  Codex with YOLO, then a reset; and Codex, Goose with Approve, reset.
- An explicit YOLO or Approve in the last template raises none, and neither does a reset to a level that is equal or
  safer.
- Restart with on Approve plus a reset raises it. A reset on a retired agent follows the same rule: Guarded picked in
  search over an old Cursor raises it, and one that already shows its own default raises none.
- Goose on Approve with the Command tab open, then a template with the agent launch kind and a reset: the banner appears
  with the reset reason, and Undo restores Approve and the Command tab. The existing tests for hand switches from the
  Command tab keep passing.
- Pi then Command from Codex, and a reset then Command, keep the banner and its Undo.
- A reset that raises nothing leaves `switched_agent` false. Undo's help is true for each reason.

Tests for the notice:

- Codex on Guarded, then Goose with Approve in one template: no YOLO sentence.
- Goose on Approve, then Codex and Goose: no permission sentence beside the banner. With a third template naming
  Approve: no notice at all.
- Codex with a model and effort, then Claude and Codex: both reported, with the earlier template as the reason. Through
  Bash instead: the wording calls no shell an agent.
- Codex on YOLO, then Goose and Codex: Guarded reported, with the earlier template as the reason.
- Templates that set only a folder, only a name, only a wrapper prefix or only the Command tab leave an existing notice
  alone. Pi then Command computes the notice for the Agent draft.
- A chosen effort that the new agent lacks, then one template with that agent and one of its models: the cleared effort
  is reported.
- `template_switch_to_builtin_reconciles_the_custom_effort` keeps passing.

### PR 4: `plan/launcher-and-template-form-polish/04-auto-number-matching-template-base`

Title: `fix(gui): number a template name that matches the typed one`

Delivers criterion 6 as outlined under "Numbered names", with spec change 13.

Tests (`launcher/checkout_tests.rs`, `templates/apply_tests.rs`):

- Typed `docs` that is taken, then base `docs`: a new preview, then `docs-2` with the template pill and "(docs is
  taken)". The same from fixed `docs`.
- Base `docs` at `docs-2`, then base `docs` again: stays at `docs-2`.
- Base `docs` at `docs-2`, then `docs` typed or set as fixed, then base `docs`: starts over from `docs`.
- A quick launch waiting out of sight on a taken base name still advances.

As the last code PR it removes all six entries quoted above from `TODO.md` and settles the changelog fragment. Leave
every other entry that came from the same two earlier plans.

## PR and stack discipline

- Build the linear stack with the `jjstack` skill, one commit, bookmark and PR per step, named as above. Every PR is a
  draft. Never mark one ready and never merge; the landing monitor does both.
- The base is `main@origin` as step 6 of `plans/.agents/executing.md`, "Executing one plan", sets it up, or this plan's
  own open PRs on a resume, never another plan's PRs. After that, stay on that base: never rebase onto `main@origin`
  between PRs or before delivery. If `main` moves in a way that matters, note it for the report. Another plan has
  recently been editing `launcher/view.rs` for focus return and deleted custom agents. That overlap is textual and is
  for the landing rebase.
- Code added in one PR and deleted in a later one means the stack is shaped wrong. Restructure the owning PR instead of
  correcting on top, also for PRs an earlier session of this plan built.
- Before every push, follow step 9 of the same section: the spec-review screen, `queue status` with your claim id still
  on the line, then the records, then the bookmark.
- Never edit `plans/`. The plan's state moves only through the queue script.
- Never edit pages under `website/src/content/docs/` or `scripts/docs-shots/`. A brief pointer note in
  `website/docs-notes.d/` is optional, only for something a docs writer would miss from the diff and `CONTRACT/`; none
  is expected.
- Choose validation by `AGENTS.md`, "Tests and validation", and the files it names, commit messages and PR titles by
  "Conventional Commits", and fragments by "Changelog fragments". The maintainer's settings for this slot decide where
  slow builds and tests run (`plans/.agents/outside-files.md`, "The maintainer's settings").

## Review gate for every PR

Before finishing any PR, have its changes reviewed by one fresh-context agent running `opus` at `high` effort. This is
an explicit demand for that model and effort, not a unit to route or downgrade. Launch it natively, or through
`scode-harness-shellout`, whose harness files own the launch mechanics. "Fresh context" means that it starts with none
of this session's conversation. It runs no skill and has nothing else to go on, so the prompt carries this charter in
full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

The prompt also names the root of the checkout, which you fill in at run time, the commit range as git commit ids, this
plan file with its acceptance criteria and any `## Decisions`, and the findings file in your scratch directory. Every PR
here changes tests, so include the full text of `.agents/test-authoring.md` verbatim, as `AGENTS.md`, "Tests and
validation", requires.

Address what it finds before moving on. A finding is not authorization to widen scope. On a PR that also needs the
spec-compliance review, finish this gate and resolve its findings first, so that code fixes do not invalidate a
completed spec review.

## Scope reassessment

Before implementing a substantial departure from the implementation outline, get a fresh-context review of it at your
own model and effort. A new parser, registry, recovery protocol or compatibility layer can signal such a departure, and
so can a new mechanism that does the job of an existing one, or a generalization the outline did not plan. These are
examples, not a blacklist. Here, a second copy of the agent compatibility checks or a new persisted field would qualify.
So does a component that keeps needing corrective reviews: reassess whether it is needed before another repair round.
Reuse a review or checkpoint that already answers the question rather than scheduling extra ones, and do not review
every helper.

Supply the TODO entries and decisions above, the outline, the current diff, and the proposed departure: what changed,
why it is necessary, and which simpler alternative was ruled out. Name a private findings file in the prompt and give it
this charter in full:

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

A close reuse-versus-duplication call that planning did not foresee is yours when every option stays within the agreed
scope: decide it after the reassessment and log it as a DECISION. Anything that widens the scope, weakens a guarantee or
drops required behavior follows the next section. A need found by a delegate mid-unit is left unimplemented and reported
back, with checks and incomplete work stated honestly.

## Unattended: decide, or block

Nobody watches this session. Never ask the maintainer anything in conversation: no question tool, no approval or
plan-mode prompt you could avoid, no optional question, no "want me to also ...?", no menu of next steps, and no turn
that ends waiting for a confirmation. A question asked there is one nobody answers. This holds whatever a loaded skill
or the harness's defaults suggest. Every fork goes one of two ways:

- **It is yours to decide.** Routine implementation forks within the agreed scope: take the option that best fits this
  plan, its Decisions and the specs, log it as a DECISION with the alternatives, and carry on. Removing machinery the
  planner invented is fine while the requested behavior and the rules still hold.
- **It is a block.** A material scope expansion, a weakened guarantee, required behavior left out, or a rule change that
  needs the maintainer and is neither listed below nor approved in `## Decisions`. A review finding or a log entry never
  authorizes one. Finish and push the independent work that is consistent, then block per `plans/.agents/executing.md`,
  "Executing one plan", step 10. Do not claim completion.

Things the maintainer should know and possible follow-ups go into the report as statements. They are never a reason to
stop, ask or block. Small, obvious fixes go into the owning PR instead (`plans/AGENTS.md`, "Trivial fixes go in the
work, not the report").

If a later decision reduces the scope, rewrite the active obligations and remove the excluded code and checks rather
than keeping them as hidden completion requirements.

## Done criterion

The goal is done when every PR above exists as an open draft and has passed its review gate, together they meet the
acceptance criteria, and the latest `## Decisions` entry, if there is one, is satisfied. Merging is not part of it.
Delivering the report is the executor's closing step (`plans/.agents/executing.md`, "Executing one plan", step 11), not
part of the goal.

## Spec compliance

The drafted plan went through the spec-compliance review before the maintainer's questions. The maintainer picked the
recommended answer each time, so the lists below carry the reviewed wording for those choices.

At execution, run the review as `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, say: on each PR that
edits a spec file (all four do) after its ordinary review gate, and on the whole stack before delivery. Whether and how
a pass is repeated is decided only by `.agents/spec-compliance-review.md`, "Repeating a review". Verified local text and
spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime checks. A rule change
this section does not list, if it needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the
maintainer"), is a block; any other unlisted edit the work turns out to need is made in the owning PR.

### Must honor

- R-07RYQ (`CONTRACT/security.md`): host text outside raw terminals stays escaped, accessible names and hover help
  included, with the one exception for the emoji selector inside a real emoji. Host values go through `HostText` and
  `HostSentence`.
- R-3K9DF, R-7KPFS, R-BHA03, R-V21EK, R-N9C6S, R-95RYK (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): the draft
  holds raw text, unedited values are sent byte for byte, complete spellings are read back on edit in every field
  R-YQCPT names, escaped spellings are never saved, and raw host text is never joined into app prose.
- R-NJES0, R-R7J8W, R-R29H5 (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Undo keeps its label, accurate help
  and role, and the banner keeps its slide, the outline its fade, and both their reduced-motion behavior.
- R-Q5V18, R-8P0EV, R-EKYNT, R-TGTSF, R-ZHT0B, R-QD59H, R-2H1PS, R-ANCKG (`CONTRACT/session-creation.md`) and R-GJ2XP
  (`crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md`): the conversation selector is used once, never saved,
  validated on the raw text by the shared `validate_launch_conversation`, and passed literally. When it clears, its
  labels, its session-file paths and where it is refused stay as they are.
- R-6PA0Z, R-68T8R, R-MB1V6, R-EGXWB, R-C4JRZ, R-EZ7S8, R-Q8HQG (`CONTRACT/session-creation.md`): shells are named and
  never called agents, they stay out of escalation, titles stay optional and refuse control characters, and Save as
  template refusals stay apart from refused-launch alerts.
- R-48XTJ (`INTERNALS.md`): shared code never branches on individual harnesses or providers; use the capability methods
  of `LaunchPermission` and `LaunchHarness`.
- R-8RFZD, R-53A55, R-BFYED, R-P2C21, R-RMC2Y, R-QGM1Z, R-6PJ1J, R-65SFS, R-98DHP, R-KQFHG, R-MHZA5
  (`CONTRACT/launch-agent-options.md`) and R-4W7XQ, R-MH24P, R-05AM3, R-MWNX1, R-53JY9, R-AZKKN, R-TZYXB, R-XTVNJ,
  R-2NW45, R-JY8JV, R-Q9RWS, R-M72RW, R-5EZHH (`crates/farhelm-proto/src/launch/CONTRACT.md`): `omitted_permission`,
  `reconcile_harness_selection`, `apply_template`, Custom flag clearing, permission memory, remembered prefixes, model
  picks that switch agents and borrowed-catalog compatibility stay as they are, and a built-in YOLO default never
  crosses agents.
- R-YX48Z, R-0S4WZ, R-DA72H, R-FB2G4, R-QNDMB, R-RHA5A (`CONTRACT/launcher-flow.md`), R-505C2
  (`CONTRACT/hosts-connection.md`) and R-AQDRR, R-CK99T, R-28N2Z
  (`crates/gui/farhelm-gui/src/launcher/recents/CONTRACT.md`): Clone's own, browsed, typed and hostless template folders
  stay unbound, a new environment's folder is never offered for saving, Launch's own refusal is untouched, and only the
  user's selections feed remembered defaults and recents.
- R-MRGZF, R-XHRZ4, R-N5PTQ, R-VBXRE, R-GGHZ4, R-DSP39, R-RP52A, R-YT3JS, R-94924, R-4VP47, R-DAS1X, R-ATHWC, R-FFS9P,
  R-MHSFN, R-CM2KA (`CONTRACT/templates.md`) and R-TQZ9Q, R-E1FN4, R-4X5BZ, R-MDN9D, R-XQDY3
  (`crates/farhelm-helm/src/launches/CONTRACT.md`): where Save as template is offered, saving the unnumbered base,
  leaving out an unidentified host, matching hosts by installation, and template order, stacking, resets, atomicity and
  save validation stay as they are.
- R-2FHV4, R-QHP63, R-3AJV4, R-7WKAX, R-GMNHA, R-97RXT, R-YVWZJ, R-PDMY7, R-XAFRE, R-42FHY, R-W6DDZ, R-6F4CH, R-KBF6F,
  R-RQJD1, R-V4HG8, R-E5V41, R-K1GXQ (`CONTRACT/checkouts.md`) and R-JKVMN, R-RH01T
  (`crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md`): typed and fixed names get no suffix, previews change
  nothing, a hidden quick launch still advances its base name, Clone's naming defaults stay, and a managed checkout gets
  no folder-installation refusal.
- R-2YBBH, R-JCMPE, R-8885F, R-THAT6 (`CONTRACT/sessions-lifecycle.md`): what Restart with and Replace with hold stays
  held.
- R-QXVGM, R-RCSSY, R-ZHZ9W, R-169ME, R-A646P, R-E3V4R, R-1BKS4 (`CONTRACT/launcher-composer.md`), R-R6TZG, R-AMCX3
  (`CONTRACT/keyboard-focus.md`), R-4J7VJ, R-01W00 (`CONTRACT/desktop-chrome-and-ui.md`) and R-0GZCQ, R-KJ5VF
  (`CONTRACT/global.md`): refusals and warnings are yellow and permission danger is red, each tab keeps its draft,
  folded pills stay escaped, labels, alerts and focus order stay accessible, and a refusal keeps the dialog open.
- R-XH3G1, R-JDHR5, R-GTHSB (`crates/gui/farhelm-gui/src/launcher/INTERNALS.md`): Launch still waits for an untouched
  folder's default, a permission Undo restores that waiting default with the draft, and a recent folder suggestion stays
  bound to the installation that offered it, although `redecide_moved_default` and `choose_host` treat `folder_install`
  differently.
- R-T7TEN, R-6F4V1, R-3MP7K (`crates/gui/farhelm-gui/src/launcher/INTERNALS.md`), R-VBMRS, R-VWK8B, R-188T6, R-V6FWR,
  R-HQQK0 (`crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md`) and R-P14BV, R-01R5P, R-XWHTV, R-B589R, R-DRAAD,
  R-QYKWR, R-QR5S8, R-X712X, R-XENXN, R-REJTJ, R-XEKMZ, R-TD05W, R-TZDNA
  (`crates/gui/farhelm-gui/src/templates/CONTRACT.md` and `INTERNALS.md`): Undo returns to before the whole batch, the
  banner's eight seconds pause on hover and focus, batches are all or nothing, held fields are dropped before folding,
  and the panel's holds and what follows a save stay as they are.
- R-SMCM7, R-F64VS, R-4DGJ9, R-STXSN (`INTERNALS.md`): a maintainer-confirmed rule changes only with confirmation, and
  its dependent specs and history follow in the same work.

### Must change

Each numbered edit is a step of the PR named beside it. "Confirmed" means the maintainer decided it at planning;
"routine" means it follows directly from the TODO text or a settled answer. Line wrapping is dprint's. Add the new tests
to each changed rule's `enforced_by`, in the form that file uses. History entries go beside the existing entries for the
same rules, in their format, with the date on which the planning PR that added this file merged, and name this plan as
the source.

1. **R-YQCPT**, `CONTRACT/session-creation.md`, summary. **PR 1.** Confirmed for the conversation selector, routine for
   New's name.
   - Current: "In the launcher's editable command fields, its Custom permission flags, its folder and an initial prompt
     the user has edited, in the session name of Clone and Replace with, and in a template editor text field the user
     has edited (R-FFS9P; not a custom agent's effort), a spelled-out invisible character such as `<U+200B>` stands for
     that character."
   - New: "In the launcher's editable command fields, its Custom permission flags, its folder, its session name, its
     conversation selector and an initial prompt the user has edited, and in a template editor text field the user has
     edited (R-FFS9P; not a custom agent's effort), a spelled-out invisible character such as `<U+200B>` stands for that
     character." The session name is the launcher's only: the sidebar's Rename sends what its field holds and does not
     change.
   - History: a confirmation in `spec-lore/HISTORY.md` (R-SMCM7) for both fields, with the accepted cost of typing the
     literal text.

2. **R-VB8K5**, `CONTRACT/templates.md`, detail. **PR 2.** Confirmed.
   - Current: "Permissions and a wrapper prefix are checked only after an explicit choice: the user changed or cleared
     them, or took them with a template, a recent setup, or an agent session opened through Clone or Restart with (a
     launch that recorded no permission its agent offers chooses none: a command launch, a session from before launch
     kinds, or an older agent session)". The text says nothing about an agent switch; only the test
     `an_agent_switch_keeps_the_check_only_with_the_permission` does.
   - New, added to the detail before its "Why:" line: "Switching to another agent keeps Permissions checked when a
     chosen non-default permission survives the switch or when an explicitly chosen or restored safe default (such as
     Guarded) matches the new agent's default and stays selected; passive defaults stay unchecked, a switch that changes
     the displayed level clears the check, and an agent's built-in YOLO default never carries across agents."
   - History: a confirmation in `spec-lore/HISTORY.md` that restored levels keep the check too.

3. **R-2456G**, `CONTRACT/launch-agent-options.md`, summary and detail. **PR 3.** Confirmed.
   - Current summary: "When an agent switch automatically makes the shown permission more dangerous, a red banner names
     both modes, with Undo and dismiss (timing and motion in detail)."
   - New summary: "When an agent switch or a template's reset to an agent's default makes the shown permission more
     dangerous, a red banner names both modes and why they changed, with Undo and dismiss (timing and motion in
     detail)."
   - Current detail: "When an agent switch automatically makes the shown permission more dangerous, a red banner slides
     down across the top of the launcher, naming both modes and explaining that the new agent does not support the
     previous mode. When templates applied together end on an agent that does support the previous mode, the first agent
     included, the banner says instead that an earlier template switched agents or changed permissions. Undo restores
     the draft before the switch, or before all the templates when several were applied together; dismiss closes the
     banner. The banner lasts about eight seconds, paused while hovered or focused, and is announced to screen readers.
     The permission control gets a thick red outline that fades after about two and a half seconds. Under reduced motion
     the banner does not slide, and the outline stays, without fading, for as long as the banner shows."
   - New detail: "When an agent switch automatically makes the shown permission more dangerous, or a template resets
     permissions to a more dangerous agent default (with or without an agent switch), a red banner slides down across
     the top of the launcher naming both modes and why they changed: that a template reset permissions to that agent's
     default when a default reset produced the final permission; else that an earlier template switched agents or
     changed permissions when templates applied together end on an agent that still supports the previous mode (the
     first agent included); else that the new agent does not support the previous mode. Undo restores the draft before
     the switch, or before applying the template or template batch; dismiss closes the banner. The banner lasts about
     eight seconds, paused while hovered or focused, and is announced to screen readers. The permission control gets a
     thick red outline that fades after about two and a half seconds. Under reduced motion the banner does not slide,
     and the outline stays, without fading, for as long as the banner shows."
   - History: one confirmation in `spec-lore/HISTORY.md` for this rule and R-5RZZ4.

4. **R-5RZZ4**, `CONTRACT/launch-agent-options.md`, summary and detail. **PR 3.** Confirmed.
   - Current summary: "Danger order is chat/approve, then smart approve/Guarded, then YOLO/custom; only a move to a
     later group triggers the banner, never a direct permission choice (first-agent and template-batch rules in
     detail)."
   - New summary: "Danger order is chat/approve, then smart approve/Guarded, then YOLO/custom; only a move to a later
     group triggers the banner, never a direct permission choice or a final mode a template names explicitly. A
     template's reset to default is not a direct choice and can trigger it even without an agent switch (first-agent and
     template-batch rules in detail)."
   - Current detail: "Chat and approve are safest, then smart approve and Guarded, then YOLO and custom flags. Only a
     move to a later group triggers the banner, and choosing a permission directly never does. When templates applied
     together switch agents, only a permission set by the template that makes the last switch, or by a later one, counts
     as chosen directly; one an earlier template set can raise the banner. Choosing the first agent triggers it only
     when a permission was explicitly chosen before that agent; a displayed default or a remembered permission alone
     does not."
   - New detail: "Chat and approve are safest, then smart approve and Guarded, then YOLO and custom flags. Only a move
     to a later group triggers the banner, and choosing a permission directly never does. During template application, a
     template that resets permissions to the agent's default (`permissions: null`) is not a direct choice and triggers
     the banner whenever the net move from before the template or batch to that default crosses to a later danger group,
     including for a single reset template without an agent switch; only a template that explicitly names the final
     permission mode (on the template that makes the last agent switch or a later template, with no subsequent default
     reset) suppresses the banner, while an explicit mode set by an earlier template before the last switch or a reset
     can still raise it. A template or batch applied while the Command tab is open is compared with the permission the
     Agent tab kept (R-RCSSY). Choosing the first agent triggers it only when a permission was explicitly chosen before
     that agent; a displayed default or a remembered permission alone does not."

5. **R-EJQPF**, `CONTRACT/launcher-flow.md`, summary and detail. **PR 2.** Routine.
   - Current summary: "A folder taken from a host's history, or set by a template that also names its host, stays bound
     to that installation; if the host row now names another installation, Launch refuses it with a fixed message until
     the host or folder is chosen again. A Clone's own folder and one picked with Browse or typed are bound to nothing
     (accepted, in detail)."
   - New summary: "A folder taken from a host's history, or set by a template that also names its host, stays bound to
     that installation; if the host row now names another installation, Launch refuses it with a fixed message until the
     host or folder is chosen again, and Save as template refuses to save the two together until one is unchecked, or
     the host or folder is chosen again and the panel reopened. A Clone's own folder and one picked with Browse or typed
     are bound to nothing (accepted, in detail)."
   - Current detail, the sentence that is replaced (the last one of the first paragraph; everything before it stays):
     "New's folder, while untouched, is instead decided again for the new installation."
   - New detail, in its place: "Save as template makes the same check when it opens, and refuses to save the replacement
     host and the old folder together until the user unchecks one of them, or chooses the host or a folder again and
     reopens it. While open, it keeps the host identity and folder it captured. New's folder, while untouched, is not
     refused at Launch but decided again for the new installation; until that is done, Save as template treats it like
     any other folder from the old one."

6. **R-THAAP** and **R-0ZDVS**, `CONTRACT/templates.md`. **PR 2.** Routine.
   - R-THAAP current summary: "Save as template refuses a taken name without overwriting; Enter in the name field saves
     without launching; success opens the template in the editor."
   - R-THAAP new summary: "Save as template refuses a taken name without overwriting and refuses saving a host and
     folder whose installation moved (R-EJQPF); Enter in the name field saves without launching; success opens the
     template in the editor."
   - R-THAAP current detail: "Escape returns to the launcher. Successful saving closes the launcher and opens the new
     template in the Templates editor; errors preserve the launcher draft."
   - R-THAAP new detail, added to it: "When it opens on a draft whose folder is bound to a previous installation of that
     host row (R-EJQPF), Save as template warns, and refuses to save while both Host and Destination are checked.
     Unchecking either ends that at once. Choosing the host or folder again ends it once the panel is reopened, since an
     open panel keeps the host identity and folder it captured."
   - R-0ZDVS current detail: "The omitted host comes with an explanation, and so does an environment omitted because no
     recipe is chosen."
   - R-0ZDVS new detail, added to it: "A folder bound to a different installation than the host row now names cannot be
     saved together with Host (R-EJQPF, R-THAAP)."

7. **R-E3M68**, `crates/gui/farhelm-gui/src/templates/CONTRACT.md`, summary and detail. **PR 2.** Routine.
   - Current summary: "The panel validates like the Templates editor and checks the name against the pushed templates
     collection before the last-write-wins PUT; a concurrent write after the check is not caught."
   - New summary: "The panel stays anchored to the host identity and folder captured when it opened, validates like the
     Templates editor, refuses saving a captured host/folder installation mismatch while both remain checked (R-EJQPF),
     and checks the name against the pushed templates collection before the last-write-wins PUT; a concurrent write
     after the check is not caught."
   - Current detail: "Beyond R-7TM3J: The inline panel removes unchecked fields through the editor's field identities,
     validates through the editor's compatibility rules and `check_template_shape`, and checks the name against the
     templates collection the helm pushes before the existing last-write-wins PUT. That collection is the fresh read,
     since the helm pushes every change, and one this window makes before its reply. This refuses ordinary collisions,
     not a concurrent write after the check; there is no new endpoint or version check."
   - New detail: "Beyond R-7TM3J: The inline panel freezes its candidate (including host installation identity, folder,
     and any installation mismatch from R-EJQPF) when it opens, so a host retarget while the panel is open neither
     rewrites nor re-checks it. On Save it removes unchecked fields through the editor's field identities, refuses
     saving a captured host/folder installation mismatch while both Host and a folder Destination remain checked
     (unticking either clears the refusal), validates through the editor's compatibility rules and
     `check_template_shape`, and checks the name against the templates collection the helm pushes before the existing
     last-write-wins PUT. That collection is the fresh read, since the helm pushes every change, and one this window
     makes before its reply. This refuses ordinary collisions, not a concurrent write after the check; there is no new
     endpoint or version check."

8. **R-PQZPJ**, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, summary and detail. **PR 2.** Routine.
   - Current summary: "Save as template reads the launcher through the same snapshot reader as template application,
     including raw relayed text, destination and name."
   - New summary: "Save as template reads the launcher through the same snapshot reader as template application,
     including raw relayed text, destination, name, and any host/folder installation mismatch at open time, keeping the
     captured candidate fixed while open."
   - Current detail: "The launcher's "Save as template" panel shares the snapshot reader used for template application
     (`snapshot` in `apply.rs`), including raw relayed text, destination and name."
   - New detail, added to it: "When opened, `Candidate::from_draft` also records whether an offered host and folder
     destination belong to different installations (R-EJQPF); while open, `SavePanel` never re-reads live hosts or draft
     state, staying anchored to what it captured."

9. **R-GESSP**, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, detail. **PR 2.** Routine, following R-VB8K5.
   - Current: "Beyond R-VB8K5: A pure mapping offers only the active tab's values and marks explicit choices separately
     from remembered defaults and Clone's inherited placement. The marks are the launcher draft's own, set by its
     hand-edit methods (which applying a template goes through too) and, for the permission and the wrapper prefix, by
     restoring a stored launch as R-VB8K5 says: the folder's and the name's touched marks (typing a folder and picking
     one both touch it), whether the host was picked by hand, whether the new environment was, and whether the
     permission and the wrapper prefix were chosen rather than remembered."
   - New, added to it: "On an agent switch in `LaunchDraft::reconcile`, the permission mark stays set when the kept
     permission is non-default or a safe default shared by the new agent, clears when the switch changes the displayed
     level, and never survives a built-in YOLO default (R-VB8K5)."

10. **R-4XYRN**, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, summary and detail. **PR 3.** Routine, following
    R-2456G and R-5RZZ4 (R-4DGJ9).
    - Current summary: "The permission-escalation banner is judged once per batch, comparing the draft after the batch's
      last agent switch with the draft before the batch, unless that template or a later one chose the permission
      itself."
    - New summary: "The permission-escalation banner is judged once per batch, comparing the draft after the batch's
      last agent switch or default-permission reset (`permissions: null`) with the draft before the batch, unless that
      template or a later one explicitly named the final permission mode."
    - Current detail: "The escalation banner is judged once per batch: the draft right after the batch's last agent
      switch against the draft from before the batch, and not when the template that made that switch, or a later one,
      chose the permission itself."
    - New detail: "The escalation banner is judged once per batch (R-2456G, R-5RZZ4): the Agent-tab draft right after
      the batch's last agent switch or explicit default-permission reset (`permissions: Some(None)`) is compared with
      the Agent-tab choices from before the batch, also when the batch started on the Command tab, and suppressed only
      when that template or a later one explicitly named a permission mode (`permissions: Some(Some(_))`). Later edits
      that switch to the Command tab keep the earlier Agent-tab snapshot."
    - History: a dated note citing R-4XYRN in `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md`.

11. **New rule**, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, under Application, right after R-4XYRN. **PR 3.**
    Routine. Mint its ID with `scripts/spec-for new-id`.
    - Current: no rule covers this.
    - New summary: "A template batch computes the launcher's changed-settings notice once, from the net difference
      between the Agent draft before the batch and after it; it omits the permission sentence when the red escalation
      banner already explains it, and leaves an existing notice alone when no template edited the agent type, custom
      agent, model, effort, permissions or permission flags."
    - New detail: "Intermediate edits during replay (R-P14BV) report nothing. Folder-only, name-only, prompt-only,
      wrapper-only and Command-tab templates leave the notice alone. A batch that edits one of the fields above replaces
      or clears it, also when the batch ends on the Command tab, where the notice waits with the Agent draft. What a
      template cleared or chose on purpose is not reported as lost, and neither is a permission nobody had chosen. A
      real net loss of model, effort or permission is explained for the final agent, without calling a shell an agent
      (R-6PA0Z)."

12. **R-TBNWK** and **R-T0FGA**, `crates/gui/farhelm-gui/src/launcher/INTERNALS.md`. **PR 3.** Routine, following
    R-2456G and R-5RZZ4 (R-4DGJ9). Only the quoted sentences change; the rest of both details stays.
    - R-TBNWK current summary: "Escalation checks run on completed agent-switch transactions (including cross-agent
      model/search picks and full template replays)."
    - R-TBNWK new summary: "Escalation checks run on completed agent-switch transactions and template batches that
      switch agents or reset permissions to an agent's default (including cross-agent model/search picks and full
      template replays)."
    - R-TBNWK current detail: "The permission set by the template that makes the switch is a deliberate choice, not an
      automatic fallback, so the comparison runs after that template's full replay, not after each inner edit."
    - R-TBNWK new detail: "An explicitly named permission mode set by the template that makes the switch or reset is a
      deliberate choice (whereas a `permissions: null` reset to default can itself trigger escalation), not an automatic
      fallback, so the comparison runs after that template's full replay, not after each inner edit."
    - R-T0FGA current detail: "A shell that a template batch passes through does not matter, since only the agents
      before the batch and after its last switch are compared (R-4XYRN)."
    - R-T0FGA new detail: "A shell that a template batch passes through does not matter, since only the agents before
      the batch and after its last switch or default-permission reset are compared (R-4XYRN)."

13. **R-M7QSN** (`CONTRACT/checkouts.md`, detail), **R-ZN25R** (`CONTRACT/launcher-composer.md`, summary) and
    **R-SAH4H** (`CONTRACT/templates.md`, detail). **PR 4.** Routine.
    - R-M7QSN current: "A lost-race base-name launch obtains a new preview and may advance to a later candidate. When a
      template changes the base name's text, the search starts over from the new base."
    - R-M7QSN new: "A lost-race base-name launch obtains a new preview and may advance to a later candidate. When a
      template changes the base name's text, or switches a typed exact name or a fixed template name to an auto-numbered
      base name even with unchanged text, the search starts over from the base and re-previews so an existing conflict
      advances to a free numbered candidate. Reapplying the same already-numbered base for the same host and repository
      keeps its current number."
    - R-ZN25R current: "Host, installation, destination, title, agent or observed configuration changes invalidate an
      undispatched checkout preview; late responses cannot restore it or steal focus."
    - R-ZN25R new: "Host, installation, destination, title, title auto-numbering state, agent or observed configuration
      changes invalidate an undispatched checkout preview; late responses cannot restore it or steal focus."
    - R-SAH4H current: "Managed-checkout previews additionally apply a template base name's numbering policy. A template
      that changes host, installation, destination, title or agent invalidates a pending checkout preview as the
      equivalent hand edit does."
    - R-SAH4H new: "Managed-checkout previews additionally apply a template base name's numbering policy. A template
      that changes host, installation, destination, title, title auto-numbering policy or agent invalidates a pending
      checkout preview as the equivalent hand edit does (R-ZN25R)."

### Planning checklist of concerns

The trigger rules of the root `INTERNALS.md`:

- Supervisor wire (R-3BX7G): no. Only launcher and template state in the desktop app changes.
- Terminal and agent host wire (R-6D400): no.
- Release site and web (R-RDJKN): no.
- Persisted state (R-ZM4W8): no. The stored template format, launch selections and the helm database are untouched, and
  no stored default changes meaning.
- Running sessions (R-QMPWJ): no.
- Installer and updater layout (R-C5698): no.

The path-independent concerns of `.agents/spec-compliance-review.md`, "Checks beyond the verdicts":

- Wire, protocol, persisted format or snapshot fixtures: no. The launcher golden scenes were checked and none is
  expected to show changed copy or layout.
- Restart survival, or a running session across an update: no.
- Installer, updater, Mac bundle or release site: no.
- Command line that agents are taught, or terminal output: no.
- Outbound connections, credentials, trust decisions or destructive actions: yes, for permissions and for which machine
  a folder belongs to. Contracts opened: `CONTRACT/security.md` (R-07RYQ), `CONTRACT/session-creation.md` (R-YQCPT,
  R-Q5V18, R-EKYNT), `CONTRACT/launch-agent-options.md` (R-2456G, R-5RZZ4, R-8RFZD, R-RMC2Y),
  `CONTRACT/launcher-flow.md` (R-EJQPF, R-YX48Z), `CONTRACT/templates.md` (R-VB8K5, R-0ZDVS, R-THAAP, R-N5PTQ) and
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` (R-3K9DF). The manifests already routed all of them. Every change
  adds a warning, a refusal or visibility, and none weakens a guard.
- A branch per harness or provider outside the maps in `AGENTS.md`, "Code rules": no. The work uses `danger`,
  `omitted_permission`, `offers_permission`, `offers_model`, `is_shell`, `request_permission`, `compatible_efforts` and
  `reconcile_harness_selection`.

## Release note

No release note needed.
