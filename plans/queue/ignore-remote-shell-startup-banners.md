# Ignore ordinary remote shell startup banners and explain remaining startup noise cleanly

You are the executing agent. This file is your whole brief: it assumes you know nothing about how it was planned. It is
a plan from Farhelm's plan queue, slug `ignore-remote-shell-startup-banners`, and you run it under `plans/AGENTS.md` and
`plans/.agents/executing.md`, "Executing one plan". Where this file and those disagree about the flow, they win. Where a
`## Decisions` entry in this file contradicts anything here, the entry wins.

It runs after no other plan.

## The goal

A remote host whose shell startup files (`.bashrc`, `.zshenv` and the like) print ordinary text works with Farhelm like
any other host, and when such text still breaks something, Farhelm says so in words the user can act on.

Acceptance criteria:

- A host whose startup files print up to 64 KiB of ordinary text can be added, updated, uninstalled, checked for
  containers and kept connected. The text is skipped.
- When the text still breaks something (more than 64 KiB, or a startup file that ends or hangs before Farhelm's command
  runs), Farhelm says what happened and advises how to fix the startup files. In the app, on the surfaces listed under
  "Where the excerpt may appear", it also quotes a short excerpt of what the host printed.
- Farhelm's own control lines no longer appear as something the host printed.
- A Linux or Mac host is never called unsupported because of a greeting.
- What the host printed never reaches Farhelm's logs or an agent's replies.
- Neither the wire protocol, a database nor any GUI layout changes. Only error text on existing surfaces changes.
- The spec edits under `## Spec compliance`, `### Must change`, are made in the PRs named there.
- The covered `TODO.md` entry and the three review feedback items it closes are gone from the repository.

## Requirement sources

The four sources below carry different authority. Keep them apart, so that you or a reviewer can challenge the planner's
interpretation without touching what the maintainer asked for.

### 1. What the maintainer asked for: the covered TODO entry, verbatim

> **Ignore ordinary remote shell startup banners and explain remaining startup noise cleanly.** Ignore ordinary text
> printed by a remote host's shell startup files across host setup, updates, container-runtime checks, and ongoing
> session connections (for example by printing a per-invocation start marker before Farhelm's command and skipping a
> bounded prefix of stdout without changing the binary wire protocol). When startup output still breaks communication,
> strip Farhelm's own internal control text from the error, never misreport a supported OS as unsupported, quote a short
> excerpt of what the host printed, and advise silencing startup output for non-interactive SSH commands. If handling
> ongoing session connections proves unexpectedly involved, ship the clearer errors first rather than holding everything
> back. Closes `review_feedback_queue/host-setup-probe-hides-hello-error.md`,
> `review_feedback_queue/startup-file-output-gives-protocol-error.md`, and
> `review_feedback_queue/shell-greeting-reported-as-not-linux.md`. From plan `host-updates-land-safely`.

It sits in `TODO.md`, "Plan follow-ups". None of it was on `main` at planning, apart from PR 5 of the
`host-updates-land-safely` plan, which stopped the setup check from claiming a closed connection. The three review
feedback items are open, and none had a pending `TRIAGE_OUTCOMES.md` entry.

### 2. Decisions the maintainer made for this plan

Settled. Do not reverse them silently.

- **Mode:** no-workhorse ("Execution mode").
- **Review gate:** Opus at high effort ("Review gate").
- **Release note:** none needed.
- **Spec edits:** the maintainer authorized every spec update that follows from this plan. That covers the edits listed
  under `### Must change`. It does not cover an unlisted edit that needs the maintainer.
- The maintainer accepted these behaviors as proposed:
  - What the host printed is quoted only in the app: Hosts and its Copy button, setup, update and uninstall of an
    ordinary SSH host, and container checks. Logs, those of automatic updates included, and agent replies get the
    explanation and the advice without the quoted text.
  - Setup inside session containers and sandboxes explains startup text without quoting it, because agents can start
    that setup.
  - Farhelm skips up to 64 KiB of startup text, matching the existing output cap, and an excerpt quotes at most 128
    bytes of it.
  - A host whose SSH server forces its own fixed command for the login no longer connects once this lands, even if
    someone set it up by hand to run Farhelm's proxy and it works today. The error says that the host did not run
    Farhelm's command. Reasoning: `R-HNJRC` makes such setups best effort, no spec or docs page mentions one, and
    Farhelm's own host setup cannot work there.
  - A container host that answers with only startup text counts as reached but not confirmed, so **Forget this host** is
    offered for it only when Farhelm has its machine and account on record.
  - When SSH itself fails to connect or log in, that is reported ahead of any startup text.
  - If session connections prove unexpectedly involved, the clearer errors ship first and the TODO entry is narrowed to
    the rest, as the entry itself says. This is an agreed fallback ("PR 4" says how to apply it).

### 3. Binding repository constraints

The module spec tree is authoritative over this file. `## Spec compliance` lists the rules this work must honor and the
ones it changes. The constraints that shaped the design most:

- `R-H3RQE` and `R-BN9KY`: Hosts and Copy show unexpected standard output, bounded, escaped and marked when cut; it
  stays out of logs and agent replies.
- `R-Q0BDK`: raw user-manager environment output stays private.
- `R-18MN3`, `R-V5KSH`, `R-3WMEJ`: how exit statuses, protocol evidence and the session limit are diagnosed.
- `R-2TYD7`: a setup step that fails for a missing status record includes the transport status and the host's stderr.
- `R-S6JK2`: when **Forget this host** is offered.
- `R-A4PAR`: local Podman failures make no claims about SSH.

### 4. What the planner proposes

Everything under "Implementation outline" and "PR stack" that the three sources above do not state: names of types and
helpers, file placement, the seams, the order of the PRs and the test lists. These are reviewed proposals with reasons,
not maintainer demands. You may improve on them within the agreed behavior; a substantial departure goes through "Scope
reassessment".

## Implementation outline

Size: medium, about 700 to 950 lines of product code and 1050 to 1450 lines of tests in four PRs. Those are estimates,
not targets. The risk lies in skipping text in front of a live binary connection, in the order in which failure causes
win, and in keeping host output out of logs and agent replies.

### What it builds on

Reuse these instead of building beside them:

- `ssh_command_args`, the one builder of SSH command arguments, gains an optional marker. There is no second builder.
- `DialOutput::append` in `transport.rs` already collects the text before the first NUL byte. That accumulator moves
  into a shared type and `DialOutput` uses it.
- `CountingReader` in `provisioning/backend.rs` gains that same accumulator rather than a third reader beside it.
- The failed-drain path, `resolve_remote_status`, the session-limit check, `scrub_challenge`, `mask_error`,
  `SessionLimitRefusal` and the existing bounds stay the mechanisms they are.
- `RemoteRoute::stdin_idle_limit_secs` is the model for the new exhaustive method on the route.

New are one stream reader that skips a bounded prefix, one wording helper, one `uname` classifier, and one typed
container-check failure. No new persistent state, protocol message, database column, GUI field, background task or lock.

### Facts about the code, checked at planning

Confirm them where your work depends on them; line numbers are left out on purpose.

- `HostState::{Connecting,Unreachable}.last_error` **is** logged (`manager.rs`, "host connection attempt failed") and
  **is** returned to agents through `sessions::refusal_text`.
- `ConnectionFailure.detail` is shown only in Hosts and by its Copy button. The helm composes the whole string, so an
  excerpt can lead it without a new field in `farhelm-proto` or any GUI change.
- Agents can start provisioning only for session environments (`agent_requests.rs`, `start_session_environment`). They
  cannot start setup or an update of an ordinary host.
