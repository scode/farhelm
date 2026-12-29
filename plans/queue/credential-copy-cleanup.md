# Don't leave copies of sign-ins and tokens behind

## Goal

Farhelm sends the user's agent sign-ins and GitHub token to sandboxes and containers, and can export them to a file. In
rare cases a copy stays where the user doesn't expect one: in the temporary folder of the computer running Farhelm after
a crash or Quit, in a folder renamed during an export, or on a host after the user chose None. After this plan a
credential upload never touches that computer's disk, a failed export leaves no more than an empty file except in rare
cases the rule names, and a removal happens before the look for leftover copies, which can stall.

The maintainer asked for these fixes in triage, then on 2026-12-28: "I want to move straight into the to-do planning
flow to execute the decisions", and agreed to group these outcomes in one plan. Each outcome below is quoted from
`TRIAGE_OUTCOMES.md`; its Decision and Completion criteria are requirements. The planning notes are the planner's
proposals: keep to them unless the code shows a better way within the same criteria.

## Outline

PR 1 calls the existing removal before the existing look for leftover copies, and once more after it. PR 2 keeps the
export's file handle so that a file it can't remove by name can be emptied. PR 3 feeds the existing upload from memory
instead of from a temporary file. No new store, sweep or backend method. The three touch different files and share no
code; the order is smallest first, with the shared uploader last.

## PR 1: trailing-stalled-sweep-delays-removal.md

Bookmark `plan/credential-copy-cleanup/01-remove-before-look`, title type `fix`.

### Outcome as recorded

- Outcome: `fix code`
- Assessment: After a recipe's credential is set to None, the next connection first looks for leftover copies on the
  sandbox or container and only then removes the credential. If the look uses up the time limit, the removal isn't
  attempted and new sessions still get the old credential. Farhelm warns and retries. Confirmed as an ordering mistake;
  that the look can stall while a plain removal would work was not shown. Checked on main (`18aa078e2`) by reading the
  code (`crates/farhelm-helm/src/provisioning/credential_delivery.rs`), not reproduced. Bucket: `highest`, doubtful.
- Decision: One question settled 3 findings: "Should Farhelm close three gaps that leave a credential in place longer
  than you asked?" The maintainer chose "Close all three" on 2026-12-28 and agreed with the council's opinion. For this
  finding that means `fix code`.
- Completion criteria: Remove the credential first, look for leftovers, then remove it again in case a late upload put
  its copy in place. All steps must succeed for the removal to count. A test covers a look that never finishes.
- Execution: pending

### Planning notes: the code today

- The removal branch of `sync_file` (`credential_delivery.rs`, about `:2085`) awaits `remove_temporary_copies`, then
  `remove_owned_file`, inside one `remote_step` with one deadline.
- A look that returns an error still lets the removal run. A look that stalls uses up the deadline, so the removal never
  starts. The slot stays unknown, the host warns, and the next connection retries in the same order.
- The code has moved since the finding. Each file now has its own deadline inside the pass (`apply`), so a stalled look
  for one file no longer blocks the other. The ordering mistake within a file remains.
- Ordinary SSH hosts also look first (`farhelm-supervisor/src/service/credential_files.rs`, `apply`), but as local file
  work on the host. The decision doesn't cover them; leave them alone.

### Planning notes: the change

In that branch: call `remove_owned_file`, then `remove_temporary_copies`, then `remove_owned_file` again. Attempt all
three even if an earlier one returns an error, and report the first error under the existing wording. Keep the single
deadline and `wording.timeout`. Update the branch comment and the `sync_file` docstring.

- If the look stalls, the first removal has already taken effect. The step times out, the slot stays unknown and the
  next connection retries.
- The second removal catches a late upload that moved its copy into place before the look removed it.
- Cost: one more short remote command per actual removal. A slot already recorded as removed sends nothing.

Ruled out:

- One combined remote script: needs a new backend method in every backend, for one saved round trip.
- A separate shorter deadline for the look: not needed once the removal comes first.
- Counting success if only the second removal worked: the decision says all steps must succeed.

Size: about 15 production lines, plus about 80 of tests.

### Tests

