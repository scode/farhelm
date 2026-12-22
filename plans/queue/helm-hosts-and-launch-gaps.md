# Fix three small gaps in hosts and launches

You are the executing session. This file is the whole goal: you have none of the conversation that produced it. The work
runs unattended, inside a checkout of `scode/farhelm`.

**Runs after** nothing.

## Goal

Three independent small fixes, one PR each:

1. **Host states.** Farhelm refuses to set up or update a host in certain states (stopped, being deleted, owned by
   another Farhelm and so on). Today a state added later would be allowed without anyone deciding that.
2. **Custom flags with `--`.** Custom permission flags can contain a bare `--`, after which an agent reads every word as
   plain text. Farhelm puts its own options after the user's flags, so they land behind the `--` too. Claude, Codex,
   Muse and OMP then get them as prompt text: Farhelm loses track of the conversation, Restart doesn't resume, and Codex
   loses its effort, trust and API endpoint settings. After the fix, new Codex sessions with `--` in their Custom flags
   use the API endpoint and credential selected for them. Today they run with whatever Codex is set up with on the host.
3. **Checkout Trash.** Emptying a sandbox's checkout Trash doesn't count as activity, so the sandbox can be suspended
   while the request is running.

Acceptance criteria:

- Adding a host state to the code fails to build until someone decides, separately, whether setup and Update are refused
  in it. Every state that exists today behaves exactly as before.
- For every agent that offers Custom, a new launch whose flags contain a bare `--` has Farhelm's trust options, the
  conversation selector and Farhelm's own arguments before the `--`. The user's words after it keep their order and
  spelling at the end of the composed command. This holds for a fresh start, a named conversation start and Restart. An
  initial prompt isn't part of the composed command (see `## Out of scope`).
- Launches without a bare `--` compile to exactly the same words as before.
- Sessions that already exist keep the command saved with them, and still start, resume, clone and take a trust change.
- A Trash delete counts as host activity from acceptance until the host answers or the request fails, also past the
  point where the window is told that the host timed out. The full idle interval starts after that.

## Where the requirements come from

- **The maintainer's request**, verbatim TODO entry:

  > **Fix four small gaps in how the helm handles hosts and launches.** New host states must not be allowed to run setup
  > or update by default. Farhelm's own Codex options must keep working when Custom flags contain `--`. Emptying a
  > host's checkout Trash must hold off idle suspend. Importing a configuration file must limit how far it unpacks and
  > refuse impossible host IDs. Items 8, 9, 11 and 15.

  The part about importing a configuration file (item 15) belongs to two queued plans, `config-bundle-unpack-oom-cap.md`
  and `config-bundle-snapshot-cap-invariants.md`. This plan removes the whole entry even if they haven't landed yet:
  they carry that part on their own.
- **The maintainer's decision** (2026-12-22, second planning page): narrow this plan to "Custom flags with `--`,
  checkout Trash counting as activity, and the host state safeguard".
- **Repository rules**: see `## Spec compliance`.
- **Planner's choices**:
  - The `--` fix covers every agent that offers Custom, not only Codex. Farhelm's arguments land behind the `--` for
    Claude, Codex, Muse and OMP alike, and one rule for all is less code than an exception for Codex. Grok and
    Antigravity (TUI) get no arguments from Farhelm today, so only their saved word order changes.
  - Saved sessions aren't migrated. A saved command is the record of what the user launched, copies keep it on purpose
    (R-JW1F1), and a new launch, Clone, Replace with or a changed Restart with composes a correct one (R-MHZA5,
    R-RXD4A).

Background, evidence and rejected alternatives: `lore/2026-12-22-structural-improvement-assessment.md`, items 8, 9
and 11. That file is a dated record. Where it and this file differ, this file wins.

## Out of scope

- One shared "what may this host do" table. The three checks answer different questions (is the environment up, who owns
  the supervisor, is the identity settled), and merging them would tie decisions together that change separately.
- Refusing `--` in Custom flags, or checking what the words after it mean (R-RRFDG).
- An initial prompt combined with words after `--`. The supervisor appends the prompt last (R-Y27QW), after its own `--`
  for most agents and as `--prompt-interactive=<text>` for Antigravity (TUI), where it then reads as plain text. That is
  already so and stays so. For the other agents, the `--` that Farhelm puts before the prompt and the prompt itself
  follow the user's own words as more plain text.
- Live-agent test cases that end in `--` for agents other than Antigravity.
  `review_feedback_queue/trailing-grok-drift-omits-delimited-custom.md` stays queued.
- Migrating, repairing or marking saved launches.
- Tracking the file removal that a supervisor carries on after it answers a Trash delete. The supervisor answers once
  the folders are moved aside. If the host is suspended an idle interval later, the removal continues after Resume.
- Anything about importing a configuration file.

## Implementation outline

### 1. Host states

