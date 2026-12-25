# Agents' farhelm commands answer cleanly

An agent that runs a `farhelm` command gets its answer, and a refusal names what is really wrong and what to change. The
same goes for a person who runs `farhelm helm checkout-config` or `farhelm licenses`.

## Goal

- A message file over 64 KiB is refused as too long, whatever language it is written in. Only a file within the limit
  that isn't valid UTF-8 is refused as not UTF-8.
- An agent command that waits for your approval no longer crashes when nobody reads its error output, and still prints
  its result. The same holds for the notices printed after a Delete and with a cut listing.
- When the connection to a remote host breaks while data flows, the line it leaves names the operating system's reason.
- `farhelm licenses` ends quietly when its reader stops early, and still reports any other write failure.
- The `--json` listings write hidden and direction-changing characters as JSON escapes. A program reads exactly the same
  values as before.
- The help of `farhelm agent clone` says that an omitted title comes from the source session, and so does an omitted
  folder, except for a sandbox or container session.
- The agent manual says that opening a link can wait for your approval.
- `farhelm helm checkout-config` shows a machine's name beside its number wherever it shows the number: in the refusal,
  in the confirmations and in `show`.
- A refused `farhelm agent create` names `--cwd` or `--recipe` instead of "a flag", in a sentence that reads properly.
- A link over 4096 bytes is refused on the asking agent's host, so it can't break that host's connection.
- A long thought, notice or prompt in the Farhelm interface stays within the size limit for one event, even when it is
  full of control characters.

## Outcomes

All are `fix code`.

- `approval-notice-panics-on-closed-stderr.md`, PR 1: print the waiting notice, Delete's notices and the truncation
  notice with a write that ignores failure, as create and clone do. Optionally widen the rule to every notice printed
  around an accepted request. About 30 lines.
- `licenses-output-panics-on-closed-pipe.md`, PR 1: write the text with a call that treats a closed output as a normal
  end and reports other failures. About 15 lines.
- `stdio-proxy-drops-connection-error-cause.md`, PR 1: print the full error chain, as the neighboring command does.
  About 2 lines.
- `long-prompt-file-refused-as-not-utf-eight.md`, PR 2: read the bytes, check the size, and only then decode. Add a test
  with a multi-byte character at the limit. About 20 lines.
- `agent-json-listings-print-raw-hidden-characters.md`, PR 2: write those characters as JSON escapes, so programs decode
  the same value and the terminal shows nothing misleading. About 40 lines.
- `agent-clone-help-says-this-session.md`, PR 2: change both lines to name the source session's folder and title. About
  2 lines.