In `credential_delivery_tests.rs`, with `Fixture::environment(container)` and `FakeBackend` (`provisioning.rs`), whose
`stall`, `fail` and `on_operation` hooks already support this:

- New: a look that never finishes, for both files, on a sandbox and a container. Follow
  `a_stalled_copy_check_reports_the_confirmed_install` for `stall` and paused time. After None is chosen, the file is
  gone, the host warns with the file's timeout text, and the slot is unknown. After the stall is cleared, the next
  connection removes the leftover copy, clears the warning and records the slot.
- New: a late upload. The `on_operation` hook on the look puts the credential file back. The removal still ends with no
  file, no warning and a recorded slot.
- Must change: the operation list at about `:1220` becomes remove, look, remove for the GitHub token.
- `a_removal_is_not_done_while_a_leftover_copy_stays` should pass unchanged.
- `codex_none_enters_setup_without_an_endpoint` (`tensorlake_add_tests.rs`) makes every removal fail and expects one
  reason. Reporting only the first error keeps it passing.

No reference images change.

## PR 2: trailing-moved-export-folder-keeps-copy.md

Bookmark `plan/credential-copy-cleanup/02-empty-moved-export`, title type `fix`.

### Outcome as recorded

- Outcome: `fix code`
- Assessment: The user exports settings with credentials and renames the destination folder during the write. Farhelm
  reports a failure, but the hidden temporary file stays in the renamed folder and can be complete. Confirmed, and it
  needs no quit. Checked on main (`18aa078e2`) by reading the code (`crates/farhelm-helm-client/src/transfers.rs`,
  `write_private_atomically`), not reproduced. R-BX66A requires removing the file on any failure. Bucket: `highest`,
  provisionally: only the user's own account can read the file.
- Decision: One question settled 3 findings: "Should Farhelm close three gaps that leave a credential in place longer
  than you asked?" The maintainer chose "Close all three" on 2026-12-28 and agreed with the council's opinion. For this
  finding that means `fix code`. The option said: "For item 15, a failed export empties the file it can no longer find
  by name."
- Completion criteria: When an export fails and its temporary file can't be removed by name, the file is emptied through
  the handle Farhelm still has. Never touch an export that was put in place. Accepted remainders, as shown to the
  maintainer: an empty hidden file, and the full one if the user quits in the same moment as the rename. A test renames
  the folder during the write.
- Execution: pending

### Planning notes: the code today

- `write_private_atomically` (`transfers.rs:1022`) creates `.<name>.<uuid>.partial` beside the destination.
  `fill_and_rename` writes, syncs, closes the handle and renames by path.
- If the folder was renamed meanwhile, the write and sync still succeed. The rename fails with "not found", the removal
  by the old path fails, and that error is discarded. The complete file stays in the renamed folder.
- No quit is needed. The export reports `NotSaved`.

### Planning notes: the change

Code changes in `transfers.rs` only:

- Keep the file handle in `write_private_atomically`; pass it to `fill_and_rename` by mutable reference and drop the
  early `drop(file)`.
- On failure, remove by name as today. If that removal fails for any reason, empty the file through the handle with
  `set_len(0)`, then sync it, best effort. Log a failure to empty it. Do this before `staging.forget`.
- If writing, setting the mode or syncing failed, the final rename was never attempted, so the file can't be in place:
  empty it without looking. Have `fill_and_rename` say whether the rename was attempted.
- After an attempted rename, look first: empty the file only when the destination is known to be another file (device
  and inode) or doesn't exist ("not found", or "not a directory" where a parent folder was). If it is the same file,
  leave it. A rename can report failure after taking effect, for example on a network drive that loses the reply, and
  emptying would then destroy a finished export.
- **Confirmed (planning page, 2026-12-28).** If looking at the destination fails for any other reason, leave the file as
  it is and log that.
- The handle now stays open across the rename. Some network file servers may refuse that; not tested. Note it in the PR.
- Known and left alone: a rename that took effect but reported failure, followed by a rename of the folder, looks like a
  missing destination, and the finished export would be emptied. That takes two rare events together, and after a failed
  rename it looks the same as the ordinary folder rename. It narrows the criterion "Never touch an export that was put
  in place", and the maintainer accepted that on the planning page (2026-12-28).