`crates/farhelm-helm/src/provisioning/service.rs`: `lifecycle_refusal`, `known_owner_refusal` and
`require_update_trusted` each match `self.manager.state(..)` and end in a `_` arm that allows. In each function, first
return "allowed" when `state(..)` is `None`, with `let Some(state) = .. else`. Then match on the `HostState` itself and
replace the `_` arm with the remaining variants, spelled out and allowed as today. The match must not be on the
`Option`: the lint ignores a wildcard there. Put
`#[warn(clippy::wildcard_enum_match_arm, clippy::match_wildcard_for_single_variants)]` on each function, so a wildcard
can't come back. The per-agent functions in `crates/farhelm-helm/src/launches.rs` use only the first lint. Clippy's own
description of the second one is "wildcard enum matches for a single variant", which is the case that matters here:
someone adds one state and covers it with `_`. Its description of the first doesn't say whether it covers that case, so
PR 1 proves it. The variants are in `crates/farhelm-helm/src/manager.rs`: `SignInNeeded`, `Connecting`, `Unreachable`,
`Connected`, `VersionSkew`, `IdentityMismatch`, `OwnedElsewhere`, `IdentityUnverified`, `Duplicate`,
`EnvironmentChanging`, `Stopped`, `Suspended`, `Retired` and `Deleting`. `None` means that no connection worker exists
for the row yet, which Add relies on. `Retired` means that the connection worker stopped (R-VHDXM). It says nothing
about the host. It stays allowed.

Keep the three functions separate and give each a sentence in its docstring on why the allowed states are allowed by it.
For example, `lifecycle_refusal` allows `OwnedElsewhere` because `known_owner_refusal` decides that. Where no rule or
code gives the reason, say that the state is allowed as before. Don't invent one.

### 2. Custom flags with `--`

All in `crates/farhelm-helm/src/launches.rs`, apart from two test-only changes named in the PR below.

- `custom_positional_tail_len` counts the Custom words from the first bare `--` on, but only for Antigravity and Grok
  Build. Drop the match on the agent type, so that it counts for any selection with Custom flags. Agents that don't
  offer Custom have no such words and still get 0. All six that do read `--` as the end of their options. Farhelm
  already relies on that when it passes an initial prompt as `-- <prompt>`, and for Antigravity in R-72T7N.
- `compile`: the order becomes options, trust words, then for resume the selector, then `{farhelm_args}`, then the tail.
  The simplest way is to split the tail off the argument list, build start and resume from the rest, and append the tail
  to each at the end. With an empty tail the result must be word for word what it is today.
- `with_workspace_trust` edits a saved launch, and must accept both the saved layout and the new one. Today it requires
  the start command to end in `{farhelm_args}`. Replace that with one rule. Find the placeholder. What follows it must
  be empty or exactly the tail, and anything else is refused. The trust words end before the tail if nothing follows the
  placeholder and a non-empty tail sits right before it. In every other case they end at the placeholder. The table
  shows what the rule gives, and its rows are the test cases:

  | Saved start command                                                                             | Trust words end              |
  | ----------------------------------------------------------------------------------------------- | ---------------------------- |
  | new layout: the words after the placeholder are exactly the tail                                | at the placeholder           |
  | older Antigravity: placeholder last, tail right before it                                       | before the tail              |
  | older Claude, Codex or Muse with nothing after the tail: the same shape                         | before the tail              |
  | older Codex or Muse with trust words after the tail: placeholder last, tail not right before it | at the placeholder           |
  | no tail                                                                                         | at the placeholder, as today |
  | anything else after the placeholder, or no placeholder                                          | refused, as today            |

  Keep the existing mismatch refusals, and the check that resume shares the start command's prefix. The branch for a
  selector inserted before the tail stays, because Antigravity launches saved by today's version have that layout. An
  edit must leave every other saved word where it was, including the placeholder and the selector. Grok Build and OMP
  offer no trust choice, so they return before any of this. Claude offers one but has no trust words, so for Claude the
  edit only must not be refused.
- `named_start` fills the saved resume command, so it follows the new layout without a change. Its fallback for commands
  without a resume command inserts at the placeholder, wherever that is.
- The supervisor needs no change. It replaces `{farhelm_args}` wherever it stands, and validation requires it exactly
  once, not last.
- Update the comments that describe the old order: on `custom_positional_tail_len`, `with_workspace_trust` and
  `resume_arguments`, the one inside `codex_custom_flags_refuse_a_profile_option_before_the_delimiter` that calls the
  placeholder's position an open question, `compile`'s "`{farhelm_args}` goes last in both commands", and the docstrings
  of `every_agent_type_composes_start_and_resume_with_farhelm_args` and
  `stored_trust_replacement_refuses_unrecognized_boundaries`. Cite R-DHX8N, and R-KXBBT for the exception, instead of
  restating them.

