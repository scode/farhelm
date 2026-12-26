# Restart and teardown follow-ups

Six small follow-ups from two landed plans, built as one stack of six PRs. This file is written for the session that
executes it, which has none of the planning conversation.

## Goal

Make Restart and Delete tell the truth in four cases where they do not today, run existing Mac process tests
automatically, and use one name per agent for its conversation identifier in refusals:

1. Restarting a Grok session no longer fails its version check because something the login shell started prints into the
   answer.
2. An ordinary Restart refuses, before it stops anything, while Farhelm is still retrying a failed read of a newer
   conversation report for that session. Today it stops the newer conversation and resumes the older saved one.
3. The existing unit tests of process tracking and cleanup run in the automated macOS checks.
4. A Delete that fails after it stopped the session's processes still says which Podman containers could not be
   confirmed stopped, and how to check them.
5. On Linux, when only another user's program (such as `sudo`) keeps a session's systemd scope alive, Delete closes the
   session's terminal first and then checks again, instead of refusing until the user quits the agent by hand.
6. A refused conversation identifier is called what that agent's field is called: "session ID" for Goose and OpenCode,
   "session file path" for Pi and OMP, "conversation ID" for the rest.

### Acceptance criteria

- **Grok version check.** A program the login shell leaves running, printing without pause, cannot change the result of
  the check, and neither can startup files that print anything, a NUL byte included. The strict version parser, the 4096
  byte limit, the exit-status check and the existing time limits (10 seconds for startup, 5 for the program) are
  unchanged, and programs the login shell started are neither waited for nor killed when `grok --version` ends normally.
- **Restart during a failed-read retry.** A plain Restart, and a **Restart with…** that names no conversation, is
  refused with a conflict before anything stops while a failed read is inside its one-minute retry window. A **Restart
  with…** that names a conversation goes ahead. A report waiting for another reason, with no time limit on it, never
  causes this refusal. Refusals about the session's launch or offer that waiting cannot cure still win; checks of the
  host, such as the working directory or Grok's version, come later. Once the read works, the window ends, or the
  waiting report is gone, Restart behaves as before.
- **macOS checks.** The tests under `procs::` and `service::sweep::` in `farhelm-supervisor` run in both the release
  gate's macOS job and the focused `uninstall-macos` CI job, through the recorder, and both validation lists say so.
- **Podman warning on a failed Delete.** Whatever step fails after the processes were stopped, the failure message
  carries the full warning (container details and how to check them), and the session that was kept has the warning in
  its notifications. The one exception is a Delete that is destroying the session's environment, which records no
  session notification.
- **Linux Delete blocked by another user's process.** Delete closes the terminal before deciding only when the user
  manager answers, every scope that failed is confirmed still loaded, and the sweep found nothing wrong except other
  users' processes. It succeeds only when both those processes and every such scope are then confirmed gone. If a
  process remains, the failure names it and says how to end it. If the user manager cannot answer, or a process could
  not be inspected, Delete refuses before closing anything, as today.
- **Identifier names.** One exhaustive source in `farhelm-proto` supplies the names; errors add "path" to a session
  file's. Refusals agree across **Restart with…**, new sessions and the command line whenever the request says which
  agent it is for. An agent's create that names no `--agent` is checked before the agent is known, and that check keeps
  saying "conversation ID or session file path". The on-screen field for Pi and OMP still reads "Session file".
- `TODO.md` no longer has the six entries, and every rule under `### Must change` below is edited in the PR that makes
  its old text false.

## Requirement sources

Three kinds of requirement are kept apart here. When they pull in different directions, the maintainer's words win over
the planner's choices, and the module spec tree stays authoritative over this file except where `### Must change`
changes a rule.

### The maintainer's request, word for word

The six `TODO.md` entries, all in the `## Plan follow-ups` bucket:

> - **Isolate Grok's version check on Restart from login-shell background output.** Capture Grok's version-check output
>   on its own channel after login-shell startup finishes so background programs started by the login shell cannot mix
>   stray text into it and cause repeated false Grok 2.x refusals on Restart. Keep the strict version parser, size
>   bound, exit-status check, and existing timeouts rather than loose regex matching or caching the shell environment.
>   From plan `restart-finds-the-conversation`.

> - **Refuse an ordinary Restart while Farhelm is still retrying a failed read of a newer conversation.** When you press
>   ordinary Restart (without picking a specific conversation under Restart with…), refuse before stopping the agent if
>   Farhelm is still retrying a failed read of a newer conversation report for that session, instead of quietly stopping
>   the new conversation and resuming an older saved one. Scope the refusal to failed-read retries within their bounded
>   retry window so an un-timed waiting report cannot block Restart indefinitely. From plan
>   `restart-finds-the-conversation`.

> - **Run existing process-tracking and cleanup unit tests in automated macOS CI checks.** Add `farhelm-supervisor`'s
>   existing `procs::` and `service::sweep::` unit tests to the automated macOS checks in `.github/dist-build-setup.yml`
>   and `.github/workflows/ci.yml` (`uninstall-macos`), updating `.agents/validation.md` and `.agents/run-all-tests.md`
>   in the same change, so future changes to Mac process tracking are tested automatically without building privileged
>   multi-user CI infrastructure. From plan `agents-start-behind-wrappers`.

> - **Check Linux `sudo` Delete order and close the terminal first only when another user's process blocks the scope.**
>   Verify on a Linux systemd host whether a `sudo`-wrapped agent keeps a session's systemd scope alive until its
>   terminal closes. If it does, have Delete close the session's terminal first only when another user's process
>   (`OutOfReach`) is confirmed as the reason the session group stayed alive (never when the user manager cannot answer
>   or process inspection failed), then re-verify that both the surviving process and the session group are gone before
>   deciding whether Delete succeeded or failed — naming the surviving process and how to end it if it still remains. If
>   Linux already stops such sessions cleanly, change nothing. From plan `agents-start-behind-wrappers`.

> - **Preserve unconfirmed Podman container-stop warnings whenever Delete fails.** Whenever Delete fails after stopping
>   a session's processes — whether because of a surviving `sudo` program, a terminal that would not close, or another
>   teardown failure — preserve and report any unconfirmed Podman container-stop warning alongside the failure,
>   including the container details and instructions for checking it (matching Stop, Restart, and tab close), since a
>   later Delete retry cannot rediscover the container once the first attempt ended `conmon`. From plan
>   `agents-start-behind-wrappers`.

> - **Use each agent's own identifier field name in validation errors.** Draw each agent's identifier field name —
>   "session ID" for both Goose and OpenCode, "session file path" for Pi and OMP, and "conversation ID" for the
>   remaining agents — from one shared source so validation errors match the field labels across **Restart with…**, new
>   sessions, and the command line. From plan `agents-start-behind-wrappers`.

### Decisions the maintainer made at planning

Do not reverse these silently.

- **Implement the Linux Delete fallback directly and update `R-TMNM3`.** This replaces the entry's "verify first" and
  "change nothing" conditions. The new path is dormant on hosts that already retire such scopes cleanly, and an
  unattended executor should not need passwordless `sudo`. Do not run a live `sudo` check and do not wait for one; test
  with the fake scope manager and simulated survivors, and say in the report that no live check was made.
- **Keep "Session file" as the on-screen label for Pi and OMP**, so `R-QD59H` stays as it is, while the names used in
  validation errors come from one shared source.
- **Every spec update that follows from this plan is authorized.** That covers every edit listed under
  `### Must change`.
- **Execution mode:** no-workhorse, chosen explicitly (see "Execution mode").
- **Review gate:** Opus at high effort (see "Review gate").
- **Release note:** none needed.
- **Dependencies:** none. This plan does not wait for another plan's work to be on main.

### Binding repository constraints

- Per-harness behavior goes through exhaustive matches with no wildcard, in the places the harness map in
  `crates/farhelm-supervisor/src/agent_kind/mod.rs` names (`AGENTS.md`, "Code rules"; `R-48XTJ`).
- `.github/workflows/release.yml` is generated and never edited by hand. Read `releasing/AGENTS.md` before touching
  `.github/dist-build-setup.yml` or the generated file.
- A change to either workflow updates `.agents/validation.md` and `.agents/run-all-tests.md` in the same PR
  (`AGENTS.md`, "Tests and validation").
- Regular PRs do not edit user-facing docs pages (`website/AGENTS.md`, "Regular changes do not edit docs pages").
- `AGENTS.md`, "Instructions by path", names more files to read before touching a path. Follow it for every path below.

### Planner's implementation choices

These are proposals with reasons, open to challenge by a reviewer and to a routine, logged decision by the executor:

- The order of the six PRs. The Podman PR comes before the Linux Delete PR so that the error carrier exists before
  Delete gains a second reason to go on past a failed sweep.
- A private FIFO, held open by the supervisor, as the Grok check's own channel.
- Reusing the existing per-session retry record, with a cleanup of stale entries, to recognize a failed-read retry.
- A small error type that carries both the Podman report and the cause of a failed cleanup.
- Extending the existing "other users' processes survived" error with the scopes they block, rather than adding a second
  error type for Delete.
- One naming method on `LaunchHarness`.

## Implementation outline

Everything here extends existing code. There is no wire message, protocol version, database schema or stored file format
change, no new subsystem and no new persistent state. Expect roughly 300 to 450 lines of product code apart from tests.
Function names below are the reliable pointers; find them by name, since main moves.

### Grok's version check (PR 1)

**Today.** `check_grok_restart_version` in `crates/farhelm-supervisor/src/launch.rs` runs a small `sh` fragment through
the user's interactive login shell. The fragment prints a NUL byte when startup is over and then execs `grok --version`.
`GroupChild::finish_after_marker` in `crates/farhelm-supervisor/src/bounded_command.rs` reads the shell's stdout and
keeps what follows the NUL. A background program started by the shell's startup files holds the same stdout, so its text
lands in the kept part and the strict parser refuses.