- Leave `ExportStaging::cleanup`, the quit path, alone. It can't tell "folder moved" from "just renamed into place", so
  emptying there could destroy a finished export. The accepted remainder covers this.

If Quit already removed the name, the handle points to an unlinked file and emptying it is harmless.

Ruled out: holding the parent folder open and unlinking relative to it, as the finding suggests. It would leave no empty
file, but it needs new platform calls and the maintainer chose emptying.

Size: about 25-35 production lines, plus about 60 of tests.

### Tests

In `crates/farhelm-helm-client/src/transfers/tests.rs`, beside `quitting_removes_a_partial_export_and_refuses_new_ones`,
using its private `ExportStaging`, the fill closure and `entries()`:

- The closure writes, renames the folder, then writes again. The export must fail, and the renamed folder must hold the
  older destination file unchanged plus one hidden `.partial` file of length 0. Assert as a premise that the file held
  bytes before the failure.
- The closure renames the temporary file onto the destination itself, which models a rename whose success was lost. The
  function reports an error, and the destination keeps its full content. This checks the guard.
- The write itself fails after the folder was renamed: the file is emptied, although the rename was never attempted.
- The accepted leftover: the rename fails and the destination can't be looked at. The file keeps its content.

No reference images change.

## PR 3: trailing-interrupted-recipe-upload-copy.md

Bookmark `plan/credential-copy-cleanup/03-upload-from-memory`, title type `fix`.

### Outcome as recorded

- Outcome: `fix code`
- Assessment: While sending a credential to a sandbox or container, Farhelm keeps it in a private temporary file on the
  user's computer. A crash leaves the file behind, and so does an ordinary Quit on macOS, which the finding doesn't
  mention. Clearing the credential later doesn't remove it. Confirmed. SSH hosts use another route. Checked on main
  (`18aa078e2`) by reading the code (`crates/farhelm-helm/src/provisioning/backend.rs`, `install_bytes`;
  `crates/farhelm-desktop/src/lib.rs`), not reproduced. Bucket: `highest`, provisionally: only the user's own account
  can read the file.
- Decision: One question settled 3 findings: "Should Farhelm close three gaps that leave a credential in place longer
  than you asked?" The maintainer chose "Close all three" on 2026-12-28 and agreed with the council's opinion. For this
  finding that means `fix code`.
- Completion criteria: Sending a credential to a sandbox or container never puts it in a named file on the user's
  computer, so neither Quit nor a crash can leave one. Covered by a test.
- Execution: pending

### Planning notes: the code today

- `CredentialDelivery::sync_file` (`credential_delivery.rs:2067`) calls `install_bytes`, then
  `SystemBackend::install_bytes_checked` (`backend.rs:3902`). That writes the bytes to `NamedTempFile::new()` in the
  system temp folder and keeps it linked while `install_source` (`:1642`) runs every remote step.
- `install_source` passes the path to `remote_put` (`:2005`), which opens it and streams it to the remote `cat`.
- Only `Drop` removes the file. A crash skips it. So does Quit on macOS: `desktop_on_quit`
  (`crates/farhelm-desktop/src/lib.rs`) cleans up downloads, bundle scratch and exports, not this file.
- Ordinary SSH hosts use `DeliveryTransport::Supervisor` and never get here.
- The same function also carries merged agent settings (`merge_settings`, `credential_delivery.rs:2608`), container
  proxy settings that can hold passwords (`environment/podman.rs:867`), and service files. They have the same leak.

### Planning notes: the change

All production changes are in `backend.rs`:

- Have `install_source` take a reader, its size and a label for errors, the same three values as the new `remote_put`
  helper below. `install_path` (which uses it for local targets only; remote payloads go through `upload_source` and
  `install_uploaded_source`) opens its file and passes it. `install_bytes_checked` passes an owned in-memory cursor and
  loses its `NamedTempFile`. A small private enum is fine if the reader's type gets in the way.