A bare `--` that is really the value of an option before it is treated as the end of options too. The option checks in
the same file and today's Antigravity and Grok handling already read it that way.

### 3. Checkout Trash

`crates/farhelm-helm/src/sessions.rs`, `delete_checkout_trash`: as the first line inside the `async move` block passed
to `within_host_reply_bound_saying`, hold `let _activity = state.manager.activity().mutation(req.host);`. That block
runs on its own task and outlives the bounded reply, so the guard covers waiting for the host's Trash lock, the request
and a late answer. It drops on every exit: success, refusal, lost connection. Add a sentence on why it belongs inside
the block. Listing the Trash isn't a change and gets no guard.

## Expected complexity

Small edits to existing functions. It extends the host-state matches, the launch compiler's existing handling of words
after `--` and the existing activity guard. New types, messages, saved fields and state: none. Modules touched:
provisioning, launches and sessions in the helm, plus the rules listed below and one line in the sessions module's
manifest. Outside the helm, two test-only changes: one more case in a supervisor test (`agent_kind`), and one check with
its offline test in the live-agent permission test file in `crates/farhelm/tests`.

The part most likely to grow is `with_workspace_trust`, because it must read three saved layouts. It should stay one
calculation of where the trust words end, the rule in part 2, not a branch per saved layout.

Signs that this has exceeded the plan: a stored layout marker or launch version, a migration of saved launches, a
per-agent list for `--`, any change to supervisor code other than that test, or to the protocol, or a new activity
mechanism or a way to watch the supervisor's background removal.

## PRs

1. `plan/helm-hosts-and-launch-gaps/01-host-states`: `refactor: spell out which host states allow setup and update`.
   - Part 1. No behavior change, so no new test: the build and the lints are the evidence. Prove both before finishing.
     Temporarily add a state to `HostState` and build: all three functions must be among the errors. Then handle the new
     state with `_` in these three functions, and with a placeholder arm in any other match that needs one, and run
     clippy: it must report the `_` in each of the three. Undo all of it. Adding a `_` arm next to a full list proves
     nothing, because the compiler reports it as unreachable instead. Log which lint fired. If clippy stays silent, log
     that too, keep the exhaustive matches, and drop the claim that a wildcard can't come back.
   - No spec edit, no changelog fragment and no queue item.
2. `plan/helm-hosts-and-launch-gaps/02-custom-delimiter`: `fix: keep Farhelm's options before -- in Custom flags`.
   - Part 2.
   - Tests in `launches.rs`:
     - `custom_delimiter_keeps_every_farhelm_argument_in_options`: for each agent that offers Custom, compile flags with
       words on both sides of `--`, with trust on where the agent has it. Assert the whole start command, the whole
       resume command and a named start. Proves that nothing of Farhelm's lands behind `--` for any agent.
     - `stored_trust_replacement_accepts_every_delimiter_layout`: change trust on and off for the new layout and each
       older layout in the table. Assert that only the trust words change. Where the saved launch had no trust words, or
       had them before the tail, also assert that undoing the change restores it. Two older layouts don't come back, on
       purpose. An older Codex launch loses its `-c` trust marker for good (R-Q3STY). An older Muse launch with
       `--trust-workspace` after the tail gets it back before the `--`, where Muse reads it. Assert those exact results.
       Proves that commands saved by older versions can still be copied by `farhelm agent clone` and
       `farhelm spawn --inherit-agent`.
     - Update the expected order in `antigravity_custom_delimiter_keeps_both_conversation_selectors_in_options`,
       `grok_build_reserves_backend_options_before_the_custom_delimiter` and
       `grok_build_custom_delimiter_never_turns_the_selector_into_prompt_text`, and make the Codex test assert where the
       placeholder lands.
     - The supervisor's `helm_shaped_launches_get_the_restart_the_helm_composed_for`, in
       `crates/farhelm-supervisor/src/agent_kind/mod.rs`: keep its cases unchanged, since they pin that older saved
       layouts still resume, and add Antigravity's new layout, with `{farhelm_args}` before the `--`. Its docstring says
       its Antigravity example is paired with the helm's
       `antigravity_custom_delimiter_keeps_both_conversation_selectors_in_options`. Pair that test with the new case,
       and call the other one historical. Correct the comment in the helm test that points back here. Proves that the
       supervisor fills the layout the helm now composes.
   - The live-agent permission test, `check_mode` in
     `crates/farhelm/tests/e2e/real_agent_capture/drift/permission_modes.rs`, looks for the Custom words as one unbroken
     run in the start command. Antigravity's case ends in `--`, and `{farhelm_args}` now stands in front of it, so that
     check would fail on the next live run. Check the words before the `--` and the words from it on separately, in a
     small function next to `require_resume_words`. The check on the resume command already does this and needs no
     change. Add an offline test, `antigravity_start_words_allow_farhelm_args_before_the_delimiter`, next to
     `antigravity_resume_options_must_all_precede_the_delimiter`: a start command with `{farhelm_args}` right before the
     `--` is accepted, and one that lacks the `--` or has an option behind it is refused. Don't run the live suite.
   - In the same file, reword the docstrings of `delimited_custom` and `require_resume_words`. They should say that only
     Antigravity has a live case ending in `--`, although every agent that offers Custom ends its options there
     (R-72T7N).
   - These must pass unedited: `custom_permission_words_replace_flags_on_every_supported_harness`,
     `stored_trust_replacement_matches_current_composition`,
     `antigravity_trust_accepts_the_historical_custom_resume_boundary` and the tests in `yolo_guard.rs`.
   - Spec edits: R-EC7RJ, R-DHX8N, R-KXBBT, R-72T7N, R-B6R2W, R-RA9ED and R-V0VJX, and a dated line in
     `spec-lore/crates/farhelm-helm/src/launches/HISTORY.md` and `spec-lore/crates/farhelm-proto/src/launch/HISTORY.md`.
     A dated line for R-RA9ED and R-V0VJX in `spec-lore/HISTORY.md` says that the maintainer accepted on the 2026-12-22
     planning page that existing sessions with `--` in their Custom flags aren't repaired. In `enforced_by`,
     `custom_delimiter_keeps_every_farhelm_argument_in_options` goes on R-EC7RJ, R-DHX8N, R-KXBBT (beside `review`,
     which stays) and R-72T7N, and `stored_trust_replacement_accepts_every_delimiter_layout` on R-B6R2W.
   - Fragment `releasing/changelog.d/custom-flags-delimiter.md`, `kind: fixed`: Custom flags containing a bare `--` no
     longer stop Farhelm from tracking and resuming the conversation, or drop Codex's effort, trust and API endpoint
     settings. Say that such a new Codex session now uses the API endpoint and credential selected for it, where before
     it ran with Codex's own setup on the host. Caveat: sessions created before the update keep their old command, and
     so do plain Replace, `farhelm agent clone` and `farhelm spawn --inherit-agent` copies of them. Start a new session,
     or use Clone or Replace with, to get the fix. Restart with also works once you change a setting or enter the
     conversation's ID. It asks for the ID when Farhelm never recorded the conversation.
   - Removes `review_feedback_queue/trailing-codex-custom-bare-ddash-swallows-args.md` and its line in
     `review_feedback_queue/INDEX.md`.