**Reuse.** `check_grok_restart_version` is the only production caller of `finish_after_marker`, so change that function
in place instead of adding a sibling. Keep its single-stream loop with its three arms (exit, deadline, read) and their
order. It takes the channel to read as an argument (anything that is `AsFd + AsyncRead + Unpin`) and `read_waiting`
takes `impl AsFd`. `GroupChild::spawn` always pipes stdout today and overrides whatever the command had set, so it needs
a narrow way to send stdout to the null device for this caller. Leave every other caller's behavior alone.

**Mechanism.**

1. Create a FIFO with mode 0600 inside a temporary directory with mode 0700, outside Farhelm's state directory and
   removed when the check returns. Take its path with `to_str()`. If the directory or the FIFO cannot be made or opened,
   or the path is not UTF-8, the check fails with a `GrokCheckFailure` of its own. Its text says that Farhelm could not
   set up the version check in the host's temporary directory, and names the path (undecodable bytes replaced) and the
   cause. It does not use the text that asks for Grok 2.x (`R-0GZCQ`, `R-039HR`).
2. Open the read end non-blocking, then immediately open a write end in the supervisor and hold it, unused, until the
   check returns. Without it the reader could see end-of-file before the fragment opens the FIFO.
3. Start the login shell with stdout and stderr on the null device. Startup output and background programs then have
   nowhere to interfere, and cannot block on a full pipe.
4. Pass the FIFO's path to the fragment as its fourth argument:
   `cd "$1" && export PATH="$2${PATH:+:$PATH}" && exec >"$4" && printf '\000' && exec "$3" --version`.
5. Read the FIFO with the changed `finish_after_marker`: the NUL switches from the startup limit to the program limit,
   the leader's exit ends the run, what is still in the FIFO is read without waiting for more, and output over the limit
   kills the group at once.

A FIFO is chosen over an extra inherited descriptor because background programs of the shell would inherit that too, and
over a plain file because a file would not enforce the byte limit while the program runs. It works the same in bash, zsh
and dash, and in unit tests where the current executable is the test binary.

### Restart while a failed read is being retried (PR 2)

**Today.** `restart_session_named` in `crates/farhelm-supervisor/src/service/core.rs` calls `capture_pass(true)`, which
judges the waiting reports. If a report's process or conversation file cannot be read,
`Supervisor::retry_failed_report_read` in `crates/farhelm-supervisor/src/service/report_files.rs` has the report put
back, and Restart carries on with the older stored conversation.

**Reuse.** The `report_retries` map already records, per session, when the first failed read happened
(`ReportRetry::first_failed_read`) and that window is `READ_RETRY_WINDOW`. Do not use `drain_before_bulk_replace`: it
also refuses for waits with no time limit, which the request rules out.

**Mechanism.**

- Add `has_active_failed_read_retry(&self, id: &str) -> bool` beside the retry code. It is true when the session's
  `first_failed_read` is set and less than `READ_RETRY_WINDOW` old.
- Clear stale entries. After a pass of `apply_report_files` that listed the reports directory, or found that it does not
  exist, remove the retry entry of every session in `entries` whose own directory did not answer `Disposition::Retry`.
  That covers a drop directory that is empty or was deleted from outside. Do not clear anything when the listing failed
  for another reason or the pass did not run.
- Refuse in Restart, only when no conversation was named, with `ErrorKind::Conflict`, before anything stops.

**Order of the checks.** Waiting must be the answer only when waiting can help. The new check comes after
`capture_pass(true)` and after these refusals, which waiting cannot cure: `require_active_launch`, the expected-launch
comparison, `restart_compatibility_refusal`, the bulk check, `continues_no_conversation`, `restart_with_refusal` for a
Restart with another launch, and the offers `NoConversationReporting` and `NoResumeCommand`. It comes before
`unverified_resume_refusal` and the `NotCaptured` refusal, so that a Grok session whose unread replacement already
withdrew the old offer (`R-WAVPT`) hears that Farhelm is still trying rather than that no conversation was found. In
today's code the `unverified_resume_refusal` check sits before `restart_with_refusal` and before the offer's own reason,
so the permanent cases have to be evaluated ahead of it; do that without changing which refusal any other case gets. The
later checks of the program, the working directory, stop consent, Grok's version and the user manager stay where they
are, after the new check and still before anything stops.

**Wording.** Say what is happening, that nothing was stopped, and what to do next, in words that suit both the app and
the command line. A starting point: "Farhelm couldn't check this agent's latest conversation report and is still trying,
so nothing was stopped. Try again in a minute." (The report may name the conversation already saved, so do not call it
newer.) Only when the stored launch is an agent launch whose harness offers a named conversation, add: "To resume a
specific conversation now, name it in Restart with… in the app." A command launch has no conversation field there
(`R-XF9CS`), and the command line has no such option (`R-JB9SF`). Do not tell the user to refresh the session: sessions
have no refresh, which `review_feedback_queue/restart-refusals-address-programs.md` records as a defect of the
neighboring refusals. Those other texts are not part of this plan.

### macOS checks (PR 3)

- `.github/dist-build-setup.yml`, step "Validate standalone uninstall on macOS": add one recorded nextest command that
  reuses the step's `"${shared[@]}"` selection, so nothing extra compiles, with the selection name
  `macOS process tracking and cleanup tests` and the filter
  `package(farhelm-supervisor) & kind(lib) & test(/^procs::|^service::sweep::/)`. The comment above says there are three
  nextest commands; correct it.
- `.github/workflows/release.yml`: regenerate with `python3 releasing/generate-workflow.py`.
- `.github/workflows/ci.yml`, job `uninstall-macos`: run the same tests through `scripts/record-test-run.py`, and drop
  `procs::tests::finished_exiting` from the "managed supervisor record tests" filter, since the new command runs it.
  Move or reword the comment there that explains the dropped filter.
- `.agents/validation.md` and `.agents/run-all-tests.md`: both describe the old filter and what each macOS job runs.
  Correct them.

### Podman warnings on a failed Delete (PR 4)

**Today.** In `finish_teardown_steps` (`crates/farhelm-supervisor/src/service/teardown.rs`) the Podman warning reaches
the user only on success. On a failure it is dropped, or reduced to a bare count by the `Display` of `Reaped`.

**Reuse.** `Reaped::podman_notice()` already has the full text, and `Supervisor::notify_podman_cleanup()` already
records it for Stop, Restart and tab close.

**Mechanism.**

- In `crates/farhelm-supervisor/src/service/sweep.rs`, replace `error.context(report)` at the end of
  `reap_process_tree_with_sweep` with a small error type, `ReapError { reaped: Reaped, cause: anyhow::Error }`, whose
  `source()` is the cause. Add `take_reaped(result) -> (Option<Reaped>, anyhow::Result<()>)`, which separates the two.
  Teach `Reaped::from_result` to find the report in it. `stop_live_agent` in the same file, which Stop and Restart
  share, looks for the report with its own `error.downcast_ref::<Reaped>()`, which would no longer find it. Make it use
  the same lookup, or a failed Stop or Restart silently loses the notification it records today. The new type's
  `Display` keeps today's words, so callers that print the whole chain (Stop, Restart, tab close) say exactly what they
  say now.
- NOTE: `anyhow`'s `downcast` looks at the error itself and its context layers, not through `source()`. Delete looks for
  `OutOfReach` by downcast, so it has to call `take_reaped` first and downcast the detached cause.
- Call `take_reaped` before the `delete_sweep_survivors` test seam is applied, so that the seam cannot lose the report.
- Attach the warning in one place. Everything after the cleanup runs in one block that returns a `Result`; on an error,
  with a warning present, the code around it does two things, outside the `attachments` lock:
  1. It attaches the full warning to the returned `TeardownError`, always. `teardown_failure_message` in
     `crates/farhelm-supervisor/src/service/handlers.rs` appends it after the reason for the failure. That includes a
     Delete that is destroying its environment, matching what a successful one returns; the helm drops the reply's
     warning then (`R-RZNNN`).
  2. It calls `notify_podman_cleanup`, except for `CheckoutDisposition::Abandon`, where the session is about to go away
     with its environment and nobody could read it.
- Correct the module comment about `NotificationKind::PodmanStopFailed` in
  `crates/farhelm-supervisor/src/service/notifications.rs`.

### Linux Delete blocked by another user's process (PR 5)

**Today.** When a scope is still loaded after SIGKILL and the sweep finds only other users' processes, both faults are
flattened into one text error. Delete no longer sees `OutOfReach`, refuses before it closes the terminal, and the
program that would have ended with the terminal keeps the session undeletable.

**Reuse.** `OutOfReach` already means "nothing else went wrong", and Delete already ends the hosts and looks again when
it gets one. Extend it; do not add a parallel type.

**Mechanism.**