- `agent-manual-omits-open-url-approval-wait.md`, PR 2: add opening a link to the list of actions that wait, and add the
  phrase to the existing manual test. About 5 lines. Size gate: over about 100 lines (code, tests and docs, not counting
  `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment) blocks and goes back to the maintainer.
- `checkout-config-host-number-not-shown.md`, PR 3: show each machine's name beside its number in the refusal, the
  confirmations and the settings output. The entry's larger option, accepting a name for `--host`, isn't taken. About 30
  lines.
- `agent-create-recipe-refusal-names-no-flag.md`, PR 4: map the folder to `--cwd` and the placement to `--recipe`,
  reword the folder reason so that it reads after an option name, and extend the existing test. About 30 lines.
- `agent-open-url-request-unbounded.md`, PR 5: refuse links over the existing 4096-byte limit in the supervisor before
  relaying them, with a test. About 25 lines.
- `trailing-fit-event-omits-json-envelope-headroom.md`, PR 6: subtract each kind's own encoded empty event before
  dividing by six, as the reply arm does, and extend the existing test to thoughts, notices and prompts. About 45 lines.
  Size gate: over about 100 lines, counted the same way, blocks and goes back to the maintainer.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

By the maintainer, on 2026-12-24:

- Every message that says something untrue, or gives advice that can't work, gets the smallest correction that makes it
  true. (Message file, clone help, checkout settings, recipe refusal.)
- An action that fails, is refused or is dropped always says so where the user is looking. The only reason not to fix
  such a thing would be a rare, minor case that needs something extremely complex. (Waiting notice, connection error,
  licenses.)
- Every question and approval shows the whole action. For the listings that means escapes that leave the values alone.
- An oversized request is refused instead of dropping the connection. (Links.)

The manual and the event size were recorded without asking, because a rule already requires both.

By the planner:

- **R-MCNT4 is widened**, as the outcome offers. Otherwise the rule would keep describing two commands while five
  notices follow it. It is no rule about approvals: it says how a notice is written, and changes nothing about who is
  asked or what an answer does. So its fix may share a PR.
- **The warning before a self-restart stays as it is.** It is printed before anything is sent, so nothing is lost, and
  the outcome's entry says so. A Restart that went ahead with its warning unread would be a new behavior.
- **The JSON escapes cover what the tables spell out**, decided by `shown_chars` in `farhelm-proto`. That is the one
  decision Farhelm uses for shown text, and it leaves a real emoji alone.
- **The schema version of the listings stays 8.** It moves when a value changes its meaning or goes. An escape changes
  neither.
- **Checkout settings: names only.** Accepting a name for `--host` is the larger option, about 100 lines and a rule
  change. Names can repeat, so the number stays what selects.
- **The link limit moves to `farhelm-proto`.** The supervisor can't use the helm's code (R-8F135). The desktop app
  already has a copy of the number for its tunnel offer, documented as the helm's limit, and uses the shared one too.
- **The clone help names its exception.** The outcome asks for the source session's folder, which isn't true for a
  sandbox or container session (R-PQX7A), and its decision asks for a message that is true.
- On 2026-12-25 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-RMDS0.

## Implementation outline

### PR 1, `01-closed-outputs` (`fix`)

- Add a small `pub(crate)` function to `crates/farhelm/src/agent_client.rs` that writes one line to stderr and discards
  the result. Use it for the waiting notice in `relay_request`, for both Delete notices in `main.rs` and for the
  truncation notice in `print_agent_listing`. Create and clone's own `writeln!` moves onto it too. The comment there
  that explains why becomes the function's doc and cites R-MCNT4. Rules: R-MCNT4, R-M5C5G, R-B227N, R-3NK5P, R-2RPHB,
  R-EEEAM.
- `Cmd::Licenses`: a function that takes the writer, writes `licenses_text()` and flushes. `BrokenPipe` is a normal end
  with status 0. Any other error is returned. Rules: R-DB6QY, R-BT1JW.
- `stdio_proxy`: print `{e:#}` at the end, as the failed first connection does. The marker, the exit statuses and the
  watchdog stay (R-H2BKR, R-XWR3K, R-39S58, R-4KHFN).
- Not built: closed-output handling for the commands' answers on stdout, or for `farhelm-desktop --licenses`. No outcome
  asks for it; `closed-output-crashes-listings-and-desktop-licenses.md` in the review feedback queue holds it.
- Tests:
  - `a_closed_stderr_does_not_lose_a_slow_answer` in `crates/farhelm/tests/spawn_cli.rs`, beside
    `a_slow_answer_prints_one_waiting_line_on_stderr`: a spawn whose stderr is a pipe with its reading end closed, and a
    mock supervisor that answers after three seconds. It exits 0 and prints the id. `output_with_timeout` captures
    stderr itself, so this test starts the child on its own, with a bounded wait. The delay needs a `// sleep-ok:`
    comment.
  - A unit test for the licenses function: a writer that fails with `BrokenPipe` gives success, and one that fails with
    another kind gives the error.
  - The connection error gets no test. Forcing a write error on the supervisor's side of the proxy at the right moment
    would cost far more than the two lines the outcome plans.

### PR 2, `02-true-answers` (`fix`)

- `read_initial_prompt` in `crates/farhelm/src/main.rs`: read with `read_to_end` under the same cap plus one byte. If
  there are more bytes than `TEMPLATE_FIELDS_CAP`, refuse with the words `check_initial_prompt` uses, shared from
  `crates/farhelm-proto/src/launcher.rs` instead of copied. Then decode. Every `--prompt-file` goes through this
  function. Rules: R-HTJXG, R-GB5BP.
- Listings: in `crates/farhelm/src/render.rs`, which owns how replies are shown, add a `serde_json::ser::Formatter` that
  overrides only `write_string_fragment`. Each character that `shown_chars` says to spell out is written as `\uXXXX`,
  above U+FFFF as a surrogate pair from `encode_utf16`. Everything else, keys and spacing included, stays as
  `serde_json` writes it. `print_agent_listing` serializes the envelope through it. A hook on the fragments is chosen
  over a pass on the finished text, because there a character could be judged by the end of the escape before it. Rules:
  R-RMDS0, R-G98D3, R-K8HYX, R-P932B, R-BHA03.
- `AgentCmd::Clone`, `--cwd`: "Working directory; omitted copies the source session's. Not for a sandbox or container
  session: its copy starts in its new home or its own checkout." `--title`: "Display title; omitted copies the source
  session's." Rules: R-7K4D5, R-06X43, R-PQX7A.
- `crates/farhelm/src/agent_instructions.rs`: "spawn, create, clone, rename, stop, restart, delete, open-url and the
  template writes each wait while Farhelm shows the user a card, for up to 9 minutes." Don't add `prompt`, which is
  turned off, and whose absence `the_turned_off_prompt_verb_stays_out_of_the_instructions` checks. Rules: R-TFNEP,
  R-RS4TZ, R-CQK03.
- Tests:
  - `prompt_refuses_invalid_literal_and_file_contents_before_dialing` in `crates/farhelm/tests/agent_cli.rs` gains a row
    with 21,846 three-byte characters, where the read stops inside a character. It must say "64 KiB". The existing row
    with an invalid byte in a short file must still say "UTF-8". Every `--prompt-file` uses the same reader, so one test
    is enough.
  - `listing_json_escapes_hidden_characters`, a unit test in `render.rs`: a value with a C1 control, DEL, a direction
    override, a zero-width space, a tag character above U+FFFF, "❤️", a line break and a quote. The output holds none of
    the hidden characters raw, still holds the emoji, and parses back to an equal value.
  - `the_instructions_explain_the_approval_prompts` gains "delete, open-url and the template writes each wait".

### PR 3, `03-checkout-host-names` (`fix`)

- `checkout_config_cli` in `crates/farhelm-helm/src/checkout_config.rs` already loads every `HostRow` to check the
  number. Keep the row it finds. One small function gives "3 (builder)" from the ID and `HostRow::display_name()`,
  escaped with `farhelm_proto::text::escaped`, and gives only the number when the name is empty. Use it in all three
  places:
  - refusal: "no host with id 9 is registered in this helm (registered hosts: 1 (this machine), 3 (builder))"
  - confirmation: "host 3 (builder): set post-clone command: …"
  - `show`: "scope: host 3 (builder)"
- `render_show` takes that label as an `Option<&str>` instead of the `Option<HostId>`. No label still means the global
  scope, whose output stays.
- `docs/github-checkouts.md`, after "Add `--host <id>` …", one sentence: "If the number isn't registered, the command
  changes nothing and lists every host's number and name." The page says nowhere else how to find a number.
- Rules: R-BBSA6, R-CNYS2, R-XXY10, R-YBCRR, R-CJ6D3, R-PBV73.
- Tests: `checkout_cli_reports_absent_database_and_renders_show` and
  `checkout_config_set_show_clear_round_trip_through_the_binary` expect the name in `show` and in a host confirmation.
  The first gains the refusal, with two hosts and both names.

### PR 4, `04-recipe-refusal-flags` (`fix`)

- `flag_for` in `crates/farhelm-helm/src/agent_launch.rs`: "folder" gives `--cwd` and "host" gives `--recipe`. A
  request's own fields never carry an installed host, since `--host` is handled apart from them, so "host" there always
  comes from the recipe.
- `apply_template` in `crates/farhelm-proto/src/launcher.rs`: the folder reason becomes "must be the literal '~', since
  a new environment starts in its home directory". "Literal" matters: a shell turns an unquoted `~` into a full path,
  which is refused again, and the help of `--cwd` already says it that way. The reason has to read after an option
  ("--cwd must be …") and in a template's refusal ("Template "x" was not applied: its folder must be …"), which the
  desktop app shows too. So the user-facing text review applies.
- Not built: a separate option name for a container host that isn't listed. `plan_environment_create` checks
  `--container-host` against the same host rows first, so no request gets here with one.
- Rules: R-WKNSN, R-64YSH, R-94924, R-Q9RWS, R-VZRF9, R-9BKGJ.
- Tests: `refusals_name_the_template_or_flag_at_fault` gains a recipe with a folder other than `~`, whose refusal starts
  with "--cwd must be the literal '~'", and an unknown recipe, whose refusal starts with "--recipe names a recipe". Both
  go through `resolve_placed`.

### PR 5, `05-bound-links` (`fix`)

- Move `MAX_URL_BYTES` from `crates/farhelm-helm/src/browser.rs` to a public constant in
  `crates/farhelm-proto/src/lib.rs`, beside `AGENT_NOTIFY_REASON_CAP`. `TUNNEL_URL_MAX` in
  `crates/gui/farhelm-grid-model/src/links.rs` gives way to it. That crate already uses `farhelm-proto`.
- `validate_agent_verb` in `crates/farhelm-supervisor/src/service/handlers.rs`: refuse a longer `OpenUrl` with the
  helm's words, "the URL is too long (maximum 4096 bytes)". The helm keeps its own check and everything else about
  links. Correct the comment there, which says that this step only forwards. It cites R-VNDSJ and R-716X2 instead of
  restating who checks what.
- Not built: a size check on every frame the relay sends.
- Rules: R-QYJS7, R-716X2, R-VNDSJ, R-SGWYW, R-8F135, R-EAST9, R-458GX.
- Test: `validate_agent_verb_bounds_a_link`, beside `validate_agent_verb_bounds_the_notify_reason`: a link of exactly
  4096 bytes passes and one of 4097 is refused with those words.

### PR 6, `06-fit-escaped-events` (`fix`)

- `fit_event` in `crates/farhelm-supervisor/src/direct_agent/transcript.rs`: thoughts, prompts and notices get the
  measure the reply arm already has. Encode the event with its text emptied, take that from `MAX_EVENT_BYTES`, and
  divide by six. One small function serves all four arms. For a prompt, the emptied event keeps the attachments and the
  prompt ID and has no recordings, like the event that is kept.
- Subtract with `saturating_sub`, as a guard. A prompt a viewer sends is at most 60 KiB encoded, paths included
  (R-7KWMV), so its attachments can't pass the bound. Only a damaged checkpoint could hold such an event, and it becomes
  the unreadable notice, as today (R-HADPJ).
- A restore fits every saved event again (`restore_events` in `checkpoint.rs`), so a piece that an older build saved
  just past the bound is now kept too. No code there changes.
- A permission request keeps its first cut at a sixth of the bound: `cut_permission_record` measures it whole
  afterwards.
- Rules: R-PS4ZX, R-HADPJ, R-AE47K, R-A70GF, R-MQKCY, R-MG4R6. No rule text changes.
- Tests: `oversized_events_are_split_or_cut_to_fit` gains a thought of 25 KiB of U+0001, whose pieces each fit and
  together hold the text, and a notice and a prompt of 21,845 of them, which fit after the cut. All three fail today.

## PR stack

| # | Bookmark                  | Findings                                                                                                                                                                                      | Lines | Rule files edited                                                         |
| - | ------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- | ------------------------------------------------------------------------- |
| 1 | `01-closed-outputs`       | `approval-notice-panics-on-closed-stderr.md`, `licenses-output-panics-on-closed-pipe.md`, `stdio-proxy-drops-connection-error-cause.md`                                                       | 60    | `crates/farhelm/src/agent/CONTRACT.md`                                    |
| 2 | `02-true-answers`         | `long-prompt-file-refused-as-not-utf-eight.md`, `agent-json-listings-print-raw-hidden-characters.md`, `agent-clone-help-says-this-session.md`, `agent-manual-omits-open-url-approval-wait.md` | 70    | `crates/farhelm/src/agent/CONTRACT.md`                                    |
| 3 | `03-checkout-host-names`  | `checkout-config-host-number-not-shown.md`                                                                                                                                                    | 35    | `crates/farhelm/CONTRACT.md`                                              |
| 4 | `04-recipe-refusal-flags` | `agent-create-recipe-refusal-names-no-flag.md`                                                                                                                                                | 30    | none                                                                      |
| 5 | `05-bound-links`          | `agent-open-url-request-unbounded.md`                                                                                                                                                         | 30    | `crates/SHARED/agent-relay.md`, `CONTRACT/open-url-and-tunnels.md` (test) |
| 6 | `06-fit-escaped-events`   | `trailing-fit-event-omits-json-envelope-headroom.md`                                                                                                                                          | 45    | none                                                                      |

Each PR is a `fix` and carries one changelog fragment. PR 6's is `kind: none` if its effect can't be put in terms a user
would notice.

## Dependencies

None.

Shared text or code, where the later plan starts from what main then holds:

- `approval-cards-tell-everything`: help texts in `crates/farhelm/src/main.rs` and other sentences of
  `crates/farhelm/src/agent_instructions.rs`.
- `trust-stays-with-its-machine` and `templates-apply-what-they-show`: other parts of
  `crates/farhelm-helm/src/checkout_config.rs`. The second changes the words for an empty post-clone command, which
  follow this plan's scope text in the same line.
- `folders-stay-with-their-machine`: refuses the same folder earlier, in the template editor, with its own words.
- `agents-start-behind-wrappers`: adds a hint to the refusal of an old agent type in
  `crates/farhelm-helm/src/agent_launch.rs`, which goes through `flag_refusal` too.
- `terminal-links-open-whole`: other parts of `crates/gui/farhelm-grid-model/src/links.rs`.
- `direct-transcript-reads-right`, `tests-direct-agent` and `keep-typed-messages`: `fit_body`, `clamp_text` and a new
  event kind in `crates/farhelm-supervisor/src/direct_agent/transcript.rs`, beside this plan's change to `fit_event`.
- `restart-finds-the-conversation`: another check in `validate_agent_verb`.
- `host-commands-do-not-wait`: refuses oversized requests in the other direction, from the helm to a host.
- `rules-terminal-and-agents`: other rules of `crates/SHARED/agent-relay.md` and `CONTRACT/open-url-and-tunnels.md`.
  This plan leaves pure wording corrections to it.
- `tests-agent-requests`: tests of the same agent requests.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/agent-commands-answer-cleanly`: after claiming the plan, find its directory with
`cargo xtask records path plan/agent-commands-answer-cleanly`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/agent-commands-answer-cleanly/<nn>-<short-name>`.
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
`farhelm-plan-agent-commands-answer-cleanly-watchdog.json` in the parent directory of the executing checkout, never in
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

- R-M5C5G (`CONTRACT/agent-cli-approvals.md`), R-B227N (`crates/SHARED/agent-relay.md`): the waiting line is said once,
  on stderr, after two seconds, and only for verbs that may wait.
- R-HFCDH, R-23SV0, R-1CB8C, R-RNE2D (`CONTRACT/agent-cli-approvals.md`): an approval still carries out what its card
  showed when the asking command is gone, refusals stay distinct stderr messages with a nonzero exit, link permissions
  stay separate, and a link request takes no session lock.
- R-RS4TZ, R-CQK03 (`CONTRACT/agent-cli-approvals.md`, `CONTRACT/open-url-and-tunnels.md`): opening a link asks by
  default, and a permitted link opens without a card.
- R-S6GA7 (`INTERNALS.md`), R-MBTTZ (`crates/SHARED/agent-relay.md`): accepted work goes on without its client, and an
  unclear ending of a change is reported as unknown.
- R-3NK5P, R-2RPHB, R-EEEAM, R-8REE2 (`crates/farhelm/src/agent/CONTRACT.md`): what goes to stdout and what to stderr.
- R-H2BKR, R-XWR3K, R-39S58, R-4KHFN (`crates/farhelm/CONTRACT.md`), R-AC1JV (`INTERNALS.md`), R-V5KSH, R-PY2WX, R-SGMFC
  (`crates/farhelm-helm/src/client/CONTRACT.md`): the stdio proxy's marker, statuses, clean end and watchdog stay,
  stdout carries only the protocol, and the helm bounds and escapes the error text.
- R-0GZCQ (`CONTRACT/global.md`): a failure gives a concrete error the user can act on.
- R-G98D3 (`CONTRACT/agent-cli-core.md`), R-K8HYX (`CONTRACT/session-identity.md`), R-P932B
  (`crates/farhelm/src/agent/CONTRACT.md`): exact names and full IDs in listing JSON, at schema version 8.
- R-GAA80 (`crates/farhelm/src/agent/CONTRACT.md`), R-07RYQ (`CONTRACT/security.md`), R-BHA03
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): table cells stay as they are, and the command line and the
  desktop app share one table of the characters that are spelled out.
- R-HTJXG (`CONTRACT/agent-cli-launch.md`), R-GB5BP (`crates/farhelm/src/agent/CONTRACT.md`), R-34SJ0
  (`CONTRACT/session-creation.md`): a message shares the 64 KiB budget, and a file is read after the command line
  parses, with exit status 1 for bad content.
- R-7K4D5, R-TFNEP, R-B77ZX, R-5T1E8 (`CONTRACT/agent-cli-core.md`), R-0M53W, R-ZZXEG
  (`crates/farhelm/src/agent/CONTRACT.md`): clone copies a named source, the manual covers waits, its verb list comes
  from the CLI, the turned-off `prompt` stays out, and what agents were taught stays accepted.
- R-06X43 (`CONTRACT/checkouts.md`), R-PQX7A (`CONTRACT/agent-cli-environments.md`): a clone of a sandbox or container
  session takes no `--cwd` and starts in its new home or its own checkout.
- R-DB6QY, R-BT1JW (`crates/farhelm/CONTRACT.md`): `farhelm licenses` prints every notice.
- R-CNYS2, R-6ZYVA (`CONTRACT/checkouts.md`), R-XXY10, R-YBCRR, R-CJ6D3, R-QCSJ1
  (`crates/farhelm-helm/src/launches/CONTRACT.md`), R-PBV73 (`crates/farhelm-helm/src/manager/CONTRACT.md`): per-host
  post-clone commands stay command-line only, an empty one still disables the inherited command, the command creates,
  migrates and runs nothing and reports what is stored, and a host's name is its alias or else its derived name.
- R-64YSH, R-HVVWM (`CONTRACT/agent-cli-launch.md`), R-WKNSN (`crates/farhelm-helm/src/agent_requests/INTERNALS.md`),
  R-94924 (`CONTRACT/templates.md`), R-Q9RWS (`crates/farhelm-proto/src/launch/CONTRACT.md`), R-VZRF9, R-9BKGJ
  (`CONTRACT/agent-cli-environments.md`): templates apply first and then flags, a flag's refusal names the flag, a
  template's names the field and applies nothing, and a new environment starts in its home.
- R-VNDSJ, R-5Q2Z8, R-WD0ER, R-EAST9 (`CONTRACT/open-url-and-tunnels.md`), R-SGWYW
  (`crates/farhelm-helm/src/approvals/INTERNALS.md`): the limit is 4096 bytes, the helm's other link checks and the
  tunnel offer stay, and a refusal exits nonzero with a short message.
- R-716X2, R-ZZ53A (`crates/SHARED/agent-relay.md`), R-8F135 (`crates/INTERNALS.md`), R-KT45S (`INTERNALS.md`), R-BHMV9
  (`crates/farhelm-proto/CONTRACT.md`), R-JS9B1 (`CONTRACT/durability-and-upgrades.md`): the relay's bounds never
  replace the helm's checks and add no authority, helm and supervisor share only the wire crate, and builds of one
  protocol version still work together, so no protocol bump is owed.
- R-PS4ZX, R-HADPJ, R-AE47K, R-2G0T3 (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), R-7KWMV, R-MG4R6
  (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`): an event fits its bound, a readable checkpoint loses nothing
  silently, checkpoints an older build wrote stay readable and their events are fitted again on restore, a pending
  permission request is never cut, and the stream's bounds and event kinds stay.
- R-A70GF (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), R-MQKCY (`CONTRACT/direct-agents.md`): a cut prompt
  keeps its ID and no recordings.
- R-A2BX8, R-ZD671, R-V6CP2, R-HDD92 (`SHARED/running-sessions.md`): what running sessions were taught stays accepted.
- R-458GX (`crates/gui/farhelm-grid-model/CONTRACT.md`), R-47Y29 (`CONTRACT/open-url-and-tunnels.md`): the tunnel offer
  still measures the link as received against 4096 bytes.
- R-6DFVM, R-MT5QX, R-N51DP, R-66SF7 (`crates/SHARED/agent-relay.md`): the relay's other bounds, how a refusal is
  escaped, and what a lost connection reports stay.
- R-V3N05 (`CONTRACT/open-url-and-tunnels.md`), R-9MT3V (`crates/farhelm-helm/src/approvals/CONTRACT.md`): the helm
  validates every link before it opens.
- R-CJ1T5, R-83CE3, R-RWJSJ, R-4FDET, R-P3M2C, R-XNJQT, R-P0GA9 (`CONTRACT/agent-cli-launch.md`): the prompt flags, what
  a template may supply, a spawn's own host, what a clone copies, and which writes ask.
- R-YJGJ9, R-TQM8X (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`), R-82KPV (`CONTRACT/templates.md`), R-AZKKN
  (`crates/farhelm-proto/src/launch/CONTRACT.md`): recipe and place stay one choice, checked before the card, and one
  function applies a template.
- R-8AK1X (`CONTRACT/checkouts.md`), R-SD8RV (`CONTRACT/hosts-connection.md`), R-FMHRZ, R-FP9RZ
  (`crates/farhelm-helm/src/manager/CONTRACT.md`): the app never sees per-host commands, and a host has one name.
- R-NBH5C (`CONTRACT/agent-cli-core.md`): the self-restart warning comes before the request.
- R-ZE9PQ, R-ACCKR (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), R-FTVTY
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`): viewers get live what the transcript keeps, the prompt
  queue's budget stays, and frozen checkpoint fields stay.
- R-C3KTG (`crates/INTERNALS.md`), R-BN9KY (`CONTRACT/global.md`), R-973H7, R-JF35D (`INTERNALS.md`), R-GHG95
  (`crates/farhelm-proto/CONTRACT.md`): the desktop app does not link the helm, the helm trusts no host's text, notices
  travel with the binary, a command's mentions change with it, and nothing on the wire changes.

### Must change

None needs the maintainer.

- **R-MCNT4**, `crates/farhelm/src/agent/CONTRACT.md`, PR 1. Follows from the outcome, which offers the widening.

  Current summary:

  > The create and clone stderr line is written fallibly and its failure ignored, so an unwritable stderr never fails a
  > create that succeeded.

  Proposed summary:

  > The notices printed on stderr around a request that was sent (waiting for the user, created, a Delete notice, a cut
  > listing) are written fallibly and their failure ignored, so an unwritable stderr never turns a request that
  > succeeded into a failed command or loses what it prints on stdout.

  Current detail:

  > ### R-MCNT4: An unwritable stderr after a create
  >
  > The line goes through a fallible write whose result is discarded, not through `eprintln!`, which panics on an
  > unwritable stderr when the session already exists.
  >
  > Why: turning a create that succeeded into a failed command would tell a caller holding the id to retry a create it
  > must not repeat.
  >
  > enforced_by: review

  Proposed detail:

  > ### R-MCNT4: An unwritable stderr around a request
  >
  > Each notice goes through a fallible write whose result is discarded, not through `eprintln!`, which panics on an
  > unwritable stderr. `farhelm spawn` is included. The warning before a session restarts itself is not: it comes before
  > the request is sent, so no finished work is reported as failed.
  >
  > Why: the user may still approve a request whose command crashed while it waited. Turning a create that succeeded
  > into a failed command would tell a caller to retry a create it must not repeat.
  >
  > enforced_by: test:crates/farhelm/tests/spawn_cli.rs::a_closed_stderr_does_not_lose_a_slow_answer, review

- **R-RMDS0**, `crates/farhelm/src/agent/CONTRACT.md`, PR 2. Follows from the outcome.

  Current summary:

  > Listing JSON uses schema version 8 with exact IDs, caller identity and completeness fields, and omits invocation
  > arguments, credentials, resume templates and provider configuration.

  Proposed summary:

  > Listing JSON uses schema version 8 with exact IDs, caller identity and completeness fields, writes the characters a
  > table spells out as JSON escapes, and omits invocation arguments, credentials, resume templates and provider
  > configuration.

  Current detail:

  > Beyond R-K8HYX (discovery JSON is schema version 8 with a full `caller.session_id`): what the envelope includes and
  > what it leaves out.

  Proposed detail:

  > Beyond R-K8HYX (discovery JSON is schema version 8 with a full `caller.session_id`): what the envelope includes and
  > what it leaves out.
  >
  > Hidden, direction-changing and control characters, the ones R-GAA80's cells spell out, are written as JSON escapes:
  > JSON's own short form where it has one (`\n`, `\t`), otherwise `\uXXXX`, as a surrogate pair above U+FFFF. The
  > decoded value is unchanged, so this needs no new schema version.
  >
  > Why: names and folders come from other hosts, and a person or a model often reads this output as text.

  Its `enforced_by` gains `test:crates/farhelm/src/render.rs::listing_json_escapes_hidden_characters`.
- **R-BBSA6**, `crates/farhelm/CONTRACT.md`, PR 3. Follows from the outcome.

  Current summary:

  > `farhelm helm checkout-config` inspects and edits existing helm checkout settings, globally or per registered host
  > with `--host` (verbs in detail).

  Proposed summary:

  > `farhelm helm checkout-config` inspects and edits existing helm checkout settings, globally or per registered host
  > with `--host`, and shows a host's name beside its id wherever it prints the id (verbs in detail).

  Current detail:

  > `--host <id>` selects a registered host's override instead of the global value.

  Proposed detail:

  > `--host <id>` selects a registered host's override instead of the global value. Output about one host gives its name
  > beside the id, and the refusal of an unregistered id lists every registered host that way.

  Its `enforced_by` gains
  `test:crates/farhelm-helm/src/checkout_config.rs::checkout_cli_reports_absent_database_and_renders_show`.
- **`parts`** in the front matter of `crates/SHARED/agent-relay.md`, PR 5. Follows from the change to R-QYJS7: the file
  then enforces a limit of the links part, so planning by that part has to list it.

  Current:

  > parts = ["agent-cli-core","agent-cli-approvals","agent-cli-launch","agent-cli-environments","sessions-delete",
  > "session-identity","session-creation"]

  Proposed, on one line in the file:

  > parts = ["agent-cli-core","agent-cli-approvals","agent-cli-launch","agent-cli-environments","open-url-and-tunnels",
  > "sessions-delete","session-identity","session-creation"]

- **R-QYJS7**, `crates/SHARED/agent-relay.md`, PR 5. Follows from the outcome.

  Current summary:

  > The relay has its own doorway check (`validate_agent_verb`) with no REST counterpart; its refusals are
  > relay-specific.

  Proposed summary:

  > The relay has its own doorway check (`validate_agent_verb`) with no REST counterpart; its refusals are
  > relay-specific. It refuses a link over R-VNDSJ's byte limit and leaves every other link check to the helm.

  Current detail:

  > The relay adds a doorway check of its own (`validate_agent_verb`) that the REST surface has no counterpart for,
  > since only the relay puts an attacker-chosen target, title, directory and host name onto two byte-unbounded queues
  > before anything downstream can look at them. Its refusals are relay-specific by construction.

  Proposed detail:

  > The relay adds a doorway check of its own (`validate_agent_verb`) that the REST surface has no counterpart for,
  > since only the relay puts an attacker-chosen target, title, directory, host name and link onto two byte-unbounded
  > queues before anything downstream can look at them. Its refusals are relay-specific by construction. A link is held
  > only to R-VNDSJ's 4096 bytes here. Everything else about it is the helm's to judge.

  Its `enforced_by`, and R-VNDSJ's in `CONTRACT/open-url-and-tunnels.md`, gain
  `test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_a_link`. R-VNDSJ's text stays.

### Concerns

- R-3BX7G (supervisor wire): yes, in what is accepted. A supervisor now refuses a link that every helm already refuses.
  No message, tag or protocol version changes. Fitted events are slightly smaller and have the same form. Read
  `crates/farhelm-proto/CONTRACT.md` and `crates/SHARED/agent-relay.md`.
- R-6D400 (terminal and agent host wire): no. Frames and kinds stay. Checkpoints hold the same event types.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): yes, looked at. The checkpoint format stays, and every build reads the smaller events. Long
  control-character text that a restore used to replace with a notice is now kept, also from a checkpoint an older build
  wrote. No stored setting changes. Read `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.
- R-QMPWJ (running sessions): yes, looked at. A running session calls the new CLI. Every command, flag and exit status
  it was taught stays, and listing JSON decodes to the same values. A running agent host can hold a checkpoint an older
  build wrote, which is still read (R-AE47K). Read `SHARED/running-sessions.md` and
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.
- R-C5698 (installer and updater layout): no.
- Does an older or newer component see a difference: only the earlier refusal of a link that is too long.
- Does something else survive a restart, or does a running session need something: yes, the text named under R-ZM4W8. A
  running session needs nothing.
- Does the installer's or updater's layout, the Mac bundle or the release site change: no.
- Does the CLI that agents are taught change: yes. The manual gains `open-url` in one list, the clone help is corrected,
  and several messages change. No spelling is added or removed.
- Is there a new outbound connection, credential flow, trust decision or destructive action: no. The link limit is
  checked in one more place, and the helm still decides about every link.
- Is there a per-harness or per-provider branch outside the named places: no.

## Release note

No release note needed.