3. `plan/helm-hosts-and-launch-gaps/03-trash-activity`: `fix: hold off idle suspend while emptying Trash`.
   - Part 3.
   - Extend `a_trash_delete_on_a_slow_host_answers_at_the_bound_and_its_late_result_shows` in
     `crates/farhelm-helm/src/sessions_tests.rs`, and its docstring. It already holds the host's answer past the real
     timeout reply on a paused clock. Assert that `activity().snapshot(host).in_flight` is 0 before the delete, 1 after
     the timeout reply, and 0 again once the host has answered and the work has ended. Its existing assertions stay.
     Proves that the guard follows the work, not the reply. For the last assertion no waiting is needed: check it after
     the test's final Trash listing has answered. That listing waits for the host's Trash lock, and the work gives up
     the lock and the guard in the same step. Don't wait on the activity tracker's `changed()`: it wakes one waiter, and
     the idle timer is meant to be that waiter.
   - Spec edits: R-AM9XZ and R-G5W07, with that test in both `enforced_by` lists, and a dated line in
     `spec-lore/HISTORY.md`. The line names R-AM9XZ, R-655AB and R-G5W07, gives the TODO entry and the 2026-12-22
     planning pages as its source, and says that the hold ends at the host's answer, not when removal finishes. In the
     route's docstring, say that a host which keeps its connection but never answers keeps its sandbox awake until the
     request fails.
   - Add `"R-S3KCS"` to `implements_rules` in `crates/farhelm-helm/src/sessions/CONTRACT.md`, so that routing for the
     Trash route names the rule it carries out.
   - Fragment `releasing/changelog.d/trash-idle-suspend.md`, `kind: fixed`: a sandbox is no longer suspended for being
     idle while it is handling a request to empty its checkout Trash.
   - Removes `review_feedback_queue/trailing-delete-checkout-trash-missing-idle-guard.md` and its line in
     `review_feedback_queue/INDEX.md`.
   - Removes the TODO entry.

## Validation

Run through the recorder, as `.agents/test-evidence.md` describes. Per PR, only its own line:

- PR 1: clippy for `farhelm-helm`, and `cargo nextest run -p farhelm-helm --lib -E 'test(provisioning::)'`
- PR 2: `cargo nextest run -p farhelm-helm --lib -E 'test(launches::) | test(workspace_trust::) | test(yolo_guard::)'`
  and `cargo nextest run -p farhelm-supervisor --lib -E 'test(helm_shaped_launches)'`, plus clippy for
  `farhelm-supervisor` and for `farhelm` with its test targets, and only the two offline tests
  `antigravity_start_words_allow_farhelm_args_before_the_delimiter` and
  `antigravity_resume_options_must_all_precede_the_delimiter` from `farhelm`'s tests