- Make `kill_scope_with_grace` say which kind of failure it had. "Still loaded" means that the last existence check of
  `confirm_scope_gone` answered yes, whatever the kill commands reported before (they are advisory, and killing a scope
  that holds another user's process can fail). A last check that errored is a manager failure.
- `OutOfReach` gains the list of blocked scopes. `reap_process_tree_with_sweep` returns it with that list only when all
  of these hold: the user manager is usable; every scope that failed is "still loaded"; the sweep itself returned
  `OutOfReach`, which already means no inspection error; and this was not a scope-only cleanup. Everything else keeps
  today's flattened error, which refuses before the hosts are touched.
- `OutOfReach::confirm_gone` takes the scope manager. After the hosts have ended it polls the processes and asks
  `scopes.exists(unit)` for each blocked scope, all under one `KILL_GRACE` deadline. Do not call `confirm_scope_gone`:
  its bound is shorter and its message speaks of a SIGKILL. A process that remains is the error again, naming the
  process and how to end it. If the processes are gone but a scope is still loaded or cannot be checked, the error names
  the scope.
- `Stop`, `Restart` and tab close treat the error as the unconfirmed cleanup it is, as they do now. Their message must
  still mention the scope.
- In `finish_teardown_steps`, pass the scope manager to `confirm_gone`.
- The existing test `another_fault_beside_a_foreign_survivor_is_an_ordinary_sweep_error` uses a fake whose scope stays
  loaded, which is now the supported case. Change its second half to a manager that cannot answer, and add a companion
  for the supported case.

### Identifier names (PR 6)

**Today.** The launcher's private `conversation_name` in `crates/gui/farhelm-gui/src/launcher/request.rs` knows each
agent's name for its conversation. `validate_launch_conversation` in `crates/farhelm-proto/src/conversation.rs` does
not, and says "conversation ID" for Goose and OpenCode.

**Mechanism.**

- Move the match into `farhelm-proto` as one exhaustive method,
  `LaunchHarness::conversation_field_name(self) -> &'static str`, a `const fn` with no wildcard arm and the same Clippy
  guard. It returns "session file" for Pi and OMP, "session ID" for Goose and OpenCode, and "conversation ID" for every
  other harness.
- The launcher uses it for its label and sentences, and the duplicate match goes away.
- `validate_launch_conversation` takes the name from it for every agent. For agents whose conversation is not a file it
  uses the name as it is. For files (chosen by the existing `named_conversation_is_file`) it adds "path", which gives
  "session file path", and builds the leading-tilde message from the same name. The path-sized limit and the refusal of
  a leading tilde stay. That is why no second exhaustive match is needed.
- `validate_named_conversation` keeps "conversation ID" and its 128 byte limit: it is part of the public custom-agent
  contract.
- `validate_selector_for_any_agent` keeps "conversation ID or session file path", for a check that cannot tell the
  agent. The supervisor's check of an agent's create or spawn (`validate_agent_verb` in
  `crates/farhelm-supervisor/src/service/handlers.rs`) runs before the helm's and always uses it today, so most refusals
  on the command line never name the agent's own field. When the request's flags name the agent (`edits.agent`), use
  `validate_launch_conversation` there instead: flags override templates (`R-HVVWM`), so that agent is final. Otherwise
  a template or the model may still decide the agent, and the general check stays. The helm's own check does not change.
- Point the harness map in `crates/farhelm-supervisor/src/agent_kind/mod.rs` at the new method.

## Scope reassessment

Before implementing a substantial departure from the outline above, get a fresh-context review of it, at your own model
and effort. A new parser, installation registry, recovery protocol or compatibility layer can signal such a departure,
and so can a new mechanism that does the job of an existing one, or a generalization the outline did not plan. These are
examples, not a blacklist. Repeated corrective reviews of the same component also call for reassessing whether it is
needed before another repair round. Use an existing review or a sub-agent's report where it can answer the question,
rather than scheduling periodic reviews or reviewing every helper.

Give the reviewer the maintainer's request and decisions, this outline, the current diff, and the proposed departure:
what changed, why it is necessary, and which simpler alternative was ruled out. Name the private file its findings go
to, in your scratch directory, and give it this charter in full:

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

A close reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within the
agreed scope: decide it after the reassessment and log it as a DECISION. A material scope expansion, a weakened
guarantee or an omitted required behavior follows "Forks and blocks" below. Give sub-agents bounded units within the
outline; unapproved new mechanisms are outside their task. If a sub-agent finds in the middle of a unit that it needs
one, it leaves that part unimplemented and reports the dependency, with its checks and unfinished work stated honestly.

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or
jj workspace that contains the session's working directory; a `.git` file counts as well as a `.git` directory. If the
nearest one is something else, do not try an enclosing one.

Your first action is to confirm that one of the checkout's remotes points at `scode/farhelm` on GitHub. If none does,
stop before the resume protocol, write nothing, the log included, and say that the goal has to be started from a
checkout of the project. "The checkout" below always means the checkout the executing session runs in, and every project
path in this file is relative to its root.

Run commands from that root. Under Claude Code, `AGENTS.md`, "Claude Code shell commands", governs every command you
compose, including those in prompts to sub-agents.

## Working log and resuming

The working log is this plan's record, `plan/restart-and-teardown-follow-ups`. After claiming the plan, run
`cargo xtask records path plan/restart-and-teardown-follow-ups` from the root of the checkout. It prints the record's
directory, and `log.md` in that directory is the log. `plans/.agents/outside-files.md`, "Files outside the repository",
has the details, including when records are pushed.

Right after the checkout check, invoke the `agent-resumeable` skill on that `log.md`, using the path the command
printed. What it means here:

- If `log.md` exists, an earlier session started this work. Read all of it and the record's `notes/`, compare them with
  the open PRs and the version-control state, and carry on from there. GitHub is authoritative for what was pushed. The
  resume check in `plans/.agents/executing.md`, "Executing one plan", step 7, applies.
- If it does not exist, this is a fresh start.

Never create a log beside the checkout. Write major design decisions into the log as they happen, each marked DECISION
with the alternatives considered, above all those that could reasonably have gone another way. The maintainer will ask
for them later, and an unlogged decision is a hidden one.

## Execution mode

No-workhorse, by the maintainer's explicit choice:

- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`, at any point. If galaxy-brain is already
  active when this run starts, this file is the maintainer's express instruction to stop it.
- Do not send any unit of your own work to a weaker model or a lower effort than your own.
- Sub-agents at your own model and effort are allowed, and worth considering when they would finish sooner without
  costing quality. That is your judgment. Agents that might conflict can work in separate worktrees or jj workspaces,
  placed as `AGENTS.md`, "Agent scratch space", says, whose results you merge back. You own the stack and every PR.
- A sub-agent whose model is not available natively is launched through the `scode-harness-shellout` skill.

These sub-agents are required, or allowed for, by `plans/AGENTS.md`, "Sub-agents this file requires", and are exempt
from the rule against delegating:

- the resume check, on your own model;
- the cold read of a Blocked question, and the cold read of the report, on your own model;
- the spec-compliance review, on your own model, one per shard when the routing splits;
- the final user-facing text review, on the fixed model that `.agents/user-facing-text-review.md` names.

The review gate runs at the model and effort demanded below, and scope reassessment runs at your own. Every sub-agent
prompt names the files that govern its task and tells it to read them in full first; it gets a subdirectory of your
scratch directory.

## Resource watchdog

Right after the resume protocol, and before the first delegation, start the resource watchdog and act on what it says
for the rest of the run. This is mandatory. Unattended runs fan out agents and worktrees, each Rust worktree costs on
the order of 1.5 GB of build output, and a full disk or an out-of-memory kill ends a run with no signal beyond a dead
sub-agent. Do not write a watchdog of your own.

**The script.** `scripts/watchdog` in the directory of the `scode-build-goal` skill, a Deno script. Find that directory
through your harness at run time and resolve symlinks, so that it is the same file whichever harness runs the goal. Its
module docs describe the output of each subcommand.

**The status file.** `farhelm-plan-restart-and-teardown-follow-ups-watchdog.json` in the parent directory of the
executing checkout, which `scode-build-goal`, "Placing the files", says how to derive. Never put it in the record's
directory.

**What it watches.** Pass each of these to `sample` as a `--path`: the root of the checkout, the home directory, the
system temporary directory, the directory that holds the status file, your scratch directory, and any worktree or build
directory you later create on another filesystem (restart the sampler with it added). The interval is 60 seconds. Keep
the script's default alert levels: a filesystem under 5 GiB free (or under a quarter of its size, if it is smaller than
20 GiB), or under 10% free while also under 20 GiB; memory, including any cgroup limit, under 10% available while also
under 4 GiB. It reports a shortage once, again each time another quarter is lost, and once on recovery.

**Delivery in Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
`watchdog sample --status <file>` with its `--path` arguments under a second Monitor, both at the maximum timeout of 30
minutes. Every line either prints is a notification, and a quiet sample prints nothing. The observer prints `STALE` once
the status file is two intervals old, which catches a sampler that hangs. Keep the two in step: whenever one is re-armed
or restarted, stop the other and arm both again, observer first, then run `check`. An expiry notice is routine; a
monitor exit is a monitoring failure.

**Delivery in Codex.** Arm `watchdog observe --status <file> --exit-on-event` and then the sampler, with the same
arguments as above, as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load the `skillette`
skill and follow that entry). Then run `check` and keep working. The observer goes first because it relays only events
recorded after it started. The sampler never exits on purpose, so its run wakes the session only if it dies. The
observer exits with status 10 on the first event or when the heartbeat goes stale: acknowledge it, arm a fresh observer,
run `check` and act. After a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that
run's `stdout.log`, and arm a new one. Stop only this session's own runs, through their handles. Wake-ups arrive when
the current turn ends, and only in an interactive session with a connected client; a `codex exec` session uses the
fallback.

**Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
file on a timer, do not lengthen the interval to save turns, and do not count a process-exit notification as delivery of
alerts from a sampler that is still running. Without `deno` there is no watchdog, which counts as a dead monitor:
launches pause until it is installed.

**Verification.** In each session, before starting the real monitors, prove the mechanism on throwaway status files in
your scratch directory with `--interval 5`, run the same way as the real ones: a sampler with `--synthetic-alert`
delivers an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit; and a sampler with
`--stall-after 2`, watched by its own observer armed first, produces `STALE` within two intervals of the sample it
missed. Stop the throwaway runs afterwards.

**Acting on it.**

- A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to act: launch
  nothing new, remove finished worktrees and build caches this run owns, wait for or stop the sub-agent most likely
  responsible, and resume launches only once `check` passes. Never touch another agent's directories or processes. If
  nothing the run owns frees enough, record a blocker in the log and keep launches paused; giving the claim back for a
  disk alert that cannot be cleared is in `plans/.agents/executing.md`, "Executing one plan".
- A monitoring failure (a `STALE` or `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable
  source) pauses new launches until monitoring is restored and `check` passes. Restart a dead or hung sampler, after
  stopping a hung one, so that two never write the same status file. A sampler that dies again before writing a sample,
  or a source still unreadable after a restart, is logged as a blocker and not retried before the next natural boundary;
  launches stay paused.