- `BackendFailure`'s `Display` is `rendered()`, and `Display` is logged in two places for ordinary hosts:
  `automatic.rs::refused` (a refused automatic update), and `backend.rs`, "could not complete orphaned Farhelm
  temporary-file cleanup".
- `http.rs::provisioning_error` builds the app's plan error from the same `Display`, with `{error:#}`.
- `SystemPlaceCommands::execute` returns `anyhow::Error::msg(reason)` when `check` is `None`, so anything in `reason`
  reaches logs and agent launch refusals.
- `run_within` (`podman_probe.rs`) replaces the public message of every failed prerequisite check with that check's
  fixed reason. Only `SessionLimitRefusal` passes through.
- `PodmanPlaces::identify` turns every error except `SessionLimitRefusal` into `PlaceAnswer::NoAnswer`, and
  `forget_host.rs::gone` then offers **Forget this host** even without a recorded machine.
- `drain_capped` treats a read error as a failed drain and kills the command. `resolve_remote_status` fails with "the
  host did not report how the command ended" when the status record is missing, and startup files that end early never
  let that record be written.
- `handshake_termination` (`manager.rs`) lets an exit status explain a failed connection only for a clean end of output
  or a broken pipe. Text that reaches the frame reader is a protocol error, and today its exit status is only quoted,
  never interpreted (`R-18MN3`).

### Start marker

- Every SSH command runs as `printf '%s:%s\n' 'farhelm-stdout-start-v1' '<32-hex nonce>' && exec <quoted argv>` in the
  remote login shell. Scripts already lower to `sh -c <script>`, so `exec` works for both payload kinds. `exec` keeps
  the exit status and leaves no extra shell on long-lived connections. Splitting the literal keeps an echoed command
  line from matching.
- Local routes, including local Podman, have no login shell and stay unmarked. Tensorlake's builder shell
  (`tensorlake/shell.rs`) also stays unmarked: it reads only the last line. `ssh_sign_in.rs` runs `true` and parses
  nothing.
- `StartupStdoutReader` skips stdout up to 64 KiB until the marker line, then passes everything through unchanged. The
  skipped bytes do not count against the 64 KiB capture cap.
- Overflow is a read error. Output that ends before the marker is an ordinary end of output, and the reader's shared
  state records that unmatched output existed. This lets each caller's existing end-of-output path collect the exit
  status and stderr first, so the order below needs no second mechanism. Do not turn the early end into a read error: it
  would kill captured commands (`drain_capped`) and skip the connection code that interprets exit 255.
- A trailing partial copy of the expected marker is dropped before deciding whether anything was printed, and is never
  shown.

### What the message says

One wording helper picks the variant from what was observed. "Readable" means a printable, non-space character before
the first NUL. The strings below set the content; the user-facing text review at the end settles the wording.

| Observed                                                                         | Message                                                                                         | Advice                                                                                               |
| -------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| Overflow before the marker                                                       | The host printed too much text before Farhelm's command started                                 | Make shell startup files silent for commands run over SSH                                            |
| Readable output, ended before the marker                                         | The host printed text, and the connection ended before Farhelm's command started                | The same, and startup files must not exit or start another program for such commands                 |
| Readable output, no marker at a connection's deadline                            | The host printed text, but Farhelm's command had not started                                    | The same, and startup files must finish for such commands                                            |
| Unmatched output that is not readable                                            | The host did not run Farhelm's command; its SSH server may force a different one for this login | None about startup files                                                                             |
| Readable text after the marker, where Farhelm's reply or `uname -s` was expected | The host printed text where Farhelm's reply was expected                                        | Conditional: if a shell startup file prints it or leaves something running that does, make it silent |

The marker is printed after the startup files finish. Text after it usually comes from Farhelm's command, a wrapper
around it, or a job a startup file left running, so it is not called startup output.

A setup or container command that times out keeps today's timeout text.

### Which failure wins

In this order, for setup, container checks and connections alike:

1. A nested SSH session-limit refusal at exit 255 (`R-3WMEJ`).
2. Any other SSH exit 255 before a hello: a transport or login failure, with SSH's own stderr (`R-V5KSH`). A failed
   connection's report in Hosts still quotes what the host printed.
3. Unmatched output: overflow, or output that ended before the marker. Without the marker, exit 126, 127, 75 or 2 says
   nothing about Farhelm. This comes before "the host did not report how the command ended", because
   `resolve_remote_status` run first would report that whenever a startup file exits early.
4. Everything that exists today. Text after the marker is explained with its own variant, but it never replaces an exit
   diagnosis Farhelm can already make (a clean end or broken pipe with a non-zero status).

Every one of these failures keeps the transport status (when there is one) and the host's stderr, as the failure it
replaces does today (`R-2TYD7`, `R-Q0BDK`). Secret-bearing uploads still show neither.

Overflow kills the command at once. Output that ends early waits for normal exit and stderr, within existing bounds.

One point was argued at planning and settled: an exit status does **not** replace readable text after the marker when
that text already reached the frame reader. The text arrives as a bad frame length, `handshake_termination` is false for
that error, and `R-18MN3` requires the protocol diagnosis to stand
(`ssh_status_classification_does_not_mistake_midframe_eof_for_clean_close` pins the neighbouring case). An exit status
explains such an attempt only where it does today, when Farhelm's own hello failed to send first.

### Where the excerpt may appear

At most 128 raw bytes, stopping at the first NUL, bounded, control-escaped and marked when cut. Masking runs before the
cut, so a cut cannot split a secret that exact matching would have caught.

| Surface                                                            | Explanation and advice       | Excerpt                                                                  |
| ------------------------------------------------------------------ | ---------------------------- | ------------------------------------------------------------------------ |
| Hosts report and Copy (`ConnectionFailure.detail`)                 | yes                          | yes, at the front; the existing 1 KiB stdout stays in the command detail |
| `last_error` (host line, session refusals, logs, agent replies)    | yes                          | **no** (`R-H3RQE`, `R-BN9KY`)                                            |
| Setup, update and uninstall of an ordinary SSH host, in the app    | yes                          | yes                                                                      |
| The same failures in the helm's log                                | yes                          | **no**                                                                   |
| Setup inside session environments and sandboxes                    | yes                          | no, since agents can start those                                         |
| Container checks in Settings and the launcher (`inline`, `detail`) | yes                          | yes, after masking                                                       |
| Container checks: public error, and every `check: None` command    | yes                          | no                                                                       |
| Container checks that read `busctl` / `systemctl show-environment` | yes                          | never (`R-Q0BDK`)                                                        |
| Secret-bearing uploads (`redacted_reason`)                         | fallback text only, as today | never                                                                    |

Error types used on the read path (`StartupBannerError`) have fixed text and never contain the excerpt, because their
text ends up in `last_error` through "; cause:".

The command that Hosts shows stays the real one, start marker included (`R-H3RQE`). What Farhelm stops doing is quoting
its own marker and status lines as something the host printed.

## PR stack

Four PRs, bottom to top. Bookmarks are `plan/ignore-remote-shell-startup-banners/<nn>-<short-name>`. Paths without a
directory are under `crates/farhelm-helm/src/`.

### PR 1: `01-stdout-start-marker` (`refactor`)

The shared pieces, with no production caller opted in yet.

- Add `ssh/startup_banner.rs` and claim it in `client/CONTRACT.md` `[[owns]]` with `tag = "move"`, like
  `ssh/tailscale.rs`:
  - `StdoutStartMarker`: nonce, command prefix, expected bytes.
  - `StartupStdoutReader<R>` with a shared state handle. It copes with a marker split across chunks, a banner without a
    trailing newline, ANSI, non-UTF-8 and NUL bytes, and bytes after the marker in the same chunk.
  - `PreNulExcerpt`: the existing accumulator moved out of `DialOutput::append`, with its `1024 + 1` limit and its
    `MAX_FRAME_LEN < 1 << 24` assertion. `DialOutput` uses it from this PR on, and its comment moves or is updated.
  - The wording helper from "What the message says". It returns text without the excerpt; each caller escapes the
    excerpt once by its own rule.
  - `classify_uname_os` -> `Linux`, `Darwin`, `Other`, `Empty`, `Unexpected`. `Other` needs exactly one line with one
    token that does not contain `Linux` or `Darwin`. Empty output is `Empty`. Everything else is `Unexpected`.