- PR 3: `cargo nextest run -p farhelm-helm --lib -E 'test(trash) | test(auto_suspend)'`
- Every PR: `cargo fmt --check` and clippy for `farhelm-helm`. PRs 2 and 3: the test-sleep check
  (`docs/test-sleep-check.md`), `dprint check`, `python3 scripts/check-agents-md.py` and
  `python3 -B scripts/spec-for check`. With a fragment, `python3 releasing/check-changelog.py format`.

Don't run the GUI, installer, provisioning container or real-agent suites. Don't spend vendor turns to try `--` against
installed agents. Never touch the machine's own Farhelm install.

## How to run this goal

- **Checkout.** Confirm that the nearest checkout is one of `scode/farhelm`. If not, stop and write nothing. Paths here
  are relative to its root.
- **Resuming.** Your working log is the record `plan/helm-hosts-and-launch-gaps`: find its `log.md` with
  `cargo xtask records path plan/helm-hosts-and-launch-gaps` once you hold the claim. If it exists, read it, check it
  against the open PRs and resume. Follow the `agent-resumeable` skill with that file.
- **Setup, blocking and closing** follow `plans/.agents/executing.md`, "Executing one plan". Never edit `plans/`.
- **Execution mode.** Do the work at your own model and effort. Don't send any of it to a weaker model or a lower
  effort, and don't load `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is active, stop it. Sub-agents
  at your own model and effort are fine where they save time. The sub-agents in `plans/AGENTS.md`, "Sub-agents this file
  requires" are exempt from this rule, the spec-compliance review among them.
- **PRs.** Use the `jjstack` skill for one linear stack on `main@origin`, or on this plan's own open PRs when resuming,
  never on another plan's. PRs stay drafts, and you never merge. Reshape a PR that needs correcting instead of adding a
  correction on top.
- **Review gate.** Before finishing a PR, have it reviewed by an Opus agent at high reasoning effort, in a fresh
  context, with this charter: review the PR's changes for correctness (bugs, unhandled cases, broken invariants, wrong
  behavior against this goal's acceptance criteria), design (whether the shape fits the codebase and the goal, and
  whether a simpler one would) and idiomatic code; report findings to a named file, most severe first, each with the
  file, the quoted code, what is wrong and the smallest fix; edit nothing and touch no version control. Give it the
  checkout root, the commit range, this file and the findings path. For test changes also give it
  `.agents/test-authoring.md` verbatim. Launch it natively or with the `scode-harness-shellout` skill. Address the
  findings before moving on.
- **Complexity gate.** `## Expected complexity` says what this work should take. When finishing it appears to need
  significant complexity beyond that, stop building that part and block for the maintainer's assessment. Judge by kind,
  never by line count: a new mechanism or persistent state, a new protocol or saved-format change, a compatibility
  layer, a second copy of something that exists, a rule that every caller now has to remember, a change spreading into
  modules the outline doesn't name, or repeated review findings on the same part. More code of the expected kind isn't a
  reason to block, and neither is a small helper. Before blocking, have a fresh-context sub-agent at your own model
  check that the need is real and that no existing facility or simpler design would do; if one would, use it and log a
  DECISION. The block says what the plan expected, what turned out to be needed and why, the simplest way to do it, what
  a smaller version would leave out, and your recommendation. Finish independent parts first. **This block needs the
  maintainer's own authorization** (`AGENTS.md`, "Unattended runs"). Say so in its first line. The landing monitor must
  leave it for the maintainer (`plans/.agents/landing.md`, "Answering blocks").
- **Resource watchdog.** Before the first delegation or build, start the `scode-build-goal` skill's `scripts/watchdog`
  as that skill's "Resource watchdog" section describes. Put its status file at
  `farhelm-plan-helm-hosts-and-launch-gaps-watchdog.json` in the parent directory of the checkout. Run its `check`
  before each heavy launch, act on shortages, and stop it at the end.
- **Decisions.** Log each consequential choice in the working log as DECISION, with the alternatives.
- **No questions.** Never ask the maintainer anything in conversation, not even an optional question or an offer. Decide
  and log a fork that stays within this goal. When something needs a decision only the maintainer can make (a wider
  scope, a weaker guarantee, a rule change not listed below), block as `plans/.agents/executing.md` describes. Things
  worth knowing and possible follow-ups go in the report.
- **Conventions.** Commit messages, changelog fragments, code rules and documentation follow `AGENTS.md`. Don't edit
  user docs pages. Leave a pointer in `website/docs-notes.d/` only for something a docs writer could miss.

## Done