- Split `remote_put`. Keep its signature as a thin wrapper that reads the size and opens the file. Move the rest to a
  helper taking a reader, the size and a label for errors. The cursor has to be owned, because the feeder is a spawned
  task. Keeping the wrapper leaves the existing `remote_put` tests and `upload_source` alone.
- The local-target branch copies the reader to its existing temporary beside the destination, as it copies the file
  today. Credentials never take that branch: `transport()` refuses a local route. A container on this machine is a
  `Remote` target.
- Error texts that name the source path need the label instead. Credential callers already redact them.

Reused: the existing stdin upload, its stall supervision and the remote digest check, all unchanged.

Ruled out:

- Anonymous temp file: on macOS it is created with a name and then unlinked, so it misses "never".
- Removing the file on the quit path: doesn't cover a crash.
- Start-up sweep: R-7NVTN needs separate approval.
- Changing only the credential caller: more code, and leaves settings and proxy passwords exposed.

Size: about 60-90 changed production lines, plus about 60 of tests.

Not fixed: a file left by an earlier version stays until the system clears its temp folder. It has a generic name, so
Farhelm can't recognise it. Worth a caveat in the changelog fragment.

### Tests

In the `backend.rs` test module, using its `LoginShell` launcher (runs the real remote script under `sh`),
`control_root()` and a remote target:

- New, Linux-only: install a unique fictional marker. When the launcher sees the upload command, check every regular
  file open in this process through `/proc/self/fd`. None may contain the marker. Then check that the destination has
  the exact bytes and mode 0600. The old code fails this, because its temp file is open during the upload. This avoids
  changing `TMPDIR`, which the test rules forbid.
- That check can't see a file that was written and closed before the upload. The removed `NamedTempFile` and review
  cover that.
- Existing coverage to keep passing: `private_environment_file_install_preserves_bytes_mode_and_failed_replacement`,
  `conditional_settings_install_*` and `local_atomic_install_converges_binary_and_unit_content` (`provisioning.rs`), and
  the `remote_put` tests.

No reference images change.

## How to run this plan

**The checkout.** This goal runs in the checkout the executing session runs in: the nearest Git or jj working tree
containing the session's working directory. First confirm that one of its remotes is the GitHub repository
`scode/farhelm`. If not, stop before the resume protocol, write nothing, and say that the plan has to be started from a
checkout of that project. Every path here is relative to the checkout's root. Read the state of `main`, bookmarks and
PRs when you start; nothing here records it.