- Add `marker: Option<&StdoutStartMarker>` to the existing `ssh_command_args`; `tensorlake/shell.rs` passes `None`.
- Add the same temporary opt-in to `RemoteRoute::command_with_access` and `BaseRoute::command`, and carry the marker on
  `ProcessCommand`.
- Tests: the scanner's edge cases (0 bytes, no banner, banner without newline, 1-byte chunks, echoed command, exactly 64
  KiB, one byte over, early end with and without a partial marker, NUL in the banner, binary payload preserved), each
  message variant, and `classify_uname_os`.

### PR 2: `02-provisioning-startup-banners` (`fix`)

Setup, update and uninstall.

- `SystemBackend::remote_command` opts in and returns the marker with the tag.
- `BackendFailure` gets a separate private field for the raw startup excerpt; it never goes into `context`.
  - `rendered`, `Display` and `redacted_reason` never include it, because `Display` is logged. Update `rendered`'s
    comment. Do not fix this in `automatic.rs::refused` instead: the orphan cleanup in `backend.rs` logs `Display` too.
    This plan does not edit `refused`.
  - A separate `rendered_for_app` adds it, escaped once. Only the app-facing callers use it: `fail_action`, the callers
    of `finish_preflight_failure`, and the `BackendFailure` branch of `provisioning_error`, which keeps any outer
    context.
  - Code that turns a `BackendFailure` into another error's text keeps using `Display`.
  - It is filled only for ordinary SSH routes, decided by an exhaustive method on `RemoteRoute` beside
    `stdin_idle_limit_secs`. Like that method, it matches the SSH access kind, because `RemoteRoute::Ssh` also carries
    Tensorlake.
- `capture_child_with_status` and `capture_transfer_child` wrap stdout in the reader and stay unaware of routes and
  redaction. Overflow uses the existing drain-failure path. An early end returns the normal result plus the reader
  state; `run_shell` and `remote_put` then apply "Which failure wins", keeping the transport status and the host's
  stderr (`R-2TYD7`). Secret-bearing uploads still show neither.
- Uploads: size reports are read only after the marker, so a numeric banner line cannot start the stall clock.
- `probe`:
  - Wrap stdout before `CountingReader`, and give `CountingReader` a `PreNulExcerpt` for text after the marker.
  - "No supervisor" needs the marker to have been seen and no stdout after it. Unmatched output or overflow is never
    absence, even at exit 75. Update the `CountingReader` comment.
  - On SSH routes, unmatched output and readable text after the marker give their variants, with the exit status when it
    is known and the host's stderr. Local and local-Podman probes keep the reader's own error, so
    `an_answer_that_is_not_a_hello_is_reported_with_the_readers_reason` stays as it is.
  - `ProbeStderr::observe_line` returns whether it recognized the line, and recognized lines (`REMOTE_PROBE_MARKER`,
    `REMOTE_RESOLVED_PREFIX`, `SUPERVISOR_CONNECTED_MARKER`) are not kept for display. Status records are already
    removed by their tag.
- `inspect` and `remove_directory` use `classify_uname_os`. `Unexpected` gives the after-marker variant. `Empty` fails
  with "the host did not report its operating system" and no startup-file advice. `Other` keeps today's text.
- `ssh_stand_in.rs` keeps the start marker as it keeps the tag. Update the tests that expected Farhelm's markers in
  `ProbeStderr::prefix`.
- Tests:
  - a banner in front of probe, absence, inspect, shell and upload;
  - exit 75 with unmatched output is not absence;
  - a startup file that prints and exits 3 leaves the status and stderr in the failure;
  - the session limit and exit 255 win over a banner;
  - the excerpt is present for an ordinary host and absent for a container route, a Tensorlake route and a secret
    upload;
  - an automatic update refused by startup noise logs none of the host's text (assert only that the text is absent),
    while a manual Update shows the excerpt, and `Display` keeps the explanation;
  - noisy and empty `uname -s` in both callers.
- Specs: must-change items 1 (`R-WSWT6`), 2 (`R-XWR3K`) and 3 (new provisioning rule).
- Remove `review_feedback_queue/host-setup-probe-hides-hello-error.md` and its line in the queue's `INDEX.md`.
- Add the changelog fragment (`AGENTS.md`, "Changelog fragments"). PRs 3 and 4 extend this one rather than adding their
  own.

### PR 3: `03-container-check-startup-banners` (`fix`)

Container checks and place commands.

- `SystemPlaceCommands::process` opts in for SSH places. One seam covers `uname`, Podman lookup and info, proxy and
  lingering reads, identity reads, verified commands and the lifecycle commands.
- `execute` applies its existing session-limit check first and leaves any other exit 255 to its callers as today. Then
  the startup-noise failure, a typed error like `SessionLimitRefusal`, is built like this:
  - manager-environment reads: explanation and advice only, in every field, with neither stream quoted;
  - `check: Some`: public text without the excerpt; excerpt in `inline` and `detail` after `scrub_challenge` and
    `mask_error`;
  - `check: None`: the explanation and advice, the exit status, and the stderr masked as today; never the stdout
    excerpt.
- `run_within` keeps the explanation in the public message, which becomes "<the check's reason>. <explanation and
  advice>". The excerpt stays in `inline` and `detail`. Without this, a refused launch and an agent would see only
  "could not identify the container host's operating system".
- `PodmanPlaces::identify` recognizes the typed failure before its general error arm and handles it as
  `PlaceAnswer::SessionRefused` is handled: the machine is there, and nothing is known about which one it is. So
  **Forget this host** is offered only for a host with a recorded machine and account, as `Unconfirmed`, and an address
  change is refused with the explanation (`R-S6JK2`).
- A failed marker scan fails before `accept_verified`, so it never counts as proof that something is absent.
- `probe_inner` uses `classify_uname_os`. `Darwin` and `Other` keep "containers require a Linux host"; `Unexpected`
  gives the after-marker variant; `Empty` says that the host did not report its operating system.
- Tests:
  - SSH place checks and a verified command behind a banner;
  - overflow and an early end for `check: Some`, `run_bounded`, `run_with_input` and `run_on_setup_connection`;
  - a command without a check, behind a startup file that prints to both streams and exits 1, keeps the status and
    stderr and omits the stdout text;
  - the public reason and a refused launch carry the explanation without the host's text;
  - the Forget check: no offer without a recorded machine, `Unconfirmed` with one, a confirmation refused without a
    recorded machine; an address change shows the explanation;
  - manager-environment privacy; digests scrubbed before the excerpt is cut; noisy and empty `uname -s`.
- Specs: must-change items 4 (`R-Q0BDK`, with its history entry) and 5 (new environment rule).
- Remove `review_feedback_queue/shell-greeting-reported-as-not-linux.md` and its line in the queue's `INDEX.md`. Extend
  the changelog fragment.

### PR 4: `04-session-connection-startup-banners` (`fix`)

Ongoing session connections, and the last code PR.

- Remove the temporary opt-in: `RemoteRoute` and `BaseRoute` always mark SSH routes.
- `transport.rs`: wrap `child.stdout`, and keep the wrapped reader in `DialOutput::remaining` so that `finish_stdout`
  still drains after an early broken pipe. `SshDiagnostics` answers one question for both callers: the unmatched output
  if the marker was never seen, otherwise the text after it.