Every PR above exists as a draft, has passed its review gate, and together they meet the acceptance criteria. The latest
`## Decisions` entry, if any, is satisfied. Delivering the report is your closing step, not part of the goal.

## Spec compliance

Checked again during execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). Follow-ups to a
review go by `.agents/spec-compliance-review.md`, "Repeating a review". A rule change that isn't listed here and needs
the maintainer is a block.

### Must honor

- R-C4QBW, R-WP8W5: setup and Update are refused for stopped, suspended, changing and deleting environments, before
  probing and again before a confirmed run.
- R-HDW0V, R-DMXPN: a suspended host refuses before anything is saved, and Update still proceeds on a protocol mismatch.
- R-QPEP8, R-NEN0F: Setup and Update stay refused for a host another Farhelm owns, and Update stays refused while a
  changed identity waits for the user's decision.
- R-VHDXM, R-SKZ9H: a retired state describes Farhelm's connection worker, not the host. A host is in exactly one state.
- R-G8EEG, R-EC0HD: Update's version floor and the container-host refusals stay as they are.
- R-48XTJ: no per-agent branch in shared code.
- R-QTED7: option words Farhelm reserves are refused only before a bare `--`.
- R-RRFDG: Farhelm doesn't judge what Custom flags do, and every Custom session counts as YOLO.
- R-RA9ED, R-V0VJX, R-07Q6M, R-ZW5KV, R-46AQ9, R-T7RS3, R-Z5CJW: Codex gets `--no-daemon`, and its effort, trust and
  selected API endpoint through its per-session profile, in every launch composed from now on. Launches saved earlier
  with a bare `--` are the accepted exception (`### Must change`).
- R-SJG9F: Grok's `--no-leader` stays ahead of `--`.
- R-D3WQT, R-KZNCQ, R-3E2NR: OMP's report attribution and the Codex home probe work wherever the placeholder stands.
- R-YD5T9, R-QXYF0: the form of the arguments that Claude, Muse and OMP get for reporting.
- R-9YE65, R-QVD9Y, R-SHZAK: what Antigravity's and Muse's trust options do.
- R-ERPMS: wrapper words stay in front of both commands as typed. A `--` in the wrapper isn't the Custom `--`.
- R-Q5K2X, R-YXRX4, R-EQTSB, R-VCH5M: the resume selector follows the start command's permission options.
- R-Z9SJZ, R-P2C21: where Custom words are kept, and that they replace Farhelm's permission flags.
- R-NZB2S: a launch compiles from the selection alone. YOLO launches have no Custom words, so they don't change.
- R-JW1F1, R-JRBR8, R-DMGBE, R-N7W3Q: plain Replace, `farhelm agent clone` and `farhelm spawn --inherit-agent` keep the
  stored command. The two agent-made copies only get their trust words recomputed.
- R-J3J0B, R-MD34X, R-W1XCE, R-1F0W7, R-3VCPS: a retried create with the same key whose command came out differently
  after the update is refused as key reuse and never runs twice. Add no matching for the old word order.
- R-MHZA5, R-RXD4A: Clone, Replace with and Restart with compile new choices, and Restart with stays inactive until a
  setting changes or a conversation is entered.
- R-JB7V7: the helm composes an agent launch's start and resume commands, and nothing derives a resume command.
- R-6HYAQ: where a host asks before YOLO launches, only a command that matches what this version composes counts as
  non-YOLO.
- R-5JQT6, R-DV4XK, R-JXPGW: a named start fills the ordinary resume command, and older Muse launches without one keep
  their fallback and aren't migrated.
- R-6CA7Y, R-QSBGB, R-416A7: when Custom words already set trust, Farhelm adds no trust option of its own.
- R-BK5AV, R-XAPXM: what Antigravity's trust option looks like, and that a trust edit keeps a saved launch's other
  words.
- R-SWTV0, R-HDBQ0: older Muse launches keep their missing resume command and still get their hooks.
- R-Y27QW, R-DN4FH: the initial prompt comes after Farhelm's own arguments.
- R-A2BX8, R-FMHBT: a newer Farhelm accepts every command that was saved for a session that still runs or can resume,
  and fills its `{farhelm_args}` again at every start.
- R-GHG95, R-BHMV9: no launch field or protocol change without a version bump. This work needs none.
- R-Q3STY, R-B4ZCE: an old Codex trust marker is still filled in. A trust change recognizes it only to remove it, or to
  refuse a change that contradicts it.
- R-H7DBX: a session converted from structured choices never contains a bare `--`, so its `{farhelm_args}` stays last.
- R-XMAS1, R-KRQ5X: a legacy session keeps Farhelm's arguments appended last, and one whose typed command contains a
  bare `--` gets none. This plan doesn't touch that path, and that case isn't dead code.
- R-4Y697, R-V7NRR, R-T37C2: `{farhelm_args}` stands exactly once and is expanded in place, and no other part of the
  command is read for it.