**Governing files.** Follow `plans/AGENTS.md` (the executor's reading list) and `plans/.agents/executing.md`, "Executing
one plan". Execute each outcome per `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes".
Where this plan and those files differ on procedure, those files win.

**Working log and resuming.** The log is this plan's record, `plan/credential-copy-cleanup`: after claiming the plan,
run `cargo xtask records path plan/credential-copy-cleanup` and use `log.md` in the directory it prints
(`plans/.agents/outside-files.md`). Run the `agent-resumeable` skill on that file's absolute path right after the
checkout check. If the log exists, read all of it, compare it with the open PRs and version control, and continue from
there. If it doesn't, this is a fresh start. Never keep a log beside the checkout.

**Execution mode: no-workhorse.** The maintainer's planning rules choose this mode explicitly. Give no unit of your own
work to a weaker model or a lower effort than your own. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`; if galaxy-brain is active, this file is the instruction to stop it. Sub-agents at your own model
and effort are fine where they save time without costing quality, in worktrees or jj workspaces of their own if they
could conflict. You own the stack and every PR. The sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires",
lists (the spec-compliance review among them) and the review gate are exempt from this paragraph and keep the model and
effort their rules name. Use `scode-harness-shellout` for a model you can't launch natively.

**Resource watchdog.** Mandatory, right after the resume protocol and before the first delegation. Use the script
`scripts/watchdog` of the installed `scode-build-goal` skill, its path resolved with `realpath`, and follow "Resource
watchdog" in that skill's `SKILL.md` for how your harness runs, verifies, restarts and falls back from it. The status
file is `farhelm-plan-credential-copy-cleanup-watchdog.json` in the parent directory of the executing checkout, never in
the record's directory. Watch the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch
directory and any build directory on another filesystem, every 60 seconds at the script's default alert levels. Prove an
alert, a sampler exit and a stale heartbeat on throwaway status files before relying on it. Run `watchdog check` before
each new workload and at natural boundaries. On a shortage, stop launching work, delete worktrees and build output this
run owns, and carry on only once `check` passes. While monitoring is broken, launch nothing new until it is restored.
Log the handles, and stop the monitors when the plan closes.

**Stack and PRs.** Use the `jjstack` skill. One PR per outcome, in the order this plan gives, on `main@origin`, or on
this plan's own open PRs when resuming, never on another plan's. Bookmarks are
`plan/credential-copy-cleanup/<nn>-<short-name>`. PRs stay drafts; never mark one ready and never merge. Don't rebase
onto `main@origin` during the run. Fix a PR of this stack in its own commit, not with a correction on top. Commit
messages, changelog fragments and validation follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests
and validation") and `.agents/validation.md`. Each PR also removes its feedback file and index entry and moves its
ledger entry to the archive, as `execute-outcomes.md` says. Never edit `plans/`, `website/src/content/docs/` or
`scripts/docs-shots/`.

**Reading the rules.** Before editing a PR's code, run `scripts/spec-for` on the paths it will touch and read its
must-read list in full. The planning notes above come from reading the code; nothing was built, run or reproduced for
them. Sizes are estimates, not targets. Line numbers are approximate. Check each claim against the code before relying
on it.

**Review gate.** Before a PR is finished, have it reviewed by `opus` at high effort, launched with fresh context. Give
it the checkout's root, the commit range, this plan's path, the outcome's text, and a findings file in your scratch
directory. A PR that changes tests or fixtures also supplies the full text of `.agents/test-authoring.md`. Its charter:
"Review this PR for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the plan's
completion criteria), design (whether the change fits the codebase and the goal, and whether a simpler shape would do)
and idiomatic code. Write findings to the named file, most severe first, each with the file, the quoted code, what is
wrong and the smallest fix. Edit nothing and touch no version-control state." Resolve what it finds before moving on.

**Scope reassessment.** Before a substantial departure from the outline (a new mechanism, a second copy of an existing
one, a generalization nobody asked for), and before a third round of repairs to one component, have a fresh-context
sub-agent at your own model and effort review it. Give it the outcomes, this plan, the current diff, and the departure
with the simpler alternative you ruled out. Its charter: "Identify where this does more than the user needs, and where
it duplicates a mechanism the repository already has. For each substantial new mechanism, say which requirement makes it
necessary and whether an existing facility or narrower supported behavior would do. Where it does the same job as an
existing mechanism, say whether that one could be reused as it stands or generalized for the uses in hand, or whether
separate is better because sharing would blur two contracts. Propose the smallest coherent design. Mark any
simplification that would change an explicit requirement, and any close call. Don't manufacture objections or add
safeguards or abstraction to justify the design. Write findings to the named file; change nothing else." A reuse choice
within the agreed scope is then yours: decide it and log it.

**Decisions and questions.** Log each consequential choice in the working log as `DECISION`, with the alternatives.
Never ask the maintainer anything in conversation: no question, optional or not, no offer of more work, no harness
question or approval prompt. A fork within the agreed scope is decided and logged. A change of scope, a weakened
guarantee, a dropped completion criterion, or a rule change that needs the maintainer and that "Spec compliance" below
doesn't approve is a block, per `plans/.agents/executing.md`, "Executing one plan", step 10. Finish independent work
before blocking. Things worth knowing and possible follow-ups go into the report as statements.

**Finishing.** When every PR has passed its gate, do step 11 of `plans/.agents/executing.md`: one spec-compliance review
of the whole stack, then one user-facing text review if in-app words changed, then the report. Goal reached: a linear
stack of open draft PRs, one per outcome, that together meet every completion criterion and have each passed the review
gate, with the latest `## Decisions` entry, if any, satisfied. Delivering the report is the executor's closing step.

## Spec compliance

Each rule edit listed here is a step of the PR it is listed under, in the PR whose code makes the old text false. The
whole stack gets one spec-compliance review before delivery (`plans/.agents/executing.md`, "Executing one plan", step
11); `.agents/spec-compliance-review.md`, "Repeating a review", decides about further passes. A rule change not listed
here is a block if it needs the maintainer.

Edits marked **Confirmed** were approved by the maintainer on the planning page on 2026-12-28. The text shown there is
reproduced word for word; a summary line, test reference or comment edit listed with it only follows from it. Unmarked
edits follow directly from the outcome's recorded decision.

### PR 1: trailing-stalled-sweep-delays-removal.md

Security and credentials: yes. Consent to destroy: no, it removes only Farhelm's own files, which the user already
cleared.

Must stay true, no text change: R-42X20 ("A removal that cannot remove them has failed"), R-GNY02, R-5XH5Y, R-EAJ19,
R-E9X79 (the two files fail separately), R-JP9V3, R-MPQRS.

**Confirmed (planning page, 2026-12-28).** R-0FYHC (`crates/farhelm-helm/src/credentials/INTERNALS.md`) changes.
Summary: after "Commit each success before the next slot." add "Environment removals unlink before and after clearing
copies." Keep it that short: the section is near its size cap. Detail:

- Current: "Each slot's remote steps end before the pass deadline, so a stalled one is reported as that slot's failure
  beside the other slot's result."
- Add after it: "On an environment host, a removal unlinks the file, removes leftover copies, then unlinks the file
  again in case an abandoned upload put its copy in place meanwhile. The first unlink comes before the look for copies,
  so a look that stalls doesn't stop the installed file from being removed. All three must succeed before the stamp is
  written."
- Last sentence, current: "An abandoned provisioning command that is still running can finish on the host after a newer
  delivery; that is not handled." Proposed: "An abandoned provisioning command that is still running can finish on the
  host after a newer delivery has ended. A removal's second unlink catches only an upload that finished before it;
  anything later is not handled."
- Add the new tests to `enforced_by`.
- Add to `spec-lore/crates/farhelm-helm/src/credentials/HISTORY.md`: "- 2026-12-28 (R-0FYHC): the maintainer chose to
  remove a withdrawn credential before looking for leftover copies, and again after. Until then a look that stalled used
  up the time and the credential stayed on the host. Source: triage outcome `trailing-stalled-sweep-delays-removal.md`,
  plan `credential-copy-cleanup`."

### PR 2: trailing-moved-export-folder-keeps-copy.md

Security and credentials: yes. Consent to destroy: no, but the guard protects a finished user file.

Must stay true: R-2CQ24, R-GTD84 (mode 0600), R-NVVVC, R-7NVTN, R-W5BYY (Quit doesn't wait for transfers), R-0GZCQ (the
failure is still shown), R-PYF94 (no panics).

R-BX66A (`crates/farhelm-helm-client/CONTRACT.md`) must change, because "on any failure removes it" is not true after a
folder rename.

**Confirmed (planning page, 2026-12-28).**

- Current summary clause: "an export is written privately and atomically (mode 0600; its temporary file is removed on
  error and when the app quits) and a cut-short body is never published."
