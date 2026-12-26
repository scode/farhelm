# Goal: Make template renames one atomic operation on the helm

This file is a goal for an unattended executing agent. It is run from the plan queue as the plan
`atomic-template-rename`, following `plans/.agents/executing.md`, "Executing one plan"; where this file and
`plans/AGENTS.md` or the files it names disagree about claiming, blocking, delivering or closing, those files win. A
`## Decisions` entry added to this file later wins over anything in the body that it contradicts.

This plan does not depend on any other plan.

## The checkout

The goal runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or jj
workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory). A checkout
counts as the project when any of its remotes points at `scode/farhelm`, over SSH or HTTPS, with or without `.git`.

Your first action is to confirm that. If the nearest checkout is not one of the project, stop before anything else,
write nothing (the working log included), do not try an enclosing checkout, and report that the goal has to be started
from a checkout of `scode/farhelm`.

This file calls the repository "the checkout the executing session runs in". Every project path in it is relative to
that checkout's root. Read the state of `main`, bookmarks and PRs when you start; nothing here records it.

## Resume protocol and working log

The working log is `log.md` in this plan's record, `plan/atomic-template-rename`. Once you hold the claim, find the
record's directory with `cargo xtask records path plan/atomic-template-rename`, and keep, read and push it per
`plans/.agents/outside-files.md`, "Files outside the repository". Never create a log beside the checkout.

Right after the checkout check and the claim, invoke the `agent-resumeable` skill with the absolute path of that
`log.md`, as resolved at run time. What that means here:

- If the log exists, read all of it and resume where the previous session stopped. Cross-check it against version
  control and the open `plan/atomic-template-rename/*` PRs first, and do the resume check in
  `plans/.agents/executing.md`, "Executing one plan", step 7. GitHub is authoritative for what was pushed.
- If the log does not exist and the plan has no open PRs, this is a fresh start.

## Execution mode

This is a no-workhorse run, by the maintainer's explicit choice.

- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If galaxy-brain is already
  active when this goal starts, this file is the maintainer's express instruction to stop it for this plan.
- Never send a unit of your own decomposition to a weaker model or a lower effort than your own.
- Sub-agents at your own model and effort are fine, and worth considering when they are likely to finish the work sooner
  at equal quality. That is your judgment. Agents that might conflict can run in separate worktrees or jj workspaces
  (placed per `AGENTS.md`, "Agent scratch space"), and you merge their results back. You own the stack and every PR.
- Give every delegate a bounded unit within the outline in this file. An unapproved new mechanism is outside its task: a
  delegate that finds it needs one leaves that part unimplemented and reports the dependency, with its checks and
  incomplete work stated honestly.
- When a model you need is not available as a native sub-agent, launch it through the `scode-harness-shellout` skill.

These sub-agents are required, are exempt from the restrictions on delegating in this section, and are never routed
through galaxy-brain (`plans/AGENTS.md`, "Sub-agents this file requires"):

- the resume check;
- the cold read of a Blocked question, and the cold read of the report;
- the spec-compliance review, one reviewer per shard when the routing is split;
- the final user-facing text review, which runs on the model `.agents/user-facing-text-review.md` fixes, never a
  substitute.

The per-PR review gate (see "Review gate") and the scope reassessment review (see "Scope reassessment") are also
required. The review gate runs at the model and effort it demands, and scope reassessment at your own.

## Resource watchdog

Start the watchdog right after the resume protocol and before the first delegation or slow build, and act on what it
reports for the rest of the run. This is mandatory: a full disk or an out-of-memory kill ends an unattended run with no
signal beyond a dead process. Always start your own, on a resume too.

**The script.** Use `scripts/watchdog`, the Deno script bundled with the `scode-build-goal` skill. Resolve it at run
time from the directory your harness loads that skill from, with symlinks resolved, and record the resolved path in the
working log. Do not write a watchdog of your own. Its module docs describe each subcommand's output.

**The status file.** It is `farhelm-plan-atomic-template-rename-watchdog.json` in the parent directory of the executing
checkout, derived the way the `scode-build-goal` skill's "Placing the files" section derives that directory. Never put
it in the record's directory (`plans/.agents/outside-files.md`, "Files outside the repository").

**What it watches.** Pass each of these to `sample` as its own `--path`, in absolute form resolved at run time: the root
of the checkout, the home directory, the system temporary directory, the directory holding the status file, your scratch
directory, and any worktree or build directory you later create on another filesystem (restart the sampler with it
added). The interval is 60 seconds. Keep the script's default alert levels: a filesystem under 5 GiB free (or under a
quarter of its size, for one smaller than 20 GiB), or under 10% free while also under 20 GiB; memory, any cgroup limit
included, under 10% available while also under 4 GiB. It reports a shortage once, again each time it loses another
quarter, and once when it recovers.

**Delivery in Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
Every line either prints is a notification; a quiet sample prints nothing. The observer reports `STALE` once the status
file is two sample intervals old, which catches a sampler that hangs without exiting. Whenever either is re-armed or
restarted, stop the other and arm both again, observer first, then run `check`. An expiry notice is routine; a monitor
exit is a monitoring failure.

**Delivery in Codex.** Load the `skillette` skill and use its `skillette-codex-wake-on-exit` entry for two separate
runs: first the observer, `watchdog observe --status <file> --exit-on-event`, then the sampler, with the same arguments
as in Claude Code. The observer goes first because it relays only events recorded after it started. Then run `check` and
keep working. The sampler never exits on purpose, so its run wakes you only if it dies. The observer exits with status
10, printing the event, on the first event recorded after it started or on a heartbeat going stale. On that callback,
acknowledge it and arm a fresh observer; after a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on
any alert in that run's `stdout.log`, and arm a new sampler; then run `check` and act. Stop your own runs only through
their handles. The wake-up arrives when the current turn ends, and only in an interactive session with a connected
client; a `codex exec` session uses the fallback.

**Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
file on a timer, do not lengthen the sampling interval to save turns, and do not count a process-exit notification as
delivering alerts from a sampler that is still running. Without `deno` there is no watchdog, which counts as a dead
monitor: launches pause until it is installed.

**Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status files
in your scratch directory with `--interval 5`, run the same way as the real ones. A sampler run with `--synthetic-alert`
delivers an `ALERT`. A sampler killed through the `pid` in its status file is reported as an exit. A sampler run with
`--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample intervals of the sample
it missed. Stop the throwaway runs afterwards.

**Acting on it.** Run `watchdog check --status <file>` before every new workload launch and at natural boundaries (a
delegate returning, a PR finished, a handoff).

- A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to act. Stop
  launching, remove gated worktrees and build caches this run owns, wait for or kill the delegate of yours most likely
  responsible, and resume launches only once `check` passes. Never touch another agent's files or processes
  (`AGENTS.md`, "Sharing the machine with other agents"). When nothing the run owns can free enough, log the shortage as
  a blocker and keep launches paused; a disk alert that cannot be cleared is handled as `plans/.agents/executing.md`,
  "Executing one plan", says under giving a claim back.
- A monitoring failure (a `STALE` or `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable
  source) pauses new launches until monitoring is restored and `check` passes. Restart a dead or hung sampler, after
  stopping a hung one through its handle or the `pid` in the status file, so that two never write the same status file.
  A sampler that dies again before writing a sample, or a source that stays unreadable after a restart, is logged as a
  blocker and not retried before the next natural boundary; launches stay paused.
- A `RECOVERED` or `FRESH` line needs nothing beyond that `check`.

**Lifecycle.** Record the monitor handles, the status and watched paths, and the delivery mechanism in the working log,
and carry the watchdog's running state in every handoff note. When the status file's heartbeat is still fresh at the
start of a session, an earlier session's monitors are still running: stop them through the logged handles where that
works, otherwise kill the `pid` the status file names, before starting your own. Ignore callbacks from runs this session
did not arm. A resumed session runs `check` before its first launch, because the sampler does not repeat an alert it
already delivered. Stop the monitors you own when the plan closes.

## The goal

Renaming a template in the Templates editor is today a sequence of separate writes: the editor saves the draft under the
new name, moves the quick-launch mark, moves the number key, and deletes the old name. A failure partway leaves both
templates, and the editor remembers the half-saved name so that pressing Save again can finish the job. Replace all of
that with one helm operation that does the whole rename in one transaction or changes nothing.