- R-KG1D7, R-Z7VB7, R-P28Q5: the Trash delete's bounded reply, late answers and routing.
- R-S3KCS, R-69JHM, R-JEEEJ, R-S6GA7, R-CWTPV: the timeout reply doesn't stop the cleanup, the host answers before the
  files are removed, and accepted work outlives the window that asked for it.
- R-4EN7D, R-655AB, R-0404Z: when the idle timer may suspend a sandbox, what makes it check again, and that the provider
  decides which hosts it applies to.
- R-0AT2H: what the status reading and manual Suspend's question say doesn't change.
- R-F64VS, R-4DGJ9, R-SMCM7: R-AM9XZ is a maintainer-confirmed rule. It changes only as the request says.

### Must change

All follow from the settled behavior (the TODO entry), and none weakens a guarantee.

- R-EC7RJ, `crates/farhelm-proto/src/launch/CONTRACT.md`, PR 2.
  - Current summary: "The compiler refuses the reserved supervisor placeholders (`RESERVED_PLACEHOLDERS`) as whole
    custom words, and the harness-reserved option words R-QTED7 names before a bare `--`. Custom option words go where
    YOLO flags go, before any trust flags and the resume selector. For Antigravity (TUI) and Grok Build 2.x, a bare `--`
    and any following words come after those options."
  - New summary: "The compiler refuses the reserved supervisor placeholders (`RESERVED_PLACEHOLDERS`) as whole custom
    words, and the harness-reserved option words R-QTED7 names before a bare `--`. Custom option words go where YOLO
    flags go, before any trust flags, the resume selector and `{farhelm_args}`. On every harness, a bare `--` and any
    following words come after all of those."
  - Current detail sentence: "Codex has no trust flags since protocol 106: its trust travels in the launch's per-session
    profile, so its custom words sit right before the resume selector."
  - New detail sentence: "Codex has no trust flags since protocol 106: its trust travels in the launch's per-session
    profile, so its custom option words sit right before the resume selector, or before `{farhelm_args}` in a start
    command."
- R-DHX8N, `crates/farhelm-helm/src/launches/CONTRACT.md`, PR 2.
  - Current summary: "The helm composes an agent start command with `{farhelm_args}` last and, for agent types with
    conversation reporting, a resume command of the start choices, the resume selector, then `{farhelm_args}`. OpenCode
    gets no resume command. A directly integrated agent's start command has no `{farhelm_args}` and it gets no resume
    command (detail)."
  - New summary: "The helm composes an agent start command with `{farhelm_args}` last and, for agent types with
    conversation reporting, a resume command of the start choices, the resume selector, then `{farhelm_args}`; in both,
    only a bare `--` in Custom flags and the words after it follow `{farhelm_args}`. OpenCode gets no resume command. A
    directly integrated agent's start command has no `{farhelm_args}` and it gets no resume command (detail)."
- R-KXBBT, same file, PR 2.
  - Current summary: "`{farhelm_args}` sits where the previous release appended Farhelm's arguments, so an upgraded
    session and a new one spawn alike."
  - New summary: "`{farhelm_args}` sits where the previous release appended Farhelm's arguments, so an upgraded session
    and a new one spawn alike, except that a new launch puts it before a bare `--` in Custom flags (R-DHX8N)."
  - Current detail: "Beyond R-XMAS1 (a legacy session's Farhelm arguments go where the previous release added them): the
    placeholder's position matches what the previous release appended."
  - New detail: the same sentence, followed by "The exception is a new launch whose Custom flags contain a bare `--`:
    there it goes before the `--` (R-DHX8N)."
- R-72T7N, `crates/farhelm-helm/src/launches/INTERNALS.md`, PR 2.
  - Current summary: "The compiler puts the conversation selector before a bare `--` for Antigravity (TUI) and Grok
    Build 2.x. Antigravity's trust option also goes before `--`."
  - New summary: "The compiler puts trust options, the conversation selector and `{farhelm_args}` before a bare `--` in
    Custom flags, on every harness."
  - Current heading and detail: "Antigravity (TUI) and Grok Build 2.x options stay before `--`"; "Both agents read the
    words after `--` as operands. Putting the selector there could turn a request to resume a conversation into prompt
    text."
  - New heading and detail: "Compiled options stay before `--`"; "Every harness that offers Custom reads the words after
    `--` as operands. Putting the selector or Farhelm's arguments there could turn a request to resume a conversation
    into prompt text, or start the agent without its hooks. The initial prompt isn't part of the compiled command. The
    supervisor appends it last (R-Y27QW). Launches saved before this applied to every harness keep their layout
    (R-B6R2W)."