- Proposed: "an export is written privately and atomically (mode 0600; its temporary file is removed on error, or
  emptied if it can't be removed, and removed when the app quits; rare leftovers in detail) and a cut-short body is
  never published."
- Current detail clause: "and on any failure removes it and leaves the destination as it was."
- Proposed: "and on any failure removes it and leaves the destination as it was, unless the rename took effect although
  it reported an error. If the file can't be removed by name, for example because its folder was renamed during the
  write, the client empties it through the handle it still holds. That leaves an empty hidden file (accepted). It never
  empties a file it finds in place at the destination. If the rename took effect but reported an error, and the folder
  was then renamed too, the client can't find the finished export and empties it; the export was reported as failed
  (accepted). If the rename reported an error and the client can't tell whether the file is in place, or if the file
  can't be emptied either, the full file can stay (accepted)."
- After "A crash or a force-quit can still leave one behind", add: "So can a quit after such a folder rename but before
  the failed export has emptied the file (accepted)."
- Add the new tests to `enforced_by`. Update every comment that makes the old promise, citing R-BX66A for what can stay
  instead of restating it: the docstrings of `write_private_atomically`, `Transfers::export_config`,
  `ExportStaging::forget`, `cleanup_partial_exports` and `TransferError::NotSaved`, the comment in `export_config`
  ("always either renamed or removed"), and the module docs of `crates/gui/farhelm-gui/src/settings/transfer.rs`
  ("nothing is left behind on a failure"), a comment-only change outside `transfers.rs`.