- `command_failure` marks stdout as truncated when the scan overflowed or bytes after a NUL were dropped before the
  excerpt was full.
- `manager.rs`, in `ssh_failure_detail` and `timeout_detail`:
  - The new leads apply only on SSH routes (never local Podman, `R-A4PAR`), only before hello completes, and after the
    session-limit refusal and exit 255.
  - Unmatched output always gets its variant. Text after the marker gets its variant only when it is readable, so a bad
    frame length such as `[0x01, 0, 0, 0]` keeps its protocol diagnosis, and only when the attempt has no exit diagnosis
    of its own ("Which failure wins", item 4).
  - The lead replaces "the supervisor accepted the connection...". No exit status other than 255 reclassifies unmatched
    output. SSH stderr, the literal status and "; cause:" are still appended.
  - `last_error` never contains the excerpt. `ConnectionFailure.detail` starts with it. The raw excerpt does not enter
    `ssh_failure_detail` at all, because its result becomes `last_error`.
- Live connecting text shows neither stdout nor stderr. An empty end of output keeps today's exit handling, which now
  also works when a banner came before exit 75, 126, 127 or 2.
- Add the new product rule's ID to `implements_rules` in `sessions/CONTRACT.md`, which already pins `R-H3RQE`:
  `sessions` turns `last_error` into the refusal an agent sees.
- Tests:
  - direct and nested connections through a banner; a banner before exit 75, 127 and 2;
  - a banner, no marker, then exit 255 reads as an SSH failure; the session limit wins;
  - a banner, no marker, then exit 127 is not "Farhelm could not be found";
  - overflow, early end, timeout and text after the marker, with and without the connected marker;
  - output that starts with a NUL and has no marker does not mention startup files;
  - `last_error` without the host's text while the Hosts report has it;
  - local Podman never mentions SSH or startup files; malformed binary keeps its protocol diagnosis; truncation is
    marked.
- Specs: must-change items 6 to 13 (`R-WAPH7`, `R-18MN3`, `R-V5KSH`, new client contract and internals rules, `R-Z4DX3`,
  `R-6Y9YG`, new product rule).
- Remove `review_feedback_queue/startup-file-output-gives-protocol-error.md` and its line in the queue's `INDEX.md`.
  Extend the changelog fragment.
- Remove the covered entry from `TODO.md` ("Ignore ordinary remote shell startup banners and explain remaining startup
  noise cleanly", the whole entry with its plan reference).

**The agreed fallback, if session connections prove unexpectedly involved.** Ship PR 4's clearer errors from the output
`DialOutput` already captures, and leave session connections unmarked and the opt-in in place. Then:

- Narrow the `TODO.md` entry to the remaining skipping work instead of removing it, and replace its plan assignment with
  ``From plan `ignore-remote-shell-startup-banners`.``
- Remove the third queue item only if the clearer errors fix all it describes; otherwise narrow it.
- The new product rule still lands, without session connections in its first sentence and without the forced-command
  gap. Every other rule claims only what shipped.
- Log it as a DECISION and explain it in the report. Do not ask and do not block for it.

### Rules for every PR

- Cite rule IDs in comments instead of restating other modules' contracts.
- Name the tests listed above in the `enforced_by` of each new or edited rule. New rules get their IDs when written.
- A PR that fixes a queued review item removes it, or narrows it when the fix is partial, in the same change
  (`review_feedback_queue/AGENTS.md`). Read that file before touching the queue. The mentions of these items in
  `TRIAGE_OUTCOMES_ARCHIVE.md` and `product-council/` are records and stay.
- A plan-review or reviewer finding that is small, obvious and unambiguous goes into the owning PR (`plans/AGENTS.md`,
  "Trivial fixes go in the work, not the report").

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or
jj workspace containing the session's working directory (a `.git` file counts as well as a directory); an enclosing
checkout is never tried after the nearest one fails. It counts as the project when any of its remotes points at that
repository, compared as host, owner and name, whether over SSH or HTTPS and with or without `.git`.

Confirm this first. If it is not a checkout of the project, stop before the resume protocol, write nothing, the log
included, and report that the goal has to be started from a checkout of `scode/farhelm`.

Every project path in this file is relative to that checkout's root. Read the state of `main` and the bookmarks when you
start; nothing here records the planning checkout's state.

## Resume protocol and working log

The working log is the plan's record, `plan/ignore-remote-shell-startup-banners`. After claiming the plan, run
`cargo xtask records path plan/ignore-remote-shell-startup-banners` from the checkout root; `log.md` in the directory it
prints is the log, and `notes/` beside it holds what earlier holders left. `plans/.agents/outside-files.md` governs how
records are read, written and pushed. Never create a log beside the checkout or inside the repository.

Right after the checkout check, invoke the `agent-resumeable` skill with that `log.md`'s absolute path, resolved at run
time. If the log holds work from an earlier holder or session, or the plan has open
`plan/ignore-remote-shell-startup-banners/*` PRs, this is a resume: read all of it, compare it with reality (what GitHub
shows, the PRs, the working copy), do the resume check of `plans/.agents/executing.md`, "Executing one plan", step 7,
and carry on from there. Otherwise it is a fresh start. Never start over because a session did.

## Execution mode: no-workhorse

The maintainer chose no-workhorse mode explicitly.

- No unit of your own decomposition goes to a weaker model or a lower effort than your own.
- Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If galaxy-brain is already
  active when the run starts, this is the user's express instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering whenever they would finish the work sooner
  without costing quality. Whether to use them is your call. Concurrent agents that might conflict can run in separate
  worktrees or jj workspaces whose results you merge back. You own the stack and every PR.
- Give a sub-agent a bounded unit within the outline; an unapproved new mechanism is outside its task. If it finds that
  it needs one, it leaves that part unbuilt and reports the dependency, with checks and incomplete work stated honestly.
- A sub-agent whose model is not available natively is launched through `scode-harness-shellout`.

These are exempt from the rules above, because `plans/AGENTS.md`, "Sub-agents this file requires", demands them or this
goal does. None is routed through galaxy-brain:

- the resume check, the cold read of a Blocked question, and the cold read of the report: fresh-context, read-only,
  native sub-agents on your own model;
- the spec-compliance review, one reviewer per shard when the routing is split: the same;
- the user-facing text review, once at the very end, over the whole stack: `gemini-4-neon` at `high` effort through
  Antigravity, never another model (`.agents/user-facing-text-review.md`). This stack changes user-visible error text,
  so it is due;
- the review gate below, at the model and effort it names;
- scope reassessment, at your own model and effort.

## PR discipline

- Build the work as one linear stack of reviewable PRs with the `jjstack` skill, in the shape under "PR stack". Err on
  the side of small PRs, but create no churn: code added in one PR and deleted in a later one means the stack should
  have been shaped differently. The temporary opt-in of PRs 1 to 3 is the one planned exception.
- When a PR needs correcting, restructure the stack instead of stacking a correction on top. That holds for all of the
  plan's own open PRs, ones an earlier run built included.
- The base is `main@origin`, or the plan's own open PRs on a resume, set up per `plans/.agents/executing.md`, "Executing
  one plan", step 6. It is never another plan's PRs. Once set up, stay on it: never rebase onto `main@origin` mid-stack
  or before delivery. The landing monitor owns that rebase.
- PRs are drafts. Never mark one ready and never merge one.
- Before every push of a plan bookmark, follow step 9 of that section, the check that you still hold the claim included.
- Never edit `plans/`. Never edit `website/src/content/docs/` or `scripts/docs-shots/`; the custom-agent contract page
  is the one general exception, and this plan does not touch that contract. If a docs writer could miss something from
  the diff and the `CONTRACT/` parts (the forced-command login is a candidate), you may leave a short pointer note in
  `website/docs-notes.d/`.
- Commit messages and PR titles follow `AGENTS.md`, "Conventional Commits"; changelog fragments follow `AGENTS.md`,
  "Changelog fragments"; checks and tests follow `AGENTS.md`, "Tests and validation", and the files it names. Read them
  as they stand when you run.

## Review gate

Before finishing any PR, have its changes reviewed by a single fresh-context agent on **`opus` at `high` effort**. This
is an explicit demand for that model and effort, not a unit to choose a model for. "Fresh context" means the reviewer
starts with none of your conversation. Launch it natively, or through `scode-harness-shellout` when you cannot reach
that model natively; that skill's harness files own the launch mechanics.

The prompt has to carry the charter below in full, and name the repository root (the checkout you run in, filled in at
run time), the commit range or bookmark to review, this goal file with its `## Decisions`, and the file the findings go
to. The reviewer has nothing else. When the PR changes tests or their fixtures, add the full text of
`.agents/test-authoring.md`, as `AGENTS.md`, "Tests and validation", asks.

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address what it finds before moving on. Finish this gate, and resolve its findings, before launching a spec-compliance
review of the same PR (`plans/.agents/executing.md`, "Executing one plan", step 8).

## Scope reassessment

Before implementing a substantial departure from the implementation outline, get a fresh-context review of it at your
own model and effort. Supply the TODO entry, the maintainer's decisions, the outline, the current diff, and the proposed
departure: what changed, why it is necessary, and which simpler alternative was ruled out. Use this charter in full:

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

Signs of such a departure, as examples and not a blacklist: a new parser, registry, recovery protocol or compatibility
layer; a mechanism that does the job of an existing one; a generalization the outline did not plan. Here, a second
stdout scanner, a second SSH argument builder, or one error type per surface would be such signs. Repeated corrective
reviews of the same component also call for reassessing whether it is needed before another repair round. Reuse a review
that can already answer the question; do not schedule periodic ones or review every helper.

A close reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within the
agreed scope: decide it after the reassessment and log it as a DECISION. Anything beyond that follows "Unattended
fallback". A reviewer cannot authorize weaker behavior.

## Resource watchdog

Mandatory. Unattended runs fan out builds and worktrees, and a full disk or an out-of-memory kill ends one with no
signal. Start the watchdog right after the resume protocol and before the first delegation or heavy build, and keep it
running until the plan closes. Use the Deno script `scripts/watchdog` bundled with the `scode-build-goal` skill; do not
write your own. Find that skill's directory at run time through your harness, and resolve symlinks (`realpath`) so the
script is the same file whichever harness runs this. Its module docs describe each subcommand's output.

**What it watches.**

- The status file is `farhelm-plan-ignore-remote-shell-startup-banners-watchdog.json` in the parent directory of the
  executing checkout, derived as `plans/.agents/outside-files.md`, "Files outside the repository", says. It is never in
  the record's directory.
- Pass each watched path to `sample` as `--path`, in absolute form resolved at run time: the root of the checkout you
  run in, the home directory, the system temporary directory, the directory holding the status file, your own scratch
  directory, and any worktree or build directory you later create on another filesystem (restart the sampler with it
  added; a path that no longer exists is measured at its nearest existing parent).
- The interval is 60 seconds. Keep the script's default alert levels: a filesystem under 5 GiB free (or under a quarter
  of its size, for one smaller than 20 GiB), or under 10% free while also under 20 GiB; memory, any cgroup limit
  included, under 10% available while also under 4 GiB. It reports a shortage once, again each time the resource loses
  another quarter, and once when it recovers.

**Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
status file is two sample intervals old, which catches a sampler that hangs without exiting. Keep the two in step:
whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An expiry
notice is routine; a monitor exit is a monitoring failure.

**Codex.** Load the `skillette` skill and follow its `skillette-codex-wake-on-exit` entry. Arm the observer,
`watchdog observe --status <file> --exit-on-event`, and then the sampler, with the same arguments as in Claude Code, as
two separate runs through that mechanism. Then run `check` and keep working.

- The observer goes first because it relays only events recorded after it started. The sampler never exits on purpose,
  so its run wakes the session only if it dies.
- The observer exits with status 10, printing the event, on the first event the sampler records after the observer
  started, or on a heartbeat going stale (one already stale when it starts does not count). On that callback,
  acknowledge it and arm a fresh observer.
- After a `STALE`, also stop the hung sampler with `wake-on-exit stop` (which queues no wake-up), act on any alert in
  that run's `stdout.log`, since it may have been unable to write the status file, and arm a new one. Then run `check`
  and act.
- Stop this session's own runs only through their handles. The wake-up arrives when the current turn ends, and only an
  interactive session with a connected client receives it; a `codex exec` session uses the fallback.

**Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
file on a timer, do not lengthen the interval to save model turns, and do not count a process-exit notification as
delivering alerts from a sampler that is still running. Without `deno` there is no watchdog, which counts as a dead
monitor: launches pause until it is installed.

**Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status files
in your scratch directory with `--interval 5`, run the same way as the real ones:

- a sampler run with `--synthetic-alert` delivers an `ALERT`;
- a sampler killed through the `pid` in its status file is reported as an exit;
- a sampler run with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed.

In Codex these callbacks, like the real ones, arrive at turn ends. Stop the throwaway runs afterwards.

**Acting on it.**

- A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to act, not to note:
  stop launching delegates and heavy builds, remove gated worktrees and build caches the run owns, wait for or kill the
  delegate most likely responsible, and resume launches only once `check` passes. Other agents share this machine: touch
  only what is yours (`AGENTS.md`, "Sharing the machine with other agents"). When nothing you own can free enough,
  record it in the log as a blocker with launches paused, and give the claim back per `plans/.agents/executing.md` if it
  cannot be cleared.