Acceptance criteria:

1. A rename from the Templates editor sends one request to the helm. In one database transaction the helm writes the
   draft under the new name, moves the old name's quick-launch mark and number key to the new name, and removes the old
   name.
2. When any part of the rename fails or is refused, no template and no shortcut has changed. That includes a new name
   another template already uses, an old name that no longer exists, an invalid name and an invalid template.
3. A refused rename shows the helm's words in the editor's status line and keeps the user's changes in the editor,
   unsaved and still against the old name, so they can correct them and press Save again. Nothing is retried
   automatically.
4. Closing the editor, losing the connection, or saving under a third name after a failed attempt can no longer strand a
   duplicate template. A client that disconnects mid-request never leaves a rename half done or unannounced.
5. A template whose stored name holds `/`, `\` or whitespace (only older or imported ones can) can still be renamed away
   to a valid name.
6. Keys stay one-to-one: a stale number key left under the new name is freed when the old name's key moves to it, and
   other templates' shortcuts are untouched.
7. The editor's multi-step rename code, its half-saved retry state and the error messages of the separate steps are
   gone.
8. Saving in place, Save as template, Duplicate, delete, delete Undo, and the agent template commands behave as before.
9. The specs, their history, the parity document, the changelog fragment and `TODO.md` agree with the new behavior in
   the PRs that change it.

Out of scope: a rename verb for `farhelm agent template`, any supervisor protocol or database schema change, a
concurrency check on ordinary template saves, layout or styling changes in the Templates dialog, and repairing
duplicates an earlier version left behind.

## Requirement sources

These are kept apart so that a reviewer can challenge the planner's reading of the request rather than only check
compliance with it.

### The covered TODO entry, verbatim

From `TODO.md`, `## Plan follow-ups`:

> - **Make template renames a single atomic operation on the helm.** Replace the client's multi-step template rename
>   sequence and half-saved retry state with one atomic helm rename that writes the new name, moves its quick-launch
>   mark and number shortcut, and removes the old name in one transaction — or leaves everything unchanged on failure
>   (refusing to overwrite another existing template) while keeping the editor's changes ready to retry. That prevents
>   stranded duplicates from third-name saves, closed editors, and dropped connections, and eliminates the incomplete
>   delete-step error. If the helm change has to wait, apply a one-sentence interim wording fix on the delete step
>   telling the user that the new name was saved, giving the removal error, and noting that pressing **Save** again in
>   the open editor retries finishing the rename (without claiming the old template is still present). From plan
>   `templates-apply-what-they-show`.

The interim wording fix does not apply, because this plan makes the helm change directly.

### Maintainer decisions

Settled during planning. Do not reverse them silently.

- The run is no-workhorse, as "Execution mode" says.
- Every PR is reviewed by `opus` at `high` effort, as "Review gate" says.
- No release note is needed. That means no highlight; it does not waive the changelog fragment.
- The maintainer authorized all spec updates that follow from this plan. That covers every edit on the `### Must change`
  list below. It does not cover an unlisted rule change that meets `.agents/spec-compliance-review.md`, "Rules that need
  the maintainer"; that is still a block.
- The maintainer accepted these behaviors as the planner proposed them:
  - If the old template was already deleted elsewhere before Save, the editor saves the draft as a new template under
    the new name, as it does today, instead of failing every time.
  - A rename still overwrites edits an agent made to the old template while the editor was open, matching the
    last-write-wins policy the maintainer confirmed on 2026-10-21.
  - A number key left over under the new name is freed when the old name's key moves to it, as today.
  - The rename gets its own address on the helm, separate from the per-template ones, so a template named `rename` keeps
    working.
  - The unreleased changelog entry saying that pressing Save again finishes a stopped rename is rewritten for the new
    behavior instead of adding a second entry.

### Binding repository constraints

- **Server-owned state changes (`R-S6GA7`, `R-CWTPV`, `R-448M9`, `R-PPPBX`):** `POST /api/template-rename` is an
  HTTP-only mutation on the authenticated `protected` router wrapped by `middleware::own_state_change` (`run_owned`). It
  relies on that boundary with no inner `tokio::spawn` of its own, and a client disconnect still never drops the commit
  or its `manager.events().bump()`. `store_template` and `remove_template` keep their detached tasks because agent-relay
  callers reach them without HTTP.
- **UI channel pushes before it replies (`R-6XCCZ`, `R-17MA0`, `R-GZH60`):** ordered commands run through the in-process
  HTTP router (`R-G39MG`), and after one `events().bump()` the channel pushes the updated `Collection::Templates` and
  `Collection::Preferences` before it sends the command's reply.