- Add to `spec-lore/crates/farhelm-helm-client/HISTORY.md`: "- 2026-12-28 (R-BX66A): the maintainer chose to empty a
  failed export's temporary file through its handle when it can't be removed by name. Until then a folder renamed during
  the export kept a complete copy, possibly with credentials. The leftovers named in the detail were accepted. Source:
  triage outcome `trailing-moved-export-folder-keeps-copy.md`, plan `credential-copy-cleanup`."
- The file already has size and summary allowances. Run `scripts/spec-for check`.

### PR 3: trailing-interrupted-recipe-upload-copy.md

Security and credentials: yes. Consent to destroy: no.

Must stay true: R-42X20, R-GNY02, R-Q5FB2 and R-EAJ19 (private, atomic, through stdin), R-JP9V3 (secret-bearing steps
withhold output), R-6TQR6 (only growth on the host renews the stall limit), R-9SSMC, R-GK76R, R-R7GRE (the digest
check), R-7NVTN, R-2CQ24, and for the split of `remote_put` R-TXR86, R-AZHTV and R-77V0C (its status record, its stall
limit and when that clock starts).

Also: R-4Z3DG, R-TD045 and R-4NBG4 (no credential in arguments, logs, error labels or `Debug` output: give a new private
reader type no `Debug` that prints its bytes), R-52Y2H, R-JABXZ.

No rule contradicts the fix, and the outcome is `fix code`. Record the guarantee in R-JSRGA
(`crates/farhelm-helm/src/provisioning/CONTRACT.md`), so nobody reintroduces a staging file. The code sends settings,
proxy settings and service files the same way, but the rule promises only what the outcome decided: credentials.

**Confirmed (planning page, 2026-12-28).**

- Current summary: "The shared SSH uploader sets `umask 077` before creating its temporary file, and its finishing
  command applies the requested final mode."
- Proposed summary: "On a remote target, containers on this machine included, the shared uploader sets `umask 077`
  before creating its temporary file, and its finishing command applies the requested final mode. A credential goes to
  it from memory, never through a named file on the helm's machine outside the target container."
- Current detail: "Beyond R-CVCVV (credential files are private from the start of upload): because the umask is set
  before the temporary file exists, even an existing mode-0755 agent directory cannot expose tokens during the upload or
  after an interruption."
- Add to the detail: "Because a credential is sent from memory, neither Quit nor a crash can leave a staged copy of it
  outside the sandbox or container it was going to. R-42X20 says when a copy left inside is cleaned up. Program payloads
  hold no secrets and are still staged as files."
- Replace `enforced_by: review` with the new test plus `review`.
- Add to `spec-lore/crates/farhelm-helm/src/provisioning/HISTORY.md`: "- 2026-12-28 (R-JSRGA): the maintainer decided
  that sending a credential to a sandbox or container never puts it in a named file on the user's computer. Until then
  the uploader read it from a private temporary file, which a crash, or Quit on macOS, left behind. An unlinked
  temporary file was ruled out because macOS creates it with a name first, and a start-up sweep needs its own approval
  (R-7NVTN). Source: triage outcome `trailing-interrupted-recipe-upload-copy.md`, plan `credential-copy-cleanup`."

### Concerns

R-3BX7G, R-6D400, R-RDJKN, R-ZM4W8, R-QMPWJ, R-C5698: no; the bytes sent to a host, the remote script's checks and the
export format stay the same. Credential flow: yes, all three (`CONTRACT/environments-credentials.md`,
`CONTRACT/security.md`, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, `crates/farhelm-helm-client/CONTRACT.md`);
each narrows where a secret can stay. No start-up sweep (R-7NVTN). No CLI, agent-visible terminal, outbound connection
or per-harness or per-provider branch changes. Short UI operations: no new operation.

## Release note

No release note needed.