- A monitoring failure (a `STALE` or `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable
  source) pauses new launches until monitoring is restored and `check` passes. Restart a dead or hung sampler, after
  stopping a hung one (its Monitor, its wake-on-exit run, or the `pid` in the status file), so that two never write the
  same status file. A sampler that dies again before writing a sample, or a source that stays unreadable after a
  restart, is logged as a blocker and not retried before the next natural boundary; launches stay paused.
- A `RECOVERED` or `FRESH` line needs nothing beyond that `check`.
- Run `watchdog check --status <file>` before every new workload launch, batched with other required observations, and
  at natural boundaries: a delegate returning, a PR finished, a handoff.

**Lifecycle.** Record the monitor handles (Monitor task ids, or wake-on-exit run ids and directories), the status and
watched paths and the delivery mechanism in the log, and carry the watchdog's state in every handoff note. When the
status file's heartbeat is still fresh at the start of a session, an earlier session's monitors are still running: stop
them through the handles the log records where that works, and otherwise kill the `pid` the status file names, before
starting your own. Ignore callbacks from runs this session did not arm. A resumed session runs `check` before its first
launch, because the sampler does not repeat an alert it already delivered. Stop the monitors you own (`TaskStop`, or
`wake-on-exit stop`) when the plan closes.

## Decision logging

Log major design decisions in the working log as they happen, under a scannable `DECISION` label with the alternatives
you considered, especially ones that could reasonably have gone another way. The maintainer will ask for them later in
order to revisit them, so an unlogged decision is a hidden one.

## Unattended fallback

Nobody watches this conversation, so never ask the maintainer anything in it. That includes an optional question, an
offer of more work, a menu of next steps, a harness question tool or approval prompt, and a turn that ends waiting for a
confirmation. A question asked here reaches nobody and stalls the plan. Every fork goes one of two ways:

- **You decide it.** Routine implementation choices within the agreed scope, and the agreed fallback for PR 4. Take the
  option that best fits this plan, its Decisions and the specs, log it as a DECISION, and carry on. Remove unnecessary
  machinery the planner invented when the requested behavior and the repository's constraints still hold without it.
- **It is a block.** A material scope expansion, a weakened guarantee, omitted required behavior, or a rule change that
  needs the maintainer and is not listed under `### Must change`, when no agreed fallback covers it. A review finding or
  a logged decision is not authorization. Finish the independent authorized work, then block as
  `plans/.agents/executing.md`, "Executing one plan", step 10, describes.

Things the maintainer should know and possible follow-ups are neither: write them as statements in the report. When a
decision reduces the scope, rewrite the active obligations and remove the excluded code and checks rather than keeping
them as leftovers.

## Done criterion

The goal is achieved when every PR of the stack exists as an open draft and has passed its review gate, the stack
together meets the acceptance criteria, and the latest `## Decisions` entry, if there is one, is satisfied. Merging is
not part of it. Delivering the report is your closing step under `plans/.agents/executing.md`, "Executing one plan",
steps 11 and 12, after the whole-stack spec-compliance review and the user-facing text review.

## Spec compliance

The drafted plan had two spec-compliance passes at planning, and every finding was resolved in the text above. The
maintainer authorized the spec updates that follow from this plan, so each edit below is covered. Each entry is marked:

- **Maintainer-confirmed**: the edit changes a rule the maintainer confirmed earlier, or adds an accepted gap, and the
  maintainer accepted the behavior behind it when settling this plan. They did not dictate the wording.
- **Routine**: it follows directly from the TODO entry and the settled behavior.

Execution-time reviews run per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11. When a pass has to be
repeated is decided by `.agents/spec-compliance-review.md`, "Repeating a review", and nothing here adds to it. A rule
change this section does not list, if it needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the
maintainer"), is a block. Verified local text and spec corrections do not restart ordinary code review, scope
reassessment or unaffected runtime checks.

### Must change

New rules get their IDs when written. If the PR 4 fallback applies, items 6 to 13 claim only what shipped.

1. **`R-WSWT6`** (`crates/farhelm-helm/src/provisioning/INTERNALS.md`, PR 2). Routine.
   - Current: "The status wrapper leaves stdout unchanged: it carries the same data and framed messages as without it."
     Heading: "Stdout is untouched". Detail: "The status record goes to stderr only."
   - New: "The status record goes to stderr only; SSH provisioning routes prepend a per-invocation
     `farhelm-stdout-start-v1` line on stdout and strip a bounded prefix through it, leaving the command's payload data
     and framed messages unchanged."
   - New heading: "The command's stdout is untouched".
   - New detail: "The status record goes to stderr only. On SSH routes the helm strips stdout up to and including the
     start marker before it reads command output, transfer size reports (`R-6TQR6`) or protocol frames. Local routes
     stay unmarked."
2. **`R-XWR3K`** (`crates/farhelm/CONTRACT.md`, PR 2). Routine.
   - Current: "`farhelm internal stdio` exits 75 when its initial socket dial finds no socket or is refused, and 1 on
     any other initial dial failure; positive absence also needs the probe's start marker and empty stdout."
   - New: "`farhelm internal stdio` exits 75 when its initial socket dial finds no socket or is refused, and 1 on any
     other initial dial failure; positive absence also needs the probe's start marker and empty stdout after the
     command's stdout start marker (or empty stdout on unmarked routes)."
   - Current detail: "A remote provisioning probe reads exit 75 from its tagged command status record."
   - New detail: "A remote provisioning probe reads exit 75 from its tagged command status record. Over SSH, a bounded
     remote shell startup banner before the per-invocation stdout start marker is stripped before checking that command
     stdout is empty; non-empty stdout without a matching start marker is a startup-noise failure, not positive
     absence."
   - Add the new absence test to `enforced_by`, written from the repository root.
3. **New rule** (`crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 2). Routine.
   - Current: no current rule.
   - New: "Remote SSH provisioning probes, commands and uploads skip up to 64 KiB of shell startup output. After the
     session-limit and SSH exit 255 diagnoses, a failure explains remaining startup noise and advises silencing it,
     never quotes Farhelm's own marker or status lines as host output, and never reports a noisy `uname -s` as an
     unsupported operating system. The app may show a bounded, escaped excerpt for ordinary SSH hosts; logs and
     environments' setup never have it. Secret-bearing uploads keep their fixed failure text."
   - Detail: overflow ends the command at once; an early end waits for exit and stderr; startup noise comes before a
     missing status record and, like it, includes the transport status and host stderr (`R-2TYD7`), except on
     secret-bearing uploads; upload progress is read only after the marker (`R-6TQR6`); settings files are read only
     after the marker (`R-JS8RW`); environments get no excerpt because agents can start their setup; empty `uname -s`
     output is not startup noise.
4. **`R-Q0BDK`** (`crates/farhelm-helm/src/environment/INTERNALS.md`, PR 3). Maintainer-confirmed: the rule was
   confirmed on 2026-12-19 and extended on 2026-12-24. Record this plan's approval in
   `spec-lore/crates/farhelm-helm/src/environment/HISTORY.md` per `R-SMCM7`.
   - Current: "Raw user-manager environment output (`busctl` / `systemctl --user show-environment`) stays private;
     Podman probe, place, and build failures surface bounded, control-escaped command stderr, exit status, and
     OS/timeout errors with proxy URL userinfo/passwords (and any Farhelm-supplied secrets) masked, leaving `no_proxy`
     and unauthenticated proxy hosts readable. Verified place errors omit machine IDs, UIDs and check/proof digests. See
     detail for short passwords, transformed credentials and an `@` in a proxy URL's path."
   - New: the same text, with this sentence added before "See detail for...": "When remote shell startup noise hides a
     non-manager-environment command's start marker or corrupts `uname -s`, GUI-only check failures may also quote a
     short bounded, control-escaped excerpt of that output with the same masking and challenge scrubbing."
   - Detail addition: "Ordinary failures still quote only status and stderr. Manager-environment reads omit all raw
     output even then. Commands without a check never put startup output from stdout in their error; they keep the exit
     status and masked stderr. Masking runs before the excerpt is shortened."
5. **New rule** (`crates/farhelm-helm/src/environment/INTERNALS.md`, PR 3). Routine.
   - Current: no current rule.
   - New: "SSH Podman checks and place commands strip the bounded stdout start-marker prefix before parsing output or
     `R-M94MJ` proofs, never report a noisy `uname -s` as non-Linux, and keep raw startup output out of logs and agent
     replies (`R-Q0BDK`, `R-H3RQE`)."
   - Detail: local places stay unmarked; a failed scan fails before the proof check, so it never proves absence
     (`R-PZCF1`); the session-limit refusal comes first (`R-3WMEJ`); a host whose startup noise hid the identity check
     has answered, so it is unconfirmed rather than unreachable (`R-S6JK2`).
6. **`R-WAPH7`** (`crates/farhelm-helm/src/client/CONTRACT.md`, PR 4). Routine.
   - Current: "Without a current connected marker a timeout stays uncertain between logging in and an older remote,
     unless this helm process already saw the marker for the same destination, program and state directory."
   - New: "Without a current connected marker or observed pre-hello startup noise on an SSH route, a timeout stays
     uncertain between logging in and an older remote, unless this helm process already saw the marker for the same
     destination, program and state directory."
   - Detail addition: "When startup noise already arrived on an SSH route, the timeout reports it instead."
7. **`R-18MN3`** (`crates/farhelm-helm/src/client/CONTRACT.md`, PR 4). Routine.
   - Current: "A missing status, a signal or a failed wait never invents a numeric exit code; already observed malformed
     or partial protocol data keeps its protocol diagnosis."
   - New: "A missing status, a signal or a failed wait never invents a numeric exit code; already observed malformed or
     partial protocol data keeps its protocol diagnosis and pre-hello startup noise on an SSH route keeps its own, and
     an exit status replaces neither, except that SSH exit 255 outranks startup noise (`R-V5KSH`, or `R-3WMEJ` for a
     refused container-host session)."
   - Detail addition: "Startup noise is output over the skip limit, or readable output without a start marker when the
     output ended or the deadline passed. Other output without a start marker means that the host did not run Farhelm's
     command, and is reported as that with the same precedence. Readable text after the marker is protocol data that
     Farhelm explains as unexpected text from the host, not as startup output; a natural exit that already has a
     diagnosis keeps it. Other bytes after the marker are malformed protocol data."
8. **`R-V5KSH`** (`crates/farhelm-helm/src/client/CONTRACT.md`, PR 4). Routine.
   - Current: "Before hello, natural ssh exit 255 means a connection or login failure, 126 and 127 a remote Farhelm that
     could not be executed or found, 75 no supervisor running (with the start command when it can be shown exactly,
     otherwise a description), and any other status a failed remote command (known gap in detail)."
   - New: the same text, followed by: "Over SSH, statuses other than 255 mean this only when the start marker was seen
     or the host printed nothing (`R-18MN3`)."
   - Detail addition: "Over SSH, a status other than 255 has these meanings only when the start marker was seen or
     nothing was printed. Otherwise the status may be a startup file's own, and the failure is startup noise
     (`R-18MN3`)."
9. **New rule** (`crates/farhelm-helm/src/client/CONTRACT.md`, PR 4; the `[[owns]]` claim lands in PR 1).
   Maintainer-confirmed for its accepted gap, otherwise routine.
   - Current: no current rule.
   - New: "SSH routes built through `RemoteRoute` and `BaseRoute` skip up to 64 KiB of remote shell startup output
     through a per-invocation start marker without changing the wire protocol; local routes and Tensorlake builder
     shells stay unmarked. Empty output before the marker keeps the ordinary exit diagnosis; remaining startup noise is
     explained with advice to silence it. For a failed supervisor connection, what the host printed appears only in
     Hosts and Copy (`R-H3RQE`). A login whose SSH server forces its own command cannot connect (accepted gap in
     detail)."
   - Detail: the excerpt limits; preserved `R-6E396`; exit 255 and `R-3WMEJ` first; local Podman never gets SSH advice
     (`R-A4PAR`); live connecting text never shows it (`R-SGMFC`). "Accepted gap: a login whose SSH server forces its
     own command never runs Farhelm's start marker, so Farhelm cannot connect to it, even if it was set up by hand to
     run Farhelm's proxy (`R-HNJRC`). The error says that the host did not run Farhelm's command rather than advising to
     silence startup files (`R-EF0DR`)."
10. **New rule** (`crates/farhelm-helm/src/client/INTERNALS.md`, PR 4). Routine.
    - Current: no current rule.
    - New: "The start marker is printed by the outer remote login shell with its literal split across `printf`
      arguments, followed by `exec`; the helm strips it before command capture or protocol framing."
    - Detail: why it is split (an echoed command cannot match), why `exec` (exit statuses, no extra shell), and that
      skipped bytes do not count against capture limits. "The marker shows that startup files have finished, not that
      nothing else will print: a job they left running can still write after it."
11. **`R-Z4DX3`** (`crates/farhelm-helm/src/manager/INTERNALS.md`, PR 4; detail only). Routine.
    - Current detail: "Spawning SSH alone establishes only that the helm is connecting to the host. A remote connected
      marker establishes waiting for hello; without one, the timeout wording follows the SSH transport's
      marker-capability evidence."
    - New detail: "Spawning SSH alone establishes only that the helm is connecting to the host. A remote connected
      marker establishes waiting for hello; without one, the timeout wording follows the SSH transport's
      marker-capability evidence (`R-WAPH7`), except when observed startup noise already explains why the handshake
      could not begin."
12. **`R-6Y9YG`** (`crates/farhelm-helm/src/manager/INTERNALS.md`, PR 4). Routine.
    - Current: "An expired ordinary attempt names the last observed connection stage; the ladder and re-probe cadence
      carry on as for any failure."
    - New: "An expired ordinary attempt names the last observed connection stage, or the startup noise seen before hello
      on an SSH route (`R-WAPH7`); the ladder and re-probe cadence carry on as for any failure."
13. **New product rule** (`CONTRACT/hosts-connection.md`, PR 4). Maintainer-confirmed for its accepted gap, otherwise
    routine.
    - Current: no current rule.
    - New: "Farhelm ignores ordinary text that a remote host's shell startup files print, up to a fixed limit, during
      setup, updates, uninstall, container checks and session connections. When such text still breaks something, the
      error says so, advises silencing startup output for commands run over SSH, never quotes Farhelm's own marker or
      status lines as host output, and never calls a supported operating system unsupported. Hosts, setup, Update and
      uninstall of an ordinary SSH host, and container host checks other than reads of the user manager's environment
      also quote a short excerpt of what the host printed. Other errors only explain it, secret-bearing uploads keep
      their fixed failure text, and logs and agent replies never contain it (`R-H3RQE`). A login whose SSH server forces
      its own command cannot connect (accepted gap in detail)."
    - Detail: "A connection or login failure and a container host's session limit are reported ahead of startup noise.
      Text printed after Farhelm's command started is reported as unexpected text, not as startup output. Setup inside
      environments, container commands other than the host checks (such as Delete, start and the leftovers list) and
      session refusals explain without an excerpt, because agents and logs can receive their errors. Text that was
      skipped before Farhelm's command started is expected output, so a later failure's report does not include it. An
      excerpt that was cut is marked as cut. The command that Hosts shows is the real one, marker included." Then the
      accepted-gap sentences of item 9.
    - Manifest: `implements_rules` in `crates/farhelm-helm/src/sessions/CONTRACT.md` gains this rule's ID.

`R-H3RQE` and `R-S6JK2` keep their text.

### Must honor

- **Root `INTERNALS.md`:** `R-48XTJ`, `R-AC1JV`, `R-R73TB`, `R-7NVTN`, `R-F64VS`, `R-SMCM7`, `R-STXSN`, `R-4DGJ9`,
  `R-Y8JWQ`, `R-KT45S`, `R-YNDD0`: branch on transport route only, leave the wire protocol and `farhelm` binary alone,
  add no sweep or lock, respect confirmed decisions.
- **`CONTRACT/global.md`:**
  - `R-0GZCQ`: each failure names its real cause and a remedy that works.
  - `R-EF0DR`: a login that forces its own command gets a clear, true message.
  - `R-BN9KY`, `R-3EAYV`, `R-S4PS3`, `R-CZJE4`, `R-X0VQ2`, `R-2N1JJ`, `R-0T985`, `R-569FE`, `R-7RVP9`, `R-9TEP1`,
    `R-765KA`: host output is untrusted, bounded and kept out of agent replies; commands work in bash and zsh; one noisy
    host cannot affect others.
- **`CONTRACT/security.md`:** `R-AN2WP`, `R-Q11V7`, `R-6DKB4`, `R-75P3H`, `R-1X954`, `R-R70J7`, `R-07RYQ`, `R-4MRGE`:
  SSH overrides, `--`, escaping, and no host text in copyable commands.
- **`CONTRACT/hosts-connection.md`:** `R-H3RQE`, `R-FNM4N`, `R-9AFPY`, `R-SD8RV`, `R-N7N6P`, `R-QMF7T`: unexpected
  output stays in Hosts and Copy with truncation marked; aliases, sign-in privacy and failure retention are unchanged.
- **`CONTRACT/hosts-provisioning.md`:**
  - `R-1GV0H`, `R-TVFTQ`, `R-5JEKM`, `R-R7GRE`, `R-B0KKN`, `R-CTVMY`, `R-AZHTV`, `R-77V0C`: discovery first, setup
    offered only on proven absence, upload stall handling.
  - `R-V0PFN`, `R-27MHZ`: startup noise stops an Update whose installed version could not be read; it must not become
    "no readable version", which lets Update go ahead.
  - `R-ZXJSR`, `R-6WP69`: the helm logs why an automatic update was refused, without the host's startup text; failures
    show as ordinary Update failures.
  - `R-C8FF5`, `R-SJSYW`, `R-X4H7J`: a failed scan is never proof that a unit is gone or that no session runs.
  - `R-23V6X`: optional privileged steps still degrade.
- **`CONTRACT/hosts-supported-setup.md`:** `R-WSXKJ`, `R-AV7W7`, `R-ET42T`, `R-5TGQN`, `R-X6YMD`, `R-TXR86`, `R-5SQ6A`,
  `R-CAMDZ`, `R-HNJRC`: real unsupported systems are still refused; missing status records still fail; `R-HNJRC` covers
  the forced-command gap.
- **`CONTRACT/environments-containers.md`:**
  - `R-S6JK2`: a noisy host has answered. Forget is not offered for it without a recorded machine, and the question
    states the real finding.
  - `R-2XF7D`, `R-8A4M7`, `R-CNTV1`, `R-CWJ7Q`, `R-DNXMR`, `R-TV9YX`, `R-19PR4`, `R-31EF2`, `R-EC0HD`, `R-A4AXM`,
    `R-VJVZW`, `R-KWVGX`, `R-8HYVR`, `R-XJNJ2`, `R-0H1RR`: checks add no requirements and change nothing; identity
    checks fail closed.
- **`CONTRACT/environments-recipes.md`:** `R-JP9V3`: delivery warnings stay bounded, escaped and free of secrets.
- **`CONTRACT/agent-cli-environments.md`:** `R-J2P84`: agents receive the launch's result, which is why environment
  setup has no excerpt.
- **`crates/farhelm-helm/src/client/CONTRACT.md`:** `R-7NBWR`, `R-231M2`, `R-52NYZ`, `R-YFKMM`, `R-3GXKQ`, `R-A4PAR`,
  `R-SKG2F`, `R-07TAA`, `R-J37MS`, `R-X2H20`, `R-QT6FT`, `R-FY6S1`, `R-6E396`, `R-HV1Q8`, `R-SJP4K`, `R-1PCRK`,
  `R-3WMEJ`, `R-PY2WX`, `R-GZX6D`, `R-SGMFC`, `R-9T0QR`: one route and one SSH command builder, stdio innermost,
  session-limit wording first, no SSH claims for local Podman, a completed hello outranks other evidence.
- **`crates/farhelm-helm/src/client/INTERNALS.md`:** `R-Y082R`, `R-YAGP2`, `R-S0XTZ`, `R-TJX56`, `R-X35DS`, `R-9242Z`:
  quoting per shell, settle time, child ownership.
- **`crates/farhelm-helm/src/provisioning/CONTRACT.md`:** `R-4V8Y6`, `R-36WYV`, `R-2S9FC`, `R-JSRGA`, `R-DMXPN`,
  `R-3ZEX9`, `R-G0382`, `R-ESM6M`, `R-2JS9V`, `R-KKKEH`, `R-0AYHN`, `R-G5B1P`, `R-SX9JE`, `R-K8PV2`, `R-Y1A56`: probing
  order, skew, private uploads, uninstall checks.
- **`crates/farhelm-helm/src/provisioning/INTERNALS.md`:** `R-GDKME`, `R-R0Y41`, `R-6TQR6`, `R-JSKTR`, `R-M57EV`,
  `R-2TYD7`, `R-6GT58`, `R-AY3TB`, `R-GYNR5`: a missing record still fails the step with transport status and stderr; OS
  check first; upload progress.
- **`crates/farhelm-helm/src/environment/CONTRACT.md`:** `R-EKE6Y`, `R-PD32Z`, `R-0NTQR`, `R-0GR9Q`, `R-H9ZJQ`,
  `R-A7P8K`, `R-88QNM`, `R-4NBG4`, `R-2TAVV`, `R-HMJBJ`, `R-98BXK`, `R-3RFY3`; **its `INTERNALS.md`:** `R-B0FVE`,
  `R-7TNT4`, `R-5AQEC`, `R-M94MJ`, `R-PZCF1`, `R-420ZY`, `R-4H1R8`, `R-W163T`, `R-2CNX9`, `R-FV4SS`, `R-ARS4Z`: bounded
  checks, same-shell proof, environment stripping, no provider branches; noise is never destruction evidence, and a
  status lookup it hides is unanswered.
- **`crates/farhelm-helm/src/tensorlake/INTERNALS.md`:** `R-6Q91W`, `R-K9DPW`, `R-5K63X`, `R-80YAP`: builder shells stay
  unmarked and bounded; sandbox hosts use the ordinary route.
- **`crates/farhelm-helm/src/credentials/CONTRACT.md`:** `R-TD045`, `R-JS8RW`, `R-RACCN`, `R-B3HPR`;
  **`crates/SHARED/agent-credentials.md`:** `R-Q5FB2`, `R-EAJ19`: secret uploads and settings contents stay out of
  errors.
- **`crates/farhelm-helm/src/manager/`:** `R-SKZ9H`, `R-NH767`, `R-SRMYE`, `R-D77PC`, `R-PGBW2`;
  **`crates/farhelm-helm/src/agent_requests/CONTRACT.md`:** `R-1QASV`, `R-4K56R`;
  **`crates/farhelm-helm/src/sessions/CONTRACT.md`:** `R-85V5V`: connection states, stages and retries; agents and the
  app get the same refusal, which is why the refusal has no excerpt.
- **`crates/farhelm/CONTRACT.md`:** `R-H2BKR`, `R-HC5E9`, `R-4KHFN`, `R-39S58`, `R-1ABB0`;
  **`crates/farhelm-proto/CONTRACT.md`:** `R-AF6SM`, `R-KMQPJ`, `R-YNFPR`, `R-0V1J5`, `R-069ZK`, `R-GFD8X`: stdio proxy,
  version output, framing and heartbeat unchanged.
- **`crates/gui/farhelm-gui/src/components/CONTRACT.md`:** `R-7KPFS`, `R-BHA03`, `R-3K9DF`, `R-V21EK`: host text goes
  through the existing display path.

### Concern answers

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: no. The marker is printed by the outer login shell
  and removed before the first frame byte is read. It is per command and never stored.
- What an older or newer component sees (wire messages, persisted formats, fixtures): no. `ConnectionFailure` gets no
  field, and an older remote `farhelm` is started with the same arguments.
- What survives a restart, installer or updater layout, the CLI surface agents are taught: no change. Agent refusals
  gain the explanation, never the host's text.
- Outbound connection, credentials, trust, destructive action: yes. The work touches the boundary for untrusted host
  output and the check behind **Forget this host**. Contracts opened: `CONTRACT/global.md`, `CONTRACT/security.md`,
  `CONTRACT/hosts-connection.md`, `CONTRACT/hosts-provisioning.md`, `CONTRACT/environments-containers.md`, and the
  `client`, `provisioning`, `environment`, `sessions` and `crates/farhelm` contracts.
- Per-harness or per-provider branch: no. The excerpt decision is an exhaustive method on the route.

## Release note

No release note needed.