- **No encoded path separators on the UI channel (`R-B39R9`, `R-G1759`, `R-HQ281`):** historical names may hold `/`, `\`
  or whitespace, and renaming them away must not depend on a URL path segment that encodes a separator.
- **Validation and normalization (`R-G1759`, `R-Y9CTY`, `R-MDN9D`, `R-1EEKC`, `R-MHSFN`, `R-HBESS`, `R-E1FN4`,
  `R-5YPHQ`, `R-2ZF2Q`, `R-4X5BZ`):** new names refuse whitespace, `/` and `\`; `check_template_shape` runs before an
  explicit `name_kind: Base` is erased to `None`; the retired `workspace_trust` is stripped from storage and reply; JSON
  decoding refuses unknown fields.
- **Shortcut uniqueness (`R-W02KS`, `R-FG5PA`, `R-ERVXQ`, `R-NE523`):** at most one template holds the quick-launch
  mark, each number key maps to at most one template, and each template holds at most one key.
- **One wire definition (`R-5MTN3`):** request and reply types the helm and GUI share live in `farhelm-proto`, not in
  untyped JSON or duplicated structs.
- **SQLite durability (`R-ZVRRD`, `R-7D4YH`, `R-RVEBF`):** these are ordinary writes that revoke no trust, using WAL and
  `NORMAL` sync inside one `Immediate` transaction, with no schema change.
- **GUI serialization and errors (`R-ZMCGP`, `R-1RSBF`, `R-MFVYP`, `R-W310D`, `R-95N90`, `R-07RYQ`, `R-9VCZC`):** editor
  writes go one at a time; inputs are read-only and Save busy and focused while one is in flight; helm refusals render
  through `HostText` (`helm_said`); the draft stays editable after a refusal, with no automatic retry; Delete and
  departures wait for the rename to settle.
- **No agent command-line change:** `farhelm agent template` supports `create`, `edit` and `delete` only.
  `PROTOCOL_VERSION` and the agent command-line surface stay as they are.

### Planner choices

These are the planner's, accepted by the maintainer as defaults. Where the code shows one is unnecessary or wrong,
"Scope reassessment" and "Decisions and the unattended fallback" say what to do.

1. **Route: `POST /api/template-rename`.** Under `/api/templates/`, a fixed `rename` segment would shadow
   `/api/templates/{name}`, so `PUT` and `DELETE` of a template named `rename` would get 405. Both names travel in the
   JSON body, so a stored name holding `/` or `\` needs no query form. It matches the existing top-level verb routes in
   `crates/farhelm-helm/src/lib.rs`, such as `/api/checkout-trash/delete`.
2. **Request type:** `RenameTemplateRequest { from, to, fields }` with `deny_unknown_fields`, beside `LaunchTemplate`
   and `TemplateFields` in `crates/farhelm-proto/src/launcher.rs` (`R-5MTN3`).
3. **How shortcuts move:**
   - If `quick_launch_template` is `from`, set it to `to`, without re-checking eligibility (`R-4FH5Z`). Otherwise leave
     it alone.
   - If `from` holds a number key (the first in `1..=9, 0` order if a corrupt row holds several, matching
     `Bindings::key_of`), remove any stale key pointing at `to` and any extra keys of `from`, then point that key at
     `to`. If `from` holds no key, leave `template_shortcuts` alone.
   - If the `preferences` singleton row does not exist, treat the bindings as empty and succeed without inserting one.
4. **Missing source, taken target:** the helm requires `from` to exist (404 `NotFound`), `to` to be unused (409
   `Conflict`) and the two to differ (400 `InvalidRequest`), and changes nothing on any refusal. The editor keeps its
   existing `Some(old) if old != template.name && self.stored(cx).is_some()` guard. While `old` is in the pushed
   catalog, Save sends the rename. If `old` was already deleted elsewhere, Save falls through to
   `PUT /api/templates/{new}` once `name_refusal` shows `new` is free, so that a permanent 404 does not trap the user's
   edits. If `old` disappears mid-flight, the 404 is shown, the draft is kept, and a later Save can create `new` through
   that same fallback.
5. **Operation key:** the rename runs on `OpKey::template(&old)`. The dialog already blocks other writes while
   `editor.is_writing()` is true, and `Writing::Save { name }` carries the name to adopt on success. The editor stops
   using `OpKey::preferences()`.

## Implementation outline

The size is medium: two small PRs, one new transactional helm endpoint and a shared request type, with the GUI side
mostly deleting code. The main risk is moving the mark and the number key correctly inside the transaction. There is no
schema change and no supervisor protocol change.

Build on what exists instead of beside it:

- **`crates/farhelm-proto/src/launcher.rs`:** reuse `LaunchTemplate`, `TemplateFields`, `TemplateNameKind`,
  `check_new_template_name` and `check_template_shape`.
- **`crates/farhelm-helm/src/store.rs`:** reuse the `TransactionBehavior::Immediate` pattern and the `preferences`
  singleton handling of `put_launch_template_with_bindings_if`, `delete_launch_template` and `clear_template_bindings`.
  The new `rename_launch_template` and its helper `move_template_bindings` sit beside them. Keep the existing
  `put_launch_template*` and `delete_launch_template*` functions separate, because their preconditions and
  agent-approval semantics differ; folding the rename into them would blur two contracts.
- **`crates/farhelm-helm/src/templates.rs` and `crates/farhelm-helm/src/agent_requests.rs`:** one private helper
  normalizes and checks a template for both `store_template` and the rename, and `store_template` returns the normalized
  template so that its callers stop cloning and repeating that normalization. The rename is one HTTP handler, with no
  wrapper and no task of its own. The `PUT` and `DELETE` routes and their query forms stay as they are.
- **`crates/gui/farhelm-gui/src/templates/`:** the rename collapses into the existing single-step path
  (`Writing::Save { name }`, then `Ended::Saved` or `Ended::Stopped`), reusing `Editor::start`, `Editor::finish_save`,
  `helm_said`, `name_refusal` and `TemplatesDialog::write_settled`.

Planned paths, for `scripts/spec-for` and its `check`:

- `crates/farhelm-proto/src/launcher.rs`
- `crates/farhelm-helm/src/store.rs`
- `crates/farhelm-helm/src/templates.rs`
- `crates/farhelm-helm/src/agent_requests.rs`
- `crates/farhelm-helm/src/lib.rs`
- `crates/farhelm-helm/src/ui_channel_tests.rs`
- `crates/gui/farhelm-gui/src/templates/editor.rs`
- `crates/gui/farhelm-gui/src/templates/dialog.rs`
- `crates/gui/farhelm-gui/src/templates/shortcuts.rs`
- `crates/gui/farhelm-gui/src/templates/editor_tests.rs`
- `crates/gui/farhelm-gui/src/templates/leave_tests.rs`
- `CONTRACT/templates.md`
- `CONTRACT/templates-quick-launch.md`
- `CONTRACT/agent-cli-launch.md`
- `crates/farhelm-helm/INTERNALS.md`
- `crates/farhelm-helm/src/agent_requests/INTERNALS.md`
- `crates/farhelm-helm/src/launches/CONTRACT.md`
- `crates/gui/farhelm-gui/src/templates/CONTRACT.md`
- `spec-lore/HISTORY.md`
- `spec-lore/crates/farhelm-helm/src/launches/HISTORY.md`
- `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md`
- `docs/gpui/parity/templates-and-quick-launch.md`
- `releasing/changelog.d/template-rename-resumes.md`
- `TODO.md`

## The PR stack

### PR 1: `chore(helm): add atomic template rename endpoint`

Bookmark `plan/atomic-template-rename/01-rename-endpoint`. Nothing calls the endpoint until PR 2, so this PR changes
nothing for users. That is why its type is `chore` and it adds no changelog fragment (`AGENTS.md`, "Conventional
Commits" and "Changelog fragments").

1. **`crates/farhelm-proto/src/launcher.rs`**
   - Add `RenameTemplateRequest { pub from: String, pub to: String, pub fields: TemplateFields }`, deriving
     `Debug, Clone, PartialEq, Eq, Serialize, Deserialize` with `#[serde(deny_unknown_fields)]`.
   - Add a unit test for strict decoding (an unknown field is refused) and for the round trip of `TemplateFields` values
     that are absent, `null` and present.
2. **`crates/farhelm-helm/src/store.rs`**
   - Add `pub(crate) enum RenameLaunchTemplateOutcome { Renamed, SourceNotFound, TargetExists }`.
   - Add
     `HelmStore::rename_launch_template(&self, from: String, to: String, fields: TemplateFields) -> anyhow::Result<RenameLaunchTemplateOutcome>`.
     In one `Immediate` transaction it returns `SourceNotFound` when `from` is not in `launch_templates`, returns
     `TargetExists` when `to` is, inserts `to` with the fields and a new `updated_at`, deletes `from`, runs
     `move_template_bindings`, commits and returns `Renamed`.
   - Add `move_template_bindings(tx, from, to)` beside `clear_template_bindings`, implementing planner choice 3.
   - Store tests: a rename with a mark and a key that preserves other templates' keys; freeing a stale key left under
     `to`; a rename with neither mark nor key; a rename with no `preferences` row; a `from` name holding `/` and
     whitespace; `SourceNotFound` and `TargetExists`, each leaving templates and shortcuts untouched; and an agent's
     `UnchangedWithBindings` write refused after a concurrent `rename_launch_template` moved the mark or a number key
     (`R-EAS4J`, `R-M2T0G`).