- R-B6R2W, same file, PR 2.
  - Current summary: "Editing a stored launch's trust choice keeps its literal Custom tail and the selector placement
    already saved for that session."
  - New summary: "Editing a stored launch's trust choice keeps its literal Custom tail and the placement of the selector
    and `{farhelm_args}` already saved for that session."
  - Current detail: none.
  - New detail: "A trust option that the edit adds goes before a bare `--` in Custom flags, even where an older Farhelm
    had saved one after it. Turning trust off and on again therefore doesn't restore that older order."
- R-RA9ED, `CONTRACT/harness-codex.md`, PR 2. Records the gap that the maintainer accepted on the first planning page
  (2026-12-22).
  - Summary, current ending: "(legacy-session and running-process exceptions in detail)". New ending: "(exceptions in
    detail)".
  - Detail, after "An already-running Codex process keeps its old command until its next start, restart or resume
    (R-FMHBT).", add: "An agent launch saved before Farhelm put its arguments ahead of a bare `--` in Custom flags
    (R-DHX8N) keeps its saved order, as do copies of the stored command, so Codex reads `--no-daemon` there as plain
    text and the session can still use the shared server. A newly composed launch doesn't have this gap."
- R-V0VJX, same file, PR 2, for the same reason.
  - Summary, current ending: "(precedence and unreached-profile exceptions in detail)". New ending: "(precedence,
    unreached-profile and older-launch exceptions in detail)".
  - Detail, add a last paragraph: "An agent launch saved before Farhelm put its arguments ahead of a bare `--` in Custom
    flags (R-DHX8N) also runs without the provider, as do copies of the stored command, because Codex reads `--profile`
    there as plain text."
- R-AM9XZ, `CONTRACT/environments-sandbox-sessions.md`, detail only, PR 3.
  - Current: "an in-flight session mutation (including an attachment upload, launch and single or grouped Stop and
    suspend)"
  - New: "an in-flight session mutation (including an attachment upload, launch and single or grouped Stop and suspend),
    an unanswered checkout Trash delete"
  - Current: "A pending approval counts on the asking host only."
  - New: the same sentence, followed by "A checkout Trash delete counts until the host answers or the request fails. The
    file removal that continues after the answer (R-69JHM) does not count: a suspension pauses it until Resume."
- R-G5W07, `crates/farhelm-helm/src/manager/INTERNALS.md`, detail only, PR 3.
  - Current: "Session mutations, provisioning, approval waits and open voice recordings (R-RVNEP) keep guards for the
    lifetime of the work."
  - New: "Session mutations, provisioning, approval waits and open voice recordings (R-RVNEP) keep guards for the
    lifetime of the work. A checkout Trash delete keeps one until the supervisor answers or the request fails, not for
    the removal the supervisor carries on afterwards."
- `crates/farhelm-helm/src/sessions/CONTRACT.md`, manifest only, PR 3: `implements_rules` gains `"R-S3KCS"`. No rule
  text changes.

### Concern checklist

- Does an older or newer component see something different? Partly. The saved launch format is the same, but its word
  order changes for Custom flags with `--`. A supervisor of the same protocol expands the placeholder wherever it
  stands, and older saved launches stay readable. A create retried with the same key across the update, whose command
  came out differently, is refused as key reuse (R-J3J0B). Opened `crates/farhelm-proto/src/launch/CONTRACT.md`,
  `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` and `crates/farhelm-supervisor/src/store/CONTRACT.md`.
  - R-3BX7G (what helm and supervisor send each other): partly. Only the order of words in a stored launch changes, not
    a type, field or message, so there's no protocol bump (R-GHG95, R-BHMV9).
  - R-6D400 (running terminal and agent hosts): no. A host never interprets the agent's command.
- Does it change what survives a restart, or what a running session needs? Partly. New launches are saved in the new
  order, and saved ones aren't rewritten. A helm from before this change would refuse a trust change on a launch saved
  in the new order, and going back to one isn't promised (R-14F9Q). Opened `CONTRACT/durability-and-upgrades.md`.
  - R-ZM4W8 (saved state): partly, as above. No schema or file format changes.
  - R-QMPWJ (sessions from older versions): yes, checked. Commands saved by older versions still start, resume, clone
    and take a trust change (R-A2BX8).
- Installer, updater, Mac bundle or release site? No (R-C5698, R-RDJKN).
- The CLI agents are taught, or what an agent sees in its terminal? Not the CLI. An agent launched with `--` in Custom
  flags now gets Farhelm's options as options instead of as prompt text.
- An outbound connection, credential flow, trust decision or destructive action? Yes, for trust and for Codex's API
  endpoint. A workspace trust option that used to land behind `--` now takes effect as the user chose. No new trust is
  granted. A new Codex launch with `--` in Custom flags now also uses the API endpoint and credential selected for it
  (R-46AQ9). No new endpoint or credential is introduced. Opened `CONTRACT/security.md`.
- A per-harness or per-provider branch outside the named places? No. One is removed.

## Release note

No release note needed.