- A `RECOVERED` or `FRESH` line needs nothing beyond that `check`.
- Run `watchdog check --status <file>` before every new workload launch, and at natural boundaries: a sub-agent
  returning, a PR finished, a handoff.

**Lifecycle.** Record the monitor handles, the status file, the watched paths and the delivery mechanism in the log, and
carry the watchdog's state in every handoff note. If the status file's heartbeat is still fresh when a session starts,
an earlier session's monitors are running: stop them through the handles in the log where that works, otherwise stop the
process whose `pid` the status file names, before starting your own. Ignore callbacks from runs this session did not
arm. A resumed session runs `check` before its first launch, because the sampler does not repeat an alert it has
delivered. Stop your monitors when the plan closes.

## The PR stack

### Discipline

- Use the `jjstack` skill for a linear stack of small, reviewable PRs. Bookmarks are
  `plan/restart-and-teardown-follow-ups/<nn>-<short-name>`, with `<nn>` from `01`.
- The base is `main@origin` as `plans/.agents/executing.md`, "Executing one plan", step 6, sets it up, or this plan's
  own open PRs on a resume. It is never another plan's PRs. Stay on that base: do not rebase onto `main@origin` between
  PRs or before delivery, even if main moves. The landing monitor does the one careful rebase. If you notice that main
  has moved in a way that matters, write it down for the report.
- PRs stay drafts. Never mark one ready and never merge one.
- A PR that needs correcting is restructured, not corrected by a later PR. That goes for all of this plan's open PRs,
  including ones an earlier session built. Code added in one PR and deleted in a later one means the stack is shaped
  wrong.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Never edit user-facing pages under `website/src/content/docs/`, or `scripts/docs-shots/`. The only exception,
  `custom-agent-contract.md`, does not apply here, because the public custom-agent contract does not change. If
  something would be easy to miss for whoever refreshes the docs, a short pointer note in `website/docs-notes.d/` is
  optional.
- Commit messages and PR titles follow `AGENTS.md`, "Conventional Commits". Changelog fragments follow `AGENTS.md`,
  "Changelog fragments". Validation follows `AGENTS.md`, "Tests and validation", and the files it names. The titles
  below are suggestions within those rules.