3. **`crates/farhelm-helm/src/templates.rs`, `agent_requests.rs` and `lib.rs`**
   - Extract the private `normalize_and_check_template(&mut LaunchTemplate) -> anyhow::Result<()>`: strip
     `workspace_trust`, run `check_template_shape`, then erase `TemplateNameKind::Base` to `None`. `store_template` and
     `rename_template` share it.
   - Make `store_template` return `anyhow::Result<Option<LaunchTemplate>>`: the normalized template when it wrote,
     `None` when a precondition failed. Simplify `put_named` and the caller in `agent_requests.rs` to use the returned
     template, without cloning or normalizing again, and update the two `store_template` assertions in the
     `templates.rs` tests.
   - Add the handler `rename_template`, taking the app state and `axum::Json<RenameTemplateRequest>`, with no inner
     `tokio::spawn` (`R-448M9`). It refuses `from == to` with 400 ("new template name must differ from the current
     name"), checks `to` with `check_new_template_name` (400), builds the `LaunchTemplate` and runs
     `normalize_and_check_template` (400), then awaits `rename_launch_template`. On `Renamed` it bumps
     `state.manager.events()` once and replies 200 with the normalized `LaunchTemplate`. `SourceNotFound` is 404 ("the
     original template no longer exists") and `TargetExists` is 409 ("another template already uses that name").
   - Register `POST /api/template-rename` beside `/api/templates` in `lib.rs`, on the authenticated `protected` router.
   - Correct the comments in `templates.rs` that become false: the module docs' route list and their claim that these
     routes share `store_template` and `remove_template`, and `store_template`'s docs, which call it the one write path
     for templates and describe a `bool` result.
   - In new and changed docstrings, cite the owning rule IDs (`R-HQ281`, `R-Y9CTY`, `R-S6GA7`, `R-448M9`, `R-B39R9`)
     instead of restating other modules' guarantees. In `lib.rs`, cite module rules such as `R-HQ281`, not product-part
     rules.
   - Route tests in `templates.rs`: a normal rename; `from` names holding `/` and `\`; `workspace_trust` and
     `name_kind: Base` normalized; 400 for `from == to`, a bad `to`, a bad shape, bad placeholders and a retired agent;
     422 for an unknown JSON field; 404 for a missing `from`; 409 for an existing `to`; and `PUT` and
     `DELETE /api/templates/rename` still working for a template named `rename`.
   - UI-channel test in `ui_channel_tests.rs`: a rename over the real channel, `web/api` to `web-api` with both the mark
     and a number key, pushes the updated templates and preferences before the 200 reply (`R-6XCCZ`).
   - Idle-channel test beside `a_template_saved_outside_the_channel_reaches_an_idle_connected_ui`: send the rename over
     plain HTTP while a UI is connected and idle, and expect the push. The channel test above cannot catch a missing
     feed bump, because the channel checks its collections again before every reply.
4. **Specs and history**, with the texts under `### Must change`:
   - `crates/farhelm-helm/src/launches/CONTRACT.md`: `R-HQ281` (summary, detail, `enforced_by`) and `R-Y9CTY` (detail,
     `enforced_by`).
   - `crates/farhelm-helm/INTERNALS.md`: `R-PPPBX` (detail).
   - `spec-lore/crates/farhelm-helm/src/launches/HISTORY.md`: its entry.

### PR 2: `fix(gui): use atomic helm rename in template editor`

Bookmark `plan/atomic-template-rename/02-editor-rename`. This is the last code PR.

1. **`crates/gui/farhelm-gui/src/templates/editor.rs`**
   - Add `rename_command(from: &str, template: &LaunchTemplate) -> Option<Command>`, building a `Work::Save` `POST` to
     `ApiPath::api(&["template-rename"])` whose body is the serialized `RenameTemplateRequest`.
   - Delete `Step`, `Ended::Going`, `Editor::stored_as`, `Editor::rename_from` and `Writing::Rename`.
     `Writing::Save { name }` serves both the `PUT` and the rename.
   - Simplify `Editor::save`: when `self.previous` is `Some(old)`, `old != template.name` and
     `self.stored(cx).is_some()`, send `rename_command(&old, &template)` on `OpKey::template(&old)`; otherwise send
     `save_command(&template)` on `OpKey::template(&template.name)`.
   - Simplify `Editor::refusal` (no `stored_as` filter), `Editor::start` (no `preference` branch), `Editor::settled`
     (the `if self.writing.is_none()` branch is now unconditional, so inline it) and `Editor::finish_save`.
   - Update docstrings and comments for the atomic rename, citing `R-TSDZ2`, `R-ERVXQ`, `R-NE523`, `R-Y3VFW` and
     `R-HQ281` instead of restating them. The module docs' "Renaming" paragraph, and the docs of the main rename test in
     `editor_tests.rs`, quote the old `R-TSDZ2` and `R-ERVXQ` sentences.
2. **`dialog.rs` and `shortcuts.rs` in the same directory**
   - Remove the `Ended::Going` arm in `TemplatesDialog::write_settled`, and `TemplatesDialog::forget_preference_write`,
     which nothing calls any more.
   - Update the doc comments in `shortcuts.rs` that describe a rename's client-side shortcut moves, including the module
     docs' claim that "a rename's moves are refused" while the bindings are unknown.
3. **GUI tests (`editor_tests.rs`, `leave_tests.rs`)**
   - Update `a_rename_saves_moves_the_mark_and_key_then_deletes_the_old_name` to expect one `POST /api/template-rename`
     with `{from, to, fields}`, Save busy while it is in flight, and a clean editor with the new row pressed on 200.
     Rename the test if its name no longer describes it, and update every citation with it.
   - Update `a_stored_name_with_a_slash_is_renamed_away` (one rename from `web/api` to `web-api`),
     `delete_waits_for_the_saved_name_after_rename` and `save_from_the_question_waits_for_a_whole_rename`.
   - Remove the tests and helpers of the multi-step rename: `a_rename_with_nothing_bound_goes_straight_to_the_deletion`,
     `a_refused_mark_move_stops_the_rename_and_keeps_the_old_template`,
     `a_refused_key_move_stops_the_rename_and_keeps_the_old_template`, `save_finishes_a_rename_that_stopped_partway`,
     `a_stopped_rename_whose_old_template_is_gone_saves_once`, `a_stopped_rename_still_refuses_another_templates_name`,
     `a_save_under_the_old_name_keeps_the_stored_new_name`, `a_rename_frees_a_key_left_under_the_new_name`,
     `unreadable_bindings_stop_the_rename_before_any_move`, `a_refused_delete_of_the_old_name_shows_the_helms_words`,
     `stop_a_rename_at_the_key` and `push_old_name_gone`.
   - Add a test that a refused rename (409, and 404 for a missing source) shows the helm's words in the status line,
     keeps the draft unsaved against the old name, leaves the list's preference-refusal line alone, and lets the user
     edit and save again.
   - Add a test that a rename succeeds while `Collection::Preferences` is unavailable.
   - Add a test that a rename whose old template has already gone from the pushed catalog sends one
     `PUT /api/templates/{new}`.
4. **Specs and history**, with the texts under `### Must change`:
   - `CONTRACT/templates.md`: `R-TSDZ2` (detail).
   - `CONTRACT/templates-quick-launch.md`: `R-ERVXQ` (summary, detail, `enforced_by`), `R-NE523` and `R-W02KS`
     (`enforced_by` only).
   - `CONTRACT/agent-cli-launch.md`: `R-EAS4J` (summary, detail).
   - `crates/farhelm-helm/src/agent_requests/INTERNALS.md`: `R-NA2KE` (detail).
   - `crates/gui/farhelm-gui/src/templates/CONTRACT.md`: `R-Y3VFW` (heading, summary, detail, `enforced_by`) and
     `R-TY8RF` (heading, summary, detail).
   - `spec-lore/HISTORY.md` and `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md`: their entries.
   - Every `enforced_by` line names a test function that exists under exactly that name.
5. **Changelog fragment.** Rewrite `releasing/changelog.d/template-rename-resumes.md`, keeping `kind: fixed`, instead of
   adding a fragment: that unreleased entry describes the behavior this PR replaces (`AGENTS.md`, "Changelog
   fragments"). If a release has taken the fragment by the time this runs, add a new one instead and word it against
   what shipped. Proposed body:

   > Renaming a template now either finishes completely or changes nothing. The new name, the quick-launch mark and the
   > number key all move together. Before, a rename that failed partway could leave both templates behind.
   >
   > When a rename is refused, your changes stay in the editor so you can try again. A number key left over from an
   > earlier template with the new name no longer gets in the way of moving the key; it is freed. A rename left half
   > done by an earlier version still has to be cleaned up by hand.

6. **Parity document.** Update `docs/gpui/parity/templates-and-quick-launch.md` where it names tests this PR deletes or
   renames, and its notes "A rename's bindings are read from the pushed preferences" and "A refused deletion of a
   renamed template's old name", which describe steps that no longer exist.
7. **`TODO.md`.** Remove the covered entry, "Make template renames a single atomic operation on the helm", whole, its
   `Plan:` assignment included. Nothing of it is retained.

The covered entry cites no `review_feedback_queue/` item, and planning found none that this work fixes. If a PR does fix
a queued item, that PR removes it, or narrows it when the fix is partial, per `review_feedback_queue/AGENTS.md`.

## Scope reassessment

Before implementing a substantial departure from the outline, have a fresh-context review, at your own model and effort,
with the charter below in full. Give it the original request, the maintainer's decisions, the outline, the current diff,
and the proposed departure: what changed, why it is necessary, and which simpler alternative you ruled out. A new
recovery protocol, a compatibility layer, a second mechanism doing the job of an existing one, or a generalization the
outline did not plan can each signal such a departure. These are examples, not a blacklist. Repeated corrective reviews
of the same component also call for reassessing whether it is needed before another repair round. Reuse an existing
review or delegation checkpoint when it can answer the question; do not schedule periodic reviews or review every
helper.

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

Name the private findings file, in your scratch directory, in the prompt. A close reuse-versus-duplication call that
planning did not foresee is a routine fork when every option stays within the agreed scope: decide it after the
reassessment and log it as a DECISION. A reviewer cannot authorize weaker behavior.

## PR discipline

- Build a linear stack with the `jjstack` skill, one reviewable change per commit, bookmark and PR. Bookmarks are
  `plan/atomic-template-rename/<nn>-<short-name>`. Split a PR further if it grows past what one reviewer can take in,
  but code added in one PR and removed in a later one means the stack was shaped wrong: restructure it rather than
  correcting on top. That applies to all of this plan's open PRs, including ones an earlier run built.
- The stack's base is `main@origin` as set up at `plans/.agents/executing.md`, "Executing one plan", step 6, or this
  plan's own open PRs on a resume, and never another plan's PRs. Stay on that base. Never rebase onto `main@origin`
  between PRs or before delivery, whatever `main` does meanwhile; the landing monitor does the one rebase. If `main`
  moves in a way that affects the stack, note it for the report.
- Every PR stays a draft. Never mark one ready and never merge one.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Never edit `website/src/content/docs/` or `scripts/docs-shots/`. The one docs-page exception,
  `custom-agent-contract.md`, does not apply, since the custom-agent contract does not change. If you find a gotcha a
  docs writer would miss from the diff and `CONTRACT/`, leave a short factual note in `website/docs-notes.d/`.
- Commit messages and PR titles follow `AGENTS.md`, "Conventional Commits"; fragments follow `AGENTS.md`, "Changelog
  fragments"; choosing, running and reporting checks follows `AGENTS.md`, "Tests and validation", and the files it
  names. Follow them as they stand when you run.
- Before every push of a plan bookmark, follow `plans/.agents/executing.md`, "Executing one plan", step 9.
- Fold small, obvious, unambiguous fixes into the owning PR instead of listing them in the report (`plans/AGENTS.md`,
  "Trivial fixes go in the work, not the report").

## Review gate

Before finishing any PR, have its changes reviewed by a single fresh-context agent on the model `opus` at `high` effort.
This is an explicit demand for that model and that effort: do not substitute another, and do not treat the review as a
unit to pick a model for. Launch it yourself, as a native sub-agent when your harness offers that model and effort,
otherwise through the `scode-harness-shellout` skill, whose own files say how. It is one agent, not a swarm.

The reviewer runs no skill and has none of your conversation, so its prompt carries this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

The prompt also names the root of the checkout you run in, the commit range or bookmark to review, the file in your
scratch directory the findings go to, and this goal's acceptance criteria, requirement sources and any `## Decisions`.
Both PRs change tests, so it also carries the full text of `.agents/test-authoring.md`, as `AGENTS.md`, "Tests and
validation", requires.

Resolve what the review finds before moving on. Finish this gate before launching the PR's spec-compliance review
(`plans/.agents/executing.md`, "Executing one plan", step 8), so that code fixes do not invalidate a finished spec
review.

## Decisions and the unattended fallback

Log major design decisions in the working log as they happen, with a scannable DECISION label and the alternatives you
considered, above all the ones that could reasonably have gone another way. An unlogged decision is a hidden one.

Nobody is watching this run. Never ask the maintainer anything in conversation: no direct question, no question tool, no
approval or plan-mode prompt you could choose to raise, no optional offer such as "want me to also ...?", no menu of
next steps, and no turn that ends waiting for a confirmation. That holds whatever a skill or the harness's defaults
suggest. Every fork goes one of two ways:

- **You decide it and log it.** This covers routine implementation forks within the agreed scope. Take the option that
  best fits this plan, its Decisions and the specs, and carry on. Remove planner-invented machinery that turns out to be
  unnecessary when the requested behavior and the repository constraints still hold.
- **It is a block.** A material scope expansion, a weakened guarantee, omitted required behavior, or a rule change that
  needs the maintainer and that neither this file nor a Decision approves is the maintainer's to decide. Neither a
  review finding nor a logged decision authorizes it. Finish the independent authorized work, push what is consistent,
  and block with the question per `plans/.agents/executing.md`, "Executing one plan", step 10. Do not claim completion
  and do not build around the question.

Things the maintainer should know, optional extras and possible follow-ups are not questions. They go into the report as
statements, each saying why it was left over. Do not add new entries to `TODO.md` for them.

If a later decision reduces the scope, take the excluded work, its code and its checks out of the active obligations
rather than leaving them as hidden completion requirements.

## Done criterion

The goal is done when every PR in the stack exists as an open draft and has passed its review gate, the stack as a whole
meets the acceptance criteria, and the latest `## Decisions` entry, if there is one, is satisfied. Merging is not part
of the goal.

Delivering the report is your closing step and not part of the goal: once the done criterion holds, follow
`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12. This stack adds and removes error text users see in
the Templates editor, so the final user-facing text review in step 11 applies.

## Spec compliance

This section records the planning review of this plan against the module spec tree. The execution-time reviews are the
ones in `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11: both PRs edit spec files, so each gets the
step 8 review, and the whole stack gets the step 11 review before delivery. `.agents/spec-compliance-review.md`,
"Repeating a review", decides when a review is repeated and when a fix closes locally. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment or unaffected runtime checks.

A rule change that is not on the `### Must change` list and that needs the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block. Any other unlisted rule change that
turns out to be necessary is made in the PR whose code needs it and reviewed as an explicit co-change.

### Must honor

**Root (`INTERNALS.md`, `CONTRACT/global.md`):**

- `R-STXSN` (`INTERNALS.md`): keep the observable rename behavior aligned across the product parts
  (`CONTRACT/templates.md`, `CONTRACT/templates-quick-launch.md`, `CONTRACT/agent-cli-launch.md`) and the module
  contracts (`crates/farhelm-helm/src/launches/CONTRACT.md`, `crates/gui/farhelm-gui/src/templates/CONTRACT.md`).
- `R-SMCM7`, `R-F64VS`, `R-4DGJ9` (`INTERNALS.md`): preserve the last-write-wins exception confirmed on 2026-10-21 for
  template field edits, Delete Undo and whole-map number-key writes, while reconciling every contract, comment and test
  citing `R-TSDZ2` with the atomic rename the TODO entry asks for.
- `R-S6GA7`, `R-CWTPV` (`INTERNALS.md`): mount `POST /api/template-rename` under `middleware::own_state_change`
  (`run_owned`), so a client disconnect never leaves a rename half done or unannounced.
- `R-PKF9T` (`INTERNALS.md`): keep template storage and the atomic rename entirely within the owning helm.
- `R-R73TB` (`INTERNALS.md`): translate `RenameLaunchTemplateOutcome` and validation errors to HTTP statuses explicitly,
  case by case (200, 400, 404, 409).
- `R-RVEBF` (`INTERNALS.md`): update `launch_templates` and `preferences` (`quick_launch_template`,
  `template_shortcuts`) together in one `Immediate` SQLite transaction.
- `R-D81RN` (`CONTRACT/global.md`): serve `POST /api/template-rename` on the embedded helm without storing session
  authority there.
- `R-0GZCQ`, `R-KJ5VF` (`CONTRACT/global.md`): surface every failed rename with concrete error text through `helm_said`,
  without closing the dialog or advancing the draft baseline, and share one save and rename path between the editor's
  Save and the leave question's Save.
- `R-DCCV6`, `R-569FE`, `R-BN9KY` (`CONTRACT/global.md`): let SQLite rollback handle storage errors without speculative
  recovery machinery; keep the route loopback-only and authenticated; refuse overwriting another existing template in
  both the editor and the helm.

**Proto (`crates/farhelm-proto`):**

- `R-5MTN3` (`crates/farhelm-proto/CONTRACT.md`): define `RenameTemplateRequest` once in `farhelm-proto` and share it
  between `farhelm-helm` and `farhelm-gui`, with no hand-written mirrors.
- `R-GHG95`, `R-BHMV9`, `R-62WE3` (`crates/farhelm-proto/CONTRACT.md`): keep `TemplateFields` and all helm–supervisor
  wire types unchanged, so that no supervisor protocol bump is triggered.
- `R-5XAQR`, `R-0HJQN`, `R-NQHRB`, `R-2NW45`, `R-XTVNJ`, `R-JGKYE`, `R-5EZHH`, `R-7K330`
  (`crates/farhelm-proto/src/launch/CONTRACT.md`): reuse `TemplateFields` and `check_template_shape` on
  `POST /api/template-rename`, stripping `workspace_trust` and `name_kind: Base`, so that legacy fields decode and all
  save-time template checks match `PUT`.
- `R-17MA0`, `R-24ZQS`, `R-D243J`, `R-6QE7B` (`crates/farhelm-proto/src/gui_api/CONTRACT.md`): build the rename command
  with `ApiPath::api(&["template-rename"])` on the default ordered UI-channel lane, keeping legacy `from` names holding
  `/` or `\` out of URL path segments.

**Helm (`crates/farhelm-helm`, `CONTRACT/durability-and-upgrades.md`, `CONTRACT/agent-cli-*.md`):**

- `R-5CAC5`, `R-FZ8NX`, `R-7J8AC`, `R-W79B6`, `R-CC2S1` (`CONTRACT/durability-and-upgrades.md`): roll back atomically on
  failure, preserve legacy template names so they can be renamed away, and keep stored and export formats unchanged.
- `R-T9M0P`, `R-97TAW`, `R-TPNGF`, `R-JC44E`, `R-Q2CWP`, `R-A4NRA`, `R-FV91W`, `R-B9YV9`, `R-D7KA1`, `R-KSKBX`
  (`crates/farhelm-helm/CONTRACT.md`): register `POST /api/template-rename` on the authenticated `own_state_change`
  router (inheriting the loopback guard, device authentication and build stamp) and use the data-free fleet feed bump.
- `R-448M9`, `R-3FF5Q`, `R-VZZNA` (`crates/farhelm-helm/INTERNALS.md`): rely on `middleware::own_state_change` with no
  redundant inner `tokio::spawn` for the HTTP-only `POST /api/template-rename` (`R-448M9`), bump the fleet feed once
  after the commit (`R-3FF5Q`), and update the agent caller together with the shared `store_template` (`R-VZZNA`).
  `store_template` and `remove_template` keep their own tasks and `JoinError` mapping (`R-PPPBX`, under
  `### Must change`).
- `R-WK3VG`, `R-ZVRRD`, `R-7D4YH`, `R-YDKKK`, `R-XQSR9`, `R-YQD2C` (`crates/farhelm-helm/src/store/CONTRACT.md`),
  `R-3F6RH` (`crates/farhelm-helm/src/store/INTERNALS.md`): keep WAL and `NORMAL` sync in an `Immediate` transaction,
  with no schema or config-bundle change.
- `R-TQZ9Q`, `R-E1FN4`, `R-4X5BZ`, `R-2ZF2Q`, `R-MDN9D`, `R-QWZHF` (`crates/farhelm-helm/src/launches/CONTRACT.md`),
  `R-ZRHPM` (`crates/farhelm-helm/src/launches/INTERNALS.md`): enforce `deny_unknown_fields`, preserve the meanings of
  absent, `null` and a value, run `check_template_shape` before stripping `name_kind: Base`, strip `workspace_trust`
  from storage and reply, insert `(to, fields_json, updated_at)` and delete `from` in one transaction, and keep agent
  write preconditions intact.
- `R-G39MG`, `R-B39R9`, `R-SHJD9`, `R-ZE775`, `R-EH422`, `R-6XCCZ`, `R-898GY`
  (`crates/farhelm-helm/src/ui_channel/CONTRACT.md`), `R-FV7FT`, `R-6667Z`
  (`crates/farhelm-helm/src/ui_channel/INTERNALS.md`): route `POST /api/template-rename` through the existing HTTP
  router with names in JSON (never encoded separators in the path), push the updated `Collection::Templates` and
  `Collection::Preferences` before the 200 reply, and keep the GUI free of optimistic updates.
- `R-0SDB4`, `R-ZV6NH`, `R-FG5PA`, `R-87X6Q`, `R-KG4WS` (`crates/farhelm-helm/src/preferences/CONTRACT.md`): keep
  `template_shortcuts` one-to-one when moving `from`'s key to `to` (freeing any stale key on `to`), leave preferences
  untouched when `from` holds no binding or no preferences row exists, and keep deletion's shortcut clearing unchanged.
- `R-9XRNS`, `R-WAKXR` (`CONTRACT/agent-cli-launch.md`): a keyed retry that names a template by its old name behaves as
  it does after today's rename: it is refused as no longer resolving.
- `R-M2T0G`, `R-XXCZZ` (`CONTRACT/agent-cli-launch.md`), `R-VAWDN`, `R-C1G84`, `R-W3R1G`, `R-CRWGR`
  (`crates/farhelm-helm/src/agent_requests/INTERNALS.md`), `R-R06S3`, `R-V36Z3`, `R-FZ48T`, `R-GCNBH`, `R-J058T`
  (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`), `R-6CE4M` (`crates/farhelm-helm/src/approvals/CONTRACT.md`),
  `R-XBBYS` (`CONTRACT/agent-cli-approvals.md`), `R-W5QJT`, `R-18NTD`, `R-19TKQ`, `R-T4KQ6`
  (`CONTRACT/agent-cli-core.md`): keep agent template approval cards, transactional preconditions (`Unchanged`,
  `UnchangedWithBindings`) and template listings intact; add no agent rename verb.

**Product parts and GUI (`CONTRACT/templates*.md`, `CONTRACT/settings-and-preferences.md`, `crates/gui/farhelm-gui`):**

- `R-1RSBF`, `R-ZMCGP`, `R-W310D`, `R-F116A`, `R-NNAQK`, `R-FFS9P`, `R-MHSFN`, `R-GAE06`, `R-1EEKC`, `R-5YPHQ`,
  `R-HBESS`, `R-XHRZ4`, `R-2FT2A`, `R-G1759`, `R-RDBA3`, `R-BHA7C` (`CONTRACT/templates.md`): an explicit Save keeps
  focus; a refused rename is reported with an editable draft and no automatic retry; the leave question waits for the
  rename; Delete is serialized and Undo never restores shortcuts; legacy and escaped `from` names can be renamed away; a
  rename shares validation and normalization with a save; there is no optimistic concurrency check on `from`'s fields.
- `R-DZPF9`, `R-KXXMT`, `R-W7W3F`, `R-4FH5Z`, `R-NRZS2`, `R-1PGRT`, `R-8J3MK` (`CONTRACT/templates-quick-launch.md`): at
  most one marked template, which keeps its mark even when edited to be incomplete; fresh snapshots pushed before the
  reply; the list's whole-map shortcut writes unchanged. The rename also keeps the unchanged promises of `R-W02KS`
  (one-to-one keys, freeing a stale key on `to`) and `R-NE523` (the key survives a rename), which are under
  `### Must change` for `enforced_by` only.
- `R-QSAZ4`, `R-6R5W6`, `R-A39SS`, `R-EJJ1R`, `R-ZAXXN`, `R-9VCZC` (`CONTRACT/settings-and-preferences.md`): shared
  helm-owned preferences push live, an atomic rename does not overwrite concurrent edits to other templates' shortcuts,
  and a failed rename reports its error without automatic retry.
- `R-GZH60`, `R-TZWDV`, `R-95N90`, `R-E3M68` (`crates/gui/farhelm-gui/src/templates/CONTRACT.md`): the ordered
  UI-channel lane, the catalog name check before sending, Delete waiting for the new stored name and the enabled button
  together, and Save as template unchanged.
- `R-1V9GY`, `R-1AB5B`, `R-QXHSW`, `R-MFVYP` (`crates/gui/farhelm-gui/src/templates/INTERNALS.md`): the draft holds wire
  fields, the departure question waits for the rename, Save keeps the editor open and refreshes the baseline, and writes
  stay serialized one at a time.
- `R-B403W`, `R-RY5HT`, `R-SFGWP`, `R-JXQ38`, `R-4NHYT`, `R-P63VN`, `R-68T9A`, `R-XMES4`, `R-Z9S77`, `R-7P3DR`
  (`crates/gui/farhelm-gui/src/store/CONTRACT.md`): a single-request save on `OpKey::template(&old)`, no half-saved
  retry state, and Save busy and focused while it is in flight.
- `R-7KPFS`, `R-BHA03`, `R-N9C6S` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): helm refusal text renders
  through `HostText` and `HostSentence` (`helm_said`).
- `R-C3KTG`, `R-07KG1`, `R-WKWRY` (`crates/INTERNALS.md`), `R-G645K`, `R-4K6V3` (`crates/gui/INTERNALS.md`): the shared
  request type lives in `farhelm-proto`, the GUI takes no dependency on the helm, GUI code has no `unwrap`, `expect` or
  detached task, and clippy is clean with dead code removed.

### Must change

Every change here is routine: it follows directly from the TODO entry and the behavior settled above, and none is a
security-critical, cross-cutting or ambiguous rule change. None was put to the maintainer as a separate wording
question; the maintainer's authorization of all spec updates that follow from this plan covers the whole list. In the
history entries, `<date>` is the day of the edit. The current texts are as they stood at planning; if one has changed
since, apply the planned meaning to the text you find.

#### 1. `R-HQ281` (`crates/farhelm-helm/src/launches/CONTRACT.md`, PR 1; routine)

Current summary:

> GUI template writes are `PUT /api/templates/{name}` (create or replace, last write wins, no version check) and DELETE,
> with a stored name holding `/` or `\` in the query instead (detail); `GET /api/templates` lists templates by name.

Planned summary:

> GUI template writes are `PUT /api/templates/{name}` (create or replace, last write wins, no version check) and DELETE,
> both with a stored name holding `/` or `\` in the query instead (detail), and the atomic `POST /api/template-rename`,
> which refuses a missing `from` (404) or an existing `to` (409); `GET /api/templates` lists templates by name.

Current detail:

> Beyond R-RDBA3 (template writes are last write wins): the GUI's writes are the PUT (create or replace, no version
> check) and `DELETE /api/templates/{name}`. A name holding `/` or `\`, which only an older or imported template can
> have (R-G1759), travels as `PUT` or `DELETE /api/templates?name=`, because the UI channel refuses a path segment that
> encodes a separator (R-B39R9). Both forms do the same.

Planned detail:

> Beyond R-RDBA3 (`PUT` and `DELETE` template writes are last write wins): the GUI's create/replace and delete writes
> are `PUT` (no version check) and `DELETE /api/templates/{name}`. A name holding `/` or `\`, which only an older or
> imported template can have (R-G1759), travels as `PUT` or `DELETE /api/templates?name=`, because the UI channel
> refuses a path segment that encodes a separator (R-B39R9). Both forms do the same.
>
> Renaming uses `POST /api/template-rename` with a strict JSON `RenameTemplateRequest { from, to, fields }`, so
> historical `from` names holding `/` or `\` travel uniformly without a query form. The route refuses `from == to`, an
> invalid new name (R-Y9CTY), or an invalid template shape (R-MDN9D) with 400, strips retired `workspace_trust`
> (R-2ZF2Q) and explicit `base` `name_kind` (R-E1FN4), and in one immediate SQLite transaction requires `from` to exist
> (404) and `to` to be unused (409), writes `to`, deletes `from`, and moves `from`'s quick-launch mark and number key to
> `to` (freeing any stale key on `to`, R-W02KS). It replies 200 with the normalized `LaunchTemplate`.

`enforced_by`: keep the current tests and add the new rename tests in `templates.rs` and `ui_channel_tests.rs`.

History entry, in `spec-lore/crates/farhelm-helm/src/launches/HISTORY.md`, "Templates", after the 2026-12-24 entry for
`R-HQ281`; it covers `R-Y9CTY` too:

> - `<date>` (R-HQ281, R-Y9CTY): template renames got one atomic route, `POST /api/template-rename`, with both names in
>   the JSON body, so a stored name holding `/` or `\` needs no query form. The route is not under `/api/templates/`,
>   where a fixed `rename` segment would shadow `PUT` and `DELETE` of a template named `rename`. Source: the
>   maintainer's TODO entry from plan `templates-apply-what-they-show`, plan `atomic-template-rename`.

#### 2. `R-Y9CTY` (`crates/farhelm-helm/src/launches/CONTRACT.md`, PR 1; routine)

The summary is unchanged.

Current detail:

> Beyond R-G1759 (creating or renaming refuses whitespace, `/` and `\` while existing names holding them stay usable):
> the Templates editor checks only when the name changes, Save as template always checks, and the agent template-create
> branch checks before approval. The shared store and collision checks stay permissive.

Planned detail:

> Beyond R-G1759 (creating or renaming refuses whitespace, `/` and `\` while existing names holding them stay usable):
> the Templates editor checks only when the name changes, Save as template always checks, `POST /api/template-rename`
> checks `to` (leaving `from` permissive so historical names can be renamed away), and the agent template-create branch
> checks before approval. The shared store and collision checks stay permissive.

Keep the `Why:` line. `enforced_by`: add the new rename route test in `templates.rs`. The history entry is the one under
`R-HQ281`.

#### 3. `R-PPPBX` (`crates/farhelm-helm/INTERNALS.md`, PR 1; routine)

The summary is unchanged. There is no history entry, because no operation changes owner.

Current detail sentence:

> The narrower operations are template persistence and its notification, provisioning service operations, preference
> consent cleanup, and hint invalidation.

Planned detail sentence:

> The narrower operations are the template saves and deletes that agent requests share with the HTTP routes, with their
> notification; provisioning service operations; preference consent cleanup; and hint invalidation.

#### 4. `R-TSDZ2` (`CONTRACT/templates.md`, PR 2; routine)

The summary is unchanged. The last-write-wins policy the maintainer confirmed on 2026-10-21 for template field edits and
whole-map number-key writes stands; only the rename sentence changes.

Current detail sentence:

> A rename saves that draft under the new name and then deletes the old one.

Planned detail sentence:

> A rename writes that draft under the new name, moves its quick-launch mark and number shortcut, and deletes the old
> name in one atomic helm transaction: it still overwrites field edits an agent made to the old template while the
> editor was open, while refusing to overwrite another existing template.

History entry, in `spec-lore/HISTORY.md`, "Launch templates"; it covers `R-ERVXQ` and `R-EAS4J` too:

> - `<date>` (R-TSDZ2, R-ERVXQ, R-EAS4J): a template rename became one helm transaction that writes the new name, moves
>   the ⚡ mark and number key, and deletes the old name. Until then the app saved the new name, moved the mark and the
>   key and deleted the old name in separate writes, so a failure partway left both templates. The last-write-wins
>   exception the maintainer confirmed on 2026-10-21 stands for field edits and number-key writes; a rename still never
>   overwrites another template. The agent-write rule stopped calling itself the only exception to last-write-wins; what
>   an agent's approval covers did not change. Source: the maintainer's TODO entry from plan
>   `templates-apply-what-they-show`, plan `atomic-template-rename`.

#### 5. `R-ERVXQ` (`CONTRACT/templates-quick-launch.md`, PR 2; routine)

Current summary:

> Renaming the marked template repoints the mark first; deleting it clears the mark, and Undo never restores the mark.

Planned summary:

> Renaming the marked template moves the mark to the new name atomically with the rename; deleting it clears the mark,
> and Undo never restores the mark.

Current detail:

> The rename repoints the mark before deleting the old name; deleting clears the mark through the shared delete path.

Planned detail:

> Renaming the marked template moves the mark to the new name in the same helm transaction as the rename; deleting
> clears the mark through the shared delete path.

`enforced_by`: the updated GUI rename test under its final name, the new helm store atomic-rename test, and the existing
`quick_launch_mark_follows_template_deletion_not_undo`. The history entry is the one under `R-TSDZ2`.

#### 6. `R-EAS4J` (`CONTRACT/agent-cli-launch.md`, PR 2; routine)

What an agent's approval covers does not change. Keep the `Why:` and `enforced_by:` lines.

Current summary:

> An agent's template write or delete lands only on the template its card showed; a change while waiting refuses it (the
> one last-write-wins exception).

Planned summary:

> An agent's template write or delete lands only on the template its card showed; a change while waiting refuses it
> (unlike ordinary GUI saves and deletes, which are last-write-wins).

Current detail:

> Agent template writes go through the same path as the GUI's template editor, with this one difference: the write or
> delete is refused, with nothing written, if the template changed or appeared while the card waited. For templates
> everything else is last-write-wins.

Planned detail:

> Agent template create, edit and delete go through the same store path as the GUI's template editor, with this
> difference: the write or delete is refused, with nothing written, if the template changed or appeared while the card
> waited. Ordinary GUI template saves and deletes stay last-write-wins; a GUI rename also refuses to overwrite another
> existing template (R-TSDZ2).

The history entry is the one under `R-TSDZ2`.

#### 7. `R-NA2KE` (`crates/farhelm-helm/src/agent_requests/INTERNALS.md`, PR 2; routine)

The summary is unchanged. There is no history entry, because the guarantee to agents does not change. The edit is in PR
2 because the GUI sends its first rename request there.

Current detail sentence:

> The GUI's own template writes still carry no precondition (last write wins).

Planned detail sentence:

> The GUI's ordinary template saves and deletes still carry no precondition (last write wins); its atomic rename checks
> only that the old name exists and the new one is free (R-HQ281).

#### 8. `R-Y3VFW` (`crates/gui/farhelm-gui/src/templates/CONTRACT.md`, PR 2; routine)

Current heading: "R-Y3VFW: A rename saves before it deletes". Planned heading: "R-Y3VFW: A rename is one atomic helm
write".

Current summary:

> A template rename saves the new name before deleting the old one (a failure between leaves both, and Save in the same
> editor finishes the rename); saving onto another template's name is refused, never overwriting.

Planned summary:

> A template rename sends one atomic helm rename carrying the old name, new name and draft fields (falling back to a
> plain save only when the old template already disappeared from the pushed catalog); saving onto another template's
> name is refused by the editor and on rename by the helm, never overwriting (race on a plain save: R-TY8RF).

Current detail:

> A rename saves the new name before deleting the old one, so a failure in between leaves both. Until that editor closes
> or a save moves it to another name, the last new name it stored counts as its own: Save writes it again and goes on
> with the rename, or only writes it when the old template is gone. A number key the new name still held from an earlier
> template is freed when the old name's key moves to it. Saving under a name another template already has is refused in
> the panel rather than overwriting that template.

Planned detail:

> Renaming a stored template sends one atomic helm rename (`POST /api/template-rename`) carrying the old name, new name
> and draft fields (R-HQ281); on failure, the helm leaves templates and shortcuts unchanged and the editor keeps the
> draft ready to retry without half-saved state. Saving under a name another template already has is refused in the
> panel (R-TZWDV) and by the helm on rename rather than overwriting that template. If the old template disappeared from
> the pushed catalog before Save, Save writes the draft as a new template via `PUT` once the new name is proven free.

`enforced_by`: remove `save_finishes_a_rename_that_stopped_partway`,
`a_stopped_rename_whose_old_template_is_gone_saves_once`, `a_stopped_rename_still_refuses_another_templates_name`,
`a_save_under_the_old_name_keeps_the_stored_new_name` and `a_rename_frees_a_key_left_under_the_new_name`; keep
`the_open_name_always_saves_and_a_rename_must_be_free`; cite the updated rename test under its final name and the new
atomic-rename GUI tests.

History entry, in `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md`, "Decisions"; it covers `R-TY8RF` too:

> - `<date>` (R-Y3VFW, R-TY8RF): the editor sends a rename as one helm operation. Until then it saved, moved the
>   shortcuts and deleted in separate writes, and remembered the name a stopped rename had stored so that Save could
>   finish it; that state could strand a duplicate when the editor closed or saved under a third name. Source: the
>   maintainer's TODO entry from plan `templates-apply-what-they-show`, plan `atomic-template-rename`.

#### 9. `R-TY8RF` (`crates/gui/farhelm-gui/src/templates/CONTRACT.md`, PR 2; routine)

Current heading: "R-TY8RF: Template writes stay last-write-wins". Planned heading: "R-TY8RF: Template saves stay
last-write-wins".

Current summary:

> Accepted gap: template API writes stay last-write-wins, and the editor's name checks take no atomic cross-client
> reservation.

Planned summary:

> Accepted gap: `PUT` template API writes stay last-write-wins and their editor name checks take no atomic cross-client
> reservation; atomic renames (`POST /api/template-rename`) refuse on the helm to overwrite an existing destination
> template.

Current detail:

> Beyond R-TSDZ2: API last-write-wins semantics remain unchanged; the editor's name checks (R-TZWDV, R-E3M68) do not
> acquire an atomic cross-client reservation.

Planned detail:

> Beyond R-TSDZ2: `PUT` template writes (create, in-place edit, Save as template, Delete Undo) keep last-write-wins
> semantics, and the editor's name checks (R-TZWDV, R-E3M68) do not acquire an atomic cross-client reservation. Atomic
> renames (`POST /api/template-rename`) still overwrite field edits made to the old template while the editor was open,
> but refuse on the helm (409) to overwrite another existing template.

The history entry is the one under `R-Y3VFW`.

#### 10. `R-NE523` and `R-W02KS` (`CONTRACT/templates-quick-launch.md`, PR 2; routine)

The rule text of both is unchanged, and neither needs a history entry. The current texts are "Renaming a template keeps
its key; deleting frees it through both delete paths; Undo never restores the key." and "A template has at most one
number key and each key at most one template." Only `enforced_by` changes:

- `R-NE523`: cite the updated GUI rename test under its final name, keep
  `template_shortcuts_follow_both_delete_paths_not_undo`, and add the helm store atomic-rename test.
- `R-W02KS`: keep `choosing_a_key_moves_it_and_frees_the_old_one` and add the helm store test that frees a stale key
  left under the new name.

### Planning checklist of concerns

**Concern triggers in the root `INTERNALS.md`:**

- `R-3BX7G` (supervisor wire): no. The plan adds a helm–GUI route over HTTP and the UI channel only. No `ControlMsg`,
  framing, hello, grid stream, direct-agent stream or stored launch changes.
- `R-6D400` (terminal and agent host wire): no. It touches neither terminal hosts nor agent hosts.
- `R-RDJKN` (release site and web): no. It touches no release-site fetch or feedback endpoint.
- `R-ZM4W8` (persisted state): no. There is no schema, column, file format, state-directory layout, stored-data meaning
  or default change. Opened and checked: `crates/farhelm-helm/src/store/CONTRACT.md`,
  `crates/farhelm-helm/src/launches/CONTRACT.md`, `crates/farhelm-helm/src/launches/INTERNALS.md`,
  `crates/farhelm-helm/src/preferences/CONTRACT.md`, `CONTRACT/templates.md`, `CONTRACT/templates-quick-launch.md` and
  `CONTRACT/settings-and-preferences.md`.
- `R-QMPWJ` (running sessions): no. Running sessions do not reference templates (`R-BHA7C`), and the existing `PUT` and
  `DELETE /api/templates` routes are unchanged.
- `R-C5698` (installer and updater layout): no. It touches no installer, updater, Mac bundle or release artifact.
- The module-map trigger `shared-escape-table`, which fires on `launcher.rs` and is not a root trigger: no. The
  character checks are reused unchanged.

**Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**

- Does it change what an older or newer component sees? Yes, in the helm–GUI API only, as an additive route:
  `POST /api/template-rename` with the strict shared request body `RenameTemplateRequest`. Opened:
  `crates/farhelm-proto/CONTRACT.md`, `crates/farhelm-proto/src/launch/CONTRACT.md`,
  `crates/farhelm-proto/src/gui_api/CONTRACT.md`, `crates/farhelm-helm/src/launches/CONTRACT.md` and
  `crates/farhelm-helm/src/ui_channel/CONTRACT.md`. `crates/farhelm-proto/src/launch/CONTRACT.md` needs no change,
  because the request is a helm–GUI body governed by `R-5MTN3` and documented in `R-HQ281`. The desktop app embeds the
  helm of its own build (`R-D81RN`), the existing routes are untouched, no supervisor protocol bump is needed, and no
  snapshot fixture changes.
- Does it change what survives a restart, or what a running session needs after an update? No. The `helm.db` schema and
  its WAL and `NORMAL` durability (`R-ZVRRD`) are unchanged, and running sessions do not reference templates.
- Does it change the installer's or updater's layout, the Mac bundle, or what the release site serves? No.
- Does it change the command-line surface agents are taught, or what an agent sees in its terminal? No.
  `farhelm agent template` has no rename verb, and its flags and output are untouched.
- Does it add an outbound connection, a credential flow, a trust decision or a destructive action? No. The route is
  loopback-only behind the existing authentication and `own_state_change` middleware, touches no credential or trust
  choice, and refuses to overwrite an existing destination template.
- Does it add a per-harness or per-provider branch outside the places `AGENTS.md`, "Code rules", names? No.

## Release note

No release note needed.