- Before every push, follow `plans/.agents/executing.md`, "Executing one plan", step 9.
- Small, obvious, unambiguous fixes noticed on the way go into the owning PR (`plans/AGENTS.md`, "Trivial fixes go in
  the work, not the report").

The changelog fragments named below exist at planning time and describe work that had not been released. If a release
has shipped one of them by the time you start, add a new fragment for this plan's change instead.

### PR 1: `fix(supervisor): isolate Grok's version check from shell noise`

Bookmark `plan/restart-and-teardown-follow-ups/01-grok-version-channel`. Implements "Grok's version check" above.

- Code: `crates/farhelm-supervisor/src/bounded_command.rs`, `crates/farhelm-supervisor/src/launch.rs`.
- Tests, in the same files: a background program of the login shell that prints without pause while `grok --version`
  runs; startup files that print a NUL; a flood on the channel ends the run at the limit; a non-zero exit; no marker;
  the startup time limit; the program time limit; a temporary directory that cannot be used gives its own refusal. Pass
  that directory in as an argument; do not change the test process's environment. Existing tests of
  `finish_after_marker` move to the new signature and keep what they prove.
- Spec: `R-XQKAZ`, summary and detail.
- Changelog: amend `releasing/changelog.d/grok-restart-slow-shell.md`.

### PR 2: `fix(supervisor): refuse Restart while a conversation read is retried`

Bookmark `plan/restart-and-teardown-follow-ups/02-restart-read-retry`. Implements "Restart while a failed read is being
retried" above.

- Code: `crates/farhelm-supervisor/src/service/report_files.rs`, `crates/farhelm-supervisor/src/service/core.rs`.
- Tests, in `crates/farhelm-supervisor/src/service/core/tests/report_retry.rs`, each checking that nothing was stopped
  when Restart refuses:
  - a plain Restart and an unnamed **Restart with…** refuse during the window, for a Codex conversation file that cannot
    be read, a pinned process that cannot be read, and an unread Grok replacement;
  - permanent refusals about the launch or the offer win over an active retry: no resume command, and a **Restart
    with…** whose launch does not fit (`R-VE4WN`);
  - a command launch that declares a reporting agent gets the refusal without the sentence about Restart with;
  - a **Restart with…** that names a conversation goes ahead during the window (`R-RG0ME`);
  - a wait with no failed read (`first_failed_read` unset) does not refuse;
  - Restart works again once the read succeeds, once the window has passed, and once the drop directory is empty or
    deleted.
- Spec: `R-BPTZ2` with its entry in `spec-lore/HISTORY.md`, `R-8J5JV`, `R-RG0ME`, `R-ARERC`.
- Changelog: amend `releasing/changelog.d/conversation-report-retry.md`.

### PR 3: `ci: run process tracking and cleanup tests on macOS`

Bookmark `plan/restart-and-teardown-follow-ups/03-macos-process-tests`. Implements "macOS checks" above.

- Files: `.github/dist-build-setup.yml`, the regenerated `.github/workflows/release.yml`, `.github/workflows/ci.yml`,
  `.agents/validation.md`, `.agents/run-all-tests.md`.
- No spec edit and no changelog fragment: nothing changes for users.
- Checks: `python3 releasing/generate-workflow.py --check`, `python3 scripts/check-agents-md.py`, and
  `cargo nextest list -p farhelm-supervisor --lib -E 'test(/^procs::|^service::sweep::/)'` to see that the filter picks
  what it should.
- These tests have not been part of an automated macOS run before, and a Linux machine cannot show that they pass there.
  A test that fails only on a Mac would first show up as a failed release build. So after the push, run the focused
  suite on this PR's bookmark, as `.agents/validation.md` describes for `uninstall-macos`, and read its result. Fix a
  test that assumes Linux in this PR. A failure that shows a real defect in Mac process handling follows "Forks and
  blocks"; do not hide it by narrowing the filter. If the hosted run cannot be started, say so in the report.

### PR 4: `fix(supervisor): keep Podman warnings when Delete fails`

Bookmark `plan/restart-and-teardown-follow-ups/04-podman-delete-warning`. Implements "Podman warnings on a failed
Delete" above.

- Code: `crates/farhelm-supervisor/src/service/sweep.rs`, `crates/farhelm-supervisor/src/service/teardown.rs`,
  `crates/farhelm-supervisor/src/service/handlers.rs`, and the comment in
  `crates/farhelm-supervisor/src/service/notifications.rs`.
- Unit tests in `teardown.rs`, each with a Podman failure present: other users' processes survive; the sweep fails
  another way; a host does not end; a later step fails closed; and a Delete that destroys its environment, which keeps
  the warning in the message and records no session notification. Also pin that Stop, Restart and tab close still print
  the same error text, if no existing test does, and that a Stop, and a Restart of a running agent, whose process
  cleanup fails beside a Podman failure still record the session notification.
- End-to-end test in `crates/farhelm/tests/e2e/scoped_podman.rs`: after a failed Delete, both the error and the kept
  session's notification have the full container details and instructions. Read its output for `SKIPPED`: it needs a
  real systemd user manager.
- Spec: `R-WJ1HG` with its entry in `spec-lore/HISTORY.md`, `R-1E79V`, `R-RZNNN`, `R-3SVK0`, and the manifest of
  `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`.
- Changelog: add `releasing/changelog.d/podman-delete-failure-warning.md`. It covers every way Delete can fail, not only
  `sudo`, for warnings that shipped earlier, so it is an entry of its own.

### PR 5: `fix(supervisor): close the terminal when sudo blocks Delete`

Bookmark `plan/restart-and-teardown-follow-ups/05-sudo-blocked-scope`. Implements "Linux Delete blocked by another
user's process" above. The maintainer decided to build this directly; it is not conditional on a live check.

- Code: `crates/farhelm-supervisor/src/service/sweep.rs`, `crates/farhelm-supervisor/src/service/teardown.rs`.
- Tests in those files, with the fake scope manager:
  - a loaded scope plus other users' processes: the hosts are ended first, and Delete succeeds once both are gone;
  - the process survives the end of its host: Delete fails, names it and how to end it, keeps the session, and keeps a
    Podman warning from PR 4;
  - the process ends but the scope stays loaded, or cannot be checked: Delete fails and names the scope;
  - the manager is unusable, the last existence check errors, or a process cannot be inspected: Delete refuses before it
    ends any host;
  - one scope still loaded and another that could not be checked: refuses before it ends any host;
  - a kill command that reports failure for a scope that is still loaded counts as still loaded.
- Update `another_fault_beside_a_foreign_survivor_is_an_ordinary_sweep_error` as described above. Check that
  `delete_keeps_a_session_when_scope_kill_fails_and_retries` still holds: its sweep finds no other user's process, so
  Delete must still refuse.
- Spec: `R-TMNM3` with its entry in `spec-lore/HISTORY.md`, `R-FYA95`, `R-1P2ZG`, and a new rule in
  `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`. Leave `R-VWAAM` alone; it is about launches without a
  scope.
- Changelog: amend `releasing/changelog.d/sudo-programs-not-reported-stopped.md`, whose sentence limiting the Linux case
  to sessions without a scope stops being the whole story.

### PR 6: `fix: name each agent's identifier in validation errors`

Bookmark `plan/restart-and-teardown-follow-ups/06-identifier-names`. Implements "Identifier names" above and is the last
code PR.

- Code: `crates/farhelm-proto/src/launch.rs`, `crates/farhelm-proto/src/conversation.rs`,
  `crates/gui/farhelm-gui/src/launcher/request.rs`, `crates/gui/farhelm-gui/src/launcher/view/more_options.rs`,
  `crates/farhelm-supervisor/src/service/handlers.rs`, and the map in `crates/farhelm-supervisor/src/agent_kind/mod.rs`.
- Tests: in `conversation.rs`, go over every harness, Pi and OMP included, and check that the refusal starts with
  `conversation_field_name()`, plus that `validate_named_conversation` and `validate_selector_for_any_agent` say what
  they said before. In `handlers.rs`, extend `validate_agent_verb_bounds_a_named_conversation` with Goose, OpenCode, Pi
  and Claude named by flag, and keep its cases without an agent. Extend the existing tests in
  `crates/farhelm-helm/src/launches.rs`, `crates/gui/farhelm-gui/src/launcher/request_tests.rs` and
  `crates/gui/farhelm-gui/src/launcher/view_tests.rs`. No label on screen changes, so GUI goldens should not either.
- Spec: `R-Q5V18`, `R-MT5QX`, `R-XZ82Q`, and a new rule in `crates/farhelm-proto/src/launch/CONTRACT.md`. `R-QD59H`
  stays as it is.
- Changelog: amend `releasing/changelog.d/restart-with-field-name.md`.
- `TODO.md`: see the next section.

### Removing the TODO entries and queued feedback

PR 6, the last code PR, removes all six entries from `TODO.md`'s `## Plan follow-ups` bucket, whole, with their plan
references:

1. **Isolate Grok's version check on Restart from login-shell background output.**
2. **Refuse an ordinary Restart while Farhelm is still retrying a failed read of a newer conversation.**
3. **Run existing process-tracking and cleanup unit tests in automated macOS CI checks.**
4. **Check Linux `sudo` Delete order and close the terminal first only when another user's process blocks the scope.**
5. **Preserve unconfirmed Podman container-stop warnings whenever Delete fails.**
6. **Use each agent's own identifier field name in validation errors.**

They go in the last PR rather than one by one because `plans/.agents/planning.md` says so for plans, which keeps each
entry assigned until the work is complete. Run `python3 -B scripts/todo-picker.py check` afterwards. Do not add TODO
entries; possible follow-ups go into the report.

None of the six entries cites an item in `review_feedback_queue/`, and planning found none that this plan is known to
fix. If a PR does fix one, that PR removes the item, or narrows it when the fix is partial, following
`review_feedback_queue/AGENTS.md`. Two neighbors look related and are not fixed here:
`restart-refusals-address-programs.md` (other refusals' wording) and `grok-launch-refusal-hides-missing-program.md`
(what the Grok check says about a missing program).

## Review gate

Before you finish any PR, have its changes reviewed by one fresh-context agent running `opus` at `high` effort. This is
the maintainer's explicit demand for that model and effort: do not substitute another model, lower the effort, or treat
the review as a unit to pick a model for. Launch it natively if your harness can run that model at that effort, and
otherwise through the `scode-harness-shellout` skill, which owns the launch mechanics. If it cannot be reached after
reasonable retries, that is a block, not a reason to skip the gate.

"Fresh context" means the reviewer starts with nothing from your conversation. It has no other context than its prompt,
so the prompt names the root of the checkout, the commit range or bookmark to review, this plan's acceptance criteria
and decisions, the file its findings go to, and this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Every PR here changes tests or which tests run, so also give the reviewer the full text of `.agents/test-authoring.md`,
as `AGENTS.md`, "Tests and validation", requires. Address what the review finds before moving on: fix it in the owning
PR, or record in the log why a finding is wrong. Finish this gate before a PR's spec-compliance review, so that code
fixes do not invalidate that review.

## Forks and blocks

You run unattended. Nobody is reading your conversation, so a question asked there is never answered. Never ask the
maintainer anything in conversation: no question tool, no request for approval, no offer of extra work, no menu of next
steps, and no turn that ends waiting for a reply. Every fork goes one of two ways:

- **You decide it.** Routine choices within the agreed scope are yours. Take the option that best fits this plan, its
  Decisions and the specs, log it as a DECISION with the alternatives, and carry on. You may also remove machinery the
  planner proposed when the requested behavior and the repository's constraints still hold without it.
- **You block.** A material expansion of scope, a weakened guarantee, an omitted required behavior, or a rule change
  that needs the maintainer and is not covered here is theirs to decide. A review finding or a log entry does not
  authorize it. First finish the independent work that is authorized, without claiming the rest is done. Then follow
  `plans/.agents/executing.md`, "Executing one plan", step 10: push what is consistent, write the question, have it
  cold-read, and run `queue block`.

Things the maintainer should know, optional ideas and possible follow-ups are neither. Write them into the report as
statements. An optional idea is never a reason to stop, ask or block.

A `## Decisions` entry added to this plan later wins over anything here that it contradicts. If one reduces the scope,
drop the excluded code and checks instead of keeping them as hidden requirements.

## Done criterion

The goal is achieved when every PR of the stack exists as an open draft and has passed its review gate, the stack
together meets the acceptance criteria, and the latest `## Decisions` entry, if there is one, is satisfied. Merging is
not part of it.

Delivering is your closing step after that, not part of the goal: the whole-stack spec-compliance review, the
user-facing text review (this plan changes refusals and error text, so it runs), and the report, all as
`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12, describe. The report says that the Linux Delete
fallback was tested with fakes and not against a real `sudo`, what the hosted macOS run showed, and that an agent's
create without `--agent` still gets the general words "conversation ID or session file path".

## Spec compliance

Planning reviewed this work against the module spec tree. The lists below are what the reviewers found, joined, with the
maintainer's answers applied.

During execution, `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, say when the spec-compliance
review runs: on each PR that qualifies, and on the whole stack before delivery. `.agents/spec-compliance-review.md`,
"Repeating a review", alone decides whether a fix needs another pass. Verified local corrections to text and specs do
not restart ordinary code review, scope reassessment, or runtime checks they do not affect.

A rule change that is not listed under `### Must change` and that meets `.agents/spec-compliance-review.md`, "Rules that
need the maintainer", is a block. Any other unlisted rule change the work needs is made in the same PR and reviewed on
its merits.

### Must honor

- **Root `INTERNALS.md`:** `R-48XTJ` (exhaustive match over harnesses, no wildcard, the harness map updated), `R-STXSN`,
  `R-F64VS`, `R-SMCM7`, `R-4DGJ9` (do not alter maintainer-confirmed rules such as `R-QD59H` beyond what is approved
  here, and reconcile the detailed contracts of a confirmed rule that does change), `R-S6GA7` (Restart and Delete are
  tasks the supervisor owns), `R-R73TB` (the conflict is an explicit translation), `R-AZJV7` (bounded polling by process
  ID and start time, no stored bare process IDs), `R-CH45P`, `R-NVVVC`, `R-7NVTN` (the FIFO's directory goes away on
  return; no startup sweep and no lock between processes), `R-CWTPV`, `R-JZ3D1`, `R-6HKFY`.
- **`CONTRACT/global.md`:** `R-0GZCQ`, `R-KJ5VF` (concrete errors the user can act on, alike across Restart, Delete and
  validation), `R-3EAYV` (Bash and Zsh both work), `R-039HR` (the FIFO's path is checked, never converted), `R-6HYTC`,
  `R-0T985` (private modes on the FIFO and its directory; the Unix account is the boundary for other users' processes),
  `R-569FE`, `R-DCCV6`, `R-2N1JJ`, `R-765KA`.
- **Product parts:**
  - `CONTRACT/sessions-restart.md`: `R-75ND8`, `R-3XDE5`, `R-SMPC8`, `R-S249S`, `R-816JY`, `R-K9YVJ`, `R-6HGQG`.
  - `CONTRACT/session-creation.md`: `R-QD59H` (unchanged, by the maintainer's decision), `R-06JRG`, `R-8P0EV`,
    `R-2H1PS`, `R-ANCKG`, `R-CY72P`, `R-G0SAA`, `R-Q8HQG`.
  - `CONTRACT/process-cleanup.md`: `R-6EZDQ`, `R-TC54G`, `R-91B8Y`, `R-CEY1Z`, `R-YQ043`, `R-V41AF`, `R-VWAAM` (about
    launches without a scope; leave it untouched), `R-EWWP0`, `R-WTDKM`, `R-S3YVB`, `R-A55V1`, `R-A2RY0`, `R-M2CHK`,
    `R-2S528` (a vanished working directory is named).
  - `CONTRACT/sessions-delete.md`: `R-K3WPG`, `R-W1MDY`, `R-1N89H`, `R-CP3RF`, `R-QV14R`, `R-5ZTSZ`, `R-69EG5`,
    `R-BBMQG`, `R-FKDYP`, `R-NGMQG` (nothing restarts an agent after a failed Delete).
  - `CONTRACT/notifications-notices.md`: `R-0NRH2`, `R-SH76K`, `R-7WX44`.
  - `CONTRACT/terminal-tabs.md`: `R-SQN98`, `R-W9PAV` (tab close reports the error PR 5 changes and keeps its retries).
  - `CONTRACT/sessions-lifecycle.md`: `R-XF9CS`, `R-0B625`, `R-V600X`, `R-19H3A`, `R-B6ZV0`, `R-PHXYW`, `R-VZ9N7`.
  - `CONTRACT/session-view.md`: `R-C34JG`, `R-CTR2H`.
  - `CONTRACT/session-list.md`: `R-CH7N8`, `R-3V5KZ`, `R-QJK5S`, `R-T6SEX`.
  - `CONTRACT/destructive-consent.md`: `R-MSEN9`, `R-9BG71`, `R-SBZ3E`, `R-A4QZ1`.
  - `CONTRACT/security.md`: `R-2CQ24`, `R-Y02XN`, `R-07RYQ`.
  - `CONTRACT/launcher-composer.md`: `R-ZHZ9W`.
  - `CONTRACT/launch-agent-options.md`: `R-T8V44`, `R-ERPMS`, `R-A2100`.
  - `CONTRACT/agent-cli-core.md`: `R-CRBR1`, `R-B9YFG`, `R-NBH5C`, `R-XSZ2K`, `R-YJHT6`, `R-WEFWM`, `R-91RPV`,
    `R-M2GWR`, `R-NRZ7M`.
  - `CONTRACT/agent-cli-launch.md`: `R-64YSH`, `R-HQ0R3`, `R-1T5YZ`, `R-BA5NJ`, `R-HVVWM` (flags override templates, so
    an agent named by flag is final).
  - `CONTRACT/install-local.md`: `R-PNPEE`, `R-X1137`, `R-5XZ18`.
  - `CONTRACT/environments-sandbox-sessions.md`: `R-NE49M`, `R-CWXNF`.
  - `CONTRACT/environments-containers.md`: `R-313KE`, `R-HH78C`.
  - `CONTRACT/harness-grok.md`: `R-WCS3E`, `R-1HHAJ`, `R-RQBTB`, `R-SJG9F`, `R-VCH5M`, `R-BJG3D`, `R-MJ1HM`, `R-5JY58`,
    `R-ZWC3B`, `R-AZTQ6`.
  - `CONTRACT/harness-custom.md`: `R-3QHX9`, `R-B7AM8`, `R-BGB8Z`, `R-1N9V1`, `R-BHV21`.
  - `CONTRACT/harness-opencode.md`: `R-ZMSBZ`. `CONTRACT/harness-cursor.md`: `R-K14V2`. `CONTRACT/harness-codex.md`:
    `R-WVNE3`, `R-BBB1K`. `CONTRACT/harness-goose.md`: `R-WZ2W2`. `CONTRACT/harness-pi.md`: `R-ATR1C`.
    `CONTRACT/harness-omp.md`: `R-HW0AW`.
- **Shared contracts:**
  - `SHARED/running-sessions.md`: `R-A2BX8`, `R-9GJ9F`, `R-KGEXY`, `R-PR8CE`, `R-ZD671`, `R-V6CP2`, `R-V7BFG`,
    `R-6W088`.
  - `crates/SHARED/agent-relay.md`: `R-KC3RE`, `R-QYJS7`, `R-716X2`, `R-6DFVM`, `R-HPPNW`.
  - `SHARED/release-site.md`: `R-KP123`, `R-RKPP6`.
  - `SHARED/test-automation-bridge.md`: `R-12NBF`, `R-0WZT4`, `R-TJG0J`, `R-SY01J`, `R-M3YFJ`, `R-SKSR3`.
- **Shared code rules:** `crates/INTERNALS.md` (`R-C3KTG`, `R-8F135`, `R-WKWRY`), `crates/gui/INTERNALS.md` (`R-8MRC4`,
  `R-G645K`).
- **`farhelm-proto`:** `crates/farhelm-proto/CONTRACT.md` (`R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-399SH`, `R-M429Y`),
  `crates/farhelm-proto/src/launch/CONTRACT.md` (`R-Q543M`, `R-CWSC0`, `R-D11RG`).
- **`farhelm-supervisor`:**
  - `crates/farhelm-supervisor/INTERNALS.md` (`R-A9FF3`).
  - `crates/farhelm-supervisor/src/launch/CONTRACT.md` (`R-HRGEV`, `R-ZBF29`, `R-0FF8E`, `R-HV366`, `R-HWJTJ`,
    `R-EMBB6`, `R-1C96D`).
  - `crates/farhelm-supervisor/src/procs/CONTRACT.md` (`R-T2GB1`).
  - `crates/farhelm-supervisor/src/store/CONTRACT.md` (`R-GYT7W`, `R-DS43B`, `R-C927G`).
  - `crates/farhelm-supervisor/src/hosts/CONTRACT.md` (`R-J8B55`, `R-BY6RJ`) and
    `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md` (`R-KQHJK`, `R-EXVER`).
  - `crates/farhelm-supervisor/src/service/core/CONTRACT.md` (`R-VE4WN`, `R-JB9SF`, `R-F9K19`, `R-CMP9H`, `R-QN0AS`,
    `R-8G7M0`, `R-FKKYZ`, `R-TM4A8`, `R-K6R66`, `R-W4EKP`).
  - `crates/farhelm-supervisor/src/service/core/vendor/CONTRACT.md` (`R-GPBTV`: Restart's own check of the Codex or Grok
    files is unchanged) and its `INTERNALS.md` (`R-WAVPT`).
  - `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-A6JEC`: a run that can continue no conversation still
    withdraws Restart of that launch, named or not, ahead of the new refusal).
  - `crates/farhelm-supervisor/src/service/capture/CONTRACT.md` and its `INTERNALS.md` (`R-NMAB1`, `R-D1NGW`, `R-VCBN1`,
    `R-BD3SZ`, `R-BDF3S`, `R-FSB7V`, `R-BT97N`, `R-KR6HV`).
  - `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (`R-XWYAY`, `R-DDMCR`).
  - `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` and its `INTERNALS.md` (`R-DCQ1C`, `R-QNMRT`, `R-FECXS`,
    `R-GPRZM`, `R-6BWN3`, `R-EJ80N`, `R-S3E58`, `R-BDF96`, `R-5FYAM`, `R-00GZB`, `R-JYC0E`, `R-HBEHS`, `R-GVF5A`,
    `R-QTPAC`, `R-6X36H`, `R-78MJ0`, `R-AB8JM`, `R-M91P1`, `R-W3ZFV`).
- **Hosts that outlive releases:** `crates/terminal-host/CONTRACT.md` and `crates/terminal-host/SPEC.md` (nothing in
  them changes), `crates/agent-host/CONTRACT.md` (`R-QKWRB`).
- **`farhelm-helm`:**
  - `crates/farhelm-helm/INTERNALS.md` (`R-CMWST`, `R-VZZNA`).
  - `crates/farhelm-helm/src/launches/CONTRACT.md` and its `INTERNALS.md` (`R-0BF8P`, `R-5JQT6`, `R-EQPCN`).
  - `crates/farhelm-helm/src/sessions/CONTRACT.md` (`R-JEEEJ`, `R-86HKJ`, `R-Y7NHS`, `R-CJASV`, `R-WBB7X`, `R-APG16`,
    `R-05VEM`).
  - `crates/farhelm-helm/src/notices/CONTRACT.md` (`R-068V0`, `R-T383X`).
  - `crates/farhelm-helm/src/environment/CONTRACT.md` (`R-6EA17`, `R-MGMZY`, `R-5T0NE`, `R-3575J`, `R-H82M3`,
    `R-C8CWB`).
  - `crates/farhelm-helm/src/approvals/CONTRACT.md` (`R-QK3AE`, `R-2RM4X`, `R-W22M9`).
  - `crates/farhelm-helm/src/session_list/CONTRACT.md` (`R-BW23J`).
- **Command line:** `crates/farhelm/INTERNALS.md` (`R-WEVKW`), `crates/farhelm/src/agent/CONTRACT.md` (`R-K9R36`,
  `R-CY42M`, `R-3NK5P`, `R-ZZXEG`).
- **Desktop app:** `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md` (`R-GJ2XP`),
  `crates/gui/farhelm-gui/src/launcher/INTERNALS.md` (`R-MP85E`, `R-AVXBQ`, `R-K8DSQ`),
  `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-GJKXH`), `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`
  (`R-A8JR4`, `R-BQP53`), `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-P529B`).
- **Releasing:** `releasing/CONTRACT.md` and `releasing/INTERNALS.md` (`R-ZZPTT`, `R-N1QHZ`, `R-46SJX`, `R-Q0D7T`,
  `R-X8329`, `R-RWWQV`, `R-VR36A`, `R-37ZW7`, `R-SZXJV`, `R-BG01Y`, `R-XK6S0`), `packaging/CONTRACT.md` (`R-DT3KE`).

### Must change

Each entry is an explicit step of the PR it names. "Maintainer-confirmed" means the maintainer decided the change at
planning; "routine" means it follows from the request; "authorized change of a confirmed rule" means it follows from the
request and changes a rule the maintainer had confirmed earlier. The maintainer authorized all of them. Unless an entry
says otherwise, the parts of a rule it does not mention stay as they are, and the PR's new tests are added to the rule's
`enforced_by`. Mint IDs for the two new rules with `scripts/spec-for new-id`.

Before changing a rule, check `spec-lore/` for its history. `R-TMNM3`, `R-WJ1HG` and `R-BPTZ2` are maintainer-confirmed
there, so the PR that changes each one adds a dated entry to `spec-lore/HISTORY.md` saying what changed and that the
maintainer authorized it at planning (`R-SMCM7`, `R-4DGJ9`). The entry for `R-WJ1HG` also says that it replaces the
2026-12-24 triage decision on `failed-delete-drops-podman-warning.md` to leave such notices lost.

1. **`R-XQKAZ`**, `crates/farhelm-supervisor/src/launch/CONTRACT.md`, PR 1, routine.
   - Current summary: "For an unwrapped Grok Build agent launch, require a bounded version check on the target host
     before exec and, on Restart, also before stopping anything. Refuse unless the version starts with `2.`. Never probe
     an authored command or wrapper. The two checks can see different environments (detail)."
   - New summary: "For an unwrapped Grok Build agent launch, require a bounded version check on the target host before
     exec and, on Restart, also before stopping anything, isolating Restart's version output from login-shell startup
     and background output. Refuse unless the version starts with `2.`. Never probe an authored command or wrapper. The
     two checks can see different environments (detail)."
   - Current detail, second paragraph, opening: "Restart runs login startup twice. It checks through a login shell with
     pipes before stopping the old agent. There, shell startup has its own time limit and its output does not count; the
     version check's limits start once startup is over."
   - New detail, second paragraph, opening: "Restart runs login startup twice. It checks through a login shell before
     stopping the old agent, capturing the version check's output on its own isolated channel once startup finishes so
     neither shell startup nor background jobs it starts can mix output into it. There, shell startup has its own time
     limit and its output does not count; the version check's limits start once startup is over." The rest of the
     paragraph is unchanged.
2. **`R-BPTZ2`**, `CONTRACT/sessions-restart.md`, PR 2, authorized change of a confirmed rule.
   - Current summary, first sentence: "After a session or its conversation is replaced, Restart may resume the previous
     conversation within a brief window, and Farhelm may then keep following it (accepted)."
   - New summary, first sentence: "After a session or its conversation is replaced, Restart may resume the previous
     conversation within a brief window, and Farhelm may then keep following it (accepted); for an agent in a terminal,
     an unnamed Restart refuses before stopping while Farhelm is still retrying a failed read of a waiting report within
     its bounded retry window." The other sentences are unchanged.
   - Current detail: says nothing about failed reads.
   - Added detail: "When a waiting conversation report is inside its bounded failed-read retry window (R-ARERC), an
     unnamed Restart refuses, to try again shortly, before stopping anything, instead of resuming an earlier saved
     conversation. A report that waits for another reason, with no time limit, does not refuse it, and a Restart with
     that names a conversation goes ahead."
3. **`R-8J5JV`**, `crates/farhelm-supervisor/src/service/core/CONTRACT.md`, PR 2, routine.
   - Current summary: "A restart whose current offer is not `resume` is refused with a `Conflict` naming the reason,
     before anything is stopped (named Restart with bypasses the captured-target offer: R-RG0ME; a directly integrated
     agent's offer withdrawn for its current run binds only Restarts of that launch, named or not: R-A6JEC)."
   - New summary: "A restart whose current offer is not `resume` — or an unnamed restart while the session has an active
     failed-read conversation-report retry inside R-ARERC's bounded retry window — is refused with a `Conflict` naming
     the reason, before anything is stopped (named Restart with bypasses both the captured-target offer and the
     failed-read retry refusal: R-RG0ME; a directly integrated agent's offer withdrawn for its current run binds only
     Restarts of that launch, named or not: R-A6JEC)."
   - Current detail: covers only a directly integrated agent's `not_captured`; it stays.
   - Added detail: "An unnamed Restart checks for an active failed-read retry after the decision-time report drain and
     after the refusals that the stored launch, the replacement launch (R-VE4WN) and the offer already settle and that
     waiting cannot cure (among them a launch Farhelm no longer restarts, `no_resume_command` and
     `no_conversation_reporting`). It comes before `not_captured` and the refusal of an unverified resume target, and
     before the checks of the program, the working directory (R-2S528), stop consent, Grok's version (R-XQKAZ) and the
     user manager (R-CEY1Z), which also run before anything stops. So a session whose unread Grok replacement withdrew
     its offer (R-WAVPT) is told that the read is still being retried. A report put back because the store or terminal
     host could not be read has no such window and does not refuse Restart."
4. **`R-RG0ME`**, `crates/farhelm-supervisor/src/service/core/CONTRACT.md`, PR 2, routine.
   - Current summary: "Named Restart with requires a stored resume command (a directly integrated agent's protocol
     stands in for one) and bypasses only the captured-target offer, the legacy Codex refusal, locator filling and
     report-only target verification."
   - New summary: "Named Restart with requires a stored resume command (a directly integrated agent's protocol stands in
     for one) and bypasses only the captured-target offer, the active failed-read report-retry refusal (R-8J5JV), the
     legacy Codex refusal, locator filling and report-only target verification."
   - Current detail, opening: "Launch kind and harness, directory identity, stop consent and lifecycle claims still
     apply."
   - New detail, opening: "The conversation is named, so a newer report still being read cannot change which one is
     resumed. Launch kind and harness, directory identity, stop consent and lifecycle claims still apply."
5. **`R-ARERC`**, `crates/farhelm-supervisor/src/service/capture/INTERNALS.md`, PR 2, routine.
   - Current summary: "Settled reports are deleted; unreadable, `Internal`-refused or generation-raced ones are put back
     unless the slot was refilled, ending that session's pass, and are tried again after a pause that grows to at most
     two seconds; anchor mismatches are discarded."
   - New summary: the same, followed by "While a session is inside its bounded failed-read retry window, unnamed Restart
     refuses before stopping (R-8J5JV)."
   - Current detail: describes the one-minute limit; it does not mention Restart or clearing the record of it.
   - Added detail: "While that one minute runs (it does not for a store or terminal host that could not be read), an
     unnamed Restart refuses with `Conflict` before stopping anything (R-8J5JV). A completed pass in which a session's
     directory put nothing back, an empty or vanished directory included, clears the session's retry state, so a window
     whose report is gone cannot keep refusing Restart."
6. **`R-WJ1HG`**, `CONTRACT/process-cleanup.md`, PR 4, authorized change of a confirmed rule.
   - Current summary: "If Podman cannot confirm a container stopped, process cleanup decides; Stop, Restart and tab
     close notify, and Delete warns in its reply unless it destroys the environment."
   - New summary: "If Podman cannot confirm a container stopped, process cleanup decides; Stop, Restart and tab close
     notify the session. Delete warns in its reply, and a failed one also notifies the session, unless it destroys the
     environment."
   - Current detail, last sentence: "Stop, Restart and tab close tell the user about the Podman failure in the session's
     notifications."
   - New detail, replacing it: "Stop, Restart and tab close tell the user about the Podman failure in the session's
     notifications. A Delete that succeeds says it in its reply. A Delete that fails after process cleanup, for whatever
     reason, keeps the session, so it says it in both: in the failure, with the container details and how to check them,
     and in the session's notifications (R-1E79V), since a later Delete can no longer find the container. A Delete that
     destroys the session's environment records no notification, and the user is not shown the reply's warning."
7. **`R-1E79V`**, `CONTRACT/notifications-notices.md`, PR 4, routine.
   - Current summary: "When Podman cannot confirm that a container stopped during Stop, Restart or a tab close, the
     session's warning names the affected containers."
   - New summary: "When Podman cannot confirm that a container stopped during Stop, Restart, a tab close, or a failed
     Delete that keeps the session (unless destroying its environment), the session's warning names the affected
     containers."
   - Current detail: "R-WJ1HG (the process-cleanup part) says when this happens. A container that stopped but could not
     be removed raises no warning (R-S3YVB)."
   - New detail: the same, followed by "A Delete that destroys the session's environment records no session warning."
8. **`R-RZNNN`**, `crates/farhelm-supervisor/src/service/status/INTERNALS.md`, PR 4, routine.
   - Current summary: "`podman_stop_failed` records that Podman could not confirm a container stopped, on Stop, Restart
     or tab close (never resolving on capture); Delete returns it in its reply instead (detail)."
   - New summary: "`podman_stop_failed` records that Podman could not confirm a container stopped, on Stop, Restart, tab
     close, or a failed Delete that keeps the session outside environment destruction (never resolving on capture); a
     successful Delete returns it in its reply instead (detail)."
   - Current detail: names "Stop, Restart or tab close", and says "Delete carries the warning in its reply instead,
     because the row and its notifications go away together; the helm discards the reply's warning when it destroys the
     environment."
   - New detail: names "Stop, Restart, tab close, or a failed Delete that keeps the session outside environment
     destruction", and says "A successful Delete carries the warning in its reply instead, because the row and its
     notifications go away together. A failed Delete also carries it in its failure message. The helm discards the
     reply's warning when it destroys the environment."
9. **Manifest of `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`**, PR 4, routine. Not a rule.
   - Current: `depends` lacks the status module, and `implements_rules` is `["R-RSKP3","R-ZKTPS","R-FNKWQ","R-1E79V"]`.
   - New: `depends` also lists `"crates/farhelm-supervisor/src/service/status"`, and `implements_rules` is
     `["R-RSKP3","R-ZKTPS","R-FNKWQ","R-1E79V","R-0NRH2"]`, so that later changes to teardown are routed to those rules.
10. **`R-3SVK0`**, `CONTRACT/sessions-delete.md`, PR 4, routine.
    - Current summary: "An agent-requested Delete (`farhelm agent delete`) always puts its Delete notices in the notices
      bell as well as in the agent's answer, even when its reply is timely."
    - New summary: "An agent-requested Delete (`farhelm agent delete`) that succeeds always puts its Delete notices in
      the notices bell as well as in the agent's answer, even when its reply is timely; R-WJ1HG says where one that
      fails puts a Podman warning."
    - Current detail, first paragraph: "The notices concerned are the checkout notice and any other cleanup warning the
      Delete reports, such as a Podman container whose stop could not be confirmed. They are saved to the notices
      history even when the reply is timely."
    - Added detail, before "Why:": "A Delete that fails keeps its session. Unless it was destroying the session's
      environment, a Podman warning it reports is in the agent's error and in that session's notifications (R-WJ1HG),
      and adds no notice of its own to the notices history."
11. **`R-TMNM3`**, `CONTRACT/process-cleanup.md`, PR 5, **maintainer-confirmed**.
    - Current summary, which does not change: "Cleanup counts as confirmed only under every mechanism used: a scoped
      launch or tab needs its scope confirmed gone even if the sweep found nothing, and an unexaminable process counts
      as unconfirmed (accepted gaps in detail: some sessions from earlier releases)."
    - Current detail, first paragraph: ""Confirmed" is judged by every mechanism the processes in question were placed
      under. A current belief that the host has no usable systemd user manager does not excuse skipping a scope that
      such a launch or tab may have: a broken manager does not silently pass. Scope-only cleanup is the maintainer's
      decision to trust containment and trade the always-run sweep for cost, with R-V41AF's exceptions; for a launch or
      tab without a scope, the sweep is the whole mechanism."
    - Added detail, word for word as the maintainer approved it: "On Linux, when a responsive user manager confirms a
      scope stayed loaded after SIGKILL and the fallback sweep finds only processes of other users (such as sudo) with
      no manager or process-inspection error, Delete closes the session's hosts first and then re-verifies that both
      those processes and every blocked scope are gone before deciding; a manager or process-inspection failure still
      refuses before closing hosts."
12. **`R-FYA95`**, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, PR 5, routine; it carries the decision on
    `R-TMNM3`.
    - Current: the summary and detail say how hosts are ended after the sweep, and nothing about a scope that is still
      loaded. The summary does not change.
    - Added detail: "On Linux, a scope still loaded after its SIGKILL normally refuses the Delete with the hosts
      untouched. When a responsive user manager confirms it is still loaded and the sweep found only other users'
      processes, with no manager or inspection error, Delete ends the hosts first and decides afterwards whether those
      processes and every such scope are gone (R-TMNM3)."
13. **`R-1P2ZG`**, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, PR 5, routine; it carries the decision on
    `R-TMNM3`.
    - Current detail, end of the first paragraph: "and a root process of another user, such as an agent started through
      `sudo`, that a process sweep (R-V41AF) finds running and that survives the end of its terminal or agent host,
      until someone ends it."
    - New detail: the same, followed by "On Linux that includes such a process in a session's scope, and a scope it
      blocked that is still loaded, or cannot be checked, after the hosts have ended." The summary does not change.
14. **New rule** under `**Systemd scopes**`, `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`, PR 5, routine;
    it carries the decision on `R-TMNM3`.
    - Current: no current rule.
    - New summary: "Delete ends the session's hosts before failing a still-loaded Linux scope only when a usable user
      manager confirms every failing scope is still loaded and the fallback sweep finds only confirmed other-user
      processes (`OutOfReach`), then re-verifies both those processes and every blocked scope within `KILL_GRACE`."
    - New detail: "Four things must hold: the user manager is usable; the last existence check of every scope that
      failed answered that it is still loaded, whatever the kill commands reported; the sweep returned `OutOfReach`, so
      no process went unexamined; and the cleanup was not scope-only. Anything else is an ordinary failure that leaves
      the hosts for a retry. After the hosts have ended, the processes and the blocked scopes are polled under one
      shared `KILL_GRACE`, the polite bound, because the terminal's hangup is the first signal that reaches such a
      program (R-TMNM3)."
15. **`R-Q5V18`**, `CONTRACT/session-creation.md`, PR 6, routine.
    - Current summary, second sentence: "The refusal names the rule that was broken: the length with its limit, a
      character that is not allowed (naming ASCII), or the other rule."
    - New summary, second sentence: "The refusal names the harness's identifier field (when the harness is known) and
      the rule that was broken: the length with its limit, a character that is not allowed (naming ASCII), or the other
      rule." The first sentence is unchanged.
    - Current detail: "These are the conversation-id checks, except that a session file (R-2H1PS) has a path-sized
      length limit."
    - Added detail: "When the harness is known, the refusal calls the value a session ID for Goose and OpenCode, a
      session file path for Pi and OMP, and a conversation ID for the rest, alike in Restart with, new sessions and the
      command line. A check that cannot tell the harness, such as the relay's when an agent's create names no `--agent`,
      says "conversation ID or session file path", and what a custom agent reports for its session is always a
      conversation ID."
16. **`R-MT5QX`**, `crates/SHARED/agent-relay.md`, PR 6, routine. The summary does not change.
    - Current detail, one sentence: "The helm applies the 128-byte limit to values that are not session files
      (R-Q5V18)."
    - New detail, replacing it: "When the launch flags name the agent, the doorway applies that agent's own limit and
      name for the value instead (R-Q5V18). Otherwise the helm does, once it has resolved the agent."
17. **`R-XZ82Q`**, `crates/farhelm-helm/src/launches/INTERNALS.md`, PR 6, routine.
    - Current summary: "Exhaustive per-harness facts say whether a named start is offered, takes a session file and can
      report afterwards; labels stay in the UI composer."
    - New summary: "Exhaustive per-harness facts say whether a named start is offered, takes a session file, can report
      afterwards, and what its identifier field is called; surrounding UI copy stays in the UI composer." The detail
      does not change.
18. **New rule** under a new group `**Conversation selectors**`, `crates/farhelm-proto/src/launch/CONTRACT.md`, PR 6,
    routine.
    - Current: no current rule.
    - New summary: "One exhaustive `LaunchHarness` method names each harness's conversation field: "session ID" for
      Goose and OpenCode, "session file" for Pi and OMP, "conversation ID" for every other harness. The launcher shows
      that name (R-QD59H), and `validate_launch_conversation`'s errors use it, adding "path" for a session file.
      `validate_named_conversation` keeps "conversation ID" for the public custom-agent contract, and
      `validate_selector_for_any_agent` keeps "conversation ID or session file path" for a check that cannot tell the
      agent (R-MT5QX)."
    - New detail: "The launcher has no match of its own (R-48XTJ), so a refusal and the field it is about cannot drift
      apart. The name goes with the limit: a session file has a path's, every other selector has the conversation ID's.
      The public contract's wording and limit (R-3QHX9, R-B7AM8) do not follow the per-harness names."

Rules left alone on purpose: `R-QD59H` (the maintainer kept "session file" on screen) and `R-VWAAM` (it covers only
launches without a scope).

### Concerns answered at planning

The concern triggers of root `INTERNALS.md`:

- **`R-3BX7G`, supervisor wire: no.** No message, framing, handshake, stream or stored launch shape changes. Session
  notifications are already part of what the supervisor sends (`R-DDMCR`).
- **`R-6D400`, terminal and agent host wire: no.** Delete uses the existing way of ending hosts. No frame, tag,
  handshake, adoption, replay or stored snapshot changes.
- **`R-RDJKN`, release site and web: no.** Nothing that is fetched or sent changes.
- **`R-ZM4W8`, persisted state: no.** No schema, migration, file format, layout or stored default changes. The Podman
  warning uses the existing notification table and kind, the retry record is in memory only, and the FIFO is temporary.
- **`R-QMPWJ`, running sessions: yes.** Four of the changes act on Restart and Delete of running sessions, but no
  surface shared between versions changes: no hook command, environment variable, held path or report format. Opened:
  `SHARED/running-sessions.md`, `crates/terminal-host/CONTRACT.md`, `crates/terminal-host/SPEC.md`,
  `CONTRACT/harness-grok.md`, `CONTRACT/sessions-restart.md`, `CONTRACT/process-cleanup.md`,
  `CONTRACT/sessions-delete.md`, and the contracts of the supervisor's launch, capture and sweep modules.
- **`R-C5698`, installer and updater layout: yes.** PR 3 edits the release build's setup and regenerates the release
  workflow, but only which macOS unit tests run before the build. The installer, the Mac bundle, archives, checksums and
  updater expectations do not change. Opened: `releasing/CONTRACT.md`, `releasing/INTERNALS.md`,
  `SHARED/test-automation-bridge.md`, `.github/CONTRACT.md`, `packaging/CONTRACT.md`, `packaging/installer/CONTRACT.md`.

The path-independent concerns of `.agents/spec-compliance-review.md`:

1. **What an older or newer component sees: no.**
2. **What survives a restart, or what a running session needs after an update: yes.** The retry record stays in memory
   (`R-ARERC`), and the Podman warning of a failed Delete is stored with the kept session's notifications (`R-RZNNN`,
   `R-DDMCR`). Opened: `SHARED/running-sessions.md`, `CONTRACT/notifications-notices.md`, the contract and internals of
   the supervisor's status module, and the internals of its capture module. The manifest fix in PR 4 is what will route
   the status module next time.
3. **Installer or updater layout, the Mac bundle, or the release site: no.** Only macOS test steps before the build.
4. **The command line agents are taught, or what an agent sees in its terminal: yes.** No command, flag or JSON shape
   changes. The refusal for Goose and OpenCode says "session ID" instead of "conversation ID", in line with `R-QD59H`
   and `R-64YSH`, an agent's create that names its agent is refused under that agent's own field name (`R-MT5QX`), and a
   failed `farhelm agent delete` carries the Podman warning (`R-3SVK0`). Opened: `CONTRACT/sessions-delete.md`,
   `CONTRACT/agent-cli-launch.md`, `CONTRACT/session-creation.md`, `crates/SHARED/agent-relay.md`,
   `crates/farhelm-proto/src/launch/CONTRACT.md`.
5. **An outbound connection, a credential flow, a trust decision or a destructive action: yes.** Delete's order changes
   in one case, only when the user manager confirms the scope is still loaded and the sweep confirms that only other
   users' processes are left. A failed Delete keeps its Podman warning. Opened: `CONTRACT/process-cleanup.md`,
   `CONTRACT/sessions-delete.md`, `CONTRACT/notifications-notices.md`, `CONTRACT/destructive-consent.md`, and the sweep
   module's contract.
6. **A per-harness or per-provider branch outside the places the code rules name: yes, and it is resolved.** PR 6 moves
   the launcher's match into one exhaustive method in `farhelm-proto` and updates the harness map. Opened: root
   `INTERNALS.md` (`R-48XTJ`), `crates/farhelm-supervisor/src/agent_kind/mod.rs`,
   `crates/farhelm-helm/src/launches/INTERNALS.md`.

## Release note

No release note needed.
